//! Kopplung zweier Schiffe an ihren Luftschleusen.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const CLASSES: [&ShipClassDefinition; 4] = [
    &SCOUT_SHIP_CLASS,
    &STANDARD_SHIP_CLASS,
    &MINER_SHIP_CLASS,
    &HAULER_SHIP_CLASS,
];

/// Well away from stations, gates and NPCs of the test sector.
const OPEN_SPACE: Vec3 = Vec3::new(0.0, 600.0, 0.0);

/// The test sector with the player scout or heavier at `from` and a second
/// player ship, the host, at [`OPEN_SPACE`].
fn pair(
    guest: &'static ShipClassDefinition,
    host: &'static ShipClassDefinition,
    from: Vec3,
) -> (World, Entity, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let host = spawn_ship_with_class(&mut world, host, OPEN_SPACE);
    let guest = spawn_ship_with_class(&mut world, guest, OPEN_SPACE + from);
    (world, guest, host)
}

fn position(world: &World, ship: Entity) -> Vec3 {
    world.get::<Position>(ship).unwrap().0
}

fn class(world: &World, ship: Entity) -> ShipClassId {
    world.get::<ShipState>(ship).unwrap().class.id
}

fn phase(world: &World, ship: Entity) -> Option<CouplingPhase> {
    world.get::<Coupling>(ship).map(|coupling| coupling.phase)
}

fn run_until_coupled(world: &mut World, ship: Entity) {
    for _ in 0..40 * 60 {
        if phase(world, ship) == Some(CouplingPhase::Coupled) {
            return;
        }
        step(world);
    }
    panic!("never coupled: {:?}", world.get::<Coupling>(ship));
}

/// Face of the airlock a ship uses, and the way out of it, in sector space.
fn hatch(world: &World, ship: Entity) -> (Vec3, Vec3) {
    let coupling = world.get::<Coupling>(ship).unwrap();
    let local = airlocks(class(world, ship))[coupling.airlock];
    let rotation = world.get::<Heading>(ship).unwrap().rotation();
    (
        position(world, ship) + rotation * local,
        rotation * Vec3::new(local.x.signum(), 0.0, 0.0),
    )
}

/// The two airlocks look at each other across the tube and the hulls keep
/// clear of each other.
fn assert_mated(world: &World, guest: Entity, host: Entity) {
    let (guest_face, guest_out) = hatch(world, guest);
    let (host_face, host_out) = hatch(world, host);
    assert!(
        (guest_out + host_out).length() < 1e-3,
        "{guest_out} {host_out}"
    );
    let tube = guest_face - host_face;
    let length = tube.dot(host_out);
    assert!(length >= COUPLING_GAP - 1e-3, "tube {length}");
    assert!(
        (tube - host_out * length).length() < 0.05,
        "tube askew {tube}"
    );
    let beside = (position(world, guest) - position(world, host)).dot(host_out);
    let beams = coupling_half_beam(class(world, guest)) + coupling_half_beam(class(world, host));
    assert!(beside >= beams + COUPLING_GAP - 0.05, "{beside} < {beams}");
}

fn events(world: &mut World) -> Vec<SimulationEvent> {
    std::mem::take(&mut world.resource_mut::<SimulationEvents>().items)
}

#[test]
fn every_pair_of_classes_couples_from_either_side() {
    for guest_class in CLASSES {
        for host_class in CLASSES {
            for side in [-1.0, 1.0] {
                let from = Vec3::new(side * 60.0, 0.0, 0.0);
                let (mut world, guest, host) = pair(guest_class, host_class, from);
                request_coupling(&mut world, guest, host).unwrap();
                assert_eq!(phase(&world, guest), Some(CouplingPhase::Approach));
                assert_eq!(phase(&world, host), Some(CouplingPhase::Holding));
                run_until_coupled(&mut world, guest);
                assert_mated(&world, guest, host);
                assert_eq!(position(&world, host), OPEN_SPACE, "the host moved");
                // The guest stays on the side it came from.
                assert!((position(&world, guest) - OPEN_SPACE).x * side > 0.0);
                let coupled = events(&mut world)
                    .iter()
                    .filter(|event| matches!(event, SimulationEvent::Coupled { .. }))
                    .count();
                assert_eq!(coupled, 1);
            }
        }
    }
}

#[test]
fn a_turned_host_is_met_at_its_own_airlock() {
    let (mut world, guest, host) = pair(
        &SCOUT_SHIP_CLASS,
        &HAULER_SHIP_CLASS,
        Vec3::new(55.0, 6.0, -40.0),
    );
    world.entity_mut(host).insert(Heading::new(1.9, 0.0));
    request_coupling(&mut world, guest, host).unwrap();
    run_until_coupled(&mut world, guest);
    assert_mated(&world, guest, host);
}

#[test]
fn controls_do_nothing_while_coupled_and_work_again_after() {
    let (mut world, guest, host) = pair(
        &SCOUT_SHIP_CLASS,
        &STANDARD_SHIP_CLASS,
        Vec3::new(45.0, 0.0, 0.0),
    );
    request_coupling(&mut world, guest, host).unwrap();
    run_until_coupled(&mut world, guest);
    let at = [position(&world, guest), position(&world, host)];
    for ship in [guest, host] {
        let mut input = world.get_mut::<ShipControlInput>(ship).unwrap();
        input.0.throttle = 1.0;
        input.0.turn = 1.0;
    }
    for _ in 0..120 {
        step(&mut world);
    }
    assert_eq!([position(&world, guest), position(&world, host)], at);
    assert_mated(&world, guest, host);

    assert!(release_coupling(&mut world, host));
    assert_eq!(phase(&world, guest), None);
    assert_eq!(phase(&world, host), None);
    for _ in 0..120 {
        step(&mut world);
    }
    assert!(position(&world, guest).distance(at[0]) > 1.0);
    assert!(position(&world, host).distance(at[1]) > 1.0);
}

#[test]
fn the_dock_key_couples_and_releases() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.get_mut::<Position>(player).unwrap().0 = OPEN_SPACE + Vec3::new(40.0, 0.0, 0.0);
    let host = spawn_ship_with_class(&mut world, &MINER_SHIP_CLASS, OPEN_SPACE);

    let press = |world: &mut World| {
        world.resource_mut::<ControlInput>().dock_requested = true;
        step(world);
    };
    press(&mut world);
    assert_eq!(world.get::<Coupling>(player).unwrap().partner, host);
    run_until_coupled(&mut world, player);
    events(&mut world);
    press(&mut world);
    assert_eq!(phase(&world, player), None);
    assert_eq!(phase(&world, host), None);
    assert!(
        events(&mut world)
            .iter()
            .any(|event| matches!(event, SimulationEvent::Uncoupled { .. }))
    );
}

#[test]
fn commands_couple_and_uncouple_through_the_queue() {
    let (mut world, guest, host) = pair(
        &SCOUT_SHIP_CLASS,
        &SCOUT_SHIP_CLASS,
        Vec3::new(40.0, 0.0, 0.0),
    );
    let run = |world: &mut World, command| {
        world.resource_mut::<CommandQueue>().push(command);
        step(world);
        world
            .resource_mut::<CommandResults>()
            .items
            .pop()
            .unwrap()
            .result
    };
    let couple = SimulationCommand::Couple {
        ship: guest,
        partner: host,
    };
    assert_eq!(run(&mut world, couple), Ok(CommandSuccess::CouplingStarted));
    assert_eq!(
        run(&mut world, couple),
        Err(CommandError::Coupling(CouplingError::Busy))
    );
    assert_eq!(
        run(&mut world, SimulationCommand::Uncouple { ship: host }),
        Ok(CommandSuccess::Uncoupled)
    );
    assert_eq!(phase(&world, guest), None);
}

#[test]
fn impossible_requests_are_refused_and_leave_no_trace() {
    let from = Vec3::new(40.0, 0.0, 0.0);
    let (mut world, guest, host) = pair(&SCOUT_SHIP_CLASS, &STANDARD_SHIP_CLASS, from);
    let refused = |world: &mut World, ship, partner, error| {
        assert_eq!(request_coupling(world, ship, partner), Err(error));
        assert_eq!(phase(world, ship), None);
        assert_eq!(phase(world, partner), None);
    };

    refused(&mut world, guest, guest, CouplingError::SameShip);

    world.get_mut::<Position>(guest).unwrap().0 = OPEN_SPACE + Vec3::new(400.0, 0.0, 0.0);
    refused(&mut world, guest, host, CouplingError::OutOfRange);
    world.get_mut::<Position>(guest).unwrap().0 = OPEN_SPACE + from;

    world.get_mut::<Velocity>(guest).unwrap().0 = Vec3::X * (COUPLING_MAX_SPEED + 1.0);
    refused(&mut world, guest, host, CouplingError::TooFast);
    world.get_mut::<Velocity>(guest).unwrap().0 = Vec3::ZERO;

    // A ship that flies itself may wait, but not approach.
    let npc = world.resource::<TestSector>().npcs[0];
    world.get_mut::<Position>(npc).unwrap().0 = OPEN_SPACE - from;
    refused(&mut world, npc, host, CouplingError::NotPilotable);

    let gone = world.spawn_empty().id();
    refused(&mut world, guest, gone, CouplingError::Unavailable);

    // A third ship cannot join a pair.
    request_coupling(&mut world, guest, host).unwrap();
    let third = spawn_ship_with_class(&mut world, &SCOUT_SHIP_CLASS, OPEN_SPACE - from);
    assert_eq!(
        request_coupling(&mut world, third, host),
        Err(CouplingError::Busy)
    );
    assert_eq!(phase(&world, third), None);
}

#[test]
fn a_computer_ship_holds_still_as_partner_and_moves_on_after() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let npc = world.resource::<TestSector>().npcs[0];
    let player = world.resource::<TestSector>().player;
    for _ in 0..60 {
        step(&mut world);
    }
    let at = position(&world, npc);
    world.get_mut::<Position>(player).unwrap().0 = at + Vec3::new(45.0, 0.0, 0.0);
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    request_coupling(&mut world, player, npc).unwrap();
    run_until_coupled(&mut world, player);
    for _ in 0..180 {
        step(&mut world);
    }
    assert_eq!(position(&world, npc), at, "the partner kept flying");
    assert_mated(&world, player, npc);

    release_coupling(&mut world, player);
    for _ in 0..180 {
        step(&mut world);
    }
    assert!(
        position(&world, npc).distance(at) > 0.5,
        "the NPC stayed put"
    );
}

#[test]
fn a_pair_breaks_up_when_one_ship_is_gone_or_never_arrives() {
    let from = Vec3::new(45.0, 0.0, 0.0);
    let (mut world, guest, host) = pair(&SCOUT_SHIP_CLASS, &SCOUT_SHIP_CLASS, from);
    request_coupling(&mut world, guest, host).unwrap();
    run_until_coupled(&mut world, guest);
    world
        .resource_mut::<SectorRegistry>()
        .ships
        .retain(|&ship| ship != host);
    world.despawn(host);
    step(&mut world);
    assert_eq!(phase(&world, guest), None);

    let (mut world, guest, host) = pair(&SCOUT_SHIP_CLASS, &SCOUT_SHIP_CLASS, from);
    request_coupling(&mut world, guest, host).unwrap();
    world.get_mut::<Coupling>(guest).unwrap().seconds = COUPLING_TIMEOUT + 1.0;
    step(&mut world);
    assert_eq!(phase(&world, guest), None);
    assert_eq!(phase(&world, host), None);
}

#[test]
fn the_same_start_gives_the_same_manoeuvre() {
    let run = || {
        let (mut world, guest, host) = pair(
            &MINER_SHIP_CLASS,
            &HAULER_SHIP_CLASS,
            Vec3::new(-70.0, 8.0, 25.0),
        );
        request_coupling(&mut world, guest, host).unwrap();
        (0..900)
            .map(|_| {
                step(&mut world);
                (
                    position(&world, guest),
                    *world.get::<Heading>(guest).unwrap(),
                    phase(&world, guest),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn next_to_a_station_the_dock_key_stays_with_the_station() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let at = world.get::<Position>(sector.stations[0]).unwrap().0;
    world.get_mut::<Position>(sector.player).unwrap().0 = at;
    world.get_mut::<Velocity>(sector.player).unwrap().0 = Vec3::ZERO;
    spawn_ship_with_class(&mut world, &SCOUT_SHIP_CLASS, at + Vec3::X * 40.0);
    assert_eq!(coupling_candidate(&mut world, sector.player), None);

    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    assert!(world.get::<DockedTo>(sector.player).is_some());
    assert_eq!(phase(&world, sector.player), None);
}
