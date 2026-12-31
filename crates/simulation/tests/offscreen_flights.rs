//! Flights in sectors which are not loaded keep to the bounds of their own
//! sector, not to those of the loaded one.  The player stays in the home
//! sector with its default bounds; a station far out widens the blue sector.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const STATION: Vec3 = Vec3::new(2000.0, 0.0, 0.0);
/// Inside the blue sector, far outside the loaded one.
const FAR: Vec3 = Vec3::new(1400.0, 0.0, 0.0);

/// The player in the home sector, one plain NPC left in the blue one.
fn split_world() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    spawn_installation(&mut world, DockKind::Trade, BLUE_SECTOR, STATION, 0.0);
    spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, Vec3::ZERO);
    assert!(transition_to_sector(&mut world, HOME_SECTOR));
    assert!(world.resource::<SectorBounds>().half_extents.x < FAR.x);
    world
}

fn stored(world: &mut World, edit: impl FnOnce(&mut StoredSectorState)) {
    let mut store = world.resource_mut::<SectorStore>();
    edit(store.sectors.get_mut(&BLUE_SECTOR).unwrap());
}

fn npc(world: &World) -> &StoredNpc {
    &world.resource::<SectorStore>().sectors[&BLUE_SECTOR].npcs[0]
}

/// Step until `done`, at most for `seconds`.
fn until(world: &mut World, seconds: u32, mut done: impl FnMut(&World) -> bool) -> bool {
    (0..seconds * 60).any(|_| {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
        done(world)
    })
}

#[test]
fn a_trader_arrives_at_its_station() {
    let mut world = split_world();
    stored(&mut world, |sector| {
        sector.stations.truncate(1);
        sector.stations[0].position = FAR;
        sector.npcs[0].trader = Some(NpcTrader {
            home_sector: BLUE_SECTOR,
            sell_sector: HOME_SECTOR,
            ..NpcTrader::default_ore_trader()
        });
    });
    let there = until(&mut world, 60, |world| {
        npc(world).position.distance(FAR) <= 25.0
    });
    assert!(there, "{}", npc(&world).position);
}

#[test]
fn a_roaming_patrol_reaches_its_waypoint() {
    let mut world = split_world();
    stored(&mut world, |sector| {
        let ship = &mut sector.npcs[0];
        ship.random_nav = Some(NpcRandomNav::new(7, false));
        ship.npc.waypoints = [FAR, FAR];
    });
    let there = until(&mut world, 120, |world| {
        npc(world).position.distance(FAR) <= npc(world).npc.arrival_radius
    });
    assert!(there, "{}", npc(&world).position);
}

#[test]
fn a_drifting_patrol_passes_the_bounds_of_the_loaded_sector() {
    let mut world = split_world();
    stored(&mut world, |sector| {
        sector.npcs[0].position = Vec3::new(590.0, 0.0, 0.0);
        sector.npcs[0].velocity = Vec3::new(200.0, 0.0, 0.0);
    });
    let there = until(&mut world, 120, |world| npc(world).position.x >= FAR.x);
    assert!(there, "{}", npc(&world).position);
}

#[test]
fn a_miner_arrives_at_its_asteroid() {
    let mut world = split_world();
    stored(&mut world, |sector| {
        sector.asteroids.push(StoredAsteroid {
            id: 9,
            position: FAR,
            radius: DEFAULT_ASTEROID_RADIUS,
            ore_remaining: DEFAULT_ASTEROID_ORE,
            ore_max: DEFAULT_ASTEROID_ORE,
        });
        sector.npcs[0].miner = Some(NpcMiner {
            home_sector: BLUE_SECTOR,
            asteroid_id: 9,
            ..NpcMiner::default_ore_miner()
        });
    });
    let there = until(&mut world, 120, |world| {
        npc(world).miner.unwrap().phase == MiningPhase::Mining
    });
    assert!(there, "{}", npc(&world).position);
    assert!(npc(&world).position.distance(FAR) < 200.0);
}

#[test]
fn a_gas_collector_arrives_at_its_cloud() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    world.insert_resource(GasClouds::game());
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    spawn_installation(&mut world, DockKind::Trade, BLUE_SECTOR, STATION, 0.0);
    let mut gas = world.resource_mut::<GasClouds>();
    let cloud = GasCloud {
        sector: BLUE_SECTOR,
        id: 9,
        position: FAR,
        ..gas.clouds[0]
    };
    gas.clouds.push(cloud);
    let class = ship_class_by_id(ShipClassId::Pelikan);
    spawn_gas_collector(&mut world, class, Vec3::ZERO, 9);
    assert!(transition_to_sector(&mut world, HOME_SECTOR));
    let collector = |world: &World| {
        world.resource::<SectorStore>().sectors[&BLUE_SECTOR]
            .npcs
            .iter()
            .find(|npc| npc.miner.is_some_and(|miner| miner.asteroid_id == 9))
            .map(|npc| (npc.position, npc.miner.unwrap().phase))
            .unwrap()
    };
    let there = until(&mut world, 180, |world| {
        collector(world).1 == MiningPhase::Mining
    });
    assert!(there, "{}", collector(&world).0);
    assert!(collector(&world).0.distance(FAR) <= cloud.radius);
}

#[test]
fn a_freighter_arrives_beside_its_station() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    spawn_installation(&mut world, DockKind::Trade, HOME_SECTOR, STATION, 0.0);
    world.insert_resource(OrderBook::default());
    add_freighter(&mut world, HOME_SECTOR, ShipClassId::Kogge);
    let ship = world.resource::<Haulers>().list[0].ship.unwrap();
    let place = world.get::<Position>(ship).unwrap().0;
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    assert!(world.resource::<SectorBounds>().half_extents.x < place.x);
    world.get_mut::<Position>(ship).unwrap().0 = Vec3::ZERO;
    let there = until(&mut world, 60, |world| {
        world.get::<Position>(ship).unwrap().0.distance(place) < 1.0
    });
    assert!(there, "{}", world.get::<Position>(ship).unwrap().0);
}

#[test]
fn a_ship_under_orders_arrives() {
    let mut world = split_world();
    let ship = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, Vec3::ZERO);
    let order = FleetOrder::FlyTo {
        sector: BLUE_SECTOR,
        point: FAR,
    };
    issue_order(&mut world, ship, order, OrderMode::Replace).unwrap();
    let there = until(&mut world, 120, |world| {
        stored_orders(world)
            .iter()
            .any(|(sector, _, orders)| *sector == BLUE_SECTOR && orders.tasks.is_empty())
    });
    assert!(there);
    let (sector, place, _) = stored_orders(&world)[0];
    let position = world.resource::<SectorStore>().sectors[&sector].npcs[place].position;
    assert!(position.distance(FAR) < 8.0, "{position}");
}
