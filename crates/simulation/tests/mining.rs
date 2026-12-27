use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

#[test]
fn miner_class_has_two_turrets_and_three_utility_mining_hardpoints() {
    let class = &MINER_SHIP_CLASS;
    assert_eq!(class.id, ShipClassId::Miner);
    assert_eq!(class.hardpoint_definitions.len(), 5);
    assert_eq!(
        class.hardpoint_definitions[0].hardpoint_type,
        HardpointType::RotatingTurret
    );
    assert_eq!(
        class.hardpoint_definitions[4].hardpoint_type,
        HardpointType::RotatingTurret
    );
    for hp in &class.hardpoint_definitions[1..=3] {
        assert_eq!(hp.hardpoint_type, HardpointType::Utility);
    }

    let inventory = ModuleInventory::new(class);
    let active_lasers = inventory
        .modules
        .iter()
        .filter(|m| m.definition.id == "mining_laser" && m.active)
        .count();
    assert_eq!(active_lasers, 3);
    assert_eq!(
        max_ore_units(&CargoHold::with_capacity(class.standard_cargo_capacity())),
        30.0
    );
}

#[test]
fn asteroid_collision_blocks_ships_in_3d() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    let ast_pos = HOME_ASTEROID_POSITION;
    let ast_radius = DEFAULT_ASTEROID_RADIUS;
    let ship_radius = ship_collision_radius(&SCOUT_SHIP_CLASS);

    // Place the player straight inside the asteroid moving further inward.
    set_motion(
        &mut world,
        player,
        ast_pos + Vec3::X * 10.0,
        Vec3::NEG_X * 80.0,
    );
    step(&mut world);

    let after_pos = position(&world, player);
    let after_vel = velocity(&world, player);
    let distance = (after_pos - ast_pos).length();
    assert!(
        distance >= ast_radius + ship_radius - 1e-3,
        "player penetrated asteroid hitbox: dist={distance}, min={}",
        ast_radius + ship_radius
    );
    assert!(
        after_vel.x >= -1e-3,
        "inward velocity should be cancelled: vel={after_vel:?}"
    );
}

#[test]
fn mining_beams_span_exact_point_a_to_asteroid_surface_point_b() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let miner = {
        let mut q = world.query_filtered::<Entity, With<NpcMiner>>();
        q.iter(&world).next().expect("miner spawned in game sector")
    };

    // Two ticks: arrive at standoff, then fire the first staggered discrete pulse.
    step(&mut world);
    step(&mut world);

    let beams = world.get::<MiningBeams>(miner).expect("mining beams");
    assert_eq!(
        beams.beams.len(),
        1,
        "only one discrete pulse should fire at a time (no continuous beams)"
    );

    let miner_pos = position(&world, miner);
    let miner_heading = *world.get::<Heading>(miner).unwrap();
    let beam = &beams.beams[0];
    let hp_def = &MINER_SHIP_CLASS.hardpoint_definitions[beam.hardpoint_index];
    let mount_pos = muzzle_world_position(miner_pos, miner_heading, hp_def);
    let forward = local_to_world_direction(hp_def.local_direction, miner_heading).normalize();
    let expected_start = mount_pos + forward * MINING_LASER_MUZZLE_FORWARD;
    assert!(
        (beam.start - expected_start).length() < 1e-3,
        "beam start (Point A) must originate from utility hardpoint muzzle tip"
    );
    let surface_dist = (beam.end - HOME_ASTEROID_POSITION).length();
    assert!(
        (surface_dist - DEFAULT_ASTEROID_RADIUS).abs() < 1e-3,
        "beam end (Point B) must lie on asteroid hitbox surface: {surface_dist}"
    );
    let first_hp = beam.hardpoint_index;

    // After the brief pulse expires, the beam must turn off cleanly.
    for _ in 0..30 {
        step(&mut world);
    }
    let after_pulse = world.get::<MiningBeams>(miner).expect("mining beams");
    assert!(
        after_pulse
            .beams
            .iter()
            .all(|b| b.hardpoint_index != first_hp),
        "beam must turn off after pulse duration"
    );

    // Track ticks until the same hardpoint fires again: must wait ~5 seconds.
    let mut ticks_until_refire = 0usize;
    for tick in 1..=(60 * 6) {
        step(&mut world);
        if world
            .get::<MiningBeams>(miner)
            .expect("mining beams")
            .beams
            .iter()
            .any(|b| b.hardpoint_index == first_hp)
        {
            ticks_until_refire = tick;
            break;
        }
    }
    // 30 ticks already elapsed since firing (~0.5s), so refire should happen near 270 ticks (~4.5s more = 5.0s total).
    assert!(
        (255..=285).contains(&ticks_until_refire),
        "expected ~5s charge between shots on the same beam, got {} ticks after 30",
        ticks_until_refire
    );
}

#[test]
fn ejecting_miner_clears_active_mining_beams() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let miner = {
        let mut q = world.query_filtered::<Entity, With<NpcMiner>>();
        q.iter(&world).next().expect("miner spawned in game sector")
    };

    step(&mut world);
    step(&mut world);
    assert!(
        !world.get::<MiningBeams>(miner).unwrap().beams.is_empty(),
        "miner should have an active pulse beam before eject"
    );

    queue_escape_pod_ejection(&mut world, miner);
    step(&mut world);
    assert!(
        world.get::<MiningBeams>(miner).unwrap().beams.is_empty(),
        "active mining beams must clear immediately on escape pod eject"
    );
}

#[test]
fn miner_fills_cargo_jumps_to_blue_station_sells_ore_and_returns() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let miner = {
        let mut q = world.query_filtered::<Entity, With<NpcMiner>>();
        q.iter(&world).next().expect("miner spawned in game sector")
    };

    let mut mined_events = 0.0;
    let mut sold_at_blue = 0.0;
    let mut returned_home = false;

    for _ in 0..(60 * 60) {
        step(&mut world);
        let events = std::mem::take(&mut world.resource_mut::<SimulationEvents>().items);
        for ev in events {
            match ev {
                SimulationEvent::OreMined { quantity, .. } => mined_events += quantity,
                SimulationEvent::NpcTrade {
                    sector,
                    cargo_id,
                    quantity,
                    bought,
                    ..
                } if !bought && sector == BLUE_SECTOR && cargo_id == ORE_CARGO.id => {
                    sold_at_blue += quantity;
                }
                SimulationEvent::NpcSectorTransition {
                    from: BLUE_SECTOR,
                    to: HOME_SECTOR,
                } => {
                    returned_home = true;
                }
                _ => {}
            }
        }
        let miner_home = world
            .resource::<TestSector>()
            .npcs
            .iter()
            .any(|e| world.get::<NpcMiner>(*e).is_some());
        if sold_at_blue >= 27.0 && returned_home && miner_home {
            break;
        }
    }

    assert!(
        mined_events >= 27.0,
        "miner should mine at least 90% of cargo (27 Ore), got {mined_events}"
    );
    assert!(
        sold_at_blue >= 27.0,
        "miner should sell Ore at the blue station, sold {sold_at_blue}"
    );
    assert!(
        returned_home,
        "miner should return to HOME_SECTOR after selling"
    );
    // Blue station must now hold the delivered Ore on top of its starting 20 Ore.
    let blue_ore = world
        .resource::<SectorStore>()
        .sectors
        .get(&BLUE_SECTOR)
        .expect("blue sector stored")
        .stations[0]
        .inventory
        .cargo
        .quantity(&ORE_CARGO);
    assert!(
        blue_ore >= 47.0,
        "blue station should hold starting 20 + >=27 delivered Ore, got {blue_ore}"
    );
    // Miner should be back in HOME_SECTOR ready to mine again (or already mining).
    let miner_alive = world.get::<NpcMiner>(miner).is_some()
        || world
            .resource::<TestSector>()
            .npcs
            .iter()
            .any(|e| world.get::<NpcMiner>(*e).is_some());
    assert!(
        miner_alive,
        "miner should remain active back in HOME_SECTOR"
    );
}
