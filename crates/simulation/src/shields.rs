//! Deterministic 360-degree ship shields with energy-coupled regeneration,
//! hit delay, and collapse reboot delay.

use bevy_ecs::prelude::*;

use crate::definitions::{EnergyPriority, ShieldDefinition};
use crate::energy::{ConsumerId, ConsumerState, EnergyConsumerRequest};
use crate::weapon_geometry::{energy_boundary_tolerance, time_boundary_tolerance};

/// Stable definition-order slot inside `EnergyPriority::WeaponsDefense` so
/// weapons charge first and shields consume remaining defense-tier energy.
const SHIELD_ENERGY_ORDER: usize = usize::MAX / 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShieldDamageResult {
    pub absorbed: f32,
    pub hull_overflow: f32,
    pub collapsed: bool,
}

/// Mutable 360-degree shield state for a ship.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ShieldState {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
    pub energy_per_shield: f32,
    pub regen_delay_seconds: f32,
    pub collapse_extra_delay_seconds: f32,
    pub delay_remaining: f32,
}

impl ShieldState {
    pub fn full(definition: ShieldDefinition) -> Self {
        let max = sanitize_non_negative(definition.max_shield);
        Self {
            current: max,
            max,
            regen_rate: sanitize_non_negative(definition.regen_rate),
            energy_per_shield: sanitize_non_negative(definition.energy_per_shield),
            regen_delay_seconds: sanitize_non_negative(definition.regen_delay_seconds),
            collapse_extra_delay_seconds: sanitize_non_negative(
                definition.collapse_extra_delay_seconds,
            ),
            delay_remaining: 0.0,
        }
    }

    pub fn new(definition: ShieldDefinition, current: f32) -> Self {
        let mut state = Self::full(definition);
        state.current = if current.is_finite() {
            current.clamp(0.0, state.max)
        } else {
            0.0
        };
        state
    }

    pub fn fraction(&self) -> f32 {
        if self.max > 0.0 && self.max.is_finite() && self.current.is_finite() {
            (self.current / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Route incoming damage through the 360-degree shield first, returning
    /// absorbed damage, remaining overflow for hull, and whether the hit
    /// collapsed the shield to zero.
    pub fn absorb_damage(&mut self, amount: f32) -> ShieldDamageResult {
        if !amount.is_finite() || amount <= 0.0 {
            return ShieldDamageResult {
                absorbed: 0.0,
                hull_overflow: 0.0,
                collapsed: false,
            };
        }
        let max = sanitize_non_negative(self.max);
        let current = if self.current.is_finite() {
            self.current.clamp(0.0, max)
        } else {
            0.0
        };
        let was_positive = current > 0.0;
        let absorbed = current.min(amount);
        let next = (current - absorbed).max(0.0);
        let hull_overflow = (amount - absorbed).max(0.0);
        let collapsed = was_positive && next <= 0.0;
        self.current = next;

        if max > 0.0 {
            let base_delay = sanitize_non_negative(self.regen_delay_seconds);
            let extra_delay = sanitize_non_negative(self.collapse_extra_delay_seconds);
            let target_delay = if collapsed {
                base_delay + extra_delay
            } else {
                base_delay
            };
            let existing = if self.delay_remaining.is_finite() {
                self.delay_remaining.max(0.0)
            } else {
                0.0
            };
            self.delay_remaining = existing.max(target_delay);
        }

        ShieldDamageResult {
            absorbed,
            hull_overflow,
            collapsed,
        }
    }

    /// Advance the post-hit / post-collapse regeneration delay timer.
    pub fn advance_delay(&mut self, fixed_delta_seconds: f32) {
        if !fixed_delta_seconds.is_finite() || fixed_delta_seconds <= 0.0 {
            return;
        }
        if !self.delay_remaining.is_finite() || self.delay_remaining <= 0.0 {
            self.delay_remaining = 0.0;
            return;
        }
        let dt = fixed_delta_seconds;
        if self.delay_remaining <= dt + time_boundary_tolerance(self.delay_remaining, dt) {
            self.delay_remaining = 0.0;
        } else {
            self.delay_remaining = (self.delay_remaining - dt).max(0.0);
        }
    }

    /// Build a prioritized `WeaponsDefense` energy request when the shield is
    /// below capacity and no longer delayed.  Full shields emit no request.
    pub fn regen_energy_request(
        &self,
        ship: Entity,
        fixed_delta_seconds: f32,
    ) -> Option<EnergyConsumerRequest> {
        if !fixed_delta_seconds.is_finite() || fixed_delta_seconds <= 0.0 {
            return None;
        }
        if !self.max.is_finite()
            || self.max <= 0.0
            || !self.current.is_finite()
            || self.current >= self.max
            || !self.regen_rate.is_finite()
            || self.regen_rate <= 0.0
            || !self.energy_per_shield.is_finite()
            || self.energy_per_shield <= 0.0
        {
            return None;
        }
        if self.delay_remaining.is_finite() && self.delay_remaining > 0.0 {
            return None;
        }
        let missing_shield = (self.max - self.current.max(0.0)).max(0.0);
        if missing_shield <= 0.0 {
            return None;
        }
        let dt = fixed_delta_seconds;
        let step_shield = self.regen_rate * dt;
        let remaining_energy = missing_shield * self.energy_per_shield;
        let nominal_energy = step_shield * self.energy_per_shield;
        let tolerance = energy_boundary_tolerance(remaining_energy, nominal_energy);
        let requested_energy = if remaining_energy <= nominal_energy + tolerance {
            remaining_energy
        } else {
            nominal_energy
        };
        let requested_rate = requested_energy / dt;
        if !requested_energy.is_finite()
            || requested_energy <= 0.0
            || !requested_rate.is_finite()
            || requested_rate <= 0.0
        {
            return None;
        }
        Some(
            EnergyConsumerRequest::new(
                ConsumerId::Shield(ship),
                EnergyPriority::WeaponsDefense,
                SHIELD_ENERGY_ORDER,
                requested_rate,
            )
            .with_exact_energy(requested_energy),
        )
    }

    /// Convert allocated energy into restored shield hit points.
    pub fn apply_allocated_energy(&mut self, allocated_energy: f32) {
        if !allocated_energy.is_finite()
            || allocated_energy <= 0.0
            || !self.max.is_finite()
            || self.max <= 0.0
            || !self.energy_per_shield.is_finite()
            || self.energy_per_shield <= 0.0
        {
            return;
        }
        let current = if self.current.is_finite() {
            self.current.clamp(0.0, self.max)
        } else {
            0.0
        };
        let remaining_energy = (self.max - current).max(0.0) * self.energy_per_shield;
        let restored = allocated_energy / self.energy_per_shield;
        let next = (current + restored).min(self.max);
        let reached = allocated_energy >= remaining_energy || next >= self.max;
        self.current = if reached { self.max } else { next };
    }
}

fn sanitize_non_negative(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

pub fn advance_ship_shield_timers(world: &mut World, ship: Entity, fixed_delta_seconds: f32) {
    if let Some(mut shield) = world.get_mut::<ShieldState>(ship) {
        shield.advance_delay(fixed_delta_seconds);
    }
}

pub fn ship_shield_energy_request(
    world: &World,
    ship: Entity,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    let shield = world.get::<ShieldState>(ship)?;
    shield.regen_energy_request(ship, fixed_delta_seconds)
}

pub fn apply_ship_shield_allocation(world: &mut World, ship: Entity, consumers: &[ConsumerState]) {
    let Some(consumer) = consumers
        .iter()
        .find(|consumer| consumer.id == ConsumerId::Shield(ship))
    else {
        return;
    };
    if let Some(mut shield) = world.get_mut::<ShieldState>(ship) {
        shield.apply_allocated_energy(consumer.allocated_energy);
    }
}

/// Public read-only shield view used by tests and the game HUD.
pub fn shield_state(world: &World, entity: Entity) -> Option<(f32, f32)> {
    world
        .get::<ShieldState>(entity)
        .map(|shield| (shield.current, shield.max))
}
