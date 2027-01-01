//! Pure arc/geometry solving for weapon mounts.
//!
//! These functions are deliberately free of ECS dependencies so the combat
//! geometry rules remain independently testable.  All directions use the
//! canonical hardpoint-local -Z-forward/+Y-up/+X-right convention unless
//! stated otherwise.

use bevy_math::Vec3;

use crate::definitions::{
    FiringArc, HardpointDefinition, LocalAabb, direction_from_local_yaw_pitch, local_yaw_pitch,
};

/// Small clearance margin along a firing ray before checking own-ship
/// occlusion so a flush-mounted turret base never falsely occludes itself.
const SELF_OCCLUSION_MIN_T: f32 = 0.35;
/// Radial beam/barrel safety inflation (world units) for own-ship occlusion.
const SELF_OCCLUSION_INFLATION: f32 = 0.25;

/// Deterministic ray-vs-AABB intersection in ship-local coordinates.
/// Returns `true` when the segment from `origin + direction * SELF_OCCLUSION_MIN_T`
/// to `origin + direction * max_distance` intersects the inflated `aabb`.
pub fn ray_intersects_local_aabb(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    aabb: LocalAabb,
    inflation: f32,
) -> bool {
    let dir = direction.normalize_or_zero();
    if dir == Vec3::ZERO || !max_distance.is_finite() || max_distance <= SELF_OCCLUSION_MIN_T {
        return false;
    }
    let pad = if inflation.is_finite() && inflation > 0.0 {
        inflation
    } else {
        0.0
    };
    let min = aabb.min - Vec3::splat(pad);
    let max = aabb.max + Vec3::splat(pad);
    let mut t_min = SELF_OCCLUSION_MIN_T;
    let mut t_max = max_distance;
    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        let b_min = min[axis];
        let b_max = max[axis];
        if d.abs() < 1e-8 {
            if o < b_min || o > b_max {
                return false;
            }
        } else {
            let inv_d = 1.0 / d;
            let mut t1 = (b_min - o) * inv_d;
            let mut t2 = (b_max - o) * inv_d;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return false;
            }
        }
    }
    t_max > SELF_OCCLUSION_MIN_T && t_min <= t_max
}

/// Height of a ship turret's barrel above the deck it is mounted on.
pub const SHIP_TURRET_BARREL_HEIGHT: f32 = 1.5;

/// Where the own-ship occlusion ray of a mount starts.  A turret looks over its
/// deck from the height of its barrel; a fixed weapon from its mount.
pub fn occlusion_origin_local(definition: &HardpointDefinition) -> Vec3 {
    if definition.is_rotating() {
        definition.local_position + definition.local_up * SHIP_TURRET_BARREL_HEIGHT
    } else {
        definition.local_position
    }
}

/// Returns `true` when a ship-local firing ray from `muzzle_local` along
/// `direction_local` intersects any own-ship occlusion box before `distance`.
pub fn direction_occluded_by_self(
    muzzle_local: Vec3,
    direction_local: Vec3,
    distance: f32,
    boxes: &[LocalAabb],
) -> bool {
    if boxes.is_empty() {
        return false;
    }
    boxes.iter().any(|&aabb| {
        ray_intersects_local_aabb(
            muzzle_local,
            direction_local,
            distance,
            aabb,
            SELF_OCCLUSION_INFLATION,
        )
    })
}

/// Own-ship occlusion without a target or weapon range. The greatest distance
/// to an inflated box corner is a conservative bound: every possible ray/box
/// intersection is no farther from the muzzle than that corner distance. The
/// additional clearance keeps the segment long enough for all post-clearance
/// intersections. This is intended for static direction metrics; runtime fire
/// continues to use [`direction_occluded_by_self`] with the actual distance.
pub(crate) fn direction_occluded_by_self_without_range(
    muzzle_local: Vec3,
    direction_local: Vec3,
    boxes: &[LocalAabb],
) -> bool {
    let mut max_distance: f32 = SELF_OCCLUSION_MIN_T;
    for &aabb in boxes {
        let min = aabb.min - Vec3::splat(SELF_OCCLUSION_INFLATION);
        let max = aabb.max + Vec3::splat(SELF_OCCLUSION_INFLATION);
        for x in [min.x, max.x] {
            for y in [min.y, max.y] {
                for z in [min.z, max.z] {
                    max_distance = max_distance.max(muzzle_local.distance(Vec3::new(x, y, z)));
                }
            }
        }
    }
    direction_occluded_by_self(
        muzzle_local,
        direction_local,
        max_distance + SELF_OCCLUSION_MIN_T,
        boxes,
    )
}

/// Angle between two directions in radians, including a deterministic PI
/// result for antipodal directions.
pub fn angle_between(first: Vec3, second: Vec3) -> f32 {
    let first = first.normalize_or_zero();
    let second = second.normalize_or_zero();
    if first == Vec3::ZERO || second == Vec3::ZERO {
        return core::f32::consts::PI;
    }
    first.dot(second).clamp(-1.0, 1.0).acos()
}

pub(crate) fn energy_boundary_tolerance(required: f32, nominal_energy: f32) -> f32 {
    let scale = required.abs().max(nominal_energy.abs());
    if scale == 0.0 || !scale.is_finite() {
        0.0
    } else {
        f32::EPSILON * scale * 16.0
    }
}

pub(crate) fn time_boundary_tolerance(seconds: f32, fixed_delta_seconds: f32) -> f32 {
    let scale = seconds.abs().max(fixed_delta_seconds.abs());
    if scale == 0.0 || !scale.is_finite() {
        0.0
    } else {
        f32::EPSILON * scale * 16.0
    }
}

pub(crate) fn aim_within_tolerance(error: f32, tolerance: f32) -> bool {
    if !error.is_finite() || !tolerance.is_finite() || tolerance < 0.0 {
        return false;
    }
    let scale = error.abs().max(tolerance.abs());
    let roundoff = if scale == 0.0 {
        0.0
    } else {
        f32::EPSILON * scale * 2.0
    };
    error <= tolerance + roundoff
}

/// Inclusive full-3D range check.  The caller supplies distance measured from
/// the actual muzzle, not from the owner origin.
pub fn range_within_arc(arc: &FiringArc, distance: f32) -> bool {
    arc.contains_range(distance)
}

/// Clamp a canonical hardpoint-local direction to independent inclusive yaw
/// and pitch boundaries.  If it is already inside, the original normalized
/// vector is returned unchanged, avoiding needless trigonometric drift.
pub fn clamp_direction_to_arc(direction: Vec3, arc: &FiringArc) -> Vec3 {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return Vec3::NEG_Z;
    }
    if arc.contains_direction(direction) {
        return direction;
    }
    let (yaw, pitch) = local_yaw_pitch(direction);
    let yaw_limit = if arc.yaw_half_angle.is_finite() {
        arc.yaw_half_angle.max(0.0)
    } else {
        0.0
    };
    let lower_pitch = arc.lower_pitch_bound();
    let upper_pitch = arc.upper_pitch_bound();
    let (pitch_min, pitch_max) =
        if lower_pitch.is_finite() && upper_pitch.is_finite() && lower_pitch <= upper_pitch {
            (lower_pitch, upper_pitch)
        } else {
            (0.0, 0.0)
        };
    let clamped_yaw = yaw.clamp(-yaw_limit, yaw_limit);
    let clamped_pitch = pitch.clamp(pitch_min, pitch_max);
    let clamped = direction_from_local_yaw_pitch(clamped_yaw, clamped_pitch).normalize_or_zero();
    if clamped == Vec3::ZERO {
        Vec3::NEG_Z
    } else {
        clamped
    }
}

/// Normalize a vector with max-component scaling so that tiny nonzero
/// components cannot underflow during normalization.  A cross product of two
/// unit vectors can have a magnitude around 1e-23 for a near-antipodal pair;
/// its squared length (1e-46) underflows f32 to zero, which previously turned
/// `normalize_or_zero` into a zero axis and stalled rotation forever.
/// Scaling by the largest absolute component first keeps the squared length
/// at or above 1.  Returns `Vec3::ZERO` only for a truly zero/non-finite
/// input.
fn scaled_normalize_or_zero(vector: Vec3) -> Vec3 {
    let scale = vector.abs().max_element();
    if !scale.is_finite() || scale <= 0.0 {
        return Vec3::ZERO;
    }
    (vector / scale).normalize_or_zero()
}

/// Deterministic rotation axis for the shortest 3D angular path.
/// `tie_break_hint` selects a deterministic perpendicular axis only for the
/// antipodal case, where shortest-path axes are otherwise ambiguous.  Tiny
/// nonzero cross products are normalized with max-component scaling; a truly
/// zero cross product falls back to a perpendicular derived from the hint
/// with cardinal fallbacks for a parallel hint.
fn rotation_axis(current: Vec3, desired: Vec3, tie_break_hint: Vec3) -> Vec3 {
    let cross = current.cross(desired);
    let axis = scaled_normalize_or_zero(cross);
    if axis != Vec3::ZERO {
        return axis;
    }
    let mut hint = tie_break_hint.normalize_or_zero();
    if hint == Vec3::ZERO || current.dot(hint).abs() > 0.95 {
        hint = if current.dot(Vec3::Y).abs() <= 0.95 {
            Vec3::Y
        } else if current.dot(Vec3::X).abs() <= 0.95 {
            Vec3::X
        } else {
            Vec3::NEG_Z
        };
    }
    let axis = scaled_normalize_or_zero(current.cross(hint));
    if axis == Vec3::ZERO {
        scaled_normalize_or_zero(current.cross(Vec3::X))
    } else {
        axis
    }
}

/// Rotate along the shortest 3D angular path by at most `max_angle`.
/// `tie_break_hint` selects a deterministic perpendicular axis only for the
/// antipodal case, where shortest-path axes are otherwise ambiguous.
pub fn rotate_towards_with_hint(
    current: Vec3,
    desired: Vec3,
    max_angle: f32,
    tie_break_hint: Vec3,
) -> Vec3 {
    let current = current.normalize_or_zero();
    let desired = desired.normalize_or_zero();
    if current == Vec3::ZERO || desired == Vec3::ZERO {
        return current;
    }
    let max_angle = if max_angle.is_finite() {
        max_angle.max(0.0)
    } else if max_angle == f32::INFINITY {
        core::f32::consts::PI
    } else {
        0.0
    };
    if max_angle == 0.0 {
        return current;
    }
    let dot = current.dot(desired).clamp(-1.0, 1.0);
    let angle = dot.acos();
    if angle == 0.0 {
        return current;
    }
    if angle <= max_angle {
        return desired;
    }

    let axis = rotation_axis(current, desired, tie_break_hint);
    if axis == Vec3::ZERO {
        return current;
    }
    let (sin, cos) = max_angle.min(angle).sin_cos();
    (current * cos + axis.cross(current) * sin + axis * axis.dot(current) * (1.0 - cos))
        .normalize_or_zero()
}

pub fn rotate_towards(current: Vec3, desired: Vec3, max_angle: f32) -> Vec3 {
    rotate_towards_with_hint(current, desired, max_angle, Vec3::Y)
}

#[derive(Debug, Clone, Copy)]
struct AngleRoute {
    start_yaw: f32,
    start_pitch: f32,
    delta_yaw: f32,
    delta_pitch: f32,
}

impl AngleRoute {
    fn raw_direction(self, t: f32) -> Vec3 {
        direction_from_local_yaw_pitch(
            self.start_yaw + self.delta_yaw * t,
            self.start_pitch + self.delta_pitch * t,
        )
        .normalize_or_zero()
    }

    fn direction(self, t: f32, arc: &FiringArc) -> Vec3 {
        clamp_direction_to_arc(self.raw_direction(t), arc)
    }

    fn admissible(self, arc: &FiringArc) -> bool {
        for index in 0..=64 {
            let direction = self.raw_direction(index as f32 / 64.0);
            if !arc.contains_direction(direction) {
                return false;
            }
        }
        true
    }

    fn length(self) -> f32 {
        let angular_span = self.delta_yaw.abs().max(self.delta_pitch.abs());
        let segments = (angular_span / (core::f32::consts::PI / 16.0))
            .ceil()
            .clamp(1.0, 256.0) as usize;
        let mut previous = self.raw_direction(0.0);
        let mut length = 0.0;
        for index in 1..=segments {
            let next = self.raw_direction(index as f32 / segments as f32);
            length += angle_between(previous, next);
            previous = next;
        }
        length
    }
}

fn angle_route(current: Vec3, desired: Vec3, arc: &FiringArc) -> AngleRoute {
    let (current_yaw, current_pitch) = local_yaw_pitch(current);
    let (desired_yaw, desired_pitch) = local_yaw_pitch(desired);
    let yaw_limit = if arc.yaw_half_angle.is_finite() {
        arc.yaw_half_angle.max(0.0)
    } else {
        0.0
    };
    let lower_pitch = arc.lower_pitch_bound();
    let upper_pitch = arc.upper_pitch_bound();
    let (pitch_min, pitch_max) =
        if lower_pitch.is_finite() && upper_pitch.is_finite() && lower_pitch <= upper_pitch {
            (lower_pitch, upper_pitch)
        } else {
            (0.0, 0.0)
        };
    let start_yaw = current_yaw.clamp(-yaw_limit, yaw_limit);
    let start_pitch = current_pitch.clamp(pitch_min, pitch_max);
    let end_yaw = desired_yaw.clamp(-yaw_limit, yaw_limit);
    let end_pitch = desired_pitch.clamp(pitch_min, pitch_max);
    let direct = AngleRoute {
        start_yaw,
        start_pitch,
        delta_yaw: end_yaw - start_yaw,
        delta_pitch: end_pitch - start_pitch,
    };

    let direct_delta = direct.delta_yaw;
    let wrapped_delta = if direct_delta > 0.0 {
        direct_delta - core::f32::consts::TAU
    } else if direct_delta < 0.0 {
        direct_delta + core::f32::consts::TAU
    } else {
        0.0
    };
    let wrapped = AngleRoute {
        delta_yaw: wrapped_delta,
        ..direct
    };
    if wrapped_delta != 0.0
        && wrapped.admissible(arc)
        && (!direct.admissible(arc) || wrapped.length() < direct.length())
    {
        wrapped
    } else {
        direct
    }
}

fn direct_arc_segment_admissible(
    current: Vec3,
    desired: Vec3,
    arc: &FiringArc,
    hint: Vec3,
) -> bool {
    let angle = angle_between(current, desired);
    if angle == 0.0 {
        return arc.contains_direction(current);
    }
    for index in 0..=64 {
        let direction =
            rotate_towards_with_hint(current, desired, angle * index as f32 / 64.0, hint);
        if !arc.contains_direction(direction) {
            return false;
        }
    }
    true
}

fn rotate_on_angle_route(current: Vec3, desired: Vec3, max_angle: f32, arc: &FiringArc) -> Vec3 {
    let route = angle_route(current, desired, arc);
    let remaining = route.length();
    if remaining == 0.0 {
        return route.direction(1.0, arc);
    }
    let current_to_desired = angle_between(current, desired);
    if remaining <= max_angle && current_to_desired <= max_angle {
        return route.direction(1.0, arc);
    }

    let mut step = (max_angle / remaining).clamp(0.0, 1.0);
    let mut best = current;
    let mut best_step = 0.0;
    for _ in 0..24 {
        if step <= 0.0 {
            break;
        }
        let candidate = route.direction(step, arc);
        if angle_between(current, candidate) <= max_angle {
            best = candidate;
            best_step = step;
            break;
        }
        step *= 0.5;
    }
    if best_step == 0.0 {
        return current;
    }

    for _ in 0..8 {
        let candidate_step = (best_step * 2.0).min(1.0);
        if candidate_step == best_step {
            break;
        }
        let candidate = route.direction(candidate_step, arc);
        if angle_between(current, candidate) > max_angle {
            break;
        }
        best = candidate;
        best_step = candidate_step;
    }
    if best_step >= 1.0 {
        route.direction(1.0, arc)
    } else {
        best
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcRotationError {
    InvalidDelta,
    DegenerateDirection,
}

/// Checked arc-constrained rotation in canonical hardpoint-local space.
///
/// * Valid (in-arc) `current`: every emitted aim stays inside the independent
///   yaw/pitch arc and the per-call motion never exceeds `max_angle` (the
///   caller's `rotation_speed * fixed_delta_seconds` budget).  Short
///   admissible great-circle paths retain the usual shortest-path behavior;
///   paths that would leave the arc use a deterministic admissible angle
///   route instead of clamping only the end.
/// * Invalid (out-of-arc) `current`: explicit budgeted recovery — the aim
///   moves at most `max_angle` toward the nearest arc boundary per call
///   instead of an unbudgeted pre-clamp snap.  The weapon solver treats such
///   ticks as no-fire until the aim has re-entered the arc, so recovery can
///   never emit an out-of-arc shot.  Once the aim is valid again, the normal
///   arc-constrained route guarantees every emitted aim in arc.
/// * An invalid zero/negative/non-finite `max_angle` is rejected with
///   [`ArcRotationError::InvalidDelta`] rather than silently clamped.
pub fn try_rotate_towards_in_arc(
    current: Vec3,
    desired: Vec3,
    max_angle: f32,
    arc: &FiringArc,
    tie_break_hint: Vec3,
) -> Result<Vec3, ArcRotationError> {
    let current = current.normalize_or_zero();
    let desired = desired.normalize_or_zero();
    if current == Vec3::ZERO || desired == Vec3::ZERO {
        return Err(ArcRotationError::DegenerateDirection);
    }
    if !max_angle.is_finite() || max_angle <= 0.0 {
        return Err(ArcRotationError::InvalidDelta);
    }
    let desired = clamp_direction_to_arc(desired, arc);
    if !arc.contains_direction(current) {
        let boundary = clamp_direction_to_arc(current, arc);
        return Ok(rotate_towards_with_hint(
            current,
            boundary,
            max_angle,
            tie_break_hint,
        ));
    }
    if direct_arc_segment_admissible(current, desired, arc, tie_break_hint) {
        let next = rotate_towards_with_hint(current, desired, max_angle, tie_break_hint);
        if arc.contains_direction(next) {
            return Ok(next);
        }
    }
    Ok(rotate_on_angle_route(current, desired, max_angle, arc))
}

/// Infallible compatibility wrapper around [`try_rotate_towards_in_arc`].
/// Invalid input (degenerate directions or an invalid delta) yields the
/// normalized current direction unchanged: an explicit no-motion result,
/// never an implicit snap.
pub fn rotate_towards_in_arc(
    current: Vec3,
    desired: Vec3,
    max_angle: f32,
    arc: &FiringArc,
    tie_break_hint: Vec3,
) -> Vec3 {
    let fallback = current.normalize_or_zero();
    try_rotate_towards_in_arc(current, desired, max_angle, arc, tie_break_hint).unwrap_or(fallback)
}
