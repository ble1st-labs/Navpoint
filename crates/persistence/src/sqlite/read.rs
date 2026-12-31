use std::collections::HashMap;

use rusqlite::{Connection, Params, Row};

use crate::codec::{
    decode_u32_words, i64_to_u64, i64_to_usize, read_blob_column, read_f32_column,
    read_optional_f32_column, read_string_array_column,
};
use crate::command::{CommandState, encode_command, parse_direction};
use crate::content::{
    CommandMetadata, ContentRef, RngStreamState, SaveMetadata, validate_row_content,
    validate_saved_content,
};
use crate::schema::SCHEMA_VERSION;
use crate::snapshot::{
    ActivitySnapshot, CargoHoldKind, CargoHoldSnapshot, CargoStackSnapshot, ConfigSnapshot,
    ConsumerIdSnapshot, ConsumerSnapshot, ControlInputSnapshot, ControlSnapshot,
    EnergyStateSnapshot, EntityKindSnapshot, EntitySnapshot, F32Bits, LegacyRole, M2Snapshot,
    ModuleInstanceSnapshot, ModuleInventorySnapshot, ModuleRef, NpcSnapshot, ProductionSnapshot,
    RepairSnapshot, RepairTargetSnapshot, SectorSnapshot, ShipSnapshot, ShipStateSnapshot,
    SlotKind, SlotSnapshot, StationHullSnapshot, StationInventorySnapshot,
    StationModuleInventorySnapshot, StationModuleSnapshot, StationSnapshot, Vec3Bits,
    WeaponRuntimeSnapshot, WeaponScope, consumer_key,
};
use crate::{PersistenceError, Result};

pub(super) fn read_snapshot(
    content: &Connection,
    save: &Connection,
) -> Result<(M2Snapshot, String)> {
    let meta = required_one(
        save,
        "SELECT * FROM save_meta ORDER BY save_id",
        [],
        |row| {
            Ok((
                SaveMetadata {
                    save_id: row.get("save_id")?,
                    world_id: row.get("world_id")?,
                    shard_id: row.get("shard_id")?,
                    sector_id: row.get("sector_id")?,
                    tick: i64_to_u64(row.get("tick")?, "tick")?,
                    game_version: row.get("game_version")?,
                    content_package_id: row.get("content_package_id")?,
                    content: ContentRef {
                        content_id: row.get("content_id")?,
                        content_version: row.get("content_version")?,
                        content_hash: row.get("content_hash")?,
                    },
                    seed_version: row.get("seed_version")?,
                    rng_streams: Vec::new(),
                    command_metadata: Vec::new(),
                },
                row.get::<_, i64>("schema_version")?,
                F32Bits::new(read_f32_column(row, "fixed_delta_seconds")?),
                row.get::<_, String>("checksum")?,
            ))
        },
    )?;
    let (mut metadata, schema_version, fixed_delta, checksum) = meta;
    if schema_version != SCHEMA_VERSION {
        return Err(PersistenceError::UnsupportedSchemaVersion(schema_version));
    }
    if fixed_delta.get().to_bits() != navpoint_simulation::FIXED_DELTA_SECONDS.to_bits() {
        return Err(PersistenceError::InvalidState(
            "save does not use the required 60 Hz fixed delta".to_string(),
        ));
    }
    let manifest = validate_saved_content(content, &metadata)?;
    let pinned_manifest = required_one(
        save,
        "SELECT * FROM content_package_manifest ORDER BY content_package_id, content_version",
        [],
        |row| {
            Ok((
                row.get::<_, String>("content_package_id")?,
                row.get::<_, i64>("content_version")?,
                row.get::<_, String>("content_id")?,
                row.get::<_, String>("content_hash")?,
                row.get::<_, String>("schema_scope")?,
                row.get::<_, String>("implementation_status")?,
                row.get::<_, String>("activation_status")?,
                row.get::<_, String>("seed_uri")?,
            ))
        },
    )?;
    if pinned_manifest.0 != manifest.content_package_id
        || pinned_manifest.1 != manifest.content_version
        || pinned_manifest.2 != manifest.content_id
        || pinned_manifest.3 != metadata.content.content_hash
        || pinned_manifest.4 != manifest.schema_scope
        || pinned_manifest.5 != manifest.implementation_status
        || pinned_manifest.6 != "pinned"
        || pinned_manifest.7 != manifest.seed_uri
    {
        return Err(PersistenceError::InvalidContentPackage(
            "save and content package manifests differ".to_string(),
        ));
    }

    let sector = required_one(
        save,
        "SELECT * FROM sectors WHERE save_id = ?1 ORDER BY sector_id",
        rusqlite::params![metadata.save_id],
        |row| read_sector(row, &metadata.sector_id),
    )?;
    let mappings = read_legacy_mappings(save, &metadata.save_id)?;
    let entity_rows = query_all(
        save,
        "SELECT * FROM entities WHERE sector_id = ?1 ORDER BY sector_ordinal",
        rusqlite::params![metadata.sector_id],
        |row| {
            let entity_id = row.get::<_, String>("entity_id")?;
            let kind = row.get::<_, String>("entity_kind")?;
            let kind = match kind.as_str() {
                "ship" => {
                    EntityKindSnapshot::Ship(read_ship(save, &metadata, &mappings, &entity_id)?)
                }
                "station" => EntityKindSnapshot::Station(read_station(
                    save, &metadata, &mappings, &entity_id,
                )?),
                other => {
                    return Err(PersistenceError::InvalidState(format!(
                        "unknown entity kind {other}"
                    )));
                }
            };
            Ok(EntitySnapshot {
                entity_id,
                sector_ordinal: i64_to_usize(row.get("sector_ordinal")?, "sector_ordinal")?,
                position: Vec3Bits {
                    x: bits(row, "position_x")?,
                    y: bits(row, "position_y")?,
                    z: bits(row, "position_z")?,
                },
                velocity: Vec3Bits {
                    x: bits(row, "velocity_x")?,
                    y: bits(row, "velocity_y")?,
                    z: bits(row, "velocity_z")?,
                },
                heading_yaw: bits(row, "heading_yaw")?,
                heading_pitch: bits(row, "heading_pitch")?,
                activity: ActivitySnapshot::parse(&row.get::<_, String>("activity")?)?,
                legacy_role: LegacyRole::parse(&row.get::<_, String>("legacy_role")?)?,
                legacy_ordinal: optional_usize(row, "legacy_ordinal")?,
                registry_ship_ordinal: optional_usize(row, "registry_ship_ordinal")?,
                registry_station_ordinal: optional_usize(row, "registry_station_ordinal")?,
                registry_npc_ordinal: optional_usize(row, "registry_npc_ordinal")?,
                has_player_marker: row.get("has_player_marker")?,
                kind,
            })
        },
    )?;
    for (index, entity) in entity_rows.iter().enumerate() {
        if entity.sector_ordinal != index {
            return Err(PersistenceError::InvalidState(
                "entity sector ordinals are not contiguous".to_string(),
            ));
        }
    }
    let commands = read_commands(save, &metadata, &mappings)?;
    metadata.command_metadata = commands
        .iter()
        .map(|command| command.metadata.clone())
        .collect();
    metadata.rng_streams = read_rng_streams(save, &metadata)?;
    let inactive_sectors = crate::inactive::read_inactive_sectors(save, &metadata.save_id)?;
    let asteroids =
        crate::inactive::read_active_asteroids(save, &metadata.save_id, sector.numeric_sector_id)?;
    let snapshot = M2Snapshot {
        metadata,
        sector,
        entities: entity_rows,
        commands,
        asteroids,
        freight: crate::motion::FreightSnapshot::read_all(save)?,
        terminal_stock: crate::motion::StockSnapshot::read_all(save)?,
        construction: crate::construction::BuildSiteSnapshot::read_all(save)?,
        industry: crate::industry::IndustrySnapshot::read(save)?,
        flights: crate::flights::FlightSnapshot::read(save)?,
        gas: crate::gas::GasSnapshot::read(save)?,
        moorings: crate::moorings::MooringSnapshot::read_all(save)?,
        fleet: crate::fleet_orders::FleetSnapshot::read(save)?,
        shields: crate::shields::ShieldSnapshot::read(save)?,
        installations: crate::installations::InstallationSnapshot::read_all(save)?,
        combat: crate::combat::CombatSnapshot::read(save)?,
        ordnance: crate::ordnance::OrdnanceSnapshot::read(save)?,
        rules_revision: crate::revision::read(save)?,
        inactive_sectors,
    };
    crate::snapshot::validate_snapshot_identifiers(&snapshot)?;
    Ok((snapshot, checksum))
}

fn read_sector(row: &Row<'_>, expected_sector_id: &str) -> Result<SectorSnapshot> {
    let sector_id = row.get::<_, String>("sector_id")?;
    if sector_id != expected_sector_id {
        return Err(PersistenceError::InvalidState(
            "sector ID differs from save metadata".to_string(),
        ));
    }
    let numeric_sector_id =
        u32::try_from(row.get::<_, i64>("numeric_sector_id")?).map_err(|_| {
            PersistenceError::InvalidState("numeric_sector_id out of range".to_string())
        })?;
    let game_stock_mode = row.get::<_, i64>("game_stock_mode")? != 0;
    let is_planet_sector = row.get::<_, i64>("is_planet_sector")? != 0;
    Ok(SectorSnapshot {
        sector_id,
        numeric_sector_id,
        game_stock_mode,
        is_planet_sector,
        half_extents: Vec3Bits {
            x: bits(row, "half_extents_x")?,
            y: bits(row, "half_extents_y")?,
            z: bits(row, "half_extents_z")?,
        },
        config: ConfigSnapshot {
            fixed_delta_seconds: F32Bits::new(navpoint_simulation::FIXED_DELTA_SECONDS),
            activation_radius: bits(row, "activation_radius")?,
            player_acceleration: bits(row, "player_acceleration")?,
            player_max_speed: bits(row, "player_max_speed")?,
            player_brake_deceleration: bits(row, "player_brake_deceleration")?,
            player_brake_input_deceleration: bits(row, "player_brake_input_deceleration")?,
            player_turn_speed: bits(row, "player_turn_speed")?,
            player_pitch_speed: bits(row, "player_pitch_speed")?,
            player_max_pitch: bits(row, "player_max_pitch")?,
            npc_speed: bits(row, "npc_speed")?,
            inactive_motion_scale: bits(row, "inactive_motion_scale")?,
            undock_offset: bits(row, "undock_offset")?,
        },
    })
}

#[derive(Default)]
struct LegacyMappings {
    ship_modules: HashMap<(String, String), u64>,
    station_modules: HashMap<(String, String), u64>,
    stations: HashMap<String, u64>,
}

impl LegacyMappings {
    fn ship_module(&self, owner: &str, stable: &str) -> Result<u64> {
        self.ship_modules
            .get(&(owner.to_string(), stable.to_string()))
            .copied()
            .ok_or_else(|| PersistenceError::MissingStableId(stable.to_string()))
    }

    fn station_module(&self, owner: &str, stable: &str) -> Result<u64> {
        self.station_modules
            .get(&(owner.to_string(), stable.to_string()))
            .copied()
            .ok_or_else(|| PersistenceError::MissingStableId(stable.to_string()))
    }
}

fn read_legacy_mappings(save: &Connection, save_id: &str) -> Result<LegacyMappings> {
    let mut mappings = LegacyMappings::default();
    let rows = query_all(
        save,
        "SELECT * FROM legacy_id_mappings WHERE save_id = ?1 ORDER BY owner_id, legacy_kind, legacy_id",
        rusqlite::params![save_id],
        |row| {
            Ok((
                row.get::<_, String>("owner_id")?,
                row.get::<_, String>("legacy_kind")?,
                row.get::<_, String>("legacy_id")?,
                row.get::<_, String>("new_stable_id")?,
            ))
        },
    )?;
    for (owner, kind, legacy_id, stable_id) in rows {
        let local_id = legacy_id.parse::<u64>().map_err(|_| {
            PersistenceError::InvalidState(format!("invalid legacy ID {legacy_id}"))
        })?;
        match kind.as_str() {
            "ship_module_local_id" => {
                insert_unique(&mut mappings.ship_modules, (owner, stable_id), local_id)?;
            }
            "station_module_local_id" => {
                insert_unique(&mut mappings.station_modules, (owner, stable_id), local_id)?;
            }
            "station_local_id" => {
                insert_unique(&mut mappings.stations, stable_id, local_id)?;
            }
            other => {
                return Err(PersistenceError::InvalidState(format!(
                    "forbidden or unknown legacy ID kind {other}"
                )));
            }
        }
    }
    Ok(mappings)
}

fn insert_unique<K: Eq + std::hash::Hash>(
    map: &mut HashMap<K, u64>,
    key: K,
    value: u64,
) -> Result<()> {
    if map.insert(key, value).is_some() {
        return Err(PersistenceError::DuplicateStableId(
            "legacy mapping".to_string(),
        ));
    }
    Ok(())
}

fn read_ship(
    save: &Connection,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    entity_id: &str,
) -> Result<ShipSnapshot> {
    let ship_row = required_one(
        save,
        "SELECT * FROM ships WHERE ship_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            validate_content_row(row, &metadata.content)?;
            Ok((
                row.get::<_, String>("class_id")?,
                row.get::<_, String>("module_next_instance_id")?,
                row.get::<_, bool>("has_player_marker")?,
            ))
        },
    )?;
    let next_instance_id = ship_row
        .1
        .parse::<u64>()
        .map_err(|_| PersistenceError::InvalidState("invalid ship module counter".to_string()))?;
    let state = required_one(
        save,
        "SELECT * FROM ship_state WHERE ship_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            Ok(ShipStateSnapshot {
                hull: bits(row, "hull")?,
                hull_max: bits(row, "hull_max")?,
                mass_dry: bits(row, "mass_dry")?,
                reference_mass: bits(row, "reference_mass")?,
                module_mass: bits(row, "module_mass")?,
                cargo_mass: bits(row, "cargo_mass")?,
                total_mass: bits(row, "total_mass")?,
                mass_factor: bits(row, "mass_factor")?,
                propulsion_supply_ratio: bits(row, "propulsion_supply_ratio")?,
                last_propulsion_demand: bits(row, "last_propulsion_demand")?,
            })
        },
    )?;
    let control = query_one(
        save,
        "SELECT * FROM control_state WHERE ship_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            let legacy = if row.get::<_, Option<Vec<u8>>>("legacy_throttle")?.is_some() {
                Some(read_control_input(row, "legacy")?)
            } else {
                None
            };
            let component = if row
                .get::<_, Option<Vec<u8>>>("component_throttle")?
                .is_some()
            {
                Some(read_control_input(row, "component")?)
            } else {
                None
            };
            Ok((
                ControlSnapshot { legacy, component },
                row.get::<_, Option<String>>("docked_to_entity_id")?,
            ))
        },
    )?
    .unwrap_or_default();
    let npc = query_one(
        save,
        "SELECT * FROM npc_motion_state WHERE ship_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            Ok(NpcSnapshot {
                waypoints: [
                    Vec3Bits {
                        x: bits(row, "waypoint_0_x")?,
                        y: bits(row, "waypoint_0_y")?,
                        z: bits(row, "waypoint_0_z")?,
                    },
                    Vec3Bits {
                        x: bits(row, "waypoint_1_x")?,
                        y: bits(row, "waypoint_1_y")?,
                        z: bits(row, "waypoint_1_z")?,
                    },
                ],
                target_index: i64_to_usize(row.get("target_index")?, "target_index")?,
                arrival_radius: bits(row, "arrival_radius")?,
            })
        },
    )?;
    let miner = crate::inactive::read_active_miner(save, entity_id)?;
    let modules = read_ship_modules(save, metadata, mappings, entity_id, next_instance_id)?;
    let cargo = read_cargo(save, metadata, entity_id, CargoHoldKind::Ship)?;
    let energy = read_energy(save, metadata, mappings, entity_id)?;
    let _ = ship_row.2;
    Ok(ShipSnapshot {
        class_id: ship_row.0,
        state,
        control: control.0,
        docked_to: control.1,
        npc,
        miner,
        modules,
        cargo,
        energy,
        motion: crate::motion::MotionSnapshot::read(save, entity_id)?,
        salvage: crate::motion::SalvageSnapshot::read(save, entity_id)?,
        docks: crate::motion::DockSnapshot::read(save, entity_id)?,
        coupling: crate::motion::CouplingSnapshot::read(save, entity_id)?,
        equipment: crate::equipment::EquipmentSnapshot::read(save, entity_id)?,
    })
}

fn read_control_input(row: &Row<'_>, prefix: &str) -> Result<ControlInputSnapshot> {
    Ok(ControlInputSnapshot {
        throttle: bits(row, &format!("{prefix}_throttle"))?,
        turn: bits(row, &format!("{prefix}_turn"))?,
        pitch: bits(row, &format!("{prefix}_pitch"))?,
        dock_requested: row
            .get::<_, Option<bool>>(format!("{prefix}_dock_requested").as_str())?
            .ok_or_else(|| PersistenceError::InvalidState("dock request is missing".to_string()))?,
    })
}

fn read_ship_modules(
    save: &Connection,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    entity_id: &str,
    next_instance_id: u64,
) -> Result<ModuleInventorySnapshot> {
    let rows = query_all(
        save,
        "SELECT * FROM ship_modules WHERE ship_id = ?1 ORDER BY installation_state, installation_ordinal",
        rusqlite::params![entity_id],
        |row| {
            validate_content_row(row, &metadata.content)?;
            let module = ModuleInstanceSnapshot {
                stable_id: row.get("module_instance_id")?,
                local_id: 0,
                definition_id: row.get("definition_id")?,
                slot: SlotSnapshot {
                    slot_id: row.get("slot_id")?,
                    slot_kind: SlotKind::parse(&row.get::<_, String>("slot_kind")?)?,
                    ordinal: i64_to_usize(row.get("slot_ordinal")?, "slot_ordinal")?,
                },
                hull: bits(row, "hull")?,
                active: row.get("active")?,
            };
            let module = ModuleInstanceSnapshot {
                local_id: mappings.ship_module(entity_id, &module.stable_id)?,
                ..module
            };
            Ok((
                module,
                row.get::<_, String>("installation_state")?,
                i64_to_usize(row.get("installed_index")?, "installed_index")?,
            ))
        },
    )?;
    let mut modules = Vec::new();
    let mut stowed = Vec::new();
    for (module, state, installed_index) in rows {
        match state.as_str() {
            "installed" => modules.push(module),
            "stowed" => stowed.push((module, installed_index)),
            other => {
                return Err(PersistenceError::InvalidState(format!(
                    "unknown module installation state {other}"
                )));
            }
        }
    }
    let weapon_rows = query_all(
        save,
        "SELECT * FROM weapon_runtime WHERE owner_entity_id = ?1 ORDER BY state_scope, slot_ordinal, weapon_runtime_id",
        rusqlite::params![entity_id],
        |row| read_weapon(save, row, metadata, mappings, ModuleOwner::Ship),
    )?;
    let mut current = weapon_rows
        .iter()
        .filter(|weapon| weapon.scope == WeaponScope::Current)
        .cloned()
        .collect::<Vec<_>>();
    current.sort_by_key(|weapon| weapon.slot_ordinal);
    let mut stowed_weapons = weapon_rows
        .into_iter()
        .filter(|weapon| weapon.scope == WeaponScope::Stowed)
        .collect::<Vec<_>>();
    let stowed_modules = stowed
        .into_iter()
        .map(|(module, installed_index)| {
            let position = stowed_weapons
                .iter()
                .position(|weapon| {
                    weapon
                        .module
                        .as_ref()
                        .is_some_and(|candidate| candidate.stable_id == module.stable_id)
                })
                .map(|index| stowed_weapons.remove(index));
            Ok(crate::snapshot::StowedModuleSnapshot {
                hardpoint: position,
                module,
                installed_index,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    if !stowed_weapons.is_empty() {
        return Err(PersistenceError::InvalidState(
            "stowed weapon has no matching module".to_string(),
        ));
    }
    Ok(ModuleInventorySnapshot {
        modules,
        stowed_modules,
        hardpoints: current,
        next_instance_id,
    })
}

#[derive(Clone, Copy)]
enum ModuleOwner {
    Ship,
    Station,
}

fn read_weapon(
    save: &Connection,
    row: &Row<'_>,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    owner: ModuleOwner,
) -> Result<WeaponRuntimeSnapshot> {
    validate_content_row(row, &metadata.content)?;
    let owner_id = row.get::<_, String>("owner_entity_id")?;
    let module = row
        .get::<_, Option<String>>("module_instance_id")?
        .map(|stable_id| -> Result<ModuleRef> {
            let local_id = match owner {
                ModuleOwner::Ship => mappings.ship_module(&owner_id, &stable_id)?,
                ModuleOwner::Station => mappings.station_module(&owner_id, &stable_id)?,
            };
            Ok(ModuleRef {
                stable_id,
                local_id,
            })
        })
        .transpose()?;
    let runtime_id = row.get::<_, String>("weapon_runtime_id")?;
    Ok(WeaponRuntimeSnapshot {
        progress: crate::combat::WeaponProgress::read(save, &runtime_id)?,
        runtime_id,
        owner_id,
        scope: WeaponScope::parse(&row.get::<_, String>("state_scope")?)?,
        slot_id: row.get("slot_id")?,
        slot_ordinal: i64_to_usize(row.get("slot_ordinal")?, "slot_ordinal")?,
        definition_id: row.get("definition_id")?,
        module,
        target: row.get("target_entity_id")?,
        auto_acquire: row.get("auto_acquire")?,
        enabled: row.get("enabled")?,
        triggered: row.get("triggered")?,
        aim: Vec3Bits {
            x: bits(row, "aim_x")?,
            y: bits(row, "aim_y")?,
            z: bits(row, "aim_z")?,
        },
        charge: bits(row, "charge")?,
        cooldown_remaining: bits(row, "cooldown_remaining")?,
        ammo: row.get("ammo")?,
        energy_demand: read_optional_f32_column(row, "energy_demand")?.map(F32Bits::new),
    })
}

fn read_station(
    save: &Connection,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    entity_id: &str,
) -> Result<StationSnapshot> {
    let station_row = required_one(
        save,
        "SELECT * FROM stations WHERE station_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            Ok((
                bits(row, "docking_radius")?,
                row.get::<_, String>("station_module_next_instance_id")?,
                bits(row, "buffer_volume")?,
                bits(row, "buffer_mass")?,
            ))
        },
    )?;
    let hull = required_one(
        save,
        "SELECT * FROM station_hull WHERE station_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            Ok(StationHullSnapshot {
                hull: bits(row, "hull")?,
                hull_max: bits(row, "hull_max")?,
            })
        },
    )?;
    let next_instance_id = station_row.1.parse::<u64>().map_err(|_| {
        PersistenceError::InvalidState("invalid station module counter".to_string())
    })?;
    let modules = read_station_modules(save, metadata, mappings, entity_id, next_instance_id)?;
    let weapons = query_all(
        save,
        "SELECT * FROM weapon_runtime WHERE owner_entity_id = ?1 ORDER BY weapon_runtime_id",
        rusqlite::params![entity_id],
        |row| read_weapon(save, row, metadata, mappings, ModuleOwner::Station),
    )?;
    if weapons.len() != 1 || weapons[0].scope != WeaponScope::Current {
        return Err(PersistenceError::InvalidState(
            "station requires exactly one current defense runtime".to_string(),
        ));
    }
    let defense = weapons.into_iter().next().expect("length checked");
    let cargo = read_cargo(save, metadata, entity_id, CargoHoldKind::Station)?;
    let inventory = required_one(
        save,
        "SELECT * FROM station_inventories WHERE station_id = ?1",
        rusqlite::params![entity_id],
        |row| {
            validate_content_row(row, &metadata.content)?;
            let hold_id = row.get::<_, String>("cargo_hold_id")?;
            if hold_id != cargo.hold_id {
                return Err(PersistenceError::InvalidState(
                    "station inventory cargo hold mismatch".to_string(),
                ));
            }
            Ok(StationInventorySnapshot {
                inventory_id: row.get("station_inventory_id")?,
                cargo: cargo.clone(),
                allow_load: row.get("allow_load")?,
                allow_unload: row.get("allow_unload")?,
                allowed_classes: read_string_array_column(row, "allowed_classes")?,
                offered_classes: read_string_array_column(row, "offered_classes")?,
            })
        },
    )?;
    let energy = read_energy(save, metadata, mappings, entity_id)?;
    let legacy_local_id = mappings.stations.get(entity_id).copied().ok_or_else(|| {
        PersistenceError::MissingStableId(format!("station legacy ID {entity_id}"))
    })?;
    Ok(StationSnapshot {
        docking_radius: station_row.0,
        legacy_local_id,
        inventory,
        buffer_volume: station_row.2,
        buffer_mass: station_row.3,
        modules,
        defense,
        hull,
        energy,
    })
}

fn read_station_modules(
    save: &Connection,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    entity_id: &str,
    next_instance_id: u64,
) -> Result<StationModuleInventorySnapshot> {
    let rows = query_all(
        save,
        "SELECT * FROM station_modules WHERE station_id = ?1 ORDER BY installation_ordinal",
        rusqlite::params![entity_id],
        |row| {
            validate_content_row(row, &metadata.content)?;
            let stable_id = row.get::<_, String>("module_instance_id")?;
            let local_id = mappings.station_module(entity_id, &stable_id)?;
            let target_ship = row.get::<_, Option<String>>("repair_target_entity_id")?;
            let target_module = row
                .get::<_, Option<String>>("repair_target_module_id")?
                .map(|stable| -> Result<ModuleRef> {
                    let ship = target_ship.as_ref().ok_or_else(|| {
                        PersistenceError::InvalidState(
                            "repair target module has no target ship".to_string(),
                        )
                    })?;
                    Ok(ModuleRef {
                        local_id: mappings.ship_module(ship, &stable)?,
                        stable_id: stable,
                    })
                })
                .transpose()?;
            let repair = RepairSnapshot {
                enabled: row.get("repair_enabled")?,
                target: target_ship
                    .map(|ship_id| -> Result<RepairTargetSnapshot> {
                        Ok(RepairTargetSnapshot {
                            ship_id,
                            target_module,
                        })
                    })
                    .transpose()?,
            };
            let production = query_one(
                save,
                "SELECT * FROM production_runtime WHERE station_module_id = ?1",
                rusqlite::params![stable_id],
                |row| read_production(save, metadata, row, &stable_id, entity_id),
            )?
            .unwrap_or_else(default_production);
            Ok(StationModuleSnapshot {
                stable_id,
                local_id,
                definition_id: row.get("definition_id")?,
                hull: bits(row, "hull")?,
                active: row.get("active")?,
                repair,
                production,
            })
        },
    )?;
    Ok(StationModuleInventorySnapshot {
        modules: rows,
        next_instance_id,
    })
}

fn read_production(
    save: &Connection,
    metadata: &SaveMetadata,
    row: &Row<'_>,
    module_id: &str,
    station_id: &str,
) -> Result<ProductionSnapshot> {
    validate_content_row(row, &metadata.content)?;
    if row.get::<_, String>("station_id")? != station_id {
        return Err(PersistenceError::InvalidState(
            "production station mismatch".to_string(),
        ));
    }
    let reserved_inputs = query_all(
        save,
        "SELECT * FROM production_reservations WHERE station_module_id = ?1 ORDER BY stack_ordinal",
        rusqlite::params![module_id],
        |row| read_stack(row, metadata, "stack_ordinal"),
    )?;
    let pending_outputs = query_all(
        save,
        "SELECT * FROM pending_outputs WHERE station_module_id = ?1 ORDER BY output_ordinal",
        rusqlite::params![module_id],
        |row| read_stack(row, metadata, "output_ordinal"),
    )?;
    Ok(ProductionSnapshot {
        recipe_id: row.get("recipe_id")?,
        running: row.get("running")?,
        enabled: row.get("enabled")?,
        progress_seconds: bits(row, "progress_seconds")?,
        energy_invested: bits(row, "energy_invested")?,
        reserved_inputs,
        pending_outputs,
        completed: row.get("completed")?,
        pending_reported: row.get("pending_reported")?,
    })
}

fn default_production() -> ProductionSnapshot {
    ProductionSnapshot {
        recipe_id: None,
        running: false,
        enabled: false,
        progress_seconds: F32Bits(0),
        energy_invested: F32Bits(0),
        reserved_inputs: Vec::new(),
        pending_outputs: Vec::new(),
        completed: false,
        pending_reported: false,
    }
}

fn read_stack(
    row: &Row<'_>,
    metadata: &SaveMetadata,
    ordinal_column: &str,
) -> Result<CargoStackSnapshot> {
    validate_content_row(row, &metadata.content)?;
    let expected_ordinal = i64_to_usize(row.get(ordinal_column)?, ordinal_column)?;
    let _ = expected_ordinal;
    Ok(CargoStackSnapshot {
        resource_id: row.get("resource_id")?,
        quantity: bits(row, "quantity")?,
    })
}

fn read_cargo(
    save: &Connection,
    metadata: &SaveMetadata,
    owner_id: &str,
    kind: CargoHoldKind,
) -> Result<CargoHoldSnapshot> {
    let hold = required_one(
        save,
        "SELECT * FROM cargo_holds WHERE owner_entity_id = ?1 AND hold_kind = ?2",
        rusqlite::params![owner_id, kind.as_str()],
        |row| {
            Ok((
                row.get::<_, String>("cargo_hold_id")?,
                bits(row, "volume_capacity")?,
                bits(row, "mass_capacity")?,
            ))
        },
    )?;
    let stacks = query_all(
        save,
        "SELECT * FROM cargo_stacks WHERE cargo_hold_id = ?1 ORDER BY stack_ordinal",
        rusqlite::params![hold.0],
        |row| read_stack(row, metadata, "stack_ordinal"),
    )?;
    Ok(CargoHoldSnapshot {
        hold_id: hold.0,
        owner_id: owner_id.to_string(),
        kind,
        volume_capacity: hold.1,
        mass_capacity: hold.2,
        stacks,
    })
}

fn read_energy(
    save: &Connection,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    owner_id: &str,
) -> Result<EnergyStateSnapshot> {
    let mut energy = required_one(
        save,
        "SELECT * FROM energy_states WHERE owner_entity_id = ?1",
        rusqlite::params![owner_id],
        |row| {
            Ok(EnergyStateSnapshot {
                stored: bits(row, "stored")?,
                capacity: bits(row, "capacity")?,
                generation_rate: bits(row, "generation_rate")?,
                last_generation: bits(row, "last_generation")?,
                last_requested: bits(row, "last_requested")?,
                last_allocated: bits(row, "last_allocated")?,
                last_stored_before: bits(row, "last_stored_before")?,
                last_curtailed: bits(row, "last_curtailed")?,
                propulsion_supply_ratio: bits(row, "propulsion_supply_ratio")?,
                station_module_limits_enforced: row.get("station_module_limits_enforced")?,
                consumers: Vec::new(),
            })
        },
    )?;
    energy.consumers = query_all(
        save,
        "SELECT * FROM energy_allocations WHERE owner_entity_id = ?1 ORDER BY consumer_ordinal",
        rusqlite::params![owner_id],
        |row| read_consumer(row, metadata, mappings, owner_id),
    )?;
    Ok(energy)
}

fn read_consumer(
    row: &Row<'_>,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
    energy_owner: &str,
) -> Result<ConsumerSnapshot> {
    let kind = row.get::<_, String>("consumer_kind")?;
    let entity_id = row.get::<_, Option<String>>("consumer_entity_id")?;
    let module_id = row.get::<_, Option<String>>("consumer_module_id")?;
    let id = match kind.as_str() {
        "propulsion" => ConsumerIdSnapshot::Propulsion,
        "module" => {
            let owner_id = required(entity_id, "consumer entity")?;
            let stable_id = required(module_id, "consumer module")?;
            ConsumerIdSnapshot::Module {
                module: ModuleRef {
                    local_id: mappings.ship_module(&owner_id, &stable_id)?,
                    stable_id,
                },
                owner_id,
            }
        }
        "hardpoint" => {
            let owner_id = required(entity_id, "consumer entity")?;
            let slot_id = required(
                row.get::<_, Option<String>>("consumer_slot_id")?,
                "consumer slot",
            )?;
            let ordinal = i64_to_usize(
                required(
                    row.get::<_, Option<i64>>("consumer_slot_ordinal")?,
                    "consumer slot ordinal",
                )?,
                "consumer slot ordinal",
            )?;
            ConsumerIdSnapshot::Hardpoint {
                owner_id,
                slot: SlotSnapshot::hardpoint(&slot_id, ordinal),
            }
        }
        "shield" => ConsumerIdSnapshot::Shield {
            owner_id: required(entity_id, "consumer entity")?,
        },
        "station_defense" => ConsumerIdSnapshot::StationDefense {
            owner_id: required(entity_id, "consumer entity")?,
        },
        "station_module" => {
            let owner_id = required(entity_id, "consumer entity")?;
            let stable_id = required(module_id, "consumer module")?;
            ConsumerIdSnapshot::StationModule {
                module: ModuleRef {
                    local_id: mappings.station_module(&owner_id, &stable_id)?,
                    stable_id,
                },
                owner_id,
            }
        }
        other => {
            return Err(PersistenceError::InvalidState(format!(
                "unknown consumer kind {other}"
            )));
        }
    };
    let stored_key = row.get::<_, String>("consumer_key")?;
    if stored_key != consumer_key(&id) {
        return Err(PersistenceError::InvalidState(
            "consumer key does not match its stable reference".to_string(),
        ));
    }
    let _ = (metadata, energy_owner);
    Ok(ConsumerSnapshot {
        consumer_key: stored_key,
        id,
        priority: parse_priority(row.get("priority")?)?,
        definition_order: i64_to_usize(row.get("definition_order")?, "definition_order")?,
        requested_rate: bits(row, "requested_rate")?,
        requested_energy: bits(row, "requested_energy")?,
        allocated_energy: bits(row, "allocated_energy")?,
        allocated_rate: bits(row, "allocated_rate")?,
        supply_ratio: bits(row, "supply_ratio")?,
    })
}

fn parse_priority(value: i64) -> Result<navpoint_simulation::EnergyPriority> {
    use navpoint_simulation::EnergyPriority;
    match value {
        0 => Ok(EnergyPriority::Propulsion),
        1 => Ok(EnergyPriority::WeaponsDefense),
        2 => Ok(EnergyPriority::RepairProduction),
        3 => Ok(EnergyPriority::Other),
        other => Err(PersistenceError::InvalidState(format!(
            "unknown energy priority {other}"
        ))),
    }
}

#[derive(Default)]
struct ReadCommandColumns {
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

fn read_commands(
    save: &Connection,
    metadata: &SaveMetadata,
    mappings: &LegacyMappings,
) -> Result<Vec<crate::command::CommandSnapshot>> {
    query_all(
        save,
        "SELECT * FROM command_queue WHERE save_id = ?1 ORDER BY queue_sequence",
        rusqlite::params![metadata.save_id],
        |row| {
            validate_content_row(row, metadata_content(metadata))?;
            let sequence = i64_to_usize(row.get("queue_sequence")?, "queue_sequence")?;
            let command_type = row.get::<_, String>("command_type")?;
            let columns = ReadCommandColumns {
                ship: row.get("ship_entity_id")?,
                station: row.get("station_entity_id")?,
                owner: row.get("owner_entity_id")?,
                target: row.get("target_entity_id")?,
                definition: row.get("definition_id")?,
                resource: row.get("resource_id")?,
                recipe: row.get("recipe_id")?,
                slot: row.get("slot_id")?,
                slot_kind: row.get("slot_kind")?,
                slot_ordinal: optional_usize(row, "slot_ordinal")?,
                module: row.get("module_instance_id")?,
                repair_module: row.get("repair_module_instance_id")?,
                target_module: row.get("target_module_instance_id")?,
                quantity: read_optional_f32_column(row, "quantity")?.map(F32Bits::new),
                direction: row
                    .get::<_, Option<String>>("direction")?
                    .as_deref()
                    .map(parse_direction)
                    .transpose()?,
                flag: row.get("flag_value")?,
            };
            let command = decode_command(&command_type, &columns, mappings)?;
            if command.command_type() != command_type
                || command.phase() != row.get::<_, String>("phase")?
            {
                return Err(PersistenceError::InvalidState(
                    "command type or phase mismatch".to_string(),
                ));
            }
            let payload = read_blob_column(row, "payload")?;
            if payload != encode_command(&command) {
                return Err(PersistenceError::InvalidState(
                    "command payload columns and canonical payload differ".to_string(),
                ));
            }
            let payload_hash = crate::schema::sha256_hex(&payload);
            if row.get::<_, String>("payload_hash")? != payload_hash {
                return Err(PersistenceError::ChecksumMismatch {
                    expected: row.get("payload_hash")?,
                    actual: payload_hash,
                });
            }
            Ok(crate::command::CommandSnapshot {
                sequence,
                metadata: CommandMetadata {
                    command_id: row.get("command_id")?,
                    enqueued_tick: i64_to_u64(row.get("enqueued_tick")?, "enqueued_tick")?,
                    issuer_id: row.get("issuer_id")?,
                    idempotency_key: row.get("idempotency_key")?,
                },
                command,
                payload_hash,
            })
        },
    )
}

fn metadata_content(metadata: &SaveMetadata) -> &ContentRef {
    &metadata.content
}

fn decode_command(
    command_type: &str,
    columns: &ReadCommandColumns,
    mappings: &LegacyMappings,
) -> Result<CommandState> {
    let ship = || required(columns.ship.clone(), "command ship");
    let station = || required(columns.station.clone(), "command station");
    // The number of a container is its stable ID; it shares the ordinal column.
    let container = || -> Result<u32> {
        u32::try_from(required(columns.slot_ordinal, "command container")?)
            .map_err(|_| PersistenceError::InvalidState("command container".to_string()))
    };
    // The number of a freight order shares it as well.
    let order_number = || -> Result<u32> {
        u32::try_from(required(columns.slot_ordinal, "command order")?)
            .map_err(|_| PersistenceError::InvalidState("command order".to_string()))
    };
    // The dock of a building site shares the ordinal column too.
    let dock = || -> Result<u32> {
        u32::try_from(required(columns.slot_ordinal, "command dock")?)
            .map_err(|_| PersistenceError::InvalidState("command dock".to_string()))
    };
    let builder = || -> Result<u32> {
        required(columns.definition.clone(), "command builder")?
            .parse()
            .map_err(|_| PersistenceError::InvalidState("command builder".to_string()))
    };
    let module = |owner: &str, stable: Option<String>, kind: ModuleOwner| -> Result<ModuleRef> {
        let stable = required(stable, "command module")?;
        let local_id = match kind {
            ModuleOwner::Ship => mappings.ship_module(owner, &stable)?,
            ModuleOwner::Station => mappings.station_module(owner, &stable)?,
        };
        Ok(ModuleRef {
            stable_id: stable,
            local_id,
        })
    };
    let slot = || -> Result<SlotSnapshot> {
        Ok(SlotSnapshot {
            slot_id: required(columns.slot.clone(), "command slot")?,
            slot_kind: SlotKind::parse(&required(columns.slot_kind.clone(), "command slot kind")?)?,
            ordinal: required(columns.slot_ordinal, "command slot ordinal")?,
        })
    };
    match command_type {
        "cargo_transfer" | "cargo_transfer_before_station" => Ok(CommandState::CargoTransfer {
            before_station: command_type == "cargo_transfer_before_station",
            ship_id: ship()?,
            station_id: station()?,
            resource_id: required(columns.resource.clone(), "command resource")?,
            quantity: required(columns.quantity, "command quantity")?,
            direction: required(columns.direction, "command direction")?,
        }),
        "mount_module" => Ok(CommandState::MountModule {
            ship_id: ship()?,
            definition_id: required(columns.definition.clone(), "command definition")?,
            slot: slot()?,
        }),
        "unmount_module" => {
            let ship_id = ship()?;
            Ok(CommandState::UnmountModule {
                module: module(&ship_id, columns.module.clone(), ModuleOwner::Ship)?,
                ship_id,
            })
        }
        "swap_weapon" => Ok(CommandState::SwapWeapon {
            ship_id: ship()?,
            definition_id: columns.definition.clone(),
            slot: slot()?,
        }),
        "swap_reactor" => Ok(CommandState::SwapReactor {
            ship_id: ship()?,
            definition_id: required(columns.definition.clone(), "command definition")?,
            slot: slot()?,
        }),
        "set_turret_mode" => Ok(CommandState::SetTurretMode {
            ship_id: ship()?,
            mode: required(columns.definition.clone(), "command turret mode")?,
        }),
        "set_module_active" => {
            let ship_id = ship()?;
            Ok(CommandState::SetModuleActive {
                module: module(&ship_id, columns.module.clone(), ModuleOwner::Ship)?,
                ship_id,
                active: required(columns.flag, "command flag")?,
            })
        }
        "assign_target" => Ok(CommandState::AssignTarget {
            owner_id: required(columns.owner.clone(), "command owner")?,
            slot: slot()?,
            target: columns.target.clone(),
        }),
        "set_weapon_enabled" => Ok(CommandState::SetWeaponEnabled {
            ship_id: ship()?,
            slot: slot()?,
            enabled: required(columns.flag, "command flag")?,
        }),
        "set_weapon_trigger" => Ok(CommandState::SetWeaponTrigger {
            ship_id: ship()?,
            slot: slot()?,
            triggered: required(columns.flag, "command flag")?,
        }),
        "set_station_defense_enabled" => Ok(CommandState::SetStationDefenseEnabled {
            station_id: station()?,
            enabled: required(columns.flag, "command flag")?,
        }),
        "set_station_defense_trigger" => Ok(CommandState::SetStationDefenseTrigger {
            station_id: station()?,
            triggered: required(columns.flag, "command flag")?,
        }),
        "set_station_defense_target" => Ok(CommandState::SetStationDefenseTarget {
            station_id: station()?,
            target: columns.target.clone(),
        }),
        "set_station_module_active" => {
            let station_id = station()?;
            Ok(CommandState::SetStationModuleActive {
                module: module(&station_id, columns.module.clone(), ModuleOwner::Station)?,
                station_id,
                active: required(columns.flag, "command flag")?,
            })
        }
        "request_repair" => {
            let station_id = station()?;
            let ship_id = ship()?;
            Ok(CommandState::RequestRepair {
                repair_module: columns
                    .repair_module
                    .clone()
                    .map(|stable| -> Result<ModuleRef> {
                        let stable_id = stable;
                        Ok(ModuleRef {
                            local_id: mappings.station_module(&station_id, &stable_id)?,
                            stable_id,
                        })
                    })
                    .transpose()?,
                target_module: columns
                    .target_module
                    .clone()
                    .map(|stable| -> Result<ModuleRef> {
                        let stable_id = stable;
                        Ok(ModuleRef {
                            local_id: mappings.ship_module(&ship_id, &stable_id)?,
                            stable_id,
                        })
                    })
                    .transpose()?,
                station_id,
                ship_id,
            })
        }
        "cancel_repair" => {
            let station_id = station()?;
            Ok(CommandState::CancelRepair {
                module: module(&station_id, columns.module.clone(), ModuleOwner::Station)?,
                station_id,
            })
        }
        "start_production" => {
            let station_id = station()?;
            Ok(CommandState::StartProduction {
                module: module(&station_id, columns.module.clone(), ModuleOwner::Station)?,
                station_id,
                recipe_id: columns.recipe.clone(),
            })
        }
        "set_production_enabled" => {
            let station_id = station()?;
            Ok(CommandState::SetProductionEnabled {
                module: module(&station_id, columns.module.clone(), ModuleOwner::Station)?,
                station_id,
                enabled: required(columns.flag, "command flag")?,
            })
        }
        "couple" => Ok(CommandState::Couple {
            ship_id: ship()?,
            partner_id: required(columns.target.clone(), "command partner")?,
        }),
        "uncouple" => Ok(CommandState::Uncouple { ship_id: ship()? }),
        "order_build" => Ok(CommandState::OrderBuild {
            ship_id: ship()?,
            builder: builder()?,
            product: required(columns.resource.clone(), "command product")?,
        }),
        "deliver_build_material" => Ok(CommandState::DeliverBuildMaterial {
            ship_id: ship()?,
            builder: builder()?,
            slot: dock()?,
            from_stock: required(columns.flag, "command flag")?,
        }),
        "cancel_build" => Ok(CommandState::CancelBuild {
            ship_id: ship()?,
            builder: builder()?,
            slot: dock()?,
        }),
        "fleet" => Ok(CommandState::Fleet {
            ship_id: ship()?,
            action: required(columns.definition.clone(), "command action")?,
            target_id: columns.target.clone(),
        }),
        "take_over_ship" => Ok(CommandState::TakeOverShip {
            ship_id: ship()?,
            builder: builder()?,
            slot: dock()?,
        }),
        "board_ship" => Ok(CommandState::BoardShip {
            ship_id: ship()?,
            partner_id: required(columns.target.clone(), "command partner")?,
        }),
        "hand_out_container" => Ok(CommandState::HandOutContainer {
            ship_id: ship()?,
            container: container()?,
        }),
        "accept_order" => Ok(CommandState::AcceptOrder {
            ship_id: ship()?,
            order: order_number()?,
        }),
        "return_order" => Ok(CommandState::ReturnOrder {
            ship_id: ship()?,
            order: order_number()?,
        }),
        "container_transfer" => Ok(CommandState::ContainerTransfer {
            ship_id: ship()?,
            container: container()?,
            resource_id: required(columns.resource.clone(), "command resource")?,
            quantity: required(columns.quantity, "command quantity")?,
            direction: required(columns.direction, "command direction")?,
        }),
        other => Err(PersistenceError::UnsupportedCommand(other.to_string())),
    }
}

fn read_rng_streams(save: &Connection, metadata: &SaveMetadata) -> Result<Vec<RngStreamState>> {
    query_all(
        save,
        "SELECT * FROM rng_streams WHERE save_id = ?1 ORDER BY rng_stream_id",
        rusqlite::params![metadata.save_id],
        |row| {
            Ok(RngStreamState {
                rng_stream_id: row.get("rng_stream_id")?,
                algorithm_version: row.get("algorithm_version")?,
                state_words: decode_u32_words(&read_blob_column(row, "state_words")?)?,
                counter: i64_to_u64(row.get("counter")?, "rng counter")?,
                draw_count: i64_to_u64(row.get("draw_count")?, "rng draw count")?,
                tick: i64_to_u64(row.get("tick")?, "rng tick")?,
            })
        },
    )
}

fn validate_content_row(row: &Row<'_>, expected: &ContentRef) -> Result<()> {
    validate_row_content(
        &row.get::<_, String>("content_id")?,
        row.get("content_version")?,
        &row.get::<_, String>("content_hash")?,
        expected,
    )
}

fn bits(row: &Row<'_>, name: &str) -> Result<F32Bits> {
    read_f32_column(row, name).map(F32Bits::new)
}

fn optional_usize(row: &Row<'_>, name: &str) -> Result<Option<usize>> {
    row.get::<_, Option<i64>>(name)?
        .map(|value| i64_to_usize(value, name))
        .transpose()
}

fn required<T>(value: Option<T>, name: &str) -> Result<T> {
    value.ok_or_else(|| PersistenceError::InvalidState(format!("{name} is missing")))
}

fn query_all<T, P: Params>(
    connection: &Connection,
    sql: &str,
    params: P,
    map: impl Fn(&Row<'_>) -> Result<T>,
) -> Result<Vec<T>> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(params)?;
    let mut output = Vec::new();
    while let Some(row) = rows.next()? {
        output.push(map(row)?);
    }
    Ok(output)
}

fn query_one<T, P: Params>(
    connection: &Connection,
    sql: &str,
    params: P,
    map: impl Fn(&Row<'_>) -> Result<T>,
) -> Result<Option<T>> {
    let mut values = query_all(connection, sql, params, map)?;
    if values.len() > 1 {
        return Err(PersistenceError::InvalidState(format!(
            "query returned {} rows instead of at most one: {sql}",
            values.len()
        )));
    }
    Ok(values.pop())
}

fn required_one<T, P: Params>(
    connection: &Connection,
    sql: &str,
    params: P,
    map: impl Fn(&Row<'_>) -> Result<T>,
) -> Result<T> {
    query_one(connection, sql, params, map)?
        .ok_or_else(|| PersistenceError::InvalidState(format!("required row is missing: {sql}")))
}
