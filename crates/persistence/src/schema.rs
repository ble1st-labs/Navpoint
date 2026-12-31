use rusqlite::{Connection, OptionalExtension, types::ValueRef};
use sha2::{Digest, Sha256};

use crate::{DatabaseRole, PersistenceError, Result};

pub const SCHEMA_VERSION: i64 = 1;
pub const MIGRATION_ID: &str = "0001_er_foundation";

pub const IMPLEMENTED_CONTENT_TABLES: &[&str] = &[
    "resources",
    "module_definitions",
    "weapon_definitions",
    "flight_profiles",
    "engine_profiles",
    "ship_classes",
    "slots",
    "slot_compatibility",
    "default_loadouts",
    "default_loadout_entries",
    "recipes",
    "recipe_stacks",
];

pub const IMPLEMENTED_RUNTIME_TABLES: &[&str] = &[
    "save_meta",
    "legacy_id_mappings",
    "sectors",
    "entities",
    "ships",
    "ship_state",
    "control_state",
    "npc_motion_state",
    "ship_modules",
    "station_modules",
    "weapon_runtime",
    "production_runtime",
    "production_reservations",
    "pending_outputs",
    "cargo_holds",
    "cargo_stacks",
    "energy_states",
    "energy_allocations",
    "stations",
    "station_hull",
    "station_inventories",
    "command_queue",
];

pub const CONTENT_TABLES: &[&str] = &[
    "resources",
    "module_definitions",
    "weapon_definitions",
    "flight_profiles",
    "engine_profiles",
    "ship_classes",
    "ship_variants",
    "slots",
    "slot_compatibility",
    "default_loadouts",
    "default_loadout_entries",
    "recipes",
    "recipe_stacks",
    "deposit_types",
    "mining_module_yields",
    "station_type_definitions",
    "faction_definitions",
    "gate_class_definitions",
    "gate_link_types",
    "gate_link_type_compatibility",
    "formation_definitions",
    "research_definitions",
    "research_links",
    "content_package_manifest",
];

pub const SAVE_TABLES: &[&str] = &[
    "save_meta",
    "schema_migrations",
    "legacy_id_mappings",
    "rng_streams",
    "sectors",
    "entities",
    "ships",
    "ship_state",
    "control_state",
    "npc_motion_state",
    "ship_modules",
    "station_modules",
    "weapon_runtime",
    "production_runtime",
    "production_reservations",
    "pending_outputs",
    "deposit_instances",
    "mining_runtime",
    "cargo_holds",
    "cargo_stacks",
    "energy_states",
    "energy_allocations",
    "stations",
    "station_hull",
    "station_inventories",
    "station_trade_offers",
    "credit_accounts",
    "trade_transactions",
    "trade_ledger_entries",
    "command_queue",
    "persistent_orders",
    "order_waypoints",
    "fleets",
    "fleet_memberships",
    "focus_fire_orders",
    "reinforcement_requests",
    "contracts",
    "passengers",
    "contract_items",
    "faction_reputation",
    "faction_research",
    "diplomacy_relations",
    "diplomacy_events",
    "outposts",
    "trade_routes",
    "trade_route_legs",
    "faction_consequences",
    "npc_identities",
    "npc_lifecycle_events",
    "simulation_presences",
    "offscreen_states",
    "economy_ticks",
    "random_events",
    "station_complexes",
    "station_role_assignments",
    "passenger_services",
    "sector_hq_policies",
    "faction_hq_policies",
    "police_jurisdictions",
    "defense_assignments",
    "fleet_base_assignments",
    "gate_endpoints",
    "gate_links",
    "gate_runtime",
    "gate_queue_entries",
    "gate_transits",
    "gate_transit_bookings",
    "customs_rules",
    "customs_inspections",
    "toll_rules",
    "blockades",
    "gate_permissions",
    "content_package_manifest",
    "faction_definitions",
];

pub const INFRASTRUCTURE_TABLES: &[&str] = &[
    "content_package_manifest",
    "world_registry",
    "transfer_manifest",
];

const CONTENT_CHECKSUM_TABLES: &[(&str, &str)] = &[
    ("resources", "resource_id"),
    ("module_definitions", "module_definition_id"),
    ("weapon_definitions", "weapon_id"),
    ("flight_profiles", "flight_profile_id"),
    ("engine_profiles", "engine_profile_id"),
    ("ship_classes", "ship_class_id"),
    ("ship_variants", "ship_variant_id"),
    ("slots", "slot_id"),
    ("slot_compatibility", "compatibility_rule_id"),
    ("default_loadouts", "loadout_id"),
    ("default_loadout_entries", "loadout_entry_id"),
    ("recipes", "recipe_id"),
    ("recipe_stacks", "recipe_stack_id"),
    ("deposit_types", "deposit_type_id"),
    ("mining_module_yields", "mining_yield_id"),
    ("station_type_definitions", "station_type_id"),
    ("faction_definitions", "faction_id"),
    ("gate_class_definitions", "gate_class_id"),
    ("gate_link_types", "gate_link_type_id"),
    (
        "gate_link_type_compatibility",
        "gate_link_type_id, gate_class_id",
    ),
    ("formation_definitions", "formation_id"),
    ("research_definitions", "research_id"),
    ("research_links", "research_link_id"),
];

const RUNTIME_CHECKSUM_TABLES: &[(&str, &str)] = &[
    ("sectors", "sector_id"),
    ("entities", "entity_id"),
    ("ships", "ship_id"),
    ("ship_state", "ship_id"),
    ("control_state", "ship_id"),
    ("npc_motion_state", "ship_id"),
    ("ship_modules", "module_instance_id"),
    ("station_modules", "station_id, module_instance_id"),
    ("weapon_runtime", "weapon_runtime_id"),
    ("production_runtime", "station_module_id"),
    (
        "production_reservations",
        "station_module_id, stack_ordinal",
    ),
    ("pending_outputs", "station_module_id, output_ordinal"),
    ("cargo_holds", "cargo_hold_id"),
    ("cargo_stacks", "cargo_hold_id, stack_ordinal"),
    ("energy_states", "owner_entity_id"),
    ("energy_allocations", "owner_entity_id, tick, consumer_key"),
    ("stations", "station_id"),
    ("station_hull", "station_id"),
    ("station_inventories", "station_inventory_id"),
    ("command_queue", "world_id, shard_id, queue_sequence"),
    (
        "legacy_id_mappings",
        "save_id, owner_id, legacy_kind, legacy_id",
    ),
    ("rng_streams", "world_id, shard_id, rng_stream_id"),
];

pub(crate) fn tables_for_role(role: DatabaseRole) -> &'static [&'static str] {
    match role {
        DatabaseRole::Content => CONTENT_TABLES,
        DatabaseRole::Save => SAVE_TABLES,
        DatabaseRole::Infrastructure => INFRASTRUCTURE_TABLES,
    }
}

pub(crate) fn migration_sql(role: DatabaseRole) -> &'static str {
    match role {
        DatabaseRole::Content => include_str!("../migrations/sqlite/0001_content.sql"),
        DatabaseRole::Save => include_str!("../migrations/sqlite/0001_save.sql"),
        DatabaseRole::Infrastructure => {
            include_str!("../migrations/sqlite/0001_infrastructure.sql")
        }
    }
}

pub(crate) fn status_for(table: &str) -> (&'static str, &'static str) {
    if IMPLEMENTED_CONTENT_TABLES.contains(&table) {
        return (
            "implemented_m2_content",
            "Seeded from current navpoint_simulation static M2 definitions",
        );
    }
    if IMPLEMENTED_RUNTIME_TABLES.contains(&table) {
        return (
            "implemented_m2_runtime",
            "Written and read by the checked M2 ECS snapshot roundtrip",
        );
    }
    match table {
        "rng_streams" => (
            "foundation_only",
            "Explicit snapshot metadata only; simulation has no RNG source",
        ),
        "content_package_manifest" => (
            "implemented_metadata",
            "Pinned package identity and SHA-256; not concept content",
        ),
        "station_trade_offers" => (
            "unimplemented_empty",
            "Current offers are derived; persistent offers are not implemented",
        ),
        _ => (
            "future_empty",
            "Documented schema foundation only; no seed or runtime repository",
        ),
    }
}

pub(crate) fn migrate(connection: &mut Connection, role: DatabaseRole) -> Result<()> {
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    let version =
        connection.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
    let sql = migration_sql(role);
    let schema_hash = sha256_hex(sql.as_bytes());
    match version {
        0 => {
            let existing = connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%')",
                [],
                |row| row.get::<_, bool>(0),
            )?;
            if existing {
                return Err(PersistenceError::Migration(format!(
                    "{} database has tables but user_version is zero",
                    role.label()
                )));
            }
            let transaction = connection.transaction()?;
            transaction.execute_batch(sql)?;
            transaction.execute(
                "INSERT INTO persistence_migrations(version, migration_id, schema_hash) VALUES (1, ?1, ?2)",
                rusqlite::params![MIGRATION_ID, schema_hash],
            )?;
            transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
            transaction.commit()?;
        }
        SCHEMA_VERSION => {
            let stored = connection
                .query_row(
                    "SELECT schema_hash FROM persistence_migrations WHERE version = 1 AND migration_id = ?1",
                    [MIGRATION_ID],
                    |row| row.get::<_, String>(0),
                )
                .optional()?
                .ok_or_else(|| {
                    PersistenceError::Migration("version 1 metadata is missing".to_string())
                })?;
            if stored != schema_hash {
                return Err(PersistenceError::Migration(format!(
                    "{} migration checksum differs from this binary",
                    role.label()
                )));
            }
        }
        other => {
            return Err(PersistenceError::UnsupportedSchemaVersion(other));
        }
    }
    if matches!(role, DatabaseRole::Save) {
        connection.execute_batch(crate::motion::CREATE_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_CARGO_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_SALVAGE_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_ROLL_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_DOCK_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_COUPLING_TABLE)?;
        connection.execute_batch(crate::equipment::CREATE_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_FREIGHT_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_TERMINAL_TABLE)?;
        connection.execute_batch(crate::motion::CREATE_STOCK_TABLE)?;
        connection.execute_batch(crate::construction::CREATE_TABLE)?;
        connection.execute_batch(crate::industry::CREATE_TABLES)?;
        connection.execute_batch(crate::flights::CREATE_TABLES)?;
        connection.execute_batch(crate::gas::CREATE_TABLES)?;
        connection.execute_batch(crate::inactive::CREATE_DELIVERY_TABLES)?;
        connection.execute_batch(crate::moorings::CREATE_TABLE)?;
        connection.execute_batch(crate::fleet_orders::CREATE_TABLES)?;
        connection.execute_batch(crate::shields::CREATE_TABLES)?;
        connection.execute_batch(crate::installations::CREATE_TABLE)?;
        connection.execute_batch(crate::installations::CREATE_GRIEVANCE_TABLE)?;
        connection.execute_batch(crate::combat::CREATE_TABLES)?;
        connection.execute_batch(crate::ordnance::CREATE_TABLES)?;
        connection.execute_batch(crate::revision::CREATE_TABLE)?;
        connection.execute_batch(crate::inactive::CREATE_PROGRESS_TABLE)?;
    }
    sync_table_status(connection, role)?;
    Ok(())
}

fn sync_table_status(connection: &Connection, role: DatabaseRole) -> Result<()> {
    for table in tables_for_role(role) {
        let (status, evidence) = status_for(table);
        connection.execute(
            "INSERT OR REPLACE INTO persistence_table_status(table_name, implementation_status, evidence) VALUES (?1, ?2, ?3)",
            rusqlite::params![table, status, evidence],
        )?;
    }
    Ok(())
}

pub(crate) fn validate_future_tables_empty(
    connection: &Connection,
    role: DatabaseRole,
) -> Result<()> {
    for table in tables_for_role(role) {
        let (status, _) = status_for(table);
        if matches!(status, "future_empty" | "unimplemented_empty") {
            ensure_table_empty(connection, table)?;
        }
    }
    Ok(())
}

pub(crate) fn ensure_table_empty(connection: &Connection, table: &str) -> Result<()> {
    let occupied = connection.query_row(
        &format!("SELECT EXISTS(SELECT 1 FROM \"{table}\")"),
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if occupied {
        return Err(PersistenceError::FutureTableNotEmpty(table.to_string()));
    }
    Ok(())
}

pub(crate) fn content_checksum(connection: &Connection) -> Result<String> {
    checksum_for_tables(connection, CONTENT_CHECKSUM_TABLES)
}

pub(crate) fn runtime_checksum(connection: &Connection) -> Result<String> {
    let mut hasher = Sha256::new();
    hash_query(
        connection,
        "SELECT save_id, world_id, shard_id, sector_id, schema_version, content_id, content_version, content_hash, content_package_id, seed_version, tick, fixed_delta_seconds, game_version FROM save_meta ORDER BY save_id",
        &mut hasher,
    )?;
    for (table, order) in RUNTIME_CHECKSUM_TABLES {
        hash_query(
            connection,
            &format!("SELECT * FROM \"{table}\" ORDER BY {order}"),
            &mut hasher,
        )?;
    }
    // Only hashed when used: saves from before these tables keep their checksum.
    for table in [
        "ship_motion_state",
        "ship_container_state",
        "ship_salvage_state",
        "ship_roll_state",
        "ship_dock_state",
        "ship_equipment_state",
        "ship_coupling_state",
    ] {
        let used = connection.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table})"),
            [],
            |row| row.get::<_, bool>(0),
        )?;
        if used {
            hash_query(
                connection,
                &format!("SELECT * FROM {table} ORDER BY ship_id"),
                &mut hasher,
            )?;
        }
    }
    for (table, order) in [
        ("freight_containers", "container_id"),
        ("freight_container_cargo", "container_id, ordinal"),
        ("freight_terminal_state", "container_id"),
        ("terminal_stock", "sector, station, ordinal"),
        (
            "build_sites",
            "sector, builder, builder_x, builder_y, builder_z, slot",
        ),
        ("installation_state", "sector, station, x, y, z"),
        (
            "installation_grievance",
            "sector, station, x, y, z, ship_id",
        ),
        ("industry_clock", "id"),
        ("industry_lines", "sector, station, line"),
        ("gas_clock", "id"),
        ("gas_clouds", "ordinal"),
        ("gas_scoops", "ship_id"),
        ("miner_delivery", "entity_id"),
        ("inactive_miner_delivery", "numeric_sector_id, npc_ordinal"),
        ("moored_ships", "ship_id"),
        ("save_rules", "id"),
        (
            "inactive_hardpoint_progress",
            "numeric_sector_id, npc_ordinal, stowed, ordinal",
        ),
    ]
    .into_iter()
    .chain(crate::flights::TABLES)
    .chain(crate::combat::TABLES.iter().copied())
    .chain(crate::ordnance::TABLES.iter().copied())
    .chain(crate::fleet_orders::TABLES)
    .chain(crate::shields::TABLES)
    {
        let used = connection.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table})"),
            [],
            |row| row.get::<_, bool>(0),
        )?;
        if used {
            hash_query(
                connection,
                &format!("SELECT * FROM {table} ORDER BY {order}"),
                &mut hasher,
            )?;
        }
    }
    Ok(hex_digest(hasher.finalize()))
}

fn checksum_for_tables(connection: &Connection, tables: &[(&str, &str)]) -> Result<String> {
    let mut hasher = Sha256::new();
    for (table, order) in tables {
        hash_query(
            connection,
            &format!("SELECT * FROM \"{table}\" ORDER BY {order}"),
            &mut hasher,
        )?;
    }
    Ok(hex_digest(hasher.finalize()))
}

fn hash_query(connection: &Connection, sql: &str, hasher: &mut Sha256) -> Result<()> {
    let mut statement = connection.prepare(sql)?;
    let column_names = statement.column_names();
    hash_bytes(hasher, sql.as_bytes());
    for name in column_names {
        hash_bytes(hasher, name.as_bytes());
    }
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        for index in 0..row.as_ref().column_count() {
            match row.get_ref(index)? {
                ValueRef::Null => hasher.update([0]),
                ValueRef::Integer(value) => {
                    hasher.update([1]);
                    hasher.update(value.to_be_bytes());
                }
                ValueRef::Real(value) => {
                    hasher.update([2]);
                    hasher.update(value.to_bits().to_be_bytes());
                }
                ValueRef::Text(value) => {
                    hasher.update([3]);
                    hash_bytes(hasher, value);
                }
                ValueRef::Blob(value) => {
                    hasher.update([4]);
                    hash_bytes(hasher, value);
                }
            }
        }
    }
    Ok(())
}

fn hash_bytes(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex_digest(Sha256::digest(bytes))
}

fn hex_digest(digest: impl AsRef<[u8]>) -> String {
    let bytes = digest.as_ref();
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use core::fmt::Write as _;
        let _ = write!(output, "{byte:02x}");
    }
    output
}
