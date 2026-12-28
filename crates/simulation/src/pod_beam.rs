//! Kapselstrahl der Bergungsstation (design.md §4.15): Eine treibende
//! Rettungskapsel in der Nähe wird in die Kapselbucht gezogen.  Die Bewegung
//! hängt nur an den Positionen, es gibt keinen eigenen Zustand.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::containers::ContainerPhase;
use crate::docking::{DockKind, DockSite, Docks};
use crate::escape_pods::EscapePodDrift;
use crate::salvage::SalvagePod;
use crate::{EscapePodEjected, NpcShip, Position, SectorRegistry, TestSector, Velocity};

/// Pods this close to the station centre are fetched.
pub const POD_BEAM_RANGE: f32 = 300.0;
const POD_BEAM_SPEED: f32 = 14.0;
/// Door index of the pod bay.
pub const POD_DOOR: usize = 2;
const DOOR_SECONDS: f32 = 2.0;
/// Opening of the pod bay in the front face, `(width, height)`, and its centre.
pub const POD_MOUTH: Vec3 = Vec3::new(0.0, -5.0, -70.0);
pub const POD_MOUTH_SIZE: (f32, f32) = (16.0, 10.0);
const APPROACH: Vec3 = Vec3::new(0.0, -5.0, -100.0);
/// Where stored pods rest, in station coordinates.
pub const POD_SLOTS: [Vec3; 4] = [
    Vec3::new(-4.0, -5.0, -50.0),
    Vec3::new(4.0, -5.0, -50.0),
    Vec3::new(-4.0, -5.0, -61.0),
    Vec3::new(4.0, -5.0, -61.0),
];

/// Tractor projectors all around the station as `(position, outward)`;
/// mirrored in `build_ships.py::salvage_station`.
pub fn station_projectors() -> impl Iterator<Item = (Vec3, Vec3)> {
    let ring = (0..8).map(|step| {
        let angle = step as f32 * core::f32::consts::FRAC_PI_4;
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        (out * 22.0 + Vec3::Y * 24.0, out)
    });
    ring.chain([
        (Vec3::new(0.0, 66.0, 0.0), Vec3::Y),
        (Vec3::new(0.0, -46.0, 0.0), Vec3::NEG_Y),
        (Vec3::new(0.0, 3.0, -70.5), Vec3::NEG_Z),
    ])
}

/// Beams of the last tick as `(projector, pod)` in world coordinates.
#[derive(Resource, Debug, Default)]
pub struct PodBeams(pub Vec<(Vec3, Vec3)>);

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

/// Next point on the way into slot `slot`, and whether the doors must be open.
fn path(site: &DockSite, from: Vec3, slot: Vec3) -> (Vec3, bool) {
    let local = site.local(from);
    let lined_up = local.x.abs() < 8.0 && (local.y - APPROACH.y).abs() < 5.0;
    if lined_up && local.z > APPROACH.z - 1.0 && local.z < -40.0 {
        return (site.world(slot), true);
    }
    let approach = site.world(APPROACH);
    // Around the hull: forward, or first below or above everything.
    let detours = [
        approach,
        site.world(Vec3::new(local.x, local.y, APPROACH.z)),
        site.world(Vec3::new(local.x, -68.0, APPROACH.z)),
        site.world(Vec3::new(local.x, -68.0, local.z)),
        site.world(Vec3::new(local.x, 85.0, local.z)),
    ];
    let next = detours
        .into_iter()
        .find(|&to| to.distance(from) > 0.5 && site.clear_line(from, to))
        .unwrap_or(approach);
    (next, false)
}

/// One tick of the beam: move loose pods and work the pod bay doors.
pub(crate) fn update_pod_beam(world: &mut World, delta: f32) {
    world.init_resource::<PodBeams>();
    if let Some(mut beams) = world.get_resource_mut::<PodBeams>() {
        beams.0.clear();
    }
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
    let pods = loose_pods(world, player)
        .into_iter()
        .filter(|(_, position)| position.distance(site.position) <= POD_BEAM_RANGE);
    let mut beams = Vec::new();
    let mut open = false;
    for ((pod, position), slot) in pods.zip(POD_SLOTS) {
        let rest = site.world(slot);
        let stored = position.distance(rest) < 0.05;
        let (goal, needs_door) = if stored {
            (rest, false)
        } else {
            path(&site, position, slot)
        };
        open |= needs_door;
        // Wait in front of the mouth until the doors are fully open.
        let waiting =
            needs_door && site.doors[POD_DOOR] < 1.0 && site.local(position).z < POD_MOUTH.z - 4.0;
        let step = goal - position;
        let next = if waiting {
            position
        } else if step.length() <= POD_BEAM_SPEED * delta {
            goal
        } else {
            position + step.normalize() * POD_BEAM_SPEED * delta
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
        if !stored {
            let towards = site.local(next);
            let projector = station_projectors()
                .max_by(|a, b| {
                    let facing =
                        |(at, out): &(Vec3, Vec3)| out.dot((towards - *at).normalize_or_zero());
                    facing(a).total_cmp(&facing(b))
                })
                .map(|(at, _)| site.world(at))
                .unwrap_or(site.position);
            beams.push((projector, next));
        }
    }
    let target = if open { 1.0 } else { 0.0 };
    let step = delta / DOOR_SECONDS;
    site.doors[POD_DOOR] += (target - site.doors[POD_DOOR]).clamp(-step, step);
    if let Some(mut docks) = world.get_mut::<Docks>(player) {
        docks.sites[index] = site;
    }
    world.resource_mut::<PodBeams>().0 = beams;
}
