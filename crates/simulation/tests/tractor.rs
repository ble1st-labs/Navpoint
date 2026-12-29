use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};
use navpoint_simulation::*;

const CLASSES: [ShipClassId; 4] = [
    ShipClassId::Scout,
    ShipClassId::Miner,
    ShipClassId::Hauler,
    ShipClassId::Standard,
];
const SIZES: [FreightSize; 2] = [FreightSize::Small, FreightSize::Large];

fn rigs() -> Vec<(&'static str, &'static ContainerRig)> {
    vec![
        ("scout", &SCOUT_RIG),
        ("miner", &MINER_RIG),
        ("hauler", &HAULER_RIG),
        ("standard", &STANDARD_RIG),
        ("amboss", &AMBOSS_RIG),
    ]
}

/// Directions to the faces and corners of a cube.
fn directions() -> Vec<Vec3> {
    let mut found = Vec::new();
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                if (x, y, z) != (0, 0, 0) {
                    found.push(Vec3::new(x as f32, y as f32, z as f32).normalize());
                }
            }
        }
    }
    found
}

fn still() -> ShipPose {
    ShipPose::new(Vec3::ZERO, Heading::new(0.0, 0.0), Vec3::ZERO)
}

fn carried_box(rig: &ContainerRig, berth: usize, shape: ObjectShape) -> LocalAabb {
    let centre = rig.berths[berth] + shape.offset;
    LocalAabb::new(centre - shape.half, centre + shape.half)
}

fn corners(b: &GripBox) -> impl Iterator<Item = Vec3> + '_ {
    (0..8).map(|i| {
        let sign = |bit: u32| if i & bit == 0 { -1.0 } else { 1.0 };
        b.centre + b.rotation * (b.half * Vec3::new(sign(1), sign(2), sign(4)))
    })
}

#[test]
fn a_grip_takes_four_points_of_one_face_from_different_emitters() {
    let object = GripBox {
        centre: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        half: Vec3::new(2.0, 2.0, 4.0),
    };
    let down = Vec3::NEG_Y;
    let emitters = [-6.0_f32, -2.0, 2.0, 6.0].map(|x| (Vec3::new(x, 20.0, 0.0), down));
    let grip = four_point_grip(&object, &emitters, |_, _| false).unwrap();
    let mut used = grip.map(|beam| beam.emitter);
    used.sort_unstable();
    assert_eq!(used, [0, 1, 2, 3]);
    for (i, beam) in grip.iter().enumerate() {
        assert_eq!(beam.point.y, 2.0, "all on the face towards the emitters");
        assert!(corners(&object).any(|c| c.distance(beam.point) < 1.2));
        // Neighbours in the list are neighbours of the frame.
        let next = grip[(i + 1) % 4].point;
        assert!(next.x == beam.point.x || next.z == beam.point.z);
    }
    // One emitter may serve all four points if there is no other.
    let one = four_point_grip(&object, &emitters[..1], |_, _| false).unwrap();
    assert!(one.iter().all(|beam| beam.emitter == 0));
}

#[test]
fn without_four_free_points_there_is_no_grip() {
    let object = GripBox {
        centre: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        half: Vec3::splat(2.0),
    };
    let above = [(Vec3::new(0.0, 20.0, 0.0), Vec3::NEG_Y)];
    // Facing away.
    assert!(four_point_grip(&object, &[(above[0].0, Vec3::Y)], |_, _| false).is_none());
    // A plate between emitter and object hides two of the points.
    let plate = [LocalAabb::new(
        Vec3::new(0.0, 8.0, -9.0),
        Vec3::new(9.0, 9.0, 9.0),
    )];
    let blocked = |from: Vec3, to: Vec3| segment_hits_hull(&plate, from, to);
    assert!(four_point_grip(&object, &above, blocked).is_none());
    // A second emitter on the covered side completes it, and no beam crosses.
    let both = [above[0], (Vec3::new(20.0, 6.0, 0.0), Vec3::NEG_X)];
    let grip = four_point_grip(&object, &both, blocked).unwrap();
    for beam in grip {
        assert!(!blocked(both[beam.emitter].0, beam.point));
    }
    assert!(grip.iter().any(|beam| beam.emitter == 1));
}

#[test]
fn ship_emitters_sit_outside_the_hull_and_face_all_ways() {
    for (name, rig) in rigs() {
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            for facing in [axis, -axis] {
                assert!(
                    rig.projectors.iter().any(|p| p.facing == facing),
                    "{name}: no emitter facing {facing}"
                );
            }
        }
        for projector in rig.projectors {
            // A short beam straight out of the socket is free.
            let out = projector.position + projector.facing * 0.5;
            assert!(
                !rig.blocks(projector.position, out),
                "{name}: emitter at {} is inside a hit box",
                projector.position
            );
        }
    }
    for (class, holds) in CLASSES.into_iter().zip([1, 1, 3, 1]) {
        assert_eq!(container_rig(class).holds, holds, "{class:?}");
        for size in SIZES {
            assert_eq!(freight_rig(class, size).holds, holds, "{class:?} {size:?}");
        }
    }
    assert_eq!(AMBOSS_RIG.holds, 2);
}

/// The space around every ship: an object there can be gripped.
#[test]
fn ships_grip_objects_from_all_around() {
    let pose = still();
    let shapes = [
        ("small", SMALL_CONTAINER_SHAPE),
        ("large", LARGE_CONTAINER_SHAPE),
        ("pod", pod_shape(ShipClassId::Standard)),
    ];
    let mut missing = Vec::new();
    for (name, rig) in rigs() {
        // Outside the hull, and for large ships still within the beam's reach.
        for distance in [1.0, 1.3, 2.0] {
            for direction in directions() {
                // Scale a box around the hull so that long ships are covered.
                let reach = rig.hull + Vec3::splat(20.0);
                let from = direction / (direction.abs() / reach).max_element() * distance;
                if from.length() > TRACTOR_RANGE {
                    continue;
                }
                for (size, shape) in shapes {
                    if ship_grip(rig, &pose, shape, from, &Surroundings::default()).is_none() {
                        missing.push(format!("{name} {size} at {from}"));
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Pull one container into `berth` while the berths in `filled` are taken.
fn fill(
    rig: &ContainerRig,
    shape: ObjectShape,
    berth: usize,
    filled: &[usize],
    from: Vec3,
) -> Result<(), String> {
    let pose = still();
    let carried = filled
        .iter()
        .map(|&other| carried_box(rig, other, shape))
        .collect::<Vec<_>>();
    let around = Surroundings {
        carried: &carried,
        obstacles: &[],
    };
    let mut unit = release_unit(rig, &pose, berth);
    unit.phase = ContainerPhase::Floating;
    unit.position = from;
    let mut units = vec![unit];
    for _ in 0..1200 {
        let towing = advance_containers(rig, &pose, &mut units, &[shape], &around, true, 0.1);
        for (_, grip) in &towing.grips {
            for beam in grip {
                let emitter = rig.projectors[beam.emitter].position;
                if rig.blocks(emitter, beam.point)
                    || segment_hits_hull(&carried, emitter, beam.point)
                {
                    return Err(format!("beam from {emitter} to {} blocked", beam.point));
                }
            }
        }
        if !towing.docked.is_empty() {
            return Ok(());
        }
        let unit = &units[0];
        if unit.position.abs().cmplt(rig.hull).all() && unit.phase != ContainerPhase::Docking {
            return Err(format!("clipped the hull at {}", unit.position));
        }
    }
    Err(format!("stuck at {}", units[0].position))
}

#[test]
fn every_container_place_is_filled_from_all_sides() {
    let mut failed = Vec::new();
    let mut layouts = Vec::new();
    for class in CLASSES {
        for size in SIZES {
            layouts.push((
                format!("{class:?} {size:?}"),
                freight_rig(class, size),
                size,
            ));
        }
    }
    layouts.push(("Amboss Large".into(), &AMBOSS_RIG, FreightSize::Large));
    for (name, rig, size) in layouts {
        let shape = size.shape();
        for berth in 0..rig.berths.len() {
            let others = (0..rig.berths.len())
                .filter(|&other| other != berth)
                .collect::<Vec<_>>();
            for direction in directions() {
                for distance in [45.0, 95.0] {
                    let from = direction * distance;
                    // Not from within the hull.
                    if from.abs().cmplt(rig.hull + shape.half + 2.0).all() {
                        continue;
                    }
                    for filled in [&[][..], &others[..]] {
                        if let Err(error) = fill(rig, shape, berth, filled, from) {
                            failed.push(format!(
                                "{name} berth {berth} from {from} with {filled:?}: {error}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} failures:\n{}",
        failed.len(),
        failed[..failed.len().min(40)].join("\n")
    );
}

/// Where the game tests happen: far from every station and ship.
const OPEN_SPACE: Vec3 = Vec3::new(0.0, 250.0, 0.0);

/// The boxes a little smaller: an emitter on a face may be off by rounding
/// after the way to world coordinates and back.
fn crosses(boxes: &[LocalAabb], from: Vec3, to: Vec3) -> bool {
    boxes
        .iter()
        .any(|b| segment_hits_box(from, to, LocalAabb::new(b.min + 0.01, b.max - 0.01)))
}

/// The beams of this tick stay out of the ship.
fn assert_holds_clear(world: &mut World, ship: Entity, rig: &ContainerRig) {
    let pose = ShipPose::new(
        world.get::<Position>(ship).unwrap().0,
        *world.get::<Heading>(ship).unwrap(),
        Vec3::ZERO,
    );
    for hold in &world.resource::<TractorHolds>().0 {
        assert_eq!(hold.holder, ship);
        for beam in hold.beams {
            let (from, to) = (pose.local(beam.from), pose.local(beam.to));
            assert!(from.distance(rig.projectors[beam.emitter].position) < 0.01);
            for boxes in rig.occluders {
                assert!(
                    !crosses(boxes, from, to),
                    "beam {from} -> {to} through the hull"
                );
            }
        }
    }
}

#[test]
fn every_ship_fills_all_its_places_in_the_sector() {
    for class in [
        &SCOUT_SHIP_CLASS,
        &MINER_SHIP_CLASS,
        &HAULER_SHIP_CLASS,
        &STANDARD_SHIP_CLASS,
    ] {
        for size in SIZES {
            let mut world = World::new();
            spawn_game_sector(&mut world);
            let ship = world.resource::<TestSector>().player;
            world.entity_mut(ship).remove::<DockedTo>();
            initialize_ship_runtime(&mut world, ship, class);
            let everything = world
                .query_filtered::<Entity, With<FreightContainer>>()
                .iter(&world)
                .collect::<Vec<_>>();
            for container in everything {
                world.despawn(container);
            }
            world.get_mut::<Position>(ship).unwrap().0 = OPEN_SPACE;
            world.get_mut::<Velocity>(ship).unwrap().0 = Vec3::ZERO;
            let rig = freight_rig(class.id, size);
            let count = rig.berths.len();
            let starts = [
                Vec3::new(60.0, 10.0, 20.0),
                Vec3::new(-60.0, -10.0, -30.0),
                Vec3::new(5.0, 55.0, -40.0),
                Vec3::new(-10.0, -55.0, 40.0),
                Vec3::new(20.0, 30.0, 85.0),
                Vec3::new(-25.0, 25.0, -90.0),
            ];
            for start in &starts[..count] {
                spawn_freight_container(&mut world, size, OPEN_SPACE + *start, None).unwrap();
            }
            queue_container_pickup(&mut world, ship);
            let mut most = 0;
            for _ in 0..90 * 60 {
                step(&mut world);
                assert_holds_clear(&mut world, ship, rig);
                most = most.max(world.resource::<TractorHolds>().0.len());
                if containers_of(&mut world, ship)
                    .iter()
                    .all(|(_, c)| c.link == FreightLink::Mounted(ship))
                {
                    break;
                }
            }
            let held = containers_of(&mut world, ship);
            assert_eq!(held.len(), count, "{} {size:?}", class.name);
            assert!(
                held.iter()
                    .all(|(_, c)| c.link == FreightLink::Mounted(ship)),
                "{} {size:?}: {held:?}",
                class.name
            );
            assert_eq!(most, count.min(rig.holds), "{} {size:?}", class.name);
        }
    }
}

#[test]
fn a_hull_in_the_way_stops_the_beam() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let ship = world.resource::<TestSector>().player;
    world.entity_mut(ship).remove::<DockedTo>();
    let everything = world
        .query_filtered::<Entity, With<FreightContainer>>()
        .iter(&world)
        .collect::<Vec<_>>();
    for container in everything {
        world.despawn(container);
    }
    world.get_mut::<Position>(ship).unwrap().0 = OPEN_SPACE;
    world.get_mut::<Velocity>(ship).unwrap().0 = Vec3::ZERO;
    let start = OPEN_SPACE + Vec3::new(0.0, 0.0, -90.0);
    let container = spawn_freight_container(&mut world, FreightSize::Small, start, None).unwrap();
    // A large hauler right between the two.
    spawn_stationary_target_npc(
        &mut world,
        &HAULER_SHIP_CLASS,
        OPEN_SPACE + Vec3::new(0.0, 0.0, -45.0),
    );
    // Turned across, it hides the whole container.
    let npc = *world.resource::<SectorRegistry>().npcs.last().unwrap();
    world.get_mut::<Heading>(npc).unwrap().yaw = core::f32::consts::FRAC_PI_2;
    queue_container_pickup(&mut world, ship);
    for _ in 0..120 {
        step(&mut world);
    }
    assert!(world.resource::<TractorHolds>().0.is_empty());
    let kept = world.get::<FreightContainer>(container).unwrap();
    assert_eq!(kept.unit.position, start);
}

/// Every station with a terminal can grip a large container in each cell and
/// in front of it, and pull one in from behind.
#[test]
fn station_emitters_grip_every_terminal_cell() {
    let kinds = [
        DockKind::Salvage,
        DockKind::Trade,
        DockKind::Refinery,
        DockKind::Industry,
        DockKind::Depot,
        DockKind::Habitat,
        DockKind::Guard,
        DockKind::Headquarters,
        DockKind::Farm,
        DockKind::Outfitter,
        DockKind::Exchange,
        DockKind::SectorHq,
        DockKind::Research,
        DockKind::PlatformLight,
        DockKind::PlatformMedium,
        DockKind::PlatformHeavy,
        DockKind::Chemistry,
        DockKind::Electronics,
        DockKind::Arsenal,
        DockKind::Manufactory,
        DockKind::Shipyard,
    ];
    let mut missing = Vec::new();
    for kind in kinds {
        let spec = kind.spec();
        let Some(terminal) = spec.terminal else {
            continue;
        };
        let emitters = spec
            .emitters
            .iter()
            .map(|e| (e.position, e.facing))
            .collect::<Vec<_>>();
        for (index, cell) in terminal.cells.iter().enumerate() {
            for (place, centre) in [("cell", cell.centre), ("mouth", cell.mouth)] {
                let object = GripBox {
                    centre,
                    rotation: Quat::IDENTITY,
                    half: LARGE_CONTAINER_SHAPE.half,
                };
                let blocked = |from, to| segment_hits_hull(spec.hull, from, to);
                if four_point_grip(&object, &emitters, blocked).is_none() {
                    missing.push(format!("{kind:?} {place} {index} at {centre}"));
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{} places:\n{}",
        missing.len(),
        missing[..missing.len().min(60)].join("\n")
    );
}

#[test]
fn a_station_tows_a_container_from_its_field_into_a_cell() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let sector = world.resource::<TestSector>().id;
    let at = Vec3::new(-700.0, 0.0, -700.0);
    spawn_dock(&mut world, player, DockKind::Salvage, at);
    let station = stations_in(&mut world, sector)
        .into_iter()
        .find(|s| s.kind == DockKind::Salvage)
        .unwrap();
    let cell = DockKind::Salvage.spec().terminal.unwrap().cells[0];
    let mut centre = station.world(cell.mouth + Vec3::new(10.0, 8.0, 30.0));
    let object = world.spawn_empty().id();
    for goal in [station.world(cell.mouth), station.world(cell.centre)] {
        for _ in 0..60 * 60 {
            if centre == goal {
                break;
            }
            world.get_resource_or_init::<TractorHolds>().0.clear();
            let object_box = GripBox {
                centre,
                rotation: Quat::IDENTITY,
                half: LARGE_CONTAINER_SHAPE.half,
            };
            centre = tow_by_station(
                &mut world,
                &station,
                StationTow {
                    object,
                    object_box,
                    goals: &[goal],
                    reach: 8.0 / 60.0,
                    closed: &[],
                },
            )
            .unwrap_or_else(|| panic!("no grip at {}", station.local(centre)));
            let holds = &world.resource::<TractorHolds>().0;
            assert_eq!(holds.len(), 1);
            assert_eq!((holds[0].holder, holds[0].object), (station.entity, object));
        }
        assert_eq!(centre, goal, "stopped at {}", station.local(centre));
    }
}
