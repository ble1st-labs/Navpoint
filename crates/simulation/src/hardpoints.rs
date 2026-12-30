//! Ordered hardpoint runtime state and explicit local/world coordinate helpers.
//!
//! Ordered mount state and explicit local/world coordinate helpers.  Target
//! acquisition is never performed here; the combat solver consumes only the
//! explicit state in these instances.

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::Heading;
use crate::definitions::{HardpointDefinition, WeaponDefinition, validate_hardpoint_rest};

/// Mutable state for one entry in a ship's deterministic hardpoint array.
///
/// `aim_direction` is always a normalized **ship-local** direction in the
/// -Z-forward/+Y-up/+X-right basis, not a world direction.  `target` is an
/// optional explicit entity assignment; `auto_acquire` is false by default and
/// is never changed by the core step.
#[derive(Debug, Clone, PartialEq)]
pub struct HardpointInstance {
    pub definition_index: usize,
    pub module_instance_id: Option<u64>,
    pub aim_direction: Vec3,
    pub target: Option<Entity>,
    /// What a turret, point defense or mining beam chose for itself this step,
    /// see [`crate::fire_control`].  Not saved.
    pub auto_target: Option<Entity>,
    pub auto_acquire: bool,
    /// Hardpoint-level enable gate, independent of `ModuleInstance::active`.
    pub enabled: bool,
    /// Explicit manual trigger gate.  It is persistent until changed by a
    /// command, so a held trigger can charge and fire on later ticks.
    pub triggered: bool,
    /// Energy units already allocated into this mount's local charge store.
    pub charge: f32,
    pub cooldown_remaining: f32,
    pub ammo: u32,
    /// Rounds of the next ammunition batch made so far while docked.
    pub reload_progress: f32,
    /// Ore a mining beam has worked loose but not yet moved, below one unit
    /// after each pulse.
    pub mining_buffer: f32,
}

impl HardpointInstance {
    pub fn new(definition_index: usize, definition: &HardpointDefinition) -> Self {
        Self {
            definition_index,
            module_instance_id: None,
            aim_direction: normalized_local_direction(definition.local_direction),
            target: None,
            auto_target: None,
            auto_acquire: false,
            enabled: false,
            triggered: false,
            charge: 0.0,
            cooldown_remaining: 0.0,
            ammo: 0,
            reload_progress: 0.0,
            mining_buffer: 0.0,
        }
    }

    pub fn occupant(&self) -> Option<u64> {
        self.module_instance_id
    }

    pub fn is_occupied(&self) -> bool {
        self.module_instance_id.is_some()
    }

    pub const fn is_triggered(&self) -> bool {
        self.triggered
    }

    pub fn set_triggered(&mut self, triggered: bool) {
        self.triggered = triggered;
    }

    pub fn is_rotating(&self, definition: &HardpointDefinition) -> bool {
        definition.is_rotating()
    }

    pub fn reset(&mut self, definition: &HardpointDefinition) {
        self.module_instance_id = None;
        self.aim_direction = normalized_local_direction(definition.local_direction);
        self.target = None;
        self.auto_target = None;
        self.auto_acquire = false;
        self.enabled = false;
        self.triggered = false;
        self.charge = 0.0;
        self.cooldown_remaining = 0.0;
        self.ammo = 0;
        self.reload_progress = 0.0;
        self.mining_buffer = 0.0;
    }

    pub fn install_weapon_state(
        &mut self,
        module_instance_id: u64,
        weapon: Option<&WeaponDefinition>,
        active: bool,
        definition: &HardpointDefinition,
    ) {
        self.module_instance_id = Some(module_instance_id);
        self.aim_direction = normalized_local_direction(definition.local_direction);
        self.target = None;
        self.auto_target = None;
        self.auto_acquire = false;
        self.enabled = active;
        self.triggered = false;
        self.charge = 0.0;
        self.cooldown_remaining = 0.0;
        self.ammo = weapon.map_or(0, |weapon| weapon.ammo_capacity);
        self.reload_progress = 0.0;
        self.mining_buffer = 0.0;
    }

    /// Angle between two local directions in radians.  This is a geometry
    /// helper only; it does not make a weapon ready to fire.
    pub fn aim_error(&self, desired_local_direction: Vec3) -> f32 {
        let desired = desired_local_direction.normalize_or_zero();
        if desired == Vec3::ZERO || self.aim_direction == Vec3::ZERO {
            return core::f32::consts::PI;
        }
        self.aim_direction.dot(desired).clamp(-1.0, 1.0).acos()
    }
}

/// Station defense uses the same runtime contract as a ship hardpoint while
/// retaining the original single-mount public fields.  It is intentionally
/// inert by default: no target, enable, trigger, or automatic acquisition is
/// implied by spawning a station.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct StationDefense {
    pub enabled: bool,
    pub auto_acquire: bool,
    pub target: Option<Entity>,
    /// Station-local direction using the same -Z/+Y/+X convention.
    pub aim_direction: Vec3,
    pub definition_index: usize,
    /// Legacy continuous-demand view.  Weapon charging uses the prioritized
    /// `StationDefense` consumer request instead of this raw field.
    pub energy_demand: f32,
    pub triggered: bool,
    pub charge: f32,
    pub cooldown_remaining: f32,
    pub ammo: u32,
    pub module_instance_id: Option<u64>,
    /// The station mount definition is runtime association, not mutable
    /// definition state.  `None` is the inert legacy/default value.
    pub definition: Option<&'static HardpointDefinition>,
}

impl StationDefense {
    pub fn new(definition: &'static HardpointDefinition, module_instance_id: u64) -> Self {
        Self {
            enabled: false,
            auto_acquire: false,
            target: None,
            aim_direction: normalized_local_direction(definition.local_direction),
            definition_index: 0,
            energy_demand: 0.0,
            triggered: false,
            charge: 0.0,
            cooldown_remaining: 0.0,
            ammo: definition.weapon.map_or(0, |weapon| weapon.ammo_capacity),
            module_instance_id: Some(module_instance_id),
            definition: Some(definition),
        }
    }

    pub fn with_definition(
        definition: &'static HardpointDefinition,
        module_instance_id: u64,
    ) -> Self {
        Self::new(definition, module_instance_id)
    }
}

impl Default for StationDefense {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_acquire: false,
            target: None,
            aim_direction: Vec3::NEG_Z,
            definition_index: 0,
            energy_demand: 0.0,
            triggered: false,
            charge: 0.0,
            cooldown_remaining: 0.0,
            ammo: 0,
            module_instance_id: None,
            definition: None,
        }
    }
}

pub fn hardpoint_rest_is_valid(definition: &HardpointDefinition) -> bool {
    validate_hardpoint_rest(definition).is_ok()
}

pub fn normalized_local_direction(direction: Vec3) -> Vec3 {
    let normalized = direction.normalize_or_zero();
    if normalized == Vec3::ZERO {
        Vec3::NEG_Z
    } else {
        normalized
    }
}

/// Transform a ship-local direction to world space using the same yaw/pitch
/// convention as `Heading::forward`.
pub fn local_to_world_direction(local: Vec3, heading: Heading) -> Vec3 {
    let (sin_pitch, cos_pitch) = heading.pitch.sin_cos();
    let (sin_yaw, cos_yaw) = heading.yaw.sin_cos();

    // Roll about local Z first, then pitch about local X, then yaw.  With zero angles this
    // maps local -Z to world -Z and local +Y to world +Y exactly.
    let local = Quat::from_rotation_z(heading.roll) * local;
    let pitched = Vec3::new(
        local.x,
        cos_pitch * local.y - sin_pitch * local.z,
        sin_pitch * local.y + cos_pitch * local.z,
    );
    Vec3::new(
        cos_yaw * pitched.x + sin_yaw * pitched.z,
        pitched.y,
        -sin_yaw * pitched.x + cos_yaw * pitched.z,
    )
}

/// Inverse of [`local_to_world_direction`].  The returned vector is in the
/// ship-local -Z/+Y/+X basis and is suitable for `FiringArc` checks.
pub fn world_to_local_direction(world: Vec3, heading: Heading) -> Vec3 {
    let (sin_yaw, cos_yaw) = heading.yaw.sin_cos();
    let unyawed = Vec3::new(
        cos_yaw * world.x - sin_yaw * world.z,
        world.y,
        sin_yaw * world.x + cos_yaw * world.z,
    );
    let (sin_pitch, cos_pitch) = heading.pitch.sin_cos();
    Quat::from_rotation_z(-heading.roll)
        * Vec3::new(
            unyawed.x,
            cos_pitch * unyawed.y + sin_pitch * unyawed.z,
            -sin_pitch * unyawed.y + cos_pitch * unyawed.z,
        )
}

/// Muzzle position in world space.  The local offset is rotated with the
/// ship, so a fixed weapon's muzzle remains rigidly attached to the hull.
pub fn muzzle_world_position(
    ship_position: Vec3,
    heading: Heading,
    definition: &HardpointDefinition,
) -> Vec3 {
    ship_position + local_to_world_direction(definition.local_position, heading)
}

/// Fixed and external-fixed weapons always use ship forward.  Rotating
/// turrets and external turrets use their explicit local aim state instead.
/// This helper documents the follow-up firing basis without firing anything.
pub fn firing_direction_local(
    hardpoint: &HardpointInstance,
    definition: &HardpointDefinition,
) -> Vec3 {
    if definition.is_rotating() {
        normalized_local_direction(hardpoint.aim_direction)
    } else {
        Vec3::NEG_Z
    }
}

/// Orthonormal rest frame for a hardpoint given a rest forward direction and an
/// outward mount-normal (`up_hint`, e.g. `+Y` for dorsal decks or `±X` for 90°
/// side-wall turrets).  The returned tuple is `(right, up, forward)` in
/// ship-local coordinates.
pub fn hardpoint_rest_basis_with_up(rest_direction: Vec3, up_hint: Vec3) -> (Vec3, Vec3, Vec3) {
    let forward = normalized_local_direction(rest_direction);
    let candidate = up_hint.normalize_or_zero();
    let up_ref = if candidate != Vec3::ZERO && forward.dot(candidate).abs() < 0.999 {
        candidate
    } else if forward.dot(Vec3::Y).abs() < 0.999 {
        Vec3::Y
    } else {
        Vec3::NEG_Z
    };
    let mut right = forward.cross(up_ref).normalize_or_zero();
    if right == Vec3::ZERO {
        right = forward.cross(Vec3::X).normalize_or_zero();
    }
    if right == Vec3::ZERO {
        right = Vec3::X;
    }
    let up = right.cross(forward).normalize_or_zero();
    (right, up, forward)
}

/// Orthonormal rest frame for a hardpoint using the canonical `+Y` mount normal.
pub fn hardpoint_rest_basis(rest_direction: Vec3) -> (Vec3, Vec3, Vec3) {
    hardpoint_rest_basis_with_up(rest_direction, Vec3::Y)
}

/// Full orthonormal rest frame `(right, up, forward)` for a `HardpointDefinition`,
/// honoring both `local_direction` and `local_up` (including 90° side mounts).
pub fn hardpoint_frame_basis(definition: &HardpointDefinition) -> (Vec3, Vec3, Vec3) {
    hardpoint_rest_basis_with_up(definition.local_direction, definition.local_up)
}

/// Convert a ship-local direction into the mount's rest frame.  The returned
/// vector uses the same canonical -Z-forward/+Y-up/+X-right convention as
/// `FiringArc`, regardless of the mount's rotated rest direction or `local_up`.
pub fn ship_to_hardpoint_direction(direction: Vec3, definition: &HardpointDefinition) -> Vec3 {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return Vec3::ZERO;
    }
    // Fixed weapons have no rotated firing frame: their arc and their shot
    // are both expressed in canonical ship -Z space.  Invalid rotated fixed
    // definitions are rejected by `validate_hardpoint_rest` at mount/solve.
    if !definition.is_rotating() {
        return direction;
    }
    let (right, up, forward) = hardpoint_frame_basis(definition);
    Vec3::new(
        direction.dot(right),
        direction.dot(up),
        -direction.dot(forward),
    )
    .normalize_or_zero()
}

/// Inverse of [`ship_to_hardpoint_direction`].
pub fn hardpoint_to_ship_direction(direction: Vec3, definition: &HardpointDefinition) -> Vec3 {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return Vec3::ZERO;
    }
    if !definition.is_rotating() {
        return direction;
    }
    let (right, up, forward) = hardpoint_frame_basis(definition);
    (right * direction.x + up * direction.y - forward * direction.z).normalize_or_zero()
}

pub fn world_to_hardpoint_direction(
    direction: Vec3,
    heading: Heading,
    definition: &HardpointDefinition,
) -> Vec3 {
    ship_to_hardpoint_direction(world_to_local_direction(direction, heading), definition)
}

pub fn hardpoint_to_world_direction(
    direction: Vec3,
    heading: Heading,
    definition: &HardpointDefinition,
) -> Vec3 {
    local_to_world_direction(hardpoint_to_ship_direction(direction, definition), heading)
}

/// Inclusive range and actual-target arc check in a mount's own rest frame.
pub fn hardpoint_target_within_arc(
    definition: &HardpointDefinition,
    ship_local_target_direction: Vec3,
    distance: f32,
) -> bool {
    let local = ship_to_hardpoint_direction(ship_local_target_direction, definition);
    definition
        .firing_arc
        .contains_local_direction(local, distance)
}
