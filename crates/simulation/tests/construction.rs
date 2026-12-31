use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn sector(world: &World) -> u32 {
    world.resource::<TestSector>().id
}

fn player(world: &World) -> Entity {
    world.resource::<TestSector>().player
}

/// A test sector with a builder of `kind` and the player beside it.
fn builder_world(kind: DockKind) -> (World, Vec3) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let at = Vec3::new(0.0, 900.0, 0.0);
    let here = sector(&world);
    spawn_installation(&mut world, kind, here, at, 0.0);
    fit_sector_bounds(&mut world, here);
    let ship = player(&world);
    set_motion(
        &mut world,
        ship,
        at + Vec3::new(0.0, 150.0, 0.0),
        Vec3::ZERO,
    );
    (world, at)
}

fn command(world: &mut World, command: SimulationCommand) -> Result<CommandSuccess, CommandError> {
    world.resource_mut::<CommandQueue>().push(command);
    step(world);
    world
        .resource_mut::<CommandResults>()
        .items
        .remove(0)
        .result
}

fn order(
    world: &mut World,
    builder: DockKind,
    product: BuildProduct,
) -> Result<CommandSuccess, CommandError> {
    let ship = player(world);
    command(
        world,
        SimulationCommand::OrderBuild {
            ship,
            builder,
            product,
        },
    )
}

fn deliver(
    world: &mut World,
    builder: DockKind,
    slot: u8,
    source: MaterialSource,
) -> Result<CommandSuccess, CommandError> {
    let ship = player(world);
    command(
        world,
        SimulationCommand::DeliverBuildMaterial {
            ship,
            builder,
            slot,
            source,
        },
    )
}

fn cancel(world: &mut World, builder: DockKind, slot: u8) -> Result<CommandSuccess, CommandError> {
    let ship = player(world);
    command(
        world,
        SimulationCommand::CancelBuild {
            ship,
            builder,
            slot,
        },
    )
}

fn refused(error: ConstructionError) -> Result<CommandSuccess, CommandError> {
    Err(CommandError::Construction(error))
}

fn goods(quantities: [u32; 4]) -> CargoHold {
    let mut hold = CargoHold::unlimited();
    for (good, quantity) in BUILD_GOODS.into_iter().zip(quantities) {
        let class = CARGO_CLASSES.iter().find(|c| c.id == good).unwrap();
        if quantity > 0 {
            hold.add(class, quantity as f32).unwrap();
        }
    }
    hold
}

fn aboard(world: &mut World) -> [f32; 4] {
    let ship = player(world);
    let hold = cargo_aboard(world, ship).unwrap();
    BUILD_GOODS.map(|good| {
        let class = CARGO_CLASSES.iter().find(|c| c.id == good).unwrap();
        hold.quantity(class)
    })
}

fn stock(world: &mut World, builder: DockKind, quantities: [u32; 4]) {
    let key = TerminalStocks::key(sector(world), builder);
    world
        .get_resource_or_init::<TerminalStocks>()
        .stocks
        .insert(key, goods(quantities).stacks);
}

fn sites(world: &World) -> Vec<BuildSite> {
    world.resource::<Construction>().sites.clone()
}

/// Set the site to its last step of building and take that step.
fn finish(world: &mut World, index: usize) {
    let site = &mut world.resource_mut::<Construction>().sites[index];
    let BuildPhase::Building { .. } = site.phase else {
        panic!("not building: {:?}", site.phase);
    };
    site.phase = BuildPhase::Building {
        ticks: site.total_ticks() - 1,
    };
    step(world);
}

fn finished_events(world: &mut World) -> Vec<SimulationEvent> {
    world
        .resource_mut::<SimulationEvents>()
        .items
        .drain(..)
        .filter(|event| matches!(event, SimulationEvent::ConstructionFinished { .. }))
        .collect()
}

const SMALL: BuildProduct = BuildProduct::Ship(ShipClassId::Scout);
const LARGE: BuildProduct = BuildProduct::Ship(ShipClassId::Horst);

#[test]
fn the_shipyard_builds_a_ship_from_partial_deliveries() {
    let (mut world, at) = builder_world(DockKind::Shipyard);
    let builder = DockKind::Shipyard;
    assert_eq!(
        order(&mut world, builder, SMALL),
        Ok(CommandSuccess::BuildOrdered(1))
    );
    let site = sites(&world)[0];
    assert_eq!(site.phase, BuildPhase::Collecting);
    assert_eq!(site.position, at + builder.spec().docks[1].centre);
    let need = site.required();
    assert!(need.iter().all(|&n| n > 0));

    // Half from the terminal stock of the shipyard, the rest from the hold.
    let half = need.map(|n| n / 2);
    stock(&mut world, builder, half);
    assert_eq!(
        deliver(&mut world, builder, 1, MaterialSource::Stock),
        Ok(CommandSuccess::BuildMaterialDelivered { complete: false })
    );
    assert_eq!(sites(&world)[0].delivered, half);
    let key = TerminalStocks::key(sector(&world), builder);
    assert!(!world.resource::<TerminalStocks>().stocks.contains_key(&key));
    assert_eq!(
        deliver(&mut world, builder, 1, MaterialSource::Stock),
        refused(ConstructionError::NothingToDeliver)
    );

    // More aboard than missing: the rest stays.
    let ship = player(&world);
    world.entity_mut(ship).insert(goods(need));
    assert_eq!(
        deliver(&mut world, builder, 1, MaterialSource::Ship),
        Ok(CommandSuccess::BuildMaterialDelivered { complete: true })
    );
    let left: [f32; 4] = core::array::from_fn(|i| half[i] as f32);
    assert_eq!(aboard(&mut world), left);
    // The step of the delivery already built once.
    assert_eq!(sites(&world)[0].phase, BuildPhase::Building { ticks: 1 });
    assert_eq!(
        cancel(&mut world, builder, 1),
        refused(ConstructionError::NotCollecting)
    );

    finished_events(&mut world);
    finish(&mut world, 0);
    let site = sites(&world)[0];
    // Berth C is free: the beams take the ship out of its dock at once.
    assert_eq!(site.phase, BuildPhase::Towing { berth: 2, leg: 0 });
    assert_eq!(site.progress(), 1.0);
    assert_eq!(
        finished_events(&mut world),
        [SimulationEvent::ConstructionFinished {
            builder,
            sector: site.sector,
            slot: 1,
            product: SMALL,
        }]
    );
    // The finished ship keeps its dock until it has left it.
    step(&mut world);
    assert_eq!(sites(&world).len(), 1);
    assert_eq!(sites(&world)[0].slot, 1);
}

#[test]
fn building_takes_the_time_of_the_cost_table() {
    let (mut world, _) = builder_world(DockKind::Shipyard);
    order(&mut world, DockKind::Shipyard, SMALL).unwrap();
    let ship = player(&world);
    let need = sites(&world)[0].required();
    world.entity_mut(ship).insert(goods(need));
    deliver(&mut world, DockKind::Shipyard, 1, MaterialSource::Ship).unwrap();
    let total = sites(&world)[0].total_ticks();
    for _ in 0..total - 2 {
        step(&mut world);
    }
    assert_eq!(
        sites(&world)[0].phase,
        BuildPhase::Building { ticks: total - 1 }
    );
    step(&mut world);
    assert!(sites(&world)[0].finished_ship().is_some());
}

#[test]
fn large_ships_take_the_large_dock_and_full_docks_refuse() {
    let (mut world, _) = builder_world(DockKind::Shipyard);
    let builder = DockKind::Shipyard;
    for (product, slot) in [(LARGE, 0), (SMALL, 1), (SMALL, 2)] {
        assert_eq!(
            order(&mut world, builder, product),
            Ok(CommandSuccess::BuildOrdered(slot))
        );
    }
    for product in [LARGE, SMALL] {
        assert_eq!(
            order(&mut world, builder, product),
            refused(ConstructionError::SlotBusy)
        );
    }
    assert_eq!(sites(&world).len(), 3);
}

#[test]
fn refused_orders_change_nothing() {
    let (mut world, at) = builder_world(DockKind::Shipyard);
    let yard = DockKind::Shipyard;
    assert_eq!(
        order(&mut world, DockKind::Polier, SMALL),
        refused(ConstructionError::NoBuilder)
    );
    assert_eq!(
        order(
            &mut world,
            yard,
            BuildProduct::Station(DockKind::PlatformLight)
        ),
        refused(ConstructionError::CannotBuild)
    );
    assert_eq!(
        deliver(&mut world, yard, 1, MaterialSource::Ship),
        refused(ConstructionError::NoOrder)
    );
    let ship = player(&world);
    set_motion(&mut world, ship, at + Vec3::Y * 800.0, Vec3::ZERO);
    assert_eq!(
        order(&mut world, yard, SMALL),
        refused(ConstructionError::OutOfRange)
    );
    assert!(sites(&world).is_empty());
}

#[test]
fn cancelling_gives_the_goods_back_or_nothing() {
    let (mut world, _) = builder_world(DockKind::Shipyard);
    let yard = DockKind::Shipyard;
    order(&mut world, yard, SMALL).unwrap();
    stock(&mut world, yard, [1, 2, 0, 0]);
    deliver(&mut world, yard, 1, MaterialSource::Stock).unwrap();

    // One hull section needs 12, two structures 6.  Without its containers
    // the ship has only the room of the hull.
    let ship = player(&world);
    let containers = world
        .query_filtered::<Entity, With<FreightContainer>>()
        .iter(&world)
        .collect::<Vec<_>>();
    for container in containers {
        world.despawn(container);
    }
    let tight = CargoHold::new(15.0, f32::MAX);
    world.entity_mut(ship).insert(tight);
    assert_eq!(
        cancel_build(&mut world, ship, yard, 1),
        Err(ConstructionError::NoRoom)
    );
    assert_eq!(sites(&world)[0].delivered, [1, 2, 0, 0]);
    assert_eq!(aboard(&mut world), [0.0; 4]);

    world.entity_mut(ship).insert(CargoHold::unlimited());
    assert_eq!(
        cancel(&mut world, yard, 1),
        Ok(CommandSuccess::BuildCancelled)
    );
    assert_eq!(aboard(&mut world), [1.0, 2.0, 0.0, 0.0]);
    assert!(sites(&world).is_empty());
}

#[test]
fn the_polier_puts_up_a_station_that_can_be_docked_at() {
    let (mut world, at) = builder_world(DockKind::Polier);
    let polier = DockKind::Polier;
    let kind = DockKind::PlatformLight;
    let product = BuildProduct::Station(kind);
    assert_eq!(
        order(&mut world, polier, SMALL),
        refused(ConstructionError::CannotBuild)
    );
    assert_eq!(
        order(&mut world, polier, product),
        Ok(CommandSuccess::BuildOrdered(0))
    );
    let place = sites(&world)[0].position;
    // Ahead of the bow, clear of the builder.
    assert_eq!((place.x, place.y), (at.x, at.y));
    assert!(place.z < at.z - 100.0, "{place}");
    assert_eq!(
        order(&mut world, polier, product),
        refused(ConstructionError::SlotBusy)
    );

    let need = sites(&world)[0].required();
    stock(&mut world, polier, need);
    deliver(&mut world, polier, 0, MaterialSource::Stock).unwrap();
    finish(&mut world, 0);
    assert!(sites(&world).is_empty());
    let here = sector(&world);
    let station = stations_in(&mut world, here)
        .into_iter()
        .find(|station| station.kind == kind)
        .expect("the platform stands");
    assert_eq!(station.position, place);
    let docks = world.get::<Docks>(player(&world)).expect("docks");
    assert!(
        docks
            .sites
            .iter()
            .any(|site| site.kind == kind && site.sector == here && site.position == place)
    );

    // It has a terminal: no second one in this sector.
    assert_eq!(
        order(&mut world, polier, product),
        refused(ConstructionError::AlreadyExists)
    );
    // Satellites have none; each takes a place of its own.
    let beacon = BuildProduct::Station(DockKind::SatelliteBeacon);
    let mut places = Vec::new();
    for _ in 0..2 {
        order(&mut world, polier, beacon).unwrap();
        let need = sites(&world)[0].required();
        stock(&mut world, polier, need);
        deliver(&mut world, polier, 0, MaterialSource::Stock).unwrap();
        places.push(sites(&world)[0].position);
        finish(&mut world, 0);
    }
    assert!(places[0].distance(places[1]) > 40.0, "{places:?}");
}

#[test]
fn the_amboss_builds_small_ships_and_platforms() {
    let (mut world, at) = builder_world(DockKind::Amboss);
    let amboss = DockKind::Amboss;
    assert_eq!(
        order(&mut world, amboss, LARGE),
        refused(ConstructionError::CannotBuild)
    );
    assert_eq!(
        order(
            &mut world,
            amboss,
            BuildProduct::Station(DockKind::Refinery)
        ),
        refused(ConstructionError::CannotBuild)
    );

    // A ship in the deck bay is in the way.
    let ship = player(&world);
    let mut site = DockSite::new(amboss, sector(&world), at);
    site.phase = DockPhase::Docked;
    let docks = world.get::<Docks>(ship).cloned();
    world.entity_mut(ship).insert(Docks { sites: vec![site] });
    let order_small = |world: &mut World| order_build(world, ship, amboss, SMALL);
    assert_eq!(order_small(&mut world), Err(ConstructionError::BayOccupied));
    match docks {
        Some(docks) => world.entity_mut(ship).insert(docks),
        None => world.entity_mut(ship).remove::<Docks>(),
    };
    assert_eq!(order_small(&mut world), Ok(0));
}

#[test]
fn a_bay_that_builds_refuses_docking() {
    let (mut world, at) = builder_world(DockKind::Amboss);
    let ship = player(&world);
    let here = sector(&world);
    world.entity_mut(ship).insert(Docks {
        sites: vec![DockSite::new(DockKind::Amboss, here, at)],
    });
    order_build(&mut world, ship, DockKind::Amboss, SMALL).unwrap();
    // The test ship's class has no berth there, the scout's has.
    world.get_mut::<ShipState>(ship).unwrap().class = &SCOUT_SHIP_CLASS;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    assert_eq!(
        world.get::<Docks>(ship).unwrap().sites[0].phase,
        DockPhase::Free
    );
    assert!(
        world
            .resource::<SimulationEvents>()
            .items
            .contains(&SimulationEvent::DockingRefusedConstruction { ship })
    );
}

#[test]
fn building_goes_on_in_sectors_the_player_is_not_in() {
    let (mut world, _) = builder_world(DockKind::Polier);
    let kind = DockKind::SatelliteRelay;
    let away = sector(&world) + 1;
    let mut site = BuildSite {
        builder: DockKind::Polier,
        sector: away,
        builder_position: Vec3::ZERO,
        slot: 0,
        product: BuildProduct::Station(kind),
        delivered: [0; 4],
        phase: BuildPhase::Collecting,
        position: Vec3::new(0.0, 0.0, -300.0),
        yaw: 0.0,
    };
    site.delivered = site.required();
    site.phase = BuildPhase::Building {
        ticks: site.total_ticks() - 2,
    };
    world.resource_mut::<Construction>().insert(site);
    step(&mut world);
    assert_eq!(sites(&world).len(), 1);
    step(&mut world);
    assert!(sites(&world).is_empty());
    assert_eq!(stations_in(&mut world, away)[0].kind, kind);
    let docks = world.get::<Docks>(player(&world)).expect("docks");
    assert!(docks.sites.iter().any(|site| site.sector == away));
}
