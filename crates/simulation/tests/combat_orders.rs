//! Haltungen, Kampfbefehle und ihre Rangfolge.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// Weit weg von den Stationen und Schiffen des Testsektors.
const FIELD: Vec3 = Vec3::new(0.0, 150.0, -350.0);

fn sector() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    world
}

fn npc(world: &mut World, at: Vec3) -> Entity {
    spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, at)
}

fn order(world: &mut World, ship: Entity, order: FleetOrder<TargetRequest>) {
    issue_order(world, ship, order, OrderMode::Replace).expect("order");
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
    }
}

/// Run until `done`, at most for `seconds`.
fn until(world: &mut World, seconds: f32, mut done: impl FnMut(&World) -> bool) -> bool {
    (0..(seconds * 60.0) as usize).any(|_| {
        run(world, 1.0 / 60.0);
        done(world)
    })
}

fn at(world: &World, ship: Entity) -> Vec3 {
    world.get::<Position>(ship).unwrap().0
}

fn orders(world: &World, ship: Entity) -> ShipOrders {
    world.get::<ShipOrders>(ship).unwrap().clone()
}

fn reaction(world: &World, ship: Entity) -> Option<ReactionKind> {
    orders(world, ship).reaction.map(|reaction| reaction.kind)
}

/// Shield and hull together.
fn strength(world: &World, ship: Entity) -> f32 {
    let state = world.get::<ShipState>(ship).unwrap();
    let shield = world.get::<ShieldState>(ship).map_or(0.0, |s| s.current);
    state.hull + shield
}

fn attack(world: &mut World, attacker: Entity, victim: Entity) {
    order(
        world,
        attacker,
        FleetOrder::Attack {
            target: TargetRequest::Ship(victim),
        },
    );
}

#[test]
fn an_attack_runs_until_the_target_is_destroyed() {
    let mut world = sector();
    let attacker = npc(&mut world, FIELD + Vec3::X * 350.0);
    let victim = npc(&mut world, FIELD);
    attack(&mut world, attacker, victim);
    let destroyed = until(&mut world, 240.0, |world| {
        world.get::<ShipState>(victim).unwrap().hull <= 0.0
    });
    assert!(destroyed, "left {}", strength(&world, victim));
    run(&mut world, 1.0);
    assert!(orders(&world, attacker).tasks.is_empty());
    let distance = at(&world, attacker).distance(at(&world, victim));
    assert!(distance > 50.0, "keeps its distance: {distance}");
}

#[test]
fn a_peaceful_ship_flees_and_takes_up_its_order_again() {
    let mut world = sector();
    let victim = npc(&mut world, FIELD);
    let goal = FIELD + Vec3::X * 450.0;
    order(
        &mut world,
        victim,
        FleetOrder::FlyTo {
            sector: HOME_SECTOR,
            point: goal,
        },
    );
    set_stance(&mut world, victim, Some(Stance::Peaceful)).unwrap();
    let attacker = npc(&mut world, FIELD - Vec3::X * 150.0);
    record_attack(&mut world, victim, attacker);
    run(&mut world, 0.5);
    assert_eq!(reaction(&world, victim), Some(ReactionKind::Flee));
    assert_eq!(orders(&world, victim).tasks.len(), 1, "the order waits");
    // Without further hits it calms down and goes on.
    let arrived = until(&mut world, 150.0, |world| {
        orders(world, victim).tasks.is_empty()
    });
    assert!(
        arrived,
        "{:?} at {}",
        orders(&world, victim),
        at(&world, victim)
    );
    assert!(at(&world, victim).distance(goal) < 8.0);
}

#[test]
fn a_defensive_ship_shoots_back_and_keeps_its_course() {
    let mut world = sector();
    let ship = npc(&mut world, FIELD);
    let goal = FIELD - Vec3::X * 450.0;
    order(
        &mut world,
        ship,
        FleetOrder::FlyTo {
            sector: HOME_SECTOR,
            point: goal,
        },
    );
    let attacker = npc(&mut world, FIELD - Vec3::X * 300.0);
    let before = strength(&world, attacker);
    record_attack(&mut world, ship, attacker);
    let hit = until(&mut world, 20.0, |world| strength(world, attacker) < before);
    assert!(hit, "never hit");
    assert_eq!(reaction(&world, ship), None);
    assert!(until(&mut world, 60.0, |world| orders(world, ship)
        .tasks
        .is_empty()));
    assert!(at(&world, ship).distance(goal) < 8.0);
}

#[test]
fn a_badly_damaged_ship_retreats_before_anything_else() {
    let mut world = sector();
    let ship = npc(&mut world, FIELD);
    set_stance(&mut world, ship, Some(Stance::Aggressive)).unwrap();
    let attacker = npc(&mut world, FIELD - Vec3::X * 100.0);
    let max = world.get::<ShipState>(ship).unwrap().class.hull_max;
    world.get_mut::<ShipState>(ship).unwrap().hull = max * 0.2;
    record_attack(&mut world, ship, attacker);
    run(&mut world, 0.2);
    assert_eq!(reaction(&world, ship), Some(ReactionKind::Retreat));
}

#[test]
fn a_patrol_engages_hostiles_within_its_leash_only() {
    let mut world = sector();
    let points = [FIELD - Vec3::X * 100.0, FIELD + Vec3::X * 100.0];
    let patrol = npc(&mut world, points[0]);
    order(
        &mut world,
        patrol,
        FleetOrder::Patrol {
            sector: HOME_SECTOR,
            route: PatrolRoute::new(&points).unwrap(),
        },
    );
    assert!(until(&mut world, 30.0, |world| at(world, patrol)
        .distance(points[1])
        < 25.0));
    assert!(until(&mut world, 30.0, |world| at(world, patrol)
        .distance(points[0])
        < 25.0));

    // It is shot at from too far off the route to give chase.
    let far = npc(&mut world, FIELD + Vec3::Z * (PATROL_LEASH + 30.0));
    record_attack(&mut world, patrol, far);
    run(&mut world, 2.0);
    assert_eq!(reaction(&world, patrol), None);

    let near = npc(&mut world, FIELD + Vec3::Z * 250.0);
    world.entity_mut(near).insert(Hostile);
    let before = strength(&world, near);
    let hit = until(&mut world, 30.0, |world| strength(world, near) < before);
    assert!(
        hit,
        "{:?} at {}",
        orders(&world, patrol),
        at(&world, patrol)
    );
    assert_eq!(reaction(&world, patrol), Some(ReactionKind::Engage));
    assert_eq!(orders(&world, patrol).tasks.len(), 1, "the patrol waits");

    world.entity_mut(near).remove::<Hostile>();
    world.get_mut::<ShipState>(near).unwrap().hull = 0.0;
    run(&mut world, 1.0);
    assert_eq!(reaction(&world, patrol), None);
    assert!(until(&mut world, 30.0, |world| at(world, patrol)
        .distance(points[0])
        < 25.0
        || at(world, patrol).distance(points[1]) < 25.0));
}

#[test]
fn a_guard_stays_with_its_charge_and_meets_the_attacker() {
    let mut world = sector();
    let charge = npc(&mut world, FIELD);
    let guard = npc(&mut world, FIELD + Vec3::X * 250.0);
    order(
        &mut world,
        guard,
        FleetOrder::Guard {
            target: TargetRequest::Ship(charge),
        },
    );
    run(&mut world, 20.0);
    assert!(
        at(&world, guard).distance(FIELD) < 120.0,
        "{}",
        at(&world, guard)
    );

    let attacker = npc(&mut world, FIELD - Vec3::X * 280.0);
    record_attack(&mut world, attacker, charge);
    let before = strength(&world, attacker);
    record_attack(&mut world, charge, attacker);
    let hit = until(&mut world, 30.0, |world| strength(world, attacker) < before);
    assert!(hit, "{:?} at {}", orders(&world, guard), at(&world, guard));

    // The guard ends when there is nothing left to guard.
    world.get_mut::<ShipState>(charge).unwrap().hull = 0.0;
    run(&mut world, 1.0);
    assert!(orders(&world, guard).tasks.is_empty());
}

#[test]
fn an_escort_follows_through_the_gate_and_ends_on_arrival() {
    let mut world = sector();
    let leader = npc(&mut world, Vec3::new(300.0, 0.0, 300.0));
    let escort = npc(&mut world, Vec3::new(200.0, 0.0, 250.0));
    let there = Vec3::new(100.0, 50.0, -100.0);
    order(
        &mut world,
        leader,
        FleetOrder::FlyTo {
            sector: BLUE_SECTOR,
            point: there,
        },
    );
    order(
        &mut world,
        escort,
        FleetOrder::Escort {
            target: TargetRequest::Ship(leader),
        },
    );
    run(&mut world, 90.0);
    let stored = stored_orders(&world);
    assert_eq!(stored.len(), 2);
    for (sector, _, fleet) in stored {
        assert_eq!(sector, BLUE_SECTOR);
        assert!(fleet.tasks.is_empty(), "{fleet:?}");
    }
}
