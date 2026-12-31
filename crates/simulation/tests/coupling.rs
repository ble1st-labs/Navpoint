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
    // Only the two ships: the long sweeps run faster in an empty sector.
    let sector = world.resource::<TestSector>().clone();
    for entity in sector.stations.iter().chain(&sector.npcs) {
        world.despawn(*entity);
    }
    let mut left = world.resource_mut::<TestSector>();
    left.stations.clear();
    left.npcs.clear();
    if let Some(mut registry) = world.get_resource_mut::<SectorRegistry>() {
        registry.stations.clear();
        registry.npcs.clear();
    }
    // Room for the big hulls around the open space.
    world.resource_mut::<SectorBounds>().half_extents = Vec3::splat(5_000.0);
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

fn run_until_free(world: &mut World, ship: Entity, partner: Entity) {
    for _ in 0..40 * 60 {
        if phase(world, ship).is_none() {
            assert_eq!(phase(world, partner), None);
            return;
        }
        step(world);
    }
    panic!("never parted: {:?}", world.get::<Coupling>(ship));
}

/// Face of the port a ship uses, the way out of it in sector space and how far
/// the ship reaches that way.
fn hatch(world: &World, ship: Entity) -> (Vec3, Vec3, f32) {
    let coupling = world.get::<Coupling>(ship).unwrap();
    let port = port_frame(class(world, ship), coupling.port).unwrap();
    let rotation = world.get::<Heading>(ship).unwrap().rotation();
    (
        position(world, ship) + rotation * port.at,
        rotation * port.out,
        port.extent,
    )
}

/// The two ports look at each other across the bridge and the hulls keep clear
/// of each other.
fn assert_mated(world: &World, guest: Entity, host: Entity) {
    let (guest_face, guest_out, guest_extent) = hatch(world, guest);
    let (host_face, host_out, host_extent) = hatch(world, host);
    assert!(
        (guest_out + host_out).length() < 1e-3,
        "{guest_out} {host_out}"
    );
    let bridge = guest_face - host_face;
    let length = bridge.dot(host_out);
    assert!(length >= COUPLING_GAP - 1e-3, "bridge {length}");
    assert!(
        (bridge - host_out * length).length() < 0.05,
        "bridge askew {bridge}"
    );
    let beside = (position(world, guest) - position(world, host)).dot(host_out);
    let both = guest_extent + host_extent;
    assert!(beside >= both + COUPLING_GAP - 0.05, "{beside} < {both}");
    assert!(!contact(world, guest, host), "hulls touch");
}

/// Whether the boxes around the two hulls intersect: separating axis test in
/// the frame of `host`.
fn contact(world: &World, guest: Entity, host: Entity) -> bool {
    let rotation = |ship| world.get::<Heading>(ship).unwrap().rotation();
    let to_host = rotation(host).inverse();
    let turn = to_host * rotation(guest);
    let (min, max) = coupling_box(class(world, guest));
    let centre =
        to_host * (position(world, guest) - position(world, host)) + turn * (min + max) / 2.0;
    let half = (max - min) / 2.0;
    let (low, high) = coupling_box(class(world, host));
    let (other_centre, other_half) = ((low + high) / 2.0, (high - low) / 2.0);
    let own = [Vec3::X, Vec3::Y, Vec3::Z];
    let turned = own.map(|axis| turn * axis);
    let mut axes = own.to_vec();
    axes.extend(turned);
    axes.extend(own.iter().flat_map(|a| turned.map(|b| a.cross(b))));
    let way = centre - other_centre;
    axes.into_iter().filter(|a| a.length() > 1e-4).all(|axis| {
        let reach = other_half.dot(axis.abs())
            + (0..3)
                .map(|i| half[i] * turned[i].dot(axis).abs())
                .sum::<f32>();
        way.dot(axis).abs() < reach - 1e-3
    })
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
                // Flank to flank the guest stays on the side it came from.
                if bow_port(guest_class.id).is_none() && bow_port(host_class.id).is_none() {
                    assert!((position(&world, guest) - OPEN_SPACE).x * side > 0.0);
                }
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
    assert_eq!(phase(&world, guest), Some(CouplingPhase::Retracting));
    run_until_free(&mut world, guest, host);
    let at = [position(&world, guest), position(&world, host)];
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
    assert_eq!(phase(&world, player), Some(CouplingPhase::Retracting));
    // Another press while parting changes nothing and does not ask again.
    press(&mut world);
    assert_eq!(phase(&world, player), Some(CouplingPhase::Retracting));
    run_until_free(&mut world, player, host);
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
    let npc = spawn_ship_with_class(&mut world, &SCOUT_SHIP_CLASS, OPEN_SPACE - from);
    world.entity_mut(npc).insert(NpcShip {
        waypoints: [OPEN_SPACE, OPEN_SPACE],
        target_index: 0,
        arrival_radius: 18.0,
    });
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
    run_until_free(&mut world, player, npc);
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

fn definition(id: ShipClassId) -> &'static ShipClassDefinition {
    ship_class_by_id(id)
}

fn small_classes() -> Vec<&'static ShipClassDefinition> {
    SHIP_CLASSES
        .iter()
        .filter(|class| bow_port(class.id).is_some())
        .map(|class| definition(class.id))
        .collect()
}

/// At least one partner with airlocks of every size, and both S ships which
/// have them.
const HOSTS: [ShipClassId; 8] = [
    ShipClassId::Scout,
    ShipClassId::Standard,
    ShipClassId::Miner,
    ShipClassId::Meridian,
    ShipClassId::Hauler,
    ShipClassId::Albatros,
    ShipClassId::Seeadler,
    ShipClassId::Horst,
];

/// Places around the foremost starboard airlock of the host, and headings:
/// beside, above, below, ahead, astern, on the other side, over the hull and
/// close in with the ship turned across.
fn starts(guest: ShipClassId, host: ShipClassId) -> Vec<(Vec3, f32)> {
    let hatch = airlocks(host)[0];
    let (min, max) = coupling_box(guest);
    let size = min.abs().max(max.abs()).length();
    let (low, high) = coupling_box(host);
    let beam = coupling_half_beam(host);
    let beside = Vec3::new(beam + size + 4.0, hatch.y, hatch.z);
    let close = Vec3::new(beam + coupling_half_beam(guest) + 2.0, hatch.y, hatch.z);
    vec![
        (beside, 0.0),
        (beside + Vec3::new(0.0, 40.0, 0.0), 2.0),
        (beside - Vec3::new(0.0, 40.0, 0.0), 4.0),
        (beside - Vec3::Z * 45.0, 3.1),
        (beside + Vec3::Z * 45.0, 0.0),
        (beside * Vec3::new(-1.0, 1.0, 1.0), 1.0),
        (Vec3::new(0.0, high.y + size + 3.0, hatch.z), 0.0),
        (Vec3::new(0.0, low.y - size - 3.0, hatch.z), 5.0),
        (Vec3::new(0.0, hatch.y, low.z - size - 3.0), 0.0),
        (close, 0.0),
    ]
}

/// Every tick of a manoeuvre: how it went and that the hulls never touched.
/// Returns the phases passed.
fn follow(
    world: &mut World,
    guest: Entity,
    host: Entity,
    done: Option<CouplingPhase>,
    what: &str,
) -> Vec<CouplingPhase> {
    let mut phases = Vec::new();
    for tick in 0..70 * 60 {
        let now = phase(world, guest);
        if let Some(now) = now
            && phases.last() != Some(&now)
        {
            phases.push(now);
        }
        assert!(
            !contact(world, guest, host),
            "{what}: hulls touch at tick {tick} in {now:?}"
        );
        if now == done {
            return phases;
        }
        step(world);
    }
    panic!("{what}: stuck: {:?}", world.get::<Coupling>(guest));
}

/// Couple, check the joint and part again, without ever touching.
fn couple_and_part(world: &mut World, ship: Entity, partner: Entity, what: &str) {
    use CouplingPhase::*;
    let waits = position(world, partner);
    let phases = follow(world, ship, partner, Some(Coupled), what);
    assert_eq!(phases, [Approach, Entering, Bridging, Coupled], "{what}");
    assert_mated(world, ship, partner);
    assert_eq!(position(world, partner), waits, "{what}: the partner moved");

    // The nose is at right angles to the partner's flank airlock.
    let (flank, nose) = match world.get::<Coupling>(ship).unwrap().port {
        CouplingPort::Bow => (partner, ship),
        CouplingPort::Airlock(_) => (ship, partner),
    };
    assert_eq!(world.get::<Coupling>(nose).unwrap().port, CouplingPort::Bow);
    let forward = |ship| world.get::<Heading>(ship).unwrap().rotation() * Vec3::NEG_Z;
    assert!(forward(nose).dot(forward(flank)).abs() < 1e-3, "{what}");

    // The bridge spans from the flank airlock to a mouth of cockpit size.
    let bridge = coupling_bridge(world, ship).unwrap();
    let cockpit = bow_port(class(world, nose)).unwrap();
    let rotation = |ship| world.get::<Heading>(ship).unwrap().rotation();
    let mouth = position(world, nose) + rotation(nose) * cockpit.at;
    assert!(bridge.tip.distance(mouth) < 0.05, "{what}: {}", bridge.tip);
    assert_eq!(bridge.mouth, cockpit.mouth, "{what}");
    assert!(
        (bridge.way - hatch(world, flank).1).length() < 1e-3,
        "{what}"
    );

    assert!(release_coupling(world, partner));
    let phases = follow(world, ship, partner, None, what);
    assert_eq!(phases, [Retracting, Departing], "{what}");
    assert_eq!(position(world, partner), waits, "{what}: the partner moved");

    // Far enough out that the pilot can turn on the spot.
    let pose = *world.get::<Heading>(ship).unwrap();
    for quarter in 0..8 {
        let yaw = quarter as f32 * core::f32::consts::FRAC_PI_4;
        world.entity_mut(ship).insert(Heading::new(yaw, 0.0));
        assert!(!contact(world, ship, partner), "{what}: no room to turn");
    }
    world.entity_mut(ship).insert(pose);
}

/// One manoeuvre of an S ship from `start` of [`starts`].  `false` when the
/// place is taken by the hull itself or too far from the airlock.
fn nose_first_from(
    guest_class: &'static ShipClassDefinition,
    host_id: ShipClassId,
    index: usize,
) -> bool {
    let (from, yaw) = starts(guest_class.id, host_id)[index];
    // Some with the partner turned away from the sector axes.
    let turned = Heading::new(if index % 3 == 2 { 1.9 } else { 0.0 }, 0.0);
    let what = format!("{} at {host_id:?}, start {index}", guest_class.name);
    let (mut world, guest, host) = pair(guest_class, definition(host_id), turned.rotation() * from);
    world.entity_mut(host).insert(turned);
    world
        .entity_mut(guest)
        .insert(Heading::new(turned.yaw + yaw, 0.0));
    if contact(&world, guest, host)
        || request_coupling(&mut world, guest, host) == Err(CouplingError::OutOfRange)
    {
        return false;
    }
    assert_eq!(
        world.get::<Coupling>(guest).unwrap().port,
        CouplingPort::Bow
    );
    couple_and_part(&mut world, guest, host, &what);
    true
}

/// Number of places of [`starts`].
const STARTS: usize = 10;

#[test]
fn every_small_class_couples_nose_first_with_a_partner_of_every_size() {
    let small = small_classes();
    assert_eq!(small.len(), 9);
    for (class_index, &guest_class) in small.iter().enumerate() {
        for (host_index, host_id) in HOSTS.into_iter().enumerate() {
            // One place for each pair, all of them over the whole table.
            let first = class_index + 3 * host_index;
            assert!(
                (0..STARTS).any(|step| nose_first_from(
                    guest_class,
                    host_id,
                    (first + step) % STARTS
                )),
                "{} at {host_id:?}",
                guest_class.name
            );
        }
    }
}

#[test]
fn the_way_leads_around_the_partner_from_every_side() {
    for guest in [ShipClassId::Depesche, ShipClassId::Storch] {
        for host in [ShipClassId::Scout, ShipClassId::Seeadler] {
            assert_eq!(starts(guest, host).len(), STARTS);
            let flown = (0..STARTS)
                .filter(|&index| nose_first_from(definition(guest), host, index))
                .count();
            assert!(flown >= 4, "{guest:?} at {host:?}: {flown}");
        }
    }
}

#[test]
fn a_big_ship_takes_an_s_ship_at_its_flank_airlock() {
    for mover in [
        ShipClassId::Scout,
        ShipClassId::Meridian,
        ShipClassId::Hauler,
        ShipClassId::Seeadler,
        ShipClassId::Horst,
    ] {
        for partner in [ShipClassId::Depesche, ShipClassId::Libelle] {
            for side in [-1.0, 1.0] {
                let hatch = airlocks(mover)[0];
                // Beside the place where the two will lie, ahead of the S ship.
                let ahead = -coupling_box(partner).0.z + coupling_half_beam(mover) + COUPLING_GAP;
                let from = Vec3::new(side * 30.0, -hatch.y, -ahead - 10.0 - side * hatch.z);
                let (mut world, ship, host) = pair(definition(mover), definition(partner), from);
                let what = format!("{mover:?} takes {partner:?} from {side}");
                if contact(&world, ship, host) {
                    continue;
                }
                request_coupling(&mut world, ship, host).expect(&what);
                assert_eq!(world.get::<Coupling>(host).unwrap().port, CouplingPort::Bow);
                couple_and_part(&mut world, ship, host, &what);
            }
        }
    }
}

#[test]
fn an_s_ship_with_airlocks_goes_nose_first_when_it_asks() {
    for guest in [ShipClassId::Scout, ShipClassId::Standard] {
        for host in [ShipClassId::Scout, ShipClassId::Standard] {
            let (mut world, guest, host) = pair(
                definition(guest),
                definition(host),
                Vec3::new(45.0, 0.0, 0.0),
            );
            request_coupling(&mut world, guest, host).unwrap();
            assert_eq!(
                world.get::<Coupling>(guest).unwrap().port,
                CouplingPort::Bow
            );
            assert!(matches!(
                world.get::<Coupling>(host).unwrap().port,
                CouplingPort::Airlock(_)
            ));
            couple_and_part(&mut world, guest, host, "two S ships");
        }
    }
}

#[test]
fn two_s_ships_without_airlocks_cannot_couple() {
    let bare: Vec<_> = small_classes()
        .into_iter()
        .filter(|class| airlocks(class.id).is_empty())
        .collect();
    assert_eq!(bare.len(), 7);
    for &guest_class in &bare {
        for &host_class in &bare {
            let (mut world, guest, host) = pair(guest_class, host_class, Vec3::new(45.0, 0.0, 0.0));
            assert_eq!(coupling_candidate(&mut world, guest), None);
            assert_eq!(
                request_coupling(&mut world, guest, host),
                Err(CouplingError::NoAirlock)
            );
            assert_eq!(phase(&world, guest), None);
            assert_eq!(phase(&world, host), None);
        }
    }
}

#[test]
fn the_pair_counts_as_coupled_only_once_the_bridge_has_reached() {
    let from = Vec3::new(45.0, 0.0, 0.0);
    let (mut world, guest, host) = pair(definition(ShipClassId::Depesche), &MINER_SHIP_CLASS, from);
    request_coupling(&mut world, guest, host).unwrap();
    for _ in 0..40 * 60 {
        if phase(&world, guest) == Some(CouplingPhase::Bridging) {
            break;
        }
        step(&mut world);
    }
    events(&mut world);
    let at = position(&world, guest);
    let mut extension = 0.0;
    let mut ticks = 0;
    while phase(&world, guest) == Some(CouplingPhase::Bridging) {
        let now = coupling_bridge(&world, guest).unwrap().extension;
        assert!(now >= extension && now < 1.0);
        extension = now;
        assert!(events(&mut world).is_empty(), "coupled too early");
        assert_eq!(position(&world, guest), at);
        step(&mut world);
        ticks += 1;
    }
    let expected = (COUPLING_BRIDGE_SECONDS * 60.0) as i32;
    assert!((ticks - expected).abs() <= 1, "{ticks}");
    assert_eq!(coupling_bridge(&world, guest).unwrap().extension, 1.0);
    assert!(matches!(
        events(&mut world).as_slice(),
        [SimulationEvent::Coupled { .. }]
    ));

    // Releasing while the bridge is still reaching out draws it back.
    let (mut world, guest, host) = pair(definition(ShipClassId::Depesche), &MINER_SHIP_CLASS, from);
    request_coupling(&mut world, guest, host).unwrap();
    for _ in 0..40 * 60 {
        if phase(&world, guest) == Some(CouplingPhase::Bridging) {
            break;
        }
        step(&mut world);
    }
    for _ in 0..30 {
        step(&mut world);
    }
    let out = coupling_bridge(&world, guest).unwrap().extension;
    release_coupling(&mut world, guest);
    step(&mut world);
    assert!(coupling_bridge(&world, guest).unwrap().extension < out);
    run_until_free(&mut world, guest, host);
}

#[test]
fn giving_up_close_to_the_partner_backs_the_nose_off_first() {
    let from = Vec3::new(45.0, 0.0, 0.0);
    let (mut world, guest, host) = pair(definition(ShipClassId::Habicht), &HAULER_SHIP_CLASS, from);
    request_coupling(&mut world, guest, host).unwrap();
    for _ in 0..40 * 60 {
        if phase(&world, guest) == Some(CouplingPhase::Entering) {
            break;
        }
        step(&mut world);
    }
    for _ in 0..60 {
        step(&mut world);
    }
    assert!(release_coupling(&mut world, guest));
    assert_eq!(phase(&world, guest), Some(CouplingPhase::Departing));
    follow(&mut world, guest, host, None, "aborted");
}
