//! Kapselstrahl der Bergungsstation (design.md §4.15): Eine treibende
//! Rettungskapsel in der Nähe wird an vier Punkten gefasst und in die
//! Kapselbucht gezogen.  Die Bewegung hängt nur an den Positionen, es gibt
//! keinen eigenen Zustand.

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::containers::ContainerPhase;
use crate::definitions::LocalAabb;
use crate::docking::{DockKind, DockSite, Docks};
use crate::escape_pods::EscapePodDrift;
use crate::installation::stations_in;
use crate::salvage::{SALVAGE_POD_SHAPE, SalvagePod};
use crate::state::ShipState;
use crate::tractor::{ObjectShape, StationTow, pod_shape, tow_by_station};
use crate::{EscapePodEjected, Heading, NpcShip, Position, SectorRegistry, TestSector, Velocity};

/// Pods this close to the station centre are fetched.
pub const POD_BEAM_RANGE: f32 = 300.0;
const POD_BEAM_SPEED: f32 = 14.0;
/// Door index of the pod bay, after the doors of the four bays.
pub const POD_DOOR: usize = 4;
const DOOR_SECONDS: f32 = 2.0;
/// Opening of the pod bay in the front face, `(width, height)`, and its centre.
pub const POD_MOUTH: Vec3 = Vec3::new(0.0, -8.0, -106.0);
pub const POD_MOUTH_SIZE: (f32, f32) = (20.8, 16.0);
const APPROACH: Vec3 = Vec3::new(0.0, -8.0, -136.0);
/// Where stored pods rest, in station coordinates.
pub const POD_SLOTS: [Vec3; 4] = [
    Vec3::new(-5.2, -8.0, -68.0),
    Vec3::new(5.2, -8.0, -68.0),
    Vec3::new(-5.2, -8.0, -88.9),
    Vec3::new(5.2, -8.0, -88.9),
];

/// The closed leaves of the pod bay, in station coordinates.
const DOOR_BOX: LocalAabb = LocalAabb::new(
    Vec3::new(-10.4, -16.0, -106.4),
    Vec3::new(10.4, 0.0, -105.6),
);

#[derive(Clone, Copy)]
enum Pod {
    Ship(Entity),
    Salvaged(Entity),
}

/// Drifting pods that have come to rest, in a stable order.
fn loose_pods(world: &World, player: Entity) -> Vec<(Pod, Vec3)> {
    let settled = |ship: Entity| {
        world.get::<EscapePodEjected>(ship).is_some()
            && world
                .get::<EscapePodDrift>(ship)
                .is_none_or(|drift| drift.remaining_ticks == 0)
    };
    let mut ships = vec![player];
    if let Some(registry) = world.get_resource::<SectorRegistry>() {
        ships.extend(
            registry
                .npcs
                .iter()
                .copied()
                .filter(|npc| *npc != player && world.get::<NpcShip>(*npc).is_some()),
        );
    }
    let mut pods: Vec<(Pod, Vec3)> = ships
        .into_iter()
        .filter(|&ship| settled(ship))
        .filter_map(|ship| Some((Pod::Ship(ship), world.get::<Position>(ship)?.0)))
        .collect();
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    if let Some(pod) = world.get::<SalvagePod>(player)
        && Some(pod.sector) == sector
        && pod.mounted.is_none()
        && !pod.recall
        && pod.unit.phase == ContainerPhase::Floating
    {
        pods.push((Pod::Salvaged(player), pod.unit.position));
    }
    pods
}

/// Points to head for on the way into slot `slot`, the preferred one first, and
/// whether the doors must be open.
fn path(site: &DockSite, from: Vec3, slot: Vec3) -> (Vec<Vec3>, bool) {
    let local = site.local(from);
    let lined_up = local.x.abs() < 10.4 && (local.y - APPROACH.y).abs() < 6.5;
    if lined_up && local.z > APPROACH.z - 1.0 && local.z < -55.0 {
        return (vec![site.world(slot)], true);
    }
    let approach = site.world(APPROACH);
    // Around the hull: forward, or first below or above everything.
    let detours = [
        approach,
        site.world(Vec3::new(local.x, local.y, APPROACH.z)),
        site.world(Vec3::new(local.x, -100.0, APPROACH.z)),
        site.world(Vec3::new(local.x, -100.0, local.z)),
        site.world(Vec3::new(local.x, 130.0, local.z)),
    ];
    let mut goals = detours
        .into_iter()
        .filter(|&to| to.distance(from) > 0.5 && site.clear_line(from, to))
        .collect::<Vec<_>>();
    if goals.is_empty() {
        goals.push(approach);
    }
    (goals, false)
}

/// The box of a pod, with the attitude it keeps.
fn pod_box(world: &World, pod: Pod) -> (Entity, ObjectShape, Quat) {
    match pod {
        Pod::Ship(ship) => (
            ship,
            world
                .get::<ShipState>(ship)
                .map_or(SALVAGE_POD_SHAPE, |state| pod_shape(state.class.id)),
            world
                .get::<Heading>(ship)
                .map_or(Quat::IDENTITY, |heading| heading.rotation()),
        ),
        Pod::Salvaged(owner) => (owner, SALVAGE_POD_SHAPE, Quat::IDENTITY),
    }
}

/// One tick of the beam: move loose pods and work the pod bay doors.
pub(crate) fn update_pod_beam(world: &mut World, delta: f32) {
    let Some((sector, player)) = world.get_resource::<TestSector>().map(|s| (s.id, s.player))
    else {
        return;
    };
    let Some(docks) = world.get::<Docks>(player) else {
        return;
    };
    let Some(index) = docks
        .sites
        .iter()
        .position(|site| site.sector == sector && site.kind == DockKind::Salvage)
    else {
        return;
    };
    let mut site = docks.sites[index].clone();
    let Some(station) = stations_in(world, sector)
        .into_iter()
        .find(|station| station.kind == site.kind && station.position == site.position)
    else {
        return;
    };
    let pods = loose_pods(world, player)
        .into_iter()
        .filter(|(_, position)| position.distance(site.position) <= POD_BEAM_RANGE);
    let mut open = false;
    for ((pod, position), slot) in pods.zip(POD_SLOTS) {
        let rest = site.world(slot);
        let next = if position.distance(rest) < 0.05 {
            rest
        } else {
            let (mut goals, needs_door) = path(&site, position, slot);
            open |= needs_door;
            // Wait in front of the mouth until the doors are fully open.
            if needs_door
                && site.doors[POD_DOOR] < 1.0
                && site.local(position).z < POD_MOUTH.z - 4.0
            {
                goals = vec![position];
            }
            let (object, shape, rotation) = pod_box(world, pod);
            let closed: &[LocalAabb] = if site.doors[POD_DOOR] < 1.0 {
                &[DOOR_BOX]
            } else {
                &[]
            };
            let object_box = shape.at(position, rotation);
            // The beam aims at the centre of the box, the pod at its origin.
            let lift = object_box.centre - position;
            for goal in &mut goals {
                *goal += lift;
            }
            tow_by_station(
                world,
                &station,
                StationTow {
                    object,
                    object_box,
                    goals: &goals,
                    reach: POD_BEAM_SPEED * delta,
                    closed,
                },
            )
            .map_or(position, |centre| centre - lift)
        };
        match pod {
            Pod::Ship(ship) => {
                if let Some(mut place) = world.get_mut::<Position>(ship) {
                    place.0 = next;
                }
                if let Some(mut velocity) = world.get_mut::<Velocity>(ship) {
                    velocity.0 = Vec3::ZERO;
                }
            }
            Pod::Salvaged(owner) => {
                if let Some(mut salvage) = world.get_mut::<SalvagePod>(owner) {
                    salvage.unit.position = next;
                }
            }
        }
    }
    let target = if open { 1.0 } else { 0.0 };
    let step = delta / DOOR_SECONDS;
    site.doors[POD_DOOR] += (target - site.doors[POD_DOOR]).clamp(-step, step);
    if let Some(mut docks) = world.get_mut::<Docks>(player) {
        docks.sites[index] = site;
    }
}
