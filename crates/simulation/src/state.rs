//! Mutable ship state and world-level derived-state/mutation APIs.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::cargo::CargoHold;
use crate::definitions::{ModuleDefinition, ModuleSlot, ShipClassDefinition};
use crate::energy::EnergyState;
use crate::modules::{ModuleError, ModuleInstance, ModuleInventory};
use crate::reactor::reactor_of;
use crate::{Activity, DockedTo, Heading, PlayerShip, Position, Velocity};

/// All mutable hull/mass/flight-derived state is here, never in a static
/// definition.  Energy and cargo have their own components as well.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ShipState {
    pub class: &'static ShipClassDefinition,
    pub hull: f32,
    pub hull_max: f32,
    pub mass_dry: f32,
    pub reference_mass: f32,
    pub module_mass: f32,
    pub cargo_mass: f32,
    pub total_mass: f32,
    /// reference_mass / total_mass; exactly 1 for standard empty loadout.
    pub mass_factor: f32,
    /// Updated by the energy step and consumed by flight in the same step.
    pub propulsion_supply_ratio: f32,
    pub last_propulsion_demand: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipDerivedState {
    pub hull_max: f32,
    pub module_mass: f32,
    pub cargo_mass: f32,
    pub total_mass: f32,
    pub mass_factor: f32,
    pub cargo_volume_capacity: f32,
    pub cargo_mass_capacity: f32,
    pub energy_capacity: f32,
    pub energy_production: f32,
}

impl ShipState {
    pub fn new(
        class: &'static ShipClassDefinition,
        inventory: &ModuleInventory,
        cargo: &CargoHold,
    ) -> Self {
        let derived = derive_ship_state(class, inventory, cargo);
        Self {
            class,
            hull: derived.hull_max,
            hull_max: derived.hull_max,
            mass_dry: class.mass_dry,
            reference_mass: class.reference_mass,
            module_mass: derived.module_mass,
            cargo_mass: derived.cargo_mass,
            total_mass: derived.total_mass,
            mass_factor: derived.mass_factor,
            propulsion_supply_ratio: 1.0,
            last_propulsion_demand: 0.0,
        }
    }

    pub fn standard(inventory: &ModuleInventory, cargo: &CargoHold) -> Self {
        Self::new(&crate::definitions::STANDARD_SHIP_CLASS, inventory, cargo)
    }

    pub fn class_definition(&self) -> &'static ShipClassDefinition {
        self.class
    }

    pub fn total_mass(&self) -> f32 {
        self.total_mass
    }

    pub fn mass_factor(&self) -> f32 {
        self.mass_factor
    }

    pub fn hull_fraction(&self) -> f32 {
        if self.hull_max > 0.0 && self.hull_max.is_finite() {
            (self.hull / self.hull_max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Apply deterministic hull damage without implementing weapons or repair.
    pub fn apply_hull_damage(&mut self, amount: f32) -> Result<f32, HullError> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err(HullError::InvalidAmount);
        }
        if !self.hull.is_finite() || !self.hull_max.is_finite() {
            return Err(HullError::InvalidState);
        }
        self.hull = (self.hull - amount).clamp(0.0, self.hull_max);
        Ok(self.hull)
    }

    /// Refresh pure derived fields after a direct inventory/cargo mutation.
    /// ECS users should normally call `recompute_ship_derived`, which also
    /// refreshes cargo and energy capacities.
    pub fn refresh_derived(
        &mut self,
        inventory: &ModuleInventory,
        cargo: &CargoHold,
    ) -> ShipDerivedState {
        let derived = derive_ship_state(self.class, inventory, cargo);
        self.hull_max = derived.hull_max;
        self.hull = if self.hull.is_finite() {
            self.hull.clamp(0.0, derived.hull_max)
        } else {
            0.0
        };
        self.mass_dry = self.class.mass_dry;
        self.reference_mass = self.class.reference_mass;
        self.module_mass = derived.module_mass;
        self.cargo_mass = derived.cargo_mass;
        self.total_mass = derived.total_mass;
        self.mass_factor = derived.mass_factor;
        derived
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HullError {
    InvalidAmount,
    InvalidState,
}

pub fn derive_ship_state(
    class: &ShipClassDefinition,
    inventory: &ModuleInventory,
    cargo: &CargoHold,
) -> ShipDerivedState {
    let module_mass = inventory.module_mass();
    let (cargo_volume_capacity, cargo_mass_capacity) = crate::freight::hull_capacity(
        class.id,
        class.cargo_capacity.volume + inventory.cargo_volume_capacity(),
        class.cargo_capacity.mass + inventory.cargo_mass_capacity(),
    );
    let cargo_mass = cargo.cargo_mass();
    let total_mass = class.mass_dry + module_mass + cargo_mass;
    let mass_factor = if class.reference_mass.is_finite()
        && class.reference_mass > 0.0
        && total_mass.is_finite()
        && total_mass > 0.0
    {
        class.reference_mass / total_mass
    } else {
        0.0
    };
    ShipDerivedState {
        hull_max: class.hull_max + inventory.module_hull_max(),
        module_mass,
        cargo_mass,
        total_mass,
        mass_factor,
        cargo_volume_capacity,
        cargo_mass_capacity,
        energy_capacity: class.energy_capacity + inventory.capacitor_capacity(),
        energy_production: class.energy_production + inventory.energy_production(),
    }
}

/// The derived state of a ship that carries `mass` of cargo outside its hull.
pub fn with_carried_mass(
    class: &ShipClassDefinition,
    mut derived: ShipDerivedState,
    mass: f32,
) -> ShipDerivedState {
    derived.cargo_mass += mass;
    derived.total_mass += mass;
    if derived.total_mass.is_finite() && derived.total_mass > 0.0 && derived.mass_factor > 0.0 {
        derived.mass_factor = class.reference_mass / derived.total_mass;
    }
    derived
}

/// Recompute all derived values after any direct or commanded mutation.
/// Returns false when the entity does not have a complete ship runtime.
pub fn recompute_ship_derived(world: &mut World, ship: Entity) -> bool {
    let Some(state) = world.get::<ShipState>(ship) else {
        return false;
    };
    let class = state.class;
    let carried = crate::freight::carried_cargo_mass(world, ship);
    let Some(state) = world.get::<ShipState>(ship) else {
        return false;
    };
    let (derived, old_hull) = {
        let Some(inventory) = world.get::<ModuleInventory>(ship) else {
            return false;
        };
        let Some(cargo) = world.get::<CargoHold>(ship) else {
            return false;
        };
        let derived = derive_ship_state(class, inventory, cargo);
        (with_carried_mass(class, derived, carried), state.hull)
    };

    // Preflight the capacitor before touching any derived component.  A
    // direct inventory edit or a module removal must not silently clamp away
    // stored energy; callers receive `false` and can reject the transaction.
    let mut new_energy = world.get::<EnergyState>(ship).cloned();
    if let Some(energy) = &mut new_energy
        && energy
            .try_reconfigure(derived.energy_capacity, derived.energy_production)
            .is_err()
    {
        return false;
    }

    if let Some(mut cargo) = world.get_mut::<CargoHold>(ship) {
        cargo.volume_capacity = derived.cargo_volume_capacity;
        cargo.mass_capacity = derived.cargo_mass_capacity;
    }
    if let Some(mut state) = world.get_mut::<ShipState>(ship) {
        state.hull_max = derived.hull_max;
        state.hull = if old_hull.is_finite() {
            old_hull.clamp(0.0, derived.hull_max)
        } else {
            0.0
        };
        state.mass_dry = class.mass_dry;
        state.reference_mass = class.reference_mass;
        state.module_mass = derived.module_mass;
        state.cargo_mass = derived.cargo_mass;
        state.total_mass = derived.total_mass;
        state.mass_factor = derived.mass_factor;
    }
    if let Some(energy) = new_energy {
        world.entity_mut(ship).insert(energy);
    } else {
        world.entity_mut(ship).insert(EnergyState::full(
            derived.energy_capacity,
            derived.energy_production,
        ));
    }
    true
}

pub fn refresh_ship_mass(world: &mut World, ship: Entity) -> bool {
    recompute_ship_derived(world, ship)
}

pub fn ship_class(world: &World, ship: Entity) -> Option<&'static ShipClassDefinition> {
    world.get::<ShipState>(ship).map(|state| state.class)
}

fn preflight_inventory_transaction(
    world: &World,
    ship: Entity,
    class: &ShipClassDefinition,
    inventory: &ModuleInventory,
) -> Result<(), ModuleError> {
    let cargo = world
        .get::<CargoHold>(ship)
        .ok_or(ModuleError::UnknownModule)?;
    let derived = derive_ship_state(class, inventory, cargo);
    if !cargo.used_volume().is_finite()
        || !cargo.used_mass().is_finite()
        || cargo.used_volume() > derived.cargo_volume_capacity
        || cargo.used_mass() > derived.cargo_mass_capacity
    {
        return Err(ModuleError::CargoCapacityExceeded);
    }
    if let Some(energy) = world.get::<EnergyState>(ship)
        && energy.stored.is_finite()
        && energy.stored > derived.energy_capacity
    {
        return Err(ModuleError::EnergyCapacityExceeded);
    }
    Ok(())
}

fn commit_inventory_transaction(
    world: &mut World,
    ship: Entity,
    previous: ModuleInventory,
    next: ModuleInventory,
) -> Result<(), ModuleError> {
    world.entity_mut(ship).insert(next);
    if recompute_ship_derived(world, ship) {
        return Ok(());
    }
    // The preflight above normally makes this unreachable, but restore the
    // complete old inventory if a future derived check becomes fallible.
    world.entity_mut(ship).insert(previous);
    recompute_ship_derived(world, ship);
    Err(ModuleError::EnergyCapacityExceeded)
}

/// Mount through the ECS boundary.  The inventory is changed on a clone first,
/// then committed and derived mass/capacities are refreshed immediately.
pub fn mount_module(
    world: &mut World,
    ship: Entity,
    definition: &'static ModuleDefinition,
    slot: ModuleSlot,
) -> Result<u64, ModuleError> {
    if world.get::<DockedTo>(ship).is_none() {
        return Err(ModuleError::NotDocked);
    }
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let previous = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    let mut next = previous.clone();
    let instance_id = next.mount(class, definition, slot, true)?;
    // A reinstalled stowed module keeps its rounds; a fresh one has none.
    if instance_id >= previous.next_instance_id() {
        next.empty_magazine(instance_id);
    }
    preflight_inventory_transaction(world, ship, class, &next)?;
    commit_inventory_transaction(world, ship, previous, next)?;
    Ok(instance_id)
}

/// Mount a genuinely fresh instance, leaving any compatible stowed snapshot
/// untouched.  This is the explicit alternative to the resource-safe default
/// [`mount_module`] reinstall behavior.
pub fn mount_new_module(
    world: &mut World,
    ship: Entity,
    definition: &'static ModuleDefinition,
    slot: ModuleSlot,
) -> Result<u64, ModuleError> {
    if world.get::<DockedTo>(ship).is_none() {
        return Err(ModuleError::NotDocked);
    }
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let previous = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    let mut next = previous.clone();
    let instance_id = next.mount_new(class, definition, slot, true)?;
    next.empty_magazine(instance_id);
    preflight_inventory_transaction(world, ship, class, &next)?;
    commit_inventory_transaction(world, ship, previous, next)?;
    Ok(instance_id)
}

/// Reinstall the exact stowed instance, including hull, ammo, local charge,
/// cooldown, aim, target, and trigger state.
pub fn reinstall_module(
    world: &mut World,
    ship: Entity,
    instance_id: u64,
) -> Result<u64, ModuleError> {
    if world.get::<DockedTo>(ship).is_none() {
        return Err(ModuleError::NotDocked);
    }
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let previous = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    let mut next = previous.clone();
    next.reinstall(class, instance_id, true)?;
    preflight_inventory_transaction(world, ship, class, &next)?;
    commit_inventory_transaction(world, ship, previous, next)?;
    Ok(instance_id)
}

pub fn mount_module_at(
    world: &mut World,
    ship: Entity,
    definition: &'static ModuleDefinition,
    hardpoint_index: usize,
) -> Result<u64, ModuleError> {
    mount_module(
        world,
        ship,
        definition,
        ModuleSlot::Hardpoint(hardpoint_index),
    )
}

pub fn mount_internal_module(
    world: &mut World,
    ship: Entity,
    definition: &'static ModuleDefinition,
    internal_index: usize,
) -> Result<u64, ModuleError> {
    mount_module(
        world,
        ship,
        definition,
        ModuleSlot::Internal(internal_index),
    )
}

pub fn unmount_module(
    world: &mut World,
    ship: Entity,
    instance_id: u64,
) -> Result<ModuleInstance, ModuleError> {
    if world.get::<DockedTo>(ship).is_none() {
        return Err(ModuleError::NotDocked);
    }
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let previous = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    let mut next = previous.clone();
    let removed = next.unmount(class, instance_id, true)?;
    // Cargo and capacitor capacity are both checked on the clone before the
    // original inventory or energy state can be changed.
    preflight_inventory_transaction(world, ship, class, &next)?;
    commit_inventory_transaction(world, ship, previous, next)?;
    Ok(removed)
}

/// Change the weapon of a mount while docked, in one transaction: the weapon
/// there is stowed with its state and `definition` takes its place, active if
/// the old one was.  `None` only takes the weapon off.  A stowed weapon of the
/// same kind from this mount comes back with its rounds; a fresh one starts
/// empty.  Returns the instance now on the mount.
pub fn swap_weapon(
    world: &mut World,
    ship: Entity,
    hardpoint_index: usize,
    definition: Option<&'static ModuleDefinition>,
) -> Result<Option<u64>, ModuleError> {
    if world.get::<DockedTo>(ship).is_none() {
        return Err(ModuleError::NotDocked);
    }
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let previous = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    let mounted = previous
        .hardpoints
        .get(hardpoint_index)
        .ok_or(ModuleError::InvalidSlot)?
        .module_instance_id
        .and_then(|id| previous.module(id));
    // Only weapons are exchanged here; mining lasers and other utilities stay.
    if definition.is_some_and(|definition| definition.weapon.is_none())
        || mounted.is_some_and(|module| module.definition.weapon.is_none())
    {
        return Err(ModuleError::IncompatibleType);
    }
    if let (Some(module), Some(definition)) = (mounted, definition)
        && std::ptr::eq(module.definition, definition)
    {
        return Ok(Some(module.instance_id));
    }
    let active = mounted.is_some_and(|module| module.active);
    let mut next = previous.clone();
    if let Some(module) = mounted {
        next.unmount(class, module.instance_id, true)?;
    }
    let mut installed = None;
    if let Some(definition) = definition {
        let slot = ModuleSlot::Hardpoint(hardpoint_index);
        let instance_id = next.mount(class, definition, slot, true)?;
        if instance_id >= previous.next_instance_id() {
            next.empty_magazine(instance_id);
        }
        if active {
            next.set_active(class, instance_id, true, true)?;
        }
        installed = Some(instance_id);
    }
    preflight_inventory_transaction(world, ship, class, &next)?;
    commit_inventory_transaction(world, ship, previous, next)?;
    Ok(installed)
}

/// Change the reactor of a generator slot while docked: the reactor there is
/// stowed and `definition` takes its place.  A ship never goes without one, so
/// there is no way to only take it off.  Returns the instance now in the slot.
pub fn swap_reactor(
    world: &mut World,
    ship: Entity,
    internal_index: usize,
    definition: &'static ModuleDefinition,
) -> Result<u64, ModuleError> {
    if world.get::<DockedTo>(ship).is_none() {
        return Err(ModuleError::NotDocked);
    }
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let wanted = reactor_of(definition).ok_or(ModuleError::IncompatibleType)?;
    let previous = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    let mounted = previous
        .internal_occupancy
        .get(internal_index)
        .ok_or(ModuleError::InvalidSlot)?
        .and_then(|id| previous.module(id));
    if let Some(module) = mounted {
        let Some(reactor) = reactor_of(module.definition) else {
            return Err(ModuleError::IncompatibleType);
        };
        if reactor == wanted {
            return Ok(module.instance_id);
        }
    }
    let mut next = previous.clone();
    if let Some(module) = mounted {
        next.unmount(class, module.instance_id, true)?;
    }
    let slot = ModuleSlot::Internal(internal_index);
    let instance_id = next.mount(class, definition, slot, true)?;
    next.set_active(class, instance_id, true, true)?;
    preflight_inventory_transaction(world, ship, class, &next)?;
    commit_inventory_transaction(world, ship, previous, next)?;
    Ok(instance_id)
}

pub fn set_module_active(
    world: &mut World,
    ship: Entity,
    instance_id: u64,
    active: bool,
) -> Result<(), ModuleError> {
    let class = ship_class(world, ship).ok_or(ModuleError::UnknownModule)?;
    let docked = world.get::<DockedTo>(ship).is_some();
    let mut inventory = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(ModuleError::UnknownModule)?;
    inventory.set_active(class, instance_id, active, docked)?;
    world.entity_mut(ship).insert(inventory);
    recompute_ship_derived(world, ship);
    Ok(())
}

/// Add a complete runtime to an existing entity.  This is useful for tests
/// that construct their own sector and for the follow-up content agents.
pub fn initialize_ship_runtime(
    world: &mut World,
    ship: Entity,
    class: &'static ShipClassDefinition,
) {
    let inventory = ModuleInventory::new(class);
    let total = class.standard_cargo_capacity();
    let (volume, mass) = crate::freight::hull_capacity(class.id, total.volume, total.mass);
    let cargo = CargoHold::new(volume, mass);
    let state = ShipState::new(class, &inventory, &cargo);
    let energy = EnergyState::full(
        class.standard_energy_capacity(),
        class.standard_energy_production(),
    );
    let shield = crate::shields::ShieldState::full(class.shield);
    world
        .entity_mut(ship)
        .insert((state, inventory, cargo, energy, shield));
    crate::freight::fit_containers(world, ship, class);
    crate::equipment::equip(
        world,
        ship,
        crate::equipment::ShipEquipment::standard(class.id),
    );
}

/// Spawn a dynamic ship with a complete runtime.  Unlike `sector.player`,
/// which is driven by the legacy `ControlInput` resource, a dynamic ship is
/// driven by its own [`crate::ShipControlInput`] component, initialized here
/// to no input.
pub fn spawn_ship_with_class(
    world: &mut World,
    class: &'static ShipClassDefinition,
    position: Vec3,
) -> Entity {
    let ship = world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            PlayerShip,
            Activity::Active,
            crate::ShipControlInput::default(),
        ))
        .id();
    initialize_ship_runtime(world, ship, class);
    crate::register_ship_entity(world, ship);
    ship
}

pub fn spawn_standard_ship(world: &mut World, position: Vec3) -> Entity {
    spawn_ship_with_class(world, &crate::definitions::STANDARD_SHIP_CLASS, position)
}
