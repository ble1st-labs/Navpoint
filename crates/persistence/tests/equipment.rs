//! Ausrüstung in Spielstand und Content-Datenbank.

mod common;

use bevy_ecs::prelude::World;
use navpoint_persistence::{SaveMetadata, SqlitePaths, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    SHIP_STATS, ShieldState, ShipEquipment, TestSector, Utility, equip, spawn_test_sector,
};
use rusqlite::Connection;

use common::{paths, registered_world};

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.equipment",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

fn count(paths: &SqlitePaths, sql: &str) -> i64 {
    Connection::open(&paths.content)
        .expect("content connection")
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

fn loaded_player(store: &mut SqlitePersistence) -> (ShipEquipment, f32) {
    let mut world = World::new();
    store
        .load_m2(&mut world, &mut StableIdRegistry::new())
        .expect("load");
    let player = world.resource::<TestSector>().player;
    (
        world
            .get::<ShipEquipment>(player)
            .expect("equipment")
            .clone(),
        world.get::<ShieldState>(player).expect("shield").max,
    )
}

#[test]
fn fit_and_magazine_are_saved_with_the_ship() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let base = world.get::<ShieldState>(player).expect("shield").max;
    let mut changed = ShipEquipment::standard(navpoint_simulation::ShipClassId::Standard);
    changed.utility = vec![Some(Utility::ShieldBooster)];
    changed.decoys = 5;
    changed.decoy_cooldown = 1.5;
    equip(&mut world, player, changed.clone());
    let ids = registered_world(&mut world);
    let metadata = metadata(&store);
    store.save_m2(&world, &ids, &metadata).expect("save");

    let (restored, shield) = loaded_player(&mut store);
    assert_eq!(restored, changed);
    assert_eq!(shield, base * 1.25);
}

#[test]
fn a_save_without_equipment_gets_the_standard_fit() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    // As written by a version without equipment.
    let ships: Vec<_> = world
        .query_filtered::<bevy_ecs::prelude::Entity, bevy_ecs::prelude::With<ShipEquipment>>()
        .iter(&world)
        .collect();
    for ship in ships {
        world.entity_mut(ship).remove::<ShipEquipment>();
    }
    let ids = registered_world(&mut world);
    let metadata = metadata(&store);
    store.save_m2(&world, &ids, &metadata).expect("save");

    let (restored, _) = loaded_player(&mut store);
    assert_eq!(
        restored,
        ShipEquipment::standard(navpoint_simulation::ShipClassId::Standard)
    );
}

#[test]
fn content_database_lists_the_equipment_of_every_ship() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    drop(SqlitePersistence::open(paths.clone()).expect("open store"));
    assert_eq!(
        count(&paths, "SELECT COUNT(*) FROM ship_equipment"),
        SHIP_STATS.len() as i64
    );
    assert_eq!(
        count(
            &paths,
            "SELECT COUNT(*) FROM ship_equipment e JOIN ship_stats s USING (asset_id) WHERE e.utility_slots >= 1"
        ),
        SHIP_STATS.len() as i64
    );
    // Cloak only in S and M, hangar only in L.
    assert_eq!(count(&paths, "SELECT COUNT(*) FROM utility_equipment"), 21);
    assert_eq!(count(&paths, "SELECT COUNT(*) FROM decoy_ammunition"), 1);
}
