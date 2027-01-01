//! Drohnen (docs/ship-models.md): jede Klappe gehört zu einem Hartpunkt.  Die
//! beiden Flügel fahren von der Mitte auseinander, die Drohne kommt aus dem
//! Schacht und schwebt draußen; zurück fährt sie wieder hinein, die Flügel
//! schließen und sie wird entladen.  Erscheinen und Verschwinden geschieht nur
//! hinter der ganz geschlossenen Klappe.  Nur Darstellung, keine Regeln in der
//! Simulation.

use bevy::{asset::AssetServer, ecs::system::SystemParam, gltf::GltfAssetLabel, prelude::*};
use navpoint_simulation::{BuildHatch, DockKind, EscapePodEjected};

use crate::fleet_assets::FleetShipLodState;
use crate::miner_asset::MinerRuntimeAttached;
use crate::model_catalog::CatalogModelRoot;
use crate::scout_asset::ScoutRuntimeAttached;
use crate::ship_layouts::{DroneHatch, DroneKind, ViewerShip, layout, shown_asset_id};

pub(crate) const HATCH_MODEL: &str = "parts/part.v3.drone_hatch.lod0.glb";

/// The drone stands in its closed shaft this long, so that its scene is there
/// before the cover moves.
const LEAD_SECONDS: f32 = 0.3;
const COVER_SECONDS: f32 = 1.0;
const FLIGHT_SECONDS: f32 = 3.0;
const TOTAL_SECONDS: f32 = LEAD_SECONDS + COVER_SECONDS + FLIGHT_SECONDS;
/// Width and height of the model of one leaf.
const LEAF: Vec2 = Vec2::new(2.5, 3.0);
/// Free space between the hull and a hovering drone.
const HOVER_GAP: f32 = 4.0;

/// Marks a ship with drone hatches; `deployed` is what the drones should do.
#[derive(Component, Default)]
pub(crate) struct DroneBays {
    deployed: bool,
}

/// One hatch of a ship with its cover and, while it is out, its drone.
#[derive(Component)]
pub(crate) struct DroneStation {
    hatch: DroneHatch,
    time: f32,
    drone: Option<Entity>,
    /// Keeps the drone model loaded while the drone is put away.
    _model: Option<Handle<WorldAsset>>,
}

/// One leaf of a hatch; `.0` is the side of the split axis it covers (±1).
#[derive(Component)]
pub(crate) struct HatchCover(f32);

#[derive(Component)]
pub(crate) struct Drone;

/// Hatch opening and drone flight (both `0..=1`) at `time`.
fn pose(time: f32) -> (f32, f32) {
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let time = time - LEAD_SECONDS;
    (
        smooth(time / COVER_SECONDS),
        smooth((time - COVER_SECONDS) / FLIGHT_SECONDS),
    )
}

/// Turns the leaf model, which looks along +Z, into the face.
fn face_rotation(out: Vec3) -> Quat {
    use core::f32::consts::{FRAC_PI_2, PI};
    if out.y != 0.0 {
        Quat::from_rotation_x(-FRAC_PI_2 * out.y)
    } else if out.x != 0.0 {
        Quat::from_rotation_y(FRAC_PI_2 * out.x)
    } else {
        Quat::from_rotation_y(if out.z < 0.0 { PI } else { 0.0 })
    }
}

/// Extent of the opening of `hatch` (`common.py::hatch_size`).
fn opening(hatch: &DroneHatch) -> Vec3 {
    let size = hatch.kind.hatch();
    if hatch.out.x != 0.0 {
        Vec3::new(0.0, size.y, size.x)
    } else if hatch.out.y != 0.0 {
        Vec3::new(size.x, 0.0, size.x)
    } else {
        Vec3::new(size.x, size.y, 0.0)
    }
}

/// The leaf on `side` (±1) at `open` (`0..=1`).  It lifts off the hull and
/// slides away from the middle; where the hull has no room for that, it
/// squeezes into the frame instead.
pub(crate) fn leaf_transform(hatch: &DroneHatch, side: f32, open: f32) -> Transform {
    let size = opening(hatch);
    let half = 0.5 * size.dot(hatch.split.abs());
    let across = size.dot(hatch.out.cross(hatch.split).abs());
    let outward = hatch.split * side;
    // The model's +X points away from the middle.
    let face = face_rotation(hatch.out);
    let local = face.inverse() * outward;
    let rotation = face * Quat::from_rotation_z(local.y.atan2(local.x));
    let mut translation = hatch.at + hatch.out * 0.21;
    let mut scale = Vec3::new(half / LEAF.x, across / LEAF.y, 1.0);
    if hatch.squeeze {
        let kept = 1.0 - 0.94 * open;
        translation += outward * half * (1.0 - 0.5 * kept);
        scale.x *= kept;
    } else {
        translation +=
            hatch.out * 0.25 * (open * 4.0).min(1.0) + outward * (0.5 * half + (half + 0.2) * open);
    }
    Transform {
        translation,
        rotation,
        scale,
    }
}

/// Where the drone is at `flight` (`0` at the bottom of its shaft, `1`
/// hovering).
fn drone_position(hatch: &DroneHatch, flight: f32) -> Vec3 {
    let half = hatch.kind.half().dot(hatch.out.abs());
    let shaft = hatch.kind.shaft(hatch.out.y != 0.0);
    let inside = hatch.at - hatch.out * (shaft - half - 0.3);
    let outside = hatch.at + hatch.out * (half + HOVER_GAP);
    inside.lerp(outside, flight)
}

fn model(server: &AssetServer, path: &'static str) -> Handle<WorldAsset> {
    server.load(GltfAssetLabel::Scene(0).from_asset(path))
}

fn scene(server: &AssetServer, path: &'static str) -> WorldAssetRoot {
    WorldAssetRoot(model(server, path))
}

/// The hatch of a building place as a drone hatch: the one of the builder's
/// model where it has one, else one whose leaves part sideways.
pub(crate) fn builder_hatch(kind: DockKind, hatch: &BuildHatch) -> DroneHatch {
    let asset_id = match kind {
        DockKind::Amboss => Some("ship.concept.01.werft"),
        DockKind::Polier => Some("ship.concept.39.polier"),
        _ => None,
    };
    let fitted = asset_id
        .and_then(layout)
        .and_then(|ship| ship.drones.iter().find(|h| h.at.distance(hatch.at) < 0.5));
    fitted.copied().unwrap_or(DroneHatch {
        kind: if hatch.heavy {
            DroneKind::Carry
        } else {
            DroneKind::Mend
        },
        at: hatch.at,
        out: hatch.out,
        split: if hatch.out.x != 0.0 { Vec3::Z } else { Vec3::X },
        squeeze: false,
    })
}

/// Closed covers on a model that never opens them, such as the Amboss dock.
/// The hatches in `building` open for build drones and are covered elsewhere.
pub(crate) fn spawn_closed_covers(
    parent: &mut ChildSpawnerCommands,
    server: &AssetServer,
    asset_id: &str,
    building: &[BuildHatch],
) {
    let hatches = layout(asset_id).map_or(&[][..], |ship| ship.drones);
    for hatch in hatches
        .iter()
        .filter(|hatch| building.iter().all(|b| b.at.distance(hatch.at) >= 0.5))
    {
        for side in [-1.0, 1.0] {
            parent.spawn((
                leaf_transform(hatch, side, 0.0),
                Visibility::Inherited,
                scene(server, HATCH_MODEL),
            ));
        }
    }
}

type ShipsWithoutBays<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static CatalogModelRoot>,
        Option<&'static ViewerShip>,
        Option<&'static FleetShipLodState>,
        Has<ScoutRuntimeAttached>,
        Has<MinerRuntimeAttached>,
    ),
    Without<DroneBays>,
>;

/// Cover the hatches of every presented ship.
pub(crate) fn attach_drone_bays(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    ships: ShipsWithoutBays,
) {
    for (ship, catalog, viewer, fleet, scout, miner) in &ships {
        let asset_id = shown_asset_id(catalog, viewer, fleet)
            .or(scout.then_some("ship.m2.scout"))
            .or(miner.then_some("ship.concept.11.schuerfer"));
        let Some(hatches) = asset_id
            .and_then(layout)
            .map(|layout| layout.drones)
            .filter(|hatches| !hatches.is_empty())
        else {
            continue;
        };
        commands.entity(ship).insert(DroneBays::default());
        for &hatch in hatches {
            commands
                .spawn((
                    ChildOf(ship),
                    DroneStation {
                        hatch,
                        time: 0.0,
                        drone: None,
                        _model: server
                            .as_ref()
                            .map(|server| model(server, hatch.kind.model())),
                    },
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .with_children(|station| {
                    for side in [-1.0, 1.0] {
                        let mut leaf = station.spawn((
                            HatchCover(side),
                            leaf_transform(&hatch, side, 0.0),
                            Visibility::Inherited,
                        ));
                        if let Some(server) = &server {
                            leaf.insert(scene(server, HATCH_MODEL));
                        }
                    }
                });
        }
    }
}

pub(crate) fn toggle_drones(world: &mut World, ship: Entity) {
    if let Some(mut bays) = world.get_mut::<DroneBays>(ship) {
        bays.deployed = !bays.deployed;
    }
}

/// Whether the drones of `ship` are out or on their way; `None` without hatches.
pub(crate) fn is_deployed(world: &World, ship: Entity) -> Option<bool> {
    world.get::<DroneBays>(ship).map(|bays| bays.deployed)
}

#[derive(SystemParam)]
pub(crate) struct DroneContext<'w> {
    time: Res<'w, Time>,
    server: Option<Res<'w, AssetServer>>,
    station_builds: Option<Res<'w, crate::build_anim::StationBuildState>>,
}

pub(crate) fn animate_drones(
    mut commands: Commands,
    context: DroneContext,
    ships: Query<(Entity, &DroneBays, &Children), Without<EscapePodEjected>>,
    mut stations: Query<(&mut DroneStation, &Children)>,
    mut covers: Query<(&HatchCover, &mut Transform), Without<Drone>>,
    mut drones: Query<&mut Transform, (With<Drone>, Without<HatchCover>)>,
) {
    let DroneContext {
        time,
        server,
        station_builds,
    } = context;
    for (ship, bays, children) in &ships {
        for &child in children {
            let Ok((mut station, parts)) = stations.get_mut(child) else {
                continue;
            };
            // A station preview owns these hatches and their drones. Suppress
            // the ordinary deployment so that no second drone or cover driver
            // fights the build time line.
            if let Some(open) = station_builds
                .as_ref()
                .and_then(|builds| builds.cover_open(ship, station.hatch.at))
            {
                station.time = 0.0;
                if let Some(drone) = station.drone.take() {
                    commands.entity(drone).despawn();
                }
                for &part in parts {
                    if let Ok((leaf, mut transform)) = covers.get_mut(part) {
                        transform.set_if_neq(leaf_transform(&station.hatch, leaf.0, open));
                    }
                }
                continue;
            }
            let step = if bays.deployed { 1.0 } else { -1.0 } * time.delta_secs();
            station.time = (station.time + step).clamp(0.0, TOTAL_SECONDS);
            let (open, flight) = pose(station.time);
            let hatch = station.hatch;
            for &part in parts {
                if let Ok((leaf, mut transform)) = covers.get_mut(part) {
                    transform.set_if_neq(leaf_transform(&hatch, leaf.0, open));
                }
            }
            // A gentle bob while the drone waits outside.
            let bob = if station.time >= TOTAL_SECONDS {
                Vec3::Y * (time.elapsed_secs() * 1.7 + hatch.at.x + hatch.at.z).sin() * 0.2
            } else {
                Vec3::ZERO
            };
            let position = drone_position(&hatch, flight) + bob;
            // In the shaft from before the cover opens until after it is shut.
            match station.drone {
                Some(drone) if station.time <= 0.0 => {
                    commands.entity(drone).despawn();
                    station.drone = None;
                }
                Some(drone) => {
                    if let Ok(mut transform) = drones.get_mut(drone) {
                        transform.translation = position;
                    }
                }
                None if station.time > 0.0 => {
                    let mut drone = commands.spawn((
                        ChildOf(child),
                        Drone,
                        Transform::from_translation(position),
                        Visibility::Inherited,
                    ));
                    if let Some(server) = &server {
                        drone
                            .with_child((scene(server, hatch.kind.model()), Visibility::Inherited));
                    }
                    station.drone = Some(drone.id());
                }
                None => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship_layouts::SHIP_LAYOUTS;
    use std::time::Duration;

    #[test]
    fn hidden_drones_start_inside_and_hover_clear_of_the_hull() {
        for hatch in SHIP_LAYOUTS.iter().flat_map(|ship| ship.drones) {
            let half = hatch.kind.half().dot(hatch.out.abs());
            let depth =
                |flight: f32| (drone_position(hatch, flight) - hatch.at).dot(hatch.out) + half;
            assert!(depth(0.0) < 0.0, "nose still outside at {}", hatch.at);
            assert!(depth(1.0) - 2.0 * half >= HOVER_GAP - 1e-3);
        }
    }

    #[test]
    fn the_two_leaves_part_from_the_middle_and_free_the_mouth() {
        for hatch in SHIP_LAYOUTS.iter().flat_map(|ship| ship.drones) {
            let half = 0.5 * opening(hatch).dot(hatch.split.abs());
            for side in [-1.0, 1.0] {
                let closed = leaf_transform(hatch, side, 0.0);
                let open = leaf_transform(hatch, side, 1.0);
                // Each leaf looks out of the face and covers its half.
                assert!((closed.rotation * Vec3::Z).distance(hatch.out) < 1e-5);
                assert!((closed.rotation * Vec3::X).distance(hatch.split * side) < 1e-5);
                let centre = (closed.translation - hatch.at).dot(hatch.split * side);
                assert!((centre - 0.5 * half).abs() < 1e-5);
                assert!((closed.scale.x * LEAF.x - half).abs() < 1e-5);
                let inner = (open.translation - hatch.at).dot(hatch.split * side)
                    - 0.5 * open.scale.x * LEAF.x;
                assert!(
                    inner >= 0.9 * half,
                    "leaf still over the mouth at {}",
                    hatch.at
                );
            }
        }
    }

    #[test]
    fn the_drone_leaves_after_the_cover_and_is_unloaded_again() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let ship = world
            .spawn((
                ViewerShip("ship.concept.19.kuestenspeer"),
                Transform::default(),
            ))
            .id();
        let attach = world.register_system(attach_drone_bays);
        let animate = world.register_system(animate_drones);
        world.run_system(attach).unwrap();
        world.run_system(attach).unwrap();
        let run = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system(animate).unwrap();
            world.query::<&Drone>().iter(world).count()
        };
        assert_eq!(world.query::<&HatchCover>().iter(&world).count(), 4);
        assert_eq!(run(&mut world, 0.1), 0, "docked drones are not loaded");

        assert_eq!(is_deployed(&world, ship), Some(false));
        toggle_drones(&mut world, ship);
        assert_eq!(run(&mut world, 0.1), 2, "loaded behind the shut cover");
        assert_eq!(run(&mut world, 1.0), 2);
        assert_eq!(run(&mut world, TOTAL_SECONDS), 2);

        // Turned around halfway and back again.
        toggle_drones(&mut world, ship);
        assert_eq!(run(&mut world, 1.0), 2);
        toggle_drones(&mut world, ship);
        assert_eq!(run(&mut world, 0.5), 2);
        toggle_drones(&mut world, ship);
        assert_eq!(run(&mut world, TOTAL_SECONDS), 0, "unloaded inside");
        let covers = world
            .query_filtered::<&Transform, With<HatchCover>>()
            .iter(&world)
            .map(|transform| transform.translation)
            .collect::<Vec<_>>();
        let closed = layout("ship.concept.19.kuestenspeer").unwrap().drones;
        for hatch in closed {
            for side in [-1.0, 1.0] {
                assert!(covers.contains(&leaf_transform(hatch, side, 0.0).translation));
            }
        }
    }

    #[test]
    fn drones_appear_and_vanish_only_behind_a_shut_cover() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let ship = world
            .spawn((
                ViewerShip("ship.concept.19.kuestenspeer"),
                Transform::default(),
            ))
            .id();
        let attach = world.register_system(attach_drone_bays);
        let animate = world.register_system(animate_drones);
        world.run_system(attach).unwrap();
        let hatch = layout("ship.concept.19.kuestenspeer").unwrap().drones[0];
        let shut = [-1.0, 1.0].map(|side| leaf_transform(&hatch, side, 0.0).translation);
        let mut before = 0;
        let mut changes = 0;
        // Frames at which the button is pressed, also in the middle of a move.
        for frame in 0..720 {
            if [0, 4, 20, 60, 70, 220, 380, 420, 425, 580].contains(&frame) {
                toggle_drones(&mut world, ship);
            }
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(33));
            world.run_system(animate).unwrap();
            let drones = world.query::<&Drone>().iter(&world).count();
            let closed = world
                .query_filtered::<&Transform, With<HatchCover>>()
                .iter(&world)
                .filter(|cover| shut.contains(&cover.translation))
                .count()
                == 2;
            if drones != before {
                assert!(closed, "frame {frame}: {before} -> {drones} drones");
                changes += 1;
            }
            assert!(closed || drones == 2, "frame {frame}: open empty shaft");
            before = drones;
        }
        assert!(changes >= 6, "{changes}");
    }

    #[test]
    fn part_and_drone_models_exist() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        assert!(runtime.join(HATCH_MODEL).is_file());
        for hatch in SHIP_LAYOUTS.iter().flat_map(|ship| ship.drones) {
            assert!(runtime.join(hatch.kind.model()).is_file());
        }
    }
}
