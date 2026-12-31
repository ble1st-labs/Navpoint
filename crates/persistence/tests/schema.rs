use std::collections::{BTreeMap, BTreeSet};

use navpoint_persistence::{
    CONTENT_TABLES, IMPLEMENTED_CONTENT_TABLES, IMPLEMENTED_RUNTIME_TABLES, INFRASTRUCTURE_TABLES,
    SAVE_TABLES, SqlitePaths, SqlitePersistence,
};
use rusqlite::Connection;

fn paths(directory: &std::path::Path) -> SqlitePaths {
    SqlitePaths::new(
        directory.join("content.sqlite"),
        directory.join("save.sqlite"),
        directory.join("game.sqlite"),
    )
}

#[test]
fn migrations_cover_all_documented_tables_and_keep_future_tables_empty() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let store = SqlitePersistence::open(paths.clone()).expect("open migrated databases");
    assert_eq!(store.content_manifest().content_id, "navpoint-m2");
    assert_eq!(CONTENT_TABLES.len(), 24);
    assert_eq!(SAVE_TABLES.len(), 74);
    assert_eq!(INFRASTRUCTURE_TABLES.len(), 3);
    let unique = CONTENT_TABLES
        .iter()
        .chain(SAVE_TABLES)
        .chain(INFRASTRUCTURE_TABLES)
        .copied()
        .collect::<BTreeSet<_>>();
    assert_eq!(unique.len(), 98);
    assert_eq!(IMPLEMENTED_CONTENT_TABLES.len(), 12);
    assert_eq!(IMPLEMENTED_RUNTIME_TABLES.len(), 22);

    let mut statuses = BTreeMap::new();
    for (path, tables) in [
        (&paths.content, CONTENT_TABLES),
        (&paths.save, SAVE_TABLES),
        (&paths.infrastructure, INFRASTRUCTURE_TABLES),
    ] {
        let connection = Connection::open(path).expect("open SQLite file");
        let version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .expect("user_version");
        assert_eq!(version, 1);
        let migration_count = connection
            .query_row("SELECT COUNT(*) FROM persistence_migrations", [], |row| {
                row.get::<_, i64>(0)
            })
            .expect("migration count");
        assert_eq!(migration_count, 1);
        for table in tables {
            let exists = connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                    [table],
                    |row| row.get::<_, bool>(0),
                )
                .expect("table lookup");
            assert!(exists, "missing table {table} in {}", path.display());
            let status = connection
                .query_row(
                    "SELECT implementation_status FROM persistence_table_status WHERE table_name = ?1",
                    [table],
                    |row| row.get::<_, String>(0),
                )
                .expect("table status");
            statuses.insert(*table, status);
        }
        let mut statement = connection
            .prepare("SELECT table_name FROM persistence_table_status WHERE implementation_status IN ('future_empty', 'unimplemented_empty')")
            .expect("status query");
        let future = statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("status rows")
            .collect::<Result<Vec<_>, _>>()
            .expect("status values");
        for table in future {
            let count = connection
                .query_row(&format!("SELECT COUNT(*) FROM \"{table}\""), [], |row| {
                    row.get::<_, i64>(0)
                })
                .expect("future table count");
            assert_eq!(count, 0, "future table {table} must be empty");
        }
    }

    let status_count = |status: &str| {
        statuses
            .values()
            .filter(|actual| actual.as_str() == status)
            .count()
    };
    assert_eq!(statuses.len(), 98);
    assert_eq!(status_count("implemented_m2_content"), 12);
    assert_eq!(status_count("implemented_m2_runtime"), 22);
    assert_eq!(status_count("implemented_metadata"), 1);
    assert_eq!(status_count("foundation_only"), 1);
    assert_eq!(status_count("future_empty"), 61);
    assert_eq!(status_count("unimplemented_empty"), 1);

    let content = Connection::open(&paths.content).expect("content connection");
    // One row per ship class, and one per piece of its standard loadout.
    let classes = navpoint_simulation::SHIP_CLASSES.len() as i64;
    let loadout_entries = navpoint_simulation::SHIP_CLASSES
        .iter()
        .map(|class| class.standard_loadout.len() as i64)
        .sum::<i64>();
    assert_eq!(classes, 26);
    for (table, expected) in [
        // One cargo class per good.
        ("resources", 62),
        ("module_definitions", 207),
        ("weapon_definitions", 156),
        ("flight_profiles", classes),
        ("engine_profiles", classes),
        ("ship_classes", classes),
        ("default_loadouts", classes),
        ("default_loadout_entries", loadout_entries),
        ("recipes", 1),
        ("recipe_stacks", 2),
    ] {
        let count = content
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get::<_, i64>(0)
            })
            .expect("content count");
        assert_eq!(count, expected, "unexpected {table} seed count");
    }
}
