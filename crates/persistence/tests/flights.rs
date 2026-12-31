//! Saving the order board and the freighters in every phase of their flights:
//! a loaded game goes on exactly like the one which was saved.

#[allow(dead_code)]
mod common;

use std::collections::BTreeSet;

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.flights",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

/// The game sector with its trader, stations of the economy the player has
/// docks to, the order board and the freighters.
fn world() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    for (kind, x, z) in [
        (DockKind::Trade, 0.0, -1500.0),
        (DockKind::Refinery, 811.0, -1262.0),
        (DockKind::Industry, 1485.0, 213.0),
        (DockKind::Farm, -1364.0, -623.0),
        (DockKind::Chemistry, 1352.0, -1861.0),
        (DockKind::Electronics, 2187.0, 711.0),
        (DockKind::Arsenal, 0.0, 2300.0),
        (DockKind::Manufactory, -2187.0, 711.0),
        (DockKind::Shipyard, -1352.0, -1861.0),
    ] {
        spawn_dock(&mut world, player, kind, Vec3::new(x, 0.0, z));
    }
    ensure_installations(&mut world);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.insert_resource(Industry::default());
    world.insert_resource(OrderBook::default());
    spawn_home_fleet(&mut world);
    world
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
        world.resource_mut::<CommandResults>().items.clear();
    }
}

/// Everything of the flights and the economy, ships by their stable ids.
fn state(world: &mut World, ids: &StableIdRegistry) -> Vec<String> {
    let name = |ship| ids.entity_id(ship).unwrap_or("?").to_string();
    let mut found = Vec::new();
    found.push(format!("{:?}", world.resource::<OrderBook>()));
    for hauler in &world.resource::<Haulers>().list {
        let mut plain = hauler.clone();
        plain.ship = None;
        found.push(format!("{plain:?} ship {:?}", hauler.ship.map(name)));
    }
    found.push(format!("{:?}", world.resource::<TerminalStocks>()));
    found.push(format!("{:?}", world.resource::<Industry>()));
    let mut ships = ids
        .entity_map()
        .into_iter()
        .filter(|&(_, entity)| {
            world.get::<Freighter>(entity).is_some() || world.get::<NpcTrader>(entity).is_some()
        })
        .collect::<Vec<_>>();
    ships.sort_by(|a, b| a.0.cmp(&b.0));
    for (id, ship) in ships {
        found.push(format!(
            "{id} {:?} {:?} {:?} {:?} {:?}",
            world.get::<Freighter>(ship),
            world.get::<NpcTrader>(ship),
            world.get::<Position>(ship),
            world.get::<Velocity>(ship),
            world.get::<Heading>(ship),
        ));
    }
    let mut containers = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    containers.sort_by_key(|container| container.id);
    for container in containers {
        let ship = container.link.ship().map(name);
        let to = match container.link {
            FreightLink::HandingOut { to, .. } => to.map(name),
            _ => None,
        };
        let link = match container.link {
            FreightLink::Mounted(_) => "mounted".to_string(),
            FreightLink::Fetching(_) => "fetching".to_string(),
            FreightLink::HandingOut { slot, .. } => format!("out {slot:?}"),
            link => format!("{link:?}"),
        };
        found.push(format!(
            "container {} {} {link} {ship:?} {to:?} {:?}",
            container.id, container.sector, container.unit
        ));
    }
    found
}

/// Save `world`, load the save, run both for `steps` and compare.
fn check(world: &mut World, steps: u32, when: &str) {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut metadata = metadata(&store);
    let queued = world
        .get_resource::<CommandQueue>()
        .map_or(0, |queue| queue.commands.len());
    metadata.command_metadata = (0..queued)
        .map(|index| CommandMetadata::new(format!("command.{index}"), index as u64))
        .collect();
    let ids = registered_world(world);
    let receipt = store.save_m2(world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let checked = store.load_m2(&mut loaded, &mut loaded_ids).expect("load");
    assert_eq!(checked.checksum, receipt.checksum);
    assert_eq!(
        state(&mut loaded, &loaded_ids),
        state(world, &ids),
        "just loaded, {when}"
    );
    for block in 0..steps / 60 {
        run(world, 60);
        run(&mut loaded, 60);
        let (after, before) = (state(&mut loaded, &loaded_ids), state(world, &ids));
        for (a, b) in after.iter().zip(&before) {
            assert_eq!(a, b, "{block} s after loading, {when}");
        }
        assert_eq!(after.len(), before.len(), "{when}");
    }
}

#[test]
fn flights_and_orders_go_on_identically_after_loading_in_every_phase() {
    let mut world = world();
    let mut seen = BTreeSet::new();
    let wanted = ["Cruise", "Wait", "Turn", "Enter", "Swap", "Leave"];
    for _ in 0..600 {
        run(&mut world, 60);
        let new = world.resource::<Haulers>().list.iter().find_map(|hauler| {
            let name = format!("{:?}", hauler.phase);
            let moving = hauler.phase != HaulerPhase::Swap || !hauler.moves.is_empty();
            (moving && !seen.contains(&name)).then_some(name)
        });
        if let Some(phase) = new {
            check(&mut world, 1200, &phase);
            seen.insert(phase);
        }
        if seen.len() == wanted.len() {
            break;
        }
    }
    assert_eq!(seen.len(), wanted.len(), "only saved in {seen:?}");

    // A destroyed freighter awaits its replacement.
    let ship = world.resource::<Haulers>().list[0].ship.unwrap();
    queue_escape_pod_ejection(&mut world, ship);
    run(&mut world, 2);
    assert_eq!(world.resource::<Haulers>().list[0].phase, HaulerPhase::Lost);
    check(&mut world, 600, "lost");

    // Away from the player.
    load_sector(&mut world, BLUE_SECTOR);
    for round in 0..3 {
        run(&mut world, 60 * 45);
        check(&mut world, 1800, &format!("away {round}"));
    }
}

/// Put the flown ship, at rest, into the catch field of the station `kind`.
fn fly_to(world: &mut World, kind: DockKind) {
    let station = stations_in(world, HOME_SECTOR)
        .into_iter()
        .find(|station| station.kind == kind)
        .expect("station");
    let terminal = kind.spec().terminal.expect("terminal");
    let front = terminal.at + Vec3::new(0.0, 25.0, terminal.field.z * 0.75);
    let player = world.resource::<TestSector>().player;
    world.get_mut::<Position>(player).expect("position").0 = station.world(front);
    world.get_mut::<Velocity>(player).expect("velocity").0 = Vec3::ZERO;
}

#[test]
fn an_order_of_the_player_is_saved_with_its_marked_container() {
    let mut world = world();
    let player = world.resource::<TestSector>().player;
    despawn_containers_of(&mut world, player);
    world.entity_mut(player).remove::<DockedTo>();
    let order = |world: &World| {
        world
            .resource::<OrderBook>()
            .orders
            .iter()
            .find(|order| order.state == OrderState::Ready)
            .cloned()
    };
    for _ in 0..600 {
        run(&mut world, 60);
        if order(&world).is_some() {
            break;
        }
    }
    let order = order(&world).expect("a ready order");
    let id = order.id;
    let now = |world: &World| world.resource::<OrderBook>().get(id).cloned();

    // The command waits in the queue.
    fly_to(&mut world, order.to);
    queue_command(
        &mut world,
        SimulationCommand::AcceptOrder {
            ship: player,
            order: id,
        },
    );
    check(&mut world, 120, "accept queued");
    assert!(matches!(
        now(&world).expect("order").state,
        OrderState::Assigned(Carrier::Player { .. })
    ));

    // The sender loads and hands the container out.
    fly_to(&mut world, order.from);
    for _ in 0..600 {
        if now(&world).expect("order").container.is_some() {
            break;
        }
        run(&mut world, 1);
    }
    let carried = now(&world).expect("order").container.expect("loaded");
    check(&mut world, 1800, "handed out");
    assert!(matches!(
        now(&world).expect("order").state,
        OrderState::Underway(Carrier::Player { .. })
    ));
    let link = |world: &mut World| {
        world
            .query::<&FreightContainer>()
            .iter(world)
            .find(|container| container.id == carried)
            .expect("container")
            .link
    };
    assert_eq!(link(&mut world), FreightLink::Mounted(player));

    // A return waits in the queue, too.
    queue_command(
        &mut world,
        SimulationCommand::ReturnOrder {
            ship: player,
            order: 0,
        },
    );
    check(&mut world, 120, "return queued");

    // Dropped at the receiver and booked there.
    fly_to(&mut world, order.to);
    queue_container_toggle(&mut world, player);
    run(&mut world, 30);
    check(&mut world, 5400, "dropped");
    assert!(now(&world).is_none(), "{:?}", now(&world));
}

#[test]
fn a_save_from_before_the_freighters_loads_without_them() {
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
    for table in [
        "flight_boards",
        "flight_orders",
        "flight_haulers",
        "flight_hauler_orders",
        "flight_hauler_moves",
        "flight_ships",
        "flight_traders",
    ] {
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
    assert!(loaded.get_resource::<OrderBook>().is_none());
    assert!(loaded.get_resource::<Haulers>().is_none());
}
