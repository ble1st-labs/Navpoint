use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// The player scout: 110 units of food in the hull, 10 in its one container.
/// The start sector also holds a loaded small and large free container.
fn loaded_scout(food: f32) -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.entity_mut(player).remove::<DockedTo>();
    let mut aboard = cargo_aboard(&mut world, player).unwrap();
    aboard.stacks.clear();
    aboard.add(&FOOD_CARGO, food).unwrap();
    stow_cargo(&mut world, player, &aboard);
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

fn held(world: &mut World, ship: Entity) -> Vec<FreightContainer> {
    containers_of(world, ship)
        .into_iter()
        .map(|(_, container)| container)
        .collect()
}

fn one(world: &mut World, ship: Entity) -> FreightContainer {
    let mut containers = held(world, ship);
    assert_eq!(containers.len(), 1, "{containers:?}");
    containers.remove(0)
}

fn all(world: &mut World) -> Vec<(Entity, FreightContainer)> {
    let mut found = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .map(|(entity, container)| (entity, container.clone()))
        .collect::<Vec<_>>();
    found.sort_by_key(|(_, container)| container.id);
    found
}

fn by_id(world: &mut World, id: u32) -> FreightContainer {
    all(world)
        .into_iter()
        .map(|(_, container)| container)
        .find(|container| container.id == id)
        .expect("container")
}

fn food(quantity: f32) -> [CargoStack; 1] {
    [CargoStack::new(&FOOD_CARGO, quantity)]
}

fn hull(world: &World, ship: Entity) -> (f32, f32) {
    let cargo = world.get::<CargoHold>(ship).unwrap();
    (cargo.volume_capacity, cargo.used_volume())
}

#[test]
fn only_the_hull_is_ship_cargo_and_every_class_brings_its_containers() {
    let (mut world, player) = loaded_scout(0.5);
    for (class, hull_volume, count, size, total) in [
        (&SCOUT_SHIP_CLASS, 110.0, 1, FreightSize::Small, 140.0),
        (&MINER_SHIP_CLASS, 0.0, 2, FreightSize::Small, 60.0),
        (&HAULER_SHIP_CLASS, 200.0, 6, FreightSize::Large, 800.0),
        (&STANDARD_SHIP_CLASS, 100.0, 2, FreightSize::Large, 300.0),
    ] {
        initialize_ship_runtime(&mut world, player, class);
        let containers = held(&mut world, player);
        assert_eq!(containers.len(), count, "{}", class.name);
        assert!(containers.iter().all(|c| {
            c.size == size && c.link == FreightLink::Mounted(player) && c.unit.cargo.is_empty()
        }));
        assert_eq!(hull(&world, player), (hull_volume, 0.0));
        let aboard = cargo_aboard(&mut world, player).unwrap();
        assert_eq!(aboard.volume_capacity, total);
        assert_eq!(aboard.mass_capacity, class.standard_cargo_capacity().mass);
    }
    let mut ids = all(&mut world)
        .iter()
        .map(|(_, c)| c.id)
        .collect::<Vec<_>>();
    let count = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), count, "numbers are unique");
}

#[test]
fn loading_fills_the_hull_first_and_unloading_empties_the_containers_first() {
    let (mut world, player) = loaded_scout(120.0);
    assert_eq!(hull(&world, player), (110.0, 110.0));
    assert_eq!(one(&mut world, player).unit.cargo, food(10.0));

    let mut aboard = cargo_aboard(&mut world, player).unwrap();
    aboard.remove(&FOOD_CARGO, 15.0).unwrap();
    stow_cargo(&mut world, player, &aboard);
    assert!(one(&mut world, player).unit.cargo.is_empty());
    assert_eq!(hull(&world, player), (110.0, 105.0));
}

#[test]
fn a_container_keeps_its_load_when_the_ship_cargo_changes() {
    let (mut world, player) = loaded_scout(0.5);
    initialize_ship_runtime(&mut world, player, &SCOUT_SHIP_CLASS);
    let ore = |quantity| CargoStack::new(&ORE_CARGO, quantity);
    let mut aboard = cargo_aboard(&mut world, player).unwrap();
    aboard.add(&ORE_CARGO, 30.0).unwrap();
    stow_cargo(&mut world, player, &aboard);
    // By mass the hull holds 27 units; three go into the container.
    assert_eq!(one(&mut world, player).unit.cargo, [ore(3.0)]);

    let mut aboard = cargo_aboard(&mut world, player).unwrap();
    aboard.remove(&ORE_CARGO, 3.0).unwrap();
    aboard.add(&FOOD_CARGO, 5.0).unwrap();
    stow_cargo(&mut world, player, &aboard);
    // The ore left the container; two food still fit the hull by mass.
    assert_eq!(one(&mut world, player).unit.cargo, food(3.0));
    let hull_cargo = world.get::<CargoHold>(player).unwrap();
    assert_eq!(hull_cargo.quantity(&ORE_CARGO), 27.0);
    assert_eq!(hull_cargo.quantity(&FOOD_CARGO), 2.0);
}

#[test]
fn releasing_takes_the_container_with_its_load_below_the_ship() {
    let (mut world, player) = loaded_scout(120.0);
    let start = world.get::<Position>(player).unwrap().0;
    let mass = world.get::<ShipState>(player).unwrap().total_mass;
    let id = one(&mut world, player).id;
    toggle(&mut world, player);

    assert!(held(&mut world, player).is_empty());
    assert_eq!(hull(&world, player), (110.0, 110.0));
    let lighter = world.get::<ShipState>(player).unwrap().total_mass;
    assert_eq!(lighter, mass - 10.0);

    run(&mut world, 11);
    let floating = by_id(&mut world, id);
    assert_eq!(floating.link, FreightLink::Free);
    assert_eq!(floating.unit.cargo, food(10.0));
    assert_eq!(floating.unit.phase, ContainerPhase::Floating);
    let drop = start.y - floating.unit.position.y;
    assert!((drop - RELEASE_DISTANCE - 1.15).abs() < 0.6, "{drop}");
}

#[test]
fn the_tractor_beam_brings_it_back_and_thrusters_dock_it() {
    let (mut world, player) = loaded_scout(120.0);
    let id = one(&mut world, player).id;
    toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    let fetched = one(&mut world, player);
    // Its own one is the nearest, ahead of the two free start containers.
    assert_eq!(fetched.id, id);
    assert_eq!(fetched.link, FreightLink::Fetching(player));
    assert_eq!(fetched.unit.phase, ContainerPhase::Towed { beam: Some(0) });

    let mut docking = false;
    for _ in 0..30 * 60 {
        step(&mut world);
        let container = one(&mut world, player);
        docking |= container.unit.phase == ContainerPhase::Docking;
        if container.link == FreightLink::Mounted(player) {
            break;
        }
    }
    assert!(docking, "the last metres are flown by thrusters");
    assert_eq!(one(&mut world, player).link, FreightLink::Mounted(player));
    assert_eq!(
        cargo_aboard(&mut world, player).unwrap().used_volume(),
        120.0
    );
}

#[test]
fn toggling_while_fetching_lets_the_container_float() {
    let (mut world, player) = loaded_scout(10.0);
    toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    toggle(&mut world, player);
    assert!(held(&mut world, player).is_empty());
}

#[test]
fn a_moving_ship_tows_the_container_but_cannot_dock_it() {
    let (mut world, player) = loaded_scout(120.0);
    toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    world.resource_mut::<ControlInput>().throttle = 0.02;
    run(&mut world, 12);
    let towed = one(&mut world, player);
    assert_eq!(towed.link, FreightLink::Fetching(player));
    let ship = world.get::<Position>(player).unwrap().0;
    let distance = towed.unit.position.distance(ship);
    assert!(
        distance < 30.0 && distance > 5.0,
        "held close, not inside: {distance}"
    );
}

#[test]
fn containers_beyond_the_beam_stay_put() {
    let (mut world, player) = loaded_scout(120.0);
    toggle(&mut world, player);
    run(&mut world, 11);
    world.get_mut::<Position>(player).unwrap().0.x += TRACTOR_RANGE + 150.0;
    let before = all(&mut world);
    toggle(&mut world, player);
    run(&mut world, 2);
    assert!(held(&mut world, player).is_empty());
    for (entity, container) in before {
        if container.link == FreightLink::Free {
            let now = world.get::<FreightContainer>(entity).unwrap();
            assert_eq!(now.unit.position, container.unit.position);
        }
    }
}

#[test]
fn any_ship_takes_any_container_but_a_small_one_only_one() {
    let (mut world, player) = loaded_scout(10.0);
    let start = world.get::<Position>(player).unwrap().0;
    // Put a free large container right below the scout, nearer than anything.
    toggle(&mut world, player);
    run(&mut world, 11);
    let large = spawn_freight_container(
        &mut world,
        FreightSize::Large,
        start + Vec3::new(0.0, -20.0, 0.0),
        None,
    )
    .unwrap();
    toggle(&mut world, player);
    run(&mut world, 30);
    let carried = one(&mut world, player);
    assert_eq!(carried.size, FreightSize::Large);
    assert_eq!(carried.link, FreightLink::Mounted(player));
    let hitch = freight_rig(ShipClassId::Scout, FreightSize::Large).berths[0];
    assert!((carried.unit.position - start).distance(hitch) < 0.1);
    assert_eq!(world.get::<FreightContainer>(large).unwrap().id, carried.id);
    assert_eq!(
        cargo_aboard(&mut world, player).unwrap().volume_capacity,
        210.0
    );

    queue_container_pickup(&mut world, player);
    step(&mut world);
    assert_eq!(held(&mut world, player).len(), 1);
}

#[test]
fn a_miner_takes_two_small_or_one_large() {
    let classes = ShipClassId::Miner;
    assert_eq!(places(classes), 2);
    assert_eq!(places_taken(classes, FreightSize::Small), 1);
    assert_eq!(places_taken(classes, FreightSize::Large), 2);
    assert_eq!(places_taken(ShipClassId::Hauler, FreightSize::Small), 1);
    assert_eq!(places_taken(ShipClassId::Scout, FreightSize::Large), 1);
}

#[test]
fn a_partly_loaded_ship_fetches_more_on_request() {
    let (mut world, player) = loaded_scout(10.0);
    initialize_ship_runtime(&mut world, player, &HAULER_SHIP_CLASS);
    let own = held(&mut world, player)
        .iter()
        .map(|c| c.id)
        .collect::<Vec<_>>();
    toggle(&mut world, player);
    run(&mut world, 11);
    // Five of its six are gone for now; one and the two start ones are left.
    for (entity, container) in all(&mut world) {
        if own[1..].contains(&container.id) {
            world
                .get_mut::<FreightContainer>(entity)
                .unwrap()
                .unit
                .position
                .y -= 1000.0;
        }
    }
    toggle(&mut world, player);
    run(&mut world, 60);
    let carried = held(&mut world, player);
    assert_eq!(carried.len(), 3);
    assert!(
        carried
            .iter()
            .all(|c| c.link == FreightLink::Mounted(player)),
        "{carried:?}"
    );

    let near = world.get::<Position>(player).unwrap().0 + Vec3::Y * -40.0;
    for (entity, container) in all(&mut world) {
        if own[1..].contains(&container.id) {
            world
                .get_mut::<FreightContainer>(entity)
                .unwrap()
                .unit
                .position = near;
        }
    }
    queue_container_pickup(&mut world, player);
    step(&mut world);
    let carried = held(&mut world, player);
    assert_eq!(carried.len(), 6);
    let mut berths = carried.iter().map(|c| c.unit.berth).collect::<Vec<_>>();
    berths.sort_unstable();
    assert_eq!(berths, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn mounted_containers_change_sector_with_the_ship_and_fetched_ones_do_not() {
    let (mut world, player) = loaded_scout(120.0);
    let id = one(&mut world, player).id;
    load_sector(&mut world, BLUE_SECTOR);
    step(&mut world);
    assert_eq!(by_id(&mut world, id).sector, BLUE_SECTOR);

    load_sector(&mut world, HOME_SECTOR);
    toggle(&mut world, player);
    run(&mut world, 11);
    toggle(&mut world, player);
    load_sector(&mut world, BLUE_SECTOR);
    step(&mut world);
    let left = by_id(&mut world, id);
    assert_eq!((left.link, left.sector), (FreightLink::Free, HOME_SECTOR));
}

#[test]
fn ejecting_leaves_the_containers_behind() {
    let (mut world, player) = loaded_scout(120.0);
    let id = one(&mut world, player).id;
    // The player only leaves a destroyed ship; this is the mark it gets.
    world.entity_mut(player).insert(EscapePodEjected);
    run(&mut world, 1);
    let left = by_id(&mut world, id);
    assert_eq!(left.link, FreightLink::Free);
    assert_eq!(left.unit.cargo, food(10.0));
}

#[test]
fn npc_containers_are_stored_with_their_sector_and_come_back() {
    let (mut world, _) = loaded_scout(10.0);
    let npc = world.resource::<TestSector>().npcs[0];
    let mut aboard = cargo_aboard(&mut world, npc).unwrap();
    aboard.stacks.clear();
    aboard.add(&ORE_CARGO, 60.0).unwrap();
    stow_cargo(&mut world, npc, &aboard);
    let ids = held(&mut world, npc)
        .iter()
        .map(|c| c.id)
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 2);

    load_sector(&mut world, BLUE_SECTOR);
    let stored = world.resource::<SectorStore>().sectors[&HOME_SECTOR]
        .npcs
        .iter()
        .find(|npc| npc.containers.iter().any(|c| c.id == ids[0]))
        .expect("stored with its containers")
        .clone();
    assert_eq!(stored.cargo_aboard().quantity(&ORE_CARGO), 60.0);
    let alive = all(&mut world).into_iter().map(|(_, c)| c.id);
    let kept = world
        .resource::<SectorStore>()
        .sectors
        .values()
        .flat_map(|sector| &sector.npcs)
        .flat_map(|npc| &npc.containers)
        .map(|c| c.id);
    let mut every = alive.chain(kept).collect::<Vec<_>>();
    every.sort_unstable();
    let count = every.len();
    every.dedup();
    assert_eq!(every.len(), count, "numbers are unique");

    load_sector(&mut world, HOME_SECTOR);
    let back = by_id(&mut world, ids[0]);
    let FreightLink::Mounted(npc) = back.link else {
        panic!("{back:?}");
    };
    // Exactly the stored ones; none are fitted a second time.
    assert_eq!(held(&mut world, npc).len(), 2);
    assert_eq!(
        cargo_aboard(&mut world, npc).unwrap().quantity(&ORE_CARGO),
        60.0
    );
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
    let shapes = [LARGE_CONTAINER_SHAPE; 6];
    let around = Surroundings::default();
    advance_containers(&HAULER_RIG, &pose, &mut units, &shapes, &around, true, 0.1);
    let pulled = units
        .iter()
        .filter(|unit| matches!(unit.phase, ContainerPhase::Towed { beam: Some(_) }))
        .count();
    assert_eq!(pulled, HAULER_RIG.holds);
}

#[test]
fn fetched_containers_fly_around_the_hull() {
    let classes = [
        ShipClassId::Scout,
        ShipClassId::Miner,
        ShipClassId::Hauler,
        ShipClassId::Standard,
    ];
    let pose = ShipPose::new(Vec3::ZERO, Heading::new(0.0, 0.0), Vec3::ZERO);
    for class in classes {
        for size in [FreightSize::Small, FreightSize::Large] {
            let rig = freight_rig(class, size);
            for from in [Vec3::new(0.0, 60.0, 0.0), Vec3::new(70.0, 0.0, 0.0)] {
                let mut unit = release_unit(rig, &pose, 0);
                unit.phase = ContainerPhase::Floating;
                unit.position = from;
                let mut units = vec![unit];
                let shapes = [size.shape()];
                let around = Surroundings::default();
                for _ in 0..6000 {
                    let towing =
                        advance_containers(rig, &pose, &mut units, &shapes, &around, true, 0.05);
                    if !towing.docked.is_empty() {
                        break;
                    }
                    let unit = &units[0];
                    let inside = unit.position.abs().cmplt(rig.hull).all();
                    assert!(
                        !inside || unit.phase == ContainerPhase::Docking,
                        "{class:?} {size:?} clipped the hull at {}",
                        unit.position
                    );
                }
                assert!(units.is_empty(), "{class:?} {size:?} from {from}");
            }
        }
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
