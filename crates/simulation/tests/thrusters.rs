use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn flying_world() -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    (world, player)
}

fn run(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        step(world);
    }
}

#[test]
fn thrusters_move_a_level_ship_in_all_six_directions() {
    let cases = [
        (
            ThrusterInput {
                lift: 1.0,
                ..Default::default()
            },
            Vec3::Y,
        ),
        (
            ThrusterInput {
                lift: -1.0,
                ..Default::default()
            },
            Vec3::NEG_Y,
        ),
        (
            ThrusterInput {
                strafe: 1.0,
                ..Default::default()
            },
            Vec3::X,
        ),
        (
            ThrusterInput {
                strafe: -1.0,
                ..Default::default()
            },
            Vec3::NEG_X,
        ),
        (
            ThrusterInput {
                surge: 1.0,
                ..Default::default()
            },
            Vec3::NEG_Z,
        ),
        (
            ThrusterInput {
                surge: -1.0,
                ..Default::default()
            },
            Vec3::Z,
        ),
    ];
    for (input, direction) in cases {
        let (mut world, player) = flying_world();
        let heading = Heading::new(0.0, 0.0);
        *world.get_mut::<Heading>(player).unwrap() = heading;
        world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
        let start = world.get::<Position>(player).unwrap().0;
        world.entity_mut(player).insert(input);
        run(&mut world, 30);
        let moved = world.get::<Position>(player).unwrap().0 - start;
        assert!(
            moved.normalize().dot(direction) > 0.999,
            "{input:?}: {moved}"
        );
        assert_eq!(*world.get::<Heading>(player).unwrap(), heading);
    }
}

#[test]
fn released_thrusters_brake_the_drift_to_a_standstill() {
    let (mut world, player) = flying_world();
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    world.entity_mut(player).insert(ThrusterInput {
        lift: 1.0,
        ..Default::default()
    });
    run(&mut world, 60);
    assert!(world.get::<Velocity>(player).unwrap().0.y > 0.0);

    world.entity_mut(player).insert(ThrusterInput::default());
    run(&mut world, 1);
    assert!(
        world.get::<ThrusterState>(player).unwrap().thrust.y < 0.0,
        "counter thrust"
    );
    run(&mut world, 600);
    assert!(world.get::<Velocity>(player).unwrap().0.length() < 1e-4);
    assert_eq!(
        world.get::<ThrusterState>(player).unwrap().thrust,
        Vec3::ZERO
    );
}

#[test]
fn without_the_main_drive_the_throttle_commands_thrusters_only() {
    let (mut world, player) = flying_world();
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    world.resource_mut::<ControlInput>().throttle = 1.0;
    run(&mut world, 120);
    let full = world.get::<Velocity>(player).unwrap().0.length();

    // Back to the middle so that the sector boundary stays out of the way.
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::new(0.0, 0.0, -150.0);
    world.entity_mut(player).insert(MainDriveOff);
    run(&mut world, 180);
    let limited = world.get::<Velocity>(player).unwrap().0.length();
    assert!(limited > 0.0 && limited < full * 0.5, "{limited} vs {full}");

    world.resource_mut::<ControlInput>().throttle = 0.0;
    run(&mut world, 600);
    assert!(world.get::<Velocity>(player).unwrap().0.length() < 1e-4);
}

#[test]
fn turning_is_served_by_the_thrusters() {
    let (mut world, player) = flying_world();
    world.resource_mut::<ControlInput>().turn = 1.0;
    run(&mut world, 1);
    assert_eq!(world.get::<ThrusterState>(player).unwrap().turn, 1.0);
    world.resource_mut::<ControlInput>().turn = 0.0;
    run(&mut world, 1);
    assert_eq!(world.get::<ThrusterState>(player).unwrap().turn, 0.0);
}

#[test]
fn holding_the_brake_stops_and_then_reverses_slowly() {
    let (mut world, player) = flying_world();
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::new(0.0, 0.0, -100.0);
    world.resource_mut::<ControlInput>().throttle = -1.0;
    run(&mut world, 300);
    let backwards = world.get::<Velocity>(player).unwrap().0;
    let cap = world
        .get::<ShipState>(player)
        .unwrap()
        .class
        .flight
        .max_speed
        * REVERSE_SPEED_FACTOR;
    assert!(
        backwards.z > 0.0 && backwards.z <= cap + 1e-3,
        "{backwards}"
    );

    world.resource_mut::<ControlInput>().throttle = 0.0;
    run(&mut world, 300);
    assert!(world.get::<Velocity>(player).unwrap().0.length() < 1e-4);
}
