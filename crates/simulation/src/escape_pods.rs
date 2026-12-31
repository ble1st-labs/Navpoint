//! Deterministic escape-pod ejection for the playable prototype.
//!
//! The sector keeps the original entity as an inert reference so existing
//! `TestSector`/`SectorRegistry` handles remain valid.  Once ejected, that
//! entity is only an uncommandable escape pod: its hull and weapons are
//! disabled and its waypoint behavior is replaced by a fixed upward drift.

use std::collections::VecDeque;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::hardpoints::StationDefense;
use crate::modules::ModuleInventory;
use crate::state::ShipState;
use crate::{
    Activity, DockedTo, Heading, NpcShip, PlayerShip, Position, SimulationConfig, SimulationEvent,
    SimulationEvents, Velocity, clamp_motion, set_motion,
};

pub const ESCAPE_POD_SPEED: f32 = 6.0;
/// Fixed steps a pod drifts before it holds position (10 s at 60 Hz).
pub const ESCAPE_POD_DRIFT_TICKS: u32 = 600;

/// Final drift steps during which counter thrust brakes the pod (3 s).
pub const ESCAPE_POD_BRAKE_TICKS: u32 = 180;

/// Remaining drift of an ejected pod.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapePodDrift {
    pub remaining_ticks: u32,
}

/// Marks a ship entity whose hull has been replaced by its escape pod.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapePodEjected;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscapePodError {
    NotNpc,
    AlreadyEjected,
    InvalidState,
    CommandsDisabled,
}

/// One-shot input requests.  They are deliberately executed only by the public
/// fixed-step boundary, never directly by keyboard or UI observers.
#[derive(Resource, Debug, Default)]
pub struct EscapePodRequestQueue {
    requests: VecDeque<Entity>,
}

impl EscapePodRequestQueue {
    pub fn len(&self) -> usize {
        self.requests.len()
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    pub fn clear(&mut self) {
        self.requests.clear();
    }
}

pub fn queue_escape_pod_ejection(world: &mut World, ship: Entity) {
    world.init_resource::<EscapePodRequestQueue>();
    world
        .resource_mut::<EscapePodRequestQueue>()
        .requests
        .push_back(ship);
}

pub(crate) fn eject_escape_pod(world: &mut World, ship: Entity) -> Result<(), EscapePodError> {
    // Requests stay NPC-only; the player leaves the ship only on destruction.
    if world.get::<EscapePodEjected>(ship).is_none()
        && (world.get::<PlayerShip>(ship).is_some() || world.get::<NpcShip>(ship).is_none())
    {
        return Err(EscapePodError::NotNpc);
    }
    abandon_ship(world, ship)
}

/// Turn a player or NPC ship into its drifting escape pod.
pub(crate) fn abandon_ship(world: &mut World, ship: Entity) -> Result<(), EscapePodError> {
    if world.get::<EscapePodEjected>(ship).is_some() {
        return Err(EscapePodError::AlreadyEjected);
    }
    if world.get::<PlayerShip>(ship).is_none() && world.get::<NpcShip>(ship).is_none() {
        return Err(EscapePodError::NotNpc);
    }
    if world.get::<Position>(ship).is_none()
        || world.get::<Velocity>(ship).is_none()
        || world.get::<Heading>(ship).is_none()
    {
        return Err(EscapePodError::InvalidState);
    }

    if let Some(mut state) = world.get_mut::<ShipState>(ship) {
        state.hull = 0.0;
    }
    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(ship) {
        for module in &mut inventory.modules {
            module.active = false;
        }
        for hardpoint in &mut inventory.hardpoints {
            hardpoint.enabled = false;
            hardpoint.triggered = false;
            hardpoint.target = None;
            hardpoint.auto_target = None;
            hardpoint.charge = 0.0;
        }
    }
    if let Some(mut input) = world.get_mut::<crate::ShipControlInput>(ship) {
        *input = crate::ShipControlInput::default();
    }
    world.entity_mut(ship).remove::<(
        DockedTo,
        crate::SustainedBeams,
        crate::CombatEffects,
        crate::Attackers,
    )>();
    if let Some(mut activity) = world.get_mut::<Activity>(ship) {
        *activity = Activity::Inactive;
    }
    world.entity_mut(ship).insert((
        EscapePodEjected,
        EscapePodDrift {
            remaining_ticks: ESCAPE_POD_DRIFT_TICKS,
        },
        Velocity(Vec3::Y * ESCAPE_POD_SPEED),
    ));
    clear_target_references(world, ship);
    Ok(())
}

/// Remove every existing weapon reference in the same simulation transaction.
/// New references are rejected by the central command barrier on the same tick.
pub(crate) fn clear_target_references(world: &mut World, target: Entity) {
    let mut inventories = world.query::<&mut ModuleInventory>();
    for mut inventory in inventories.iter_mut(world) {
        for hardpoint in &mut inventory.hardpoints {
            if hardpoint.target == Some(target) {
                hardpoint.target = None;
            }
            if hardpoint.auto_target == Some(target) {
                hardpoint.auto_target = None;
            }
        }
        for stowed in &mut inventory.stowed_modules {
            if let Some(hardpoint) = &mut stowed.hardpoint
                && hardpoint.target == Some(target)
            {
                hardpoint.target = None;
            }
        }
    }
    let mut defenses = world.query::<&mut StationDefense>();
    for mut defense in defenses.iter_mut(world) {
        if defense.target == Some(target) {
            defense.target = None;
        }
    }
}

pub(crate) fn process_escape_pod_requests(world: &mut World) {
    world.init_resource::<EscapePodRequestQueue>();
    world.init_resource::<SimulationEvents>();
    let requests = {
        let mut queue = world.resource_mut::<EscapePodRequestQueue>();
        std::mem::take(&mut queue.requests)
    };
    for ship in requests {
        let event = match eject_escape_pod(world, ship) {
            Ok(()) => SimulationEvent::EscapePodEjected { ship },
            Err(error) => SimulationEvent::EscapePodEjectionFailed { ship, error },
        };
        world.resource_mut::<SimulationEvents>().items.push(event);
    }
}

pub(crate) fn update_escape_pods(
    world: &mut World,
    config: SimulationConfig,
    bounds: Vec3,
    npcs: &[Entity],
) {
    for entity in npcs.iter().copied() {
        if world.get::<EscapePodEjected>(entity).is_none() {
            continue;
        }
        let Some(current_position) = world.get::<Position>(entity).map(|position| position.0)
        else {
            continue;
        };
        let Some(current_velocity) = world.get::<Velocity>(entity).map(|velocity| velocity.0)
        else {
            continue;
        };
        let current_velocity = match world.get_mut::<EscapePodDrift>(entity) {
            Some(drift) if drift.remaining_ticks == 0 => Vec3::ZERO,
            Some(mut drift) => {
                drift.remaining_ticks -= 1;
                if drift.remaining_ticks < ESCAPE_POD_BRAKE_TICKS {
                    Vec3::Y
                        * ESCAPE_POD_SPEED
                        * (drift.remaining_ticks as f32 / ESCAPE_POD_BRAKE_TICKS as f32)
                } else {
                    current_velocity
                }
            }
            None => current_velocity,
        };
        let next_position = current_position + current_velocity * config.fixed_delta_seconds;
        let (next_position, next_velocity) = clamp_motion(next_position, current_velocity, bounds);
        set_motion(world, entity, next_position, next_velocity);
    }
}

/// Central command barrier for every command that involves an ejected entity,
/// including assigning it as another weapon's target.
pub(crate) fn command_involves_ejected(world: &World, command: crate::SimulationCommand) -> bool {
    let mut ejected = false;
    let mut check = |entity: Entity| {
        ejected |= world.get::<EscapePodEjected>(entity).is_some();
    };
    match command {
        crate::SimulationCommand::CargoTransfer(command)
        | crate::SimulationCommand::CargoTransferBeforeStation(command) => {
            check(command.ship);
            check(command.station);
        }
        crate::SimulationCommand::MountModule { ship, .. }
        | crate::SimulationCommand::UnmountModule { ship, .. }
        | crate::SimulationCommand::SwapWeapon { ship, .. }
        | crate::SimulationCommand::SwapReactor { ship, .. }
        | crate::SimulationCommand::SetTurretMode { ship, .. }
        | crate::SimulationCommand::SetModuleActive { ship, .. }
        | crate::SimulationCommand::SetWeaponEnabled { ship, .. }
        | crate::SimulationCommand::SetWeaponTrigger { ship, .. }
        | crate::SimulationCommand::HandOutContainer { ship, .. }
        | crate::SimulationCommand::ContainerTransfer { ship, .. }
        | crate::SimulationCommand::OrderBuild { ship, .. }
        | crate::SimulationCommand::DeliverBuildMaterial { ship, .. }
        | crate::SimulationCommand::CancelBuild { ship, .. }
        | crate::SimulationCommand::TakeOverShip { ship, .. }
        | crate::SimulationCommand::AcceptOrder { ship, .. }
        | crate::SimulationCommand::ReturnOrder { ship, .. } => check(ship),
        crate::SimulationCommand::BoardShip { ship, partner } => {
            check(ship);
            check(partner);
        }
        crate::SimulationCommand::AssignTarget { owner, target, .. } => {
            check(owner);
            if let Some(target) = target {
                check(target);
            }
        }
        crate::SimulationCommand::SetStationDefenseEnabled { station, .. }
        | crate::SimulationCommand::SetStationDefenseTrigger { station, .. }
        | crate::SimulationCommand::SetStationModuleActive { station, .. }
        | crate::SimulationCommand::CancelRepair { station, .. } => check(station),
        crate::SimulationCommand::StartProduction(command) => check(command.station),
        crate::SimulationCommand::SetStationDefenseTarget { station, target } => {
            check(station);
            if let Some(target) = target {
                check(target);
            }
        }
        crate::SimulationCommand::RequestRepair(command) => {
            check(command.station);
            check(command.ship);
        }
        crate::SimulationCommand::SetProductionEnabled { station, .. } => check(station),
        crate::SimulationCommand::Couple { ship, partner } => {
            check(ship);
            check(partner);
        }
        crate::SimulationCommand::Uncouple { ship } => check(ship),
        crate::SimulationCommand::Fleet { ship, action } => {
            check(ship);
            if let crate::FleetAction::Order { order, .. } = action
                && let Some(crate::TargetRequest::Ship(target)) = order.target()
            {
                check(target);
            }
        }
    }
    ejected
}
