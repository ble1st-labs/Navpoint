//! The orders the player carries (`docs/orders.md` §7), played through the
//! public step: take at the terminal, the sender hands the container out,
//! drop it at the receiver.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const GOOD: &str = "alloy";
const FROM: DockKind = DockKind::Refinery;
const TO: DockKind = DockKind::Industry;
const AT_FROM: Vec3 = Vec3::new(0.0, 0.0, -1_800.0);
const AT_TO: Vec3 = Vec3::new(1_800.0, 0.0, -1_800.0);

/// Sender and receiver of alloy, one freighter and the undocked Scout without
/// containers in front of the sender's terminal.  The receiver is just below
/// its reorder level, the sender has plenty.
fn world() -> World {
    let mut world = world_with_container();
    let player = player(&world);
    despawn_containers_of(&mut world, player);
    world
}

/// The same with the empty small container the Scout comes with.
fn world_with_container() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    spawn_installation(&mut world, FROM, HOME_SECTOR, AT_FROM, 0.0);
    spawn_installation(&mut world, TO, HOME_SECTOR, AT_TO, 0.0);
    // Where the freighter waits without work.
    let trade = Vec3::new(-1_800.0, 0.0, 0.0);
    spawn_installation(&mut world, DockKind::Trade, HOME_SECTOR, trade, 0.0);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.insert_resource(Industry::without_start_stock());
    world.insert_resource(OrderBook::default());
    world.init_resource::<TerminalStocks>();
    add_freighter(&mut world, HOME_SECTOR, ShipClassId::Kogge);
    set(&mut world, FROM, 500);
    set(&mut world, TO, stock_rule(TO, GOOD).unwrap().reorder - 1);

    let player = player(&world);
    world.entity_mut(player).remove::<DockedTo>();
    fly_to(&mut world, FROM);
    world
}

fn player(world: &World) -> Entity {
    world.resource::<TestSector>().player
}

fn station(world: &mut World, kind: DockKind) -> StationFrame {
    stations_in(world, HOME_SECTOR)
        .into_iter()
        .find(|station| station.kind == kind)
        .unwrap()
}

/// Put the player ship into the catch field of `kind`, at rest.
fn fly_to(world: &mut World, kind: DockKind) {
    let station = station(world, kind);
    let terminal = kind.spec().terminal.unwrap();
    let front = terminal.at + Vec3::new(0.0, 25.0, terminal.field.z * 0.75);
    let ship = player(world);
    world.get_mut::<Position>(ship).unwrap().0 = station.world(front);
    world.get_mut::<Velocity>(ship).unwrap().0 = Vec3::ZERO;
}

fn set(world: &mut World, kind: DockKind, units: u32) {
    let class = good_class(GOOD).unwrap();
    let mut stocks = world.resource_mut::<TerminalStocks>();
    stocks.take(HOME_SECTOR, kind, class, u32::MAX);
    stocks.put(HOME_SECTOR, kind, class, units);
}

fn have(world: &World, kind: DockKind) -> u32 {
    world
        .resource::<TerminalStocks>()
        .units(HOME_SECTOR, kind, good_class(GOOD).unwrap())
}

/// Steps of the whole simulation; returns the deliveries reported.
fn run(world: &mut World, seconds: u32) -> Vec<(u32, u32)> {
    let mut delivered = Vec::new();
    for _ in 0..seconds * 60 {
        step(world);
        for event in world.resource_mut::<SimulationEvents>().items.drain(..) {
            if let SimulationEvent::OrderDelivered { order, units, .. } = event {
                delivered.push((order, units));
            }
        }
        world.resource_mut::<CombatEvents>().items.clear();
    }
    delivered
}

fn run_until(world: &mut World, seconds: u32, done: impl Fn(&mut World) -> bool) {
    for _ in 0..seconds {
        if done(world) {
            return;
        }
        run(world, 1);
    }
    panic!(
        "not within {seconds} s: {:?}",
        world.resource::<OrderBook>()
    );
}

/// The first order of the good of this test.
fn order(world: &World) -> Option<Order> {
    world
        .resource::<OrderBook>()
        .orders
        .iter()
        .find(|order| order.good == GOOD && order.to == TO)
        .cloned()
}

fn state(world: &World, id: u32) -> Option<OrderState> {
    world
        .resource::<OrderBook>()
        .get(id)
        .map(|order| order.state)
}

/// Queue `command`, run one step and return its result.
fn send(world: &mut World, command: SimulationCommand) -> Result<CommandSuccess, CommandError> {
    world.resource_mut::<CommandResults>().clear();
    queue_command(world, command);
    step(world);
    let result = world.resource::<CommandResults>().items[0].result;
    world.resource_mut::<CommandResults>().clear();
    result
}

fn accept(world: &mut World, order: u32) -> Result<CommandSuccess, CommandError> {
    let ship = player(world);
    send(world, SimulationCommand::AcceptOrder { ship, order })
}

fn give_back(world: &mut World, order: u32) -> Result<CommandSuccess, CommandError> {
    let ship = player(world);
    send(world, SimulationCommand::ReturnOrder { ship, order })
}

fn container(world: &mut World, id: u32) -> FreightContainer {
    world
        .query::<&FreightContainer>()
        .iter(world)
        .find(|container| container.id == id)
        .unwrap()
        .clone()
}

fn units(container: &FreightContainer) -> u32 {
    container
        .unit
        .cargo
        .iter()
        .map(|stack| stack.quantity as u32)
        .sum()
}

/// The number of a ready order.
fn ready(world: &mut World) -> u32 {
    run_until(world, 5, |w| {
        order(w).is_some_and(|o| o.state == OrderState::Ready)
    });
    order(world).unwrap().id
}

/// Accept it and wait until its container is clamped to the ship.
fn loaded(world: &mut World) -> (u32, u32) {
    let id = ready(world);
    assert_eq!(accept(world, id), Ok(CommandSuccess::OrderAccepted));
    let ship = player(world);
    run_until(world, 60, |w| {
        let carried = order_of(w, id).and_then(|o| o.container);
        carried.is_some_and(|c| container(w, c).link == FreightLink::Mounted(ship))
    });
    (id, order_of(world, id).unwrap().container.unwrap())
}

fn order_of(world: &World, id: u32) -> Option<Order> {
    world.resource::<OrderBook>().get(id).cloned()
}

fn drop_containers(world: &mut World) {
    let ship = player(world);
    queue_container_toggle(world, ship);
}

#[test]
fn an_order_is_taken_handed_out_carried_and_booked_where_it_is_stored() {
    let mut world = world();
    let before = have(&world, TO);
    let (id, carried) = loaded(&mut world);
    let order = order_of(&world, id).unwrap();
    assert!(matches!(
        order.state,
        OrderState::Underway(Carrier::Player { .. })
    ));
    let load = container(&mut world, carried);
    assert_eq!(load.size, FreightSize::Large);
    assert_eq!(units(&load), order.amount);

    // Carried around, nothing is booked and nothing ordered twice.
    fly_to(&mut world, TO);
    assert!(run(&mut world, 30).is_empty());
    assert!(have(&world, TO) <= before);
    assert_eq!(order_of(&world, id).unwrap().amount, order.amount);

    let at_drop = have(&world, TO);
    drop_containers(&mut world);
    let mut delivered = Vec::new();
    for _ in 0..90 {
        delivered = run(&mut world, 1);
        if !delivered.is_empty() {
            break;
        }
    }
    assert_eq!(delivered, [(id, order.amount)]);
    assert!(order_of(&world, id).is_none());
    // The lines of the receiver take some of it at once.
    assert!(have(&world, TO) > at_drop, "{at_drop}");
    let stored = container(&mut world, carried);
    assert!(matches!(stored.link, FreightLink::Stored(slot) if slot.station == TO));
    assert!(stored.unit.cargo.is_empty());
}

#[test]
fn only_the_flown_ship_at_one_of_the_two_stations_takes_a_ready_order() {
    let mut world = world();
    set(&mut world, FROM, 0);
    run(&mut world, 2);
    let id = order(&world).unwrap().id;
    assert_eq!(state(&world, id), Some(OrderState::Waiting));
    assert_eq!(
        accept(&mut world, id),
        Err(CommandError::Order(OrderError::NotReady))
    );
    assert_eq!(
        accept(&mut world, 999),
        Err(CommandError::Order(OrderError::UnknownOrder))
    );
    set(&mut world, FROM, 500);
    let id = ready(&mut world);

    let ship = player(&world);
    world.get_mut::<Position>(ship).unwrap().0 = Vec3::new(900.0, 300.0, 0.0);
    assert_eq!(
        accept(&mut world, id),
        Err(CommandError::Order(OrderError::NotAtStation))
    );
    // At the receiver it can be taken as well.
    fly_to(&mut world, TO);
    assert_eq!(accept(&mut world, id), Ok(CommandSuccess::OrderAccepted));
    let order = order_of(&world, id).unwrap();
    assert_eq!(pick_up_state(&mut world, ship, &order), PickUp::Away);
    assert_eq!(
        accept(&mut world, id),
        Err(CommandError::Order(OrderError::NotReady))
    );
}

#[test]
fn an_accepted_order_goes_back_on_request_or_after_ten_minutes() {
    let mut world = world();
    let id = ready(&mut world);
    fly_to(&mut world, TO);
    assert_eq!(
        give_back(&mut world, id),
        Err(CommandError::Order(OrderError::NotAccepted))
    );
    accept(&mut world, id).unwrap();
    assert_eq!(give_back(&mut world, id), Ok(CommandSuccess::OrderReturned));
    assert_eq!(state(&world, id), Some(OrderState::Ready));

    accept(&mut world, id).unwrap();
    let Some(OrderState::Assigned(Carrier::Player { until })) = state(&world, id) else {
        panic!("not assigned");
    };
    let taken = world.resource::<Industry>().second;
    assert_eq!(until, taken + PLAYER_ORDER_SECONDS);
    // Just before the time is up it is still reserved.
    world.resource_mut::<Industry>().second = until - 2;
    run(&mut world, 1);
    assert!(matches!(state(&world, id), Some(OrderState::Assigned(_))));
    run(&mut world, 2);
    assert_ne!(
        state(&world, id),
        Some(OrderState::Assigned(Carrier::Player { until }))
    );
}

#[test]
fn an_occupied_ship_is_told_and_served_once_it_has_room() {
    let mut world = world_with_container();
    let ship = player(&world);
    // The empty small container of the Scout takes its only place.
    run(&mut world, 1);
    assert!(!place_free(&mut world, ship, FreightSize::Large));

    let id = ready(&mut world);
    accept(&mut world, id).unwrap();
    run(&mut world, 3);
    let order = order_of(&world, id).unwrap();
    assert_eq!(pick_up_state(&mut world, ship, &order), PickUp::NoRoom);
    assert!(order.container.is_none());

    drop_containers(&mut world);
    run_until(&mut world, 60, |w| {
        order_of(w, id).is_some_and(|o| o.container.is_some())
    });
}

#[test]
fn a_loaded_order_lapses_when_given_up_and_the_goods_stay_in_the_container() {
    let mut world = world();
    let (id, carried) = loaded(&mut world);
    let amount = order_of(&world, id).unwrap().amount;
    fly_to(&mut world, TO);
    assert_eq!(give_back(&mut world, id), Ok(CommandSuccess::OrderReturned));
    assert!(order_of(&world, id).is_none());
    assert_eq!(units(&container(&mut world, carried)), amount);
    // The receiver orders anew.
    run(&mut world, 2);
    assert!(order(&world).is_some_and(|o| o.id != id));
}

#[test]
fn a_container_put_back_at_the_sender_returns_the_order() {
    let mut world = world();
    let (id, carried) = loaded(&mut world);
    let order = order_of(&world, id).unwrap();
    drop_containers(&mut world);
    run_until(&mut world, 90, |w| state(w, id) != Some(order.state));
    assert_eq!(state(&world, id), Some(OrderState::Ready));
    assert_eq!(order_of(&world, id).unwrap().amount, order.amount);
    assert!(container(&mut world, carried).unit.cargo.is_empty());
    // The order holds them again, so none is lost and none doubled.
    assert!(state(&world, id).unwrap().holds_goods());
}

#[test]
fn giving_up_while_the_container_still_comes_takes_the_goods_back() {
    let mut world = world();
    let id = ready(&mut world);
    accept(&mut world, id).unwrap();
    run_until(&mut world, 5, |w| {
        order_of(w, id).is_some_and(|o| o.container.is_some())
    });
    let carried = order_of(&world, id).unwrap().container.unwrap();
    assert!(matches!(
        container(&mut world, carried).link,
        FreightLink::HandingOut { .. }
    ));
    assert_eq!(give_back(&mut world, id), Ok(CommandSuccess::OrderReturned));
    assert_eq!(state(&world, id), Some(OrderState::Ready));
    run_until(&mut world, 60, |w| {
        matches!(container(w, carried).link, FreightLink::Stored(_))
    });
    assert!(container(&mut world, carried).unit.cargo.is_empty());
}

#[test]
fn goods_taken_out_of_the_container_end_the_order() {
    let mut world = world();
    let (id, carried) = loaded(&mut world);
    let ship = player(&world);
    let mut aboard = cargo_aboard(&mut world, ship).unwrap();
    aboard.stacks.clear();
    stow_cargo(&mut world, ship, &aboard);
    assert!(container(&mut world, carried).unit.cargo.is_empty());
    run(&mut world, 2);
    assert!(order_of(&world, id).is_none());
}

#[test]
fn goods_of_a_destroyed_receiver_go_back_to_the_sender() {
    let mut world = world();
    let (id, _) = loaded(&mut world);
    let receiver = station(&mut world, TO).entity;
    world.get_mut::<StationHull>(receiver).unwrap().hull = 0.0;
    run(&mut world, 2);
    assert_eq!(order_of(&world, id).unwrap().to, FROM);
}

#[test]
fn freighters_leave_new_orders_to_the_player_but_not_urgent_ones() {
    let mut world = world();
    let id = ready(&mut world);
    run(&mut world, 30);
    assert_eq!(state(&world, id), Some(OrderState::Ready));
    let created = order_of(&world, id).unwrap().created;
    world.resource_mut::<Industry>().second = created + BOARD_SECONDS;

    run_until(&mut world, 5, |w| {
        matches!(state(w, id), Some(OrderState::Assigned(Carrier::Hauler(_))))
    });

    // With an empty store it cannot wait.
    let mut world = self::world();
    set(&mut world, TO, 0);
    run_until(&mut world, 5, |w| {
        order(w).is_some_and(|o| matches!(o.state, OrderState::Assigned(Carrier::Hauler(_))))
    });
}
