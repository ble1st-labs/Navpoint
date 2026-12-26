mod common;

use bevy_ecs::prelude::World;
use navpoint_persistence::{
    SaveMetadata, SqlitePersistence, StableIdRegistry, capture_m2_snapshot,
};
use navpoint_simulation::spawn_test_sector;

use common::{paths, registered_world};

#[test]
fn default_m2_sector_roundtrip_is_snapshot_equivalent() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.01",
        "world.local",
        "sector.main",
        42,
        "0.1.0",
        store.content_manifest(),
    );
    let mut original = World::new();
    spawn_test_sector(&mut original);
    let ids = registered_world(&mut original);
    let before = capture_m2_snapshot(&original, &ids, &metadata).expect("capture original");
    assert_eq!(before.entity_count(), 6);
    store
        .save_m2(&original, &ids, &metadata)
        .expect("save default M2 sector");

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let loaded_meta = store
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load default M2 sector");
    let after =
        capture_m2_snapshot(&loaded, &loaded_ids, &loaded_meta.metadata).expect("capture loaded");
    assert_eq!(before, after);
}
