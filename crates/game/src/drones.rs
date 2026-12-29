//! Drohnen (docs/ship-models.md): jede Klappe gehört zu einem Hartpunkt.  Die
//! Klappe schiebt auf, die Drohne fährt aus dem Rumpf und schwebt draußen;
//! zurück fährt sie wieder hinein, wird dort entladen und die Klappe schließt.
//! Nur Darstellung, keine Regeln in der Simulation.

use bevy::{asset::AssetServer, gltf::GltfAssetLabel, prelude::*};
use navpoint_simulation::EscapePodEjected;

use crate::fleet_assets::FleetShipLodState;
use crate::miner_asset::MinerRuntimeAttached;
use crate::model_catalog::CatalogModelRoot;
use crate::scout_asset::ScoutRuntimeAttached;
use crate::ship_layouts::{DroneHatch, ViewerShip, layout, shown_asset_id};

pub(crate) const HATCH_MODEL: &str = "parts/part.v3.drone_hatch.lod0.glb";

const COVER_SECONDS: f32 = 1.0;
const FLIGHT_SECONDS: f32 = 3.0;
const TOTAL_SECONDS: f32 = COVER_SECONDS + FLIGHT_SECONDS;
/// Half width, height and length of every drone model.
const DRONE_HALF: Vec3 = Vec3::new(2.0, 1.0, 2.5);
/// Width and height of the cover model.
const COVER: Vec2 = Vec2::new(5.0, 3.0);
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
}

#[derive(Component)]
pub(crate) struct HatchCover;

#[derive(Component)]
pub(crate) struct Drone;

/// Cover opening and drone flight (both `0..=1`) at `time`.
fn pose(time: f32) -> (f32, f32) {
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    (
        smooth(time / COVER_SECONDS),
        smooth((time - COVER_SECONDS) / FLIGHT_SECONDS),
    )
}

/// Turns the cover model, which looks along +Z, into the face.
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

/// The cover at `open` (`0..=1`).  It lifts off the hull and slides along it;
/// where nothing carries it, it rolls up towards its upper edge.
fn cover_transform(hatch: &DroneHatch, open: f32) -> Transform {
    let rotation = face_rotation(hatch.out);
    // Deck hatches are 5 x 5.
    let height = if hatch.out.y != 0.0 { COVER.x } else { COVER.y };
    let mut translation = hatch.at + hatch.out * 0.21;
    let mut scale = Vec3::new(1.0, height / COVER.y, 1.0);
    if hatch.slide == Vec3::ZERO {
        let kept = 1.0 - 0.94 * open;
        translation += rotation * Vec3::Y * height * 0.5 * (1.0 - kept);
        scale.y *= kept;
    } else {
        let across = hatch.slide.dot(rotation * Vec3::X).abs() * COVER.x
            + hatch.slide.dot(rotation * Vec3::Y).abs() * height;
        translation +=
            hatch.out * 0.25 * (open * 4.0).min(1.0) + hatch.slide * (across + 0.4) * open;
    }
    Transform {
        translation,
        rotation,
        scale,
    }
}

/// Where the drone is at `flight` (`0` inside the hull, `1` hovering).
fn drone_position(hatch: &DroneHatch, flight: f32) -> Vec3 {
    let half = DRONE_HALF.dot(hatch.out.abs());
    let inside = hatch.at - hatch.out * (half + 0.4);
    let outside = hatch.at + hatch.out * (half + HOVER_GAP);
    inside.lerp(outside, flight)
}

fn scene(server: &AssetServer, path: &'static str) -> WorldAssetRoot {
    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path)))
}

/// Closed covers on a model that never opens them, such as the Amboss dock.
pub(crate) fn spawn_closed_covers(
    parent: &mut ChildSpawnerCommands,
    server: &AssetServer,
    asset_id: &str,
) {
    for hatch in layout(asset_id).map_or(&[][..], |ship| ship.drones) {
        parent.spawn((
            cover_transform(hatch, 0.0),
            Visibility::Inherited,
            scene(server, HATCH_MODEL),
        ));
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
                    },
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .with_children(|station| {
                    let mut cover = station.spawn((
                        HatchCover,
                        cover_transform(&hatch, 0.0),
                        Visibility::Inherited,
                    ));
                    if let Some(server) = &server {
                        cover.insert(scene(server, HATCH_MODEL));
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

pub(crate) fn animate_drones(
    mut commands: Commands,
    time: Res<Time>,
    server: Option<Res<AssetServer>>,
    ships: Query<(&DroneBays, &Children), Without<EscapePodEjected>>,
    mut stations: Query<(&mut DroneStation, &Children)>,
    mut covers: Query<&mut Transform, (With<HatchCover>, Without<Drone>)>,
    mut drones: Query<&mut Transform, (With<Drone>, Without<HatchCover>)>,
) {
    for (bays, children) in &ships {
        for &child in children {
            let Ok((mut station, parts)) = stations.get_mut(child) else {
                continue;
            };
            let step = if bays.deployed { 1.0 } else { -1.0 } * time.delta_secs();
            station.time = (station.time + step).clamp(0.0, TOTAL_SECONDS);
            let (open, flight) = pose(station.time);
            let hatch = station.hatch;
            for &part in parts {
                if let Ok(mut transform) = covers.get_mut(part) {
                    transform.set_if_neq(cover_transform(&hatch, open));
                }
            }
            // A gentle bob while the drone waits outside.
            let bob = if station.time >= TOTAL_SECONDS {
                Vec3::Y * (time.elapsed_secs() * 1.7 + hatch.at.x + hatch.at.z).sin() * 0.2
            } else {
                Vec3::ZERO
            };
            let position = drone_position(&hatch, flight) + bob;
            match station.drone {
                Some(drone) if flight <= 0.0 => {
                    commands.entity(drone).despawn();
                    station.drone = None;
                }
                Some(drone) => {
                    if let Ok(mut transform) = drones.get_mut(drone) {
                        transform.translation = position;
                    }
                }
                None if flight > 0.0 => {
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
            let half = DRONE_HALF.dot(hatch.out.abs());
            let depth =
                |flight: f32| (drone_position(hatch, flight) - hatch.at).dot(hatch.out) + half;
            assert!(depth(0.0) < 0.0, "nose still outside at {}", hatch.at);
            assert!(depth(1.0) - 2.0 * half >= HOVER_GAP - 1e-3);
        }
    }

    #[test]
    fn the_open_cover_leaves_the_mouth_free() {
        for hatch in SHIP_LAYOUTS.iter().flat_map(|ship| ship.drones) {
            let closed = cover_transform(hatch, 0.0);
            let open = cover_transform(hatch, 1.0);
            // The closed cover looks out of the face and spans the opening.
            assert!((closed.rotation * Vec3::Z).distance(hatch.out) < 1e-5);
            if hatch.slide == Vec3::ZERO {
                assert!(open.scale.y < 0.1 * closed.scale.y);
            } else {
                let moved = (open.translation - closed.translation).dot(hatch.slide);
                assert!(moved >= 3.3, "cover still over the mouth at {}", hatch.at);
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
        assert_eq!(world.query::<&HatchCover>().iter(&world).count(), 2);
        assert_eq!(run(&mut world, 0.1), 0, "docked drones are not loaded");

        assert_eq!(is_deployed(&world, ship), Some(false));
        toggle_drones(&mut world, ship);
        assert_eq!(run(&mut world, 0.5), 0, "the cover opens first");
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
            assert!(covers.contains(&cover_transform(hatch, 0.0).translation));
        }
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
