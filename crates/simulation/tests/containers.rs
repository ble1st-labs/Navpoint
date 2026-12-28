use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// The player scout: 110 units in the hull, one container of 30.
fn loaded_scout(food: f32) -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.entity_mut(player).remove::<DockedTo>();
    let mut cargo = world.get_mut::<CargoHold>(player).unwrap();
    cargo.stacks.clear();
    cargo.add(&FOOD_CARGO, food).unwrap();
    recompute_ship_derived(&mut world, player);
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    (world, player)
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * 60 {
        step(world);
    }
}

fn toggle(world: &mut World, ship: Entity) {
    queue_container_toggle(world, ship);
    step(world);
}

fn unit(world: &World, ship: Entity) -> ContainerUnit {
    world.get::<DetachedContainers>(ship).unwrap().units[0].clone()
}

#[test]
fn releasing_takes_the_overflow_and_drifts_below_the_ship() {
    let (mut world, player) = loaded_scout(120.0);
    let start = world.get::<Position>(player).unwrap().0;
    let mass = world.get::<ShipState>(player).unwrap().total_mass;
    toggle(&mut world, player);

    let cargo = world.get::<CargoHold>(player).unwrap();
    assert_eq!((cargo.volume_capacity, cargo.used_volume()), (110.0, 110.0));
    assert_eq!(
        unit(&world, player).cargo,
        [CargoStack::new(&FOOD_CARGO, 10.0)]
    );
    assert_eq!(
        world.get::<ShipState>(player).unwrap().total_mass,
        mass - 10.0
    );

    run(&mut world, 11);
    let floating = unit(&world, player);
    assert_eq!(floating.phase, ContainerPhase::Floating);
    let drop = start.y - floating.position.y;
    assert!((drop - RELEASE_DISTANCE - 1.15).abs() < 0.6, "{drop}");
}

#[test]
fn the_tractor_beam_brings_it_back_and_thrusters_dock_it() {
    let (mut world, player) = loaded_scout(120.0);
    toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    assert_eq!(
        unit(&world, player).phase,
        ContainerPhase::Towed { beam: Some(0) }
    );
    let mut docking = false;
    for _ in 0..30 * 60 {
        step(&mut world);
        match world.get::<DetachedContainers>(player) {
            Some(out) => docking |= out.units[0].phase == ContainerPhase::Docking,
            None => break,
        }
    }
    assert!(docking, "the last metres are flown by thrusters");
    assert!(world.get::<DetachedContainers>(player).is_none());
    let cargo = world.get::<CargoHold>(player).unwrap();
    assert_eq!((cargo.volume_capacity, cargo.used_volume()), (140.0, 120.0));
}

#[test]
fn a_moving_ship_tows_the_container_but_cannot_dock_it() {
    let (mut world, player) = loaded_scout(120.0);
    toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    world.resource_mut::<ControlInput>().throttle = 0.02;
    run(&mut world, 12);
    let towed = unit(&world, player);
    assert!(
        matches!(towed.phase, ContainerPhase::Towed { .. }),
        "{towed:?}"
    );
    let ship = world.get::<Position>(player).unwrap().0;
    let distance = towed.position.distance(ship);
    assert!(
        distance < 30.0 && distance > 5.0,
        "held close, not inside: {distance}"
    );
}

#[test]
fn a_container_beyond_the_beam_stays_put() {
    let (mut world, player) = loaded_scout(120.0);
    toggle(&mut world, player);
    run(&mut world, 11);
    world.get_mut::<Position>(player).unwrap().0.x += TRACTOR_RANGE + 50.0;
    toggle(&mut world, player);
    let before = unit(&world, player).position;
    run(&mut world, 2);
    assert_eq!(unit(&world, player).position, before);
}

#[test]
fn a_hauler_pulls_only_as_many_containers_as_it_has_beams() {
    let pose = ShipPose::new(Vec3::ZERO, Heading::new(0.0, 0.0), Vec3::ZERO);
    let mut units: Vec<ContainerUnit> = (0..6)
        .map(|berth| {
            let mut unit = release_unit(&HAULER_RIG, &pose, berth);
            unit.phase = ContainerPhase::Floating;
            unit.position = Vec3::new(if berth < 3 { -60.0 } else { 60.0 }, 0.0, 0.0);
            unit
        })
        .collect();
    advance_containers(&HAULER_RIG, &pose, &mut units, true, 0.1);
    let pulled = units
        .iter()
        .filter(|unit| matches!(unit.phase, ContainerPhase::Towed { beam: Some(_) }))
        .count();
    assert_eq!(pulled, HAULER_RIG.projectors.len());
}

#[test]
fn fetched_containers_fly_around_the_hull() {
    for rig in [&SCOUT_RIG, &MINER_RIG, &HAULER_RIG] {
        let pose = ShipPose::new(Vec3::ZERO, Heading::new(0.0, 0.0), Vec3::ZERO);
        let mut unit = release_unit(rig, &pose, 0);
        // Start on the far side of the ship.
        unit.phase = ContainerPhase::Floating;
        unit.position = if rig.side {
            Vec3::new(60.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 40.0, 0.0)
        };
        let mut units = vec![unit];
        for _ in 0..3000 {
            let docked = advance_containers(rig, &pose, &mut units, true, 0.05);
            if !docked.is_empty() {
                break;
            }
            let unit = &units[0];
            let inside = unit.position.abs().cmplt(rig.hull).all();
            assert!(
                !inside || unit.phase == ContainerPhase::Docking,
                "clipped the hull at {}",
                unit.position
            );
        }
        assert!(units.is_empty(), "did not dock: {:?}", units[0]);
    }
}

#[test]
fn the_player_cannot_fly_through_another_ship() {
    let (mut world, player) = loaded_scout(10.0);
    let other = world.resource::<SectorRegistry>().npcs[0];
    world.entity_mut(other).remove::<DockedTo>();
    let at = world.get::<Position>(other).unwrap().0;
    world.get_mut::<Position>(player).unwrap().0 = at + Vec3::X * 0.5;
    step(&mut world);
    let apart = world
        .get::<Position>(player)
        .unwrap()
        .0
        .distance(world.get::<Position>(other).unwrap().0);
    assert!(apart > 8.0, "{apart}");
}
