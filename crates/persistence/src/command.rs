use bevy_ecs::prelude::World;
use navpoint_simulation::{
    CargoTransferCommand, CargoTransferDirection, MaterialSource, ModuleSlot,
    ProductionStartCommand, RepairRequestCommand, ShipState, SimulationCommand, StationDefense,
    TurretMode,
};

use crate::codec::{cargo_class, module_definition, module_slot_from_ref, recipe};
use crate::construction::{decode_product, dock_index, dock_kind, encode_product};
use crate::content::CommandMetadata;
use crate::ids::StableIdRegistry;
use crate::snapshot::{F32Bits, ModuleRef, SlotKind, SlotSnapshot};
use crate::{PersistenceError, Result};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CommandSnapshot {
    pub sequence: usize,
    pub metadata: CommandMetadata,
    pub command: CommandState,
    pub payload_hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CommandState {
    CargoTransfer {
        before_station: bool,
        ship_id: String,
        station_id: String,
        resource_id: String,
        quantity: F32Bits,
        direction: CargoTransferDirection,
    },
    MountModule {
        ship_id: String,
        definition_id: String,
        slot: SlotSnapshot,
    },
    UnmountModule {
        ship_id: String,
        module: ModuleRef,
    },
    SwapWeapon {
        ship_id: String,
        definition_id: Option<String>,
        slot: SlotSnapshot,
    },
    SwapReactor {
        ship_id: String,
        definition_id: String,
        slot: SlotSnapshot,
    },
    SetTurretMode {
        ship_id: String,
        mode: String,
    },
    SetModuleActive {
        ship_id: String,
        module: ModuleRef,
        active: bool,
    },
    AssignTarget {
        owner_id: String,
        slot: SlotSnapshot,
        target: Option<String>,
    },
    SetWeaponEnabled {
        ship_id: String,
        slot: SlotSnapshot,
        enabled: bool,
    },
    SetWeaponTrigger {
        ship_id: String,
        slot: SlotSnapshot,
        triggered: bool,
    },
    SetStationDefenseEnabled {
        station_id: String,
        enabled: bool,
    },
    SetStationDefenseTrigger {
        station_id: String,
        triggered: bool,
    },
    SetStationDefenseTarget {
        station_id: String,
        target: Option<String>,
    },
    SetStationModuleActive {
        station_id: String,
        module: ModuleRef,
        active: bool,
    },
    RequestRepair {
        station_id: String,
        ship_id: String,
        repair_module: Option<ModuleRef>,
        target_module: Option<ModuleRef>,
    },
    CancelRepair {
        station_id: String,
        module: ModuleRef,
    },
    StartProduction {
        station_id: String,
        module: ModuleRef,
        recipe_id: Option<String>,
    },
    SetProductionEnabled {
        station_id: String,
        module: ModuleRef,
        enabled: bool,
    },
    AcceptOrder {
        ship_id: String,
        order: u32,
    },
    ReturnOrder {
        ship_id: String,
        order: u32,
    },
    HandOutContainer {
        ship_id: String,
        container: u32,
    },
    ContainerTransfer {
        ship_id: String,
        container: u32,
        resource_id: String,
        quantity: F32Bits,
        direction: CargoTransferDirection,
    },
    Couple {
        ship_id: String,
        partner_id: String,
    },
    Uncouple {
        ship_id: String,
    },
    /// `builder` is the index in `DockKind::ALL`, `product` as in the table of
    /// the building sites.
    OrderBuild {
        ship_id: String,
        builder: u32,
        product: String,
    },
    DeliverBuildMaterial {
        ship_id: String,
        builder: u32,
        slot: u32,
        from_stock: bool,
    },
    CancelBuild {
        ship_id: String,
        builder: u32,
        slot: u32,
    },
    TakeOverShip {
        ship_id: String,
        builder: u32,
        slot: u32,
    },
    BoardShip {
        ship_id: String,
        partner_id: String,
    },
    Fleet {
        ship_id: String,
        action: String,
        target_id: Option<String>,
    },
}

impl CommandState {
    pub fn command_type(&self) -> &'static str {
        match self {
            Self::CargoTransfer {
                before_station: false,
                ..
            } => "cargo_transfer",
            Self::CargoTransfer {
                before_station: true,
                ..
            } => "cargo_transfer_before_station",
            Self::MountModule { .. } => "mount_module",
            Self::UnmountModule { .. } => "unmount_module",
            Self::SwapWeapon { .. } => "swap_weapon",
            Self::SwapReactor { .. } => "swap_reactor",
            Self::SetTurretMode { .. } => "set_turret_mode",
            Self::SetModuleActive { .. } => "set_module_active",
            Self::AssignTarget { .. } => "assign_target",
            Self::SetWeaponEnabled { .. } => "set_weapon_enabled",
            Self::SetWeaponTrigger { .. } => "set_weapon_trigger",
            Self::SetStationDefenseEnabled { .. } => "set_station_defense_enabled",
            Self::SetStationDefenseTrigger { .. } => "set_station_defense_trigger",
            Self::SetStationDefenseTarget { .. } => "set_station_defense_target",
            Self::SetStationModuleActive { .. } => "set_station_module_active",
            Self::RequestRepair { .. } => "request_repair",
            Self::CancelRepair { .. } => "cancel_repair",
            Self::StartProduction { .. } => "start_production",
            Self::SetProductionEnabled { .. } => "set_production_enabled",
            Self::HandOutContainer { .. } => "hand_out_container",
            Self::AcceptOrder { .. } => "accept_order",
            Self::ReturnOrder { .. } => "return_order",
            Self::ContainerTransfer { .. } => "container_transfer",
            Self::Couple { .. } => "couple",
            Self::Uncouple { .. } => "uncouple",
            Self::OrderBuild { .. } => "order_build",
            Self::DeliverBuildMaterial { .. } => "deliver_build_material",
            Self::CancelBuild { .. } => "cancel_build",
            Self::TakeOverShip { .. } => "take_over_ship",
            Self::BoardShip { .. } => "board_ship",
            Self::Fleet { .. } => "fleet",
        }
    }

    pub fn phase(&self) -> &'static str {
        match self {
            Self::CargoTransfer {
                before_station: false,
                ..
            } => "post_station",
            _ => "pre_station",
        }
    }
}

pub(crate) fn capture_command(
    world: &World,
    ids: &StableIdRegistry,
    command: SimulationCommand,
) -> Result<CommandState> {
    match command {
        SimulationCommand::SetTurretMode { ship, mode } => Ok(CommandState::SetTurretMode {
            ship_id: ids.require_entity(ship)?,
            mode: mode.id().to_string(),
        }),
        SimulationCommand::CargoTransfer(command) => {
            capture_cargo_command(world, ids, command, false)
        }
        SimulationCommand::CargoTransferBeforeStation(command) => {
            capture_cargo_command(world, ids, command, true)
        }
        SimulationCommand::MountModule {
            ship,
            definition,
            slot,
        } => {
            let pinned = module_definition(definition.id)?;
            if !std::ptr::eq(pinned, definition) {
                return Err(PersistenceError::InvalidState(
                    "command module content mismatch".to_string(),
                ));
            }
            let class = world
                .get::<ShipState>(ship)
                .ok_or_else(|| PersistenceError::MissingComponent("ShipState".to_string()))?
                .class;
            Ok(CommandState::MountModule {
                ship_id: ids.require_entity(ship)?,
                definition_id: definition.id.to_string(),
                slot: SlotSnapshot::capture(class, slot)?,
            })
        }
        SimulationCommand::UnmountModule { ship, instance_id } => Ok(CommandState::UnmountModule {
            ship_id: ids.require_entity(ship)?,
            module: ship_module(ids, ship, instance_id)?,
        }),
        SimulationCommand::SwapWeapon {
            ship,
            hardpoint_index,
            definition,
        } => {
            if let Some(definition) = definition
                && !std::ptr::eq(module_definition(definition.id)?, definition)
            {
                return Err(PersistenceError::InvalidState(
                    "command module content mismatch".to_string(),
                ));
            }
            Ok(CommandState::SwapWeapon {
                ship_id: ids.require_entity(ship)?,
                definition_id: definition.map(|definition| definition.id.to_string()),
                slot: capture_hardpoint_slot(world, ids, ship, hardpoint_index)?,
            })
        }
        SimulationCommand::SwapReactor {
            ship,
            internal_index,
            definition,
        } => {
            if !std::ptr::eq(module_definition(definition.id)?, definition) {
                return Err(PersistenceError::InvalidState(
                    "command module content mismatch".to_string(),
                ));
            }
            let class = world
                .get::<ShipState>(ship)
                .ok_or_else(|| PersistenceError::MissingComponent("ShipState".to_string()))?
                .class;
            Ok(CommandState::SwapReactor {
                ship_id: ids.require_entity(ship)?,
                definition_id: definition.id.to_string(),
                slot: SlotSnapshot::capture(class, ModuleSlot::Internal(internal_index))?,
            })
        }
        SimulationCommand::SetModuleActive {
            ship,
            instance_id,
            active,
        } => Ok(CommandState::SetModuleActive {
            ship_id: ids.require_entity(ship)?,
            module: ship_module(ids, ship, instance_id)?,
            active,
        }),
        SimulationCommand::AssignTarget {
            owner,
            hardpoint_index,
            target,
        } => Ok(CommandState::AssignTarget {
            owner_id: ids.require_entity(owner)?,
            slot: capture_hardpoint_slot(world, ids, owner, hardpoint_index)?,
            target: target
                .map(|entity| ids.require_entity(entity))
                .transpose()?,
        }),
        SimulationCommand::SetWeaponEnabled {
            ship,
            hardpoint_index,
            enabled,
        } => Ok(CommandState::SetWeaponEnabled {
            ship_id: ids.require_entity(ship)?,
            slot: capture_hardpoint_slot(world, ids, ship, hardpoint_index)?,
            enabled,
        }),
        SimulationCommand::SetWeaponTrigger {
            ship,
            hardpoint_index,
            triggered,
        } => Ok(CommandState::SetWeaponTrigger {
            ship_id: ids.require_entity(ship)?,
            slot: capture_hardpoint_slot(world, ids, ship, hardpoint_index)?,
            triggered,
        }),
        SimulationCommand::SetStationDefenseEnabled { station, enabled } => {
            Ok(CommandState::SetStationDefenseEnabled {
                station_id: ids.require_entity(station)?,
                enabled,
            })
        }
        SimulationCommand::SetStationDefenseTrigger { station, triggered } => {
            Ok(CommandState::SetStationDefenseTrigger {
                station_id: ids.require_entity(station)?,
                triggered,
            })
        }
        SimulationCommand::SetStationDefenseTarget { station, target } => {
            Ok(CommandState::SetStationDefenseTarget {
                station_id: ids.require_entity(station)?,
                target: target
                    .map(|entity| ids.require_entity(entity))
                    .transpose()?,
            })
        }
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id,
            active,
        } => Ok(CommandState::SetStationModuleActive {
            station_id: ids.require_entity(station)?,
            module: station_module(ids, station, instance_id)?,
            active,
        }),
        SimulationCommand::RequestRepair(command) => Ok(CommandState::RequestRepair {
            station_id: ids.require_entity(command.station)?,
            ship_id: ids.require_entity(command.ship)?,
            repair_module: command
                .repair_module
                .map(|local_id| station_module(ids, command.station, local_id))
                .transpose()?,
            target_module: command
                .target_module
                .map(|local_id| ship_module(ids, command.ship, local_id))
                .transpose()?,
        }),
        SimulationCommand::CancelRepair {
            station,
            instance_id,
        } => Ok(CommandState::CancelRepair {
            station_id: ids.require_entity(station)?,
            module: station_module(ids, station, instance_id)?,
        }),
        SimulationCommand::StartProduction(command) => {
            if let Some(recipe_ref) = command.recipe {
                let pinned = recipe(recipe_ref.id)?;
                if !std::ptr::eq(pinned, recipe_ref) {
                    return Err(PersistenceError::InvalidState(
                        "command recipe content mismatch".to_string(),
                    ));
                }
            }
            Ok(CommandState::StartProduction {
                station_id: ids.require_entity(command.station)?,
                module: station_module(ids, command.station, command.module_instance_id)?,
                recipe_id: command.recipe.map(|recipe| recipe.id.to_string()),
            })
        }
        SimulationCommand::SetProductionEnabled {
            station,
            instance_id,
            enabled,
        } => Ok(CommandState::SetProductionEnabled {
            station_id: ids.require_entity(station)?,
            module: station_module(ids, station, instance_id)?,
            enabled,
        }),
        SimulationCommand::Couple { ship, partner } => Ok(CommandState::Couple {
            ship_id: ids.require_entity(ship)?,
            partner_id: ids.require_entity(partner)?,
        }),
        SimulationCommand::OrderBuild {
            ship,
            builder,
            product,
        } => Ok(CommandState::OrderBuild {
            ship_id: ids.require_entity(ship)?,
            builder: dock_index(builder),
            product: encode_product(product),
        }),
        SimulationCommand::DeliverBuildMaterial {
            ship,
            builder,
            slot,
            source,
        } => Ok(CommandState::DeliverBuildMaterial {
            ship_id: ids.require_entity(ship)?,
            builder: dock_index(builder),
            slot: u32::from(slot),
            from_stock: source == MaterialSource::Stock,
        }),
        SimulationCommand::CancelBuild {
            ship,
            builder,
            slot,
        } => Ok(CommandState::CancelBuild {
            ship_id: ids.require_entity(ship)?,
            builder: dock_index(builder),
            slot: u32::from(slot),
        }),
        SimulationCommand::TakeOverShip {
            ship,
            builder,
            slot,
        } => Ok(CommandState::TakeOverShip {
            ship_id: ids.require_entity(ship)?,
            builder: dock_index(builder),
            slot: u32::from(slot),
        }),
        SimulationCommand::Fleet { ship, action } => {
            let (action, target) = crate::fleet_orders::encode_action(action);
            Ok(CommandState::Fleet {
                ship_id: ids.require_entity(ship)?,
                action,
                target_id: target
                    .map(|target| ids.require_entity(target))
                    .transpose()?,
            })
        }
        SimulationCommand::BoardShip { ship, partner } => Ok(CommandState::BoardShip {
            ship_id: ids.require_entity(ship)?,
            partner_id: ids.require_entity(partner)?,
        }),
        SimulationCommand::Uncouple { ship } => Ok(CommandState::Uncouple {
            ship_id: ids.require_entity(ship)?,
        }),
        SimulationCommand::AcceptOrder { ship, order } => Ok(CommandState::AcceptOrder {
            ship_id: ids.require_entity(ship)?,
            order,
        }),
        SimulationCommand::ReturnOrder { ship, order } => Ok(CommandState::ReturnOrder {
            ship_id: ids.require_entity(ship)?,
            order,
        }),
        SimulationCommand::HandOutContainer { ship, container } => {
            Ok(CommandState::HandOutContainer {
                ship_id: ids.require_entity(ship)?,
                container,
            })
        }
        SimulationCommand::ContainerTransfer {
            ship,
            container,
            class,
            quantity,
            direction,
        } => {
            if !std::ptr::eq(cargo_class(class.id)?, class) {
                return Err(PersistenceError::InvalidState(
                    "command cargo content mismatch".to_string(),
                ));
            }
            Ok(CommandState::ContainerTransfer {
                ship_id: ids.require_entity(ship)?,
                container,
                resource_id: class.id.to_string(),
                quantity: F32Bits::new(quantity),
                direction,
            })
        }
    }
}

fn capture_cargo_command(
    world: &World,
    ids: &StableIdRegistry,
    command: CargoTransferCommand,
    before_station: bool,
) -> Result<CommandState> {
    let _ = world;
    let pinned = cargo_class(command.class.id)?;
    if !std::ptr::eq(pinned, command.class) {
        return Err(PersistenceError::InvalidState(
            "command cargo content mismatch".to_string(),
        ));
    }
    Ok(CommandState::CargoTransfer {
        before_station,
        ship_id: ids.require_entity(command.ship)?,
        station_id: ids.require_entity(command.station)?,
        resource_id: command.class.id.to_string(),
        quantity: F32Bits::new(command.quantity),
        direction: command.direction,
    })
}

fn capture_hardpoint_slot(
    world: &World,
    ids: &StableIdRegistry,
    owner: bevy_ecs::prelude::Entity,
    ordinal: usize,
) -> Result<SlotSnapshot> {
    let owner_id = ids.require_entity(owner)?;
    if let Some(ship) = world.get::<ShipState>(owner) {
        let definition = ship
            .class
            .hardpoint_definitions
            .get(ordinal)
            .ok_or_else(|| {
                PersistenceError::InvalidState("command hardpoint out of range".to_string())
            })?;
        return Ok(SlotSnapshot::hardpoint(definition.id, ordinal));
    }
    if let Some(defense) = world.get::<StationDefense>(owner) {
        let definition = defense.definition.ok_or_else(|| {
            PersistenceError::InvalidState(format!(
                "station {owner_id} has no addressable hardpoint definition"
            ))
        })?;
        if defense.definition_index != ordinal {
            return Err(PersistenceError::InvalidState(
                "station command hardpoint index mismatch".to_string(),
            ));
        }
        return Ok(SlotSnapshot::hardpoint(definition.id, ordinal));
    }
    Err(PersistenceError::MissingComponent(format!(
        "weapon owner:{owner_id}"
    )))
}

fn ship_module(
    ids: &StableIdRegistry,
    ship: bevy_ecs::prelude::Entity,
    local_id: u64,
) -> Result<ModuleRef> {
    Ok(ModuleRef {
        stable_id: ids.require_ship_module(ship, local_id)?,
        local_id,
    })
}

fn station_module(
    ids: &StableIdRegistry,
    station: bevy_ecs::prelude::Entity,
    local_id: u64,
) -> Result<ModuleRef> {
    Ok(ModuleRef {
        stable_id: ids.require_station_module(station, local_id)?,
        local_id,
    })
}

pub(crate) fn restore_command(
    world: &World,
    ids: &StableIdRegistry,
    command: &CommandState,
) -> Result<SimulationCommand> {
    match command {
        CommandState::CargoTransfer {
            before_station,
            ship_id,
            station_id,
            resource_id,
            quantity,
            direction,
        } => {
            let command = CargoTransferCommand {
                ship: entity(ids, ship_id)?,
                station: entity(ids, station_id)?,
                class: cargo_class(resource_id)?,
                quantity: quantity.get(),
                direction: *direction,
            };
            Ok(if *before_station {
                SimulationCommand::CargoTransferBeforeStation(command)
            } else {
                SimulationCommand::CargoTransfer(command)
            })
        }
        CommandState::Couple {
            ship_id,
            partner_id,
        } => Ok(SimulationCommand::Couple {
            ship: entity(ids, ship_id)?,
            partner: entity(ids, partner_id)?,
        }),
        CommandState::OrderBuild {
            ship_id,
            builder,
            product,
        } => Ok(SimulationCommand::OrderBuild {
            ship: entity(ids, ship_id)?,
            builder: dock_kind(*builder)?,
            product: decode_product(product)?,
        }),
        CommandState::DeliverBuildMaterial {
            ship_id,
            builder,
            slot,
            from_stock,
        } => Ok(SimulationCommand::DeliverBuildMaterial {
            ship: entity(ids, ship_id)?,
            builder: dock_kind(*builder)?,
            slot: dock_slot(*slot)?,
            source: if *from_stock {
                MaterialSource::Stock
            } else {
                MaterialSource::Ship
            },
        }),
        CommandState::CancelBuild {
            ship_id,
            builder,
            slot,
        } => Ok(SimulationCommand::CancelBuild {
            ship: entity(ids, ship_id)?,
            builder: dock_kind(*builder)?,
            slot: dock_slot(*slot)?,
        }),
        CommandState::TakeOverShip {
            ship_id,
            builder,
            slot,
        } => Ok(SimulationCommand::TakeOverShip {
            ship: entity(ids, ship_id)?,
            builder: dock_kind(*builder)?,
            slot: dock_slot(*slot)?,
        }),
        CommandState::BoardShip {
            ship_id,
            partner_id,
        } => Ok(SimulationCommand::BoardShip {
            ship: entity(ids, ship_id)?,
            partner: entity(ids, partner_id)?,
        }),
        CommandState::Fleet {
            ship_id,
            action,
            target_id,
        } => {
            let target = target_id
                .as_deref()
                .map(|target| entity(ids, target))
                .transpose()?;
            Ok(SimulationCommand::Fleet {
                ship: entity(ids, ship_id)?,
                action: crate::fleet_orders::decode_action(action, target)?,
            })
        }
        CommandState::Uncouple { ship_id } => Ok(SimulationCommand::Uncouple {
            ship: entity(ids, ship_id)?,
        }),
        CommandState::AcceptOrder { ship_id, order } => Ok(SimulationCommand::AcceptOrder {
            ship: entity(ids, ship_id)?,
            order: *order,
        }),
        CommandState::ReturnOrder { ship_id, order } => Ok(SimulationCommand::ReturnOrder {
            ship: entity(ids, ship_id)?,
            order: *order,
        }),
        CommandState::HandOutContainer { ship_id, container } => {
            Ok(SimulationCommand::HandOutContainer {
                ship: entity(ids, ship_id)?,
                container: *container,
            })
        }
        CommandState::ContainerTransfer {
            ship_id,
            container,
            resource_id,
            quantity,
            direction,
        } => Ok(SimulationCommand::ContainerTransfer {
            ship: entity(ids, ship_id)?,
            container: *container,
            class: cargo_class(resource_id)?,
            quantity: quantity.get(),
            direction: *direction,
        }),
        CommandState::MountModule {
            ship_id,
            definition_id,
            slot,
        } => {
            let ship = entity(ids, ship_id)?;
            let class = world
                .get::<ShipState>(ship)
                .ok_or_else(|| PersistenceError::MissingComponent("ShipState".to_string()))?
                .class;
            Ok(SimulationCommand::MountModule {
                ship,
                definition: module_definition(definition_id)?,
                slot: module_slot_from_ref(
                    class,
                    &slot.slot_id,
                    slot.slot_kind.as_str(),
                    slot.ordinal,
                )?,
            })
        }
        CommandState::UnmountModule { ship_id, module } => {
            let ship = entity(ids, ship_id)?;
            Ok(SimulationCommand::UnmountModule {
                ship,
                instance_id: ship_module_local(ids, ship, module)?,
            })
        }
        CommandState::SwapWeapon {
            ship_id,
            definition_id,
            slot,
        } => {
            let ship = entity(ids, ship_id)?;
            Ok(SimulationCommand::SwapWeapon {
                ship,
                hardpoint_index: restore_hardpoint_slot(world, ship, slot)?,
                definition: definition_id
                    .as_deref()
                    .map(module_definition)
                    .transpose()?,
            })
        }
        CommandState::SwapReactor {
            ship_id,
            definition_id,
            slot,
        } => {
            let ship = entity(ids, ship_id)?;
            let class = world
                .get::<ShipState>(ship)
                .ok_or_else(|| PersistenceError::MissingComponent("ShipState".to_string()))?
                .class;
            let ModuleSlot::Internal(internal_index) =
                module_slot_from_ref(class, &slot.slot_id, slot.slot_kind.as_str(), slot.ordinal)?
            else {
                return Err(PersistenceError::InvalidState(
                    "reactor command requires an internal slot".to_string(),
                ));
            };
            Ok(SimulationCommand::SwapReactor {
                ship,
                internal_index,
                definition: module_definition(definition_id)?,
            })
        }
        CommandState::SetTurretMode { ship_id, mode } => Ok(SimulationCommand::SetTurretMode {
            ship: entity(ids, ship_id)?,
            mode: TurretMode::from_id(mode)
                .ok_or_else(|| PersistenceError::UnknownContentId(mode.clone()))?,
        }),
        CommandState::SetModuleActive {
            ship_id,
            module,
            active,
        } => {
            let ship = entity(ids, ship_id)?;
            Ok(SimulationCommand::SetModuleActive {
                ship,
                instance_id: ship_module_local(ids, ship, module)?,
                active: *active,
            })
        }
        CommandState::AssignTarget {
            owner_id,
            slot,
            target,
        } => {
            let owner = entity(ids, owner_id)?;
            Ok(SimulationCommand::AssignTarget {
                owner,
                hardpoint_index: restore_hardpoint_slot(world, owner, slot)?,
                target: target.as_ref().map(|id| entity(ids, id)).transpose()?,
            })
        }
        CommandState::SetWeaponEnabled {
            ship_id,
            slot,
            enabled,
        } => {
            let ship = entity(ids, ship_id)?;
            Ok(SimulationCommand::SetWeaponEnabled {
                ship,
                hardpoint_index: restore_hardpoint_slot(world, ship, slot)?,
                enabled: *enabled,
            })
        }
        CommandState::SetWeaponTrigger {
            ship_id,
            slot,
            triggered,
        } => {
            let ship = entity(ids, ship_id)?;
            Ok(SimulationCommand::SetWeaponTrigger {
                ship,
                hardpoint_index: restore_hardpoint_slot(world, ship, slot)?,
                triggered: *triggered,
            })
        }
        CommandState::SetStationDefenseEnabled {
            station_id,
            enabled,
        } => Ok(SimulationCommand::SetStationDefenseEnabled {
            station: entity(ids, station_id)?,
            enabled: *enabled,
        }),
        CommandState::SetStationDefenseTrigger {
            station_id,
            triggered,
        } => Ok(SimulationCommand::SetStationDefenseTrigger {
            station: entity(ids, station_id)?,
            triggered: *triggered,
        }),
        CommandState::SetStationDefenseTarget { station_id, target } => {
            Ok(SimulationCommand::SetStationDefenseTarget {
                station: entity(ids, station_id)?,
                target: target.as_ref().map(|id| entity(ids, id)).transpose()?,
            })
        }
        CommandState::SetStationModuleActive {
            station_id,
            module,
            active,
        } => {
            let station = entity(ids, station_id)?;
            Ok(SimulationCommand::SetStationModuleActive {
                station,
                instance_id: station_module_local(ids, station, module)?,
                active: *active,
            })
        }
        CommandState::RequestRepair {
            station_id,
            ship_id,
            repair_module,
            target_module,
        } => {
            let station = entity(ids, station_id)?;
            let ship = entity(ids, ship_id)?;
            Ok(SimulationCommand::RequestRepair(RepairRequestCommand {
                station,
                ship,
                repair_module: repair_module
                    .as_ref()
                    .map(|module| station_module_local(ids, station, module))
                    .transpose()?,
                target_module: target_module
                    .as_ref()
                    .map(|module| ship_module_local(ids, ship, module))
                    .transpose()?,
            }))
        }
        CommandState::CancelRepair { station_id, module } => {
            let station = entity(ids, station_id)?;
            Ok(SimulationCommand::CancelRepair {
                station,
                instance_id: station_module_local(ids, station, module)?,
            })
        }
        CommandState::StartProduction {
            station_id,
            module,
            recipe_id,
        } => {
            let station = entity(ids, station_id)?;
            Ok(SimulationCommand::StartProduction(ProductionStartCommand {
                station,
                module_instance_id: station_module_local(ids, station, module)?,
                recipe: recipe_id.as_ref().map(|id| recipe(id)).transpose()?,
            }))
        }
        CommandState::SetProductionEnabled {
            station_id,
            module,
            enabled,
        } => {
            let station = entity(ids, station_id)?;
            Ok(SimulationCommand::SetProductionEnabled {
                station,
                instance_id: station_module_local(ids, station, module)?,
                enabled: *enabled,
            })
        }
    }
}

fn dock_slot(slot: u32) -> Result<u8> {
    u8::try_from(slot).map_err(|_| PersistenceError::InvalidState("command dock".to_string()))
}

fn entity(ids: &StableIdRegistry, stable_id: &str) -> Result<bevy_ecs::prelude::Entity> {
    ids.entity(stable_id)
        .ok_or_else(|| PersistenceError::MissingStableId(stable_id.to_string()))
}

fn ship_module_local(
    ids: &StableIdRegistry,
    ship: bevy_ecs::prelude::Entity,
    module: &ModuleRef,
) -> Result<u64> {
    let local_id = ids
        .ship_module_local(ship, &module.stable_id)
        .ok_or_else(|| PersistenceError::MissingStableId(module.stable_id.clone()))?;
    if local_id != module.local_id {
        return Err(PersistenceError::InvalidState(format!(
            "legacy module mapping differs for {}",
            module.stable_id
        )));
    }
    Ok(local_id)
}

fn station_module_local(
    ids: &StableIdRegistry,
    station: bevy_ecs::prelude::Entity,
    module: &ModuleRef,
) -> Result<u64> {
    let local_id = ids
        .station_module_local(station, &module.stable_id)
        .ok_or_else(|| PersistenceError::MissingStableId(module.stable_id.clone()))?;
    if local_id != module.local_id {
        return Err(PersistenceError::InvalidState(format!(
            "legacy module mapping differs for {}",
            module.stable_id
        )));
    }
    Ok(local_id)
}

fn restore_hardpoint_slot(
    world: &World,
    owner: bevy_ecs::prelude::Entity,
    slot: &SlotSnapshot,
) -> Result<usize> {
    if slot.slot_kind != SlotKind::Hardpoint {
        return Err(PersistenceError::InvalidState(
            "weapon command requires a hardpoint".to_string(),
        ));
    }
    if let Some(ship) = world.get::<ShipState>(owner) {
        let definition = ship
            .class
            .hardpoint_definitions
            .get(slot.ordinal)
            .ok_or_else(|| {
                PersistenceError::InvalidState("command hardpoint out of range".to_string())
            })?;
        if definition.id != slot.slot_id {
            return Err(PersistenceError::InvalidState(
                "command hardpoint ID/ordinal mismatch".to_string(),
            ));
        }
        return Ok(slot.ordinal);
    }
    if let Some(defense) = world.get::<StationDefense>(owner) {
        let definition = defense.definition.ok_or_else(|| {
            PersistenceError::InvalidState("station hardpoint is not addressable".to_string())
        })?;
        if defense.definition_index != slot.ordinal || definition.id != slot.slot_id {
            return Err(PersistenceError::InvalidState(
                "station command hardpoint mismatch".to_string(),
            ));
        }
        return Ok(slot.ordinal);
    }
    Err(PersistenceError::MissingComponent(
        "weapon owner".to_string(),
    ))
}

pub(crate) fn encode_command(command: &CommandState) -> Vec<u8> {
    let mut output = Vec::new();
    match command {
        CommandState::CargoTransfer {
            before_station,
            ship_id,
            station_id,
            resource_id,
            quantity,
            direction,
        } => {
            put_str(&mut output, "cargo_transfer");
            put_bool(&mut output, *before_station);
            put_str(&mut output, ship_id);
            put_str(&mut output, station_id);
            put_str(&mut output, resource_id);
            put_u32(&mut output, quantity.0);
            put_str(&mut output, direction_name(*direction));
        }
        CommandState::MountModule {
            ship_id,
            definition_id,
            slot,
        } => {
            put_str(&mut output, "mount_module");
            put_str(&mut output, ship_id);
            put_str(&mut output, definition_id);
            put_slot(&mut output, slot);
        }
        CommandState::SwapWeapon {
            ship_id,
            definition_id,
            slot,
        } => {
            put_str(&mut output, "swap_weapon");
            put_str(&mut output, ship_id);
            put_str(&mut output, definition_id.as_deref().unwrap_or(""));
            put_slot(&mut output, slot);
        }
        CommandState::SwapReactor {
            ship_id,
            definition_id,
            slot,
        } => {
            put_str(&mut output, "swap_reactor");
            put_str(&mut output, ship_id);
            put_str(&mut output, definition_id);
            put_slot(&mut output, slot);
        }
        CommandState::SetTurretMode { ship_id, mode } => {
            put_str(&mut output, "set_turret_mode");
            put_str(&mut output, ship_id);
            put_str(&mut output, mode);
        }
        CommandState::UnmountModule { ship_id, module } => {
            put_str(&mut output, "unmount_module");
            put_str(&mut output, ship_id);
            put_module(&mut output, module);
        }
        CommandState::SetModuleActive {
            ship_id,
            module,
            active,
        } => {
            put_str(&mut output, "set_module_active");
            put_str(&mut output, ship_id);
            put_module(&mut output, module);
            put_bool(&mut output, *active);
        }
        CommandState::AssignTarget {
            owner_id,
            slot,
            target,
        } => {
            put_str(&mut output, "assign_target");
            put_str(&mut output, owner_id);
            put_slot(&mut output, slot);
            put_optional_str(&mut output, target.as_deref());
        }
        CommandState::SetWeaponEnabled {
            ship_id,
            slot,
            enabled,
        } => {
            put_str(&mut output, "set_weapon_enabled");
            put_str(&mut output, ship_id);
            put_slot(&mut output, slot);
            put_bool(&mut output, *enabled);
        }
        CommandState::SetWeaponTrigger {
            ship_id,
            slot,
            triggered,
        } => {
            put_str(&mut output, "set_weapon_trigger");
            put_str(&mut output, ship_id);
            put_slot(&mut output, slot);
            put_bool(&mut output, *triggered);
        }
        CommandState::SetStationDefenseEnabled {
            station_id,
            enabled,
        } => {
            put_str(&mut output, "set_station_defense_enabled");
            put_str(&mut output, station_id);
            put_bool(&mut output, *enabled);
        }
        CommandState::SetStationDefenseTrigger {
            station_id,
            triggered,
        } => {
            put_str(&mut output, "set_station_defense_trigger");
            put_str(&mut output, station_id);
            put_bool(&mut output, *triggered);
        }
        CommandState::SetStationDefenseTarget { station_id, target } => {
            put_str(&mut output, "set_station_defense_target");
            put_str(&mut output, station_id);
            put_optional_str(&mut output, target.as_deref());
        }
        CommandState::SetStationModuleActive {
            station_id,
            module,
            active,
        } => {
            put_str(&mut output, "set_station_module_active");
            put_str(&mut output, station_id);
            put_module(&mut output, module);
            put_bool(&mut output, *active);
        }
        CommandState::RequestRepair {
            station_id,
            ship_id,
            repair_module,
            target_module,
        } => {
            put_str(&mut output, "request_repair");
            put_str(&mut output, station_id);
            put_str(&mut output, ship_id);
            put_optional_module(&mut output, repair_module.as_ref());
            put_optional_module(&mut output, target_module.as_ref());
        }
        CommandState::CancelRepair { station_id, module } => {
            put_str(&mut output, "cancel_repair");
            put_str(&mut output, station_id);
            put_module(&mut output, module);
        }
        CommandState::StartProduction {
            station_id,
            module,
            recipe_id,
        } => {
            put_str(&mut output, "start_production");
            put_str(&mut output, station_id);
            put_module(&mut output, module);
            put_optional_str(&mut output, recipe_id.as_deref());
        }
        CommandState::SetProductionEnabled {
            station_id,
            module,
            enabled,
        } => {
            put_str(&mut output, "set_production_enabled");
            put_str(&mut output, station_id);
            put_module(&mut output, module);
            put_bool(&mut output, *enabled);
        }
        CommandState::Couple {
            ship_id,
            partner_id,
        } => {
            put_str(&mut output, "couple");
            put_str(&mut output, ship_id);
            put_str(&mut output, partner_id);
        }
        CommandState::OrderBuild {
            ship_id,
            builder,
            product,
        } => {
            put_str(&mut output, "order_build");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *builder);
            put_str(&mut output, product);
        }
        CommandState::DeliverBuildMaterial {
            ship_id,
            builder,
            slot,
            from_stock,
        } => {
            put_str(&mut output, "deliver_build_material");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *builder);
            put_u32(&mut output, *slot);
            put_bool(&mut output, *from_stock);
        }
        CommandState::CancelBuild {
            ship_id,
            builder,
            slot,
        } => {
            put_str(&mut output, "cancel_build");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *builder);
            put_u32(&mut output, *slot);
        }
        CommandState::TakeOverShip {
            ship_id,
            builder,
            slot,
        } => {
            put_str(&mut output, "take_over_ship");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *builder);
            put_u32(&mut output, *slot);
        }
        CommandState::BoardShip {
            ship_id,
            partner_id,
        } => {
            put_str(&mut output, "board_ship");
            put_str(&mut output, ship_id);
            put_str(&mut output, partner_id);
        }
        CommandState::Fleet {
            ship_id,
            action,
            target_id,
        } => {
            put_str(&mut output, "fleet");
            put_str(&mut output, ship_id);
            put_str(&mut output, action);
            put_optional_str(&mut output, target_id.as_deref());
        }
        CommandState::Uncouple { ship_id } => {
            put_str(&mut output, "uncouple");
            put_str(&mut output, ship_id);
        }
        CommandState::AcceptOrder { ship_id, order } => {
            put_str(&mut output, "accept_order");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *order);
        }
        CommandState::ReturnOrder { ship_id, order } => {
            put_str(&mut output, "return_order");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *order);
        }
        CommandState::HandOutContainer { ship_id, container } => {
            put_str(&mut output, "hand_out_container");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *container);
        }
        CommandState::ContainerTransfer {
            ship_id,
            container,
            resource_id,
            quantity,
            direction,
        } => {
            put_str(&mut output, "container_transfer");
            put_str(&mut output, ship_id);
            put_u32(&mut output, *container);
            put_str(&mut output, resource_id);
            put_u32(&mut output, quantity.0);
            put_str(&mut output, direction_name(*direction));
        }
    }
    output
}

fn direction_name(direction: CargoTransferDirection) -> &'static str {
    match direction {
        CargoTransferDirection::Load => "load",
        CargoTransferDirection::Unload => "unload",
    }
}

pub(crate) fn parse_direction(value: &str) -> Result<CargoTransferDirection> {
    match value {
        "load" => Ok(CargoTransferDirection::Load),
        "unload" => Ok(CargoTransferDirection::Unload),
        other => Err(PersistenceError::InvalidState(format!(
            "unknown cargo direction {other}"
        ))),
    }
}

fn put_str(output: &mut Vec<u8>, value: &str) {
    output.extend_from_slice(&(value.len() as u64).to_be_bytes());
    output.extend_from_slice(value.as_bytes());
}

fn put_optional_str(output: &mut Vec<u8>, value: Option<&str>) {
    put_bool(output, value.is_some());
    if let Some(value) = value {
        put_str(output, value);
    }
}

fn put_bool(output: &mut Vec<u8>, value: bool) {
    output.push(u8::from(value));
}

fn put_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_be_bytes());
}

fn put_module(output: &mut Vec<u8>, module: &ModuleRef) {
    put_str(output, &module.stable_id);
}

fn put_optional_module(output: &mut Vec<u8>, module: Option<&ModuleRef>) {
    put_bool(output, module.is_some());
    if let Some(module) = module {
        put_module(output, module);
    }
}

fn put_slot(output: &mut Vec<u8>, slot: &SlotSnapshot) {
    put_str(output, &slot.slot_id);
    put_str(output, slot.slot_kind.as_str());
}
