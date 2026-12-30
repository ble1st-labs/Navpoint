//! Lingering effects of weapons on ships and stations
//! (`docs/universal-loadouts.md` §4.5).  Effects run on simulation time,
//! do not stack (the longer one wins) and end with a change of sector for
//! everything that stays behind.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::turrets::{CombatEvent, push_combat_event};
use crate::weapons::WeaponEffect;
use crate::{Position, Velocity, clamp_motion, set_motion};

/// Seconds left of every effect; absent on an unaffected entity.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct CombatEffects {
    /// The shield neither absorbs nor recharges (Ueberlader, on the shooter).
    pub shield_off: f32,
    /// Rotating mounts and station turrets are dead (EMP).
    pub turrets_off: f32,
    /// No thrust and no steering: the ship drifts (EMP, Laehmer).
    pub drive_off: f32,
    /// Speed is multiplied by `slow_factor` (Haftmine).
    pub slow: f32,
    pub slow_factor: f32,
}

impl Default for CombatEffects {
    fn default() -> Self {
        Self {
            shield_off: 0.0,
            turrets_off: 0.0,
            drive_off: 0.0,
            slow: 0.0,
            slow_factor: 1.0,
        }
    }
}

impl CombatEffects {
    pub fn is_over(&self) -> bool {
        self.shield_off <= 0.0
            && self.turrets_off <= 0.0
            && self.drive_off <= 0.0
            && self.slow <= 0.0
    }

    fn advance(&mut self, dt: f32) {
        // A remainder below half a tick is rounding, not another tick.
        let tick = |seconds: f32| {
            let left = seconds - dt;
            if left > dt * 0.5 { left } else { 0.0 }
        };
        self.shield_off = tick(self.shield_off);
        self.turrets_off = tick(self.turrets_off);
        self.drive_off = tick(self.drive_off);
        self.slow = tick(self.slow);
        if self.slow <= 0.0 {
            self.slow_factor = 1.0;
        }
    }
}

pub fn combat_effects(world: &World, entity: Entity) -> CombatEffects {
    world
        .get::<CombatEffects>(entity)
        .copied()
        .unwrap_or_default()
}

pub fn shield_is_off(world: &World, entity: Entity) -> bool {
    combat_effects(world, entity).shield_off > 0.0
}

pub fn turrets_are_off(world: &World, entity: Entity) -> bool {
    combat_effects(world, entity).turrets_off > 0.0
}

pub fn drive_is_off(world: &World, entity: Entity) -> bool {
    combat_effects(world, entity).drive_off > 0.0
}

/// Factor on the speed of `entity`; `1.0` unless it is slowed.
pub fn speed_factor(world: &World, entity: Entity) -> f32 {
    combat_effects(world, entity).slow_factor
}

/// Start the lasting part of `effect` on `target`.  Effects without one do
/// nothing here.
pub fn apply_effect(world: &mut World, target: Entity, effect: WeaponEffect) {
    let mut effects = combat_effects(world, target);
    let seconds = match effect {
        WeaponEffect::OwnShieldDown { seconds } => {
            effects.shield_off = effects.shield_off.max(seconds);
            seconds
        }
        WeaponEffect::Emp { seconds } => {
            effects.turrets_off = effects.turrets_off.max(seconds);
            effects.drive_off = effects.drive_off.max(seconds);
            seconds
        }
        WeaponEffect::DisableDrive { seconds } => {
            effects.drive_off = effects.drive_off.max(seconds);
            seconds
        }
        WeaponEffect::Slow {
            speed_factor,
            seconds,
        } => {
            effects.slow = effects.slow.max(seconds);
            effects.slow_factor = effects.slow_factor.min(speed_factor);
            seconds
        }
        _ => return,
    };
    let Ok(mut entity) = world.get_entity_mut(target) else {
        return;
    };
    entity.insert(effects);
    push_combat_event(
        world,
        CombatEvent::EffectApplied {
            target,
            effect,
            seconds,
        },
    );
}

pub(crate) fn advance_effects(world: &mut World, dt: f32) {
    let mut over = Vec::new();
    let mut query = world.query::<(Entity, &mut CombatEffects)>();
    for (entity, mut effects) in query.iter_mut(world) {
        effects.advance(dt);
        if effects.is_over() {
            over.push(entity);
        }
    }
    for entity in over {
        world.entity_mut(entity).remove::<CombatEffects>();
    }
}

/// A ship without drive keeps its velocity.  Returns `true` when that moved
/// `entity`, so its own controller has to leave it alone this tick.
pub(crate) fn drift_without_drive(
    world: &mut World,
    entity: Entity,
    dt: f32,
    bounds: Vec3,
) -> bool {
    if !drive_is_off(world, entity) {
        return false;
    }
    let (Some(position), Some(velocity)) = (
        world.get::<Position>(entity).map(|position| position.0),
        world.get::<Velocity>(entity).map(|velocity| velocity.0),
    ) else {
        return false;
    };
    let (position, velocity) = clamp_motion(position + velocity * dt, velocity, bounds);
    set_motion(world, entity, position, velocity);
    true
}
