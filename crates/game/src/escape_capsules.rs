//! Rettungskapseln als eigene Assets (design.md §4.7).  Bei den kleinen
//! Schiffen ist das Cockpit die Kapsel; größere tragen separate Kapseln.  Nach einem
//! Ausstoß in der Simulation bleibt der Rumpf als reines Darstellungs-Wrack
//! stehen.  Im Modellviewer lösen Knöpfe den Auswurf ohne Simulation aus.

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::EscapePodEjected;

use crate::cargo_containers::CargoContainer;
use crate::drones::DroneStation;
use crate::fleet_assets::FleetShipLodState;
use crate::hangar::HangarDoor;
use crate::lod::{SMALL_PART_RADIUS, attach_lods};
use crate::miner_asset::MinerRuntimeAttached;
use crate::model_catalog::{CatalogModelRoot, GeometryParameters, catalog_entries};
use crate::models::CapsuleVisual;
use crate::projectors::ProjectorFixture;
use crate::scout_asset::ScoutRuntimeAttached;
use crate::ship_layouts::{Cockpit, ViewerShip, layout, shown_asset_id};
use crate::thrusters::{Thrusting, drift_progress};

const COCKPIT: &str = "scout_capsule/utility.escape_capsule.scout.lod0.glb";
const MEDIUM: &str = "escape_capsules/utility.escape_capsule.medium.lod0.glb";
const LARGE: &str = "escape_capsules/utility.escape_capsule.large.lod0.glb";

/// How far a capsule leaves its bay in the viewer; small enough to stay framed.
const COCKPIT_TRAVEL: f32 = 10.0;
const CAPSULE_TRAVEL: f32 = 18.0;

/// One capsule in ship-local coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CapsuleSlot {
    pub(crate) path: &'static str,
    pub(crate) anchor: Vec3,
    /// Roll around the ship axis for capsules that lie against a side wall.
    pub(crate) roll: f32,
    pub(crate) direction: Vec3,
    /// The ship's cockpit, not a capsule in a berth.
    cockpit: bool,
    /// Separation and brake jets relative to the anchor, and their puff size.
    nozzles: [Vec3; 2],
    brakes: [Vec3; 2],
    size: f32,
}

/// The Lotse's cockpit or a medium or large capsule; the jets mirror the
/// builder functions.
fn slot(path: &'static str, anchor: Vec3, roll: f32, direction: Vec3) -> CapsuleSlot {
    let pair = |x: f32, y: f32, z: f32| [Vec3::new(-x, y, z), Vec3::new(x, y, z)];
    let along = |y: f32, z: f32| [Vec3::new(0.0, y, -z), Vec3::new(0.0, y, z)];
    let (nozzles, brakes, size) = match path {
        COCKPIT => (pair(0.5, -1.45, 1.5), pair(1.1, 0.75, 0.3), 0.35),
        MEDIUM => (along(-1.05, 1.6), pair(1.02, 0.98, 1.58), 0.55),
        _ => (along(-1.5, 2.45), pair(1.55, 1.43, 2.45), 0.8),
    };
    CapsuleSlot {
        path,
        anchor,
        roll,
        direction,
        cockpit: path == COCKPIT,
        nozzles,
        brakes,
        size,
    }
}

fn cockpit_slot(cockpit: &Cockpit) -> CapsuleSlot {
    CapsuleSlot {
        path: cockpit.model,
        anchor: cockpit.anchor,
        roll: 0.0,
        direction: Vec3::Y,
        cockpit: true,
        nozzles: cockpit.nozzles,
        brakes: cockpit.brakes,
        size: cockpit.size,
    }
}

/// Capsules of a ship: its cockpit, else the capsule berths of its
/// layout.  Unbuilt catalog ships get dorsal placeholders sized by length.
pub(crate) fn capsule_slots(asset_id: &str) -> Vec<CapsuleSlot> {
    if asset_id == "ship.m2.scout" {
        return vec![slot(COCKPIT, Vec3::new(0.0, 1.2, -3.3), 0.0, Vec3::Y)];
    }
    let Some(ship) = layout(asset_id) else {
        return placeholder_slots(asset_id);
    };
    if let Some(cockpit) = &ship.cockpit {
        return vec![cockpit_slot(cockpit)];
    }
    ship.capsules
        .iter()
        .map(|berth| {
            let path = if berth.large { LARGE } else { MEDIUM };
            // A belly capsule hangs upside down, its thrusters towards the ship.
            let roll = if berth.out.y < 0.0 {
                core::f32::consts::PI
            } else {
                0.0
            };
            slot(path, berth.centre, roll, berth.out)
        })
        .collect()
}

/// What the eject button of the viewer is about.
pub(crate) fn capsule_noun(asset_id: &str) -> Option<&'static str> {
    match capsule_slots(asset_id).as_slice() {
        [] => None,
        [only] if only.cockpit => Some("Cockpit"),
        [_] => Some("Kapsel"),
        _ => Some("Kapseln"),
    }
}

fn placeholder_slots(asset_id: &str) -> Vec<CapsuleSlot> {
    let Some(GeometryParameters::Ship(ship)) = catalog_entries()
        .iter()
        .find(|entry| entry.id == asset_id)
        .map(|entry| entry.geometry)
    else {
        return Vec::new();
    };
    let (path, count) = match ship.length {
        length if length < 40.0 => (COCKPIT, 1),
        length if length < 80.0 => (MEDIUM, 1),
        length if length < 150.0 => (MEDIUM, 2),
        length if length < 200.0 => (LARGE, 2),
        length if length < 240.0 => (LARGE, 4),
        _ => (LARGE, 6),
    };
    (0..count)
        .map(|index| {
            let z = (index as f32 - (count - 1) as f32 * 0.5) * 12.0;
            slot(path, Vec3::new(0.0, 3.0, z), 0.0, Vec3::Y)
        })
        .collect()
}

/// Thruster exits under the capsule.
fn thrusting(capsule: &CapsuleSlot) -> Thrusting {
    let exhaust = Quat::from_rotation_z(-capsule.roll) * -capsule.direction;
    Thrusting::new(capsule.nozzles, capsule.brakes, exhaust, capsule.size)
}

/// Marks a ship whose capsules have been spawned.
#[derive(Component)]
pub(crate) struct ShipCapsules;

#[derive(Component)]
pub(crate) struct DetachableCapsule(CapsuleSlot);

/// Present while a capsule is on its way to `target` (ship-local).
#[derive(Component)]
pub(crate) struct Launched {
    target: Vec3,
    elapsed: f32,
}

impl Launched {
    fn to(target: Vec3) -> Self {
        Self {
            target,
            elapsed: 0.0,
        }
    }
}

fn viewer_target(capsule: &CapsuleSlot) -> Vec3 {
    let travel = if capsule.cockpit {
        COCKPIT_TRAVEL
    } else {
        CAPSULE_TRAVEL
    };
    capsule.anchor + capsule.direction * travel
}

/// In the sector the ship root *is* the pod and the camera follows it: a single
/// capsule settles onto the root, several stay close around it.
fn sector_target(capsule: &CapsuleSlot, count: usize) -> Vec3 {
    if count == 1 {
        Vec3::ZERO
    } else {
        // Close to the root, so that a tractor beam takes them along.
        capsule.direction * 3.0
    }
}

/// Hull left behind after an ejection.  Presentation only, not persisted.
#[derive(Component)]
pub(crate) struct Wreck {
    owner: Entity,
}

type ShipsWithoutCapsules<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static FleetShipLodState>,
        Option<&'static CatalogModelRoot>,
        Option<&'static ViewerShip>,
        Has<ScoutRuntimeAttached>,
        Has<MinerRuntimeAttached>,
    ),
    Without<ShipCapsules>,
>;

/// Spawn capsules for every presented ship (sector, showroom and viewer).
pub(crate) fn attach_escape_capsules(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    ships: ShipsWithoutCapsules,
) {
    let Some(server) = server else {
        return;
    };
    for (ship, fleet, catalog, viewer, scout, miner) in &ships {
        let Some(asset_id) = shown_asset_id(catalog, viewer, fleet)
            .or(scout.then_some("ship.m2.scout"))
            .or(miner.then_some("ship.concept.11.schuerfer"))
        else {
            continue;
        };
        let slots = capsule_slots(asset_id);
        if slots.is_empty() {
            continue;
        }
        commands.entity(ship).insert(ShipCapsules);
        for capsule in slots {
            let model = commands
                .spawn((
                    ChildOf(ship),
                    DetachableCapsule(capsule),
                    docked_transform(&capsule),
                    Visibility::Inherited,
                ))
                .id();
            attach_lods(
                &mut commands,
                &server,
                model,
                capsule.path,
                SMALL_PART_RADIUS,
            );
        }
    }
}

fn docked_transform(capsule: &CapsuleSlot) -> Transform {
    Transform::from_translation(capsule.anchor).with_rotation(Quat::from_rotation_z(capsule.roll))
}

fn capsules_of(world: &mut World, ship: Entity) -> Vec<(Entity, CapsuleSlot, bool)> {
    world
        .query::<(Entity, &ChildOf, &DetachableCapsule, Has<Launched>)>()
        .iter(world)
        .filter(|(_, child, ..)| child.parent() == ship)
        .map(|(entity, _, capsule, gone)| (entity, capsule.0, gone))
        .collect()
}

/// Viewer: eject every capsule of `ship`, or dock them again.
pub(crate) fn toggle_capsules(world: &mut World, ship: Entity) {
    for (entity, capsule, gone) in capsules_of(world, ship) {
        let mut entity = world.entity_mut(entity);
        if gone {
            entity.remove::<(Launched, Thrusting)>();
            entity.insert(docked_transform(&capsule));
        } else {
            entity.insert((Launched::to(viewer_target(&capsule)), thrusting(&capsule)));
        }
    }
}

pub(crate) fn is_launched(world: &mut World, ship: Entity) -> bool {
    capsules_of(world, ship).iter().any(|(.., gone)| *gone)
}

/// Sector: once the simulation ejected a ship, send its capsules out, leave the
/// hull (with its containers) behind and drop wrecks whose owner is gone.
pub(crate) fn launch_ejected_capsules(world: &mut World) {
    let stale = world
        .query::<(Entity, &Wreck)>()
        .iter(world)
        .filter(|(_, wreck)| world.get::<EscapePodEjected>(wreck.owner).is_none())
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for wreck in stale {
        world.despawn(wreck);
    }

    let ejected = world
        .query_filtered::<(Entity, &Transform), (With<ShipCapsules>, With<EscapePodEjected>)>()
        .iter(world)
        .map(|(entity, transform)| (entity, *transform))
        .collect::<Vec<_>>();
    for (ship, transform) in ejected {
        let capsules = capsules_of(world, ship);
        if capsules.iter().all(|(.., gone)| *gone) {
            continue;
        }
        let children = world
            .get::<Children>(ship)
            .map(|children| children.iter().collect::<Vec<_>>())
            .unwrap_or_default();
        let hull = children.iter().find_map(|&child| {
            if world.get::<DetachableCapsule>(child).is_some()
                || world.get::<CargoContainer>(child).is_some()
                || world.get::<HangarDoor>(child).is_some()
                || world.get::<ProjectorFixture>(child).is_some()
            {
                return None;
            }
            world.get::<WorldAssetRoot>(child).cloned()
        });
        let wreck = world
            .spawn((Wreck { owner: ship }, transform, Visibility::Visible))
            .id();
        if let Some(hull) = hull {
            world.spawn((
                ChildOf(wreck),
                hull,
                Transform::default(),
                Visibility::Inherited,
            ));
        }
        for child in children {
            if world.get::<CargoContainer>(child).is_some()
                || world.get::<HangarDoor>(child).is_some()
                || world.get::<ProjectorFixture>(child).is_some()
                || world.get::<DroneStation>(child).is_some()
            {
                world
                    .entity_mut(child)
                    .insert((ChildOf(wreck), Visibility::Inherited));
            } else if world.get::<CapsuleVisual>(child).is_some() {
                // The procedural stand-in gives way to the released capsule.
                world.entity_mut(child).insert(Visibility::Hidden);
            }
        }
        let count = capsules.len();
        for (entity, capsule, _) in capsules {
            world.entity_mut(entity).insert((
                Launched::to(sector_target(&capsule, count)),
                thrusting(&capsule),
                Visibility::Inherited,
            ));
        }
    }
}

pub(crate) fn animate_capsules(
    time: Res<Time>,
    mut capsules: Query<(&DetachableCapsule, &mut Transform, &mut Launched)>,
) {
    for (capsule, mut transform, mut state) in &mut capsules {
        state.elapsed += time.delta_secs();
        let path = state.target - capsule.0.anchor;
        transform.translation = capsule.0.anchor + path * drift_progress(state.elapsed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_catalog::ModelCategory;

    #[test]
    fn every_catalog_ship_has_capsules_with_released_assets() {
        for entry in catalog_entries() {
            let slots = capsule_slots(entry.id);
            assert_eq!(
                slots.is_empty(),
                entry.category != ModelCategory::Ship,
                "{}",
                entry.id
            );
            for capsule in slots {
                for level in 0..3 {
                    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../assets/runtime")
                        .join(capsule.path.replace(".lod0.", &format!(".lod{level}.")));
                    assert!(path.is_file(), "missing {}", path.display());
                }
            }
        }
    }

    #[test]
    fn every_v3_ship_has_capsules_in_its_berths() {
        for ship in crate::ship_layouts::SHIP_LAYOUTS {
            assert!(capsule_noun(ship.asset_id).is_some(), "{}", ship.asset_id);
        }
        assert_eq!(capsule_noun("ship.m2.scout"), Some("Cockpit"));
        for small in [
            "ship.m2.standard",
            "ship.concept.05.pfeil",
            "ship.concept.09.kurier",
            "ship.concept.21.glaskanne",
            "ship.concept.31.kleinschuerfer",
            "ship.concept.32.zubringer",
            "ship.concept.35.rettung",
            "ship.concept.37.patrouille",
        ] {
            assert_eq!(capsule_noun(small), Some("Cockpit"), "{small}");
        }
        assert_eq!(capsule_noun("ship.concept.36.schlepper"), Some("Kapsel"));
        assert_eq!(capsule_slots("ship.concept.25.kronentraeger").len(), 8);
    }

    #[test]
    fn ejection_leaves_a_wreck_and_removes_it_with_the_owner_state() {
        let mut world = World::new();
        let ship = world
            .spawn((ShipCapsules, EscapePodEjected, Transform::default()))
            .id();
        let capsule = capsule_slots("ship.m2.scout")[0];
        world.spawn((
            ChildOf(ship),
            DetachableCapsule(capsule),
            docked_transform(&capsule),
        ));

        launch_ejected_capsules(&mut world);
        launch_ejected_capsules(&mut world);
        assert!(is_launched(&mut world, ship));
        assert_eq!(world.query::<&Wreck>().iter(&world).count(), 1);

        world.entity_mut(ship).remove::<EscapePodEjected>();
        launch_ejected_capsules(&mut world);
        assert_eq!(world.query::<&Wreck>().iter(&world).count(), 0);
    }
}
