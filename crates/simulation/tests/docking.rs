use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// The player scout, standing at `local` relative to a new dock, still with
/// its container.
fn loaded_ship_near(kind: DockKind, local: Vec3) -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    // Well away from the target ships, which a Holk would otherwise hit.
    let from = Vec3::new(0.0, 150.0, 400.0);
    world.get_mut::<Position>(player).unwrap().0 = from;
    let at = from - local;
    spawn_dock(&mut world, player, kind, at);
    (world, player)
}

/// The same, with the containers gone: nothing with containers enters a bay.
fn ship_near(kind: DockKind, local: Vec3) -> (World, Entity) {
    let (mut world, player) = loaded_ship_near(kind, local);
    despawn_containers_of(&mut world, player);
    (world, player)
}

fn press_e(world: &mut World) {
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
}

fn site(world: &World, ship: Entity) -> DockSite {
    world.get::<Docks>(ship).unwrap().sites[0].clone()
}

fn class_of(world: &World, ship: Entity) -> ShipClassId {
    world.get::<ShipState>(ship).unwrap().class.id
}

fn assigned(world: &World, ship: Entity) -> Berth {
    site(world, ship)
        .assigned_berth(class_of(world, ship))
        .unwrap()
}

fn run_until(world: &mut World, ship: Entity, phase: DockPhase) {
    for _ in 0..120 * 60 {
        if site(world, ship).phase == phase {
            return;
        }
        step(world);
    }
    panic!("never reached {phase:?}, stuck in {:?}", site(world, ship));
}

fn local(world: &World, ship: Entity) -> Vec3 {
    site(world, ship).local(world.get::<Position>(ship).unwrap().0)
}

fn refusals(world: &mut World) -> usize {
    std::mem::take(&mut world.resource_mut::<SimulationEvents>().items)
        .iter()
        .filter(|event| matches!(event, SimulationEvent::DockingRefusedContainers { .. }))
        .count()
}

/// Dock from `start`, stay, leave again and return the assigned berth.
fn there_and_back(world: &mut World, player: Entity) -> Berth {
    press_e(world);
    assert!(
        world.get::<Docks>(player).unwrap().active().is_some(),
        "no berth assigned"
    );
    run_until(world, player, DockPhase::Docked);
    let berth = assigned(world, player);
    assert!(local(world, player).distance(berth.rest) < 0.1);
    let heading = *world.get::<Heading>(player).unwrap();
    let bow = heading.forward();
    let wanted = Heading::new(berth.yaw, 0.0).forward();
    assert!(bow.distance(wanted) < 1e-3, "{bow} {wanted}");

    // Docked, the stick does nothing; doors close and clamps reach out.
    world.resource_mut::<ControlInput>().throttle = 1.0;
    for _ in 0..5 * 60 {
        step(world);
    }
    assert!(local(world, player).distance(berth.rest) < 0.1);
    assert_eq!(site(world, player).doors, [0.0; MAX_DOORS]);
    assert_eq!(
        site(world, player).reach,
        if berth.clamps { 1.0 } else { 0.0 }
    );
    world.resource_mut::<ControlInput>().throttle = 0.0;

    press_e(world);
    run_until(world, player, DockPhase::Free);
    assert!(local(world, player).distance(berth.approach) < 0.5);
    // Released at the approach point, no station pushes the ship away.
    for _ in 0..60 {
        step(world);
    }
    assert!(local(world, player).distance(berth.approach) < 1.0);
    berth
}

#[test]
fn the_guidance_takes_the_scout_into_an_amboss_bay_and_out_again() {
    // Above a bay, and beside and below the hull.
    for start in [Vec3::new(0.0, 60.0, -26.0), Vec3::new(30.0, -10.0, -20.0)] {
        let (mut world, player) = ship_near(DockKind::Amboss, start);
        assert!(there_and_back(&mut world, player).door.is_some());
    }
}

#[test]
fn the_scout_docks_in_both_station_bays() {
    for index in 0..2 {
        let wanted = DockKind::Salvage.berth(index, ShipClassId::Scout).unwrap();
        let out = (wanted.approach - wanted.rest).normalize() * 30.0;
        let (mut world, player) = ship_near(DockKind::Salvage, wanted.approach + out);
        assert_eq!(there_and_back(&mut world, player), wanted);
    }
}

#[test]
fn a_large_ship_docks_alongside_a_wing_quay_with_its_containers() {
    let quay = DockKind::Chemistry.spec().quays[0];
    let wanted = quay.berth(ShipClassId::Hauler).unwrap();
    let start = wanted.approach + Vec3::new(20.0, 0.0, 30.0);
    let (mut world, player) = ship_near(DockKind::Chemistry, start);
    initialize_ship_runtime(&mut world, player, &HAULER_SHIP_CLASS);
    let containers = containers_of(&mut world, player).len();
    assert_eq!(containers, 6);
    let berth = there_and_back(&mut world, player);
    assert_eq!(berth, wanted);
    assert_eq!(
        (berth.name, berth.clamps, berth.door),
        ("Kai 1", true, None)
    );
    assert_eq!(containers_of(&mut world, player).len(), containers);
}

#[test]
fn quay_berths_follow_the_size_of_the_ship() {
    let quay = Quay {
        x0: -40.0,
        x1: -240.0,
        y: 3.0,
        z: 10.0,
        name: "Kai 9",
    };
    assert_eq!(quay.berth(ShipClassId::Scout), None);
    let miner = quay.berth(ShipClassId::Miner).unwrap();
    assert_eq!(miner.rest, Vec3::new(-104.0, 3.0, 31.0));
    assert_eq!(miner.approach, Vec3::new(-104.0, 3.0, 95.0));
    // The bow points out along the wing, the stern to the hull.
    let bow = Heading::new(miner.yaw, 0.0).forward();
    assert!(bow.distance(Vec3::NEG_X) < 1e-6, "{bow}");
    for class in [ShipClassId::Hauler, ShipClassId::Standard] {
        let ship = QuayShip::of(class).unwrap();
        let rest = quay.berth(class).unwrap().rest;
        assert_eq!(rest.x, -40.0 - 6.0 - ship.stern);
        assert_eq!(rest.z, 10.0 + 4.0 + ship.half_width);
    }
}

#[test]
fn the_assignment_follows_the_nearest_bay() {
    let (mut world, player) = ship_near(DockKind::Amboss, Vec3::new(0.0, 80.0, -180.0));
    press_e(&mut world);
    assert_eq!(assigned(&world, player).name, "Bucht 1");
    let second = DockKind::Amboss.berth(1, ShipClassId::Scout).unwrap();
    let beside_second = site(&world, player).world(second.approach) + Vec3::new(0.0, 0.0, 140.0);
    world.get_mut::<Position>(player).unwrap().0 = beside_second;
    step(&mut world);
    assert_eq!(assigned(&world, player).name, "Bucht 2");
}

#[test]
fn the_guidance_waits_while_the_station_is_in_the_way() {
    // Behind the station, still in request range: the straight line to the bay
    // leads through the back wall of the gate.
    let bay = DockKind::Salvage.berth(0, ShipClassId::Scout).unwrap();
    let behind = bay.approach + Vec3::Z * (GUIDE_REQUEST_RANGE - 10.0);
    let (mut world, player) = ship_near(DockKind::Salvage, behind);
    press_e(&mut world);
    step(&mut world);
    assert_eq!(site(&world, player).phase, DockPhase::Assigned);
}

#[test]
fn a_far_request_is_ignored_and_an_assigned_berth_can_be_cancelled() {
    let (mut world, player) = ship_near(DockKind::Amboss, Vec3::new(400.0, 0.0, 0.0));
    press_e(&mut world);
    assert_eq!(site(&world, player).phase, DockPhase::Free);

    let (mut world, player) = ship_near(DockKind::Amboss, Vec3::new(200.0, 30.0, 0.0));
    press_e(&mut world);
    assert_eq!(site(&world, player).phase, DockPhase::Assigned);
    press_e(&mut world);
    assert_eq!(site(&world, player).phase, DockPhase::Free);
}

#[test]
fn a_bay_is_refused_until_the_containers_are_released() {
    for kind in [DockKind::Amboss, DockKind::Chemistry] {
        let bay = kind.berth(0, ShipClassId::Scout).unwrap();
        let out = (bay.approach - bay.rest).normalize() * 30.0;
        let (mut world, player) = loaded_ship_near(kind, bay.approach + out);
        assert_eq!(containers_of(&mut world, player).len(), 1);
        press_e(&mut world);
        assert_eq!(site(&world, player).phase, DockPhase::Free);
        assert_eq!(refusals(&mut world), 1, "{kind:?}");

        queue_container_toggle(&mut world, player);
        step(&mut world);
        assert!(containers_of(&mut world, player).is_empty());
        assert_eq!(there_and_back(&mut world, player).door, bay.door);
        assert_eq!(refusals(&mut world), 0);
    }
}

#[test]
fn fetching_containers_gives_up_an_assigned_bay() {
    let (mut world, player) = loaded_ship_near(DockKind::Amboss, Vec3::new(200.0, 30.0, 0.0));
    queue_container_toggle(&mut world, player);
    step(&mut world);
    press_e(&mut world);
    assert_eq!(site(&world, player).phase, DockPhase::Assigned);

    // Take the released container back.
    queue_container_pickup(&mut world, player);
    step(&mut world);
    assert_eq!(containers_of(&mut world, player).len(), 1);
    assert_eq!(site(&world, player).phase, DockPhase::Free);
    assert_eq!(refusals(&mut world), 1);

    // Nor is a new request accepted while the beam fetches it.
    press_e(&mut world);
    assert_eq!(site(&world, player).phase, DockPhase::Free);
    assert_eq!(refusals(&mut world), 1);
}

#[test]
fn a_mounted_capsule_may_go_into_a_bay() {
    let bay = DockKind::Amboss.berth(0, ShipClassId::Scout).unwrap();
    let (mut world, player) = ship_near(DockKind::Amboss, bay.approach + Vec3::Y * 20.0);
    let at = world.get::<Position>(player).unwrap().0;
    spawn_salvage_pod(&mut world, player, at);
    world.get_mut::<SalvagePod>(player).unwrap().mounted = Some(true);
    press_e(&mut world);
    run_until(&mut world, player, DockPhase::Docked);
    // The dock takes it over.
    assert!(world.get::<SalvagePod>(player).is_none());
}

/// Every berth of every dock which a ship of `class` may use, there and back.
/// Returns how many there are.
fn fly_every_berth(class: &'static ShipClassDefinition) -> usize {
    let mut flown = 0;
    for kind in DockKind::ALL {
        for index in 0..kind.berth_slots() {
            let Some(wanted) = kind.berth(index, class.id) else {
                continue;
            };
            // The bare test sector keeps the many flights quick.
            let mut world = World::new();
            spawn_test_sector(&mut world);
            let player = world.resource::<TestSector>().player;
            initialize_ship_runtime(&mut world, player, class);
            if wanted.door.is_some() {
                despawn_containers_of(&mut world, player);
            }
            // A little further out than the approach point, along the way in.
            let out = (wanted.approach - wanted.rest).normalize() * 5.0;
            let from = Vec3::new(0.0, 150.0, 400.0);
            world.get_mut::<Position>(player).unwrap().0 = from;
            spawn_dock(&mut world, player, kind, from - wanted.approach - out);
            eprintln!("{kind:?} {} {:?}", wanted.name, class.id);
            let berth = there_and_back(&mut world, player);
            assert_eq!(berth, wanted, "{kind:?} berth {index}");
            flown += 1;
        }
    }
    flown
}

#[test]
fn every_bay_of_every_dock_takes_the_scout() {
    // Both Amboss bays and every lane of every gate station.
    let lanes: usize = DockKind::ALL
        .iter()
        .filter(|&&kind| kind != DockKind::Amboss)
        .map(|kind| usize::from(kind.spec().bays))
        .sum();
    assert_eq!(fly_every_berth(&SCOUT_SHIP_CLASS), 2 + lanes);
}

#[test]
fn every_wing_quay_takes_the_miner() {
    assert!(fly_every_berth(&MINER_SHIP_CLASS) >= 5 * 2);
}

#[test]
fn every_wing_quay_and_dock_arm_takes_the_hauler() {
    assert!(fly_every_berth(&HAULER_SHIP_CLASS) >= 5 * 2);
}

#[test]
fn every_wing_quay_takes_the_standard_ship() {
    assert!(fly_every_berth(&STANDARD_SHIP_CLASS) >= 5 * 2);
}

#[test]
fn every_quay_takes_every_class_but_the_scout() {
    for kind in DockKind::ALL {
        let spec = kind.spec();
        for index in (0..spec.quays.len()).map(|n| kind.quay_index(n)) {
            assert!(kind.berth(index, ShipClassId::Scout).is_none());
            for class in [
                ShipClassId::Miner,
                ShipClassId::Hauler,
                ShipClassId::Standard,
            ] {
                assert!(kind.berth(index, class).is_some(), "{kind:?} {index}");
            }
        }
    }
}

/// Guided ships are not collided, so the flights above say nothing about this.
/// On the way from the approach point into a berth the hull of the ship (its
/// detailed boxes) must not meet a hit box.  Where it flies free, at the
/// approach point, and all along a quay, the coarser collision spheres must be
/// clear too; in a gate lane they are wider than the opening.
#[test]
fn every_way_into_a_berth_is_clear_of_the_station() {
    let mut blocked = Vec::new();
    for kind in DockKind::ALL {
        // The bays of the dock ship lie inside its one coarse box.
        if kind == DockKind::Amboss {
            continue;
        }
        let ships = [
            &SCOUT_SHIP_CLASS,
            &MINER_SHIP_CLASS,
            &HAULER_SHIP_CLASS,
            &STANDARD_SHIP_CLASS,
        ];
        for (index, class) in (0..kind.berth_slots()).flat_map(|i| ships.map(|c| (i, c))) {
            let Some(berth) = kind.berth(index, class.id) else {
                continue;
            };
            let rotation = Heading::new(berth.yaw, 0.0).rotation();
            let way = berth.rest - berth.approach;
            let steps = way.length().ceil() as usize;
            for step in 0..=steps {
                let at = berth.approach + way * (step as f32 / steps as f32);
                let in_hull = class.self_occlusion_boxes.iter().any(|own| {
                    let (a, b) = (rotation * own.min, rotation * own.max);
                    let (low, high) = (at + a.min(b), at + a.max(b));
                    kind.spec()
                        .hull
                        .iter()
                        .any(|hit| low.cmplt(hit.max).all() && high.cmpgt(hit.min).all())
                });
                let spheres = (step == 0 || berth.door.is_none())
                    && hull_spheres(class.id).iter().any(|&(along, radius)| {
                        let centre = at + rotation * (Vec3::Z * along);
                        kind.spec().hull.iter().any(|hit| {
                            (hit.min - centre)
                                .max(centre - hit.max)
                                .max(Vec3::ZERO)
                                .length()
                                < radius
                        })
                    });
                if in_hull || spheres {
                    blocked.push(format!("{kind:?} {} {:?} at {at}", berth.name, class.id));
                    break;
                }
            }
        }
    }
    assert!(blocked.is_empty(), "{}", blocked.join("\n"));
}

/// What the presentation relies on: fixed berths are lanes behind a gate or deck
/// bays entered from above, and only quays have clamps.
#[test]
fn fixed_berths_are_gate_lanes_or_deck_bays() {
    for kind in DockKind::ALL {
        for berth in kind.berths() {
            assert!(berth.door.is_some() && !berth.clamps, "{kind:?}");
            let from_above = berth.approach.y > berth.rest.y;
            assert_eq!(kind.spec().gates.is_empty(), from_above, "{kind:?}");
        }
    }
}
