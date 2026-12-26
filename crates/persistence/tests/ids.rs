use bevy_ecs::prelude::World;
use navpoint_persistence::{
    PersistenceError, SaveMetadata, SqlitePaths, SqlitePersistence, StableIdRegistry,
    capture_m2_snapshot,
};
use navpoint_simulation::spawn_test_sector;

fn paths(directory: &std::path::Path) -> SqlitePaths {
    SqlitePaths::new(
        directory.join("content.sqlite"),
        directory.join("save.sqlite"),
        directory.join("game.sqlite"),
    )
}

#[test]
fn rejected_module_registration_leaves_no_partial_mapping() {
    let mut world = World::new();
    let owner = world.spawn(()).id();
    let mut ids = StableIdRegistry::new();
    ids.register_ship_module(owner, 1, "module.a").unwrap();
    assert!(
        ids.register_ship_module(owner, 1, "module.b").is_err(),
        "duplicate local ID must fail"
    );
    ids.register_ship_module(owner, 2, "module.b")
        .expect("failed attempt must not reserve module.b");
    assert_eq!(ids.ship_module_id(owner, 2), Some("module.b"));
    assert_eq!(ids.ship_module_local(owner, "module.b"), Some(2));
}

#[test]
fn capture_never_falls_back_to_bevy_entity_indices() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let metadata = SaveMetadata::new(
        "save.ids",
        "world.local",
        "sector.main",
        0,
        "0.1.0",
        store.content_manifest(),
    );
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let error = capture_m2_snapshot(&world, &StableIdRegistry::new(), &metadata)
        .expect_err("missing stable IDs must be rejected");
    assert!(matches!(error, PersistenceError::MissingStableId(_)));
}
