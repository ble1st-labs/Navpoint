//! Normalized SQL persistence for non-resident sectors in [`SectorStore`],
//! plus active-sector asteroids and NPC miner state.
//!
//! Stores inactive sector ticks, stations, NPCs, NPC trader/miner state,
//! asteroids, and cargo stacks in queryable relational tables
//! (`inactive_sector_state`, `inactive_sector_stations`,
//! `inactive_sector_npcs`, `inactive_sector_asteroids`,
//! `inactive_sector_cargo_stacks`, `sector_asteroids`, `npc_miner_state`)
//! instead of an opaque binary blob.

use bevy_ecs::prelude::World;
use navpoint_simulation::{
    Activity, Asteroid, CARGO_CLASSES, CargoHold, CargoStack, EnergyState, Heading, MiningPhase,
    ModuleInventory, NpcMiner, NpcShip, NpcTradePhase, NpcTrader, ORE_CARGO, Position,
    STATION_DEFENSE_HARDPOINT, SectorStore, ShipState, StationBufferCapacity, StationDefense,
    StationHull, StationInventory, StationModuleInventory, StationPermissions, StationTrade,
    StoredAsteroid, StoredNpc, StoredSectorState, StoredStation, configure_default_station_modules,
};
use rusqlite::{Connection, Row};

use crate::snapshot::{F32Bits, Vec3Bits};
use crate::{PersistenceError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveCargoStackSnapshot {
    pub cargo_id: String,
    pub quantity: F32Bits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveStationSnapshot {
    pub color_id: u64,
    pub position: Vec3Bits,
    pub docking_radius: F32Bits,
    pub hull: F32Bits,
    pub hull_max: F32Bits,
    pub energy_stored: F32Bits,
    pub energy_capacity: F32Bits,
    pub energy_rate: F32Bits,
    pub cargo_volume_capacity: F32Bits,
    pub cargo_mass_capacity: F32Bits,
    pub cargo_stacks: Vec<InactiveCargoStackSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveTraderSnapshot {
    pub home_sector: u32,
    pub sell_sector: u32,
    pub cargo_id: String,
    pub quantity: F32Bits,
    pub phase: u8,
    pub arrival_radius: F32Bits,
    pub speed: F32Bits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveMinerSnapshot {
    pub home_sector: u32,
    pub sell_sector: u32,
    pub asteroid_id: u32,
    pub phase: u8,
    pub mining_range: F32Bits,
    pub standoff_distance: F32Bits,
    pub arrival_radius: F32Bits,
    pub speed: F32Bits,
    pub full_threshold: F32Bits,
    pub charge_seconds: F32Bits,
    pub pulse_seconds: F32Bits,
    pub yield_per_pulse: F32Bits,
    pub ore_buffer: F32Bits,
}

impl InactiveMinerSnapshot {
    pub(crate) fn capture(miner: &NpcMiner) -> Self {
        Self {
            home_sector: miner.home_sector,
            sell_sector: miner.sell_sector,
            asteroid_id: miner.asteroid_id as u32,
            phase: miner.phase.as_u8(),
            mining_range: F32Bits::new(miner.mining_range),
            standoff_distance: F32Bits::new(miner.standoff_distance),
            arrival_radius: F32Bits::new(miner.arrival_radius),
            speed: F32Bits::new(miner.speed),
            full_threshold: F32Bits::new(miner.full_threshold),
            charge_seconds: F32Bits::new(miner.charge_seconds),
            pulse_seconds: F32Bits::new(miner.pulse_seconds),
            yield_per_pulse: F32Bits::new(miner.yield_per_pulse),
            ore_buffer: F32Bits::new(miner.ore_buffer),
        }
    }

    pub(crate) fn restore(&self) -> NpcMiner {
        NpcMiner {
            home_sector: self.home_sector,
            sell_sector: self.sell_sector,
            asteroid_id: self.asteroid_id as usize,
            phase: MiningPhase::from_u8(self.phase),
            mining_range: self.mining_range.get(),
            standoff_distance: self.standoff_distance.get(),
            arrival_radius: self.arrival_radius.get(),
            speed: self.speed.get(),
            full_threshold: self.full_threshold.get(),
            charge_seconds: self.charge_seconds.get(),
            pulse_seconds: self.pulse_seconds.get(),
            yield_per_pulse: self.yield_per_pulse.get(),
            ore_buffer: self.ore_buffer.get(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveAsteroidSnapshot {
    pub asteroid_id: u32,
    pub position: Vec3Bits,
    pub radius: F32Bits,
    pub ore_remaining: F32Bits,
    pub ore_max: F32Bits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveNpcSnapshot {
    pub class_id: String,
    pub position: Vec3Bits,
    pub velocity: Vec3Bits,
    pub yaw: F32Bits,
    pub pitch: F32Bits,
    pub active: bool,
    pub wp0: Vec3Bits,
    pub wp1: Vec3Bits,
    pub target_index: u32,
    pub arrival_radius: F32Bits,
    pub hull: F32Bits,
    pub energy_stored: F32Bits,
    pub energy_capacity: F32Bits,
    pub energy_rate: F32Bits,
    pub cargo_volume_capacity: F32Bits,
    pub cargo_mass_capacity: F32Bits,
    pub cargo_stacks: Vec<InactiveCargoStackSnapshot>,
    pub trader: Option<InactiveTraderSnapshot>,
    pub miner: Option<InactiveMinerSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveSectorSnapshot {
    pub numeric_sector_id: u32,
    pub tick: u64,
    pub stations: Vec<InactiveStationSnapshot>,
    pub npcs: Vec<InactiveNpcSnapshot>,
    pub asteroids: Vec<InactiveAsteroidSnapshot>,
}

pub(crate) fn capture_active_asteroids(world: &World) -> Vec<InactiveAsteroidSnapshot> {
    let mut asteroids = world
        .iter_entities()
        .filter_map(|entity| {
            let asteroid = entity.get::<Asteroid>()?;
            let pos = entity.get::<Position>()?;
            Some(InactiveAsteroidSnapshot {
                asteroid_id: asteroid.id as u32,
                position: Vec3Bits::new(pos.0),
                radius: F32Bits::new(asteroid.radius),
                ore_remaining: F32Bits::new(asteroid.ore_remaining),
                ore_max: F32Bits::new(asteroid.ore_max),
            })
        })
        .collect::<Vec<_>>();
    asteroids.sort_by_key(|a| a.asteroid_id);
    asteroids
}

fn capture_stacks(cargo: &CargoHold) -> Vec<InactiveCargoStackSnapshot> {
    cargo
        .stacks
        .iter()
        .map(|s| InactiveCargoStackSnapshot {
            cargo_id: s.class.id.to_string(),
            quantity: F32Bits::new(s.quantity),
        })
        .collect()
}

pub(crate) fn capture_inactive_sectors(world: &World) -> Vec<InactiveSectorSnapshot> {
    let Some(store) = world.get_resource::<SectorStore>() else {
        return Vec::new();
    };
    store
        .sectors
        .values()
        .map(|sector| InactiveSectorSnapshot {
            numeric_sector_id: sector.id,
            tick: sector.tick,
            stations: sector
                .stations
                .iter()
                .map(|st| InactiveStationSnapshot {
                    color_id: st.color_id as u64,
                    position: Vec3Bits::new(st.position),
                    docking_radius: F32Bits::new(st.docking_radius),
                    hull: F32Bits::new(st.hull.hull),
                    hull_max: F32Bits::new(st.hull.hull_max),
                    energy_stored: F32Bits::new(st.energy.stored),
                    energy_capacity: F32Bits::new(st.energy.capacity),
                    energy_rate: F32Bits::new(st.energy.generation_rate),
                    cargo_volume_capacity: F32Bits::new(st.inventory.cargo.volume_capacity),
                    cargo_mass_capacity: F32Bits::new(st.inventory.cargo.mass_capacity),
                    cargo_stacks: capture_stacks(&st.inventory.cargo),
                })
                .collect(),
            npcs: sector
                .npcs
                .iter()
                .map(|npc| InactiveNpcSnapshot {
                    class_id: npc.state.class.id.as_str().to_string(),
                    position: Vec3Bits::new(npc.position),
                    velocity: Vec3Bits::new(npc.velocity),
                    yaw: F32Bits::new(npc.heading.yaw),
                    pitch: F32Bits::new(npc.heading.pitch),
                    active: matches!(npc.activity, Activity::Active),
                    wp0: Vec3Bits::new(npc.npc.waypoints[0]),
                    wp1: Vec3Bits::new(npc.npc.waypoints[1]),
                    target_index: npc.npc.target_index as u32,
                    arrival_radius: F32Bits::new(npc.npc.arrival_radius),
                    hull: F32Bits::new(npc.state.hull),
                    energy_stored: F32Bits::new(npc.energy.stored),
                    energy_capacity: F32Bits::new(npc.energy.capacity),
                    energy_rate: F32Bits::new(npc.energy.generation_rate),
                    cargo_volume_capacity: F32Bits::new(npc.cargo.volume_capacity),
                    cargo_mass_capacity: F32Bits::new(npc.cargo.mass_capacity),
                    cargo_stacks: capture_stacks(&npc.cargo),
                    trader: npc.trader.map(|t| InactiveTraderSnapshot {
                        home_sector: t.home_sector,
                        sell_sector: t.sell_sector,
                        cargo_id: t.cargo_id.to_string(),
                        quantity: F32Bits::new(t.quantity),
                        phase: match t.phase {
                            NpcTradePhase::GoToBuyStation => 0,
                            NpcTradePhase::GoToOutboundGate => 1,
                            NpcTradePhase::GoToSellStation => 2,
                            NpcTradePhase::GoToReturnGate => 3,
                        },
                        arrival_radius: F32Bits::new(t.arrival_radius),
                        speed: F32Bits::new(t.speed),
                    }),
                    miner: npc.miner.as_ref().map(InactiveMinerSnapshot::capture),
                })
                .collect(),
            asteroids: sector
                .asteroids
                .iter()
                .map(|ast| InactiveAsteroidSnapshot {
                    asteroid_id: ast.id as u32,
                    position: Vec3Bits::new(ast.position),
                    radius: F32Bits::new(ast.radius),
                    ore_remaining: F32Bits::new(ast.ore_remaining),
                    ore_max: F32Bits::new(ast.ore_max),
                })
                .collect(),
        })
        .collect()
}

fn restore_cargo(
    volume_capacity: F32Bits,
    mass_capacity: F32Bits,
    stacks: &[InactiveCargoStackSnapshot],
) -> Result<CargoHold> {
    let mut out = Vec::with_capacity(stacks.len());
    for stack in stacks {
        let class = CARGO_CLASSES
            .iter()
            .copied()
            .find(|c| c.id == stack.cargo_id)
            .ok_or_else(|| PersistenceError::UnknownContentId(stack.cargo_id.clone()))?;
        out.push(CargoStack::new(class, stack.quantity.get()));
    }
    Ok(CargoHold {
        stacks: out,
        volume_capacity: volume_capacity.get(),
        mass_capacity: mass_capacity.get(),
    })
}

pub(crate) fn restore_inactive_sectors(
    snapshots: &[InactiveSectorSnapshot],
) -> Result<SectorStore> {
    let mut store = SectorStore::default();
    for sector in snapshots {
        let mut stations = Vec::with_capacity(sector.stations.len());
        for st in &sector.stations {
            let cargo = restore_cargo(
                st.cargo_volume_capacity,
                st.cargo_mass_capacity,
                &st.cargo_stacks,
            )?;
            let mut modules = StationModuleInventory::new();
            let defense_module = configure_default_station_modules(&mut modules)
                .map_err(|e| PersistenceError::InvalidState(format!("{e:?}")))?;
            let defense = StationDefense::new(&STATION_DEFENSE_HARDPOINT, defense_module);
            let mut energy = EnergyState::full(st.energy_capacity.get(), st.energy_rate.get());
            energy.stored = st.energy_stored.get();
            stations.push(StoredStation {
                color_id: st.color_id as usize,
                position: st.position.get(),
                docking_radius: st.docking_radius.get(),
                inventory: StationInventory {
                    cargo,
                    permissions: StationPermissions::default(),
                },
                buffer_capacity: StationBufferCapacity::default(),
                modules,
                defense,
                trade: StationTrade::default(),
                hull: StationHull {
                    hull: st.hull.get(),
                    hull_max: st.hull_max.get(),
                },
                energy,
            });
        }
        let mut npcs = Vec::with_capacity(sector.npcs.len());
        for npc in &sector.npcs {
            let cargo = restore_cargo(
                npc.cargo_volume_capacity,
                npc.cargo_mass_capacity,
                &npc.cargo_stacks,
            )?;
            let class = crate::codec::ship_class(&npc.class_id)?;
            let modules = ModuleInventory::new(class);
            let mut state = ShipState::new(class, &modules, &cargo);
            state.hull = npc.hull.get();
            let mut energy = EnergyState::full(npc.energy_capacity.get(), npc.energy_rate.get());
            energy.stored = npc.energy_stored.get();
            let trader = npc.trader.as_ref().map(|t| {
                let cargo_id = CARGO_CLASSES
                    .iter()
                    .copied()
                    .find(|c| c.id == t.cargo_id)
                    .map_or(ORE_CARGO.id, |c| c.id);
                let phase = match t.phase {
                    0 => NpcTradePhase::GoToBuyStation,
                    1 => NpcTradePhase::GoToOutboundGate,
                    2 => NpcTradePhase::GoToSellStation,
                    _ => NpcTradePhase::GoToReturnGate,
                };
                NpcTrader {
                    home_sector: t.home_sector,
                    sell_sector: t.sell_sector,
                    cargo_id,
                    quantity: t.quantity.get(),
                    phase,
                    arrival_radius: t.arrival_radius.get(),
                    speed: t.speed.get(),
                }
            });
            npcs.push(StoredNpc {
                position: npc.position.get(),
                velocity: npc.velocity.get(),
                heading: Heading::new(npc.yaw.get(), npc.pitch.get()),
                activity: if npc.active {
                    Activity::Active
                } else {
                    Activity::Inactive
                },
                npc: NpcShip {
                    waypoints: [npc.wp0.get(), npc.wp1.get()],
                    target_index: npc.target_index as usize,
                    arrival_radius: npc.arrival_radius.get(),
                },
                trader,
                miner: npc.miner.as_ref().map(InactiveMinerSnapshot::restore),
                state,
                modules,
                cargo,
                energy,
                control_input: None,
            });
        }
        let asteroids = sector
            .asteroids
            .iter()
            .map(|ast| StoredAsteroid {
                id: ast.asteroid_id as usize,
                position: ast.position.get(),
                radius: ast.radius.get(),
                ore_remaining: ast.ore_remaining.get(),
                ore_max: ast.ore_max.get(),
            })
            .collect();
        store.sectors.insert(
            sector.numeric_sector_id,
            StoredSectorState {
                id: sector.numeric_sector_id,
                tick: sector.tick,
                stations,
                npcs,
                asteroids,
            },
        );
    }
    Ok(store)
}

fn blob(bits: F32Bits) -> Vec<u8> {
    bits.0.to_le_bytes().to_vec()
}

fn read_bits(row: &Row<'_>, col: &str) -> Result<F32Bits> {
    let bytes: Vec<u8> = row.get(col)?;
    if bytes.len() != 4 {
        return Err(PersistenceError::InvalidState(format!(
            "column {col} expected 4-byte f32 blob, got {}",
            bytes.len()
        )));
    }
    Ok(F32Bits(u32::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3],
    ])))
}

fn read_opt_bits(row: &Row<'_>, col: &str) -> Result<Option<F32Bits>> {
    let bytes: Option<Vec<u8>> = row.get(col)?;
    let Some(bytes) = bytes else {
        return Ok(None);
    };
    if bytes.len() != 4 {
        return Err(PersistenceError::InvalidState(format!(
            "column {col} expected 4-byte f32 blob, got {}",
            bytes.len()
        )));
    }
    Ok(Some(F32Bits(u32::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3],
    ]))))
}

pub(crate) fn clear_inactive_sectors(connection: &Connection) -> Result<()> {
    for table in [
        "npc_miner_state",
        "sector_asteroids",
        "inactive_sector_cargo_stacks",
        "inactive_sector_asteroids",
        "inactive_sector_npcs",
        "inactive_sector_stations",
        "inactive_sector_state",
    ] {
        connection.execute(&format!("DELETE FROM \"{table}\""), [])?;
    }
    Ok(())
}

pub(crate) fn write_active_asteroids(
    connection: &Connection,
    save_id: &str,
    numeric_sector_id: u32,
    asteroids: &[InactiveAsteroidSnapshot],
) -> Result<()> {
    let sector_id_i64 = i64::from(numeric_sector_id);
    for ast in asteroids {
        connection.execute(
            "INSERT INTO sector_asteroids(save_id, numeric_sector_id, asteroid_id, pos_x, pos_y, pos_z, radius, ore_remaining, ore_max) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                save_id,
                sector_id_i64,
                i64::from(ast.asteroid_id),
                blob(ast.position.x),
                blob(ast.position.y),
                blob(ast.position.z),
                blob(ast.radius),
                blob(ast.ore_remaining),
                blob(ast.ore_max),
            ],
        )?;
    }
    Ok(())
}

pub(crate) fn read_active_asteroids(
    connection: &Connection,
    save_id: &str,
    numeric_sector_id: u32,
) -> Result<Vec<InactiveAsteroidSnapshot>> {
    let sector_id_i64 = i64::from(numeric_sector_id);
    let mut stmt = connection.prepare(
        "SELECT asteroid_id, pos_x, pos_y, pos_z, radius, ore_remaining, ore_max FROM sector_asteroids WHERE save_id = ?1 AND numeric_sector_id = ?2 ORDER BY asteroid_id",
    )?;
    let rows = stmt.query_map(rusqlite::params![save_id, sector_id_i64], |row| {
        Ok((
            row.get::<_, i64>("asteroid_id")?,
            read_bits(row, "pos_x"),
            read_bits(row, "pos_y"),
            read_bits(row, "pos_z"),
            read_bits(row, "radius"),
            read_bits(row, "ore_remaining"),
            read_bits(row, "ore_max"),
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, px, py, pz, radius, ore_remaining, ore_max) = row?;
        out.push(InactiveAsteroidSnapshot {
            asteroid_id: u32::try_from(id).map_err(|_| {
                PersistenceError::InvalidState("asteroid_id out of range".to_string())
            })?,
            position: Vec3Bits {
                x: px?,
                y: py?,
                z: pz?,
            },
            radius: radius?,
            ore_remaining: ore_remaining?,
            ore_max: ore_max?,
        });
    }
    Ok(out)
}

pub(crate) fn write_active_miner(
    connection: &Connection,
    entity_id: &str,
    miner: &InactiveMinerSnapshot,
) -> Result<()> {
    connection.execute(
        "INSERT INTO npc_miner_state(entity_id, home_sector, sell_sector, asteroid_id, phase, mining_range, standoff_distance, arrival_radius, speed, full_threshold, charge_seconds, pulse_seconds, yield_per_pulse, ore_buffer) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        rusqlite::params![
            entity_id,
            i64::from(miner.home_sector),
            i64::from(miner.sell_sector),
            i64::from(miner.asteroid_id),
            i64::from(miner.phase),
            blob(miner.mining_range),
            blob(miner.standoff_distance),
            blob(miner.arrival_radius),
            blob(miner.speed),
            blob(miner.full_threshold),
            blob(miner.charge_seconds),
            blob(miner.pulse_seconds),
            blob(miner.yield_per_pulse),
            blob(miner.ore_buffer),
        ],
    )?;
    Ok(())
}

pub(crate) fn read_active_miner(
    connection: &Connection,
    entity_id: &str,
) -> Result<Option<InactiveMinerSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT home_sector, sell_sector, asteroid_id, phase, mining_range, standoff_distance, arrival_radius, speed, full_threshold, charge_seconds, pulse_seconds, yield_per_pulse, ore_buffer FROM npc_miner_state WHERE entity_id = ?1",
    )?;
    let mut rows = stmt.query(rusqlite::params![entity_id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    Ok(Some(InactiveMinerSnapshot {
        home_sector: row.get::<_, i64>("home_sector")? as u32,
        sell_sector: row.get::<_, i64>("sell_sector")? as u32,
        asteroid_id: row.get::<_, i64>("asteroid_id")? as u32,
        phase: row.get::<_, i64>("phase")? as u8,
        mining_range: read_bits(row, "mining_range")?,
        standoff_distance: read_bits(row, "standoff_distance")?,
        arrival_radius: read_bits(row, "arrival_radius")?,
        speed: read_bits(row, "speed")?,
        full_threshold: read_bits(row, "full_threshold")?,
        charge_seconds: read_bits(row, "charge_seconds")?,
        pulse_seconds: read_bits(row, "pulse_seconds")?,
        yield_per_pulse: read_bits(row, "yield_per_pulse")?,
        ore_buffer: read_bits(row, "ore_buffer")?,
    }))
}

pub(crate) fn write_inactive_sectors(
    connection: &Connection,
    save_id: &str,
    sectors: &[InactiveSectorSnapshot],
) -> Result<()> {
    for sector in sectors {
        let sector_id_i64 = i64::from(sector.numeric_sector_id);
        let tick_i64 = i64::try_from(sector.tick).map_err(|_| {
            PersistenceError::InvalidState("inactive tick out of range".to_string())
        })?;
        connection.execute(
            "INSERT INTO inactive_sector_state(save_id, numeric_sector_id, tick) VALUES (?1, ?2, ?3)",
            rusqlite::params![save_id, sector_id_i64, tick_i64],
        )?;
        for (ord, st) in sector.stations.iter().enumerate() {
            let ord_i64 = ord as i64;
            connection.execute(
                "INSERT INTO inactive_sector_stations(save_id, numeric_sector_id, station_ordinal, color_id, pos_x, pos_y, pos_z, docking_radius, hull, hull_max, energy_stored, energy_capacity, energy_rate, cargo_volume_capacity, cargo_mass_capacity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                rusqlite::params![
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    st.color_id as i64,
                    blob(st.position.x),
                    blob(st.position.y),
                    blob(st.position.z),
                    blob(st.docking_radius),
                    blob(st.hull),
                    blob(st.hull_max),
                    blob(st.energy_stored),
                    blob(st.energy_capacity),
                    blob(st.energy_rate),
                    blob(st.cargo_volume_capacity),
                    blob(st.cargo_mass_capacity),
                ],
            )?;
            write_cargo_stacks(
                connection,
                save_id,
                sector_id_i64,
                "station",
                ord_i64,
                &st.cargo_stacks,
            )?;
        }
        for (ord, npc) in sector.npcs.iter().enumerate() {
            let ord_i64 = ord as i64;
            let t = npc.trader.as_ref();
            let m = npc.miner.as_ref();
            connection.execute(
                "INSERT INTO inactive_sector_npcs(save_id, numeric_sector_id, npc_ordinal, class_id, pos_x, pos_y, pos_z, vel_x, vel_y, vel_z, yaw, pitch, active, wp0_x, wp0_y, wp0_z, wp1_x, wp1_y, wp1_z, target_index, arrival_radius, hull, energy_stored, energy_capacity, energy_rate, cargo_volume_capacity, cargo_mass_capacity, trader_home_sector, trader_sell_sector, trader_cargo_id, trader_quantity, trader_phase, trader_arrival_radius, trader_speed, miner_home_sector, miner_sell_sector, miner_asteroid_id, miner_phase, miner_mining_range, miner_standoff_distance, miner_arrival_radius, miner_speed, miner_full_threshold, miner_charge_seconds, miner_pulse_seconds, miner_yield_per_pulse, miner_ore_buffer) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39, ?40, ?41, ?42, ?43, ?44, ?45, ?46, ?47)",
                rusqlite::params![
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    npc.class_id.as_str(),
                    blob(npc.position.x),
                    blob(npc.position.y),
                    blob(npc.position.z),
                    blob(npc.velocity.x),
                    blob(npc.velocity.y),
                    blob(npc.velocity.z),
                    blob(npc.yaw),
                    blob(npc.pitch),
                    i64::from(npc.active),
                    blob(npc.wp0.x),
                    blob(npc.wp0.y),
                    blob(npc.wp0.z),
                    blob(npc.wp1.x),
                    blob(npc.wp1.y),
                    blob(npc.wp1.z),
                    i64::from(npc.target_index),
                    blob(npc.arrival_radius),
                    blob(npc.hull),
                    blob(npc.energy_stored),
                    blob(npc.energy_capacity),
                    blob(npc.energy_rate),
                    blob(npc.cargo_volume_capacity),
                    blob(npc.cargo_mass_capacity),
                    t.map(|tr| i64::from(tr.home_sector)),
                    t.map(|tr| i64::from(tr.sell_sector)),
                    t.map(|tr| tr.cargo_id.as_str()),
                    t.map(|tr| blob(tr.quantity)),
                    t.map(|tr| i64::from(tr.phase)),
                    t.map(|tr| blob(tr.arrival_radius)),
                    t.map(|tr| blob(tr.speed)),
                    m.map(|mi| i64::from(mi.home_sector)),
                    m.map(|mi| i64::from(mi.sell_sector)),
                    m.map(|mi| i64::from(mi.asteroid_id)),
                    m.map(|mi| i64::from(mi.phase)),
                    m.map(|mi| blob(mi.mining_range)),
                    m.map(|mi| blob(mi.standoff_distance)),
                    m.map(|mi| blob(mi.arrival_radius)),
                    m.map(|mi| blob(mi.speed)),
                    m.map(|mi| blob(mi.full_threshold)),
                    m.map(|mi| blob(mi.charge_seconds)),
                    m.map(|mi| blob(mi.pulse_seconds)),
                    m.map(|mi| blob(mi.yield_per_pulse)),
                    m.map(|mi| blob(mi.ore_buffer)),
                ],
            )?;
            write_cargo_stacks(
                connection,
                save_id,
                sector_id_i64,
                "npc",
                ord_i64,
                &npc.cargo_stacks,
            )?;
        }
        for ast in &sector.asteroids {
            connection.execute(
                "INSERT INTO inactive_sector_asteroids(save_id, numeric_sector_id, asteroid_id, pos_x, pos_y, pos_z, radius, ore_remaining, ore_max) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    save_id,
                    sector_id_i64,
                    i64::from(ast.asteroid_id),
                    blob(ast.position.x),
                    blob(ast.position.y),
                    blob(ast.position.z),
                    blob(ast.radius),
                    blob(ast.ore_remaining),
                    blob(ast.ore_max),
                ],
            )?;
        }
    }
    Ok(())
}

fn write_cargo_stacks(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    owner_kind: &str,
    owner_ordinal: i64,
    stacks: &[InactiveCargoStackSnapshot],
) -> Result<()> {
    for (s_ord, stack) in stacks.iter().enumerate() {
        connection.execute(
            "INSERT INTO inactive_sector_cargo_stacks(save_id, numeric_sector_id, owner_kind, owner_ordinal, stack_ordinal, cargo_id, quantity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                save_id,
                sector_id,
                owner_kind,
                owner_ordinal,
                s_ord as i64,
                stack.cargo_id,
                blob(stack.quantity),
            ],
        )?;
    }
    Ok(())
}

fn read_cargo_stacks(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    owner_kind: &str,
    owner_ordinal: i64,
) -> Result<Vec<InactiveCargoStackSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT cargo_id, quantity FROM inactive_sector_cargo_stacks WHERE save_id = ?1 AND numeric_sector_id = ?2 AND owner_kind = ?3 AND owner_ordinal = ?4 ORDER BY stack_ordinal",
    )?;
    let rows = stmt
        .query_map(
            rusqlite::params![save_id, sector_id, owner_kind, owner_ordinal],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?)),
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut out = Vec::with_capacity(rows.len());
    for (cargo_id, bytes) in rows {
        if bytes.len() != 4 {
            return Err(PersistenceError::InvalidState(
                "cargo stack quantity expected 4-byte f32 blob".to_string(),
            ));
        }
        out.push(InactiveCargoStackSnapshot {
            cargo_id,
            quantity: F32Bits(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        });
    }
    Ok(out)
}

pub(crate) fn read_inactive_sectors(
    connection: &Connection,
    save_id: &str,
) -> Result<Vec<InactiveSectorSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT numeric_sector_id, tick FROM inactive_sector_state WHERE save_id = ?1 ORDER BY numeric_sector_id",
    )?;
    let header_rows = stmt
        .query_map(rusqlite::params![save_id], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut result = Vec::with_capacity(header_rows.len());
    for (sector_id_i64, tick_i64) in header_rows {
        let numeric_sector_id = u32::try_from(sector_id_i64).map_err(|_| {
            PersistenceError::InvalidState("inactive sector_id out of range".to_string())
        })?;
        let tick = u64::try_from(tick_i64).map_err(|_| {
            PersistenceError::InvalidState("inactive tick out of range".to_string())
        })?;

        let mut st_stmt = connection.prepare(
            "SELECT * FROM inactive_sector_stations WHERE save_id = ?1 AND numeric_sector_id = ?2 ORDER BY station_ordinal",
        )?;
        let mut stations = Vec::new();
        let st_rows = st_stmt.query_map(rusqlite::params![save_id, sector_id_i64], |row| {
            Ok((
                row.get::<_, i64>("station_ordinal")?,
                row.get::<_, i64>("color_id")?,
                read_bits(row, "pos_x"),
                read_bits(row, "pos_y"),
                read_bits(row, "pos_z"),
                read_bits(row, "docking_radius"),
                read_bits(row, "hull"),
                read_bits(row, "hull_max"),
                read_bits(row, "energy_stored"),
                read_bits(row, "energy_capacity"),
                read_bits(row, "energy_rate"),
                read_bits(row, "cargo_volume_capacity"),
                read_bits(row, "cargo_mass_capacity"),
            ))
        })?;
        for row in st_rows {
            let (
                ord,
                color_id,
                px,
                py,
                pz,
                dock,
                hull,
                hull_max,
                e_stored,
                e_cap,
                e_rate,
                c_vol,
                c_mass,
            ) = row?;
            let cargo_stacks =
                read_cargo_stacks(connection, save_id, sector_id_i64, "station", ord)?;
            stations.push(InactiveStationSnapshot {
                color_id: color_id as u64,
                position: Vec3Bits {
                    x: px?,
                    y: py?,
                    z: pz?,
                },
                docking_radius: dock?,
                hull: hull?,
                hull_max: hull_max?,
                energy_stored: e_stored?,
                energy_capacity: e_cap?,
                energy_rate: e_rate?,
                cargo_volume_capacity: c_vol?,
                cargo_mass_capacity: c_mass?,
                cargo_stacks,
            });
        }

        let mut npc_stmt = connection.prepare(
            "SELECT * FROM inactive_sector_npcs WHERE save_id = ?1 AND numeric_sector_id = ?2 ORDER BY npc_ordinal",
        )?;
        let mut npcs = Vec::new();
        let npc_rows = npc_stmt.query_map(rusqlite::params![save_id, sector_id_i64], |row| {
            Ok((
                (
                    row.get::<_, i64>("npc_ordinal")?,
                    row.get::<_, String>("class_id")?,
                ),
                (
                    read_bits(row, "pos_x"),
                    read_bits(row, "pos_y"),
                    read_bits(row, "pos_z"),
                ),
                (
                    read_bits(row, "vel_x"),
                    read_bits(row, "vel_y"),
                    read_bits(row, "vel_z"),
                ),
                read_bits(row, "yaw"),
                read_bits(row, "pitch"),
                row.get::<_, i64>("active")?,
                (
                    read_bits(row, "wp0_x"),
                    read_bits(row, "wp0_y"),
                    read_bits(row, "wp0_z"),
                ),
                (
                    read_bits(row, "wp1_x"),
                    read_bits(row, "wp1_y"),
                    read_bits(row, "wp1_z"),
                ),
                row.get::<_, i64>("target_index")?,
                read_bits(row, "arrival_radius"),
                read_bits(row, "hull"),
                (
                    read_bits(row, "energy_stored"),
                    read_bits(row, "energy_capacity"),
                    read_bits(row, "energy_rate"),
                ),
                (
                    read_bits(row, "cargo_volume_capacity"),
                    read_bits(row, "cargo_mass_capacity"),
                ),
                (
                    row.get::<_, Option<i64>>("trader_home_sector")?,
                    row.get::<_, Option<i64>>("trader_sell_sector")?,
                    row.get::<_, Option<String>>("trader_cargo_id")?,
                    read_opt_bits(row, "trader_quantity"),
                    row.get::<_, Option<i64>>("trader_phase")?,
                    read_opt_bits(row, "trader_arrival_radius"),
                    read_opt_bits(row, "trader_speed"),
                ),
                (
                    row.get::<_, Option<i64>>("miner_home_sector")?,
                    row.get::<_, Option<i64>>("miner_sell_sector")?,
                    row.get::<_, Option<i64>>("miner_asteroid_id")?,
                    row.get::<_, Option<i64>>("miner_phase")?,
                    read_opt_bits(row, "miner_mining_range"),
                    read_opt_bits(row, "miner_standoff_distance"),
                    read_opt_bits(row, "miner_arrival_radius"),
                    read_opt_bits(row, "miner_speed"),
                    read_opt_bits(row, "miner_full_threshold"),
                    read_opt_bits(row, "miner_charge_seconds"),
                    read_opt_bits(row, "miner_pulse_seconds"),
                    read_opt_bits(row, "miner_yield_per_pulse"),
                    read_opt_bits(row, "miner_ore_buffer"),
                ),
            ))
        })?;
        for row in npc_rows {
            let (
                (ord, class_id),
                (px, py, pz),
                (vx, vy, vz),
                yaw,
                pitch,
                active,
                (w0x, w0y, w0z),
                (w1x, w1y, w1z),
                target_index,
                arrival_radius,
                hull,
                (e_stored, e_cap, e_rate),
                (c_vol, c_mass),
                (t_home, t_sell, t_cargo, t_qty, t_phase, t_arr, t_speed),
                (
                    m_home,
                    m_sell,
                    m_ast,
                    m_phase,
                    m_range,
                    m_standoff,
                    m_arr,
                    m_speed,
                    m_full,
                    m_charge,
                    m_pulse,
                    m_yield,
                    m_buf,
                ),
            ) = row?;
            let cargo_stacks = read_cargo_stacks(connection, save_id, sector_id_i64, "npc", ord)?;
            let trader = match (t_home, t_sell, t_cargo, t_qty?, t_phase, t_arr?, t_speed?) {
                (
                    Some(home),
                    Some(sell),
                    Some(cargo_id),
                    Some(quantity),
                    Some(phase),
                    Some(arrival_radius),
                    Some(speed),
                ) => Some(InactiveTraderSnapshot {
                    home_sector: home as u32,
                    sell_sector: sell as u32,
                    cargo_id,
                    quantity,
                    phase: phase as u8,
                    arrival_radius,
                    speed,
                }),
                _ => None,
            };
            let miner = match (
                m_home,
                m_sell,
                m_ast,
                m_phase,
                m_range?,
                m_standoff?,
                m_arr?,
                m_speed?,
                m_full?,
                m_charge?,
                m_pulse?,
                m_yield?,
                m_buf?,
            ) {
                (
                    Some(home_sector),
                    Some(sell_sector),
                    Some(asteroid_id),
                    Some(phase),
                    Some(mining_range),
                    Some(standoff_distance),
                    Some(arrival_radius),
                    Some(speed),
                    Some(full_threshold),
                    Some(charge_seconds),
                    Some(pulse_seconds),
                    Some(yield_per_pulse),
                    Some(ore_buffer),
                ) => Some(InactiveMinerSnapshot {
                    home_sector: home_sector as u32,
                    sell_sector: sell_sector as u32,
                    asteroid_id: asteroid_id as u32,
                    phase: phase as u8,
                    mining_range,
                    standoff_distance,
                    arrival_radius,
                    speed,
                    full_threshold,
                    charge_seconds,
                    pulse_seconds,
                    yield_per_pulse,
                    ore_buffer,
                }),
                _ => None,
            };
            npcs.push(InactiveNpcSnapshot {
                class_id,
                position: Vec3Bits {
                    x: px?,
                    y: py?,
                    z: pz?,
                },
                velocity: Vec3Bits {
                    x: vx?,
                    y: vy?,
                    z: vz?,
                },
                yaw: yaw?,
                pitch: pitch?,
                active: active != 0,
                wp0: Vec3Bits {
                    x: w0x?,
                    y: w0y?,
                    z: w0z?,
                },
                wp1: Vec3Bits {
                    x: w1x?,
                    y: w1y?,
                    z: w1z?,
                },
                target_index: target_index as u32,
                arrival_radius: arrival_radius?,
                hull: hull?,
                energy_stored: e_stored?,
                energy_capacity: e_cap?,
                energy_rate: e_rate?,
                cargo_volume_capacity: c_vol?,
                cargo_mass_capacity: c_mass?,
                cargo_stacks,
                trader,
                miner,
            });
        }
        let mut ast_stmt = connection.prepare(
            "SELECT asteroid_id, pos_x, pos_y, pos_z, radius, ore_remaining, ore_max FROM inactive_sector_asteroids WHERE save_id = ?1 AND numeric_sector_id = ?2 ORDER BY asteroid_id",
        )?;
        let mut asteroids = Vec::new();
        let ast_rows = ast_stmt.query_map(rusqlite::params![save_id, sector_id_i64], |row| {
            Ok((
                row.get::<_, i64>("asteroid_id")?,
                read_bits(row, "pos_x"),
                read_bits(row, "pos_y"),
                read_bits(row, "pos_z"),
                read_bits(row, "radius"),
                read_bits(row, "ore_remaining"),
                read_bits(row, "ore_max"),
            ))
        })?;
        for row in ast_rows {
            let (id, px, py, pz, radius, ore_remaining, ore_max) = row?;
            asteroids.push(InactiveAsteroidSnapshot {
                asteroid_id: u32::try_from(id).map_err(|_| {
                    PersistenceError::InvalidState("inactive asteroid_id out of range".to_string())
                })?,
                position: Vec3Bits {
                    x: px?,
                    y: py?,
                    z: pz?,
                },
                radius: radius?,
                ore_remaining: ore_remaining?,
                ore_max: ore_max?,
            });
        }
        result.push(InactiveSectorSnapshot {
            numeric_sector_id,
            tick,
            stations,
            npcs,
            asteroids,
        });
    }
    Ok(result)
}
