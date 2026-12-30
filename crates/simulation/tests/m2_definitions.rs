use bevy_math::Vec3;
use navpoint_simulation::*;

#[test]
fn standard_flight_numbers_and_legacy_adapter_are_exact() {
    let class = &STANDARD_SHIP_CLASS;
    let config = SimulationConfig::default();
    assert_eq!(class.flight, FlightDefinition::STANDARD);
    assert_eq!(class.acceleration, 480.0);
    assert_eq!(class.max_speed, 320.0);
    assert_eq!(class.brake_deceleration, 160.0);
    assert_eq!(class.brake_input_deceleration, 480.0);
    assert_eq!(class.turn_speed, 2.5);
    assert_eq!(class.pitch_speed, 1.8);
    assert_eq!(class.max_pitch, 1.2);
    assert!(config.matches_standard_flight());
    assert_eq!(config.flight_definition(), class.flight);
    assert_eq!(STANDARD_EMPTY_CARGO_MASS_FACTOR, 1.0);
}

#[test]
fn every_class_reference_mass_include_all_standard_modules() {
    for class in SHIP_CLASSES {
        let inventory = ModuleInventory::new(class);
        let cargo = CargoHold::with_capacity(class.standard_cargo_capacity());
        let state = ShipState::new(class, &inventory, &cargo);
        assert_eq!(
            class.reference_mass,
            class.mass_dry + class.standard_module_mass(),
            "{}",
            class.name
        );
        assert_eq!(inventory.modules.len(), class.standard_loadout.len());
        assert_eq!(state.total_mass, class.reference_mass, "{}", class.name);
        assert_eq!(state.mass_factor, 1.0, "{}", class.name);
        assert_eq!(state.cargo_mass, 0.0);
        assert_eq!(cargo.used_volume(), 0.0);
        assert_eq!(cargo.used_mass(), 0.0);
    }
    assert_eq!(STANDARD_SHIP_CLASS.reference_mass, 1_420.0);
    assert_eq!(SCOUT_SHIP_CLASS.reference_mass, 1_020.0);
    assert_eq!(HAULER_SHIP_CLASS.reference_mass, 2_320.0);
    assert!(SHIP_CLASSES.len() >= 3);
}

#[test]
fn standard_weapons_are_installed_but_disabled_and_have_no_target() {
    let class = &STANDARD_SHIP_CLASS;
    let inventory = ModuleInventory::new(class);
    let mut weapon_count = 0;
    for entry in class.standard_loadout {
        let module = inventory
            .modules
            .iter()
            .find(|module| module.definition.id == entry.module.id)
            .unwrap();
        assert_eq!(module.active, entry.active);
        if module.definition.is_weapon() {
            weapon_count += 1;
            assert!(!module.active);
            let ModuleSlot::Hardpoint(index) = module.slot else {
                panic!("weapon was not assigned to a hardpoint");
            };
            let hardpoint = &inventory.hardpoints[index];
            assert!(!hardpoint.enabled);
            assert!(!hardpoint.auto_acquire);
            assert_eq!(hardpoint.target, None);
            assert_eq!(hardpoint.charge, 0.0);
        }
    }
    assert_eq!(weapon_count, 2);
    let defense = StationDefense::default();
    assert!(!defense.enabled);
    assert!(!defense.auto_acquire);
    assert_eq!(defense.target, None);
}

#[test]
fn standard_generation_covers_the_maximum_normalized_engine_request() {
    let class = &STANDARD_SHIP_CLASS;
    let maximum = class.engine_definition.propulsion_demand(1.0, 1.0, 1.0);
    assert_eq!(maximum, 90.0);
    assert!(class.standard_energy_production() >= maximum);
    assert_eq!(class.standard_energy_capacity(), 240.0);
    assert_eq!(class.standard_energy_production(), 120.0);
}

#[test]
fn firing_arc_boundaries_are_inclusive_and_use_full_3d_distance() {
    let arc = FiringArc {
        min_range: 10.0,
        max_range: 100.0,
        yaw_half_angle: 0.5,
        pitch_half_angle: 0.25,
        min_pitch: None,
    };
    assert!(arc.contains(10.0, 0.5, 0.25));
    assert!(arc.contains(100.0, -0.5, -0.25));
    assert!(!arc.contains(9.99, 0.0, 0.0));
    assert!(!arc.contains(100.01, 0.0, 0.0));
    assert!(!arc.contains(50.0, 0.51, 0.0));
    assert!(!arc.contains(50.0, 0.0, 0.26));
    assert!(!arc.contains(f32::NAN, 0.0, 0.0));

    // Same X/Z projection, different Y: the vertical direction is outside
    // the pitch arc even though a 2D check would accept it.
    let vertical = Vec3::new(0.0, 50.0, -50.0);
    let distance = vertical.length();
    assert!(!arc.contains_local_direction(vertical, distance));
    let forward_with_height = Vec3::new(0.0, 1.0, -90.0);
    assert!(arc.contains_local_direction(forward_with_height, forward_with_height.length()));
}

#[test]
fn hardpoint_coordinate_round_trip_and_fixed_forward_basis_are_explicit() {
    let heading = Heading::new(0.73, -0.41);
    let local = Vec3::new(0.3, -0.2, -1.0).normalize();
    let world = local_to_world_direction(local, heading);
    let round_trip = world_to_local_direction(world, heading);
    assert!((round_trip - local).length() < 1e-5);
    assert!(
        (local_to_world_direction(Vec3::NEG_Z, Heading::new(0.0, 0.0)) - Vec3::NEG_Z).length()
            < 1e-6
    );

    let fixed = &STANDARD_HARDPOINTS[0];
    let external_fixed = &STANDARD_HARDPOINTS[1];
    let rotating = &STANDARD_HARDPOINTS[2];
    let mut fixed_state = HardpointInstance::new(0, fixed);
    let mut rotating_state = HardpointInstance::new(2, rotating);
    fixed_state.aim_direction = Vec3::X;
    rotating_state.aim_direction = Vec3::X;
    assert_eq!(firing_direction_local(&fixed_state, fixed), Vec3::NEG_Z);
    assert_eq!(
        firing_direction_local(&fixed_state, external_fixed),
        Vec3::NEG_Z
    );
    assert_eq!(firing_direction_local(&rotating_state, rotating), Vec3::X);
    let external_turret = &SCOUT_HARDPOINTS[1];
    let mut external_turret_state = HardpointInstance::new(1, external_turret);
    external_turret_state.aim_direction = Vec3::X;
    assert!(external_turret.is_rotating());
    assert_eq!(
        firing_direction_local(&external_turret_state, external_turret),
        Vec3::X
    );
    assert_eq!(fixed.rotation_speed, 0.0);
    assert_eq!(external_fixed.rotation_speed, 0.0);
    assert!(rotating.rotation_speed > 0.0);
    assert!(rotating.aim_tolerance > 0.0);
}

#[test]
fn weapon_and_station_follow_up_metadata_is_deterministic() {
    for weapon in [&FIXED_PULSE_WEAPON, &TURRET_PULSE_WEAPON] {
        assert!(weapon.charge_time_seconds > 0.0);
        assert!(weapon.cooldown_seconds > 0.0);
        // Energy weapons have no ammunition.
        assert_eq!(weapon.ammo_capacity, 0);
        assert!(weapon.ammo.is_none());
        assert!(weapon.damage > 0.0);
        assert!(weapon.charge_energy > 0.0);
        assert_eq!(weapon.shot_energy, 0.0);
    }
    assert!(REPAIR_MODULE.activation_rules.docked_only);
    assert!(REPAIR_MODULE.activation_rules.requires_energy);
    assert!(PRODUCTION_MODULE.activation_rules.docked_only);
    assert!(PRODUCTION_MODULE.activation_rules.requires_energy);
    assert_eq!(FIXED_PULSE_WEAPON.charge_time(), 0.75);
    assert_eq!(TURRET_PULSE_WEAPON.cooldown(), 0.55);
    assert!(!FIXED_PULSE_WEAPON.is_rotating());
    assert!(TURRET_PULSE_WEAPON.is_rotating());
    let mut open_external = STANDARD_HARDPOINTS[1];
    open_external.accepted_weapon_ids = NO_WEAPON_IDS;
    assert!(open_external.accepts(&FIXED_WEAPON_MODULE));
    assert!(!open_external.accepts(&TURRET_WEAPON_MODULE));
}

#[test]
fn cargo_classes_have_positive_volume_mass_and_standard_density() {
    for class in CARGO_CLASSES {
        assert!(class.unit_volume > 0.0);
        assert!(class.unit_mass > 0.0);
        assert_eq!(class.mass_factor, 1.0);
        assert_eq!(class.volume(3.0), 3.0 * class.unit_volume);
        assert_eq!(class.mass(3.0), 3.0 * class.unit_mass);
    }
}

#[test]
fn all_static_hardpoints_and_default_weapons_are_coherent() {
    for class in SHIP_CLASSES {
        for hardpoint in class.hardpoint_definitions {
            assert!(hardpoint.local_position.x.is_finite());
            assert!(hardpoint.local_position.y.is_finite());
            assert!(hardpoint.local_position.z.is_finite());
            assert!(hardpoint.local_direction.x.is_finite());
            assert!(hardpoint.local_direction.y.is_finite());
            assert!(hardpoint.local_direction.z.is_finite());
            assert!(hardpoint.local_direction.length_squared() > 0.0);
            let arc = hardpoint.firing_arc;
            assert!(arc.min_range.is_finite() && arc.min_range >= 0.0);
            assert!(arc.max_range.is_finite() && arc.max_range >= arc.min_range);
            assert!(arc.yaw_half_angle.is_finite() && arc.yaw_half_angle >= 0.0);
            assert!(arc.pitch_half_angle.is_finite() && arc.pitch_half_angle >= 0.0);
            assert!(hardpoint.rotation_speed.is_finite() && hardpoint.rotation_speed >= 0.0);
            assert!(hardpoint.aim_tolerance.is_finite() && hardpoint.aim_tolerance >= 0.0);
            if hardpoint.hardpoint_type == HardpointType::FixedForward {
                assert!(!hardpoint.is_rotating());
                assert_eq!(hardpoint.rotation_speed, 0.0);
            }
            if hardpoint.is_rotating() {
                assert!(hardpoint.rotation_speed > 0.0);
            }
            if let Some(weapon) = hardpoint.weapon {
                assert_eq!(weapon.rotating, hardpoint.is_rotating());
                assert!(weapon.charge_time_seconds > 0.0);
                assert!(weapon.cooldown_seconds > 0.0);
                assert_eq!(weapon.ammo_capacity > 0, weapon.ammo.is_some());
                assert!(weapon.damage > 0.0);
            }
        }
    }
}
