//! Headless tests for the 4th fleet showroom sector (`SHOWROOM_SECTOR`).

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::{
    AMBER_SECTOR, ActiveSector, BLUE_SECTOR, GATE_ARRIVAL_OFFSET, HOME_SECTOR, Heading, JumpGate,
    NpcRandomNav, Position, SHOWROOM_BOUNDS_HALF_EXTENTS, SHOWROOM_GAP_X, SHOWROOM_SECTOR,
    SHOWROOM_SHIPS, SectorBounds, SectorStore, ShowroomShip, SimulationEvent, SimulationEvents,
    TestSector, default_is_planet_sector, gate_target_sectors, npc_gate_target_sectors, position,
    sector_name, set_motion, showroom_placements, spawn_game_sector, spawn_roaming_random_nav_npcs,
    step,
};

#[test]
fn showroom_lineup_has_all_33_ships_sorted_left_to_right_with_wide_clearance() {
    let placements = showroom_placements();
    assert_eq!(placements.len(), 33);
    assert_eq!(SHOWROOM_SHIPS.len(), 33);

    let bounds = SHOWROOM_BOUNDS_HALF_EXTENTS;
    let scout_width = 25.6_f32;
    let mut prev_right_edge = f32::NEG_INFINITY;
    let mut prev_length = 0.0_f32;

    for placement in &placements {
        // Strictly non-decreasing length from left (-X) to right (+X).
        assert!(
            placement.spec.length >= prev_length,
            "ship {} length {} < previous {}",
            placement.spec.asset_id,
            placement.spec.length,
            prev_length
        );
        prev_length = placement.spec.length;

        // Centered on Z = 0, Y = 0, nose pointing strictly -Z (bow/stern open).
        assert_eq!(placement.position.y, 0.0);
        assert_eq!(placement.position.z, 0.0);
        assert_eq!(placement.heading, Heading::new(0.0, 0.0));
        assert!(placement.heading.forward().dot(Vec3::NEG_Z) > 0.999);

        let left_edge = placement.position.x + placement.spec.min_x;
        let right_edge = placement.position.x + placement.spec.max_x;
        let bow_z = placement.position.z + placement.spec.min_z;
        let stern_z = placement.position.z + placement.spec.max_z;

        // Generous hull-to-hull gap for flying the Scout between every pair.
        if prev_right_edge.is_finite() {
            let gap = left_edge - prev_right_edge;
            assert!(
                (gap - SHOWROOM_GAP_X).abs() < 1e-3,
                "gap before {} is {gap}, expected {SHOWROOM_GAP_X}",
                placement.spec.asset_id
            );
            assert!(
                gap > scout_width * 2.5,
                "Scout must fit cleanly between adjacent ships (gap={gap}, scout_width={scout_width})"
            );
        }
        prev_right_edge = right_edge;

        // Every ship stays well inside the expanded sector bounds with plenty
        // of bow (-Z) and stern (+Z) fly-around room.
        assert!(left_edge > -bounds.x + 300.0, "left margin too tight");
        assert!(right_edge < bounds.x - 300.0, "right margin too tight");
        assert!(bow_z > -bounds.z + 500.0, "bow clearance too tight");
        assert!(stern_z < bounds.z - 500.0, "stern clearance too tight");
    }
}

#[test]
fn player_can_jump_to_showroom_and_back_with_expanded_bounds_and_clean_despawn() {
    let mut world = World::new();
    spawn_game_sector(&mut world);

    assert_eq!(sector_name(SHOWROOM_SECTOR), "FLEET");
    assert!(!default_is_planet_sector(SHOWROOM_SECTOR));
    assert!(gate_target_sectors(HOME_SECTOR).contains(&SHOWROOM_SECTOR));

    // Find the HOME -> SHOWROOM gate and jump through it.
    let home = world.resource::<TestSector>().clone();
    let showroom_gate = home
        .gates
        .iter()
        .copied()
        .find(|&g| world.get::<JumpGate>(g).unwrap().target_sector == SHOWROOM_SECTOR)
        .expect("HOME must have a jumpgate to SHOWROOM_SECTOR");
    let gate_pos = position(&world, showroom_gate);
    set_motion(&mut world, home.player, gate_pos, Vec3::ZERO);
    step(&mut world);

    let showroom = world.resource::<TestSector>().clone();
    assert_eq!(showroom.id, SHOWROOM_SECTOR);
    assert_eq!(world.resource::<ActiveSector>().0, SHOWROOM_SECTOR);
    assert!(showroom.stations.is_empty());
    assert!(showroom.npcs.is_empty());
    assert_eq!(showroom.gates.len(), 1);
    assert_eq!(
        world.resource::<SectorBounds>().half_extents,
        SHOWROOM_BOUNDS_HALF_EXTENTS
    );

    // All 33 ShowroomShip entities are spawned in the sector.
    let ships: Vec<(ShowroomShip, Vec3)> = {
        let mut query = world.query::<(&ShowroomShip, &Position)>();
        query.iter(&world).map(|(s, p)| (*s, p.0)).collect()
    };
    assert_eq!(ships.len(), 33);

    // Player arrived aft of the lineup (+Z) facing straight toward the ships (-Z),
    // completely clear of every ship's bow and stern.
    let player_pos = position(&world, showroom.player);
    let return_gate = showroom.gates[0];
    let return_gate_pos = position(&world, return_gate);
    assert_eq!(
        player_pos,
        return_gate_pos + Vec3::new(0.0, 0.0, -GATE_ARRIVAL_OFFSET)
    );
    assert!(
        player_pos.z > 300.0,
        "player arrival {player_pos:?} must be well aft of the Z=0 ship line"
    );
    let heading = *world.get::<Heading>(showroom.player).unwrap();
    assert!(heading.forward().dot(Vec3::NEG_Z) > 0.999);

    // Wait for return gate cooldown and jump back to HOME_SECTOR.
    set_motion(&mut world, showroom.player, return_gate_pos, Vec3::ZERO);
    for _ in 0..240 {
        step(&mut world);
        if world.resource::<TestSector>().id == HOME_SECTOR {
            break;
        }
    }
    assert_eq!(world.resource::<TestSector>().id, HOME_SECTOR);
    assert_eq!(
        world.resource::<SectorBounds>().half_extents,
        SectorBounds::default().half_extents
    );

    // All 33 ShowroomShip entities were cleanly despawned upon leaving.
    let remaining = {
        let mut query = world.query::<&ShowroomShip>();
        query.iter(&world).count()
    };
    assert_eq!(remaining, 0);
}

#[test]
fn no_npc_navigation_ever_targets_or_enters_showroom_sector() {
    // 1. Static NPC target filter never returns SHOWROOM_SECTOR from any sector.
    for sector in [HOME_SECTOR, BLUE_SECTOR, AMBER_SECTOR, SHOWROOM_SECTOR] {
        assert!(
            !npc_gate_target_sectors(sector).contains(&SHOWROOM_SECTOR),
            "NPC gate targets for sector {sector} must exclude SHOWROOM_SECTOR"
        );
    }

    // 2. Repeated random picks from HOME_SECTOR never choose SHOWROOM_SECTOR.
    let mut nav = NpcRandomNav::new(0xDEAD_BEEF_1234, true);
    for _ in 0..500 {
        let target = nav.pick_gate_target(HOME_SECTOR).expect("valid NPC target");
        assert!(
            target == BLUE_SECTOR || target == AMBER_SECTOR,
            "NPC random nav picked forbidden target {target}"
        );
    }

    // 3. Live simulation with 24 roaming NPCs + trader + miner never sends any
    //    NPC into SHOWROOM_SECTOR.
    let mut world = World::new();
    spawn_game_sector(&mut world);
    spawn_roaming_random_nav_npcs(&mut world, 24, 24, 0x00CA_FEBA_BE42);

    for _ in 0..1200 {
        step(&mut world);
        let events = std::mem::take(&mut world.resource_mut::<SimulationEvents>().items);
        for event in events {
            if let SimulationEvent::NpcSectorTransition { from, to } = event {
                assert_ne!(
                    from, SHOWROOM_SECTOR,
                    "NPC must never depart from SHOWROOM_SECTOR"
                );
                assert_ne!(
                    to, SHOWROOM_SECTOR,
                    "NPC must never jump into SHOWROOM_SECTOR"
                );
            }
        }
    }

    let store = world.resource::<SectorStore>();
    assert!(
        !store.sectors.contains_key(&SHOWROOM_SECTOR),
        "SHOWROOM_SECTOR must never be populated in SectorStore by NPCs"
    );
}
