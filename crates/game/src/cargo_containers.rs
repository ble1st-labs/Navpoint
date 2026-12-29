//! Darstellung der Außencontainer (design.md §4.11).  Jeder Container ist ein
//! eigenes Asset (§4.8).  Im Sektor hat jede Container-Entität der Simulation
//! ein eigenes Modell, gleich welches Schiff sie gerade trägt.  Der
//! Modellviewer zeigt die Container des gewählten Schiffs und bewegt sie mit
//! denselben Funktionen bei stehendem Schiff.  Schiffe ohne Container-Rig in
//! der Simulation bekommen Container in die Mulden ihres Layouts; abdocken und
//! holen sind dort reine Darstellung.

use std::collections::HashMap;

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    AMBOSS_RIG, ContainerPhase, ContainerRig, ContainerUnit, EscapePodEjected, FreightContainer,
    FreightLink, FreightSize, HAULER_RIG, LARGE_CONTAINER_VOLUME, LocalAabb, MINER_RIG, PlayerShip,
    RELEASE_SECONDS, SCOUT_RIG, STANDARD_RIG, ShipClassId, ShipPose, ShipState, Surroundings,
    TestSector, TractorHold, advance_containers, freight_rig, places, places_taken,
    queue_container_pickup, queue_container_toggle, release_unit, stations_in,
};

use crate::AppScreen;
use crate::fleet_assets::FleetShipLodState;
use crate::lod::{LARGE_PART_RADIUS, SMALL_PART_RADIUS, attach_lods};
use crate::miner_asset::MinerRuntimeAttached;
use crate::model_catalog::CatalogModelRoot;
use crate::scout_asset::ScoutRuntimeAttached;
use crate::ship_layouts::{ContainerBerth, ViewerShip, layout, shown_asset_id};
use crate::thrusters::{PuffAssets, spawn_puff};

const LIGHT: &str = "m2_ships/cargo.container.m2.light.lod0.glb";
const RUST: &str = "m2_ships/cargo.container.m2.rust.lod0.glb";
const SMALL: &str = "m2_ships/cargo.container.v3.small.lod0.glb";

const PUFF_INTERVAL: f32 = 0.05;

/// The large models sit this far below the centre of their container
/// (`navpoint_simulation::tractor::LARGE_CONTAINER_SHAPE`).
const LARGE_MODEL_OFFSET: Vec3 = Vec3::new(0.0, -1.15, 0.0);
/// Seconds a berthed display container needs to leave or return.
const DRIFT_TIME: f32 = 3.0;
/// Free space between hull and a released display container.
const DRIFT_GAP: f32 = 8.0;

fn rig_and_models(asset_id: &str) -> Option<(&'static ContainerRig, &'static [&'static str])> {
    match asset_id {
        "ship.m2.scout" => Some((&SCOUT_RIG, &[SMALL])),
        "ship.concept.11.schuerfer" => Some((&MINER_RIG, &[SMALL, SMALL])),
        "ship.m2.standard" => Some((&STANDARD_RIG, &[SMALL, SMALL])),
        "ship.m2.hauler" => Some((&HAULER_RIG, &[RUST, LIGHT, RUST, LIGHT, RUST, LIGHT])),
        "ship.concept.01.werft" => Some((&AMBOSS_RIG, &[RUST, LIGHT, LIGHT, RUST])),
        _ => None,
    }
}

/// Distance rule of a container model, see [`crate::lod`].
pub(crate) fn container_radius(path: &str) -> f32 {
    if path == SMALL {
        SMALL_PART_RADIUS
    } else {
        LARGE_PART_RADIUS
    }
}

/// Marks a ship whose containers have been spawned.
#[derive(Component)]
pub(crate) struct CargoContainersAttached {
    pub(crate) rig: &'static ContainerRig,
}

/// Containers of a ship without a rig: `out` is what they should do, `time`
/// how far they are (`0..=DRIFT_TIME`).
#[derive(Component)]
pub(crate) struct BerthedContainers {
    berths: &'static [ContainerBerth],
    out: bool,
    time: f32,
}

/// Model, docked model position and way out of display container `index`.
fn berthed(berth: &ContainerBerth, index: usize) -> (&'static str, Vec3, Vec3) {
    let (path, home, size) = if berth.large {
        let path = if index.is_multiple_of(2) { RUST } else { LIGHT };
        let size = Vec3::new(11.6, 12.3, 24.0);
        (path, berth.centre + LARGE_MODEL_OFFSET, size)
    } else {
        (SMALL, berth.centre, Vec3::new(4.0, 3.6, 8.0))
    };
    let travel = berth.out * (size.dot(berth.out.abs()) + DRIFT_GAP);
    (path, home, travel)
}

/// One external container model of a ship that only exists for display.
#[derive(Component)]
pub(crate) struct CargoContainer {
    pub(crate) berth: usize,
    pub(crate) owner: Entity,
}

/// The model of one simulated container.
#[derive(Component)]
pub(crate) struct SimContainerModel(Entity);

/// What the model viewer has released from the shown ship.
#[derive(Component, Default)]
pub(crate) struct ViewerCargo {
    units: Vec<ContainerUnit>,
    recall: bool,
    /// Grips of the last frame.
    holds: Vec<TractorHold>,
}

impl ViewerCargo {
    /// The beams of the demo, like [`navpoint_simulation::TractorHolds`].
    pub(crate) fn holds(&self) -> &[TractorHold] {
        &self.holds
    }
}

type Unequipped<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static FleetShipLodState>,
        Option<&'static CatalogModelRoot>,
        Option<&'static ViewerShip>,
        Has<ScoutRuntimeAttached>,
        Has<MinerRuntimeAttached>,
        Has<EscapePodEjected>,
        Has<ShipState>,
    ),
    (Without<CargoContainersAttached>, Without<BerthedContainers>),
>;

/// Once a ship model is shown (sector, showroom, viewer), note its places; a
/// ship without simulation also gets its containers as part of the model.
pub(crate) fn attach_cargo_containers(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    ships: Unequipped,
) {
    let Some(server) = server else {
        return;
    };
    for (ship, fleet, catalog, viewer, scout, miner, ejected, simulated) in &ships {
        let Some(asset_id) = shown_asset_id(catalog, viewer, fleet)
            .or(scout.then_some("ship.m2.scout"))
            .or(miner.then_some("ship.concept.11.schuerfer"))
        else {
            continue;
        };
        // Where each model sits and which one it is.
        let models: Vec<(Vec3, &'static str)> =
            if let Some((rig, models)) = rig_and_models(asset_id) {
                commands
                    .entity(ship)
                    .insert(CargoContainersAttached { rig });
                let homes = rig.berths.iter().copied();
                homes.zip(models.iter().copied()).collect()
            } else {
                // A simulated ship gets its models from the simulation.
                let Some(berths) = layout(asset_id)
                    .map(|layout| layout.containers)
                    .filter(|berths| !berths.is_empty() && !simulated)
                else {
                    continue;
                };
                commands.entity(ship).insert(BerthedContainers {
                    berths,
                    out: false,
                    time: 0.0,
                });
                berths
                    .iter()
                    .enumerate()
                    .map(|(index, berth)| {
                        let (path, home, _) = berthed(berth, index);
                        (home, path)
                    })
                    .collect()
            };
        if simulated {
            continue;
        }
        for (berth, (home, path)) in models.into_iter().enumerate() {
            let model = commands
                .spawn((
                    ChildOf(ship),
                    CargoContainer { berth, owner: ship },
                    Transform::from_translation(home),
                    if ejected {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    },
                ))
                .id();
            attach_lods(&mut commands, &server, model, path, container_radius(path));
        }
    }
}

/// Move the display containers of ships without a rig out of their berths and
/// back.
pub(crate) fn animate_berthed_containers(
    time: Res<Time>,
    mut ships: Query<&mut BerthedContainers>,
    mut models: Query<(&CargoContainer, &mut Transform)>,
) {
    for mut ship in &mut ships {
        let step = if ship.out { 1.0 } else { -1.0 } * time.delta_secs();
        let next = (ship.time + step).clamp(0.0, DRIFT_TIME);
        if next != ship.time {
            ship.time = next;
        }
    }
    for (container, mut transform) in &mut models {
        let Ok(ship) = ships.get(container.owner) else {
            continue;
        };
        let Some(berth) = ship.berths.get(container.berth) else {
            continue;
        };
        let (_, home, travel) = berthed(berth, container.berth);
        let t = ship.time / DRIFT_TIME;
        let position = home + travel * (t * t * (3.0 - 2.0 * t));
        if transform.translation != position {
            transform.translation = position;
        }
    }
}

/// Whether the viewer shows external containers on `ship`.
pub(crate) fn has_containers(world: &World, ship: Entity) -> bool {
    world.get::<CargoContainersAttached>(ship).is_some()
        || world.get::<BerthedContainers>(ship).is_some()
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

/// Remove floating viewer models whose ship is gone.
pub(crate) fn remove_orphan_models(world: &mut World) {
    let orphans = world
        .query_filtered::<(Entity, &CargoContainer), Without<ChildOf>>()
        .iter(world)
        .filter(|(_, container)| !has_containers(world, container.owner))
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in orphans {
        world.despawn(entity);
    }
}

fn model_path(size: FreightSize, id: u32) -> &'static str {
    match size {
        FreightSize::Small => SMALL,
        FreightSize::Large if id.is_multiple_of(2) => LIGHT,
        FreightSize::Large => RUST,
    }
}

/// Keep one model per simulated container: clamped ones ride the ship model,
/// the others are where the simulation has them.
pub(crate) fn sync_sim_containers(world: &mut World) {
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    let containers = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .map(|(entity, container)| (entity, container.clone()))
        .collect::<Vec<_>>();
    let mut models = world
        .query::<(Entity, &SimContainerModel)>()
        .iter(world)
        .map(|(model, of)| (of.0, model))
        .collect::<HashMap<_, _>>();
    let server = world.get_resource::<AssetServer>().cloned();
    let stations = sector.map_or_else(Vec::new, |sector| stations_in(world, sector));
    for (entity, container) in containers {
        let model = models.remove(&entity).unwrap_or_else(|| {
            let model = world
                .spawn((
                    SimContainerModel(entity),
                    Transform::from_translation(container.unit.position),
                    Visibility::Hidden,
                ))
                .id();
            if let Some(server) = &server {
                let path = model_path(container.size, container.id);
                attach_lods(
                    &mut world.commands(),
                    server,
                    model,
                    path,
                    container_radius(path),
                );
                world.flush();
            }
            model
        });
        let ship = container.link.ship().and_then(|ship| {
            let class = world.get::<ShipState>(ship)?.class.id;
            Some((*world.get::<Transform>(ship)?, class))
        });
        let mut transform = world.get::<Transform>(model).copied().unwrap_or_default();
        match (container.link, ship) {
            (FreightLink::Mounted(_), Some((ship, class))) => {
                let rig = freight_rig(class, container.size);
                if let Some(&home) = rig.berths.get(container.unit.berth) {
                    transform.translation = ship.transform_point(home);
                    transform.rotation = ship.rotation;
                }
            }
            (FreightLink::Fetching(_), Some((ship, _))) => {
                transform.translation = container.unit.position;
                transform.rotation = ship.rotation;
            }
            // A free container keeps the attitude it was left with; a
            // terminal's sits square in the station.
            (link, _) => {
                transform.translation = container.unit.position;
                if let Some(slot) = link.slot()
                    && let Some(station) = stations
                        .iter()
                        .filter(|station| station.kind == slot.station)
                        .min_by(|a, b| {
                            let near = |p: Vec3| p.distance_squared(container.unit.position);
                            near(a.position).total_cmp(&near(b.position))
                        })
                {
                    transform.rotation = station.rotation();
                }
            }
        }
        let visibility = if in_sector && sector == Some(container.sector) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        world.entity_mut(model).insert((transform, visibility));
    }
    for model in models.into_values() {
        world.despawn(model);
    }
}

/// Viewer button: release all containers, then start or stop fetching them.
pub(crate) fn viewer_toggle(world: &mut World, ship: Entity) {
    if let Some(mut berthed) = world.get_mut::<BerthedContainers>(ship) {
        berthed.out = !berthed.out;
        return;
    }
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
                holds: Vec::new(),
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
    if let Some(berthed) = world.get::<BerthedContainers>(ship) {
        return action_label(berthed.out.then_some(false));
    }
    action_label(
        world
            .get::<ViewerCargo>(ship)
            .filter(|cargo| !cargo.units.is_empty())
            .map(|cargo| cargo.recall),
    )
}

/// Label state of the player's containers for [`action_label`].
pub(crate) fn action_state<'a>(
    player: Entity,
    containers: impl Iterator<Item = &'a FreightContainer>,
) -> Option<bool> {
    let mut held = false;
    for container in containers {
        match container.link {
            FreightLink::Fetching(ship) if ship == player => return Some(true),
            // Waiting for a terminal can be called off like fetching.
            FreightLink::HandingOut { to: Some(ship), .. } if ship == player => {
                return Some(true);
            }
            FreightLink::Mounted(ship) if ship == player => held = true,
            _ => {}
        }
    }
    (!held).then_some(false)
}

/// Whether fetching more makes sense: some are held and places are left.
pub(crate) fn can_pick_up<'a>(
    player: Entity,
    class: ShipClassId,
    containers: impl Iterator<Item = &'a FreightContainer>,
) -> bool {
    let mut used = 0;
    for container in containers {
        match container.link {
            FreightLink::Fetching(ship) if ship == player => return false,
            FreightLink::HandingOut { to: Some(ship), .. } if ship == player => return false,
            FreightLink::Mounted(ship) if ship == player => {
                used += places_taken(class, container.size);
            }
            _ => {}
        }
    }
    used > 0 && used < places(class)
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
        let shape = if rig.volume < LARGE_CONTAINER_VOLUME {
            FreightSize::Small.shape()
        } else {
            FreightSize::Large.shape()
        };
        // The containers still aboard are in the way of the beams.
        let carried = rig
            .berths
            .iter()
            .enumerate()
            .filter(|(berth, _)| cargo.units.iter().all(|unit| unit.berth != *berth))
            .map(|(_, &home)| {
                let centre = home + shape.offset;
                LocalAabb::new(centre - shape.half, centre + shape.half)
            })
            .collect::<Vec<_>>();
        let around = Surroundings {
            carried: &carried,
            obstacles: &[],
        };
        let shapes = vec![shape; cargo.units.len()];
        let towing = advance_containers(
            rig,
            &pose,
            &mut cargo.units,
            &shapes,
            &around,
            recall,
            delta,
        );
        cargo.holds = towing
            .grips
            .iter()
            .map(|(_, grip)| {
                TractorHold::new(
                    ship,
                    ship,
                    grip,
                    |index| rig.projectors[index].position,
                    |local| pose.world(local),
                )
            })
            .collect();
        let units = cargo.units.clone();
        place(world, ship, &units, true);
    }
}

/// `C` releases, fetches or lets go of the player's containers; `K` fetches
/// further ones into empty places.
pub(crate) fn read_cargo_key(world: &mut World) {
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    let Some(keys) = world.get_resource::<ButtonInput<KeyCode>>() else {
        return;
    };
    let (toggle, pickup) = (
        keys.just_pressed(KeyCode::KeyC),
        keys.just_pressed(KeyCode::KeyK),
    );
    if toggle && in_sector {
        toggle_player_containers(world);
    }
    if pickup && in_sector {
        pick_up_player_containers(world);
    }
}

fn players(world: &mut World) -> Vec<Entity> {
    world
        .query_filtered::<Entity, (With<PlayerShip>, Without<EscapePodEjected>)>()
        .iter(world)
        .collect()
}

pub(crate) fn toggle_player_containers(world: &mut World) {
    for player in players(world) {
        queue_container_toggle(world, player);
    }
}

pub(crate) fn pick_up_player_containers(world: &mut World) {
    for player in players(world) {
        queue_container_pickup(world, player);
    }
}

/// Ships with places, and what the viewer has released from them.
type Carriers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static CargoContainersAttached,
        Option<&'static ViewerCargo>,
    ),
>;

/// Direction of the gas, leaving against the wanted acceleration.
fn exhaust(phase: ContainerPhase, outward: Vec3) -> Option<Vec3> {
    match phase {
        ContainerPhase::Drifting { elapsed, .. } if elapsed < 2.0 => Some(-outward),
        ContainerPhase::Drifting { elapsed, .. } if elapsed > RELEASE_SECONDS - 3.0 => {
            Some(outward)
        }
        ContainerPhase::Docking => Some(outward),
        _ => None,
    }
}

/// Local direction from the ship to a place on it.
fn berth_outward(rig: &ContainerRig, berth: usize) -> Vec3 {
    if rig.side {
        rig.berths
            .get(berth)
            .map_or(Vec3::X, |home| Vec3::X * home.x.signum())
    } else {
        Vec3::NEG_Y
    }
}

fn container_puffs(
    commands: &mut Commands,
    assets: &PuffAssets,
    model: Entity,
    exhaust: Vec3,
    small: bool,
    count: u32,
) {
    let (reach, spread) = if small { (2.2, 2.6) } else { (6.2, 9.0) };
    for z in [-spread, spread] {
        spawn_puff(
            commands,
            assets,
            model,
            exhaust * reach + Vec3::Z * z,
            exhaust,
            reach / 6.0,
            count,
        );
    }
}

/// Gas puffs of drifting and docking containers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_container_puffs(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<PuffAssets>>,
    sector: Option<Res<TestSector>>,
    ships: Carriers,
    models: Query<(Entity, &CargoContainer)>,
    containers: Query<&FreightContainer>,
    sim_models: Query<(Entity, &SimContainerModel, &Transform)>,
    states: Query<&ShipState>,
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
    for (owner, _, attached, viewer) in &ships {
        for unit in viewer.into_iter().flat_map(|cargo| &cargo.units) {
            let outward = berth_outward(attached.rig, unit.berth);
            let Some(exhaust) = exhaust(unit.phase, outward) else {
                continue;
            };
            if let Some((model, _)) = models
                .iter()
                .find(|(_, c)| c.owner == owner && c.berth == unit.berth)
            {
                let small = attached.rig.volume < 50.0;
                container_puffs(&mut commands, &assets, model, exhaust, small, since.1);
            }
        }
    }
    for (model, of, transform) in &sim_models {
        let Ok(container) = containers.get(of.0) else {
            continue;
        };
        if sector.as_ref().is_none_or(|s| s.id != container.sector) {
            continue;
        }
        let unit = &container.unit;
        let carrier = container.link.ship().and_then(|ship| states.get(ship).ok());
        let outward = match (unit.phase, carrier) {
            (ContainerPhase::Drifting { velocity, .. }, _) => {
                (transform.rotation.inverse() * velocity).normalize_or_zero()
            }
            (ContainerPhase::Docking, Some(state)) => {
                berth_outward(freight_rig(state.class.id, container.size), unit.berth)
            }
            _ => continue,
        };
        if let Some(exhaust) = exhaust(unit.phase, outward) {
            let small = container.size == FreightSize::Small;
            container_puffs(&mut commands, &assets, model, exhaust, small, since.1);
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
    fn viewer_fetches_every_container_back_with_four_beams_each() {
        for id in [
            "ship.m2.scout",
            "ship.concept.11.schuerfer",
            "ship.m2.hauler",
            "ship.concept.01.werft",
            "ship.m2.standard",
        ] {
            let (rig, _) = rig_and_models(id).expect("rig");
            let mut world = World::new();
            world.init_resource::<Time>();
            let ship = world
                .spawn((CargoContainersAttached { rig }, Transform::default()))
                .id();
            viewer_toggle(&mut world, ship);
            run(&mut world, 11);
            viewer_toggle(&mut world, ship);
            let mut most = 0;
            for _ in 0..180 * 20 {
                world
                    .resource_mut::<Time>()
                    .advance_by(Duration::from_millis(50));
                animate_viewer_containers(&mut world);
                let cargo = world.get::<ViewerCargo>(ship).unwrap();
                most = most.max(cargo.holds().len());
                for hold in cargo.holds() {
                    for beam in hold.beams {
                        assert!(rig.projectors[beam.emitter].position.distance(beam.from) < 0.01);
                    }
                }
            }
            assert!(
                world.get::<ViewerCargo>(ship).unwrap().units.is_empty(),
                "{id}: containers left outside"
            );
            assert_eq!(most, rig.holds.min(rig.berths.len()), "{id}");
        }
    }

    #[test]
    fn every_simulated_container_has_a_model_that_follows_it() {
        let mut world = World::new();
        navpoint_simulation::spawn_game_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        let at = Vec3::new(5.0, 6.0, 7.0);
        world
            .entity_mut(player)
            .insert(Transform::from_translation(at));
        sync_sim_containers(&mut world);
        let count = world.query::<&FreightContainer>().iter(&world).count();
        let models = world
            .query::<(&SimContainerModel, &Transform)>()
            .iter(&world)
            .map(|(of, transform)| (of.0, transform.translation))
            .collect::<HashMap<_, _>>();
        assert_eq!(models.len(), count);
        for (entity, container) in world.query::<(Entity, &FreightContainer)>().iter(&world) {
            if container.link == FreightLink::Mounted(player) {
                assert_eq!(models[&entity], at + SCOUT_RIG.berths[0]);
            }
        }
        let gone = *models.keys().next().unwrap();
        world.despawn(gone);
        sync_sim_containers(&mut world);
        assert_eq!(
            world.query::<&SimContainerModel>().iter(&world).count(),
            count - 1
        );
    }

    #[test]
    fn display_containers_leave_their_berths_and_return() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let berths = layout("ship.concept.07.karawane").unwrap().containers;
        let ship = world
            .spawn(BerthedContainers {
                berths,
                out: false,
                time: 0.0,
            })
            .id();
        let (_, home, travel) = berthed(&berths[0], 0);
        let model = world
            .spawn((
                CargoContainer {
                    berth: 0,
                    owner: ship,
                },
                Transform::from_translation(home),
            ))
            .id();
        let animate = world.register_system(animate_berthed_containers);
        let run = |world: &mut World| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(DRIFT_TIME));
            world.run_system(animate).unwrap();
            world.get::<Transform>(model).unwrap().translation
        };
        assert_eq!(viewer_label(&world, ship), "Container abdocken");
        viewer_toggle(&mut world, ship);
        assert_eq!(run(&mut world), home + travel);
        assert_eq!(viewer_label(&world, ship), "Container holen");
        viewer_toggle(&mut world, ship);
        assert_eq!(run(&mut world), home);
    }

    #[test]
    fn every_built_ship_has_containers_with_released_assets() {
        for id in [
            "ship.m2.scout",
            "ship.concept.11.schuerfer",
            "ship.m2.hauler",
            "ship.concept.01.werft",
            "ship.m2.standard",
        ] {
            let (rig, models) = rig_and_models(id).expect("rig");
            assert_eq!(rig.berths.len(), models.len(), "{id}");
            for path in models {
                for level in 0..3 {
                    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../assets/runtime")
                        .join(path.replace(".lod0.", &format!(".lod{level}.")));
                    assert!(full.is_file(), "missing container asset {}", full.display());
                }
            }
        }
    }
}
