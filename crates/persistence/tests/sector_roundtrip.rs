mod common;

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_persistence::{
    SaveMetadata, SqlitePersistence, StableIdRegistry, capture_m2_snapshot,
};
use navpoint_simulation::{
    ALLOY_CARGO, ALLOY_PRODUCTION_RECIPE, ActiveSector, Asteroid, BLUE_SECTOR, CargoHold,
    CargoStack, GameStockMode, HOME_SECTOR, JumpGate, MiningPhase, ModuleInventory, NpcMiner,
    ORE_CARGO, ShipClassId, ShipState, SimulationEvents, StationBufferCapacity, StationDefense,
    StationInventory, StationModuleInventory, TestSector, position, set_motion, spawn_game_sector,
    step,
};

use common::{paths, registered_world};

fn drain_events(world: &mut World) {
    world.resource_mut::<SimulationEvents>().items.clear();
    if let Some(mut combat) = world.get_resource_mut::<navpoint_simulation::CombatEvents>() {
        combat.items.clear();
    }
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
    // Reduce ore in HOME_SECTOR station 0, mine down the asteroid, and advance
    // the NPC miner cargo/phase before leaving so we verify inactive state
    // survives saving in BLUE_SECTOR.
    let home = original.resource::<TestSector>().clone();
    {
        let mut inv = original
            .get::<StationInventory>(home.stations[0])
            .unwrap()
            .clone();
        inv.cargo.remove(&ORE_CARGO, 6.0).expect("remove ore");
        original.entity_mut(home.stations[0]).insert(inv);
    }
    let asteroid_entity = original
        .iter_entities()
        .find(|e| e.contains::<Asteroid>())
        .expect("home asteroid")
        .id();
    original
        .get_mut::<Asteroid>(asteroid_entity)
        .expect("asteroid mut")
        .ore_remaining = 4912.0;
    let miner_entity = *home
        .npcs
        .iter()
        .find(|&&e| original.get::<NpcMiner>(e).is_some())
        .expect("home miner");
    {
        let mut miner = original.get_mut::<NpcMiner>(miner_entity).unwrap();
        miner.phase = MiningPhase::Mining;
        miner.ore_buffer = 1.5;
    }
    original
        .get_mut::<CargoHold>(miner_entity)
        .unwrap()
        .add(&ORE_CARGO, 9.0)
        .expect("add mined ore");
    assert!(navpoint_simulation::recompute_ship_derived(
        &mut original,
        miner_entity
    ));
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
    let asteroid_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_asteroids WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("asteroid count");
    let inactive_miner_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_npcs WHERE numeric_sector_id = 0 AND class_id = 'miner' AND miner_phase IS NOT NULL",
            [],
            |r| r.get(0),
        )
        .expect("inactive miner count");
    assert_eq!(state_count, 1);
    assert_eq!(station_count, 3);
    assert_eq!(npc_count, 3);
    assert_eq!(asteroid_count, 1);
    assert_eq!(inactive_miner_count, 1);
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
    // Restored HOME_SECTOR preserved the asteroid reserve (and never reset to
    // 5000.0; inactive ticks may have mined additional whole 3-ore pulses) and
    // miner state/class/cargo.
    let restored_asteroid = loaded
        .iter_entities()
        .find_map(|e| e.get::<Asteroid>().copied())
        .expect("restored asteroid");
    let mined_while_inactive = 4912.0 - restored_asteroid.ore_remaining;
    assert!(
        mined_while_inactive >= 0.0 && restored_asteroid.ore_remaining < 5000.0,
        "unexpected asteroid ore_remaining: {}",
        restored_asteroid.ore_remaining
    );
    let restored_miner_entity = *loaded
        .resource::<TestSector>()
        .npcs
        .iter()
        .find(|&&e| loaded.get::<NpcMiner>(e).is_some())
        .expect("restored miner");
    assert_eq!(
        loaded
            .get::<ShipState>(restored_miner_entity)
            .unwrap()
            .class
            .id,
        ShipClassId::Miner
    );
    let restored_miner = loaded.get::<NpcMiner>(restored_miner_entity).unwrap();
    assert_eq!(restored_miner.phase, MiningPhase::Mining);
    assert_eq!(restored_miner.ore_buffer, 1.5);
    assert_eq!(
        loaded
            .get::<CargoHold>(restored_miner_entity)
            .unwrap()
            .quantity(&ORE_CARGO),
        9.0 + mined_while_inactive
    );
    assert_eq!(
        loaded
            .get::<ModuleInventory>(restored_miner_entity)
            .unwrap()
            .hardpoints
            .len(),
        4
    );
}

#[test]
fn save_in_home_sector_preserves_active_asteroid_and_miner() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.home",
        "world.local",
        "sector.home",
        25,
        "0.1.0",
        store.content_manifest(),
    );

    let mut original = World::new();
    spawn_game_sector(&mut original);
    let asteroid_entity = original
        .iter_entities()
        .find(|e| e.contains::<Asteroid>())
        .expect("home asteroid")
        .id();
    original
        .get_mut::<Asteroid>(asteroid_entity)
        .unwrap()
        .ore_remaining = 4875.0;
    let home = original.resource::<TestSector>().clone();
    let miner_entity = *home
        .npcs
        .iter()
        .find(|&&e| original.get::<NpcMiner>(e).is_some())
        .expect("home miner");
    {
        let mut miner = original.get_mut::<NpcMiner>(miner_entity).unwrap();
        miner.phase = MiningPhase::GoToOutboundGate;
        miner.ore_buffer = 0.75;
    }
    original
        .get_mut::<CargoHold>(miner_entity)
        .unwrap()
        .add(&ORE_CARGO, 27.0)
        .expect("add ore");
    assert!(navpoint_simulation::recompute_ship_derived(
        &mut original,
        miner_entity
    ));

    let ids = registered_world(&mut original);
    let before = capture_m2_snapshot(&original, &ids, &metadata).expect("capture home");
    store
        .save_m2(&original, &ids, &metadata)
        .expect("save home");

    let save_db = rusqlite::Connection::open(&store.paths().save).expect("open save sqlite");
    let active_asteroid_count: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM sector_asteroids WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("sector_asteroids count");
    let active_miner_count: i64 = save_db
        .query_row("SELECT COUNT(*) FROM npc_miner_state", [], |r| r.get(0))
        .expect("npc_miner_state count");
    assert_eq!(active_asteroid_count, 1);
    assert_eq!(active_miner_count, 1);

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let loaded_meta = store
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load home");
    let after =
        capture_m2_snapshot(&loaded, &loaded_ids, &loaded_meta.metadata).expect("recapture home");
    assert_eq!(before, after);

    let restored_asteroid = loaded
        .iter_entities()
        .find_map(|e| e.get::<Asteroid>().copied())
        .expect("restored active asteroid");
    assert_eq!(restored_asteroid.ore_remaining, 4875.0);
    let restored_miner_entity = *loaded
        .resource::<TestSector>()
        .npcs
        .iter()
        .find(|&&e| loaded.get::<NpcMiner>(e).is_some())
        .expect("restored active miner");
    assert_eq!(
        loaded
            .get::<ShipState>(restored_miner_entity)
            .unwrap()
            .class
            .id,
        ShipClassId::Miner
    );
    let restored_miner = loaded.get::<NpcMiner>(restored_miner_entity).unwrap();
    assert_eq!(restored_miner.phase, MiningPhase::GoToOutboundGate);
    assert_eq!(restored_miner.ore_buffer, 0.75);
    assert_eq!(
        loaded
            .get::<CargoHold>(restored_miner_entity)
            .unwrap()
            .quantity(&ORE_CARGO),
        27.0
    );
}

#[test]
fn save_in_blue_sector_preserves_inactive_modules_hardpoints_and_station_runtime() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.inactive.deep",
        "world.local",
        "sector.blue",
        42,
        "0.1.0",
        store.content_manifest(),
    );

    let mut original = World::new();
    spawn_game_sector(&mut original);
    let home = original.resource::<TestSector>().clone();
    let station0 = home.stations[0];
    {
        let mut inv = original.get_mut::<StationInventory>(station0).unwrap();
        inv.permissions.allow_unload = false;
        inv.permissions.allowed_classes = vec![ORE_CARGO.id];
    }
    {
        let mut cap = original.get_mut::<StationBufferCapacity>(station0).unwrap();
        cap.volume = 96.0;
        cap.mass = 80.0;
    }
    let (prod_instance_id, expected_station_hull) = {
        let mut mods = original
            .get_mut::<StationModuleInventory>(station0)
            .unwrap();
        let prod_mod = mods
            .modules
            .iter_mut()
            .find(|m| m.definition.id == "production_bay")
            .expect("station production module");
        prod_mod.hull = 55.5;
        prod_mod.active = true;
        prod_mod.production.recipe = Some(&ALLOY_PRODUCTION_RECIPE);
        prod_mod.production.running = true;
        prod_mod.production.enabled = false;
        prod_mod.production.progress_seconds = 1.25;
        prod_mod.production.energy_invested = 20.0;
        prod_mod
            .production
            .reserved_inputs
            .push(CargoStack::new(&ORE_CARGO, 2.0));
        prod_mod
            .production
            .pending_outputs
            .push(CargoStack::new(&ALLOY_CARGO, 1.0));
        prod_mod.production.pending_reported = true;
        (prod_mod.instance_id, prod_mod.hull)
    };
    {
        let mut def = original.get_mut::<StationDefense>(station0).unwrap();
        def.enabled = true;
        def.auto_acquire = true;
        def.aim_direction = Vec3::new(0.6, 0.0, -0.8);
        def.energy_demand = 4.5;
        def.triggered = true;
        def.charge = 3.25;
        def.cooldown_remaining = 0.75;
        def.ammo = 11;
    }

    let npc0 = home.npcs[0];
    let (npc_hp_aim, npc_hp_charge, npc_hp_cooldown, npc_hp_ammo, npc_mod_hull) = {
        let mut mods = original.get_mut::<ModuleInventory>(npc0).unwrap();
        let m = mods.modules.first_mut().expect("npc module");
        m.hull = 41.25;
        m.active = false;
        let npc_mod_hull = m.hull;
        let hp = mods
            .hardpoints
            .iter_mut()
            .find(|h| h.is_occupied())
            .expect("npc occupied hardpoint");
        hp.aim_direction = Vec3::new(0.0, 0.6, -0.8);
        hp.auto_acquire = true;
        hp.enabled = true;
        hp.triggered = true;
        hp.charge = 2.5;
        hp.cooldown_remaining = 0.5;
        hp.ammo = 7;
        (
            hp.aim_direction,
            hp.charge,
            hp.cooldown_remaining,
            hp.ammo,
            npc_mod_hull,
        )
    };
    {
        let mut state = original.get_mut::<ShipState>(npc0).unwrap();
        state.propulsion_supply_ratio = 0.75;
        state.last_propulsion_demand = 12.0;
    }

    // Archive HOME_SECTOR directly into SectorStore and switch to BLUE_SECTOR
    // without running an extra simulation tick so we assert exact bit-for-bit
    // persistence of pending_outputs, reserved_inputs, cooldowns, and charges.
    assert!(navpoint_simulation::transition_to_sector(
        &mut original,
        BLUE_SECTOR
    ));
    drain_events(&mut original);
    assert_eq!(original.resource::<TestSector>().id, BLUE_SECTOR);

    let ids = registered_world(&mut original);
    let before = capture_m2_snapshot(&original, &ids, &metadata).expect("capture deep");
    store
        .save_m2(&original, &ids, &metadata)
        .expect("save deep");

    let save_db = rusqlite::Connection::open(&store.paths().save).expect("open save sqlite");
    let st_mod_rows: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_station_modules WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("station modules count");
    let st_mod_cargo_rows: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_station_module_cargo WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("station module cargo count");
    let npc_mod_rows: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_npc_modules WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("npc modules count");
    let npc_hp_rows: i64 = save_db
        .query_row(
            "SELECT COUNT(*) FROM inactive_sector_npc_hardpoints WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("npc hardpoints count");
    assert!(st_mod_rows >= 3);
    assert_eq!(st_mod_cargo_rows, 2); // 1 reserved_input + 1 pending_output
    assert!(npc_mod_rows > 0);
    assert!(npc_hp_rows > 0);

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let loaded_meta = store
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load deep");
    let after =
        capture_m2_snapshot(&loaded, &loaded_ids, &loaded_meta.metadata).expect("recapture deep");
    assert_eq!(before, after);

    // Jump directly back via sector load (no extra simulation tick) and inspect exact fields.
    navpoint_simulation::load_sector(&mut loaded, HOME_SECTOR);
    let restored_home = loaded.resource::<TestSector>().clone();
    let rs0 = restored_home.stations[0];
    let rinv = loaded.get::<StationInventory>(rs0).unwrap();
    assert!(!rinv.permissions.allow_unload);
    assert_eq!(rinv.permissions.allowed_classes, vec![ORE_CARGO.id]);
    let rcap = loaded.get::<StationBufferCapacity>(rs0).unwrap();
    assert_eq!(rcap.volume, 96.0);
    assert_eq!(rcap.mass, 80.0);
    let rmods = loaded.get::<StationModuleInventory>(rs0).unwrap();
    let rprod = rmods
        .modules
        .iter()
        .find(|m| m.instance_id == prod_instance_id)
        .expect("restored prod module");
    assert_eq!(rprod.hull, expected_station_hull);
    assert!(rprod.active);
    assert!(rprod.production.running);
    assert_eq!(rprod.production.recipe, Some(&ALLOY_PRODUCTION_RECIPE));
    assert_eq!(rprod.production.progress_seconds, 1.25);
    assert_eq!(rprod.production.energy_invested, 20.0);
    assert_eq!(rprod.production.reserved_inputs.len(), 1);
    assert_eq!(rprod.production.pending_outputs.len(), 1);
    assert!(rprod.production.pending_reported);
    let rdef = loaded.get::<StationDefense>(rs0).unwrap();
    assert!(rdef.enabled);
    assert!(rdef.auto_acquire);
    assert_eq!(rdef.aim_direction, Vec3::new(0.6, 0.0, -0.8));
    assert_eq!(rdef.energy_demand, 4.5);
    assert!(rdef.triggered);
    assert_eq!(rdef.charge, 3.25);
    assert_eq!(rdef.cooldown_remaining, 0.75);
    assert_eq!(rdef.ammo, 11);

    let rnpc0 = restored_home.npcs[0];
    let rnpc_mods = loaded.get::<ModuleInventory>(rnpc0).unwrap();
    assert_eq!(rnpc_mods.modules[0].hull, npc_mod_hull);
    assert!(!rnpc_mods.modules[0].active);
    let rhp = rnpc_mods
        .hardpoints
        .iter()
        .find(|h| h.is_occupied())
        .expect("restored npc hp");
    assert_eq!(rhp.aim_direction, npc_hp_aim);
    assert!(rhp.auto_acquire);
    assert!(rhp.enabled);
    assert!(rhp.triggered);
    assert_eq!(rhp.charge, npc_hp_charge);
    assert_eq!(rhp.cooldown_remaining, npc_hp_cooldown);
    assert_eq!(rhp.ammo, npc_hp_ammo);
    let rstate = loaded.get::<ShipState>(rnpc0).unwrap();
    assert_eq!(rstate.propulsion_supply_ratio, 0.75);
    assert_eq!(rstate.last_propulsion_demand, 12.0);
}

#[test]
fn is_planet_sector_roundtrips_for_active_and_inactive_sectors() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.planet_flag",
        "world.local",
        "sector.blue",
        5,
        "0.1.0",
        store.content_manifest(),
    );

    let mut original = World::new();
    spawn_game_sector(&mut original);
    // Override HOME_SECTOR flag to false and BLUE_SECTOR to true to prove the
    // persisted SQLite boolean is restored rather than recomputed from IDs.
    *original.resource_mut::<navpoint_simulation::IsPlanetSector>() =
        navpoint_simulation::IsPlanetSector(false);
    navpoint_simulation::load_sector(&mut original, BLUE_SECTOR);
    *original.resource_mut::<navpoint_simulation::IsPlanetSector>() =
        navpoint_simulation::IsPlanetSector(true);

    let ids = registered_world(&mut original);
    store
        .save_m2(&original, &ids, &metadata)
        .expect("save planet flags");

    let save_db = rusqlite::Connection::open(&store.paths().save).expect("open save sqlite");
    let active_flag: i64 = save_db
        .query_row(
            "SELECT is_planet_sector FROM sectors WHERE numeric_sector_id = 1",
            [],
            |r| r.get(0),
        )
        .expect("active is_planet_sector");
    let inactive_flag: i64 = save_db
        .query_row(
            "SELECT is_planet_sector FROM inactive_sector_state WHERE numeric_sector_id = 0",
            [],
            |r| r.get(0),
        )
        .expect("inactive is_planet_sector");
    assert_eq!(active_flag, 1);
    assert_eq!(inactive_flag, 0);

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    store
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load planet flags");
    assert!(loaded.resource::<navpoint_simulation::IsPlanetSector>().0);

    navpoint_simulation::load_sector(&mut loaded, HOME_SECTOR);
    assert!(!loaded.resource::<navpoint_simulation::IsPlanetSector>().0);
}
