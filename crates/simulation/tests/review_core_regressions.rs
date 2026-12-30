use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

static ZERO_ENGINE: EngineDefinition = EngineDefinition {
    idle_demand: 0.0,
    thrust_demand: 0.0,
    maneuver_demand: 0.0,
};

static TIMING_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "review_timing",
    hull_max: 500.0,
    mass_dry: 1_000.0,
    reference_mass: 1_000.0,
    cargo_capacity: CargoCapacity {
        volume: 100.0,
        mass: 100.0,
    },
    energy_capacity: 100.0,
    energy_production: 24.0,
    flight: FlightDefinition::STANDARD,
    engine_definition: ZERO_ENGINE,
    shield: ShieldDefinition::NONE,
    self_occlusion_boxes: &[],
    hardpoint_definitions: STANDARD_HARDPOINTS,
    internal_slots: STANDARD_INTERNAL_SLOTS,
    standard_loadout: &[],
};

static COOLDOWN_WEAPON_IDS: &[&str] = &["review_cooldown"];
static COOLDOWN_WEAPON: WeaponDefinition = WeaponDefinition {
    id: "review_cooldown",
    charge_time_seconds: 0.0,
    cooldown_seconds: 0.1,
    ammo_capacity: 8,
    damage: 1.0,
    rotating: false,
    charge_energy: 0.0,
    shot_energy: 0.0,
    range: 100.0,
    ..WeaponDefinition::PLAIN
};

static COOLDOWN_HARDPOINTS: &[HardpointDefinition] = &[HardpointDefinition {
    id: "review_cooldown_mount",
    hardpoint_type: HardpointType::FixedForward,
    local_position: Vec3::ZERO,
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: COOLDOWN_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 0.0,
        max_range: 100.0,
        yaw_half_angle: 0.5,
        pitch_half_angle: 0.5,
        min_pitch: None,
    },
    rotation_speed: 0.0,
    aim_tolerance: 0.0,
    weapon: Some(&COOLDOWN_WEAPON),
}];

static COOLDOWN_MODULE: ModuleDefinition = ModuleDefinition {
    id: "review_cooldown_module",
    module_type: ModuleType::Weapon,
    size: ModuleSize::Small,
    mass: 1.0,
    hull_max: 1.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::WeaponsDefense,
    definition_order: 90,
    compatible_hardpoint_types: FIXED_WEAPON_MOUNTS,
    activation_rules: ActivationRules::DISABLED,
    weapon: Some(&COOLDOWN_WEAPON),
};

static COOLDOWN_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "review_cooldown_class",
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
    engine_definition: ZERO_ENGINE,
    shield: ShieldDefinition::NONE,
    self_occlusion_boxes: &[],
    hardpoint_definitions: COOLDOWN_HARDPOINTS,
    internal_slots: &[],
    standard_loadout: &[],
};

static ROTATED_FIXED_HARDPOINTS: &[HardpointDefinition] = &[HardpointDefinition {
    id: "review_rotated_fixed",
    hardpoint_type: HardpointType::FixedForward,
    local_position: Vec3::ZERO,
    local_direction: Vec3::X,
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
}];

static ROTATED_FIXED_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "review_rotated_fixed_class",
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
    hardpoint_definitions: ROTATED_FIXED_HARDPOINTS,
    internal_slots: &[],
    standard_loadout: &[],
};

fn test_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    (world, sector)
}

fn dock(world: &mut World, sector: TestSector, station: Entity) {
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

fn stationary_target(world: &mut World, target: Entity, at: Vec3) {
    world.get_mut::<Position>(target).unwrap().0 = at;
    world.get_mut::<Velocity>(target).unwrap().0 = Vec3::ZERO;
    let mut npc = *world.get::<NpcShip>(target).unwrap();
    npc.waypoints = [at, at];
    npc.target_index = 0;
    *world.get_mut::<NpcShip>(target).unwrap() = npc;
}

fn fire_count(world: &World) -> usize {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| matches!(event, CombatEvent::WeaponFired { .. }))
        .count()
}

fn ship_module_id(world: &World, ship: Entity, definition_id: &str) -> u64 {
    world
        .get::<ModuleInventory>(ship)
        .unwrap()
        .modules
        .iter()
        .find(|module| module.definition.id == definition_id)
        .unwrap()
        .instance_id
}

fn setup_timing_turret() -> (World, TestSector, Entity) {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    initialize_ship_runtime(&mut world, player, &TIMING_CLASS);
    // The turret takes the selected neutral target only in this mode.
    assert!(set_turret_mode(&mut world, player, TurretMode::MyTarget));
    let mut inventory = ModuleInventory::empty(&TIMING_CLASS);
    inventory
        .mount(
            &TIMING_CLASS,
            &TURRET_WEAPON_MODULE,
            ModuleSlot::Hardpoint(2),
            true,
        )
        .unwrap();
    world.entity_mut(player).insert(inventory);
    recompute_ship_derived(&mut world, player);
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    let target = sector.npcs[0];
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), &STANDARD_HARDPOINTS[2]);
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    world.get_mut::<ShipState>(target).unwrap().hull = 100.0;
    let module_id = world.get::<ModuleInventory>(player).unwrap().hardpoints[2]
        .module_instance_id
        .unwrap();
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
        let hardpoint = &mut inventory.hardpoints[2];
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.target = Some(target);
        hardpoint.charge = 0.0;
        hardpoint.cooldown_remaining = 0.0;
    }
    world
        .get_mut::<EnergyState>(player)
        .unwrap()
        .set_stored(0.0);
    (world, sector, target)
}

fn setup_cooldown_ship() -> (World, TestSector, Entity) {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    initialize_ship_runtime(&mut world, player, &COOLDOWN_CLASS);
    let mut inventory = ModuleInventory::empty(&COOLDOWN_CLASS);
    inventory
        .mount(
            &COOLDOWN_CLASS,
            &COOLDOWN_MODULE,
            ModuleSlot::Hardpoint(0),
            true,
        )
        .unwrap();
    world.entity_mut(player).insert(inventory);
    recompute_ship_derived(&mut world, player);
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    let target = sector.npcs[0];
    stationary_target(&mut world, target, Vec3::NEG_Z * 50.0);
    world.get_mut::<ShipState>(target).unwrap().hull = 100.0;
    let module_id = world.get::<ModuleInventory>(player).unwrap().hardpoints[0]
        .module_instance_id
        .unwrap();
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
        let hardpoint = &mut inventory.hardpoints[0];
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.target = Some(target);
    }
    (world, sector, target)
}

#[test]
fn stowed_reinstall_preserves_damaged_partial_fired_weapon_state_and_mass() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone(), sector.stations[0]);
    let id = ship_module_id(&world, player, "turret_pulse_module");
    let mass_before = world.get::<ShipState>(player).unwrap().total_mass;
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        inventory.module_mut(id).unwrap().hull -= 7.0;
        let hardpoint = &mut inventory.hardpoints[2];
        hardpoint.ammo = 37;
        hardpoint.charge = 5.25;
        hardpoint.cooldown_remaining = 0.2;
        hardpoint.aim_direction = direction_from_local_yaw_pitch(0.4, -0.2);
    }
    let removed = unmount_module(&mut world, player, id).unwrap();
    assert_eq!(removed.instance_id, id);
    assert_eq!(removed.hull, TURRET_WEAPON_MODULE.hull_max - 7.0);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert_eq!(inventory.stowed_instances().len(), 1);
    assert_eq!(inventory.hardpoints[2].ammo, 0);
    assert_eq!(inventory.hardpoints[2].charge, 0.0);
    assert_eq!(
        world.get::<ShipState>(player).unwrap().total_mass,
        mass_before - TURRET_WEAPON_MODULE.mass
    );

    // The ordinary mount path also reuses the exact compatible stowed instance.
    let reinstalled = mount_module_at(&mut world, player, &TURRET_WEAPON_MODULE, 2).unwrap();
    assert_eq!(reinstalled, id);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert!(inventory.stowed_instances().is_empty());
    assert_eq!(inventory.module(id).unwrap().hull, removed.hull);
    let hardpoint = &inventory.hardpoints[2];
    assert_eq!(hardpoint.ammo, 37);
    assert_eq!(hardpoint.charge, 5.25);
    assert_eq!(hardpoint.cooldown_remaining, 0.2);
    assert_eq!(
        hardpoint.aim_direction,
        direction_from_local_yaw_pitch(0.4, -0.2)
    );
    assert_eq!(
        world.get::<ShipState>(player).unwrap().total_mass,
        mass_before
    );
}

#[test]
fn explicit_reinstall_and_capacitor_preflight_are_atomic() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone(), sector.stations[0]);
    let capacitor = ship_module_id(&world, player, "standard_capacitor");
    world
        .get_mut::<EnergyState>(player)
        .unwrap()
        .set_stored(240.0);
    let before_inventory = world.get::<ModuleInventory>(player).unwrap().clone();
    let before_energy = world.get::<EnergyState>(player).unwrap().clone();
    assert_eq!(
        unmount_module(&mut world, player, capacitor),
        Err(ModuleError::EnergyCapacityExceeded)
    );
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap(),
        &before_inventory
    );
    assert_eq!(world.get::<EnergyState>(player).unwrap(), &before_energy);

    world
        .get_mut::<EnergyState>(player)
        .unwrap()
        .set_stored(100.0);
    unmount_module(&mut world, player, capacitor).unwrap();
    assert_eq!(world.get::<EnergyState>(player).unwrap().capacity, 120.0);
    assert_eq!(world.get::<EnergyState>(player).unwrap().stored, 100.0);
    assert_eq!(
        reinstall_module(&mut world, player, capacitor),
        Ok(capacitor)
    );
    assert_eq!(world.get::<EnergyState>(player).unwrap().capacity, 240.0);
    assert_eq!(world.get::<EnergyState>(player).unwrap().stored, 100.0);
}

fn assert_arc_route(current: Vec3, desired: Vec3) {
    let arc = STANDARD_HARDPOINTS[2].firing_arc;
    let mut first = current;
    let mut second = current;
    let mut reached = false;
    for tick in 0..1_000 {
        let next_first = rotate_towards_in_arc(first, desired, 0.025, &arc, Vec3::X);
        let next_second = rotate_towards_in_arc(second, desired, 0.025, &arc, Vec3::X);
        assert_eq!(next_first, next_second, "nondeterministic tick {tick}");
        assert!(
            arc.contains_direction(next_first),
            "outside arc at tick {tick}: {next_first:?}"
        );
        assert!(
            angle_between(first, next_first) <= 0.025 + 1e-5,
            "overshoot at tick {tick}"
        );
        first = next_first;
        second = next_second;
        if angle_between(first, desired) < 1e-5 {
            reached = true;
            break;
        }
    }
    assert!(reached, "route did not finish: {first:?} vs {desired:?}");
}

#[test]
fn arc_rotation_boundary_to_boundary_full_3d_checks_every_intermediate() {
    assert_arc_route(
        direction_from_local_yaw_pitch(-2.1, 0.0),
        direction_from_local_yaw_pitch(2.1, 0.0),
    );
    assert_arc_route(
        direction_from_local_yaw_pitch(-2.1, 1.0),
        direction_from_local_yaw_pitch(2.1, 0.0),
    );
    assert_arc_route(
        direction_from_local_yaw_pitch(2.1, 1.0),
        direction_from_local_yaw_pitch(-2.1, 0.0),
    );
    assert_arc_route(
        direction_from_local_yaw_pitch(-2.9, 0.2),
        direction_from_local_yaw_pitch(2.9, 0.8),
    );
}

#[test]
fn arc_route_matrix_covers_wrap_and_narrow_pitch_boundaries() {
    for (yaw_limit, pitch_limit) in [(3.0, 0.2), (2.5, 1.2), (2.1, 0.01), (2.1, 0.0)] {
        let arc = FiringArc {
            min_range: 0.0,
            max_range: 100.0,
            yaw_half_angle: yaw_limit,
            pitch_half_angle: pitch_limit,
            min_pitch: None,
        };
        for (current_yaw, current_pitch, desired_yaw, desired_pitch) in [
            (-yaw_limit, pitch_limit, yaw_limit, -pitch_limit),
            (yaw_limit, -pitch_limit, -yaw_limit, pitch_limit),
            (-yaw_limit, 0.0, yaw_limit, 0.0),
        ] {
            let current = direction_from_local_yaw_pitch(current_yaw, current_pitch);
            let desired = direction_from_local_yaw_pitch(desired_yaw, desired_pitch);
            let mut aim = current;
            let mut reached = false;
            for tick in 0..2_000 {
                let next = rotate_towards_in_arc(aim, desired, 0.025, &arc, Vec3::X);
                assert!(arc.contains_direction(next), "matrix exit at tick {tick}");
                assert!(angle_between(aim, next) <= 0.025 + 1e-5);
                aim = next;
                if angle_between(aim, desired) < 1e-5 {
                    reached = true;
                    break;
                }
            }
            assert!(
                reached,
                "matrix stalled yaw={yaw_limit} pitch={pitch_limit}: {aim:?} -> {desired:?}"
            );
        }
    }
}

#[test]
fn solver_clamped_boundary_route_keeps_every_full_3d_aim_inside_arc() {
    let definition = &STANDARD_HARDPOINTS[2];
    let owner = Entity::from_bits(2);
    let target = Entity::from_bits(1);
    let mut state = HardpointInstance::new(2, definition);
    state.enabled = true;
    state.triggered = true;
    state.target = Some(target);
    state.ammo = u32::MAX;
    state.aim_direction = direction_from_local_yaw_pitch(-2.1, 1.0);
    // The original target is outside both angular limits.  The solver must
    // route toward the clamped (+2.1, +1.0) boundary, never along the short
    // great-circle arc through the excluded rear hemisphere.
    let desired = direction_from_local_yaw_pitch(core::f32::consts::PI, 1.4);
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let context = WeaponContext {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 2,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition,
        weapon: &TURRET_PULSE_WEAPON,
        module_active: true,
        owner_docked: false,
        target_position: Some(muzzle + desired * 50.0),
        target_damageable: true,
        self_occlusion_boxes: &[],
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };
    let clamped = clamp_direction_to_arc(desired, &definition.firing_arc);
    let mut reached = false;
    for tick in 0..1_000 {
        state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
        state.cooldown_remaining = 0.0;
        let previous = state.aim_direction;
        let result = solve_weapon(&mut state, &context);
        let local = ship_to_hardpoint_direction(state.aim_direction, definition);
        assert!(
            definition.firing_arc.contains_direction(local),
            "solver left arc at tick {tick}: {local:?}"
        );
        assert!(angle_between(previous, state.aim_direction) <= 0.025 + 1e-5);
        assert!(result.shot.is_none(), "outside target fired at tick {tick}");
        if angle_between(local, clamped) < 1e-5 {
            reached = true;
            break;
        }
    }
    assert!(reached, "clamped solver route stalled at {state:?}");
}

#[test]
fn standard_turret_public_step_charges_on_tick_66_not_67() {
    let (mut world, sector, _target) = setup_timing_turret();
    let player = sector.player;
    // Both the local charge and the capacitor start at zero; generation is
    // above the nominal charge rate, as in the standard powered loadout.
    assert_eq!(world.get::<EnergyState>(player).unwrap().stored, 0.0);
    let mut first_shot = None;
    let mut allocated_through_first = 0.0;
    for tick in 1..=70 {
        let before = fire_count(&world);
        step(&mut world);
        if first_shot.is_none() {
            allocated_through_first += world.get::<EnergyState>(player).unwrap().last_allocated;
        }
        if fire_count(&world) > before && first_shot.is_none() {
            first_shot = Some(tick);
        }
    }
    assert_eq!(first_shot, Some(66));
    assert!((allocated_through_first - TURRET_PULSE_WEAPON.required_charge_energy()).abs() < 1e-5);
    assert_eq!(fire_count(&world), 1);
}

#[test]
fn custom_zero_charge_point_one_cooldown_public_step_has_no_duplicate_shots() {
    let (mut world, _sector, _target) = setup_cooldown_ship();
    let mut shots = Vec::new();
    for tick in 1..=15 {
        let before = fire_count(&world);
        step(&mut world);
        if fire_count(&world) > before {
            shots.push(tick);
        }
    }
    assert_eq!(shots, vec![1, 7, 13]);
}

#[test]
fn active_ship_defense_has_one_charge_only_request_policy() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    initialize_ship_runtime(&mut world, player, &HAULER_SHIP_CLASS);
    assert!(set_turret_mode(&mut world, player, TurretMode::MyTarget));
    let mut inventory = ModuleInventory::empty(&HAULER_SHIP_CLASS);
    inventory
        .mount(
            &HAULER_SHIP_CLASS,
            &DEFENSE_MODULE,
            ModuleSlot::Hardpoint(0),
            true,
        )
        .unwrap();
    world.entity_mut(player).insert(inventory);
    recompute_ship_derived(&mut world, player);
    let target = sector.npcs[0];
    let muzzle = muzzle_world_position(
        position(&world, player),
        *world.get::<Heading>(player).unwrap(),
        &HAULER_HARDPOINTS[0],
    );
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    let id = world.get::<ModuleInventory>(player).unwrap().hardpoints[0]
        .module_instance_id
        .unwrap();
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        inventory.module_mut(id).unwrap().active = true;
        inventory.hardpoints[0].enabled = true;
        inventory.hardpoints[0].triggered = true;
        inventory.hardpoints[0].target = Some(target);
    }
    let dt = FIXED_DELTA_SECONDS;
    let requests = ship_consumer_requests_with_delta(&world, player, ControlInput::default(), dt);
    assert!(
        !requests
            .iter()
            .any(|request| request.id == ConsumerId::Module(id))
    );
    let charge = requests
        .iter()
        .find(|request| request.id == ConsumerId::Hardpoint(player, 0))
        .unwrap();
    let total = requests
        .iter()
        .map(|request| request.energy_for_step(dt))
        .sum::<f32>();
    let expected =
        HAULER_SHIP_CLASS.engine_definition.idle_demand * dt + charge.energy_for_step(dt);
    assert!((total - expected).abs() < 1e-6);

    world.get_mut::<ModuleInventory>(player).unwrap().hardpoints[0].charge =
        TURRET_PULSE_WEAPON.required_charge_energy();
    let idle = ship_consumer_requests_with_delta(&world, player, ControlInput::default(), dt);
    assert!(
        !idle
            .iter()
            .any(|request| request.id == ConsumerId::Module(id))
    );
    assert!(
        !idle
            .iter()
            .any(|request| request.id == ConsumerId::Hardpoint(player, 0))
    );
}

#[test]
fn helper_spawned_ship_and_station_use_the_same_registry_phases() {
    let (mut world, sector) = test_sector();
    let extra_ship = spawn_standard_ship(&mut world, Vec3::ZERO);
    let extra_station = spawn_station(&mut world, 99, Vec3::ZERO);
    let registry = world.resource::<SectorRegistry>();
    assert!(registry.ships.contains(&extra_ship));
    assert!(registry.stations.contains(&extra_station));

    // Per-ship component input drives ONLY that ship; the legacy resource
    // drives ONLY sector.player.  Two ships keep independent throttle state.
    world
        .get_mut::<ShipControlInput>(extra_ship)
        .unwrap()
        .throttle = 1.0;
    let extra_before = position(&world, extra_ship);
    let player_before = position(&world, sector.player);
    step(&mut world);
    assert!(position(&world, extra_ship).distance_squared(extra_before) > 0.0);
    assert_eq!(position(&world, sector.player), player_before);
    assert!(
        world
            .get::<EnergyState>(extra_ship)
            .unwrap()
            .last_generation
            > 0.0
    );

    // Independent dock requests: the dynamic ship docks while the player (no
    // resource dock request) stays undocked, and the one-shot reset clears
    // only the requesting ship's flag.
    world.get_mut::<Position>(extra_ship).unwrap().0 = position(&world, extra_station);
    world.get_mut::<Velocity>(extra_ship).unwrap().0 = Vec3::ZERO;
    world
        .get_mut::<ShipControlInput>(extra_ship)
        .unwrap()
        .dock_requested = true;
    step(&mut world);
    assert_eq!(
        world.get::<DockedTo>(extra_ship).unwrap().station,
        extra_station
    );
    assert!(world.get::<DockedTo>(sector.player).is_none());
    assert!(
        !world
            .get::<ShipControlInput>(extra_ship)
            .unwrap()
            .dock_requested
    );

    // The legacy resource still drives only the player, never the dynamic ship.
    world.resource_mut::<ControlInput>().throttle = 1.0;
    let player_before = position(&world, sector.player);
    step(&mut world);
    assert!(position(&world, sector.player).distance_squared(player_before) > 0.0);
    assert_eq!(
        position(&world, extra_ship),
        position(&world, extra_station),
        "docked dynamic ship must not follow the player's resource input"
    );
}

#[test]
fn rotated_fixed_rest_is_rejected_and_fixed_arc_stays_canonical() {
    let definition = &ROTATED_FIXED_HARDPOINTS[0];
    assert_eq!(
        validate_hardpoint_rest(definition),
        Err(HardpointRestError::NonCanonicalFixedRest)
    );
    let mut inventory = ModuleInventory::empty(&ROTATED_FIXED_CLASS);
    assert_eq!(
        inventory.mount(
            &ROTATED_FIXED_CLASS,
            &FIXED_WEAPON_MODULE,
            ModuleSlot::Hardpoint(0),
            true,
        ),
        Err(ModuleError::InvalidDefinition)
    );
    // Even a directly constructed invalid mount cannot acquire a +X arc while
    // its actual shot direction remains canonical -Z.
    assert_eq!(ship_to_hardpoint_direction(Vec3::X, definition), Vec3::X);
    let mut state = HardpointInstance::new(0, definition);
    state.enabled = true;
    state.triggered = true;
    state.target = Some(Entity::from_bits(1));
    state.charge = FIXED_PULSE_WEAPON.required_charge_energy();
    state.ammo = FIXED_PULSE_WEAPON.ammo_capacity;
    let context = WeaponContext {
        source: WeaponSource::Ship,
        owner: Entity::from_bits(2),
        hardpoint_index: 0,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition,
        weapon: &FIXED_PULSE_WEAPON,
        module_active: true,
        owner_docked: false,
        target_position: Some(Vec3::X * 50.0),
        target_damageable: true,
        self_occlusion_boxes: &[],
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };
    let result = solve_weapon(&mut state, &context);
    assert_eq!(result.blocked, Some(FireBlockReason::InvalidWeapon));
    assert_eq!(result.shot, None);
    assert_eq!(state.ammo, FIXED_PULSE_WEAPON.ammo_capacity);
}

#[test]
fn destroyed_target_cannot_consume_a_subsequent_tick_shot_or_charge() {
    let (mut world, _sector, target) = setup_timing_turret();
    world.get_mut::<ShipState>(target).unwrap().hull = 5.0;
    {
        let mut shield = world.get_mut::<ShieldState>(target).unwrap();
        shield.current = 0.0;
        shield.delay_remaining = shield.regen_delay_seconds;
    }
    let player = world.resource::<TestSector>().player;
    world.get_mut::<ModuleInventory>(player).unwrap().hardpoints[2].charge =
        TURRET_PULSE_WEAPON.required_charge_energy();
    step(&mut world);
    assert_eq!(fire_count(&world), 1);
    assert_eq!(world.get::<ShipState>(target).unwrap().hull, 0.0);
    let ammo = world.get::<ModuleInventory>(player).unwrap().hardpoints[2].ammo;
    let events_before = world.resource::<CombatEvents>().items.len();
    step(&mut world);
    assert_eq!(fire_count(&world), 1);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[2].ammo,
        ammo
    );
    assert!(
        world
            .get::<EnergyState>(player)
            .unwrap()
            .consumer(ConsumerId::Hardpoint(player, 2))
            .is_none()
    );
    assert!(!world.resource::<CombatEvents>().items[events_before..].iter().any(|event| {
        matches!(event, CombatEvent::HullDamaged { applied_damage, .. } if *applied_damage == 0.0)
    }));
}

#[test]
fn command_and_combat_drains_have_explicit_lossless_ownership() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let target = sector.npcs[0];
    let ticks = 2_000;
    let shot = PendingShot {
        source: WeaponSource::Ship,
        owner: player,
        hardpoint_index: 0,
        target,
        weapon_id: "long_run",
        weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
        damage: 1.0,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    };
    for tick in 0..ticks {
        // Generate real volley events as well as a real command result, then
        // transfer both streams to the caller exactly as the game logger does.
        world.get_mut::<ShipState>(target).unwrap().hull = 100.0;
        {
            let mut shield = world.get_mut::<ShieldState>(target).unwrap();
            shield.current = 0.0;
            shield.delay_remaining = shield.regen_delay_seconds;
        }
        apply_volley(&mut world, &[shot]);
        queue_command(
            &mut world,
            SimulationCommand::SetWeaponTrigger {
                ship: player,
                hardpoint_index: 0,
                triggered: false,
            },
        );
        step(&mut world);
        let results = world
            .resource_mut::<CommandResults>()
            .drain()
            .collect::<Vec<_>>();
        let events = world
            .resource_mut::<CombatEvents>()
            .drain()
            .collect::<Vec<_>>();
        assert_eq!(results.len(), 1, "result tick {tick}");
        assert_eq!(events.len(), 2, "event tick {tick}");
        assert!(matches!(events[0], CombatEvent::WeaponFired { .. }));
        assert!(matches!(events[1], CombatEvent::HullDamaged { .. }));
    }
    assert!(world.resource::<CommandResults>().items.is_empty());
    assert!(world.resource::<CombatEvents>().items.is_empty());
}

#[test]
fn degenerate_and_near_antipodal_rotation_is_motion_safe_and_monotonic() {
    assert_eq!(
        rotate_towards_with_hint(Vec3::ZERO, Vec3::X, 1.0, Vec3::Y),
        Vec3::ZERO
    );
    assert_eq!(
        rotate_towards_with_hint(Vec3::NEG_Z, Vec3::X, 0.0, Vec3::Y),
        Vec3::NEG_Z
    );
    assert_eq!(
        rotate_towards_with_hint(Vec3::NEG_Z, Vec3::ZERO, 1.0, Vec3::Y),
        Vec3::NEG_Z
    );
    assert_eq!(
        rotate_towards_in_arc(
            Vec3::X,
            Vec3::ZERO,
            1.0,
            &STANDARD_HARDPOINTS[2].firing_arc,
            Vec3::Y,
        ),
        Vec3::X
    );
    let desired = Vec3::new(0.0001, 0.0, 1.0).normalize();
    let mut aim = Vec3::NEG_Z;
    let mut previous_error = angle_between(aim, desired);
    for _ in 0..80 {
        let next = rotate_towards_with_hint(aim, desired, 0.05, Vec3::X);
        let error = angle_between(next, desired);
        assert!(
            error <= previous_error + 1e-5,
            "{previous_error} -> {error}"
        );
        assert!(angle_between(aim, next) <= 0.05 + 1e-5);
        aim = next;
        previous_error = error;
    }
    assert!(previous_error < 1e-4);
}

#[test]
fn full_capacitor_overgeneration_reports_balanced_curtailment() {
    let mut energy = EnergyState::new(100.0, 120.0, 100.0);
    let report = energy.advance(&[], 1.0);
    assert_eq!(report.stored_before, 100.0);
    assert_eq!(report.generated_energy, 120.0);
    assert_eq!(report.allocated_energy, 0.0);
    assert_eq!(report.stored_after, 100.0);
    assert_eq!(report.curtailed_energy, 120.0);
    assert_eq!(energy.last_curtailed, 120.0);
    assert!(
        (report.stored_before + report.generated_energy
            - report.allocated_energy
            - report.stored_after
            - report.curtailed_energy)
            .abs()
            < 1e-5
    );

    let mut zero_dt = EnergyState::new(100.0, 0.0, 100.0);
    let request = EnergyConsumerRequest::new(ConsumerId::Custom(0), EnergyPriority::Other, 0, 1.0)
        .with_exact_energy(5.0);
    let zero_report = zero_dt.advance(&[request], 0.0);
    assert_eq!(zero_report.allocated_energy, 0.0);
    assert_eq!(zero_dt.stored, 100.0);
}

#[test]
fn helpers_registered_before_first_sector_are_not_forgotten() {
    let mut world = World::new();
    let early_ship = spawn_standard_ship(&mut world, Vec3::ZERO);
    let early_station = spawn_station(&mut world, 77, Vec3::ZERO);
    spawn_test_sector(&mut world);
    let registry = world.resource::<SectorRegistry>();
    assert!(registry.ships.contains(&early_ship));
    assert!(registry.stations.contains(&early_station));
    assert_eq!(registry.npcs.len(), 2);
    // Dynamic ships use their own ControlInput component, not the legacy
    // resource broadcast.
    world
        .get_mut::<ShipControlInput>(early_ship)
        .unwrap()
        .throttle = 1.0;
    let before = position(&world, early_ship);
    step(&mut world);
    assert!(position(&world, early_ship).distance_squared(before) > 0.0);
}

#[test]
fn game_sector_seeds_stock_while_test_sector_stays_inert_and_empty() {
    let (test_world, test_sector) = test_sector();
    for station in test_sector.stations {
        let cargo = &test_world.get::<StationInventory>(station).unwrap().cargo;
        assert_eq!(cargo.quantity(&ORE_CARGO), 0.0);
        assert_eq!(cargo.quantity(&FOOD_CARGO), 0.0);
        assert_eq!(cargo.quantity(&ALLOY_CARGO), 0.0);
    }

    let mut game_world = World::new();
    spawn_game_sector(&mut game_world);
    let game_sector = game_world.resource::<TestSector>().clone();
    for station in game_sector.stations {
        let inventory = game_world.get::<StationInventory>(station).unwrap();
        assert!(inventory.cargo.volume_capacity.is_finite());
        assert!(inventory.cargo.mass_capacity.is_finite());
        assert_eq!(inventory.cargo.quantity(&ORE_CARGO), 20.0);
        assert_eq!(inventory.cargo.quantity(&FOOD_CARGO), 8.0);
        assert_eq!(inventory.cargo.quantity(&ALLOY_CARGO), 4.0);
        assert!(
            game_world
                .get::<StationModuleInventory>(station)
                .unwrap()
                .modules
                .iter()
                .all(|module| !module.active)
        );
    }
}

#[test]
fn out_of_arc_aim_recovers_under_budget_and_enters_eventually() {
    let arc = STANDARD_HARDPOINTS[2].firing_arc;
    // Invalid current: depressed below the dorsal turret's deck floor (min_pitch = 0.0).
    let mut aim = direction_from_local_yaw_pitch(core::f32::consts::PI, -0.8);
    assert!(!arc.contains_direction(aim));
    let desired = direction_from_local_yaw_pitch(0.0, 0.0);
    let max_angle = 0.025;
    let mut entered = false;
    for tick in 0..1_000 {
        let next = rotate_towards_in_arc(aim, desired, max_angle, &arc, Vec3::X);
        assert!(next.is_finite(), "non-finite recovery aim at tick {tick}");
        let moved = angle_between(aim, next);
        assert!(
            moved <= max_angle + 1e-5,
            "recovery exceeded the per-call budget at tick {tick}: {moved}"
        );
        aim = next;
        if arc.contains_direction(aim) {
            entered = true;
            break;
        }
    }
    assert!(entered, "recovery never re-entered the arc: {aim:?}");

    // Once the aim is valid, the documented guarantee holds: every emitted
    // aim stays in arc, motion never exceeds the budget, and the route ends.
    let mut reached = false;
    for tick in 0..1_000 {
        let next = rotate_towards_in_arc(aim, desired, max_angle, &arc, Vec3::X);
        assert!(
            arc.contains_direction(next),
            "valid route left the arc at tick {tick}: {next:?}"
        );
        assert!(angle_between(aim, next) <= max_angle + 1e-5);
        aim = next;
        if angle_between(aim, desired) < 1e-5 {
            reached = true;
            break;
        }
    }
    assert!(reached, "valid route did not finish: {aim:?}");
}

#[test]
fn invalid_rotation_delta_is_rejected_explicitly() {
    let arc = STANDARD_HARDPOINTS[2].firing_arc;
    let current = Vec3::NEG_Z;
    let desired = Vec3::X;
    for delta in [0.0, -0.5, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            try_rotate_towards_in_arc(current, desired, delta, &arc, Vec3::Y),
            Err(ArcRotationError::InvalidDelta),
            "delta {delta} was not rejected"
        );
        // The infallible wrapper degenerates to an explicit no-motion result.
        assert_eq!(
            rotate_towards_in_arc(current, desired, delta, &arc, Vec3::Y),
            current
        );
    }
    assert_eq!(
        try_rotate_towards_in_arc(Vec3::ZERO, desired, 0.1, &arc, Vec3::Y),
        Err(ArcRotationError::DegenerateDirection)
    );
    assert_eq!(
        try_rotate_towards_in_arc(current, Vec3::ZERO, 0.1, &arc, Vec3::Y),
        Err(ArcRotationError::DegenerateDirection)
    );
}

#[test]
fn near_antipodal_tiny_cross_rotation_never_stalls() {
    // The cross product of these unit vectors has magnitude ~1e-23; its
    // squared length (1e-46) underflows f32 to zero.  Normalizing it
    // directly used to collapse the axis to zero and stall rotation forever.
    let desired = Vec3::new(1e-23, 0.0, 1.0).normalize();
    let mut aim = Vec3::NEG_Z;
    assert!(angle_between(aim, desired) > 3.0);
    let mut converged = false;
    for tick in 0..400 {
        let next = rotate_towards_with_hint(aim, desired, 0.05, Vec3::X);
        assert!(next.is_finite(), "non-finite aim at tick {tick}");
        let moved = angle_between(aim, next);
        assert!(
            moved <= 0.05 + 1e-5,
            "budget exceeded at tick {tick}: {moved}"
        );
        let error = angle_between(aim, desired);
        if error > 0.01 {
            assert!(moved > 0.0, "rotation stalled at tick {tick}: {aim:?}");
        }
        aim = next;
        if angle_between(aim, desired) < 1e-3 {
            converged = true;
            break;
        }
    }
    assert!(
        converged,
        "near-antipodal rotation never converged: {aim:?}"
    );
}

#[test]
fn solver_out_of_arc_aim_recovers_without_firing_then_fires_in_arc() {
    let definition = &STANDARD_HARDPOINTS[2];
    let owner = Entity::from_bits(2);
    let target = Entity::from_bits(1);
    let mut state = HardpointInstance::new(2, definition);
    state.enabled = true;
    state.triggered = true;
    state.target = Some(target);
    state.ammo = u32::MAX;
    // Invalid aim: full behind the mount, outside the yaw arc.
    state.aim_direction = direction_from_local_yaw_pitch(core::f32::consts::PI, 0.0);
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let context = WeaponContext {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 2,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition,
        weapon: &TURRET_PULSE_WEAPON,
        module_active: true,
        owner_docked: false,
        // The target itself is straight ahead and inside the arc; only the
        // invalid current aim may suppress firing during recovery.
        target_position: Some(muzzle + Vec3::NEG_Z * 50.0),
        target_damageable: true,
        self_occlusion_boxes: &[],
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };
    let max_angle = definition.rotation_speed * FIXED_DELTA_SECONDS;
    let mut fired_tick = None;
    for tick in 0..1_000 {
        state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
        state.cooldown_remaining = 0.0;
        let previous = state.aim_direction;
        let result = solve_weapon(&mut state, &context);
        assert!(
            angle_between(previous, state.aim_direction) <= max_angle + 1e-5,
            "solver exceeded the rotation budget at tick {tick}"
        );
        if result.shot.is_some() {
            let local = ship_to_hardpoint_direction(state.aim_direction, definition);
            assert!(
                definition.firing_arc.contains_direction(local),
                "fired with an out-of-arc aim at tick {tick}: {local:?}"
            );
            fired_tick = Some(tick);
            break;
        }
    }
    assert!(
        fired_tick.is_some(),
        "out-of-arc aim never recovered and fired: {state:?}"
    );
}

#[test]
fn invalid_zero_delta_cooldown_advance_is_an_explicit_no_op() {
    let definition = &STANDARD_HARDPOINTS[0];
    let mut state = HardpointInstance::new(0, definition);
    state.cooldown_remaining = 0.35;
    for dt in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        advance_weapon_cooldown(&mut state, dt);
        assert_eq!(
            state.cooldown_remaining, 0.35,
            "invalid dt {dt} touched the cooldown"
        );
    }
    // Even an invalid stored value is not silently cleared by an invalid dt.
    state.cooldown_remaining = f32::NAN;
    advance_weapon_cooldown(&mut state, 0.0);
    assert!(state.cooldown_remaining.is_nan());
    // A valid delta still advances and clears exactly as before.
    state.cooldown_remaining = 0.35;
    advance_weapon_cooldown(&mut state, FIXED_DELTA_SECONDS);
    assert!(state.cooldown_remaining < 0.35);
    assert!(state.cooldown_remaining > 0.0);
}

#[test]
fn stowed_weapon_reinstall_never_regains_stale_triggered_state() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone(), sector.stations[0]);
    let id = ship_module_id(&world, player, "turret_pulse_module");

    // Arm the turret fully: module active, hardpoint enabled+triggered.
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        inventory.module_mut(id).unwrap().active = true;
        let hardpoint = &mut inventory.hardpoints[2];
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.ammo = 37;
        hardpoint.charge = 5.25;
        hardpoint.cooldown_remaining = 0.2;
    }

    // Stow the armed weapon.
    unmount_module(&mut world, player, id).unwrap();
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert_eq!(inventory.stowed_instances().len(), 1);
    let stowed = &inventory.stowed_instances()[0];
    let stowed_hardpoint = stowed.hardpoint.as_ref().unwrap();
    assert!(stowed_hardpoint.triggered, "snapshot captured armed state");
    assert!(stowed_hardpoint.enabled, "snapshot captured armed state");

    // Reinstall while the player-wide FIRE intent is off.  The restored
    // hardpoint must not regain the stale `triggered` gate; ammo, charge,
    // and cooldown are preserved from the snapshot.
    let reinstalled = reinstall_module(&mut world, player, id).unwrap();
    assert_eq!(reinstalled, id);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    let hardpoint = &inventory.hardpoints[2];
    assert!(
        !hardpoint.triggered,
        "reinstalled weapon must not be triggered"
    );
    assert_eq!(hardpoint.ammo, 37, "ammo preserved across reinstall");
    assert_eq!(hardpoint.charge, 5.25, "charge preserved across reinstall");
    assert_eq!(
        hardpoint.cooldown_remaining, 0.2,
        "cooldown preserved across reinstall"
    );
    // `enabled` follows the module's `active` flag, matching a fresh mount.
    let module = inventory.module(id).unwrap();
    assert_eq!(
        hardpoint.enabled, module.active,
        "enabled reconciled with module active state"
    );
}

#[test]
fn registered_npc_receives_modular_weapon_and_energy_phases() {
    let (mut world, sector) = test_sector();
    let npc = sector.npcs[0];
    let player = sector.player;

    // Place the NPC near the player so it stays Active, and give it a
    // stationary target directly in front of its forward-fixed weapon.
    let npc_position = position(&world, npc);
    stationary_target(&mut world, npc, npc_position);
    let target = sector.npcs[1];
    let forward = world.get::<Heading>(npc).unwrap().forward();
    stationary_target(&mut world, target, npc_position + forward * 80.0);

    // Arm the NPC's forward-fixed weapon (hardpoint 0) and assign the target.
    let module_id = ship_module_id(&world, npc, "fixed_pulse_module");
    {
        let mut inventory = world.get_mut::<ModuleInventory>(npc).unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
        let hardpoint = &mut inventory.hardpoints[0];
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.target = Some(target);
    }

    // Ensure the NPC has energy stored for weapon charging.
    world.get_mut::<EnergyState>(npc).unwrap().set_stored(500.0);

    let shield_before = shield_state(&world, target).unwrap().0;
    let hull_before = hull_state(&world, target).unwrap().0;
    let fires_before = fire_count(&world);

    // Run enough fixed steps for the weapon to charge and fire.  Before the
    // fix, NPCs were excluded from the modular phases and would never fire.
    for _ in 0..120 {
        step(&mut world);
    }

    let fires_after = fire_count(&world);
    assert!(
        fires_after > fires_before,
        "registered NPC must fire through the modular weapon phases"
    );
    let shield_after = shield_state(&world, target).unwrap().0;
    let hull_after = hull_state(&world, target).unwrap().0;
    assert!(
        shield_after + hull_after < shield_before + hull_before,
        "NPC weapon fire must damage its target (shield or hull)"
    );

    // The player must not have fired spuriously during the same steps.
    let player_inventory = world.get::<ModuleInventory>(player).unwrap();
    for hardpoint in &player_inventory.hardpoints {
        assert!(!hardpoint.triggered, "player weapons remain disarmed");
    }
}
