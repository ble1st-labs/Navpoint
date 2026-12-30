//! Stationen als Weltentitäten: Trefferboxen halten Schiffe, Kapseln und
//! freie Container draußen und verdecken die Sicht.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const KIND: DockKind = DockKind::Chemistry;
/// Away from the stations and gates of the test sector.
const AT: Vec3 = Vec3::new(150.0, 0.0, 0.0);

/// The test sector with one station of `KIND` at `AT`, known to the player.
fn world_with_station() -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    spawn_dock(&mut world, player, KIND, AT);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    (world, player)
}

/// The largest hit box: the body of the station.
fn body() -> LocalAabb {
    let volume = |b: &LocalAabb| (b.max - b.min).element_product();
    *KIND
        .spec()
        .hull
        .iter()
        .max_by(|a, b| volume(a).total_cmp(&volume(b)))
        .unwrap()
}

/// Lowest and highest corner of all hit boxes.
fn extent() -> (Vec3, Vec3) {
    KIND.spec()
        .hull
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), b| {
            (low.min(b.min), high.max(b.max))
        })
}

/// Lowest and highest hit box surface above and below `at` (station
/// coordinates), for something of `radius`.  The tests measure here instead of
/// assuming a shape of the hull.
fn surfaces_at(at: Vec3, radius: f32) -> (f32, f32) {
    KIND.spec()
        .hull
        .iter()
        .filter(|b| {
            (b.min.x - radius..=b.max.x + radius).contains(&at.x)
                && (b.min.z - radius..=b.max.z + radius).contains(&at.z)
        })
        .fold((f32::MAX, f32::MIN), |(low, high), b| {
            (low.min(b.min.y), high.max(b.max.y))
        })
}

/// Whether a sphere at `centre` (world) reaches into a hit box.
fn reaches_in(centre: Vec3, radius: f32) -> bool {
    let p = centre - AT;
    KIND.spec()
        .hull
        .iter()
        .any(|b| (b.min - p).max(p - b.max).max(Vec3::ZERO).length() < radius - 0.01)
}

fn inside_station(world: &World, ship: Entity) -> bool {
    let position = world.get::<Position>(ship).unwrap().0;
    let rotation = world.get::<Heading>(ship).unwrap().rotation();
    let class = world.get::<ShipState>(ship).unwrap().class.id;
    hull_spheres(class)
        .iter()
        .any(|&(z, radius)| reaches_in(position + rotation * (Vec3::Z * z), radius))
}

fn place(world: &mut World, ship: Entity, at: Vec3, heading: Heading) {
    world.get_mut::<Position>(ship).unwrap().0 = at;
    world.get_mut::<Velocity>(ship).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(ship).unwrap() = heading;
}

#[test]
fn every_station_is_an_entity_of_its_sector() {
    let (mut world, player) = world_with_station();
    // A second ship knowing the same station adds nothing.
    spawn_dock(&mut world, player, KIND, AT);
    spawn_dock(&mut world, player, DockKind::SatelliteBeacon, AT * 2.0);
    let stations = stations_in(&mut world, HOME_SECTOR);
    assert_eq!(stations.len(), 2);
    assert!(
        stations
            .iter()
            .any(|s| (s.kind, s.position, s.yaw) == (KIND, AT, 0.0))
    );
    assert!(stations_in(&mut world, BLUE_SECTOR).is_empty());

    // It stays in the world while another sector is resident, and the sector
    // still holds it on return.
    load_sector(&mut world, BLUE_SECTOR);
    load_sector(&mut world, HOME_SECTOR);
    assert_eq!(stations_in(&mut world, HOME_SECTOR).len(), 2);
    let bounds = world.resource::<SectorBounds>().half_extents;
    assert!(bounds.cmpge((AT * 2.0).abs() + 500.0 * Vec3::X).all());
}

#[test]
fn the_hit_boxes_block_the_line_of_sight() {
    let (mut world, _) = world_with_station();
    let (low, high) = extent();
    let middle = (body().min + body().max) / 2.0;
    let centre = AT + middle;
    // Within the margin of `covers` below, so a dome next to the middle counts.
    let (bottom, top) = surfaces_at(middle, 10.0);
    let above = centre.with_y(AT.y + top + 20.0);
    let below = centre.with_y(AT.y + bottom - 20.0);
    assert!(!line_of_sight(&mut world, HOME_SECTOR, above, below));
    let beside = Vec3::X * (high.x - low.x);
    assert!(line_of_sight(
        &mut world,
        HOME_SECTOR,
        above + beside,
        below + beside
    ));
    assert!(line_of_sight(&mut world, BLUE_SECTOR, above, below));
    let station = stations_in(&mut world, HOME_SECTOR)[0];
    assert!(station.blocks(above, below));
    assert!(station.covers(centre, 0.0));
    assert!(!station.covers(above, 10.0));
    assert!(station.covers(above, 25.0));
    // Touching a face is not crossing the box.
    let unit = LocalAabb::new(Vec3::ZERO, Vec3::ONE);
    assert!(!segment_hits_box(
        Vec3::new(-1.0, 1.0, 0.5),
        Vec3::new(2.0, 1.0, 0.5),
        unit
    ));
    assert!(segment_hits_box(
        Vec3::new(-1.0, 0.5, 0.5),
        Vec3::new(2.0, 0.5, 0.5),
        unit
    ));
}

#[test]
fn every_class_is_pushed_out_with_its_whole_hull() {
    let body = body();
    let middle = (body.min + body.max) / 2.0;
    for class in [
        &SCOUT_SHIP_CLASS,
        &MINER_SHIP_CLASS,
        &HAULER_SHIP_CLASS,
        &STANDARD_SHIP_CLASS,
    ] {
        // Only the hull reaches in from above, the centre stays outside; then
        // the centre itself is inside.
        for start in [
            AT + middle.with_y(body.max.y + 4.0),
            AT + middle,
            AT + middle.with_x(body.max.x - 2.0),
        ] {
            let (mut world, player) = world_with_station();
            initialize_ship_runtime(&mut world, player, class);
            place(&mut world, player, start, Heading::new(0.0, 0.0));
            assert!(inside_station(&world, player));
            step(&mut world);
            assert!(!inside_station(&world, player), "{:?} {start}", class.id);
        }
    }
}

#[test]
fn a_ship_at_full_speed_does_not_slip_into_or_through_the_station() {
    let body = body();
    let middle = AT + (body.min + body.max) / 2.0;
    let (low, high) = extent();
    // From above, diving straight down.
    let (mut world, player) = world_with_station();
    let start = middle.with_y(AT.y + high.y + 100.0);
    place(
        &mut world,
        player,
        start,
        Heading::new(0.0, -core::f32::consts::FRAC_PI_2),
    );
    world.resource_mut::<ControlInput>().throttle = 1.0;
    for _ in 0..3 * 60 {
        step(&mut world);
        assert!(!inside_station(&world, player));
        assert!(world.get::<Position>(player).unwrap().0.y > AT.y + low.y);
    }
}

#[test]
fn an_npc_route_leads_around_a_station_in_its_way() {
    let (mut world, player) = world_with_station();
    let (low, high) = extent();
    let ahead = AT + Vec3::new(0.0, 30.0, low.z - 60.0);
    let behind = AT + Vec3::new(0.0, 30.0, high.z + 60.0);
    let npc = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, ahead);
    world.get_mut::<NpcShip>(npc).unwrap().waypoints = [ahead, behind];
    world.get_mut::<NpcShip>(npc).unwrap().target_index = 1;
    // Out of its way, and the NPC stays active over the whole route.
    place(
        &mut world,
        player,
        AT + Vec3::new(-150.0, 120.0, 0.0),
        Heading::new(0.0, 0.0),
    );
    world.resource_mut::<SimulationConfig>().activation_radius = 2_000.0;
    let mut arrivals = 0;
    let mut target = 1;
    for _ in 0..90 * 60 {
        step(&mut world);
        assert_eq!(*world.get::<Activity>(npc).unwrap(), Activity::Active);
        assert!(
            !inside_station(&world, npc),
            "{} {:?}",
            world.get::<Position>(npc).unwrap().0 - AT,
            world.get::<Heading>(npc).unwrap()
        );
        let next = world.get::<NpcShip>(npc).unwrap().target_index;
        if next != target {
            arrivals += 1;
            target = next;
        }
    }
    assert!(arrivals >= 2, "only {arrivals} arrivals");
}

#[test]
fn a_waypoint_inside_a_station_does_not_hold_an_npc() {
    let (mut world, player) = world_with_station();
    let inside = AT + (body().min + body().max) / 2.0;
    let outside = inside.with_y(AT.y + extent().1.y + 80.0);
    let npc = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, outside);
    world.get_mut::<NpcShip>(npc).unwrap().waypoints = [outside, inside];
    world.get_mut::<NpcShip>(npc).unwrap().target_index = 1;
    place(
        &mut world,
        player,
        outside + Vec3::X * 150.0,
        Heading::new(0.0, 0.0),
    );
    step(&mut world);
    assert_eq!(world.get::<NpcShip>(npc).unwrap().target_index, 0);
}

#[test]
fn drifting_containers_and_capsules_do_not_pass_through() {
    let body = body();
    let middle = AT + (body.min + body.max) / 2.0;
    let (bottom, top) = surfaces_at(middle - AT, 6.5);
    let (bottom, top) = (AT.y + bottom, AT.y + top);
    let (mut world, _) = world_with_station();
    // A container drifting down onto the station.
    let above = middle.with_y(top + 12.0);
    let container = spawn_freight_container(&mut world, FreightSize::Large, above, None).unwrap();
    world
        .get_mut::<FreightContainer>(container)
        .unwrap()
        .unit
        .phase = ContainerPhase::Drifting {
        elapsed: 0.0,
        velocity: Vec3::new(0.0, -8.0, 0.0),
    };
    // A capsule of an ejected ship drifting up into it.
    let below = middle.with_y(bottom - 8.0);
    let npc = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, below);
    queue_escape_pod_ejection(&mut world, npc);
    for _ in 0..12 * 60 {
        step(&mut world);
        let unit = &world.get::<FreightContainer>(container).unwrap().unit;
        assert!(!reaches_in(unit.position, 6.0), "{}", unit.position);
        let pod = world.get::<Position>(npc).unwrap().0;
        assert!(!reaches_in(pod, 3.4), "{pod}");
    }
    // Both came to rest against the hull instead of crossing it.
    let under = AT.y + surfaces_at(middle - AT, 0.0).1;
    assert!(
        world
            .get::<FreightContainer>(container)
            .unwrap()
            .unit
            .position
            .y
            > under
    );
    assert!(world.get::<Position>(npc).unwrap().0.y < middle.y);
}

#[test]
fn a_container_resting_inside_a_hit_box_is_moved_out() {
    let (mut world, _) = world_with_station();
    let inside = AT + (body().min + body().max) / 2.0;
    let container = spawn_freight_container(&mut world, FreightSize::Small, inside, None).unwrap();
    step(&mut world);
    let at = world
        .get::<FreightContainer>(container)
        .unwrap()
        .unit
        .position;
    let station = stations_in(&mut world, HOME_SECTOR)[0];
    assert!(!station.covers(at, 0.0), "{at}");
}

#[test]
fn the_way_around_leads_past_every_station() {
    const AT: Vec3 = Vec3::new(5_000.0, 0.0, 0.0);
    for kind in DockKind::ALL {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        spawn_dock(&mut world, player, kind, AT);
        let stations = stations_in(&mut world, HOME_SECTOR);
        let (low, high) = kind
            .spec()
            .hull
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(low, high), b| {
                (low.min(b.min), high.max(b.max))
            });
        let offsets = [
            Vec3::ZERO,
            Vec3::new(11.0, 17.0, 13.0),
            Vec3::new(-23.0, -9.0, -31.0),
        ];
        for (axis, offset) in (0..3).flat_map(|axis| offsets.map(|offset| (axis, offset))) {
            let mut start = AT + (low + high) / 2.0 + offset;
            let mut goal = start;
            start[axis] = AT[axis] + low[axis] - 60.0;
            goal[axis] = AT[axis] + high[axis] + 60.0;
            for (from, to) in [(start, goal), (goal, start)] {
                let mut at = from;
                for _ in 0..2_000 {
                    let aim = way_around(&stations, at, to, 8.0);
                    at += (aim - at).clamp_length_max(2.0);
                    assert!(!stations[0].covers(at, 0.0), "{kind:?} {}", at - AT);
                    if at.distance(to) < 2.0 {
                        break;
                    }
                }
                assert!(at.distance(to) < 2.0, "{kind:?} stuck at {}", at - AT);
            }
        }
    }
}
