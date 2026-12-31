mod common;

use bevy_ecs::prelude::World;
use navpoint_persistence::{SaveMetadata, SqlitePaths, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{SHIP_STATS, spawn_test_sector};
use rusqlite::Connection;

use common::{paths, registered_world};

/// Content hash of a freshly seeded database; `ship_stats` stays outside of it.
/// Saves pin the hash of the database they were written with.  An existing
/// database is not seeded again, so it keeps its hash and its saves; before
/// every ship had a class a fresh one had
/// `9c62fe6c6190c765879f5fe8ee32ccea63dc6fc4ac4f9431455b5efa5ce7836e`, before
/// the building goods
/// `36d27e782390c5855afbca8ad79442409f1e6e4095b81c7ce395a9e21acdb943`, before
/// the stronger point defense
/// `b32110df54eb3bdbcd097165abeaf13b44239d605d2ae2dfaeccc9a9a82525f7`, before a
/// cargo class for every good
/// `3ef5a1ba7f0f4902835a7988ac823a06431897c74c4fe426a513f0345df4c1e2`.
const CONTENT_HASH_WITHOUT_SHIP_STATS: &str =
    "699e909b79288d432fa9a2fbc10feaaaa2b979c97944142464ecbbae36102398";

type Row = (String, String, String, Option<String>, f32, f32, f32);

fn rows(paths: &SqlitePaths) -> Vec<Row> {
    let connection = Connection::open(&paths.content).expect("content connection");
    let mut statement = connection
        .prepare("SELECT asset_id, name, size, ship_class_id, hull_max, cargo_hull_volume, shield_max FROM ship_stats ORDER BY asset_id")
        .expect("query");
    statement
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("values")
}

fn expected() -> Vec<Row> {
    let mut rows: Vec<Row> = SHIP_STATS
        .iter()
        .map(|stats| {
            (
                stats.asset_id.to_string(),
                stats.name.to_string(),
                stats.size.as_str().to_string(),
                stats.class.map(|class| class.as_str().to_string()),
                stats.hull_max,
                stats.cargo_hull_volume,
                stats.shield_max,
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

#[test]
fn new_content_database_holds_every_ship() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let store = SqlitePersistence::open(paths.clone()).expect("open store");
    assert_eq!(
        store.content_manifest().content_hash,
        CONTENT_HASH_WITHOUT_SHIP_STATS
    );
    assert_eq!(rows(&paths), expected());
}

#[test]
fn existing_content_and_save_get_the_table_and_still_load() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = SaveMetadata::new(
        "save.ship-stats",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    );
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ids = registered_world(&mut world);
    let receipt = store.save_m2(&world, &ids, &metadata).expect("save");
    drop(store);

    // The state of a content file from before the table existed.
    Connection::open(&paths.content)
        .expect("content connection")
        .execute_batch("DROP TABLE ship_stats")
        .expect("drop table");

    let mut reopened = SqlitePersistence::open(paths.clone()).expect("reopen old databases");
    assert_eq!(rows(&paths), expected());
    let loaded = reopened
        .load_m2(&mut World::new(), &mut StableIdRegistry::new())
        .expect("load old save");
    assert_eq!(loaded.checksum, receipt.checksum);
}

#[test]
fn reopening_restores_changed_values() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    drop(SqlitePersistence::open(paths.clone()).expect("open store"));
    Connection::open(&paths.content)
        .expect("content connection")
        .execute_batch(
            "UPDATE ship_stats SET hull_max = 1;
             INSERT INTO ship_stats VALUES ('ship.removed', 'Alt', 'S', NULL, 1, 0, 0);",
        )
        .expect("change rows");
    drop(SqlitePersistence::open(paths.clone()).expect("reopen"));
    assert_eq!(rows(&paths), expected());
}
