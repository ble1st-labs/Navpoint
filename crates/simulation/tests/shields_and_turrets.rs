use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

#[test]
fn all_ship_classes_have_scaled_360_shields_and_360_turrets() {
    assert_eq!(SCOUT_SHIP_CLASS.shield.max_shield, 160.0);
    assert_eq!(STANDARD_SHIP_CLASS.shield.max_shield, 260.0);
    assert_eq!(MINER_SHIP_CLASS.shield.max_shield, 650.0);
    assert_eq!(HAULER_SHIP_CLASS.shield.max_shield, 1_400.0);

    // Stepped shield curve: Scout < Standard < Miner < Hauler.
    assert!(SCOUT_SHIP_CLASS.shield.max_shield < STANDARD_SHIP_CLASS.shield.max_shield);
    assert!(STANDARD_SHIP_CLASS.shield.max_shield < MINER_SHIP_CLASS.shield.max_shield);
    assert!(MINER_SHIP_CLASS.shield.max_shield < HAULER_SHIP_CLASS.shield.max_shield);

    // Stepped turret curve for the M2 classes:
    // Scout: 1T, Standard: 1T, Miner: 2T, Hauler: 4T (with the heavy deck turret); all 360° with
    // ten degrees of depression below their mounting plane.
    let rotating_count = |class: &ShipClassDefinition| {
        class
            .hardpoint_definitions
            .iter()
            .filter(|hp| hp.is_rotating())
            .count()
    };
    assert_eq!(rotating_count(&SCOUT_SHIP_CLASS), 1);
    assert_eq!(rotating_count(&STANDARD_SHIP_CLASS), 1);
    assert_eq!(rotating_count(&MINER_SHIP_CLASS), 2);
    assert_eq!(rotating_count(&HAULER_SHIP_CLASS), 4);

    for class in SHIP_CLASSES {
        for hp in class.hardpoint_definitions {
            if hp.is_rotating() {
                assert!(
                    (hp.firing_arc.yaw_half_angle - core::f32::consts::PI).abs() < 1e-6,
                    "{} turret {} must have 360° yaw",
                    class.name,
                    hp.id
                );
                assert!(
                    (hp.firing_arc.lower_pitch_bound() + 10f32.to_radians()).abs() < 1e-6,
                    "{} turret {} must depress by ten degrees",
                    class.name,
                    hp.id
                );
            }
        }
    }
}

#[test]
fn shield_absorbs_damage_overflows_to_hull_and_delays_regen_longer_on_collapse() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let target = sector.npcs[0];
    let shooter = sector.player;

    let (initial_shield, max_shield) = shield_state(&world, target).unwrap();
    let (initial_hull, _) = hull_state(&world, target).unwrap();
    assert_eq!(initial_shield, max_shield);
    assert_eq!(max_shield, STANDARD_SHIP_CLASS.shield.max_shield);

    // Partial hit absorbed completely by the 360° shield.
    let partial = PendingShot {
        source: WeaponSource::Ship,
        owner: shooter,
        hardpoint_index: 0,
        target,
        weapon_id: "fixed_pulse",
        weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
        damage: 60.0,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    };
    apply_volley(&mut world, &[partial]);
    assert_eq!(shield_state(&world, target).unwrap().0, max_shield - 60.0);
    assert_eq!(hull_state(&world, target).unwrap().0, initial_hull);
    assert_eq!(
        world.get::<ShieldState>(target).unwrap().delay_remaining,
        STANDARD_SHIP_CLASS.shield.regen_delay_seconds
    );
    assert!(
        world
            .resource::<CombatEvents>()
            .items
            .iter()
            .any(|e| matches!(
                e,
                CombatEvent::ShieldDamaged {
                    absorbed_damage,
                    collapsed: false,
                    ..
                } if (*absorbed_damage - 60.0).abs() < 1e-4
            ))
    );

    // Second hit collapses shield and spills remaining damage cleanly into hull.
    let breaker = PendingShot {
        damage: max_shield, // 260 damage vs 200 remaining shield -> 60 hull overflow
        ..partial
    };
    apply_volley(&mut world, &[breaker]);
    assert_eq!(shield_state(&world, target).unwrap().0, 0.0);
    assert_eq!(hull_state(&world, target).unwrap().0, initial_hull - 60.0);
    assert_eq!(
        world.get::<ShieldState>(target).unwrap().delay_remaining,
        STANDARD_SHIP_CLASS.shield.regen_delay_seconds
            + STANDARD_SHIP_CLASS.shield.collapse_extra_delay_seconds
    );
}

#[test]
fn shield_regenerates_only_after_delay_and_consumes_energy() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;

    {
        let mut shield = world.get_mut::<ShieldState>(player).unwrap();
        shield.current = 100.0;
        shield.delay_remaining = 0.5;
    }

    // During the delay window: zero regeneration.
    for _ in 0..25 {
        step(&mut world);
    }
    assert_eq!(shield_state(&world, player).unwrap().0, 100.0);

    // Drain generator and capacitor completely: even once delay finishes,
    // shields cannot regenerate from nothing.
    {
        let mut energy = world.get_mut::<EnergyState>(player).unwrap();
        energy.set_stored(0.0);
        energy.generation_rate = 0.0;
    }
    // Disable generator module so recompute keeps production at class base?
    // Test pure ShieldState energy request with zero allocated energy directly:
    let mut shield_copy = *world.get::<ShieldState>(player).unwrap();
    shield_copy.delay_remaining = 0.0;
    let req = shield_copy
        .regen_energy_request(player, FIXED_DELTA_SECONDS)
        .expect("damaged shield with zero delay must request energy");
    assert_eq!(req.priority, EnergyPriority::WeaponsDefense);
    shield_copy.apply_allocated_energy(0.0);
    assert_eq!(shield_copy.current, 100.0);

    // With normal ship energy in the world, stepping past the remaining delay
    // restores the shield smoothly up to exact max.
    for _ in 0..600 {
        step(&mut world);
    }
    let (after, max) = shield_state(&world, player).unwrap();
    assert_eq!(after, max);
    // Full shield emits zero further energy request.
    assert!(
        ship_shield_energy_request(&world, player, FIXED_DELTA_SECONDS).is_none(),
        "full shield must not draw energy"
    );
}

#[test]
fn dorsal_turret_wraps_360_across_rear_seam_without_depressing_below_deck() {
    let arc = STANDARD_HARDPOINTS[2].firing_arc;
    let start = direction_from_local_yaw_pitch(3.0, 0.2);
    let target = direction_from_local_yaw_pitch(-3.0, 0.2);
    let mut aim = start;
    // Wrapping from +3.0 rad to -3.0 rad across PI is ~0.283 rad, not ~6.0 rad!
    for _ in 0..16 {
        aim = rotate_towards_in_arc(aim, target, 0.025, &arc, Vec3::Y);
        assert!(arc.contains_direction(aim));
    }
    assert!(
        angle_between(aim, target) < 1e-4,
        "360° turret must take the short wrap path across the rear seam"
    );

    // Aiming further below the deck than the limit clamps cleanly to it.
    let below_deck = direction_from_local_yaw_pitch(1.0, -0.6);
    let clamped = clamp_direction_to_arc(below_deck, &arc);
    let (_, pitch) = local_yaw_pitch(clamped);
    assert!(pitch >= arc.lower_pitch_bound() - 1e-6);
    assert!(!arc.contains_direction(below_deck));
}

#[test]
fn miner_dual_turrets_never_shoot_through_own_bridge_while_clear_turret_fires() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let miner = spawn_ship_with_class(&mut world, &MINER_SHIP_CLASS, Vec3::ZERO);
    let target = sector.npcs[0];

    let stern_def = &MINER_HARDPOINTS[0]; // (0, 8.25, +20.9) behind bridge
    let bow_def = &MINER_HARDPOINTS[4]; // (0, 6.27, -23.1) ahead of bridge

    // Target straight ahead at Y=8.25: stern turret's ray passes right through
    // the elevated command bridge (Z=-16.5..-5.0, Y=5.2..10.6), whereas the
    // bow turret ahead of the bridge has a completely clear forward shot!
    let ahead_target = Vec3::new(0.0, 8.25, -120.0);

    let mut stern_state = HardpointInstance::new(0, stern_def);
    stern_state.enabled = true;
    stern_state.triggered = true;
    stern_state.target = Some(target);
    stern_state.ammo = TURRET_PULSE_WEAPON.ammo_capacity;
    stern_state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    stern_state.aim_direction = (ahead_target - stern_def.local_position).normalize();

    let stern_ctx = WeaponContext {
        source: WeaponSource::Ship,
        owner: miner,
        hardpoint_index: 0,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition: stern_def,
        weapon: &TURRET_PULSE_WEAPON,
        module_active: true,
        owner_docked: false,
        target_position: Some(ahead_target),
        target_damageable: true,
        self_occlusion_boxes: MINER_SHIP_CLASS.self_occlusion_boxes,
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };
    let stern_res = solve_weapon(&mut stern_state, &stern_ctx);
    assert_eq!(stern_res.blocked, Some(FireBlockReason::SelfOccluded));
    assert!(stern_res.shot.is_none());
    assert_eq!(stern_state.ammo, TURRET_PULSE_WEAPON.ammo_capacity);
    assert_eq!(
        stern_state.charge,
        TURRET_PULSE_WEAPON.required_charge_energy()
    );

    let mut bow_state = HardpointInstance::new(4, bow_def);
    bow_state.enabled = true;
    bow_state.triggered = true;
    bow_state.target = Some(target);
    bow_state.ammo = TURRET_PULSE_WEAPON.ammo_capacity;
    bow_state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    bow_state.aim_direction = (ahead_target - bow_def.local_position).normalize();

    let bow_ctx = WeaponContext {
        hardpoint_index: 4,
        definition: bow_def,
        ..stern_ctx
    };
    let bow_res = solve_weapon(&mut bow_state, &bow_ctx);
    assert!(
        bow_res.shot.is_some(),
        "bow turret ahead of bridge must fire cleanly forward: {:?}",
        bow_res.blocked
    );

    // Conversely, for a target directly astern at Y=8.25: bow turret is
    // occluded by the bridge while the stern turret fires cleanly!
    let astern_target = Vec3::new(0.0, 8.25, 140.0);
    bow_state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    bow_state.cooldown_remaining = 0.0;
    bow_state.aim_direction = (astern_target - bow_def.local_position).normalize();
    let bow_aft_ctx = WeaponContext {
        target_position: Some(astern_target),
        ..bow_ctx
    };
    assert_eq!(
        solve_weapon(&mut bow_state, &bow_aft_ctx).blocked,
        Some(FireBlockReason::SelfOccluded)
    );

    stern_state.aim_direction = (astern_target - stern_def.local_position).normalize();
    let stern_aft_ctx = WeaponContext {
        target_position: Some(astern_target),
        ..stern_ctx
    };
    assert!(
        solve_weapon(&mut stern_state, &stern_aft_ctx)
            .shot
            .is_some()
    );
}

#[test]
fn scout_and_standard_turrets_fire_flat_ahead_and_abeam() {
    let owner = Entity::from_bits(10);
    let target = Entity::from_bits(11);
    for (class, hardpoints, index) in [
        (&SCOUT_SHIP_CLASS, SCOUT_HARDPOINTS, 1),
        (&STANDARD_SHIP_CLASS, STANDARD_HARDPOINTS, 2),
    ] {
        let definition = &hardpoints[index];
        let mount = definition.local_position;
        for weapon in [&TURRET_PULSE_WEAPON, &TURRET_PULSE_M_WEAPON] {
            // Level with the mount: ahead, to port, to starboard and astern
            // past the side.
            for offset in [
                Vec3::new(0.0, 0.0, -150.0),
                Vec3::new(-150.0, 0.0, 0.0),
                Vec3::new(150.0, 0.0, 0.0),
                Vec3::new(-110.0, 0.0, -110.0),
                Vec3::new(110.0, 0.0, 110.0),
            ] {
                let point = mount + offset;
                let mut state = HardpointInstance::new(index, definition);
                state.enabled = true;
                state.triggered = true;
                state.target = Some(target);
                state.ammo = weapon.ammo_capacity;
                state.charge = weapon.required_charge_energy();
                state.aim_direction = offset.normalize();
                let context = WeaponContext {
                    source: WeaponSource::Ship,
                    owner,
                    hardpoint_index: index,
                    owner_position: Vec3::ZERO,
                    heading: Heading::new(0.0, 0.0),
                    definition,
                    weapon,
                    module_active: true,
                    owner_docked: false,
                    target_position: Some(point),
                    target_damageable: true,
                    self_occlusion_boxes: class.self_occlusion_boxes,
                    fixed_delta_seconds: FIXED_DELTA_SECONDS,
                };
                let result = solve_weapon(&mut state, &context);
                assert!(
                    result.shot.is_some(),
                    "{:?} {} towards {offset}: {:?}",
                    class.id,
                    weapon.id,
                    result.blocked
                );
            }
        }
    }
}

#[test]
fn hauler_side_mounted_90_deg_turrets_cover_ventral_hemisphere_without_crossing_hull() {
    let dorsal_def = &HAULER_HARDPOINTS[0]; // +Y
    let port_def = &HAULER_HARDPOINTS[1]; // -X (90° port hull wall)
    let stbd_def = &HAULER_HARDPOINTS[2]; // +X (90° starboard hull wall)
    assert_eq!(dorsal_def.local_up, Vec3::Y);
    assert_eq!(port_def.local_up, Vec3::NEG_X);
    assert_eq!(stbd_def.local_up, Vec3::X);

    let owner = Entity::from_bits(20);
    let target = Entity::from_bits(21);
    let make_ctx = |def: &'static HardpointDefinition, idx: usize, pos: Vec3| WeaponContext {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: idx,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition: def,
        weapon: &TURRET_PULSE_WEAPON,
        module_active: true,
        owner_docked: false,
        target_position: Some(pos),
        target_damageable: true,
        self_occlusion_boxes: HAULER_SHIP_CLASS.self_occlusion_boxes,
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };

    // Target directly below the port belly (-Y): dorsal turret cannot depress below deck,
    // starboard turret is blocked by its own hull (+X outward), while the 90° port turret
    // fires cleanly straight down into the ventral hemisphere!
    let below_port = Vec3::new(-45.0, -90.0, 3.9);
    let mut dorsal_state = HardpointInstance::new(0, dorsal_def);
    dorsal_state.enabled = true;
    dorsal_state.triggered = true;
    dorsal_state.target = Some(target);
    dorsal_state.ammo = TURRET_PULSE_WEAPON.ammo_capacity;
    dorsal_state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    assert_eq!(
        solve_weapon(&mut dorsal_state, &make_ctx(dorsal_def, 0, below_port)).blocked,
        Some(FireBlockReason::OutsideArc)
    );

    let mut stbd_state = HardpointInstance::new(2, stbd_def);
    stbd_state.enabled = true;
    stbd_state.triggered = true;
    stbd_state.target = Some(target);
    stbd_state.ammo = TURRET_PULSE_WEAPON.ammo_capacity;
    stbd_state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    assert_eq!(
        solve_weapon(&mut stbd_state, &make_ctx(stbd_def, 2, below_port)).blocked,
        Some(FireBlockReason::OutsideArc)
    );

    let mut port_state = HardpointInstance::new(1, port_def);
    port_state.enabled = true;
    port_state.triggered = true;
    port_state.target = Some(target);
    port_state.ammo = TURRET_PULSE_WEAPON.ammo_capacity;
    port_state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    port_state.aim_direction = (below_port - port_def.local_position).normalize();
    let port_res = solve_weapon(&mut port_state, &make_ctx(port_def, 1, below_port));
    assert!(
        port_res.shot.is_some(),
        "90° port side turret must fire cleanly into ventral (-Y) hemisphere: {:?}",
        port_res.blocked
    );

    // Symmetric check on starboard ventral target!
    let below_stbd = Vec3::new(45.0, -90.0, 3.9);
    stbd_state.aim_direction = (below_stbd - stbd_def.local_position).normalize();
    let stbd_res = solve_weapon(&mut stbd_state, &make_ctx(stbd_def, 2, below_stbd));
    assert!(
        stbd_res.shot.is_some(),
        "90° starboard side turret must fire cleanly into ventral (-Y) hemisphere: {:?}",
        stbd_res.blocked
    );
}

#[test]
fn scout_dorsal_turret_is_blocked_by_own_stern_tail_fin() {
    let turret_def = &SCOUT_HARDPOINTS[1]; // (0, 1.55, 6.0)
    let owner = Entity::from_bits(30);
    let target = Entity::from_bits(31);
    let behind_fin = Vec3::new(0.0, 2.2, 80.0);

    let mut state = HardpointInstance::new(1, turret_def);
    state.enabled = true;
    state.triggered = true;
    state.target = Some(target);
    state.ammo = TURRET_PULSE_WEAPON.ammo_capacity;
    state.charge = TURRET_PULSE_WEAPON.required_charge_energy();
    state.aim_direction = (behind_fin - turret_def.local_position).normalize();

    let ctx = WeaponContext {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 1,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition: turret_def,
        weapon: &TURRET_PULSE_WEAPON,
        module_active: true,
        owner_docked: false,
        target_position: Some(behind_fin),
        target_damageable: true,
        self_occlusion_boxes: SCOUT_SHIP_CLASS.self_occlusion_boxes,
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };
    assert_eq!(
        solve_weapon(&mut state, &ctx).blocked,
        Some(FireBlockReason::SelfOccluded)
    );
}
