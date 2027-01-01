//! Every function of every one of the 26 ships (`docs/ship-verification.md`).
//! Each test is a loop over all classes and reports every failing ship at once.

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::turret_coverage::{
    TURRET_COVERAGE_AZIMUTH_STEPS, TURRET_COVERAGE_SAMPLE_COUNT, TurretDirectionStatus,
    combined_turret_direction_status, measure_combined_turret_coverage,
    turret_coverage_direction_grid,
};
use navpoint_simulation::*;

/// The test sector with the player in a ship of `class`, alone in open space.
fn open_space(class: &'static ShipClassDefinition) -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    initialize_ship_runtime(&mut world, player, class);
    for entity in sector.npcs.iter().chain(&sector.stations) {
        world.despawn(*entity);
    }
    // Only the player keeps its containers: nothing else floats about.
    let others = world
        .query::<(Entity, &FreightContainer)>()
        .iter(&world)
        .filter(|(_, container)| container.link.ship() != Some(player))
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for container in others {
        world.despawn(container);
    }
    {
        let mut live = world.resource_mut::<TestSector>();
        live.npcs.clear();
        live.stations.clear();
    }
    world.insert_resource(SectorRegistry {
        ships: vec![player],
        ..Default::default()
    });
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    world.resource_mut::<CombatEvents>().clear();
    (world, player)
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        step(world);
    }
}

/// Step until `done`; `false` after `seconds`.
fn run_until(world: &mut World, seconds: f32, mut done: impl FnMut(&mut World) -> bool) -> bool {
    for _ in 0..(seconds * 60.0) as usize {
        if done(world) {
            return true;
        }
        step(world);
    }
    done(world)
}

/// A resting hostile NPC.
fn enemy(world: &mut World, position: Vec3) -> Entity {
    let npc = spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, position);
    world.entity_mut(npc).insert(Hostile);
    npc
}

/// An entity to be docked to where only the docked state matters.
fn moor(world: &mut World, ship: Entity) -> Entity {
    let dock = world.spawn(Position(Vec3::ZERO)).id();
    world.entity_mut(ship).insert(DockedTo { station: dock });
    dock
}

fn mounted_weapon(world: &World, ship: Entity, index: usize) -> Option<&'static WeaponDefinition> {
    let inventory = world.get::<ModuleInventory>(ship)?;
    let id = inventory.hardpoints[index].module_instance_id?;
    inventory.module(id)?.definition.weapon
}

/// Switch a mount on with a full magazine and charge.
fn ready(world: &mut World, ship: Entity, index: usize) {
    let weapon = mounted_weapon(world, ship, index).expect("a weapon");
    let instance = world.get::<ModuleInventory>(ship).unwrap().hardpoints[index]
        .module_instance_id
        .unwrap();
    set_module_active(world, ship, instance, true).unwrap();
    let mut inventory = world.get_mut::<ModuleInventory>(ship).unwrap();
    let hardpoint = &mut inventory.hardpoints[index];
    hardpoint.enabled = true;
    hardpoint.ammo = weapon.ammo_capacity;
    hardpoint.charge = weapon.required_charge_energy();
}

fn fired_by(world: &World, ship: Entity, index: usize) -> bool {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .any(|event| match event {
            CombatEvent::WeaponFired { shot } => {
                shot.owner == ship && shot.hardpoint_index == index
            }
            CombatEvent::MineLaid { owner, .. } => *owner == ship,
            CombatEvent::PointDefenseFired {
                owner,
                hardpoint_index,
                ..
            } => *owner == ship && *hardpoint_index == index,
            _ => false,
        })
}

/// Every module with a weapon which `mount` takes.
fn candidates(mount: &HardpointDefinition) -> Vec<&'static ModuleDefinition> {
    MODULE_DEFINITIONS
        .iter()
        .copied()
        .filter(|module| module.weapon.is_some() && mount.accepts(module))
        .collect()
}

/// World direction of `yaw`/`pitch` in the frame of a mount, the ship level.
fn mount_direction(mount: &HardpointDefinition, yaw: f32, pitch: f32) -> Vec3 {
    hardpoint_to_ship_direction(
        direction_from_local_yaw_pitch(yaw.to_radians(), pitch.to_radians()),
        mount,
    )
}

/// Starting points of missiles homing on the ship, all round and at three
/// elevations.  The side the gun sits on comes first.
fn flyby_starts(mount: &HardpointDefinition) -> Vec<Vec3> {
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
    let outward = Vec3::new(muzzle.x, 0.0, muzzle.z).normalize_or(Vec3::NEG_Z);
    let mut starts = Vec::new();
    for turn in [0.0f32, 90.0, -90.0, 45.0, -45.0, 180.0, 135.0, -135.0] {
        for rise in [0.58, 0.2, 1.2] {
            let side = bevy_math::Quat::from_rotation_y(turn.to_radians()) * outward;
            let from = (side + Vec3::Y * rise).normalize() * (muzzle.length() + 650.0);
            starts.push(from);
        }
    }
    starts
}

/// Whether a missile coming from any of [`flyby_starts`] makes `done` true.
fn any_flyby(
    class: &'static ShipClassDefinition,
    index: usize,
    module: &'static ModuleDefinition,
    done: impl Fn(&CombatEvent, Entity) -> bool,
) -> bool {
    flyby_starts(&class.hardpoint_definitions[index])
        .into_iter()
        .any(|from| {
            let (mut world, player) = open_space(class);
            moor(&mut world, player);
            swap_weapon(&mut world, player, index, Some(module)).unwrap();
            world.entity_mut(player).remove::<DockedTo>();
            ready(&mut world, player, index);
            incoming_missile(&mut world, player, from);
            run_until(&mut world, 4.0, |world| {
                world
                    .resource::<CombatEvents>()
                    .items
                    .iter()
                    .any(|event| done(event, player))
            })
        })
}

/// The first direction at which the own hull leaves a turret a free shot.
fn clear_direction(class: &ShipClassDefinition, mount: &HardpointDefinition) -> Option<Vec3> {
    [0.0, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0]
        .into_iter()
        .map(|yaw| mount_direction(mount, yaw, 25.0))
        .find(|&direction| {
            !direction_occluded_by_self(
                occlusion_origin_local(mount),
                direction,
                400.0,
                class.self_occlusion_boxes,
            )
        })
}

// ---------------------------------------------------------------------------
// Turrets and fixed weapons
// ---------------------------------------------------------------------------

/// Share of the directions of the arc (yaw all round, elevation 0 to 60
/// degrees) which the own hull does not cover.
fn arc_share(class: &ShipClassDefinition, mount: &HardpointDefinition) -> f32 {
    let origin = occlusion_origin_local(mount);
    let mut clear = 0;
    let mut total = 0;
    for pitch in [0.0, 10.0, 25.0, 45.0, 60.0] {
        for step in 0..36 {
            let direction = mount_direction(mount, step as f32 * 10.0, pitch);
            total += 1;
            clear += usize::from(!direction_occluded_by_self(
                origin,
                direction,
                400.0,
                class.self_occlusion_boxes,
            ));
        }
    }
    clear as f32 / total as f32
}

/// No turret is walled in: each sees at least two fifths of its arc, the hull
/// leaves every fixed gun its way ahead.
#[test]
fn every_mount_of_every_ship_has_a_usable_arc() {
    let mut poor = Vec::new();
    for class in SHIP_CLASSES {
        for mount in class.hardpoint_definitions {
            if mount.is_rotating() {
                let share = arc_share(class, mount);
                println!("{:10} {:24} {:5.1} %", class.name, mount.id, share * 100.0);
                if share < 0.4 {
                    poor.push((mount.id, share));
                }
            } else if direction_occluded_by_self(
                occlusion_origin_local(mount),
                Vec3::NEG_Z,
                550.0,
                class.self_occlusion_boxes,
            ) {
                poor.push((mount.id, 0.0));
            }
        }
    }
    assert!(poor.is_empty(), "{poor:?}");
}

#[test]
fn combined_coverage_grid_is_fixed_and_includes_both_poles() {
    let grid = turret_coverage_direction_grid();
    assert_eq!(grid.len(), TURRET_COVERAGE_SAMPLE_COUNT);
    assert_eq!(grid.len(), 2_522);
    assert_eq!(grid.first().unwrap().direction, Vec3::NEG_Y);
    assert_eq!(grid.first().unwrap().elevation_degrees, -90);
    assert_eq!(grid.last().unwrap().direction, Vec3::Y);
    assert_eq!(grid.last().unwrap().elevation_degrees, 90);
    assert_eq!(
        grid.iter()
            .filter(|sample| sample.elevation_degrees == -90)
            .count(),
        1
    );
    assert_eq!(
        grid.iter()
            .filter(|sample| sample.elevation_degrees == 90)
            .count(),
        1
    );

    let mut labels = BTreeSet::new();
    let mut quantized_directions = BTreeSet::new();
    for sample in &grid {
        assert!(sample.direction.is_finite());
        assert!((sample.direction.length() - 1.0).abs() < 1e-5);
        assert!(labels.insert((sample.elevation_degrees, sample.azimuth_degrees)));
        let quantized = sample.direction.to_array().map(|value| {
            if value == 0.0 {
                0
            } else {
                (value * 1_000_000.0).round() as i32
            }
        });
        assert!(quantized_directions.insert(quantized));
    }
    assert_eq!(labels.len(), grid.len());
    assert_eq!(quantized_directions.len(), grid.len());

    for elevation in (-85..=85).step_by(5) {
        let row = grid
            .iter()
            .filter(|sample| sample.elevation_degrees == elevation)
            .collect::<Vec<_>>();
        assert_eq!(row.len(), TURRET_COVERAGE_AZIMUTH_STEPS);
        for (index, sample) in row.iter().enumerate() {
            assert_eq!(sample.azimuth_degrees, index as i32 * 5);
        }
    }
    for (azimuth, expected) in [
        (0, Vec3::NEG_Z),
        (90, Vec3::X),
        (180, Vec3::Z),
        (270, Vec3::NEG_X),
    ] {
        let sample = grid
            .iter()
            .find(|sample| sample.elevation_degrees == 0 && sample.azimuth_degrees == azimuth)
            .unwrap();
        assert!(sample.direction.distance(expected) < 1e-5);
    }
    assert_eq!(grid, turret_coverage_direction_grid());
}

#[test]
fn combined_coverage_unions_a_free_turret_with_an_occluded_turret() {
    let boxes = MINER_SHIP_CLASS.self_occlusion_boxes;
    assert_eq!(
        combined_turret_direction_status(&MINER_HARDPOINTS[0..1], Vec3::NEG_Z, boxes),
        TurretDirectionStatus::SelfOccluded
    );
    assert_eq!(
        combined_turret_direction_status(&MINER_HARDPOINTS[4..5], Vec3::NEG_Z, boxes),
        TurretDirectionStatus::Covered(0)
    );
    assert_eq!(
        combined_turret_direction_status(MINER_HARDPOINTS, Vec3::NEG_Z, boxes),
        TurretDirectionStatus::Covered(4),
        "the clear bow turret must cover a direction blocked at the stern turret"
    );
}

#[test]
fn combined_coverage_rejects_directions_occluded_at_every_turret() {
    let mounts = [STANDARD_HARDPOINTS[2], STANDARD_HARDPOINTS[2]];
    let boxes = [LocalAabb::new(
        Vec3::new(-2.0, 3.5, -20.0),
        Vec3::new(2.0, 5.5, 0.0),
    )];
    assert_eq!(
        combined_turret_direction_status(&mounts, Vec3::NEG_Z, &boxes),
        TurretDirectionStatus::SelfOccluded
    );
}

#[test]
fn combined_coverage_rejects_directions_outside_every_arc() {
    let mounts = [MINER_HARDPOINTS[0], MINER_HARDPOINTS[4]];
    assert_eq!(
        combined_turret_direction_status(&mounts, Vec3::NEG_Y, &[]),
        TurretDirectionStatus::OutsideAllArcs
    );
}

#[test]
fn combined_coverage_honors_side_mount_axes_at_both_poles() {
    let port = &HAULER_HARDPOINTS[1];
    let starboard = &HAULER_HARDPOINTS[2];
    for (mount, expected_up, expected_down) in [
        (port, Vec3::X, Vec3::NEG_X),
        (starboard, Vec3::NEG_X, Vec3::X),
    ] {
        assert!(ship_to_hardpoint_direction(Vec3::Y, mount).distance(expected_up) < 1e-5);
        assert!(ship_to_hardpoint_direction(Vec3::NEG_Y, mount).distance(expected_down) < 1e-5);
        for direction in [Vec3::Y, Vec3::NEG_Y] {
            assert_eq!(
                combined_turret_direction_status(std::slice::from_ref(mount), direction, &[]),
                TurretDirectionStatus::Covered(0),
                "{} must reach {direction} through its local yaw arc",
                mount.id
            );
        }
        for direction in [Vec3::X, Vec3::NEG_X] {
            assert_eq!(
                combined_turret_direction_status(std::slice::from_ref(mount), direction, &[]),
                TurretDirectionStatus::OutsideAllArcs,
                "{} must apply its local pitch limits to {direction}",
                mount.id
            );
        }
    }
    for direction in [Vec3::Y, Vec3::NEG_Y] {
        assert_eq!(
            combined_turret_direction_status(HAULER_HARDPOINTS, direction, &[]),
            TurretDirectionStatus::Covered(1),
            "the port 90° side mount must be the first clear mount for {direction}"
        );
    }
}

#[test]
fn combined_coverage_uses_each_mounts_own_pitch_limits() {
    let direction = direction_from_local_yaw_pitch(0.0, 60f32.to_radians());
    let standard = [STANDARD_HARDPOINTS[2]];
    let miner = [MINER_HARDPOINTS[0]];
    assert_eq!(
        combined_turret_direction_status(&standard, direction, &[]),
        TurretDirectionStatus::OutsideAllArcs,
        "60° exceeds the Standard turret's 1.0 rad upper pitch bound"
    );
    assert_eq!(
        combined_turret_direction_status(&miner, direction, &[]),
        TurretDirectionStatus::Covered(0),
        "60° is inside the Miner turret's 1.1 rad upper pitch bound"
    );
}

/// Golden snapshot of the documented static model: rotating mounts, covered,
/// outside-all-arcs, self-occluded, and the same three counts at elevation 0°.
/// Update this only together with an intentional geometry change and the docs.
fn expected_combined_coverage(id: ShipClassId) -> (usize, usize, usize, usize, [usize; 3]) {
    match id {
        ShipClassId::Standard => (1, 958, 1514, 50, [72, 0, 0]),
        ShipClassId::Scout => (1, 850, 1586, 86, [65, 0, 7]),
        ShipClassId::Hauler => (4, 2353, 118, 51, [70, 0, 2]),
        ShipClassId::Miner => (2, 1039, 1442, 41, [72, 0, 0]),
        ShipClassId::Meridian => (2, 1052, 1442, 28, [72, 0, 0]),
        ShipClassId::Passat => (2, 1065, 1442, 15, [72, 0, 0]),
        ShipClassId::Horizont => (5, 1073, 1442, 7, [72, 0, 0]),
        ShipClassId::Depesche => (1, 1071, 1442, 9, [72, 0, 0]),
        ShipClassId::Kogge => (2, 1027, 1442, 53, [72, 0, 0]),
        ShipClassId::Galeone => (4, 1050, 1442, 30, [72, 0, 0]),
        ShipClassId::Maulwurf => (1, 1046, 1442, 34, [72, 0, 0]),
        ShipClassId::Sperber => (0, 0, 2522, 0, [0, 72, 0]),
        ShipClassId::Hornisse => (1, 1057, 1442, 23, [72, 0, 0]),
        ShipClassId::Seeadler => (8, 982, 1442, 98, [72, 0, 0]),
        ShipClassId::Horst => (8, 1024, 1442, 56, [72, 0, 0]),
        ShipClassId::Amboss => (2, 1028, 1442, 52, [72, 0, 0]),
        ShipClassId::Zisterne => (4, 1057, 1442, 23, [72, 0, 0]),
        ShipClassId::Schwalbe => (1, 1069, 1442, 11, [72, 0, 0]),
        ShipClassId::Kranich => (2, 1040, 1442, 40, [72, 0, 0]),
        ShipClassId::Albatros => (4, 1045, 1442, 35, [72, 0, 0]),
        ShipClassId::Storch => (1, 1053, 1442, 27, [72, 0, 0]),
        ShipClassId::Biber => (2, 1054, 1442, 26, [72, 0, 0]),
        ShipClassId::Habicht => (1, 1062, 1442, 18, [72, 0, 0]),
        ShipClassId::Pelikan => (2, 1002, 1442, 78, [72, 0, 0]),
        ShipClassId::Libelle => (1, 1046, 1442, 34, [72, 0, 0]),
        ShipClassId::Polier => (2, 934, 1442, 146, [68, 0, 4]),
    }
}

#[test]
fn combined_turret_coverage_measures_every_ship_deterministically() {
    let mut measured_classes = 0;
    for class in SHIP_CLASSES {
        let report = measure_combined_turret_coverage(class);
        let repeated = measure_combined_turret_coverage(class);
        assert_eq!(report, repeated, "{} is not deterministic", class.name);

        let total = report.total_directions();
        let covered = report.covered_directions();
        let outside = report.outside_all_arcs_directions();
        let occluded = report.self_occluded_directions();
        assert_eq!(total, TURRET_COVERAGE_SAMPLE_COUNT);
        assert_eq!(covered + outside + occluded, total, "{}", class.name);
        assert_eq!(report.uncovered_directions(), outside + occluded);
        if report.rotating_mounts == 0 {
            assert_eq!(covered, 0, "{}", class.name);
            assert_eq!(outside, total, "{}", class.name);
        }

        let stats = SHIP_STATS
            .iter()
            .find(|stats| stats.class == Some(class.id))
            .expect("flyable ship stats");
        let (
            expected_rotating,
            expected_covered,
            expected_outside,
            expected_occluded,
            expected_horizontal,
        ) = expected_combined_coverage(class.id);
        assert_eq!(
            (report.rotating_mounts, covered, outside, occluded),
            (
                expected_rotating,
                expected_covered,
                expected_outside,
                expected_occluded
            ),
            "unexpected combined coverage for {}",
            class.name
        );
        let expected_percent = 100.0 * expected_covered as f32 / total as f32;
        assert_eq!(
            format!("{:.2}", report.coverage_percent()),
            format!("{expected_percent:.2}"),
            "unexpected coverage percentage for {}",
            class.name
        );
        println!(
            "COVERAGE|{}|{}|{}|{}|{}|{}|{}|{:.2}",
            stats.name,
            stats.size.as_str(),
            report.rotating_mounts,
            covered,
            total,
            outside,
            occluded,
            report.coverage_percent()
        );

        let mut by_elevation = BTreeMap::<i32, [usize; 3]>::new();
        for result in &report.samples {
            let counts = by_elevation
                .entry(result.sample.elevation_degrees)
                .or_insert([0; 3]);
            match result.status {
                TurretDirectionStatus::Covered(_) => counts[0] += 1,
                TurretDirectionStatus::OutsideAllArcs => counts[1] += 1,
                TurretDirectionStatus::SelfOccluded => counts[2] += 1,
            }
        }
        let horizontal = by_elevation.get(&0).copied().unwrap_or([0; 3]);
        assert_eq!(
            horizontal.iter().sum::<usize>(),
            TURRET_COVERAGE_AZIMUTH_STEPS,
            "{} has an incomplete horizontal row",
            class.name
        );
        assert_eq!(
            horizontal, expected_horizontal,
            "unexpected horizontal coverage for {}",
            class.name
        );
        println!(
            "HORIZONTAL|{}|{}|{}|{}|{}|{:.2}",
            stats.name,
            horizontal[0],
            TURRET_COVERAGE_AZIMUTH_STEPS,
            horizontal[1],
            horizontal[2],
            100.0 * horizontal[0] as f32 / TURRET_COVERAGE_AZIMUTH_STEPS as f32
        );

        let mut gaps = Vec::new();
        for (elevation, counts) in &by_elevation {
            let elevation_total = counts[0] + counts[1] + counts[2];
            if counts[0] < elevation_total {
                gaps.push(format!(
                    "{elevation}:{}/{};a{};s{}",
                    counts[0], elevation_total, counts[1], counts[2]
                ));
            }
        }
        if !gaps.is_empty() {
            println!("GAPS|{}|{}", stats.name, gaps.join(","));
        }
        measured_classes += 1;
    }
    assert_eq!(measured_classes, 26);
}

/// Every turret turns onto a target on either side, ahead and astern, wherever
/// the own hull leaves it in sight.
#[test]
fn every_turret_of_every_ship_turns_onto_its_target() {
    let mut stuck = Vec::new();
    for class in SHIP_CLASSES {
        for (index, mount) in class.hardpoint_definitions.iter().enumerate() {
            if !mount.is_rotating() {
                continue;
            }
            // Point defense only turns onto missiles, so fit a ship weapon
            // where the mount takes one.
            let (mut world, player) = open_space(class);
            let Some(module) = candidates(mount)
                .into_iter()
                .find(|module| module.weapon.is_some_and(|weapon| weapon.targets_ships()))
            else {
                // The turrets of the Polier are for point defence alone; its
                // test below shows that they turn onto missiles.
                assert_eq!(class.id, ShipClassId::Polier, "{}", mount.id);
                continue;
            };
            moor(&mut world, player);
            swap_weapon(&mut world, player, index, Some(module)).unwrap();
            world.entity_mut(player).remove::<DockedTo>();
            ready(&mut world, player, index);
            let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
            let target = enemy(&mut world, muzzle + Vec3::Y * 200.0);
            let mut seen = 0;
            for yaw in [90.0, 180.0, -90.0, 0.0] {
                let wanted = mount_direction(mount, yaw, 25.0);
                if direction_occluded_by_self(
                    occlusion_origin_local(mount),
                    wanted,
                    200.0,
                    class.self_occlusion_boxes,
                ) {
                    println!("{} cannot see {yaw} degrees", mount.id);
                    continue;
                }
                seen += 1;
                let at = muzzle + wanted * 200.0;
                world.get_mut::<Position>(target).unwrap().0 = at;
                world.get_mut::<NpcShip>(target).unwrap().waypoints = [at, at];
                assign_target(&mut world, player, index, Some(target)).unwrap();
                set_turret_mode(&mut world, player, TurretMode::FireAtWill);
                let turned = run_until(&mut world, 8.0, |world| {
                    let aim = world.get::<ModuleInventory>(player).unwrap().hardpoints[index]
                        .aim_direction;
                    angle_between(aim, wanted) <= 0.06
                });
                if !turned {
                    let aim = world.get::<ModuleInventory>(player).unwrap().hardpoints[index]
                        .aim_direction;
                    stuck.push((mount.id, yaw, aim, wanted, module.id));
                }
            }
            assert!(seen >= 2, "{} sees only {seen} of four sides", mount.id);
        }
    }
    assert!(stuck.is_empty(), "{stuck:?}");
}

/// Fire the weapon in `index` once; whether a shot left the mount.
fn fires(
    class: &'static ShipClassDefinition,
    index: usize,
    module: &'static ModuleDefinition,
) -> bool {
    let (mut world, player) = open_space(class);
    let mount = &class.hardpoint_definitions[index];
    moor(&mut world, player);
    if swap_weapon(&mut world, player, index, Some(module)).is_err() {
        return false;
    }
    world.entity_mut(player).remove::<DockedTo>();
    let weapon = module.weapon.unwrap();
    ready(&mut world, player, index);
    set_turret_mode(&mut world, player, TurretMode::FireAtWill);
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
    let direction = if mount.is_rotating() {
        clear_direction(class, mount).expect("a clear direction")
    } else {
        Vec3::NEG_Z
    };
    let distance = (weapon.range * 0.6)
        .min(250.0)
        .max(mount.firing_arc.min_range + 30.0);
    let at = muzzle + direction * distance;
    if weapon.family == WeaponFamily::MiningBeam {
        // An asteroid whose surface is in front of the mount.  A mining beam
        // shows by the ore it takes.
        let asteroid = spawn_asteroid(&mut world, 900, at + direction * 6.0, 6.0, 500.0);
        set_weapon_triggered(&mut world, player, index, true).unwrap();
        return run_until(&mut world, 10.0, |world| {
            world.get::<Asteroid>(asteroid).unwrap().ore_remaining < 500.0
        });
    } else if weapon.targets_ships() {
        let target = enemy(&mut world, at);
        assign_target(&mut world, player, index, Some(target)).unwrap();
        set_weapon_triggered(&mut world, player, index, true).unwrap();
    } else if weapon.delivery == Delivery::Mine {
        set_weapon_triggered(&mut world, player, index, true).unwrap();
    } else {
        // Point defense: missiles coming at the ship.
        return any_flyby(
            class,
            index,
            module,
            |event, player| matches!(event, CombatEvent::PointDefenseFired { owner, .. } if *owner == player),
        );
    }
    run_until(&mut world, 10.0, |world| fired_by(world, player, index))
}

/// A single small missile on its way to `target`.
fn incoming_missile(world: &mut World, target: Entity, from: Vec3) {
    incoming(world, target, from, "weapon.missile.base.s");
}

/// A single missile of the weapon `id` on its way to `target`.
fn incoming(world: &mut World, target: Entity, from: Vec3, id: &str) {
    let shooter = enemy(world, from);
    let weapon = weapon_by_id(id).unwrap();
    let aim = world.get::<Position>(target).unwrap().0 - from;
    *world.get_mut::<Heading>(shooter).unwrap() =
        Heading::new((-aim.x).atan2(-aim.z), (aim.y / aim.length()).asin());
    resolve_volley(
        world,
        &[PendingShot {
            source: WeaponSource::Ship,
            owner: shooter,
            hardpoint_index: 0,
            target,
            weapon_id: weapon.id,
            weapon,
            damage: weapon.damage,
            muzzle_position: from,
            direction: aim.normalize(),
        }],
    );
}

/// Every weapon a mount takes can be fitted and taken out again, and one of
/// every family and size fires from it, point defense at a missile and mining
/// beams at an asteroid.
#[test]
fn every_mount_of_every_ship_takes_and_fires_its_weapons() {
    let mut failed = Vec::new();
    let mut fired = 0;
    for class in SHIP_CLASSES {
        for (index, mount) in class.hardpoint_definitions.iter().enumerate() {
            let list = candidates(mount);
            if list.is_empty() {
                // The utility mounts of the Dachs take U modules instead
                // (design.md, `SHIP_FITS`); every other one has to take some.
                if !mount.id.starts_with("miner_utility_") {
                    failed.push((mount.id, "takes no weapon"));
                }
                continue;
            }
            let (mut world, player) = open_space(class);
            moor(&mut world, player);
            for &module in &list {
                let fitted = swap_weapon(&mut world, player, index, Some(module));
                if fitted.is_err() || mounted_weapon(&world, player, index) != module.weapon {
                    failed.push((mount.id, module.id));
                }
            }
            if swap_weapon(&mut world, player, index, None).is_err()
                || mounted_weapon(&world, player, index).is_some()
            {
                failed.push((mount.id, "cannot be emptied"));
            }
            let mut kinds = BTreeSet::new();
            for module in list {
                let weapon = module.weapon.unwrap();
                if !kinds.insert((weapon.family as u8, weapon.size as u8, weapon.rotating)) {
                    continue;
                }
                fired += 1;
                if !fires(class, index, module) {
                    failed.push((mount.id, module.id));
                }
            }
        }
    }
    println!("{fired} weapon families fired");
    assert!(failed.is_empty(), "{failed:?}");
}

/// Point defense of every size on every turret destroys a missile which
/// passes by it.
#[test]
fn point_defence_on_any_turret_of_any_ship_intercepts() {
    let mut failed = Vec::new();
    for class in SHIP_CLASSES {
        for (index, mount) in class.hardpoint_definitions.iter().enumerate() {
            for module in point_defences(mount).filter(|module| {
                module
                    .weapon
                    .is_some_and(|w| w.variant == WeaponVariant::Base)
            }) {
                let done = any_flyby(
                    class,
                    index,
                    module,
                    |event, player| matches!(event, CombatEvent::ProjectileIntercepted { by, .. } if *by == player),
                );
                if !done {
                    failed.push((mount.id, module.id));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// Every point defense `mount` takes, in every variant and size.
fn point_defences(mount: &HardpointDefinition) -> impl Iterator<Item = &'static ModuleDefinition> {
    candidates(mount).into_iter().filter(|module| {
        module
            .weapon
            .is_some_and(|weapon| weapon.family == WeaponFamily::PointDefense)
    })
}

/// The small point defense, charged and facing forward, destroys a standard
/// guided missile of any size before it hits, wherever the own hull leaves the
/// turret a view: fired from ahead, abeam or astern at the range of the
/// smallest launcher.  The close guard reaches half as far: on the Amboss the
/// far end of the hull takes a missile from ahead before it is in reach of the
/// stern turret, and one from astern before it is in reach of the bow turret.
#[test]
fn small_point_defence_stops_a_standard_missile_before_it_hits() {
    let mut failed = Vec::new();
    let mut tried = 0;
    for class in SHIP_CLASSES {
        for (index, mount) in class.hardpoint_definitions.iter().enumerate() {
            let small = point_defences(mount)
                .filter(|module| module.size == ModuleSize::Small)
                .collect::<Vec<_>>();
            for module in small {
                let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
                let close = module
                    .weapon
                    .is_some_and(|w| w.variant == WeaponVariant::CloseGuard);
                for yaw in [0.0, 90.0, -90.0, 180.0] {
                    let direction = mount_direction(mount, yaw, 25.0);
                    let behind_hull = close
                        && (mount.id == "amboss_turret_0" && yaw == 0.0
                            || mount.id == "amboss_turret_1" && yaw == 180.0);
                    if behind_hull
                        || direction_occluded_by_self(
                            occlusion_origin_local(mount),
                            direction,
                            900.0,
                            class.self_occlusion_boxes,
                        )
                    {
                        continue;
                    }
                    for missile in ["s", "m", "l"] {
                        let (mut world, player) = open_space(class);
                        moor(&mut world, player);
                        swap_weapon(&mut world, player, index, Some(module)).unwrap();
                        world.entity_mut(player).remove::<DockedTo>();
                        ready(&mut world, player, index);
                        let id = format!("weapon.missile.base.{missile}");
                        incoming(&mut world, player, muzzle + direction * 900.0, &id);
                        let shield = world.get::<ShieldState>(player).unwrap().current;
                        tried += 1;
                        let stopped = run_until(&mut world, 4.0, |world| {
                            world.resource::<CombatEvents>().items.iter().any(|event| {
                                matches!(event, CombatEvent::ProjectileIntercepted { .. })
                            })
                        });
                        if !stopped || world.get::<ShieldState>(player).unwrap().current < shield {
                            failed.push((mount.id, module.id, yaw, missile));
                        }
                    }
                }
            }
        }
    }
    println!("{tried} approaches");
    assert!(tried > 0);
    assert!(failed.is_empty(), "{} of {tried}: {failed:?}", failed.len());
}

/// Point defense of every size and variant on the ships of size M turns round
/// for a missile from astern at the range of the smallest launcher and stops it
/// before it hits.
#[test]
fn point_defence_of_medium_ships_stops_a_missile_from_astern() {
    let mut failed = Vec::new();
    let mut tried = 0;
    let medium = SHIP_STATS
        .iter()
        .filter(|stats| stats.size == ShipSize::Medium)
        .filter_map(|stats| stats.class);
    for id in medium {
        let class = SHIP_CLASSES.iter().find(|class| class.id == id).unwrap();
        for (index, mount) in class.hardpoint_definitions.iter().enumerate() {
            for module in point_defences(mount) {
                let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
                let direction = mount_direction(mount, 180.0, 25.0);
                let close = module
                    .weapon
                    .is_some_and(|w| w.variant == WeaponVariant::CloseGuard);
                if close && mount.id == "amboss_turret_1"
                    || direction_occluded_by_self(
                        occlusion_origin_local(mount),
                        direction,
                        900.0,
                        class.self_occlusion_boxes,
                    )
                {
                    continue;
                }
                let (mut world, player) = open_space(class);
                moor(&mut world, player);
                swap_weapon(&mut world, player, index, Some(module)).unwrap();
                world.entity_mut(player).remove::<DockedTo>();
                ready(&mut world, player, index);
                incoming_missile(&mut world, player, muzzle + direction * 900.0);
                let shield = world.get::<ShieldState>(player).unwrap().current;
                tried += 1;
                let stopped = run_until(&mut world, 4.0, |world| {
                    world
                        .resource::<CombatEvents>()
                        .items
                        .iter()
                        .any(|event| matches!(event, CombatEvent::ProjectileIntercepted { .. }))
                });
                if !stopped || world.get::<ShieldState>(player).unwrap().current < shield {
                    failed.push((mount.id, module.id));
                }
            }
        }
    }
    println!("{tried} approaches from astern");
    assert!(tried > 0);
    assert!(failed.is_empty(), "{} of {tried}: {failed:?}", failed.len());
}

// ---------------------------------------------------------------------------
// Cargo
// ---------------------------------------------------------------------------

fn container_load(world: &mut World, ship: Entity) -> f32 {
    containers_of(world, ship)
        .iter()
        .map(|(_, container)| container.load_volume())
        .sum()
}

fn mounted_containers(world: &mut World, ship: Entity) -> usize {
    containers_of(world, ship)
        .iter()
        .filter(|(_, container)| container.link == FreightLink::Mounted(ship))
        .count()
}

/// A station which takes and gives any cargo.
fn depot_of_ore(world: &mut World, ship: Entity) -> Entity {
    let station = moor(world, ship);
    let mut cargo = CargoHold::new(100_000.0, 1_000_000.0);
    cargo.add(&ORE_CARGO, 20_000.0).unwrap();
    world.entity_mut(station).insert(StationInventory::new(
        cargo,
        StationPermissions {
            allow_load: true,
            allow_unload: true,
            allowed_classes: Vec::new(),
        },
    ));
    station
}

/// Fill hull and containers at a station, drop the containers, take them in
/// again and unload everything.
#[test]
fn every_ship_loads_drops_retrieves_and_unloads_its_cargo() {
    let mut failed = Vec::new();
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        let station = depot_of_ore(&mut world, player);
        let hold = cargo_aboard(&mut world, player).unwrap();
        let quantity = (hold.remaining_volume() / ORE_CARGO.volume(1.0))
            .min(hold.remaining_mass() / ORE_CARGO.mass(1.0))
            .floor();
        let loaded = transfer_cargo(
            &mut world,
            player,
            station,
            &ORE_CARGO,
            quantity,
            CargoTransferDirection::Load,
        );
        if let Err(error) = loaded {
            failed.push((class.name, format!("load {quantity}: {error:?}")));
            continue;
        }
        let in_containers = container_load(&mut world, player);
        let in_hull = world.get::<CargoHold>(player).unwrap().used_volume();
        let total = ORE_CARGO.volume(quantity);
        if (in_containers + in_hull - total).abs() > 0.1 || in_containers <= 0.0 {
            failed.push((
                class.name,
                format!("hull {in_hull} + containers {in_containers} != {total}"),
            ));
        }
        // Drop the containers with their load and take them in again.
        world.entity_mut(player).remove::<DockedTo>();
        let carried = mounted_containers(&mut world, player);
        queue_container_toggle(&mut world, player);
        run(&mut world, 12.0);
        let dropped = mounted_containers(&mut world, player) == 0
            && (cargo_aboard(&mut world, player).unwrap().used_volume() - in_hull).abs() < 0.1;
        queue_container_toggle(&mut world, player);
        let back = run_until(&mut world, 120.0, |world| {
            mounted_containers(world, player) == carried
        });
        if !dropped || !back {
            failed.push((class.name, format!("drop {dropped}, retrieve {back}")));
            continue;
        }
        world.entity_mut(player).insert(DockedTo { station });
        let aboard = cargo_aboard(&mut world, player)
            .unwrap()
            .quantity(&ORE_CARGO);
        let unloaded = transfer_cargo(
            &mut world,
            player,
            station,
            &ORE_CARGO,
            aboard,
            CargoTransferDirection::Unload,
        );
        let left = cargo_aboard(&mut world, player).unwrap().used_volume();
        if unloaded.is_err() || (aboard - quantity).abs() > 0.1 || left > 0.1 {
            failed.push((
                class.name,
                format!("loaded {quantity} aboard {aboard} {unloaded:?}, {left} left"),
            ));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

// ---------------------------------------------------------------------------
// Capsules, decoys, utility slots, shields
// ---------------------------------------------------------------------------

/// Destroying the player ship ejects its crew: the pod drifts off, the
/// containers stay behind and nothing fires any more.
#[test]
fn every_ship_ejects_its_capsule_when_it_is_destroyed() {
    let mut failed = Vec::new();
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        world.insert_resource(GameStockMode(true));
        let shooter = enemy(&mut world, Vec3::new(0.0, 0.0, -600.0));
        let weapon = weapon_by_id("weapon.pulse_laser.base.m").unwrap();
        apply_volley(
            &mut world,
            &[PendingShot {
                source: WeaponSource::Ship,
                owner: shooter,
                hardpoint_index: 0,
                target: player,
                weapon_id: weapon.id,
                weapon,
                damage: 1.0e9,
                muzzle_position: Vec3::new(0.0, 0.0, -600.0),
                direction: Vec3::Z,
            }],
        );
        let ejected = world.get::<EscapePodEjected>(player).is_some();
        run(&mut world, 3.0);
        let drifted = world.get::<Position>(player).unwrap().0.y > 1.0;
        let dropped = mounted_containers(&mut world, player) == 0;
        let silent = world
            .get::<ModuleInventory>(player)
            .unwrap()
            .hardpoints
            .iter()
            .all(|mount| !mount.enabled)
            && launch_decoys(&mut world, player) == Err(DecoyError::NoLauncher);
        if !(ejected && drifted && dropped && silent) {
            failed.push((class.name, ejected, drifted, dropped, silent));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// Only the Lotse recovers foreign capsules (design.md §4.13); every other ship
/// refuses without touching the pod.
#[test]
fn only_the_scout_recovers_a_capsule() {
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        spawn_salvage_pod(&mut world, player, Vec3::new(30.0, -5.0, 0.0));
        queue_salvage_toggle(&mut world, player);
        step(&mut world);
        let fetching = world.get::<SalvagePod>(player).unwrap().recall;
        assert_eq!(fetching, class.id == ShipClassId::Scout, "{}", class.name);
    }
}

#[test]
fn every_ship_throws_decoys_and_refills_them_while_docked() {
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        let (size, fit) = class_fit(class.id);
        let full = world.get::<ShipEquipment>(player).unwrap().decoys;
        assert_eq!(full, decoy_capacity(fit.asset_id, size), "{}", class.name);
        let launchers = decoy_launchers(fit.asset_id, size);
        if class.id == ShipClassId::Amboss {
            assert_eq!((launchers, full), (4, 64));
        }
        let salvo = launchers * DECOYS_PER_LAUNCHER;
        assert_eq!(
            launch_decoys(&mut world, player),
            Ok(salvo),
            "{}",
            class.name
        );
        let clouds = world.query::<&Decoy>().iter(&world).count();
        assert_eq!(clouds, salvo as usize, "{}", class.name);
        assert_eq!(
            launch_decoys(&mut world, player),
            Err(DecoyError::Reloading)
        );
        run(&mut world, DECOY_SALVO_COOLDOWN_SECONDS + 0.1);
        assert_eq!(
            launch_decoys(&mut world, player),
            Ok(salvo),
            "{}",
            class.name
        );

        let station = depot_of_ore(&mut world, player);
        world
            .get_mut::<StationInventory>(station)
            .unwrap()
            .cargo
            .add(&ALLOY_CARGO, 100.0)
            .unwrap();
        run(&mut world, salvo as f32 * 2.0 / DECOYS_PER_SECOND + 1.0);
        assert_eq!(
            world.get::<ShipEquipment>(player).unwrap().decoys,
            full,
            "{}",
            class.name
        );
    }
}

#[test]
fn every_utility_slot_of_every_ship_is_fitted_only_while_docked() {
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        let (size, fit) = class_fit(class.id);
        assert!(scanner_range(size) > 0.0);
        assert!(fit.slot_count() > 0, "{} has no utility slot", class.name);
        for slot in 0..fit.free_slots.len() {
            assert_eq!(
                fit_utility(&mut world, player, slot, None),
                Err(FitError::NotDocked),
                "{}",
                class.name
            );
        }
        moor(&mut world, player);
        for slot in 0..fit.free_slots.len() {
            for utility in Utility::ALL {
                let result = fit_utility(&mut world, player, slot, Some(utility));
                let expected = if utility.fits(size) {
                    Ok(())
                } else {
                    Err(FitError::WrongSize)
                };
                assert_eq!(result, expected, "{} {utility:?}", class.name);
            }
            fit_utility(&mut world, player, slot, Some(Utility::ShieldBooster)).unwrap();
        }
        let shield = world.get::<ShieldState>(player).unwrap().max;
        let boosted =
            class.shield.max_shield * (1.0 + SHIELD_BOOSTER_BONUS * fit.free_slots.len() as f32);
        assert!((shield - boosted).abs() < 0.1, "{}: {shield}", class.name);
        // The Dachs carries its mining lasers as hardpoints instead.
        assert_eq!(
            fit.hardpoint_slots.len(),
            if class.id == ShipClassId::Miner { 3 } else { 0 }
        );
    }
}

#[test]
fn every_shield_absorbs_collapses_and_recharges() {
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        let shooter = enemy(&mut world, Vec3::new(0.0, 0.0, -600.0));
        let weapon = weapon_by_id("weapon.pulse_laser.base.m").unwrap();
        let hit = |world: &mut World, damage: f32| {
            apply_volley(
                world,
                &[PendingShot {
                    source: WeaponSource::Ship,
                    owner: shooter,
                    hardpoint_index: 0,
                    target: player,
                    weapon_id: weapon.id,
                    weapon,
                    damage,
                    muzzle_position: Vec3::new(0.0, 0.0, -600.0),
                    direction: Vec3::Z,
                }],
            );
        };
        let hull = world.get::<ShipState>(player).unwrap().hull;
        hit(&mut world, 10.0);
        let shield = *world.get::<ShieldState>(player).unwrap();
        assert!(shield.current < shield.max, "{}", class.name);
        assert_eq!(world.get::<ShipState>(player).unwrap().hull, hull);
        hit(&mut world, shield.max * 3.0);
        assert_eq!(world.get::<ShieldState>(player).unwrap().current, 0.0);
        assert!(world.get::<ShipState>(player).unwrap().hull < hull);
        run(
            &mut world,
            class.shield.regen_delay_seconds + class.shield.collapse_extra_delay_seconds + 3.0,
        );
        let after = world.get::<ShieldState>(player).unwrap().current;
        assert!(after > 0.0, "{}: shield stays down", class.name);
    }
}

// ---------------------------------------------------------------------------
// Docking and the freight terminals
// ---------------------------------------------------------------------------

fn site(world: &World, ship: Entity) -> DockSite {
    world.get::<Docks>(ship).unwrap().sites[0].clone()
}

/// Fly into berth `index` of `kind` and out again, as `tests/docking.rs` does.
fn there_and_back(
    class: &'static ShipClassDefinition,
    kind: DockKind,
    index: usize,
) -> Result<(), String> {
    let wanted = kind.berth(index, class.id).expect("a berth");
    let (mut world, player) = open_space(class);
    if wanted.door.is_some() {
        despawn_containers_of(&mut world, player);
    }
    let out = (wanted.approach - wanted.rest).normalize() * 5.0;
    let from = Vec3::new(0.0, 150.0, 400.0);
    world.get_mut::<Position>(player).unwrap().0 = from;
    spawn_dock(&mut world, player, kind, from - wanted.approach - out);
    let what = format!("{} {kind:?} {}", class.name, wanted.name);
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    if site(&world, player).phase == DockPhase::Free {
        return Err(format!("{what}: no berth assigned"));
    }
    if !run_until(&mut world, 120.0, |world| {
        site(world, player).phase == DockPhase::Docked
    }) {
        return Err(format!("{what}: stuck in {:?}", site(&world, player).phase));
    }
    let dock = site(&world, player);
    let local = dock.local(world.get::<Position>(player).unwrap().0);
    let berth = dock.assigned_berth(class.id).unwrap();
    if local.distance(berth.rest) > 0.1 {
        return Err(format!("{what}: rests at {local}"));
    }
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    if !run_until(&mut world, 120.0, |world| {
        site(world, player).phase == DockPhase::Free
    }) {
        return Err(format!("{what}: cannot leave"));
    }
    Ok(())
}

/// Every ship docks at every dock: in a bay if it is of size S, else at a wing
/// quay.  One berth of each kind is flown, the geometry of all of them is
/// checked below.
#[test]
fn every_ship_flies_into_a_berth_of_every_dock_and_out_again() {
    let mut failed = Vec::new();
    let mut flown = 0;
    for class in SHIP_CLASSES {
        for kind in DockKind::ALL {
            let Some(index) = (0..kind.berth_slots()).find(|&i| kind.berth(i, class.id).is_some())
            else {
                continue;
            };
            flown += 1;
            if let Err(reason) = there_and_back(class, kind, index) {
                failed.push(reason);
            }
        }
    }
    println!("{flown} dockings flown");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// The boxes of a ship: its hull, and at a quay the containers it carries.
fn ship_boxes(class: &ShipClassDefinition, with_containers: bool) -> Vec<LocalAabb> {
    let mut boxes = match model_of(class.id) {
        Some(model) => model.beam_hull.to_vec(),
        None => class.self_occlusion_boxes.to_vec(),
    };
    if with_containers {
        let shape = native_size(class.id).shape();
        boxes.extend(container_rig(class.id).berths.iter().map(|&home| {
            let centre = home + shape.offset;
            LocalAabb::new(centre - shape.half, centre + shape.half)
        }));
    }
    boxes
}

/// All along the way from the approach point into every berth of every station
/// no box of the ship meets the station.
#[test]
fn no_berth_of_any_station_cuts_into_any_ship() {
    let mut blocked = Vec::new();
    for class in SHIP_CLASSES {
        for kind in DockKind::ALL {
            // The bays of the dock ship lie inside its one coarse box.
            if kind == DockKind::Amboss {
                continue;
            }
            for index in 0..kind.berth_slots() {
                let Some(berth) = kind.berth(index, class.id) else {
                    continue;
                };
                let rotation = Heading::new(berth.yaw, 0.0).rotation();
                let way = berth.rest - berth.approach;
                let steps = way.length().ceil() as usize;
                let own = ship_boxes(class, berth.door.is_none());
                let hit = (0..=steps).any(|step| {
                    let at = berth.approach + way * (step as f32 / steps as f32);
                    own.iter().any(|own| {
                        let (a, b) = (rotation * own.min, rotation * own.max);
                        let (low, high) = (at + a.min(b), at + a.max(b));
                        kind.spec()
                            .hull
                            .iter()
                            .any(|hit| low.cmplt(hit.max).all() && high.cmpgt(hit.min).all())
                    })
                });
                if hit {
                    blocked.push(format!("{} {kind:?} {}", class.name, berth.name));
                }
            }
        }
    }
    assert!(blocked.is_empty(), "{}", blocked.join("\n"));
}

/// The deck bay of the Amboss is 36 wide, 16 deep and 70 long for two berths
/// (`DECK_BAY` in `scripts/blender/v3/ships/common.py`).
#[test]
fn every_small_ship_fits_a_berth_of_the_amboss_bay() {
    for class in SHIP_CLASSES {
        let Some(model) = model_of(class.id).filter(|model| model.fits_a_bay()) else {
            continue;
        };
        let size = model.max - model.min;
        assert!(
            size.x <= 36.0 && size.y <= 16.0 && size.z <= 35.0,
            "{}: {size}",
            class.name
        );
        assert!(model.ground < 0.0, "{} has no landing gear", class.name);
    }
}

/// A world with the player docked at a quay or bay of a station with terminal.
fn docked_at(class: &'static ShipClassDefinition, kind: DockKind) -> (World, Entity, StationFrame) {
    let (mut world, player) = open_space(class);
    let index = (0..kind.berth_slots())
        .find(|&i| kind.berth(i, class.id).is_some())
        .expect("a berth");
    let berth = kind.berth(index, class.id).unwrap();
    if berth.door.is_some() {
        despawn_containers_of(&mut world, player);
    }
    let from = Vec3::new(0.0, 150.0, 400.0);
    world.get_mut::<Position>(player).unwrap().0 = from;
    spawn_dock(&mut world, player, kind, from - berth.approach);
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    assert!(run_until(&mut world, 120.0, |world| {
        site(world, player).phase == DockPhase::Docked
    }));
    let sector = world.resource::<TestSector>().id;
    let station = stations_in(&mut world, sector)
        .into_iter()
        .find(|station| station.kind == kind)
        .expect("the station");
    (world, player, station)
}

fn stored(world: &mut World, station: &StationFrame) -> Vec<FreightContainer> {
    stored_containers(world, station)
}

/// A free container in the catching field of `station` and its number once the
/// terminal has put it away.
fn put_in_store(world: &mut World, station: &StationFrame, size: FreightSize) -> Option<u32> {
    let terminal = station.kind.spec().terminal?;
    let centre = terminal.at + Vec3::new(0.0, 0.0, terminal.field.z * 0.5);
    let origin = station.world(centre) - station.rotation() * size.shape().offset;
    let entity = spawn_freight_container(world, size, origin, None)?;
    let id = world.get::<FreightContainer>(entity).unwrap().id;
    run_until(world, 90.0, |world| {
        stored(world, station).iter().any(|c| c.id == id)
    })
    .then_some(id)
}

/// Docked at a station, every ship fills a container stored in its terminal and
/// takes the load back.
#[test]
fn every_ship_trades_with_a_stored_container_while_docked() {
    let mut failed = Vec::new();
    for class in SHIP_CLASSES {
        let (mut world, player, station) = docked_at(class, DockKind::Trade);
        let Some(id) = put_in_store(&mut world, &station, FreightSize::Large) else {
            failed.push((class.name, "nothing stored".to_string()));
            continue;
        };
        let aboard = cargo_aboard(&mut world, player).unwrap();
        let quantity = (aboard.remaining_volume() / ORE_CARGO.volume(1.0))
            .min(aboard.remaining_mass() / ORE_CARGO.mass(1.0))
            .min(10.0)
            .floor();
        if quantity < 1.0 {
            failed.push((class.name, "no room".to_string()));
            continue;
        }
        let mut after = aboard;
        after.add(&ORE_CARGO, quantity).unwrap();
        stow_cargo(&mut world, player, &after);
        let to_station = |world: &mut World, direction| {
            world
                .resource_mut::<CommandQueue>()
                .push(SimulationCommand::ContainerTransfer {
                    ship: player,
                    container: id,
                    direction,
                    class: &ORE_CARGO,
                    quantity,
                });
            step(world);
            world.resource_mut::<CommandResults>().drain().next_back()
        };
        let given = to_station(&mut world, CargoTransferDirection::Unload);
        let in_store = stored(&mut world, &station)
            .iter()
            .find(|c| c.id == id)
            .map_or(0.0, FreightContainer::load_volume);
        let taken = to_station(&mut world, CargoTransferDirection::Load);
        let back = cargo_aboard(&mut world, player)
            .unwrap()
            .quantity(&ORE_CARGO);
        if in_store <= 0.0 || (back - quantity).abs() > 0.1 {
            failed.push((class.name, format!("{given:?} {taken:?} {in_store} {back}")));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// A game with the player free near a lone terminal station at the origin.
fn at_terminal(class: &'static ShipClassDefinition) -> (World, Entity, StationFrame) {
    let (mut world, player) = open_space(class);
    let sector = world.resource::<TestSector>().id;
    let entity = spawn_installation(&mut world, DockKind::Trade, sector, Vec3::ZERO, 0.0);
    let station = stations_in(&mut world, sector)
        .into_iter()
        .find(|station| station.entity == entity)
        .unwrap();
    despawn_containers_of(&mut world, player);
    (world, player, station)
}

/// Fetch a stored container with the ship resting at `height` above the plane
/// of the terminal, broadside between its booms or over them, and hand it in
/// again.
fn fetch_and_deliver(class: &'static ShipClassDefinition, height: f32) -> Result<(), String> {
    let (mut world, player, station) = at_terminal(class);
    let terminal = station.kind.spec().terminal.unwrap();
    let zone = terminal_zone(&terminal);
    world.get_mut::<Position>(player).unwrap().0 = Vec3::new(500.0, 200.0, 500.0);
    let id = put_in_store(&mut world, &station, native_size(class.id)).ok_or("nothing stored")?;

    let heading = Heading::new(core::f32::consts::FRAC_PI_2, 0.0);
    let berth = heading.rotation() * container_rig(class.id).berths[0];
    let half_beam = model_of(class.id).map_or(17.0, ShipModel::half_beam);
    let out = delivery_point(&terminal, terminal.at).z;
    // The place for the container stays in front of the cells, the ship's
    // origin inside the catching field.
    let x = (-berth.x).clamp(zone.min.x + 2.0, zone.max.x - 2.0);
    let z = (out + half_beam + 12.0).min(zone.max.z - 2.0);
    let wait = Vec3::new(x, terminal.at.y + height, z);
    let rest = |world: &mut World| {
        world.get_mut::<Position>(player).unwrap().0 = wait;
        world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
        *world.get_mut::<Heading>(player).unwrap() = heading;
    };
    rest(&mut world);
    queue_container_pickup(&mut world, player);
    let link = |world: &mut World| {
        world
            .query::<&FreightContainer>()
            .iter(world)
            .find(|c| c.id == id)
            .map(|c| (c.link, c.unit.position))
    };
    if !run_until(&mut world, 100.0, |world| {
        link(world).is_some_and(|(link, _)| link == FreightLink::Mounted(player))
    }) {
        return Err(format!("fetch: {:?}, ship at {wait}", link(&mut world)));
    }
    let pushed = world.get::<Position>(player).unwrap().0.distance(wait);
    // Released containers drift outwards: a step closer keeps them in the field.
    world.get_mut::<Position>(player).unwrap().0.z -= 12.0;
    queue_container_toggle(&mut world, player);
    if !run_until(&mut world, 100.0, |world| {
        stored(world, &station).iter().any(|c| c.id == id)
    }) {
        return Err(format!(
            "deliver: {:?}, ship at {wait} pushed {pushed}",
            link(&mut world)
        ));
    }
    Ok(())
}

/// Free in the catching field, every ship takes a stored container out of the
/// terminal with its beams and hands it in again: the small ones between the
/// booms, the long ones over them.
#[test]
fn every_ship_fetches_from_and_delivers_to_a_terminal() {
    let mut failed = Vec::new();
    for class in SHIP_CLASSES {
        let level = fetch_and_deliver(class, 0.0);
        let Err(level) = level else {
            println!("{}: between the booms", class.name);
            continue;
        };
        match [35.0, 50.0, 60.0]
            .into_iter()
            .map(|height| fetch_and_deliver(class, height).map(|()| height))
            .reduce(Result::or)
            .unwrap()
        {
            Ok(height) => println!("{}: {height} above the booms", class.name),
            Err(above) => failed.push((class.name, level, above)),
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

// ---------------------------------------------------------------------------
// Coupling
// ---------------------------------------------------------------------------

/// Couple `guest` to `host` from 60 units beside it and part them again.
fn couples(
    guest: &'static ShipClassDefinition,
    host: &'static ShipClassDefinition,
) -> Result<(), String> {
    // Well away from stations, gates and NPCs of the test sector.
    let open = Vec3::new(0.0, 600.0, 0.0);
    let (mut world, player) = open_space(&STANDARD_SHIP_CLASS);
    despawn_containers_of(&mut world, player);
    world.get_mut::<Position>(player).unwrap().0 = Vec3::new(3000.0, 0.0, 0.0);
    world.resource_mut::<SectorBounds>().half_extents = Vec3::splat(5_000.0);
    let host = spawn_ship_with_class(&mut world, host, open);
    let guest = spawn_ship_with_class(&mut world, guest, open + Vec3::X * 60.0);
    request_coupling(&mut world, guest, host).map_err(|error| format!("{error:?}"))?;
    let phase = |world: &World| world.get::<Coupling>(guest).map(|c| c.phase);
    if !run_until(&mut world, 60.0, |world| {
        phase(world) == Some(CouplingPhase::Coupled)
    }) {
        return Err(format!("never coupled: {:?}", phase(&world)));
    }
    if !release_coupling(&mut world, guest) {
        return Err("cannot part".to_string());
    }
    if !run_until(&mut world, 60.0, |world| phase(world).is_none()) {
        return Err(format!("never parted: {:?}", phase(&world)));
    }
    Ok(())
}

/// Every class couples to a small and to a large host, and takes a small and a
/// large guest.  `tests/coupling.rs` checks the geometry of the mated ports.
#[test]
fn every_ship_couples_and_parts_as_guest_and_as_host() {
    let mut failed = Vec::new();
    for &class in SHIP_CLASSES {
        for partner in [&STANDARD_SHIP_CLASS, &HAULER_SHIP_CLASS] {
            for (guest, host) in [(class, partner), (partner, class)] {
                if let Err(reason) = couples(guest, host) {
                    failed.push((guest.name, host.name, reason));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// A deck turret reaches ten degrees below its mounting plane, no further, and
/// only where the own hull leaves it a view.
#[test]
fn deck_turrets_look_ten_degrees_below_their_plane() {
    let mut open = 0;
    for class in SHIP_CLASSES {
        for mount in class.hardpoint_definitions {
            if !mount.is_rotating() {
                continue;
            }
            let arc = mount.firing_arc;
            assert!(
                arc.contains_direction(direction_from_local_yaw_pitch(0.0, -9.9f32.to_radians()))
            );
            assert!(
                !arc.contains_direction(direction_from_local_yaw_pitch(0.0, -10.1f32.to_radians()))
            );
            open += (0..36)
                .filter(|&step| {
                    !direction_occluded_by_self(
                        occlusion_origin_local(mount),
                        mount_direction(mount, step as f32 * 10.0, -9.0),
                        400.0,
                        class.self_occlusion_boxes,
                    )
                })
                .count();
        }
    }
    println!("{open} clear directions below the mounting planes");
    assert!(open > 0);
}

/// A turret fires at a ship below its mounting plane.
#[test]
fn a_deck_turret_fires_below_its_mounting_plane() {
    let class = ship_class_by_id(ShipClassId::Scout);
    let (index, mount) = class
        .hardpoint_definitions
        .iter()
        .enumerate()
        .find(|(_, mount)| mount.is_rotating())
        .unwrap();
    let (yaw, direction) = (0..36)
        .map(|step| step as f32 * 10.0)
        .map(|yaw| (yaw, mount_direction(mount, yaw, -8.0)))
        .find(|&(_, direction)| {
            !direction_occluded_by_self(
                occlusion_origin_local(mount),
                direction,
                400.0,
                class.self_occlusion_boxes,
            )
        })
        .expect("a clear direction below the deck");
    let (mut world, player) = open_space(class);
    ready(&mut world, player, index);
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
    let target = enemy(&mut world, muzzle + direction * 200.0);
    assign_target(&mut world, player, index, Some(target)).unwrap();
    set_turret_mode(&mut world, player, TurretMode::FireAtWill);
    assert!(
        run_until(&mut world, 10.0, |world| fired_by(world, player, index)),
        "no shot at {yaw} degrees, 8 degrees down"
    );
}
