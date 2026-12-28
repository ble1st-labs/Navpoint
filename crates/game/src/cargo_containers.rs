//! Externe Cargo-Container sind eigene Assets (design.md §4.8).  Sie hängen als
//! Kinder am Schiff und können abgeworfen werden.  Der Abwurf ist derzeit nur
//! eine Darstellung im Modellviewer; die Simulation kennt keinen Frachtverlust.

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::EscapePodEjected;

use crate::fleet_assets::FleetShipLodState;
use crate::thrusters::{Thrusting, drift_progress};

const HAULER_ASSET_ID: &str = "ship.m2.hauler";
const LIGHT: &str = "m2_ships/cargo.container.m2.light.lod0.glb";
const RUST: &str = "m2_ships/cargo.container.m2.rust.lod0.glb";

/// Schiffslokale Plätze; spiegelt `CONTAINER_X/Z` in `scripts/blender/v3/build_ships.py`.
const HAULER_CONTAINERS: [(f32, f32, &str); 6] = [
    (-16.3, -24.0, RUST),
    (-16.3, 3.0, LIGHT),
    (-16.3, 30.0, RUST),
    (16.3, -24.0, LIGHT),
    (16.3, 3.0, RUST),
    (16.3, 30.0, LIGHT),
];

const DRIFT_DISTANCE: f32 = 30.0;

/// Marks a ship whose containers have been spawned.
#[derive(Component)]
pub(crate) struct CargoContainersAttached;

/// One external container; `home` is its docked ship-local position.
#[derive(Component)]
pub(crate) struct CargoContainer {
    pub(crate) home: Vec3,
}

/// Present while a container drifts away from its ship.
#[derive(Component, Default)]
pub(crate) struct Jettisoned {
    elapsed: f32,
}

/// Spawn the containers once a hauler GLB is attached (sector, showroom, viewer).
pub(crate) fn attach_cargo_containers(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    ships: Query<
        (Entity, &FleetShipLodState, Has<EscapePodEjected>),
        Without<CargoContainersAttached>,
    >,
) {
    let Some(server) = server else {
        return;
    };
    for (ship, state, ejected) in &ships {
        if state.asset_id != HAULER_ASSET_ID {
            continue;
        }
        commands.entity(ship).insert(CargoContainersAttached);
        for (x, z, path) in HAULER_CONTAINERS {
            let home = Vec3::new(x, 0.0, z);
            commands.spawn((
                ChildOf(ship),
                CargoContainer { home },
                Transform::from_translation(home),
                if ejected {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
            ));
        }
    }
}

/// Jettison every container of `ship`, or dock them again if they already drift.
pub(crate) fn toggle_jettison(world: &mut World, ship: Entity) {
    let containers = world
        .query::<(Entity, &ChildOf, &CargoContainer, Has<Jettisoned>)>()
        .iter(world)
        .filter(|(_, child, ..)| child.parent() == ship)
        .map(|(entity, _, container, gone)| (entity, container.home, gone))
        .collect::<Vec<_>>();
    for (entity, home, gone) in containers {
        let mut entity = world.entity_mut(entity);
        if gone {
            entity.remove::<(Jettisoned, Thrusting)>();
            entity.insert(Transform::from_translation(home));
        } else {
            // Nozzles on the face towards the ship push the container away.
            let inner = -home.x.signum() * 6.2;
            entity.insert((
                Jettisoned::default(),
                Thrusting::new(
                    [Vec3::new(inner, -2.0, -9.0), Vec3::new(inner, -2.0, 9.0)],
                    [Vec3::new(-inner, -2.0, -9.0), Vec3::new(-inner, -2.0, 9.0)],
                    -outward(home),
                    0.8,
                ),
            ));
        }
    }
}

/// Whether the containers of `ship` are currently jettisoned.
pub(crate) fn is_jettisoned(world: &mut World, ship: Entity) -> bool {
    world
        .query_filtered::<&ChildOf, (With<CargoContainer>, With<Jettisoned>)>()
        .iter(world)
        .any(|child| child.parent() == ship)
}

fn outward(home: Vec3) -> Vec3 {
    Vec3::new(home.x.signum(), -0.25, home.z / 90.0).normalize()
}

/// Move jettisoned containers sideways and slightly down, tumbling slowly.
pub(crate) fn animate_jettisoned_containers(
    time: Res<Time>,
    mut containers: Query<(&CargoContainer, &mut Transform, &mut Jettisoned)>,
) {
    for (container, mut transform, mut state) in &mut containers {
        state.elapsed += time.delta_secs();
        let distance = DRIFT_DISTANCE * drift_progress(state.elapsed);
        let side = container.home.x.signum();
        transform.translation = container.home + outward(container.home) * distance;
        transform.rotation = Quat::from_rotation_z(-side * distance * 0.008)
            * Quat::from_rotation_y(side * distance * 0.004);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn containers_drift_apart_and_dock_again() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let ship = world.spawn_empty().id();
        let home = Vec3::new(-16.3, 0.0, 3.0);
        let container = world
            .spawn((
                ChildOf(ship),
                CargoContainer { home },
                Transform::from_translation(home),
            ))
            .id();

        toggle_jettison(&mut world, ship);
        assert!(is_jettisoned(&mut world, ship));
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(10));
        let mut schedule = Schedule::default();
        schedule.add_systems(animate_jettisoned_containers);
        schedule.run(&mut world);
        let drifted = world.get::<Transform>(container).unwrap().translation;
        assert!(
            (drifted.distance(home) - DRIFT_DISTANCE).abs() < 0.01,
            "{drifted}"
        );
        // After DRIFT_SECONDS the container stands still.
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(5));
        schedule.run(&mut world);
        assert_eq!(
            world.get::<Transform>(container).unwrap().translation,
            drifted
        );

        toggle_jettison(&mut world, ship);
        assert!(!is_jettisoned(&mut world, ship));
        assert_eq!(world.get::<Transform>(container).unwrap().translation, home);
    }

    #[test]
    fn container_asset_paths_exist() {
        for (_, _, path) in HAULER_CONTAINERS {
            let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/runtime")
                .join(path);
            assert!(full.is_file(), "missing container asset {}", full.display());
        }
    }
}
