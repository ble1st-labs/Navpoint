#[allow(dead_code)]
mod common;

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

const TABLES: [&str; 3] = ["gas_clock", "gas_clouds", "gas_scoops"];

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.gas",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

/// The clouds, the two stations which take gas, both NPC collectors and the
/// player as a Pelikan scooping in the home cloud.
fn gas_world() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    world.insert_resource(GasClouds::game());
    world.init_resource::<TerminalStocks>();
    let player = world.resource::<TestSector>().player;
    initialize_ship_runtime(&mut world, player, ship_class_by_id(ShipClassId::Pelikan));
    for (kind, at) in [
        (DockKind::Refinery, Vec3::new(811.0, 0.0, -1_262.0)),
        (DockKind::Chemistry, Vec3::new(1_352.0, 0.0, -1_861.0)),
    ] {
        spawn_dock(&mut world, player, kind, at);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    spawn_gas_collectors(&mut world);
    set_motion(&mut world, player, HOME_CLOUD_POSITION, Vec3::ZERO);
    queue_gas_request(&mut world, player, GasRequest::Start);
    world
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
    }
}

type Collector = (NpcMiner, [u32; 3], f32);

/// Clouds, stocks, every collector with place and load, and the player's
/// scoop and load.
fn state(
    world: &mut World,
) -> (
    GasClouds,
    TerminalStocks,
    Vec<Collector>,
    Option<GasScoop>,
    f32,
) {
    let gas = good_class(GAS_GOOD).unwrap();
    let bits = |at: Vec3| at.to_array().map(f32::to_bits);
    let sector = world.resource::<TestSector>().clone();
    let mut collectors = Vec::new();
    for npc in sector.npcs {
        if let Some(&miner) = world.get::<NpcMiner>(npc) {
            let at = bits(world.get::<Position>(npc).unwrap().0);
            let load = cargo_aboard(world, npc).unwrap().quantity(gas);
            collectors.push((miner, at, load));
        }
    }
    for stored in world.resource::<SectorStore>().sectors.values() {
        for npc in &stored.npcs {
            if let Some(miner) = npc.miner {
                let load = npc.cargo_aboard().quantity(gas);
                collectors.push((miner, bits(npc.position), load));
            }
        }
    }
    let scoop = world.get::<GasScoop>(sector.player).copied();
    let load = cargo_aboard(world, sector.player).unwrap().quantity(gas);
    (
        world.resource::<GasClouds>().clone(),
        world.resource::<TerminalStocks>().clone(),
        collectors,
        scoop,
        load,
    )
}

#[test]
fn clouds_collectors_and_scoops_run_on_the_same_after_loading() {
    // Away, the player leaves the cloud and the scoop with it.
    for away in [false, true] {
        for seconds in [20, 260, 385] {
            let temporary = tempfile::tempdir().expect("temporary directory");
            let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
            let metadata = metadata(&store);
            let mut world = gas_world();
            run(&mut world, seconds * 60 + 17);
            if away {
                load_sector(&mut world, BLUE_SECTOR);
                run(&mut world, 60);
            }
            let ids = registered_world(&mut world);
            let receipt = store.save_m2(&world, &ids, &metadata).expect("save");
            let mut loaded = World::new();
            let checked = store
                .load_m2(&mut loaded, &mut StableIdRegistry::new())
                .expect("load");
            assert_eq!(checked.checksum, receipt.checksum);
            let before = state(&mut world);
            assert_eq!(before.2.len(), 2);
            assert_eq!(before.3.is_some(), !away && seconds < 250);
            assert_eq!(state(&mut loaded), before, "away {away}, {seconds} s");

            run(&mut world, 90 * 60);
            run(&mut loaded, 90 * 60);
            assert_eq!(
                state(&mut loaded),
                state(&mut world),
                "away {away}, {seconds} s"
            );
        }
    }
}

#[test]
fn a_save_from_before_the_gas_loads_without_clouds() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = metadata(&store);
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ids = registered_world(&mut world);
    let receipt = store.save_m2(&world, &ids, &metadata).expect("save");
    drop(store);
    let connection = Connection::open(&paths.save).expect("save connection");
    for table in TABLES {
        connection
            .execute_batch(&format!("DROP TABLE {table}"))
            .expect("drop table");
    }
    drop(connection);

    let mut reopened = SqlitePersistence::open(paths).expect("reopen");
    let mut loaded = World::new();
    let checked = reopened
        .load_m2(&mut loaded, &mut StableIdRegistry::new())
        .expect("load");
    assert_eq!(checked.checksum, receipt.checksum);
    assert!(loaded.get_resource::<GasClouds>().is_none());
}
