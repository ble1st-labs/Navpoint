//! Befehle für NPC- und geparkte Schiffe: Warteschlange, Leitstelle, Tore.

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn sector() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    world
}

fn npc(world: &mut World, at: Vec3) -> Entity {
    spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, at)
}

fn order(world: &mut World, ship: Entity, order: FleetOrder<TargetRequest>) {
    issue_order(world, ship, order, OrderMode::Replace).expect("order");
}

fn fly_to(sector: u32, point: Vec3) -> FleetOrder<TargetRequest> {
    FleetOrder::FlyTo { sector, point }
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
    }
}

fn at(world: &World, ship: Entity) -> Vec3 {
    world.get::<Position>(ship).unwrap().0
}

fn orders(world: &World, ship: Entity) -> ShipOrders {
    world.get::<ShipOrders>(ship).unwrap().clone()
}

fn stage(world: &World, ship: Entity) -> Option<DockStage> {
    orders(world, ship).dock.map(|dock| dock.stage)
}

#[test]
fn a_ship_flies_to_the_point_holds_and_returns_to_its_job() {
    let mut world = sector();
    let start = Vec3::new(300.0, 100.0, -300.0);
    let ship = npc(&mut world, start);
    // Near the player, so that it is active again once released.
    let target = Vec3::new(-100.0, 60.0, 0.0);
    order(&mut world, ship, fly_to(HOME_SECTOR, target));
    run(&mut world, 30.0);
    assert!(
        at(&world, ship).distance(target) < 8.0,
        "{}",
        at(&world, ship)
    );
    assert!(orders(&world, ship).tasks.is_empty() && orders(&world, ship).holds);
    let held = at(&world, ship);
    run(&mut world, 5.0);
    assert!(at(&world, ship).distance(held) < 0.5);

    release_ship(&mut world, ship).unwrap();
    run(&mut world, 10.0);
    assert!(
        at(&world, ship).distance(held) > 20.0,
        "back on its waypoints"
    );
}

#[test]
fn the_command_queue_carries_orders_and_refuses_the_flown_ship() {
    let mut world = sector();
    let player = world.resource::<TestSector>().player;
    let ship = npc(&mut world, Vec3::new(300.0, 100.0, -300.0));
    let action = FleetAction::Order {
        order: FleetOrder::Wait,
        mode: OrderMode::Replace,
    };
    for ship in [ship, player] {
        world
            .resource_mut::<CommandQueue>()
            .push(SimulationCommand::Fleet { ship, action });
    }
    step(&mut world);
    let results = world
        .resource::<CommandResults>()
        .items
        .iter()
        .map(|item| item.result)
        .collect::<Vec<_>>();
    assert_eq!(
        results,
        [
            Ok(CommandSuccess::FleetOrdered),
            Err(CommandError::Fleet(FleetError::NotCommandable)),
        ]
    );
    assert_eq!(orders(&world, ship).tasks[0].order, FleetOrder::Wait);
}

#[test]
fn an_interrupt_runs_first_and_the_queue_goes_on() {
    let mut world = sector();
    let ship = npc(&mut world, Vec3::new(300.0, 100.0, -300.0));
    let first = Vec3::new(-300.0, 100.0, -300.0);
    let between = Vec3::new(300.0, 100.0, -450.0);
    let last = Vec3::new(-300.0, 100.0, -450.0);
    order(&mut world, ship, fly_to(HOME_SECTOR, first));
    issue_order(
        &mut world,
        ship,
        fly_to(HOME_SECTOR, last),
        OrderMode::Append,
    )
    .unwrap();
    run(&mut world, 2.0);
    issue_order(
        &mut world,
        ship,
        fly_to(HOME_SECTOR, between),
        OrderMode::Interrupt,
    )
    .unwrap();
    assert_eq!(orders(&world, ship).tasks.len(), 3);
    for (point, left) in [(between, 2), (first, 1), (last, 0)] {
        let reached = (0..60 * 60).any(|_| {
            run(&mut world, 1.0 / 60.0);
            orders(&world, ship).tasks.len() == left
        });
        assert!(reached && at(&world, ship).distance(point) < 8.0, "{point}");
    }
}

#[test]
fn a_ship_crosses_the_gates_and_comes_back() {
    let mut world = sector();
    let ship = npc(&mut world, Vec3::new(300.0, 0.0, 300.0));
    let there = Vec3::new(100.0, 50.0, -100.0);
    order(&mut world, ship, fly_to(BLUE_SECTOR, there));
    let id = orders(&world, ship).id;
    run(&mut world, 60.0);
    assert!(world.get_entity(ship).is_err(), "it left the sector");
    let stored = stored_orders(&world);
    assert_eq!(stored.len(), 1);
    let (sector, place, fleet) = stored[0];
    assert_eq!((sector, fleet.id), (BLUE_SECTOR, id));
    assert!(fleet.tasks.is_empty());
    let position = world.resource::<SectorStore>().sectors[&sector].npcs[place].position;
    assert!(position.distance(there) < 8.0, "{position}");

    // The player follows and sends it home again.
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    let back = world
        .query::<(Entity, &ShipOrders)>()
        .iter(&world)
        .find(|(_, orders)| orders.id == id)
        .map(|(entity, _)| entity)
        .unwrap();
    order(&mut world, back, fly_to(HOME_SECTOR, there));
    run(&mut world, 60.0);
    let stored = stored_orders(&world);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].0, HOME_SECTOR);
    assert!(stored[0].2.tasks.is_empty());
}

#[test]
fn an_own_moored_ship_flies_through_the_gate() {
    let mut world = sector();
    let ship = spawn_ship_with_class(&mut world, &HAULER_SHIP_CLASS, Vec3::new(300.0, 0.0, 300.0));
    register_ship_entity(&mut world, ship);
    world.entity_mut(ship).insert(Moored {
        sector: HOME_SECTOR,
    });
    let there = Vec3::new(100.0, 50.0, -100.0);
    order(&mut world, ship, fly_to(BLUE_SECTOR, there));
    run(&mut world, 60.0);
    assert_eq!(world.get::<Moored>(ship).unwrap().sector, BLUE_SECTOR);
    assert!(world.get::<Disabled>(ship).is_some(), "out of the world");
    assert!(
        at(&world, ship).distance(there) < 8.0,
        "{}",
        at(&world, ship)
    );
}

fn docked(world: &World, ships: &[Entity]) -> usize {
    ships
        .iter()
        .filter(|&&ship| matches!(stage(world, ship), Some(DockStage::Docked { .. })))
        .count()
}

#[test]
fn a_full_station_lets_ships_wait_and_takes_them_in_turn() {
    let mut world = sector();
    let station = world.resource::<TestSector>().stations[0];
    let station = station_ref(&world, station).unwrap();
    let control = control_point(&mut world, station).unwrap();
    let ships = (0..5)
        .map(|index| {
            let at = control + Vec3::new(40.0 * index as f32 - 80.0, 60.0, 80.0);
            let ship = npc(&mut world, at);
            order(&mut world, ship, FleetOrder::Dock { station });
            ship
        })
        .collect::<Vec<_>>();
    run(&mut world, 90.0);
    assert_eq!(docked(&world, &ships), 4);
    let waiting = *ships
        .iter()
        .find(|&&ship| matches!(stage(&world, ship), Some(DockStage::Waiting { .. })))
        .expect("one waits");
    let mut berths = ships
        .iter()
        .filter_map(|&ship| stage(&world, ship)?.berth())
        .collect::<Vec<_>>();
    berths.sort_unstable();
    assert_eq!(berths, [0, 1, 2, 3]);
    for &ship in &ships {
        let distance = at(&world, ship).distance(station.position);
        assert!(distance > 30.0, "nobody flies to the centre: {distance}");
    }

    let leaving = *ships.iter().find(|&&ship| ship != waiting).unwrap();
    order(
        &mut world,
        leaving,
        fly_to(HOME_SECTOR, control + Vec3::Y * 150.0),
    );
    run(&mut world, 60.0);
    assert_eq!(stage(&world, leaving), None);
    assert!(matches!(
        stage(&world, waiting),
        Some(DockStage::Docked { .. })
    ));
}

#[test]
fn a_modelled_station_guides_a_ship_in_and_keeps_its_berth_from_the_pilot() {
    let mut world = sector();
    let player = world.resource::<TestSector>().player;
    let centre = Vec3::new(0.0, 900.0, 0.0);
    spawn_dock(&mut world, player, DockKind::Chemistry, centre);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    let station = StationRef {
        sector: HOME_SECTOR,
        position: centre,
    };
    let control = control_point(&mut world, station).unwrap();
    let ship = npc(&mut world, control + Vec3::new(0.0, 100.0, -100.0));
    order(&mut world, ship, FleetOrder::Dock { station });
    let inside = (0..180 * 60).any(|_| {
        run(&mut world, 1.0 / 60.0);
        matches!(stage(&world, ship), Some(DockStage::Docked { .. }))
    });
    assert!(inside, "{:?} at {}", stage(&world, ship), at(&world, ship));
    let dock = world.get::<Docks>(ship).unwrap().sites[0].clone();
    assert_eq!(dock.phase, DockPhase::Docked);
    run(&mut world, 0.5);
    assert!(orders(&world, ship).tasks.is_empty());
    let resting = at(&world, ship);
    run(&mut world, 5.0);
    assert_eq!(at(&world, ship), resting);

    // Releasing it lets it leave the berth and go back to work.
    release_ship(&mut world, ship).unwrap();
    let out = (0..180 * 60).any(|_| {
        run(&mut world, 1.0 / 60.0);
        orders(&world, ship).dock.is_none()
    });
    assert!(out && world.get::<Docks>(ship).is_none());
}

#[test]
fn freighters_take_no_orders_but_can_be_guarded_from_afar() {
    let mut world = sector();
    let number = add_freighter(&mut world, HOME_SECTOR, ShipClassId::Kogge);
    let freighter = world
        .resource::<Haulers>()
        .list
        .iter()
        .find(|hauler| hauler.id == number)
        .and_then(|hauler| hauler.ship)
        .unwrap();
    let refused = Err(FleetError::NotCommandable);
    assert_eq!(
        issue_order(&mut world, freighter, FleetOrder::Wait, OrderMode::Replace),
        refused
    );
    assert_eq!(
        set_stance(&mut world, freighter, Some(Stance::Peaceful)),
        refused
    );
    assert_eq!(release_ship(&mut world, freighter), refused);
    assert!(world.get::<ShipOrders>(freighter).is_none());

    // It may be the charge of another ship, also while it is out of the world.
    let above = at(&world, freighter) + Vec3::Y * 80.0;
    let guard = npc(&mut world, above);
    order(
        &mut world,
        guard,
        FleetOrder::Guard {
            target: TargetRequest::Ship(freighter),
        },
    );
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    run(&mut world, 2.0);
    assert!(world.get::<Disabled>(freighter).is_some());
    let stored = stored_orders(&world);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].2.tasks.len(), 1, "{:?}", stored[0].2);
}

#[test]
fn a_gas_collector_follows_orders_and_returns_to_its_cloud() {
    let mut world = sector();
    world.insert_resource(GasClouds::game());
    let [collector, _] = spawn_gas_collectors(&mut world);
    let away = at(&world, collector) + Vec3::new(0.0, 80.0, 250.0);
    order(&mut world, collector, fly_to(HOME_SECTOR, away));
    run(&mut world, 30.0);
    assert!(
        at(&world, collector).distance(away) < 8.0,
        "{}",
        at(&world, collector)
    );
    release_ship(&mut world, collector).unwrap();
    let back = (0..60 * 60).any(|_| {
        run(&mut world, 1.0 / 60.0);
        world.get::<NpcMiner>(collector).unwrap().phase == MiningPhase::Mining
    });
    assert!(back, "{}", at(&world, collector));
}
