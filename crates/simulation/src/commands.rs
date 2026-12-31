//! Deterministic FIFO commands processed by the public simulation step.

use bevy_ecs::prelude::*;
use std::collections::VecDeque;

use crate::cargo::{CargoError, CargoTransferDirection, CargoTransferReceipt, transfer_cargo};
use crate::commands_fleet::{FleetAction, FleetError};
use crate::construction::{
    BuildProduct, ConstructionError, MaterialSource, cancel_build, deliver_material, order_build,
};
use crate::coupling::{CouplingError, release_coupling, request_coupling};
use crate::definitions::{CargoClassDefinition, ModuleDefinition, ModuleSlot};
use crate::docking::DockKind;
use crate::escape_pods::{EscapePodError, command_involves_ejected};
use crate::fire_control::{TurretMode, set_turret_mode};
use crate::modules::{ModuleError, ModuleInventory};
use crate::moorings::{ShipChangeError, board, take_over};
use crate::player_orders::{OrderError, accept_order, return_order};
use crate::state::{mount_module, set_module_active, swap_reactor, swap_weapon, unmount_module};
use crate::station_modules::{
    ProductionStartCommand, RepairRequestCommand, StationModuleError, cancel_repair,
    request_repair, set_production_enabled, set_station_module_active, start_production,
    station_defense_module,
};
use crate::terminal::{TerminalError, hand_out_container, transfer_container_cargo};
use crate::turrets::WeaponError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CargoTransferCommand {
    pub ship: Entity,
    pub station: Entity,
    pub class: &'static CargoClassDefinition,
    pub quantity: f32,
    pub direction: CargoTransferDirection,
}

/// Cargo commands carry an explicit phase tag via their [`SimulationCommand`]
/// variant; `CargoTransferCommand` itself is unchanged:
///
/// * [`SimulationCommand::CargoTransfer`] is the documented **post-station**
///   phase (the m2plan default `station-modules -> cargo -> mass`): it runs
///   after station modules, so same-tick production output or pending-output
///   delivery can be loaded.
/// * [`SimulationCommand::CargoTransferBeforeStation`] is the explicit
///   **before-station** phase: it runs with the pre-station command batch in
///   original FIFO order, so an unload can feed a later production start in
///   the same tick.
///
/// FIFO order is preserved within each phase, and the public result stream
/// retains the original queue sequence numbers.  The reordering across phases
/// is explicit and documented here, never automatic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SimulationCommand {
    /// Post-station cargo phase (default): runs after station modules.
    CargoTransfer(CargoTransferCommand),
    /// Before-station cargo phase: runs with the pre-station command batch.
    CargoTransferBeforeStation(CargoTransferCommand),
    MountModule {
        ship: Entity,
        definition: &'static ModuleDefinition,
        slot: ModuleSlot,
    },
    /// Exchange the weapon of a mount while docked; `None` removes it.
    SwapWeapon {
        ship: Entity,
        hardpoint_index: usize,
        definition: Option<&'static ModuleDefinition>,
    },
    /// Exchange the reactor of a generator slot while docked.
    SwapReactor {
        ship: Entity,
        internal_index: usize,
        definition: &'static ModuleDefinition,
    },
    UnmountModule {
        ship: Entity,
        instance_id: u64,
    },
    /// The one setting of all rotating guns of a player ship.
    SetTurretMode {
        ship: Entity,
        mode: TurretMode,
    },
    SetModuleActive {
        ship: Entity,
        instance_id: u64,
        active: bool,
    },
    /// Assign an explicit target to a ship hardpoint or station defense
    /// (station hardpoint index zero).  `None` clears the assignment.
    AssignTarget {
        owner: Entity,
        hardpoint_index: usize,
        target: Option<Entity>,
    },
    SetWeaponEnabled {
        ship: Entity,
        hardpoint_index: usize,
        enabled: bool,
    },
    SetWeaponTrigger {
        ship: Entity,
        hardpoint_index: usize,
        triggered: bool,
    },
    SetStationDefenseEnabled {
        station: Entity,
        enabled: bool,
    },
    SetStationDefenseTrigger {
        station: Entity,
        triggered: bool,
    },
    SetStationDefenseTarget {
        station: Entity,
        target: Option<Entity>,
    },
    SetStationModuleActive {
        station: Entity,
        instance_id: u64,
        active: bool,
    },
    RequestRepair(RepairRequestCommand),
    CancelRepair {
        station: Entity,
        instance_id: u64,
    },
    StartProduction(ProductionStartCommand),
    SetProductionEnabled {
        station: Entity,
        instance_id: u64,
        enabled: bool,
    },
    /// Have the terminal put the stored container with this number out.
    HandOutContainer {
        ship: Entity,
        container: u32,
    },
    /// `ship` flies to `partner` and mates their airlocks.
    Couple {
        ship: Entity,
        partner: Entity,
    },
    /// End the coupling of `ship`.
    Uncouple {
        ship: Entity,
    },
    /// Move cargo between a ship docked at the station and a container stored
    /// there: `Load` into the ship, `Unload` into the container.
    ContainerTransfer {
        ship: Entity,
        container: u32,
        class: &'static CargoClassDefinition,
        quantity: f32,
        direction: CargoTransferDirection,
    },
    /// Order `product` from the builder of kind `builder` next to `ship`.
    OrderBuild {
        ship: Entity,
        builder: DockKind,
        product: BuildProduct,
    },
    /// Bring the goods the order in dock `slot` still misses.
    DeliverBuildMaterial {
        ship: Entity,
        builder: DockKind,
        slot: u8,
        source: MaterialSource,
    },
    /// Give the order in dock `slot` up before building begins.
    CancelBuild {
        ship: Entity,
        builder: DockKind,
        slot: u8,
    },
    /// Leave `ship` where it is and fly the finished ship in place `slot` of
    /// the builder next to it.
    TakeOverShip {
        ship: Entity,
        builder: DockKind,
        slot: u8,
    },
    /// Leave `ship` and fly `partner`, a ship of one's own coupled to it.
    BoardShip {
        ship: Entity,
        partner: Entity,
    },
    /// Orders for an NPC or a moored ship, see [`crate::commands_fleet`].
    Fleet {
        ship: Entity,
        action: FleetAction,
    },
    /// Take the freight order with this number, see [`crate::player_orders`].
    AcceptOrder {
        ship: Entity,
        order: u32,
    },
    /// Give an accepted freight order back.
    ReturnOrder {
        ship: Entity,
        order: u32,
    },
}

impl SimulationCommand {
    /// Queue a cargo transfer in the documented post-station phase.
    pub const fn cargo_transfer(command: CargoTransferCommand) -> Self {
        Self::CargoTransfer(command)
    }

    /// Queue a cargo transfer in the explicit before-station phase, for
    /// dependencies such as unload -> production start within one tick.
    pub const fn cargo_transfer_before_station(command: CargoTransferCommand) -> Self {
        Self::CargoTransferBeforeStation(command)
    }

    pub const fn mount(
        ship: Entity,
        definition: &'static ModuleDefinition,
        slot: ModuleSlot,
    ) -> Self {
        Self::MountModule {
            ship,
            definition,
            slot,
        }
    }

    pub const fn unmount(ship: Entity, instance_id: u64) -> Self {
        Self::UnmountModule { ship, instance_id }
    }

    pub const fn assign_target(
        owner: Entity,
        hardpoint_index: usize,
        target: Option<Entity>,
    ) -> Self {
        Self::AssignTarget {
            owner,
            hardpoint_index,
            target,
        }
    }

    pub const fn set_weapon_enabled(ship: Entity, hardpoint_index: usize, enabled: bool) -> Self {
        Self::SetWeaponEnabled {
            ship,
            hardpoint_index,
            enabled,
        }
    }

    pub const fn set_weapon_trigger(ship: Entity, hardpoint_index: usize, triggered: bool) -> Self {
        Self::SetWeaponTrigger {
            ship,
            hardpoint_index,
            triggered,
        }
    }

    pub const fn repair(command: RepairRequestCommand) -> Self {
        Self::RequestRepair(command)
    }

    pub const fn start_production(command: ProductionStartCommand) -> Self {
        Self::StartProduction(command)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    Cargo(CargoError),
    Module(ModuleError),
    Weapon(WeaponError),
    StationModule(StationModuleError),
    EscapePod(EscapePodError),
    Terminal(TerminalError),
    Coupling(CouplingError),
    Construction(ConstructionError),
    ShipChange(ShipChangeError),
    Fleet(FleetError),
    Order(OrderError),
}

impl From<OrderError> for CommandError {
    fn from(error: OrderError) -> Self {
        Self::Order(error)
    }
}

impl From<CargoError> for CommandError {
    fn from(error: CargoError) -> Self {
        Self::Cargo(error)
    }
}

impl From<ModuleError> for CommandError {
    fn from(error: ModuleError) -> Self {
        Self::Module(error)
    }
}

impl From<WeaponError> for CommandError {
    fn from(error: WeaponError) -> Self {
        Self::Weapon(error)
    }
}

impl From<StationModuleError> for CommandError {
    fn from(error: StationModuleError) -> Self {
        Self::StationModule(error)
    }
}

impl From<TerminalError> for CommandError {
    fn from(error: TerminalError) -> Self {
        Self::Terminal(error)
    }
}

impl From<CouplingError> for CommandError {
    fn from(error: CouplingError) -> Self {
        Self::Coupling(error)
    }
}

impl From<ShipChangeError> for CommandError {
    fn from(error: ShipChangeError) -> Self {
        Self::ShipChange(error)
    }
}

impl From<ConstructionError> for CommandError {
    fn from(error: ConstructionError) -> Self {
        Self::Construction(error)
    }
}

impl From<FleetError> for CommandError {
    fn from(error: FleetError) -> Self {
        Self::Fleet(error)
    }
}

impl From<EscapePodError> for CommandError {
    fn from(error: EscapePodError) -> Self {
        Self::EscapePod(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CommandSuccess {
    CargoTransferred(CargoTransferReceipt),
    ModuleMounted(u64),
    ModuleUnmounted(u64),
    /// The instance on the mount after the exchange.
    WeaponSwapped(Option<u64>),
    /// The instance in the generator slot after the exchange.
    ReactorSwapped(u64),
    TurretModeChanged,
    ModuleActivationChanged,
    TargetAssigned,
    WeaponEnableChanged,
    WeaponTriggerChanged,
    StationDefenseEnableChanged,
    StationDefenseTriggerChanged,
    StationDefenseTargetAssigned,
    StationModuleActivationChanged,
    RepairRequested(u64),
    RepairCancelled,
    ProductionStarted(u64),
    ProductionEnableChanged,
    ContainerHandOutStarted,
    CouplingStarted,
    Uncoupled,
    ContainerTransferred(CargoTransferReceipt),
    /// The dock that took the order.
    BuildOrdered(u8),
    /// `complete`: nothing is missing any more, building has begun.
    BuildMaterialDelivered {
        complete: bool,
    },
    BuildCancelled,
    /// The ship the player flies now.
    ShipChanged(Entity),
    FleetOrdered,
    OrderAccepted,
    OrderReturned,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CommandResult {
    pub command: SimulationCommand,
    pub result: Result<CommandSuccess, CommandError>,
}

#[derive(Resource, Debug, Default)]
pub struct CommandQueue {
    pub commands: VecDeque<SimulationCommand>,
}

impl CommandQueue {
    pub fn push(&mut self, command: SimulationCommand) {
        self.commands.push_back(command);
    }

    pub fn push_cargo_transfer(&mut self, command: CargoTransferCommand) {
        self.push(SimulationCommand::CargoTransfer(command));
    }

    pub fn push_cargo_transfer_before_station(&mut self, command: CargoTransferCommand) {
        self.push(SimulationCommand::CargoTransferBeforeStation(command));
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn pop_front(&mut self) -> Option<SimulationCommand> {
        self.commands.pop_front()
    }
}

#[derive(Resource, Debug, Default)]
pub struct CommandResults {
    pub items: Vec<CommandResult>,
}

impl CommandResults {
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Drain results in FIFO order, transferring ownership to the caller.
    /// Events/results are never discarded implicitly by a simulation step.
    pub fn drain(&mut self) -> std::vec::Drain<'_, CommandResult> {
        self.items.drain(..)
    }
}

/// Commands held for the post-station cargo phase, together with results from
/// the pre-station phase.  Sequence numbers let the public result stream retain
/// the original FIFO order even though cargo effects are intentionally deferred.
pub(crate) struct DeferredCargoCommands {
    commands: Vec<(usize, SimulationCommand)>,
    results: Vec<(usize, CommandResult)>,
}

pub fn queue_command(world: &mut World, command: SimulationCommand) {
    world.init_resource::<CommandQueue>();
    world.resource_mut::<CommandQueue>().push(command);
}

/// Queue a cargo transfer in the documented post-station phase (default).
pub fn queue_cargo_transfer(world: &mut World, command: CargoTransferCommand) {
    queue_command(world, SimulationCommand::CargoTransfer(command));
}

/// Queue a cargo transfer in the explicit before-station phase, so it runs
/// with the pre-station command batch in original FIFO order (for example an
/// unload that feeds a later production start in the same tick).
pub fn queue_cargo_transfer_before_station(world: &mut World, command: CargoTransferCommand) {
    queue_command(
        world,
        SimulationCommand::CargoTransferBeforeStation(command),
    );
}

pub fn queue_weapon_target(
    world: &mut World,
    owner: Entity,
    hardpoint_index: usize,
    target: Option<Entity>,
) {
    queue_command(
        world,
        SimulationCommand::AssignTarget {
            owner,
            hardpoint_index,
            target,
        },
    );
}

pub fn queue_weapon_enabled(
    world: &mut World,
    ship: Entity,
    hardpoint_index: usize,
    enabled: bool,
) {
    queue_command(
        world,
        SimulationCommand::SetWeaponEnabled {
            ship,
            hardpoint_index,
            enabled,
        },
    );
}

pub fn queue_weapon_trigger(
    world: &mut World,
    ship: Entity,
    hardpoint_index: usize,
    triggered: bool,
) {
    queue_command(
        world,
        SimulationCommand::SetWeaponTrigger {
            ship,
            hardpoint_index,
            triggered,
        },
    );
}

/// Queue a complete explicit station-defense configuration in FIFO order.
/// The module activation command is omitted when no defense module exists;
/// enable, trigger, and target commands are always retained for error reports.
pub fn queue_station_defense(
    world: &mut World,
    station: Entity,
    enabled: bool,
    triggered: bool,
    target: Option<Entity>,
) {
    if let Some(instance_id) = station_defense_module(world, station) {
        queue_command(
            world,
            SimulationCommand::SetStationModuleActive {
                station,
                instance_id,
                active: enabled,
            },
        );
    }
    queue_command(
        world,
        SimulationCommand::SetStationDefenseEnabled { station, enabled },
    );
    queue_command(
        world,
        SimulationCommand::SetStationDefenseTrigger { station, triggered },
    );
    queue_command(
        world,
        SimulationCommand::SetStationDefenseTarget { station, target },
    );
}

pub fn queue_repair_request(world: &mut World, command: RepairRequestCommand) {
    queue_command(world, SimulationCommand::RequestRepair(command));
}

pub fn queue_production_start(world: &mut World, command: ProductionStartCommand) {
    queue_command(world, SimulationCommand::StartProduction(command));
}

/// Assign a target without acquiring or searching for one.
pub fn assign_target(
    world: &mut World,
    owner: Entity,
    hardpoint_index: usize,
    target: Option<Entity>,
) -> Result<(), WeaponError> {
    if target == Some(owner) {
        return Err(WeaponError::InvalidTarget);
    }
    if let Some(mut inventory) = world.get::<ModuleInventory>(owner).cloned() {
        let hardpoint = inventory
            .hardpoints
            .get_mut(hardpoint_index)
            .ok_or(WeaponError::UnknownHardpoint)?;
        hardpoint.target = target;
        world.entity_mut(owner).insert(inventory);
        return Ok(());
    }
    if let Some(mut defense) = world
        .get::<crate::hardpoints::StationDefense>(owner)
        .cloned()
    {
        if hardpoint_index != 0 {
            return Err(WeaponError::UnknownHardpoint);
        }
        defense.target = target;
        world.entity_mut(owner).insert(defense);
        return Ok(());
    }
    Err(WeaponError::UnsupportedOwner)
}

pub fn set_weapon_enabled(
    world: &mut World,
    ship: Entity,
    hardpoint_index: usize,
    enabled: bool,
) -> Result<(), WeaponError> {
    let mut inventory = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(WeaponError::UnsupportedOwner)?;
    let hardpoint = inventory
        .hardpoints
        .get_mut(hardpoint_index)
        .ok_or(WeaponError::UnknownHardpoint)?;
    hardpoint.enabled = enabled;
    world.entity_mut(ship).insert(inventory);
    Ok(())
}

pub fn set_weapon_triggered(
    world: &mut World,
    ship: Entity,
    hardpoint_index: usize,
    triggered: bool,
) -> Result<(), WeaponError> {
    let mut inventory = world
        .get::<ModuleInventory>(ship)
        .cloned()
        .ok_or(WeaponError::UnsupportedOwner)?;
    let hardpoint = inventory
        .hardpoints
        .get_mut(hardpoint_index)
        .ok_or(WeaponError::UnknownHardpoint)?;
    hardpoint.triggered = triggered;
    world.entity_mut(ship).insert(inventory);
    Ok(())
}

pub fn set_station_defense_enabled(
    world: &mut World,
    station: Entity,
    enabled: bool,
) -> Result<(), WeaponError> {
    let mut defense = world
        .get::<crate::hardpoints::StationDefense>(station)
        .cloned()
        .ok_or(WeaponError::UnsupportedOwner)?;
    defense.enabled = enabled;
    world.entity_mut(station).insert(defense);
    Ok(())
}

pub fn set_station_defense_triggered(
    world: &mut World,
    station: Entity,
    triggered: bool,
) -> Result<(), WeaponError> {
    let mut defense = world
        .get::<crate::hardpoints::StationDefense>(station)
        .cloned()
        .ok_or(WeaponError::UnsupportedOwner)?;
    defense.triggered = triggered;
    world.entity_mut(station).insert(defense);
    Ok(())
}

pub fn set_station_defense_target(
    world: &mut World,
    station: Entity,
    target: Option<Entity>,
) -> Result<(), WeaponError> {
    assign_target(world, station, 0, target)
}

pub fn execute_command(
    world: &mut World,
    command: SimulationCommand,
) -> Result<CommandSuccess, CommandError> {
    if command_involves_ejected(world, command) {
        return Err(CommandError::EscapePod(EscapePodError::CommandsDisabled));
    }
    match command {
        SimulationCommand::CargoTransfer(command)
        | SimulationCommand::CargoTransferBeforeStation(command) => transfer_cargo(
            world,
            command.ship,
            command.station,
            command.class,
            command.quantity,
            command.direction,
        )
        .map(CommandSuccess::CargoTransferred)
        .map_err(CommandError::from),
        SimulationCommand::MountModule {
            ship,
            definition,
            slot,
        } => mount_module(world, ship, definition, slot)
            .map(CommandSuccess::ModuleMounted)
            .map_err(CommandError::from),
        SimulationCommand::UnmountModule { ship, instance_id } => {
            unmount_module(world, ship, instance_id)
                .map(|module| CommandSuccess::ModuleUnmounted(module.instance_id))
                .map_err(CommandError::from)
        }
        SimulationCommand::SwapWeapon {
            ship,
            hardpoint_index,
            definition,
        } => swap_weapon(world, ship, hardpoint_index, definition)
            .map(CommandSuccess::WeaponSwapped)
            .map_err(CommandError::from),
        SimulationCommand::SwapReactor {
            ship,
            internal_index,
            definition,
        } => swap_reactor(world, ship, internal_index, definition)
            .map(CommandSuccess::ReactorSwapped)
            .map_err(CommandError::from),
        SimulationCommand::SetTurretMode { ship, mode } => {
            if set_turret_mode(world, ship, mode) {
                Ok(CommandSuccess::TurretModeChanged)
            } else {
                Err(WeaponError::UnsupportedOwner.into())
            }
        }
        SimulationCommand::SetModuleActive {
            ship,
            instance_id,
            active,
        } => set_module_active(world, ship, instance_id, active)
            .map(|()| CommandSuccess::ModuleActivationChanged)
            .map_err(CommandError::from),
        SimulationCommand::AssignTarget {
            owner,
            hardpoint_index,
            target,
        } => assign_target(world, owner, hardpoint_index, target)
            .map(|()| CommandSuccess::TargetAssigned)
            .map_err(CommandError::from),
        SimulationCommand::SetWeaponEnabled {
            ship,
            hardpoint_index,
            enabled,
        } => set_weapon_enabled(world, ship, hardpoint_index, enabled)
            .map(|()| CommandSuccess::WeaponEnableChanged)
            .map_err(CommandError::from),
        SimulationCommand::SetWeaponTrigger {
            ship,
            hardpoint_index,
            triggered,
        } => set_weapon_triggered(world, ship, hardpoint_index, triggered)
            .map(|()| CommandSuccess::WeaponTriggerChanged)
            .map_err(CommandError::from),
        SimulationCommand::SetStationDefenseEnabled { station, enabled } => {
            set_station_defense_enabled(world, station, enabled)
                .map(|()| CommandSuccess::StationDefenseEnableChanged)
                .map_err(CommandError::from)
        }
        SimulationCommand::SetStationDefenseTrigger { station, triggered } => {
            set_station_defense_triggered(world, station, triggered)
                .map(|()| CommandSuccess::StationDefenseTriggerChanged)
                .map_err(CommandError::from)
        }
        SimulationCommand::SetStationDefenseTarget { station, target } => {
            set_station_defense_target(world, station, target)
                .map(|()| CommandSuccess::StationDefenseTargetAssigned)
                .map_err(CommandError::from)
        }
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id,
            active,
        } => set_station_module_active(world, station, instance_id, active)
            .map(|()| CommandSuccess::StationModuleActivationChanged)
            .map_err(CommandError::from),
        SimulationCommand::RequestRepair(command) => request_repair(world, command)
            .map(CommandSuccess::RepairRequested)
            .map_err(CommandError::from),
        SimulationCommand::CancelRepair {
            station,
            instance_id,
        } => cancel_repair(world, station, instance_id)
            .map(|()| CommandSuccess::RepairCancelled)
            .map_err(CommandError::from),
        SimulationCommand::StartProduction(command) => start_production(world, command)
            .map(CommandSuccess::ProductionStarted)
            .map_err(CommandError::from),
        SimulationCommand::SetProductionEnabled {
            station,
            instance_id,
            enabled,
        } => set_production_enabled(world, station, instance_id, enabled)
            .map(|()| CommandSuccess::ProductionEnableChanged)
            .map_err(CommandError::from),
        SimulationCommand::HandOutContainer { ship, container } => {
            hand_out_container(world, ship, container)
                .map(|()| CommandSuccess::ContainerHandOutStarted)
                .map_err(CommandError::from)
        }
        SimulationCommand::Couple { ship, partner } => request_coupling(world, ship, partner)
            .map(|()| CommandSuccess::CouplingStarted)
            .map_err(CommandError::from),
        // Without a coupling there is nothing to end.
        SimulationCommand::Uncouple { ship } => {
            if release_coupling(world, ship) {
                Ok(CommandSuccess::Uncoupled)
            } else {
                Err(CouplingError::Unavailable.into())
            }
        }
        SimulationCommand::ContainerTransfer {
            ship,
            container,
            class,
            quantity,
            direction,
        } => transfer_container_cargo(world, ship, container, class, quantity, direction)
            .map(CommandSuccess::ContainerTransferred)
            .map_err(CommandError::from),
        SimulationCommand::OrderBuild {
            ship,
            builder,
            product,
        } => order_build(world, ship, builder, product)
            .map(CommandSuccess::BuildOrdered)
            .map_err(CommandError::from),
        SimulationCommand::DeliverBuildMaterial {
            ship,
            builder,
            slot,
            source,
        } => deliver_material(world, ship, builder, slot, source)
            .map(|complete| CommandSuccess::BuildMaterialDelivered { complete })
            .map_err(CommandError::from),
        SimulationCommand::CancelBuild {
            ship,
            builder,
            slot,
        } => cancel_build(world, ship, builder, slot)
            .map(|()| CommandSuccess::BuildCancelled)
            .map_err(CommandError::from),
        SimulationCommand::TakeOverShip {
            ship,
            builder,
            slot,
        } => take_over(world, ship, builder, slot)
            .map(CommandSuccess::ShipChanged)
            .map_err(CommandError::from),
        SimulationCommand::BoardShip { ship, partner } => board(world, ship, partner)
            .map(|()| CommandSuccess::ShipChanged(partner))
            .map_err(CommandError::from),
        SimulationCommand::Fleet { ship, action } => {
            crate::commands_fleet::execute(world, ship, action)
                .map(|()| CommandSuccess::FleetOrdered)
                .map_err(CommandError::from)
        }
        SimulationCommand::AcceptOrder { ship, order } => accept_order(world, ship, order)
            .map(|()| CommandSuccess::OrderAccepted)
            .map_err(CommandError::from),
        SimulationCommand::ReturnOrder { ship, order } => return_order(world, ship, order)
            .map(|()| CommandSuccess::OrderReturned)
            .map_err(CommandError::from),
    }
}

/// Drain in FIFO order.  A failed command is recorded and does not prevent
/// later independent commands from being attempted.  This legacy direct path
/// executes every command immediately in queue order; the cargo phase tags
/// only affect the public fixed step's deferred phases.
pub fn execute_queued(world: &mut World) {
    world.init_resource::<CommandQueue>();
    world.init_resource::<CommandResults>();
    let commands = {
        let mut queue = world.resource_mut::<CommandQueue>();
        std::mem::take(&mut queue.commands)
    };
    for command in commands {
        let result = execute_command(world, command);
        world
            .resource_mut::<CommandResults>()
            .items
            .push(CommandResult { command, result });
    }
}

/// Execute the pre-station portion of the queue for the public fixed step:
/// every non-cargo command plus explicit before-station cargo commands, in
/// original FIFO order.  Only post-station [`SimulationCommand::CargoTransfer`]
/// commands are deferred; they remain in their original relative order and
/// are returned to the caller for the post-station phase.
pub(crate) fn execute_queued_before_station(world: &mut World) -> DeferredCargoCommands {
    world.init_resource::<CommandQueue>();
    world.init_resource::<CommandResults>();
    let commands = {
        let mut queue = world.resource_mut::<CommandQueue>();
        std::mem::take(&mut queue.commands)
    };
    let mut deferred = DeferredCargoCommands {
        commands: Vec::new(),
        results: Vec::new(),
    };
    for (sequence, command) in commands.into_iter().enumerate() {
        if matches!(command, SimulationCommand::CargoTransfer(_)) {
            deferred.commands.push((sequence, command));
        } else {
            let result = execute_command(world, command);
            deferred
                .results
                .push((sequence, CommandResult { command, result }));
        }
    }
    deferred
}

/// Execute deferred post-station cargo after station modules and append all
/// results in the original queue order (sequence metadata preserves the
/// caller-visible FIFO result stream across the two explicit phases).
pub(crate) fn execute_queued_after_station(world: &mut World, mut deferred: DeferredCargoCommands) {
    world.init_resource::<CommandResults>();
    for (sequence, command) in deferred.commands.drain(..) {
        let result = execute_command(world, command);
        deferred
            .results
            .push((sequence, CommandResult { command, result }));
    }
    deferred.results.sort_by_key(|(sequence, _)| *sequence);
    world
        .resource_mut::<CommandResults>()
        .items
        .extend(deferred.results.into_iter().map(|(_, result)| result));
}
