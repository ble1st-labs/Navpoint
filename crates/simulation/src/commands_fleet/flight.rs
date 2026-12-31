//! Flug der befehligten Schiffe: eine gemeinsame Rechnung für den geladenen und
//! die nicht geladenen Sektoren.  Sie hängt nur an der Schiffsklasse, nicht an
//! Ladung oder Energie, damit ein geladener Stand gleich weiterfliegt.

use std::collections::VecDeque;

use bevy_math::{Quat, Vec3};

use crate::collision::hull_spheres;
use crate::definitions::ShipClassDefinition;
use crate::installation::{StationFrame, way_around};
use crate::sectors::{gate_position, npc_gate_target_sectors};
use crate::{Heading, clamp_motion, heading_along};

/// Reisegeschwindigkeit befehligter Schiffe, sofern die Klasse so schnell ist.
pub(crate) const CRUISE_SPEED: f32 = 120.0;
/// Ihre Beschleunigung, ebenfalls gedeckelt.
const CRUISE_ACCELERATION: f32 = 60.0;
/// So nah gilt ein Punkt als erreicht.
pub(crate) const ARRIVE_RADIUS: f32 = 6.0;
/// Mehr Abstand zu einer Stationshülle plant der Weg nicht ein.
const DETOUR_MARGIN: f32 = 30.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Body {
    pub position: Vec3,
    pub velocity: Vec3,
    pub heading: Heading,
}

/// Breiteste Kugel der Hülle.
pub(crate) fn hull_radius(class: &ShipClassDefinition) -> f32 {
    hull_spheres(class.id)
        .iter()
        .fold(8.0_f32, |widest, &(_, radius)| widest.max(radius))
}

/// Drehe `heading` höchstens um `step` Radiant je Achse auf `direction` zu.
fn turn_towards(heading: Heading, direction: Vec3, step: f32) -> Heading {
    use core::f32::consts::{PI, TAU};
    if direction.length_squared() < 1e-6 {
        return heading;
    }
    let wanted = heading_along(direction);
    let yaw = (wanted.yaw - heading.yaw + PI).rem_euclid(TAU) - PI;
    let pitch = wanted.pitch - heading.pitch;
    Heading::new(
        (heading.yaw + yaw.clamp(-step, step)).rem_euclid(TAU),
        heading.pitch + pitch.clamp(-step, step),
    )
}

/// Ein Takt auf `goal` zu, um die Stationen herum.  `goal = None` bremst bis
/// zum Stillstand.  `face` hält den Bug auf einen Punkt.
#[allow(clippy::too_many_arguments)]
pub(crate) fn steer(
    body: &mut Body,
    class: &ShipClassDefinition,
    goal: Option<Vec3>,
    face: Option<Vec3>,
    stations: &[StationFrame],
    bounds: Vec3,
    slow: f32,
    dt: f32,
) {
    let acceleration = class.flight.acceleration.min(CRUISE_ACCELERATION);
    let cruise = class.flight.max_speed.min(CRUISE_SPEED) * slow;
    let desired = goal.map_or(Vec3::ZERO, |goal| {
        let goal = goal.clamp(-bounds, bounds);
        let distance = goal.distance(body.position);
        let margin = hull_radius(class).min(DETOUR_MARGIN);
        let aim = way_around(stations, body.position, goal, margin);
        // Schnell genug, um rechtzeitig zum Stehen zu kommen.
        let speed = cruise
            .min((acceleration * distance).sqrt())
            .min(distance / dt);
        (aim - body.position).normalize_or_zero() * speed
    });
    let velocity = body.velocity.move_towards(desired, acceleration * dt);
    let (position, velocity) = clamp_motion(body.position + velocity * dt, velocity, bounds);
    body.position = position;
    body.velocity = velocity;
    let direction = match face {
        Some(point) => point - position,
        None if velocity.length_squared() > 1.0 => velocity,
        None => Vec3::ZERO,
    };
    body.heading = turn_towards(body.heading, direction, class.flight.turn_speed * dt);
}

/// Geführt und gerade auf `goal` zu, wie die Leitführung eines Docks, mit dem
/// Bug nach `yaw`.  `true`, sobald das Schiff dort liegt.
pub(crate) fn guide(body: &mut Body, goal: Vec3, yaw: f32, speed: f32, turn: f32, dt: f32) -> bool {
    let distance = body.position.distance(goal);
    let arrived = distance <= speed * dt;
    body.position = if arrived {
        goal
    } else {
        body.position + (goal - body.position) / distance * speed * dt
    };
    body.velocity = if arrived {
        Vec3::ZERO
    } else {
        (goal - body.position).normalize_or_zero() * speed
    };
    let nose = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
    body.heading = turn_towards(body.heading, nose, turn * dt);
    arrived
}

/// Der nächste Sektor auf dem kürzesten Weg von `from` nach `to`.
pub(crate) fn next_hop(from: u32, to: u32) -> Option<u32> {
    if from == to {
        return None;
    }
    let mut queue = VecDeque::from([(from, None)]);
    let mut visited = vec![from];
    while let Some((sector, first)) = queue.pop_front() {
        for next in npc_gate_target_sectors(sector) {
            if visited.contains(&next) {
                continue;
            }
            let first = first.or(Some(next));
            if next == to {
                return first;
            }
            visited.push(next);
            queue.push_back((next, first));
        }
    }
    None
}

/// Das Tor in `from`, das nach `to` führt.
pub(crate) fn gate_to(from: u32, to: u32) -> Option<Vec3> {
    gate_position(from, to)
}
