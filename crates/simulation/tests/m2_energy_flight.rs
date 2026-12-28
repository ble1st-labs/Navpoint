use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

static NO_POWER_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "test_no_power",
    hull_max: 500.0,
    mass_dry: 1_000.0,
    reference_mass: 1_000.0,
    cargo_capacity: CargoCapacity {
        volume: 100.0,
        mass: 100.0,
    },
    energy_capacity: 0.0,
    energy_production: 0.0,
    flight: FlightDefinition::STANDARD,
    engine_definition: EngineDefinition::STANDARD,
    shield: ShieldDefinition::NONE,
    self_occlusion_boxes: &[],
    hardpoint_definitions: &[],
    internal_slots: &[],
    standard_loadout: &[],
};

static PARTIAL_POWER_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "test_partial_power",
    hull_max: 500.0,
    mass_dry: 1_000.0,
    reference_mass: 1_000.0,
    cargo_capacity: CargoCapacity {
        volume: 100.0,
        mass: 100.0,
    },
    energy_capacity: 0.0,
    energy_production: 30.0,
    flight: FlightDefinition::STANDARD,
    engine_definition: EngineDefinition::STANDARD,
    shield: ShieldDefinition::NONE,
    self_occlusion_boxes: &[],
    hardpoint_definitions: &[],
    internal_slots: &[],
    standard_loadout: &[],
};

fn test_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    (world, sector)
}

fn set_class(world: &mut World, ship: Entity, class: &'static ShipClassDefinition) {
    initialize_ship_runtime(world, ship, class);
}

fn dock(world: &mut World, sector: TestSector) {
    let station = sector.stations[0];
    let station_position = position(world, station);
    world.get_mut::<Position>(sector.player).unwrap().0 = station_position;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        station
    );
    *world.resource_mut::<ControlInput>() = ControlInput::default();
}

#[test]
fn first_tick_energy_uses_rates_and_delta_exactly_once() {
    let (mut world, sector) = test_sector();
    world
        .get_mut::<EnergyState>(sector.player)
        .unwrap()
        .set_stored(0.0);
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: 1.0,
        turn: 1.0,
        pitch: 1.0,
        dock_requested: false,
        roll: 0.0,
    };

    step(&mut world);

    let config = *world.resource::<SimulationConfig>();
    let energy = world.get::<EnergyState>(sector.player).unwrap();
    let state = world.get::<ShipState>(sector.player).unwrap();
    let dt = config.fixed_delta_seconds;
    assert_eq!(state.last_propulsion_demand, 90.0);
    assert!((energy.last_generation - 120.0 * dt).abs() < 1e-6);
    assert!((energy.last_requested - 90.0 * dt).abs() < 1e-6);
    assert!((energy.last_allocated - 90.0 * dt).abs() < 1e-6);
    assert!((energy.stored - (120.0 * dt - 90.0 * dt)).abs() < 1e-6);
    assert_eq!(energy.propulsion_supply_ratio, 1.0);
    assert_eq!(state.propulsion_supply_ratio, 1.0);
}

#[test]
fn propulsion_formula_has_no_extra_brake_coefficient_and_docks_to_zero() {
    let engine = &STANDARD_SHIP_CLASS.engine_definition;
    assert_eq!(propulsion_demand_raw(engine, 0.0, 0.0, 0.0, false), 6.0);
    assert_eq!(
        propulsion_demand_raw(engine, -0.5, -0.25, 0.75, false),
        6.0 + 0.5 * 48.0 + (0.25 + 0.75) * 18.0
    );
    assert_eq!(propulsion_demand_raw(engine, 1.0, 1.0, 1.0, true), 0.0);

    let (mut world, sector) = test_sector();
    dock(&mut world, sector.clone());
    let station_position = position(&world, sector.stations[0]);
    let old_heading = *world.get::<Heading>(sector.player).unwrap();
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: 1.0,
        turn: 1.0,
        pitch: 1.0,
        dock_requested: false,
        roll: 0.0,
    };
    step(&mut world);
    assert_eq!(
        world
            .get::<ShipState>(sector.player)
            .unwrap()
            .last_propulsion_demand,
        0.0
    );
    assert_eq!(
        world
            .get::<EnergyState>(sector.player)
            .unwrap()
            .consumer(ConsumerId::Propulsion)
            .unwrap()
            .requested_rate,
        0.0
    );
    assert_eq!(position(&world, sector.player), station_position);
    assert_eq!(*world.get::<Heading>(sector.player).unwrap(), old_heading);
}

#[test]
fn priority_and_definition_order_are_stable_with_partial_allocations() {
    let requests = [
        EnergyConsumerRequest::new(ConsumerId::Custom(0), EnergyPriority::Other, 0, 10.0),
        EnergyConsumerRequest::new(
            ConsumerId::Custom(1),
            EnergyPriority::WeaponsDefense,
            2,
            10.0,
        ),
        EnergyConsumerRequest::new(ConsumerId::Propulsion, EnergyPriority::Propulsion, 0, 5.0),
        EnergyConsumerRequest::new(
            ConsumerId::Custom(2),
            EnergyPriority::RepairProduction,
            0,
            10.0,
        ),
        EnergyConsumerRequest::new(
            ConsumerId::Custom(3),
            EnergyPriority::WeaponsDefense,
            1,
            10.0,
        ),
        EnergyConsumerRequest::new(
            ConsumerId::Custom(4),
            EnergyPriority::WeaponsDefense,
            1,
            10.0,
        ),
    ];
    let mut energy = EnergyState::new(0.0, 32.0, 0.0);
    let report = energy.advance(&requests, 1.0);
    assert_eq!(report.generated_energy, 32.0);
    assert_eq!(report.allocated_energy, 32.0);
    let ids: Vec<_> = energy
        .consumers
        .iter()
        .map(|consumer| consumer.id)
        .collect();
    assert_eq!(
        ids,
        vec![
            ConsumerId::Propulsion,
            ConsumerId::Custom(3),
            ConsumerId::Custom(4),
            ConsumerId::Custom(1),
            ConsumerId::Custom(2),
            ConsumerId::Custom(0),
        ]
    );
    assert_eq!(energy.supply_ratio(ConsumerId::Propulsion), Some(1.0));
    assert_eq!(energy.supply_ratio(ConsumerId::Custom(3)), Some(1.0));
    assert_eq!(energy.supply_ratio(ConsumerId::Custom(4)), Some(1.0));
    assert!((energy.supply_ratio(ConsumerId::Custom(1)).unwrap() - 0.7).abs() < 1e-6);
    assert_eq!(energy.supply_ratio(ConsumerId::Custom(2)), Some(0.0));
    assert_eq!(energy.supply_ratio(ConsumerId::Custom(0)), Some(0.0));
}

#[test]
fn weapon_charge_draw_is_explicit_and_not_repeated_by_energy_advance() {
    let mut energy = EnergyState::new(100.0, 0.0, 100.0);
    assert_eq!(energy.draw_weapon_charge(&FIXED_PULSE_WEAPON), Ok(8.0));
    assert_eq!(energy.stored, 92.0);
    energy.advance(&[], FIXED_DELTA_SECONDS);
    assert_eq!(energy.stored, 92.0);
    assert_eq!(FIXED_PULSE_WEAPON.shot_energy, 0.0);
    assert_eq!(
        energy.draw_energy(f32::NAN),
        Err(EnergyError::InvalidAmount)
    );
    assert_eq!(energy.stored, 92.0);
}

#[derive(Clone, Copy)]
struct LegacyMotion {
    position: Vec3,
    velocity: Vec3,
    heading: Heading,
}

fn legacy_clamp(position: Vec3, velocity: Vec3, bounds: Vec3) -> (Vec3, Vec3) {
    let clamped = position.clamp(-bounds, bounds);
    let mut adjusted = velocity;
    if clamped.x != position.x {
        adjusted.x = 0.0;
    }
    if clamped.y != position.y {
        adjusted.y = 0.0;
    }
    if clamped.z != position.z {
        adjusted.z = 0.0;
    }
    (clamped, adjusted)
}

fn legacy_tick(
    mut motion: LegacyMotion,
    config: SimulationConfig,
    control: ControlInput,
    bounds: Vec3,
) -> LegacyMotion {
    // Rotation is free around the ship's own axes; translation is still M1.
    motion.heading.rotate(
        control.turn.clamp(-1.0, 1.0) * config.player_turn_speed * config.fixed_delta_seconds,
        control.pitch.clamp(-1.0, 1.0) * config.player_pitch_speed * config.fixed_delta_seconds,
        0.0,
    );
    let throttle = control.throttle.clamp(-1.0, 1.0);
    let current_speed = motion.velocity.length();
    let speed = if throttle > 0.0 {
        (current_speed + throttle * config.player_acceleration * config.fixed_delta_seconds)
            .min(config.player_max_speed)
    } else if throttle < 0.0 {
        (current_speed
            + throttle * config.player_brake_input_deceleration * config.fixed_delta_seconds)
            .max(0.0)
    } else {
        (current_speed - config.player_brake_deceleration * config.fixed_delta_seconds).max(0.0)
    };
    motion.velocity = motion.heading.forward() * speed;
    let next_position = motion.position + motion.velocity * config.fixed_delta_seconds;
    let (next_position, next_velocity) = legacy_clamp(next_position, motion.velocity, bounds);
    motion.position = next_position;
    motion.velocity = next_velocity;
    motion
}

#[test]
fn standard_full_supply_matches_legacy_motion_bit_for_bit() {
    let (mut world, sector) = test_sector();
    let config = *world.resource::<SimulationConfig>();
    let bounds = world.resource::<SectorBounds>().half_extents;
    let mut legacy = LegacyMotion {
        position: position(&world, sector.player),
        velocity: velocity(&world, sector.player),
        heading: *world.get::<Heading>(sector.player).unwrap(),
    };

    for index in 0..240 {
        let control = match index {
            0..=59 => ControlInput {
                throttle: 1.0,
                turn: 0.0,
                pitch: 0.0,
                dock_requested: false,
                roll: 0.0,
            },
            60..=119 => ControlInput {
                throttle: 0.25,
                turn: -0.9,
                pitch: 0.2,
                dock_requested: false,
                roll: 0.0,
            },
            // Gentle enough not to reach the standstill, where reversing begins.
            120..=179 => ControlInput {
                throttle: -0.1,
                turn: 0.4,
                pitch: -0.3,
                dock_requested: false,
                roll: 0.0,
            },
            _ => ControlInput::default(),
        };
        *world.resource_mut::<ControlInput>() = control;
        legacy = legacy_tick(legacy, config, control, bounds);
        step(&mut world);
        assert_eq!(
            position(&world, sector.player),
            legacy.position,
            "tick {index}"
        );
        assert_eq!(
            velocity(&world, sector.player),
            legacy.velocity,
            "tick {index}"
        );
        assert_eq!(
            *world.get::<Heading>(sector.player).unwrap(),
            legacy.heading,
            "tick {index}"
        );
        assert_eq!(
            world
                .get::<EnergyState>(sector.player)
                .unwrap()
                .propulsion_supply_ratio,
            1.0
        );
    }
}

#[test]
fn standard_supply_stays_one_for_sustained_max_and_a15_profile() {
    let (mut world, sector) = test_sector();
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: 1.0,
        turn: 1.0,
        pitch: 1.0,
        dock_requested: false,
        roll: 0.0,
    };
    for _ in 0..600 {
        step(&mut world);
        assert_eq!(
            world
                .get::<EnergyState>(sector.player)
                .unwrap()
                .propulsion_supply_ratio,
            1.0
        );
    }

    let (mut world, sector) = test_sector();
    for _ in 0..180 {
        *world.resource_mut::<ControlInput>() = ControlInput {
            throttle: 0.25,
            turn: 0.0,
            pitch: 0.0,
            dock_requested: false,
            roll: 0.0,
        };
        step(&mut world);
    }
    for _ in 0..3_600 {
        *world.resource_mut::<ControlInput>() = ControlInput {
            throttle: 0.25,
            turn: -0.919_224_56,
            pitch: 1.972_056_8e-7,
            dock_requested: false,
            roll: 0.0,
        };
        step(&mut world);
        assert_eq!(
            world
                .get::<EnergyState>(sector.player)
                .unwrap()
                .propulsion_supply_ratio,
            1.0
        );
    }
    *world.resource_mut::<ControlInput>() = ControlInput::default();
    for _ in 0..180 {
        step(&mut world);
        assert_eq!(
            world
                .get::<EnergyState>(sector.player)
                .unwrap()
                .propulsion_supply_ratio,
            1.0
        );
    }
    assert_eq!(velocity(&world, sector.player), Vec3::ZERO);
}

#[test]
fn partial_supply_scales_rates_and_is_deterministic() {
    let (mut first, first_sector) = test_sector();
    let (mut second, second_sector) = test_sector();
    set_class(&mut first, first_sector.player, &PARTIAL_POWER_CLASS);
    set_class(&mut second, second_sector.player, &PARTIAL_POWER_CLASS);
    let control = ControlInput {
        throttle: 1.0,
        turn: 1.0,
        pitch: 1.0,
        dock_requested: false,
        roll: 0.0,
    };
    *first.resource_mut::<ControlInput>() = control;
    *second.resource_mut::<ControlInput>() = control;
    step(&mut first);
    step(&mut second);

    let dt = first.resource::<SimulationConfig>().fixed_delta_seconds;
    let ratio = first
        .get::<EnergyState>(first_sector.player)
        .unwrap()
        .propulsion_supply_ratio;
    assert!((ratio - 1.0 / 3.0).abs() < 1e-6);
    let heading = *first.get::<Heading>(first_sector.player).unwrap();
    assert!((heading.yaw - 2.5 * ratio * dt).abs() < 1e-6);
    assert!((heading.pitch - 1.8 * ratio * dt).abs() < 1e-6);
    let expected_speed = 480.0 * ratio * dt;
    assert!((velocity(&first, first_sector.player).length() - expected_speed).abs() < 1e-5);
    assert_eq!(
        position(&first, first_sector.player),
        position(&second, second_sector.player)
    );
    assert_eq!(
        velocity(&first, first_sector.player),
        velocity(&second, second_sector.player)
    );
    assert_eq!(
        first.get::<Heading>(first_sector.player),
        second.get::<Heading>(second_sector.player)
    );
}

#[test]
fn zero_supply_preserves_velocity_vector_and_heading_while_drifting() {
    let (mut world, sector) = test_sector();
    set_class(&mut world, sector.player, &NO_POWER_CLASS);
    let initial_position = Vec3::new(10.0, 20.0, 30.0);
    let initial_velocity = Vec3::new(12.0, -3.0, 7.0);
    let initial_heading = Heading::new(0.4, 0.2);
    world.get_mut::<Position>(sector.player).unwrap().0 = initial_position;
    world.get_mut::<Velocity>(sector.player).unwrap().0 = initial_velocity;
    *world.get_mut::<Heading>(sector.player).unwrap() = initial_heading;
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: 1.0,
        turn: 1.0,
        pitch: 1.0,
        dock_requested: false,
        roll: 0.0,
    };

    step(&mut world);

    let dt = world.resource::<SimulationConfig>().fixed_delta_seconds;
    assert_eq!(
        world
            .get::<EnergyState>(sector.player)
            .unwrap()
            .propulsion_supply_ratio,
        0.0
    );
    assert_eq!(velocity(&world, sector.player), initial_velocity);
    assert_eq!(
        *world.get::<Heading>(sector.player).unwrap(),
        initial_heading
    );
    assert_eq!(
        position(&world, sector.player),
        initial_position + initial_velocity * dt
    );
}

#[test]
fn zero_supply_still_clamps_sector_bounds() {
    let (mut world, sector) = test_sector();
    set_class(&mut world, sector.player, &NO_POWER_CLASS);
    let bounds = world.resource::<SectorBounds>().half_extents;
    let initial_position = Vec3::new(bounds.x - 0.1, 2.0, 3.0);
    let initial_velocity = Vec3::new(20.0, 4.0, -3.0);
    world.get_mut::<Position>(sector.player).unwrap().0 = initial_position;
    world.get_mut::<Velocity>(sector.player).unwrap().0 = initial_velocity;
    let initial_heading = Heading::new(-0.2, 0.1);
    *world.get_mut::<Heading>(sector.player).unwrap() = initial_heading;
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: 1.0,
        turn: 1.0,
        pitch: 1.0,
        dock_requested: false,
        roll: 0.0,
    };
    step(&mut world);
    let dt = world.resource::<SimulationConfig>().fixed_delta_seconds;
    let next = position(&world, sector.player);
    assert_eq!(next.x, bounds.x);
    assert_eq!(next.y, initial_position.y + initial_velocity.y * dt);
    assert_eq!(next.z, initial_position.z + initial_velocity.z * dt);
    assert_eq!(velocity(&world, sector.player).x, 0.0);
    assert_eq!(velocity(&world, sector.player).y, initial_velocity.y);
    assert_eq!(velocity(&world, sector.player).z, initial_velocity.z);
    assert_eq!(
        *world.get::<Heading>(sector.player).unwrap(),
        initial_heading
    );
}

#[test]
fn mass_factor_scales_all_six_plan_values_linearly() {
    let effective = FlightDefinition::STANDARD.effective(0.5, 1.0);
    assert_eq!(effective.acceleration, 240.0);
    assert_eq!(effective.max_speed, 160.0);
    assert_eq!(effective.brake_deceleration, 80.0);
    assert_eq!(effective.brake_input_deceleration, 240.0);
    assert_eq!(effective.turn_speed, 1.25);
    assert_eq!(effective.pitch_speed, 0.9);
    assert_eq!(effective.max_pitch, 1.2);
    let partial = FlightDefinition::STANDARD.effective(0.5, 0.25);
    assert_eq!(partial.acceleration, 60.0);
    assert_eq!(partial.max_speed, 160.0);
    assert_eq!(partial.brake_deceleration, 20.0);
    assert_eq!(partial.brake_input_deceleration, 60.0);
    assert_eq!(partial.turn_speed, 0.3125);
    assert_eq!(partial.pitch_speed, 0.225);
}

#[test]
fn partial_supply_scales_brake_input_without_reversing() {
    let (mut world, sector) = test_sector();
    set_class(&mut world, sector.player, &PARTIAL_POWER_CLASS);
    let initial_heading = Heading::new(0.0, 0.0);
    *world.get_mut::<Heading>(sector.player).unwrap() = initial_heading;
    world.get_mut::<Velocity>(sector.player).unwrap().0 = initial_heading.forward() * 60.0;
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: -1.0,
        turn: 0.0,
        pitch: 0.0,
        dock_requested: false,
        roll: 0.0,
    };

    step(&mut world);

    let ratio = world
        .get::<EnergyState>(sector.player)
        .unwrap()
        .propulsion_supply_ratio;
    assert!((ratio - 30.0 / 54.0).abs() < 1e-6);
    let dt = world.resource::<SimulationConfig>().fixed_delta_seconds;
    let expected_speed = (60.0 - 480.0 * ratio * dt).max(0.0);
    let velocity = velocity(&world, sector.player);
    assert!((velocity.length() - expected_speed).abs() < 1e-5);
    assert!(velocity.dot(initial_heading.forward()) >= 0.0);
    assert_eq!(
        *world.get::<Heading>(sector.player).unwrap(),
        initial_heading
    );
}
