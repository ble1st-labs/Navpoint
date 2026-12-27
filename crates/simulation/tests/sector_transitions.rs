//! Headless tests for the prototype jumpgate sector transitions.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::{
    ActiveSector, BLUE_SECTOR, CargoHold, DockedTo, GATE_ARRIVAL_OFFSET, GATE_TRIGGER_RADIUS,
    HOME_SECTOR, Heading, JumpGate, ModuleInventory, ORE_CARGO, SectorGeneration, ShipState,
    SimulationEvent, SimulationEvents, TestSector, Velocity, position, set_motion,
    spawn_game_sector, step,
};

fn game_world() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    world
}

fn gate_of(world: &World, sector: &TestSector) -> (Entity, JumpGate, Vec3) {
    let gate = sector.gates[0];
    let component = *world.get::<JumpGate>(gate).expect("gate component");
    (gate, component, position(world, gate))
}

fn place_player_at_gate(world: &mut World) {
    let sector = world.resource::<TestSector>().clone();
    let (_, _, gate_position) = gate_of(world, &sector);
    set_motion(world, sector.player, gate_position, Vec3::ZERO);
}

#[test]
fn sectors_spawn_with_their_content_and_generation() {
    let world = game_world();
    let sector = world.resource::<TestSector>().clone();
    assert_eq!(sector.id, HOME_SECTOR);
    assert_eq!(sector.stations.len(), 3);
    assert_eq!(sector.npcs.len(), 3);
    assert_eq!(sector.gates.len(), 2);
    assert_eq!(world.resource::<ActiveSector>().0, HOME_SECTOR);
    assert_eq!(world.resource::<SectorGeneration>().0, 1);
    let (_, gate, _) = gate_of(&world, &sector);
    assert_eq!(gate.target_sector, BLUE_SECTOR);
    assert_eq!(gate.trigger_radius, GATE_TRIGGER_RADIUS);
}

#[test]
fn gates_trigger_only_within_the_radius() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let (_, _, gate_position) = gate_of(&world, &sector);
    // Park exactly outside the trigger radius: no jump.
    set_motion(
        &mut world,
        sector.player,
        gate_position + Vec3::Z * (GATE_TRIGGER_RADIUS + 1.0),
        Vec3::ZERO,
    );
    step(&mut world);
    assert_eq!(world.resource::<TestSector>().clone().id, HOME_SECTOR);

    // Inside the radius: exactly one jump, at most one per step.
    place_player_at_gate(&mut world);
    step(&mut world);
    assert_eq!(world.resource::<TestSector>().clone().id, BLUE_SECTOR);
}

#[test]
fn transition_preserves_player_state_and_unloads_the_old_sector() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    let old_stations = sector.stations.clone();
    let old_npcs = sector.npcs.clone();
    // Damage the hull and load cargo: both must survive the jump untouched.
    world.get_mut::<ShipState>(player).unwrap().hull -= 25.0;
    let hull_before = world.get::<ShipState>(player).unwrap().hull;
    {
        let mut cargo = world.get::<CargoHold>(player).unwrap().clone();
        cargo.add(&ORE_CARGO, 12.0).expect("cargo fits");
        world.entity_mut(player).insert(cargo);
    }
    // A hardpoint target into the old sector is cleared by the transition.
    {
        let mut inventory = world.get::<ModuleInventory>(player).unwrap().clone();
        for hardpoint in &mut inventory.hardpoints {
            hardpoint.target = Some(old_npcs[0]);
        }
        world.entity_mut(player).insert(inventory);
    }

    place_player_at_gate(&mut world);
    step(&mut world);

    let new_sector = world.resource::<TestSector>().clone();
    assert_eq!(new_sector.id, BLUE_SECTOR);
    assert_eq!(new_sector.player, player, "player entity persists");
    // The old sector is unloaded: its entities are despawned.
    for entity in old_stations.iter().chain(&old_npcs) {
        assert!(world.get_entity(*entity).is_err(), "entity {entity:?}");
    }
    // The target sector has exactly one station, no NPCs, and the gate back.
    assert_eq!(new_sector.stations.len(), 1);
    assert_eq!(new_sector.npcs.len(), 0);
    assert_eq!(new_sector.gates.len(), 2);
    let (_, gate, _) = gate_of(&world, &new_sector);
    assert_eq!(gate.target_sector, HOME_SECTOR);
    // Player state survives.
    assert_eq!(world.get::<ShipState>(player).unwrap().hull, hull_before);
    assert_eq!(
        world.get::<CargoHold>(player).unwrap().quantity(&ORE_CARGO),
        12.0
    );
    // Hardpoint targets pointing into the old sector are cleared.
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert!(
        inventory
            .hardpoints
            .iter()
            .all(|hardpoint| hardpoint.target.is_none())
    );
    // The player arrives outside the trigger radius, stationary, nose toward
    // the sector center.
    let (_, _, gate_position) = gate_of(&world, &new_sector);
    let expected_arrival = gate_position + Vec3::new(0.0, 0.0, -GATE_ARRIVAL_OFFSET);
    assert_eq!(position(&world, player), expected_arrival);
    assert_eq!(world.get::<Velocity>(player).unwrap().0, Vec3::ZERO);
    let heading = *world.get::<Heading>(player).unwrap();
    let forward = heading.forward();
    let to_center = (Vec3::ZERO - expected_arrival).normalize();
    assert!(forward.dot(to_center) > 0.999, "forward {forward:?}");
    // Event and bookkeeping.
    assert!(world.resource::<SimulationEvents>().items.contains(
        &SimulationEvent::SectorTransition {
            from: HOME_SECTOR,
            to: BLUE_SECTOR
        }
    ));
    assert_eq!(world.resource::<ActiveSector>().0, BLUE_SECTOR);
    assert_eq!(world.resource::<SectorGeneration>().0, 2);
}

#[test]
fn jump_back_preserves_home_content_and_stock() {
    let mut world = game_world();
    let first_sector = world.resource::<TestSector>().clone();
    // Consume 7 ore from home station 1 (not touched by the NPC trader) before leaving.
    {
        let mut inv = world
            .get::<navpoint_simulation::StationInventory>(first_sector.stations[1])
            .unwrap()
            .clone();
        inv.cargo.remove(&ORE_CARGO, 7.0).expect("remove ore");
        world.entity_mut(first_sector.stations[1]).insert(inv);
    }

    place_player_at_gate(&mut world);
    step(&mut world);
    place_player_at_gate(&mut world);
    for _ in 0..200 {
        step(&mut world);
        if world.resource::<TestSector>().id == HOME_SECTOR {
            break;
        }
    }

    let back = world.resource::<TestSector>().clone();
    assert_eq!(back.id, HOME_SECTOR);
    assert_eq!(back.stations.len(), 3);
    assert_eq!(back.npcs.len(), 3);
    assert_eq!(back.gates.len(), 2);
    // Fresh entities, not the despawned first-sector ones.
    for entity in first_sector.stations.iter().chain(&first_sector.npcs) {
        assert!(!back.stations.contains(entity) && !back.npcs.contains(entity));
    }
    // Station 1 stock must NOT reset to 20.0 after returning.
    assert_eq!(
        world
            .get::<navpoint_simulation::StationInventory>(back.stations[1])
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        13.0
    );
}

#[test]
fn npc_trader_buys_in_home_and_sells_in_inactive_blue_sector() {
    let mut world = game_world();
    let home = world.resource::<TestSector>().clone();
    let initial_home_ore = world
        .get::<navpoint_simulation::StationInventory>(home.stations[0])
        .unwrap()
        .cargo
        .quantity(&ORE_CARGO);
    assert_eq!(initial_home_ore, 20.0);

    // Run enough fixed steps (at 60 Hz) for the trader to buy 5 ore in HOME,
    // fly to the gate, jump into the inactive BLUE sector, sell 5 ore there,
    // and return to HOME.
    let mut bought = false;
    let mut sold = false;
    let mut jumped_out = false;
    let mut jumped_back = false;
    for _ in 0..3000 {
        step(&mut world);
        let events = world.resource::<SimulationEvents>().items.clone();
        for event in events {
            match event {
                SimulationEvent::NpcTrade {
                    sector: HOME_SECTOR,
                    bought: true,
                    quantity: 5.0,
                    ..
                } => bought = true,
                SimulationEvent::NpcTrade {
                    sector: BLUE_SECTOR,
                    bought: false,
                    quantity: 5.0,
                    ..
                } => sold = true,
                SimulationEvent::NpcSectorTransition {
                    from: HOME_SECTOR,
                    to: BLUE_SECTOR,
                } => jumped_out = true,
                SimulationEvent::NpcSectorTransition {
                    from: BLUE_SECTOR,
                    to: HOME_SECTOR,
                } => jumped_back = true,
                _ => {}
            }
        }
        if bought && sold && jumped_out && jumped_back {
            break;
        }
    }
    assert!(bought, "trader should buy ore in HOME_SECTOR");
    assert!(jumped_out, "trader should jump from HOME to BLUE");
    assert!(sold, "trader should sell ore in inactive BLUE_SECTOR");
    assert!(jumped_back, "trader should jump back from BLUE to HOME");

    // Inactive BLUE sector was simulated while not displayed.
    let store = world.resource::<navpoint_simulation::SectorStore>();
    let blue_state = store
        .sectors
        .get(&BLUE_SECTOR)
        .expect("BLUE_SECTOR stored in SectorStore");
    assert!(blue_state.tick > 0, "inactive sector tick must advance");
    assert!(
        blue_state.stations[0].inventory.cargo.quantity(&ORE_CARGO) >= 25.0,
        "blue station should hold sold ore"
    );
    let current_home = world.resource::<TestSector>().clone();
    assert!(
        world
            .get::<navpoint_simulation::StationInventory>(current_home.stations[0])
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO)
            <= 15.0,
        "home station ore must stay reduced after trader bought it"
    );
}

#[test]
fn docked_players_never_jump() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    world.entity_mut(player).insert(DockedTo {
        station: sector.stations[0],
    });
    place_player_at_gate(&mut world);
    step(&mut world);
    assert_eq!(world.resource::<TestSector>().clone().id, HOME_SECTOR);
    assert!(world.get::<DockedTo>(player).is_some());
}

#[test]
fn transitions_are_deterministic() {
    let run = || {
        let mut world = game_world();
        place_player_at_gate(&mut world);
        step(&mut world);
        step(&mut world);
        let sector = world.resource::<TestSector>().clone();
        (
            sector.id,
            position(&world, sector.player),
            *world.get::<Heading>(sector.player).unwrap(),
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn triangle_route_connects_home_amber_and_blue() {
    let mut world = game_world();
    let jump_via = |world: &mut World, target: u32| {
        let sector = world.resource::<TestSector>().clone();
        let gate = sector
            .gates
            .iter()
            .copied()
            .find(|g| world.get::<JumpGate>(*g).unwrap().target_sector == target)
            .expect("gate to target");
        let gate_pos = position(world, gate);
        set_motion(world, sector.player, gate_pos, Vec3::ZERO);
        step(world);
    };

    jump_via(&mut world, navpoint_simulation::AMBER_SECTOR);
    let amber = world.resource::<TestSector>().clone();
    assert_eq!(amber.id, navpoint_simulation::AMBER_SECTOR);
    assert_eq!(amber.stations.len(), 2);
    assert_eq!(amber.npcs.len(), 1);
    assert_eq!(amber.gates.len(), 2);

    jump_via(&mut world, BLUE_SECTOR);
    assert_eq!(world.resource::<TestSector>().id, BLUE_SECTOR);

    jump_via(&mut world, HOME_SECTOR);
    assert_eq!(world.resource::<TestSector>().id, HOME_SECTOR);
}

#[test]
fn gate_cooldown_and_charge_block_jump_until_ready() {
    let mut world = game_world();
    place_player_at_gate(&mut world);
    step(&mut world);
    let blue = world.resource::<TestSector>().clone();
    assert_eq!(blue.id, BLUE_SECTOR);
    let return_gate = blue
        .gates
        .iter()
        .copied()
        .find(|g| world.get::<JumpGate>(*g).unwrap().target_sector == HOME_SECTOR)
        .expect("return gate");
    // Arrival gate enters cooldown with zero charge immediately after transit.
    let gate_state = *world.get::<JumpGate>(return_gate).unwrap();
    assert!(gate_state.cooldown_remaining > 0.0);
    assert!(!gate_state.is_ready());

    // Even parked inside the gate radius, no jump happens while cooling down.
    let return_pos = position(&world, return_gate);
    set_motion(&mut world, blue.player, return_pos, Vec3::ZERO);
    step(&mut world);
    assert_eq!(world.resource::<TestSector>().id, BLUE_SECTOR);

    // Advance enough steps (cooldown 2s + charge 1s = 3s @ 60Hz = 180 ticks).
    for _ in 0..200 {
        step(&mut world);
        if world.resource::<TestSector>().id == HOME_SECTOR {
            break;
        }
    }
    assert_eq!(world.resource::<TestSector>().id, HOME_SECTOR);
}

#[test]
fn safe_arrival_avoids_overlapping_station() {
    let mut world = game_world();
    // Jump into BLUE_SECTOR first, move its station onto the arrival point,
    // then jump back home and back to BLUE_SECTOR to verify safe offset.
    place_player_at_gate(&mut world);
    step(&mut world);
    let blue = world.resource::<TestSector>().clone();
    let return_gate = blue.gates[0];
    let blocked_arrival = position(&world, return_gate) + Vec3::new(0.0, 0.0, -GATE_ARRIVAL_OFFSET);
    set_motion(&mut world, blue.stations[0], blocked_arrival, Vec3::ZERO);

    // Jump back to HOME_SECTOR.
    let return_pos = position(&world, return_gate);
    set_motion(&mut world, blue.player, return_pos, Vec3::ZERO);
    for _ in 0..200 {
        step(&mut world);
        if world.resource::<TestSector>().id == HOME_SECTOR {
            break;
        }
    }
    assert_eq!(world.resource::<TestSector>().id, HOME_SECTOR);

    // Jump back into BLUE_SECTOR; arrival must clear the station docking radius.
    place_player_at_gate(&mut world);
    for _ in 0..200 {
        step(&mut world);
        if world.resource::<TestSector>().id == BLUE_SECTOR {
            break;
        }
    }
    let blue_again = world.resource::<TestSector>().clone();
    let player_pos = position(&world, blue_again.player);
    let station_pos = position(&world, blue_again.stations[0]);
    let min_clearance = world
        .get::<navpoint_simulation::Station>(blue_again.stations[0])
        .unwrap()
        .docking_radius
        + navpoint_simulation::GATE_EXIT_CLEARANCE;
    assert!(
        player_pos.distance(station_pos) >= min_clearance - 0.01,
        "arrival {player_pos:?} too close to station {station_pos:?}"
    );
}

#[test]
fn roaming_random_nav_ships_jump_out_and_return() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let spawned =
        navpoint_simulation::spawn_roaming_random_nav_npcs(&mut world, 12, 12, 0x4E41_5650_CAFE);
    assert_eq!(spawned.len(), 12);

    // Put the first roamer directly in jump mode heading to BLUE_SECTOR from close range.
    let roamer = spawned[0];
    let blue_gate = world.resource::<TestSector>().gates[0];
    let gate_pos = position(&world, blue_gate);
    {
        let mut nav = world
            .get_mut::<navpoint_simulation::NpcRandomNav>(roamer)
            .unwrap();
        nav.roam_sectors = true;
        nav.hops_until_jump = 0;
        nav.pending_jump_target = Some(BLUE_SECTOR);
    }
    set_motion(&mut world, roamer, gate_pos, Vec3::ZERO);

    let mut jumped_out = false;
    let mut returned_home = false;
    let mut ticks_in_blue = 0;
    for _ in 0..3600 {
        step(&mut world);
        let events = std::mem::take(&mut world.resource_mut::<SimulationEvents>().items);
        for ev in events {
            if let SimulationEvent::NpcSectorTransition { from, to } = ev {
                if from == HOME_SECTOR
                    && (to == BLUE_SECTOR || to == navpoint_simulation::AMBER_SECTOR)
                {
                    jumped_out = true;
                }
                if (from == BLUE_SECTOR || from == navpoint_simulation::AMBER_SECTOR)
                    && to == HOME_SECTOR
                {
                    returned_home = true;
                }
            }
        }
        // Speed up the return check once our roamer is wandering in BLUE_SECTOR.
        if jumped_out && !returned_home {
            ticks_in_blue += 1;
            if ticks_in_blue == 5
                && let Some(blue) = world
                    .resource_mut::<navpoint_simulation::SectorStore>()
                    .sectors
                    .get_mut(&BLUE_SECTOR)
                && let Some(npc) = blue.npcs.iter_mut().find(|n| n.random_nav.is_some())
                && let Some(nav) = &mut npc.random_nav
            {
                nav.pending_jump_target = Some(HOME_SECTOR);
            }
        }
        if jumped_out && returned_home {
            break;
        }
    }
    assert!(jumped_out, "expected roamer to jump out of HOME_SECTOR");
    assert!(
        returned_home,
        "expected roamer to return back to HOME_SECTOR"
    );
}

#[test]
fn is_planet_sector_follows_sector_transitions() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    assert!(world.resource::<navpoint_simulation::IsPlanetSector>().0);

    navpoint_simulation::load_sector(&mut world, BLUE_SECTOR);
    assert!(!world.resource::<navpoint_simulation::IsPlanetSector>().0);

    navpoint_simulation::load_sector(&mut world, navpoint_simulation::AMBER_SECTOR);
    assert!(world.resource::<navpoint_simulation::IsPlanetSector>().0);

    navpoint_simulation::load_sector(&mut world, HOME_SECTOR);
    assert!(world.resource::<navpoint_simulation::IsPlanetSector>().0);
}
