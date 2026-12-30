#[allow(dead_code)]
mod common;

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

fn builder(world: &mut World, kind: DockKind, at: Vec3) {
    let here = world.resource::<TestSector>().id;
    spawn_installation(world, kind, here, at, 0.0);
    fit_sector_bounds(world, here);
}

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.construction",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

#[test]
fn building_sites_and_their_commands_survive_saving_and_loading() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut metadata = metadata(&store);
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    // The player needs a dock to the builder, or it is not there after loading.
    let at = Vec3::new(0.0, 900.0, 0.0);
    spawn_dock(&mut world, player, DockKind::Shipyard, at);
    builder(&mut world, DockKind::Shipyard, at);
    set_motion(&mut world, player, at + Vec3::Y * 150.0, Vec3::ZERO);

    for product in [ShipClassId::Scout, ShipClassId::Horst] {
        order_build(
            &mut world,
            player,
            DockKind::Shipyard,
            BuildProduct::Ship(product),
        )
        .expect("order");
    }
    {
        let sites = &mut world.resource_mut::<Construction>().sites;
        sites[0].delivered = [1, 0, 2, 0];
        sites[1].delivered = sites[1].required();
        sites[1].phase = BuildPhase::Building { ticks: 77 };
    }
    let saved = world.resource::<Construction>().clone();
    let slot = saved.sites[0].slot;
    for command in [
        SimulationCommand::OrderBuild {
            ship: player,
            builder: DockKind::Shipyard,
            product: BuildProduct::Ship(ShipClassId::Scout),
        },
        SimulationCommand::DeliverBuildMaterial {
            ship: player,
            builder: DockKind::Shipyard,
            slot,
            source: MaterialSource::Stock,
        },
        SimulationCommand::CancelBuild {
            ship: player,
            builder: DockKind::Shipyard,
            slot,
        },
    ] {
        world.resource_mut::<CommandQueue>().push(command);
    }
    metadata.command_metadata = (0..3)
        .map(|index| CommandMetadata::new(format!("command.{index}"), 0))
        .collect();

    let ids = registered_world(&mut world);
    store.save_m2(&world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    store.load_m2(&mut loaded, &mut loaded_ids).expect("load");
    assert_eq!(*loaded.resource::<Construction>(), saved);
    let ship = loaded.resource::<TestSector>().player;
    let commands: Vec<_> = loaded
        .resource::<CommandQueue>()
        .commands
        .iter()
        .copied()
        .collect();
    assert_eq!(
        commands,
        [
            SimulationCommand::OrderBuild {
                ship,
                builder: DockKind::Shipyard,
                product: BuildProduct::Ship(ShipClassId::Scout),
            },
            SimulationCommand::DeliverBuildMaterial {
                ship,
                builder: DockKind::Shipyard,
                slot,
                source: MaterialSource::Stock,
            },
            SimulationCommand::CancelBuild {
                ship,
                builder: DockKind::Shipyard,
                slot,
            },
        ]
    );

    // Both worlds go on alike: the order is refused, the rest is taken.
    step(&mut world);
    step(&mut loaded);
    assert_eq!(
        loaded.resource::<Construction>(),
        world.resource::<Construction>()
    );
    assert_eq!(
        loaded.resource::<CommandResults>().items.len(),
        world.resource::<CommandResults>().items.len()
    );
}

#[test]
fn a_station_built_in_the_game_is_there_after_loading() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let metadata = metadata(&store);
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let here = world.resource::<TestSector>().id;
    let at = Vec3::new(0.0, 900.0, 0.0);
    builder(&mut world, DockKind::Polier, at);
    set_motion(&mut world, player, at + Vec3::Y * 150.0, Vec3::ZERO);
    let kind = DockKind::PlatformLight;
    order_build(
        &mut world,
        player,
        DockKind::Polier,
        BuildProduct::Station(kind),
    )
    .expect("order");
    {
        let site = &mut world.resource_mut::<Construction>().sites[0];
        site.delivered = site.required();
        site.phase = BuildPhase::Building {
            ticks: site.total_ticks() - 1,
        };
    }
    step(&mut world);
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    let place = stations_in(&mut world, here)
        .into_iter()
        .find(|station| station.kind == kind)
        .expect("built")
        .position;

    let ids = registered_world(&mut world);
    store.save_m2(&world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    store
        .load_m2(&mut loaded, &mut StableIdRegistry::new())
        .expect("load");
    assert!(loaded.resource::<Construction>().sites.is_empty());
    assert!(
        stations_in(&mut loaded, here)
            .into_iter()
            .any(|station| station.kind == kind && station.position == place)
    );
}

#[test]
fn a_save_from_before_building_loads_without_sites() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = metadata(&store);
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ids = registered_world(&mut world);
    let receipt = store.save_m2(&world, &ids, &metadata).expect("save");
    drop(store);
    Connection::open(&paths.save)
        .expect("save connection")
        .execute_batch("DROP TABLE build_sites")
        .expect("drop table");

    let mut reopened = SqlitePersistence::open(paths).expect("reopen");
    let mut loaded = World::new();
    let checked = reopened
        .load_m2(&mut loaded, &mut StableIdRegistry::new())
        .expect("load");
    assert_eq!(checked.checksum, receipt.checksum);
    assert!(loaded.resource::<Construction>().sites.is_empty());
}
