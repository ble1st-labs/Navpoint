//! Immutable M2 content definitions.
//!
//! Definitions contain no entity references and no mutable runtime state.  The
//! static tables in this module are the content boundary for the simulation;
//! instances live in [`crate::modules`], [`crate::energy`], and
//! [`crate::cargo`].
//!
//! All angles are radians, all distances are world units, masses are mass
//! units, and all energy demands/productions are energy units per second.
//! Ship-local coordinates use **-Z as forward, +Y as up, and +X as right**.
//! Consequently a hardpoint's `local_position` is a muzzle offset in that
//! basis and `local_direction` is its initial aim direction in the same basis.

use bevy_math::Vec3;
use core::ops::Deref;

use crate::goods::GOODS;
use crate::reactor::{
    HAULER_GENERATOR_LEVEL, MINER_GENERATOR_LEVEL, ReactorVariant, SCOUT_GENERATOR_LEVEL,
    STANDARD_GENERATOR_LEVEL, reactor_definition,
};
use crate::weapons::{
    AmmoDefinition, DamageModifiers, DamageType, Delivery, WeaponEffect, WeaponFamily,
    WeaponVariant,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipClassId {
    Standard,
    Scout,
    Hauler,
    Miner,
    // Built from their models, see `crate::fleet`.
    Meridian,
    Passat,
    Horizont,
    Depesche,
    Kogge,
    Galeone,
    Maulwurf,
    Sperber,
    Hornisse,
    Seeadler,
    Horst,
    Amboss,
    Zisterne,
    Schwalbe,
    Kranich,
    Albatros,
    Storch,
    Biber,
    Habicht,
    Pelikan,
    Libelle,
    Polier,
}

impl ShipClassId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Scout => "scout",
            Self::Hauler => "hauler",
            Self::Miner => "miner",
            Self::Meridian => "meridian",
            Self::Passat => "passat",
            Self::Horizont => "horizont",
            Self::Depesche => "depesche",
            Self::Kogge => "kogge",
            Self::Galeone => "galeone",
            Self::Maulwurf => "maulwurf",
            Self::Sperber => "sperber",
            Self::Hornisse => "hornisse",
            Self::Seeadler => "seeadler",
            Self::Horst => "horst",
            Self::Amboss => "amboss",
            Self::Zisterne => "zisterne",
            Self::Schwalbe => "schwalbe",
            Self::Kranich => "kranich",
            Self::Albatros => "albatros",
            Self::Storch => "storch",
            Self::Biber => "biber",
            Self::Habicht => "habicht",
            Self::Pelikan => "pelikan",
            Self::Libelle => "libelle",
            Self::Polier => "polier",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleType {
    Engine,
    Generator,
    Capacitor,
    Cargo,
    Weapon,
    Repair,
    Production,
    Defense,
    Utility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModuleSize {
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardpointType {
    /// A visible external mount.  The mounted module determines whether it is
    /// fixed or rotating; an external fixed weapon never rotates.
    External,
    /// An internal, fixed-forward weapon mount.
    FixedForward,
    /// A visible mount with finite yaw/pitch rotation.
    RotatingTurret,
    /// A visible non-weapon utility mount (mining, salvage, survey, etc.).
    Utility,
}

/// The order is intentional: it is the energy allocation priority order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EnergyPriority {
    Propulsion = 0,
    WeaponsDefense = 1,
    RepairProduction = 2,
    Other = 3,
}

impl EnergyPriority {
    pub const fn for_module(module_type: ModuleType) -> Self {
        match module_type {
            ModuleType::Engine => Self::Propulsion,
            ModuleType::Weapon | ModuleType::Defense => Self::WeaponsDefense,
            ModuleType::Repair | ModuleType::Production => Self::RepairProduction,
            ModuleType::Generator
            | ModuleType::Capacitor
            | ModuleType::Cargo
            | ModuleType::Utility => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightDefinition {
    pub acceleration: f32,
    pub max_speed: f32,
    pub brake_deceleration: f32,
    pub brake_input_deceleration: f32,
    pub turn_speed: f32,
    pub pitch_speed: f32,
    pub max_pitch: f32,
}

impl FlightDefinition {
    pub const STANDARD: Self = Self {
        acceleration: 480.0,
        max_speed: 320.0,
        brake_deceleration: 160.0,
        brake_input_deceleration: 480.0,
        turn_speed: 2.5,
        pitch_speed: 1.8,
        max_pitch: 1.2,
    };

    pub const SCOUT: Self = Self {
        acceleration: 560.0,
        max_speed: 380.0,
        brake_deceleration: 180.0,
        brake_input_deceleration: 520.0,
        turn_speed: 3.1,
        pitch_speed: 2.1,
        max_pitch: 1.25,
    };

    pub const HAULER: Self = Self {
        acceleration: 340.0,
        max_speed: 240.0,
        brake_deceleration: 120.0,
        brake_input_deceleration: 360.0,
        turn_speed: 1.7,
        pitch_speed: 1.2,
        max_pitch: 1.0,
    };

    pub const MINER: Self = Self {
        acceleration: 380.0,
        max_speed: 260.0,
        brake_deceleration: 140.0,
        brake_input_deceleration: 400.0,
        turn_speed: 1.9,
        pitch_speed: 1.3,
        max_pitch: 1.05,
    };
}

impl Default for FlightDefinition {
    fn default() -> Self {
        Self::STANDARD
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineDefinition {
    /// Idle demand is present whenever the ship is undocked, including neutral
    /// throttle.  It is not an additional brake coefficient.
    pub idle_demand: f32,
    pub thrust_demand: f32,
    pub maneuver_demand: f32,
}

impl EngineDefinition {
    pub const STANDARD: Self = Self {
        idle_demand: 6.0,
        thrust_demand: 48.0,
        maneuver_demand: 18.0,
    };

    pub const SCOUT: Self = Self {
        idle_demand: 5.0,
        thrust_demand: 40.0,
        maneuver_demand: 15.0,
    };

    pub const HAULER: Self = Self {
        idle_demand: 8.0,
        thrust_demand: 60.0,
        maneuver_demand: 20.0,
    };

    pub const MINER: Self = Self {
        idle_demand: 7.0,
        thrust_demand: 50.0,
        maneuver_demand: 18.0,
    };

    /// The exact M2 propulsion request formula.  Inputs are expected to be
    /// normalized by the controller; absolute values are used deliberately so
    /// braking and either steering direction have the same documented demand.
    pub fn propulsion_demand(&self, throttle: f32, turn: f32, pitch: f32) -> f32 {
        self.idle_demand
            + throttle.abs() * self.thrust_demand
            + (turn.abs() + pitch.abs()) * self.maneuver_demand
    }
}

impl Default for EngineDefinition {
    fn default() -> Self {
        Self::STANDARD
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShieldDefinition {
    /// Maximum 360-degree shield hit points.
    pub max_shield: f32,
    /// Maximum regeneration rate in shield HP/s when fully supplied by energy.
    pub regen_rate: f32,
    /// Energy units consumed per 1.0 shield HP regenerated.
    pub energy_per_shield: f32,
    /// Delay after taking damage before shield regeneration resumes (seconds).
    pub regen_delay_seconds: f32,
    /// Extra reboot delay added when a hit collapses the shield to 0 HP.
    pub collapse_extra_delay_seconds: f32,
}

impl ShieldDefinition {
    pub const NONE: Self = Self {
        max_shield: 0.0,
        regen_rate: 0.0,
        energy_per_shield: 0.5,
        regen_delay_seconds: 0.0,
        collapse_extra_delay_seconds: 0.0,
    };

    pub const SCOUT: Self = Self {
        max_shield: 160.0,
        regen_rate: 16.0,
        energy_per_shield: 0.5,
        regen_delay_seconds: 3.0,
        collapse_extra_delay_seconds: 3.0,
    };

    pub const STANDARD: Self = Self {
        max_shield: 260.0,
        regen_rate: 22.0,
        energy_per_shield: 0.5,
        regen_delay_seconds: 3.5,
        collapse_extra_delay_seconds: 3.0,
    };

    pub const MINER: Self = Self {
        max_shield: 650.0,
        regen_rate: 30.0,
        energy_per_shield: 0.5,
        regen_delay_seconds: 5.5,
        collapse_extra_delay_seconds: 3.0,
    };

    pub const HAULER: Self = Self {
        max_shield: 1_400.0,
        regen_rate: 45.0,
        energy_per_shield: 0.5,
        regen_delay_seconds: 6.5,
        collapse_extra_delay_seconds: 3.0,
    };
}

/// Ship-local axis-aligned bounding box (`-Z` forward, `+Y` up, `+X` right)
/// representing own-ship geometry (hull, bridge, wings, fins, silos) that
/// turrets and weapons must not clip or fire through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalAabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl LocalAabb {
    pub const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }
}

/// How far a ship turret looks below the plane it is mounted on, 10 degrees.
/// Its own hull still covers what lies behind it.
pub const SHIP_TURRET_DEPRESSION: f32 = core::f32::consts::PI / 18.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiringArc {
    pub min_range: f32,
    pub max_range: f32,
    pub yaw_half_angle: f32,
    pub pitch_half_angle: f32,
    /// Optional explicit lower pitch limit (radians). When `None`, the arc is
    /// symmetric `[-pitch_half_angle, +pitch_half_angle]`.  Ship turrets set
    /// `Some(-SHIP_TURRET_DEPRESSION)`, measured from their mounting plane.
    pub min_pitch: Option<f32>,
}

impl FiringArc {
    pub fn lower_pitch_bound(&self) -> f32 {
        match self.min_pitch {
            Some(min_pitch) => min_pitch,
            None => -self.pitch_half_angle,
        }
    }

    pub fn upper_pitch_bound(&self) -> f32 {
        self.pitch_half_angle
    }

    /// Inclusive 3D range and angular boundaries.  `yaw` and `pitch` are
    /// measured in the hardpoint-local -Z/+Y/+X basis described above.
    pub fn contains(&self, distance: f32, yaw: f32, pitch: f32) -> bool {
        let lower_pitch = self.lower_pitch_bound();
        let upper_pitch = self.upper_pitch_bound();
        distance.is_finite()
            && yaw.is_finite()
            && pitch.is_finite()
            && lower_pitch.is_finite()
            && upper_pitch.is_finite()
            && lower_pitch <= upper_pitch
            && self.contains_range(distance)
            && inclusive_angle_le(yaw.abs(), self.yaw_half_angle)
            && inclusive_ge(pitch, lower_pitch)
            && inclusive_le(pitch, upper_pitch)
    }

    /// Inclusive range with only a few-ulp allowance for geometric roundoff.
    /// This does not turn a meaningful just-outside value into a hit.
    pub fn contains_range(&self, distance: f32) -> bool {
        distance.is_finite()
            && inclusive_ge(distance, self.min_range)
            && inclusive_le(distance, self.max_range)
    }

    /// Test a direction without discarding Y.  The direction is normalized
    /// only for angle calculation; `distance` remains the full 3D distance.
    /// At the exact poles yaw is undefined, so it is deterministically zero;
    /// this lets a pure-+Y/-Y boundary be governed by the pitch arc alone.
    pub fn contains_local_direction(&self, local_direction: Vec3, distance: f32) -> bool {
        let direction = local_direction.normalize_or_zero();
        if direction == Vec3::ZERO {
            return false;
        }
        let (yaw, pitch) = local_yaw_pitch(direction);
        self.contains(distance, yaw, pitch)
    }

    /// Check only the angular part of this arc in the canonical -Z/+Y/+X
    /// frame.  Range is deliberately checked separately by the weapon solver.
    pub fn contains_direction(&self, local_direction: Vec3) -> bool {
        let direction = local_direction.normalize_or_zero();
        if direction == Vec3::ZERO {
            return false;
        }
        let (yaw, pitch) = local_yaw_pitch(direction);
        let lower_pitch = self.lower_pitch_bound();
        let upper_pitch = self.upper_pitch_bound();
        yaw.is_finite()
            && pitch.is_finite()
            && lower_pitch.is_finite()
            && upper_pitch.is_finite()
            && lower_pitch <= upper_pitch
            && inclusive_angle_le(yaw.abs(), self.yaw_half_angle)
            && inclusive_ge(pitch, lower_pitch)
            && inclusive_le(pitch, upper_pitch)
    }
}

fn roundoff_allowance(first: f32, second: f32) -> f32 {
    // Two ulps at the scale of the comparison.  An exact zero boundary gets
    // no allowance: a nonzero angle/range must not become valid merely because
    // the boundary itself is zero.
    let scale = first.abs().max(second.abs());
    if scale == 0.0 {
        0.0
    } else {
        f32::EPSILON * scale * 2.0
    }
}

fn inclusive_le(value: f32, boundary: f32) -> bool {
    value.is_finite()
        && boundary.is_finite()
        && value <= boundary + roundoff_allowance(value, boundary)
}

fn inclusive_ge(value: f32, boundary: f32) -> bool {
    value.is_finite()
        && boundary.is_finite()
        && value + roundoff_allowance(value, boundary) >= boundary
}

fn inclusive_angle_le(value: f32, boundary: f32) -> bool {
    boundary >= 0.0 && inclusive_le(value, boundary)
}

impl Default for FiringArc {
    fn default() -> Self {
        Self {
            min_range: 0.0,
            max_range: 0.0,
            yaw_half_angle: 0.0,
            pitch_half_angle: 0.0,
            min_pitch: None,
        }
    }
}

/// Canonical local angles: yaw is positive toward +X and pitch is positive
/// toward +Y.  The explicit pole case avoids `atan2(0, -0)` making a vertical
/// target appear to be behind the mount.
pub fn local_yaw_pitch(direction: Vec3) -> (f32, f32) {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return (f32::NAN, f32::NAN);
    }
    let horizontal = direction.x.hypot(direction.z);
    let yaw = if horizontal == 0.0 {
        0.0
    } else {
        direction.x.atan2(-direction.z)
    };
    let pitch = direction.y.atan2(horizontal);
    (yaw, pitch)
}

/// Direction from canonical local yaw/pitch angles.
pub fn direction_from_local_yaw_pitch(yaw: f32, pitch: f32) -> Vec3 {
    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    Vec3::new(sin_yaw * cos_pitch, sin_pitch, -cos_yaw * cos_pitch)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponDefinition {
    pub id: &'static str,
    pub family: WeaponFamily,
    pub variant: WeaponVariant,
    pub size: ModuleSize,
    pub charge_time_seconds: f32,
    pub cooldown_seconds: f32,
    /// Rounds in a full magazine; `0` for a weapon without ammunition, which
    /// never runs out.  Positive exactly when `ammo` is set.
    pub ammo_capacity: u32,
    /// What the magazine is filled with; `None` for energy weapons.
    pub ammo: Option<&'static AmmoDefinition>,
    /// Damage of one shot, before the factors of damage type and variant.  A
    /// burst or salvo counts as one shot.
    pub damage: f32,
    /// `None` only for mining beams: no factor against shield or hull.
    pub damage_type: Option<DamageType>,
    pub modifiers: DamageModifiers,
    /// Reach from the muzzle; replaces the `max_range` of the mount's arc.
    /// For mine layers it is the trigger radius of the mine.
    pub range: f32,
    pub delivery: Delivery,
    /// Rockets per salvo or pulses per burst, for behaviour and drawing.
    pub projectiles: u8,
    /// Radius of the explosion; `0` for a direct hit only.
    pub blast_radius: f32,
    pub effect: Option<WeaponEffect>,
    /// Mined units per second of a mining beam, `0` otherwise.
    pub mining_rate: f32,
    /// Whether this weapon requires a rotating external/turret mount.  Fixed
    /// weapons use false and always fire along ship forward.  Launchers also
    /// fit fixed mounts, see [`WeaponDefinition::fits_mount`].
    pub rotating: bool,
    /// Energy removed from the capacitor by the *charging* operation through
    /// the prioritized `EnergyState` allocation.  It is not drawn again at
    /// firing; the allocated amount is stored on the hardpoint instance.
    pub charge_energy: f32,
    /// Additional energy required for a shot.  Current definitions use zero:
    /// charging pays for the shot, and firing never draws from the capacitor
    /// again.  The solver folds a nonzero value into the same prioritized
    /// stored-charge ledger rather than bypassing allocation at firing.
    pub shot_energy: f32,
    /// Energy units per second the mounted weapon needs while active, on top
    /// of charging.
    pub idle_demand: f32,
}

impl WeaponDefinition {
    /// Neutral values to build on; it reaches nowhere until `range` is set.
    pub const PLAIN: Self = Self {
        id: "",
        family: WeaponFamily::PulseLaser,
        variant: WeaponVariant::Base,
        size: ModuleSize::Small,
        charge_time_seconds: 0.0,
        cooldown_seconds: 0.0,
        ammo_capacity: 0,
        ammo: None,
        damage: 0.0,
        damage_type: None,
        modifiers: DamageModifiers::NEUTRAL,
        range: 0.0,
        delivery: Delivery::Instant,
        projectiles: 1,
        blast_radius: 0.0,
        effect: None,
        mining_rate: 0.0,
        rotating: false,
        charge_energy: 0.0,
        shot_energy: 0.0,
        idle_demand: 0.0,
    };

    pub const fn charge_time(&self) -> f32 {
        self.charge_time_seconds
    }

    /// Total energy that must have been allocated into the mount's local
    /// charge store before it can fire.  For all current content this is
    /// exactly `charge_energy`, because `shot_energy` is zero.
    pub fn required_charge_energy(&self) -> f32 {
        self.charge_energy + self.shot_energy
    }

    pub const fn cooldown(&self) -> f32 {
        self.cooldown_seconds
    }

    pub const fn ammo(&self) -> u32 {
        self.ammo_capacity
    }

    /// Whether firing uses up a magazine.
    pub const fn uses_ammo(&self) -> bool {
        self.ammo_capacity > 0
    }

    pub const fn is_rotating(&self) -> bool {
        self.rotating
    }

    /// Missile, torpedo and mine launchers go on every weapon mount, all other
    /// weapons only on the kind they were built for.
    pub const fn fits_mount(&self, rotating_mount: bool) -> bool {
        self.family.is_launcher() || self.rotating == rotating_mount
    }

    /// Point defense only shoots projectiles, mines and drones; mining beams
    /// only work on asteroids.
    pub const fn targets_ships(&self) -> bool {
        !matches!(
            self.family,
            WeaponFamily::PointDefense | WeaponFamily::MiningBeam
        )
    }

    /// Factor on damage that reaches a shield.
    pub fn shield_multiplier(&self) -> f32 {
        self.damage_type.map_or(1.0, DamageType::shield_factor) * self.modifiers.shield
    }

    /// Factor on damage that reaches a hull.
    pub fn hull_multiplier(&self) -> f32 {
        self.damage_type.map_or(1.0, DamageType::hull_factor) * self.modifiers.hull
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HardpointDefinition {
    pub id: &'static str,
    pub hardpoint_type: HardpointType,
    pub local_position: Vec3,
    /// Initial/muzzle direction in ship-local coordinates (-Z forward).
    pub local_direction: Vec3,
    /// Outward mount normal ("up" / yaw axis) in ship-local coordinates.
    /// Dorsal deck mounts use `Vec3::Y`; 90° port/starboard hull-wall turrets
    /// use `Vec3::NEG_X` / `Vec3::X` so their 360° yaw sweeps bow, dorsal,
    /// stern, and ventral (-Y) without protruding below the landing belly.
    pub local_up: Vec3,
    pub accepted_module_types: &'static [ModuleType],
    pub accepted_sizes: &'static [ModuleSize],
    /// Empty means that every compatible weapon definition is accepted.
    pub accepted_weapon_ids: &'static [&'static str],
    pub firing_arc: FiringArc,
    /// Zero for fixed/external-fixed mounts; finite nonzero rad/s for
    /// RotatingTurret and external turret mounts.  This distinguishes external
    /// fixed weapons from external turrets without any runtime target state.
    pub rotation_speed: f32,
    /// Maximum aim error in radians for the later firing check.
    pub aim_tolerance: f32,
    /// Default weapon content for renderers/content tools.  Runtime occupancy
    /// and aim state never live here.
    pub weapon: Option<&'static WeaponDefinition>,
}

impl Deref for HardpointDefinition {
    type Target = FiringArc;

    fn deref(&self) -> &Self::Target {
        &self.firing_arc
    }
}

/// Slowest speed in rad/s of a turning point defense.
pub const POINT_DEFENSE_TURN_RATE: f32 = 6.0;

impl HardpointDefinition {
    pub const fn arc(&self) -> &FiringArc {
        &self.firing_arc
    }

    /// The arc this mount has with `weapon`: the angles and the minimum range
    /// are the mount's, the reach is the weapon's.
    pub const fn arc_for(&self, weapon: &WeaponDefinition) -> FiringArc {
        FiringArc {
            max_range: weapon.range,
            ..self.firing_arc
        }
    }

    /// The speed in rad/s this mount turns at with `weapon`: point defense
    /// turns at least at [`POINT_DEFENSE_TURN_RATE`] on any rotating mount.
    pub const fn turn_rate(&self, weapon: &WeaponDefinition) -> f32 {
        if matches!(weapon.family, WeaponFamily::PointDefense)
            && self.rotation_speed > 0.0
            && self.rotation_speed < POINT_DEFENSE_TURN_RATE
        {
            POINT_DEFENSE_TURN_RATE
        } else {
            self.rotation_speed
        }
    }

    pub fn accepts(&self, module: &ModuleDefinition) -> bool {
        validate_hardpoint_rest(self).is_ok()
            && self.accepted_module_types.contains(&module.module_type)
            && self.accepted_sizes.contains(&module.size)
            && module
                .compatible_hardpoint_types
                .contains(&self.hardpoint_type)
            && match (self.accepted_weapon_ids.is_empty(), module.weapon) {
                (true, _) => true,
                (false, Some(weapon)) => self.accepted_weapon_ids.contains(&weapon.id),
                (false, None) => false,
            }
            && module
                .weapon
                .is_none_or(|weapon| weapon.fits_mount(self.is_rotating()))
    }

    pub const fn is_rotating(&self) -> bool {
        matches!(self.hardpoint_type, HardpointType::RotatingTurret)
            || (matches!(self.hardpoint_type, HardpointType::External) && self.rotation_speed > 0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardpointRestError {
    NonCanonicalFixedRest,
    InvalidDirection,
}

/// Fixed weapons fire along canonical ship -Z, so a rotated fixed rest frame
/// cannot be allowed to give their arc a different meaning from their shot.
/// Rotating mounts may retain an arbitrary finite rest direction.
pub fn validate_hardpoint_rest(definition: &HardpointDefinition) -> Result<(), HardpointRestError> {
    let direction = definition.local_direction;
    if !direction.is_finite() || direction.length_squared() <= 0.0 {
        return Err(HardpointRestError::InvalidDirection);
    }
    let up = definition.local_up;
    if !up.is_finite() || up.length_squared() <= 0.0 {
        return Err(HardpointRestError::InvalidDirection);
    }
    if definition.is_rotating() {
        return Ok(());
    }
    let normalized = direction.normalize();
    if (normalized - Vec3::NEG_Z).length_squared() > 1e-12 {
        return Err(HardpointRestError::NonCanonicalFixedRest);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModuleSlotDefinition {
    pub id: &'static str,
    pub accepted_module_types: &'static [ModuleType],
    pub accepted_sizes: &'static [ModuleSize],
}

impl ModuleSlotDefinition {
    pub fn accepts(&self, module: &ModuleDefinition) -> bool {
        self.accepted_module_types.contains(&module.module_type)
            && self.accepted_sizes.contains(&module.size)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleSlot {
    Internal(usize),
    Hardpoint(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivationRules {
    pub default_active: bool,
    pub docked_only: bool,
    pub requires_energy: bool,
}

impl ActivationRules {
    pub const ACTIVE: Self = Self {
        default_active: true,
        docked_only: false,
        requires_energy: true,
    };

    pub const PASSIVE: Self = Self {
        default_active: true,
        docked_only: false,
        requires_energy: false,
    };

    pub const DISABLED: Self = Self {
        default_active: false,
        docked_only: false,
        requires_energy: true,
    };

    pub const DOCKED_DISABLED: Self = Self {
        default_active: false,
        docked_only: true,
        requires_energy: true,
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModuleDefinition {
    pub id: &'static str,
    pub module_type: ModuleType,
    pub size: ModuleSize,
    pub mass: f32,
    pub hull_max: f32,
    /// Continuous demand in energy units/second while active.  Propulsion's
    /// class engine request is separate; the standard engine module therefore
    /// has zero continuous demand and cannot double-charge the engine.
    pub energy_demand: f32,
    pub energy_production: f32,
    pub capacitor_capacity: f32,
    pub cargo_volume_capacity: f32,
    pub cargo_mass_capacity: f32,
    /// Content-facing priority declaration.  Runtime request builders use
    /// `EnergyPriority::for_module(module_type)` as the authoritative tier.
    pub priority: EnergyPriority,
    /// Stable content order used inside an energy priority tier.
    pub definition_order: usize,
    pub compatible_hardpoint_types: &'static [HardpointType],
    pub activation_rules: ActivationRules,
    pub weapon: Option<&'static WeaponDefinition>,
}

impl ModuleDefinition {
    pub fn priority(&self) -> EnergyPriority {
        EnergyPriority::for_module(self.module_type)
    }

    pub const fn is_weapon(&self) -> bool {
        matches!(self.module_type, ModuleType::Weapon | ModuleType::Defense)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CargoClassDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub unit_volume: f32,
    pub unit_mass: f32,
    /// Density multiplier for this cargo class.  It is 1.0 for the standard
    /// classes; an empty standard hold still has ship mass_factor exactly 1.
    pub mass_factor: f32,
}

impl CargoClassDefinition {
    pub fn volume(&self, quantity: f32) -> f32 {
        quantity * self.unit_volume
    }

    pub fn mass(&self, quantity: f32) -> f32 {
        quantity * self.unit_mass * self.mass_factor
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CargoCapacity {
    pub volume: f32,
    pub mass: f32,
}

impl CargoCapacity {
    pub const UNLIMITED: Self = Self {
        volume: f32::INFINITY,
        mass: f32::INFINITY,
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandardLoadoutEntry {
    pub module: &'static ModuleDefinition,
    pub slot: ModuleSlot,
    /// Weapons use false here so legacy sectors have no active weapon draw or
    /// target acquisition.  The instances are nevertheless installed and
    /// included in reference mass.
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipClassDefinition {
    pub id: ShipClassId,
    pub name: &'static str,
    pub hull_max: f32,
    /// Dry hull/non-module mass.  The class engine definition is the static
    /// propulsion specification; every installed engine/module mass, including
    /// the standard engine entry, is added separately in reference_mass.
    pub mass_dry: f32,
    /// dry mass + every module in `standard_loadout`, with empty cargo.
    pub reference_mass: f32,
    pub cargo_capacity: CargoCapacity,
    /// Integrated capacitor/generator values; installed modules add to these.
    pub energy_capacity: f32,
    pub energy_production: f32,
    pub flight: FlightDefinition,
    pub engine_definition: EngineDefinition,
    pub shield: ShieldDefinition,
    pub self_occlusion_boxes: &'static [LocalAabb],
    pub hardpoint_definitions: &'static [HardpointDefinition],
    pub internal_slots: &'static [ModuleSlotDefinition],
    pub standard_loadout: &'static [StandardLoadoutEntry],
}

impl Deref for ShipClassDefinition {
    type Target = FlightDefinition;

    fn deref(&self) -> &Self::Target {
        &self.flight
    }
}

impl ShipClassDefinition {
    pub fn standard_module_mass(&self) -> f32 {
        self.standard_loadout
            .iter()
            .map(|entry| entry.module.mass)
            .sum()
    }

    pub fn standard_cargo_capacity(&self) -> CargoCapacity {
        let mut capacity = self.cargo_capacity;
        for entry in self.standard_loadout {
            capacity.volume += entry.module.cargo_volume_capacity;
            capacity.mass += entry.module.cargo_mass_capacity;
        }
        capacity
    }

    pub fn standard_energy_capacity(&self) -> f32 {
        self.energy_capacity
            + self
                .standard_loadout
                .iter()
                .map(|entry| entry.module.capacitor_capacity)
                .sum::<f32>()
    }

    pub fn standard_energy_production(&self) -> f32 {
        self.energy_production
            + self
                .standard_loadout
                .iter()
                .filter(|entry| entry.active)
                .map(|entry| entry.module.energy_production)
                .sum::<f32>()
    }
}

// Shared compatibility tables keep the static definitions readable and make
// the accepted types/sizes explicit and auditable.
pub static ALL_SIZES: &[ModuleSize] = &[ModuleSize::Small, ModuleSize::Medium, ModuleSize::Large];
pub static SMALL_MEDIUM: &[ModuleSize] = &[ModuleSize::Small, ModuleSize::Medium];
pub static MEDIUM_LARGE: &[ModuleSize] = &[ModuleSize::Medium, ModuleSize::Large];
pub static ENGINE_TYPES: &[ModuleType] = &[ModuleType::Engine];
pub static GENERATOR_TYPES: &[ModuleType] = &[ModuleType::Generator];
pub static CAPACITOR_TYPES: &[ModuleType] = &[ModuleType::Capacitor];
pub static CARGO_TYPES: &[ModuleType] = &[ModuleType::Cargo];
pub static WEAPON_TYPES: &[ModuleType] = &[ModuleType::Weapon];
/// Turrets and defense mounts: point defense and defense pulse are `Defense`.
pub static WEAPON_OR_DEFENSE_TYPES: &[ModuleType] = &[ModuleType::Weapon, ModuleType::Defense];
pub static DEFENSE_TYPES: &[ModuleType] = &[ModuleType::Defense];
pub static REPAIR_TYPES: &[ModuleType] = &[ModuleType::Repair];
pub static PRODUCTION_TYPES: &[ModuleType] = &[ModuleType::Production];
pub static UTILITY_TYPES: &[ModuleType] = &[ModuleType::Utility];
pub static FIXED_WEAPON_MOUNTS: &[HardpointType] =
    &[HardpointType::FixedForward, HardpointType::External];
pub static TURRET_MOUNTS: &[HardpointType] =
    &[HardpointType::External, HardpointType::RotatingTurret];
pub static ALL_WEAPON_MOUNTS: &[HardpointType] = &[
    HardpointType::FixedForward,
    HardpointType::External,
    HardpointType::RotatingTurret,
];
pub static UTILITY_MOUNTS: &[HardpointType] = &[HardpointType::Utility];
pub static NO_MOUNTS: &[HardpointType] = &[];
pub static NO_WEAPON_IDS: &[&str] = &[];
pub static FIXED_WEAPON_IDS: &[&str] = &["fixed_pulse"];
pub static TURRET_WEAPON_IDS: &[&str] = &["turret_pulse"];
pub static ALL_PULSE_WEAPON_IDS: &[&str] = &["fixed_pulse", "turret_pulse"];

pub static FIXED_PULSE_WEAPON: WeaponDefinition = WeaponDefinition {
    id: "fixed_pulse",
    size: ModuleSize::Small,
    charge_time_seconds: 0.75,
    cooldown_seconds: 0.35,
    damage: 12.0,
    damage_type: Some(DamageType::Energy),
    range: 500.0,
    projectiles: 3,
    rotating: false,
    charge_energy: 8.0,
    ..WeaponDefinition::PLAIN
};

pub static TURRET_PULSE_WEAPON: WeaponDefinition = WeaponDefinition {
    id: "turret_pulse",
    size: ModuleSize::Small,
    charge_time_seconds: 1.1,
    cooldown_seconds: 0.55,
    damage: 18.0,
    damage_type: Some(DamageType::Energy),
    range: 500.0,
    projectiles: 3,
    rotating: true,
    charge_energy: 12.0,
    ..WeaponDefinition::PLAIN
};

/// Turret Pulse 1 in M and L, values from `docs/universal-loadouts.md`.
pub static TURRET_PULSE_M_WEAPON: WeaponDefinition = WeaponDefinition {
    id: "turret_pulse_m",
    size: ModuleSize::Medium,
    charge_time_seconds: 1.25,
    cooldown_seconds: 0.6,
    damage: 32.0,
    damage_type: Some(DamageType::Energy),
    range: 650.0,
    projectiles: 3,
    rotating: true,
    charge_energy: 22.0,
    ..WeaponDefinition::PLAIN
};

pub static TURRET_PULSE_L_WEAPON: WeaponDefinition = WeaponDefinition {
    id: "turret_pulse_l",
    size: ModuleSize::Large,
    charge_time_seconds: 1.45,
    cooldown_seconds: 0.7,
    damage: 52.0,
    damage_type: Some(DamageType::Energy),
    range: 800.0,
    projectiles: 3,
    rotating: true,
    charge_energy: 36.0,
    ..WeaponDefinition::PLAIN
};

pub static ENGINE_MODULE: ModuleDefinition = ModuleDefinition {
    id: "standard_engine",
    module_type: ModuleType::Engine,
    size: ModuleSize::Medium,
    mass: 120.0,
    hull_max: 80.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Propulsion,
    definition_order: 0,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::ACTIVE,
    weapon: None,
};

/// The standard reactors of the four flyable ships ([`crate::reactor`]),
/// under the IDs saves already know.
pub static GENERATOR_MODULE: ModuleDefinition = reactor_definition(
    "standard_generator",
    ReactorVariant::Standard,
    STANDARD_GENERATOR_LEVEL,
    1,
);

pub static CAPACITOR_MODULE: ModuleDefinition = ModuleDefinition {
    id: "standard_capacitor",
    module_type: ModuleType::Capacitor,
    size: ModuleSize::Medium,
    mass: 60.0,
    hull_max: 30.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 120.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 2,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static CARGO_MODULE: ModuleDefinition = ModuleDefinition {
    id: "standard_cargo",
    module_type: ModuleType::Cargo,
    size: ModuleSize::Medium,
    mass: 40.0,
    hull_max: 20.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 140.0,
    cargo_mass_capacity: 140.0,
    priority: EnergyPriority::Other,
    definition_order: 3,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static FIXED_WEAPON_MODULE: ModuleDefinition = ModuleDefinition {
    id: "fixed_pulse_module",
    module_type: ModuleType::Weapon,
    size: ModuleSize::Small,
    mass: 50.0,
    hull_max: 25.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::WeaponsDefense,
    definition_order: 4,
    compatible_hardpoint_types: FIXED_WEAPON_MOUNTS,
    activation_rules: ActivationRules::DISABLED,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

pub static TURRET_WEAPON_MODULE: ModuleDefinition = ModuleDefinition {
    id: "turret_pulse_module",
    module_type: ModuleType::Weapon,
    size: ModuleSize::Small,
    mass: 70.0,
    hull_max: 35.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::WeaponsDefense,
    definition_order: 5,
    compatible_hardpoint_types: TURRET_MOUNTS,
    activation_rules: ActivationRules::DISABLED,
    weapon: Some(&TURRET_PULSE_WEAPON),
};

// Alternate-class modules are separate immutable content, rather than
// mutating the standard tables at runtime.
pub static SCOUT_ENGINE_MODULE: ModuleDefinition = ModuleDefinition {
    id: "scout_engine",
    module_type: ModuleType::Engine,
    size: ModuleSize::Small,
    mass: 90.0,
    hull_max: 60.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Propulsion,
    definition_order: 10,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::ACTIVE,
    weapon: None,
};

pub static SCOUT_GENERATOR_MODULE: ModuleDefinition = reactor_definition(
    "scout_generator",
    ReactorVariant::Standard,
    SCOUT_GENERATOR_LEVEL,
    11,
);

pub static SCOUT_CAPACITOR_MODULE: ModuleDefinition = ModuleDefinition {
    id: "scout_capacitor",
    module_type: ModuleType::Capacitor,
    size: ModuleSize::Small,
    mass: 40.0,
    hull_max: 20.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 40.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 12,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static SCOUT_CARGO_MODULE: ModuleDefinition = ModuleDefinition {
    id: "scout_cargo",
    module_type: ModuleType::Cargo,
    size: ModuleSize::Small,
    mass: 20.0,
    hull_max: 10.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 60.0,
    cargo_mass_capacity: 60.0,
    priority: EnergyPriority::Other,
    definition_order: 13,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static SCOUT_FIXED_WEAPON_MODULE: ModuleDefinition = ModuleDefinition {
    id: "scout_fixed_pulse_module",
    module_type: ModuleType::Weapon,
    size: ModuleSize::Small,
    mass: 40.0,
    hull_max: 20.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::WeaponsDefense,
    definition_order: 14,
    compatible_hardpoint_types: FIXED_WEAPON_MOUNTS,
    activation_rules: ActivationRules::DISABLED,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

pub static HAULER_ENGINE_MODULE: ModuleDefinition = ModuleDefinition {
    id: "hauler_engine",
    module_type: ModuleType::Engine,
    size: ModuleSize::Large,
    mass: 180.0,
    hull_max: 140.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Propulsion,
    definition_order: 20,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::ACTIVE,
    weapon: None,
};

pub static HAULER_GENERATOR_MODULE: ModuleDefinition = reactor_definition(
    "hauler_generator",
    ReactorVariant::Standard,
    HAULER_GENERATOR_LEVEL,
    21,
);

pub static HAULER_CAPACITOR_MODULE: ModuleDefinition = ModuleDefinition {
    id: "hauler_capacitor",
    module_type: ModuleType::Capacitor,
    size: ModuleSize::Large,
    mass: 100.0,
    hull_max: 60.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 160.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 22,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static HAULER_CARGO_MODULE: ModuleDefinition = ModuleDefinition {
    id: "hauler_cargo",
    module_type: ModuleType::Cargo,
    size: ModuleSize::Large,
    mass: 120.0,
    hull_max: 80.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 300.0,
    cargo_mass_capacity: 300.0,
    priority: EnergyPriority::Other,
    definition_order: 23,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

// A small set of non-standard modules gives the follow-up station/combat agent
// real definitions to instantiate without changing the standard baseline.
pub static REPAIR_MODULE: ModuleDefinition = ModuleDefinition {
    id: "repair_bay",
    module_type: ModuleType::Repair,
    size: ModuleSize::Medium,
    mass: 90.0,
    hull_max: 40.0,
    energy_demand: 24.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::RepairProduction,
    definition_order: 30,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::DOCKED_DISABLED,
    weapon: None,
};

pub static PRODUCTION_MODULE: ModuleDefinition = ModuleDefinition {
    id: "production_bay",
    module_type: ModuleType::Production,
    size: ModuleSize::Large,
    mass: 160.0,
    hull_max: 70.0,
    energy_demand: 32.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::RepairProduction,
    definition_order: 31,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::DOCKED_DISABLED,
    weapon: None,
};

pub static DEFENSE_MODULE: ModuleDefinition = ModuleDefinition {
    id: "station_defense",
    module_type: ModuleType::Defense,
    size: ModuleSize::Medium,
    mass: 110.0,
    hull_max: 50.0,
    energy_demand: 16.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::WeaponsDefense,
    definition_order: 32,
    compatible_hardpoint_types: TURRET_MOUNTS,
    activation_rules: ActivationRules::DISABLED,
    weapon: Some(&TURRET_PULSE_WEAPON),
};

pub static MINER_ENGINE_MODULE: ModuleDefinition = ModuleDefinition {
    id: "miner_engine",
    module_type: ModuleType::Engine,
    size: ModuleSize::Medium,
    mass: 130.0,
    hull_max: 100.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Propulsion,
    definition_order: 40,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::ACTIVE,
    weapon: None,
};

pub static MINER_GENERATOR_MODULE: ModuleDefinition = reactor_definition(
    "miner_generator",
    ReactorVariant::Standard,
    MINER_GENERATOR_LEVEL,
    41,
);

pub static MINER_CAPACITOR_MODULE: ModuleDefinition = ModuleDefinition {
    id: "miner_capacitor",
    module_type: ModuleType::Capacitor,
    size: ModuleSize::Medium,
    mass: 80.0,
    hull_max: 50.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 120.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 42,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static MINER_CARGO_MODULE: ModuleDefinition = ModuleDefinition {
    id: "miner_cargo",
    module_type: ModuleType::Cargo,
    size: ModuleSize::Large,
    mass: 100.0,
    hull_max: 70.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 20.0,
    cargo_mass_capacity: 40.0,
    priority: EnergyPriority::Other,
    definition_order: 43,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

pub static MINING_LASER_MODULE: ModuleDefinition = ModuleDefinition {
    id: "mining_laser",
    module_type: ModuleType::Utility,
    size: ModuleSize::Medium,
    mass: 40.0,
    hull_max: 25.0,
    energy_demand: 8.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 44,
    compatible_hardpoint_types: UTILITY_MOUNTS,
    activation_rules: ActivationRules::ACTIVE,
    weapon: None,
};

/// The hand written modules; [`MODULE_DEFINITIONS`] adds the weapon catalog.
pub(crate) const BASE_MODULE_DEFINITIONS: &[&ModuleDefinition] = &[
    &ENGINE_MODULE,
    &GENERATOR_MODULE,
    &CAPACITOR_MODULE,
    &CARGO_MODULE,
    &FIXED_WEAPON_MODULE,
    &TURRET_WEAPON_MODULE,
    &SCOUT_ENGINE_MODULE,
    &SCOUT_GENERATOR_MODULE,
    &SCOUT_CAPACITOR_MODULE,
    &SCOUT_CARGO_MODULE,
    &SCOUT_FIXED_WEAPON_MODULE,
    &HAULER_ENGINE_MODULE,
    &HAULER_GENERATOR_MODULE,
    &HAULER_CAPACITOR_MODULE,
    &HAULER_CARGO_MODULE,
    &REPAIR_MODULE,
    &PRODUCTION_MODULE,
    &DEFENSE_MODULE,
    &MINER_ENGINE_MODULE,
    &MINER_GENERATOR_MODULE,
    &MINER_CAPACITOR_MODULE,
    &MINER_CARGO_MODULE,
    &MINING_LASER_MODULE,
];

static ALL_MODULE_DEFINITIONS: [&ModuleDefinition; crate::weapon_catalog::MODULE_COUNT] =
    crate::weapon_catalog::all_modules();
/// Every module of the game.
pub static MODULE_DEFINITIONS: &[&ModuleDefinition] = &ALL_MODULE_DEFINITIONS;

pub static STANDARD_INTERNAL_SLOTS: &[ModuleSlotDefinition] = &[
    ModuleSlotDefinition {
        id: "standard_engine_bay",
        accepted_module_types: ENGINE_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
    ModuleSlotDefinition {
        id: "standard_generator_bay",
        accepted_module_types: GENERATOR_TYPES,
        accepted_sizes: SMALL_ONLY,
    },
    ModuleSlotDefinition {
        id: "standard_capacitor_bay",
        accepted_module_types: CAPACITOR_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
    ModuleSlotDefinition {
        id: "standard_cargo_bay",
        accepted_module_types: CARGO_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
    ModuleSlotDefinition {
        id: "standard_utility_bay",
        accepted_module_types: UTILITY_TYPES,
        accepted_sizes: ALL_SIZES,
    },
];

pub static SCOUT_INTERNAL_SLOTS: &[ModuleSlotDefinition] = &[
    ModuleSlotDefinition {
        id: "scout_engine_bay",
        accepted_module_types: ENGINE_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
    ModuleSlotDefinition {
        id: "scout_generator_bay",
        accepted_module_types: GENERATOR_TYPES,
        accepted_sizes: SMALL_ONLY,
    },
    ModuleSlotDefinition {
        id: "scout_capacitor_bay",
        accepted_module_types: CAPACITOR_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
    ModuleSlotDefinition {
        id: "scout_cargo_bay",
        accepted_module_types: CARGO_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
];

pub static HAULER_INTERNAL_SLOTS: &[ModuleSlotDefinition] = &[
    ModuleSlotDefinition {
        id: "hauler_engine_bay",
        accepted_module_types: ENGINE_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
    ModuleSlotDefinition {
        id: "hauler_generator_bay",
        accepted_module_types: GENERATOR_TYPES,
        accepted_sizes: ALL_SIZES,
    },
    ModuleSlotDefinition {
        id: "hauler_capacitor_bay",
        accepted_module_types: CAPACITOR_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
    ModuleSlotDefinition {
        id: "hauler_cargo_bay",
        accepted_module_types: CARGO_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
    ModuleSlotDefinition {
        id: "hauler_repair_bay",
        accepted_module_types: REPAIR_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
    ModuleSlotDefinition {
        id: "hauler_production_bay",
        accepted_module_types: PRODUCTION_TYPES,
        accepted_sizes: LARGE_ONLY,
    },
];

pub static MINER_INTERNAL_SLOTS: &[ModuleSlotDefinition] = &[
    ModuleSlotDefinition {
        id: "miner_engine_bay",
        accepted_module_types: ENGINE_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
    ModuleSlotDefinition {
        id: "miner_generator_bay",
        accepted_module_types: GENERATOR_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
    ModuleSlotDefinition {
        id: "miner_capacitor_bay",
        accepted_module_types: CAPACITOR_TYPES,
        accepted_sizes: SMALL_MEDIUM,
    },
    ModuleSlotDefinition {
        id: "miner_cargo_bay",
        accepted_module_types: CARGO_TYPES,
        accepted_sizes: MEDIUM_LARGE,
    },
];

pub static SMALL_ONLY: &[ModuleSize] = &[ModuleSize::Small];
pub static MEDIUM_ONLY: &[ModuleSize] = &[ModuleSize::Medium];
pub static LARGE_ONLY: &[ModuleSize] = &[ModuleSize::Large];

pub static STANDARD_SELF_OCCLUSION: &[LocalAabb] = &[
    // Core fuselage below the dorsal turret deck
    LocalAabb::new(Vec3::new(-5.2, -1.2, -13.5), Vec3::new(5.2, 1.35, 15.5)),
    // Canopy and hood on the foredeck, ahead of the dorsal turret
    LocalAabb::new(Vec3::new(-2.3, 1.8, -11.2), Vec3::new(2.3, 4.15, -1.6)),
    // Swept wings (leaving wingtip F1 at X=13.5 clear forward)
    LocalAabb::new(Vec3::new(-12.6, -0.55, -2.5), Vec3::new(-4.5, 0.55, 10.5)),
    LocalAabb::new(Vec3::new(4.5, -0.55, -2.5), Vec3::new(12.6, 0.55, 10.5)),
    // Stern fins on the two engine pods
    LocalAabb::new(Vec3::new(-11.0, 1.2, 9.0), Vec3::new(-10.6, 3.6, 14.4)),
    LocalAabb::new(Vec3::new(10.6, 1.2, 9.0), Vec3::new(11.0, 3.6, 14.4)),
];

pub static SCOUT_SELF_OCCLUSION: &[LocalAabb] = &[
    // Core fuselage below dorsal turret deck
    LocalAabb::new(Vec3::new(-4.1, -1.65, -13.5), Vec3::new(4.1, 1.25, 12.5)),
    // Forward cockpit canopy ahead of dorsal turret
    LocalAabb::new(Vec3::new(-1.8, 0.9, -6.5), Vec3::new(1.8, 2.30, -0.8)),
    // Swept crescent wings
    LocalAabb::new(Vec3::new(-11.5, -0.65, -2.0), Vec3::new(-3.4, 0.65, 10.0)),
    LocalAabb::new(Vec3::new(3.4, -0.65, -2.0), Vec3::new(11.5, 0.65, 10.0)),
    // Vertical dorsal tail fin behind dorsal turret (Z=6.0)
    LocalAabb::new(Vec3::new(-0.45, 1.25, 8.4), Vec3::new(0.45, 4.0, 13.5)),
];

pub static HAULER_SELF_OCCLUSION: &[LocalAabb] = &[
    // Forward command block (carries the side turrets on its walls)
    LocalAabb::new(Vec3::new(-15.0, -10.0, -86.0), Vec3::new(15.0, 12.4, -38.0)),
    // Brow, bridge and the two escape capsules ahead of the dorsal turret
    LocalAabb::new(Vec3::new(-13.9, 12.4, -64.0), Vec3::new(13.9, 15.2, -42.0)),
    // Spine below the dorsal turret deck (Y <= 12.6)
    LocalAabb::new(Vec3::new(-8.1, -6.0, -40.0), Vec3::new(8.1, 12.6, 50.0)),
    // Engine block and the two outboard nacelles
    LocalAabb::new(Vec3::new(-14.1, -8.8, 48.0), Vec3::new(14.1, 11.0, 86.0)),
    LocalAabb::new(Vec3::new(-25.8, 5.2, 48.0), Vec3::new(-16.2, 14.8, 84.0)),
    LocalAabb::new(Vec3::new(16.2, 5.2, 48.0), Vec3::new(25.8, 14.8, 84.0)),
    // Broad cargo hull around the container niches
    LocalAabb::new(Vec3::new(-18.4, -8.5, -37.5), Vec3::new(18.4, 10.6, 44.0)),
    // Port & starboard cargo containers
    LocalAabb::new(Vec3::new(-22.4, -5.0, -36.0), Vec3::new(-10.4, 7.6, 42.0)),
    LocalAabb::new(Vec3::new(10.4, -5.0, -36.0), Vec3::new(22.4, 7.6, 42.0)),
    // The two sponsons under the bow guns, on the shoulders of the command block
    LocalAabb::new(Vec3::new(-19.0, 3.8, -67.0), Vec3::new(-12.0, 5.8, -55.5)),
    LocalAabb::new(Vec3::new(12.0, 3.8, -67.0), Vec3::new(19.0, 5.8, -55.5)),
];

pub static MINER_SELF_OCCLUSION: &[LocalAabb] = &[
    // Main fuselage below forward/aft turret decks
    LocalAabb::new(Vec3::new(-9.5, -3.5, -33.0), Vec3::new(9.5, 5.5, 48.0)),
    // Compact fixed industrial bridge crest separating bow turret (T1) and stern turret (T0)
    LocalAabb::new(Vec3::new(-5.0, 5.2, -16.5), Vec3::new(5.0, 10.6, -5.0)),
    // Twin catamaran mining prongs (behind bow mining emitters U0/U1)
    // They end below the rear projectors on the silo caps.
    LocalAabb::new(Vec3::new(-16.0, -2.5, -46.0), Vec3::new(-7.5, 4.2, 40.0)),
    LocalAabb::new(Vec3::new(7.5, -2.5, -46.0), Vec3::new(16.0, 4.2, 40.0)),
    // Twin aft ore silos flanking stern dorsal deck
    LocalAabb::new(Vec3::new(-15.6, 0.5, 13.0), Vec3::new(-7.5, 8.4, 39.0)),
    LocalAabb::new(Vec3::new(7.5, 0.5, 13.0), Vec3::new(15.6, 8.4, 39.0)),
];

pub static STANDARD_HARDPOINTS: &[HardpointDefinition] = &[
    HardpointDefinition {
        id: "standard_fixed_forward",
        hardpoint_type: HardpointType::FixedForward,
        local_position: Vec3::new(0.0, -0.5, -14.5),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 0.0,
            max_range: 500.0,
            yaw_half_angle: 0.26,
            pitch_half_angle: 0.18,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: Some(&FIXED_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "standard_external_fixed",
        hardpoint_type: HardpointType::External,
        local_position: Vec3::new(13.5, 0.0, 6.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 450.0,
            yaw_half_angle: 0.35,
            pitch_half_angle: 0.25,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: Some(&FIXED_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "standard_rotating_turret",
        hardpoint_type: HardpointType::RotatingTurret,
        // On the deck of the model (ship_layout_data, turret socket 0).
        local_position: Vec3::new(0.0, 3.0, 1.4),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 2.0,
            max_range: 400.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 1.0,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 1.5,
        aim_tolerance: 0.035,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
];

pub static SCOUT_HARDPOINTS: &[HardpointDefinition] = &[
    HardpointDefinition {
        id: "scout_fixed_forward",
        hardpoint_type: HardpointType::FixedForward,
        local_position: Vec3::new(0.0, -0.5, -14.5),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 0.0,
            max_range: 550.0,
            yaw_half_angle: 0.08,
            pitch_half_angle: 0.08,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: Some(&FIXED_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "scout_external_turret",
        hardpoint_type: HardpointType::External,
        local_position: Vec3::new(0.0, 1.55, 6.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 2.0,
            max_range: 425.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 0.9,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 2.0,
        aim_tolerance: 0.03,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
];

pub static HAULER_HARDPOINTS: &[HardpointDefinition] = &[
    HardpointDefinition {
        id: "hauler_external_defense",
        hardpoint_type: HardpointType::External,
        local_position: Vec3::new(0.0, 13.13, 23.4),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: MEDIUM_ONLY,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 350.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 0.9,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 1.0,
        aim_tolerance: 0.05,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "hauler_defense_port",
        hardpoint_type: HardpointType::External,
        local_position: Vec3::new(-15.5, 2.6, -52.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::NEG_X,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: MEDIUM_ONLY,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 350.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 0.9,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 1.0,
        aim_tolerance: 0.05,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "hauler_defense_stbd",
        hardpoint_type: HardpointType::External,
        local_position: Vec3::new(15.5, 2.6, -52.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::X,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: MEDIUM_ONLY,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 350.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 0.9,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 1.0,
        aim_tolerance: 0.05,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "hauler_bow_port",
        hardpoint_type: HardpointType::FixedForward,
        // On the sponson of the model, outboard of the command block.
        local_position: Vec3::new(-18.0, 7.0, -62.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_TYPES,
        accepted_sizes: MEDIUM_LARGE,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 500.0,
            yaw_half_angle: 0.1,
            pitch_half_angle: 0.1,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: Some(&FIXED_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "hauler_bow_stbd",
        hardpoint_type: HardpointType::FixedForward,
        // On the sponson of the model, outboard of the command block.
        local_position: Vec3::new(18.0, 7.0, -62.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_TYPES,
        accepted_sizes: MEDIUM_LARGE,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 500.0,
            yaw_half_angle: 0.1,
            pitch_half_angle: 0.1,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: Some(&FIXED_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "hauler_deck_heavy",
        hardpoint_type: HardpointType::RotatingTurret,
        // On the deck plate of the spine, ahead of the dorsal turret.
        local_position: Vec3::new(0.0, 13.13, 2.0),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: LARGE_ONLY,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 5.0,
            max_range: 500.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 0.9,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 0.7,
        aim_tolerance: 0.035,
        weapon: Some(&TURRET_PULSE_L_WEAPON),
    },
];

/// Hardpoints matching `ship.concept.11.schuerfer` (0F·2T·0M·3U, 110u Medium scale 2.2x):
/// T0 stern dorsal 360° turret, U0/U1/U2 bow-intake mining lasers, T1 bow dorsal 360° turret.
pub static MINER_HARDPOINTS: &[HardpointDefinition] = &[
    HardpointDefinition {
        id: "miner_turret_0",
        hardpoint_type: HardpointType::RotatingTurret,
        local_position: Vec3::new(0.0, 8.25, 20.9),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 2.0,
            max_range: 400.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 1.1,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 1.5,
        aim_tolerance: 0.035,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
    HardpointDefinition {
        id: "miner_utility_0",
        hardpoint_type: HardpointType::Utility,
        local_position: Vec3::new(-11.22, 4.576, -47.08),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: UTILITY_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 0.0,
            max_range: 160.0,
            yaw_half_angle: 0.8,
            pitch_half_angle: 0.8,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: None,
    },
    HardpointDefinition {
        id: "miner_utility_1",
        hardpoint_type: HardpointType::Utility,
        local_position: Vec3::new(11.22, 4.576, -47.08),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: UTILITY_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 0.0,
            max_range: 160.0,
            yaw_half_angle: 0.8,
            pitch_half_angle: 0.8,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: None,
    },
    HardpointDefinition {
        id: "miner_utility_2",
        hardpoint_type: HardpointType::Utility,
        local_position: Vec3::new(0.0, 5.764, -33.88),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: UTILITY_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 0.0,
            max_range: 160.0,
            yaw_half_angle: 0.8,
            pitch_half_angle: 0.8,
            min_pitch: None,
        },
        rotation_speed: 0.0,
        aim_tolerance: 0.0,
        weapon: None,
    },
    HardpointDefinition {
        id: "miner_turret_1",
        hardpoint_type: HardpointType::RotatingTurret,
        local_position: Vec3::new(0.0, 6.27, -23.1),
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
        accepted_sizes: SMALL_MEDIUM,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 2.0,
            max_range: 400.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: 1.1,
            min_pitch: Some(-SHIP_TURRET_DEPRESSION),
        },
        rotation_speed: 1.5,
        aim_tolerance: 0.035,
        weapon: Some(&TURRET_PULSE_WEAPON),
    },
];

pub static STANDARD_LOADOUT: &[StandardLoadoutEntry] = &[
    StandardLoadoutEntry {
        module: &ENGINE_MODULE,
        slot: ModuleSlot::Internal(0),
        active: true,
    },
    StandardLoadoutEntry {
        module: &GENERATOR_MODULE,
        slot: ModuleSlot::Internal(1),
        active: true,
    },
    StandardLoadoutEntry {
        module: &CAPACITOR_MODULE,
        slot: ModuleSlot::Internal(2),
        active: true,
    },
    StandardLoadoutEntry {
        module: &CARGO_MODULE,
        slot: ModuleSlot::Internal(3),
        active: true,
    },
    StandardLoadoutEntry {
        module: &FIXED_WEAPON_MODULE,
        slot: ModuleSlot::Hardpoint(0),
        active: false,
    },
    StandardLoadoutEntry {
        module: &TURRET_WEAPON_MODULE,
        slot: ModuleSlot::Hardpoint(2),
        active: false,
    },
];

pub static SCOUT_LOADOUT: &[StandardLoadoutEntry] = &[
    StandardLoadoutEntry {
        module: &SCOUT_ENGINE_MODULE,
        slot: ModuleSlot::Internal(0),
        active: true,
    },
    StandardLoadoutEntry {
        module: &SCOUT_GENERATOR_MODULE,
        slot: ModuleSlot::Internal(1),
        active: true,
    },
    StandardLoadoutEntry {
        module: &SCOUT_CAPACITOR_MODULE,
        slot: ModuleSlot::Internal(2),
        active: true,
    },
    StandardLoadoutEntry {
        module: &SCOUT_CARGO_MODULE,
        slot: ModuleSlot::Internal(3),
        active: true,
    },
    StandardLoadoutEntry {
        module: &SCOUT_FIXED_WEAPON_MODULE,
        slot: ModuleSlot::Hardpoint(0),
        active: false,
    },
    StandardLoadoutEntry {
        module: &TURRET_WEAPON_MODULE,
        slot: ModuleSlot::Hardpoint(1),
        active: false,
    },
];

pub static HAULER_LOADOUT: &[StandardLoadoutEntry] = &[
    StandardLoadoutEntry {
        module: &HAULER_ENGINE_MODULE,
        slot: ModuleSlot::Internal(0),
        active: true,
    },
    StandardLoadoutEntry {
        module: &HAULER_GENERATOR_MODULE,
        slot: ModuleSlot::Internal(1),
        active: true,
    },
    StandardLoadoutEntry {
        module: &HAULER_CAPACITOR_MODULE,
        slot: ModuleSlot::Internal(2),
        active: true,
    },
    StandardLoadoutEntry {
        module: &HAULER_CARGO_MODULE,
        slot: ModuleSlot::Internal(3),
        active: true,
    },
];

pub static MINER_LOADOUT: &[StandardLoadoutEntry] = &[
    StandardLoadoutEntry {
        module: &MINER_ENGINE_MODULE,
        slot: ModuleSlot::Internal(0),
        active: true,
    },
    StandardLoadoutEntry {
        module: &MINER_GENERATOR_MODULE,
        slot: ModuleSlot::Internal(1),
        active: true,
    },
    StandardLoadoutEntry {
        module: &MINER_CAPACITOR_MODULE,
        slot: ModuleSlot::Internal(2),
        active: true,
    },
    StandardLoadoutEntry {
        module: &MINER_CARGO_MODULE,
        slot: ModuleSlot::Internal(3),
        active: true,
    },
    StandardLoadoutEntry {
        module: &TURRET_WEAPON_MODULE,
        slot: ModuleSlot::Hardpoint(0),
        active: false,
    },
    StandardLoadoutEntry {
        module: &MINING_LASER_MODULE,
        slot: ModuleSlot::Hardpoint(1),
        active: true,
    },
    StandardLoadoutEntry {
        module: &MINING_LASER_MODULE,
        slot: ModuleSlot::Hardpoint(2),
        active: true,
    },
    StandardLoadoutEntry {
        module: &MINING_LASER_MODULE,
        slot: ModuleSlot::Hardpoint(3),
        active: true,
    },
    StandardLoadoutEntry {
        module: &TURRET_WEAPON_MODULE,
        slot: ModuleSlot::Hardpoint(4),
        active: false,
    },
];

pub static STANDARD_SHIP_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "Standard",
    hull_max: 700.0,
    mass_dry: 1_010.0,
    reference_mass: 1_420.0,
    cargo_capacity: CargoCapacity {
        volume: 160.0,
        mass: 160.0,
    },
    energy_capacity: 120.0,
    energy_production: 60.0,
    flight: FlightDefinition::STANDARD,
    engine_definition: EngineDefinition::STANDARD,
    shield: ShieldDefinition::STANDARD,
    self_occlusion_boxes: STANDARD_SELF_OCCLUSION,
    hardpoint_definitions: STANDARD_HARDPOINTS,
    internal_slots: STANDARD_INTERNAL_SLOTS,
    standard_loadout: STANDARD_LOADOUT,
};

pub static SCOUT_SHIP_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Scout,
    name: "Scout",
    hull_max: 450.0,
    mass_dry: 690.0,
    reference_mass: 1_020.0,
    cargo_capacity: CargoCapacity {
        volume: 80.0,
        mass: 80.0,
    },
    energy_capacity: 80.0,
    energy_production: 50.0,
    flight: FlightDefinition::SCOUT,
    engine_definition: EngineDefinition::SCOUT,
    shield: ShieldDefinition::SCOUT,
    self_occlusion_boxes: SCOUT_SELF_OCCLUSION,
    hardpoint_definitions: SCOUT_HARDPOINTS,
    internal_slots: SCOUT_INTERNAL_SLOTS,
    standard_loadout: SCOUT_LOADOUT,
};

pub static HAULER_SHIP_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Hauler,
    name: "Hauler",
    hull_max: 1_260.0,
    mass_dry: 1_820.0,
    reference_mass: 2_320.0,
    cargo_capacity: CargoCapacity {
        volume: 500.0,
        mass: 500.0,
    },
    energy_capacity: 240.0,
    energy_production: 80.0,
    flight: FlightDefinition::HAULER,
    engine_definition: EngineDefinition::HAULER,
    shield: ShieldDefinition::HAULER,
    self_occlusion_boxes: HAULER_SELF_OCCLUSION,
    hardpoint_definitions: HAULER_HARDPOINTS,
    internal_slots: HAULER_INTERNAL_SLOTS,
    standard_loadout: HAULER_LOADOUT,
};

// Module mass = 130 + 110 (reactor) + 80 + 100 + 2 * 70 (turrets)
// + 3 * 40 (mining lasers) = 680.
// reference_mass = mass_dry (1200) + 680 = 1880.
// Total cargo capacity = class (40 vol / 80 mass) + MINER_CARGO_MODULE (20 vol / 40 mass)
// = 60 vol / 120 mass = 30 units of Ore (unit_volume = 2, unit_mass = 4).
pub static MINER_SHIP_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Miner,
    name: "Schürfer",
    hull_max: 870.0,
    mass_dry: 1_200.0,
    reference_mass: 1_880.0,
    cargo_capacity: CargoCapacity {
        volume: 40.0,
        mass: 80.0,
    },
    energy_capacity: 120.0,
    energy_production: 60.0,
    flight: FlightDefinition::MINER,
    engine_definition: EngineDefinition::MINER,
    shield: ShieldDefinition::MINER,
    self_occlusion_boxes: MINER_SELF_OCCLUSION,
    hardpoint_definitions: MINER_HARDPOINTS,
    internal_slots: MINER_INTERNAL_SLOTS,
    standard_loadout: MINER_LOADOUT,
};

pub static SHIP_CLASSES: &[&ShipClassDefinition] = &[
    &STANDARD_SHIP_CLASS,
    &SCOUT_SHIP_CLASS,
    &HAULER_SHIP_CLASS,
    &MINER_SHIP_CLASS,
    &crate::fleet::meridian::CLASS,
    &crate::fleet::passat::CLASS,
    &crate::fleet::horizont::CLASS,
    &crate::fleet::depesche::CLASS,
    &crate::fleet::kogge::CLASS,
    &crate::fleet::galeone::CLASS,
    &crate::fleet::maulwurf::CLASS,
    &crate::fleet::sperber::CLASS,
    &crate::fleet::hornisse::CLASS,
    &crate::fleet::seeadler::CLASS,
    &crate::fleet::horst::CLASS,
    &crate::fleet::amboss::CLASS,
    &crate::fleet::zisterne::CLASS,
    &crate::fleet::schwalbe::CLASS,
    &crate::fleet::kranich::CLASS,
    &crate::fleet::albatros::CLASS,
    &crate::fleet::storch::CLASS,
    &crate::fleet::biber::CLASS,
    &crate::fleet::habicht::CLASS,
    &crate::fleet::pelikan::CLASS,
    &crate::fleet::libelle::CLASS,
    &crate::fleet::polier::CLASS,
];

pub static STANDARD_CLASS: &ShipClassDefinition = &STANDARD_SHIP_CLASS;
pub static SCOUT_CLASS: &ShipClassDefinition = &SCOUT_SHIP_CLASS;
pub static HAULER_CLASS: &ShipClassDefinition = &HAULER_SHIP_CLASS;
pub static MINER_CLASS: &ShipClassDefinition = &MINER_SHIP_CLASS;

pub const fn ship_class_by_id(id: ShipClassId) -> &'static ShipClassDefinition {
    match id {
        ShipClassId::Standard => &STANDARD_SHIP_CLASS,
        ShipClassId::Scout => &SCOUT_SHIP_CLASS,
        ShipClassId::Hauler => &HAULER_SHIP_CLASS,
        ShipClassId::Miner => &MINER_SHIP_CLASS,
        ShipClassId::Meridian => &crate::fleet::meridian::CLASS,
        ShipClassId::Passat => &crate::fleet::passat::CLASS,
        ShipClassId::Horizont => &crate::fleet::horizont::CLASS,
        ShipClassId::Depesche => &crate::fleet::depesche::CLASS,
        ShipClassId::Kogge => &crate::fleet::kogge::CLASS,
        ShipClassId::Galeone => &crate::fleet::galeone::CLASS,
        ShipClassId::Maulwurf => &crate::fleet::maulwurf::CLASS,
        ShipClassId::Sperber => &crate::fleet::sperber::CLASS,
        ShipClassId::Hornisse => &crate::fleet::hornisse::CLASS,
        ShipClassId::Seeadler => &crate::fleet::seeadler::CLASS,
        ShipClassId::Horst => &crate::fleet::horst::CLASS,
        ShipClassId::Amboss => &crate::fleet::amboss::CLASS,
        ShipClassId::Zisterne => &crate::fleet::zisterne::CLASS,
        ShipClassId::Schwalbe => &crate::fleet::schwalbe::CLASS,
        ShipClassId::Kranich => &crate::fleet::kranich::CLASS,
        ShipClassId::Albatros => &crate::fleet::albatros::CLASS,
        ShipClassId::Storch => &crate::fleet::storch::CLASS,
        ShipClassId::Biber => &crate::fleet::biber::CLASS,
        ShipClassId::Habicht => &crate::fleet::habicht::CLASS,
        ShipClassId::Pelikan => &crate::fleet::pelikan::CLASS,
        ShipClassId::Libelle => &crate::fleet::libelle::CLASS,
        ShipClassId::Polier => &crate::fleet::polier::CLASS,
    }
}

pub static ORE_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "ore",
    name: "Ore",
    unit_volume: 2.0,
    unit_mass: 4.0,
    mass_factor: 1.0,
};

pub static FOOD_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "food",
    name: "Food",
    unit_volume: 1.0,
    unit_mass: 1.0,
    mass_factor: 1.0,
};

pub static ALLOY_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "alloy",
    name: "Alloy",
    unit_volume: 1.5,
    unit_mass: 3.0,
    mass_factor: 1.0,
};

/// The four goods everything is built from (`docs/trade-concept.md` §3.2),
/// with the volumes and masses of [`crate::GOODS`].
pub static HULL_SECTION_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "hull_section",
    name: "Hull section",
    unit_volume: 12.0,
    unit_mass: 24.0,
    mass_factor: 1.0,
};

pub static STRUCTURE_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "structure",
    name: "Structure",
    unit_volume: 3.0,
    unit_mass: 6.0,
    mass_factor: 1.0,
};

pub static ELECTRONICS_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "electronics",
    name: "Electronics",
    unit_volume: 1.0,
    unit_mass: 1.0,
    mass_factor: 1.0,
};

pub static POWER_CELL_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "power_cell",
    name: "Power cell",
    unit_volume: 1.0,
    unit_mass: 2.0,
    mass_factor: 1.0,
};

/// The classes written out above.
static NAMED_CARGO: [&CargoClassDefinition; 7] = [
    &ORE_CARGO,
    &FOOD_CARGO,
    &ALLOY_CARGO,
    &HULL_SECTION_CARGO,
    &STRUCTURE_CARGO,
    &ELECTRONICS_CARGO,
    &POWER_CELL_CARGO,
];

/// Every other good of [`crate::GOODS`], with its German name.
static GOOD_CARGO: [CargoClassDefinition; GOODS.len() - NAMED_CARGO.len()] = good_cargo();

const fn same_text(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn is_named(id: &str) -> bool {
    let mut i = 0;
    while i < NAMED_CARGO.len() {
        if same_text(NAMED_CARGO[i].id, id) {
            return true;
        }
        i += 1;
    }
    false
}

const fn good_cargo() -> [CargoClassDefinition; GOODS.len() - NAMED_CARGO.len()] {
    let mut classes = [EMPTY_CARGO; GOODS.len() - NAMED_CARGO.len()];
    let (mut good, mut class) = (0, 0);
    while good < GOODS.len() {
        let from = &GOODS[good];
        if !is_named(from.id) {
            classes[class] = CargoClassDefinition {
                id: from.id,
                name: from.name,
                unit_volume: from.unit_volume,
                unit_mass: from.unit_mass,
                mass_factor: 1.0,
            };
            class += 1;
        }
        good += 1;
    }
    assert!(class == classes.len(), "every named class is a good");
    classes
}

/// Filler of the array before it is filled.
const EMPTY_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "",
    name: "",
    unit_volume: 1.0,
    unit_mass: 1.0,
    mass_factor: 1.0,
};

static ALL_CARGO: [&CargoClassDefinition; GOODS.len()] = all_cargo();

const fn all_cargo() -> [&'static CargoClassDefinition; GOODS.len()] {
    let mut all = [NAMED_CARGO[0]; GOODS.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < NAMED_CARGO.len() {
            NAMED_CARGO[i]
        } else {
            &GOOD_CARGO[i - NAMED_CARGO.len()]
        };
        i += 1;
    }
    all
}

/// One class per good.  New classes are appended: the content seed lists them
/// in this order.
pub static CARGO_CLASSES: &[&CargoClassDefinition] = &ALL_CARGO;
pub static STANDARD_CARGO_CLASS: &CargoClassDefinition = &FOOD_CARGO;
pub const STANDARD_EMPTY_CARGO_MASS_FACTOR: f32 = 1.0;

/// Backwards-friendly short aliases for content users.
pub static STANDARD_FLIGHT: FlightDefinition = FlightDefinition::STANDARD;
pub static STANDARD_ENGINE: EngineDefinition = EngineDefinition::STANDARD;
pub static FIXED_WEAPON: &WeaponDefinition = &FIXED_PULSE_WEAPON;
pub static TURRET_WEAPON: &WeaponDefinition = &TURRET_PULSE_WEAPON;
