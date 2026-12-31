use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn scout_beside_pod() -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.entity_mut(player).remove::<DockedTo>();
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    let at = world.get::<Position>(player).unwrap().0 + Vec3::new(24.0, 0.0, 0.0);
    spawn_salvage_pod(&mut world, player, at);
    (world, player)
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * 60 {
        step(world);
    }
}

fn pod(world: &World, ship: Entity) -> SalvagePod {
    world.get::<SalvagePod>(ship).unwrap().clone()
}

fn toggle(world: &mut World, ship: Entity) {
    queue_salvage_toggle(world, ship);
    step(world);
}

fn offset(world: &World, ship: Entity) -> Vec3 {
    pod(world, ship).unit.position - world.get::<Position>(ship).unwrap().0
}

#[test]
fn the_scout_takes_a_foreign_pod_below_itself() {
    let (mut world, player) = scout_beside_pod();
    toggle(&mut world, player);
    assert_eq!(
        pod(&world, player).unit.phase,
        ContainerPhase::Towed { beam: Some(0) }
    );
    run(&mut world, 20);
    assert_eq!(pod(&world, player).mounted, Some(false));
    assert!(offset(&world, player).distance(Vec3::new(0.0, -4.6, 1.0)) < 0.1);

    // The containers stay put while the pod hangs below them.
    queue_container_toggle(&mut world, player);
    step(&mut world);
    let containers = containers_of(&mut world, player);
    assert_eq!(containers.len(), 1);
    assert_eq!(containers[0].1.link, FreightLink::Mounted(player));

    toggle(&mut world, player);
    run(&mut world, 11);
    assert_eq!(pod(&world, player).mounted, None);
    assert!(offset(&world, player).y < -25.0);
}

#[test]
fn an_empty_niche_takes_the_pod() {
    let (mut world, player) = scout_beside_pod();
    queue_container_toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    run(&mut world, 30);
    assert_eq!(pod(&world, player).mounted, Some(true));
    assert!(offset(&world, player).distance(Vec3::new(0.0, -1.15, 1.0)) < 0.1);
}

#[test]
fn own_capsules_are_never_taken_in() {
    let (mut world, player) = scout_beside_pod();
    world.get_mut::<SalvagePod>(player).unwrap().own = true;
    let before = pod(&world, player);
    toggle(&mut world, player);
    run(&mut world, 5);
    assert_eq!(pod(&world, player), before);
}
