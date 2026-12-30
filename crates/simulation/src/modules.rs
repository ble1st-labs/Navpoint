//! Mutable module instances and deterministic inventory occupancy.

use bevy_ecs::prelude::*;

use crate::definitions::{
    ModuleDefinition, ModuleSize, ModuleSlot, ModuleType, STANDARD_SHIP_CLASS, ShipClassDefinition,
};
use crate::hardpoints::HardpointInstance;

#[derive(Debug, Clone, PartialEq)]
pub struct ModuleInstance {
    pub instance_id: u64,
    pub definition: &'static ModuleDefinition,
    pub slot: ModuleSlot,
    pub hull: f32,
    pub active: bool,
}

impl ModuleInstance {
    pub fn new(
        instance_id: u64,
        definition: &'static ModuleDefinition,
        slot: ModuleSlot,
        active: bool,
    ) -> Self {
        Self {
            instance_id,
            definition,
            slot,
            hull: definition.hull_max,
            active,
        }
    }

    pub fn mass(&self) -> f32 {
        self.definition.mass
    }

    pub fn hull_max(&self) -> f32 {
        self.definition.hull_max
    }

    pub fn module_type(&self) -> ModuleType {
        self.definition.module_type
    }

    pub fn size(&self) -> ModuleSize {
        self.definition.size
    }
}

/// Complete removed-module state.  Weapon runtime historically lives on the
/// hardpoint, so preserving only `ModuleInstance` would still mint ammo and
/// erase local charge/cooldown on reinstallation.  The ordered vector in
/// [`ModuleInventory`] retains this snapshot until an explicit or compatible
/// automatic reinstall consumes it.
#[derive(Debug, Clone, PartialEq)]
pub struct StowedModule {
    pub module: ModuleInstance,
    pub hardpoint: Option<HardpointInstance>,
    /// Original vector position, used to restore deterministic consumer order.
    pub installed_index: usize,
}

impl StowedModule {
    pub fn instance_id(&self) -> u64 {
        self.module.instance_id
    }

    pub fn instance(&self) -> &ModuleInstance {
        &self.module
    }
}

/// Backwards-friendly descriptive alias for content/tools.
pub type RemovedModuleInstance = StowedModule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleError {
    NotDocked,
    InvalidSlot,
    Occupied,
    IncompatibleType,
    IncompatibleSize,
    IncompatibleHardpoint,
    IncompatibleWeapon,
    UnknownModule,
    OccupancyMismatch,
    InvalidDefinition,
    InvalidRuntimeState,
    IdExhausted,
    CargoCapacityExceeded,
    EnergyCapacityExceeded,
    ModuleBusy,
}

/// A ship's mutable modules.  Vector order is content/instance order and is
/// never replaced by hash-map iteration; energy uses the same stable order.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ModuleInventory {
    pub modules: Vec<ModuleInstance>,
    /// Removed instances in deterministic removal order.  Stowed modules are
    /// deliberately excluded from installed mass, hull, capacity, production,
    /// and energy-request calculations.
    pub stowed_modules: Vec<StowedModule>,
    pub internal_occupancy: Vec<Option<u64>>,
    pub hardpoints: Vec<HardpointInstance>,
    next_instance_id: u64,
}

impl ModuleInventory {
    /// Construct the standard installed loadout for a class.  Static table
    /// errors are programmer/content errors and are caught immediately.
    pub fn new(class: &ShipClassDefinition) -> Self {
        let mut inventory = Self::empty(class);
        for entry in class.standard_loadout {
            inventory
                .mount(class, entry.module, entry.slot, true)
                .unwrap_or_else(|error| {
                    panic!(
                        "invalid standard loadout entry {} for {}: {:?}",
                        entry.module.id, class.name, error
                    )
                });
            if let Some(module) = inventory.modules.last_mut() {
                module.active = entry.active;
                if let ModuleSlot::Hardpoint(index) = module.slot
                    && let Some(hardpoint) = inventory.hardpoints.get_mut(index)
                {
                    hardpoint.enabled = entry.active;
                }
            }
        }
        inventory
    }

    /// Construct an empty inventory with the class's ordered slots.
    pub fn empty(class: &ShipClassDefinition) -> Self {
        Self {
            modules: Vec::new(),
            stowed_modules: Vec::new(),
            internal_occupancy: vec![None; class.internal_slots.len()],
            hardpoints: class
                .hardpoint_definitions
                .iter()
                .enumerate()
                .map(|(index, definition)| HardpointInstance::new(index, definition))
                .collect(),
            next_instance_id: 1,
        }
    }

    /// For parts from before a mount was narrowed (the Holk's three outer
    /// mounts took L weapons): a weapon that no longer fits its mount is taken
    /// into storage, for the first mount that takes it.  Mounting it there
    /// brings it back with its rounds.  Call before [`Self::from_runtime_parts`].
    pub fn retire_oversized_weapons(
        class: &ShipClassDefinition,
        modules: &mut Vec<ModuleInstance>,
        stowed_modules: &mut Vec<StowedModule>,
        hardpoints: &mut [HardpointInstance],
    ) {
        let validator = Self::empty(class);
        // The mount a module that no longer fits `slot` belongs to instead.
        let new_home = |definition: &ModuleDefinition, slot: ModuleSlot| {
            let ModuleSlot::Hardpoint(index) = slot else {
                return None;
            };
            let mount = class.hardpoint_definitions.get(index)?;
            if mount.accepted_sizes.contains(&definition.size) {
                return None;
            }
            (0..class.hardpoint_definitions.len()).find(|&other| {
                validator
                    .check_slot(class, definition, ModuleSlot::Hardpoint(other))
                    .is_ok()
            })
        };
        let retarget = |hardpoint: &mut HardpointInstance, index: usize| {
            let definition = &class.hardpoint_definitions[index];
            hardpoint.definition_index = index;
            hardpoint.aim_direction = HardpointInstance::new(index, definition).aim_direction;
            hardpoint.target = None;
            hardpoint.auto_target = None;
            hardpoint.triggered = false;
            hardpoint.charge = 0.0;
        };
        for stowed in stowed_modules.iter_mut() {
            if let Some(index) = new_home(stowed.module.definition, stowed.module.slot) {
                stowed.module.slot = ModuleSlot::Hardpoint(index);
                if let Some(hardpoint) = &mut stowed.hardpoint {
                    retarget(hardpoint, index);
                }
            }
        }
        let mut position = 0;
        while position < modules.len() {
            let Some(index) = new_home(modules[position].definition, modules[position].slot) else {
                position += 1;
                continue;
            };
            let mut module = modules.remove(position);
            let ModuleSlot::Hardpoint(old) = module.slot else {
                continue;
            };
            let Some(mount) = hardpoints.get_mut(old) else {
                continue;
            };
            let mut kept = mount.clone();
            mount.reset(&class.hardpoint_definitions[old]);
            retarget(&mut kept, index);
            module.slot = ModuleSlot::Hardpoint(index);
            stowed_modules.push(StowedModule {
                module,
                hardpoint: Some(kept),
                installed_index: position,
            });
        }
    }

    /// Rebuild an inventory from complete runtime parts while preserving the
    /// local instance counter and every occupancy invariant.  This is a general
    /// ECS restoration boundary for adapters; it contains no persistence format
    /// or database dependency.  Stable external IDs are deliberately not part
    /// of this type.
    pub fn from_runtime_parts(
        class: &ShipClassDefinition,
        modules: Vec<ModuleInstance>,
        stowed_modules: Vec<StowedModule>,
        hardpoints: Vec<HardpointInstance>,
        next_instance_id: u64,
    ) -> Result<Self, ModuleError> {
        if next_instance_id == 0 || hardpoints.len() != class.hardpoint_definitions.len() {
            return Err(ModuleError::InvalidRuntimeState);
        }

        let validator = Self::empty(class);
        let mut instance_ids = std::collections::BTreeSet::new();
        for module in modules
            .iter()
            .chain(stowed_modules.iter().map(|stowed| &stowed.module))
        {
            if module.instance_id == 0
                || module.instance_id >= next_instance_id
                || !instance_ids.insert(module.instance_id)
            {
                return Err(ModuleError::InvalidRuntimeState);
            }
            validate_module_definition(module.definition)?;
            validator.check_slot(class, module.definition, module.slot)?;
        }

        let mut internal_occupancy = vec![None; class.internal_slots.len()];
        for module in &modules {
            match module.slot {
                ModuleSlot::Internal(index) => {
                    let occupant = internal_occupancy
                        .get_mut(index)
                        .ok_or(ModuleError::InvalidSlot)?;
                    if occupant.replace(module.instance_id).is_some() {
                        return Err(ModuleError::Occupied);
                    }
                }
                ModuleSlot::Hardpoint(index) => {
                    let hardpoint = hardpoints.get(index).ok_or(ModuleError::InvalidSlot)?;
                    if hardpoint.module_instance_id != Some(module.instance_id) {
                        return Err(ModuleError::OccupancyMismatch);
                    }
                }
            }
        }

        for (index, hardpoint) in hardpoints.iter().enumerate() {
            if hardpoint.definition_index != index {
                return Err(ModuleError::OccupancyMismatch);
            }
            if let Some(instance_id) = hardpoint.module_instance_id
                && !modules.iter().any(|module| {
                    module.instance_id == instance_id && module.slot == ModuleSlot::Hardpoint(index)
                })
            {
                return Err(ModuleError::OccupancyMismatch);
            }
        }

        for stowed in &stowed_modules {
            match stowed.module.slot {
                ModuleSlot::Internal(_) => {
                    if stowed.hardpoint.is_some() {
                        return Err(ModuleError::OccupancyMismatch);
                    }
                }
                ModuleSlot::Hardpoint(index) => {
                    let hardpoint = stowed
                        .hardpoint
                        .as_ref()
                        .ok_or(ModuleError::OccupancyMismatch)?;
                    if index >= class.hardpoint_definitions.len()
                        || hardpoint.definition_index != index
                        || hardpoint.module_instance_id != Some(stowed.module.instance_id)
                    {
                        return Err(ModuleError::OccupancyMismatch);
                    }
                }
            }
        }

        Ok(Self {
            modules,
            stowed_modules,
            internal_occupancy,
            hardpoints,
            next_instance_id,
        })
    }

    pub fn instances(&self) -> &[ModuleInstance] {
        &self.modules
    }

    pub fn instances_mut(&mut self) -> &mut [ModuleInstance] {
        &mut self.modules
    }

    pub fn stowed_instances(&self) -> &[StowedModule] {
        &self.stowed_modules
    }

    pub fn stowed_module(&self, instance_id: u64) -> Option<&StowedModule> {
        self.stowed_modules
            .iter()
            .find(|stowed| stowed.instance_id() == instance_id)
    }

    pub fn module(&self, instance_id: u64) -> Option<&ModuleInstance> {
        self.modules
            .iter()
            .find(|module| module.instance_id == instance_id)
    }

    pub fn module_mut(&mut self, instance_id: u64) -> Option<&mut ModuleInstance> {
        self.modules
            .iter_mut()
            .find(|module| module.instance_id == instance_id)
    }

    pub fn hardpoint(&self, index: usize) -> Option<&HardpointInstance> {
        self.hardpoints.get(index)
    }

    pub fn hardpoint_mut(&mut self, index: usize) -> Option<&mut HardpointInstance> {
        self.hardpoints.get_mut(index)
    }

    pub fn next_instance_id(&self) -> u64 {
        self.next_instance_id
    }

    /// Empty the magazine of a weapon: a weapon mounted during play starts
    /// without rounds and fills them from material, see `equipment`.
    pub(crate) fn empty_magazine(&mut self, instance_id: u64) {
        if let Some(hardpoint) = self
            .hardpoints
            .iter_mut()
            .find(|hardpoint| hardpoint.module_instance_id == Some(instance_id))
        {
            hardpoint.ammo = 0;
            hardpoint.reload_progress = 0.0;
        }
    }

    pub fn module_mass(&self) -> f32 {
        self.modules.iter().map(ModuleInstance::mass).sum()
    }

    pub fn module_hull_max(&self) -> f32 {
        self.modules.iter().map(ModuleInstance::hull_max).sum()
    }

    pub fn capacitor_capacity(&self) -> f32 {
        self.modules
            .iter()
            .map(|module| module.definition.capacitor_capacity)
            .sum()
    }

    pub fn cargo_volume_capacity(&self) -> f32 {
        self.modules
            .iter()
            .map(|module| module.definition.cargo_volume_capacity)
            .sum()
    }

    pub fn cargo_mass_capacity(&self) -> f32 {
        self.modules
            .iter()
            .map(|module| module.definition.cargo_mass_capacity)
            .sum()
    }

    pub fn energy_production(&self) -> f32 {
        self.modules
            .iter()
            .filter(|module| module.active)
            .map(|module| module.definition.energy_production)
            .sum()
    }

    /// Mount after all checks have passed.  If the same definition and slot
    /// were removed while docked, the complete stowed instance is restored
    /// instead of minting fresh hull/ammo/charge state.  Use [`Self::mount_new`]
    /// when a genuinely new instance is intended.
    pub fn mount(
        &mut self,
        class: &ShipClassDefinition,
        definition: &'static ModuleDefinition,
        slot: ModuleSlot,
        docked: bool,
    ) -> Result<u64, ModuleError> {
        self.mount_impl(class, definition, slot, docked, true)
    }

    /// Mount a fresh instance without consuming a compatible stowed snapshot.
    pub fn mount_new(
        &mut self,
        class: &ShipClassDefinition,
        definition: &'static ModuleDefinition,
        slot: ModuleSlot,
        docked: bool,
    ) -> Result<u64, ModuleError> {
        self.mount_impl(class, definition, slot, docked, false)
    }

    fn mount_impl(
        &mut self,
        class: &ShipClassDefinition,
        definition: &'static ModuleDefinition,
        slot: ModuleSlot,
        docked: bool,
        reuse_stowed: bool,
    ) -> Result<u64, ModuleError> {
        if !docked {
            return Err(ModuleError::NotDocked);
        }
        validate_module_definition(definition)?;
        self.check_slot(class, definition, slot)?;

        let stowed_index = if reuse_stowed {
            self.stowed_modules.iter().position(|stowed| {
                stowed.module.slot == slot && std::ptr::eq(stowed.module.definition, definition)
            })
        } else {
            None
        };
        if let Some(index) = stowed_index {
            // Validate the snapshot before removing it, keeping this pure API
            // atomic even for malformed externally constructed state.
            self.validate_stowed(&self.stowed_modules[index].clone(), class)?;
            let stowed = self.stowed_modules.remove(index);
            return Ok(self.install_stowed(stowed));
        }

        let instance_id = self.next_instance_id;
        self.next_instance_id = self
            .next_instance_id
            .checked_add(1)
            .ok_or(ModuleError::IdExhausted)?;
        let instance = ModuleInstance::new(
            instance_id,
            definition,
            slot,
            definition.activation_rules.default_active,
        );

        match slot {
            ModuleSlot::Internal(index) => {
                self.internal_occupancy[index] = Some(instance_id);
            }
            ModuleSlot::Hardpoint(index) => {
                self.hardpoints[index].install_weapon_state(
                    instance_id,
                    definition.weapon,
                    instance.active,
                    &class.hardpoint_definitions[index],
                );
            }
        }
        self.modules.push(instance);
        Ok(instance_id)
    }

    /// Reinstall one exact removed instance by its stable ID.
    pub fn reinstall(
        &mut self,
        class: &ShipClassDefinition,
        instance_id: u64,
        docked: bool,
    ) -> Result<u64, ModuleError> {
        if !docked {
            return Err(ModuleError::NotDocked);
        }
        let index = self
            .stowed_modules
            .iter()
            .position(|stowed| stowed.instance_id() == instance_id)
            .ok_or(ModuleError::UnknownModule)?;
        let stowed = self.stowed_modules[index].clone();
        self.check_slot(class, stowed.module.definition, stowed.module.slot)?;
        self.validate_stowed(&stowed, class)?;
        self.stowed_modules.remove(index);
        Ok(self.install_stowed(stowed))
    }

    fn validate_stowed(
        &self,
        stowed: &StowedModule,
        class: &ShipClassDefinition,
    ) -> Result<(), ModuleError> {
        if self.module(stowed.instance_id()).is_some() {
            return Err(ModuleError::Occupied);
        }
        match stowed.module.slot {
            ModuleSlot::Internal(index) => {
                if index >= class.internal_slots.len()
                    || self
                        .internal_occupancy
                        .get(index)
                        .copied()
                        .flatten()
                        .is_some()
                {
                    return Err(ModuleError::InvalidSlot);
                }
                if stowed.hardpoint.is_some() {
                    return Err(ModuleError::OccupancyMismatch);
                }
            }
            ModuleSlot::Hardpoint(index) => {
                if index >= class.hardpoint_definitions.len()
                    || self
                        .hardpoints
                        .get(index)
                        .and_then(|hardpoint| hardpoint.module_instance_id)
                        .is_some()
                {
                    return Err(ModuleError::InvalidSlot);
                }
                let hardpoint = stowed
                    .hardpoint
                    .as_ref()
                    .ok_or(ModuleError::OccupancyMismatch)?;
                if hardpoint.module_instance_id != Some(stowed.instance_id())
                    || hardpoint.definition_index != index
                {
                    return Err(ModuleError::OccupancyMismatch);
                }
            }
        }
        Ok(())
    }

    fn install_stowed(&mut self, stowed: StowedModule) -> u64 {
        let StowedModule {
            module,
            hardpoint,
            installed_index,
        } = stowed;
        let instance_id = module.instance_id;
        match module.slot {
            ModuleSlot::Internal(index) => {
                self.internal_occupancy[index] = Some(instance_id);
            }
            ModuleSlot::Hardpoint(index) => {
                // `validate_stowed` proves this snapshot exists and belongs to
                // this exact instance; never manufacture replacement weapon
                // state on the reinstall path.  Ammo, charge, cooldown, and
                // aim direction are preserved from the snapshot, but the
                // firing gates are reconciled with a safe default: a
                // reinstalled weapon must never regain a stale `triggered`
                // state that would let it fire while the player-wide FIRE
                // intent is off.  `enabled` follows the module's `active`
                // flag exactly like a fresh `install_weapon_state` mount.
                let mut hardpoint = hardpoint.expect("validated stowed hardpoint snapshot");
                hardpoint.triggered = false;
                hardpoint.enabled = module.active;
                self.hardpoints[index] = hardpoint;
            }
        }
        let index = installed_index.min(self.modules.len());
        self.modules.insert(index, module);
        instance_id
    }

    /// Unmount only while docked, returning the removed mutable instance.
    pub fn unmount(
        &mut self,
        class: &ShipClassDefinition,
        instance_id: u64,
        docked: bool,
    ) -> Result<ModuleInstance, ModuleError> {
        if !docked {
            return Err(ModuleError::NotDocked);
        }
        let index = self
            .modules
            .iter()
            .position(|module| module.instance_id == instance_id)
            .ok_or(ModuleError::UnknownModule)?;
        let slot = self.modules[index].slot;
        match slot {
            ModuleSlot::Internal(slot_index) => {
                if self.internal_occupancy.get(slot_index).copied().flatten() != Some(instance_id) {
                    return Err(ModuleError::OccupancyMismatch);
                }
            }
            ModuleSlot::Hardpoint(slot_index) => {
                if slot_index >= class.hardpoint_definitions.len()
                    || self
                        .hardpoints
                        .get(slot_index)
                        .and_then(|hardpoint| hardpoint.module_instance_id)
                        != Some(instance_id)
                {
                    return Err(ModuleError::OccupancyMismatch);
                }
            }
        }

        let removed = self.modules.remove(index);
        let hardpoint = match slot {
            ModuleSlot::Internal(slot_index) => {
                self.internal_occupancy[slot_index] = None;
                None
            }
            ModuleSlot::Hardpoint(slot_index) => {
                // Capture every mutable weapon field before resetting the now
                // empty mount.  The empty mount itself is inert while stowed.
                let snapshot = self.hardpoints[slot_index].clone();
                self.hardpoints[slot_index].reset(&class.hardpoint_definitions[slot_index]);
                Some(snapshot)
            }
        };
        self.stowed_modules.push(StowedModule {
            module: removed.clone(),
            hardpoint,
            installed_index: index,
        });
        Ok(removed)
    }

    pub fn set_active(
        &mut self,
        class: &ShipClassDefinition,
        instance_id: u64,
        active: bool,
        docked: bool,
    ) -> Result<(), ModuleError> {
        let index = self
            .modules
            .iter()
            .position(|module| module.instance_id == instance_id)
            .ok_or(ModuleError::UnknownModule)?;
        if self.modules[index].definition.activation_rules.docked_only && !docked {
            return Err(ModuleError::NotDocked);
        }
        self.modules[index].active = active;
        if let ModuleSlot::Hardpoint(slot_index) = self.modules[index].slot
            && slot_index < class.hardpoint_definitions.len()
        {
            self.hardpoints[slot_index].enabled = active;
        }
        Ok(())
    }

    fn check_slot(
        &self,
        class: &ShipClassDefinition,
        definition: &ModuleDefinition,
        slot: ModuleSlot,
    ) -> Result<(), ModuleError> {
        match slot {
            ModuleSlot::Internal(index) => {
                let slot_definition = class
                    .internal_slots
                    .get(index)
                    .ok_or(ModuleError::InvalidSlot)?;
                if self
                    .internal_occupancy
                    .get(index)
                    .copied()
                    .flatten()
                    .is_some()
                {
                    return Err(ModuleError::Occupied);
                }
                if !slot_definition
                    .accepted_module_types
                    .contains(&definition.module_type)
                {
                    return Err(ModuleError::IncompatibleType);
                }
                if !slot_definition.accepted_sizes.contains(&definition.size) {
                    return Err(ModuleError::IncompatibleSize);
                }
            }
            ModuleSlot::Hardpoint(index) => {
                let hardpoint_definition = class
                    .hardpoint_definitions
                    .get(index)
                    .ok_or(ModuleError::InvalidSlot)?;
                if crate::definitions::validate_hardpoint_rest(hardpoint_definition).is_err() {
                    return Err(ModuleError::InvalidDefinition);
                }
                let hardpoint = self.hardpoints.get(index).ok_or(ModuleError::InvalidSlot)?;
                if hardpoint.module_instance_id.is_some() {
                    return Err(ModuleError::Occupied);
                }
                if !hardpoint_definition
                    .accepted_module_types
                    .contains(&definition.module_type)
                {
                    return Err(ModuleError::IncompatibleType);
                }
                if !hardpoint_definition
                    .accepted_sizes
                    .contains(&definition.size)
                {
                    return Err(ModuleError::IncompatibleSize);
                }
                if !definition
                    .compatible_hardpoint_types
                    .contains(&hardpoint_definition.hardpoint_type)
                {
                    return Err(ModuleError::IncompatibleHardpoint);
                }
                if !hardpoint_definition.accepted_weapon_ids.is_empty() {
                    let Some(weapon) = definition.weapon else {
                        return Err(ModuleError::IncompatibleWeapon);
                    };
                    if !hardpoint_definition
                        .accepted_weapon_ids
                        .contains(&weapon.id)
                    {
                        return Err(ModuleError::IncompatibleWeapon);
                    }
                }
                if definition
                    .weapon
                    .is_some_and(|weapon| !weapon.fits_mount(hardpoint_definition.is_rotating()))
                {
                    return Err(ModuleError::IncompatibleHardpoint);
                }
            }
        }
        Ok(())
    }
}

impl Default for ModuleInventory {
    fn default() -> Self {
        Self::new(&STANDARD_SHIP_CLASS)
    }
}

pub fn validate_module_definition(definition: &ModuleDefinition) -> Result<(), ModuleError> {
    let nonnegative_finite = [
        definition.mass,
        definition.hull_max,
        definition.energy_demand,
        definition.energy_production,
        definition.capacitor_capacity,
        definition.cargo_volume_capacity,
        definition.cargo_mass_capacity,
    ];
    if nonnegative_finite
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(ModuleError::InvalidDefinition);
    }
    if let Some(weapon) = definition.weapon
        && [
            weapon.charge_time_seconds,
            weapon.cooldown_seconds,
            weapon.damage,
            weapon.charge_energy,
            weapon.shot_energy,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(ModuleError::InvalidDefinition);
    }
    Ok(())
}

/// Station module state is deliberately separate from ship class loadouts.
/// Ordered instances carry the repair/production runtime defined in
/// `station_modules.rs`; definitions remain immutable static content.
#[derive(Debug, Clone, PartialEq)]
pub struct StationModuleInstance {
    pub instance_id: u64,
    pub definition: &'static ModuleDefinition,
    pub hull: f32,
    pub active: bool,
    pub repair: crate::station_modules::RepairRuntime,
    pub production: crate::station_modules::ProductionRuntime,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct StationModuleInventory {
    pub modules: Vec<StationModuleInstance>,
    next_instance_id: u64,
}

impl StationModuleInventory {
    pub fn new() -> Self {
        Self {
            modules: Vec::new(),
            next_instance_id: 1,
        }
    }

    pub fn next_instance_id(&self) -> u64 {
        self.next_instance_id
    }

    /// Restore ordered station modules and their local counter after checking
    /// uniqueness and definition validity.  Station-capacity and cross-entity
    /// repair checks remain in their existing station-level rule functions.
    pub fn from_runtime_parts(
        modules: Vec<StationModuleInstance>,
        next_instance_id: u64,
    ) -> Result<Self, ModuleError> {
        if next_instance_id == 0 {
            return Err(ModuleError::InvalidRuntimeState);
        }
        let mut instance_ids = std::collections::BTreeSet::new();
        for module in &modules {
            if module.instance_id == 0
                || module.instance_id >= next_instance_id
                || !instance_ids.insert(module.instance_id)
            {
                return Err(ModuleError::InvalidRuntimeState);
            }
            validate_module_definition(module.definition)?;
            if let Some(recipe) = module.production.recipe {
                recipe
                    .validate()
                    .map_err(|_| ModuleError::InvalidDefinition)?;
            }
        }
        Ok(Self {
            modules,
            next_instance_id,
        })
    }

    pub fn add_module(
        &mut self,
        definition: &'static ModuleDefinition,
        active: bool,
    ) -> Result<u64, ModuleError> {
        validate_module_definition(definition)?;
        let instance_id = self.next_instance_id;
        self.next_instance_id = self
            .next_instance_id
            .checked_add(1)
            .ok_or(ModuleError::IdExhausted)?;
        self.modules.push(StationModuleInstance {
            instance_id,
            definition,
            hull: definition.hull_max,
            active,
            repair: crate::station_modules::RepairRuntime::default(),
            production: crate::station_modules::ProductionRuntime::default(),
        });
        Ok(instance_id)
    }

    pub fn remove_module(
        &mut self,
        instance_id: u64,
    ) -> Result<StationModuleInstance, ModuleError> {
        let index = self
            .modules
            .iter()
            .position(|module| module.instance_id == instance_id)
            .ok_or(ModuleError::UnknownModule)?;
        let module = &self.modules[index];
        if module.production.running
            || !module.production.reserved_inputs.is_empty()
            || !module.production.pending_outputs.is_empty()
        {
            // Removing a busy producer could destroy reserved inputs or a
            // completed pending output.  Keep the module until its explicit
            // transaction has been resolved instead of silently losing cargo.
            return Err(ModuleError::ModuleBusy);
        }
        Ok(self.modules.remove(index))
    }

    pub fn module(&self, instance_id: u64) -> Option<&StationModuleInstance> {
        self.modules
            .iter()
            .find(|module| module.instance_id == instance_id)
    }

    pub fn module_mut(&mut self, instance_id: u64) -> Option<&mut StationModuleInstance> {
        self.modules
            .iter_mut()
            .find(|module| module.instance_id == instance_id)
    }
}

impl Default for StationModuleInventory {
    fn default() -> Self {
        Self::new()
    }
}
