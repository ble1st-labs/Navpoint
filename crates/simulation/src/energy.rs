//! Fixed-step energy generation, capacitor storage, and prioritized allocation.

use bevy_ecs::prelude::*;

use crate::ControlInput;
use crate::definitions::{EnergyPriority, EngineDefinition, WeaponDefinition};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerId {
    Propulsion,
    Module(u64),
    /// One ordered ship hardpoint's prioritized charge request.
    Hardpoint(Entity, usize),
    /// 360-degree ship shield regeneration request.
    Shield(Entity),
    StationDefense(Entity),
    StationModule(Entity, u64),
    /// Useful for deterministic tools and tests that are not ECS modules.
    Custom(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnergyConsumerRequest {
    pub id: ConsumerId,
    pub priority: EnergyPriority,
    /// Stable definition order within `priority`; original request order is
    /// the final tie breaker.
    pub definition_order: usize,
    /// Requested energy units per second, not energy per tick.
    pub requested_rate: f32,
    /// Optional exact energy amount for this fixed step.  Final charge and
    /// production remainders use this to avoid a rate -> energy -> rate
    /// round trip losing an ulp at a boundary.  `None` retains the legacy
    /// `requested_rate * fixed_delta_seconds` behavior.
    pub exact_energy: Option<f32>,
}

impl EnergyConsumerRequest {
    pub const fn new(
        id: ConsumerId,
        priority: EnergyPriority,
        definition_order: usize,
        requested_rate: f32,
    ) -> Self {
        Self {
            id,
            priority,
            definition_order,
            requested_rate,
            exact_energy: None,
        }
    }

    /// Set an exact per-step request while retaining the rate-based public
    /// view.  This is intended for deterministic final remainders, not for
    /// bypassing consumer priority or capacitor limits.
    pub fn with_exact_energy(mut self, exact_energy: f32) -> Self {
        self.exact_energy = Some(exact_energy);
        self
    }

    /// Energy requested for one step, including an exact-remainder override.
    pub fn energy_for_step(&self, fixed_delta_seconds: f32) -> f32 {
        if !fixed_delta_seconds.is_finite() || fixed_delta_seconds <= 0.0 {
            return 0.0;
        }
        if let Some(exact) = self.exact_energy
            && exact.is_finite()
            && exact >= 0.0
        {
            return exact;
        }
        if self.requested_rate.is_finite() && self.requested_rate > 0.0 {
            let energy = self.requested_rate * fixed_delta_seconds;
            if energy.is_finite() { energy } else { 0.0 }
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsumerState {
    pub id: ConsumerId,
    pub priority: EnergyPriority,
    pub definition_order: usize,
    pub requested_rate: f32,
    pub requested_energy: f32,
    pub allocated_energy: f32,
    pub allocated_rate: f32,
    pub supply_ratio: f32,
}

impl ConsumerState {
    pub fn requested(&self) -> f32 {
        self.requested_energy
    }

    pub fn allocated(&self) -> f32 {
        self.allocated_energy
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnergyReport {
    pub fixed_delta_seconds: f32,
    /// Capacitor energy before generation and allocation in this step.
    pub stored_before: f32,
    pub generated_energy: f32,
    pub requested_energy: f32,
    pub allocated_energy: f32,
    pub stored_after: f32,
    /// Generated/stored energy that could not fit after allocations.  The
    /// balanced ledger is
    /// `stored_before + generated_energy =
    /// allocated_energy + stored_after + curtailed_energy` (up to f32
    /// roundoff), so overflow is never silently discarded.
    pub curtailed_energy: f32,
    pub propulsion_supply_ratio: f32,
}

/// Mutable capacitor and the most recent fixed-step allocation report.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct EnergyState {
    pub stored: f32,
    pub capacity: f32,
    /// Energy units/second from the integrated generator and active modules.
    pub generation_rate: f32,
    /// Energy units generated/requested/allocated during the latest step.
    pub last_generation: f32,
    pub last_requested: f32,
    pub last_allocated: f32,
    pub last_stored_before: f32,
    pub last_curtailed: f32,
    pub propulsion_supply_ratio: f32,
    /// Automatic station steps set this before allocation.  Manually constructed
    /// ledgers default to false, preserving the explicit legacy override used
    /// by focused headless tests; public `step` always enforces module limits.
    pub station_module_limits_enforced: bool,
    /// Allocation order is priority, definition order, then original order.
    pub consumers: Vec<ConsumerState>,
}

impl EnergyState {
    pub fn new(capacity: f32, generation_rate: f32, stored: f32) -> Self {
        let capacity = sanitize_capacity(capacity);
        let generation_rate = sanitize_rate(generation_rate);
        let stored = if stored.is_finite() {
            stored.clamp(0.0, capacity)
        } else {
            0.0
        };
        Self {
            stored,
            capacity,
            generation_rate,
            last_generation: 0.0,
            last_requested: 0.0,
            last_allocated: 0.0,
            last_stored_before: stored,
            last_curtailed: 0.0,
            propulsion_supply_ratio: 1.0,
            station_module_limits_enforced: false,
            consumers: Vec::new(),
        }
    }

    pub fn full(capacity: f32, generation_rate: f32) -> Self {
        let capacity = sanitize_capacity(capacity);
        Self::new(capacity, generation_rate, capacity)
    }

    pub fn stored_energy(&self) -> f32 {
        self.stored
    }

    pub fn energy(&self) -> f32 {
        self.stored
    }

    pub fn set_stored(&mut self, stored: f32) {
        self.stored = if stored.is_finite() {
            stored.clamp(0.0, self.capacity)
        } else {
            0.0
        };
    }

    /// Update derived capacity/production without resetting the capacitor.
    /// This legacy infallible adapter retains its historical clamping behavior;
    /// simulation module mutations use [`Self::try_reconfigure`] so an
    /// over-capacity removal is rejected before any state is committed.
    pub fn reconfigure(&mut self, capacity: f32, generation_rate: f32) {
        self.capacity = sanitize_capacity(capacity);
        self.generation_rate = sanitize_rate(generation_rate);
        self.set_stored(self.stored);
    }

    /// Fallible capacity update used by atomic module/cargo transactions.
    /// No field is changed when the existing stored energy would be lost.
    pub fn try_reconfigure(
        &mut self,
        capacity: f32,
        generation_rate: f32,
    ) -> Result<(), EnergyError> {
        let capacity = sanitize_capacity(capacity);
        if self.stored.is_finite() && self.stored > capacity {
            return Err(EnergyError::CapacityExceeded);
        }
        self.capacity = capacity;
        self.generation_rate = sanitize_rate(generation_rate);
        self.set_stored(self.stored);
        Ok(())
    }

    pub fn consumer(&self, id: ConsumerId) -> Option<&ConsumerState> {
        self.consumers.iter().find(|consumer| consumer.id == id)
    }

    pub fn supply_ratio(&self, id: ConsumerId) -> Option<f32> {
        self.consumer(id).map(|consumer| consumer.supply_ratio)
    }

    pub fn consumer_supply_ratio(&self, id: ConsumerId) -> Option<f32> {
        self.supply_ratio(id)
    }

    /// Advance exactly one fixed step.  Generation and every request are
    /// multiplied by `fixed_delta_seconds` once; no flight code applies a
    /// second energy delta.
    pub fn advance(
        &mut self,
        requests: &[EnergyConsumerRequest],
        fixed_delta_seconds: f32,
    ) -> EnergyReport {
        let dt = if fixed_delta_seconds.is_finite() && fixed_delta_seconds > 0.0 {
            fixed_delta_seconds
        } else {
            0.0
        };
        self.capacity = sanitize_capacity(self.capacity);
        self.generation_rate = sanitize_rate(self.generation_rate);
        self.set_stored(self.stored);

        let stored_before = self.stored;
        let generated_energy = self.generation_rate * dt;
        let available = stored_before + generated_energy;
        let mut remaining = if available.is_finite() {
            available.max(0.0)
        } else {
            0.0
        };
        let mut order: Vec<usize> = (0..requests.len()).collect();
        order.sort_by_key(|index| {
            let request = requests[*index];
            (request.priority, request.definition_order, *index)
        });

        let mut consumers = Vec::with_capacity(requests.len());
        let mut total_requested = 0.0;
        let mut total_allocated = 0.0;
        let mut propulsion_ratio = 1.0;
        for index in order {
            let request = requests[index];
            let valid_rate = request.requested_rate.is_finite() && request.requested_rate > 0.0;
            let mut requested_rate = if valid_rate {
                request.requested_rate
            } else {
                0.0
            };
            let requested_energy = request.energy_for_step(dt);
            if request.exact_energy.is_some() && dt > 0.0 {
                requested_rate = requested_energy / dt;
            }
            let allocated_energy = if requested_energy > 0.0 {
                requested_energy.min(remaining).max(0.0)
            } else {
                0.0
            };
            let supply_ratio = if requested_energy > 0.0 {
                (allocated_energy / requested_energy).clamp(0.0, 1.0)
            } else if valid_rate {
                0.0
            } else {
                // Zero-demand/active consumers impose no limitation.  Disabled
                // modules are normally omitted from the request list entirely.
                1.0
            };
            let allocated_rate = if dt > 0.0 { allocated_energy / dt } else { 0.0 };
            remaining = (remaining - allocated_energy).max(0.0);
            total_requested += requested_energy;
            total_allocated += allocated_energy;
            if request.id == ConsumerId::Propulsion {
                propulsion_ratio = supply_ratio;
            }
            consumers.push(ConsumerState {
                id: request.id,
                priority: request.priority,
                definition_order: request.definition_order,
                requested_rate,
                requested_energy,
                allocated_energy,
                allocated_rate,
                supply_ratio,
            });
        }

        // Keep the unallocated remainder explicit before applying the
        // capacitor ceiling.  In particular, a full capacitor with positive
        // generation reports curtailment instead of silently losing energy.
        let unallocated = if available.is_finite() {
            (available - total_allocated).max(0.0)
        } else {
            0.0
        };
        let stored_after = unallocated.min(self.capacity);
        let curtailed_energy = (unallocated - self.capacity).max(0.0);
        self.stored = stored_after;
        self.last_generation = generated_energy;
        self.last_requested = total_requested;
        self.last_allocated = total_allocated;
        self.last_stored_before = stored_before;
        self.last_curtailed = curtailed_energy;
        self.propulsion_supply_ratio = propulsion_ratio;
        self.consumers = consumers;

        EnergyReport {
            fixed_delta_seconds: dt,
            stored_before,
            generated_energy,
            requested_energy: total_requested,
            allocated_energy: total_allocated,
            stored_after: self.stored,
            curtailed_energy,
            propulsion_supply_ratio: propulsion_ratio,
        }
    }

    /// Explicit manual capacitor draw for legacy tools and focused energy
    /// tests.  The combat `step` never uses this path: weapon charging goes
    /// through `advance` and its prioritized consumer allocations instead.
    pub fn draw_energy(&mut self, amount: f32) -> Result<f32, EnergyError> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err(EnergyError::InvalidAmount);
        }
        if !self.stored.is_finite() || self.stored < amount {
            return Err(EnergyError::InsufficientEnergy);
        }
        self.stored -= amount;
        Ok(amount)
    }

    /// Legacy/manual helper only; deterministic combat does not call it in
    /// `step`, preventing a second spend at firing or a priority bypass.
    pub fn draw_weapon_charge(&mut self, weapon: &WeaponDefinition) -> Result<f32, EnergyError> {
        if weapon.charge_energy == 0.0 {
            return Ok(0.0);
        }
        self.draw_energy(weapon.charge_energy)
    }
}

impl Default for EnergyState {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnergyError {
    InvalidAmount,
    InsufficientEnergy,
    CapacityExceeded,
}

pub fn allocate_energy(
    state: &mut EnergyState,
    requests: &[EnergyConsumerRequest],
    fixed_delta_seconds: f32,
) -> EnergyReport {
    state.advance(requests, fixed_delta_seconds)
}

/// Exact M2 propulsion formula, with docked demand forced to zero.  Control
/// values are normally normalized by `ControlInput` producers; absolute values
/// are intentional and no brake-specific term is added.
pub fn propulsion_demand(engine: &EngineDefinition, control: ControlInput, docked: bool) -> f32 {
    if docked {
        return 0.0;
    }
    let finite_or_zero = |value: f32| if value.is_finite() { value } else { 0.0 };
    engine.propulsion_demand(
        finite_or_zero(control.throttle),
        finite_or_zero(control.turn),
        finite_or_zero(control.pitch),
    )
}

pub fn propulsion_demand_raw(
    engine: &EngineDefinition,
    throttle: f32,
    turn: f32,
    pitch: f32,
    docked: bool,
) -> f32 {
    if docked {
        0.0
    } else {
        engine.propulsion_demand(throttle, turn, pitch)
    }
}

fn sanitize_capacity(value: f32) -> f32 {
    if value.is_nan() || value <= 0.0 {
        0.0
    } else {
        value
    }
}

fn sanitize_rate(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

pub const STATION_ENERGY_CAPACITY: f32 = 100.0;
/// The reactor of a prototype station.
pub const STATION_ENERGY_PRODUCTION: f32 = crate::reactor::reactor_energy(
    crate::reactor::ReactorVariant::Standard,
    crate::reactor::PROTOTYPE_STATION_REACTOR_LEVEL,
);

/// Build the deterministic ship request list without advancing time.  This
/// compatibility wrapper uses the standard fixed delta; the step uses the
/// `_with_delta` form so custom fixed configs cannot mis-scale charge caps.
pub fn ship_consumer_requests(
    world: &World,
    ship: Entity,
    control: ControlInput,
) -> Vec<EnergyConsumerRequest> {
    ship_consumer_requests_with_delta(world, ship, control, crate::FIXED_DELTA_SECONDS)
}

pub fn ship_consumer_requests_with_delta(
    world: &World,
    ship: Entity,
    control: ControlInput,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    use crate::definitions::EnergyPriority;
    use crate::state::ShipState;
    use crate::{DockedTo, ModuleInventory};

    let Some(state) = world.get::<ShipState>(ship) else {
        return Vec::new();
    };
    let docked = world.get::<DockedTo>(ship).is_some();
    let drive_off = world.get::<crate::MainDriveOff>(ship).is_some();
    let mut main = control;
    let mut thruster_load = world
        .get::<crate::ThrusterInput>(ship)
        .map_or(0.0, |input| input.magnitude());
    if drive_off {
        main.throttle = 0.0;
        if control.throttle.is_finite() {
            thruster_load += control.throttle.abs().min(1.0);
        }
    }
    let mut demand = propulsion_demand(&state.class.engine_definition, main, docked);
    if !docked {
        demand += thruster_load * state.class.engine_definition.maneuver_demand;
    }
    let mut requests = vec![EnergyConsumerRequest::new(
        ConsumerId::Propulsion,
        EnergyPriority::Propulsion,
        0,
        demand,
    )];
    if let Some(inventory) = world.get::<ModuleInventory>(ship) {
        for module in &inventory.modules {
            // Ship weapons/defense use the same charge-only policy as station
            // defense.  Their nameplate continuous demand must not be added a
            // second time alongside a hardpoint charge request; only the idle
            // demand a weapon declares (point defense, defense pulse, mining
            // beams) is drawn on top.
            let demand = match module.definition.weapon {
                // Turrets switched off draw nothing.
                Some(weapon) if turret_is_off(world, ship, module.instance_id, weapon) => 0.0,
                Some(weapon) => weapon.idle_demand,
                None if module.definition.is_weapon() => 0.0,
                None => module.definition.energy_demand,
            };
            if module.active && demand > 0.0 {
                requests.push(EnergyConsumerRequest::new(
                    ConsumerId::Module(module.instance_id),
                    module.definition.priority(),
                    module.definition.definition_order,
                    demand,
                ));
            }
        }
    }
    requests.extend(crate::turrets::ship_weapon_charge_requests(
        world,
        ship,
        fixed_delta_seconds,
    ));
    if !crate::effects::shield_is_off(world, ship)
        && let Some(shield_request) =
            crate::shields::ship_shield_energy_request(world, ship, fixed_delta_seconds)
    {
        requests.push(shield_request);
    }
    requests
}

/// Whether the module sits in a turret whose ship has its turrets off.
fn turret_is_off(world: &World, ship: Entity, instance_id: u64, weapon: &WeaponDefinition) -> bool {
    use crate::fire_control::{FireControl, TurretMode, fire_control, turret_mode};
    if turret_mode(world, ship) != TurretMode::Off {
        return false;
    }
    let Some(class) = world.get::<crate::state::ShipState>(ship).map(|s| s.class) else {
        return false;
    };
    world
        .get::<crate::ModuleInventory>(ship)
        .into_iter()
        .flat_map(|inventory| &inventory.hardpoints)
        .filter(|hardpoint| hardpoint.module_instance_id == Some(instance_id))
        .filter_map(|hardpoint| class.hardpoint_definitions.get(hardpoint.definition_index))
        .any(|definition| fire_control(world, ship, definition, weapon) == FireControl::Turret)
}

/// Compatibility wrapper for callers that do not need a custom delta.
pub fn station_consumer_requests(world: &World, station: Entity) -> Vec<EnergyConsumerRequest> {
    station_consumer_requests_with_delta(world, station, crate::FIXED_DELTA_SECONDS)
}

/// Build station requests in stable module order.  Defense charging is built
/// by the common weapon solver; repair/production requests are need- and
/// remaining-energy-capped rather than blindly drawing their nameplate rate.
pub fn station_consumer_requests_with_delta(
    world: &World,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    crate::station_modules::build_station_consumer_requests(world, station, fixed_delta_seconds)
}

/// Advance one ship's energy and synchronize the public flight ratio view.
pub fn advance_ship_energy(
    world: &mut World,
    ship: Entity,
    control: ControlInput,
    fixed_delta_seconds: f32,
) -> Option<EnergyReport> {
    crate::state::recompute_ship_derived(world, ship);
    let requests = ship_consumer_requests_with_delta(world, ship, control, fixed_delta_seconds);
    let demand = requests
        .first()
        .map_or(0.0, |request| request.requested_rate);
    let mut energy = world.get::<EnergyState>(ship).cloned()?;
    let report = energy.advance(&requests, fixed_delta_seconds);
    let ratio = energy.propulsion_supply_ratio;
    let consumers = energy.consumers.clone();
    world.entity_mut(ship).insert(energy);
    // The only charging spend in the step: allocated energy is transferred
    // into the mount's local store, never drawn again at firing.
    crate::turrets::apply_ship_charge_allocations(world, ship, &consumers);
    crate::shields::apply_ship_shield_allocation(world, ship, &consumers);
    if let Some(mut state) = world.get_mut::<crate::state::ShipState>(ship) {
        state.propulsion_supply_ratio = ratio;
        state.last_propulsion_demand = demand;
    }
    Some(report)
}

pub fn advance_station_energy(
    world: &mut World,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Option<EnergyReport> {
    let mut requests = station_consumer_requests_with_delta(world, station, fixed_delta_seconds);
    // Preflight the station's physical stock, reserved inputs, and pending
    // outputs against their finite capacities BEFORE any request allocation.
    // When the buffers are over capacity the module phase cannot apply
    // station-module work, so no station-module energy is allocated at all:
    // charge is never drained without progress.
    if !crate::station_modules::station_buffers_within_capacity(world, station) {
        requests.retain(|request| !matches!(request.id, ConsumerId::StationModule(..)));
    }
    let mut energy = world.get::<EnergyState>(station).cloned()?;
    let (capacity, production) = world
        .get::<crate::modules::StationModuleInventory>(station)
        .map(crate::station_modules::station_energy_targets)
        .unwrap_or((STATION_ENERGY_CAPACITY, STATION_ENERGY_PRODUCTION));
    // Non-clamping reconfiguration as defense in depth: when a direct ECS
    // mutation (documented caller responsibility) reduced the derived capacity
    // below the stored charge, the previous targets are kept for this tick
    // rather than silently deleting stored energy.  Provided mutation APIs
    // (`remove_station_module`, `try_reconfigure_station_energy`) reject such
    // a reduction before commit, so this path only guards direct edits.
    let _ = energy.try_reconfigure(capacity, production);
    energy.station_module_limits_enforced = true;
    let report = energy.advance(&requests, fixed_delta_seconds);
    let consumers = energy.consumers.clone();
    world.entity_mut(station).insert(energy);
    crate::turrets::apply_station_charge_allocations(world, station, &consumers);
    Some(report)
}
