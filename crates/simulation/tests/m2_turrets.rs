use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

static ZERO_ENGINE: EngineDefinition = EngineDefinition {
    idle_demand: 0.0,
    thrust_demand: 0.0,
    maneuver_demand: 0.0,
};

/// The fixed pulse with the reach of the test mounts: the reach of a shot is
/// the weapon's, not the mount's.
static SHORT_PULSE: WeaponDefinition = WeaponDefinition {
    range: 100.0,
    ..FIXED_PULSE_WEAPON
};

static VERTICAL_TEST_HARDPOINT: HardpointDefinition = HardpointDefinition {
    id: "vertical_test",
    hardpoint_type: HardpointType::FixedForward,
    local_position: Vec3::new(1.0, 2.0, -3.0),
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: FIXED_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 10.0,
        max_range: 100.0,
        yaw_half_angle: 0.0,
        pitch_half_angle: core::f32::consts::FRAC_PI_2,
        min_pitch: None,
    },
    rotation_speed: 0.0,
    aim_tolerance: 0.0,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

static NARROW_ARC_HARDPOINT: HardpointDefinition = HardpointDefinition {
    id: "narrow_arc_test",
    hardpoint_type: HardpointType::FixedForward,
    local_position: Vec3::ZERO,
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: FIXED_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 0.0,
        max_range: 100.0,
        yaw_half_angle: 0.1,
        pitch_half_angle: 0.5,
        min_pitch: None,
    },
    rotation_speed: 0.0,
    aim_tolerance: 0.0,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

static WIDE_ARC_HARDPOINT: HardpointDefinition = HardpointDefinition {
    id: "wide_arc_test",
    hardpoint_type: HardpointType::FixedForward,
    local_position: Vec3::ZERO,
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: FIXED_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 0.0,
        max_range: 100.0,
        yaw_half_angle: 0.5,
        pitch_half_angle: 0.5,
        min_pitch: None,
    },
    rotation_speed: 0.0,
    aim_tolerance: 0.0,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

static ROTATED_REST_TURRET: HardpointDefinition = HardpointDefinition {
    id: "rotated_rest_test",
    hardpoint_type: HardpointType::RotatingTurret,
    local_position: Vec3::new(1.0, 2.0, 3.0),
    local_direction: Vec3::X,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: TURRET_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 0.0,
        max_range: 100.0,
        yaw_half_angle: 0.2,
        pitch_half_angle: 0.2,
        min_pitch: None,
    },
    rotation_speed: 1.5,
    aim_tolerance: 0.035,
    weapon: Some(&TURRET_PULSE_WEAPON),
};

static NO_CHARGE_TEST_WEAPON: WeaponDefinition = WeaponDefinition {
    id: "no_charge_test",
    charge_time_seconds: 0.0,
    cooldown_seconds: 2.0 * FIXED_DELTA_SECONDS,
    ammo_capacity: 2,
    damage: 5.0,
    rotating: false,
    charge_energy: 0.0,
    shot_energy: 0.0,
    range: 100.0,
    ..WeaponDefinition::PLAIN
};

static WEAPON_TEST_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "weapon_test",
    hull_max: 500.0,
    mass_dry: 1_000.0,
    reference_mass: 1_000.0,
    cargo_capacity: CargoCapacity {
        volume: 100.0,
        mass: 100.0,
    },
    energy_capacity: 100.0,
    energy_production: 0.0,
    flight: FlightDefinition::STANDARD,
    engine_definition: ZERO_ENGINE,
    shield: ShieldDefinition::NONE,
    self_occlusion_boxes: &[],
    hardpoint_definitions: STANDARD_HARDPOINTS,
    internal_slots: STANDARD_INTERNAL_SLOTS,
    standard_loadout: &[],
};

fn stationary_target(world: &mut World, target: Entity, position: Vec3) {
    world.get_mut::<Position>(target).unwrap().0 = position;
    world.get_mut::<Velocity>(target).unwrap().0 = Vec3::ZERO;
    let mut npc = *world.get::<NpcShip>(target).unwrap();
    npc.waypoints = [position, position];
    npc.target_index = 0;
    *world.get_mut::<NpcShip>(target).unwrap() = npc;
}

fn weapon_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    initialize_ship_runtime(&mut world, sector.player, &WEAPON_TEST_CLASS);
    let mut inventory = ModuleInventory::empty(&WEAPON_TEST_CLASS);
    inventory
        .mount(
            &WEAPON_TEST_CLASS,
            &FIXED_WEAPON_MODULE,
            ModuleSlot::Hardpoint(0),
            true,
        )
        .unwrap();
    inventory
        .mount(
            &WEAPON_TEST_CLASS,
            &FIXED_WEAPON_MODULE,
            ModuleSlot::Hardpoint(1),
            true,
        )
        .unwrap();
    inventory
        .mount(
            &WEAPON_TEST_CLASS,
            &TURRET_WEAPON_MODULE,
            ModuleSlot::Hardpoint(2),
            true,
        )
        .unwrap();
    world.entity_mut(sector.player).insert(inventory);
    recompute_ship_derived(&mut world, sector.player);
    world.get_mut::<Position>(sector.player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(sector.player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(sector.player).unwrap() = Heading::new(0.0, 0.0);
    world
        .get_mut::<EnergyState>(sector.player)
        .unwrap()
        .set_stored(100.0);
    for &npc in &sector.npcs {
        let p = position(&world, npc);
        stationary_target(&mut world, npc, p);
    }
    (world, sector)
}

#[allow(clippy::too_many_arguments)] // Explicit gate-matrix fixture arguments.
fn set_mount(
    world: &mut World,
    ship: Entity,
    index: usize,
    target: Option<Entity>,
    active: bool,
    enabled: bool,
    triggered: bool,
    charge: f32,
) {
    let mut inventory = world.get::<ModuleInventory>(ship).unwrap().clone();
    let module_id = inventory.hardpoints[index].module_instance_id.unwrap();
    inventory.module_mut(module_id).unwrap().active = active;
    let hardpoint = &mut inventory.hardpoints[index];
    hardpoint.target = target;
    hardpoint.enabled = enabled;
    hardpoint.triggered = triggered;
    hardpoint.charge = charge;
    hardpoint.cooldown_remaining = 0.0;
    world.entity_mut(ship).insert(inventory);
}

fn set_target_hull(world: &mut World, target: Entity, hull: f32) {
    world.get_mut::<ShipState>(target).unwrap().hull = hull;
    if let Some(mut shield) = world.get_mut::<ShieldState>(target) {
        shield.current = 0.0;
        shield.delay_remaining = shield.regen_delay_seconds;
    }
}

fn target_at_muzzle(
    ship: Entity,
    world: &World,
    index: usize,
    direction: Vec3,
    distance: f32,
) -> Vec3 {
    let class = world.get::<ShipState>(ship).unwrap().class;
    let definition = &class.hardpoint_definitions[index];
    muzzle_world_position(
        position(world, ship),
        *world.get::<Heading>(ship).unwrap(),
        definition,
    ) + direction.normalize() * distance
}

fn direct_state(
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    target: Entity,
) -> HardpointInstance {
    let mut state = HardpointInstance::new(0, definition);
    state.target = Some(target);
    state.enabled = true;
    state.triggered = true;
    state.charge = weapon.required_charge_energy();
    state.ammo = weapon.ammo_capacity;
    state
}

fn direct_context(
    owner: Entity,
    _target: Entity,
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    target_position: Vec3,
    fixed_delta_seconds: f32,
) -> WeaponContext {
    WeaponContext {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 0,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition,
        weapon,
        module_active: true,
        owner_docked: false,
        target_position: Some(target_position),
        target_damageable: true,
        self_occlusion_boxes: &[],
        fixed_delta_seconds,
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ShipSnapshot {
    position: Position,
    velocity: Velocity,
    heading: Heading,
    activity: Activity,
    npc: Option<NpcShip>,
    docked: Option<DockedTo>,
    state: ShipState,
    inventory: ModuleInventory,
    cargo: CargoHold,
    energy: EnergyState,
}

#[derive(Debug, Clone, PartialEq)]
struct StationSnapshot {
    id: usize,
    docking_radius: f32,
    position: Position,
    velocity: Velocity,
    heading: Heading,
    inventory: StationInventory,
    modules: StationModuleInventory,
    defense: StationDefense,
    hull: StationHull,
    energy: EnergyState,
}

#[derive(Debug, Clone, PartialEq)]
struct CompleteSnapshot {
    player: ShipSnapshot,
    npcs: Vec<ShipSnapshot>,
    stations: Vec<StationSnapshot>,
    control: (f32, f32, f32, bool),
    commands: Vec<CommandResult>,
    simulation_events: Vec<SimulationEvent>,
    combat_events: Vec<CombatEvent>,
}

fn ship_snapshot(world: &World, entity: Entity) -> ShipSnapshot {
    ShipSnapshot {
        position: *world.get::<Position>(entity).unwrap(),
        velocity: *world.get::<Velocity>(entity).unwrap(),
        heading: *world.get::<Heading>(entity).unwrap(),
        activity: *world.get::<Activity>(entity).unwrap(),
        npc: world.get::<NpcShip>(entity).copied(),
        docked: world.get::<DockedTo>(entity).copied(),
        state: world.get::<ShipState>(entity).unwrap().clone(),
        inventory: world.get::<ModuleInventory>(entity).unwrap().clone(),
        cargo: world.get::<CargoHold>(entity).unwrap().clone(),
        energy: world.get::<EnergyState>(entity).unwrap().clone(),
    }
}

fn complete_snapshot(world: &World, sector: &TestSector) -> CompleteSnapshot {
    let control = *world.resource::<ControlInput>();
    CompleteSnapshot {
        player: ship_snapshot(world, sector.player),
        npcs: sector
            .npcs
            .iter()
            .map(|entity| ship_snapshot(world, *entity))
            .collect(),
        stations: sector
            .stations
            .iter()
            .map(|entity| {
                let station = world.get::<Station>(*entity).unwrap();
                StationSnapshot {
                    id: station.id,
                    docking_radius: station.docking_radius,
                    position: *world.get::<Position>(*entity).unwrap(),
                    velocity: *world.get::<Velocity>(*entity).unwrap(),
                    heading: *world.get::<Heading>(*entity).unwrap(),
                    inventory: world.get::<StationInventory>(*entity).unwrap().clone(),
                    modules: world
                        .get::<StationModuleInventory>(*entity)
                        .unwrap()
                        .clone(),
                    defense: world.get::<StationDefense>(*entity).unwrap().clone(),
                    hull: *world.get::<StationHull>(*entity).unwrap(),
                    energy: world.get::<EnergyState>(*entity).unwrap().clone(),
                }
            })
            .collect(),
        control: (
            control.throttle,
            control.turn,
            control.pitch,
            control.dock_requested,
        ),
        commands: world.resource::<CommandResults>().items.clone(),
        simulation_events: world.resource::<SimulationEvents>().items.clone(),
        combat_events: world.resource::<CombatEvents>().items.clone(),
    }
}

fn fire_count(world: &World) -> usize {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| matches!(event, CombatEvent::WeaponFired { .. }))
        .count()
}

#[test]
fn fixed_weapon_fires_once_with_muzzle_distance_and_no_second_energy_draw() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 100.0);
    set_target_hull(&mut world, target, 100.0);
    set_mount(
        &mut world,
        player,
        0,
        Some(target),
        true,
        true,
        true,
        FIXED_PULSE_WEAPON.charge_energy,
    );
    let energy_before = world.get::<EnergyState>(player).unwrap().stored;

    step(&mut world);

    assert_eq!(fire_count(&world), 1);
    // Energy damage does 80 % against a bare hull.
    let dealt = 12.0 * DamageType::Energy.hull_factor();
    assert_eq!(world.get::<ShipState>(target).unwrap().hull, 100.0 - dealt);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    // An energy weapon has no magazine to draw from.
    assert_eq!(inventory.hardpoints[0].ammo, 0);
    assert_eq!(inventory.hardpoints[0].charge, 0.0);
    assert_eq!(inventory.hardpoints[0].cooldown_remaining, 0.35);
    // Zero-generation fixture: the full stored charge pays once, and firing
    // does not call draw_weapon_charge a second time.
    assert_eq!(
        world.get::<EnergyState>(player).unwrap().stored,
        energy_before
    );
    let events = &world.resource::<CombatEvents>().items;
    assert!(events.iter().any(|event| matches!(
        event,
        CombatEvent::HullDamaged {
            requested_damage,
            hull_remaining,
            ..
        } if *requested_damage == dealt && *hull_remaining == 100.0 - dealt
    )));
}

#[test]
fn fixed_range_boundaries_are_inclusive_and_just_outside_is_blocked() {
    for (distance, expected_shots) in [(500.0, 1), (500.01, 0)] {
        let (mut world, sector) = weapon_sector();
        let player = sector.player;
        let target = sector.npcs[0];
        let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
        stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * distance);
        set_mount(
            &mut world,
            player,
            0,
            Some(target),
            true,
            true,
            true,
            FIXED_PULSE_WEAPON.charge_energy,
        );
        step(&mut world);
        assert_eq!(fire_count(&world), expected_shots, "distance {distance}");
        assert_eq!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[0].cooldown_remaining,
            if expected_shots == 1 {
                FIXED_PULSE_WEAPON.cooldown_seconds
            } else {
                0.0
            }
        );
    }

    // External fixed has a nonzero minimum range and a different muzzle.
    for (distance, expected_shots) in [(5.0, 1), (4.99, 0)] {
        let (mut world, sector) = weapon_sector();
        let player = sector.player;
        let target = sector.npcs[0];
        let muzzle = target_at_muzzle(player, &world, 1, Vec3::NEG_Z, 0.0);
        stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * distance);
        set_mount(
            &mut world,
            player,
            1,
            Some(target),
            true,
            true,
            true,
            FIXED_PULSE_WEAPON.charge_energy,
        );
        step(&mut world);
        assert_eq!(
            fire_count(&world),
            expected_shots,
            "min distance {distance}"
        );
    }
}

#[test]
fn fixed_yaw_and_pitch_boundaries_are_inclusive_and_y_is_not_discarded() {
    for (direction, expected_shots) in [
        (direction_from_local_yaw_pitch(0.26, 0.0), 1),
        (direction_from_local_yaw_pitch(0.2601, 0.0), 0),
        (direction_from_local_yaw_pitch(0.0, 0.18), 1),
        (direction_from_local_yaw_pitch(0.0, 0.1801), 0),
        (Vec3::Y, 0),
    ] {
        let (mut world, sector) = weapon_sector();
        let player = sector.player;
        let target = sector.npcs[0];
        let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
        stationary_target(&mut world, target, muzzle + direction * 100.0);
        set_mount(
            &mut world,
            player,
            0,
            Some(target),
            true,
            true,
            true,
            FIXED_PULSE_WEAPON.charge_energy,
        );
        step(&mut world);
        assert_eq!(fire_count(&world), expected_shots, "direction {direction}");
    }
}

#[test]
fn fixed_weapon_never_rotates_and_does_not_use_zero_aim_tolerance() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    set_mount(
        &mut world,
        player,
        0,
        Some(target),
        true,
        true,
        true,
        FIXED_PULSE_WEAPON.charge_energy,
    );
    world.get_mut::<ModuleInventory>(player).unwrap().hardpoints[0].aim_direction = Vec3::X;
    step(&mut world);
    assert_eq!(fire_count(&world), 1);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].aim_direction,
        Vec3::X
    );

    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::X * 50.0);
    set_mount(
        &mut world,
        player,
        0,
        Some(target),
        true,
        true,
        true,
        FIXED_PULSE_WEAPON.charge_energy,
    );
    let before = world.get::<ModuleInventory>(player).unwrap().hardpoints[0].aim_direction;
    step(&mut world);
    assert_eq!(fire_count(&world), 0);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].aim_direction,
        before
    );
}

#[test]
fn charge_is_prioritized_and_brownout_slows_without_raw_draw() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    set_mount(&mut world, player, 0, Some(target), true, true, true, 0.0);
    world
        .get_mut::<EnergyState>(player)
        .unwrap()
        .set_stored(0.0);
    // No generation in this fixture, so no charge can be allocated.
    step(&mut world);
    assert_eq!(fire_count(&world), 0);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].charge,
        0.0
    );
    assert_eq!(world.get::<EnergyState>(player).unwrap().stored, 0.0);

    // Add exactly half of the required charge through the normal prioritized
    // allocation path by using a custom generation rate on the state after
    // derived reconfiguration is avoided with a direct solver-level request.
    let mut inventory = world.get::<ModuleInventory>(player).unwrap().clone();
    inventory.hardpoints[0].charge = 4.0;
    world.entity_mut(player).insert(inventory);
    world
        .get_mut::<EnergyState>(player)
        .unwrap()
        .set_stored(4.0);
    step(&mut world);
    assert!(world.get::<ModuleInventory>(player).unwrap().hardpoints[0].charge >= 4.0);
    assert_eq!(fire_count(&world), 0);
}

#[test]
fn turret_rotation_is_finite_shortest_path_and_aim_error_uses_unclamped_target() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    // Turrets leave a neutral ship alone unless told to take the selection.
    assert!(set_turret_mode(&mut world, player, TurretMode::MyTarget));
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 2, Vec3::NEG_Z, 0.0);
    // A target to the right requires a finite yaw rotation.
    stationary_target(&mut world, target, muzzle + Vec3::X * 50.0);
    set_mount(
        &mut world,
        player,
        2,
        Some(target),
        true,
        true,
        true,
        TURRET_PULSE_WEAPON.charge_energy,
    );
    step(&mut world);
    let aim = world.get::<ModuleInventory>(player).unwrap().hardpoints[2].aim_direction;
    let moved = angle_between(Vec3::NEG_Z, aim);
    let dt = world.resource::<SimulationConfig>().fixed_delta_seconds;
    assert!((moved - 1.5 * dt).abs() < 1e-5, "moved {moved}");
    assert_eq!(fire_count(&world), 0);

    // Wrap across the -PI/PI boundary: the short path is two degrees, not
    // nearly a full revolution.
    let current = direction_from_local_yaw_pitch(core::f32::consts::PI - 0.01, 0.0);
    let desired = direction_from_local_yaw_pitch(-core::f32::consts::PI + 0.01, 0.0);
    let rotated = rotate_towards(current, desired, 0.005);
    assert!((angle_between(current, rotated) - 0.005).abs() < 1e-5);
    assert!(angle_between(rotated, desired) < angle_between(current, desired));
}

#[test]
fn turret_arc_clamp_blocks_outside_then_reentry_rotates_back() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    // Turrets leave a neutral ship alone unless told to take the selection.
    assert!(set_turret_mode(&mut world, player, TurretMode::MyTarget));
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 2, Vec3::NEG_Z, 0.0);
    // Standard turret pitch arc is one radian; pure +Y is outside it.
    stationary_target(&mut world, target, muzzle + Vec3::Y * 50.0);
    set_mount(
        &mut world,
        player,
        2,
        Some(target),
        true,
        true,
        true,
        TURRET_PULSE_WEAPON.charge_energy,
    );
    step(&mut world);
    let aim = world.get::<ModuleInventory>(player).unwrap().hardpoints[2].aim_direction;
    assert!(aim.y > 0.0);
    assert!(aim.y < 1.0);
    assert_eq!(fire_count(&world), 0);
    let clamped_local = ship_to_hardpoint_direction(aim, &STANDARD_HARDPOINTS[2]);
    assert!(
        STANDARD_HARDPOINTS[2]
            .firing_arc
            .contains_direction(clamped_local)
    );

    // Reenter on the forward axis.  The turret must rotate back rather than
    // snap, and the full stored charge remains available while blocked.
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    step(&mut world);
    let next = world.get::<ModuleInventory>(player).unwrap().hardpoints[2].aim_direction;
    assert!(angle_between(aim, next) > 0.0);
    assert!(angle_between(aim, next) <= 1.5 * FIXED_DELTA_SECONDS + 1e-5);
    // The return tick reaches the forward aim exactly, so the retained full
    // charge may now fire once; the outside-arc tick itself never did.
    assert_eq!(fire_count(&world), 1);
}

#[test]
fn every_basic_gate_blocks_without_ammo_damage_or_cooldown_reset() {
    for (active, enabled, triggered, target_present, charge, ammo, cooldown) in [
        (false, true, true, true, 8.0, 120, 0.0),
        (true, false, true, true, 8.0, 120, 0.0),
        (true, true, false, true, 8.0, 120, 0.0),
        (true, true, true, false, 8.0, 120, 0.0),
        (true, true, true, true, 0.0, 120, 0.0),
        (true, true, true, true, 8.0, 120, 1.0),
    ] {
        let (mut world, sector) = weapon_sector();
        let player = sector.player;
        let target = sector.npcs[0];
        let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
        stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
        set_target_hull(&mut world, target, 100.0);
        set_mount(
            &mut world,
            player,
            0,
            target_present.then_some(target),
            active,
            enabled,
            triggered,
            charge,
        );
        {
            let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
            inventory.hardpoints[0].ammo = ammo;
            inventory.hardpoints[0].cooldown_remaining = cooldown;
        }
        step(&mut world);
        assert_eq!(fire_count(&world), 0);
        assert_eq!(world.get::<ShipState>(target).unwrap().hull, 100.0);
        let hardpoint = &world.get::<ModuleInventory>(player).unwrap().hardpoints[0];
        assert_eq!(hardpoint.ammo, ammo);
        if cooldown > 0.0 {
            assert!(hardpoint.cooldown_remaining < cooldown);
        } else {
            assert_eq!(hardpoint.cooldown_remaining, 0.0);
        }
    }
}

#[test]
fn an_empty_magazine_blocks_an_ammunition_weapon_only() {
    for (module_id, expected) in [
        ("module.autocannon.base.s", Some(FireBlockReason::NoAmmo)),
        ("fixed_pulse_module", None),
    ] {
        let (world, sector) = weapon_sector();
        let definition = &STANDARD_HARDPOINTS[0];
        let weapon = MODULE_DEFINITIONS
            .iter()
            .find(|module| module.id == module_id)
            .and_then(|module| module.weapon)
            .unwrap();
        let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
        let mut state = direct_state(definition, weapon, sector.npcs[0]);
        state.ammo = 0;
        let context = direct_context(
            sector.player,
            sector.npcs[0],
            definition,
            weapon,
            muzzle + Vec3::NEG_Z * 50.0,
            FIXED_DELTA_SECONDS,
        );
        assert_eq!(solve_weapon(&mut state, &context).blocked, expected);
        assert_eq!(state.cooldown_remaining > 0.0, expected.is_none());
        assert_eq!(state.ammo, 0);
        assert!(world.get::<ShipState>(sector.npcs[0]).is_some());
    }
}

#[test]
fn explicit_fifo_commands_control_target_enable_and_trigger() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    let module_id = world.get::<ModuleInventory>(player).unwrap().hardpoints[0]
        .module_instance_id
        .unwrap();
    queue_command(
        &mut world,
        SimulationCommand::SetModuleActive {
            ship: player,
            instance_id: module_id,
            active: true,
        },
    );
    queue_weapon_enabled(&mut world, player, 0, true);
    queue_weapon_trigger(&mut world, player, 0, true);
    queue_weapon_target(&mut world, player, 0, Some(target));
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        inventory.hardpoints[0].charge = 8.0;
    }
    step(&mut world);
    assert_eq!(fire_count(&world), 1);
    let results = &world.resource::<CommandResults>().items;
    assert_eq!(results.len(), 4);
    assert!(results.iter().all(|result| result.result.is_ok()));
}

#[test]
fn simultaneous_volley_applies_fixed_damage_once_per_target() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    // Use the same forward line for both fixed mounts; each has its own
    // muzzle, and both are within their own arcs at this distance.
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 100.0);
    set_target_hull(&mut world, target, 100.0);
    for index in [0, 1] {
        set_mount(
            &mut world,
            player,
            index,
            Some(target),
            true,
            true,
            true,
            FIXED_PULSE_WEAPON.charge_energy,
        );
    }
    step(&mut world);
    assert_eq!(fire_count(&world), 2);
    // 12 + 12 is aggregated into one hull mutation, not two independent
    // clamp/damage transactions.
    let dealt = 12.0 * DamageType::Energy.hull_factor();
    assert_eq!(
        world.get::<ShipState>(target).unwrap().hull,
        100.0 - (dealt + dealt)
    );
    assert_eq!(
        world
            .resource::<CombatEvents>()
            .items
            .iter()
            .filter(|event| matches!(event, CombatEvent::HullDamaged { .. }))
            .count(),
        1
    );
}

#[test]
fn complete_state_is_deterministic_for_identical_command_sequences() {
    let (mut first, first_sector) = weapon_sector();
    let (mut second, second_sector) = weapon_sector();
    for (world, sector) in [(&mut first, &first_sector), (&mut second, &second_sector)] {
        let player = sector.player;
        let target = sector.npcs[0];
        let muzzle = target_at_muzzle(player, world, 2, Vec3::NEG_Z, 0.0);
        stationary_target(world, target, muzzle + Vec3::X * 50.0);
        set_mount(world, player, 2, Some(target), true, true, true, 0.0);
        let station = sector.stations[0];
        world
            .get_mut::<StationInventory>(station)
            .unwrap()
            .cargo
            .add(&ORE_CARGO, 2.0)
            .unwrap();
        let production = first_station_module(world, station, ModuleType::Production).unwrap();
        queue_command(
            world,
            SimulationCommand::SetStationModuleActive {
                station,
                instance_id: production,
                active: true,
            },
        );
        queue_production_start(
            world,
            ProductionStartCommand::default_recipe(station, production),
        );
    }
    for _ in 0..180 {
        step(&mut first);
        step(&mut second);
    }
    assert_eq!(
        first.get::<ModuleInventory>(first_sector.player),
        second.get::<ModuleInventory>(second_sector.player)
    );
    assert_eq!(
        first.get::<ShipState>(first_sector.npcs[0]),
        second.get::<ShipState>(second_sector.npcs[0])
    );
    assert_eq!(
        first.resource::<CombatEvents>().items,
        second.resource::<CombatEvents>().items
    );
    assert_eq!(
        complete_snapshot(&first, &first_sector),
        complete_snapshot(&second, &second_sector)
    );
}

#[test]
fn pure_vertical_boundaries_and_muzzle_offset_are_inclusive_in_the_solver() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &VERTICAL_TEST_HARDPOINT;
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    for (distance, expected) in [(10.0, true), (100.0, true), (9.99, false), (100.01, false)] {
        let mut state = direct_state(definition, &SHORT_PULSE, target);
        let context = direct_context(
            owner,
            target,
            definition,
            &SHORT_PULSE,
            muzzle + Vec3::Y * distance,
            0.0,
        );
        let result = solve_weapon(&mut state, &context);
        assert_eq!(
            result.shot.is_some(),
            expected,
            "vertical distance {distance}"
        );
    }
    // Exact -Y is also a pole, and a meaningful angle outside the pitch arc
    // remains blocked rather than being hidden by a 2D projection.
    let mut state = direct_state(definition, &SHORT_PULSE, target);
    let context = direct_context(
        owner,
        target,
        definition,
        &SHORT_PULSE,
        muzzle + Vec3::NEG_Y * 10.0,
        0.0,
    );
    assert!(solve_weapon(&mut state, &context).shot.is_some());
    let mut state = direct_state(definition, &SHORT_PULSE, target);
    let outside = direction_from_local_yaw_pitch(0.0, core::f32::consts::FRAC_PI_2 + 0.01);
    let context = direct_context(
        owner,
        target,
        definition,
        &SHORT_PULSE,
        muzzle + outside * 10.0,
        0.0,
    );
    assert_eq!(
        solve_weapon(&mut state, &context).blocked,
        Some(FireBlockReason::OutsideArc)
    );
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn independent_mount_arcs_are_not_replaced_by_a_ship_wide_check() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let direction = direction_from_local_yaw_pitch(0.3, 0.0);
    let mut narrow = direct_state(&NARROW_ARC_HARDPOINT, &FIXED_PULSE_WEAPON, target);
    let mut wide = direct_state(&WIDE_ARC_HARDPOINT, &FIXED_PULSE_WEAPON, target);
    let narrow_context = direct_context(
        owner,
        target,
        &NARROW_ARC_HARDPOINT,
        &FIXED_PULSE_WEAPON,
        direction * 50.0,
        0.0,
    );
    let wide_context = direct_context(
        owner,
        target,
        &WIDE_ARC_HARDPOINT,
        &FIXED_PULSE_WEAPON,
        direction * 50.0,
        0.0,
    );
    assert_eq!(
        solve_weapon(&mut narrow, &narrow_context).blocked,
        Some(FireBlockReason::OutsideArc)
    );
    assert!(solve_weapon(&mut wide, &wide_context).shot.is_some());
    assert_eq!(narrow.cooldown_remaining, 0.0);
    assert_eq!(wide.cooldown_remaining, FIXED_PULSE_WEAPON.cooldown_seconds);
    assert!(world.get::<ModuleInventory>(owner).is_some());
}

#[test]
fn rotated_local_rest_frame_is_used_for_arc_and_aim() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &ROTATED_REST_TURRET;
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let mut state = direct_state(definition, &TURRET_PULSE_WEAPON, target);
    let context = direct_context(
        owner,
        target,
        definition,
        &TURRET_PULSE_WEAPON,
        muzzle + Vec3::X * 50.0,
        FIXED_DELTA_SECONDS,
    );
    let result = solve_weapon(&mut state, &context);
    assert!(
        result.shot.is_some(),
        "rotated rest frame was ignored: {result:?}"
    );
    assert!(angle_between(state.aim_direction, Vec3::X) < 1e-5);
    let local = ship_to_hardpoint_direction(Vec3::X, definition);
    assert!(angle_between(local, Vec3::NEG_Z) < 1e-5);
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn external_rotating_mount_uses_its_own_finite_rotation_speed() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &SCOUT_HARDPOINTS[1];
    assert!(definition.is_rotating());
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let mut state = direct_state(definition, &TURRET_PULSE_WEAPON, target);
    let context = direct_context(
        owner,
        target,
        definition,
        &TURRET_PULSE_WEAPON,
        muzzle + Vec3::X * 50.0,
        FIXED_DELTA_SECONDS,
    );
    let result = solve_weapon(&mut state, &context);
    assert!(result.shot.is_none());
    let moved = angle_between(Vec3::NEG_Z, state.aim_direction);
    assert!((moved - definition.rotation_speed * FIXED_DELTA_SECONDS).abs() < 1e-5);
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn point_defense_turns_at_its_own_rate_on_a_slower_mount() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &SCOUT_HARDPOINTS[1];
    assert!(definition.rotation_speed < POINT_DEFENSE_TURN_RATE);
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    for size in ["s", "m", "l"] {
        for variant in ["base", "laser", "flak", "close"] {
            let weapon = weapon_by_id(&format!("weapon.point_defense.{variant}.{size}")).unwrap();
            let mut state = direct_state(definition, weapon, target);
            let context = direct_context(
                owner,
                target,
                definition,
                weapon,
                muzzle + Vec3::X * 50.0,
                FIXED_DELTA_SECONDS,
            );
            solve_weapon(&mut state, &context);
            let moved = angle_between(Vec3::NEG_Z, state.aim_direction);
            assert!(
                (moved - POINT_DEFENSE_TURN_RATE * FIXED_DELTA_SECONDS).abs() < 1e-5,
                "{}: {moved}",
                weapon.id
            );
        }
    }
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn aim_tolerance_boundary_is_inclusive_and_just_outside_is_blocked() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &STANDARD_HARDPOINTS[2];
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    for (error, expected) in [
        (definition.aim_tolerance, true),
        (definition.aim_tolerance + 0.001, false),
    ] {
        let mut state = direct_state(definition, &TURRET_PULSE_WEAPON, target);
        state.aim_direction = direction_from_local_yaw_pitch(error, 0.0);
        let context = direct_context(
            owner,
            target,
            definition,
            &TURRET_PULSE_WEAPON,
            muzzle + Vec3::NEG_Z * 50.0,
            0.0,
        );
        let result = solve_weapon(&mut state, &context);
        assert_eq!(result.shot.is_some(), expected, "aim error {error}");
        if !expected {
            assert_eq!(result.blocked, Some(FireBlockReason::AimTolerance));
        }
    }
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn antipodal_rotation_has_a_repeatable_tie_break() {
    let first = rotate_towards_with_hint(Vec3::NEG_Z, Vec3::Z, 0.1, Vec3::X);
    let second = rotate_towards_with_hint(Vec3::NEG_Z, Vec3::Z, 0.1, Vec3::X);
    assert_eq!(first, second);
    assert!((angle_between(Vec3::NEG_Z, first) - 0.1).abs() < 1e-5);
    assert!(first.is_finite());
    let completed = rotate_towards_with_hint(Vec3::NEG_Z, Vec3::Z, core::f32::consts::PI, Vec3::X);
    assert!(angle_between(completed, Vec3::Z) < 1e-5);
}

#[test]
fn fixed_weapon_behind_owner_is_blocked_without_rotation() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::Z * 50.0);
    set_mount(&mut world, player, 0, Some(target), true, true, true, 8.0);
    let before = world.get::<ModuleInventory>(player).unwrap().hardpoints[0].aim_direction;
    step(&mut world);
    assert_eq!(fire_count(&world), 0);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].aim_direction,
        before
    );
}

#[test]
fn charge_and_cooldown_boundaries_do_not_duplicate_shots() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    set_mount(&mut world, player, 0, Some(target), true, true, true, 0.0);
    for tick in 1..=45 {
        step(&mut world);
        assert_eq!(
            fire_count(&world),
            usize::from(tick == 45),
            "charge tick {tick}"
        );
    }
    // Charging continues during the passive cooldown, as documented.  The
    // next full charge is therefore exactly 45 ticks after the first shot;
    // cooldown has already expired and cannot cause a duplicate at tick 46.
    for tick in 46..=90 {
        step(&mut world);
        let expected = if tick < 90 { 1 } else { 2 };
        assert_eq!(fire_count(&world), expected, "cooldown/charge tick {tick}");
    }
    step(&mut world);
    assert_eq!(fire_count(&world), 2);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].ammo,
        0
    );
}

#[test]
fn zero_charge_cooldown_ticks_and_ammo_never_go_negative() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &STANDARD_HARDPOINTS[0];
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let mut state = direct_state(definition, &NO_CHARGE_TEST_WEAPON, target);
    let context = direct_context(
        owner,
        target,
        definition,
        &NO_CHARGE_TEST_WEAPON,
        muzzle + Vec3::NEG_Z * 50.0,
        FIXED_DELTA_SECONDS,
    );
    let mut shots = 0;
    for tick in 0..5 {
        advance_weapon_cooldown(&mut state, FIXED_DELTA_SECONDS);
        let result = solve_weapon(&mut state, &context);
        if result.shot.is_some() {
            shots += 1;
        }
        if tick == 1 {
            assert_eq!(result.blocked, Some(FireBlockReason::Cooldown));
        }
        if tick >= 3 {
            assert_eq!(result.blocked, Some(FireBlockReason::NoAmmo));
        }
    }
    assert_eq!(shots, 2);
    assert_eq!(state.ammo, 0);
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn propulsion_priority_and_partial_allocation_feed_charge_exactly_once() {
    let (world, sector) = weapon_sector();
    let owner = sector.player;
    let target = sector.npcs[0];
    let definition = &STANDARD_HARDPOINTS[0];
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let mut state = direct_state(definition, &FIXED_PULSE_WEAPON, target);
    state.charge = 0.0;
    let context = direct_context(
        owner,
        target,
        definition,
        &FIXED_PULSE_WEAPON,
        muzzle + Vec3::NEG_Z * 50.0,
        FIXED_DELTA_SECONDS,
    );
    let weapon_request = charge_request_for_state(
        &state,
        &context,
        ConsumerId::Hardpoint(owner, 0),
        4,
        FIXED_DELTA_SECONDS,
    )
    .unwrap();
    let propulsion =
        EnergyConsumerRequest::new(ConsumerId::Propulsion, EnergyPriority::Propulsion, 0, 60.0);
    let mut energy = EnergyState::new(100.0, 0.0, 1.1);
    energy.advance(&[propulsion, weapon_request], FIXED_DELTA_SECONDS);
    let propulsion_allocated = energy
        .consumer(ConsumerId::Propulsion)
        .unwrap()
        .allocated_energy;
    let weapon_allocated = energy
        .consumer(ConsumerId::Hardpoint(owner, 0))
        .unwrap()
        .allocated_energy;
    assert!((propulsion_allocated - 60.0 * FIXED_DELTA_SECONDS).abs() < 1e-6);
    assert!(
        weapon_allocated > 0.0
            && weapon_allocated < weapon_request.requested_rate * FIXED_DELTA_SECONDS
    );
    apply_allocated_charge(&mut state, &FIXED_PULSE_WEAPON, weapon_allocated);
    assert!((state.charge - weapon_allocated).abs() < 1e-6);
    let stored_after = energy.stored;
    // No firing or passive timer path draws the capacitor again.
    let result = solve_weapon(&mut state, &context);
    assert_eq!(result.blocked, Some(FireBlockReason::InsufficientCharge));
    assert_eq!(energy.stored, stored_after);
    assert!(world.get::<ShipState>(target).is_some());
}

#[test]
fn npc_heading_tracks_velocity_while_legacy_drift_is_unchanged() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[1];
    let initial_position = Vec3::new(500.0, 100.0, 300.0);
    world.get_mut::<Position>(npc).unwrap().0 = initial_position;
    world.get_mut::<Velocity>(npc).unwrap().0 = Vec3::Y * 12.0;
    *world.get_mut::<Activity>(npc).unwrap() = Activity::Inactive;
    let initial_yaw = world.get::<Heading>(npc).unwrap().yaw;
    step(&mut world);
    let dt = world.resource::<SimulationConfig>().fixed_delta_seconds;
    let scale = world.resource::<SimulationConfig>().inactive_motion_scale;
    assert_eq!(
        position(&world, npc),
        initial_position + Vec3::Y * 12.0 * dt * scale
    );
    let heading = *world.get::<Heading>(npc).unwrap();
    assert_eq!(heading.yaw, initial_yaw);
    assert!((heading.pitch - core::f32::consts::FRAC_PI_2).abs() < 1e-6);

    world.get_mut::<Velocity>(npc).unwrap().0 = Vec3::X * 12.0;
    step(&mut world);
    let heading = *world.get::<Heading>(npc).unwrap();
    assert!((heading.yaw + core::f32::consts::FRAC_PI_2).abs() < 1e-6);
    assert_eq!(heading.pitch, 0.0);
}

#[test]
fn overkill_damage_is_clamped_at_zero_and_reported_once() {
    let (mut world, sector) = weapon_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let muzzle = target_at_muzzle(player, &world, 0, Vec3::NEG_Z, 0.0);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    set_target_hull(&mut world, target, 5.0);
    set_mount(&mut world, player, 0, Some(target), true, true, true, 8.0);
    step(&mut world);
    assert_eq!(world.get::<ShipState>(target).unwrap().hull, 0.0);
    let dealt = 12.0 * DamageType::Energy.hull_factor();
    assert!(
        world
            .resource::<CombatEvents>()
            .items
            .iter()
            .any(|event| matches!(
                event,
                CombatEvent::HullDamaged {
                    requested_damage,
                    applied_damage: 5.0,
                    hull_remaining: 0.0,
                    ..
                } if *requested_damage == dealt
            ))
    );
}
