//! Hit chance of big weapons against small ships
//! (`docs/universal-loadouts.md` §4.7).
//!
//! A shot of a weapon that can miss draws one number in `0..1`, its *luck*.
//! It misses every ship whose [`hit_chance`] that number reaches; stations are
//! always hit.  A projectile or a sustained beam carries its luck along, so the
//! same draw decides about whatever ship it meets.  Luck `0.0` never misses.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::collision::hull_spheres;
use crate::definitions::{ModuleSize, ShipClassId, WeaponDefinition};
use crate::equipment::class_fit;
use crate::ship_stats::ShipSize;
use crate::state::ShipState;
use crate::weapons::WeaponFamily;

/// Gap between the hull and a shot that goes past it.
pub const MISS_MARGIN: f32 = 4.0;
/// A missing beam is drawn this far beyond the point where it passes.
pub const MISS_OVERSHOOT: f32 = 60.0;

/// State of the random numbers that decide hits, saved with the game.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitRandom {
    pub state: u64,
}

impl HitRandom {
    /// Seed of a new game and of a save from before the hit chance.
    pub const SEED: u64 = 0x4E41_5650_4F49_4E54;

    /// The next number in `0..1` (SplitMix64).
    pub fn draw(&mut self) -> f32 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        // 24 bits fill the mantissa exactly and stay below one.
        (z >> 40) as f32 / (1u32 << 24) as f32
    }
}

impl Default for HitRandom {
    fn default() -> Self {
        Self { state: Self::SEED }
    }
}

/// Chance of `weapon` to hit a ship of size `target`; `None` is a station.
pub const fn hit_chance(weapon: &WeaponDefinition, target: Option<ShipSize>) -> f32 {
    match weapon.family {
        // Pulse lasers, homing rockets, mines, point defense and mining
        // beams always hit.
        WeaponFamily::PulseLaser
        | WeaponFamily::DefensePulse
        | WeaponFamily::SwarmMissile
        | WeaponFamily::GuidedMissile
        | WeaponFamily::MineLayer
        | WeaponFamily::PointDefense
        | WeaponFamily::MiningBeam => 1.0,
        WeaponFamily::HeavyLaser
        | WeaponFamily::Autocannon
        | WeaponFamily::Railgun
        | WeaponFamily::Torpedo => match (weapon.size, target) {
            (ModuleSize::Medium, Some(ShipSize::Small)) => 0.9,
            (ModuleSize::Large, Some(ShipSize::Small)) => 0.75,
            (ModuleSize::Large, Some(ShipSize::Medium)) => 0.9,
            _ => 1.0,
        },
    }
}

/// Whether a shot of `weapon` can miss any ship at all.
pub const fn can_miss(weapon: &WeaponDefinition) -> bool {
    hit_chance(weapon, Some(ShipSize::Small)) < 1.0
}

/// Whether a shot with this `luck` goes past a ship of size `target`.
pub fn misses(weapon: &WeaponDefinition, luck: f32, target: Option<ShipSize>) -> bool {
    luck >= hit_chance(weapon, target)
}

/// The luck of the next shot of `weapon`.  Only weapons that can miss draw a
/// number.
pub(crate) fn draw_luck(world: &mut World, weapon: &WeaponDefinition) -> f32 {
    if !can_miss(weapon) {
        return 0.0;
    }
    world.get_resource_or_init::<HitRandom>().draw()
}

/// Size of a ship class, from the ship data.
pub fn class_size(class: ShipClassId) -> ShipSize {
    class_fit(class).0
}

/// Size of `target` if it is a ship, `None` for a station.
pub fn target_size(world: &World, target: Entity) -> Option<ShipSize> {
    world
        .get::<ShipState>(target)
        .map(|state| class_size(state.class.id))
}

/// How far the hull of `class` reaches from its middle.
pub(crate) fn hull_reach(class: ShipClassId) -> f32 {
    hull_spheres(class)
        .iter()
        .map(|&(z, radius)| z.abs() + radius)
        .fold(0.0, f32::max)
}

/// The point beside a ship at `aim` which a missing shot from `muzzle` flies
/// through, clear of its hull.  `turn` in `0..1` picks the side.
pub(crate) fn passing_point(muzzle: Vec3, aim: Vec3, class: ShipClassId, turn: f32) -> Vec3 {
    let direction = (aim - muzzle).try_normalize().unwrap_or(Vec3::NEG_Z);
    let right = direction.any_orthonormal_vector();
    let up = direction.cross(right);
    let (sin, cos) = (core::f32::consts::TAU * turn).sin_cos();
    aim + (right * cos + up * sin) * (hull_reach(class) + MISS_MARGIN)
}

/// Which side of the target a missing shot passes, from what is left of its
/// luck above the hit chance.
pub(crate) fn miss_turn(weapon: &WeaponDefinition, luck: f32, size: Option<ShipSize>) -> f32 {
    let chance = hit_chance(weapon, size);
    if chance < 1.0 {
        ((luck - chance) / (1.0 - chance)).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Where the line of a shot from `muzzle` past `target` ends; `None` if
/// `target` is no ship.
pub(crate) fn miss_end(
    world: &World,
    muzzle: Vec3,
    aim: Vec3,
    target: Entity,
    turn: f32,
) -> Option<Vec3> {
    let class = world.get::<ShipState>(target)?.class.id;
    let point = passing_point(muzzle, aim, class, turn);
    let direction = (point - muzzle).try_normalize()?;
    Some(point + direction * MISS_OVERSHOOT)
}
