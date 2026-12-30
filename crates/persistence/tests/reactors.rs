//! Reactors in the content database and in saves, and saves from before them.

mod common;

use bevy_ecs::prelude::*;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

#[test]
fn content_database_holds_the_curve_and_every_reactor() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    drop(SqlitePersistence::open(paths.clone()).expect("open store"));
    // A second open rewrites the tables.
    drop(SqlitePersistence::open(paths.clone()).expect("open again"));
    let content = Connection::open(&paths.content).expect("content connection");
    let count = |table: &str| -> i64 {
        content
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count")
    };
    assert_eq!(count("reactor_modules"), 30);
    assert_eq!(count("ship_reactors"), SHIP_STATS.len() as i64);
    // Every kind but the two ships.
    assert_eq!(count("station_reactors"), DockKind::ALL.len() as i64 - 2);

    let (mass, energy): (f32, f32) = content
        .query_row(
            "SELECT mass, energy_per_second FROM reactor_modules WHERE module_id = 'module.reactor.high_output.10'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("row");
    assert_eq!((mass, energy), (300.0, 224.0));
    let (count, level, cap): (u32, u32, u32) = content
        .query_row(
            "SELECT reactor_count, level, max_level FROM ship_reactors WHERE asset_id = 'ship.concept.25.kronentraeger'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("row");
    assert_eq!((count, level, cap), (4, 7, 10));
    let hull: f32 = content
        .query_row(
            "SELECT hull_max FROM ship_stats WHERE asset_id = 'ship.concept.25.kronentraeger'",
            [],
            |row| row.get(0),
        )
        .expect("row");
    assert_eq!(hull, 4_500.0);
}

#[test]
fn an_exchanged_reactor_and_a_waiting_exchange_are_saved() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    world.entity_mut(player).insert(DockedTo {
        station: sector.stations[0],
    });
    let class = world.get::<ShipState>(player).unwrap().class;
    let slot = class
        .internal_slots
        .iter()
        .position(|slot| slot.accepted_module_types.contains(&ModuleType::Generator))
        .expect("a generator slot");
    let strong = reactor_module(ReactorVariant::HighOutput, 3).unwrap();
    let mut ids = registered_world(&mut world);
    let instance = swap_reactor(&mut world, player, slot, strong).expect("swap");
    ids.register_ship_module(player, instance, "ship.player.module.reactor")
        .expect("name the reactor");
    let waiting = SimulationCommand::SwapReactor {
        ship: player,
        internal_index: slot,
        definition: reactor_module(ReactorVariant::Light, 2).unwrap(),
    };
    queue_command(&mut world, waiting);
    world.resource_mut::<SimulationEvents>().items.clear();
    let production = world.get::<EnergyState>(player).unwrap().generation_rate;
    let mass = world.get::<ShipState>(player).unwrap().total_mass;
    let mut metadata = SaveMetadata::new(
        "save.reactors",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    );
    metadata.command_metadata = vec![CommandMetadata::new("command.reactor".to_string(), 0)];
    store.save_m2(&world, &ids, &metadata).expect("save");

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    store.load_m2(&mut loaded, &mut loaded_ids).expect("load");
    let player = loaded.resource::<TestSector>().player;
    assert_eq!(
        loaded.get::<EnergyState>(player).unwrap().generation_rate,
        production
    );
    assert_eq!(loaded.get::<ShipState>(player).unwrap().total_mass, mass);
    let fitted = |world: &World| {
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        let id = inventory.internal_occupancy[slot].unwrap();
        reactor_of(inventory.module(id).unwrap().definition).unwrap()
    };
    assert_eq!(fitted(&loaded).variant, ReactorVariant::HighOutput);
    execute_queued(&mut loaded);
    let results = &loaded.resource::<CommandResults>().items;
    assert!(
        matches!(results[..], [ref one] if one.result.is_ok()),
        "{results:?}"
    );
    assert_eq!(
        fitted(&loaded),
        Reactor {
            variant: ReactorVariant::Light,
            level: 2
        }
    );
}
