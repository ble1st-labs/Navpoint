//! Deterministic, explicit-target weapon solving for ships and stations.
//!
//! There are no projectiles and no automatic target acquisition in this
//! module.  A mount charges only from its prioritized `EnergyState`
//! allocation; firing consumes the local stored charge, never a second raw
//! capacitor draw.  All directions stored by mounts are owner-local.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::definitions::{
    EnergyPriority, FiringArc, HardpointDefinition, WeaponDefinition,
    direction_from_local_yaw_pitch, local_yaw_pitch, validate_hardpoint_rest,
};
use crate::energy::{ConsumerId, ConsumerState, EnergyConsumerRequest};
use crate::hardpoints::{
    StationDefense, hardpoint_rest_basis, hardpoint_to_ship_direction, local_to_world_direction,
    ship_to_hardpoint_direction, world_to_local_direction,
};
use crate::modules::ModuleInventory;
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::{DockedTo, Heading, Position};

/// Common mutable view used by the ship and station solvers.
pub trait WeaponState {
    fn weapon_target(&self) -> Option<Entity>;
    fn weapon_enabled(&self) -> bool;
    fn weapon_triggered(&self) -> bool;
    fn weapon_aim_direction(&self) -> Vec3;
    fn set_weapon_aim_direction(&mut self, direction: Vec3);
    fn weapon_charge(&self) -> f32;
    fn set_weapon_charge(&mut self, charge: f32);
    fn weapon_cooldown(&self) -> f32;
    fn set_weapon_cooldown(&mut self, cooldown: f32);
    fn weapon_ammo(&self) -> u32;
    fn set_weapon_ammo(&mut self, ammo: u32);
}

impl WeaponState for crate::hardpoints::HardpointInstance {
    fn weapon_target(&self) -> Option<Entity> {
        self.target
    }

    fn weapon_enabled(&self) -> bool {
        self.enabled
    }

    fn weapon_triggered(&self) -> bool {
        self.triggered
    }

    fn weapon_aim_direction(&self) -> Vec3 {
        self.aim_direction
    }

    fn set_weapon_aim_direction(&mut self, direction: Vec3) {
        self.aim_direction = direction;
    }

    fn weapon_charge(&self) -> f32 {
        self.charge
    }

    fn set_weapon_charge(&mut self, charge: f32) {
        self.charge = charge;
    }

    fn weapon_cooldown(&self) -> f32 {
        self.cooldown_remaining
    }

    fn set_weapon_cooldown(&mut self, cooldown: f32) {
        self.cooldown_remaining = cooldown;
    }

    fn weapon_ammo(&self) -> u32 {
        self.ammo
    }

    fn set_weapon_ammo(&mut self, ammo: u32) {
        self.ammo = ammo;
    }
}

impl WeaponState for StationDefense {
    fn weapon_target(&self) -> Option<Entity> {
        self.target
    }

    fn weapon_enabled(&self) -> bool {
        self.enabled
    }

    fn weapon_triggered(&self) -> bool {
        self.triggered
    }

    fn weapon_aim_direction(&self) -> Vec3 {
        self.aim_direction
    }

    fn set_weapon_aim_direction(&mut self, direction: Vec3) {
        self.aim_direction = direction;
    }

    fn weapon_charge(&self) -> f32 {
        self.charge
    }

    fn set_weapon_charge(&mut self, charge: f32) {
        self.charge = charge;
    }

    fn weapon_cooldown(&self) -> f32 {
        self.cooldown_remaining
    }

    fn set_weapon_cooldown(&mut self, cooldown: f32) {
        self.cooldown_remaining = cooldown;
    }

    fn weapon_ammo(&self) -> u32 {
        self.ammo
    }

    fn set_weapon_ammo(&mut self, ammo: u32) {
        self.ammo = ammo;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponError {
    UnknownHardpoint,
    UnknownWeapon,
    UnsupportedOwner,
    InvalidTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSource {
    Ship,
    Station,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingShot {
    pub source: WeaponSource,
    pub owner: Entity,
    pub hardpoint_index: usize,
    pub target: Entity,
    pub weapon_id: &'static str,
    pub damage: f32,
    pub muzzle_position: Vec3,
    /// Current world firing direction.  Fixed mounts use owner forward;
    /// rotating mounts use their simulated local aim direction.
    pub direction: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireBlockReason {
    ModuleInactive,
    Disabled,
    NotTriggered,
    NoTarget,
    Docked,
    NoAmmo,
    InvalidTarget,
    OutOfRange,
    OutsideArc,
    AimTolerance,
    Cooldown,
    InsufficientCharge,
    InvalidWeapon,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeaponStep {
    pub shot: Option<PendingShot>,
    pub blocked: Option<FireBlockReason>,
    pub distance: Option<f32>,
    /// Error against the original, unclamped desired direction.  Fixed
    /// mounts deliberately leave this as `None` and do not use aim tolerance.
    pub aim_error: Option<f32>,
}

impl WeaponStep {
    fn blocked(reason: FireBlockReason) -> Self {
        Self {
            shot: None,
            blocked: Some(reason),
            distance: None,
            aim_error: None,
        }
    }
}

/// Input snapshot for one mount.  Keeping this explicit makes the solver
/// useful for headless tests as well as the ECS step.
pub struct WeaponContext {
    pub source: WeaponSource,
    pub owner: Entity,
    pub hardpoint_index: usize,
    pub owner_position: Vec3,
    pub heading: Heading,
    pub definition: &'static HardpointDefinition,
    pub weapon: &'static WeaponDefinition,
    pub module_active: bool,
    pub owner_docked: bool,
    pub target_position: Option<Vec3>,
    pub target_damageable: bool,
    pub fixed_delta_seconds: f32,
}

/// Append-only combat/station events.  This is separate from the legacy
/// exhaustive `SimulationEvent` enum so existing game match statements stay
/// source-compatible; callers can clear it explicitly just like the old log.
#[derive(Debug, Clone, PartialEq)]
pub enum CombatEvent {
    WeaponFired {
        shot: PendingShot,
    },
    HullDamaged {
        target: Entity,
        requested_damage: f32,
        applied_damage: f32,
        hull_remaining: f32,
    },
    RepairApplied {
        station: Entity,
        ship: Entity,
        hull_repaired: f32,
        module_hull_repaired: f32,
    },
    ProductionStarted {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    ProductionCompleted {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    ProductionOutputPending {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    ProductionOutputDelivered {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
}

pub type WeaponEvent = CombatEvent;
pub type StationEvent = CombatEvent;

#[derive(Resource, Debug, Default)]
pub struct CombatEvents {
    pub items: Vec<CombatEvent>,
}

impl CombatEvents {
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Drain events in emission order.  Until this explicit ownership transfer
    /// (or `clear`) the stream remains append-only; steps never drop old events.
    pub fn drain(&mut self) -> std::vec::Drain<'_, CombatEvent> {
        self.items.drain(..)
    }
}

pub fn push_combat_event(world: &mut World, event: CombatEvent) {
    world.init_resource::<CombatEvents>();
    world.resource_mut::<CombatEvents>().items.push(event);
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

fn energy_boundary_tolerance(required: f32, nominal_energy: f32) -> f32 {
    let scale = required.abs().max(nominal_energy.abs());
    if scale == 0.0 || !scale.is_finite() {
        0.0
    } else {
        // Sixteen ulps covers accumulated fixed-step summation without
        // turning a meaningful energy shortfall into a free charge.
        f32::EPSILON * scale * 16.0
    }
}

fn time_boundary_tolerance(seconds: f32, fixed_delta_seconds: f32) -> f32 {
    let scale = seconds.abs().max(fixed_delta_seconds.abs());
    if scale == 0.0 || !scale.is_finite() {
        0.0
    } else {
        f32::EPSILON * scale * 16.0
    }
}

fn aim_within_tolerance(error: f32, tolerance: f32) -> bool {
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
    let pitch_limit = if arc.pitch_half_angle.is_finite() {
        arc.pitch_half_angle.max(0.0)
    } else {
        0.0
    };
    let clamped_yaw = yaw.clamp(-yaw_limit, yaw_limit);
    let clamped_pitch = pitch.clamp(-pitch_limit, pitch_limit);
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
        // A near-antipodal but nonzero cross product already defines the
        // shortest-axis direction; do not replace it with an unrelated hint.
        return axis;
    }
    // Only a truly zero cross product needs the deterministic antipodal
    // tie-break hint, with cardinal fallbacks for a parallel hint.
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
    // Degenerate input is a no-motion case, never an implicit snap to a
    // default direction.  In particular zero current + zero max_angle must
    // not manufacture an aim vector.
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
    // Rodrigues' formula; axis is perpendicular to current for the normal
    // shortest-path case and for the explicit antipodal tie-break.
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
        // Route selection checks the raw path.  This final clamp only removes
        // trigonometric roundoff at an inclusive boundary; it is not used as
        // a substitute for finding an admissible route.
        clamp_direction_to_arc(self.raw_direction(t), arc)
    }

    fn admissible(self, arc: &FiringArc) -> bool {
        // Deterministic dense checking is used only to choose between direct
        // great-circle and angle-space routes.  Every emitted direction is
        // additionally clamped to the inclusive arc before it is stored.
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
    let pitch_limit = if arc.pitch_half_angle.is_finite() {
        arc.pitch_half_angle.max(0.0)
    } else {
        0.0
    };
    let start_yaw = current_yaw.clamp(-yaw_limit, yaw_limit);
    let start_pitch = current_pitch.clamp(-pitch_limit, pitch_limit);
    let end_yaw = desired_yaw.clamp(-yaw_limit, yaw_limit);
    let end_pitch = desired_pitch.clamp(-pitch_limit, pitch_limit);
    let direct = AngleRoute {
        start_yaw,
        start_pitch,
        delta_yaw: end_yaw - start_yaw,
        delta_pitch: end_pitch - start_pitch,
    };

    // Usually the direct angle interval is the only admissible route (for
    // example -2.1 -> +2.1 in the standard arc).  For a full/wide arc, also
    // consider the wrapped interval and select the shorter admissible one.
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

    // Move by arc length rather than by a wrapped endpoint angle.  This is
    // important for a legal route longer than PI, where acos(dot) alone would
    // select the inadmissible short way around the back of the mount.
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

    // Use the available rotation budget without ever exceeding it.  The
    // route is recomputed from the new current aim on the next fixed tick, so
    // there is no endpoint-reclamp stall or hidden route state.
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
    /// Zero, negative, or non-finite angular budget.
    InvalidDelta,
    /// Zero or non-finite current/desired direction.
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
        // Budgeted recovery toward the nearest in-arc boundary.  This is a
        // normal shortest-path rotation and therefore never exceeds
        // `max_angle`; repeated calls strictly approach the boundary, so an
        // invalid aim re-enters the arc eventually instead of stalling.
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

fn valid_weapon(weapon: &WeaponDefinition) -> bool {
    [
        weapon.charge_time_seconds,
        weapon.cooldown_seconds,
        weapon.damage,
        weapon.charge_energy,
        weapon.shot_energy,
        weapon.required_charge_energy(),
    ]
    .iter()
    .all(|value| value.is_finite() && *value >= 0.0)
        && weapon.damage > 0.0
}

fn basic_charge_gate<S: WeaponState>(
    state: &S,
    context: &WeaponContext,
) -> Result<(), FireBlockReason> {
    if validate_hardpoint_rest(context.definition).is_err() {
        return Err(FireBlockReason::InvalidWeapon);
    }
    if !context.module_active {
        return Err(FireBlockReason::ModuleInactive);
    }
    if !state.weapon_enabled() {
        return Err(FireBlockReason::Disabled);
    }
    if !state.weapon_triggered() {
        return Err(FireBlockReason::NotTriggered);
    }
    if context.owner_docked {
        return Err(FireBlockReason::Docked);
    }
    if state.weapon_ammo() == 0 {
        return Err(FireBlockReason::NoAmmo);
    }
    let Some(target) = state.weapon_target() else {
        return Err(FireBlockReason::NoTarget);
    };
    if target == context.owner || context.target_position.is_none() {
        return Err(FireBlockReason::InvalidTarget);
    }
    // Destroyed or incoherent targets are not valid new charge/shot targets.
    // Already-collected volleys are handled separately by `apply_volley`.
    if !context.target_damageable {
        return Err(FireBlockReason::InvalidTarget);
    }
    if !valid_weapon(context.weapon) {
        return Err(FireBlockReason::InvalidWeapon);
    }
    Ok(())
}

/// Basic conditions for requesting charge.  Range, actual-target arc, aim
/// error, target hull, and cooldown are firing gates, not reasons to discard
/// already stored charge.  Thus a turret may finish charging while tracking
/// or cooling down, but cannot fire until every firing gate passes.
pub fn charge_request_for_state<S: WeaponState>(
    state: &S,
    context: &WeaponContext,
    consumer_id: ConsumerId,
    definition_order: usize,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    if basic_charge_gate(state, context).is_err()
        || !fixed_delta_seconds.is_finite()
        || fixed_delta_seconds <= 0.0
    {
        return None;
    }
    let required = context.weapon.required_charge_energy();
    let current = state.weapon_charge();
    if !required.is_finite()
        || required < 0.0
        || !current.is_finite()
        || current < 0.0
        || current >= required
        || required == 0.0
    {
        return None;
    }
    let remaining = required - current;
    let dt = fixed_delta_seconds;
    let nominal_rate = if context.weapon.charge_time_seconds > 0.0 {
        // This is charge_energy/charge_time for every current definition;
        // nonzero shot_energy is folded into the same allocation ledger.
        required / context.weapon.charge_time_seconds
    } else {
        remaining / dt
    };
    let nominal_energy = if context.weapon.charge_time_seconds > 0.0 {
        nominal_rate * dt
    } else {
        remaining
    };
    // At a exact fixed-step boundary, accumulated f32 additions can leave a
    // few-ulps remainder.  Request that remainder in this tick rather than
    // adding an extra tick.  The exact override keeps the capacitor ledger in
    // lockstep with the local charge store; partial allocations still advance
    // only by energy actually allocated.
    let tolerance = energy_boundary_tolerance(required, nominal_energy);
    let requested_energy = if remaining <= nominal_energy + tolerance {
        remaining
    } else {
        nominal_energy
    };
    let requested_rate = requested_energy / dt;
    if !requested_rate.is_finite()
        || requested_rate <= 0.0
        || !requested_energy.is_finite()
        || requested_energy <= 0.0
    {
        return None;
    }
    Some(
        EnergyConsumerRequest::new(
            consumer_id,
            EnergyPriority::WeaponsDefense,
            definition_order,
            requested_rate,
        )
        .with_exact_energy(requested_energy),
    )
}

/// Add exactly the energy allocated by `EnergyState` to a mount's local
/// store.  No capacitor mutation occurs here.
pub fn apply_allocated_charge<S: WeaponState>(
    state: &mut S,
    weapon: &WeaponDefinition,
    allocated_energy: f32,
) {
    if !allocated_energy.is_finite() || allocated_energy <= 0.0 {
        return;
    }
    let required = weapon.required_charge_energy();
    if !required.is_finite() || required <= 0.0 {
        state.set_weapon_charge(0.0);
        return;
    }
    let current = if state.weapon_charge().is_finite() {
        state.weapon_charge().max(0.0)
    } else {
        0.0
    };
    let remaining = (required - current).max(0.0);
    let next = (current + allocated_energy).min(required);
    // The request is capped to the exact remaining energy.  If that whole
    // remainder was allocated, assign the exact boundary even when the final
    // f32 addition rounds one ulp below it.  A partial allocation never gets
    // this snap and therefore cannot create charge from nothing.
    let reached = allocated_energy >= remaining || next >= required;
    state.set_weapon_charge(if reached { required } else { next });
}

fn target_hull(world: &World, target: Entity) -> Option<(f32, f32)> {
    if let Some(state) = world.get::<ShipState>(target) {
        return Some((state.hull, state.hull_max));
    }
    world
        .get::<StationHull>(target)
        .map(|state| (state.hull, state.hull_max))
}

fn target_is_damageable(world: &World, target: Entity) -> bool {
    target_hull(world, target).is_some_and(|(hull, hull_max)| {
        hull.is_finite() && hull_max.is_finite() && hull > 0.0 && hull_max > 0.0 && hull <= hull_max
    })
}

#[derive(Debug, Clone, Copy)]
struct MountIdentity {
    source: WeaponSource,
    owner: Entity,
    hardpoint_index: usize,
}

fn context_for_mount(
    world: &World,
    identity: MountIdentity,
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    module_active: bool,
    target: Option<Entity>,
    fixed_delta_seconds: f32,
) -> WeaponContext {
    let target_position = target
        .and_then(|entity| world.get::<Position>(entity))
        .map(|p| p.0);
    let target_damageable = target.is_some_and(|entity| target_is_damageable(world, entity));
    WeaponContext {
        source: identity.source,
        owner: identity.owner,
        hardpoint_index: identity.hardpoint_index,
        owner_position: world
            .get::<Position>(identity.owner)
            .map_or(Vec3::ZERO, |p| p.0),
        heading: world
            .get::<Heading>(identity.owner)
            .copied()
            .unwrap_or_else(|| Heading::new(0.0, 0.0)),
        definition,
        weapon,
        module_active,
        owner_docked: identity.source == WeaponSource::Ship
            && world.get::<DockedTo>(identity.owner).is_some(),
        target_position,
        target_damageable,
        fixed_delta_seconds,
    }
}

/// Build only explicit, basic-condition charge requests for one ship.
pub fn ship_weapon_charge_requests(
    world: &World,
    ship: Entity,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    let Some(state) = world.get::<ShipState>(ship) else {
        return Vec::new();
    };
    let Some(inventory) = world.get::<ModuleInventory>(ship) else {
        return Vec::new();
    };
    let class = state.class;
    let mut requests = Vec::new();
    for (index, hardpoint) in inventory.hardpoints.iter().enumerate() {
        let Some(module_id) = hardpoint.module_instance_id else {
            continue;
        };
        let Some(module) = inventory.module(module_id) else {
            continue;
        };
        let Some(weapon) = module.definition.weapon else {
            continue;
        };
        let Some(definition) = class.hardpoint_definitions.get(hardpoint.definition_index) else {
            continue;
        };
        let context = context_for_mount(
            world,
            MountIdentity {
                source: WeaponSource::Ship,
                owner: ship,
                hardpoint_index: index,
            },
            definition,
            weapon,
            module.active,
            hardpoint.target,
            fixed_delta_seconds,
        );
        if let Some(request) = charge_request_for_state(
            hardpoint,
            &context,
            ConsumerId::Hardpoint(ship, index),
            module.definition.definition_order,
            fixed_delta_seconds,
        ) {
            requests.push(request);
        }
    }
    requests
}

/// Build the station defense charge request using the same basic gate and
/// rate calculation as ship weapons.
pub fn station_weapon_charge_requests(
    world: &World,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    let Some(defense) = world.get::<StationDefense>(station) else {
        return Vec::new();
    };
    let Some(definition) = defense.definition else {
        return Vec::new();
    };
    let Some(module_id) = defense.module_instance_id else {
        return Vec::new();
    };
    let Some(inventory) = world.get::<crate::modules::StationModuleInventory>(station) else {
        return Vec::new();
    };
    let Some(module) = inventory.module(module_id) else {
        return Vec::new();
    };
    let Some(weapon) = module.definition.weapon else {
        return Vec::new();
    };
    let context = context_for_mount(
        world,
        MountIdentity {
            source: WeaponSource::Station,
            owner: station,
            hardpoint_index: defense.definition_index,
        },
        definition,
        weapon,
        module.active,
        defense.target,
        fixed_delta_seconds,
    );
    charge_request_for_state(
        defense,
        &context,
        ConsumerId::StationDefense(station),
        module.definition.definition_order,
        fixed_delta_seconds,
    )
    .into_iter()
    .collect()
}

pub fn apply_ship_charge_allocations(world: &mut World, ship: Entity, consumers: &[ConsumerState]) {
    let Some(mut inventory) = world.get::<ModuleInventory>(ship).cloned() else {
        return;
    };
    let Some(state) = world.get::<ShipState>(ship).map(|state| state.class) else {
        return;
    };
    let mount_weapons = inventory
        .hardpoints
        .iter()
        .map(|hardpoint| {
            let weapon = hardpoint
                .module_instance_id
                .and_then(|module_id| inventory.module(module_id))
                .and_then(|module| module.definition.weapon);
            (hardpoint.definition_index, weapon)
        })
        .collect::<Vec<_>>();
    for (index, hardpoint) in inventory.hardpoints.iter_mut().enumerate() {
        let Some(consumer) = consumers
            .iter()
            .find(|consumer| consumer.id == ConsumerId::Hardpoint(ship, index))
        else {
            continue;
        };
        let (definition_index, weapon) = mount_weapons[index];
        let Some(weapon) = weapon else {
            continue;
        };
        // Keep the class association explicit for content tools and avoid a
        // stale definition index silently selecting another weapon's arc.
        if state.hardpoint_definitions.get(definition_index).is_none() {
            continue;
        }
        apply_allocated_charge(hardpoint, weapon, consumer.allocated_energy);
    }
    world.entity_mut(ship).insert(inventory);
}

pub fn apply_station_charge_allocations(
    world: &mut World,
    station: Entity,
    consumers: &[ConsumerState],
) {
    let Some(mut defense) = world.get::<StationDefense>(station).cloned() else {
        return;
    };
    let Some(consumer) = consumers
        .iter()
        .find(|consumer| consumer.id == ConsumerId::StationDefense(station))
    else {
        return;
    };
    let Some(module_id) = defense.module_instance_id else {
        return;
    };
    let Some(inventory) = world.get::<crate::modules::StationModuleInventory>(station) else {
        return;
    };
    let Some(module) = inventory.module(module_id) else {
        return;
    };
    let Some(weapon) = module.definition.weapon else {
        return;
    };
    apply_allocated_charge(&mut defense, weapon, consumer.allocated_energy);
    world.entity_mut(station).insert(defense);
}

/// Passive cooldown advancement happens once, before request construction.
/// Charge itself has no independent timer and advances only by allocation.
/// An invalid (non-finite or non-positive) delta is rejected explicitly: the
/// cooldown is left completely untouched instead of running the clearing
/// logic with a zero delta.
pub fn advance_weapon_cooldown<S: WeaponState>(state: &mut S, fixed_delta_seconds: f32) {
    if !fixed_delta_seconds.is_finite() || fixed_delta_seconds <= 0.0 {
        return;
    }
    let dt = fixed_delta_seconds;
    let current = state.weapon_cooldown();
    let next = if !current.is_finite() {
        0.0
    } else if current <= dt + time_boundary_tolerance(current, dt) {
        // Exact-remainder accounting for values such as 0.1 seconds at 60 Hz:
        // six subtractions may leave a few-ulps residue, not a seventh tick.
        0.0
    } else {
        (current - dt).max(0.0)
    };
    state.set_weapon_cooldown(next);
}

pub fn advance_ship_weapon_timers(world: &mut World, ship: Entity, fixed_delta_seconds: f32) {
    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(ship) {
        for hardpoint in &mut inventory.hardpoints {
            advance_weapon_cooldown(hardpoint, fixed_delta_seconds);
        }
    }
}

pub fn advance_station_weapon_timers(world: &mut World, station: Entity, fixed_delta_seconds: f32) {
    if let Some(mut defense) = world.get_mut::<StationDefense>(station) {
        advance_weapon_cooldown(&mut *defense, fixed_delta_seconds);
    }
}

/// Solve one mount and, if every gate passes, mutate only its local shot
/// state and return a pending shot.  Hull damage is deliberately deferred to
/// [`apply_volley`].
pub fn solve_weapon<S: WeaponState>(state: &mut S, context: &WeaponContext) -> WeaponStep {
    if let Err(reason) = basic_charge_gate(state, context) {
        return WeaponStep::blocked(reason);
    }
    let Some(target) = state.weapon_target() else {
        return WeaponStep::blocked(FireBlockReason::NoTarget);
    };
    let Some(target_position) = context.target_position else {
        return WeaponStep::blocked(FireBlockReason::InvalidTarget);
    };
    let muzzle_position = crate::hardpoints::muzzle_world_position(
        context.owner_position,
        context.heading,
        context.definition,
    );
    let offset = target_position - muzzle_position;
    let distance = offset.length();
    if !distance.is_finite() || distance <= 0.0 {
        return WeaponStep::blocked(FireBlockReason::InvalidTarget);
    }
    let desired_world = offset / distance;
    let desired_ship = world_to_local_direction(desired_world, context.heading).normalize_or_zero();
    let desired_local = ship_to_hardpoint_direction(desired_ship, context.definition);
    let rotating = context.definition.is_rotating();
    let mut aim_error = None;
    let mut firing_local = Vec3::NEG_Z;
    let mut aim_recovering = false;

    if rotating {
        let arc = &context.definition.firing_arc;
        let clamped_local = clamp_direction_to_arc(desired_local, arc);
        let current = state.weapon_aim_direction().normalize_or_zero();
        let current_local = ship_to_hardpoint_direction(current, context.definition);
        let max_angle = context.definition.rotation_speed * context.fixed_delta_seconds;
        let hint_ship = hardpoint_rest_basis(context.definition.local_direction).0;
        let hint = ship_to_hardpoint_direction(hint_ship, context.definition);
        // An aim that starts the tick outside the arc is invalid: it recovers
        // under the rotation budget (never an unbudgeted snap) and this tick
        // is explicitly no-fire, even when the target itself lies in arc.
        aim_recovering = !arc.contains_direction(current_local);
        let next_local = rotate_towards_in_arc(current_local, clamped_local, max_angle, arc, hint);
        let next = hardpoint_to_ship_direction(next_local, context.definition);
        state.set_weapon_aim_direction(next);
        let error = angle_between(next, desired_ship);
        aim_error = Some(error);
        firing_local = next;
    }

    let mut result = WeaponStep {
        shot: None,
        blocked: None,
        distance: Some(distance),
        aim_error,
    };
    if aim_recovering {
        result.blocked = Some(FireBlockReason::OutsideArc);
        return result;
    }
    if !range_within_arc(&context.definition.firing_arc, distance) {
        result.blocked = Some(FireBlockReason::OutOfRange);
        return result;
    }
    if !context
        .definition
        .firing_arc
        .contains_local_direction(desired_local, distance)
    {
        result.blocked = Some(FireBlockReason::OutsideArc);
        return result;
    }
    if rotating
        && !aim_error
            .is_some_and(|error| aim_within_tolerance(error, context.definition.aim_tolerance))
    {
        result.blocked = Some(FireBlockReason::AimTolerance);
        return result;
    }
    let cooldown = state.weapon_cooldown();
    if !cooldown.is_finite()
        || cooldown > time_boundary_tolerance(cooldown, context.fixed_delta_seconds)
    {
        result.blocked = Some(FireBlockReason::Cooldown);
        return result;
    }
    let required = context.weapon.required_charge_energy();
    let charge = state.weapon_charge();
    if !required.is_finite() || required < 0.0 || !charge.is_finite() || charge < required {
        result.blocked = Some(FireBlockReason::InsufficientCharge);
        return result;
    }
    if !context.target_damageable {
        result.blocked = Some(FireBlockReason::InvalidTarget);
        return result;
    }

    let ammo = state.weapon_ammo().saturating_sub(1);
    state.set_weapon_ammo(ammo);
    state.set_weapon_charge((charge - required).max(0.0));
    state.set_weapon_cooldown(context.weapon.cooldown_seconds.max(0.0));
    let direction = if rotating {
        local_to_world_direction(firing_local, context.heading)
    } else {
        // FixedForward and External fixed weapons never rotate and never
        // require zero aim error; their own actual-target arc is the gate.
        local_to_world_direction(Vec3::NEG_Z, context.heading)
    };
    result.shot = Some(PendingShot {
        source: context.source,
        owner: context.owner,
        hardpoint_index: context.hardpoint_index,
        target,
        weapon_id: context.weapon.id,
        damage: context.weapon.damage,
        muzzle_position,
        direction,
    });
    result
}

/// Solve all occupied mounts on one ship in vector order, then commit the
/// inventory once.  No hull is changed until the stable volley is applied.
pub fn solve_ship_weapons(
    world: &mut World,
    ship: Entity,
    fixed_delta_seconds: f32,
    shots: &mut Vec<PendingShot>,
) {
    let Some(class) = world.get::<ShipState>(ship).map(|state| state.class) else {
        return;
    };
    let Some(mut inventory) = world.get::<ModuleInventory>(ship).cloned() else {
        return;
    };
    for index in 0..inventory.hardpoints.len() {
        let hardpoint = &inventory.hardpoints[index];
        let Some(module_id) = hardpoint.module_instance_id else {
            continue;
        };
        let Some(module) = inventory.module(module_id) else {
            continue;
        };
        let Some(weapon) = module.definition.weapon else {
            continue;
        };
        let Some(definition) = class.hardpoint_definitions.get(hardpoint.definition_index) else {
            continue;
        };
        let target = hardpoint.target;
        let module_active = module.active;
        let context = context_for_mount(
            world,
            MountIdentity {
                source: WeaponSource::Ship,
                owner: ship,
                hardpoint_index: index,
            },
            definition,
            weapon,
            module_active,
            target,
            fixed_delta_seconds,
        );
        let result = solve_weapon(&mut inventory.hardpoints[index], &context);
        if let Some(shot) = result.shot {
            shots.push(shot);
        }
    }
    world.entity_mut(ship).insert(inventory);
}

/// Station defense entry point using the exact same [`solve_weapon`] path.
pub fn solve_station_weapons(
    world: &mut World,
    station: Entity,
    fixed_delta_seconds: f32,
    shots: &mut Vec<PendingShot>,
) {
    let Some(mut defense) = world.get::<StationDefense>(station).cloned() else {
        return;
    };
    let Some(definition) = defense.definition else {
        return;
    };
    let Some(module_id) = defense.module_instance_id else {
        return;
    };
    let Some(inventory) = world.get::<crate::modules::StationModuleInventory>(station) else {
        return;
    };
    let Some(module) = inventory.module(module_id) else {
        return;
    };
    let Some(weapon) = module.definition.weapon else {
        return;
    };
    let context = context_for_mount(
        world,
        MountIdentity {
            source: WeaponSource::Station,
            owner: station,
            hardpoint_index: defense.definition_index,
        },
        definition,
        weapon,
        module.active,
        defense.target,
        fixed_delta_seconds,
    );
    let result = solve_weapon(&mut defense, &context);
    if let Some(shot) = result.shot {
        shots.push(shot);
    }
    world.entity_mut(station).insert(defense);
}

/// Apply a stable volley.  Shots are collected before any hull mutation;
/// damage for each target is summed in first-seen order and applied once, so
/// simultaneous shots cannot depend on hash iteration or clamping order.
pub fn apply_volley(world: &mut World, shots: &[PendingShot]) {
    if shots.is_empty() {
        return;
    }
    let mut totals: Vec<(Entity, f32)> = Vec::new();
    world.init_resource::<CombatEvents>();
    for shot in shots {
        world
            .resource_mut::<CombatEvents>()
            .items
            .push(CombatEvent::WeaponFired { shot: *shot });
        if let Some((_, total)) = totals.iter_mut().find(|(target, _)| *target == shot.target) {
            *total += shot.damage;
        } else {
            totals.push((shot.target, shot.damage));
        }
    }

    for (target, requested_damage) in totals {
        let Some((old_hull, hull_max)) = target_hull(world, target) else {
            continue;
        };
        if !old_hull.is_finite()
            || !hull_max.is_finite()
            || hull_max < 0.0
            || !requested_damage.is_finite()
            || requested_damage <= 0.0
        {
            continue;
        }
        let new_hull = (old_hull - requested_damage).max(0.0).min(hull_max);
        let applied_damage = (old_hull - new_hull).max(0.0);
        if let Some(mut state) = world.get_mut::<ShipState>(target) {
            state.hull = new_hull;
        } else if let Some(mut state) = world.get_mut::<StationHull>(target) {
            state.hull = new_hull;
        } else {
            continue;
        }
        // WeaponFired events above still describe an already-collected
        // simultaneous volley, but a zero-applied-damage hull event is noise
        // and must not make a destroyed target look newly damageable.
        if applied_damage > 0.0 {
            push_combat_event(
                world,
                CombatEvent::HullDamaged {
                    target,
                    requested_damage,
                    applied_damage,
                    hull_remaining: new_hull,
                },
            );
        }
    }
}

/// Public read-only hull view used by tests and the later game HUD.
pub fn hull_state(world: &World, entity: Entity) -> Option<(f32, f32)> {
    target_hull(world, entity)
}
