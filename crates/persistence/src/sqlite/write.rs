use rusqlite::Connection;

use crate::codec::{encode_strings, encode_u32_words, u64_to_i64, usize_to_i64};
use crate::command::{CommandState, encode_command};
use crate::content::ContentManifest;
use crate::schema::SCHEMA_VERSION;
use crate::snapshot::{
    CargoHoldSnapshot, ConsumerIdSnapshot, ConsumerSnapshot, EntityKindSnapshot, EntitySnapshot,
    F32Bits, M2Snapshot, ModuleInstanceSnapshot, ShipSnapshot, StationSnapshot,
    WeaponRuntimeSnapshot,
};
use crate::{PersistenceError, Result};

pub(super) fn clear_runtime(connection: &Connection) -> Result<()> {
    crate::inactive::clear_inactive_sectors(connection)?;
    for table in [
        "energy_allocations",
        "production_reservations",
        "pending_outputs",
        "production_runtime",
        "weapon_runtime",
        "station_modules",
        "ship_modules",
        "freight_terminal_state",
        "terminal_stock",
        "build_sites",
        "industry_clock",
        "industry_lines",
        "flight_boards",
        "flight_orders",
        "flight_haulers",
        "flight_hauler_orders",
        "flight_hauler_moves",
        "flight_ships",
        "flight_traders",
        "gas_clock",
        "gas_clouds",
        "gas_scoops",
        "moored_ships",
        "save_rules",
        "installation_grievance",
        "installation_state",
        "freight_container_cargo",
        "freight_containers",
        "ship_motion_state",
        "ship_container_state",
        "ship_salvage_state",
        "ship_roll_state",
        "ship_dock_state",
        "ship_coupling_state",
        "ship_equipment_state",
        "ship_turret_mode",
        "ship_attackers",
        "combat_effects",
        "projectile_counter",
        "projectiles",
        "decoys",
        "projectile_luck",
        "hit_random",
        "sustained_beam_luck",
        "sustained_beams",
        "weapon_runtime_progress",
        "control_state",
        "npc_motion_state",
        "ship_state",
        "station_inventories",
        "cargo_stacks",
        "cargo_holds",
        "energy_states",
        "fleet_state",
        "ship_fleet_orders",
        "inactive_fleet_orders",
        "ship_shields",
        "inactive_ship_shields",
        "command_queue",
        "rng_streams",
        "legacy_id_mappings",
        "station_hull",
        "stations",
        "ships",
        "entities",
        "sectors",
        "content_package_manifest",
        "save_meta",
    ] {
        connection.execute(&format!("DELETE FROM \"{table}\""), [])?;
    }
    Ok(())
}

pub(super) fn write_snapshot(
    connection: &Connection,
    snapshot: &M2Snapshot,
    manifest: &ContentManifest,
) -> Result<()> {
    let metadata = &snapshot.metadata;
    let content = &metadata.content;
    connection.execute(
        "INSERT INTO save_meta(save_id, world_id, shard_id, sector_id, schema_version, content_id, content_version, content_hash, content_package_id, seed_version, tick, fixed_delta_seconds, game_version, checksum) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, '')",
        rusqlite::params![
            metadata.save_id,
            metadata.world_id,
            metadata.shard_id,
            metadata.sector_id,
            SCHEMA_VERSION,
            content.content_id,
            content.content_version,
            content.content_hash,
            metadata.content_package_id,
            metadata.seed_version,
            u64_to_i64(metadata.tick, "tick")?,
            blob(snapshot.sector.config.fixed_delta_seconds),
            metadata.game_version,
        ],
    )?;
    crate::inactive::write_inactive_sectors(
        connection,
        &metadata.save_id,
        &snapshot.inactive_sectors,
    )?;
    crate::inactive::write_active_asteroids(
        connection,
        &metadata.save_id,
        snapshot.sector.numeric_sector_id,
        &snapshot.asteroids,
    )?;
    connection.execute(
        "INSERT INTO content_package_manifest(content_package_id, content_version, content_id, content_hash, schema_scope, implementation_status, activation_status, seed_uri) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'pinned', ?7)",
        rusqlite::params![
            manifest.content_package_id,
            manifest.content_version,
            manifest.content_id,
            manifest.content_hash,
            manifest.schema_scope,
            manifest.implementation_status,
            manifest.seed_uri
        ],
    )?;

    let config = &snapshot.sector.config;
    let half = snapshot.sector.half_extents;
    connection.execute(
        "INSERT INTO sectors(sector_id, save_id, world_id, shard_id, numeric_sector_id, game_stock_mode, is_planet_sector, half_extents_x, half_extents_y, half_extents_z, activation_radius, player_acceleration, player_max_speed, player_brake_deceleration, player_brake_input_deceleration, player_turn_speed, player_pitch_speed, player_max_pitch, npc_speed, inactive_motion_scale, undock_offset) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
        rusqlite::params![
            snapshot.sector.sector_id,
            metadata.save_id,
            metadata.world_id,
            metadata.shard_id,
            i64::from(snapshot.sector.numeric_sector_id),
            i64::from(snapshot.sector.game_stock_mode),
            i64::from(snapshot.sector.is_planet_sector),
            blob(half.x),
            blob(half.y),
            blob(half.z),
            blob(config.activation_radius),
            blob(config.player_acceleration),
            blob(config.player_max_speed),
            blob(config.player_brake_deceleration),
            blob(config.player_brake_input_deceleration),
            blob(config.player_turn_speed),
            blob(config.player_pitch_speed),
            blob(config.player_max_pitch),
            blob(config.npc_speed),
            blob(config.inactive_motion_scale),
            blob(config.undock_offset)
        ],
    )?;

    // Parent rows first: stations and ships reference entities/sectors, and
    // station modules reference stations.
    for saved in &snapshot.entities {
        write_entity_parent(connection, snapshot, saved)?;
    }
    for saved in &snapshot.entities {
        match &saved.kind {
            EntityKindSnapshot::Ship(ship) => write_ship(connection, snapshot, saved, ship)?,
            EntityKindSnapshot::Station(station) => {
                write_station(connection, snapshot, saved, station)?
            }
        }
    }
    for container in &snapshot.freight {
        container.write(connection)?;
    }
    for site in &snapshot.construction {
        site.write(connection)?;
    }
    for mooring in &snapshot.moorings {
        mooring.write(connection)?;
    }
    for stack in &snapshot.terminal_stock {
        stack.write(connection)?;
    }
    snapshot.industry.write(connection)?;
    snapshot.flights.write(connection)?;
    snapshot.gas.write(connection)?;
    for station in &snapshot.installations {
        station.write(connection)?;
    }
    snapshot.combat.write(connection)?;
    snapshot.ordnance.write(connection)?;
    snapshot.fleet.write(connection)?;
    snapshot.shields.write(connection)?;
    crate::revision::write(connection, snapshot.rules_revision)?;
    write_commands(connection, snapshot)?;
    write_legacy_mappings(connection, snapshot)?;
    write_rng_streams(connection, snapshot)?;
    Ok(())
}

fn write_entity_parent(
    connection: &Connection,
    snapshot: &M2Snapshot,
    saved: &EntitySnapshot,
) -> Result<()> {
    let metadata = &snapshot.metadata;
    let content = &metadata.content;
    let position = saved.position;
    let velocity = saved.velocity;
    connection.execute(
        "INSERT INTO entities(entity_id, sector_id, sector_ordinal, entity_kind, position_x, position_y, position_z, velocity_x, velocity_y, velocity_z, heading_yaw, heading_pitch, activity, legacy_role, legacy_ordinal, registry_ship_ordinal, registry_station_ordinal, registry_npc_ordinal, has_player_marker) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        rusqlite::params![
            saved.entity_id,
            snapshot.sector.sector_id,
            usize_to_i64(saved.sector_ordinal, "sector_ordinal")?,
            match saved.kind {
                EntityKindSnapshot::Ship(_) => "ship",
                EntityKindSnapshot::Station(_) => "station",
            },
            blob(position.x),
            blob(position.y),
            blob(position.z),
            blob(velocity.x),
            blob(velocity.y),
            blob(velocity.z),
            blob(saved.heading_yaw),
            blob(saved.heading_pitch),
            saved.activity.as_str(),
            saved.legacy_role.as_str(),
            saved.legacy_ordinal.map(|value| value as i64),
            saved.registry_ship_ordinal.map(|value| value as i64),
            saved.registry_station_ordinal.map(|value| value as i64),
            saved.registry_npc_ordinal.map(|value| value as i64),
            saved.has_player_marker
        ],
    )?;
    match &saved.kind {
        EntityKindSnapshot::Ship(ship) => {
            connection.execute(
                "INSERT INTO ships(ship_id, sector_id, class_id, content_id, content_version, content_hash, faction_id, has_player_marker, is_player_controlled, is_sector_player, control_mode, module_next_instance_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, NULL, NULL, NULL, ?8)",
                rusqlite::params![
                    saved.entity_id,
                    snapshot.sector.sector_id,
                    ship.class_id,
                    content.content_id,
                    content.content_version,
                    content.content_hash,
                    saved.has_player_marker,
                    ship.modules.next_instance_id.to_string()
                ],
            )?;
        }
        EntityKindSnapshot::Station(station) => {
            connection.execute(
                "INSERT INTO stations(station_id, sector_id, docking_radius, station_type_id, station_complex_id, faction_id, station_module_next_instance_id, buffer_volume, buffer_mass) VALUES (?1, ?2, ?3, NULL, NULL, NULL, ?4, ?5, ?6)",
                rusqlite::params![
                    saved.entity_id,
                    snapshot.sector.sector_id,
                    blob(station.docking_radius),
                    station.modules.next_instance_id.to_string(),
                    blob(station.buffer_volume),
                    blob(station.buffer_mass)
                ],
            )?;
        }
    }
    Ok(())
}

fn write_ship(
    connection: &Connection,
    snapshot: &M2Snapshot,
    saved: &EntitySnapshot,
    ship: &ShipSnapshot,
) -> Result<()> {
    let state = &ship.state;
    ship.motion.write(connection, &saved.entity_id)?;
    if let Some(salvage) = &ship.salvage {
        salvage.write(connection, &saved.entity_id)?;
    }
    if let Some(equipment) = &ship.equipment {
        equipment.write(connection, &saved.entity_id)?;
    }
    if let Some(docks) = &ship.docks {
        docks.write(connection, &saved.entity_id)?;
    }
    if let Some(coupling) = &ship.coupling {
        coupling.write(connection, &saved.entity_id)?;
    }
    connection.execute(
        "INSERT INTO ship_state(ship_id, hull, hull_max, mass_dry, reference_mass, module_mass, cargo_mass, total_mass, mass_factor, propulsion_supply_ratio, last_propulsion_demand) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        rusqlite::params![
            saved.entity_id,
            blob(state.hull),
            blob(state.hull_max),
            blob(state.mass_dry),
            blob(state.reference_mass),
            blob(state.module_mass),
            blob(state.cargo_mass),
            blob(state.total_mass),
            blob(state.mass_factor),
            blob(state.propulsion_supply_ratio),
            blob(state.last_propulsion_demand)
        ],
    )?;
    let legacy = ship.control.legacy;
    let component = ship.control.component;
    if legacy.is_some() || component.is_some() || ship.docked_to.is_some() {
        connection.execute(
            "INSERT INTO control_state(ship_id, docked_to_entity_id, legacy_throttle, legacy_turn, legacy_pitch, legacy_dock_requested, component_throttle, component_turn, component_pitch, component_dock_requested) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                saved.entity_id,
                ship.docked_to,
                legacy.map(|input| blob(input.throttle)),
                legacy.map(|input| blob(input.turn)),
                legacy.map(|input| blob(input.pitch)),
                legacy.map(|input| input.dock_requested),
                component.map(|input| blob(input.throttle)),
                component.map(|input| blob(input.turn)),
                component.map(|input| blob(input.pitch)),
                component.map(|input| input.dock_requested)
            ],
        )?;
    }
    if let Some(npc) = &ship.npc {
        connection.execute(
            "INSERT INTO npc_motion_state(ship_id, waypoint_0_x, waypoint_0_y, waypoint_0_z, waypoint_1_x, waypoint_1_y, waypoint_1_z, target_index, arrival_radius) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                saved.entity_id,
                blob(npc.waypoints[0].x),
                blob(npc.waypoints[0].y),
                blob(npc.waypoints[0].z),
                blob(npc.waypoints[1].x),
                blob(npc.waypoints[1].y),
                blob(npc.waypoints[1].z),
                npc.target_index as i64,
                blob(npc.arrival_radius)
            ],
        )?;
    }

    for (ordinal, module) in ship.modules.modules.iter().enumerate() {
        write_ship_module(
            connection,
            snapshot,
            saved,
            module,
            "installed",
            ordinal,
            ordinal,
        )?;
    }
    for (ordinal, stowed) in ship.modules.stowed_modules.iter().enumerate() {
        write_ship_module(
            connection,
            snapshot,
            saved,
            &stowed.module,
            "stowed",
            ordinal,
            stowed.installed_index,
        )?;
        if let Some(hardpoint) = &stowed.hardpoint {
            write_weapon(connection, snapshot, hardpoint)?;
        }
    }
    for hardpoint in &ship.modules.hardpoints {
        write_weapon(connection, snapshot, hardpoint)?;
    }
    if let Some(miner) = &ship.miner {
        crate::inactive::write_active_miner(connection, &saved.entity_id, miner)?;
    }
    write_cargo(connection, snapshot, &ship.cargo)?;
    write_energy(connection, snapshot, saved, &ship.energy)?;
    Ok(())
}

fn write_ship_module(
    connection: &Connection,
    snapshot: &M2Snapshot,
    saved: &EntitySnapshot,
    module: &ModuleInstanceSnapshot,
    state: &str,
    ordinal: usize,
    installed_index: usize,
) -> Result<()> {
    let content = &snapshot.metadata.content;
    connection.execute(
        "INSERT INTO ship_modules(module_instance_id, ship_id, definition_id, content_id, content_version, content_hash, slot_id, slot_kind, slot_ordinal, installation_state, installation_ordinal, installed_index, hull, active) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        rusqlite::params![
            module.stable_id,
            saved.entity_id,
            module.definition_id,
            content.content_id,
            content.content_version,
            content.content_hash,
            module.slot.slot_id,
            module.slot.slot_kind.as_str(),
            module.slot.ordinal as i64,
            state,
            ordinal as i64,
            installed_index as i64,
            blob(module.hull),
            module.active
        ],
    )?;
    Ok(())
}

fn write_station(
    connection: &Connection,
    snapshot: &M2Snapshot,
    saved: &EntitySnapshot,
    station: &StationSnapshot,
) -> Result<()> {
    let content = &snapshot.metadata.content;
    connection.execute(
        "INSERT INTO station_hull(station_id, hull, hull_max) VALUES (?1, ?2, ?3)",
        rusqlite::params![
            saved.entity_id,
            blob(station.hull.hull),
            blob(station.hull.hull_max)
        ],
    )?;
    for (ordinal, module) in station.modules.modules.iter().enumerate() {
        connection.execute(
            "INSERT INTO station_modules(station_id, module_instance_id, definition_id, content_id, content_version, content_hash, installation_ordinal, hull, active, repair_enabled, repair_target_entity_id, repair_target_module_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            rusqlite::params![
                saved.entity_id,
                module.stable_id,
                module.definition_id,
                content.content_id,
                content.content_version,
                content.content_hash,
                ordinal as i64,
                blob(module.hull),
                module.active,
                module.repair.enabled,
                module.repair.target.as_ref().map(|target| &target.ship_id),
                module.repair.target.as_ref().and_then(|target| target.target_module.as_ref().map(|module| &module.stable_id))
            ],
        )?;
        if module.definition_id == "production_bay" || !production_is_default(&module.production) {
            connection.execute(
                "INSERT INTO production_runtime(station_module_id, station_id, recipe_id, content_id, content_version, content_hash, running, enabled, progress_seconds, energy_invested, completed, pending_reported) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                rusqlite::params![
                    module.stable_id,
                    saved.entity_id,
                    module.production.recipe_id,
                    content.content_id,
                    content.content_version,
                    content.content_hash,
                    module.production.running,
                    module.production.enabled,
                    blob(module.production.progress_seconds),
                    blob(module.production.energy_invested),
                    module.production.completed,
                    module.production.pending_reported
                ],
            )?;
            for (ordinal, stack) in module.production.reserved_inputs.iter().enumerate() {
                connection.execute(
                    "INSERT INTO production_reservations(station_module_id, station_id, stack_ordinal, resource_id, content_id, content_version, content_hash, quantity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        module.stable_id,
                        saved.entity_id,
                        ordinal as i64,
                        stack.resource_id,
                        content.content_id,
                        content.content_version,
                        content.content_hash,
                        blob(stack.quantity)
                    ],
                )?;
            }
            for (ordinal, stack) in module.production.pending_outputs.iter().enumerate() {
                connection.execute(
                    "INSERT INTO pending_outputs(station_module_id, station_id, output_ordinal, resource_id, content_id, content_version, content_hash, quantity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        module.stable_id,
                        saved.entity_id,
                        ordinal as i64,
                        stack.resource_id,
                        content.content_id,
                        content.content_version,
                        content.content_hash,
                        blob(stack.quantity)
                    ],
                )?;
            }
        }
    }
    write_weapon(connection, snapshot, &station.defense)?;
    write_cargo(connection, snapshot, &station.inventory.cargo)?;
    connection.execute(
        "INSERT INTO station_inventories(station_inventory_id, station_id, cargo_hold_id, content_id, content_version, content_hash, allow_load, allow_unload, allowed_classes, offered_classes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            station.inventory.inventory_id,
            saved.entity_id,
            station.inventory.cargo.hold_id,
            content.content_id,
            content.content_version,
            content.content_hash,
            station.inventory.allow_load,
            station.inventory.allow_unload,
            encode_strings(station.inventory.allowed_classes.iter().map(String::as_str)),
            encode_strings(station.inventory.offered_classes.iter().map(String::as_str))
        ],
    )?;
    write_energy(connection, snapshot, saved, &station.energy)?;
    Ok(())
}

fn production_is_default(production: &crate::snapshot::ProductionSnapshot) -> bool {
    production.recipe_id.is_none()
        && !production.running
        && !production.enabled
        && production.progress_seconds.0 == 0
        && production.energy_invested.0 == 0
        && production.reserved_inputs.is_empty()
        && production.pending_outputs.is_empty()
        && !production.completed
        && !production.pending_reported
}

fn write_weapon(
    connection: &Connection,
    snapshot: &M2Snapshot,
    weapon: &WeaponRuntimeSnapshot,
) -> Result<()> {
    let content = &snapshot.metadata.content;
    let aim = weapon.aim;
    connection.execute(
        "INSERT INTO weapon_runtime(weapon_runtime_id, owner_entity_id, state_scope, slot_id, slot_ordinal, definition_id, module_instance_id, target_entity_id, content_id, content_version, content_hash, auto_acquire, enabled, triggered, aim_x, aim_y, aim_z, charge, cooldown_remaining, ammo, energy_demand) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
        rusqlite::params![
            weapon.runtime_id,
            weapon.owner_id,
            weapon.scope.as_str(),
            weapon.slot_id,
            weapon.slot_ordinal as i64,
            weapon.definition_id,
            weapon.module.as_ref().map(|module| &module.stable_id),
            weapon.target,
            content.content_id,
            content.content_version,
            content.content_hash,
            weapon.auto_acquire,
            weapon.enabled,
            weapon.triggered,
            blob(aim.x),
            blob(aim.y),
            blob(aim.z),
            blob(weapon.charge),
            blob(weapon.cooldown_remaining),
            weapon.ammo,
            weapon.energy_demand.map(blob)
        ],
    )?;
    weapon.progress.write(connection, &weapon.runtime_id)
}

fn write_cargo(
    connection: &Connection,
    snapshot: &M2Snapshot,
    cargo: &CargoHoldSnapshot,
) -> Result<()> {
    let content = &snapshot.metadata.content;
    connection.execute(
        "INSERT INTO cargo_holds(cargo_hold_id, owner_entity_id, hold_kind, volume_capacity, mass_capacity) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            cargo.hold_id,
            cargo.owner_id,
            cargo.kind.as_str(),
            blob(cargo.volume_capacity),
            blob(cargo.mass_capacity)
        ],
    )?;
    for (ordinal, stack) in cargo.stacks.iter().enumerate() {
        connection.execute(
            "INSERT INTO cargo_stacks(cargo_hold_id, stack_ordinal, resource_id, content_id, content_version, content_hash, quantity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                cargo.hold_id,
                ordinal as i64,
                stack.resource_id,
                content.content_id,
                content.content_version,
                content.content_hash,
                blob(stack.quantity)
            ],
        )?;
    }
    Ok(())
}

fn write_energy(
    connection: &Connection,
    snapshot: &M2Snapshot,
    saved: &EntitySnapshot,
    energy: &crate::snapshot::EnergyStateSnapshot,
) -> Result<()> {
    connection.execute(
        "INSERT INTO energy_states(owner_entity_id, stored, capacity, generation_rate, last_generation, last_requested, last_allocated, last_stored_before, last_curtailed, propulsion_supply_ratio, station_module_limits_enforced) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        rusqlite::params![
            saved.entity_id,
            blob(energy.stored),
            blob(energy.capacity),
            blob(energy.generation_rate),
            blob(energy.last_generation),
            blob(energy.last_requested),
            blob(energy.last_allocated),
            blob(energy.last_stored_before),
            blob(energy.last_curtailed),
            blob(energy.propulsion_supply_ratio),
            energy.station_module_limits_enforced
        ],
    )?;
    for (ordinal, consumer) in energy.consumers.iter().enumerate() {
        write_consumer(connection, snapshot, saved, consumer, ordinal)?;
    }
    Ok(())
}

fn write_consumer(
    connection: &Connection,
    snapshot: &M2Snapshot,
    saved: &EntitySnapshot,
    consumer: &ConsumerSnapshot,
    ordinal: usize,
) -> Result<()> {
    let (kind, entity_id, module_id, slot_id, slot_ordinal) = match &consumer.id {
        ConsumerIdSnapshot::Propulsion => ("propulsion", None, None, None, None),
        ConsumerIdSnapshot::Module { owner_id, module } => (
            "module",
            Some(owner_id.clone()),
            Some(module.stable_id.clone()),
            None,
            None,
        ),
        ConsumerIdSnapshot::Hardpoint { owner_id, slot } => (
            "hardpoint",
            Some(owner_id.clone()),
            None,
            Some(slot.slot_id.clone()),
            Some(slot.ordinal as i64),
        ),
        ConsumerIdSnapshot::Shield { owner_id } => {
            ("shield", Some(owner_id.clone()), None, None, None)
        }
        ConsumerIdSnapshot::StationDefense { owner_id } => {
            ("station_defense", Some(owner_id.clone()), None, None, None)
        }
        ConsumerIdSnapshot::StationModule { owner_id, module } => (
            "station_module",
            Some(owner_id.clone()),
            Some(module.stable_id.clone()),
            None,
            None,
        ),
    };
    connection.execute(
        "INSERT INTO energy_allocations(owner_entity_id, tick, consumer_key, consumer_kind, consumer_entity_id, consumer_module_id, consumer_slot_id, consumer_slot_ordinal, consumer_ordinal, priority, definition_order, requested_rate, requested_energy, allocated_energy, allocated_rate, supply_ratio) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        rusqlite::params![
            saved.entity_id,
            u64_to_i64(snapshot.metadata.tick, "tick")?,
            consumer.consumer_key,
            kind,
            entity_id,
            module_id,
            slot_id,
            slot_ordinal,
            ordinal as i64,
            consumer.priority as i64,
            consumer.definition_order as i64,
            blob(consumer.requested_rate),
            blob(consumer.requested_energy),
            blob(consumer.allocated_energy),
            blob(consumer.allocated_rate),
            blob(consumer.supply_ratio)
        ],
    )?;
    Ok(())
}

#[derive(Default)]
struct CommandColumns {
    ship: Option<String>,
    station: Option<String>,
    owner: Option<String>,
    target: Option<String>,
    definition: Option<String>,
    resource: Option<String>,
    recipe: Option<String>,
    slot: Option<String>,
    slot_kind: Option<String>,
    slot_ordinal: Option<usize>,
    module: Option<String>,
    repair_module: Option<String>,
    target_module: Option<String>,
    quantity: Option<F32Bits>,
    direction: Option<navpoint_simulation::CargoTransferDirection>,
    flag: Option<bool>,
}

fn write_commands(connection: &Connection, snapshot: &M2Snapshot) -> Result<()> {
    let metadata = &snapshot.metadata;
    let content = &metadata.content;
    for command in &snapshot.commands {
        let mut columns = CommandColumns::default();
        match &command.command {
            CommandState::CargoTransfer {
                ship_id,
                station_id,
                resource_id,
                quantity,
                direction,
                ..
            } => {
                columns.ship = Some(ship_id.clone());
                columns.station = Some(station_id.clone());
                columns.resource = Some(resource_id.clone());
                columns.quantity = Some(*quantity);
                columns.direction = Some(*direction);
            }
            CommandState::MountModule {
                ship_id,
                definition_id,
                slot,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = Some(definition_id.clone());
                set_slot(&mut columns, slot);
            }
            CommandState::SwapWeapon {
                ship_id,
                definition_id,
                slot,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = definition_id.clone();
                set_slot(&mut columns, slot);
            }
            CommandState::SwapReactor {
                ship_id,
                definition_id,
                slot,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = Some(definition_id.clone());
                set_slot(&mut columns, slot);
            }
            CommandState::SetTurretMode { ship_id, mode } => {
                columns.ship = Some(ship_id.clone());
                // The mode takes the column of the definition.
                columns.definition = Some(mode.clone());
            }
            CommandState::UnmountModule { ship_id, module } => {
                columns.ship = Some(ship_id.clone());
                columns.module = Some(module.stable_id.clone());
            }
            CommandState::SetModuleActive {
                ship_id,
                module,
                active,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.module = Some(module.stable_id.clone());
                columns.flag = Some(*active);
            }
            CommandState::AssignTarget {
                owner_id,
                slot,
                target,
            } => {
                columns.owner = Some(owner_id.clone());
                columns.target = target.clone();
                set_slot(&mut columns, slot);
            }
            CommandState::SetWeaponEnabled {
                ship_id,
                slot,
                enabled,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.flag = Some(*enabled);
                set_slot(&mut columns, slot);
            }
            CommandState::SetWeaponTrigger {
                ship_id,
                slot,
                triggered,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.flag = Some(*triggered);
                set_slot(&mut columns, slot);
            }
            CommandState::SetStationDefenseEnabled {
                station_id,
                enabled,
            } => {
                columns.station = Some(station_id.clone());
                columns.flag = Some(*enabled);
            }
            CommandState::SetStationDefenseTrigger {
                station_id,
                triggered,
            } => {
                columns.station = Some(station_id.clone());
                columns.flag = Some(*triggered);
            }
            CommandState::SetStationDefenseTarget { station_id, target } => {
                columns.station = Some(station_id.clone());
                columns.target = target.clone();
            }
            CommandState::SetStationModuleActive {
                station_id,
                module,
                active,
            } => {
                columns.station = Some(station_id.clone());
                columns.module = Some(module.stable_id.clone());
                columns.flag = Some(*active);
            }
            CommandState::RequestRepair {
                station_id,
                ship_id,
                repair_module,
                target_module,
            } => {
                columns.station = Some(station_id.clone());
                columns.ship = Some(ship_id.clone());
                columns.repair_module = repair_module
                    .as_ref()
                    .map(|module| module.stable_id.clone());
                columns.target_module = target_module
                    .as_ref()
                    .map(|module| module.stable_id.clone());
            }
            CommandState::CancelRepair { station_id, module } => {
                columns.station = Some(station_id.clone());
                columns.module = Some(module.stable_id.clone());
            }
            CommandState::StartProduction {
                station_id,
                module,
                recipe_id,
            } => {
                columns.station = Some(station_id.clone());
                columns.module = Some(module.stable_id.clone());
                columns.recipe = recipe_id.clone();
            }
            CommandState::SetProductionEnabled {
                station_id,
                module,
                enabled,
            } => {
                columns.station = Some(station_id.clone());
                columns.module = Some(module.stable_id.clone());
                columns.flag = Some(*enabled);
            }
            CommandState::Couple {
                ship_id,
                partner_id,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.target = Some(partner_id.clone());
            }
            CommandState::BoardShip {
                ship_id,
                partner_id,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.target = Some(partner_id.clone());
            }
            CommandState::Uncouple { ship_id } => {
                columns.ship = Some(ship_id.clone());
            }
            CommandState::Fleet {
                ship_id,
                action,
                target_id,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = Some(action.clone());
                columns.target = target_id.clone();
            }
            CommandState::OrderBuild {
                ship_id,
                builder,
                product,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = Some(builder.to_string());
                columns.resource = Some(product.clone());
            }
            CommandState::DeliverBuildMaterial {
                ship_id,
                builder,
                slot,
                from_stock,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = Some(builder.to_string());
                columns.slot_ordinal = Some(*slot as usize);
                columns.flag = Some(*from_stock);
            }
            CommandState::CancelBuild {
                ship_id,
                builder,
                slot,
            }
            | CommandState::TakeOverShip {
                ship_id,
                builder,
                slot,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.definition = Some(builder.to_string());
                columns.slot_ordinal = Some(*slot as usize);
            }
            CommandState::AcceptOrder { ship_id, order }
            | CommandState::ReturnOrder { ship_id, order } => {
                columns.ship = Some(ship_id.clone());
                columns.slot_ordinal = Some(*order as usize);
            }
            CommandState::HandOutContainer { ship_id, container } => {
                columns.ship = Some(ship_id.clone());
                columns.slot_ordinal = Some(*container as usize);
            }
            CommandState::ContainerTransfer {
                ship_id,
                container,
                resource_id,
                quantity,
                direction,
            } => {
                columns.ship = Some(ship_id.clone());
                columns.slot_ordinal = Some(*container as usize);
                columns.resource = Some(resource_id.clone());
                columns.quantity = Some(*quantity);
                columns.direction = Some(*direction);
            }
        }
        let payload = encode_command(&command.command);
        let actual_hash = crate::schema::sha256_hex(&payload);
        if actual_hash != command.payload_hash {
            return Err(PersistenceError::ChecksumMismatch {
                expected: command.payload_hash.clone(),
                actual: actual_hash,
            });
        }
        connection.execute(
            "INSERT INTO command_queue(world_id, shard_id, queue_sequence, save_id, sector_id, command_id, enqueued_tick, command_type, phase, payload, payload_hash, issuer_id, idempotency_key, ship_entity_id, station_entity_id, owner_entity_id, target_entity_id, definition_id, resource_id, recipe_id, slot_id, slot_kind, slot_ordinal, module_instance_id, repair_module_instance_id, target_module_instance_id, quantity, direction, flag_value, content_id, content_version, content_hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32)",
            rusqlite::params![
                metadata.world_id,
                metadata.shard_id,
                command.sequence as i64,
                metadata.save_id,
                metadata.sector_id,
                command.metadata.command_id,
                u64_to_i64(command.metadata.enqueued_tick, "enqueued_tick")?,
                command.command.command_type(),
                command.command.phase(),
                payload,
                command.payload_hash,
                command.metadata.issuer_id,
                command.metadata.idempotency_key,
                columns.ship,
                columns.station,
                columns.owner,
                columns.target,
                columns.definition,
                columns.resource,
                columns.recipe,
                columns.slot,
                columns.slot_kind,
                columns.slot_ordinal.map(|value| value as i64),
                columns.module,
                columns.repair_module,
                columns.target_module,
                columns.quantity.map(blob),
                columns.direction.map(|value| match value {
                    navpoint_simulation::CargoTransferDirection::Load => "load",
                    navpoint_simulation::CargoTransferDirection::Unload => "unload",
                }),
                columns.flag,
                content.content_id,
                content.content_version,
                content.content_hash
            ],
        )?;
    }
    Ok(())
}

fn set_slot(columns: &mut CommandColumns, slot: &crate::snapshot::SlotSnapshot) {
    columns.slot = Some(slot.slot_id.clone());
    columns.slot_kind = Some(slot.slot_kind.as_str().to_string());
    columns.slot_ordinal = Some(slot.ordinal);
}

fn write_legacy_mappings(connection: &Connection, snapshot: &M2Snapshot) -> Result<()> {
    for saved in &snapshot.entities {
        match &saved.kind {
            EntityKindSnapshot::Ship(ship) => {
                for module in ship.modules.modules.iter().chain(
                    ship.modules
                        .stowed_modules
                        .iter()
                        .map(|stowed| &stowed.module),
                ) {
                    insert_legacy(
                        connection,
                        snapshot,
                        &saved.entity_id,
                        "ship_module_local_id",
                        module.local_id,
                        &module.stable_id,
                    )?;
                }
            }
            EntityKindSnapshot::Station(station) => {
                insert_legacy(
                    connection,
                    snapshot,
                    &saved.entity_id,
                    "station_local_id",
                    station.legacy_local_id,
                    &saved.entity_id,
                )?;
                for module in &station.modules.modules {
                    insert_legacy(
                        connection,
                        snapshot,
                        &saved.entity_id,
                        "station_module_local_id",
                        module.local_id,
                        &module.stable_id,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn insert_legacy(
    connection: &Connection,
    snapshot: &M2Snapshot,
    owner_id: &str,
    kind: &str,
    local_id: u64,
    stable_id: &str,
) -> Result<()> {
    connection.execute(
        "INSERT INTO legacy_id_mappings(save_id, owner_id, legacy_kind, legacy_id, new_stable_id, migration_id) VALUES (?1, ?2, ?3, ?4, ?5, NULL)",
        rusqlite::params![
            snapshot.metadata.save_id,
            owner_id,
            kind,
            local_id.to_string(),
            stable_id
        ],
    )?;
    Ok(())
}

fn write_rng_streams(connection: &Connection, snapshot: &M2Snapshot) -> Result<()> {
    for stream in &snapshot.metadata.rng_streams {
        connection.execute(
            "INSERT INTO rng_streams(world_id, shard_id, rng_stream_id, save_id, algorithm_version, state_words, counter, draw_count, tick) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                snapshot.metadata.world_id,
                snapshot.metadata.shard_id,
                stream.rng_stream_id,
                snapshot.metadata.save_id,
                stream.algorithm_version,
                encode_u32_words(&stream.state_words),
                u64_to_i64(stream.counter, "rng counter")?,
                u64_to_i64(stream.draw_count, "rng draw_count")?,
                u64_to_i64(stream.tick, "rng tick")?
            ],
        )?;
    }
    Ok(())
}

fn blob(value: F32Bits) -> Vec<u8> {
    value.0.to_le_bytes().to_vec()
}
