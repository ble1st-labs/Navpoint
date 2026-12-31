//! Darstellung der Außencontainer (design.md §4.11).  Jeder Container ist ein
//! eigenes Asset (§4.8).  Im Sektor hat jede Container-Entität der Simulation
//! ein eigenes Modell, gleich welches Schiff sie gerade trägt.  Der
//! Modellviewer zeigt die Container des gewählten Schiffs und bewegt sie mit
//! denselben Funktionen bei stehendem Schiff.  Schiffe ohne Container-Rig in
//! der Simulation bekommen Container in die Mulden ihres Layouts; abdocken und
//! holen sind dort reine Darstellung: Die Emitter halten den Container, wo der
//! Rumpf den Blick darauf freigibt, sonst schieben seine eigenen Düsen.

use std::collections::HashMap;

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    AMBOSS_RIG, ContainerPhase, ContainerRig, ContainerUnit, EscapePodEjected, FreightContainer,
    FreightLink, FreightSize, Grip, GripBeam, HAULER_RIG, LARGE_CONTAINER_VOLUME, LocalAabb,
    MINER_RIG, PlayerShip, Projector, RELEASE_SECONDS, SCOUT_RIG, STANDARD_RIG, ShipClassId,
    ShipPose, ShipState, Surroundings, TestSector, TractorHold, advance_containers, container_rig,
    freight_rig, places, places_taken, queue_container_pickup, queue_container_toggle,
    release_unit, stations_in,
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
const DRIFT_TIME: f32 = 5.0;
/// Free space between hull and a released display container.
/// The same value is in `export_ship_layouts.py`, which computes the grips.
const DRIFT_GAP: f32 = 8.0;
/// Grip points sit this far from the middle of a face towards its edges, as in
/// `navpoint_simulation::four_point_grip`.
const GRIP_INSET: f32 = 0.8;
/// Near the berth and at the far end of its way a display container fires its
/// jets; in between it coasts.
const JET_SHARE: f32 = 0.35;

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
    projectors: &'static [Projector],
    out: bool,
    time: f32,
    /// Grips of the last frame.
    holds: Vec<TractorHold>,
}

impl BerthedContainers {
    fn new(berths: &'static [ContainerBerth], projectors: &'static [Projector]) -> Self {
        Self {
            berths,
            projectors,
            out: false,
            time: 0.0,
            holds: Vec::new(),
        }
    }

    pub(crate) fn projectors(&self) -> &'static [Projector] {
        self.projectors
    }

    /// The beams of the demo, like [`navpoint_simulation::TractorHolds`].
    pub(crate) fn holds(&self) -> &[TractorHold] {
        &self.holds
    }

    /// Covered share of the way out.
    fn progress(&self) -> f32 {
        let t = (self.time / DRIFT_TIME).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn moving(&self) -> bool {
        self.time > 0.0 && self.time < DRIFT_TIME
    }

    /// Direction of the gas of the container in `berth`, in the ship's frame.
    fn exhaust(&self, berth: usize) -> Option<Vec3> {
        let out = self.berths.get(berth)?.out;
        match self.progress() {
            _ if !self.moving() => None,
            progress if progress < JET_SHARE => Some(-out),
            progress if progress > 1.0 - JET_SHARE => Some(out),
            _ => None,
        }
    }
}

fn freight_size(berth: &ContainerBerth) -> FreightSize {
    if berth.large {
        FreightSize::Large
    } else {
        FreightSize::Small
    }
}

/// Model, docked model position and way out of display container `index`.
fn berthed(berth: &ContainerBerth, index: usize) -> (&'static str, Vec3, Vec3) {
    let (path, home) = if berth.large {
        let path = if index.is_multiple_of(2) { RUST } else { LIGHT };
        (path, berth.centre + LARGE_MODEL_OFFSET)
    } else {
        (SMALL, berth.centre)
    };
    let size = 2.0 * freight_size(berth).shape().half;
    let travel = berth.out * (size.dot(berth.out.abs()) + DRIFT_GAP);
    (path, home, travel)
}

/// The grip on the container of `berth` after `progress` of its way, in ship
/// coordinates.
fn berth_grip(berth: &ContainerBerth, index: usize, progress: f32) -> Option<Grip> {
    let last = berth.grips.len().checked_sub(1)?;
    let grip = berth.grips[(progress.clamp(0.0, 1.0) * last as f32).round() as usize]?;
    let (_, _, travel) = berthed(berth, index);
    let centre = berth.centre + travel * progress;
    let half = freight_size(berth).shape().half;
    let axis = grip.normal.abs().max_position();
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    Some(core::array::from_fn(|i| {
        let (a, b) = corners[i];
        let mut local = Vec3::ZERO;
        local[axis] = grip.normal[axis] * half[axis];
        local[u] = a * GRIP_INSET * half[u];
        local[v] = b * GRIP_INSET * half[v];
        GripBeam {
            emitter: grip.emitters[i],
            point: centre + local,
        }
    }))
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
        Option<&'static ShipState>,
    ),
    (
        Without<CargoContainersAttached>,
        Without<BerthedContainers>,
        // A new ship in a yard has none yet.
        Without<crate::yard_view::YardShip>,
        Without<crate::construction_view::SiteSource>,
    ),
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
            } else if let Some(state) = simulated {
                // A simulated ship gets its models from the simulation, but
                // still shows where its beams come from.
                let rig = container_rig(state.class.id);
                commands
                    .entity(ship)
                    .insert(CargoContainersAttached { rig });
                continue;
            } else {
                let Some(shown) = layout(asset_id).filter(|layout| !layout.containers.is_empty())
                else {
                    continue;
                };
                let berths = shown.containers;
                commands
                    .entity(ship)
                    .insert(BerthedContainers::new(berths, shown.projectors));
                berths
                    .iter()
                    .enumerate()
                    .map(|(index, berth)| {
                        let (path, home, _) = berthed(berth, index);
                        (home, path)
                    })
                    .collect()
            };
        if simulated.is_some() {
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
/// back.  As with a rig, they leave on their own jets; only the way back is
/// held by the ship's projectors.
pub(crate) fn animate_berthed_containers(
    time: Res<Time>,
    mut ships: Query<(Entity, Option<&Transform>, &mut BerthedContainers), Without<CargoContainer>>,
    mut models: Query<(&CargoContainer, &mut Transform)>,
) {
    for (entity, place, mut ship) in &mut ships {
        let step = if ship.out { 1.0 } else { -1.0 } * time.delta_secs();
        let next = (ship.time + step).clamp(0.0, DRIFT_TIME);
        if next != ship.time {
            ship.time = next;
        }
        let place = place.copied().unwrap_or_default();
        let holds = if ship.moving() && !ship.out {
            let progress = ship.progress();
            ship.berths
                .iter()
                .enumerate()
                .filter_map(|(index, berth)| berth_grip(berth, index, progress))
                .map(|grip| {
                    TractorHold::new(
                        entity,
                        entity,
                        &grip,
                        |emitter| ship.projectors[emitter].position,
                        |local| place.transform_point(local),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        if ship.holds != holds {
            ship.holds = holds;
        }
    }
    for (container, mut transform) in &mut models {
        let Ok((.., ship)) = ships.get(container.owner) else {
            continue;
        };
        let Some(berth) = ship.berths.get(container.berth) else {
            continue;
        };
        let (_, home, travel) = berthed(berth, container.berth);
        let position = home + travel * ship.progress();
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

/// Place and direction of the four jets of a container, in the frame of its
/// model: at the ends of two opposite flanks, near the edge `outward` from the
/// ship and angled away from the flank, so that neither the container itself nor
/// the berth around it swallows the gas.
fn jets(size: FreightSize, outward: Vec3, exhaust: Vec3) -> [(Vec3, Vec3); 4] {
    let shape = size.shape();
    // The large models have their origin below the centre of the box.
    let centre = shape.offset + outward * shape.half.dot(outward.abs()) * 0.85;
    let side = exhaust.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
    let flank = side * (shape.half.dot(side.abs()) + 0.4);
    let end = Vec3::Z * shape.half.z * 0.75;
    [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(a, b)| {
        let nozzle = centre + flank * a + end * b;
        (nozzle, (exhaust + side * a * 0.6).normalize())
    })
}

fn container_puffs(
    commands: &mut Commands,
    assets: &PuffAssets,
    model: Entity,
    (outward, exhaust): (Vec3, Vec3),
    size: FreightSize,
    count: u32,
) {
    let puff = match size {
        FreightSize::Small => 0.4,
        FreightSize::Large => 1.2,
    };
    for (nozzle, direction) in jets(size, outward, exhaust) {
        spawn_puff(commands, assets, model, nozzle, direction, puff, count);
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
    display: Query<&BerthedContainers>,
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
                let size = if attached.rig.volume < LARGE_CONTAINER_VOLUME {
                    FreightSize::Small
                } else {
                    FreightSize::Large
                };
                let gas = (outward, exhaust);
                container_puffs(&mut commands, &assets, model, gas, size, since.1);
            }
        }
    }
    for (model, container) in &models {
        let Ok(ship) = display.get(container.owner) else {
            continue;
        };
        if let Some(exhaust) = ship.exhaust(container.berth) {
            let berth = &ship.berths[container.berth];
            let gas = (berth.out, exhaust);
            let size = freight_size(berth);
            container_puffs(&mut commands, &assets, model, gas, size, since.1);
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
            container_puffs(
                &mut commands,
                &assets,
                model,
                (outward, exhaust),
                container.size,
                since.1,
            );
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
        let shown = layout("ship.concept.07.karawane").unwrap();
        let berths = shown.containers;
        let ship = world
            .spawn(BerthedContainers::new(berths, shown.projectors))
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
    fn projectors_hold_display_containers_only_on_their_way_back() {
        let mut ships = 0;
        for shown in crate::ship_layouts::SHIP_LAYOUTS {
            assert!(!shown.projectors.is_empty(), "{}", shown.asset_id);
            if rig_and_models(shown.asset_id).is_some() {
                continue;
            }
            ships += 1;
            for (index, berth) in shown.containers.iter().enumerate() {
                assert!(
                    (0..=10).any(|step| berth_grip(berth, index, step as f32 / 10.0).is_some()),
                    "{} berth {index} is never held",
                    shown.asset_id
                );
                for grip in berth.grips.iter().flatten() {
                    for emitter in grip.emitters {
                        assert!(emitter < shown.projectors.len(), "{}", shown.asset_id);
                    }
                }
            }
            let mut world = World::new();
            world.init_resource::<Time>();
            let ship = world
                .spawn((
                    BerthedContainers::new(shown.containers, shown.projectors),
                    Transform::default(),
                ))
                .id();
            let animate = world.register_system(animate_berthed_containers);
            for fetching in [false, true] {
                viewer_toggle(&mut world, ship);
                let mut held = 0;
                for _ in 0..12 {
                    world
                        .resource_mut::<Time>()
                        .advance_by(Duration::from_millis(500));
                    world.run_system(animate).unwrap();
                    let containers = world.get::<BerthedContainers>(ship).unwrap();
                    held = held.max(containers.holds().len());
                    for hold in containers.holds() {
                        for beam in hold.beams {
                            let from = shown.projectors[beam.emitter].position;
                            assert!(beam.from.distance(from) < 0.01);
                        }
                    }
                }
                let expected = if fetching { shown.containers.len() } else { 0 };
                assert_eq!(held, expected, "{}", shown.asset_id);
                let containers = world.get::<BerthedContainers>(ship).unwrap();
                assert!(containers.holds().is_empty(), "beams off at rest");
            }
        }
        assert_eq!(ships, 21);
    }

    #[test]
    fn container_jets_sit_outside_the_box_and_blow_away_from_it() {
        for size in [FreightSize::Small, FreightSize::Large] {
            let shape = size.shape();
            for outward in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
                for exhaust in [outward, -outward] {
                    for (nozzle, direction) in jets(size, outward, exhaust) {
                        let local = nozzle - shape.offset;
                        assert!(local.abs().cmpgt(shape.half).any(), "hidden at {nozzle}");
                        assert!(local.dot(outward) > 0.5 * shape.half.dot(outward.abs()));
                        assert!(direction.dot(exhaust) > 0.5);
                        assert!(direction.dot(local - local.project_onto(exhaust)) > 0.0);
                    }
                }
            }
        }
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
