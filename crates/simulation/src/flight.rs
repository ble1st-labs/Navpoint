//! Mass- and energy-dependent player flight, retaining the M1 equations.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::definitions::{FlightDefinition, ShipClassId};
use crate::state::recompute_ship_derived;
use crate::{ControlInput, DockedTo, Heading, ShipState, SimulationConfig};

/// Values used by one flight tick.  The six M2 mass-scaled values are
/// acceleration, max_speed, both brake rates, turn_speed, and pitch_speed.
/// `max_pitch` is a geometric limit and remains the class limit as specified
/// by M2 section 4.  Rate/steering/braking effects additionally use supply;
/// max_speed is a cap and is therefore mass-scaled only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectiveFlight {
    pub acceleration: f32,
    pub max_speed: f32,
    pub brake_deceleration: f32,
    pub brake_input_deceleration: f32,
    pub turn_speed: f32,
    pub pitch_speed: f32,
    pub max_pitch: f32,
    pub mass_factor: f32,
    pub supply_ratio: f32,
}

impl FlightDefinition {
    pub fn effective(&self, mass_factor: f32, supply_ratio: f32) -> EffectiveFlight {
        let mass_factor = if mass_factor.is_finite() && mass_factor > 0.0 {
            mass_factor
        } else {
            0.0
        };
        let supply_ratio = if supply_ratio.is_finite() {
            supply_ratio.clamp(0.0, 1.0)
        } else {
            0.0
        };
        EffectiveFlight {
            acceleration: self.acceleration * mass_factor * supply_ratio,
            max_speed: self.max_speed * mass_factor,
            brake_deceleration: self.brake_deceleration * mass_factor * supply_ratio,
            brake_input_deceleration: self.brake_input_deceleration * mass_factor * supply_ratio,
            turn_speed: self.turn_speed * mass_factor * supply_ratio,
            pitch_speed: self.pitch_speed * mass_factor * supply_ratio,
            max_pitch: self.max_pitch,
            mass_factor,
            supply_ratio,
        }
    }

    pub fn scaled_by_mass(&self, mass_factor: f32) -> EffectiveFlight {
        self.effective(mass_factor, 1.0)
    }
}

impl SimulationConfig {
    /// The old player_* fields remain a legacy adapter for the Standard class.
    /// New classes use their immutable class flight table instead.
    pub fn flight_definition(&self) -> FlightDefinition {
        FlightDefinition {
            acceleration: self.player_acceleration,
            max_speed: self.player_max_speed,
            brake_deceleration: self.player_brake_deceleration,
            brake_input_deceleration: self.player_brake_input_deceleration,
            turn_speed: self.player_turn_speed,
            pitch_speed: self.player_pitch_speed,
            max_pitch: self.player_max_pitch,
        }
    }

    pub fn matches_standard_flight(&self) -> bool {
        self.flight_definition() == FlightDefinition::STANDARD
    }
}

pub fn effective_flight_for_ship(
    state: &ShipState,
    config: &SimulationConfig,
    supply_ratio: f32,
) -> EffectiveFlight {
    let base = if state.class.id == ShipClassId::Standard {
        config.flight_definition()
    } else {
        state.class.flight
    };
    base.effective(state.mass_factor, supply_ratio)
}

/// Apply one player flight tick.  The caller normally runs energy first; this
/// function also refreshes derived mass so direct callers cannot fly with a
/// stale post-mount/post-cargo mass.
///
/// For `0 < supply_ratio < 1`, the deterministic M1 scalar-speed model is
/// retained: inputs are clamped to [-1, 1], heading rates and all acceleration
/// /braking rates are multiplied by supply, speed remains nonnegative and is
/// aligned to the new heading, and the mass-scaled max_speed remains the cap.
/// Position integration and sector clamping are unchanged.  At zero supply the
/// separate drift branch below preserves the old velocity vector instead.
pub fn update_player_flight(
    world: &mut World,
    player: Entity,
    config: SimulationConfig,
    control: ControlInput,
    bounds: Vec3,
) {
    recompute_ship_derived(world, player);

    if let Some(docked) = world.get::<DockedTo>(player).copied() {
        let station_position = crate::position(world, docked.station);
        crate::set_motion(world, player, station_position, Vec3::ZERO);
        return;
    }

    let runtime = world.get::<ShipState>(player).map(|state| {
        (
            state.class,
            state.mass_factor,
            state.propulsion_supply_ratio,
        )
    });
    let (base, mass_factor, supply_ratio) = if let Some((class, mass, ratio)) = runtime {
        let base = if class.id == ShipClassId::Standard {
            config.flight_definition()
        } else {
            class.flight
        };
        (base, mass, ratio)
    } else {
        // Entities created by old callers without M2 components retain the
        // exact legacy adapter behavior.
        (config.flight_definition(), 1.0, 1.0)
    };
    let effective = base.effective(mass_factor, supply_ratio);
    let dt = config.fixed_delta_seconds;

    // Zero supply is a true drift branch: do not even normalize, steer, or
    // brake the old vector.  clamp_motion still applies sector boundaries and
    // can zero only the component that hit a boundary, as in M1.
    if effective.supply_ratio == 0.0 || effective.mass_factor == 0.0 {
        let current_velocity = crate::velocity(world, player);
        let next_position = crate::position(world, player) + current_velocity * dt;
        let (next_position, next_velocity) =
            crate::clamp_motion(next_position, current_velocity, bounds);
        crate::set_motion(world, player, next_position, next_velocity);
        return;
    }

    let mut heading = *world
        .get::<Heading>(player)
        .expect("player heading missing");
    heading.yaw = (heading.yaw + control.turn.clamp(-1.0, 1.0) * effective.turn_speed * dt)
        .rem_euclid(core::f32::consts::TAU);
    heading.pitch = (heading.pitch + control.pitch.clamp(-1.0, 1.0) * effective.pitch_speed * dt)
        .clamp(-effective.max_pitch, effective.max_pitch);
    *world
        .get_mut::<Heading>(player)
        .expect("player heading missing") = heading;

    let throttle = control.throttle.clamp(-1.0, 1.0);
    let current_speed = crate::velocity(world, player).length();
    let speed = if throttle > 0.0 {
        (current_speed + throttle * effective.acceleration * dt).min(effective.max_speed)
    } else if throttle < 0.0 {
        (current_speed + throttle * effective.brake_input_deceleration * dt).max(0.0)
    } else {
        (current_speed - effective.brake_deceleration * dt).max(0.0)
    };
    let velocity = heading.forward() * speed;
    let next_position = crate::position(world, player) + velocity * dt;
    let (next_position, next_velocity) = crate::clamp_motion(next_position, velocity, bounds);
    crate::set_motion(world, player, next_position, next_velocity);
}

/// Set both public ratio views atomically for deterministic tests/tools.
pub fn set_propulsion_supply_ratio(world: &mut World, ship: Entity, ratio: f32) {
    let ratio = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if let Some(mut state) = world.get_mut::<ShipState>(ship) {
        state.propulsion_supply_ratio = ratio;
    }
    if let Some(mut energy) = world.get_mut::<crate::EnergyState>(ship) {
        energy.propulsion_supply_ratio = ratio;
    }
}
