use navpoint_simulation::{
    ALLOY_PRODUCTION_RECIPE, CARGO_CLASSES, HardpointType, MODULE_DEFINITIONS, ModuleSize,
    ModuleType, SHIP_CLASSES, STATION_DEFENSE_HARDPOINT,
};
use rusqlite::Connection;

use crate::codec::{encode_strings, f32_blob, vec3_blobs};
use crate::schema::{
    IMPLEMENTED_CONTENT_TABLES, SCHEMA_VERSION, content_checksum, ensure_table_empty,
    validate_future_tables_empty,
};
use crate::{PersistenceError, Result};

pub const M2_CONTENT_ID: &str = "navpoint-m2";
pub const M2_CONTENT_PACKAGE_ID: &str = "navpoint-m2-sqlite";
pub const M2_CONTENT_VERSION: i64 = 1;
const M2_SEED_URI: &str = "navpoint_simulation::definitions@0.1.0";

/// Content hashes of the seeds that games were saved with, oldest first; the
/// last one is the current seed.
///
/// A content file is never seeded again and keeps its hash.  A save may still
/// meet a content file with another one, for example after the file was lost
/// and written anew.  Content IDs are never renamed or removed, so such a save
/// means the same things and is loaded.  A change to the seed adds its hash.
const RELEASED_CONTENT_HASHES: &[&str] = &[
    // First seed with sectors kept in SQL.
    "17ac4665ca07422c4b45e43f1b9597c4a4576ad0496eeb8f50b3c685b2624cd1",
    // Before the weapon catalog.
    "ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad",
    "61385d7301a007a1961e2778f56274e3bbe3d09ca5be3d8999b75dc243785def",
    // The standard class turret on the deck of its model.
    "8c22f1d10a876734f4b2074471193e0576406f4d88f195f12f46569b9e76722c",
    // The Holk's two bow mounts and its heavy deck turret.
    "5e4591198cea7276c4d0842db0d63153ce1124391e8378062884feac0729ea79",
    // Reactors in three variants and ten levels, hull points raised.
    "9c62fe6c6190c765879f5fe8ee32ccea63dc6fc4ac4f9431455b5efa5ce7836e",
    // A class for every ship.
    "36d27e782390c5855afbca8ad79442409f1e6e4095b81c7ce395a9e21acdb943",
    // The four building goods.
    "b32110df54eb3bdbcd097165abeaf13b44239d605d2ae2dfaeccc9a9a82525f7",
    // Stronger point defense.
    "3ef5a1ba7f0f4902835a7988ac823a06431897c74c4fe426a513f0345df4c1e2",
    // A cargo class for every good of the station economy.
    "699e909b79288d432fa9a2fbc10feaaaa2b979c97944142464ecbbae36102398",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentRef {
    pub content_id: String,
    pub content_version: i64,
    pub content_hash: String,
}

impl ContentRef {
    pub fn validate(&self) -> Result<()> {
        validate_identifier(&self.content_id, "content_id")?;
        if self.content_version <= 0 {
            return Err(PersistenceError::InvalidIdentifier(
                "content_version must be positive".to_string(),
            ));
        }
        if self.content_hash.len() != 64
            || !self
                .content_hash
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return Err(PersistenceError::InvalidIdentifier(
                "content_hash must be 64 lowercase hexadecimal characters".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentManifest {
    pub content_package_id: String,
    pub content_version: i64,
    pub content_id: String,
    pub content_hash: String,
    pub schema_scope: String,
    pub implementation_status: String,
    pub activation_status: String,
    pub seed_uri: String,
}

impl ContentManifest {
    pub fn content_ref(&self) -> ContentRef {
        ContentRef {
            content_id: self.content_id.clone(),
            content_version: self.content_version,
            content_hash: self.content_hash.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RngStreamState {
    pub rng_stream_id: String,
    pub algorithm_version: String,
    pub state_words: Vec<u32>,
    pub counter: u64,
    pub draw_count: u64,
    pub tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandMetadata {
    pub command_id: String,
    pub enqueued_tick: u64,
    pub issuer_id: Option<String>,
    pub idempotency_key: Option<String>,
}

impl CommandMetadata {
    pub fn new(command_id: impl Into<String>, enqueued_tick: u64) -> Self {
        Self {
            command_id: command_id.into(),
            enqueued_tick,
            issuer_id: None,
            idempotency_key: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveMetadata {
    pub save_id: String,
    pub world_id: String,
    pub shard_id: String,
    pub sector_id: String,
    pub tick: u64,
    pub game_version: String,
    pub content_package_id: String,
    pub content: ContentRef,
    pub seed_version: i64,
    pub rng_streams: Vec<RngStreamState>,
    pub command_metadata: Vec<CommandMetadata>,
}

impl SaveMetadata {
    pub fn new(
        save_id: impl Into<String>,
        world_id: impl Into<String>,
        sector_id: impl Into<String>,
        tick: u64,
        game_version: impl Into<String>,
        manifest: &ContentManifest,
    ) -> Self {
        Self {
            save_id: save_id.into(),
            world_id: world_id.into(),
            shard_id: "local".to_string(),
            sector_id: sector_id.into(),
            tick,
            game_version: game_version.into(),
            content_package_id: manifest.content_package_id.clone(),
            content: manifest.content_ref(),
            seed_version: manifest.content_version,
            rng_streams: Vec::new(),
            command_metadata: Vec::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        for (value, name) in [
            (&self.save_id, "save_id"),
            (&self.world_id, "world_id"),
            (&self.shard_id, "shard_id"),
            (&self.sector_id, "sector_id"),
            (&self.game_version, "game_version"),
            (&self.content_package_id, "content_package_id"),
        ] {
            validate_identifier(value, name)?;
        }
        self.content.validate()?;
        if self.seed_version != self.content.content_version {
            return Err(PersistenceError::ContentVersionMismatch {
                expected: self.content.content_version,
                actual: self.seed_version,
            });
        }
        let mut stream_ids = std::collections::BTreeSet::new();
        for stream in &self.rng_streams {
            validate_identifier(&stream.rng_stream_id, "rng_stream_id")?;
            validate_identifier(&stream.algorithm_version, "algorithm_version")?;
            if !stream_ids.insert(&stream.rng_stream_id) {
                return Err(PersistenceError::DuplicateStableId(
                    stream.rng_stream_id.clone(),
                ));
            }
        }
        let mut command_ids = std::collections::BTreeSet::new();
        for command in &self.command_metadata {
            validate_identifier(&command.command_id, "command_id")?;
            if let Some(issuer_id) = &command.issuer_id {
                validate_identifier(issuer_id, "issuer_id")?;
            }
            if let Some(idempotency_key) = &command.idempotency_key {
                validate_identifier(idempotency_key, "idempotency_key")?;
            }
            if !command_ids.insert(&command.command_id) {
                return Err(PersistenceError::DuplicateStableId(
                    command.command_id.clone(),
                ));
            }
            if command.idempotency_key.is_some() && command.issuer_id.is_none() {
                return Err(PersistenceError::InvalidState(format!(
                    "command {} has an idempotency key without an issuer",
                    command.command_id
                )));
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_identifier(value: &str, name: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(PersistenceError::InvalidIdentifier(format!(
            "{name} must be nonempty trimmed text without control characters"
        )));
    }
    Ok(())
}

pub(crate) fn initialize_content(
    content: &mut Connection,
    infrastructure: &mut Connection,
) -> Result<ContentManifest> {
    validate_future_tables_empty(content, crate::DatabaseRole::Content)?;
    validate_future_tables_empty(infrastructure, crate::DatabaseRole::Infrastructure)?;
    if let Some(manifest) = read_manifest(content)? {
        validate_manifest(content, &manifest)?;
        synchronize_infrastructure_manifest(infrastructure, &manifest)?;
        return Ok(manifest);
    }

    for table in IMPLEMENTED_CONTENT_TABLES {
        ensure_table_empty(content, table)?;
    }
    ensure_table_empty(content, "content_package_manifest")?;

    let transaction = content.transaction()?;
    seed_content(&transaction)?;
    let content_hash = content_checksum(&transaction)?;
    let manifest = ContentManifest {
        content_package_id: M2_CONTENT_PACKAGE_ID.to_string(),
        content_version: M2_CONTENT_VERSION,
        content_id: M2_CONTENT_ID.to_string(),
        content_hash,
        schema_scope: format!("sqlite/{SCHEMA_VERSION}"),
        implementation_status: "implemented_m2".to_string(),
        activation_status: "active".to_string(),
        seed_uri: M2_SEED_URI.to_string(),
    };
    insert_manifest(&transaction, &manifest)?;
    transaction.commit()?;
    synchronize_infrastructure_manifest(infrastructure, &manifest)?;
    Ok(manifest)
}

/// Like [`validate_content_reference`], for a save that is being read: it may
/// pin an older released seed than the content file holds.
pub(crate) fn validate_saved_content(
    content: &Connection,
    metadata: &SaveMetadata,
) -> Result<ContentManifest> {
    let mut checked = metadata.clone();
    if RELEASED_CONTENT_HASHES.contains(&checked.content.content_hash.as_str())
        && let Some(manifest) = read_manifest(content)?
    {
        checked.content.content_hash = manifest.content_hash;
    }
    validate_content_reference(content, &checked)
}

pub(crate) fn validate_content_reference(
    content: &Connection,
    metadata: &SaveMetadata,
) -> Result<ContentManifest> {
    metadata.validate()?;
    let manifest = read_manifest(content)?.ok_or_else(|| {
        PersistenceError::InvalidContentPackage("content manifest is missing".to_string())
    })?;
    validate_manifest(content, &manifest)?;
    if metadata.content_package_id != manifest.content_package_id {
        return Err(PersistenceError::InvalidContentPackage(format!(
            "save pins {}, content database contains {}",
            metadata.content_package_id, manifest.content_package_id
        )));
    }
    validate_row_content(
        &metadata.content.content_id,
        metadata.content.content_version,
        &metadata.content.content_hash,
        &manifest.content_ref(),
    )?;
    Ok(manifest)
}

pub(crate) fn validate_row_content(
    content_id: &str,
    content_version: i64,
    content_hash: &str,
    expected: &ContentRef,
) -> Result<()> {
    if content_id != expected.content_id {
        return Err(PersistenceError::ContentIdMismatch {
            expected: expected.content_id.clone(),
            actual: content_id.to_string(),
        });
    }
    if content_version != expected.content_version {
        return Err(PersistenceError::ContentVersionMismatch {
            expected: expected.content_version,
            actual: content_version,
        });
    }
    if content_hash != expected.content_hash {
        return Err(PersistenceError::ContentHashMismatch {
            expected: expected.content_hash.clone(),
            actual: content_hash.to_string(),
        });
    }
    Ok(())
}

fn validate_manifest(content: &Connection, manifest: &ContentManifest) -> Result<()> {
    if manifest.content_id != M2_CONTENT_ID {
        return Err(PersistenceError::ContentIdMismatch {
            expected: M2_CONTENT_ID.to_string(),
            actual: manifest.content_id.clone(),
        });
    }
    if manifest.content_version != M2_CONTENT_VERSION {
        return Err(PersistenceError::ContentVersionMismatch {
            expected: M2_CONTENT_VERSION,
            actual: manifest.content_version,
        });
    }
    if manifest.content_package_id != M2_CONTENT_PACKAGE_ID
        || manifest.activation_status != "active"
        || manifest.implementation_status != "implemented_m2"
    {
        return Err(PersistenceError::InvalidContentPackage(
            "only the active implemented M2 package is supported".to_string(),
        ));
    }
    manifest.content_ref().validate()?;
    let actual_hash = content_checksum(content)?;
    if actual_hash != manifest.content_hash {
        return Err(PersistenceError::ContentHashMismatch {
            expected: manifest.content_hash.clone(),
            actual: actual_hash,
        });
    }
    Ok(())
}

fn read_manifest(connection: &Connection) -> Result<Option<ContentManifest>> {
    let mut statement = connection.prepare(
        "SELECT content_package_id, content_version, content_id, content_hash, schema_scope, implementation_status, activation_status, seed_uri FROM content_package_manifest ORDER BY content_package_id, content_version",
    )?;
    let manifests = statement
        .query_map([], |row| {
            Ok(ContentManifest {
                content_package_id: row.get(0)?,
                content_version: row.get(1)?,
                content_id: row.get(2)?,
                content_hash: row.get(3)?,
                schema_scope: row.get(4)?,
                implementation_status: row.get(5)?,
                activation_status: row.get(6)?,
                seed_uri: row.get(7)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if manifests.len() > 1 {
        return Err(PersistenceError::InvalidContentPackage(
            "a content file must pin exactly one package version".to_string(),
        ));
    }
    Ok(manifests.into_iter().next())
}

fn insert_manifest(connection: &Connection, manifest: &ContentManifest) -> Result<()> {
    connection.execute(
        "INSERT INTO content_package_manifest(content_package_id, content_version, content_id, content_hash, schema_scope, implementation_status, activation_status, seed_uri) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            manifest.content_package_id,
            manifest.content_version,
            manifest.content_id,
            manifest.content_hash,
            manifest.schema_scope,
            manifest.implementation_status,
            manifest.activation_status,
            manifest.seed_uri
        ],
    )?;
    Ok(())
}

fn synchronize_infrastructure_manifest(
    infrastructure: &mut Connection,
    manifest: &ContentManifest,
) -> Result<()> {
    let existing = read_manifest(infrastructure)?;
    if let Some(existing) = &existing {
        if existing == manifest {
            return Ok(());
        }
        // The content file was written anew with a later seed.
        let older_seed = RELEASED_CONTENT_HASHES.contains(&existing.content_hash.as_str())
            && ContentManifest {
                content_hash: manifest.content_hash.clone(),
                ..existing.clone()
            } == *manifest;
        if !older_seed {
            return Err(PersistenceError::InvalidContentPackage(
                "infrastructure and content manifests differ".to_string(),
            ));
        }
    }
    let transaction = infrastructure.transaction()?;
    if existing.is_some() {
        transaction.execute("DELETE FROM content_package_manifest", [])?;
    }
    insert_manifest(&transaction, manifest)?;
    transaction.commit()?;
    Ok(())
}

fn seed_content(connection: &Connection) -> Result<()> {
    for class in CARGO_CLASSES {
        connection.execute(
            "INSERT INTO resources(resource_id, content_id, content_version, content_package_id, name, unit_volume, unit_mass, mass_factor) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                class.id,
                M2_CONTENT_ID,
                M2_CONTENT_PACKAGE_ID,
                class.name,
                f32_blob(class.unit_volume),
                f32_blob(class.unit_mass),
                f32_blob(class.mass_factor)
            ],
        )?;
    }

    for module in MODULE_DEFINITIONS {
        let mounts = module
            .compatible_hardpoint_types
            .iter()
            .map(|mount| hardpoint_type_name(*mount));
        connection.execute(
            "INSERT INTO module_definitions(module_definition_id, content_id, content_version, content_package_id, module_type, module_size, mass, hull_max, energy_demand, energy_production, capacitor_capacity, cargo_volume_capacity, cargo_mass_capacity, priority, definition_order, compatible_mounts, default_active, docked_only, requires_energy, weapon_id) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            rusqlite::params![
                module.id,
                M2_CONTENT_ID,
                M2_CONTENT_PACKAGE_ID,
                module_type_name(module.module_type),
                module_size_name(module.size),
                f32_blob(module.mass),
                f32_blob(module.hull_max),
                f32_blob(module.energy_demand),
                f32_blob(module.energy_production),
                f32_blob(module.capacitor_capacity),
                f32_blob(module.cargo_volume_capacity),
                f32_blob(module.cargo_mass_capacity),
                module.priority as i64,
                module.definition_order as i64,
                encode_strings(mounts),
                module.activation_rules.default_active,
                module.activation_rules.docked_only,
                module.activation_rules.requires_energy,
                module.weapon.map(|weapon| weapon.id)
            ],
        )?;
    }

    for module in MODULE_DEFINITIONS {
        if let Some(weapon) = module.weapon {
            let inserted = connection.execute(
                "INSERT OR IGNORE INTO weapon_definitions(weapon_id, content_id, content_version, content_package_id, charge_time_seconds, cooldown_seconds, ammo_capacity, damage, rotating, charge_energy, shot_energy) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                rusqlite::params![
                    weapon.id,
                    M2_CONTENT_ID,
                    M2_CONTENT_PACKAGE_ID,
                    f32_blob(weapon.charge_time_seconds),
                    f32_blob(weapon.cooldown_seconds),
                    weapon.ammo_capacity,
                    f32_blob(weapon.damage),
                    weapon.rotating,
                    f32_blob(weapon.charge_energy),
                    f32_blob(weapon.shot_energy)
                ],
            )?;
            let _ = inserted;
        }
    }

    for class in SHIP_CLASSES {
        let class_id = class.id.as_str();
        connection.execute(
            "INSERT INTO flight_profiles(flight_profile_id, content_id, content_version, content_package_id, acceleration, max_speed, brake_deceleration, brake_input_deceleration, turn_speed, pitch_speed, max_pitch) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                class_id,
                M2_CONTENT_ID,
                M2_CONTENT_PACKAGE_ID,
                f32_blob(class.flight.acceleration),
                f32_blob(class.flight.max_speed),
                f32_blob(class.flight.brake_deceleration),
                f32_blob(class.flight.brake_input_deceleration),
                f32_blob(class.flight.turn_speed),
                f32_blob(class.flight.pitch_speed),
                f32_blob(class.flight.max_pitch)
            ],
        )?;
        connection.execute(
            "INSERT INTO engine_profiles(engine_profile_id, content_id, content_version, content_package_id, idle_demand, thrust_demand, maneuver_demand) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                class_id,
                M2_CONTENT_ID,
                M2_CONTENT_PACKAGE_ID,
                f32_blob(class.engine_definition.idle_demand),
                f32_blob(class.engine_definition.thrust_demand),
                f32_blob(class.engine_definition.maneuver_demand)
            ],
        )?;
        connection.execute(
            "INSERT INTO ship_classes(ship_class_id, content_id, content_version, content_package_id, name, hull_max, mass_dry, reference_mass, cargo_volume, cargo_mass, energy_capacity, energy_production, flight_profile_id, engine_profile_id) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            rusqlite::params![
                class_id,
                M2_CONTENT_ID,
                M2_CONTENT_PACKAGE_ID,
                class.name,
                f32_blob(class.hull_max),
                f32_blob(class.mass_dry),
                f32_blob(class.reference_mass),
                f32_blob(class.cargo_capacity.volume),
                f32_blob(class.cargo_capacity.mass),
                f32_blob(class.energy_capacity),
                f32_blob(class.energy_production),
                class_id,
                class_id
            ],
        )?;

        for (index, slot) in class.internal_slots.iter().enumerate() {
            insert_slot(
                connection,
                slot.id,
                "ship_class",
                class_id,
                "internal",
                index,
                None,
                &encode_strings(
                    slot.accepted_module_types
                        .iter()
                        .map(|value| module_type_name(*value)),
                ),
                &encode_strings(
                    slot.accepted_sizes
                        .iter()
                        .map(|value| module_size_name(*value)),
                ),
                &[],
                &[],
            )?;
        }
        for (index, slot) in class.hardpoint_definitions.iter().enumerate() {
            insert_hardpoint(connection, "ship_class", class_id, index, slot)?;
        }

        let loadout_id = format!("{class_id}_default");
        connection.execute(
            "INSERT INTO default_loadouts(loadout_id, content_id, content_version, content_package_id, ship_class_id, definition_order) VALUES (?1, ?2, 1, ?3, ?4, 0)",
            rusqlite::params![loadout_id, M2_CONTENT_ID, M2_CONTENT_PACKAGE_ID, class_id],
        )?;
        for (index, entry) in class.standard_loadout.iter().enumerate() {
            let (slot_id, slot_kind, slot_ordinal) = match entry.slot {
                navpoint_simulation::ModuleSlot::Internal(slot) => {
                    (class.internal_slots[slot].id, "internal", slot)
                }
                navpoint_simulation::ModuleSlot::Hardpoint(slot) => {
                    (class.hardpoint_definitions[slot].id, "hardpoint", slot)
                }
            };
            connection.execute(
                "INSERT INTO default_loadout_entries(loadout_entry_id, content_id, content_version, content_package_id, loadout_id, module_definition_id, slot_id, slot_kind, slot_ordinal, active, definition_order) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                rusqlite::params![
                    format!("{loadout_id}_{index}"),
                    M2_CONTENT_ID,
                    M2_CONTENT_PACKAGE_ID,
                    loadout_id,
                    entry.module.id,
                    slot_id,
                    slot_kind,
                    slot_ordinal as i64,
                    entry.active,
                    index as i64
                ],
            )?;
        }
    }

    insert_hardpoint(
        connection,
        "station",
        "generic",
        0,
        &STATION_DEFENSE_HARDPOINT,
    )?;

    let recipe = &ALLOY_PRODUCTION_RECIPE;
    connection.execute(
        "INSERT INTO recipes(recipe_id, content_id, content_version, content_package_id, recipe_version, duration_seconds, energy_per_second) VALUES (?1, ?2, 1, ?3, 1, ?4, ?5)",
        rusqlite::params![
            recipe.id,
            M2_CONTENT_ID,
            M2_CONTENT_PACKAGE_ID,
            f32_blob(recipe.duration_seconds),
            f32_blob(recipe.energy_per_second)
        ],
    )?;
    for (direction, stacks) in [("input", recipe.inputs), ("output", recipe.outputs)] {
        for (index, stack) in stacks.iter().enumerate() {
            connection.execute(
                "INSERT INTO recipe_stacks(recipe_stack_id, content_id, content_version, content_package_id, recipe_id, resource_id, direction, quantity, stack_ordinal) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8)",
                rusqlite::params![
                    format!("{}_{direction}_{index}", recipe.id),
                    M2_CONTENT_ID,
                    M2_CONTENT_PACKAGE_ID,
                    recipe.id,
                    stack.class.id,
                    direction,
                    f32_blob(stack.quantity),
                    index as i64
                ],
            )?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn insert_slot(
    connection: &Connection,
    slot_id: &str,
    owner_kind: &str,
    owner_id: &str,
    slot_kind: &str,
    ordinal: usize,
    hardpoint: Option<&navpoint_simulation::HardpointDefinition>,
    accepted_types: &[u8],
    accepted_sizes: &[u8],
    accepted_weapons: &[&str],
    accepted_mounts: &[&str],
) -> Result<()> {
    let (position, direction, hardpoint_type, arc, rotation, tolerance, weapon) =
        if let Some(hardpoint) = hardpoint {
            (
                Some(vec3_blobs(hardpoint.local_position)),
                Some(vec3_blobs(hardpoint.local_direction)),
                Some(hardpoint_type_name(hardpoint.hardpoint_type)),
                Some(hardpoint.firing_arc),
                Some(hardpoint.rotation_speed),
                Some(hardpoint.aim_tolerance),
                hardpoint.weapon.map(|weapon| weapon.id),
            )
        } else {
            (None, None, None, None, None, None, None)
        };
    connection.execute(
        "INSERT INTO slots(slot_id, content_id, content_version, content_package_id, owner_kind, owner_id, slot_kind, slot_ordinal, position_x, position_y, position_z, direction_x, direction_y, direction_z, hardpoint_type, min_range, max_range, yaw_half_angle, pitch_half_angle, rotation_speed, aim_tolerance, definition_weapon_id) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
        rusqlite::params![
            slot_id,
            M2_CONTENT_ID,
            M2_CONTENT_PACKAGE_ID,
            owner_kind,
            owner_id,
            slot_kind,
            ordinal as i64,
            position.as_ref().map(|value| value[0].clone()),
            position.as_ref().map(|value| value[1].clone()),
            position.as_ref().map(|value| value[2].clone()),
            direction.as_ref().map(|value| value[0].clone()),
            direction.as_ref().map(|value| value[1].clone()),
            direction.as_ref().map(|value| value[2].clone()),
            hardpoint_type,
            arc.map(|value| f32_blob(value.min_range)),
            arc.map(|value| f32_blob(value.max_range)),
            arc.map(|value| f32_blob(value.yaw_half_angle)),
            arc.map(|value| f32_blob(value.pitch_half_angle)),
            rotation.map(f32_blob),
            tolerance.map(f32_blob),
            weapon
        ],
    )?;
    connection.execute(
        "INSERT INTO slot_compatibility(compatibility_rule_id, content_id, content_version, content_package_id, slot_id, accepted_types, accepted_sizes, accepted_weapon_ids, accepted_mounts, rest_rule) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        rusqlite::params![
            format!("{slot_id}_compatibility"),
            M2_CONTENT_ID,
            M2_CONTENT_PACKAGE_ID,
            slot_id,
            accepted_types,
            accepted_sizes,
            encode_strings(accepted_weapons.iter().copied()),
            encode_strings(accepted_mounts.iter().copied()),
            if hardpoint.is_some() { "hardpoint_rest_v1" } else { "internal_v1" }
        ],
    )?;
    Ok(())
}

fn insert_hardpoint(
    connection: &Connection,
    owner_kind: &str,
    owner_id: &str,
    ordinal: usize,
    hardpoint: &navpoint_simulation::HardpointDefinition,
) -> Result<()> {
    let accepted_types = hardpoint
        .accepted_module_types
        .iter()
        .map(|value| module_type_name(*value))
        .collect::<Vec<_>>();
    let accepted_sizes = hardpoint
        .accepted_sizes
        .iter()
        .map(|value| module_size_name(*value))
        .collect::<Vec<_>>();
    let mounts = [hardpoint_type_name(hardpoint.hardpoint_type)];
    insert_slot(
        connection,
        hardpoint.id,
        owner_kind,
        owner_id,
        "hardpoint",
        ordinal,
        Some(hardpoint),
        &encode_strings(accepted_types),
        &encode_strings(accepted_sizes),
        hardpoint.accepted_weapon_ids,
        &mounts,
    )
}

pub(crate) fn module_type_name(value: ModuleType) -> &'static str {
    match value {
        ModuleType::Engine => "engine",
        ModuleType::Generator => "generator",
        ModuleType::Capacitor => "capacitor",
        ModuleType::Cargo => "cargo",
        ModuleType::Weapon => "weapon",
        ModuleType::Repair => "repair",
        ModuleType::Production => "production",
        ModuleType::Defense => "defense",
        ModuleType::Utility => "utility",
    }
}

fn module_size_name(value: ModuleSize) -> &'static str {
    match value {
        ModuleSize::Small => "small",
        ModuleSize::Medium => "medium",
        ModuleSize::Large => "large",
    }
}

pub(crate) fn hardpoint_type_name(value: HardpointType) -> &'static str {
    match value {
        HardpointType::External => "external",
        HardpointType::FixedForward => "fixed_forward",
        HardpointType::RotatingTurret => "rotating_turret",
        HardpointType::Utility => "utility",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DatabaseRole;
    use crate::schema::migrate;

    #[test]
    fn the_current_seed_is_listed_as_released() {
        let mut content = Connection::open_in_memory().expect("content");
        let mut infrastructure = Connection::open_in_memory().expect("infrastructure");
        migrate(&mut content, DatabaseRole::Content).expect("content schema");
        migrate(&mut infrastructure, DatabaseRole::Infrastructure).expect("infrastructure schema");
        let manifest = initialize_content(&mut content, &mut infrastructure).expect("seed");
        assert_eq!(
            RELEASED_CONTENT_HASHES.last(),
            Some(&manifest.content_hash.as_str()),
            "add the hash of the changed seed to RELEASED_CONTENT_HASHES"
        );
    }
}
