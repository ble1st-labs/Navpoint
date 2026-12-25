//! Cargo classes, ordered stacks, capacities, permissions, and atomic transfers.

use bevy_ecs::prelude::*;

use crate::definitions::{CargoCapacity, CargoClassDefinition, STANDARD_SHIP_CLASS};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CargoStack {
    pub class: &'static CargoClassDefinition,
    pub quantity: f32,
}

impl CargoStack {
    pub const fn new(class: &'static CargoClassDefinition, quantity: f32) -> Self {
        Self { class, quantity }
    }

    pub fn definition(&self) -> &'static CargoClassDefinition {
        self.class
    }

    pub fn volume(&self) -> f32 {
        self.class.volume(self.quantity)
    }

    pub fn mass(&self) -> f32 {
        self.class.mass(self.quantity)
    }
}

/// Mutable cargo state.  Capacities are total limits, not per-stack limits.
/// `f32::INFINITY` is accepted only as an explicit unlimited station capacity;
/// NaN and negative capacities are invalid.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct CargoHold {
    pub stacks: Vec<CargoStack>,
    pub volume_capacity: f32,
    pub mass_capacity: f32,
}

impl CargoHold {
    pub fn new(volume_capacity: f32, mass_capacity: f32) -> Self {
        Self {
            stacks: Vec::new(),
            volume_capacity,
            mass_capacity,
        }
    }

    pub fn with_capacity(capacity: CargoCapacity) -> Self {
        Self::new(capacity.volume, capacity.mass)
    }

    pub fn unlimited() -> Self {
        Self::with_capacity(CargoCapacity::UNLIMITED)
    }

    pub fn with_stacks(capacity: CargoCapacity, stacks: Vec<CargoStack>) -> Self {
        Self {
            stacks,
            volume_capacity: capacity.volume,
            mass_capacity: capacity.mass,
        }
    }

    pub fn capacity(&self) -> CargoCapacity {
        CargoCapacity {
            volume: self.volume_capacity,
            mass: self.mass_capacity,
        }
    }

    pub fn used_volume(&self) -> f32 {
        self.stacks.iter().map(CargoStack::volume).sum()
    }

    pub fn used_mass(&self) -> f32 {
        self.stacks.iter().map(CargoStack::mass).sum()
    }

    pub fn cargo_mass(&self) -> f32 {
        self.used_mass()
    }

    pub fn remaining_volume(&self) -> f32 {
        self.volume_capacity - self.used_volume()
    }

    pub fn remaining_mass(&self) -> f32 {
        self.mass_capacity - self.used_mass()
    }

    pub fn quantity(&self, class: &CargoClassDefinition) -> f32 {
        self.stacks
            .iter()
            .filter(|stack| stack.class.id == class.id)
            .map(|stack| stack.quantity)
            .sum()
    }

    pub fn quantity_by_id(&self, class_id: &str) -> f32 {
        self.stacks
            .iter()
            .filter(|stack| stack.class.id == class_id)
            .map(|stack| stack.quantity)
            .sum()
    }

    pub fn stack(&self, class: &CargoClassDefinition) -> Option<&CargoStack> {
        self.stacks.iter().find(|stack| stack.class.id == class.id)
    }

    /// Add one positive quantity atomically to this hold.
    pub fn add(
        &mut self,
        class: &'static CargoClassDefinition,
        quantity: f32,
    ) -> Result<(), CargoError> {
        validate_quantity(quantity)?;
        validate_cargo_class(class)?;
        self.validate_state()?;
        validate_addition(self, class, quantity)?;
        apply_addition(self, class, quantity);
        Ok(())
    }

    /// Remove one positive quantity atomically from this hold.
    pub fn remove(
        &mut self,
        class: &'static CargoClassDefinition,
        quantity: f32,
    ) -> Result<(), CargoError> {
        validate_quantity(quantity)?;
        validate_cargo_class(class)?;
        self.validate_state()?;
        validate_removal(self, class, quantity)?;
        apply_removal(self, class, quantity);
        Ok(())
    }

    pub fn validate_state(&self) -> Result<(), CargoError> {
        if !valid_capacity(self.volume_capacity) || !valid_capacity(self.mass_capacity) {
            return Err(CargoError::InvalidCapacity);
        }
        for stack in &self.stacks {
            if !stack.quantity.is_finite() || stack.quantity < 0.0 {
                return Err(CargoError::InvalidState);
            }
            validate_cargo_class(stack.class)?;
        }
        if !self.used_volume().is_finite()
            || !self.used_mass().is_finite()
            || !self
                .stacks
                .iter()
                .map(|stack| stack.quantity)
                .sum::<f32>()
                .is_finite()
        {
            return Err(CargoError::InvalidState);
        }
        if self.used_volume() > self.volume_capacity || self.used_mass() > self.mass_capacity {
            return Err(CargoError::InvalidState);
        }
        Ok(())
    }
}

impl Default for CargoHold {
    fn default() -> Self {
        Self::with_capacity(STANDARD_SHIP_CLASS.standard_cargo_capacity())
    }
}

fn valid_capacity(value: f32) -> bool {
    !value.is_nan() && value >= 0.0
}

pub fn validate_quantity(quantity: f32) -> Result<(), CargoError> {
    if !quantity.is_finite() || quantity <= 0.0 {
        return Err(CargoError::InvalidQuantity);
    }
    Ok(())
}

pub fn validate_cargo_class(class: &CargoClassDefinition) -> Result<(), CargoError> {
    if !class.unit_volume.is_finite()
        || !class.unit_mass.is_finite()
        || !class.mass_factor.is_finite()
        || class.unit_volume <= 0.0
        || class.unit_mass <= 0.0
        || class.mass_factor <= 0.0
    {
        return Err(CargoError::InvalidCargoClass);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CargoTransferDirection {
    /// Station stock -> ship hold.
    Load,
    /// Ship hold -> station stock.
    Unload,
}

pub type TransferDirection = CargoTransferDirection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationPermissions {
    pub allow_load: bool,
    pub allow_unload: bool,
    /// Empty means all cargo classes are permitted.  The vector is ordered and
    /// contains definition IDs, never runtime mutable state.
    pub allowed_classes: Vec<&'static str>,
}

impl StationPermissions {
    pub fn allows(&self, direction: CargoTransferDirection, class: &CargoClassDefinition) -> bool {
        let direction_allowed = match direction {
            CargoTransferDirection::Load => self.allow_load,
            CargoTransferDirection::Unload => self.allow_unload,
        };
        direction_allowed
            && (self.allowed_classes.is_empty() || self.allowed_classes.contains(&class.id))
    }

    pub fn restrictive() -> Self {
        Self {
            allow_load: false,
            allow_unload: false,
            allowed_classes: Vec::new(),
        }
    }
}

impl Default for StationPermissions {
    fn default() -> Self {
        Self {
            allow_load: true,
            allow_unload: true,
            allowed_classes: Vec::new(),
        }
    }
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct StationInventory {
    pub cargo: CargoHold,
    pub permissions: StationPermissions,
}

impl StationInventory {
    pub fn new(cargo: CargoHold, permissions: StationPermissions) -> Self {
        Self { cargo, permissions }
    }

    pub fn with_stock(
        class: &'static CargoClassDefinition,
        quantity: f32,
    ) -> Result<Self, CargoError> {
        let mut inventory = Self::default();
        inventory.cargo.add(class, quantity)?;
        Ok(inventory)
    }

    pub fn stocks(&self) -> &[CargoStack] {
        &self.cargo.stacks
    }
}

impl Default for StationInventory {
    fn default() -> Self {
        Self {
            cargo: CargoHold::unlimited(),
            permissions: StationPermissions::default(),
        }
    }
}

pub type StationCargo = StationInventory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CargoError {
    InvalidQuantity,
    InvalidCargoClass,
    InvalidCapacity,
    InvalidState,
    InsufficientStock,
    InsufficientVolume,
    InsufficientMass,
    PermissionDenied,
    NotDocked,
    WrongStation,
    MissingInventory,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CargoTransferReceipt {
    pub direction: CargoTransferDirection,
    pub class: &'static CargoClassDefinition,
    pub quantity: f32,
    pub ship_quantity: f32,
    pub station_quantity: f32,
    pub ship_cargo_mass: f32,
}

/// Pure two-sided transfer.  Every validation is completed before the first
/// mutation, so an error cannot leave a partial transfer behind.
pub fn transfer_cargo_between(
    ship: &mut CargoHold,
    station: &mut CargoHold,
    class: &'static CargoClassDefinition,
    quantity: f32,
    direction: CargoTransferDirection,
    permissions: &StationPermissions,
) -> Result<CargoTransferReceipt, CargoError> {
    validate_quantity(quantity)?;
    validate_cargo_class(class)?;
    if !permissions.allows(direction, class) {
        return Err(CargoError::PermissionDenied);
    }
    ship.validate_state()?;
    station.validate_state()?;

    match direction {
        CargoTransferDirection::Load => {
            validate_removal(station, class, quantity)?;
            validate_addition(ship, class, quantity)?;
            apply_removal(station, class, quantity);
            apply_addition(ship, class, quantity);
        }
        CargoTransferDirection::Unload => {
            validate_removal(ship, class, quantity)?;
            validate_addition(station, class, quantity)?;
            apply_removal(ship, class, quantity);
            apply_addition(station, class, quantity);
        }
    }

    Ok(CargoTransferReceipt {
        direction,
        class,
        quantity,
        ship_quantity: ship.quantity(class),
        station_quantity: station.quantity(class),
        ship_cargo_mass: ship.cargo_mass(),
    })
}

fn validate_addition(
    hold: &CargoHold,
    class: &CargoClassDefinition,
    quantity: f32,
) -> Result<(), CargoError> {
    let additional_volume = class.volume(quantity);
    let additional_mass = class.mass(quantity);
    if !additional_volume.is_finite() || !additional_mass.is_finite() {
        return Err(CargoError::InvalidQuantity);
    }
    let used_volume = hold.used_volume();
    let used_mass = hold.used_mass();
    if !used_volume.is_finite() || !used_mass.is_finite() {
        return Err(CargoError::InvalidState);
    }
    let next_quantity = hold.quantity(class) + quantity;
    let next_volume = used_volume + additional_volume;
    let next_mass = used_mass + additional_mass;
    if !next_quantity.is_finite() || !next_volume.is_finite() || !next_mass.is_finite() {
        return Err(CargoError::InvalidQuantity);
    }
    if next_volume > hold.volume_capacity {
        return Err(CargoError::InsufficientVolume);
    }
    if next_mass > hold.mass_capacity {
        return Err(CargoError::InsufficientMass);
    }
    Ok(())
}

fn validate_removal(
    hold: &CargoHold,
    class: &CargoClassDefinition,
    quantity: f32,
) -> Result<(), CargoError> {
    if hold.quantity(class) < quantity {
        return Err(CargoError::InsufficientStock);
    }
    Ok(())
}

fn apply_addition(hold: &mut CargoHold, class: &'static CargoClassDefinition, quantity: f32) {
    if let Some(stack) = hold
        .stacks
        .iter_mut()
        .find(|stack| stack.class.id == class.id)
    {
        stack.quantity += quantity;
    } else {
        hold.stacks.push(CargoStack::new(class, quantity));
    }
}

fn apply_removal(hold: &mut CargoHold, class: &CargoClassDefinition, quantity: f32) {
    // Stacks are normally consolidated by `apply_addition`.  Walking all
    // matching stacks also keeps the public ordered representation safe if a
    // tool constructed duplicate stacks directly.
    let mut remaining_to_remove = quantity;
    let mut index = 0;
    while index < hold.stacks.len() && remaining_to_remove > 0.0 {
        if hold.stacks[index].class.id != class.id {
            index += 1;
            continue;
        }
        let available = hold.stacks[index].quantity;
        let removed = available.min(remaining_to_remove);
        let remaining = available - removed;
        remaining_to_remove -= removed;
        if remaining == 0.0 {
            hold.stacks.remove(index);
        } else {
            hold.stacks[index].quantity = remaining;
            index += 1;
        }
    }
}

/// Docked, permission-checked ECS transfer with all-or-nothing commits.
pub fn transfer_cargo(
    world: &mut World,
    ship: Entity,
    station: Entity,
    class: &'static CargoClassDefinition,
    quantity: f32,
    direction: CargoTransferDirection,
) -> Result<CargoTransferReceipt, CargoError> {
    use crate::DockedTo;
    use crate::state::recompute_ship_derived;

    let docked = world
        .get::<DockedTo>(ship)
        .copied()
        .ok_or(CargoError::NotDocked)?;
    if docked.station != station || ship == station {
        return Err(CargoError::WrongStation);
    }
    let ship_hold = world
        .get::<CargoHold>(ship)
        .cloned()
        .ok_or(CargoError::MissingInventory)?;
    let station_inventory = world
        .get::<StationInventory>(station)
        .cloned()
        .ok_or(CargoError::MissingInventory)?;
    let modules = world
        .get::<crate::modules::StationModuleInventory>(station)
        .cloned()
        .unwrap_or_else(crate::modules::StationModuleInventory::new);
    let buffer_capacity = world
        .get::<crate::station_modules::StationBufferCapacity>(station)
        .copied()
        .unwrap_or_default();
    crate::station_modules::validate_station_total_capacity(
        &station_inventory.cargo,
        &modules,
        &buffer_capacity,
    )?;
    let mut new_ship = ship_hold;
    let mut new_station = station_inventory;
    let receipt = transfer_cargo_between(
        &mut new_ship,
        &mut new_station.cargo,
        class,
        quantity,
        direction,
        &new_station.permissions,
    )?;
    crate::station_modules::validate_station_total_capacity(
        &new_station.cargo,
        &modules,
        &buffer_capacity,
    )?;

    // Both replacements are infallible after the complete validation above;
    // no source mutation happens before the destination has passed its checks.
    world.entity_mut(ship).insert(new_ship);
    world.entity_mut(station).insert(new_station);
    recompute_ship_derived(world, ship);
    Ok(receipt)
}

pub fn load_cargo(
    world: &mut World,
    ship: Entity,
    station: Entity,
    class: &'static CargoClassDefinition,
    quantity: f32,
) -> Result<CargoTransferReceipt, CargoError> {
    transfer_cargo(
        world,
        ship,
        station,
        class,
        quantity,
        CargoTransferDirection::Load,
    )
}

pub fn unload_cargo(
    world: &mut World,
    ship: Entity,
    station: Entity,
    class: &'static CargoClassDefinition,
    quantity: f32,
) -> Result<CargoTransferReceipt, CargoError> {
    transfer_cargo(
        world,
        ship,
        station,
        class,
        quantity,
        CargoTransferDirection::Unload,
    )
}
