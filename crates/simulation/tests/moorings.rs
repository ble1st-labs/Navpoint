//! Taking over finished ships, boarding and the ships left behind.

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const YARD: DockKind = DockKind::Shipyard;
const AT: Vec3 = Vec3::new(0.0, 900.0, 0.0);
const SPERBER: ShipClassId = ShipClassId::Sperber;

fn player(world: &World) -> Entity {
    world.resource::<TestSector>().player
}

/// A test sector with a builder of `kind` and the player, a Holk, above it.
fn builder_world(kind: DockKind) -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ship = player(&world);
    initialize_ship_runtime(&mut world, ship, &HAULER_SHIP_CLASS);
    spawn_dock(&mut world, ship, kind, AT);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    set_motion(&mut world, ship, AT + Vec3::Y * 200.0, Vec3::ZERO);
    world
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

fn take(world: &mut World, builder: DockKind, slot: u8) -> Result<CommandSuccess, CommandError> {
    let ship = player(world);
    command(
        world,
        SimulationCommand::TakeOverShip {
            ship,
            builder,
            slot,
        },
    )
}

fn refused(error: ShipChangeError) -> Result<CommandSuccess, CommandError> {
    Err(CommandError::ShipChange(error))
}

/// A finished ship in dock `slot` of the builder at [`AT`].
fn finished(world: &mut World, builder: DockKind, class: ShipClassId, slot: u8) {
    let spec = builder.spec();
    let mut site = BuildSite {
        builder,
        sector: world.resource::<TestSector>().id,
        builder_position: AT,
        slot,
        product: BuildProduct::Ship(class),
        delivered: [0; 4],
        phase: BuildPhase::Holding,
        position: AT + spec.docks[usize::from(slot)].centre,
        yaw: 0.0,
    };
    site.delivered = site.required();
    world.get_resource_or_init::<Construction>().insert(site);
}

fn moored(world: &mut World) -> Vec<Entity> {
    world
        .query_filtered::<Entity, With<Moored>>()
        .iter(world)
        .collect()
}

#[test]
fn an_ordered_ship_is_built_brought_to_a_berth_and_taken_over() {
    let mut world = builder_world(YARD);
    let old = player(&world);
    let mut stock = CargoHold::unlimited();
    for good in BUILD_GOODS {
        let class = CARGO_CLASSES.iter().find(|c| c.id == good).unwrap();
        stock.add(class, 100.0).unwrap();
    }
    world
        .get_resource_or_init::<TerminalStocks>()
        .stocks
        .insert(TerminalStocks::key(HOME_SECTOR, YARD), stock.stacks);
    let modules = world.get::<ModuleInventory>(old).unwrap().clone();
    let docks = world.get::<Docks>(old).unwrap().sites.len();

    let product = BuildProduct::Ship(SPERBER);
    assert_eq!(
        command(
            &mut world,
            SimulationCommand::OrderBuild {
                ship: old,
                builder: YARD,
                product,
            },
        ),
        Ok(CommandSuccess::BuildOrdered(1))
    );
    assert_eq!(
        take(&mut world, YARD, 1),
        refused(ShipChangeError::NothingFinished)
    );
    command(
        &mut world,
        SimulationCommand::DeliverBuildMaterial {
            ship: old,
            builder: YARD,
            slot: 1,
            source: MaterialSource::Stock,
        },
    )
    .unwrap();
    let mut slot = None;
    for _ in 0..60 * 200 {
        step(&mut world);
        let site = world.resource::<Construction>().sites[0];
        match site.phase {
            BuildPhase::Towing { .. } => {
                let ship = player(&world);
                assert_eq!(
                    take(&mut world, YARD, site.slot),
                    refused(ShipChangeError::Moving)
                );
                assert_eq!(player(&world), ship);
            }
            BuildPhase::Parked { .. } => {
                slot = Some(site.slot);
                break;
            }
            _ => {}
        }
    }
    let slot = slot.expect("the ship reaches its berth");
    let parked = world.resource::<Construction>().sites[0];
    let here = position(&world, old);
    world.resource_mut::<SimulationEvents>().items.clear();

    let Ok(CommandSuccess::ShipChanged(new)) = take(&mut world, YARD, slot) else {
        panic!("not taken over");
    };
    assert_eq!(player(&world), new);
    assert_eq!(world.get::<ShipState>(new).unwrap().class.id, SPERBER);
    assert!(world.get::<PlayerShip>(new).is_some());
    assert!(position(&world, new).distance(parked.model_origin()) < 1.0);
    assert!(world.resource::<Construction>().sites.is_empty());
    assert!(
        world
            .resource::<SimulationEvents>()
            .items
            .contains(&SimulationEvent::ShipChanged { from: old, to: new })
    );
    // The docks the pilot knows come along.
    assert_eq!(world.get::<Docks>(new).unwrap().sites.len(), docks);
    assert!(world.get::<Docks>(old).is_none());

    // The old ship stays where it was, with all it carries, and is inert.
    assert_eq!(moored(&mut world), [old]);
    assert!(world.get::<PlayerShip>(old).is_none());
    let left = world.get::<ModuleInventory>(old).unwrap();
    assert_eq!(left.modules, modules.modules);
    assert_eq!(left.stowed_modules, modules.stowed_modules);
    assert_eq!(turret_mode(&world, old), TurretMode::Off);
    assert!(!containers_of(&mut world, old).is_empty());
    assert!(world.resource::<SectorRegistry>().ships.contains(&old));
    world.resource_mut::<ControlInput>().throttle = 1.0;
    for _ in 0..120 {
        step(&mut world);
    }
    assert_eq!(position(&world, old), here);
    assert!(position(&world, new).distance(parked.model_origin()) > 10.0);
}

#[test]
fn a_ship_taken_in_its_dock_flies_out_backwards() {
    let mut world = builder_world(YARD);
    finished(&mut world, YARD, SPERBER, 1);
    let Ok(CommandSuccess::ShipChanged(new)) = take(&mut world, YARD, 1) else {
        panic!("not taken over");
    };
    let start = position(&world, new);
    let dock = &YARD.spec().docks[1];
    assert!(start.distance(AT + dock.centre) < 10.0);
    // Held brake at a standstill reverses on the thrusters.
    world.resource_mut::<ControlInput>().throttle = -1.0;
    for _ in 0..60 * 30 {
        step(&mut world);
    }
    let end = position(&world, new);
    assert!(end.z - start.z > 200.0, "{start} -> {end}");
    assert!((end - start).truncate().length() < 0.5, "{start} -> {end}");
}

#[test]
fn a_ship_from_the_deck_bay_comes_out_above_the_amboss() {
    let mut world = builder_world(DockKind::Amboss);
    finished(&mut world, DockKind::Amboss, SPERBER, 0);
    let Ok(CommandSuccess::ShipChanged(new)) = take(&mut world, DockKind::Amboss, 0) else {
        panic!("not taken over");
    };
    let exit = AT + DockKind::Amboss.spec().docks[0].exit;
    assert!(position(&world, new).distance(exit) < 1.0);
    step(&mut world);
    assert!(position(&world, new).distance(exit) < 1.0);
}

#[test]
fn a_ship_is_only_taken_over_from_a_free_ship_in_range() {
    let mut world = builder_world(YARD);
    let ship = player(&world);
    finished(&mut world, YARD, SPERBER, 1);
    set_motion(&mut world, ship, AT + Vec3::Y * 900.0, Vec3::ZERO);
    assert_eq!(
        take(&mut world, YARD, 1),
        refused(ShipChangeError::Builder(ConstructionError::OutOfRange))
    );
    set_motion(&mut world, ship, AT + Vec3::Y * 200.0, Vec3::ZERO);
    assert_eq!(
        take(&mut world, DockKind::Amboss, 0),
        refused(ShipChangeError::Builder(ConstructionError::NoBuilder))
    );
    let station = world.resource::<TestSector>().stations[0];
    world.entity_mut(ship).insert(DockedTo { station });
    assert_eq!(take(&mut world, YARD, 1), refused(ShipChangeError::NotFree));
    world.entity_mut(ship).remove::<DockedTo>();
    let other = spawn_ship_with_class(&mut world, &STANDARD_SHIP_CLASS, AT + Vec3::Y * 300.0);
    assert_eq!(
        command(
            &mut world,
            SimulationCommand::TakeOverShip {
                ship: other,
                builder: YARD,
                slot: 1,
            },
        ),
        refused(ShipChangeError::NotFlown)
    );
    assert_eq!(world.resource::<Construction>().sites.len(), 1);
    assert_eq!(player(&world), ship);
}

#[test]
fn a_moored_ship_stays_in_its_sector_with_its_containers() {
    let mut world = builder_world(YARD);
    let old = player(&world);
    finished(&mut world, YARD, SPERBER, 1);
    take(&mut world, YARD, 1).unwrap();
    let new = player(&world);
    let here = position(&world, old);
    let containers = containers_of(&mut world, old);
    assert!(!containers.is_empty());

    load_sector(&mut world, BLUE_SECTOR);
    for _ in 0..30 {
        step(&mut world);
    }
    assert!(world.get::<Disabled>(old).is_some());
    assert!(moored(&mut world).is_empty());
    assert_eq!(player(&world), new);
    for (entity, _) in &containers {
        let container = world.get::<FreightContainer>(*entity).unwrap();
        assert_eq!(container.sector, HOME_SECTOR);
    }
    // New containers do not take over the numbers of the moored ones.
    let spawned =
        spawn_freight_container(&mut world, FreightSize::Small, Vec3::ZERO, None).unwrap();
    let id = world.get::<FreightContainer>(spawned).unwrap().id;
    assert!(containers.iter().all(|(_, c)| c.id != id));

    load_sector(&mut world, HOME_SECTOR);
    step(&mut world);
    assert_eq!(moored(&mut world), [old]);
    assert!(world.get::<Disabled>(old).is_none());
    assert_eq!(position(&world, old), here);
    assert_eq!(containers_of(&mut world, old).len(), containers.len());
}

/// The player, a Sperber taken over at the shipyard, is put beside its old
/// Holk far from every dock and couples with `E`.
#[test]
fn a_moored_ship_is_coupled_boarded_and_left_again() {
    let mut world = builder_world(YARD);
    let holk = player(&world);
    finished(&mut world, YARD, SPERBER, 1);
    take(&mut world, YARD, 1).unwrap();
    let sperber = player(&world);
    let away = AT + Vec3::new(900.0, 300.0, 0.0);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.resource_mut::<SectorBounds>().half_extents = Vec3::splat(5_000.0);
    set_motion(&mut world, holk, away, Vec3::ZERO);
    set_motion(
        &mut world,
        sperber,
        away + Vec3::new(45.0, 0.0, 0.0),
        Vec3::ZERO,
    );

    assert_eq!(boardable(&world, sperber), None);
    let board = |world: &mut World, ship, partner| {
        command(world, SimulationCommand::BoardShip { ship, partner })
    };
    assert_eq!(
        board(&mut world, sperber, holk),
        refused(ShipChangeError::NotCoupled)
    );
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    world.resource_mut::<ControlInput>().dock_requested = false;
    for _ in 0..60 * 120 {
        step(&mut world);
        if boardable(&world, sperber).is_some() {
            break;
        }
    }
    assert_eq!(boardable(&world, sperber), Some(holk));
    let mode = turret_mode(&world, sperber);
    assert_ne!(mode, TurretMode::Off);
    assert_eq!(
        board(&mut world, sperber, holk),
        Ok(CommandSuccess::ShipChanged(holk))
    );
    assert_eq!(player(&world), holk);
    assert!(world.get::<PlayerShip>(holk).is_some());
    assert_eq!(moored(&mut world), [sperber]);
    assert_eq!(turret_mode(&world, holk), mode);
    assert_eq!(turret_mode(&world, sperber), TurretMode::Off);
    assert!(world.get::<Coupling>(holk).is_some());
    assert!(world.get::<Docks>(holk).is_some());

    // And back again while still coupled.
    assert_eq!(boardable(&world, holk), Some(sperber));
    board(&mut world, holk, sperber).unwrap();
    board(&mut world, sperber, holk).unwrap();

    // `E` on the Holk parts the two; the moored Sperber backs off on its own.
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    world.resource_mut::<ControlInput>().dock_requested = false;
    for _ in 0..60 * 60 {
        step(&mut world);
        if world.get::<Coupling>(holk).is_none() {
            break;
        }
    }
    assert!(world.get::<Coupling>(holk).is_none());
    assert!(world.get::<Coupling>(sperber).is_none());
    let rest = position(&world, sperber);
    step(&mut world);
    assert_eq!(position(&world, sperber), rest);
}

#[test]
fn only_a_ship_of_ones_own_is_boarded() {
    let mut world = builder_world(YARD);
    let ship = player(&world);
    let npc = spawn_stationary_target_npc(&mut world, &HAULER_SHIP_CLASS, AT + Vec3::Y * 260.0);
    world.entity_mut(ship).insert(Coupling {
        partner: npc,
        phase: CouplingPhase::Coupled,
        port: CouplingPort::Airlock(0),
        seconds: 0.0,
        speed: 0.0,
    });
    world.entity_mut(npc).insert(Coupling {
        partner: ship,
        phase: CouplingPhase::Holding,
        port: CouplingPort::Airlock(0),
        seconds: 0.0,
        speed: 0.0,
    });
    assert_eq!(boardable(&world, ship), None);
    assert_eq!(
        command(
            &mut world,
            SimulationCommand::BoardShip { ship, partner: npc },
        ),
        refused(ShipChangeError::NotOwn)
    );
}

#[test]
fn builders_offer_their_products_within_reach() {
    let mut world = builder_world(YARD);
    let ship = player(&world);
    assert_eq!(builder_near(&mut world, ship), Some((YARD, AT)));
    set_motion(&mut world, ship, AT + Vec3::Y * 900.0, Vec3::ZERO);
    assert_eq!(builder_near(&mut world, ship), None);

    let ships = SHIP_STATS.iter().filter(|s| s.class.is_some()).count();
    assert_eq!(products(YARD).len(), ships);
    assert!(
        products(DockKind::Polier)
            .iter()
            .all(|p| matches!(p, BuildProduct::Station(_)))
    );
    assert!(products(DockKind::Polier).contains(&BuildProduct::Station(DockKind::Guard)));
    assert!(products(DockKind::Amboss).contains(&BuildProduct::Ship(SPERBER)));
    assert!(products(DockKind::Trade).is_empty());
}
