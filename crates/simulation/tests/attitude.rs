//! Free rotation of the player's ship around all three axes.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn flying() -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.entity_mut(player).remove::<DockedTo>();
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    (world, player)
}

fn hold(world: &mut World, ticks: u32, turn: f32, pitch: f32, roll: f32) {
    for _ in 0..ticks {
        *world.resource_mut::<ControlInput>() = ControlInput {
            turn,
            pitch,
            roll,
            ..ControlInput::default()
        };
        step(world);
    }
}

fn axes(world: &World, ship: Entity) -> (Vec3, Vec3) {
    let rotation = world.get::<Heading>(ship).unwrap().rotation();
    (rotation * Vec3::NEG_Z, rotation * Vec3::Y)
}

#[test]
fn rolling_turns_the_ship_over_and_keeps_the_nose() {
    let (mut world, player) = flying();
    let mut lowest: f32 = 1.0;
    for _ in 0..600 {
        hold(&mut world, 1, 0.0, 0.0, 1.0);
        let (nose, up) = axes(&world, player);
        assert!(nose.distance(Vec3::NEG_Z) < 1e-3, "{nose}");
        lowest = lowest.min(up.y);
    }
    assert!(lowest < -0.99, "upside down at some point");
}

#[test]
fn the_nose_goes_all_the_way_round() {
    let (mut world, player) = flying();
    let (mut highest, mut backwards): (f32, f32) = (0.0, -1.0);
    for _ in 0..900 {
        hold(&mut world, 1, 0.0, 1.0, 0.0);
        let (nose, _) = axes(&world, player);
        highest = highest.max(nose.y);
        backwards = backwards.max(nose.z);
    }
    assert!(highest > 0.99 && backwards > 0.99, "{highest} {backwards}");
}

#[test]
fn turning_follows_the_ships_own_up_axis() {
    let mut heading = Heading::new(0.0, 0.0);
    heading.rotate(0.0, 0.0, FRAC_PI_2);
    heading.rotate(FRAC_PI_2, 0.0, 0.0);
    // Banked by a quarter turn, "turning left" moves the nose down.
    assert!((heading.rotation() * Vec3::NEG_Z).distance(Vec3::NEG_Y) < 1e-4);
    heading.rotate(TAU, 0.0, 0.0);
    assert!((heading.rotation() * Vec3::NEG_Z).distance(Vec3::NEG_Y) < 1e-3);
}
