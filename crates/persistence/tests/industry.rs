#[allow(dead_code)]
mod common;

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

const TABLES: [&str; 4] = [
    "industry_clock",
    "industry_lines",
    "miner_delivery",
    "inactive_miner_delivery",
];

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.industry",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

/// A refinery and a chemical plant the player has docks to, the asteroid and a
/// miner for the refinery.
fn economy_world() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    for (kind, at) in [
        (DockKind::Refinery, Vec3::new(811.0, 0.0, -1_262.0)),
        (DockKind::Chemistry, Vec3::new(2_500.0, 0.0, 0.0)),
    ] {
        spawn_dock(&mut world, player, kind, at);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    spawn_asteroid(
        &mut world,
        0,
        HOME_ASTEROID_POSITION,
        DEFAULT_ASTEROID_RADIUS,
        DEFAULT_ASTEROID_ORE,
    );
    let miner = spawn_delivery_miner(&mut world, HOME_MINER_POSITION, 0, DockKind::Refinery);
    world.resource_mut::<TestSector>().npcs.push(miner);
    world.insert_resource(Industry::default());
    world
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
    }
}

fn delivering_miners(world: &mut World) -> Vec<NpcMiner> {
    let mut found = world
        .query::<&NpcMiner>()
        .iter(world)
        .filter(|miner| miner.deliver.is_some())
        .copied()
        .collect::<Vec<_>>();
    if let Some(store) = world.get_resource::<SectorStore>() {
        for sector in store.sectors.values() {
            found.extend(
                sector
                    .npcs
                    .iter()
                    .filter_map(|npc| npc.miner)
                    .filter(|miner| miner.deliver.is_some()),
            );
        }
    }
    found
}

fn state(world: &mut World) -> (Industry, TerminalStocks, Vec<NpcMiner>) {
    (
        world.resource::<Industry>().clone(),
        world.resource::<TerminalStocks>().clone(),
        delivering_miners(world),
    )
}

#[test]
fn production_and_delivering_miners_survive_saving_in_the_middle_of_a_run() {
    for away in [false, true] {
        let temporary = tempfile::tempdir().expect("temporary directory");
        let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
        let metadata = metadata(&store);
        let mut world = economy_world();
        run(&mut world, 75);
        if away {
            load_sector(&mut world, BLUE_SECTOR);
        }
        assert!(!world.resource::<Industry>().jobs.is_empty());
        assert_eq!(delivering_miners(&mut world).len(), 1, "away {away}");

        let ids = registered_world(&mut world);
        let receipt = store.save_m2(&world, &ids, &metadata).expect("save");
        let mut loaded = World::new();
        let checked = store
            .load_m2(&mut loaded, &mut StableIdRegistry::new())
            .expect("load");
        assert_eq!(checked.checksum, receipt.checksum);
        assert_eq!(state(&mut loaded), state(&mut world), "away {away}");

        for _ in 0..90 {
            advance_industry_second(&mut world);
            advance_industry_second(&mut loaded);
        }
        assert_eq!(state(&mut loaded), state(&mut world), "away {away}");
    }
}

#[test]
fn a_save_from_before_the_economy_loads_without_it() {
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
    assert!(loaded.get_resource::<Industry>().is_none());
    assert!(delivering_miners(&mut loaded).is_empty());
}
