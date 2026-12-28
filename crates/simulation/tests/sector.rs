use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::{
    Activity, ControlInput, DockedTo, Heading, NpcShip, Position, SectorBounds, SimulationConfig,
    SimulationEvent, SimulationEvents, Station, TestSector, Velocity, spawn_test_sector, step,
};

fn test_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    (world, sector)
}

fn position(world: &World, entity: Entity) -> Vec3 {
    world.get::<Position>(entity).unwrap().0
}

fn velocity(world: &World, entity: Entity) -> Vec3 {
    world.get::<Velocity>(entity).unwrap().0
}

fn heading(world: &World, entity: Entity) -> Heading {
    *world.get::<Heading>(entity).unwrap()
}

fn request_dock(world: &mut World) {
    world.resource_mut::<ControlInput>().dock_requested = true;
}

#[test]
fn player_accelerates_with_fixed_step() {
    let (mut world, sector) = test_sector();
    let config = *world.resource::<SimulationConfig>();
    let initial_position = position(&world, sector.player);
    let forward = heading(&world, sector.player).forward();
    world.resource_mut::<ControlInput>().throttle = 1.0;

    step(&mut world);

    let expected_speed = config.player_acceleration * config.fixed_delta_seconds;
    let velocity = velocity(&world, sector.player);
    assert!((velocity.length() - expected_speed).abs() < 1e-5);
    assert!(velocity.dot(forward) > 0.0);
    assert!((position(&world, sector.player) - initial_position).dot(forward) > 0.0);
}

#[test]
fn player_brakes_to_stop_without_thrust() {
    let (mut world, sector) = test_sector();
    let config = *world.resource::<SimulationConfig>();
    let forward = heading(&world, sector.player).forward();
    world.get_mut::<Velocity>(sector.player).unwrap().0 = forward * 100.0;

    step(&mut world);

    let expected_speed = 100.0 - config.player_brake_deceleration * config.fixed_delta_seconds;
    assert!((velocity(&world, sector.player).length() - expected_speed).abs() < 1e-4);

    for _ in 0..180 {
        step(&mut world);
    }
    assert_eq!(velocity(&world, sector.player), Vec3::ZERO);
    let stopped_position = position(&world, sector.player);
    step(&mut world);
    assert_eq!(position(&world, sector.player), stopped_position);
}

#[test]
fn negative_throttle_brakes_to_a_stop_then_reverses() {
    let (mut world, sector) = test_sector();
    let config = *world.resource::<SimulationConfig>();
    let initial_position = position(&world, sector.player);
    let forward = heading(&world, sector.player).forward();
    world.get_mut::<Velocity>(sector.player).unwrap().0 = forward * 20.0;
    world.resource_mut::<ControlInput>().throttle = -1.0;

    step(&mut world);

    let expected_speed = 20.0 - config.player_brake_input_deceleration * config.fixed_delta_seconds;
    assert!((velocity(&world, sector.player).length() - expected_speed).abs() < 1e-4);

    for _ in 0..60 {
        step(&mut world);
    }
    // Stopped well within that second, now slowly going backwards.
    assert!(velocity(&world, sector.player).dot(forward) < 0.0);
    assert!((position(&world, sector.player) - initial_position).dot(forward) < 20.0);
}

#[test]
fn player_is_clamped_at_sector_bounds() {
    let (mut world, sector) = test_sector();
    let bounds = world.resource::<SectorBounds>().half_extents;
    let config = *world.resource::<SimulationConfig>();
    let forward = Vec3::X;
    world.get_mut::<Position>(sector.player).unwrap().0 = Vec3::new(bounds.x - 0.5, 0.0, 0.0);
    world.get_mut::<Velocity>(sector.player).unwrap().0 = forward * config.player_max_speed;
    world.get_mut::<Heading>(sector.player).unwrap().yaw = -core::f32::consts::FRAC_PI_2;
    world.resource_mut::<ControlInput>().throttle = 1.0;

    step(&mut world);

    assert_eq!(position(&world, sector.player).x, bounds.x);
    assert_eq!(velocity(&world, sector.player).x, 0.0);
}

#[test]
fn docking_requires_range_and_can_be_undone() {
    let (mut world, sector) = test_sector();
    let station_entity = sector.stations[0];
    let station_position = position(&world, station_entity);

    request_dock(&mut world);
    step(&mut world);
    assert!(world.get::<DockedTo>(sector.player).is_none());

    world.get_mut::<Position>(sector.player).unwrap().0 = station_position + Vec3::X * 20.0;
    request_dock(&mut world);
    step(&mut world);

    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        station_entity
    );
    assert_eq!(position(&world, sector.player), station_position);
    assert!(
        world
            .resource::<SimulationEvents>()
            .items
            .contains(&SimulationEvent::Docked {
                station: station_entity,
            })
    );

    let docked_heading = heading(&world, sector.player);
    world.resource_mut::<ControlInput>().throttle = 1.0;
    world.resource_mut::<ControlInput>().turn = 1.0;
    world.resource_mut::<ControlInput>().pitch = 1.0;
    step(&mut world);
    assert_eq!(position(&world, sector.player), station_position);
    assert_eq!(velocity(&world, sector.player), Vec3::ZERO);
    assert_eq!(heading(&world, sector.player), docked_heading);

    *world.resource_mut::<ControlInput>() = ControlInput::default();
    request_dock(&mut world);
    step(&mut world);

    let config = *world.resource::<SimulationConfig>();
    assert!(world.get::<DockedTo>(sector.player).is_none());
    assert_eq!(
        position(&world, sector.player),
        station_position + Vec3::Y * config.undock_offset
    );
    assert!(
        world
            .resource::<SimulationEvents>()
            .items
            .contains(&SimulationEvent::Undocked {
                station: station_entity,
            })
    );
}

#[test]
fn docking_uses_full_3d_distance() {
    let (mut world, sector) = test_sector();
    let station_entity = sector.stations[1];
    let station_position = position(&world, station_entity);
    let radius = world.get::<Station>(station_entity).unwrap().docking_radius;

    world.get_mut::<Position>(sector.player).unwrap().0 =
        station_position + Vec3::Y * (radius + 1.0);
    request_dock(&mut world);
    step(&mut world);
    assert!(world.get::<DockedTo>(sector.player).is_none());

    world.get_mut::<Position>(sector.player).unwrap().0 =
        station_position + Vec3::Y * (radius - 1.0);
    request_dock(&mut world);
    step(&mut world);
    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        station_entity
    );
}

#[test]
fn player_turns_and_pitches_with_aligned_velocity() {
    let (mut world, sector) = test_sector();
    let config = *world.resource::<SimulationConfig>();
    let initial_heading = heading(&world, sector.player);
    world.get_mut::<Velocity>(sector.player).unwrap().0 = initial_heading.forward() * 60.0;
    world.resource_mut::<ControlInput>().turn = 1.0;
    world.resource_mut::<ControlInput>().pitch = 1.0;

    step(&mut world);

    let next_heading = heading(&world, sector.player);
    assert!(
        (next_heading.yaw - config.player_turn_speed * config.fixed_delta_seconds).abs() < 1e-5
    );
    assert!(
        (next_heading.pitch - config.player_pitch_speed * config.fixed_delta_seconds).abs() < 1e-5
    );
    let velocity = velocity(&world, sector.player);
    assert!(velocity.length() < 60.0);
    assert!(velocity.normalize().dot(next_heading.forward()) > 0.999);
}

#[test]
fn stations_have_distinct_heights() {
    let (world, sector) = test_sector();
    let heights = sector
        .stations
        .iter()
        .map(|station| position(&world, *station).y);
    assert_eq!(heights.collect::<Vec<_>>(), [0.0, 120.0, -100.0]);
}

#[test]
fn inactive_npc_drifts_without_changing_its_target() {
    let (mut world, sector) = test_sector();
    let npc = sector.npcs[1];
    world.get_mut::<Position>(npc).unwrap().0 = Vec3::new(500.0, 100.0, 300.0);
    world.get_mut::<Velocity>(npc).unwrap().0 = Vec3::new(12.0, 0.0, 0.0);
    *world.get_mut::<Activity>(npc).unwrap() = Activity::Inactive;
    let initial_target = world.get::<NpcShip>(npc).unwrap().target_index;

    step(&mut world);

    assert_eq!(*world.get::<Activity>(npc).unwrap(), Activity::Inactive);
    assert!(position(&world, npc).x > 500.0);
    assert_eq!(position(&world, npc).y, 100.0);
    assert_eq!(
        world.get::<NpcShip>(npc).unwrap().target_index,
        initial_target
    );

    let player_position = position(&world, sector.player);
    world.get_mut::<Position>(npc).unwrap().0 = player_position + Vec3::X * 20.0;
    step(&mut world);
    assert_eq!(*world.get::<Activity>(npc).unwrap(), Activity::Active);
}

#[test]
fn identical_inputs_produce_identical_states() {
    let (mut first, first_sector) = test_sector();
    let (mut second, second_sector) = test_sector();
    first.resource_mut::<ControlInput>().throttle = 0.5;
    first.resource_mut::<ControlInput>().turn = 0.25;
    first.resource_mut::<ControlInput>().pitch = -0.2;
    second.resource_mut::<ControlInput>().throttle = 0.5;
    second.resource_mut::<ControlInput>().turn = 0.25;
    second.resource_mut::<ControlInput>().pitch = -0.2;

    for _ in 0..180 {
        step(&mut first);
        step(&mut second);
    }

    assert_eq!(
        position(&first, first_sector.player),
        position(&second, second_sector.player)
    );
    assert_eq!(
        velocity(&first, first_sector.player),
        velocity(&second, second_sector.player)
    );
    assert_eq!(
        heading(&first, first_sector.player),
        heading(&second, second_sector.player)
    );
    for (first_npc, second_npc) in first_sector.npcs.iter().zip(second_sector.npcs.iter()) {
        assert_eq!(position(&first, *first_npc), position(&second, *second_npc));
        assert_eq!(velocity(&first, *first_npc), velocity(&second, *second_npc));
        assert_eq!(
            first.get::<Activity>(*first_npc),
            second.get::<Activity>(*second_npc)
        );
        assert_eq!(
            first.get::<NpcShip>(*first_npc).unwrap().target_index,
            second.get::<NpcShip>(*second_npc).unwrap().target_index
        );
    }
}

#[test]
fn random_nav_npcs_are_deterministic_and_pick_new_waypoints() {
    let (mut first, first_sector) = test_sector();
    let (mut second, second_sector) = test_sector();
    let seed = 0x4E41_5650_0000_0020;
    let first_spawned = navpoint_simulation::spawn_random_nav_npcs(&mut first, 20, seed);
    let second_spawned = navpoint_simulation::spawn_random_nav_npcs(&mut second, 20, seed);
    assert_eq!(first_spawned.len(), 20);
    assert_eq!(
        first
            .resource::<navpoint_simulation::TestSector>()
            .npcs
            .len(),
        first_sector.npcs.len() + 20
    );
    assert_eq!(
        second
            .resource::<navpoint_simulation::TestSector>()
            .npcs
            .len(),
        second_sector.npcs.len() + 20
    );

    let probe = first_spawned[0];
    let bounds = first.resource::<SectorBounds>().half_extents;
    let initial_target = first.get::<NpcShip>(probe).unwrap().waypoints[1];
    // Place probe right at its current target so the next step chooses a new random point.
    navpoint_simulation::set_motion(&mut first, probe, initial_target, Vec3::ZERO);
    navpoint_simulation::set_motion(&mut second, second_spawned[0], initial_target, Vec3::ZERO);

    for _ in 0..10 {
        step(&mut first);
        step(&mut second);
    }

    let updated_target = first.get::<NpcShip>(probe).unwrap().waypoints[1];
    assert_ne!(updated_target, initial_target);
    assert!(updated_target.x.abs() <= bounds.x);
    assert!(updated_target.y.abs() <= bounds.y);
    assert!(updated_target.z.abs() <= bounds.z);

    for (a, b) in first_spawned.iter().zip(second_spawned.iter()) {
        assert_eq!(position(&first, *a), position(&second, *b));
        assert_eq!(
            first.get::<NpcShip>(*a).unwrap().waypoints,
            second.get::<NpcShip>(*b).unwrap().waypoints
        );
    }
}
