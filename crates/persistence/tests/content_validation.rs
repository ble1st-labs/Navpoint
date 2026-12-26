mod common;

use std::path::Path;

use bevy_ecs::prelude::World;
use navpoint_persistence::{
    PersistenceError, SaveMetadata, SqlitePaths, SqlitePersistence, StableIdRegistry,
};
use navpoint_simulation::spawn_test_sector;
use rusqlite::Connection;

use common::{paths, registered_world};

fn saved_fixture(directory: &Path) -> (SqlitePersistence, SqlitePaths) {
    let paths = paths(directory);
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = SaveMetadata::new(
        "save.validation",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    );
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ids = registered_world(&mut world);
    store
        .save_m2(&world, &ids, &metadata)
        .expect("save fixture");
    (store, paths)
}

fn load_error(store: &mut SqlitePersistence) -> PersistenceError {
    let mut world = World::new();
    let mut ids = StableIdRegistry::new();
    store
        .load_m2(&mut world, &mut ids)
        .expect_err("load must fail")
}

#[test]
fn save_content_version_mismatch_is_rejected() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let (mut store, paths) = saved_fixture(temporary.path());
    let connection = Connection::open(&paths.save).expect("save connection");
    connection
        .execute(
            "UPDATE save_meta SET content_version = content_version + 1, seed_version = seed_version + 1",
            [],
        )
        .expect("change save content version");
    drop(connection);
    let error = load_error(&mut store);
    assert!(
        matches!(
            error,
            PersistenceError::ContentVersionMismatch {
                expected: 1,
                actual: 2
            }
        ),
        "unexpected error: {error:?}"
    );
}

#[test]
fn save_content_hash_mismatch_is_rejected() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let (mut store, paths) = saved_fixture(temporary.path());
    let connection = Connection::open(&paths.save).expect("save connection");
    connection
        .execute(
            "UPDATE save_meta SET content_hash = '0000000000000000000000000000000000000000000000000000000000000000'",
            [],
        )
        .expect("change save content hash");
    drop(connection);
    assert!(matches!(
        load_error(&mut store),
        PersistenceError::ContentHashMismatch { .. }
    ));
}

#[test]
fn changed_content_rows_are_detected_when_reopening() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let (store, paths) = saved_fixture(temporary.path());
    drop(store);
    let connection = Connection::open(&paths.content).expect("content connection");
    connection
        .execute(
            "UPDATE resources SET unit_mass = x'00000000' WHERE resource_id = 'ore'",
            [],
        )
        .expect("tamper content row");
    drop(connection);
    let error = match SqlitePersistence::open(paths) {
        Ok(_) => panic!("content hash must be checked"),
        Err(error) => error,
    };
    assert!(matches!(
        error,
        PersistenceError::ContentHashMismatch { .. }
    ));
}

#[test]
fn reopening_untouched_databases_is_idempotent() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let (store, paths) = saved_fixture(temporary.path());
    let manifest = store.content_manifest().clone();
    drop(store);
    let reopened = SqlitePersistence::open(paths).expect("reopen unchanged databases");
    assert_eq!(reopened.content_manifest(), &manifest);
}
