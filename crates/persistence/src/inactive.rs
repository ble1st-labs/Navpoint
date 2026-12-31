//! Normalized SQL persistence for non-resident sectors in [`SectorStore`],
//! plus active-sector asteroids and NPC miner state.
//!
//! Stores inactive sector ticks, stations (including permissions, buffer
//! capacity, modules, repair/production runtimes, and defense turret state),
//! NPCs (including installed/stowed modules, hardpoint states, propulsion
//! ratios, trader/miner state), asteroids, and cargo stacks in queryable
//! relational tables instead of an opaque binary blob.

use bevy_ecs::prelude::World;
use navpoint_simulation::{
    Activity, Asteroid, CargoHold, CargoStack, EnergyState, HardpointInstance, Heading,
    MiningPhase, ModuleInstance, ModuleInventory, ModuleSlot, NpcMiner, NpcShip, NpcTradePhase,
    NpcTrader, Position, ProductionRuntime, RepairRuntime, SectorStore, ShipState,
    StationBufferCapacity, StationDefense, StationHull, StationInventory, StationModuleInstance,
    StationModuleInventory, StationPermissions, StationTrade, StoredAsteroid, StoredNpc,
    StoredSectorState, StoredStation, StowedModule,
};
use rusqlite::{Connection, OptionalExtension, Row};

use crate::codec::{
    cargo_class, decode_strings, encode_strings, hardpoint_definition, i64_to_u64, i64_to_usize,
    module_definition, recipe, u64_to_i64, usize_to_i64,
};
use crate::construction::{dock_index, dock_kind};
use crate::snapshot::{F32Bits, Vec3Bits};
use crate::{PersistenceError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveCargoStackSnapshot {
    pub cargo_id: String,
    pub quantity: F32Bits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveStationModuleSnapshot {
    pub instance_id: u64,
    pub definition_id: String,
    pub hull: F32Bits,
    pub active: bool,
    pub repair_enabled: bool,
    pub prod_recipe_id: Option<String>,
    pub prod_running: bool,
    pub prod_enabled: bool,
    pub prod_progress_seconds: F32Bits,
    pub prod_energy_invested: F32Bits,
    pub prod_completed: bool,
    pub prod_pending_reported: bool,
    pub reserved_inputs: Vec<InactiveCargoStackSnapshot>,
    pub pending_outputs: Vec<InactiveCargoStackSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveStationDefenseSnapshot {
    pub enabled: bool,
    pub auto_acquire: bool,
    pub aim: Vec3Bits,
    pub definition_index: u32,
    pub energy_demand: F32Bits,
    pub triggered: bool,
    pub charge: F32Bits,
    pub cooldown_remaining: F32Bits,
    pub ammo: u32,
    pub module_instance_id: Option<u64>,
    pub definition_id: Option<String>,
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
    pub buffer_volume: F32Bits,
    pub buffer_mass: F32Bits,
    pub permissions_allow_load: bool,
    pub permissions_allow_unload: bool,
    pub permissions_allowed_classes: Vec<String>,
    pub offered_classes: Vec<String>,
    pub modules_next_instance_id: u64,
    pub modules: Vec<InactiveStationModuleSnapshot>,
    pub defense: InactiveStationDefenseSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveHardpointSnapshot {
    pub definition_index: u32,
    pub module_instance_id: Option<u64>,
    pub aim: Vec3Bits,
    pub auto_acquire: bool,
    pub enabled: bool,
    pub triggered: bool,
    pub charge: F32Bits,
    pub cooldown_remaining: F32Bits,
    pub ammo: u32,
    pub reload_progress: F32Bits,
    pub mining_buffer: F32Bits,
}

impl InactiveHardpointSnapshot {
    pub(crate) fn capture(hp: &HardpointInstance) -> Self {
        Self {
            definition_index: hp.definition_index as u32,
            module_instance_id: hp.module_instance_id,
            aim: Vec3Bits::new(hp.aim_direction),
            auto_acquire: hp.auto_acquire,
            enabled: hp.enabled,
            triggered: hp.triggered,
            charge: F32Bits::new(hp.charge),
            cooldown_remaining: F32Bits::new(hp.cooldown_remaining),
            ammo: hp.ammo,
            reload_progress: F32Bits::new(hp.reload_progress),
            mining_buffer: F32Bits::new(hp.mining_buffer),
        }
    }

    fn restore(&self) -> HardpointInstance {
        HardpointInstance {
            definition_index: self.definition_index as usize,
            module_instance_id: self.module_instance_id,
            aim_direction: self.aim.get(),
            target: None,
            auto_acquire: self.auto_acquire,
            enabled: self.enabled,
            triggered: self.triggered,
            charge: self.charge.get(),
            cooldown_remaining: self.cooldown_remaining.get(),
            ammo: self.ammo,
            reload_progress: self.reload_progress.get(),
            // Chosen again in the next step.
            auto_target: None,
            mining_buffer: self.mining_buffer.get(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveNpcModuleSnapshot {
    pub installed_index: u32,
    pub instance_id: u64,
    pub definition_id: String,
    pub slot_kind: String,
    pub slot_ordinal: u32,
    pub hull: F32Bits,
    pub active: bool,
    pub stowed_hardpoint: Option<InactiveHardpointSnapshot>,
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
    /// Index in `DockKind::ALL` of the station it supplies.
    pub deliver: Option<u32>,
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
            deliver: miner.deliver.map(dock_index),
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
            // Checked when it was read.
            deliver: self.deliver.and_then(|index| dock_kind(index).ok()),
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
    pub propulsion_supply_ratio: F32Bits,
    pub last_propulsion_demand: F32Bits,
    pub energy_stored: F32Bits,
    pub energy_capacity: F32Bits,
    pub energy_rate: F32Bits,
    pub cargo_volume_capacity: F32Bits,
    pub cargo_mass_capacity: F32Bits,
    pub cargo_stacks: Vec<InactiveCargoStackSnapshot>,
    pub modules_next_instance_id: u64,
    pub installed_modules: Vec<InactiveNpcModuleSnapshot>,
    pub stowed_modules: Vec<InactiveNpcModuleSnapshot>,
    pub hardpoints: Vec<InactiveHardpointSnapshot>,
    pub trader: Option<InactiveTraderSnapshot>,
    pub miner: Option<InactiveMinerSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InactiveSectorSnapshot {
    pub numeric_sector_id: u32,
    pub is_planet_sector: bool,
    pub tick: u64,
    pub stations: Vec<InactiveStationSnapshot>,
    pub npcs: Vec<InactiveNpcSnapshot>,
    pub asteroids: Vec<InactiveAsteroidSnapshot>,
}

impl InactiveSectorSnapshot {
    /// See [`crate::snapshot::M2Snapshot::fill_missing_hardpoints`].
    pub(crate) fn fill_missing_hardpoints(&mut self) -> Result<()> {
        for npc in &mut self.npcs {
            let class = crate::codec::ship_class(&npc.class_id)?;
            let saved = npc.hardpoints.len();
            for (ordinal, definition) in class.hardpoint_definitions.iter().enumerate().skip(saved)
            {
                npc.hardpoints
                    .push(InactiveHardpointSnapshot::capture(&HardpointInstance::new(
                        ordinal, definition,
                    )));
            }
        }
        Ok(())
    }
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

fn capture_stack_slice(stacks: &[CargoStack]) -> Vec<InactiveCargoStackSnapshot> {
    stacks
        .iter()
        .map(|s| InactiveCargoStackSnapshot {
            cargo_id: s.class.id.to_string(),
            quantity: F32Bits::new(s.quantity),
        })
        .collect()
}

fn capture_stacks(cargo: &CargoHold) -> Vec<InactiveCargoStackSnapshot> {
    capture_stack_slice(&cargo.stacks)
}

fn capture_npc_module(
    module: &ModuleInstance,
    installed_index: usize,
    stowed_hardpoint: Option<&HardpointInstance>,
) -> InactiveNpcModuleSnapshot {
    let (slot_kind, slot_ordinal) = match module.slot {
        ModuleSlot::Internal(idx) => ("internal".to_string(), idx as u32),
        ModuleSlot::Hardpoint(idx) => ("hardpoint".to_string(), idx as u32),
    };
    InactiveNpcModuleSnapshot {
        installed_index: installed_index as u32,
        instance_id: module.instance_id,
        definition_id: module.definition.id.to_string(),
        slot_kind,
        slot_ordinal,
        hull: F32Bits::new(module.hull),
        active: module.active,
        stowed_hardpoint: stowed_hardpoint.map(InactiveHardpointSnapshot::capture),
    }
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
            is_planet_sector: sector.is_planet_sector,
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
                    buffer_volume: F32Bits::new(st.buffer_capacity.volume),
                    buffer_mass: F32Bits::new(st.buffer_capacity.mass),
                    permissions_allow_load: st.inventory.permissions.allow_load,
                    permissions_allow_unload: st.inventory.permissions.allow_unload,
                    permissions_allowed_classes: st
                        .inventory
                        .permissions
                        .allowed_classes
                        .iter()
                        .map(|id| (*id).to_string())
                        .collect(),
                    offered_classes: st
                        .trade
                        .offered_classes
                        .iter()
                        .map(|c| c.id.to_string())
                        .collect(),
                    modules_next_instance_id: st.modules.next_instance_id(),
                    modules: st
                        .modules
                        .modules
                        .iter()
                        .map(|m| InactiveStationModuleSnapshot {
                            instance_id: m.instance_id,
                            definition_id: m.definition.id.to_string(),
                            hull: F32Bits::new(m.hull),
                            active: m.active,
                            repair_enabled: m.repair.enabled,
                            prod_recipe_id: m.production.recipe.map(|r| r.id.to_string()),
                            prod_running: m.production.running,
                            prod_enabled: m.production.enabled,
                            prod_progress_seconds: F32Bits::new(m.production.progress_seconds),
                            prod_energy_invested: F32Bits::new(m.production.energy_invested),
                            prod_completed: m.production.completed,
                            prod_pending_reported: m.production.pending_reported,
                            reserved_inputs: capture_stack_slice(&m.production.reserved_inputs),
                            pending_outputs: capture_stack_slice(&m.production.pending_outputs),
                        })
                        .collect(),
                    defense: InactiveStationDefenseSnapshot {
                        enabled: st.defense.enabled,
                        auto_acquire: st.defense.auto_acquire,
                        aim: Vec3Bits::new(st.defense.aim_direction),
                        definition_index: st.defense.definition_index as u32,
                        energy_demand: F32Bits::new(st.defense.energy_demand),
                        triggered: st.defense.triggered,
                        charge: F32Bits::new(st.defense.charge),
                        cooldown_remaining: F32Bits::new(st.defense.cooldown_remaining),
                        ammo: st.defense.ammo,
                        module_instance_id: st.defense.module_instance_id,
                        definition_id: st.defense.definition.map(|d| d.id.to_string()),
                    },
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
                    propulsion_supply_ratio: F32Bits::new(npc.state.propulsion_supply_ratio),
                    last_propulsion_demand: F32Bits::new(npc.state.last_propulsion_demand),
                    energy_stored: F32Bits::new(npc.energy.stored),
                    energy_capacity: F32Bits::new(npc.energy.capacity),
                    energy_rate: F32Bits::new(npc.energy.generation_rate),
                    cargo_volume_capacity: F32Bits::new(npc.cargo.volume_capacity),
                    cargo_mass_capacity: F32Bits::new(npc.cargo.mass_capacity),
                    cargo_stacks: capture_stacks(&npc.cargo),
                    modules_next_instance_id: npc.modules.next_instance_id(),
                    installed_modules: npc
                        .modules
                        .modules
                        .iter()
                        .enumerate()
                        .map(|(idx, m)| capture_npc_module(m, idx, None))
                        .collect(),
                    stowed_modules: npc
                        .modules
                        .stowed_modules
                        .iter()
                        .map(|s| {
                            capture_npc_module(&s.module, s.installed_index, s.hardpoint.as_ref())
                        })
                        .collect(),
                    hardpoints: npc
                        .modules
                        .hardpoints
                        .iter()
                        .map(InactiveHardpointSnapshot::capture)
                        .collect(),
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

fn restore_stack_vec(stacks: &[InactiveCargoStackSnapshot]) -> Result<Vec<CargoStack>> {
    let mut out = Vec::with_capacity(stacks.len());
    for stack in stacks {
        let class = cargo_class(&stack.cargo_id)?;
        out.push(CargoStack::new(class, stack.quantity.get()));
    }
    Ok(out)
}

fn restore_cargo(
    volume_capacity: F32Bits,
    mass_capacity: F32Bits,
    stacks: &[InactiveCargoStackSnapshot],
) -> Result<CargoHold> {
    Ok(CargoHold {
        stacks: restore_stack_vec(stacks)?,
        volume_capacity: volume_capacity.get(),
        mass_capacity: mass_capacity.get(),
    })
}

fn restore_module_slot(slot_kind: &str, slot_ordinal: u32) -> Result<ModuleSlot> {
    match slot_kind {
        "internal" => Ok(ModuleSlot::Internal(slot_ordinal as usize)),
        "hardpoint" => Ok(ModuleSlot::Hardpoint(slot_ordinal as usize)),
        other => Err(PersistenceError::InvalidState(format!(
            "unknown inactive NPC module slot_kind {other}"
        ))),
    }
}

pub(crate) fn restore_inactive_sectors(
    snapshots: &[InactiveSectorSnapshot],
    old_rules: bool,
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
            let mut allowed_classes = Vec::with_capacity(st.permissions_allowed_classes.len());
            for id in &st.permissions_allowed_classes {
                allowed_classes.push(cargo_class(id)?.id);
            }
            let mut offered_classes = Vec::with_capacity(st.offered_classes.len());
            for id in &st.offered_classes {
                offered_classes.push(cargo_class(id)?);
            }
            let mut restored_modules = Vec::with_capacity(st.modules.len());
            for m in &st.modules {
                let definition = module_definition(&m.definition_id)?;
                let prod_recipe = match &m.prod_recipe_id {
                    Some(id) => Some(recipe(id)?),
                    None => None,
                };
                restored_modules.push(StationModuleInstance {
                    instance_id: m.instance_id,
                    definition,
                    hull: m.hull.get(),
                    active: m.active,
                    repair: RepairRuntime {
                        enabled: m.repair_enabled,
                        target: None,
                    },
                    production: ProductionRuntime {
                        recipe: prod_recipe,
                        running: m.prod_running,
                        enabled: m.prod_enabled,
                        progress_seconds: m.prod_progress_seconds.get(),
                        energy_invested: m.prod_energy_invested.get(),
                        reserved_inputs: restore_stack_vec(&m.reserved_inputs)?,
                        pending_outputs: restore_stack_vec(&m.pending_outputs)?,
                        completed: m.prod_completed,
                        pending_reported: m.prod_pending_reported,
                    },
                });
            }
            let modules = StationModuleInventory::from_runtime_parts(
                restored_modules,
                st.modules_next_instance_id,
            )
            .map_err(|e| PersistenceError::InvalidState(format!("{e:?}")))?;
            let defense_def = match &st.defense.definition_id {
                Some(id) => Some(hardpoint_definition(id)?),
                None => None,
            };
            let defense = StationDefense {
                enabled: st.defense.enabled,
                auto_acquire: st.defense.auto_acquire,
                target: None,
                aim_direction: st.defense.aim.get(),
                definition_index: st.defense.definition_index as usize,
                energy_demand: st.defense.energy_demand.get(),
                triggered: st.defense.triggered,
                charge: st.defense.charge.get(),
                cooldown_remaining: st.defense.cooldown_remaining.get(),
                ammo: st.defense.ammo,
                module_instance_id: st.defense.module_instance_id,
                definition: defense_def,
            };
            let (mut hull, mut hull_max) = (st.hull.get(), st.hull_max.get());
            let mut rate = st.energy_rate.get();
            if old_rules {
                (hull, hull_max) = crate::revision::station_hull(hull, hull_max);
                rate = crate::revision::station_production(rate);
            }
            let mut energy = EnergyState::full(st.energy_capacity.get(), rate);
            energy.stored = st.energy_stored.get();
            stations.push(StoredStation {
                color_id: st.color_id as usize,
                position: st.position.get(),
                docking_radius: st.docking_radius.get(),
                inventory: StationInventory {
                    cargo,
                    permissions: StationPermissions {
                        allow_load: st.permissions_allow_load,
                        allow_unload: st.permissions_allow_unload,
                        allowed_classes,
                    },
                },
                buffer_capacity: StationBufferCapacity {
                    volume: st.buffer_volume.get(),
                    mass: st.buffer_mass.get(),
                },
                modules,
                defense,
                trade: StationTrade { offered_classes },
                hull: StationHull { hull, hull_max },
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
            let mut installed = Vec::with_capacity(npc.installed_modules.len());
            for m in &npc.installed_modules {
                installed.push(ModuleInstance {
                    instance_id: m.instance_id,
                    definition: module_definition(&m.definition_id)?,
                    slot: restore_module_slot(&m.slot_kind, m.slot_ordinal)?,
                    hull: m.hull.get(),
                    active: m.active,
                });
            }
            let mut stowed = Vec::with_capacity(npc.stowed_modules.len());
            for s in &npc.stowed_modules {
                stowed.push(StowedModule {
                    module: ModuleInstance {
                        instance_id: s.instance_id,
                        definition: module_definition(&s.definition_id)?,
                        slot: restore_module_slot(&s.slot_kind, s.slot_ordinal)?,
                        hull: s.hull.get(),
                        active: s.active,
                    },
                    hardpoint: s
                        .stowed_hardpoint
                        .as_ref()
                        .map(InactiveHardpointSnapshot::restore),
                    installed_index: s.installed_index as usize,
                });
            }
            let mut hardpoints = npc
                .hardpoints
                .iter()
                .map(InactiveHardpointSnapshot::restore)
                .collect::<Vec<_>>();
            let old = old_rules.then(|| crate::revision::OldShip::new(class, &installed));
            if old_rules {
                installed
                    .iter_mut()
                    .chain(stowed.iter_mut().map(|stowed| &mut stowed.module))
                    .for_each(crate::revision::clamp_module_hull);
                ModuleInventory::retire_oversized_weapons(
                    class,
                    &mut installed,
                    &mut stowed,
                    &mut hardpoints,
                );
            }
            let modules = ModuleInventory::from_runtime_parts(
                class,
                installed,
                stowed,
                hardpoints,
                npc.modules_next_instance_id,
            )
            .map_err(|e| PersistenceError::InvalidState(format!("{e:?}")))?;
            let mut state = ShipState::new(class, &modules, &cargo);
            state.hull = npc.hull.get();
            state.propulsion_supply_ratio = npc.propulsion_supply_ratio.get();
            state.last_propulsion_demand = npc.last_propulsion_demand.get();
            let mut rate = npc.energy_rate.get();
            if let Some(old) = old {
                state.hull = old.hull(state.hull, state.hull_max);
                rate = navpoint_simulation::derive_ship_state(class, &modules, &cargo)
                    .energy_production;
            }
            let mut energy = EnergyState::full(npc.energy_capacity.get(), rate);
            energy.stored = npc.energy_stored.get();
            let trader = match npc.trader.as_ref() {
                Some(t) => {
                    let cargo_id = cargo_class(&t.cargo_id)?.id;
                    let phase = match t.phase {
                        0 => NpcTradePhase::GoToBuyStation,
                        1 => NpcTradePhase::GoToOutboundGate,
                        2 => NpcTradePhase::GoToSellStation,
                        _ => NpcTradePhase::GoToReturnGate,
                    };
                    Some(NpcTrader {
                        home_sector: t.home_sector,
                        sell_sector: t.sell_sector,
                        cargo_id,
                        quantity: t.quantity.get(),
                        phase,
                        arrival_radius: t.arrival_radius.get(),
                        speed: t.speed.get(),
                    })
                }
                None => None,
            };
            npcs.push(StoredNpc {
                // Restored by `fleet_orders`.
                fleet: None,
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
                random_nav: None,
                state,
                shield: navpoint_simulation::ShieldState::full(class.shield),
                modules,
                cargo,
                containers: Vec::new(),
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
                is_planet_sector: sector.is_planet_sector,
                tick: sector.tick,
                stations,
                npcs,
                asteroids,
            },
        );
    }
    Ok(store)
}

/// Reload and mining progress of the NPC mounts, beside the versioned
/// migration so that older saves stay loadable.  Mounts without progress have
/// no row.
pub(crate) const CREATE_PROGRESS_TABLE: &str =
    "CREATE TABLE IF NOT EXISTS inactive_hardpoint_progress (
    save_id TEXT NOT NULL,
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    stowed INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    reload_progress INTEGER NOT NULL,
    mining_buffer INTEGER NOT NULL,
    PRIMARY KEY(save_id, numeric_sector_id, npc_ordinal, stowed, ordinal)
);";

/// Where a stored mount stands: sector, NPC, stowed or installed, ordinal.
type ProgressKey<'a> = (&'a str, i64, i64, bool, i64);

fn write_progress(
    connection: &Connection,
    (save_id, sector_id, npc_ord, stowed, ordinal): ProgressKey<'_>,
    hardpoint: &InactiveHardpointSnapshot,
) -> Result<()> {
    if (hardpoint.reload_progress, hardpoint.mining_buffer) == Default::default() {
        return Ok(());
    }
    connection.execute(
        "INSERT INTO inactive_hardpoint_progress(save_id, numeric_sector_id, npc_ordinal, stowed, ordinal, reload_progress, mining_buffer) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            save_id,
            sector_id,
            npc_ord,
            stowed,
            ordinal,
            hardpoint.reload_progress.0,
            hardpoint.mining_buffer.0
        ],
    )?;
    Ok(())
}

fn read_progress(
    connection: &Connection,
    (save_id, sector_id, npc_ord, stowed, ordinal): ProgressKey<'_>,
    hardpoint: &mut InactiveHardpointSnapshot,
) -> Result<()> {
    let found = connection
        .query_row(
            "SELECT reload_progress, mining_buffer FROM inactive_hardpoint_progress WHERE save_id = ?1 AND numeric_sector_id = ?2 AND npc_ordinal = ?3 AND stowed = ?4 AND ordinal = ?5",
            rusqlite::params![save_id, sector_id, npc_ord, stowed, ordinal],
            |row| Ok((F32Bits(row.get(0)?), F32Bits(row.get(1)?))),
        )
        .optional()?;
    if let Some((reload_progress, mining_buffer)) = found {
        hardpoint.reload_progress = reload_progress;
        hardpoint.mining_buffer = mining_buffer;
    }
    Ok(())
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

fn read_u32(row: &Row<'_>, col: &str) -> Result<u32> {
    let value: i64 = row.get(col)?;
    u32::try_from(value)
        .map_err(|_| PersistenceError::InvalidState(format!("column {col} out of u32 range")))
}

fn read_opt_u32(row: &Row<'_>, col: &str) -> Result<Option<u32>> {
    let value: Option<i64> = row.get(col)?;
    match value {
        Some(v) => u32::try_from(v)
            .map(Some)
            .map_err(|_| PersistenceError::InvalidState(format!("column {col} out of u32 range"))),
        None => Ok(None),
    }
}

fn read_opt_u64(row: &Row<'_>, col: &str) -> Result<Option<u64>> {
    let value: Option<i64> = row.get(col)?;
    match value {
        Some(v) => i64_to_u64(v, col).map(Some),
        None => Ok(None),
    }
}

pub(crate) const CREATE_DELIVERY_TABLES: &str = "CREATE TABLE IF NOT EXISTS miner_delivery (
    entity_id TEXT PRIMARY KEY,
    station INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS inactive_miner_delivery (
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    station INTEGER NOT NULL,
    PRIMARY KEY(numeric_sector_id, npc_ordinal)
);";

pub(crate) fn clear_inactive_sectors(connection: &Connection) -> Result<()> {
    for table in [
        "npc_miner_state",
        "miner_delivery",
        "inactive_miner_delivery",
        "sector_asteroids",
        "inactive_sector_station_module_cargo",
        "inactive_sector_station_modules",
        "inactive_sector_npc_hardpoints",
        "inactive_hardpoint_progress",
        "inactive_sector_npc_modules",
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
    // A table of its own, so the miner tables of older saves stay as they are.
    if let Some(station) = miner.deliver {
        connection.execute(
            "INSERT INTO miner_delivery(entity_id, station) VALUES (?1, ?2)",
            rusqlite::params![entity_id, station],
        )?;
    }
    Ok(())
}

/// The station a miner supplies, if the query has a row.
fn read_delivery(
    connection: &Connection,
    query: &str,
    params: impl rusqlite::Params,
) -> Result<Option<u32>> {
    let station = connection
        .query_row(query, params, |row| row.get::<_, u32>(0))
        .optional()?;
    if let Some(index) = station
        && dock_kind(index)?.spec().terminal.is_none()
    {
        return Err(PersistenceError::InvalidState(
            "a miner supplies a station without stock".to_string(),
        ));
    }
    Ok(station)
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
        deliver: read_delivery(
            connection,
            "SELECT station FROM miner_delivery WHERE entity_id = ?1",
            rusqlite::params![entity_id],
        )?,
    }))
}

fn write_station_module_cargo(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    station_ord: i64,
    module_ord: i64,
    stack_kind: &str,
    stacks: &[InactiveCargoStackSnapshot],
) -> Result<()> {
    for (s_ord, stack) in stacks.iter().enumerate() {
        connection.execute(
            "INSERT INTO inactive_sector_station_module_cargo(save_id, numeric_sector_id, station_ordinal, module_ordinal, stack_kind, stack_ordinal, cargo_id, quantity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                save_id,
                sector_id,
                station_ord,
                module_ord,
                stack_kind,
                usize_to_i64(s_ord, "station module cargo stack_ordinal")?,
                stack.cargo_id,
                blob(stack.quantity),
            ],
        )?;
    }
    Ok(())
}

fn read_station_module_cargo(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    station_ord: i64,
    module_ord: i64,
    stack_kind: &str,
) -> Result<Vec<InactiveCargoStackSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT cargo_id, quantity FROM inactive_sector_station_module_cargo WHERE save_id = ?1 AND numeric_sector_id = ?2 AND station_ordinal = ?3 AND module_ordinal = ?4 AND stack_kind = ?5 ORDER BY stack_ordinal",
    )?;
    let rows = stmt
        .query_map(
            rusqlite::params![save_id, sector_id, station_ord, module_ord, stack_kind],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?)),
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut out = Vec::with_capacity(rows.len());
    for (cargo_id, bytes) in rows {
        if bytes.len() != 4 {
            return Err(PersistenceError::InvalidState(
                "station module cargo quantity expected 4-byte f32 blob".to_string(),
            ));
        }
        out.push(InactiveCargoStackSnapshot {
            cargo_id,
            quantity: F32Bits(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        });
    }
    Ok(out)
}

fn write_npc_module(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    npc_ord: i64,
    is_stowed: i64,
    module_ord: i64,
    m: &InactiveNpcModuleSnapshot,
) -> Result<()> {
    let hp = m.stowed_hardpoint.as_ref();
    let hp_mod_id = match hp.and_then(|h| h.module_instance_id) {
        Some(id) => Some(u64_to_i64(id, "stowed hp_module_instance_id")?),
        None => None,
    };
    connection.execute(
        "INSERT INTO inactive_sector_npc_modules(save_id, numeric_sector_id, npc_ordinal, is_stowed, module_ordinal, installed_index, instance_id, definition_id, slot_kind, slot_ordinal, hull, active, hp_definition_index, hp_module_instance_id, hp_aim_x, hp_aim_y, hp_aim_z, hp_auto_acquire, hp_enabled, hp_triggered, hp_charge, hp_cooldown_remaining, hp_ammo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)",
        rusqlite::params![
            save_id,
            sector_id,
            npc_ord,
            is_stowed,
            module_ord,
            i64::from(m.installed_index),
            u64_to_i64(m.instance_id, "inactive npc module instance_id")?,
            m.definition_id.as_str(),
            m.slot_kind.as_str(),
            i64::from(m.slot_ordinal),
            blob(m.hull),
            i64::from(m.active),
            hp.map(|h| i64::from(h.definition_index)),
            hp_mod_id,
            hp.map(|h| blob(h.aim.x)),
            hp.map(|h| blob(h.aim.y)),
            hp.map(|h| blob(h.aim.z)),
            hp.map(|h| i64::from(h.auto_acquire)),
            hp.map(|h| i64::from(h.enabled)),
            hp.map(|h| i64::from(h.triggered)),
            hp.map(|h| blob(h.charge)),
            hp.map(|h| blob(h.cooldown_remaining)),
            hp.map(|h| i64::from(h.ammo)),
        ],
    )?;
    if let Some(hp) = hp {
        write_progress(
            connection,
            (save_id, sector_id, npc_ord, true, module_ord),
            hp,
        )?;
    }
    Ok(())
}

fn read_npc_modules(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    npc_ord: i64,
    is_stowed: i64,
) -> Result<Vec<InactiveNpcModuleSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT installed_index, instance_id, definition_id, slot_kind, slot_ordinal, hull, active, hp_definition_index, hp_module_instance_id, hp_aim_x, hp_aim_y, hp_aim_z, hp_auto_acquire, hp_enabled, hp_triggered, hp_charge, hp_cooldown_remaining, hp_ammo FROM inactive_sector_npc_modules WHERE save_id = ?1 AND numeric_sector_id = ?2 AND npc_ordinal = ?3 AND is_stowed = ?4 ORDER BY module_ordinal",
    )?;
    let mut rows = stmt.query(rusqlite::params![save_id, sector_id, npc_ord, is_stowed])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let hp_def_idx = read_opt_u32(row, "hp_definition_index")?;
        let mut stowed_hardpoint = if let Some(def_idx) = hp_def_idx {
            Some(InactiveHardpointSnapshot {
                definition_index: def_idx,
                module_instance_id: read_opt_u64(row, "hp_module_instance_id")?,
                aim: Vec3Bits {
                    x: read_opt_bits(row, "hp_aim_x")?.ok_or_else(|| {
                        PersistenceError::InvalidState("missing hp_aim_x".to_string())
                    })?,
                    y: read_opt_bits(row, "hp_aim_y")?.ok_or_else(|| {
                        PersistenceError::InvalidState("missing hp_aim_y".to_string())
                    })?,
                    z: read_opt_bits(row, "hp_aim_z")?.ok_or_else(|| {
                        PersistenceError::InvalidState("missing hp_aim_z".to_string())
                    })?,
                },
                auto_acquire: row.get::<_, Option<i64>>("hp_auto_acquire")?.unwrap_or(0) != 0,
                enabled: row.get::<_, Option<i64>>("hp_enabled")?.unwrap_or(0) != 0,
                triggered: row.get::<_, Option<i64>>("hp_triggered")?.unwrap_or(0) != 0,
                charge: read_opt_bits(row, "hp_charge")?.ok_or_else(|| {
                    PersistenceError::InvalidState("missing hp_charge".to_string())
                })?,
                cooldown_remaining: read_opt_bits(row, "hp_cooldown_remaining")?.ok_or_else(
                    || PersistenceError::InvalidState("missing hp_cooldown_remaining".to_string()),
                )?,
                ammo: read_opt_u32(row, "hp_ammo")?
                    .ok_or_else(|| PersistenceError::InvalidState("missing hp_ammo".to_string()))?,
                reload_progress: F32Bits::default(),
                mining_buffer: F32Bits::default(),
            })
        } else {
            None
        };
        if let Some(hardpoint) = &mut stowed_hardpoint {
            // Modules are written and read in the same order.
            let ordinal = out.len() as i64;
            read_progress(
                connection,
                (save_id, sector_id, npc_ord, true, ordinal),
                hardpoint,
            )?;
        }
        out.push(InactiveNpcModuleSnapshot {
            installed_index: read_u32(row, "installed_index")?,
            instance_id: i64_to_u64(row.get("instance_id")?, "inactive npc module instance_id")?,
            definition_id: row.get("definition_id")?,
            slot_kind: row.get("slot_kind")?,
            slot_ordinal: read_u32(row, "slot_ordinal")?,
            hull: read_bits(row, "hull")?,
            active: row.get::<_, i64>("active")? != 0,
            stowed_hardpoint,
        });
    }
    Ok(out)
}

fn read_npc_hardpoints(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    npc_ord: i64,
) -> Result<Vec<InactiveHardpointSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT definition_index, module_instance_id, aim_x, aim_y, aim_z, auto_acquire, enabled, triggered, charge, cooldown_remaining, ammo FROM inactive_sector_npc_hardpoints WHERE save_id = ?1 AND numeric_sector_id = ?2 AND npc_ordinal = ?3 ORDER BY hardpoint_ordinal",
    )?;
    let mut rows = stmt.query(rusqlite::params![save_id, sector_id, npc_ord])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push(InactiveHardpointSnapshot {
            definition_index: read_u32(row, "definition_index")?,
            module_instance_id: read_opt_u64(row, "module_instance_id")?,
            aim: Vec3Bits {
                x: read_bits(row, "aim_x")?,
                y: read_bits(row, "aim_y")?,
                z: read_bits(row, "aim_z")?,
            },
            auto_acquire: row.get::<_, i64>("auto_acquire")? != 0,
            enabled: row.get::<_, i64>("enabled")? != 0,
            triggered: row.get::<_, i64>("triggered")? != 0,
            charge: read_bits(row, "charge")?,
            cooldown_remaining: read_bits(row, "cooldown_remaining")?,
            ammo: read_u32(row, "ammo")?,
            reload_progress: F32Bits::default(),
            mining_buffer: F32Bits::default(),
        });
    }
    for (ordinal, hardpoint) in out.iter_mut().enumerate() {
        read_progress(
            connection,
            (save_id, sector_id, npc_ord, false, ordinal as i64),
            hardpoint,
        )?;
    }
    Ok(out)
}

fn read_station_modules(
    connection: &Connection,
    save_id: &str,
    sector_id: i64,
    station_ord: i64,
) -> Result<Vec<InactiveStationModuleSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT module_ordinal, instance_id, definition_id, hull, active, repair_enabled, prod_recipe_id, prod_running, prod_enabled, prod_progress_seconds, prod_energy_invested, prod_completed, prod_pending_reported FROM inactive_sector_station_modules WHERE save_id = ?1 AND numeric_sector_id = ?2 AND station_ordinal = ?3 ORDER BY module_ordinal",
    )?;
    let mut rows = stmt.query(rusqlite::params![save_id, sector_id, station_ord])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let mod_ord: i64 = row.get("module_ordinal")?;
        let reserved_inputs = read_station_module_cargo(
            connection,
            save_id,
            sector_id,
            station_ord,
            mod_ord,
            "reserved_input",
        )?;
        let pending_outputs = read_station_module_cargo(
            connection,
            save_id,
            sector_id,
            station_ord,
            mod_ord,
            "pending_output",
        )?;
        out.push(InactiveStationModuleSnapshot {
            instance_id: i64_to_u64(row.get("instance_id")?, "station module instance_id")?,
            definition_id: row.get("definition_id")?,
            hull: read_bits(row, "hull")?,
            active: row.get::<_, i64>("active")? != 0,
            repair_enabled: row.get::<_, i64>("repair_enabled")? != 0,
            prod_recipe_id: row.get("prod_recipe_id")?,
            prod_running: row.get::<_, i64>("prod_running")? != 0,
            prod_enabled: row.get::<_, i64>("prod_enabled")? != 0,
            prod_progress_seconds: read_bits(row, "prod_progress_seconds")?,
            prod_energy_invested: read_bits(row, "prod_energy_invested")?,
            prod_completed: row.get::<_, i64>("prod_completed")? != 0,
            prod_pending_reported: row.get::<_, i64>("prod_pending_reported")? != 0,
            reserved_inputs,
            pending_outputs,
        });
    }
    Ok(out)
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
            "INSERT INTO inactive_sector_state(save_id, numeric_sector_id, is_planet_sector, tick) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                save_id,
                sector_id_i64,
                i64::from(sector.is_planet_sector),
                tick_i64
            ],
        )?;
        for (ord, st) in sector.stations.iter().enumerate() {
            let ord_i64 = usize_to_i64(ord, "inactive station_ordinal")?;
            let allowed_blob =
                encode_strings(st.permissions_allowed_classes.iter().map(String::as_str));
            let offered_blob = encode_strings(st.offered_classes.iter().map(String::as_str));
            let def_mod_id = match st.defense.module_instance_id {
                Some(id) => Some(u64_to_i64(id, "inactive defense_module_instance_id")?),
                None => None,
            };
            connection.execute(
                "INSERT INTO inactive_sector_stations(save_id, numeric_sector_id, station_ordinal, color_id, pos_x, pos_y, pos_z, docking_radius, hull, hull_max, energy_stored, energy_capacity, energy_rate, cargo_volume_capacity, cargo_mass_capacity, buffer_volume, buffer_mass, permissions_allow_load, permissions_allow_unload, permissions_allowed_classes, offered_classes, modules_next_instance_id, defense_enabled, defense_auto_acquire, defense_aim_x, defense_aim_y, defense_aim_z, defense_definition_index, defense_energy_demand, defense_triggered, defense_charge, defense_cooldown_remaining, defense_ammo, defense_module_instance_id, defense_definition_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35)",
                rusqlite::params![
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    u64_to_i64(st.color_id, "inactive station color_id")?,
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
                    blob(st.buffer_volume),
                    blob(st.buffer_mass),
                    i64::from(st.permissions_allow_load),
                    i64::from(st.permissions_allow_unload),
                    allowed_blob,
                    offered_blob,
                    u64_to_i64(st.modules_next_instance_id, "inactive station modules_next_instance_id")?,
                    i64::from(st.defense.enabled),
                    i64::from(st.defense.auto_acquire),
                    blob(st.defense.aim.x),
                    blob(st.defense.aim.y),
                    blob(st.defense.aim.z),
                    i64::from(st.defense.definition_index),
                    blob(st.defense.energy_demand),
                    i64::from(st.defense.triggered),
                    blob(st.defense.charge),
                    blob(st.defense.cooldown_remaining),
                    i64::from(st.defense.ammo),
                    def_mod_id,
                    st.defense.definition_id.as_deref(),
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
            for (m_ord, m) in st.modules.iter().enumerate() {
                let m_ord_i64 = usize_to_i64(m_ord, "inactive station module_ordinal")?;
                connection.execute(
                    "INSERT INTO inactive_sector_station_modules(save_id, numeric_sector_id, station_ordinal, module_ordinal, instance_id, definition_id, hull, active, repair_enabled, prod_recipe_id, prod_running, prod_enabled, prod_progress_seconds, prod_energy_invested, prod_completed, prod_pending_reported) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                    rusqlite::params![
                        save_id,
                        sector_id_i64,
                        ord_i64,
                        m_ord_i64,
                        u64_to_i64(m.instance_id, "inactive station module instance_id")?,
                        m.definition_id.as_str(),
                        blob(m.hull),
                        i64::from(m.active),
                        i64::from(m.repair_enabled),
                        m.prod_recipe_id.as_deref(),
                        i64::from(m.prod_running),
                        i64::from(m.prod_enabled),
                        blob(m.prod_progress_seconds),
                        blob(m.prod_energy_invested),
                        i64::from(m.prod_completed),
                        i64::from(m.prod_pending_reported),
                    ],
                )?;
                write_station_module_cargo(
                    connection,
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    m_ord_i64,
                    "reserved_input",
                    &m.reserved_inputs,
                )?;
                write_station_module_cargo(
                    connection,
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    m_ord_i64,
                    "pending_output",
                    &m.pending_outputs,
                )?;
            }
        }
        for (ord, npc) in sector.npcs.iter().enumerate() {
            let ord_i64 = usize_to_i64(ord, "inactive npc_ordinal")?;
            let t = npc.trader.as_ref();
            let m = npc.miner.as_ref();
            connection.execute(
                "INSERT INTO inactive_sector_npcs(save_id, numeric_sector_id, npc_ordinal, class_id, pos_x, pos_y, pos_z, vel_x, vel_y, vel_z, yaw, pitch, active, wp0_x, wp0_y, wp0_z, wp1_x, wp1_y, wp1_z, target_index, arrival_radius, hull, propulsion_supply_ratio, last_propulsion_demand, energy_stored, energy_capacity, energy_rate, cargo_volume_capacity, cargo_mass_capacity, modules_next_instance_id, trader_home_sector, trader_sell_sector, trader_cargo_id, trader_quantity, trader_phase, trader_arrival_radius, trader_speed, miner_home_sector, miner_sell_sector, miner_asteroid_id, miner_phase, miner_mining_range, miner_standoff_distance, miner_arrival_radius, miner_speed, miner_full_threshold, miner_charge_seconds, miner_pulse_seconds, miner_yield_per_pulse, miner_ore_buffer) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39, ?40, ?41, ?42, ?43, ?44, ?45, ?46, ?47, ?48, ?49, ?50)",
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
                    blob(npc.propulsion_supply_ratio),
                    blob(npc.last_propulsion_demand),
                    blob(npc.energy_stored),
                    blob(npc.energy_capacity),
                    blob(npc.energy_rate),
                    blob(npc.cargo_volume_capacity),
                    blob(npc.cargo_mass_capacity),
                    u64_to_i64(npc.modules_next_instance_id, "inactive npc modules_next_instance_id")?,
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
            if let Some(station) = m.and_then(|mi| mi.deliver) {
                connection.execute(
                    "INSERT INTO inactive_miner_delivery(numeric_sector_id, npc_ordinal, station) VALUES (?1, ?2, ?3)",
                    rusqlite::params![sector_id_i64, ord_i64, station],
                )?;
            }
            write_cargo_stacks(
                connection,
                save_id,
                sector_id_i64,
                "npc",
                ord_i64,
                &npc.cargo_stacks,
            )?;
            for (m_ord, module) in npc.installed_modules.iter().enumerate() {
                write_npc_module(
                    connection,
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    0,
                    usize_to_i64(m_ord, "inactive npc installed module_ordinal")?,
                    module,
                )?;
            }
            for (m_ord, module) in npc.stowed_modules.iter().enumerate() {
                write_npc_module(
                    connection,
                    save_id,
                    sector_id_i64,
                    ord_i64,
                    1,
                    usize_to_i64(m_ord, "inactive npc stowed module_ordinal")?,
                    module,
                )?;
            }
            for (h_ord, hp) in npc.hardpoints.iter().enumerate() {
                let hp_mod_id = match hp.module_instance_id {
                    Some(id) => Some(u64_to_i64(id, "inactive npc hp module_instance_id")?),
                    None => None,
                };
                connection.execute(
                    "INSERT INTO inactive_sector_npc_hardpoints(save_id, numeric_sector_id, npc_ordinal, hardpoint_ordinal, definition_index, module_instance_id, aim_x, aim_y, aim_z, auto_acquire, enabled, triggered, charge, cooldown_remaining, ammo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                    rusqlite::params![
                        save_id,
                        sector_id_i64,
                        ord_i64,
                        usize_to_i64(h_ord, "inactive npc hardpoint_ordinal")?,
                        i64::from(hp.definition_index),
                        hp_mod_id,
                        blob(hp.aim.x),
                        blob(hp.aim.y),
                        blob(hp.aim.z),
                        i64::from(hp.auto_acquire),
                        i64::from(hp.enabled),
                        i64::from(hp.triggered),
                        blob(hp.charge),
                        blob(hp.cooldown_remaining),
                        i64::from(hp.ammo),
                    ],
                )?;
                write_progress(
                    connection,
                    (
                        save_id,
                        sector_id_i64,
                        ord_i64,
                        false,
                        usize_to_i64(h_ord, "inactive npc hardpoint_ordinal")?,
                    ),
                    hp,
                )?;
            }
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

fn read_station_row(
    connection: &Connection,
    save_id: &str,
    sector_id_i64: i64,
    row: &Row<'_>,
) -> Result<InactiveStationSnapshot> {
    let ord: i64 = row.get("station_ordinal")?;
    let allowed_blob: Vec<u8> = row.get("permissions_allowed_classes")?;
    let offered_blob: Vec<u8> = row.get("offered_classes")?;
    let cargo_stacks = read_cargo_stacks(connection, save_id, sector_id_i64, "station", ord)?;
    let modules = read_station_modules(connection, save_id, sector_id_i64, ord)?;
    Ok(InactiveStationSnapshot {
        color_id: i64_to_u64(row.get("color_id")?, "inactive station color_id")?,
        position: Vec3Bits {
            x: read_bits(row, "pos_x")?,
            y: read_bits(row, "pos_y")?,
            z: read_bits(row, "pos_z")?,
        },
        docking_radius: read_bits(row, "docking_radius")?,
        hull: read_bits(row, "hull")?,
        hull_max: read_bits(row, "hull_max")?,
        energy_stored: read_bits(row, "energy_stored")?,
        energy_capacity: read_bits(row, "energy_capacity")?,
        energy_rate: read_bits(row, "energy_rate")?,
        cargo_volume_capacity: read_bits(row, "cargo_volume_capacity")?,
        cargo_mass_capacity: read_bits(row, "cargo_mass_capacity")?,
        cargo_stacks,
        buffer_volume: read_bits(row, "buffer_volume")?,
        buffer_mass: read_bits(row, "buffer_mass")?,
        permissions_allow_load: row.get::<_, i64>("permissions_allow_load")? != 0,
        permissions_allow_unload: row.get::<_, i64>("permissions_allow_unload")? != 0,
        permissions_allowed_classes: decode_strings(&allowed_blob)?,
        offered_classes: decode_strings(&offered_blob)?,
        modules_next_instance_id: i64_to_u64(
            row.get("modules_next_instance_id")?,
            "inactive station modules_next_instance_id",
        )?,
        modules,
        defense: InactiveStationDefenseSnapshot {
            enabled: row.get::<_, i64>("defense_enabled")? != 0,
            auto_acquire: row.get::<_, i64>("defense_auto_acquire")? != 0,
            aim: Vec3Bits {
                x: read_bits(row, "defense_aim_x")?,
                y: read_bits(row, "defense_aim_y")?,
                z: read_bits(row, "defense_aim_z")?,
            },
            definition_index: read_u32(row, "defense_definition_index")?,
            energy_demand: read_bits(row, "defense_energy_demand")?,
            triggered: row.get::<_, i64>("defense_triggered")? != 0,
            charge: read_bits(row, "defense_charge")?,
            cooldown_remaining: read_bits(row, "defense_cooldown_remaining")?,
            ammo: read_u32(row, "defense_ammo")?,
            module_instance_id: read_opt_u64(row, "defense_module_instance_id")?,
            definition_id: row.get("defense_definition_id")?,
        },
    })
}

fn read_npc_row(
    connection: &Connection,
    save_id: &str,
    sector_id_i64: i64,
    row: &Row<'_>,
) -> Result<InactiveNpcSnapshot> {
    let ord: i64 = row.get("npc_ordinal")?;
    let cargo_stacks = read_cargo_stacks(connection, save_id, sector_id_i64, "npc", ord)?;
    let installed_modules = read_npc_modules(connection, save_id, sector_id_i64, ord, 0)?;
    let stowed_modules = read_npc_modules(connection, save_id, sector_id_i64, ord, 1)?;
    let hardpoints = read_npc_hardpoints(connection, save_id, sector_id_i64, ord)?;

    let t_home = read_opt_u32(row, "trader_home_sector")?;
    let t_sell = read_opt_u32(row, "trader_sell_sector")?;
    let t_cargo: Option<String> = row.get("trader_cargo_id")?;
    let t_qty = read_opt_bits(row, "trader_quantity")?;
    let t_phase = read_opt_u32(row, "trader_phase")?;
    let t_arr = read_opt_bits(row, "trader_arrival_radius")?;
    let t_speed = read_opt_bits(row, "trader_speed")?;
    let trader = match (t_home, t_sell, t_cargo, t_qty, t_phase, t_arr, t_speed) {
        (
            Some(home_sector),
            Some(sell_sector),
            Some(cargo_id),
            Some(quantity),
            Some(phase),
            Some(arrival_radius),
            Some(speed),
        ) => Some(InactiveTraderSnapshot {
            home_sector,
            sell_sector,
            cargo_id,
            quantity,
            phase: phase as u8,
            arrival_radius,
            speed,
        }),
        _ => None,
    };

    let m_home = read_opt_u32(row, "miner_home_sector")?;
    let m_sell = read_opt_u32(row, "miner_sell_sector")?;
    let m_ast = read_opt_u32(row, "miner_asteroid_id")?;
    let m_phase = read_opt_u32(row, "miner_phase")?;
    let m_range = read_opt_bits(row, "miner_mining_range")?;
    let m_standoff = read_opt_bits(row, "miner_standoff_distance")?;
    let m_arr = read_opt_bits(row, "miner_arrival_radius")?;
    let m_speed = read_opt_bits(row, "miner_speed")?;
    let m_full = read_opt_bits(row, "miner_full_threshold")?;
    let m_charge = read_opt_bits(row, "miner_charge_seconds")?;
    let m_pulse = read_opt_bits(row, "miner_pulse_seconds")?;
    let m_yield = read_opt_bits(row, "miner_yield_per_pulse")?;
    let m_buf = read_opt_bits(row, "miner_ore_buffer")?;
    let miner = match (
        m_home, m_sell, m_ast, m_phase, m_range, m_standoff, m_arr, m_speed, m_full, m_charge,
        m_pulse, m_yield, m_buf,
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
            home_sector,
            sell_sector,
            asteroid_id,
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
            deliver: read_delivery(
                connection,
                "SELECT station FROM inactive_miner_delivery WHERE numeric_sector_id = ?1 AND npc_ordinal = ?2",
                rusqlite::params![sector_id_i64, ord],
            )?,
        }),
        _ => None,
    };

    Ok(InactiveNpcSnapshot {
        class_id: row.get("class_id")?,
        position: Vec3Bits {
            x: read_bits(row, "pos_x")?,
            y: read_bits(row, "pos_y")?,
            z: read_bits(row, "pos_z")?,
        },
        velocity: Vec3Bits {
            x: read_bits(row, "vel_x")?,
            y: read_bits(row, "vel_y")?,
            z: read_bits(row, "vel_z")?,
        },
        yaw: read_bits(row, "yaw")?,
        pitch: read_bits(row, "pitch")?,
        active: row.get::<_, i64>("active")? != 0,
        wp0: Vec3Bits {
            x: read_bits(row, "wp0_x")?,
            y: read_bits(row, "wp0_y")?,
            z: read_bits(row, "wp0_z")?,
        },
        wp1: Vec3Bits {
            x: read_bits(row, "wp1_x")?,
            y: read_bits(row, "wp1_y")?,
            z: read_bits(row, "wp1_z")?,
        },
        target_index: i64_to_usize(row.get("target_index")?, "inactive npc target_index")? as u32,
        arrival_radius: read_bits(row, "arrival_radius")?,
        hull: read_bits(row, "hull")?,
        propulsion_supply_ratio: read_bits(row, "propulsion_supply_ratio")?,
        last_propulsion_demand: read_bits(row, "last_propulsion_demand")?,
        energy_stored: read_bits(row, "energy_stored")?,
        energy_capacity: read_bits(row, "energy_capacity")?,
        energy_rate: read_bits(row, "energy_rate")?,
        cargo_volume_capacity: read_bits(row, "cargo_volume_capacity")?,
        cargo_mass_capacity: read_bits(row, "cargo_mass_capacity")?,
        cargo_stacks,
        modules_next_instance_id: i64_to_u64(
            row.get("modules_next_instance_id")?,
            "inactive npc modules_next_instance_id",
        )?,
        installed_modules,
        stowed_modules,
        hardpoints,
        trader,
        miner,
    })
}

pub(crate) fn read_inactive_sectors(
    connection: &Connection,
    save_id: &str,
) -> Result<Vec<InactiveSectorSnapshot>> {
    let mut stmt = connection.prepare(
        "SELECT numeric_sector_id, is_planet_sector, tick FROM inactive_sector_state WHERE save_id = ?1 ORDER BY numeric_sector_id",
    )?;
    let header_rows = stmt
        .query_map(rusqlite::params![save_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut result = Vec::with_capacity(header_rows.len());
    for (sector_id_i64, is_planet_i64, tick_i64) in header_rows {
        let numeric_sector_id = u32::try_from(sector_id_i64).map_err(|_| {
            PersistenceError::InvalidState("inactive sector_id out of range".to_string())
        })?;
        let is_planet_sector = is_planet_i64 != 0;
        let tick = u64::try_from(tick_i64).map_err(|_| {
            PersistenceError::InvalidState("inactive tick out of range".to_string())
        })?;

        let mut st_stmt = connection.prepare(
            "SELECT * FROM inactive_sector_stations WHERE save_id = ?1 AND numeric_sector_id = ?2 ORDER BY station_ordinal",
        )?;
        let mut stations = Vec::new();
        let mut st_rows = st_stmt.query(rusqlite::params![save_id, sector_id_i64])?;
        while let Some(row) = st_rows.next()? {
            stations.push(read_station_row(connection, save_id, sector_id_i64, row)?);
        }

        let mut npc_stmt = connection.prepare(
            "SELECT * FROM inactive_sector_npcs WHERE save_id = ?1 AND numeric_sector_id = ?2 ORDER BY npc_ordinal",
        )?;
        let mut npcs = Vec::new();
        let mut npc_rows = npc_stmt.query(rusqlite::params![save_id, sector_id_i64])?;
        while let Some(row) = npc_rows.next()? {
            npcs.push(read_npc_row(connection, save_id, sector_id_i64, row)?);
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
            is_planet_sector,
            tick,
            stations,
            npcs,
            asteroids,
        });
    }
    Ok(result)
}
