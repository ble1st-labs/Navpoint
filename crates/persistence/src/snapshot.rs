use std::collections::{BTreeSet, HashSet};

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_simulation::{
    Activity, CargoHold, CargoStack, CombatEvents, CommandQueue, CommandResults, ConsumerId,
    ControlInput, EnergyPriority, EnergyState, FIXED_DELTA_SECONDS, GameStockMode,
    HardpointInstance, IsPlanetSector, ModuleInstance, ModuleInventory, NpcShip, PlayerShip,
    Position, SectorBounds, SectorRegistry, ShipControlInput, ShipState, SimulationConfig,
    SimulationEvents, Station, StationBufferCapacity, StationDefense, StationHull,
    StationInventory, StationModuleInventory, StationTrade, TestSector, Velocity,
    default_is_planet_sector, derive_ship_state,
};

use crate::codec::{
    cargo_class, hardpoint_definition, module_definition, recipe, ship_class, slot_for_module,
};
use crate::command::{CommandSnapshot, capture_command};
use crate::content::{SaveMetadata, validate_identifier};
use crate::ids::StableIdRegistry;
use crate::{PersistenceError, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct F32Bits(pub u32);

impl F32Bits {
    pub fn new(value: f32) -> Self {
        Self(value.to_bits())
    }

    pub fn get(self) -> f32 {
        f32::from_bits(self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Vec3Bits {
    pub x: F32Bits,
    pub y: F32Bits,
    pub z: F32Bits,
}

impl Vec3Bits {
    pub fn new(value: Vec3) -> Self {
        Self {
            x: F32Bits::new(value.x),
            y: F32Bits::new(value.y),
            z: F32Bits::new(value.z),
        }
    }

    pub fn get(self) -> Vec3 {
        Vec3::new(self.x.get(), self.y.get(), self.z.get())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct M2Snapshot {
    pub(crate) metadata: SaveMetadata,
    pub(crate) sector: SectorSnapshot,
    pub(crate) entities: Vec<EntitySnapshot>,
    pub(crate) commands: Vec<CommandSnapshot>,
    pub(crate) asteroids: Vec<crate::inactive::InactiveAsteroidSnapshot>,
    /// All external containers, active and stored.
    pub(crate) freight: Vec<crate::motion::FreightSnapshot>,
    /// The stocks of the stations with a freight terminal.
    pub(crate) terminal_stock: Vec<crate::motion::StockSnapshot>,
    pub(crate) construction: Vec<crate::construction::BuildSiteSnapshot>,
    pub(crate) industry: crate::industry::IndustrySnapshot,
    /// Orders, freighters and trade flights.
    pub(crate) flights: crate::flights::FlightSnapshot,
    pub(crate) gas: crate::gas::GasSnapshot,
    /// Ships of the player without a pilot.
    pub(crate) moorings: Vec<crate::moorings::MooringSnapshot>,
    /// Orders of NPC and moored ships.
    pub(crate) fleet: crate::fleet_orders::FleetSnapshot,
    /// Shields which are not full.
    pub(crate) shields: crate::shields::ShieldSnapshot,
    /// Stations with damage, spent turrets or a grudge.
    pub(crate) installations: Vec<crate::installations::InstallationSnapshot>,
    /// Turret modes, attackers, lasting effects and sustained beams.
    pub(crate) combat: crate::combat::CombatSnapshot,
    pub(crate) ordnance: crate::ordnance::OrdnanceSnapshot,
    /// Balance revision the derived values were saved with, see `revision.rs`.
    pub(crate) rules_revision: u32,
    pub(crate) inactive_sectors: Vec<crate::inactive::InactiveSectorSnapshot>,
}

impl M2Snapshot {
    pub fn metadata(&self) -> &SaveMetadata {
        &self.metadata
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn command_count(&self) -> usize {
        self.commands.len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SectorSnapshot {
    pub sector_id: String,
    pub numeric_sector_id: u32,
    pub game_stock_mode: bool,
    pub is_planet_sector: bool,
    pub half_extents: Vec3Bits,
    pub config: ConfigSnapshot,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ConfigSnapshot {
    pub fixed_delta_seconds: F32Bits,
    pub activation_radius: F32Bits,
    pub player_acceleration: F32Bits,
    pub player_max_speed: F32Bits,
    pub player_brake_deceleration: F32Bits,
    pub player_brake_input_deceleration: F32Bits,
    pub player_turn_speed: F32Bits,
    pub player_pitch_speed: F32Bits,
    pub player_max_pitch: F32Bits,
    pub npc_speed: F32Bits,
    pub inactive_motion_scale: F32Bits,
    pub undock_offset: F32Bits,
}

impl ConfigSnapshot {
    pub fn capture(config: &SimulationConfig) -> Self {
        Self {
            fixed_delta_seconds: F32Bits::new(config.fixed_delta_seconds),
            activation_radius: F32Bits::new(config.activation_radius),
            player_acceleration: F32Bits::new(config.player_acceleration),
            player_max_speed: F32Bits::new(config.player_max_speed),
            player_brake_deceleration: F32Bits::new(config.player_brake_deceleration),
            player_brake_input_deceleration: F32Bits::new(config.player_brake_input_deceleration),
            player_turn_speed: F32Bits::new(config.player_turn_speed),
            player_pitch_speed: F32Bits::new(config.player_pitch_speed),
            player_max_pitch: F32Bits::new(config.player_max_pitch),
            npc_speed: F32Bits::new(config.npc_speed),
            inactive_motion_scale: F32Bits::new(config.inactive_motion_scale),
            undock_offset: F32Bits::new(config.undock_offset),
        }
    }

    pub fn restore(&self) -> SimulationConfig {
        SimulationConfig {
            fixed_delta_seconds: self.fixed_delta_seconds.get(),
            activation_radius: self.activation_radius.get(),
            player_acceleration: self.player_acceleration.get(),
            player_max_speed: self.player_max_speed.get(),
            player_brake_deceleration: self.player_brake_deceleration.get(),
            player_brake_input_deceleration: self.player_brake_input_deceleration.get(),
            player_turn_speed: self.player_turn_speed.get(),
            player_pitch_speed: self.player_pitch_speed.get(),
            player_max_pitch: self.player_max_pitch.get(),
            npc_speed: self.npc_speed.get(),
            inactive_motion_scale: self.inactive_motion_scale.get(),
            undock_offset: self.undock_offset.get(),
        }
    }
}

impl M2Snapshot {
    /// Saves from before the equipment table: every ship gets the standard fit,
    /// as the loaded world will hold it.
    pub(crate) fn fill_missing_equipment(&mut self) -> Result<()> {
        for entity in &mut self.entities {
            if let EntityKindSnapshot::Ship(ship) = &mut entity.kind
                && ship.equipment.is_none()
            {
                let class = crate::codec::ship_class(&ship.class_id)?;
                ship.equipment = Some(crate::equipment::EquipmentSnapshot::standard(class.id));
            }
        }
        Ok(())
    }

    /// Saves from before a ship class got further mounts: those are empty, as
    /// the loaded world will hold them.  Mounts are only ever added at the end
    /// of a class, so the saved ones keep their place.
    pub(crate) fn fill_missing_hardpoints(&mut self) -> Result<()> {
        for entity in &mut self.entities {
            let EntityKindSnapshot::Ship(ship) = &mut entity.kind else {
                continue;
            };
            let class = crate::codec::ship_class(&ship.class_id)?;
            let hardpoints = &mut ship.modules.hardpoints;
            let saved = hardpoints.len();
            for (ordinal, definition) in class.hardpoint_definitions.iter().enumerate().skip(saved)
            {
                let mount = HardpointInstance::new(ordinal, definition);
                hardpoints.push(WeaponRuntimeSnapshot {
                    runtime_id: format!("{}:current:{}", entity.entity_id, definition.id),
                    owner_id: entity.entity_id.clone(),
                    scope: WeaponScope::Current,
                    slot_id: Some(definition.id.to_string()),
                    slot_ordinal: ordinal,
                    definition_id: Some(definition.id.to_string()),
                    module: None,
                    target: None,
                    auto_acquire: mount.auto_acquire,
                    enabled: mount.enabled,
                    triggered: mount.triggered,
                    aim: Vec3Bits::new(mount.aim_direction),
                    charge: F32Bits::new(mount.charge),
                    cooldown_remaining: F32Bits::new(mount.cooldown_remaining),
                    ammo: mount.ammo,
                    energy_demand: None,
                    progress: Default::default(),
                });
            }
        }
        for sector in &mut self.inactive_sectors {
            sector.fill_missing_hardpoints()?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EntitySnapshot {
    pub entity_id: String,
    pub sector_ordinal: usize,
    pub position: Vec3Bits,
    pub velocity: Vec3Bits,
    pub heading_yaw: F32Bits,
    pub heading_pitch: F32Bits,
    pub activity: ActivitySnapshot,
    pub legacy_role: LegacyRole,
    pub legacy_ordinal: Option<usize>,
    pub registry_ship_ordinal: Option<usize>,
    pub registry_station_ordinal: Option<usize>,
    pub registry_npc_ordinal: Option<usize>,
    pub has_player_marker: bool,
    pub kind: EntityKindSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActivitySnapshot {
    Active,
    Inactive,
}

impl ActivitySnapshot {
    pub fn capture(activity: Activity) -> Self {
        match activity {
            Activity::Active => Self::Active,
            Activity::Inactive => Self::Inactive,
        }
    }

    pub fn restore(self) -> Activity {
        match self {
            Self::Active => Activity::Active,
            Self::Inactive => Activity::Inactive,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            other => Err(PersistenceError::InvalidState(format!(
                "unknown activity {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LegacyRole {
    Player,
    Station,
    Npc,
    Dynamic,
}

impl LegacyRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Station => "station",
            Self::Npc => "npc",
            Self::Dynamic => "dynamic",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "player" => Ok(Self::Player),
            "station" => Ok(Self::Station),
            "npc" => Ok(Self::Npc),
            "dynamic" => Ok(Self::Dynamic),
            other => Err(PersistenceError::InvalidState(format!(
                "unknown legacy role {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum EntityKindSnapshot {
    Ship(ShipSnapshot),
    Station(StationSnapshot),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShipSnapshot {
    pub class_id: String,
    pub state: ShipStateSnapshot,
    pub control: ControlSnapshot,
    pub docked_to: Option<String>,
    pub npc: Option<NpcSnapshot>,
    pub miner: Option<crate::inactive::InactiveMinerSnapshot>,
    pub modules: ModuleInventorySnapshot,
    pub cargo: CargoHoldSnapshot,
    pub energy: EnergyStateSnapshot,
    pub motion: crate::motion::MotionSnapshot,
    pub salvage: Option<crate::motion::SalvageSnapshot>,
    pub docks: Option<crate::motion::DockSnapshot>,
    pub coupling: Option<crate::motion::CouplingSnapshot>,
    pub(crate) equipment: Option<crate::equipment::EquipmentSnapshot>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShipStateSnapshot {
    pub hull: F32Bits,
    pub hull_max: F32Bits,
    pub mass_dry: F32Bits,
    pub reference_mass: F32Bits,
    pub module_mass: F32Bits,
    pub cargo_mass: F32Bits,
    pub total_mass: F32Bits,
    pub mass_factor: F32Bits,
    pub propulsion_supply_ratio: F32Bits,
    pub last_propulsion_demand: F32Bits,
}

impl ShipStateSnapshot {
    pub fn capture(state: &ShipState) -> Self {
        Self {
            hull: F32Bits::new(state.hull),
            hull_max: F32Bits::new(state.hull_max),
            mass_dry: F32Bits::new(state.mass_dry),
            reference_mass: F32Bits::new(state.reference_mass),
            module_mass: F32Bits::new(state.module_mass),
            cargo_mass: F32Bits::new(state.cargo_mass),
            total_mass: F32Bits::new(state.total_mass),
            mass_factor: F32Bits::new(state.mass_factor),
            propulsion_supply_ratio: F32Bits::new(state.propulsion_supply_ratio),
            last_propulsion_demand: F32Bits::new(state.last_propulsion_demand),
        }
    }

    pub fn restore(&self, class: &'static navpoint_simulation::ShipClassDefinition) -> ShipState {
        ShipState {
            class,
            hull: self.hull.get(),
            hull_max: self.hull_max.get(),
            mass_dry: self.mass_dry.get(),
            reference_mass: self.reference_mass.get(),
            module_mass: self.module_mass.get(),
            cargo_mass: self.cargo_mass.get(),
            total_mass: self.total_mass.get(),
            mass_factor: self.mass_factor.get(),
            propulsion_supply_ratio: self.propulsion_supply_ratio.get(),
            last_propulsion_demand: self.last_propulsion_demand.get(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ControlSnapshot {
    pub legacy: Option<ControlInputSnapshot>,
    pub component: Option<ControlInputSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ControlInputSnapshot {
    pub throttle: F32Bits,
    pub turn: F32Bits,
    pub pitch: F32Bits,
    pub dock_requested: bool,
}

impl ControlInputSnapshot {
    pub fn capture(input: ControlInput) -> Self {
        Self {
            throttle: F32Bits::new(input.throttle),
            turn: F32Bits::new(input.turn),
            pitch: F32Bits::new(input.pitch),
            dock_requested: input.dock_requested,
        }
    }

    pub fn restore(self) -> ControlInput {
        ControlInput {
            // Input, not state: saves from before rolling have none.
            roll: 0.0,
            throttle: self.throttle.get(),
            turn: self.turn.get(),
            pitch: self.pitch.get(),
            dock_requested: self.dock_requested,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NpcSnapshot {
    pub waypoints: [Vec3Bits; 2],
    pub target_index: usize,
    pub arrival_radius: F32Bits,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ModuleInventorySnapshot {
    pub modules: Vec<ModuleInstanceSnapshot>,
    pub stowed_modules: Vec<StowedModuleSnapshot>,
    pub hardpoints: Vec<WeaponRuntimeSnapshot>,
    pub next_instance_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ModuleInstanceSnapshot {
    pub stable_id: String,
    pub local_id: u64,
    pub definition_id: String,
    pub slot: SlotSnapshot,
    pub hull: F32Bits,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StowedModuleSnapshot {
    pub module: ModuleInstanceSnapshot,
    pub hardpoint: Option<WeaponRuntimeSnapshot>,
    pub installed_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SlotSnapshot {
    pub slot_id: String,
    pub slot_kind: SlotKind,
    pub ordinal: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlotKind {
    Internal,
    Hardpoint,
}

impl SlotKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Hardpoint => "hardpoint",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "internal" => Ok(Self::Internal),
            "hardpoint" => Ok(Self::Hardpoint),
            other => Err(PersistenceError::InvalidState(format!(
                "unknown slot kind {other}"
            ))),
        }
    }
}

impl SlotSnapshot {
    pub fn capture(
        class: &navpoint_simulation::ShipClassDefinition,
        slot: navpoint_simulation::ModuleSlot,
    ) -> Result<Self> {
        let (slot_id, kind, ordinal) = slot_for_module(class, slot)?;
        Ok(Self {
            slot_id: slot_id.to_string(),
            slot_kind: match kind {
                "internal" => SlotKind::Internal,
                "hardpoint" => SlotKind::Hardpoint,
                _ => {
                    return Err(PersistenceError::InvalidState(
                        "invalid slot kind".to_string(),
                    ));
                }
            },
            ordinal,
        })
    }

    pub fn hardpoint(slot_id: &str, ordinal: usize) -> Self {
        Self {
            slot_id: slot_id.to_string(),
            slot_kind: SlotKind::Hardpoint,
            ordinal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModuleRef {
    pub stable_id: String,
    pub local_id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WeaponScope {
    Current,
    Stowed,
}

impl WeaponScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Stowed => "stowed",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "current" => Ok(Self::Current),
            "stowed" => Ok(Self::Stowed),
            other => Err(PersistenceError::InvalidState(format!(
                "unknown weapon scope {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct WeaponRuntimeSnapshot {
    pub runtime_id: String,
    pub owner_id: String,
    pub scope: WeaponScope,
    pub slot_id: Option<String>,
    pub slot_ordinal: usize,
    pub definition_id: Option<String>,
    pub module: Option<ModuleRef>,
    pub target: Option<String>,
    pub auto_acquire: bool,
    pub enabled: bool,
    pub triggered: bool,
    pub aim: Vec3Bits,
    pub charge: F32Bits,
    pub cooldown_remaining: F32Bits,
    pub ammo: u32,
    pub energy_demand: Option<F32Bits>,
    pub progress: crate::combat::WeaponProgress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CargoHoldKind {
    Ship,
    Station,
}

impl CargoHoldKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ship => "ship",
            Self::Station => "station",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CargoHoldSnapshot {
    pub hold_id: String,
    pub owner_id: String,
    pub kind: CargoHoldKind,
    pub volume_capacity: F32Bits,
    pub mass_capacity: F32Bits,
    pub stacks: Vec<CargoStackSnapshot>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CargoStackSnapshot {
    pub resource_id: String,
    pub quantity: F32Bits,
}

impl CargoStackSnapshot {
    pub fn capture(stack: &CargoStack) -> Result<Self> {
        let definition = cargo_class(stack.class.id)?;
        if !std::ptr::eq(definition, stack.class) {
            return Err(PersistenceError::InvalidState(format!(
                "cargo definition {} differs from pinned M2 content",
                stack.class.id
            )));
        }
        Ok(Self {
            resource_id: stack.class.id.to_string(),
            quantity: F32Bits::new(stack.quantity),
        })
    }

    pub fn restore(&self) -> Result<CargoStack> {
        Ok(CargoStack::new(
            cargo_class(&self.resource_id)?,
            self.quantity.get(),
        ))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EnergyStateSnapshot {
    pub stored: F32Bits,
    pub capacity: F32Bits,
    pub generation_rate: F32Bits,
    pub last_generation: F32Bits,
    pub last_requested: F32Bits,
    pub last_allocated: F32Bits,
    pub last_stored_before: F32Bits,
    pub last_curtailed: F32Bits,
    pub propulsion_supply_ratio: F32Bits,
    pub station_module_limits_enforced: bool,
    pub consumers: Vec<ConsumerSnapshot>,
}

impl EnergyStateSnapshot {
    pub fn capture(
        energy: &EnergyState,
        world: &World,
        owner: bevy_ecs::prelude::Entity,
        owner_id: &str,
        ids: &StableIdRegistry,
    ) -> Result<Self> {
        let mut keys = BTreeSet::new();
        let consumers = energy
            .consumers
            .iter()
            .map(|consumer| {
                let snapshot = ConsumerSnapshot::capture(consumer, world, owner, owner_id, ids)?;
                if !keys.insert(snapshot.consumer_key.clone()) {
                    return Err(PersistenceError::DuplicateStableId(
                        snapshot.consumer_key.clone(),
                    ));
                }
                Ok(snapshot)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            stored: F32Bits::new(energy.stored),
            capacity: F32Bits::new(energy.capacity),
            generation_rate: F32Bits::new(energy.generation_rate),
            last_generation: F32Bits::new(energy.last_generation),
            last_requested: F32Bits::new(energy.last_requested),
            last_allocated: F32Bits::new(energy.last_allocated),
            last_stored_before: F32Bits::new(energy.last_stored_before),
            last_curtailed: F32Bits::new(energy.last_curtailed),
            propulsion_supply_ratio: F32Bits::new(energy.propulsion_supply_ratio),
            station_module_limits_enforced: energy.station_module_limits_enforced,
            consumers,
        })
    }

    pub fn restore(&self) -> EnergyState {
        EnergyState {
            stored: self.stored.get(),
            capacity: self.capacity.get(),
            generation_rate: self.generation_rate.get(),
            last_generation: self.last_generation.get(),
            last_requested: self.last_requested.get(),
            last_allocated: self.last_allocated.get(),
            last_stored_before: self.last_stored_before.get(),
            last_curtailed: self.last_curtailed.get(),
            propulsion_supply_ratio: self.propulsion_supply_ratio.get(),
            station_module_limits_enforced: self.station_module_limits_enforced,
            consumers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ConsumerSnapshot {
    pub consumer_key: String,
    pub id: ConsumerIdSnapshot,
    pub priority: EnergyPriority,
    pub definition_order: usize,
    pub requested_rate: F32Bits,
    pub requested_energy: F32Bits,
    pub allocated_energy: F32Bits,
    pub allocated_rate: F32Bits,
    pub supply_ratio: F32Bits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConsumerIdSnapshot {
    Propulsion,
    Module {
        owner_id: String,
        module: ModuleRef,
    },
    Hardpoint {
        owner_id: String,
        slot: SlotSnapshot,
    },
    Shield {
        owner_id: String,
    },
    StationDefense {
        owner_id: String,
    },
    StationModule {
        owner_id: String,
        module: ModuleRef,
    },
}

impl ConsumerSnapshot {
    fn capture(
        consumer: &navpoint_simulation::ConsumerState,
        world: &World,
        energy_owner: bevy_ecs::prelude::Entity,
        energy_owner_id: &str,
        ids: &StableIdRegistry,
    ) -> Result<Self> {
        let id = match consumer.id {
            ConsumerId::Propulsion => ConsumerIdSnapshot::Propulsion,
            ConsumerId::Module(local_id) => {
                let stable_id = ids.require_ship_module(energy_owner, local_id)?;
                ConsumerIdSnapshot::Module {
                    owner_id: energy_owner_id.to_string(),
                    module: ModuleRef {
                        stable_id,
                        local_id,
                    },
                }
            }
            ConsumerId::Hardpoint(owner, ordinal) => {
                let owner_id = ids.require_entity(owner)?;
                let class = world
                    .get::<ShipState>(owner)
                    .ok_or_else(|| {
                        PersistenceError::MissingComponent(format!("ShipState:{owner_id}"))
                    })?
                    .class;
                let definition = class.hardpoint_definitions.get(ordinal).ok_or_else(|| {
                    PersistenceError::InvalidState(
                        "energy hardpoint index out of range".to_string(),
                    )
                })?;
                ConsumerIdSnapshot::Hardpoint {
                    owner_id,
                    slot: SlotSnapshot::hardpoint(definition.id, ordinal),
                }
            }
            ConsumerId::Shield(owner) => ConsumerIdSnapshot::Shield {
                owner_id: ids.require_entity(owner)?,
            },
            ConsumerId::StationDefense(owner) => ConsumerIdSnapshot::StationDefense {
                owner_id: ids.require_entity(owner)?,
            },
            ConsumerId::StationModule(owner, local_id) => {
                let owner_id = ids.require_entity(owner)?;
                let stable_id = ids.require_station_module(owner, local_id)?;
                ConsumerIdSnapshot::StationModule {
                    owner_id,
                    module: ModuleRef {
                        stable_id,
                        local_id,
                    },
                }
            }
            ConsumerId::Custom(index) => {
                return Err(PersistenceError::UnsupportedCommand(format!(
                    "custom energy consumer {index} has no stable content identity"
                )));
            }
        };
        let consumer_key = consumer_key(&id);
        Ok(Self {
            consumer_key,
            id,
            priority: consumer.priority,
            definition_order: consumer.definition_order,
            requested_rate: F32Bits::new(consumer.requested_rate),
            requested_energy: F32Bits::new(consumer.requested_energy),
            allocated_energy: F32Bits::new(consumer.allocated_energy),
            allocated_rate: F32Bits::new(consumer.allocated_rate),
            supply_ratio: F32Bits::new(consumer.supply_ratio),
        })
    }
}

pub(crate) fn consumer_key(id: &ConsumerIdSnapshot) -> String {
    match id {
        ConsumerIdSnapshot::Propulsion => "propulsion".to_string(),
        ConsumerIdSnapshot::Module { module, .. } => format!("module:{}", module.stable_id),
        ConsumerIdSnapshot::Hardpoint { owner_id, slot } => {
            format!("hardpoint:{owner_id}:{}", slot.slot_id)
        }
        ConsumerIdSnapshot::Shield { owner_id } => {
            format!("shield:{owner_id}")
        }
        ConsumerIdSnapshot::StationDefense { owner_id } => {
            format!("station_defense:{owner_id}")
        }
        ConsumerIdSnapshot::StationModule { module, .. } => {
            format!("station_module:{}", module.stable_id)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StationSnapshot {
    pub docking_radius: F32Bits,
    pub legacy_local_id: u64,
    pub inventory: StationInventorySnapshot,
    pub buffer_volume: F32Bits,
    pub buffer_mass: F32Bits,
    pub modules: StationModuleInventorySnapshot,
    pub defense: WeaponRuntimeSnapshot,
    pub hull: StationHullSnapshot,
    pub energy: EnergyStateSnapshot,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StationInventorySnapshot {
    pub inventory_id: String,
    pub cargo: CargoHoldSnapshot,
    pub allow_load: bool,
    pub allow_unload: bool,
    pub allowed_classes: Vec<String>,
    pub offered_classes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StationModuleInventorySnapshot {
    pub modules: Vec<StationModuleSnapshot>,
    pub next_instance_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StationModuleSnapshot {
    pub stable_id: String,
    pub local_id: u64,
    pub definition_id: String,
    pub hull: F32Bits,
    pub active: bool,
    pub repair: RepairSnapshot,
    pub production: ProductionSnapshot,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RepairSnapshot {
    pub enabled: bool,
    pub target: Option<RepairTargetSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RepairTargetSnapshot {
    pub ship_id: String,
    pub target_module: Option<ModuleRef>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ProductionSnapshot {
    pub recipe_id: Option<String>,
    pub running: bool,
    pub enabled: bool,
    pub progress_seconds: F32Bits,
    pub energy_invested: F32Bits,
    pub reserved_inputs: Vec<CargoStackSnapshot>,
    pub pending_outputs: Vec<CargoStackSnapshot>,
    pub completed: bool,
    pub pending_reported: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StationHullSnapshot {
    pub hull: F32Bits,
    pub hull_max: F32Bits,
}

#[derive(Debug)]
struct EntityBuild {
    entity: bevy_ecs::prelude::Entity,
    role: LegacyRole,
    legacy_ordinal: Option<usize>,
}

pub fn capture_m2_snapshot(
    world: &World,
    ids: &StableIdRegistry,
    metadata: &SaveMetadata,
) -> Result<M2Snapshot> {
    metadata.validate()?;
    ensure_transient_streams_drained(world)?;
    let sector = world
        .get_resource::<TestSector>()
        .cloned()
        .ok_or_else(|| PersistenceError::MissingComponent("TestSector".to_string()))?;
    let bounds = *world
        .get_resource::<SectorBounds>()
        .ok_or_else(|| PersistenceError::MissingComponent("SectorBounds".to_string()))?;
    let config = *world
        .get_resource::<SimulationConfig>()
        .ok_or_else(|| PersistenceError::MissingComponent("SimulationConfig".to_string()))?;
    if config.fixed_delta_seconds.to_bits() != FIXED_DELTA_SECONDS.to_bits() {
        return Err(PersistenceError::InvalidState(
            "M2 saves require the unchanged 60 Hz fixed delta".to_string(),
        ));
    }
    let registry = world
        .get_resource::<SectorRegistry>()
        .ok_or_else(|| PersistenceError::MissingComponent("SectorRegistry".to_string()))?;
    let queue = world
        .get_resource::<CommandQueue>()
        .ok_or_else(|| PersistenceError::MissingComponent("CommandQueue".to_string()))?;
    if queue.commands.len() != metadata.command_metadata.len() {
        return Err(PersistenceError::InvalidState(format!(
            "command metadata count {} does not match queue length {}",
            metadata.command_metadata.len(),
            queue.commands.len()
        )));
    }

    let mut builds = vec![EntityBuild {
        entity: sector.player,
        role: LegacyRole::Player,
        legacy_ordinal: Some(0),
    }];
    builds.extend(
        sector
            .stations
            .into_iter()
            .enumerate()
            .map(|(index, entity)| EntityBuild {
                entity,
                role: LegacyRole::Station,
                legacy_ordinal: Some(index),
            }),
    );
    builds.extend(
        sector
            .npcs
            .into_iter()
            .enumerate()
            .map(|(index, entity)| EntityBuild {
                entity,
                role: LegacyRole::Npc,
                legacy_ordinal: Some(index),
            }),
    );
    let mut seen = builds
        .iter()
        .map(|build| build.entity)
        .collect::<HashSet<_>>();
    let mut dynamic = registry
        .ships
        .iter()
        .chain(registry.stations.iter())
        .chain(registry.npcs.iter())
        .copied()
        .filter(|entity| seen.insert(*entity))
        .collect::<Vec<_>>();
    dynamic.sort_by_key(|entity| ids.entity_id(*entity).map(str::to_string));
    builds.extend(dynamic.into_iter().map(|entity| EntityBuild {
        entity,
        role: LegacyRole::Dynamic,
        legacy_ordinal: None,
    }));

    let mut entities = Vec::with_capacity(builds.len());
    for (ordinal, build) in builds.into_iter().enumerate() {
        entities.push(capture_entity(
            world,
            ids,
            build.entity,
            ordinal,
            build.role,
            build.legacy_ordinal,
            registry,
            sector.player,
        )?);
    }
    validate_legacy_and_registry_order(&entities)?;

    let mut normalized_metadata = metadata.clone();
    normalized_metadata
        .rng_streams
        .sort_by(|left, right| left.rng_stream_id.cmp(&right.rng_stream_id));
    let commands = queue
        .commands
        .iter()
        .enumerate()
        .map(|(sequence, command)| {
            let command = capture_command(world, ids, *command)?;
            let payload_hash = crate::schema::sha256_hex(&crate::command::encode_command(&command));
            Ok(CommandSnapshot {
                sequence,
                metadata: normalized_metadata.command_metadata[sequence].clone(),
                command,
                payload_hash,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let game_stock_mode = world
        .get_resource::<GameStockMode>()
        .is_some_and(|mode| mode.0);
    let is_planet_sector = world
        .get_resource::<IsPlanetSector>()
        .map_or_else(|| default_is_planet_sector(sector.id), |flag| flag.0);
    let saved = entities
        .iter()
        .map(|entity| entity.entity_id.as_str())
        .collect::<Vec<_>>();
    let freight = crate::motion::FreightSnapshot::capture_all(world, ids, &saved);
    let installations = crate::installations::InstallationSnapshot::capture_all(world, ids, &saved);
    let combat = crate::combat::CombatSnapshot::capture(world, ids, &saved);
    let ordnance = crate::ordnance::OrdnanceSnapshot::capture(world, ids, &saved);
    let moorings = crate::moorings::MooringSnapshot::capture_all(world, ids, &saved);
    let flights = crate::flights::FlightSnapshot::capture(world, ids, &saved)?;
    let gas = crate::gas::GasSnapshot::capture(world, ids, &saved);
    let fleet = crate::fleet_orders::FleetSnapshot::capture(world, ids, &saved);
    let shields = crate::shields::ShieldSnapshot::capture(world, ids, &saved);
    Ok(M2Snapshot {
        metadata: normalized_metadata,
        sector: SectorSnapshot {
            sector_id: metadata.sector_id.clone(),
            numeric_sector_id: sector.id,
            game_stock_mode,
            is_planet_sector,
            half_extents: Vec3Bits::new(bounds.half_extents),
            config: ConfigSnapshot::capture(&config),
        },
        entities,
        commands,
        freight,
        terminal_stock: crate::motion::StockSnapshot::capture_all(world),
        construction: crate::construction::BuildSiteSnapshot::capture_all(world),
        industry: crate::industry::IndustrySnapshot::capture(world),
        flights,
        gas,
        moorings,
        fleet,
        shields,
        installations,
        combat,
        ordnance,
        rules_revision: crate::revision::CURRENT,
        asteroids: crate::inactive::capture_active_asteroids(world),
        inactive_sectors: crate::inactive::capture_inactive_sectors(world),
    })
}

fn ensure_transient_streams_drained(world: &World) -> Result<()> {
    for (name, empty) in [
        (
            "CommandResults",
            world
                .get_resource::<CommandResults>()
                .is_none_or(|results| results.items.is_empty()),
        ),
        (
            "SimulationEvents",
            world
                .get_resource::<SimulationEvents>()
                .is_none_or(|events| events.items.is_empty()),
        ),
        (
            "CombatEvents",
            world
                .get_resource::<CombatEvents>()
                .is_none_or(|events| events.items.is_empty()),
        ),
    ] {
        if !empty {
            return Err(PersistenceError::TransientStateNotDrained(name));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn capture_entity(
    world: &World,
    ids: &StableIdRegistry,
    entity: bevy_ecs::prelude::Entity,
    sector_ordinal: usize,
    role: LegacyRole,
    legacy_ordinal: Option<usize>,
    registry: &SectorRegistry,
    player: bevy_ecs::prelude::Entity,
) -> Result<EntitySnapshot> {
    let entity_id = ids.require_entity(entity)?;
    let position = *world
        .get::<Position>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("Position:{entity_id}")))?;
    let velocity = *world
        .get::<Velocity>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("Velocity:{entity_id}")))?;
    let heading = *world
        .get::<navpoint_simulation::Heading>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("Heading:{entity_id}")))?;
    let activity = *world
        .get::<Activity>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("Activity:{entity_id}")))?;
    let has_player_marker = world.get::<PlayerShip>(entity).is_some();
    let kind = if let Some(state) = world.get::<ShipState>(entity) {
        EntityKindSnapshot::Ship(capture_ship(world, ids, entity, &entity_id, state, player)?)
    } else if world.get::<Station>(entity).is_some() {
        EntityKindSnapshot::Station(capture_station(world, ids, entity, &entity_id)?)
    } else {
        return Err(PersistenceError::MissingComponent(format!(
            "ShipState or Station:{entity_id}"
        )));
    };
    Ok(EntitySnapshot {
        entity_id,
        sector_ordinal,
        position: Vec3Bits::new(position.0),
        velocity: Vec3Bits::new(velocity.0),
        heading_yaw: F32Bits::new(heading.yaw),
        heading_pitch: F32Bits::new(heading.pitch),
        activity: ActivitySnapshot::capture(activity),
        legacy_role: role,
        legacy_ordinal,
        registry_ship_ordinal: registry
            .ships
            .iter()
            .position(|candidate| *candidate == entity),
        registry_station_ordinal: registry
            .stations
            .iter()
            .position(|candidate| *candidate == entity),
        registry_npc_ordinal: registry
            .npcs
            .iter()
            .position(|candidate| *candidate == entity),
        has_player_marker,
        kind,
    })
}

fn capture_ship(
    world: &World,
    ids: &StableIdRegistry,
    entity: bevy_ecs::prelude::Entity,
    entity_id: &str,
    state: &ShipState,
    player: bevy_ecs::prelude::Entity,
) -> Result<ShipSnapshot> {
    let class_id = state.class.id.as_str();
    if !std::ptr::eq(state.class, ship_class(class_id)?) {
        return Err(PersistenceError::InvalidState(format!(
            "ship class {class_id} differs from pinned M2 content"
        )));
    }
    let inventory = world.get::<ModuleInventory>(entity).ok_or_else(|| {
        PersistenceError::MissingComponent(format!("ModuleInventory:{entity_id}"))
    })?;
    ModuleInventory::from_runtime_parts(
        state.class,
        inventory.modules.clone(),
        inventory.stowed_modules.clone(),
        inventory.hardpoints.clone(),
        inventory.next_instance_id(),
    )
    .map_err(|error| {
        PersistenceError::InvalidState(format!("invalid module inventory: {error:?}"))
    })?;
    let cargo = world
        .get::<CargoHold>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("CargoHold:{entity_id}")))?;
    cargo
        .validate_state()
        .map_err(|error| PersistenceError::InvalidState(format!("invalid cargo: {error:?}")))?;
    let energy = world
        .get::<EnergyState>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("EnergyState:{entity_id}")))?;
    let modules = capture_ship_modules(world, ids, entity, entity_id, state, inventory)?;
    let cargo = capture_cargo(cargo, entity_id, CargoHoldKind::Ship)?;
    let energy = capture_energy_with_world(world, ids, entity, entity_id, energy)?;
    validate_ship_derived(
        state,
        inventory,
        world.get::<CargoHold>(entity).expect("checked"),
        &energy,
        carried_cargo_mass(
            world
                .iter_entities()
                .filter_map(|other| other.get::<navpoint_simulation::FreightContainer>())
                .filter(|container| {
                    container.link == navpoint_simulation::FreightLink::Mounted(entity)
                }),
        ),
    )?;
    let legacy = (entity == player)
        .then(|| {
            world
                .get_resource::<ControlInput>()
                .copied()
                .map(ControlInputSnapshot::capture)
        })
        .flatten();
    if entity == player && legacy.is_none() {
        return Err(PersistenceError::MissingComponent(
            "ControlInput".to_string(),
        ));
    }
    let component = world
        .get::<ShipControlInput>(entity)
        .map(|input| ControlInputSnapshot::capture(input.0));
    let docked_to = world
        .get::<navpoint_simulation::DockedTo>(entity)
        .map(|docked| ids.require_entity(docked.station))
        .transpose()?;
    let npc = world.get::<NpcShip>(entity).map(|npc| NpcSnapshot {
        waypoints: [
            Vec3Bits::new(npc.waypoints[0]),
            Vec3Bits::new(npc.waypoints[1]),
        ],
        target_index: npc.target_index,
        arrival_radius: F32Bits::new(npc.arrival_radius),
    });
    let miner = world
        .get::<navpoint_simulation::NpcMiner>(entity)
        .map(crate::inactive::InactiveMinerSnapshot::capture);
    Ok(ShipSnapshot {
        class_id: class_id.to_string(),
        state: ShipStateSnapshot::capture(state),
        control: ControlSnapshot { legacy, component },
        docked_to,
        npc,
        miner,
        modules,
        cargo,
        energy,
        motion: crate::motion::MotionSnapshot::capture(world, entity),
        salvage: crate::motion::SalvageSnapshot::capture(world, entity),
        docks: crate::motion::DockSnapshot::capture(world, entity),
        coupling: crate::motion::CouplingSnapshot::capture(world, ids, entity),
        equipment: crate::equipment::EquipmentSnapshot::capture(world, entity),
    })
}

fn capture_ship_modules(
    world: &World,
    ids: &StableIdRegistry,
    entity: bevy_ecs::prelude::Entity,
    entity_id: &str,
    state: &ShipState,
    inventory: &ModuleInventory,
) -> Result<ModuleInventorySnapshot> {
    let modules = inventory
        .modules
        .iter()
        .map(|module| capture_module_instance(ids, entity, entity_id, state, module, false))
        .collect::<Result<Vec<_>>>()?;
    let stowed_modules = inventory
        .stowed_modules
        .iter()
        .map(|stowed| {
            let module =
                capture_module_instance(ids, entity, entity_id, state, &stowed.module, false)?;
            let hardpoint = stowed
                .hardpoint
                .as_ref()
                .map(|hardpoint| {
                    let navpoint_simulation::ModuleSlot::Hardpoint(index) = stowed.module.slot
                    else {
                        return Err(PersistenceError::InvalidState(
                            "internal stowed module has a hardpoint snapshot".to_string(),
                        ));
                    };
                    capture_hardpoint(
                        world,
                        ids,
                        entity,
                        entity_id,
                        state.class,
                        index,
                        hardpoint,
                        WeaponScope::Stowed,
                        Some(&module),
                    )
                })
                .transpose()?;
            Ok(StowedModuleSnapshot {
                module,
                hardpoint,
                installed_index: stowed.installed_index,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let hardpoints = inventory
        .hardpoints
        .iter()
        .enumerate()
        .map(|(index, hardpoint)| {
            capture_hardpoint(
                world,
                ids,
                entity,
                entity_id,
                state.class,
                index,
                hardpoint,
                WeaponScope::Current,
                None,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(ModuleInventorySnapshot {
        modules,
        stowed_modules,
        hardpoints,
        next_instance_id: inventory.next_instance_id(),
    })
}

fn capture_module_instance(
    ids: &StableIdRegistry,
    owner: bevy_ecs::prelude::Entity,
    owner_id: &str,
    state: &ShipState,
    module: &ModuleInstance,
    _station: bool,
) -> Result<ModuleInstanceSnapshot> {
    let definition = module_definition(module.definition.id)?;
    if !std::ptr::eq(definition, module.definition) {
        return Err(PersistenceError::InvalidState(format!(
            "module {} differs from pinned M2 content",
            module.definition.id
        )));
    }
    let _ = owner_id;
    Ok(ModuleInstanceSnapshot {
        stable_id: ids.require_ship_module(owner, module.instance_id)?,
        local_id: module.instance_id,
        definition_id: module.definition.id.to_string(),
        slot: SlotSnapshot::capture(state.class, module.slot)?,
        hull: F32Bits::new(module.hull),
        active: module.active,
    })
}

#[allow(clippy::too_many_arguments)]
fn capture_hardpoint(
    world: &World,
    ids: &StableIdRegistry,
    owner: bevy_ecs::prelude::Entity,
    owner_id: &str,
    class: &navpoint_simulation::ShipClassDefinition,
    index: usize,
    hardpoint: &navpoint_simulation::HardpointInstance,
    scope: WeaponScope,
    stowed_module: Option<&ModuleInstanceSnapshot>,
) -> Result<WeaponRuntimeSnapshot> {
    let definition = class.hardpoint_definitions.get(index).ok_or_else(|| {
        PersistenceError::InvalidState("hardpoint index out of range".to_string())
    })?;
    if hardpoint.definition_index != index {
        return Err(PersistenceError::InvalidState(format!(
            "hardpoint definition index {} does not match {index}",
            hardpoint.definition_index
        )));
    }
    let module = if let Some(module) = stowed_module {
        Some(ModuleRef {
            stable_id: module.stable_id.clone(),
            local_id: module.local_id,
        })
    } else {
        hardpoint
            .module_instance_id
            .map(|local_id| -> Result<ModuleRef> {
                Ok(ModuleRef {
                    stable_id: ids.require_ship_module(owner, local_id)?,
                    local_id,
                })
            })
            .transpose()?
    };
    let runtime_id = match scope {
        WeaponScope::Current => format!("{owner_id}:current:{}", definition.id),
        WeaponScope::Stowed => format!(
            "{}:stowed",
            stowed_module
                .expect("stowed weapon scope includes its module")
                .stable_id
        ),
    };
    // A target that is gone is no target; a modelled station has no stable ID
    // and is named by its place.
    let mut target = None;
    let mut station_target = None;
    if let Some(entity) = hardpoint.target
        && world.get_entity(entity).is_ok()
    {
        station_target = crate::combat::station_ref(world, entity);
        if station_target.is_none() {
            target = Some(ids.require_entity(entity)?);
        }
    }
    Ok(WeaponRuntimeSnapshot {
        runtime_id,
        owner_id: owner_id.to_string(),
        scope,
        slot_id: Some(definition.id.to_string()),
        slot_ordinal: index,
        definition_id: Some(definition.id.to_string()),
        module,
        target,
        auto_acquire: hardpoint.auto_acquire,
        enabled: hardpoint.enabled,
        triggered: hardpoint.triggered,
        aim: Vec3Bits::new(hardpoint.aim_direction),
        charge: F32Bits::new(hardpoint.charge),
        cooldown_remaining: F32Bits::new(hardpoint.cooldown_remaining),
        ammo: hardpoint.ammo,
        energy_demand: None,
        progress: crate::combat::WeaponProgress {
            reload_progress: F32Bits::new(hardpoint.reload_progress),
            mining_buffer: F32Bits::new(hardpoint.mining_buffer),
            station_target,
        },
    })
}

fn capture_cargo(
    cargo: &CargoHold,
    owner_id: &str,
    kind: CargoHoldKind,
) -> Result<CargoHoldSnapshot> {
    Ok(CargoHoldSnapshot {
        hold_id: format!("{owner_id}:cargo:{}", kind.as_str()),
        owner_id: owner_id.to_string(),
        kind,
        volume_capacity: F32Bits::new(cargo.volume_capacity),
        mass_capacity: F32Bits::new(cargo.mass_capacity),
        stacks: cargo
            .stacks
            .iter()
            .map(CargoStackSnapshot::capture)
            .collect::<Result<Vec<_>>>()?,
    })
}

fn capture_energy_with_world(
    world: &World,
    ids: &StableIdRegistry,
    owner: bevy_ecs::prelude::Entity,
    owner_id: &str,
    energy: &EnergyState,
) -> Result<EnergyStateSnapshot> {
    EnergyStateSnapshot::capture(energy, world, owner, owner_id, ids)
}

/// Weight of the mounted containers, summed in place order as the simulation
/// does it, so that the bits agree.
pub(crate) fn carried_cargo_mass<'a>(
    containers: impl Iterator<Item = &'a navpoint_simulation::FreightContainer>,
) -> f32 {
    let mut containers = containers.collect::<Vec<_>>();
    containers.sort_by_key(|container| (container.unit.berth, container.id));
    containers
        .iter()
        .map(|container| container.load_mass())
        .sum()
}

pub(crate) fn validate_ship_derived(
    state: &ShipState,
    inventory: &ModuleInventory,
    cargo: &CargoHold,
    energy: &EnergyStateSnapshot,
    carried: f32,
) -> Result<()> {
    let derived = navpoint_simulation::with_carried_mass(
        state.class,
        derive_ship_state(state.class, inventory, cargo),
        carried,
    );
    let expected = ShipStateSnapshot {
        hull: state.hull.into(),
        hull_max: F32Bits::new(derived.hull_max),
        mass_dry: F32Bits::new(state.class.mass_dry),
        reference_mass: F32Bits::new(state.class.reference_mass),
        module_mass: F32Bits::new(derived.module_mass),
        cargo_mass: F32Bits::new(derived.cargo_mass),
        total_mass: F32Bits::new(derived.total_mass),
        mass_factor: F32Bits::new(derived.mass_factor),
        propulsion_supply_ratio: F32Bits::new(state.propulsion_supply_ratio),
        last_propulsion_demand: F32Bits::new(state.last_propulsion_demand),
    };
    let actual = ShipStateSnapshot::capture(state);
    if actual != expected {
        return Err(PersistenceError::DerivedStateMismatch(
            "ship state".to_string(),
        ));
    }
    if F32Bits::new(cargo.volume_capacity) != F32Bits::new(derived.cargo_volume_capacity)
        || F32Bits::new(cargo.mass_capacity) != F32Bits::new(derived.cargo_mass_capacity)
        || energy.capacity != F32Bits::new(derived.energy_capacity)
        || energy.generation_rate != F32Bits::new(derived.energy_production)
    {
        return Err(PersistenceError::DerivedStateMismatch(
            "cargo/energy capacities".to_string(),
        ));
    }
    Ok(())
}

impl From<f32> for F32Bits {
    fn from(value: f32) -> Self {
        Self::new(value)
    }
}

fn capture_station(
    world: &World,
    ids: &StableIdRegistry,
    entity: bevy_ecs::prelude::Entity,
    entity_id: &str,
) -> Result<StationSnapshot> {
    let station = world
        .get::<Station>(entity)
        .expect("station checked by caller");
    let inventory = world.get::<StationInventory>(entity).ok_or_else(|| {
        PersistenceError::MissingComponent(format!("StationInventory:{entity_id}"))
    })?;
    inventory.cargo.validate_state().map_err(|error| {
        PersistenceError::InvalidState(format!("invalid station cargo: {error:?}"))
    })?;
    let trade = world
        .get::<StationTrade>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("StationTrade:{entity_id}")))?;
    let buffer = *world.get::<StationBufferCapacity>(entity).ok_or_else(|| {
        PersistenceError::MissingComponent(format!("StationBufferCapacity:{entity_id}"))
    })?;
    let modules = world.get::<StationModuleInventory>(entity).ok_or_else(|| {
        PersistenceError::MissingComponent(format!("StationModuleInventory:{entity_id}"))
    })?;
    StationModuleInventory::from_runtime_parts(modules.modules.clone(), modules.next_instance_id())
        .map_err(|error| {
            PersistenceError::InvalidState(format!("invalid station modules: {error:?}"))
        })?;
    navpoint_simulation::validate_station_total_capacity(&inventory.cargo, modules, &buffer)
        .map_err(|error| {
            PersistenceError::InvalidState(format!("invalid station buffers: {error:?}"))
        })?;
    let defense = world
        .get::<StationDefense>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("StationDefense:{entity_id}")))?;
    let hull = *world
        .get::<StationHull>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("StationHull:{entity_id}")))?;
    let energy = world
        .get::<EnergyState>(entity)
        .ok_or_else(|| PersistenceError::MissingComponent(format!("EnergyState:{entity_id}")))?;

    let module_snapshots = modules
        .modules
        .iter()
        .map(|module| {
            let definition = module_definition(module.definition.id)?;
            if !std::ptr::eq(definition, module.definition) {
                return Err(PersistenceError::InvalidState(
                    "station module content mismatch".to_string(),
                ));
            }
            let repair_target = module
                .repair
                .target
                .as_ref()
                .map(|target| -> Result<RepairTargetSnapshot> {
                    Ok(RepairTargetSnapshot {
                        ship_id: ids.require_entity(target.ship)?,
                        target_module: target
                            .target_module
                            .map(|local_id| -> Result<ModuleRef> {
                                Ok(ModuleRef {
                                    stable_id: ids.require_ship_module(target.ship, local_id)?,
                                    local_id,
                                })
                            })
                            .transpose()?,
                    })
                })
                .transpose()?;
            let production = &module.production;
            if let Some(recipe_ref) = production.recipe {
                let pinned = recipe(recipe_ref.id)?;
                if !std::ptr::eq(pinned, recipe_ref) {
                    return Err(PersistenceError::InvalidState(
                        "recipe content mismatch".to_string(),
                    ));
                }
            }
            Ok(StationModuleSnapshot {
                stable_id: ids.require_station_module(entity, module.instance_id)?,
                local_id: module.instance_id,
                definition_id: module.definition.id.to_string(),
                hull: F32Bits::new(module.hull),
                active: module.active,
                repair: RepairSnapshot {
                    enabled: module.repair.enabled,
                    target: repair_target,
                },
                production: ProductionSnapshot {
                    recipe_id: production.recipe.map(|recipe| recipe.id.to_string()),
                    running: production.running,
                    enabled: production.enabled,
                    progress_seconds: F32Bits::new(production.progress_seconds),
                    energy_invested: F32Bits::new(production.energy_invested),
                    reserved_inputs: production
                        .reserved_inputs
                        .iter()
                        .map(CargoStackSnapshot::capture)
                        .collect::<Result<Vec<_>>>()?,
                    pending_outputs: production
                        .pending_outputs
                        .iter()
                        .map(CargoStackSnapshot::capture)
                        .collect::<Result<Vec<_>>>()?,
                    completed: production.completed,
                    pending_reported: production.pending_reported,
                },
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let definition_id = defense
        .definition
        .map(|definition| {
            let pinned = hardpoint_definition(definition.id)?;
            if !std::ptr::eq(pinned, definition) {
                return Err(PersistenceError::InvalidState(
                    "station hardpoint content mismatch".to_string(),
                ));
            }
            Ok(definition.id.to_string())
        })
        .transpose()?;
    let defense_snapshot = WeaponRuntimeSnapshot {
        runtime_id: format!(
            "{entity_id}:current:{}",
            defense
                .definition
                .map_or("legacy_empty", |definition| definition.id)
        ),
        owner_id: entity_id.to_string(),
        scope: WeaponScope::Current,
        slot_id: defense
            .definition
            .map(|definition| definition.id.to_string()),
        slot_ordinal: defense.definition_index,
        definition_id,
        module: defense
            .module_instance_id
            .map(|local_id| -> Result<ModuleRef> {
                Ok(ModuleRef {
                    stable_id: ids.require_station_module(entity, local_id)?,
                    local_id,
                })
            })
            .transpose()?,
        target: defense
            .target
            .map(|target| ids.require_entity(target))
            .transpose()?,
        auto_acquire: defense.auto_acquire,
        enabled: defense.enabled,
        triggered: defense.triggered,
        aim: Vec3Bits::new(defense.aim_direction),
        charge: F32Bits::new(defense.charge),
        cooldown_remaining: F32Bits::new(defense.cooldown_remaining),
        ammo: defense.ammo,
        energy_demand: Some(F32Bits::new(defense.energy_demand)),
        progress: Default::default(),
    };
    let allowed_classes = inventory
        .permissions
        .allowed_classes
        .iter()
        .map(|id| {
            cargo_class(id)?;
            Ok((*id).to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    let offered_classes = trade
        .offered_classes
        .iter()
        .map(|class| {
            let pinned = cargo_class(class.id)?;
            if !std::ptr::eq(pinned, *class) {
                return Err(PersistenceError::InvalidState(
                    "offered cargo content mismatch".to_string(),
                ));
            }
            Ok(class.id.to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(StationSnapshot {
        docking_radius: F32Bits::new(station.docking_radius),
        legacy_local_id: station.id as u64,
        inventory: StationInventorySnapshot {
            inventory_id: format!("{entity_id}:inventory"),
            cargo: capture_cargo(&inventory.cargo, entity_id, CargoHoldKind::Station)?,
            allow_load: inventory.permissions.allow_load,
            allow_unload: inventory.permissions.allow_unload,
            allowed_classes,
            offered_classes,
        },
        buffer_volume: F32Bits::new(buffer.volume),
        buffer_mass: F32Bits::new(buffer.mass),
        modules: StationModuleInventorySnapshot {
            modules: module_snapshots,
            next_instance_id: modules.next_instance_id(),
        },
        defense: defense_snapshot,
        hull: StationHullSnapshot {
            hull: F32Bits::new(hull.hull),
            hull_max: F32Bits::new(hull.hull_max),
        },
        energy: capture_energy_with_world(world, ids, entity, entity_id, energy)?,
    })
}

fn validate_legacy_and_registry_order(entities: &[EntitySnapshot]) -> Result<()> {
    let players = entities
        .iter()
        .filter(|entity| entity.legacy_role == LegacyRole::Player)
        .count();
    if players != 1 {
        return Err(PersistenceError::InvalidState(
            "exactly one legacy player is required".to_string(),
        ));
    }
    for role in [LegacyRole::Station, LegacyRole::Npc] {
        let mut ordinals = entities
            .iter()
            .filter(|entity| entity.legacy_role == role)
            .map(|entity| entity.legacy_ordinal)
            .collect::<Vec<_>>();
        ordinals.sort();
        let expected = (0..ordinals.len()).map(Some).collect::<Vec<_>>();
        if ordinals != expected {
            return Err(PersistenceError::InvalidState(format!(
                "legacy {} ordinals are incomplete",
                role.as_str()
            )));
        }
    }
    for (name, ordinals) in [
        (
            "ship",
            entities
                .iter()
                .filter_map(|entity| entity.registry_ship_ordinal)
                .collect::<Vec<_>>(),
        ),
        (
            "station",
            entities
                .iter()
                .filter_map(|entity| entity.registry_station_ordinal)
                .collect::<Vec<_>>(),
        ),
        (
            "npc",
            entities
                .iter()
                .filter_map(|entity| entity.registry_npc_ordinal)
                .collect::<Vec<_>>(),
        ),
    ] {
        let mut sorted = ordinals;
        sorted.sort_unstable();
        let expected = (0..sorted.len()).collect::<Vec<_>>();
        if sorted != expected {
            return Err(PersistenceError::InvalidState(format!(
                "registry {name} ordinals are not contiguous"
            )));
        }
    }
    Ok(())
}

pub(crate) fn validate_snapshot_identifiers(snapshot: &M2Snapshot) -> Result<()> {
    snapshot.metadata.validate()?;
    validate_identifier(&snapshot.sector.sector_id, "sector_id")?;
    if snapshot.sector.sector_id != snapshot.metadata.sector_id {
        return Err(PersistenceError::InvalidState(
            "sector and save metadata IDs differ".to_string(),
        ));
    }
    let mut entity_ids = BTreeSet::new();
    for entity in &snapshot.entities {
        validate_identifier(&entity.entity_id, "entity_id")?;
        if !entity_ids.insert(&entity.entity_id) {
            return Err(PersistenceError::DuplicateStableId(
                entity.entity_id.clone(),
            ));
        }
    }
    validate_legacy_and_registry_order(&snapshot.entities)
}
