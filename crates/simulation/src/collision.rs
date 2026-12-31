//! Kollisionen.  Jede Klasse ist eine Kette von Kugeln entlang der
//! Längsachse.  Zwischen Schiffen weicht nur das Spielerschiff, damit die
//! Routen der NPCs unverändert bleiben.  Aus den Trefferboxen der Stationen
//! wird dagegen jedes Schiff geschoben, ebenso treibende Kapseln und freie
//! Container; nur Schiffe unter Leitführung dürfen hinein.

use crate::fleet::model_of;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::containers::ContainerPhase;
use crate::definitions::{LocalAabb, ShipClassId};
use crate::docking::{DockPhase, Docks};
use crate::escape_pods::EscapePodDrift;
use crate::freight::{FreightContainer, FreightLink, FreightSize};
use crate::installation::stations_in;
use crate::salvage::SalvagePod;
use crate::state::ShipState;
use crate::tractor::Obstacle;
use crate::yard::held_hulls;
use crate::{
    DockedTo, EscapePodEjected, Heading, NpcMiner, NpcShip, NpcTrader, Position, SimulationConfig,
    TestSector, Velocity, set_motion,
};

/// Radius of a drifting capsule against stations.
const CAPSULE_RADIUS: f32 = 3.5;
/// Radius of a free container against stations.
const SMALL_CONTAINER_RADIUS: f32 = 3.0;
const LARGE_CONTAINER_RADIUS: f32 = 6.5;
/// Stands in for a point: only what is truly inside a box is moved.
const POINT_RADIUS: f32 = 1e-3;
/// Ships further than this from a station's hit boxes need no check: the
/// longest hull reaches less far from its centre.
const SHIP_REACH: f32 = 220.0;

/// `(z, radius)` along the ship, bow at negative z.
pub fn hull_spheres(class: ShipClassId) -> &'static [(f32, f32)] {
    match class {
        ShipClassId::Scout => &[(-9.0, 3.0), (0.0, 6.0), (8.0, 10.0)],
        ShipClassId::Miner => &[
            (-38.0, 13.0),
            (-18.0, 15.0),
            (4.0, 15.0),
            (26.0, 15.0),
            (44.0, 12.0),
        ],
        ShipClassId::Hauler => &[
            (-70.0, 16.0),
            (-40.0, 20.0),
            (-10.0, 22.0),
            (20.0, 22.0),
            (50.0, 22.0),
            (72.0, 20.0),
        ],
        ShipClassId::Standard => &[(0.0, 8.0)],
        _ => model_of(class).map_or(&[], |model| model.spheres),
    }
}

pub(crate) fn ship_spheres(world: &World, ship: Entity) -> Option<Vec<(Vec3, f32)>> {
    if world.get::<EscapePodEjected>(ship).is_some() || world.get::<DockedTo>(ship).is_some() {
        return None;
    }
    let position = world.get::<Position>(ship)?.0;
    let heading = *world.get::<Heading>(ship)?;
    let rotation = heading.rotation();
    let class = world.get::<ShipState>(ship)?.class.id;
    Some(
        hull_spheres(class)
            .iter()
            .map(|&(z, radius)| (position + rotation * (Vec3::Z * z), radius))
            .collect(),
    )
}

/// Push the player out of other ships and stop its motion towards them.
pub(crate) fn resolve_ship_collisions(world: &mut World, npcs: &[Entity]) {
    let Some(player) = world
        .get_resource::<TestSector>()
        .map(|sector| sector.player)
    else {
        return;
    };
    for &other in npcs {
        // A coupled partner lies alongside on purpose.
        if other == player
            || world
                .get::<crate::Coupling>(player)
                .is_some_and(|coupling| coupling.partner == other)
        {
            continue;
        }
        let (Some(own), Some(theirs)) = (ship_spheres(world, player), ship_spheres(world, other))
        else {
            continue;
        };
        // The deepest overlap decides the push.
        let mut deepest: Option<(f32, Vec3)> = None;
        for &(a, ra) in &own {
            for &(b, rb) in &theirs {
                let delta = a - b;
                let overlap = ra + rb - delta.length();
                if overlap > 0.0 && deepest.is_none_or(|(best, _)| overlap > best) {
                    deepest = Some((overlap, delta.try_normalize().unwrap_or(Vec3::Y)));
                }
            }
        }
        let Some((overlap, normal)) = deepest else {
            continue;
        };
        let (Some(position), Some(velocity)) = (
            world.get::<Position>(player).map(|p| p.0),
            world.get::<Velocity>(player).map(|v| v.0),
        ) else {
            return;
        };
        let velocity = velocity - normal * velocity.dot(normal).min(0.0);
        set_motion(world, player, position + normal * overlap, velocity);
    }
}

// ---------------------------------------------------------------------------
// Stations
// ---------------------------------------------------------------------------

/// Whether the sphere reaches into the box.
fn touches(centre: Vec3, radius: f32, b: &LocalAabb) -> bool {
    let outside = (b.min - centre).max(centre - b.max).max(Vec3::ZERO);
    outside.length_squared() < radius * radius
}

/// How far the spheres have to move along `sign` times axis `axis` until none
/// of them reaches into a box.
fn exit(spheres: &[(Vec3, f32)], hull: &[LocalAabb], axis: usize, sign: f32) -> f32 {
    let mut shift = 0.0_f32;
    // The shift only grows, and every box can stop it only once per sphere.
    loop {
        let mut moved = false;
        for &(centre, radius) in spheres {
            for b in hull {
                // The stretch of this line on which the sphere meets the box.
                let mut outside = (b.min - centre).max(centre - b.max).max(Vec3::ZERO);
                outside[axis] = 0.0;
                let rest = radius * radius - outside.length_squared();
                if rest <= 0.0 {
                    continue;
                }
                let reach = rest.sqrt();
                let (low, high) = (b.min[axis] - reach, b.max[axis] + reach);
                let at = centre[axis] + sign * shift;
                if low < at && at < high {
                    let end = if sign > 0.0 { high } else { low };
                    let next = (end - centre[axis]) * sign + 1e-3;
                    if next > shift {
                        shift = next;
                        moved = true;
                    }
                }
            }
        }
        if !moved {
            return shift;
        }
    }
}

/// Upwards first, so that ties lead over the top.
const DIRECTIONS: [(usize, f32); 6] = [
    (1, 1.0),
    (1, -1.0),
    (0, 1.0),
    (0, -1.0),
    (2, 1.0),
    (2, -1.0),
];

/// The cheapest way out of a station as `(axis, signed distance)`, everything
/// in station coordinates.  `travel` is the way of the last tick: going on in
/// that direction costs extra, so nothing slips through a thin wing.
fn way_out(spheres: &[(Vec3, f32)], hull: &[LocalAabb], travel: Vec3) -> Option<(usize, f32)> {
    if !spheres
        .iter()
        .any(|&(centre, radius)| hull.iter().any(|b| touches(centre, radius, b)))
    {
        return None;
    }
    DIRECTIONS
        .iter()
        .map(|&(axis, sign)| {
            let distance = exit(spheres, hull, axis, sign);
            let onwards = (travel[axis] * sign).max(0.0);
            (distance + 2.0 * onwards, axis, sign * distance)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, axis, shift)| (axis, shift))
}

/// What nothing flies into: the stations of the sector and what is being built
/// or held by a builder.
fn walls(world: &mut World, sector: u32) -> Vec<Obstacle> {
    let mut walls = stations_in(world, sector)
        .iter()
        .map(Obstacle::station)
        .collect::<Vec<_>>();
    walls.extend(held_hulls(world, sector));
    walls
}

fn local(wall: &Obstacle, point: Vec3) -> Vec3 {
    wall.rotation.inverse() * (point - wall.position)
}

/// Push `spheres` (world) of something moving with `velocity` out of `station`.
/// Returns the push and the remaining velocity in world coordinates.
fn push_out(
    station: &Obstacle,
    spheres: &[(Vec3, f32)],
    velocity: Vec3,
    delta: f32,
) -> Option<(Vec3, Vec3)> {
    let rotation = station.rotation;
    let back = rotation.inverse();
    let spheres = spheres
        .iter()
        .map(|&(centre, radius)| (local(station, centre), radius))
        .collect::<Vec<_>>();
    let mut speed = back * velocity;
    let (axis, shift) = way_out(&spheres, station.hull, speed * delta)?;
    let mut push = Vec3::ZERO;
    push[axis] = shift;
    if speed[axis] * shift < 0.0 {
        speed[axis] = 0.0;
    }
    Some((rotation * push, rotation * speed))
}

/// A ship pressing against a station also moves along its face, so that the
/// fixed routes of NPCs lead around it: towards the edge of the station's
/// outline that gives the shortest way to `target`.  Everything in station
/// coordinates; `wall` is the axis of the face.
fn detour(
    hull: &[LocalAabb],
    from: Vec3,
    radius: f32,
    wall: usize,
    target: Vec3,
    step: f32,
) -> Vec3 {
    let (low, high) = hull.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), b| {
        (low.min(b.min), high.max(b.max))
    });
    let best = DIRECTIONS
        .iter()
        .filter(|(axis, _)| *axis != wall)
        .filter_map(|&(axis, sign)| {
            let edge = if sign > 0.0 {
                high[axis] + radius
            } else {
                low[axis] - radius
            };
            // Past that edge already.
            let way = (edge - from[axis]) * sign;
            (way > 0.0).then(|| {
                let mut corner = from;
                corner[axis] = edge;
                (way + corner.distance(target), axis, sign * way.min(step))
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let mut along = Vec3::ZERO;
    if let Some((_, axis, shift)) = best {
        along[axis] = shift;
    }
    along
}

/// Where an NPC wants to go, to choose its way around a station.
fn goal_of(world: &World, npc: Entity, position: Vec3, velocity: Vec3) -> Vec3 {
    // Traders and miners steer by their velocity, the others by waypoints.
    let by_velocity = world.get::<NpcTrader>(npc).is_some()
        || world.get::<NpcMiner>(npc).is_some()
        || crate::commands_fleet::under_orders(world, npc);
    match world.get::<NpcShip>(npc) {
        Some(ship) if !by_velocity => ship.waypoints[ship.target_index],
        _ => position + velocity * 5.0,
    }
}

/// Move an NPC which `station` has just pushed by `push` on around it.
fn steer_around(
    world: &mut World,
    npc: Entity,
    station: &Obstacle,
    push: Vec3,
    goal: Vec3,
    config: SimulationConfig,
) {
    let (Some(position), Some(velocity), Some(state)) = (
        world.get::<Position>(npc).map(|position| position.0),
        world.get::<Velocity>(npc).map(|velocity| velocity.0),
        world.get::<ShipState>(npc),
    ) else {
        return;
    };
    let radius = hull_spheres(state.class.id)
        .iter()
        .fold(0.0_f32, |widest, &(_, radius)| widest.max(radius));
    let out = station.rotation.inverse() * push;
    let wall = out.abs().max_position();
    let step = config.npc_speed * config.fixed_delta_seconds;
    let along = detour(
        station.hull,
        local(station, position),
        radius,
        wall,
        local(station, goal),
        step,
    );
    let mut next = position + station.rotation * along;
    set_motion(world, npc, next, velocity);
    // The way along the face may end at a ledge: only further out helps then.
    if let Some(spheres) = ship_spheres(world, npc) {
        let spheres = spheres
            .iter()
            .map(|&(centre, radius)| (local(station, centre), radius))
            .collect::<Vec<_>>();
        if spheres
            .iter()
            .any(|&(centre, radius)| station.hull.iter().any(|b| touches(centre, radius, b)))
        {
            let sign = out[wall].signum();
            let mut further = Vec3::ZERO;
            further[wall] = sign * exit(&spheres, station.hull, wall, sign);
            next += station.rotation * further;
            set_motion(world, npc, next, velocity);
        }
    }
}

/// Whether the guidance flies the ship, so that it may enter a station.
fn guided(world: &World, ship: Entity) -> bool {
    world
        .get::<Docks>(ship)
        .and_then(Docks::active)
        .is_some_and(|site| site.phase != DockPhase::Assigned)
}

/// Keep every ship that flies freely out of the stations of the sector.
pub(crate) fn resolve_station_collisions(world: &mut World, config: SimulationConfig) {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    let stations = walls(world, sector);
    if stations.is_empty() {
        return;
    }
    let mut ships = world
        .query_filtered::<Entity, With<ShipState>>()
        .iter(world)
        .collect::<Vec<_>>();
    ships.sort_by_key(|ship| ship.to_bits());
    let delta = config.fixed_delta_seconds;
    for ship in ships {
        // Freighters keep to ways which are clear; their wrecks do not.
        let flying =
            world.get::<crate::Freighter>(ship).is_some() && !crate::haulers::wrecked(world, ship);
        if guided(world, ship) || flying {
            continue;
        }
        for station in &stations {
            let (Some(position), Some(velocity)) = (
                world.get::<Position>(ship).map(|position| position.0),
                world.get::<Velocity>(ship).map(|velocity| velocity.0),
            ) else {
                break;
            };
            if position.distance(station.position) > station.radius + SHIP_REACH {
                continue;
            }
            // Docked and ejected ships have no spheres.
            let Some(spheres) = ship_spheres(world, ship) else {
                break;
            };
            // The way it wanted to go, before the wall takes it.
            let goal = world
                .get::<NpcShip>(ship)
                .is_some()
                .then(|| goal_of(world, ship, position, velocity));
            let Some((push, velocity)) = push_out(station, &spheres, velocity, delta) else {
                continue;
            };
            set_motion(world, ship, position + push, velocity);
            if let Some(goal) = goal {
                steer_around(world, ship, station, push, goal, config);
            }
        }
    }
}

/// Keep what drifts on its own out of the stations: free containers and
/// capsules.  What a tractor beam holds is the beam's business.
pub(crate) fn resolve_drifter_collisions(world: &mut World, config: SimulationConfig) {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    let stations = walls(world, sector);
    if stations.is_empty() {
        return;
    }
    let delta = config.fixed_delta_seconds;
    let near = |station: &&Obstacle, at: Vec3| {
        at.distance(station.position) <= station.radius + LARGE_CONTAINER_RADIUS
    };

    let containers = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .filter(|(_, c)| c.sector == sector && c.link == FreightLink::Free)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in containers {
        let Some(container) = world.get::<FreightContainer>(entity) else {
            continue;
        };
        let mut position = container.unit.position;
        let mut phase = container.unit.phase;
        let (mut velocity, radius) = match phase {
            ContainerPhase::Drifting { velocity, .. } => (
                velocity,
                match container.size {
                    FreightSize::Small => SMALL_CONTAINER_RADIUS,
                    FreightSize::Large => LARGE_CONTAINER_RADIUS,
                },
            ),
            // At rest it may sit snugly in a cell.
            _ => (Vec3::ZERO, POINT_RADIUS),
        };
        let mut moved = false;
        for station in &stations {
            if !near(&station, position) {
                continue;
            }
            if let Some((push, rest)) = push_out(station, &[(position, radius)], velocity, delta) {
                position += push;
                velocity = rest;
                moved = true;
            }
        }
        if !moved {
            continue;
        }
        if let ContainerPhase::Drifting { velocity: old, .. } = &mut phase {
            *old = velocity;
        }
        if let Some(mut container) = world.get_mut::<FreightContainer>(entity) {
            container.unit.position = position;
            container.unit.phase = phase;
        }
    }

    // Capsules of ejected ships, while they still drift.
    let pods = world
        .query_filtered::<(Entity, &EscapePodDrift), With<EscapePodEjected>>()
        .iter(world)
        .filter(|(_, drift)| drift.remaining_ticks > 0)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for pod in pods {
        for station in &stations {
            let (Some(position), Some(velocity)) = (
                world.get::<Position>(pod).map(|position| position.0),
                world.get::<Velocity>(pod).map(|velocity| velocity.0),
            ) else {
                break;
            };
            if !near(&station, position) {
                continue;
            }
            if let Some((push, velocity)) =
                push_out(station, &[(position, CAPSULE_RADIUS)], velocity, delta)
            {
                set_motion(world, pod, position + push, velocity);
            }
        }
    }

    // Capsules waiting for salvage, while they drift.
    let mut salvage = world.query::<&mut SalvagePod>();
    for mut pod in salvage.iter_mut(world) {
        if pod.sector != sector || pod.mounted.is_some() {
            continue;
        }
        let ContainerPhase::Drifting {
            elapsed,
            mut velocity,
        } = pod.unit.phase
        else {
            continue;
        };
        let mut position = pod.unit.position;
        let mut moved = false;
        for station in &stations {
            if !near(&station, position) {
                continue;
            }
            if let Some((push, rest)) =
                push_out(station, &[(position, CAPSULE_RADIUS)], velocity, delta)
            {
                position += push;
                velocity = rest;
                moved = true;
            }
        }
        if moved {
            pod.unit.position = position;
            pod.unit.phase = ContainerPhase::Drifting { elapsed, velocity };
        }
    }
}
