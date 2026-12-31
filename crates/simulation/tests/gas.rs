use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const REFINERY_AT: Vec3 = Vec3::new(811.0, 0.0, -1_262.0);
const CHEMISTRY_AT: Vec3 = Vec3::new(1_352.0, 0.0, -1_861.0);
const CONSUMERS: [(DockKind, Vec3); 2] = [
    (DockKind::Refinery, REFINERY_AT),
    (DockKind::Chemistry, CHEMISTRY_AT),
];

/// A test sector with the clouds of the game and the two stations which take
/// gas.
fn gas_world() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    world.insert_resource(GasClouds::game());
    world.init_resource::<TerminalStocks>();
    for (kind, at) in CONSUMERS {
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * 60 {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
    }
}

fn gas() -> &'static CargoClassDefinition {
    good_class(GAS_GOOD).unwrap()
}

fn stock(world: &World, kind: DockKind) -> u32 {
    world
        .resource::<TerminalStocks>()
        .units(HOME_SECTOR, kind, gas())
}

fn set_stock(world: &mut World, kind: DockKind, units: u32) {
    let mut stocks = world.resource_mut::<TerminalStocks>();
    stocks.take(HOME_SECTOR, kind, gas(), u32::MAX);
    stocks.put(HOME_SECTOR, kind, gas(), units);
}

fn cloud(world: &World, sector: u32, id: u32) -> GasCloud {
    *world.resource::<GasClouds>().cloud(sector, id).unwrap()
}

fn set_cloud(world: &mut World, units: u32, seconds_per_unit: u32) {
    for cloud in &mut world.resource_mut::<GasClouds>().clouds {
        cloud.units = units.min(cloud.capacity);
        cloud.seconds_per_unit = seconds_per_unit;
    }
}

fn aboard(world: &mut World, ship: Entity) -> u32 {
    cargo_aboard(world, ship).unwrap().quantity(gas()) as u32
}

/// Gas aboard every NPC collector, in the loaded sector or stored.
fn collectors_aboard(world: &mut World) -> u32 {
    let npcs = world.resource::<TestSector>().npcs.clone();
    let mut sum = 0;
    for npc in npcs {
        if world.get::<NpcMiner>(npc).is_some() {
            sum += aboard(world, npc);
        }
    }
    for sector in world.resource::<SectorStore>().sectors.values() {
        for npc in sector.npcs.iter().filter(|npc| npc.miner.is_some()) {
            sum += npc.cargo_aboard().quantity(gas()) as u32;
        }
    }
    sum
}

#[test]
fn a_cloud_empties_and_regains_one_unit_at_a_time_up_to_its_capacity() {
    let mut world = gas_world();
    let full = cloud(&world, HOME_SECTOR, HOME_CLOUD);
    assert_eq!(
        (full.units, full.capacity, full.seconds_per_unit),
        (1_200, 1_200, 5)
    );
    run(&mut world, 10);
    assert_eq!(cloud(&world, HOME_SECTOR, HOME_CLOUD).units, 1_200);

    set_cloud(&mut world, 0, 5);
    run(&mut world, 60);
    assert_eq!(cloud(&world, HOME_SECTOR, HOME_CLOUD).units, 12);
    // The cloud of a sector which is not loaded regains as well.
    assert_eq!(cloud(&world, AMBER_SECTOR, AMBER_CLOUD).units, 12);
}

#[test]
fn the_clouds_lie_within_the_bounds_of_their_sector() {
    for cloud in GasClouds::game().clouds {
        let bounds = sector_bounds_half_extents(cloud.sector);
        let reach = cloud.position.abs() + Vec3::splat(cloud.radius);
        assert!(reach.cmple(bounds).all(), "{cloud:?}");
    }
}

#[test]
fn collectors_fill_up_deliver_and_return_here_and_away() {
    for away in [false, true] {
        let mut world = gas_world();
        // Nothing grows back: what leaves the cloud can be counted.
        set_cloud(&mut world, 1_200, u32::MAX);
        let collectors = spawn_gas_collectors(&mut world);
        for collector in collectors {
            assert_eq!(aboard(&mut world, collector), 0);
        }
        if away {
            load_sector(&mut world, BLUE_SECTOR);
        }
        // The slower one needs 375 s for its load.
        run(&mut world, 600);
        for (kind, _) in CONSUMERS {
            assert!(stock(&world, kind) > 0, "away {away}: {kind:?}");
        }
        let taken = 1_200 - cloud(&world, HOME_SECTOR, HOME_CLOUD).units;
        let delivered: u32 = CONSUMERS.iter().map(|&(kind, _)| stock(&world, kind)).sum();
        assert!(delivered >= 30, "away {away}: {delivered}");
        assert_eq!(
            delivered + collectors_aboard(&mut world),
            taken,
            "away {away}"
        );
    }
}

#[test]
fn a_change_of_sector_in_the_middle_of_a_trip_loses_nothing() {
    let mut world = gas_world();
    set_cloud(&mut world, 1_200, u32::MAX);
    spawn_gas_collectors(&mut world);
    for (round, sector) in (0..8).zip([BLUE_SECTOR, HOME_SECTOR].into_iter().cycle()) {
        run(&mut world, 97);
        load_sector(&mut world, sector);
        let taken = 1_200 - cloud(&world, HOME_SECTOR, HOME_CLOUD).units;
        let delivered: u32 = CONSUMERS.iter().map(|&(kind, _)| stock(&world, kind)).sum();
        assert_eq!(
            delivered + collectors_aboard(&mut world),
            taken,
            "round {round}"
        );
    }
    assert!(stock(&world, DockKind::Chemistry) > 0);
}

#[test]
fn full_collectors_wait_at_the_cloud_while_the_stations_have_enough() {
    let mut world = gas_world();
    for (kind, _) in CONSUMERS {
        let target = stock_rule(kind, GAS_GOOD).unwrap().target;
        set_stock(&mut world, kind, target);
    }
    let collectors = spawn_gas_collectors(&mut world);
    run(&mut world, 600);
    for collector in collectors {
        let miner = *world.get::<NpcMiner>(collector).unwrap();
        assert_eq!(miner.phase, MiningPhase::Mining);
        assert_eq!(aboard(&mut world, collector), 30);
        let at = world.get::<Position>(collector).unwrap().0;
        assert!(cloud(&world, HOME_SECTOR, HOME_CLOUD).holds(at));
    }
    // Both went to work: 60 units less, plus what grew back.
    assert_eq!(cloud(&world, HOME_SECTOR, HOME_CLOUD).units, 1_200);

    set_stock(&mut world, DockKind::Refinery, 0);
    run(&mut world, 60);
    assert_eq!(stock(&world, DockKind::Refinery), 60);
}

/// The collectors alone cover the need of the reference sector (502 an hour,
/// `docs/trade-concept.md` §5.5), without any inflow, here and away.
#[test]
fn the_collectors_supply_a_reference_hour() {
    for away in [false, true] {
        let mut world = gas_world();
        // The start stock of the economy: an hour of its need.
        set_stock(&mut world, DockKind::Refinery, 150);
        set_stock(&mut world, DockKind::Chemistry, 320);
        spawn_gas_collectors(&mut world);
        if away {
            load_sector(&mut world, BLUE_SECTOR);
        }
        let due = |second: u32, rate: u32| second * rate / 3600 - (second - 1) * rate / 3600;
        let mut lowest = u32::MAX;
        for second in 1..=3600 {
            run(&mut world, 1);
            for (kind, rate) in [(DockKind::Refinery, 167), (DockKind::Chemistry, 335)] {
                let wanted = due(second, rate);
                let taken =
                    world
                        .resource_mut::<TerminalStocks>()
                        .take(HOME_SECTOR, kind, gas(), wanted);
                assert_eq!(taken, wanted, "away {away}: {kind:?} ran dry at {second}");
                lowest = lowest.min(stock(&world, kind));
            }
        }
        assert!(lowest > 0, "away {away}");
        assert!(
            cloud(&world, HOME_SECTOR, HOME_CLOUD).units > 0,
            "away {away}"
        );
    }
}

#[test]
fn gas_flows_in_only_below_an_hour() {
    let kind = DockKind::Chemistry;
    let rule = *stock_rule(kind, GAS_GOOD).unwrap();
    let mut world = World::new();
    world.insert_resource(Industry::without_start_stock());
    world.init_resource::<TerminalStocks>();
    spawn_installation(&mut world, kind, HOME_SECTOR, Vec3::ZERO, 0.0);
    // No line has water, so nothing takes gas.
    set_stock(&mut world, kind, rule.reorder);
    for _ in 0..600 {
        advance_industry_second(&mut world);
    }
    assert_eq!(stock(&world, kind), rule.reorder);

    set_stock(&mut world, kind, 0);
    for _ in 0..7200 {
        advance_industry_second(&mut world);
    }
    let have = stock(&world, kind);
    assert!(have >= rule.reorder && have <= rule.reorder + 1, "{have}");
}

/// The player ship as a Pelikan, in the middle of the home cloud.
fn player_world() -> (World, Entity) {
    let mut world = gas_world();
    let player = world.resource::<TestSector>().player;
    initialize_ship_runtime(&mut world, player, ship_class_by_id(ShipClassId::Pelikan));
    set_motion(&mut world, player, HOME_CLOUD_POSITION, Vec3::ZERO);
    set_cloud(&mut world, 1_200, u32::MAX);
    (world, player)
}

#[test]
fn the_player_scoops_until_the_tanks_are_full_and_unloads_at_a_terminal() {
    let (mut world, ship) = player_world();
    assert_eq!(gas_scoop_refusal(&mut world, ship), None);
    queue_gas_request(&mut world, ship, GasRequest::Start);
    run(&mut world, 100);
    // 0.12 units a second.
    assert!((11..=12).contains(&aboard(&mut world, ship)));
    run(&mut world, 200);
    assert_eq!(aboard(&mut world, ship), 30);
    assert!(world.get::<GasScoop>(ship).is_none());
    assert_eq!(cloud(&world, HOME_SECTOR, HOME_CLOUD).units, 1_170);
    assert_eq!(
        gas_scoop_refusal(&mut world, ship),
        Some(GasError::TanksFull)
    );
    assert_eq!(unload_gas(&mut world, ship), Err(GasError::NoStation));

    let station = stations_in(&mut world, HOME_SECTOR)
        .into_iter()
        .find(|station| station.kind == DockKind::Refinery)
        .unwrap();
    set_motion(&mut world, ship, delivery_place(&station), Vec3::ZERO);
    let target = stock_rule(DockKind::Refinery, GAS_GOOD).unwrap().target;
    set_stock(&mut world, DockKind::Refinery, target);
    assert_eq!(unload_gas(&mut world, ship), Err(GasError::StationFull));
    set_stock(&mut world, DockKind::Refinery, target - 10);
    assert_eq!(unload_gas(&mut world, ship), Ok((DockKind::Refinery, 10)));
    assert_eq!(aboard(&mut world, ship), 20);
    set_stock(&mut world, DockKind::Refinery, 0);
    queue_gas_request(&mut world, ship, GasRequest::Unload);
    run(&mut world, 1);
    assert_eq!(stock(&world, DockKind::Refinery), 20);
    assert_eq!(aboard(&mut world, ship), 0);
    assert_eq!(unload_gas(&mut world, ship), Err(GasError::NoGasAboard));
}

#[test]
fn the_scoop_stops_outside_the_cloud_on_request_and_takes_no_more_than_there_is() {
    let (mut world, ship) = player_world();
    set_cloud(&mut world, 3, u32::MAX);
    queue_gas_request(&mut world, ship, GasRequest::Start);
    run(&mut world, 60);
    assert_eq!(aboard(&mut world, ship), 3);
    // It waits in the empty cloud.
    assert!(world.get::<GasScoop>(ship).is_some());
    queue_gas_request(&mut world, ship, GasRequest::Stop);
    run(&mut world, 1);
    assert!(world.get::<GasScoop>(ship).is_none());

    set_cloud(&mut world, 1_200, u32::MAX);
    queue_gas_request(&mut world, ship, GasRequest::Start);
    run(&mut world, 1);
    set_motion(&mut world, ship, Vec3::ZERO, Vec3::ZERO);
    run(&mut world, 1);
    assert!(world.get::<GasScoop>(ship).is_none());
    assert_eq!(
        gas_scoop_refusal(&mut world, ship),
        Some(GasError::NotInCloud)
    );
    queue_gas_request(&mut world, ship, GasRequest::Start);
    run(&mut world, 60);
    assert_eq!(aboard(&mut world, ship), 3);
}

#[test]
fn only_gas_collectors_of_the_player_scoop() {
    let mut world = gas_world();
    let player = world.resource::<TestSector>().player;
    set_motion(&mut world, player, HOME_CLOUD_POSITION, Vec3::ZERO);
    assert_eq!(
        gas_scoop_refusal(&mut world, player),
        Some(GasError::NoScoop)
    );
    let [npc, _] = spawn_gas_collectors(&mut world);
    assert_eq!(
        gas_scoop_refusal(&mut world, npc),
        Some(GasError::NotOwnShip)
    );

    // A Libelle of the player, beside the flown ship.
    let libelle = ship_class_by_id(ShipClassId::Libelle);
    let own = spawn_ship_with_class(&mut world, libelle, AMBER_CLOUD_POSITION);
    assert_eq!(
        gas_scoop_refusal(&mut world, own),
        Some(GasError::NotInCloud)
    );
    set_motion(&mut world, own, HOME_CLOUD_POSITION, Vec3::ZERO);
    queue_gas_request(&mut world, own, GasRequest::Start);
    run(&mut world, 100);
    assert!((7..=8).contains(&aboard(&mut world, own)));
}

#[test]
fn a_collector_without_a_standing_station_keeps_its_load() {
    let mut world = gas_world();
    for station in stations_in(&mut world, HOME_SECTOR) {
        world.get_mut::<StationHull>(station.entity).unwrap().hull = 0.0;
    }
    let collectors = spawn_gas_collectors(&mut world);
    run(&mut world, 600);
    for collector in collectors {
        assert_eq!(aboard(&mut world, collector), 30);
        assert_eq!(
            world.get::<NpcMiner>(collector).unwrap().phase,
            MiningPhase::Mining
        );
    }
}

#[test]
fn a_new_game_has_clouds_and_a_test_sector_none() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    assert_eq!(world.resource::<GasClouds>(), &GasClouds::game());
    spawn_test_sector(&mut world);
    assert!(world.get_resource::<GasClouds>().is_none());
}

#[test]
fn the_same_start_gives_the_same_state() {
    let result = || {
        let mut world = gas_world();
        let collectors = spawn_gas_collectors(&mut world);
        run(&mut world, 700);
        let places = collectors.map(|ship| world.get::<Position>(ship).unwrap().0);
        (
            world.resource::<GasClouds>().clone(),
            world.resource::<TerminalStocks>().clone(),
            places,
        )
    };
    assert_eq!(result(), result());
}

/// The home sector as the game sets it up (`crates/game/src/screens.rs`): both
/// collectors find their way past all its stations to a terminal and back.
#[test]
fn collectors_find_their_way_through_the_crowded_home_sector() {
    use DockKind as K;
    let ring = |kinds: &[DockKind], radius: f32, turn: f32| {
        kinds
            .iter()
            .enumerate()
            .map(|(index, &kind)| {
                let angle = core::f32::consts::TAU * (index as f32 + turn) / kinds.len() as f32;
                (kind, Vec3::new(angle.sin(), 0.0, -angle.cos()) * radius)
            })
            .collect::<Vec<_>>()
    };
    let inner = [
        K::Trade,
        K::Refinery,
        K::Exchange,
        K::Industry,
        K::Depot,
        K::Habitat,
        K::Guard,
        K::Headquarters,
        K::Research,
        K::Farm,
        K::Outfitter,
    ];
    let outer = [
        K::Chemistry,
        K::Electronics,
        K::Arsenal,
        K::Manufactory,
        K::Shipyard,
    ];
    let mut places = ring(&inner, 1_500.0, 0.0);
    places.extend(ring(&outer, 2_300.0, 0.5));
    places.extend([
        (K::Salvage, Vec3::new(-760.0, 0.0, 140.0)),
        (K::SectorHq, Vec3::new(0.0, 0.0, 850.0)),
        (K::PlatformLight, Vec3::new(-700.0, 0.0, 520.0)),
        (K::PlatformMedium, Vec3::new(700.0, 0.0, 520.0)),
        (K::PlatformHeavy, Vec3::new(750.0, 0.0, -450.0)),
        (K::SatelliteRelay, Vec3::new(-250.0, 130.0, -600.0)),
        (K::SatelliteSurvey, Vec3::new(250.0, 110.0, -700.0)),
        (K::SatelliteBeacon, Vec3::new(-420.0, 80.0, 420.0)),
        (K::SatelliteBeacon, Vec3::new(0.0, 80.0, 420.0)),
        (K::SatelliteBeacon, Vec3::new(420.0, 80.0, 420.0)),
    ]);
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    for (kind, at) in places {
        spawn_dock(&mut world, player, kind, at);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.init_resource::<TerminalStocks>();
    let collectors = spawn_gas_collectors(&mut world);
    let mut deliveries = [0; 2];
    let mut before = [MiningPhase::GoToAsteroid; 2];
    for _ in 0..1_500 {
        run(&mut world, 1);
        for (index, collector) in collectors.into_iter().enumerate() {
            let phase = world.get::<NpcMiner>(collector).unwrap().phase;
            if before[index] == MiningPhase::GoToSellStation && phase != before[index] {
                deliveries[index] += 1;
            }
            before[index] = phase;
        }
    }
    // A trip takes at most 375 s of suction and the way.
    assert!(deliveries[0] >= 4 && deliveries[1] >= 2, "{deliveries:?}");
}
