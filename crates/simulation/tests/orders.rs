//! The order board of the station economy (`docs/trade-concept.md` §5.8),
//! without freighters: the goods arrive after the time the way takes.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const GOOD: &str = "alloy";
const FROM: DockKind = DockKind::Refinery;
const TO: DockKind = DockKind::Industry;

/// The sender and the receiver of alloy, the board and a clock.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Industry::without_start_stock());
    world.insert_resource(OrderBook::default());
    world.init_resource::<TerminalStocks>();
    spawn_installation(&mut world, FROM, HOME_SECTOR, Vec3::ZERO, 0.0);
    spawn_installation(
        &mut world,
        TO,
        HOME_SECTOR,
        Vec3::new(1_800.0, 0.0, 0.0),
        0.0,
    );
    world
}

/// `seconds` of the board alone, without production.
fn pass(world: &mut World, seconds: u32) {
    for _ in 0..seconds {
        world.resource_mut::<Industry>().second += 1;
        advance_orders(world);
    }
}

fn have(world: &World, kind: DockKind) -> u32 {
    world
        .resource::<TerminalStocks>()
        .units(HOME_SECTOR, kind, good_class(GOOD).unwrap())
}

fn set(world: &mut World, kind: DockKind, units: u32) {
    let class = good_class(GOOD).unwrap();
    let mut stocks = world.resource_mut::<TerminalStocks>();
    stocks.take(HOME_SECTOR, kind, class, u32::MAX);
    stocks.put(HOME_SECTOR, kind, class, units);
}

fn rule() -> &'static StockRule {
    stock_rule(TO, GOOD).unwrap()
}

fn lot() -> u32 {
    container_units(good_by_id(GOOD).unwrap())
}

/// The orders for the good of this test.
fn orders(world: &World) -> Vec<Order> {
    world
        .resource::<OrderBook>()
        .orders
        .iter()
        .filter(|order| order.good == GOOD && order.to == TO)
        .cloned()
        .collect()
}

fn ordered(world: &World) -> u32 {
    orders(world).iter().map(|order| order.amount).sum()
}

fn station(world: &mut World, kind: DockKind) -> Entity {
    stations_in(world, HOME_SECTOR)
        .into_iter()
        .find(|station| station.kind == kind)
        .unwrap()
        .entity
}

fn destroy(world: &mut World, kind: DockKind) {
    let station = station(world, kind);
    world.get_mut::<StationHull>(station).unwrap().hull = 0.0;
}

#[test]
fn a_shortage_is_ordered_in_loads_of_one_container_up_to_the_target() {
    assert_eq!(producer(GOOD), Some(FROM));
    let mut world = world();
    set(&mut world, TO, rule().reorder);
    pass(&mut world, 5);
    assert!(orders(&world).is_empty(), "enough until below the reorder");

    set(&mut world, TO, rule().reorder - 1);
    pass(&mut world, 1);
    assert_eq!(ordered(&world), rule().target - (rule().reorder - 1));
    assert!(orders(&world).iter().all(|order| order.amount <= lot()));
    assert!(
        orders(&world)
            .iter()
            .all(|order| order.state == OrderState::Waiting && order.from == FROM)
    );
    // What is ordered counts: nothing more is added.
    let before = orders(&world);
    pass(&mut world, 30);
    assert_eq!(orders(&world), before);
}

#[test]
fn an_order_waits_for_the_goods_is_reserved_travels_and_is_booked() {
    let mut world = world();
    pass(&mut world, 1);
    let wanted = ordered(&world);
    assert_eq!(wanted, rule().target);

    // The sender has nothing yet.
    pass(&mut world, 10);
    assert!(
        orders(&world)
            .iter()
            .all(|order| order.state == OrderState::Waiting)
    );

    set(&mut world, FROM, wanted + 7);
    pass(&mut world, 1);
    assert_eq!(have(&world, FROM), 7, "the rest is reserved");
    let travelling = orders(&world);
    let arrives = travelling
        .iter()
        .map(|order| match order.state {
            OrderState::Underway(Carrier::Timed { arrives }) => arrives,
            other => panic!("{other:?}"),
        })
        .max()
        .unwrap();
    let now = world.resource::<Industry>().second;
    assert_eq!(
        arrives - now,
        (1_800.0 / ORDER_SPEED).ceil() as u64 + ORDER_HANDLING_SECONDS
    );
    assert_eq!(have(&world, TO), 0);
    pass(&mut world, (arrives - now) as u32 - 1);
    assert_eq!(have(&world, TO), 0, "not before its time");
    pass(&mut world, 1);
    assert_eq!(have(&world, TO), wanted);
    assert!(orders(&world).is_empty());
}

#[test]
fn an_urgent_order_takes_a_part_and_the_later_ones_wait_behind_it() {
    let mut world = world();
    pass(&mut world, 1);
    let first = orders(&world)[0].clone();
    // Too little even for a part of the first: nobody takes it from the others.
    set(&mut world, FROM, first.amount.div_ceil(4) - 1);
    pass(&mut world, 1);
    assert!(
        orders(&world)
            .iter()
            .all(|order| order.state == OrderState::Waiting)
    );
    let part = first.amount.div_ceil(4);
    set(&mut world, FROM, part);
    pass(&mut world, 1);
    let now = orders(&world);
    assert_eq!(now[0].amount, part);
    assert!(matches!(now[0].state, OrderState::Underway(_)));
    assert!(
        now[1..]
            .iter()
            .all(|order| order.state == OrderState::Waiting)
    );
    assert_eq!(have(&world, FROM), 0);
}

#[test]
fn a_destroyed_sender_takes_its_orders_with_it() {
    let mut world = world();
    pass(&mut world, 1);
    set(&mut world, FROM, lot());
    // Reserved, not on the way: the goods stand ready for a freighter.
    world.insert_resource(Haulers::default());
    world.resource_mut::<Haulers>().list.push(Hauler {
        id: 1,
        sector: HOME_SECTOR,
        class: ShipClassId::Kogge,
        ship: None,
        phase: HaulerPhase::Lost,
        leg: Leg::Idle,
        timer: 0.0,
        source: FROM,
        dest: TO,
        orders: Vec::new(),
        moves: Vec::new(),
    });
    pass(&mut world, 1);
    assert_eq!(orders(&world)[0].state, OrderState::Ready);
    destroy(&mut world, FROM);
    pass(&mut world, 1);
    assert!(orders(&world).is_empty());
    assert_eq!(have(&world, TO), 0);
}

#[test]
fn what_is_meant_for_a_destroyed_receiver_goes_back() {
    let mut world = world();
    pass(&mut world, 1);
    set(&mut world, FROM, lot() + 3);
    pass(&mut world, 1);
    assert!(matches!(orders(&world)[0].state, OrderState::Underway(_)));
    assert_eq!(have(&world, FROM), 3);
    destroy(&mut world, TO);
    pass(&mut world, 1);
    assert!(orders(&world).is_empty());
    assert_eq!(have(&world, FROM), lot() + 3);
    // No new order for the destroyed one.
    pass(&mut world, 5);
    assert!(orders(&world).is_empty());
}

#[test]
fn an_order_the_player_does_not_load_in_time_is_offered_again() {
    let mut world = world();
    pass(&mut world, 1);
    let id = orders(&world)[0].id;
    let now = world.resource::<Industry>().second;
    let until = now + 600;
    // A freighter in the sector keeps the goods from setting out on their own.
    world.insert_resource(Haulers {
        list: vec![Hauler {
            id: 1,
            sector: HOME_SECTOR,
            class: ShipClassId::Kogge,
            ship: None,
            phase: HaulerPhase::Lost,
            leg: Leg::Idle,
            timer: 0.0,
            source: FROM,
            dest: TO,
            orders: Vec::new(),
            moves: Vec::new(),
        }],
    });
    set(&mut world, FROM, lot());
    pass(&mut world, 1);
    world.resource_mut::<OrderBook>().get_mut(id).unwrap().state =
        OrderState::Assigned(Carrier::Player { until });
    pass(&mut world, 598);
    assert_eq!(
        orders(&world)[0].state,
        OrderState::Assigned(Carrier::Player { until })
    );
    pass(&mut world, 2);
    assert_eq!(orders(&world)[0].state, OrderState::Ready);
}

#[test]
fn without_the_board_nothing_is_ordered() {
    let mut world = world();
    world.remove_resource::<OrderBook>();
    set(&mut world, FROM, lot());
    pass(&mut world, 10);
    assert!(world.get_resource::<OrderBook>().is_none());
    assert_eq!(have(&world, FROM), lot());
}
