mod common;

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_persistence::{
    SaveMetadata, SqlitePersistence, StableIdRegistry, capture_m2_snapshot,
};
use navpoint_simulation::{
    ActiveSector, BLUE_SECTOR, GameStockMode, HOME_SECTOR, JumpGate, ORE_CARGO, SimulationEvents,
    StationInventory, TestSector, position, set_motion, spawn_game_sector, step,
};

use common::{paths, registered_world};

fn drain_events(world: &mut World) {
    world.resource_mut::<SimulationEvents>().items.clear();
}

#[test]
fn save_in_blue_sector_load_and_jump_back() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.blue",
        "world.local",
        "sector.blue",
        10,
        "0.1.0",
        store.content_manifest(),
    );

    let mut original = World::new();
    spawn_game_sector(&mut original);
    // Reduce ore in HOME_SECTOR station 0 before leaving so we verify the
    // inactive sector's modified state survives saving in BLUE_SECTOR.
    let home = original.resource::<TestSector>().clone();
    {
        let mut inv = original
            .get::<StationInventory>(home.stations[0])
            .unwrap()
            .clone();
        inv.cargo.remove(&ORE_CARGO, 6.0).expect("remove ore");
        original.entity_mut(home.stations[0]).insert(inv);
    }
    // Jump from HOME_SECTOR into BLUE_SECTOR (1 station, 0 NPCs).
    let gate_pos = position(&original, home.gates[0]);
    set_motion(&mut original, home.player, gate_pos, Vec3::ZERO);
    step(&mut original);
    // Step a few ticks in BLUE_SECTOR so inactive HOME_SECTOR advances too.
    for _ in 0..5 {
        step(&mut original);
    }
    drain_events(&mut original);
    assert_eq!(original.resource::<TestSector>().id, BLUE_SECTOR);
    assert_eq!(original.resource::<TestSector>().stations.len(), 1);
    assert_eq!(original.resource::<TestSector>().npcs.len(), 0);

    let ids = registered_world(&mut original);
    let before = capture_m2_snapshot(&original, &ids, &metadata).expect("capture blue sector");
    assert_eq!(before.entity_count(), 2); // player + 1 blue station
    store
        .save_m2(&original, &ids, &metadata)
        .expect("save blue sector");

    // Verify normalized SQL tables hold real queryable rows for inactive HOME_SECTOR.
    let save_db = rusqlite::Connection::open(&store.paths().save).expect("open save sqlite");
    let state_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_state WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("state count");
    let station_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_stations WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("station count");
    let npc_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_npcs WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("npc count");
    let stack_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_cargo_stacks WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("stack count");
    assert_eq!(state_count, 1);
    assert_eq!(station_count, 3);
    assert_eq!(npc_count, 3);
    assert!(stack_count >= 9, "expected cargo stacks for 3 stations");

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let loaded_meta = store
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load blue sector");
    let after =
        capture_m2_snapshot(&loaded, &loaded_ids, &loaded_meta.metadata).expect("recapture blue");
    assert_eq!(before, after);

    // Numeric sector id and GameStockMode must survive the roundtrip.
    assert_eq!(loaded.resource::<TestSector>().id, BLUE_SECTOR);
    assert_eq!(loaded.resource::<ActiveSector>().0, BLUE_SECTOR);
    assert!(loaded.resource::<GameStockMode>().0);
    assert_eq!(loaded.resource::<TestSector>().stations.len(), 1);
    assert_eq!(loaded.resource::<TestSector>().npcs.len(), 0);
    assert_eq!(loaded.resource::<TestSector>().gates.len(), 2);
    let return_gate = loaded.resource::<TestSector>().gates[0];
    assert_eq!(
        loaded.get::<JumpGate>(return_gate).unwrap().target_sector,
        HOME_SECTOR
    );

    // Inactive HOME_SECTOR tick and modified cargo were persisted too!
    let home_store = loaded.resource::<navpoint_simulation::SectorStore>();
    assert!(
        home_store
            .sectors
            .get(&HOME_SECTOR)
            .expect("HOME_SECTOR stored")
            .tick
            >= 5
    );

    // Jump back to HOME_SECTOR through the restored gate.
    let return_gate_pos = position(&loaded, return_gate);
    let player = loaded.resource::<TestSector>().player;
    set_motion(&mut loaded, player, return_gate_pos, Vec3::ZERO);
    step(&mut loaded);
    assert_eq!(loaded.resource::<TestSector>().id, HOME_SECTOR);
    assert_eq!(loaded.resource::<ActiveSector>().0, HOME_SECTOR);
    assert_eq!(loaded.resource::<TestSector>().stations.len(), 3);
    assert_eq!(loaded.resource::<TestSector>().npcs.len(), 3);
    // Restored HOME_SECTOR preserved the reduced ore (14.0, not reset to 20.0).
    let first_home_station = loaded.resource::<TestSector>().stations[0];
    assert_eq!(
        loaded
            .get::<StationInventory>(first_home_station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        14.0
    );
}
