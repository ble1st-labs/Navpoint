//! Befehle der Wirtschaft: Frachtfahrt, Handel, Schürfen und Gas sammeln.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const REFINERY: Vec3 = Vec3::new(811.0, 0.0, -1_262.0);
const INDUSTRY: Vec3 = Vec3::new(1_485.0, 0.0, 213.0);
const PARKED: Vec3 = Vec3::new(600.0, 120.0, -600.0);
const GOOD: &str = "alloy";

/// The test sector with refinery and industry works, an order board without
/// production, and spare containers at both.
fn sector() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    for (kind, at) in [
        (DockKind::Refinery, REFINERY),
        (DockKind::Industry, INDUSTRY),
    ] {
        spawn_dock(&mut world, player, kind, at);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.init_resource::<TerminalStocks>();
    world.insert_resource(OrderBook::default());
    seed_spare_containers(&mut world, HOME_SECTOR);
    world
}

fn order_goods(world: &mut World, amount: u32) -> u32 {
    let mut book = world.resource_mut::<OrderBook>();
    book.last_id += 1;
    let id = book.last_id;
    book.orders.push(Order {
        id,
        sector: HOME_SECTOR,
        good: GOOD,
        amount,
        from: DockKind::Refinery,
        to: DockKind::Industry,
        state: OrderState::Ready,
        created: 0,
        container: None,
    });
    id
}

fn parked(world: &mut World, class: &'static ShipClassDefinition, at: Vec3) -> Entity {
    let ship = spawn_ship_with_class(world, class, at);
    register_ship_entity(world, ship);
    world.entity_mut(ship).insert(Moored {
        sector: HOME_SECTOR,
    });
    ship
}

fn npc(world: &mut World, at: Vec3) -> Entity {
    spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, at)
}

fn order(world: &mut World, ship: Entity, order: FleetOrder<TargetRequest>) {
    issue_order(world, ship, order, OrderMode::Replace).expect("order");
}

const HAUL: FleetOrder<TargetRequest> = FleetOrder::Haul {
    sector: HOME_SECTOR,
};
const TRADE: FleetOrder<TargetRequest> = FleetOrder::Trade {
    sector: HOME_SECTOR,
};

fn tick(world: &mut World) {
    step(world);
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().items.clear();
}

/// Run until `done`, at most for `seconds`.
fn until(world: &mut World, seconds: u32, mut done: impl FnMut(&mut World) -> bool) -> bool {
    (0..seconds * 60).any(|_| {
        tick(world);
        done(world)
    })
}

fn orders(world: &World, ship: Entity) -> ShipOrders {
    world.get::<ShipOrders>(ship).unwrap().clone()
}

fn stock(world: &World, kind: DockKind, good: &str) -> u32 {
    world
        .resource::<TerminalStocks>()
        .units(HOME_SECTOR, kind, good_class(good).unwrap())
}

/// The good in stocks, in orders which hold it and in containers.
fn total(world: &mut World) -> u32 {
    let class = good_class(GOOD).unwrap();
    let stocks: u32 = DockKind::ALL
        .into_iter()
        .map(|kind| stock(world, kind, GOOD))
        .sum();
    let held: u32 = world
        .resource::<OrderBook>()
        .orders
        .iter()
        .filter(|order| order.state.holds_goods())
        .map(|order| order.amount)
        .sum();
    let in_containers = |cargo: &[CargoStack]| {
        cargo
            .iter()
            .filter(|stack| stack.class.id == class.id)
            .map(|stack| stack.quantity as u32)
            .sum::<u32>()
    };
    let mut boxed: u32 = world
        .query::<&FreightContainer>()
        .iter(world)
        .map(|container| in_containers(&container.unit.cargo))
        .sum();
    if let Some(store) = world.get_resource::<SectorStore>() {
        boxed += store
            .sectors
            .values()
            .flat_map(|sector| &sector.npcs)
            .flat_map(|npc| &npc.containers)
            .map(|container| in_containers(&container.unit.cargo))
            .sum::<u32>();
    }
    stocks + held + boxed
}

fn carried(world: &mut World, ship: Entity) -> u32 {
    cargo_aboard(world, ship)
        .unwrap()
        .quantity(good_class(GOOD).unwrap()) as u32
}

#[test]
fn a_parked_ship_flies_one_freight_run_and_keeps_every_unit() {
    let mut world = sector();
    let ship = parked(&mut world, &HAULER_SHIP_CLASS, PARKED);
    order_goods(&mut world, 12);
    order_goods(&mut world, 9);
    order(&mut world, ship, HAUL);
    let done = until(&mut world, 900, |world| {
        assert_eq!(total(world), 21);
        world
            .get::<ShipOrders>(ship)
            .is_some_and(|orders| orders.tasks.is_empty())
    });
    assert!(done, "{:?}", orders(&world, ship));
    assert_eq!(stock(&world, DockKind::Industry, GOOD), 21);
    assert!(world.resource::<OrderBook>().orders.is_empty());
    assert!(orders(&world, ship).haul.is_none() && orders(&world, ship).holds);
    // It took empty containers with it.
    let containers = world
        .query::<&FreightContainer>()
        .iter(&world)
        .filter(|container| container.link == FreightLink::Mounted(ship))
        .count();
    assert!(containers > 0);
}

#[test]
fn trading_repeats_until_recalled() {
    let mut world = sector();
    let ship = npc(&mut world, PARKED);
    let first = order_goods(&mut world, 5);
    order(&mut world, ship, TRADE);
    assert!(until(&mut world, 900, |world| stock(
        world,
        DockKind::Industry,
        GOOD
    ) == 5));
    assert!(world.resource::<OrderBook>().get(first).is_none());
    let second = order_goods(&mut world, 7);
    assert!(until(&mut world, 900, |world| {
        assert_eq!(total(world), 12);
        stock(world, DockKind::Industry, GOOD) == 12
    }));
    assert!(world.resource::<OrderBook>().get(second).is_none());
    assert_eq!(orders(&world, ship).tasks.len(), 1, "trade goes on");
    release_ship(&mut world, ship).unwrap();
    until(&mut world, 120, |_| false);
    assert!(orders(&world, ship).haul.is_none());
}

#[test]
fn the_most_pressing_order_comes_first() {
    let mut world = sector();
    let ship = parked(&mut world, &HAULER_SHIP_CLASS, PARKED);
    world.resource_mut::<TerminalStocks>().put(
        HOME_SECTOR,
        DockKind::Industry,
        good_class(GOOD).unwrap(),
        10_000,
    );
    let relaxed = order_goods(&mut world, 5);
    let pressing = order_goods(&mut world, 5);
    {
        let mut book = world.resource_mut::<OrderBook>();
        let order = book.get_mut(pressing).unwrap();
        order.good = "ore";
        order.from = DockKind::Industry;
        order.to = DockKind::Refinery;
    }
    order(&mut world, ship, HAUL);
    tick(&mut world);
    let book = world.resource::<OrderBook>();
    assert_eq!(book.get(relaxed).unwrap().state, OrderState::Ready);
    assert!(matches!(
        book.get(pressing).unwrap().state,
        OrderState::Assigned(Carrier::Hauler(_))
    ));
}

#[test]
fn recalled_ships_give_back_what_they_did_not_load_and_keep_what_they_did() {
    let mut world = sector();
    let ship = parked(&mut world, &HAULER_SHIP_CLASS, PARKED);
    let id = order_goods(&mut world, 12);
    order(&mut world, ship, HAUL);
    assert!(until(&mut world, 30, |world| matches!(
        world.resource::<OrderBook>().get(id).unwrap().state,
        OrderState::Assigned(Carrier::Hauler(carrier)) if contract_ship(carrier).is_some()
    )));
    release_ship(&mut world, ship).unwrap();
    tick(&mut world);
    assert_eq!(
        world.resource::<OrderBook>().get(id).unwrap().state,
        OrderState::Ready
    );

    order(&mut world, ship, HAUL);
    assert!(until(&mut world, 900, |world| orders(world, ship)
        .haul
        .is_some_and(
            |haul| haul.leg == Leg::Dest && !haul.at_terminal()
        )));
    release_ship(&mut world, ship).unwrap();
    tick(&mut world);
    assert!(world.resource::<OrderBook>().orders.is_empty());
    assert_eq!(carried(&mut world, ship), 12);
    assert_eq!(total(&mut world), 12);
}

#[test]
fn an_interrupt_waits_for_the_terminal_and_the_run_goes_on() {
    let mut world = sector();
    let ship = parked(&mut world, &HAULER_SHIP_CLASS, PARKED);
    order_goods(&mut world, 12);
    order(&mut world, ship, HAUL);
    assert!(until(&mut world, 900, |world| orders(world, ship)
        .haul
        .is_some_and(|haul| haul.phase == HaulerPhase::Swap)));
    let away = FleetOrder::FlyTo {
        sector: HOME_SECTOR,
        point: PARKED,
    };
    issue_order(&mut world, ship, away, OrderMode::Interrupt).unwrap();
    assert!(until(&mut world, 900, |world| {
        assert_eq!(total(world), 12);
        orders(world, ship).tasks.len() == 1
    }));
    assert!(world.get::<Position>(ship).unwrap().0.distance(PARKED) < 10.0);
    assert!(until(&mut world, 900, |world| stock(
        world,
        DockKind::Industry,
        GOOD
    ) == 12));
}

#[test]
fn an_attacked_freight_run_flees_and_is_taken_up_again() {
    let mut world = sector();
    let ship = parked(&mut world, &HAULER_SHIP_CLASS, PARKED);
    set_stance(&mut world, ship, Some(Stance::Peaceful)).unwrap();
    order_goods(&mut world, 12);
    order(&mut world, ship, HAUL);
    until(&mut world, 2, |_| false);
    let near = world.get::<Position>(ship).unwrap().0 + Vec3::Y * 100.0;
    let enemy = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, near);
    world.entity_mut(enemy).insert(Hostile);
    tick(&mut world);
    assert_eq!(
        orders(&world, ship).reaction.map(|r| r.kind),
        Some(ReactionKind::Flee)
    );
    world.entity_mut(enemy).remove::<Hostile>();
    assert!(until(&mut world, 900, |world| stock(
        world,
        DockKind::Industry,
        GOOD
    ) == 12));
}

#[test]
fn freight_runs_go_on_in_a_sector_which_is_not_loaded() {
    for own in [false, true] {
        let mut world = sector();
        let ship = if own {
            parked(&mut world, &HAULER_SHIP_CLASS, PARKED)
        } else {
            npc(&mut world, PARKED)
        };
        order_goods(&mut world, 6);
        order(&mut world, ship, TRADE);
        until(&mut world, 1, |_| false);
        assert!(transition_to_sector(&mut world, BLUE_SECTOR));
        assert!(
            until(&mut world, 900, |world| {
                assert_eq!(total(world), 6);
                stock(world, DockKind::Industry, GOOD) == 6
            }),
            "own {own}: {:?} {:?}",
            stored_orders(&world),
            world.resource::<OrderBook>()
        );
        assert!(transition_to_sector(&mut world, HOME_SECTOR));
        order_goods(&mut world, 4);
        assert!(until(&mut world, 900, |world| {
            assert_eq!(total(world), 10);
            stock(world, DockKind::Industry, GOOD) == 10
        }));
    }
}

fn ore(world: &mut World, ship: Entity) -> u32 {
    cargo_aboard(world, ship).unwrap().quantity(&ORE_CARGO) as u32
}

fn rock(world: &mut World) -> f32 {
    world
        .query::<&Asteroid>()
        .iter(world)
        .map(|asteroid| asteroid.ore_remaining)
        .sum()
}

const ROCK: Vec3 = Vec3::new(500.0, 40.0, -700.0);
const MINE: FleetOrder<TargetRequest> = FleetOrder::Mine {
    sector: HOME_SECTOR,
    asteroid: 0,
};

#[test]
fn a_ship_mines_until_the_field_is_empty_and_delivers_every_unit() {
    let mut world = sector();
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 45.0);
    let ship = parked(&mut world, &MINER_SHIP_CLASS, PARKED);
    order(&mut world, ship, MINE);
    assert_eq!(
        orders(&world, ship).effective_stance(false),
        Some(Stance::Peaceful)
    );
    let done = until(&mut world, 900, |world| {
        orders(world, ship).tasks.is_empty()
    });
    assert!(done, "{:?} rock {}", orders(&world, ship), rock(&mut world));
    assert_eq!(rock(&mut world), 0.0);
    assert_eq!(ore(&mut world, ship), 0);
    assert_eq!(stock(&world, DockKind::Refinery, "ore"), 45);
}

#[test]
fn an_attacked_miner_flees_and_an_interrupted_one_comes_back() {
    let mut world = sector();
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 45.0);
    let ship = parked(&mut world, &MINER_SHIP_CLASS, PARKED);
    order(&mut world, ship, MINE);
    assert!(until(&mut world, 900, |world| ore(world, ship) > 0));
    let near = world.get::<Position>(ship).unwrap().0 + Vec3::Y * 100.0;
    let enemy = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, near);
    world.entity_mut(enemy).insert(Hostile);
    tick(&mut world);
    assert_eq!(
        orders(&world, ship).reaction.map(|r| r.kind),
        Some(ReactionKind::Flee)
    );
    world.entity_mut(enemy).remove::<Hostile>();
    let away = FleetOrder::FlyTo {
        sector: HOME_SECTOR,
        point: PARKED,
    };
    issue_order(&mut world, ship, away, OrderMode::Interrupt).unwrap();
    assert!(until(&mut world, 900, |world| orders(world, ship)
        .tasks
        .is_empty()));
    assert_eq!(stock(&world, DockKind::Refinery, "ore"), 45);
}

#[test]
fn mining_goes_on_in_a_sector_which_is_not_loaded() {
    let mut world = sector();
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 45.0);
    let ship = parked(&mut world, &MINER_SHIP_CLASS, PARKED);
    order(&mut world, ship, MINE);
    until(&mut world, 1, |_| false);
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    assert!(until(&mut world, 900, |world| orders(world, ship)
        .tasks
        .is_empty()));
    assert_eq!(stock(&world, DockKind::Refinery, "ore"), 45);
}

#[test]
fn an_npc_miner_follows_a_mining_order_offscreen() {
    let mut world = sector();
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 45.0);
    let ship = spawn_mining_ship(&mut world, PARKED, 0);
    world.resource_mut::<TestSector>().npcs.push(ship);
    order(&mut world, ship, MINE);
    until(&mut world, 1, |_| false);
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    assert!(until(&mut world, 900, |world| stored_orders(world)
        .iter()
        .all(|(.., orders)| orders.tasks.is_empty())));
    assert_eq!(stock(&world, DockKind::Refinery, "ore"), 45);
}

#[test]
fn a_parked_collector_gathers_gas_and_delivers_it() {
    for away in [false, true] {
        let mut world = sector();
        world.insert_resource(GasClouds::game());
        let ship = parked(
            &mut world,
            ship_class_by_id(ShipClassId::Pelikan),
            HOME_CLOUD_POSITION + Vec3::X * 200.0,
        );
        order(
            &mut world,
            ship,
            FleetOrder::Gas {
                sector: HOME_SECTOR,
                cloud: HOME_CLOUD,
            },
        );
        until(&mut world, 1, |_| false);
        if away {
            assert!(transition_to_sector(&mut world, BLUE_SECTOR));
        }
        assert!(
            until(&mut world, 3_000, |world| stock(
                world,
                DockKind::Refinery,
                GAS_GOOD
            ) > 0),
            "away {away}: {:?}",
            orders(&world, ship)
        );
        assert_eq!(orders(&world, ship).tasks.len(), 1, "until recalled");
    }
}

#[test]
fn orders_need_the_equipment_for_them() {
    let mut world = sector();
    world.insert_resource(GasClouds::game());
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 45.0);
    let ship = parked(&mut world, &HAULER_SHIP_CLASS, PARKED);
    let gas = FleetOrder::Gas {
        sector: HOME_SECTOR,
        cloud: HOME_CLOUD,
    };
    for order in [MINE, gas] {
        assert_eq!(
            issue_order(&mut world, ship, order, OrderMode::Replace),
            Err(FleetError::MissingEquipment)
        );
    }
    let miner = parked(&mut world, &MINER_SHIP_CLASS, PARKED + Vec3::Y * 80.0);
    let nowhere = FleetOrder::Mine {
        sector: HOME_SECTOR,
        asteroid: 7,
    };
    assert_eq!(
        issue_order(&mut world, miner, nowhere, OrderMode::Replace),
        Err(FleetError::UnknownTarget)
    );
}
