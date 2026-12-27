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
    assert_eq!(sector.npcs.len(), 2);
    assert_eq!(sector.gates.len(), 1);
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
    assert_eq!(new_sector.gates.len(), 1);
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
fn jump_back_restores_the_home_content() {
    let mut world = game_world();
    let first_sector = world.resource::<TestSector>().clone();

    place_player_at_gate(&mut world);
    step(&mut world);
    place_player_at_gate(&mut world);
    step(&mut world);

    let back = world.resource::<TestSector>().clone();
    assert_eq!(back.id, HOME_SECTOR);
    assert_eq!(back.stations.len(), 3);
    assert_eq!(back.npcs.len(), 2);
    assert_eq!(back.gates.len(), 1);
    // Fresh entities, not the despawned first-sector ones.
    for entity in first_sector.stations.iter().chain(&first_sector.npcs) {
        assert!(!back.stations.contains(entity) && !back.npcs.contains(entity));
    }
    // Game stock was re-applied to the restored stations.
    for station in &back.stations {
        assert_eq!(
            world
                .get::<navpoint_simulation::StationInventory>(*station)
                .unwrap()
                .cargo
                .quantity(&ORE_CARGO),
            20.0
        );
    }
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
