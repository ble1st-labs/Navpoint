//! The visible freighters of the order board (`docs/trade-concept.md` §5.9).

use std::collections::BTreeMap;

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};
use navpoint_simulation::*;

const DT: f32 = 1.0 / 60.0;

/// The home sector as the game builds it, with every station of the economy.
const PLACES: [(DockKind, f32, f32); 26] = {
    use DockKind::*;
    [
        // Inner ring, radius 1500.
        (Trade, 0.0, -1500.0),
        (Refinery, 811.0, -1262.0),
        (Exchange, 1364.0, -623.0),
        (Industry, 1485.0, 213.0),
        (Depot, 1134.0, 982.0),
        (Habitat, 423.0, 1439.0),
        (Guard, -423.0, 1439.0),
        (Headquarters, -1134.0, 982.0),
        (Research, -1485.0, 213.0),
        (Farm, -1364.0, -623.0),
        (Outfitter, -811.0, -1262.0),
        // Outer ring, radius 2300.
        (Chemistry, 1352.0, -1861.0),
        (Electronics, 2187.0, 711.0),
        (Arsenal, 0.0, 2300.0),
        (Manufactory, -2187.0, 711.0),
        (Shipyard, -1352.0, -1861.0),
        (Salvage, -760.0, 140.0),
        (SectorHq, 0.0, 850.0),
        (PlatformLight, -700.0, 520.0),
        (PlatformMedium, 700.0, 520.0),
        (PlatformHeavy, 750.0, -450.0),
        (SatelliteRelay, -250.0, -600.0),
        (SatelliteSurvey, 250.0, -700.0),
        (SatelliteBeacon, -420.0, 420.0),
        (SatelliteBeacon, 0.0, 420.0),
        (SatelliteBeacon, 420.0, 420.0),
    ]
};

fn height(kind: DockKind) -> f32 {
    match kind {
        DockKind::SatelliteRelay => 130.0,
        DockKind::SatelliteSurvey => 110.0,
        DockKind::SatelliteBeacon => 80.0,
        _ => 0.0,
    }
}

/// The game world with its stations, production, order board and fleet.
fn home() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    for (kind, x, z) in PLACES {
        let at = Vec3::new(x, height(kind), z);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.insert_resource(Industry::default());
    world.insert_resource(OrderBook::default());
    spawn_home_fleet(&mut world);
    world
}

fn haulers(world: &World) -> &[Hauler] {
    &world.resource::<Haulers>().list
}

fn book(world: &World) -> &OrderBook {
    world.resource::<OrderBook>()
}

/// One second of production and of all freighters.
fn second(world: &mut World, ticks: u32) -> IndustryReport {
    let report = advance_industry_second(world);
    for _ in 0..ticks {
        advance_haulers(world, 1.0 / ticks as f32);
    }
    report
}

/// Let the time pass for which freighters leave new orders to the player, for
/// tests which move the freighters without the clock of the economy.
fn board_time_over(world: &mut World) {
    world.resource_mut::<Industry>().second += BOARD_SECONDS;
}

/// Every unit of every good which exists: in a stock, held by an order or in a
/// container.
fn goods(world: &mut World) -> BTreeMap<&'static str, u32> {
    let mut sum = BTreeMap::new();
    for stacks in world.resource::<TerminalStocks>().stocks.values() {
        for stack in stacks {
            if let Some(good) = good_by_id(stack.class.id) {
                *sum.entry(good.id).or_insert(0) += stack.quantity as u32;
            }
        }
    }
    for order in &book(world).orders {
        if order.state.holds_goods() {
            *sum.entry(order.good).or_insert(0) += order.amount;
        }
    }
    for container in world.query::<&FreightContainer>().iter(world) {
        for stack in &container.unit.cargo {
            if let Some(good) = good_by_id(stack.class.id) {
                *sum.entry(good.id).or_insert(0) += stack.quantity as u32;
            }
        }
    }
    sum.retain(|_, &mut units| units > 0);
    sum
}

fn book_in(sum: &mut BTreeMap<&'static str, u32>, report: &IndustryReport) {
    for booking in report.inflow.iter().chain(&report.produced) {
        *sum.entry(booking.good).or_insert(0) += booking.units;
    }
    for booking in report.used.iter().chain(&report.consumed) {
        let left = sum.entry(booking.good).or_insert(0);
        *left = left
            .checked_sub(booking.units)
            .expect("more used than there");
    }
    sum.retain(|_, &mut units| units > 0);
}

fn containers(world: &mut World) -> usize {
    world.query::<&FreightContainer>().iter(world).count()
}

/// Every freighter has as many containers as places once it is out of an
/// exchange, and no two share a place or a number.
fn check_containers(world: &mut World) {
    let all = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    let mut ids = all.iter().map(|c| c.id).collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all.len(), "two containers with one number");
    for hauler in haulers(world) {
        let Some(ship) = hauler.ship else {
            continue;
        };
        let mut berths = all
            .iter()
            .filter(|c| c.link == FreightLink::Mounted(ship))
            .map(|c| c.unit.berth)
            .collect::<Vec<_>>();
        let aboard = berths.len();
        berths.sort_unstable();
        berths.dedup();
        assert_eq!(berths.len(), aboard, "two containers in one place");
        assert!(aboard <= hauler.places());
    }
}

/// No freighter reaches into a station.
fn check_hulls(world: &mut World) {
    let stations = stations_in(world, HOME_SECTOR);
    for hauler in world.resource::<Haulers>().list.clone() {
        let Some(ship) = hauler.ship else {
            continue;
        };
        let position = world.get::<Position>(ship).unwrap().0;
        let rotation = world.get::<Heading>(ship).unwrap().rotation();
        let spheres = hull_spheres(hauler.class);
        for station in &stations {
            if position.distance(station.position) > station.radius + 400.0 {
                continue;
            }
            // At the terminal the hull boxes fit; elsewhere it turns and banks.
            if matches!(
                hauler.phase,
                HaulerPhase::Enter | HaulerPhase::Swap | HaulerPhase::Leave
            ) {
                let extent = ship_extent(hauler.class, native_size(hauler.class));
                let yaw = world.get::<Heading>(ship).unwrap().yaw - station.yaw;
                let local = placed(extent, station.local(position), yaw);
                for b in station.hull() {
                    assert!(
                        !(local.min.cmplt(b.max - 0.01).all()
                            && local.max.cmpgt(b.min + 0.01).all()),
                        "{:?} at {:?} {:?} reaches into the hull",
                        hauler.class,
                        station.kind,
                        hauler.phase,
                    );
                }
                continue;
            }
            for &(z, radius) in spheres {
                let at = station.local(position + rotation * (Vec3::Z * z));
                for b in station.hull() {
                    let outside = (b.min - at).max(at - b.max).max(Vec3::ZERO);
                    assert!(
                        outside.length() > radius * 0.5,
                        "{:?} flies into {:?} while {:?} to {:?} {:?}->{:?} at {} local {} sphere {} {} box {:?} station {:.0} far {}",
                        hauler.class,
                        station.kind,
                        hauler.phase,
                        hauler.target(),
                        hauler.source,
                        hauler.dest,
                        position,
                        station.local(position),
                        at,
                        radius,
                        b,
                        station.position,
                        station.radius,
                    );
                }
            }
        }
    }
}

#[test]
fn freighters_carry_orders_without_touching_a_station_and_nothing_is_lost() {
    let mut world = home();
    let count = containers(&mut world);
    second(&mut world, 60);
    let mut expected = goods(&mut world);
    let mut seen = std::collections::BTreeSet::new();
    let mut delivered = 0;
    let mut beamed = false;
    for _ in 0..1200 {
        let report = advance_industry_second(&mut world);
        book_in(&mut expected, &report);
        for tick in 0..60 {
            let before = book(&world)
                .orders
                .iter()
                .filter(|order| matches!(order.state, OrderState::Underway(_)))
                .map(|order| order.id)
                .collect::<Vec<_>>();
            world.get_resource_or_init::<TractorHolds>().0.clear();
            advance_haulers(&mut world, DT);
            beamed |= !world.resource::<TractorHolds>().0.is_empty();
            delivered += before
                .iter()
                .filter(|&&id| book(&world).get(id).is_none())
                .count();
            if tick % 6 == 0 {
                check_hulls(&mut world);
            }
        }
        for hauler in haulers(&world) {
            seen.insert((hauler.id, format!("{:?}", hauler.phase)));
        }
        assert_eq!(goods(&mut world), expected);
        check_containers(&mut world);
    }
    assert_eq!(containers(&mut world), count);
    assert!(delivered > 20, "only {delivered} orders delivered");
    assert!(beamed, "no station beam held a container");
    for phase in ["Cruise", "Turn", "Enter", "Swap", "Leave"] {
        assert!(seen.iter().any(|(_, p)| p == phase), "never {phase}");
    }
}

/// Units made in each hour.
fn hours(world: &mut World, count: u32, ticks: u32) -> Vec<u32> {
    (0..count)
        .map(|_| {
            (0..3600)
                .map(|_| {
                    second(world, ticks)
                        .produced
                        .iter()
                        .map(|booking| booking.units)
                        .sum::<u32>()
                })
                .sum()
        })
        .collect()
}

#[test]
fn the_economy_keeps_running_for_hours() {
    // Goods which need no ship at all, as the measure.
    let mut timed = home();
    timed.remove_resource::<Haulers>();
    let timed = hours(&mut timed, 4, 1);
    // Away from the player, where exchanges are a matter of time.
    let mut away = home();
    load_sector(&mut away, BLUE_SECTOR);
    let flown = hours(&mut away, 4, 4);
    println!("timed {timed:?}, flown {flown:?}");
    for hour in 1..4 {
        assert!(
            flown[hour] * 4 >= timed[hour] * 3,
            "hour {}: {} with freighters, {} without ships",
            hour + 1,
            flown[hour],
            timed[hour],
        );
    }
    let sum = |v: &[u32]| v.iter().sum::<u32>();
    assert!(sum(&flown) * 10 >= sum(&timed) * 9);
    // No order waits for a ship for long.
    let second = away.resource::<Industry>().second;
    let stale = book(&away)
        .orders
        .iter()
        .filter(|order| order.state == OrderState::Ready && second - order.created > 3600)
        .count();
    assert!(stale < 10, "{stale} orders wait for more than an hour");
}

/// Freighters and the order board alone, without production: nothing appears
/// and nothing is used up.
fn carry(world: &mut World) {
    advance_orders(world);
    for _ in 0..60 {
        advance_haulers(world, DT);
    }
}

#[test]
fn leaving_the_sector_in_any_phase_loses_nothing() {
    let mut world = home();
    second(&mut world, 60);
    board_time_over(&mut world);
    let count = containers(&mut world);
    let expected = goods(&mut world);
    let wanted = [
        HaulerPhase::Cruise,
        HaulerPhase::Wait,
        HaulerPhase::Turn,
        HaulerPhase::Enter,
        HaulerPhase::Swap,
        HaulerPhase::Leave,
    ];
    let mut left = Vec::new();
    for _ in 0..1800 {
        advance_orders(&mut world);
        for _ in 0..60 {
            advance_haulers(&mut world, DT);
            let phase = haulers(&world).iter().find_map(|h| {
                let new = wanted.contains(&h.phase)
                    && !left.contains(&h.phase)
                    && (h.phase != HaulerPhase::Swap || !h.moves.is_empty());
                new.then_some(h.phase)
            });
            let Some(phase) = phase else {
                continue;
            };
            left.push(phase);
            load_sector(&mut world, BLUE_SECTOR);
            assert!(haulers(&world).iter().all(|h| h.moves.is_empty()));
            for hauler in haulers(&world) {
                let ship = hauler.ship.unwrap();
                assert!(world.get::<Disabled>(ship).is_some());
            }
            for _ in 0..30 {
                carry(&mut world);
            }
            assert_eq!(goods(&mut world), expected, "after leaving in {phase:?}");
            // The containers of the other ships of the sector are stored with
            // them; those of the freighters and terminals stay.
            load_sector(&mut world, HOME_SECTOR);
            assert_eq!(containers(&mut world), count);
            for hauler in haulers(&world) {
                assert!(world.get::<Disabled>(hauler.ship.unwrap()).is_none());
            }
        }
        assert_eq!(goods(&mut world), expected);
        check_containers(&mut world);
        if left.len() == wanted.len() {
            break;
        }
    }
    assert_eq!(left.len(), wanted.len(), "only left in {left:?}");
    assert_eq!(containers(&mut world), count);
}

#[test]
fn a_destroyed_freighter_leaves_its_load_and_the_board_offers_the_rest_again() {
    let mut world = home();
    // An empty store is filled with several loads of one way.
    second(&mut world, 1);
    let key = TerminalStocks::key(HOME_SECTOR, DockKind::Industry);
    world.resource_mut::<TerminalStocks>().stocks.remove(&key);
    second(&mut world, 60);
    board_time_over(&mut world);
    let expected = goods(&mut world);
    let count = containers(&mut world);
    let of = |world: &World, state: fn(&OrderState) -> bool, h: &Hauler| {
        h.orders
            .iter()
            .filter(|&&id| book(world).get(id).is_some_and(|o| state(&o.state)))
            .copied()
            .collect::<Vec<_>>()
    };
    let loaded = |s: &OrderState| matches!(s, OrderState::Underway(_));
    let assigned = |s: &OrderState| matches!(s, OrderState::Assigned(_));
    // One in the middle of loading.
    let mut victim = None;
    for _ in 0..60 * 600 {
        advance_haulers(&mut world, DT);
        victim = haulers(&world)
            .iter()
            .find(|h| !of(&world, loaded, h).is_empty() && !of(&world, assigned, h).is_empty())
            .cloned();
        if victim.is_some() {
            break;
        }
    }
    let victim = victim.expect("a freighter in the middle of loading");
    let full = of(&world, loaded, &victim);
    let open = of(&world, assigned, &victim);
    let ship = victim.ship.unwrap();
    queue_escape_pod_ejection(&mut world, ship);
    step(&mut world);

    let hauler = haulers(&world).iter().find(|h| h.id == victim.id).unwrap();
    assert_eq!((hauler.ship, hauler.phase), (None, HaulerPhase::Lost));
    assert!(hauler.orders.is_empty() && hauler.moves.is_empty());
    for id in &full {
        assert!(book(&world).get(*id).is_none());
    }
    for id in &open {
        let order = book(&world).get(*id).unwrap();
        assert!(matches!(
            order.state,
            OrderState::Ready | OrderState::Assigned(_)
        ));
        assert!(!matches!(order.state, OrderState::Assigned(Carrier::Hauler(h)) if h == victim.id));
    }
    // What was loaded drifts as loot, nothing is gone and nothing is doubled.
    assert_eq!(containers(&mut world), count);
    let after = goods(&mut world);
    for (good, units) in &expected {
        assert!(
            after.get(good).copied().unwrap_or(0) + 5 >= *units,
            "{good}"
        );
    }
    assert!(
        world
            .query::<&FreightContainer>()
            .iter(&world)
            .any(|c| c.link == FreightLink::Free && !c.unit.cargo.is_empty())
    );

    // The wreck belongs to its sector and stays there.
    load_sector(&mut world, BLUE_SECTOR);
    assert!(world.get::<Disabled>(ship).is_some(), "wreck came along");
    load_sector(&mut world, HOME_SECTOR);
    assert!(world.get::<Disabled>(ship).is_none());

    for _ in 0..(REPLACE_SECONDS as u32 + 1) * 4 {
        advance_haulers(&mut world, 0.25);
    }
    let hauler = haulers(&world).iter().find(|h| h.id == victim.id).unwrap();
    let replacement = hauler.ship.expect("replaced");
    assert_ne!(replacement, ship);
    assert!(world.get::<Freighter>(replacement).is_some());
}

#[test]
fn a_destroyed_receiver_gets_nothing_and_the_load_goes_back() {
    let mut world = home();
    second(&mut world, 60);
    board_time_over(&mut world);
    let expected = goods(&mut world);
    let mut victim = None;
    for _ in 0..600 * 60 {
        advance_haulers(&mut world, DT);
        victim = haulers(&world)
            .iter()
            .find(|h| h.leg == Leg::Dest && !h.orders.is_empty())
            .cloned();
        if victim.is_some() {
            break;
        }
    }
    let victim = victim.expect("a freighter on its way");
    let dest = stations_in(&mut world, HOME_SECTOR)
        .into_iter()
        .find(|s| s.kind == victim.dest)
        .unwrap();
    world.get_mut::<StationHull>(dest.entity).unwrap().hull = 0.0;
    let orders = victim.orders.clone();
    for _ in 0..900 {
        carry(&mut world);
        if orders.iter().all(|&id| book(&world).get(id).is_none()) {
            break;
        }
    }
    assert!(orders.iter().all(|&id| book(&world).get(id).is_none()));
    // The destroyed station keeps its stock; all of it is still there.
    assert_eq!(goods(&mut world), expected);
}

#[test]
fn the_same_start_gives_the_same_way() {
    let run = || {
        let mut world = home();
        for _ in 0..900 {
            second(&mut world, 30);
        }
        let ships = haulers(&world)
            .iter()
            .map(|h| world.get::<Position>(h.ship.unwrap()).unwrap().0)
            .collect::<Vec<_>>();
        let mut list = haulers(&world).to_vec();
        for hauler in &mut list {
            hauler.ship = None;
        }
        (list, book(&world).clone(), ships)
    };
    assert_eq!(run(), run());
}

#[test]
fn without_an_order_board_no_freighter_moves() {
    let mut world = home();
    world.remove_resource::<OrderBook>();
    let before = haulers(&world).to_vec();
    second(&mut world, 60);
    assert_eq!(haulers(&world), before);
}

/// Put freighter `id` into the exchange of `leg` at a station of `kind`.
fn halt_at(world: &mut World, id: u32, kind: DockKind, leg: Leg) -> Entity {
    let station = stations_in(world, HOME_SECTOR)
        .into_iter()
        .find(|s| s.kind == kind)
        .unwrap();
    let mut haulers = world.resource_mut::<Haulers>();
    let hauler = haulers.list.iter_mut().find(|h| h.id == id).unwrap();
    hauler.phase = HaulerPhase::Swap;
    hauler.leg = leg;
    hauler.timer = 0.0;
    hauler.source = kind;
    hauler.dest = kind;
    let (class, ship) = (hauler.class, hauler.ship.unwrap());
    let plan = haul_plan(kind, class, native_size(class)).unwrap();
    world.get_mut::<Position>(ship).unwrap().0 = station.world(plan.halt);
    *world.get_mut::<Heading>(ship).unwrap() = Heading::new(station.yaw + plan.yaw, 0.0);
    let turn = Quat::from_rotation_y(station.yaw + plan.yaw);
    let rig = freight_rig(class, native_size(class));
    let at = station.world(plan.halt);
    for mut container in world.query::<&mut FreightContainer>().iter_mut(world) {
        if container.link == FreightLink::Mounted(ship) {
            container.unit.position = at + turn * rig.berths[container.unit.berth];
        }
    }
    ship
}

/// Run the exchange until the freighter leaves; the seconds it took.
fn exchange(world: &mut World, id: u32) -> f32 {
    for tick in 0..60 * 600 {
        let done = haulers(world)
            .iter()
            .any(|h| h.id == id && h.phase != HaulerPhase::Swap);
        if done {
            return tick as f32 * DT;
        }
        advance_haulers(world, DT);
    }
    panic!("the exchange never ends: {:?}", haulers(world));
}

#[test]
fn every_class_loads_and_unloads_at_every_terminal() {
    let kinds = DockKind::ALL
        .into_iter()
        .filter(|kind| kind.spec().terminal.is_some() && !stock_rules(*kind).is_empty())
        .collect::<Vec<_>>();
    let good = good_by_id("alloy").unwrap();
    let class = good_class(good.id).unwrap();
    // Two threads, to keep the machine cool.
    let results = std::thread::scope(|scope| {
        kinds
            .chunks(kinds.len().div_ceil(2))
            .map(|chunk| {
                scope.spawn(move || {
                    let mut failed = Vec::new();
                    for &kind in chunk {
                    let mut worst = 0.0_f32;
                    for ship_class in SHIP_CLASSES.iter().map(|class| class.id) {
                        let mut world = World::new();
                        spawn_game_sector(&mut world);
                        spawn_installation(
                            &mut world,
                            kind,
                            HOME_SECTOR,
                            Vec3::new(3_000.0, 0.0, 0.0),
                            0.7,
                        );
                        world.insert_resource(Industry::without_start_stock());
                        world.insert_resource(OrderBook::default());
                        world.init_resource::<TerminalStocks>();
                        let id = add_freighter(&mut world, HOME_SECTOR, ship_class);
                        seed_spare_containers(&mut world, HOME_SECTOR);
                        let places = haulers(&world)[0].places();
                        let amount = container_units(good);
                        let orders = (1..=places as u32)
                            .map(|order| Order {
                                id: order,
                                sector: HOME_SECTOR,
                                good: good.id,
                                amount,
                                from: kind,
                                to: kind,
                                state: OrderState::Assigned(Carrier::Hauler(id)),
                                created: 0,
                                container: None,
                            })
                            .collect::<Vec<_>>();
                        world.resource_mut::<Haulers>().list[0].orders =
                            orders.iter().map(|o| o.id).collect();
                        world.resource_mut::<OrderBook>().orders = orders;
                        world.resource_mut::<OrderBook>().last_id = places as u32;

                        halt_at(&mut world, id, kind, Leg::Source);
                        let load = exchange(&mut world, id);
                        let loaded = book(&world)
                            .orders
                            .iter()
                            .filter(|o| matches!(o.state, OrderState::Underway(_)))
                            .count();
                        halt_at(&mut world, id, kind, Leg::Dest);
                        let unload = exchange(&mut world, id);
                        let stored = world
                            .resource::<TerminalStocks>()
                            .units(HOME_SECTOR, kind, class);
                        worst = worst.max(load).max(unload);
                        if loaded != places
                            || stored != amount * places as u32
                            || !book(&world).orders.is_empty()
                        {
                            failed.push(format!(
                                "{kind:?} {ship_class:?}: loaded {loaded}/{places}, stored {stored} \
                                 after {load:.0}+{unload:.0} s",
                            ));
                        }
                    }
                    println!("{kind:?}: longest exchange {worst:.0} s");
                    }
                    failed
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert!(results.is_empty(), "{}", results.join("\n"));
}

/// Time of a step with and without the order board and the freighters.
#[test]
#[ignore = "timing, run with --release -- --ignored --nocapture"]
fn time_of_the_freighters() {
    for with in [false, true] {
        let mut world = home();
        if !with {
            world.remove_resource::<OrderBook>();
            world.remove_resource::<Haulers>();
        }
        // The app does this in a thread beside the start.
        prepare_haul_plans(&HOME_FREIGHTERS);
        let mut times = Vec::new();
        for _ in 0..60 * 1800 {
            let start = std::time::Instant::now();
            step(&mut world);
            times.push(start.elapsed().as_secs_f64() * 1e3);
            world.resource_mut::<SimulationEvents>().items.clear();
            world.resource_mut::<CombatEvents>().items.clear();
        }
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        times.sort_by(f64::total_cmp);
        println!(
            "freighters {with}: mean {mean:.3} ms, 99.9 % {:.3} ms, worst {:.3} ms",
            times[times.len() * 999 / 1000],
            times[times.len() - 1],
        );
    }
}
