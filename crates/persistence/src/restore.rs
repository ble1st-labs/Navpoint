use std::collections::{BTreeSet, VecDeque};

use bevy_ecs::prelude::{Entity, World};
use navpoint_simulation::{
    ActiveSector, CargoHold, CombatEvents, CommandQueue, CommandResults, ConsumerId, ConsumerState,
    DockedTo, EnergyState, FIXED_DELTA_SECONDS, FreightLink, GameStockMode, Heading,
    IsPlanetSector, ModuleInstance, ModuleInventory, NpcShip, PlayerShip, Position,
    ProductionRuntime, RepairRuntime, RepairTarget, SectorBounds, SectorGeneration, SectorRegistry,
    SectorStore, ShipControlInput, SimulationEvents, Station, StationBufferCapacity,
    StationDefense, StationHull, StationInventory, StationModuleInstance, StationModuleInventory,
    StationPermissions, StationTrade, TestSector, Velocity, ensure_installations,
    spawn_gates_for_sector,
};

use crate::codec::{
    cargo_class, hardpoint_definition, module_definition, module_slot_from_ref, recipe, ship_class,
};
use crate::command::restore_command;
use crate::content::validate_identifier;
use crate::ids::StableIdRegistry;
use crate::motion::{FreightHolder, FreightSnapshot};
use crate::snapshot::{
    CargoHoldSnapshot, ConsumerIdSnapshot, ConsumerSnapshot, EntityKindSnapshot, EntitySnapshot,
    LegacyRole, M2Snapshot, ModuleInstanceSnapshot, ModuleInventorySnapshot, ModuleRef,
    RepairSnapshot, SlotKind, SlotSnapshot, StationModuleInventorySnapshot, StationSnapshot,
    WeaponRuntimeSnapshot, WeaponScope, carried_cargo_mass, consumer_key, validate_ship_derived,
    validate_snapshot_identifiers,
};
use crate::{PersistenceError, Result};

pub(crate) fn restore_m2_snapshot(
    world: &mut World,
    ids: &mut StableIdRegistry,
    snapshot: &M2Snapshot,
) -> Result<()> {
    validate_snapshot_identifiers(snapshot)?;
    if crate::has_user_entities(world) || !ids.is_empty() {
        return Err(PersistenceError::InvalidState(
            "M2 restore requires a fresh World and StableIdRegistry".to_string(),
        ));
    }
    if snapshot.sector.config.fixed_delta_seconds.get().to_bits() != FIXED_DELTA_SECONDS.to_bits() {
        return Err(PersistenceError::InvalidState(
            "saved fixed delta is not the required 60 Hz boundary".to_string(),
        ));
    }

    for saved in &snapshot.entities {
        let entity = world
            .spawn((
                Position(saved.position.get()),
                Velocity(saved.velocity.get()),
                Heading {
                    yaw: saved.heading_yaw.get(),
                    pitch: saved.heading_pitch.get(),
                    // Kept in its own table, see `motion.rs`.
                    roll: 0.0,
                },
                saved.activity.restore(),
            ))
            .id();
        if saved.has_player_marker {
            world.entity_mut(entity).insert(PlayerShip);
        }
        ids.register_entity(entity, saved.entity_id.clone())?;
    }

    register_snapshot_modules(world, ids, snapshot)?;
    for saved in &snapshot.entities {
        let entity = resolve_entity(ids, &saved.entity_id)?;
        match &saved.kind {
            EntityKindSnapshot::Ship(ship) => {
                let carried = carried_mass_of(&snapshot.freight, &saved.entity_id)?;
                let old = crate::revision::is_old(snapshot.rules_revision);
                restore_ship(world, ids, entity, saved, ship, carried, old)?
            }
            EntityKindSnapshot::Station(station) => {
                restore_station(world, ids, entity, saved, station)?;
                if crate::revision::is_old(snapshot.rules_revision) {
                    upgrade_station(world, entity)?;
                }
            }
        }
    }
    restore_resources(world, ids, snapshot)?;
    restore_freight(world, ids, &snapshot.freight)?;
    crate::motion::StockSnapshot::restore_all(world, &snapshot.terminal_stock)?;
    crate::construction::BuildSiteSnapshot::restore_all(world, &snapshot.construction)?;
    snapshot.industry.restore(world)?;
    snapshot.gas.restore(world, ids)?;
    // Stations are not saved themselves; every one has a dock on a ship.
    ensure_installations(world);
    crate::installations::InstallationSnapshot::restore_all(
        world,
        ids,
        &snapshot.installations,
        crate::revision::is_old(snapshot.rules_revision),
    )?;
    restore_station_targets(world, ids, snapshot)?;
    snapshot.combat.restore(world, ids)?;
    snapshot.ordnance.restore(world, ids)?;
    snapshot.flights.restore(world, ids)?;
    // Last: hides what belongs to other sectors, freighters among it.
    crate::moorings::MooringSnapshot::restore_all(world, ids, &snapshot.moorings)?;
    snapshot.fleet.restore(world, ids)?;
    snapshot.shields.restore(world, ids)?;
    Ok(())
}

/// Targets on modelled stations, once those are placed.
fn restore_station_targets(
    world: &mut World,
    ids: &StableIdRegistry,
    snapshot: &M2Snapshot,
) -> Result<()> {
    for saved in &snapshot.entities {
        let EntityKindSnapshot::Ship(ship) = &saved.kind else {
            continue;
        };
        let owner = resolve_entity(ids, &saved.entity_id)?;
        let stowed = ship
            .modules
            .stowed_modules
            .iter()
            .enumerate()
            .filter_map(|(index, stowed)| Some((Some(index), stowed.hardpoint.as_ref()?)));
        let mounts = ship
            .modules
            .hardpoints
            .iter()
            .map(|hardpoint| (None, hardpoint));
        for (stowed, hardpoint) in mounts.chain(stowed) {
            let Some(reference) = &hardpoint.progress.station_target else {
                continue;
            };
            let target = crate::combat::resolve_ref(world, ids, reference)?;
            let mut inventory = world
                .get_mut::<ModuleInventory>(owner)
                .ok_or_else(|| PersistenceError::MissingComponent("ModuleInventory".to_string()))?;
            let mount = match stowed {
                Some(index) => inventory.stowed_modules[index].hardpoint.as_mut(),
                None => inventory.hardpoints.get_mut(hardpoint.slot_ordinal),
            };
            // A weapon taken off a narrowed mount leaves no target behind.
            if let Some(mount) = mount
                && (stowed.is_some() || mount.module_instance_id.is_some())
                    == (stowed.is_some() || hardpoint.module.is_some())
            {
                mount.target = Some(target);
            }
        }
    }
    Ok(())
}

/// Hull and reactor of a station of the prototype from an old save.
fn upgrade_station(world: &mut World, station: Entity) -> Result<()> {
    let missing = |component: &str| PersistenceError::MissingComponent(component.to_string());
    let mut hull = world
        .get_mut::<StationHull>(station)
        .ok_or_else(|| missing("StationHull"))?;
    (hull.hull, hull.hull_max) = crate::revision::station_hull(hull.hull, hull.hull_max);
    let mut energy = world
        .get_mut::<EnergyState>(station)
        .ok_or_else(|| missing("EnergyState"))?;
    energy.generation_rate = crate::revision::station_production(energy.generation_rate);
    Ok(())
}

fn carried_mass_of(freight: &[FreightSnapshot], ship: &str) -> Result<f32> {
    let mounted = freight
        .iter()
        .filter(|saved| {
            matches!(&saved.holder, FreightHolder::Ship { id, mounted: true } if id == ship)
        })
        .map(FreightSnapshot::component)
        .collect::<Result<Vec<_>>>()?;
    Ok(carried_cargo_mass(mounted.iter()))
}

/// Containers go back to their ships, or into the stored sector's NPC.
fn restore_freight(
    world: &mut World,
    ids: &StableIdRegistry,
    freight: &[FreightSnapshot],
) -> Result<()> {
    for saved in freight {
        let mut container = saved.component()?;
        match &saved.holder {
            FreightHolder::None => {
                world.spawn(container);
            }
            FreightHolder::Terminal { link, to } => {
                container.link = match (*link, to) {
                    (FreightLink::HandingOut { slot, .. }, Some(id)) => FreightLink::HandingOut {
                        slot,
                        to: Some(resolve_entity(ids, id)?),
                    },
                    (link, _) => link,
                };
                world.spawn(container);
            }
            FreightHolder::Ship { id, mounted } => {
                let ship = resolve_entity(ids, id)?;
                container.link = if *mounted {
                    FreightLink::Mounted(ship)
                } else {
                    FreightLink::Fetching(ship)
                };
                world.spawn(container);
            }
            FreightHolder::Stored { sector, npc } => {
                let missing = || {
                    PersistenceError::InvalidState(format!(
                        "container {} belongs to a missing stored NPC",
                        saved.id
                    ))
                };
                let mut store = world
                    .get_resource_mut::<SectorStore>()
                    .ok_or_else(missing)?;
                let stored = store
                    .sectors
                    .get_mut(sector)
                    .and_then(|state| state.npcs.get_mut(*npc as usize))
                    .ok_or_else(missing)?;
                stored.containers.push(container);
                stored
                    .containers
                    .sort_by_key(|container| (container.unit.berth, container.id));
            }
        }
    }
    Ok(())
}

fn register_snapshot_modules(
    world: &World,
    ids: &mut StableIdRegistry,
    snapshot: &M2Snapshot,
) -> Result<()> {
    let _ = world;
    for saved in &snapshot.entities {
        let owner = resolve_entity(ids, &saved.entity_id)?;
        match &saved.kind {
            EntityKindSnapshot::Ship(ship) => {
                for module in ship.modules.modules.iter().chain(
                    ship.modules
                        .stowed_modules
                        .iter()
                        .map(|stowed| &stowed.module),
                ) {
                    ids.register_ship_module(owner, module.local_id, module.stable_id.clone())?;
                }
            }
            EntityKindSnapshot::Station(station) => {
                for module in &station.modules.modules {
                    ids.register_station_module(owner, module.local_id, module.stable_id.clone())?;
                }
            }
        }
    }
    Ok(())
}

fn restore_ship(
    world: &mut World,
    ids: &StableIdRegistry,
    entity: Entity,
    saved: &EntitySnapshot,
    snapshot: &crate::snapshot::ShipSnapshot,
    carried: f32,
    old_rules: bool,
) -> Result<()> {
    let class = ship_class(&snapshot.class_id)?;
    let (modules, old) = restore_ship_modules(
        ids,
        entity,
        &saved.entity_id,
        class,
        &snapshot.modules,
        old_rules,
    )?;
    let cargo = restore_cargo(&snapshot.cargo)?;
    let mut energy = restore_energy(ids, entity, &saved.entity_id, &snapshot.energy)?;
    let mut state = snapshot.state.restore(class);
    match old {
        None => validate_ship_derived(&state, &modules, &cargo, &snapshot.energy, carried)?,
        Some(old) => {
            let current = navpoint_simulation::with_carried_mass(
                class,
                navpoint_simulation::derive_ship_state(class, &modules, &cargo),
                carried,
            );
            old.check(class, &current, &snapshot.state, &snapshot.energy)?;
            crate::revision::upgrade_state(&mut state, &old, &current);
            energy.generation_rate = current.energy_production;
        }
    }
    let shield = navpoint_simulation::ShieldState::full(class.shield);
    world
        .entity_mut(entity)
        .insert((state, shield, modules, cargo, energy));

    let equipment = snapshot
        .equipment
        .as_ref()
        .ok_or_else(|| PersistenceError::InvalidState("equipment is missing".to_string()))?
        .component()?;
    if !equipment.is_valid_for(class.id) {
        return Err(PersistenceError::InvalidState(
            "equipment does not fit the ship class".to_string(),
        ));
    }
    navpoint_simulation::equip(world, entity, equipment);
    if let Some(mut shield) = world.get_mut::<navpoint_simulation::ShieldState>(entity) {
        shield.current = shield.max;
    }
    snapshot.motion.restore(world, entity);
    if let Some(salvage) = &snapshot.salvage {
        world.entity_mut(entity).insert(salvage.component()?);
    }
    if let Some(docks) = &snapshot.docks {
        world.entity_mut(entity).insert(docks.component()?);
    }
    if let Some(coupling) = &snapshot.coupling {
        world.entity_mut(entity).insert(coupling.component(ids)?);
    }

    if let Some(input) = snapshot.control.component {
        world
            .entity_mut(entity)
            .insert(ShipControlInput(input.restore()));
    }
    if saved.legacy_role != LegacyRole::Player && snapshot.control.legacy.is_some() {
        return Err(PersistenceError::InvalidState(
            "only the sector player can own legacy control input".to_string(),
        ));
    }
    if let Some(station_id) = &snapshot.docked_to {
        world.entity_mut(entity).insert(DockedTo {
            station: resolve_entity(ids, station_id)?,
        });
    }
    if let Some(npc) = &snapshot.npc {
        if npc.target_index >= npc.waypoints.len() {
            return Err(PersistenceError::InvalidState(
                "NPC target index is out of range".to_string(),
            ));
        }
        world.entity_mut(entity).insert(NpcShip {
            waypoints: [npc.waypoints[0].get(), npc.waypoints[1].get()],
            target_index: npc.target_index,
            arrival_radius: npc.arrival_radius.get(),
        });
    }
    if let Some(miner) = &snapshot.miner {
        world
            .entity_mut(entity)
            .insert((miner.restore(), navpoint_simulation::MiningBeams::default()));
    }
    Ok(())
}

fn restore_ship_modules(
    ids: &StableIdRegistry,
    owner: Entity,
    owner_id: &str,
    class: &'static navpoint_simulation::ShipClassDefinition,
    snapshot: &ModuleInventorySnapshot,
    old_rules: bool,
) -> Result<(ModuleInventory, Option<crate::revision::OldShip>)> {
    let mut modules = snapshot
        .modules
        .iter()
        .map(|module| restore_module_instance(class, module))
        .collect::<Result<Vec<_>>>()?;
    let mut hardpoints = snapshot
        .hardpoints
        .iter()
        .map(|hardpoint| {
            restore_ship_hardpoint(
                ids,
                owner,
                owner_id,
                class,
                hardpoint,
                WeaponScope::Current,
                None,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    let mut stowed_modules = snapshot
        .stowed_modules
        .iter()
        .map(|stowed| {
            let hardpoint = stowed
                .hardpoint
                .as_ref()
                .map(|hardpoint| {
                    restore_ship_hardpoint(
                        ids,
                        owner,
                        owner_id,
                        class,
                        hardpoint,
                        WeaponScope::Stowed,
                        Some(&stowed.module),
                    )
                })
                .transpose()?;
            Ok(navpoint_simulation::StowedModule {
                module: restore_module_instance(class, &stowed.module)?,
                hardpoint,
                installed_index: stowed.installed_index,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let old = old_rules.then(|| crate::revision::OldShip::new(class, &modules));
    if old_rules {
        modules
            .iter_mut()
            .chain(stowed_modules.iter_mut().map(|stowed| &mut stowed.module))
            .for_each(crate::revision::clamp_module_hull);
        ModuleInventory::retire_oversized_weapons(
            class,
            &mut modules,
            &mut stowed_modules,
            &mut hardpoints,
        );
    }
    let inventory = ModuleInventory::from_runtime_parts(
        class,
        modules,
        stowed_modules,
        hardpoints,
        snapshot.next_instance_id,
    )
    .map_err(|error| {
        PersistenceError::InvalidState(format!("invalid restored modules: {error:?}"))
    })?;
    Ok((inventory, old))
}

fn restore_module_instance(
    class: &navpoint_simulation::ShipClassDefinition,
    snapshot: &ModuleInstanceSnapshot,
) -> Result<ModuleInstance> {
    Ok(ModuleInstance {
        instance_id: snapshot.local_id,
        definition: module_definition(&snapshot.definition_id)?,
        slot: module_slot_from_ref(
            class,
            &snapshot.slot.slot_id,
            snapshot.slot.slot_kind.as_str(),
            snapshot.slot.ordinal,
        )?,
        hull: snapshot.hull.get(),
        active: snapshot.active,
    })
}

fn restore_ship_hardpoint(
    ids: &StableIdRegistry,
    owner: Entity,
    owner_id: &str,
    class: &navpoint_simulation::ShipClassDefinition,
    snapshot: &WeaponRuntimeSnapshot,
    expected_scope: WeaponScope,
    stowed_module: Option<&ModuleInstanceSnapshot>,
) -> Result<navpoint_simulation::HardpointInstance> {
    validate_weapon_common(snapshot, owner_id, expected_scope)?;
    if snapshot.energy_demand.is_some() {
        return Err(PersistenceError::InvalidState(
            "ship hardpoints do not have station energy_demand".to_string(),
        ));
    }
    let slot_id = snapshot.slot_id.as_deref().ok_or_else(|| {
        PersistenceError::InvalidState("ship hardpoint slot ID is missing".to_string())
    })?;
    let definition = class
        .hardpoint_definitions
        .get(snapshot.slot_ordinal)
        .ok_or_else(|| {
            PersistenceError::InvalidState("hardpoint ordinal out of range".to_string())
        })?;
    if definition.id != slot_id || snapshot.definition_id.as_deref() != Some(definition.id) {
        return Err(PersistenceError::InvalidState(
            "hardpoint content reference mismatch".to_string(),
        ));
    }
    let expected_runtime_id = match expected_scope {
        WeaponScope::Current => format!("{owner_id}:current:{}", definition.id),
        WeaponScope::Stowed => format!(
            "{}:stowed",
            stowed_module
                .ok_or_else(|| PersistenceError::InvalidState(
                    "stowed module is missing".to_string()
                ))?
                .stable_id
        ),
    };
    if snapshot.runtime_id != expected_runtime_id {
        return Err(PersistenceError::InvalidState(
            "weapon runtime ID mismatch".to_string(),
        ));
    }
    let module_instance_id = snapshot
        .module
        .as_ref()
        .map(|module| ship_module_local(ids, owner, module))
        .transpose()?;
    Ok(navpoint_simulation::HardpointInstance {
        definition_index: snapshot.slot_ordinal,
        module_instance_id,
        aim_direction: snapshot.aim.get(),
        target: snapshot
            .target
            .as_ref()
            .map(|target| resolve_entity(ids, target))
            .transpose()?,
        auto_acquire: snapshot.auto_acquire,
        enabled: snapshot.enabled,
        triggered: snapshot.triggered,
        charge: snapshot.charge.get(),
        cooldown_remaining: snapshot.cooldown_remaining.get(),
        ammo: snapshot.ammo,
        reload_progress: snapshot.progress.reload_progress.get(),
        // Chosen again in the next step.
        auto_target: None,
        mining_buffer: snapshot.progress.mining_buffer.get(),
    })
}

fn restore_station(
    world: &mut World,
    ids: &StableIdRegistry,
    entity: Entity,
    saved: &EntitySnapshot,
    snapshot: &StationSnapshot,
) -> Result<()> {
    let modules = restore_station_modules(ids, entity, &saved.entity_id, &snapshot.modules)?;
    let cargo = restore_cargo(&snapshot.inventory.cargo)?;
    if snapshot.inventory.inventory_id != format!("{}:inventory", saved.entity_id) {
        return Err(PersistenceError::InvalidState(
            "station inventory ID mismatch".to_string(),
        ));
    }
    let allowed_classes = snapshot
        .inventory
        .allowed_classes
        .iter()
        .map(|id| Ok(cargo_class(id)?.id))
        .collect::<Result<Vec<_>>>()?;
    let offered_classes = snapshot
        .inventory
        .offered_classes
        .iter()
        .map(|id| cargo_class(id))
        .collect::<Result<Vec<_>>>()?;
    let inventory = StationInventory::new(
        cargo,
        StationPermissions {
            allow_load: snapshot.inventory.allow_load,
            allow_unload: snapshot.inventory.allow_unload,
            allowed_classes,
        },
    );
    let buffer = StationBufferCapacity {
        volume: snapshot.buffer_volume.get(),
        mass: snapshot.buffer_mass.get(),
    };
    navpoint_simulation::validate_station_total_capacity(&inventory.cargo, &modules, &buffer)
        .map_err(|error| {
            PersistenceError::InvalidState(format!("invalid station buffers: {error:?}"))
        })?;
    let defense = restore_station_defense(ids, entity, &saved.entity_id, &snapshot.defense)?;
    let energy = restore_energy(ids, entity, &saved.entity_id, &snapshot.energy)?;
    let local_id = usize::try_from(snapshot.legacy_local_id).map_err(|_| {
        PersistenceError::InvalidState("legacy station ID does not fit this platform".to_string())
    })?;
    world.entity_mut(entity).insert((
        Station {
            docking_radius: snapshot.docking_radius.get(),
            id: local_id,
        },
        inventory,
        buffer,
        modules,
        defense,
        StationTrade { offered_classes },
        StationHull {
            hull: snapshot.hull.hull.get(),
            hull_max: snapshot.hull.hull_max.get(),
        },
        energy,
    ));
    Ok(())
}

fn restore_station_modules(
    ids: &StableIdRegistry,
    station: Entity,
    station_id: &str,
    snapshot: &StationModuleInventorySnapshot,
) -> Result<StationModuleInventory> {
    let _ = station_id;
    let modules = snapshot
        .modules
        .iter()
        .map(|module| {
            let repair = restore_repair(ids, &module.repair)?;
            Ok(StationModuleInstance {
                instance_id: module.local_id,
                definition: module_definition(&module.definition_id)?,
                hull: module.hull.get(),
                active: module.active,
                repair,
                production: ProductionRuntime {
                    recipe: module
                        .production
                        .recipe_id
                        .as_ref()
                        .map(|id| recipe(id))
                        .transpose()?,
                    running: module.production.running,
                    enabled: module.production.enabled,
                    progress_seconds: module.production.progress_seconds.get(),
                    energy_invested: module.production.energy_invested.get(),
                    reserved_inputs: module
                        .production
                        .reserved_inputs
                        .iter()
                        .map(|stack| stack.restore())
                        .collect::<Result<Vec<_>>>()?,
                    pending_outputs: module
                        .production
                        .pending_outputs
                        .iter()
                        .map(|stack| stack.restore())
                        .collect::<Result<Vec<_>>>()?,
                    completed: module.production.completed,
                    pending_reported: module.production.pending_reported,
                },
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let inventory = StationModuleInventory::from_runtime_parts(modules, snapshot.next_instance_id)
        .map_err(|error| {
            PersistenceError::InvalidState(format!("invalid station modules: {error:?}"))
        })?;
    let _ = (ids, station);
    Ok(inventory)
}

fn restore_repair(ids: &StableIdRegistry, snapshot: &RepairSnapshot) -> Result<RepairRuntime> {
    Ok(RepairRuntime {
        enabled: snapshot.enabled,
        target: snapshot
            .target
            .as_ref()
            .map(|target| -> Result<RepairTarget> {
                let ship = resolve_entity(ids, &target.ship_id)?;
                Ok(RepairTarget {
                    ship,
                    target_module: target
                        .target_module
                        .as_ref()
                        .map(|module| ship_module_local(ids, ship, module))
                        .transpose()?,
                })
            })
            .transpose()?,
    })
}

fn restore_station_defense(
    ids: &StableIdRegistry,
    station: Entity,
    station_id: &str,
    snapshot: &WeaponRuntimeSnapshot,
) -> Result<StationDefense> {
    validate_weapon_common(snapshot, station_id, WeaponScope::Current)?;
    let definition = snapshot
        .definition_id
        .as_ref()
        .map(|id| hardpoint_definition(id))
        .transpose()?;
    if definition.is_none() && (snapshot.slot_id.is_some() || snapshot.module.is_some()) {
        return Err(PersistenceError::InvalidState(
            "legacy empty station defense has an occupant or slot".to_string(),
        ));
    }
    if let Some(definition) = definition
        && snapshot.slot_id.as_deref() != Some(definition.id)
    {
        return Err(PersistenceError::InvalidState(
            "station defense slot mismatch".to_string(),
        ));
    }
    let expected_runtime_id = format!(
        "{station_id}:current:{}",
        definition.map_or("legacy_empty", |definition| definition.id)
    );
    if snapshot.runtime_id != expected_runtime_id {
        return Err(PersistenceError::InvalidState(
            "station defense runtime ID mismatch".to_string(),
        ));
    }
    Ok(StationDefense {
        enabled: snapshot.enabled,
        auto_acquire: snapshot.auto_acquire,
        target: snapshot
            .target
            .as_ref()
            .map(|target| resolve_entity(ids, target))
            .transpose()?,
        aim_direction: snapshot.aim.get(),
        definition_index: snapshot.slot_ordinal,
        energy_demand: snapshot
            .energy_demand
            .ok_or_else(|| {
                PersistenceError::InvalidState("station energy demand is missing".to_string())
            })?
            .get(),
        triggered: snapshot.triggered,
        charge: snapshot.charge.get(),
        cooldown_remaining: snapshot.cooldown_remaining.get(),
        ammo: snapshot.ammo,
        module_instance_id: snapshot
            .module
            .as_ref()
            .map(|module| station_module_local(ids, station, module))
            .transpose()?,
        definition,
    })
}

fn validate_weapon_common(
    snapshot: &WeaponRuntimeSnapshot,
    owner_id: &str,
    scope: WeaponScope,
) -> Result<()> {
    validate_identifier(&snapshot.runtime_id, "weapon_runtime_id")?;
    if snapshot.owner_id != owner_id || snapshot.scope != scope {
        return Err(PersistenceError::InvalidState(
            "weapon owner or scope mismatch".to_string(),
        ));
    }
    Ok(())
}

fn restore_cargo(snapshot: &CargoHoldSnapshot) -> Result<CargoHold> {
    let expected_id = format!("{}:cargo:{}", snapshot.owner_id, snapshot.kind.as_str());
    if snapshot.hold_id != expected_id {
        return Err(PersistenceError::InvalidState(
            "cargo hold ID mismatch".to_string(),
        ));
    }
    let cargo = CargoHold {
        stacks: snapshot
            .stacks
            .iter()
            .map(|stack| stack.restore())
            .collect::<Result<Vec<_>>>()?,
        volume_capacity: snapshot.volume_capacity.get(),
        mass_capacity: snapshot.mass_capacity.get(),
    };
    cargo.validate_state().map_err(|error| {
        PersistenceError::InvalidState(format!("invalid restored cargo: {error:?}"))
    })?;
    Ok(cargo)
}

fn restore_energy(
    ids: &StableIdRegistry,
    owner: Entity,
    owner_id: &str,
    snapshot: &crate::snapshot::EnergyStateSnapshot,
) -> Result<EnergyState> {
    let mut energy = snapshot.restore();
    let mut keys = BTreeSet::new();
    energy.consumers = snapshot
        .consumers
        .iter()
        .map(|consumer| restore_consumer(ids, owner, owner_id, consumer))
        .collect::<Result<Vec<_>>>()?;
    for consumer in &snapshot.consumers {
        if consumer_key(&consumer.id) != consumer.consumer_key
            || !keys.insert(&consumer.consumer_key)
        {
            return Err(PersistenceError::InvalidState(
                "energy consumer key mismatch or duplicate".to_string(),
            ));
        }
    }
    Ok(energy)
}

fn restore_consumer(
    ids: &StableIdRegistry,
    energy_owner: Entity,
    energy_owner_id: &str,
    snapshot: &ConsumerSnapshot,
) -> Result<ConsumerState> {
    let id = match &snapshot.id {
        ConsumerIdSnapshot::Propulsion => ConsumerId::Propulsion,
        ConsumerIdSnapshot::Module { owner_id, module } => {
            if owner_id != energy_owner_id {
                return Err(PersistenceError::InvalidState(
                    "module consumer belongs to another energy owner".to_string(),
                ));
            }
            ConsumerId::Module(ship_module_local(ids, energy_owner, module)?)
        }
        ConsumerIdSnapshot::Hardpoint { owner_id, slot } => {
            let owner = resolve_entity(ids, owner_id)?;
            ConsumerId::Hardpoint(owner, restore_consumer_slot(ids, owner, slot)?)
        }
        ConsumerIdSnapshot::Shield { owner_id } => {
            ConsumerId::Shield(resolve_entity(ids, owner_id)?)
        }
        ConsumerIdSnapshot::StationDefense { owner_id } => {
            ConsumerId::StationDefense(resolve_entity(ids, owner_id)?)
        }
        ConsumerIdSnapshot::StationModule { owner_id, module } => {
            let owner = resolve_entity(ids, owner_id)?;
            ConsumerId::StationModule(owner, station_module_local(ids, owner, module)?)
        }
    };
    Ok(ConsumerState {
        id,
        priority: snapshot.priority,
        definition_order: snapshot.definition_order,
        requested_rate: snapshot.requested_rate.get(),
        requested_energy: snapshot.requested_energy.get(),
        allocated_energy: snapshot.allocated_energy.get(),
        allocated_rate: snapshot.allocated_rate.get(),
        supply_ratio: snapshot.supply_ratio.get(),
    })
}

fn restore_consumer_slot(
    ids: &StableIdRegistry,
    owner: Entity,
    slot: &SlotSnapshot,
) -> Result<usize> {
    let _ = ids;
    let _ = owner;
    if slot.slot_kind != SlotKind::Hardpoint {
        return Err(PersistenceError::InvalidState(
            "energy consumer slot is not a hardpoint".to_string(),
        ));
    }
    // The SQL loader validates this slot against the pinned class before ECS
    // restoration; the full snapshot recapture performs the same check again.
    Ok(slot.ordinal)
}

fn restore_resources(
    world: &mut World,
    ids: &StableIdRegistry,
    snapshot: &M2Snapshot,
) -> Result<()> {
    let player = snapshot
        .entities
        .iter()
        .find(|entity| entity.legacy_role == LegacyRole::Player)
        .ok_or_else(|| PersistenceError::InvalidState("player is missing".to_string()))?;
    let EntityKindSnapshot::Ship(player_ship) = &player.kind else {
        return Err(PersistenceError::InvalidState(
            "player is not a ship".to_string(),
        ));
    };
    let legacy_input = player_ship
        .control
        .legacy
        .ok_or_else(|| PersistenceError::MissingComponent("ControlInput".to_string()))?;
    for saved in &snapshot.entities {
        if saved.legacy_role != LegacyRole::Player
            && let EntityKindSnapshot::Ship(ship) = &saved.kind
            && ship.control.legacy.is_some()
        {
            return Err(PersistenceError::InvalidState(
                "non-player legacy control input".to_string(),
            ));
        }
    }

    // Reconstruct the exact persisted numeric sector id and GameStockMode.
    // Prototype jumpgates are static infrastructure and are re-derived
    // deterministically from the sector id instead of being snapshot entities.
    let sector_id = snapshot.sector.numeric_sector_id;
    let stations = legacy_entities(ids, &snapshot.entities, LegacyRole::Station)?;
    let npcs = legacy_entities(ids, &snapshot.entities, LegacyRole::Npc)?;
    let player_entity = resolve_entity(ids, &player.entity_id)?;
    let gates = spawn_gates_for_sector(world, sector_id);
    if sector_id == navpoint_simulation::SHOWROOM_SECTOR {
        navpoint_simulation::spawn_showroom_ships(world);
    }
    let test_sector = TestSector {
        id: sector_id,
        player: player_entity,
        stations,
        npcs,
        gates,
    };
    let registry = SectorRegistry {
        ships: registry_entities(ids, &snapshot.entities, RegistryKind::Ship)?,
        stations: registry_entities(ids, &snapshot.entities, RegistryKind::Station)?,
        npcs: registry_entities(ids, &snapshot.entities, RegistryKind::Npc)?,
    };
    let mut commands = VecDeque::new();
    for (index, command) in snapshot.commands.iter().enumerate() {
        if command.sequence != index
            || snapshot.metadata.command_metadata.get(index) != Some(&command.metadata)
        {
            return Err(PersistenceError::InvalidState(
                "command sequence or metadata mismatch".to_string(),
            ));
        }
        commands.push_back(restore_command(world, ids, &command.command)?);
    }

    world.insert_resource(SectorBounds {
        half_extents: snapshot.sector.half_extents.get(),
    });
    world.insert_resource(snapshot.sector.config.restore());
    world.insert_resource(legacy_input.restore());
    let sector_store = crate::inactive::restore_inactive_sectors(
        &snapshot.inactive_sectors,
        crate::revision::is_old(snapshot.rules_revision),
    )?;
    for ast in &snapshot.asteroids {
        let entity = navpoint_simulation::spawn_asteroid(
            world,
            ast.asteroid_id as usize,
            ast.position.get(),
            ast.radius.get(),
            ast.ore_max.get(),
        );
        if let Some(mut a) = world.get_mut::<navpoint_simulation::Asteroid>(entity) {
            a.ore_remaining = ast.ore_remaining.get();
        }
    }
    world.insert_resource(test_sector);
    world.insert_resource(ActiveSector(sector_id));
    world.insert_resource(GameStockMode(snapshot.sector.game_stock_mode));
    world.insert_resource(IsPlanetSector(snapshot.sector.is_planet_sector));
    world.insert_resource(sector_store);
    world.insert_resource(SectorGeneration(1));
    world.insert_resource(registry);
    world.insert_resource(CommandQueue { commands });
    world.insert_resource(CommandResults::default());
    world.insert_resource(SimulationEvents::default());
    world.insert_resource(CombatEvents::default());
    Ok(())
}

#[derive(Clone, Copy)]
enum RegistryKind {
    Ship,
    Station,
    Npc,
}

fn registry_entities(
    ids: &StableIdRegistry,
    entities: &[EntitySnapshot],
    kind: RegistryKind,
) -> Result<Vec<Entity>> {
    let mut ordered = entities
        .iter()
        .filter_map(|saved| {
            let ordinal = match kind {
                RegistryKind::Ship => saved.registry_ship_ordinal,
                RegistryKind::Station => saved.registry_station_ordinal,
                RegistryKind::Npc => saved.registry_npc_ordinal,
            }?;
            Some((ordinal, &saved.entity_id))
        })
        .collect::<Vec<_>>();
    ordered.sort_by_key(|(ordinal, _)| *ordinal);
    ordered
        .into_iter()
        .map(|(_, id)| resolve_entity(ids, id))
        .collect()
}

fn legacy_entities(
    ids: &StableIdRegistry,
    entities: &[EntitySnapshot],
    role: LegacyRole,
) -> Result<Vec<Entity>> {
    let mut ordered = entities
        .iter()
        .filter(|saved| saved.legacy_role == role)
        .map(|saved| {
            Ok((
                saved.legacy_ordinal.ok_or_else(|| {
                    PersistenceError::InvalidState("legacy ordinal is missing".to_string())
                })?,
                &saved.entity_id,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    ordered.sort_by_key(|(ordinal, _)| *ordinal);
    ordered
        .into_iter()
        .map(|(_, id)| resolve_entity(ids, id))
        .collect()
}

fn resolve_entity(ids: &StableIdRegistry, stable_id: &str) -> Result<Entity> {
    ids.entity(stable_id)
        .ok_or_else(|| PersistenceError::MissingStableId(stable_id.to_string()))
}

fn ship_module_local(ids: &StableIdRegistry, ship: Entity, module: &ModuleRef) -> Result<u64> {
    let local_id = ids
        .ship_module_local(ship, &module.stable_id)
        .ok_or_else(|| PersistenceError::MissingStableId(module.stable_id.clone()))?;
    if local_id != module.local_id {
        return Err(PersistenceError::InvalidState(format!(
            "legacy ship module mapping differs for {}",
            module.stable_id
        )));
    }
    Ok(local_id)
}

fn station_module_local(
    ids: &StableIdRegistry,
    station: Entity,
    module: &ModuleRef,
) -> Result<u64> {
    let local_id = ids
        .station_module_local(station, &module.stable_id)
        .ok_or_else(|| PersistenceError::MissingStableId(module.stable_id.clone()))?;
    if local_id != module.local_id {
        return Err(PersistenceError::InvalidState(format!(
            "legacy station module mapping differs for {}",
            module.stable_id
        )));
    }
    Ok(local_id)
}
