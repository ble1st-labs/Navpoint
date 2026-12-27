//! Deterministic binary encoding for non-resident sectors in [`SectorStore`].
//!
//! Avoids introducing new serialization dependencies while keeping bit-exact
//! roundtrip fidelity for `tick`, station cargo/hull/energy, and NPC
//! motion/cargo/trader state.

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_simulation::{
    Activity, CARGO_CLASSES, CargoHold, CargoStack, EnergyState, Heading, NpcShip, NpcTradePhase,
    NpcTrader, ORE_CARGO, STANDARD_SHIP_CLASS, STATION_DEFENSE_HARDPOINT, SectorStore, ShipState,
    StationBufferCapacity, StationDefense, StationHull, StationInventory, StationModuleInventory,
    StationPermissions, StationTrade, StoredNpc, StoredSectorState, StoredStation,
    configure_default_station_modules,
};

use crate::{PersistenceError, Result};

const MAGIC: &[u8; 4] = b"NPIS";
const VERSION: u32 = 1;

pub(crate) fn capture_inactive_sectors_blob(world: &World) -> Vec<u8> {
    let Some(store) = world.get_resource::<SectorStore>() else {
        return Vec::new();
    };
    if store.sectors.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    write_u32(&mut out, VERSION);
    write_u32(&mut out, store.sectors.len() as u32);
    for sector in store.sectors.values() {
        write_u32(&mut out, sector.id);
        write_u64(&mut out, sector.tick);
        write_u32(&mut out, sector.stations.len() as u32);
        for station in &sector.stations {
            write_u64(&mut out, station.color_id as u64);
            write_vec3(&mut out, station.position);
            write_f32(&mut out, station.docking_radius);
            write_cargo(&mut out, &station.inventory.cargo);
            write_f32(&mut out, station.hull.hull);
            write_f32(&mut out, station.hull.hull_max);
            write_f32(&mut out, station.energy.stored);
            write_f32(&mut out, station.energy.capacity);
            write_f32(&mut out, station.energy.generation_rate);
        }
        write_u32(&mut out, sector.npcs.len() as u32);
        for npc in &sector.npcs {
            write_vec3(&mut out, npc.position);
            write_vec3(&mut out, npc.velocity);
            write_f32(&mut out, npc.heading.yaw);
            write_f32(&mut out, npc.heading.pitch);
            write_u8(
                &mut out,
                match npc.activity {
                    Activity::Active => 1,
                    Activity::Inactive => 0,
                },
            );
            write_vec3(&mut out, npc.npc.waypoints[0]);
            write_vec3(&mut out, npc.npc.waypoints[1]);
            write_u32(&mut out, npc.npc.target_index as u32);
            write_f32(&mut out, npc.npc.arrival_radius);
            write_cargo(&mut out, &npc.cargo);
            write_f32(&mut out, npc.state.hull);
            write_f32(&mut out, npc.energy.stored);
            write_f32(&mut out, npc.energy.capacity);
            write_f32(&mut out, npc.energy.generation_rate);
            if let Some(trader) = npc.trader {
                write_u8(&mut out, 1);
                write_u32(&mut out, trader.home_sector);
                write_u32(&mut out, trader.sell_sector);
                write_str(&mut out, trader.cargo_id);
                write_f32(&mut out, trader.quantity);
                write_u8(
                    &mut out,
                    match trader.phase {
                        NpcTradePhase::GoToBuyStation => 0,
                        NpcTradePhase::GoToOutboundGate => 1,
                        NpcTradePhase::GoToSellStation => 2,
                        NpcTradePhase::GoToReturnGate => 3,
                    },
                );
                write_f32(&mut out, trader.arrival_radius);
                write_f32(&mut out, trader.speed);
            } else {
                write_u8(&mut out, 0);
            }
        }
    }
    out
}

pub(crate) fn restore_inactive_sectors_blob(bytes: &[u8]) -> Result<SectorStore> {
    if bytes.is_empty() {
        return Ok(SectorStore::default());
    }
    let mut cursor = Cursor::new(bytes);
    let magic = cursor.read_bytes(4)?;
    if magic != MAGIC {
        return Err(PersistenceError::InvalidState(
            "invalid inactive sectors blob magic".to_string(),
        ));
    }
    let version = cursor.read_u32()?;
    if version != VERSION {
        return Err(PersistenceError::InvalidState(format!(
            "unsupported inactive sectors blob version {version}"
        )));
    }
    let sector_count = cursor.read_u32()? as usize;
    let mut store = SectorStore::default();
    for _ in 0..sector_count {
        let id = cursor.read_u32()?;
        let tick = cursor.read_u64()?;
        let station_count = cursor.read_u32()? as usize;
        let mut stations = Vec::with_capacity(station_count);
        for _ in 0..station_count {
            let color_id = cursor.read_u64()? as usize;
            let position = cursor.read_vec3()?;
            let docking_radius = cursor.read_f32()?;
            let cargo = cursor.read_cargo()?;
            let hull = cursor.read_f32()?;
            let hull_max = cursor.read_f32()?;
            let energy_stored = cursor.read_f32()?;
            let energy_capacity = cursor.read_f32()?;
            let energy_production = cursor.read_f32()?;

            let mut modules = StationModuleInventory::new();
            let defense_module = configure_default_station_modules(&mut modules)
                .map_err(|e| PersistenceError::InvalidState(format!("{e:?}")))?;
            let defense = StationDefense::new(&STATION_DEFENSE_HARDPOINT, defense_module);
            let mut energy = EnergyState::full(energy_capacity, energy_production);
            energy.stored = energy_stored;
            stations.push(StoredStation {
                color_id,
                position,
                docking_radius,
                inventory: StationInventory {
                    cargo,
                    permissions: StationPermissions::default(),
                },
                buffer_capacity: StationBufferCapacity::default(),
                modules,
                defense,
                trade: StationTrade::default(),
                hull: StationHull { hull, hull_max },
                energy,
            });
        }
        let npc_count = cursor.read_u32()? as usize;
        let mut npcs = Vec::with_capacity(npc_count);
        for _ in 0..npc_count {
            let position = cursor.read_vec3()?;
            let velocity = cursor.read_vec3()?;
            let yaw = cursor.read_f32()?;
            let pitch = cursor.read_f32()?;
            let activity = match cursor.read_u8()? {
                1 => Activity::Active,
                0 => Activity::Inactive,
                other => {
                    return Err(PersistenceError::InvalidState(format!(
                        "invalid activity byte {other}"
                    )));
                }
            };
            let wp0 = cursor.read_vec3()?;
            let wp1 = cursor.read_vec3()?;
            let target_index = cursor.read_u32()? as usize;
            let arrival_radius = cursor.read_f32()?;
            let cargo = cursor.read_cargo()?;
            let hull = cursor.read_f32()?;
            let energy_stored = cursor.read_f32()?;
            let energy_capacity = cursor.read_f32()?;
            let energy_production = cursor.read_f32()?;
            let has_trader = cursor.read_u8()?;
            let trader = if has_trader == 1 {
                let home_sector = cursor.read_u32()?;
                let sell_sector = cursor.read_u32()?;
                let cargo_id_owned = cursor.read_str()?;
                let cargo_id = CARGO_CLASSES
                    .iter()
                    .copied()
                    .find(|c| c.id == cargo_id_owned)
                    .map_or(ORE_CARGO.id, |c| c.id);
                let quantity = cursor.read_f32()?;
                let phase = match cursor.read_u8()? {
                    0 => NpcTradePhase::GoToBuyStation,
                    1 => NpcTradePhase::GoToOutboundGate,
                    2 => NpcTradePhase::GoToSellStation,
                    3 => NpcTradePhase::GoToReturnGate,
                    other => {
                        return Err(PersistenceError::InvalidState(format!(
                            "invalid trader phase {other}"
                        )));
                    }
                };
                let t_arrival = cursor.read_f32()?;
                let speed = cursor.read_f32()?;
                Some(NpcTrader {
                    home_sector,
                    sell_sector,
                    cargo_id,
                    quantity,
                    phase,
                    arrival_radius: t_arrival,
                    speed,
                })
            } else {
                None
            };
            let modules = navpoint_simulation::ModuleInventory::new(&STANDARD_SHIP_CLASS);
            let mut state = ShipState::new(&STANDARD_SHIP_CLASS, &modules, &cargo);
            state.hull = hull;
            let mut energy = EnergyState::full(energy_capacity, energy_production);
            energy.stored = energy_stored;
            npcs.push(StoredNpc {
                position,
                velocity,
                heading: Heading::new(yaw, pitch),
                activity,
                npc: NpcShip {
                    waypoints: [wp0, wp1],
                    target_index,
                    arrival_radius,
                },
                trader,
                state,
                modules,
                cargo,
                energy,
                control_input: None,
            });
        }
        store.sectors.insert(
            id,
            StoredSectorState {
                id,
                tick,
                stations,
                npcs,
            },
        );
    }
    Ok(store)
}

fn write_u8(out: &mut Vec<u8>, v: u8) {
    out.push(v);
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_bits().to_le_bytes());
}

fn write_vec3(out: &mut Vec<u8>, v: Vec3) {
    write_f32(out, v.x);
    write_f32(out, v.y);
    write_f32(out, v.z);
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    write_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn write_cargo(out: &mut Vec<u8>, cargo: &CargoHold) {
    write_f32(out, cargo.volume_capacity);
    write_f32(out, cargo.mass_capacity);
    write_u32(out, cargo.stacks.len() as u32);
    for stack in &cargo.stacks {
        write_str(out, stack.class.id);
        write_f32(out, stack.quantity);
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or_else(|| PersistenceError::InvalidState("blob overflow".to_string()))?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| PersistenceError::InvalidState("unexpected end of blob".to_string()))?;
        self.offset = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_u32(&mut self) -> Result<u32> {
        let b = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_u64(&mut self) -> Result<u64> {
        let b = self.read_bytes(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.read_u32()?))
    }

    fn read_vec3(&mut self) -> Result<Vec3> {
        Ok(Vec3::new(
            self.read_f32()?,
            self.read_f32()?,
            self.read_f32()?,
        ))
    }

    fn read_str(&mut self) -> Result<String> {
        let len = self.read_u32()? as usize;
        let bytes = self.read_bytes(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_string)
            .map_err(|_| PersistenceError::InvalidState("invalid utf8 in blob".to_string()))
    }

    fn read_cargo(&mut self) -> Result<CargoHold> {
        let volume_capacity = self.read_f32()?;
        let mass_capacity = self.read_f32()?;
        let count = self.read_u32()? as usize;
        let mut stacks = Vec::with_capacity(count);
        for _ in 0..count {
            let id = self.read_str()?;
            let quantity = self.read_f32()?;
            let class = CARGO_CLASSES
                .iter()
                .copied()
                .find(|c| c.id == id)
                .ok_or_else(|| PersistenceError::UnknownContentId(id))?;
            stacks.push(CargoStack::new(class, quantity));
        }
        Ok(CargoHold {
            stacks,
            volume_capacity,
            mass_capacity,
        })
    }
}
