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
fn a_ship_saved_on_its_way_into_a_berth_goes_on_alike() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let metadata = metadata(&store);
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let here = world.resource::<TestSector>().id;
    let at = Vec3::new(0.0, 900.0, 0.0);
    spawn_dock(&mut world, player, DockKind::Shipyard, at);
    fit_sector_bounds(&mut world, here);
    set_motion(&mut world, player, at + Vec3::Y * 160.0, Vec3::ZERO);
    order_build(
        &mut world,
        player,
        DockKind::Shipyard,
        BuildProduct::Ship(ShipClassId::Scout),
    )
    .expect("order");
    {
        let site = &mut world.resource_mut::<Construction>().sites[0];
        site.delivered = site.required();
        site.phase = BuildPhase::Holding;
    }

    // In the dock, on every leg of the way and parked.
    let mut seen = Vec::new();
    for _ in 0..60 * 90 {
        step(&mut world);
        let phase = world.resource::<Construction>().sites[0].phase;
        let leg = match phase {
            BuildPhase::Towing { leg, .. } => leg,
            BuildPhase::Parked { .. } => TOW_LEGS,
            other => panic!("{other:?}"),
        };
        if seen.contains(&leg) {
            continue;
        }
        seen.push(leg);
        // A few steps into the leg.
        for _ in 0..30 {
            step(&mut world);
        }
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
        let ids = registered_world(&mut world);
        store.save_m2(&world, &ids, &metadata).expect("save");
        let mut loaded = World::new();
        store
            .load_m2(&mut loaded, &mut StableIdRegistry::new())
            .expect("load");
        assert_eq!(
            loaded.resource::<Construction>(),
            world.resource::<Construction>(),
            "leg {leg}"
        );
        for _ in 0..30 {
            step(&mut world);
            step(&mut loaded);
        }
        assert_eq!(
            loaded.resource::<Construction>(),
            world.resource::<Construction>(),
            "after loading on leg {leg}"
        );
        if leg == TOW_LEGS {
            break;
        }
    }
    // The crossing of a small berth lies at the end of the dock: no leg there.
    assert!(seen.contains(&0) && seen.contains(&2) && seen.contains(&3));
    assert!(seen.contains(&TOW_LEGS), "{seen:?}");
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

/// The ship left behind at a take-over, saved beside the new one and again
/// while the player is in another sector.
#[test]
fn moored_ships_and_ship_changes_survive_saving_and_loading() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut metadata = metadata(&store);
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let old = world.resource::<TestSector>().player;
    let here = world.resource::<TestSector>().id;
    let at = Vec3::new(0.0, 900.0, 0.0);
    spawn_dock(&mut world, old, DockKind::Shipyard, at);
    fit_sector_bounds(&mut world, here);
    set_motion(&mut world, old, at + Vec3::Y * 160.0, Vec3::ZERO);
    let product = BuildProduct::Ship(ShipClassId::Sperber);
    order_build(&mut world, old, DockKind::Shipyard, product).expect("order");
    let site = &mut world.resource_mut::<Construction>().sites[0];
    site.delivered = site.required();
    site.phase = BuildPhase::Holding;
    let slot = site.slot;

    // A pending take-over is saved and carried out after loading.
    metadata.command_metadata = vec![CommandMetadata::new("command.take".to_string(), 0)];
    world
        .resource_mut::<CommandQueue>()
        .push(SimulationCommand::TakeOverShip {
            ship: old,
            builder: DockKind::Shipyard,
            slot,
        });
    let ids = registered_world(&mut world);
    store.save_m2(&world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    store
        .load_m2(&mut loaded, &mut StableIdRegistry::new())
        .expect("load");
    let ship = loaded.resource::<TestSector>().player;
    assert_eq!(
        loaded.resource::<CommandQueue>().commands.front(),
        Some(&SimulationCommand::TakeOverShip {
            ship,
            builder: DockKind::Shipyard,
            slot,
        })
    );

    step(&mut world);
    let new = world.resource::<TestSector>().player;
    assert_ne!(new, old);
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    let left = world.get::<ModuleInventory>(old).expect("modules").clone();
    let place = position(&world, old);
    let containers = containers_of(&mut world, old).len();

    for sector in [here, BLUE_SECTOR] {
        if sector != here {
            load_sector(&mut world, sector);
            world.resource_mut::<SimulationEvents>().items.clear();
        }
        metadata.command_metadata = vec![CommandMetadata::new("command.board".to_string(), 0)];
        world.resource_mut::<CommandQueue>().commands.clear();
        world
            .resource_mut::<CommandQueue>()
            .push(SimulationCommand::BoardShip {
                ship: new,
                partner: old,
            });
        let ids = registered_world(&mut world);
        store.save_m2(&world, &ids, &metadata).expect("save");
        let mut loaded = World::new();
        let mut loaded_ids = StableIdRegistry::new();
        store.load_m2(&mut loaded, &mut loaded_ids).expect("load");

        let player = loaded.resource::<TestSector>().player;
        assert_eq!(
            loaded.get::<ShipState>(player).unwrap().class.id,
            ShipClassId::Sperber
        );
        let moored = loaded_ids
            .entity(ids.entity_id(old).unwrap())
            .expect("the old ship is saved");
        assert_eq!(loaded.get::<Moored>(moored), Some(&Moored { sector: here }));
        assert!(loaded.get::<PlayerShip>(moored).is_none());
        assert_eq!(position(&loaded, moored), place);
        assert_eq!(*loaded.get::<ModuleInventory>(moored).unwrap(), left);
        assert_eq!(containers_of(&mut loaded, moored).len(), containers);
        assert!(loaded.resource::<SectorRegistry>().ships.contains(&moored));
        assert_eq!(
            loaded
                .get::<bevy_ecs::entity_disabling::Disabled>(moored)
                .is_some(),
            sector != here
        );
        assert_eq!(
            loaded.resource::<CommandQueue>().commands.front(),
            Some(&SimulationCommand::BoardShip {
                ship: player,
                partner: moored,
            })
        );
        step(&mut loaded);
        assert_eq!(position(&loaded, moored), place);
    }
}
