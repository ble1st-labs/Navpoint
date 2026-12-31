//! Station trade data, docked repair, deterministic production, and content
//! definitions used by station defense.  Economics and prices are intentionally
//! outside this M2 interface.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::cargo::{
    CargoError, CargoHold, CargoStack, StationInventory, StationPermissions, validate_cargo_class,
};
use crate::definitions::{
    ALLOY_CARGO, CargoClassDefinition, DEFENSE_TYPES, ELECTRONICS_CARGO, EnergyPriority,
    FOOD_CARGO, FiringArc, HULL_SECTION_CARGO, HardpointDefinition, HardpointType, MEDIUM_LARGE,
    ModuleType, ORE_CARGO, POWER_CELL_CARGO, PRODUCTION_MODULE, REPAIR_MODULE, STRUCTURE_CARGO,
    TURRET_PULSE_WEAPON, TURRET_WEAPON_IDS,
};
use crate::energy::{ConsumerId, ConsumerState, EnergyConsumerRequest, EnergyError, EnergyState};
use crate::modules::{ModuleError, StationModuleInstance, StationModuleInventory};
use crate::state::ShipState;
use crate::turrets::{CombatEvent, push_combat_event};
use crate::{DockedTo, Station};

pub const STATION_CARGO_VOLUME_CAPACITY: f32 = 10_000.0;
pub const STATION_CARGO_MASS_CAPACITY: f32 = 10_000.0;
/// Finite storage for outputs awaiting delivery.  Reserved inputs remain in
/// the station's physical cargo accounting; pending outputs use this explicit
/// bounded module buffer rather than an unbounded side vector.
pub const STATION_MODULE_BUFFER_VOLUME_CAPACITY: f32 = 128.0;
pub const STATION_MODULE_BUFFER_MASS_CAPACITY: f32 = 128.0;
pub const STATION_HULL_MAX: f32 = 1_400.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct StationBufferCapacity {
    pub volume: f32,
    pub mass: f32,
}

impl Default for StationBufferCapacity {
    fn default() -> Self {
        Self {
            volume: STATION_MODULE_BUFFER_VOLUME_CAPACITY,
            mass: STATION_MODULE_BUFFER_MASS_CAPACITY,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StationBufferUsage {
    pub volume: f32,
    pub mass: f32,
}

pub fn station_buffer_usage(modules: &StationModuleInventory) -> StationBufferUsage {
    let mut usage = StationBufferUsage::default();
    for module in &modules.modules {
        for stack in &module.production.pending_outputs {
            usage.volume += stack.volume();
            usage.mass += stack.mass();
        }
    }
    usage
}

/// Reserved inputs still occupy the station's finite physical cargo envelope.
pub fn station_reserved_usage(modules: &StationModuleInventory) -> StationBufferUsage {
    let mut usage = StationBufferUsage::default();
    for module in &modules.modules {
        for stack in &module.production.reserved_inputs {
            usage.volume += stack.volume();
            usage.mass += stack.mass();
        }
    }
    usage
}

pub fn validate_station_buffers(
    modules: &StationModuleInventory,
    capacity: &StationBufferCapacity,
) -> Result<(), CargoError> {
    if !capacity.volume.is_finite()
        || !capacity.mass.is_finite()
        || capacity.volume < 0.0
        || capacity.mass < 0.0
    {
        return Err(CargoError::InvalidCapacity);
    }
    let usage = station_buffer_usage(modules);
    if !usage.volume.is_finite() || !usage.mass.is_finite() {
        return Err(CargoError::InvalidState);
    }
    if usage.volume > capacity.volume {
        return Err(CargoError::InsufficientVolume);
    }
    if usage.mass > capacity.mass {
        return Err(CargoError::InsufficientMass);
    }
    Ok(())
}

/// Validate physical stock plus reserved inputs against the finite station
/// cargo envelope, and independently validate the bounded pending-output
/// buffer.  Thus reserving inputs cannot create refill capacity out of thin
/// air, while pending delivery remains all-or-nothing and explicitly bounded.
pub fn validate_station_total_capacity(
    cargo: &CargoHold,
    modules: &StationModuleInventory,
    buffer_capacity: &StationBufferCapacity,
) -> Result<(), CargoError> {
    cargo.validate_state()?;
    validate_station_buffers(modules, buffer_capacity)?;
    let reserved = station_reserved_usage(modules);
    let used_volume = cargo.used_volume() + reserved.volume;
    let used_mass = cargo.used_mass() + reserved.mass;
    if !used_volume.is_finite() || !used_mass.is_finite() {
        return Err(CargoError::InvalidState);
    }
    if used_volume > cargo.volume_capacity {
        return Err(CargoError::InsufficientVolume);
    }
    if used_mass > cargo.mass_capacity {
        return Err(CargoError::InsufficientMass);
    }
    Ok(())
}

/// World-level preflight of a station's physical stock, reserved inputs, and
/// pending outputs against their finite capacities.  Missing components count
/// as invalid so that no station-module work (or energy allocation) is
/// attempted for an incomplete station.
pub(crate) fn station_buffers_within_capacity(world: &World, station: Entity) -> bool {
    let Some(inventory) = world.get::<StationInventory>(station) else {
        return false;
    };
    let Some(modules) = world.get::<StationModuleInventory>(station) else {
        return false;
    };
    let buffer_capacity = world
        .get::<StationBufferCapacity>(station)
        .copied()
        .unwrap_or_default();
    validate_station_total_capacity(&inventory.cargo, modules, &buffer_capacity).is_ok()
}
/// Hull points restored per allocated energy unit.  A repair module's
/// `energy_demand` therefore also determines its maximum hull/second rate.
pub const REPAIR_HULL_PER_ENERGY: f32 = 2.5;

/// One inert-until-commanded station turret definition.  Station defense uses
/// this same `HardpointDefinition` and the common solver in `turrets.rs`.
pub static STATION_DEFENSE_HARDPOINT: HardpointDefinition = HardpointDefinition {
    id: "station_defense_turret",
    hardpoint_type: HardpointType::RotatingTurret,
    local_position: Vec3::new(0.0, 13.0, -6.0),
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: DEFENSE_TYPES,
    accepted_sizes: MEDIUM_LARGE,
    accepted_weapon_ids: TURRET_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 2.0,
        max_range: 500.0,
        yaw_half_angle: 2.1,
        pitch_half_angle: 1.0,
        min_pitch: None,
    },
    rotation_speed: 1.5,
    aim_tolerance: 0.035,
    weapon: Some(&TURRET_PULSE_WEAPON),
};

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct StationHull {
    pub hull: f32,
    pub hull_max: f32,
}

impl StationHull {
    pub const fn new(hull_max: f32) -> Self {
        Self {
            hull: hull_max,
            hull_max,
        }
    }

    pub fn apply_damage(&mut self, amount: f32) -> f32 {
        if !amount.is_finite() || amount <= 0.0 || !self.hull.is_finite() {
            return self.hull;
        }
        let max = if self.hull_max.is_finite() {
            self.hull_max.max(0.0)
        } else {
            0.0
        };
        self.hull = (self.hull - amount).max(0.0).min(max);
        self.hull
    }
}

/// A price-free offer snapshot.  Quantity is unreserved station stock; the
/// interface deliberately contains no price, currency, or transaction method.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TradeOffer {
    pub class: &'static CargoClassDefinition,
    pub quantity: f32,
}

impl TradeOffer {
    pub const fn new(class: &'static CargoClassDefinition, quantity: f32) -> Self {
        Self { class, quantity }
    }

    pub const fn cargo_class(&self) -> &'static CargoClassDefinition {
        self.class
    }

    pub const fn available_quantity(&self) -> f32 {
        self.quantity
    }
}

/// Ordered content filter for the data-only trade interface.  Stock itself
/// remains in `StationInventory`; reserved production inputs are not in that
/// hold and consequently never appear as available offers.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct StationTrade {
    pub offered_classes: Vec<&'static CargoClassDefinition>,
}

impl StationTrade {
    pub fn offers(&self, inventory: &StationInventory) -> Vec<TradeOffer> {
        self.offered_classes
            .iter()
            .filter_map(|class| {
                let quantity = inventory.cargo.quantity(class);
                (quantity > 0.0).then_some(TradeOffer::new(class, quantity))
            })
            .collect()
    }
}

impl Default for StationTrade {
    fn default() -> Self {
        Self {
            // The classes of the prototype trade; the goods of the station
            // economy are kept in the terminals.
            offered_classes: vec![
                &ORE_CARGO,
                &FOOD_CARGO,
                &ALLOY_CARGO,
                &HULL_SECTION_CARGO,
                &STRUCTURE_CARGO,
                &ELECTRONICS_CARGO,
                &POWER_CELL_CARGO,
            ],
        }
    }
}

impl StationInventory {
    /// Price-free, unreserved stock offers in stable cargo order.
    pub fn trade_offers(&self) -> Vec<TradeOffer> {
        trade_offers(self)
    }
}

pub fn trade_offers(inventory: &StationInventory) -> Vec<TradeOffer> {
    inventory
        .cargo
        .stacks
        .iter()
        .filter(|stack| stack.quantity > 0.0)
        .map(|stack| TradeOffer::new(stack.class, stack.quantity))
        .collect()
}

pub fn station_trade_offers(world: &World, station: Entity) -> Option<Vec<TradeOffer>> {
    let inventory = world.get::<StationInventory>(station)?;
    Some(
        world
            .get::<StationTrade>(station)
            .map_or_else(|| trade_offers(inventory), |trade| trade.offers(inventory)),
    )
}

pub fn finite_station_inventory() -> StationInventory {
    StationInventory::new(
        CargoHold::new(STATION_CARGO_VOLUME_CAPACITY, STATION_CARGO_MASS_CAPACITY),
        StationPermissions::default(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepairTarget {
    pub ship: Entity,
    /// `None` means ship hull followed by every ship module in stable order;
    /// `Some(id)` restricts the request to that module's hull.
    pub target_module: Option<u64>,
}

impl RepairTarget {
    pub const fn ship(ship: Entity) -> Self {
        Self {
            ship,
            target_module: None,
        }
    }

    pub const fn module(ship: Entity, target_module: u64) -> Self {
        Self {
            ship,
            target_module: Some(target_module),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RepairRuntime {
    pub enabled: bool,
    pub target: Option<RepairTarget>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProductionRecipe {
    pub id: &'static str,
    pub inputs: &'static [CargoStack],
    pub outputs: &'static [CargoStack],
    pub duration_seconds: f32,
    /// Energy units/second at full allocation.  Progress is energy-based, so
    /// a brownout slows rather than skips or duplicates a recipe.
    pub energy_per_second: f32,
}

impl ProductionRecipe {
    pub fn total_energy(&self) -> f32 {
        self.duration_seconds * self.energy_per_second
    }

    pub fn validate(&self) -> Result<(), StationModuleError> {
        if self.id.is_empty()
            || !self.duration_seconds.is_finite()
            || self.duration_seconds <= 0.0
            || !self.energy_per_second.is_finite()
            || self.energy_per_second < 0.0
            || !self.total_energy().is_finite()
        {
            return Err(StationModuleError::InvalidRecipe);
        }
        for stack in self.inputs.iter().chain(self.outputs.iter()) {
            if !stack.quantity.is_finite() || stack.quantity <= 0.0 {
                return Err(StationModuleError::InvalidRecipe);
            }
            validate_cargo_class(stack.class).map_err(StationModuleError::Cargo)?;
        }
        Ok(())
    }
}

pub static ALLOY_RECIPE_INPUTS: &[CargoStack] = &[CargoStack::new(&ORE_CARGO, 2.0)];
pub static ALLOY_RECIPE_OUTPUTS: &[CargoStack] = &[CargoStack::new(&ALLOY_CARGO, 1.0)];
pub static ALLOY_PRODUCTION_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "alloy_from_ore",
    inputs: ALLOY_RECIPE_INPUTS,
    outputs: ALLOY_RECIPE_OUTPUTS,
    duration_seconds: 2.0,
    energy_per_second: 16.0,
};

/// Mutable one-shot production transaction.  Inputs are removed from station
/// stock and held here at start.  At duration, outputs are either deposited
/// atomically or retained in `pending_outputs`; no output is ever discarded.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductionRuntime {
    pub recipe: Option<&'static ProductionRecipe>,
    pub running: bool,
    pub enabled: bool,
    pub progress_seconds: f32,
    pub energy_invested: f32,
    pub reserved_inputs: Vec<CargoStack>,
    pub pending_outputs: Vec<CargoStack>,
    pub completed: bool,
    pub pending_reported: bool,
}

impl ProductionRuntime {
    pub const fn progress(&self) -> f32 {
        self.progress_seconds
    }

    pub const fn is_running(&self) -> bool {
        self.running
    }

    pub fn pending_output(&self) -> &[CargoStack] {
        &self.pending_outputs
    }

    pub fn progress_fraction(&self) -> f32 {
        let Some(recipe) = self.recipe else {
            return 0.0;
        };
        if recipe.duration_seconds > 0.0 {
            (self.progress_seconds / recipe.duration_seconds).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn has_pending_output(&self) -> bool {
        !self.pending_outputs.is_empty()
    }
}

impl Default for ProductionRuntime {
    fn default() -> Self {
        Self {
            recipe: None,
            running: false,
            enabled: false,
            progress_seconds: 0.0,
            energy_invested: 0.0,
            reserved_inputs: Vec::new(),
            pending_outputs: Vec::new(),
            completed: false,
            pending_reported: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationModuleError {
    UnknownModule,
    WrongModuleType,
    MissingRecipe,
    InvalidRecipe,
    AlreadyRunning,
    PendingOutput,
    NotDocked,
    WrongStation,
    InvalidTarget,
    MissingInventory,
    Cargo(CargoError),
    Module(ModuleError),
    Energy(EnergyError),
}

impl From<CargoError> for StationModuleError {
    fn from(error: CargoError) -> Self {
        Self::Cargo(error)
    }
}

impl From<EnergyError> for StationModuleError {
    fn from(error: EnergyError) -> Self {
        Self::Energy(error)
    }
}

impl From<ModuleError> for StationModuleError {
    fn from(error: ModuleError) -> Self {
        Self::Module(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepairRequestCommand {
    pub station: Entity,
    pub ship: Entity,
    /// `None` selects the first repair module in stable station order.
    pub repair_module: Option<u64>,
    /// `None` repairs ship hull and all module hulls; `Some` selects one module.
    pub target_module: Option<u64>,
}

impl RepairRequestCommand {
    pub const fn new(station: Entity, ship: Entity) -> Self {
        Self {
            station,
            ship,
            repair_module: None,
            target_module: None,
        }
    }

    pub const fn for_module(station: Entity, ship: Entity, target_module: u64) -> Self {
        Self {
            station,
            ship,
            repair_module: None,
            target_module: Some(target_module),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProductionStartCommand {
    pub station: Entity,
    pub module_instance_id: u64,
    /// `None` uses the recipe already associated with the module.
    pub recipe: Option<&'static ProductionRecipe>,
}

impl ProductionStartCommand {
    pub const fn new(
        station: Entity,
        module_instance_id: u64,
        recipe: &'static ProductionRecipe,
    ) -> Self {
        Self {
            station,
            module_instance_id,
            recipe: Some(recipe),
        }
    }

    pub const fn default_recipe(station: Entity, module_instance_id: u64) -> Self {
        Self {
            station,
            module_instance_id,
            recipe: None,
        }
    }
}

pub fn set_station_module_active(
    world: &mut World,
    station: Entity,
    instance_id: u64,
    active: bool,
) -> Result<(), StationModuleError> {
    let mut inventory = world
        .get::<StationModuleInventory>(station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let module = inventory
        .module_mut(instance_id)
        .ok_or(StationModuleError::UnknownModule)?;
    module.active = active;
    let defense_module =
        (module.definition.module_type == ModuleType::Defense).then_some(instance_id);
    world.entity_mut(station).insert(inventory);
    if defense_module.is_some()
        && let Some(mut defense) = world.get_mut::<crate::hardpoints::StationDefense>(station)
        && defense.module_instance_id == defense_module
    {
        // Match ship module activation's legacy convenience while leaving the
        // separate trigger and target gates untouched.
        defense.enabled = active;
    }
    Ok(())
}

pub fn set_production_enabled(
    world: &mut World,
    station: Entity,
    instance_id: u64,
    enabled: bool,
) -> Result<(), StationModuleError> {
    let mut inventory = world
        .get::<StationModuleInventory>(station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let module = inventory
        .module_mut(instance_id)
        .ok_or(StationModuleError::UnknownModule)?;
    if module.definition.module_type != ModuleType::Production {
        return Err(StationModuleError::WrongModuleType);
    }
    module.production.enabled = enabled;
    world.entity_mut(station).insert(inventory);
    Ok(())
}

pub fn request_repair(
    world: &mut World,
    command: RepairRequestCommand,
) -> Result<u64, StationModuleError> {
    let docked = world
        .get::<DockedTo>(command.ship)
        .copied()
        .ok_or(StationModuleError::NotDocked)?;
    if docked.station != command.station {
        return Err(StationModuleError::WrongStation);
    }
    if world.get::<ShipState>(command.ship).is_none() {
        return Err(StationModuleError::InvalidTarget);
    }
    if let Some(target_module) = command.target_module
        && world
            .get::<crate::modules::ModuleInventory>(command.ship)
            .and_then(|inventory| inventory.module(target_module))
            .is_none()
    {
        return Err(StationModuleError::InvalidTarget);
    }

    let mut inventory = world
        .get::<StationModuleInventory>(command.station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let index = if let Some(instance_id) = command.repair_module {
        let index = inventory
            .modules
            .iter()
            .position(|module| module.instance_id == instance_id)
            .ok_or(StationModuleError::UnknownModule)?;
        if inventory.modules[index].definition.module_type != ModuleType::Repair {
            return Err(StationModuleError::WrongModuleType);
        }
        index
    } else {
        inventory
            .modules
            .iter()
            .enumerate()
            .filter(|(_, module)| module.definition.module_type == ModuleType::Repair)
            .min_by_key(|(index, module)| (module.definition.definition_order, *index))
            .map(|(index, _)| index)
            .ok_or(StationModuleError::UnknownModule)?
    };
    let instance_id = inventory.modules[index].instance_id;
    inventory.modules[index].repair = RepairRuntime {
        enabled: true,
        target: Some(RepairTarget {
            ship: command.ship,
            target_module: command.target_module,
        }),
    };
    world.entity_mut(command.station).insert(inventory);
    Ok(instance_id)
}

pub fn cancel_repair(
    world: &mut World,
    station: Entity,
    instance_id: u64,
) -> Result<(), StationModuleError> {
    let mut inventory = world
        .get::<StationModuleInventory>(station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let module = inventory
        .module_mut(instance_id)
        .ok_or(StationModuleError::UnknownModule)?;
    if module.definition.module_type != ModuleType::Repair {
        return Err(StationModuleError::WrongModuleType);
    }
    module.repair = RepairRuntime::default();
    world.entity_mut(station).insert(inventory);
    Ok(())
}

/// Derived station energy targets for a module inventory: the integrated
/// base plus every installed module's capacitor capacity, and the base
/// generation plus every active module's production.  Shared by the
/// automatic energy step and the atomic mutation APIs so both always agree.
pub(crate) fn station_energy_targets(modules: &StationModuleInventory) -> (f32, f32) {
    let capacity = crate::energy::STATION_ENERGY_CAPACITY
        + modules
            .modules
            .iter()
            .map(|module| module.definition.capacitor_capacity)
            .sum::<f32>();
    let production = crate::energy::STATION_ENERGY_PRODUCTION
        + modules
            .modules
            .iter()
            .filter(|module| module.active)
            .map(|module| module.definition.energy_production)
            .sum::<f32>();
    (capacity, production)
}

/// Atomic world-level station energy capacity/generation mutation.  The
/// [`EnergyState::try_reconfigure`] preflight runs on a clone and the new
/// values are committed only when no stored energy would be lost; a reduction
/// below the stored charge is rejected before anything changes.  Direct ECS
/// field mutation remains the caller's responsibility, but this provided API
/// never silently clamps or deletes energy.
pub fn try_reconfigure_station_energy(
    world: &mut World,
    station: Entity,
    capacity: f32,
    generation_rate: f32,
) -> Result<(), EnergyError> {
    let Some(mut energy) = world.get::<EnergyState>(station).cloned() else {
        // No capacitor state exists; there is nothing that could lose energy.
        return Ok(());
    };
    energy.try_reconfigure(capacity, generation_rate)?;
    world.entity_mut(station).insert(energy);
    Ok(())
}

/// Atomic world-level station module removal.  The inventory change and the
/// derived energy reconfiguration are both preflighted on clones: a busy
/// producer (reserved inputs or pending outputs) is rejected by
/// [`StationModuleInventory::remove_module`], and a capacity reduction that
/// would strand stored charge is rejected by [`EnergyState::try_reconfigure`]
/// before either component is committed.  No stored energy is ever silently
/// clamped away.
///
/// Removing the module associated with [`crate::hardpoints::StationDefense`]
/// leaves that mount inert (its module lookup fails); callers clear or
/// reassign the defense association explicitly.
pub fn remove_station_module(
    world: &mut World,
    station: Entity,
    instance_id: u64,
) -> Result<StationModuleInstance, StationModuleError> {
    let modules = world
        .get::<StationModuleInventory>(station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let mut next = modules.clone();
    let removed = next.remove_module(instance_id)?;
    let (capacity, production) = station_energy_targets(&next);
    let mut energy = world.get::<EnergyState>(station).cloned();
    if let Some(energy) = &mut energy {
        // Preflight on the clone; any error leaves the world untouched.
        energy.try_reconfigure(capacity, production)?;
    }
    world.entity_mut(station).insert(next);
    if let Some(energy) = energy {
        world.entity_mut(station).insert(energy);
    }
    Ok(removed)
}

fn try_deposit_outputs(cargo: &CargoHold, outputs: &[CargoStack]) -> Result<CargoHold, CargoError> {
    let mut candidate = cargo.clone();
    // Every addition is performed on the clone.  Any capacity/stock error
    // leaves the caller's original hold and the pending output untouched.
    for stack in outputs {
        candidate.add(stack.class, stack.quantity)?;
    }
    Ok(candidate)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputPlacement {
    Direct,
    Pending,
}

/// Choose an atomic destination for a complete output vector.  The current
/// module's old reservation/pending vector is replaced in the probe, while all
/// other modules retain their latest buffered state.  Direct physical deposit
/// is preferred; bounded pending storage is the fallback; `Err` means neither
/// destination is currently valid and the caller must not mutate anything.
fn output_placement(
    cargo: &CargoHold,
    modules: &StationModuleInventory,
    module_index: usize,
    outputs: &[CargoStack],
    buffer_capacity: StationBufferCapacity,
) -> Result<OutputPlacement, CargoError> {
    let mut base = modules.clone();
    {
        let production = &mut base.modules[module_index].production;
        production.reserved_inputs.clear();
        production.pending_outputs.clear();
    }

    if let Ok(candidate) = try_deposit_outputs(cargo, outputs)
        && validate_station_total_capacity(&candidate, &base, &buffer_capacity).is_ok()
    {
        return Ok(OutputPlacement::Direct);
    }

    let mut pending = base;
    pending.modules[module_index].production.pending_outputs = outputs.to_vec();
    validate_station_total_capacity(cargo, &pending, &buffer_capacity)?;
    Ok(OutputPlacement::Pending)
}

/// Reserve every recipe input on a clone before committing either inventory.
pub fn start_production(
    world: &mut World,
    command: ProductionStartCommand,
) -> Result<u64, StationModuleError> {
    let mut modules = world
        .get::<StationModuleInventory>(command.station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let mut station_inventory = world
        .get::<StationInventory>(command.station)
        .cloned()
        .ok_or(StationModuleError::MissingInventory)?;
    let buffer_capacity = world
        .get::<StationBufferCapacity>(command.station)
        .copied()
        .unwrap_or_default();
    validate_station_total_capacity(&station_inventory.cargo, &modules, &buffer_capacity)?;
    let index = modules
        .modules
        .iter()
        .position(|module| module.instance_id == command.module_instance_id)
        .ok_or(StationModuleError::UnknownModule)?;
    if modules.modules[index].definition.module_type != ModuleType::Production {
        return Err(StationModuleError::WrongModuleType);
    }
    if modules.modules[index].production.running {
        return Err(StationModuleError::AlreadyRunning);
    }
    if modules.modules[index].production.has_pending_output() {
        return Err(StationModuleError::PendingOutput);
    }
    if !modules.modules[index].production.reserved_inputs.is_empty() {
        return Err(StationModuleError::AlreadyRunning);
    }
    let recipe = command
        .recipe
        .or(modules.modules[index].production.recipe)
        .ok_or(StationModuleError::MissingRecipe)?;
    recipe.validate()?;

    let mut new_cargo = station_inventory.cargo.clone();
    let mut reserved = Vec::with_capacity(recipe.inputs.len());
    for stack in recipe.inputs {
        new_cargo.remove(stack.class, stack.quantity)?;
        reserved.push(*stack);
    }
    station_inventory.cargo = new_cargo;
    {
        let production = &mut modules.modules[index].production;
        production.recipe = Some(recipe);
        production.running = true;
        production.enabled = true;
        production.progress_seconds = 0.0;
        production.energy_invested = 0.0;
        production.reserved_inputs = reserved;
        production.pending_outputs.clear();
        production.completed = false;
        production.pending_reported = false;
    }
    let instance_id = modules.modules[index].instance_id;
    validate_station_buffers(&modules, &buffer_capacity)?;
    validate_station_total_capacity(&station_inventory.cargo, &modules, &buffer_capacity)?;
    // Check both possible completion destinations on clones.  A direct fit
    // needs no pending buffer; otherwise the complete pending vector must fit.
    // Any error leaves the original cargo and module reservation untouched.
    output_placement(
        &station_inventory.cargo,
        &modules,
        index,
        recipe.outputs,
        buffer_capacity,
    )?;
    world
        .entity_mut(command.station)
        .insert((modules, station_inventory));
    push_combat_event(
        world,
        CombatEvent::ProductionStarted {
            station: command.station,
            module_instance_id: instance_id,
            recipe: recipe.id,
        },
    );
    Ok(instance_id)
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RepairNeed {
    pub ship_hull: f32,
    pub module_hull: f32,
}

impl RepairNeed {
    pub fn total(self) -> f32 {
        self.ship_hull + self.module_hull
    }
}

fn valid_repair_target(world: &World, station: Entity, target: RepairTarget) -> bool {
    world
        .get::<DockedTo>(target.ship)
        .is_some_and(|docked| docked.station == station)
        && world.get::<ShipState>(target.ship).is_some()
}

/// Current repairable hull, capped at each maximum and excluding full hulls.
pub fn repair_need(world: &World, station: Entity, module: &StationModuleInstance) -> RepairNeed {
    if !module.repair.enabled {
        return RepairNeed::default();
    }
    let Some(target) = module.repair.target else {
        return RepairNeed::default();
    };
    if !valid_repair_target(world, station, target) {
        return RepairNeed::default();
    }
    let mut need = RepairNeed::default();
    if target.target_module.is_none()
        && let Some(state) = world.get::<ShipState>(target.ship)
    {
        need.ship_hull = (state.hull_max - state.hull).max(0.0);
    }
    if let Some(inventory) = world.get::<crate::modules::ModuleInventory>(target.ship) {
        for ship_module in &inventory.modules {
            if target
                .target_module
                .is_some_and(|id| id != ship_module.instance_id)
            {
                continue;
            }
            need.module_hull += (ship_module.hull_max() - ship_module.hull).max(0.0);
        }
    }
    need
}

/// Need-capped repair request.  Full hulls produce no request and therefore
/// cannot waste a full tick of energy.
pub fn repair_energy_request(
    world: &World,
    station: Entity,
    module: &StationModuleInstance,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    if !module.active
        || module.definition.module_type != ModuleType::Repair
        || !fixed_delta_seconds.is_finite()
        || fixed_delta_seconds <= 0.0
        || module.definition.energy_demand <= 0.0
    {
        return None;
    }
    let needed = repair_need(world, station, module).total();
    if !needed.is_finite() || needed <= 0.0 {
        return None;
    }
    let dt = fixed_delta_seconds;
    let energy_for_need = needed / REPAIR_HULL_PER_ENERGY;
    let requested_energy = energy_for_need.min(module.definition.energy_demand * dt);
    let requested_rate = requested_energy / dt;
    if !requested_rate.is_finite() || requested_rate <= 0.0 || requested_energy <= 0.0 {
        return None;
    }
    Some(
        EnergyConsumerRequest::new(
            ConsumerId::StationModule(station, module.instance_id),
            EnergyPriority::RepairProduction,
            module.definition.definition_order,
            requested_rate,
        )
        .with_exact_energy(requested_energy),
    )
}

#[derive(Debug, Clone)]
struct ProjectedModuleHull {
    instance_id: u64,
    hull: f32,
    hull_max: f32,
}

#[derive(Debug, Clone)]
struct RepairProjection {
    ship: Entity,
    hull: f32,
    hull_max: f32,
    modules: Vec<ProjectedModuleHull>,
}

impl RepairProjection {
    fn from_world(world: &World, ship: Entity) -> Option<Self> {
        let state = world.get::<ShipState>(ship)?;
        let modules = world
            .get::<crate::modules::ModuleInventory>(ship)
            .map(|inventory| {
                inventory
                    .modules
                    .iter()
                    .map(|module| ProjectedModuleHull {
                        instance_id: module.instance_id,
                        hull: module.hull,
                        hull_max: module.hull_max(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            ship,
            hull: state.hull,
            hull_max: state.hull_max,
            modules,
        })
    }

    fn need(&self, target: RepairTarget) -> RepairNeed {
        let mut need = RepairNeed::default();
        if target.target_module.is_none() {
            need.ship_hull = (self.hull_max - self.hull).max(0.0);
        }
        for module in &self.modules {
            if target
                .target_module
                .is_some_and(|id| id != module.instance_id)
            {
                continue;
            }
            need.module_hull += (module.hull_max - module.hull).max(0.0);
        }
        need
    }

    fn apply_planned_repair(&mut self, target: RepairTarget, energy: f32) {
        if energy <= 0.0 || !energy.is_finite() {
            return;
        }
        let mut remaining_hull = energy * REPAIR_HULL_PER_ENERGY;
        if target.target_module.is_none() {
            let amount = (self.hull_max - self.hull).max(0.0).min(remaining_hull);
            self.hull = (self.hull + amount).min(self.hull_max);
            remaining_hull = (remaining_hull - amount).max(0.0);
        }
        for module in &mut self.modules {
            if remaining_hull <= 0.0 {
                break;
            }
            if target
                .target_module
                .is_some_and(|id| id != module.instance_id)
            {
                continue;
            }
            let amount = (module.hull_max - module.hull).max(0.0).min(remaining_hull);
            module.hull = (module.hull + amount).min(module.hull_max);
            remaining_hull = (remaining_hull - amount).max(0.0);
        }
    }
}

/// Build the energy request for one repair module, reserving need against
/// the shared per-ship projection so a second bay cannot consume energy
/// already assigned to an earlier bay.
fn repair_module_energy_request(
    world: &World,
    station: Entity,
    module: &StationModuleInstance,
    fixed_delta_seconds: f32,
    projections: &mut Vec<RepairProjection>,
) -> Option<EnergyConsumerRequest> {
    if !module.active
        || !module.repair.enabled
        || module.definition.energy_demand <= 0.0
        || !fixed_delta_seconds.is_finite()
        || fixed_delta_seconds <= 0.0
    {
        return None;
    }
    let target = module.repair.target?;
    if !valid_repair_target(world, station, target) {
        return None;
    }
    let projection_index = if let Some(index) = projections
        .iter()
        .position(|projection| projection.ship == target.ship)
    {
        index
    } else {
        let projection = RepairProjection::from_world(world, target.ship)?;
        projections.push(projection);
        projections.len() - 1
    };
    let needed = projections[projection_index].need(target).total();
    if !needed.is_finite() || needed <= 0.0 {
        return None;
    }
    let requested_energy = (needed / REPAIR_HULL_PER_ENERGY)
        .min(module.definition.energy_demand * fixed_delta_seconds);
    let requested_rate = requested_energy / fixed_delta_seconds;
    if !requested_rate.is_finite()
        || requested_rate <= 0.0
        || !requested_energy.is_finite()
        || requested_energy <= 0.0
    {
        return None;
    }
    projections[projection_index].apply_planned_repair(target, requested_energy);
    Some(
        EnergyConsumerRequest::new(
            ConsumerId::StationModule(station, module.instance_id),
            EnergyPriority::RepairProduction,
            module.definition.definition_order,
            requested_rate,
        )
        .with_exact_energy(requested_energy),
    )
}

/// Build the energy request for one continuous-demand (non-weapon) module.
fn continuous_module_energy_request(
    station: Entity,
    module: &StationModuleInstance,
) -> Option<EnergyConsumerRequest> {
    if !module.active || module.definition.is_weapon() || module.definition.energy_demand <= 0.0 {
        return None;
    }
    Some(EnergyConsumerRequest::new(
        ConsumerId::StationModule(station, module.instance_id),
        module.definition.priority(),
        module.definition.definition_order,
        module.definition.energy_demand,
    ))
}

/// Build station requests in the same stable order used by EnergyState.  Repair
/// projections reserve only need not already assigned to an earlier bay, so a
/// second bay cannot consume energy needed by production and refund it after
/// the lower-priority allocation has already been made.
pub(crate) fn build_station_consumer_requests(
    world: &World,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    let mut requests =
        crate::turrets::station_weapon_charge_requests(world, station, fixed_delta_seconds);
    let Some(inventory) = world.get::<StationModuleInventory>(station) else {
        return requests;
    };
    let mut order = (0..inventory.modules.len()).collect::<Vec<_>>();
    order.sort_by_key(|index| {
        let module = &inventory.modules[*index];
        (
            module.definition.priority(),
            module.definition.definition_order,
            *index,
        )
    });
    let mut projections: Vec<RepairProjection> = Vec::new();
    for index in order {
        let module = &inventory.modules[index];
        let request = match module.definition.module_type {
            ModuleType::Repair => repair_module_energy_request(
                world,
                station,
                module,
                fixed_delta_seconds,
                &mut projections,
            ),
            ModuleType::Production => {
                production_energy_request_capped(module, station, fixed_delta_seconds)
            }
            ModuleType::Defense => {
                // Defense has one authority: its prioritized weapon charge.
                None
            }
            _ => continuous_module_energy_request(station, module),
        };
        if let Some(request) = request {
            requests.push(request);
        }
    }
    requests
}

fn production_energy_tolerance(total: f32, nominal_energy: f32) -> f32 {
    let scale = total.abs().max(nominal_energy.abs());
    if scale == 0.0 || !scale.is_finite() {
        0.0
    } else {
        f32::EPSILON * scale * 16.0
    }
}

/// Production requests only the remaining energy for the current tick.  The
/// recipe/module caps make the duration boundary exact and prevent overcharging.
pub fn production_energy_request_capped(
    module: &StationModuleInstance,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    let production = &module.production;
    if !module.active
        || module.definition.module_type != ModuleType::Production
        || !production.running
        || !production.enabled
        || production.completed
        || production.has_pending_output()
        || !fixed_delta_seconds.is_finite()
        || fixed_delta_seconds <= 0.0
    {
        return None;
    }
    let recipe = production.recipe?;
    if recipe.energy_per_second <= 0.0 || module.definition.energy_demand <= 0.0 {
        return None;
    }
    let total = recipe.total_energy();
    let remaining = (total - production.energy_invested).max(0.0);
    if remaining <= 0.0 {
        return None;
    }
    let dt = fixed_delta_seconds;
    // The recipe and the installed module are independent limits.  Progress
    // later uses the allocation actually granted against this capped request.
    let nominal_energy = (recipe.energy_per_second * dt)
        .min(module.definition.energy_demand * dt)
        .min(remaining);
    let tolerance = production_energy_tolerance(total, nominal_energy);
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
            ConsumerId::StationModule(station, module.instance_id),
            EnergyPriority::RepairProduction,
            module.definition.definition_order,
            requested_rate,
        )
        .with_exact_energy(requested_energy),
    )
}

/// Legacy recipe-level request helper for manually driven headless ledgers.
/// Automatic station steps use [`production_energy_request_capped`] instead;
/// this compatibility helper intentionally does not silently reinterpret a
/// caller's explicitly injected manual allocation.
pub fn production_energy_request(
    module: &StationModuleInstance,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    let production = &module.production;
    if !module.active
        || module.definition.module_type != ModuleType::Production
        || !production.running
        || !production.enabled
        || production.completed
        || production.has_pending_output()
        || !fixed_delta_seconds.is_finite()
        || fixed_delta_seconds <= 0.0
    {
        return None;
    }
    let recipe = production.recipe?;
    if recipe.energy_per_second <= 0.0 {
        return None;
    }
    let remaining = (recipe.total_energy() - production.energy_invested).max(0.0);
    if remaining <= 0.0 {
        return None;
    }
    let requested_energy = (recipe.energy_per_second * fixed_delta_seconds).min(remaining);
    let requested_rate = requested_energy / fixed_delta_seconds;
    (requested_rate.is_finite() && requested_rate > 0.0).then_some(EnergyConsumerRequest::new(
        ConsumerId::StationModule(station, module.instance_id),
        EnergyPriority::RepairProduction,
        module.definition.definition_order,
        requested_rate,
    ))
}

fn allocated_for(energy: &EnergyState, id: ConsumerId) -> f32 {
    energy
        .consumer(id)
        .map_or(0.0, |consumer| consumer.allocated_energy)
}

/// Return unused allocated repair energy to the same capacitor and correct
/// the public allocation views.  This handles a target becoming full between
/// request construction and the station phase, including multiple repair bays.
fn refund_unused_energy(
    energy: &mut EnergyState,
    id: ConsumerId,
    amount: f32,
    fixed_delta_seconds: f32,
) {
    if !amount.is_finite() || amount <= 0.0 {
        return;
    }
    let consumer_allocated = energy
        .consumer(id)
        .map_or(0.0, |consumer| consumer.allocated_energy);
    let refund = amount
        .min(energy.last_allocated.max(0.0))
        .min(consumer_allocated.max(0.0));
    if refund <= 0.0 {
        return;
    }
    // Returning allocation is ledger-neutral: reduce allocated energy and
    // increase either stored energy or explicit curtailment by the same amount.
    let available_space = (energy.capacity - energy.stored).max(0.0);
    let stored_refund = refund.min(available_space);
    let curtailed_refund = (refund - stored_refund).max(0.0);
    energy.stored = (energy.stored + stored_refund).max(0.0);
    energy.last_curtailed += curtailed_refund;
    energy.last_allocated = (energy.last_allocated - refund).max(0.0);
    if let Some(consumer) = energy
        .consumers
        .iter_mut()
        .find(|consumer| consumer.id == id)
    {
        let used = (consumer.allocated_energy - refund).max(0.0);
        consumer.allocated_energy = used;
        consumer.allocated_rate = if fixed_delta_seconds > 0.0 {
            used / fixed_delta_seconds
        } else {
            0.0
        };
        consumer.supply_ratio = if consumer.requested_energy > 0.0 {
            (used / consumer.requested_energy).clamp(0.0, 1.0)
        } else {
            1.0
        };
    }
}

fn apply_repair_to_world(
    world: &mut World,
    station: Entity,
    module: &StationModuleInstance,
    allocated_energy: f32,
    fixed_delta_seconds: f32,
) -> (f32, f32, f32) {
    // Returns `(ship hull repaired, module hull repaired, energy used)`.
    if !module.active || !module.repair.enabled || allocated_energy <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let Some(target) = module.repair.target else {
        return (0.0, 0.0, 0.0);
    };
    if !valid_repair_target(world, station, target) {
        return (0.0, 0.0, 0.0);
    }
    let Some(mut ship_state) = world.get::<ShipState>(target.ship).cloned() else {
        return (0.0, 0.0, 0.0);
    };
    let Some(mut ship_inventory) = world
        .get::<crate::modules::ModuleInventory>(target.ship)
        .cloned()
    else {
        return (0.0, 0.0, 0.0);
    };
    let energy_cap = module.definition.energy_demand * fixed_delta_seconds;
    let usable_energy = allocated_energy.min(energy_cap).max(0.0);
    let mut remaining_hull = usable_energy * REPAIR_HULL_PER_ENERGY;
    let mut ship_repaired = 0.0;
    let mut module_repaired = 0.0;

    if target.target_module.is_none() {
        let missing = (ship_state.hull_max - ship_state.hull).max(0.0);
        let amount = missing.min(remaining_hull);
        if amount > 0.0 {
            ship_state.hull = (ship_state.hull + amount).min(ship_state.hull_max);
            ship_repaired = amount;
            remaining_hull = (remaining_hull - amount).max(0.0);
        }
    }
    for ship_module in &mut ship_inventory.modules {
        if remaining_hull <= 0.0 {
            break;
        }
        if target
            .target_module
            .is_some_and(|id| id != ship_module.instance_id)
        {
            continue;
        }
        let max = ship_module.hull_max();
        let missing = (max - ship_module.hull).max(0.0);
        let amount = missing.min(remaining_hull);
        if amount > 0.0 {
            ship_module.hull = (ship_module.hull + amount).min(max);
            module_repaired += amount;
            remaining_hull = (remaining_hull - amount).max(0.0);
        }
    }
    let repaired = ship_repaired + module_repaired;
    let used_energy = if repaired > 0.0 {
        repaired / REPAIR_HULL_PER_ENERGY
    } else {
        0.0
    };
    if repaired > 0.0 {
        world
            .entity_mut(target.ship)
            .insert((ship_state, ship_inventory));
    }
    (ship_repaired, module_repaired, used_energy)
}

fn complete_production(
    world: &mut World,
    station: Entity,
    module: &mut StationModuleInstance,
    cargo: &mut CargoHold,
    buffer: ProductionBufferContext<'_>,
) -> bool {
    let Some(recipe) = module.production.recipe else {
        return false;
    };
    let mut latest = buffer.modules.clone();
    latest.modules[buffer.module_index] = module.clone();
    let placement = match output_placement(
        cargo,
        &latest,
        buffer.module_index,
        recipe.outputs,
        buffer.capacity,
    ) {
        Ok(placement) => placement,
        Err(_) => return false,
    };
    let instance_id = module.instance_id;
    match placement {
        OutputPlacement::Direct => {
            let Ok(new_cargo) = try_deposit_outputs(cargo, recipe.outputs) else {
                return false;
            };
            *cargo = new_cargo;
            module.production.pending_outputs.clear();
            module.production.pending_reported = false;
        }
        OutputPlacement::Pending => {
            // All-or-nothing pending policy: the complete vector is retained
            // and retried without another energy request or completion event.
            module.production.pending_outputs = recipe.outputs.to_vec();
        }
    }
    module.production.progress_seconds = recipe.duration_seconds;
    // `energy_invested` is deliberately not snapped here.  The caller only
    // completes after the exact remaining energy was actually allocated.
    module.production.running = false;
    module.production.completed = true;
    module.production.enabled = false;
    module.production.reserved_inputs.clear();
    push_combat_event(
        world,
        CombatEvent::ProductionCompleted {
            station,
            module_instance_id: instance_id,
            recipe: recipe.id,
        },
    );
    if placement == OutputPlacement::Pending && !module.production.pending_reported {
        push_combat_event(
            world,
            CombatEvent::ProductionOutputPending {
                station,
                module_instance_id: instance_id,
                recipe: recipe.id,
            },
        );
        module.production.pending_reported = true;
    }
    true
}

#[derive(Clone, Copy)]
struct ProductionBufferContext<'a> {
    modules: &'a StationModuleInventory,
    module_index: usize,
    capacity: StationBufferCapacity,
}

/// Advance one production module and return the energy actually applied to
/// progress this tick.  Any allocated remainder is NOT refunded here; the
/// caller's universal exit pass in [`advance_station_modules`] refunds every
/// unapplied station-module allocation, so no return path can drain charge
/// without progress.
fn advance_production(
    world: &mut World,
    station: Entity,
    module: &mut StationModuleInstance,
    cargo: &mut CargoHold,
    energy: &EnergyState,
    fixed_delta_seconds: f32,
    buffer: ProductionBufferContext<'_>,
) -> f32 {
    let instance_id = module.instance_id;
    if module.production.has_pending_output() {
        let pending = module.production.pending_outputs.clone();
        let mut latest = buffer.modules.clone();
        latest.modules[buffer.module_index] = module.clone();
        if output_placement(
            cargo,
            &latest,
            buffer.module_index,
            &pending,
            buffer.capacity,
        ) == Ok(OutputPlacement::Direct)
            && let Ok(new_cargo) = try_deposit_outputs(cargo, &pending)
        {
            *cargo = new_cargo;
            module.production.pending_outputs.clear();
            module.production.pending_reported = false;
            let recipe = module.production.recipe.map_or("", |recipe| recipe.id);
            push_combat_event(
                world,
                CombatEvent::ProductionOutputDelivered {
                    station,
                    module_instance_id: instance_id,
                    recipe,
                },
            );
        }
        return 0.0;
    }
    if !module.production.running
        || module.production.completed
        || !module.active
        || !module.production.enabled
    {
        return 0.0;
    }
    let Some(recipe) = module.production.recipe else {
        return 0.0;
    };
    let id = ConsumerId::StationModule(station, instance_id);
    let allocated = allocated_for(energy, id);
    let mut applied = 0.0;
    if recipe.energy_per_second > 0.0 {
        let total = recipe.total_energy();
        let remaining = (total - module.production.energy_invested).max(0.0);
        // Keep a second cap at the point of use as well as in request building:
        // direct callers cannot turn a legacy/manual ledger into free progress.
        let tick_cap = (recipe.energy_per_second * fixed_delta_seconds)
            .min(module.definition.energy_demand * fixed_delta_seconds);
        let usable = if energy.station_module_limits_enforced {
            allocated
                .min(remaining)
                .min(tick_cap + production_energy_tolerance(total, tick_cap))
                .max(0.0)
        } else {
            // A manually constructed EnergyState is an explicit legacy
            // allocation override.  The automatic public step always sets the
            // enforcement flag above, so this cannot bypass station brownouts.
            allocated.min(remaining).max(0.0)
        };
        applied = usable;
        if remaining > 0.0 && usable >= remaining {
            // The exact remainder was allocated; only this case may canonicalize
            // the accumulated float to the recipe total.
            module.production.energy_invested = total;
            module.production.progress_seconds = recipe.duration_seconds;
        } else {
            module.production.energy_invested += usable;
            module.production.progress_seconds = (module.production.energy_invested
                / recipe.energy_per_second)
                .min(recipe.duration_seconds);
        }
    } else {
        module.production.progress_seconds = (module.production.progress_seconds
            + fixed_delta_seconds.max(0.0))
        .min(recipe.duration_seconds);
    }

    // Energy-based jobs complete only with the full actual energy ledger.  A
    // small zero-energy duration residue may use an ulp-aware time comparison,
    // but no energy value is ever invented to cross a recipe boundary.
    let complete = if recipe.energy_per_second > 0.0 {
        module.production.energy_invested >= recipe.total_energy()
    } else {
        let tolerance = f32::EPSILON * recipe.duration_seconds.abs().max(1.0) * 16.0;
        module.production.progress_seconds >= recipe.duration_seconds
            || recipe.duration_seconds - module.production.progress_seconds <= tolerance
    };
    if complete {
        // If neither direct nor bounded pending placement fits, the function
        // leaves the job reserved and retries without an event or output loss.
        let _ = complete_production(world, station, module, cargo, buffer);
    }
    applied
}

/// Reduce the tracked unapplied allocation of one consumer by the energy
/// actually applied to work.
fn mark_applied(unapplied: &mut [(ConsumerId, f32)], id: ConsumerId, applied: f32) {
    if !applied.is_finite() || applied <= 0.0 {
        return;
    }
    if let Some((_, remaining)) = unapplied.iter_mut().find(|(tracked, _)| *tracked == id) {
        *remaining = (*remaining - applied).max(0.0);
    }
}

/// Advance repair and production in stable definition order (vector order as
/// the tie breaker) using the allocation computed by the prioritized energy phase.
///
/// Every station-module allocation is tracked from the start: whatever has not
/// been applied to actual work when this function returns — on ANY exit path,
/// including missing components or a failed buffer preflight — is refunded to
/// the capacitor with balanced curtailment.  Blocked or invalid station state
/// therefore never drains charge without progress.
pub fn advance_station_modules(world: &mut World, station: Entity, fixed_delta_seconds: f32) {
    let Some(mut energy) = world.get::<EnergyState>(station).cloned() else {
        // No ledger exists; there is no allocation that could be drained.
        return;
    };
    // Snapshot every station-module allocation so the universal exit pass
    // below can refund whatever was not applied to actual work.
    let mut unapplied: Vec<(ConsumerId, f32)> = energy
        .consumers
        .iter()
        .filter_map(|consumer| match consumer.id {
            ConsumerId::StationModule(..) if consumer.allocated_energy > 0.0 => {
                Some((consumer.id, consumer.allocated_energy))
            }
            _ => None,
        })
        .collect();

    let modules = world.get::<StationModuleInventory>(station).cloned();
    let station_inventory = world.get::<StationInventory>(station).cloned();
    let buffer_capacity = world
        .get::<StationBufferCapacity>(station)
        .copied()
        .unwrap_or_default();
    // The module phase works only when both inventories exist and the bounded
    // pending-output buffer is within capacity.  The automatic energy phase
    // preflights the full physical+reserved+pending capacity before allocation;
    // this gate plus the universal refund pass below together guarantee that
    // no exit path drains charge without progress, even for direct callers
    // with manually built ledgers.
    let work_permitted = match (&modules, &station_inventory) {
        (Some(modules), Some(_)) => validate_station_buffers(modules, &buffer_capacity).is_ok(),
        _ => false,
    };

    if work_permitted {
        let mut modules = modules.expect("work_permitted checked the inventory");
        let mut station_inventory =
            station_inventory.expect("work_permitted checked the inventory");
        let mut module_order = (0..modules.modules.len()).collect::<Vec<_>>();
        module_order
            .sort_by_key(|index| (modules.modules[*index].definition.definition_order, *index));
        for index in module_order {
            let module_type = modules.modules[index].definition.module_type;
            let instance_id = modules.modules[index].instance_id;
            let id = ConsumerId::StationModule(station, instance_id);
            match module_type {
                ModuleType::Repair => {
                    let allocated = allocated_for(&energy, id);
                    let (ship_repaired, module_repaired, used) = apply_repair_to_world(
                        world,
                        station,
                        &modules.modules[index],
                        allocated,
                        fixed_delta_seconds,
                    );
                    mark_applied(&mut unapplied, id, used);
                    if ship_repaired > 0.0 || module_repaired > 0.0 {
                        push_combat_event(
                            world,
                            CombatEvent::RepairApplied {
                                station,
                                ship: modules.modules[index]
                                    .repair
                                    .target
                                    .map_or(station, |target| target.ship),
                                hull_repaired: ship_repaired,
                                module_hull_repaired: module_repaired,
                            },
                        );
                    }
                }
                ModuleType::Production => {
                    let mut module = modules.modules[index].clone();
                    let applied = advance_production(
                        world,
                        station,
                        &mut module,
                        &mut station_inventory.cargo,
                        &energy,
                        fixed_delta_seconds,
                        ProductionBufferContext {
                            modules: &modules,
                            module_index: index,
                            capacity: buffer_capacity,
                        },
                    );
                    mark_applied(&mut unapplied, id, applied);
                    modules.modules[index] = module;
                }
                _ => {
                    // Active continuous-demand consumers (non-weapon modules
                    // with a positive nameplate demand) consume their
                    // allocation simply by running; anything else remains
                    // unapplied and is refunded by the exit pass below.
                    let module = &modules.modules[index];
                    if module.active
                        && !module.definition.is_weapon()
                        && module.definition.energy_demand > 0.0
                    {
                        let allocated = allocated_for(&energy, id);
                        mark_applied(&mut unapplied, id, allocated);
                    }
                }
            }
        }
        world
            .entity_mut(station)
            .insert((modules, station_inventory));
    }

    // Universal exit pass: refund every unapplied station-module allocation
    // with balanced curtailment.  This runs on every path above, including a
    // failed preflight or missing components.
    for (id, amount) in unapplied {
        refund_unused_energy(&mut energy, id, amount, fixed_delta_seconds);
    }
    world.entity_mut(station).insert(energy);
}

/// Find a station module of a type in stable definition order, with vector
/// order as the tie breaker and no hash-map iteration.
pub fn first_station_module(
    world: &World,
    station: Entity,
    module_type: ModuleType,
) -> Option<u64> {
    world
        .get::<StationModuleInventory>(station)?
        .modules
        .iter()
        .enumerate()
        .filter(|(_, module)| module.definition.module_type == module_type)
        .min_by_key(|(index, module)| (module.definition.definition_order, *index))
        .map(|(_, module)| module.instance_id)
}

/// Default station content association used by `spawn_station` and available
/// to custom headless sectors.
pub fn configure_default_station_modules(
    inventory: &mut StationModuleInventory,
) -> Result<u64, ModuleError> {
    let defense = inventory.add_module(&crate::definitions::DEFENSE_MODULE, false)?;
    inventory.add_module(&REPAIR_MODULE, false)?;
    let production = inventory.add_module(&PRODUCTION_MODULE, false)?;
    if let Some(module) = inventory.module_mut(production) {
        module.production.recipe = Some(&ALLOY_PRODUCTION_RECIPE);
    }
    Ok(defense)
}

/// Return a station's defense module ID without changing any state.
pub fn station_defense_module(world: &World, station: Entity) -> Option<u64> {
    world.get::<Station>(station)?;
    first_station_module(world, station, ModuleType::Defense)
}

/// Keep this import-type checked in the public API: consumer reports are the
/// sole source of repair/production energy, never a raw capacitor draw.
pub fn consumer_allocated(consumer: Option<&ConsumerState>) -> f32 {
    consumer.map_or(0.0, |consumer| consumer.allocated_energy)
}
