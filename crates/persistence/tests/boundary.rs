mod common;

use std::path::Path;

use bevy_ecs::prelude::World;
use navpoint_persistence::{PersistenceError, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    SimulationConfig, SimulationEvent, SimulationEvents, TestSector, spawn_test_sector,
};

use common::{paths, registered_world};

fn fixture(directory: &Path) -> (SqlitePersistence, World, StableIdRegistry, SaveMetadata) {
    let store = SqlitePersistence::open(paths(directory)).expect("open store");
    let metadata = SaveMetadata::new(
        "save.boundary",
        "world.local",
        "sector.main",
        10,
        "0.1.0",
        store.content_manifest(),
    );
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ids = registered_world(&mut world);
    (store, world, ids, metadata)
}

#[test]
fn non_60_hz_delta_is_rejected() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let (mut store, mut world, ids, metadata) = fixture(temporary.path());
    world.resource_mut::<SimulationConfig>().fixed_delta_seconds = 1.0 / 50.0;
    let error = store
        .save_m2(&world, &ids, &metadata)
        .expect_err("non-60-Hz save must fail");
    assert!(matches!(error, PersistenceError::InvalidState(_)));
}

#[test]
fn undrained_transient_events_are_not_silently_dropped() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let (mut store, mut world, ids, metadata) = fixture(temporary.path());
    let station = world.resource::<TestSector>().stations[0];
    world
        .resource_mut::<SimulationEvents>()
        .items
        .push(SimulationEvent::Docked { station });
    let error = store
        .save_m2(&world, &ids, &metadata)
        .expect_err("undrained events must fail the save");
    assert!(matches!(
        error,
        PersistenceError::TransientStateNotDrained("SimulationEvents")
    ));
}
