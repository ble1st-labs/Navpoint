use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// The player scout, standing at `local` relative to a new dock.
fn ship_near(kind: DockKind, local: Vec3) -> (World, Entity) {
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

fn press_e(world: &mut World) {
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
}

fn site(world: &World, ship: Entity) -> DockSite {
    world.get::<Docks>(ship).unwrap().sites[0].clone()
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

/// Dock from `start`, stay, leave again and return the assigned berth.
fn there_and_back(world: &mut World, player: Entity) -> &'static Berth {
    press_e(world);
    assert!(world.get::<Docks>(player).unwrap().active().is_some());
    run_until(world, player, DockPhase::Docked);
    let berth = site(world, player).assigned_berth();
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
    for (start, name) in [
        (Vec3::new(-30.0, -20.0, -160.0), "Bucht 2"),
        (Vec3::new(30.0, -20.0, -160.0), "Bucht 1"),
    ] {
        let (mut world, player) = ship_near(DockKind::Salvage, start);
        assert_eq!(there_and_back(&mut world, player).name, name);
    }
}

#[test]
fn a_large_ship_docks_alongside_the_arm() {
    let (mut world, player) = ship_near(DockKind::Salvage, Vec3::new(120.0, 0.0, 150.0));
    world.get_mut::<ShipState>(player).unwrap().class = &HAULER_SHIP_CLASS;
    let berth = there_and_back(&mut world, player);
    assert_eq!((berth.name, berth.clamps), ("Dockarm", true));
}

#[test]
fn the_assignment_follows_the_nearest_bay() {
    let (mut world, player) = ship_near(DockKind::Amboss, Vec3::new(0.0, 80.0, -180.0));
    press_e(&mut world);
    assert_eq!(site(&world, player).assigned_berth().name, "Bucht 1");
    let beside_second = site(&world, player).approach(1) + Vec3::new(0.0, 0.0, 140.0);
    world.get_mut::<Position>(player).unwrap().0 = beside_second;
    step(&mut world);
    assert_eq!(site(&world, player).assigned_berth().name, "Bucht 2");
}

#[test]
fn the_guidance_waits_while_the_station_is_in_the_way() {
    // Behind the core: the straight line to the bay leads through the hull.
    let (mut world, player) = ship_near(DockKind::Salvage, Vec3::new(0.0, -20.0, 50.0));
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
fn every_berth_of_every_station_can_be_flown() {
    for kind in DockKind::ALL.into_iter().skip(2) {
        for (index, wanted) in kind.berths().iter().enumerate() {
            // A little further out than the approach point, along the way in.
            let out = (wanted.approach - wanted.rest).normalize() * 5.0;
            let (mut world, player) = ship_near(kind, wanted.approach + out);
            if wanted.class == ShipClassId::Hauler {
                world.get_mut::<ShipState>(player).unwrap().class = &HAULER_SHIP_CLASS;
            }
            let berth = there_and_back(&mut world, player);
            assert_eq!(berth, wanted, "{kind:?} berth {index}");
        }
    }
}
