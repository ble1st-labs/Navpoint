use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use navpoint_simulation::{
    Activity, ControlInput, DockedTo, NpcShip, Position, SectorBounds, SimulationConfig,
    SimulationEvent, SimulationEvents, TestSector, Velocity, spawn_test_sector, step,
};

fn test_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = *world.resource::<TestSector>();
    (world, sector)
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn velocity(world: &World, entity: Entity) -> Vec2 {
    world.get::<Velocity>(entity).unwrap().0
}

fn request_dock(world: &mut World) {
    world.resource_mut::<ControlInput>().dock_requested = true;
}

#[test]
fn player_accelerates_with_fixed_step() {
    let (mut world, sector) = test_sector();
    let config = *world.resource::<SimulationConfig>();
    let initial_position = position(&world, sector.player);
    world.resource_mut::<ControlInput>().thrust = Vec2::X;

    step(&mut world);

    let expected_velocity = config.player_acceleration * config.fixed_delta_seconds;
    assert!((velocity(&world, sector.player).x - expected_velocity).abs() < 1e-5);
    assert!(position(&world, sector.player).x > initial_position.x);
}

#[test]
fn player_is_clamped_at_sector_bounds() {
    let (mut world, sector) = test_sector();
    let bounds = world.resource::<SectorBounds>().half_extents;
    let config = *world.resource::<SimulationConfig>();
    world.get_mut::<Position>(sector.player).unwrap().0 = Vec2::new(bounds.x - 0.5, 0.0);
    world.get_mut::<Velocity>(sector.player).unwrap().0 = Vec2::new(config.player_max_speed, 0.0);
    world.resource_mut::<ControlInput>().thrust = Vec2::X;

    step(&mut world);

    assert_eq!(position(&world, sector.player).x, bounds.x);
    assert_eq!(velocity(&world, sector.player).x, 0.0);
}

#[test]
fn docking_requires_range_and_can_be_reversed() {
    let (mut world, sector) = test_sector();
    let station_position = position(&world, sector.station);

    request_dock(&mut world);
    step(&mut world);
    assert!(world.get::<DockedTo>(sector.player).is_none());

    world.get_mut::<Position>(sector.player).unwrap().0 = station_position + Vec2::new(20.0, 0.0);
    request_dock(&mut world);
    step(&mut world);

    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        sector.station
    );
    assert_eq!(position(&world, sector.player), station_position);
    assert!(
        world
            .resource::<SimulationEvents>()
            .items
            .contains(&SimulationEvent::Docked {
                station: sector.station,
            })
    );

    world.resource_mut::<ControlInput>().thrust = Vec2::X;
    step(&mut world);
    assert_eq!(position(&world, sector.player), station_position);
    assert_eq!(velocity(&world, sector.player), Vec2::ZERO);

    world.resource_mut::<ControlInput>().thrust = Vec2::ZERO;
    request_dock(&mut world);
    step(&mut world);

    let config = *world.resource::<SimulationConfig>();
    assert!(world.get::<DockedTo>(sector.player).is_none());
    assert_eq!(
        position(&world, sector.player),
        station_position + Vec2::Y * config.undock_offset
    );
    assert!(
        world
            .resource::<SimulationEvents>()
            .items
            .contains(&SimulationEvent::Undocked {
                station: sector.station,
            })
    );
}

#[test]
fn inactive_npc_drifts_without_changing_its_target() {
    let (mut world, sector) = test_sector();
    let npc = sector.npcs[1];
    world.get_mut::<Position>(npc).unwrap().0 = Vec2::new(500.0, 300.0);
    world.get_mut::<Velocity>(npc).unwrap().0 = Vec2::new(12.0, 0.0);
    *world.get_mut::<Activity>(npc).unwrap() = Activity::Inactive;
    let initial_target = world.get::<NpcShip>(npc).unwrap().target_index;

    step(&mut world);

    assert_eq!(*world.get::<Activity>(npc).unwrap(), Activity::Inactive);
    assert!(position(&world, npc).x > 500.0);
    assert_eq!(
        world.get::<NpcShip>(npc).unwrap().target_index,
        initial_target
    );

    let player_position = position(&world, sector.player);
    world.get_mut::<Position>(npc).unwrap().0 = player_position + Vec2::new(20.0, 0.0);
    step(&mut world);
    assert_eq!(*world.get::<Activity>(npc).unwrap(), Activity::Active);
}

#[test]
fn identical_inputs_produce_identical_states() {
    let (mut first, first_sector) = test_sector();
    let (mut second, second_sector) = test_sector();
    first.resource_mut::<ControlInput>().thrust = Vec2::new(0.5, 0.25);
    second.resource_mut::<ControlInput>().thrust = Vec2::new(0.5, 0.25);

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
