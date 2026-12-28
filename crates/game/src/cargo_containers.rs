//! Darstellung der Außencontainer (design.md §4.11).  Jeder Container ist ein
//! eigenes Asset (§4.8).  Ablauf und Bewegung stammen aus
//! `navpoint_simulation::containers`: im Sektor aus dem Spielzustand, im
//! Modellviewer aus denselben Funktionen mit stehendem Schiff.

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    AMBOSS_RIG, ContainerPhase, ContainerRig, ContainerUnit, DetachedContainers, EscapePodEjected,
    HAULER_RIG, MINER_RIG, PlayerShip, RELEASE_SECONDS, SCOUT_RIG, ShipPose, TestSector,
    advance_containers, queue_container_toggle, release_unit,
};

use crate::AppScreen;
use crate::fleet_assets::FleetShipLodState;
use crate::miner_asset::MinerRuntimeAttached;
use crate::model_catalog::CatalogModelRoot;
use crate::scout_asset::ScoutRuntimeAttached;
use crate::thrusters::{PuffAssets, spawn_puff};

const LIGHT: &str = "m2_ships/cargo.container.m2.light.lod0.glb";
const RUST: &str = "m2_ships/cargo.container.m2.rust.lod0.glb";
const SMALL: &str = "m2_ships/cargo.container.v3.small.lod0.glb";

const PUFF_INTERVAL: f32 = 0.05;

fn rig_and_models(asset_id: &str) -> Option<(&'static ContainerRig, &'static [&'static str])> {
    match asset_id {
        "ship.m2.scout" => Some((&SCOUT_RIG, &[SMALL])),
        "ship.concept.11.schuerfer" => Some((&MINER_RIG, &[SMALL, SMALL])),
        "ship.m2.hauler" => Some((&HAULER_RIG, &[RUST, LIGHT, RUST, LIGHT, RUST, LIGHT])),
        "ship.concept.01.werft" => Some((&AMBOSS_RIG, &[RUST, LIGHT])),
        _ => None,
    }
}

/// Marks a ship whose containers have been spawned.
#[derive(Component)]
pub(crate) struct CargoContainersAttached {
    pub(crate) rig: &'static ContainerRig,
}

/// One external container model.
#[derive(Component)]
pub(crate) struct CargoContainer {
    pub(crate) berth: usize,
    pub(crate) owner: Entity,
}

/// What the model viewer has released from the shown ship.
#[derive(Component, Default)]
pub(crate) struct ViewerCargo {
    units: Vec<ContainerUnit>,
    recall: bool,
}

type Unequipped<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static FleetShipLodState>,
        Option<&'static CatalogModelRoot>,
        Has<ScoutRuntimeAttached>,
        Has<MinerRuntimeAttached>,
        Has<EscapePodEjected>,
    ),
    Without<CargoContainersAttached>,
>;

/// Spawn the containers once a ship model is shown (sector, showroom, viewer).
pub(crate) fn attach_cargo_containers(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    ships: Unequipped,
) {
    let Some(server) = server else {
        return;
    };
    for (ship, fleet, catalog, scout, miner, ejected) in &ships {
        let asset_id = match (catalog, fleet) {
            (Some(model), _) => model.entry.id,
            (None, Some(state)) => state.asset_id,
            (None, None) if scout => "ship.m2.scout",
            (None, None) if miner => "ship.concept.11.schuerfer",
            _ => continue,
        };
        let Some((rig, models)) = rig_and_models(asset_id) else {
            continue;
        };
        commands
            .entity(ship)
            .insert(CargoContainersAttached { rig });
        for (berth, (&home, &path)) in rig.berths.iter().zip(models).enumerate() {
            commands.spawn((
                ChildOf(ship),
                CargoContainer { berth, owner: ship },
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

/// Put the models of `ship` where `units` are; all others sit in their berth.
fn place(world: &mut World, ship: Entity, units: &[ContainerUnit], shown: bool) {
    let Some(rig) = world.get::<CargoContainersAttached>(ship).map(|a| a.rig) else {
        return;
    };
    let rotation = world
        .get::<Transform>(ship)
        .map_or(Quat::IDENTITY, |transform| transform.rotation);
    let containers = world
        .query::<(Entity, &CargoContainer, Option<&ChildOf>)>()
        .iter(world)
        .filter(|(_, container, _)| container.owner == ship)
        .map(|(entity, container, parent)| {
            let parent = parent.map(ChildOf::parent);
            (entity, container.berth, parent)
        })
        .collect::<Vec<_>>();
    for (entity, berth, parent) in containers {
        let unit = units.iter().find(|unit| unit.berth == berth);
        let mut entity = world.entity_mut(entity);
        match unit {
            Some(unit) => {
                entity.remove::<ChildOf>();
                entity.insert((
                    Transform::from_translation(unit.position).with_rotation(rotation),
                    if shown {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                ));
            }
            // Containers carried off by the wreck stay with it.
            None if parent.is_none() => {
                entity.insert((
                    ChildOf(ship),
                    Transform::from_translation(rig.berths[berth]),
                    Visibility::Inherited,
                ));
            }
            None => {}
        }
    }
}

/// Keep the player's container models in step with the simulation and remove
/// floating models whose ship is gone.
pub(crate) fn sync_player_containers(world: &mut World) {
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    let players = world
        .query_filtered::<(Entity, Option<&DetachedContainers>), (
            With<PlayerShip>,
            With<CargoContainersAttached>,
            Without<EscapePodEjected>,
        )>()
        .iter(world)
        .map(|(ship, detached)| {
            let shown = detached.is_none_or(|out| Some(out.sector) == sector);
            let units = detached.map_or_else(Vec::new, |out| out.units.clone());
            (ship, units, shown)
        })
        .collect::<Vec<_>>();
    for (ship, units, shown) in players {
        place(world, ship, &units, shown);
    }
    let orphans = world
        .query_filtered::<(Entity, &CargoContainer), Without<ChildOf>>()
        .iter(world)
        .filter(|(_, container)| {
            world
                .get::<CargoContainersAttached>(container.owner)
                .is_none()
        })
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in orphans {
        world.despawn(entity);
    }
}

/// Viewer button: release all containers, then start or stop fetching them.
pub(crate) fn viewer_toggle(world: &mut World, ship: Entity) {
    let Some(rig) = world.get::<CargoContainersAttached>(ship).map(|a| a.rig) else {
        return;
    };
    let pose = viewer_pose(world, ship);
    let mut ship = world.entity_mut(ship);
    match ship.get_mut::<ViewerCargo>() {
        Some(mut cargo) if !cargo.units.is_empty() => cargo.recall = !cargo.recall,
        _ => {
            ship.insert(ViewerCargo {
                units: (0..rig.berths.len())
                    .map(|berth| release_unit(rig, &pose, berth))
                    .collect(),
                recall: false,
            });
        }
    }
}

/// Caption of the next container action: `(containers out, being fetched)`.
pub(crate) fn action_label(state: Option<bool>) -> &'static str {
    match state {
        None => "Container abdocken",
        Some(false) => "Container holen",
        Some(true) => "Holen abbrechen",
    }
}

pub(crate) fn viewer_label(world: &World, ship: Entity) -> &'static str {
    action_label(
        world
            .get::<ViewerCargo>(ship)
            .filter(|cargo| !cargo.units.is_empty())
            .map(|cargo| cargo.recall),
    )
}

fn viewer_pose(world: &World, ship: Entity) -> ShipPose {
    let transform = world.get::<Transform>(ship).copied().unwrap_or_default();
    ShipPose {
        position: transform.translation,
        rotation: transform.rotation,
        velocity: Vec3::ZERO,
    }
}

pub(crate) fn animate_viewer_containers(world: &mut World) {
    let delta = world.resource::<Time>().delta_secs();
    let ships = world
        .query_filtered::<Entity, With<ViewerCargo>>()
        .iter(world)
        .collect::<Vec<_>>();
    for ship in ships {
        let Some(rig) = world.get::<CargoContainersAttached>(ship).map(|a| a.rig) else {
            continue;
        };
        let pose = viewer_pose(world, ship);
        let mut cargo = world.get_mut::<ViewerCargo>(ship).expect("queried");
        let recall = cargo.recall;
        advance_containers(rig, &pose, &mut cargo.units, recall, delta);
        let units = cargo.units.clone();
        place(world, ship, &units, true);
    }
}

/// `C` releases, fetches or lets go of the player's containers.
pub(crate) fn read_cargo_key(world: &mut World) {
    let pressed = world
        .get_resource::<ButtonInput<KeyCode>>()
        .is_some_and(|keys| keys.just_pressed(KeyCode::KeyC));
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    if pressed && in_sector {
        toggle_player_containers(world);
    }
}

pub(crate) fn toggle_player_containers(world: &mut World) {
    let players = world
        .query_filtered::<Entity, (With<PlayerShip>, Without<EscapePodEjected>)>()
        .iter(world)
        .collect::<Vec<_>>();
    for player in players {
        queue_container_toggle(world, player);
    }
}

/// Containers of the player (sector) and of the viewed ship.
type Fetching<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static CargoContainersAttached,
        Option<&'static DetachedContainers>,
        Option<&'static ViewerCargo>,
    ),
>;

pub(crate) fn units_of<'a>(
    detached: Option<&'a DetachedContainers>,
    viewer: Option<&'a ViewerCargo>,
    sector: Option<&TestSector>,
) -> &'a [ContainerUnit] {
    match (detached, viewer) {
        (Some(out), _) if sector.is_some_and(|sector| sector.id == out.sector) => &out.units,
        (None, Some(cargo)) => &cargo.units,
        _ => &[],
    }
}

/// Tractor beams from the projectors to the containers they hold.
pub(crate) fn draw_tractor_beams(
    mut gizmos: Gizmos,
    sector: Option<Res<TestSector>>,
    ships: Fetching,
) {
    for (_, transform, attached, detached, viewer) in &ships {
        for unit in units_of(detached, viewer, sector.as_deref()) {
            let ContainerPhase::Towed { beam: Some(beam) } = unit.phase else {
                continue;
            };
            let projector = &attached.rig.projectors[beam];
            let emitter = transform
                .transform_point(projector.position + projector.facing * projector.radius * 0.6);
            let across = transform.rotation * Vec3::X * 1.6;
            let colour = Color::srgb(0.35, 0.85, 1.0);
            gizmos.line(emitter, unit.position, colour);
            gizmos.line(emitter, unit.position + across, colour.with_alpha(0.4));
            gizmos.line(emitter, unit.position - across, colour.with_alpha(0.4));
        }
    }
}

/// Gas puffs of drifting and docking containers.
pub(crate) fn emit_container_puffs(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<PuffAssets>>,
    sector: Option<Res<TestSector>>,
    ships: Fetching,
    models: Query<(Entity, &CargoContainer)>,
    mut since: Local<(f32, u32)>,
) {
    let Some(assets) = assets else {
        return;
    };
    since.0 += time.delta_secs();
    if since.0 < PUFF_INTERVAL {
        return;
    }
    *since = (0.0, since.1 + 1);
    for (owner, _, attached, detached, viewer) in &ships {
        for unit in units_of(detached, viewer, sector.as_deref()) {
            let berth = attached.rig.berths[unit.berth];
            // Local direction from the ship to the container's station.
            let outward = if attached.rig.side {
                Vec3::X * berth.x.signum()
            } else {
                Vec3::NEG_Y
            };
            // Gas leaves against the wanted acceleration.
            let exhaust = match unit.phase {
                ContainerPhase::Drifting { elapsed, .. } if elapsed < 2.0 => -outward,
                ContainerPhase::Drifting { elapsed, .. } if elapsed > RELEASE_SECONDS - 3.0 => {
                    outward
                }
                ContainerPhase::Docking => outward,
                _ => continue,
            };
            let Some((model, _)) = models
                .iter()
                .find(|(_, c)| c.owner == owner && c.berth == unit.berth)
            else {
                continue;
            };
            let (reach, spread) = if attached.rig.volume < 50.0 {
                (2.2, 2.6)
            } else {
                (6.2, 9.0)
            };
            for z in [-spread, spread] {
                spawn_puff(
                    &mut commands,
                    &assets,
                    model,
                    exhaust * reach + Vec3::Z * z,
                    exhaust,
                    reach / 6.0,
                    since.1,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn viewer_ship() -> (World, Entity, Entity) {
        let mut world = World::new();
        world.init_resource::<Time>();
        let ship = world
            .spawn((
                CargoContainersAttached { rig: &SCOUT_RIG },
                Transform::default(),
            ))
            .id();
        let model = world
            .spawn((
                ChildOf(ship),
                CargoContainer {
                    berth: 0,
                    owner: ship,
                },
                Transform::from_translation(SCOUT_RIG.berths[0]),
                Visibility::Inherited,
            ))
            .id();
        (world, ship, model)
    }

    fn run(world: &mut World, seconds: u32) {
        for _ in 0..seconds * 20 {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(50));
            animate_viewer_containers(world);
        }
    }

    #[test]
    fn viewer_shows_release_fetch_and_docking() {
        let (mut world, ship, model) = viewer_ship();
        assert_eq!(viewer_label(&world, ship), "Container abdocken");
        viewer_toggle(&mut world, ship);
        run(&mut world, 11);
        assert!(world.get::<ChildOf>(model).is_none());
        assert!(world.get::<Transform>(model).unwrap().translation.y < -30.0);
        assert_eq!(viewer_label(&world, ship), "Container holen");

        viewer_toggle(&mut world, ship);
        run(&mut world, 20);
        assert_eq!(world.get::<ChildOf>(model).unwrap().parent(), ship);
        assert_eq!(
            world.get::<Transform>(model).unwrap().translation,
            SCOUT_RIG.berths[0]
        );
        assert_eq!(viewer_label(&world, ship), "Container abdocken");
    }

    #[test]
    fn every_built_ship_has_containers_with_released_assets() {
        for id in [
            "ship.m2.scout",
            "ship.concept.11.schuerfer",
            "ship.m2.hauler",
            "ship.concept.01.werft",
        ] {
            let (rig, models) = rig_and_models(id).expect("rig");
            assert_eq!(rig.berths.len(), models.len(), "{id}");
            for path in models {
                let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../assets/runtime")
                    .join(path);
                assert!(full.is_file(), "missing container asset {}", full.display());
            }
        }
    }
}
