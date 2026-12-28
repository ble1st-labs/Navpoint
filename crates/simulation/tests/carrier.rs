use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn scout_near_carrier(offset: Vec3) -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    let at = world.get::<Position>(player).unwrap().0 - offset;
    spawn_carrier(&mut world, player, at);
    (world, player)
}

fn press_e(world: &mut World) {
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
}

fn dock(world: &World, ship: Entity) -> CarrierDock {
    world.get::<CarrierDock>(ship).unwrap().clone()
}

fn run_until(world: &mut World, ship: Entity, phase: DockPhase) {
    for _ in 0..90 * 60 {
        if dock(world, ship).phase == phase {
            return;
        }
        step(world);
    }
    panic!("never reached {phase:?}, stuck in {:?}", dock(world, ship));
}

fn local(world: &World, ship: Entity) -> Vec3 {
    dock(world, ship).local(world.get::<Position>(ship).unwrap().0)
}

#[test]
fn the_guidance_takes_the_scout_into_a_bay_and_out_again() {
    // Beside and below the carrier, so that the route leads around the hull.
    for offset in [Vec3::new(0.0, 60.0, -26.0), Vec3::new(30.0, -10.0, -20.0)] {
        let (mut world, player) = scout_near_carrier(offset);
        press_e(&mut world);
        assert!(dock(&world, player).phase != DockPhase::Free);
        run_until(&mut world, player, DockPhase::Docked);
        let bay = dock(&world, player).bay;
        assert!(local(&world, player).distance(Vec3::new(0.0, -1.2, BAY_Z[bay])) < 0.1);
        assert_eq!(
            *world.get::<Heading>(player).unwrap(),
            Heading::new(0.0, 0.0)
        );

        // Aboard, the stick does nothing and the doors close.
        world.resource_mut::<ControlInput>().throttle = 1.0;
        for _ in 0..5 * 60 {
            step(&mut world);
        }
        assert_eq!(dock(&world, player).doors, [0.0; 2]);
        assert!(local(&world, player).y < 0.0);
        world.resource_mut::<ControlInput>().throttle = 0.0;

        press_e(&mut world);
        run_until(&mut world, player, DockPhase::Free);
        assert!(local(&world, player).y > 30.0);
    }
}

#[test]
fn a_far_request_is_ignored_and_an_assigned_bay_can_be_cancelled() {
    let (mut world, player) = scout_near_carrier(Vec3::new(400.0, 0.0, 0.0));
    press_e(&mut world);
    assert_eq!(dock(&world, player).phase, DockPhase::Free);

    let (mut world, player) = scout_near_carrier(Vec3::new(120.0, 30.0, 0.0));
    press_e(&mut world);
    assert_eq!(dock(&world, player).phase, DockPhase::Assigned);
    press_e(&mut world);
    assert_eq!(dock(&world, player).phase, DockPhase::Free);
}
