//! Orders, berths, reactions and flights under way are saved and go on after
//! loading exactly as without the save, in the loaded and in other sectors.

mod common;

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::{Entity, World};
use bevy_ecs::query::With;
use bevy_math::Vec3;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    BLUE_SECTOR, CombatEvents, CommandQueue, CommandResults, DockKind, DockStage, FleetAction,
    FleetCounter, FleetOrder, HAULER_SHIP_CLASS, HOME_SECTOR, Moored, OrderMode, PatrolRoute,
    Position, STANDARD_SHIP_CLASS, SectorStore, ShieldState, ShipOrders, ShipState,
    SimulationCommand, SimulationEvents, Stance, StationRef, TargetRequest, TestSector, Velocity,
    control_point, fit_sector_bounds, issue_order, record_attack, register_ship_entity, set_stance,
    spawn_dock, spawn_ship_with_class, spawn_stationary_target_npc, spawn_test_sector, station_ref,
    step, stored_orders,
};

use common::{paths, registered_world};

fn npc(world: &mut World, at: Vec3) -> Entity {
    spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, at)
}

fn order(world: &mut World, ship: Entity, order: FleetOrder<TargetRequest>, mode: OrderMode) {
    issue_order(world, ship, order, mode).expect("order");
}

fn drain(world: &mut World) {
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().items.clear();
}

fn run(world: &mut World, ticks: usize) {
    for _ in 0..ticks {
        step(world);
        drain(world);
    }
}

fn bits(vector: Vec3) -> [u32; 3] {
    vector.to_array().map(f32::to_bits)
}

/// Everything about the ships with orders, by their fleet numbers.
fn picture(world: &mut World) -> Vec<(u32, String)> {
    let mut ships = world
        .query::<(Entity, &ShipOrders)>()
        .iter(world)
        .map(|(entity, orders)| (entity, orders.clone()))
        .collect::<Vec<_>>();
    // Moored ships of other sectors are disabled and need naming.
    let hidden = world
        .query_filtered::<(Entity, &ShipOrders), With<Disabled>>()
        .iter(world)
        .map(|(entity, orders)| (entity, orders.clone()))
        .collect::<Vec<_>>();
    ships.extend(hidden);
    let mut picture = ships
        .into_iter()
        .map(|(entity, orders)| {
            let state = world.get::<ShipState>(entity).unwrap();
            let line = format!(
                "live {orders:?} at {:?} {:?} hull {} shield {:?} moored {:?} docks {:?}",
                world.get::<Position>(entity).map(|p| bits(p.0)),
                world.get::<Velocity>(entity).map(|v| bits(v.0)),
                state.hull,
                world.get::<ShieldState>(entity),
                world.get::<Moored>(entity),
                world.get::<navpoint_simulation::Docks>(entity),
            );
            (orders.id, line)
        })
        .collect::<Vec<_>>();
    for (sector, place, orders) in stored_orders(world) {
        let ship = &world.resource::<SectorStore>().sectors[&sector].npcs[place];
        picture.push((
            orders.id,
            format!(
                "sector {sector} {orders:?} at {:?} {:?} {:?} hull {} shield {:?}",
                bits(ship.position),
                bits(ship.velocity),
                ship.heading,
                ship.state.hull,
                ship.shield,
            ),
        ));
    }
    picture.sort();
    picture
}

struct Scene {
    world: World,
    docker: Entity,
    idle: Entity,
}

fn scene() -> Scene {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let centre = Vec3::new(0.0, 900.0, 0.0);
    spawn_dock(&mut world, player, DockKind::Chemistry, centre);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    let works = StationRef {
        sector: HOME_SECTOR,
        position: centre,
    };

    // Into the quay of a modelled station.
    let control = control_point(&mut world, works).unwrap();
    let docker = npc(&mut world, control + Vec3::new(0.0, 60.0, -60.0));
    order(
        &mut world,
        docker,
        FleetOrder::Dock { station: works },
        OrderMode::Replace,
    );

    // Five for the four berths of a station: one waits.
    let station = world.resource::<TestSector>().stations[1];
    let station = station_ref(&world, station).unwrap();
    let above = control_point(&mut world, station).unwrap();
    for index in 0..5 {
        let at = above + Vec3::new(30.0 * index as f32 - 60.0, 50.0, 60.0);
        let ship = npc(&mut world, at);
        order(
            &mut world,
            ship,
            FleetOrder::Dock { station },
            OrderMode::Replace,
        );
    }

    // Through the gate with an escort, and on there.
    let leader = npc(&mut world, Vec3::new(330.0, 20.0, 330.0));
    for (point, mode) in [
        (Vec3::new(100.0, 50.0, -100.0), OrderMode::Replace),
        (Vec3::new(-500.0, 50.0, -100.0), OrderMode::Append),
    ] {
        order(
            &mut world,
            leader,
            FleetOrder::FlyTo {
                sector: BLUE_SECTOR,
                point,
            },
            mode,
        );
    }
    let escort = npc(&mut world, Vec3::new(260.0, 0.0, 300.0));
    order(
        &mut world,
        escort,
        FleetOrder::Escort {
            target: TargetRequest::Ship(leader),
        },
        OrderMode::Replace,
    );

    // A patrol, and a fight next to its route.
    let patrol = npc(&mut world, Vec3::new(-300.0, 150.0, -350.0));
    let route = PatrolRoute::new(&[
        Vec3::new(-300.0, 150.0, -350.0),
        Vec3::new(200.0, 150.0, -350.0),
    ])
    .unwrap();
    order(
        &mut world,
        patrol,
        FleetOrder::Patrol {
            sector: HOME_SECTOR,
            route,
        },
        OrderMode::Replace,
    );
    let victim = npc(&mut world, Vec3::new(0.0, 150.0, -420.0));
    set_stance(&mut world, victim, Some(Stance::Peaceful)).unwrap();
    let raider = npc(&mut world, Vec3::new(120.0, 150.0, -500.0));
    order(
        &mut world,
        raider,
        FleetOrder::Attack {
            target: TargetRequest::Ship(victim),
        },
        OrderMode::Replace,
    );
    record_attack(&mut world, patrol, raider);

    // An own ship without a pilot.
    let moored = spawn_ship_with_class(
        &mut world,
        &HAULER_SHIP_CLASS,
        Vec3::new(-300.0, 0.0, 300.0),
    );
    register_ship_entity(&mut world, moored);
    world.entity_mut(moored).insert(Moored {
        sector: HOME_SECTOR,
    });
    order(
        &mut world,
        moored,
        FleetOrder::FlyTo {
            sector: BLUE_SECTOR,
            point: Vec3::new(200.0, -40.0, 200.0),
        },
        OrderMode::Replace,
    );

    let idle = npc(&mut world, Vec3::new(400.0, -100.0, -100.0));
    Scene {
        world,
        docker,
        idle,
    }
}

/// Save `world` with `queued` commands and load it into a new world.
fn reload(world: &mut World, queued: usize) -> World {
    let ids = registered_world(world);
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut metadata = SaveMetadata::new(
        "save.slot.fleet",
        "world.local",
        "sector.main",
        1,
        "0.1.0",
        store.content_manifest(),
    );
    for index in 0..queued {
        metadata
            .command_metadata
            .push(CommandMetadata::new(format!("command.{index}"), 1));
    }
    store.save_m2(world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    SqlitePersistence::open(paths)
        .expect("reopen")
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load");
    loaded
}

#[test]
fn orders_under_way_go_on_the_same_after_loading() {
    let Scene {
        mut world,
        docker,
        idle,
    } = scene();
    // Saved in several places along the way: flying, waiting, being guided in,
    // fighting and in the other sector.
    let mut stages = Vec::new();
    for (round, ticks) in [90, 60, 600, 900, 1500].into_iter().enumerate() {
        run(&mut world, ticks);
        stages.push(
            world
                .get::<ShipOrders>(docker)
                .and_then(|orders| orders.dock)
                .map(|dock| dock.stage),
        );
        // A command still in the queue.
        let action = FleetAction::Order {
            order: FleetOrder::Attack {
                target: TargetRequest::Ship(docker),
            },
            mode: OrderMode::Append,
        };
        let queued = usize::from(round == 4);
        if queued == 1 {
            world
                .resource_mut::<CommandQueue>()
                .push(SimulationCommand::Fleet { ship: idle, action });
        }
        let mut loaded = reload(&mut world, queued);
        assert_eq!(
            world.get_resource::<FleetCounter>(),
            loaded.get_resource::<FleetCounter>()
        );
        assert_eq!(
            picture(&mut world),
            picture(&mut loaded),
            "at once, {round}"
        );
        // Both go on; the loaded one is compared and dropped.
        for stretch in [1, 60, 600] {
            run(&mut world, stretch);
            run(&mut loaded, stretch);
            assert_eq!(
                picture(&mut world),
                picture(&mut loaded),
                "{stretch} ticks further after save {round}"
            );
        }
    }
    assert!(
        stages
            .iter()
            .any(|stage| matches!(stage, Some(DockStage::Entering { .. }))),
        "no save while being guided in: {stages:?}"
    );
}

#[test]
fn worn_shields_are_saved_in_every_sector() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let near = npc(&mut world, Vec3::new(300.0, 100.0, -300.0));
    let far = npc(&mut world, Vec3::new(300.0, 0.0, 300.0));
    order(
        &mut world,
        far,
        FleetOrder::FlyTo {
            sector: BLUE_SECTOR,
            point: Vec3::ZERO,
        },
        OrderMode::Replace,
    );
    run(&mut world, 60 * 60);
    assert!(world.get_entity(far).is_err(), "it left the sector");

    let mut shield = world.get_mut::<ShieldState>(near).unwrap();
    (shield.current, shield.delay_remaining) = (shield.max * 0.25, 1.5);
    let worn = *shield;
    let (sector, place, _) = stored_orders(&world)[0];
    let mut store = world.resource_mut::<SectorStore>();
    let stored = &mut store.sectors.get_mut(&sector).unwrap().npcs[place].shield;
    (stored.current, stored.delay_remaining) = (stored.max * 0.5, 0.0);
    let stored = *stored;

    let mut loaded = reload(&mut world, 0);
    let shields = loaded
        .query::<&ShieldState>()
        .iter(&loaded)
        .filter(|shield| **shield == worn)
        .count();
    assert_eq!(shields, 1);
    let ship = &loaded.resource::<SectorStore>().sectors[&sector].npcs[place];
    assert_eq!(ship.shield, stored);
}
