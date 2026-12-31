use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

#[test]
fn scout_fixed_forward_only_fires_straight_ahead() {
    let fixed = &SCOUT_HARDPOINTS[0];
    assert_eq!(fixed.id, "scout_fixed_forward");
    assert!(fixed.firing_arc.yaw_half_angle <= 0.1);
    assert!(fixed.firing_arc.pitch_half_angle <= 0.1);

    // Dead ahead: allowed.
    assert!(
        fixed
            .firing_arc
            .contains_local_direction(Vec3::NEG_Z * 100.0, 100.0)
    );
    // 10 degrees off-axis: rejected.
    let off_axis = Vec3::new(0.18, 0.0, -1.0).normalize() * 100.0;
    assert!(!fixed.firing_arc.contains_local_direction(off_axis, 100.0));
}

#[test]
fn ship_reaching_zero_hull_in_game_mode_ejects_escape_pod() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let miner = sector
        .npcs
        .iter()
        .copied()
        .find(|e| world.get::<NpcMiner>(*e).is_some())
        .expect("miner present");

    // Step twice so miner emits a discrete mining beam before destruction.
    step(&mut world);
    step(&mut world);
    assert!(!world.get::<MiningBeams>(miner).unwrap().beams.is_empty());

    let shot = PendingShot {
        source: WeaponSource::Ship,
        owner: sector.player,
        target: miner,
        hardpoint_index: 0,
        weapon_id: "fixed_pulse",
        weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
        damage: 9999.0,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    };
    apply_volley(&mut world, &[shot]);

    assert_eq!(world.get::<ShipState>(miner).unwrap().hull, 0.0);
    assert!(world.get::<EscapePodEjected>(miner).is_some());
    assert!(world.get::<MiningBeams>(miner).unwrap().beams.is_empty());
}

#[test]
fn destroyed_player_ship_leaves_in_its_escape_pod_and_drifts() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let shot = PendingShot {
        source: WeaponSource::Ship,
        owner: sector.npcs[0],
        target: sector.player,
        hardpoint_index: 0,
        weapon_id: "fixed_pulse",
        weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
        damage: 9999.0,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    };
    apply_volley(&mut world, &[shot]);
    assert!(world.get::<EscapePodEjected>(sector.player).is_some());

    let before = world.get::<Position>(sector.player).unwrap().0;
    world.resource_mut::<ControlInput>().throttle = 1.0;
    step(&mut world);
    let moved = world.get::<Position>(sector.player).unwrap().0 - before;
    assert!(
        moved.abs_diff_eq(Vec3::Y * ESCAPE_POD_SPEED * FIXED_DELTA_SECONDS, 1e-4),
        "{moved}"
    );

    for _ in 1..ESCAPE_POD_DRIFT_TICKS {
        step(&mut world);
    }
    let resting = world.get::<Position>(sector.player).unwrap().0;
    let drifted = (resting - before).y;
    // 7 s at full speed, then 3 s braking at half the average speed.
    assert!((drifted - ESCAPE_POD_SPEED * 8.5).abs() < 0.1, "{drifted}");
    assert_eq!(world.get::<Velocity>(sector.player).unwrap().0, Vec3::ZERO);
    for _ in 0..60 {
        step(&mut world);
    }
    assert_eq!(world.get::<Position>(sector.player).unwrap().0, resting);
}

#[test]
fn station_reaching_zero_hull_in_game_mode_is_destroyed_and_despawned() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let station = sector.stations[0];

    let shot = PendingShot {
        source: WeaponSource::Ship,
        owner: sector.player,
        target: station,
        hardpoint_index: 0,
        weapon_id: "fixed_pulse",
        weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
        damage: 9999.0,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    };
    apply_volley(&mut world, &[shot]);

    assert!(
        world.get_entity(station).is_err(),
        "destroyed station must vanish"
    );
    assert!(!world.resource::<TestSector>().stations.contains(&station));
}
