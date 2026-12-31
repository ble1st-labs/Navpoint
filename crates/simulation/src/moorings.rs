//! The ships of the player which lie in space, and the change to another ship
//! (`docs/station-design.md` §11.9).
//!
//! The player takes over a finished ship of a builder, or boards a ship of its
//! own to which it is coupled.  The ship it leaves stays where it is and is
//! [`Moored`]: a complete ship without a pilot.  It flies with its sector: in
//! every other sector it is [`Disabled`], so that no system sees it.

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::construction::{BuildPhase, Construction, ConstructionError, builder_for};
use crate::definitions::{ShipClassId, ship_class_by_id};
use crate::docking::{DockKind, DockPhase, Docks, MAX_DOORS};
use crate::freight::{FreightLink, containers_of};
use crate::{
    Activity, Attackers, Coupling, CouplingPhase, DockedTo, EscapePodEjected, Grievances, Heading,
    ModuleInventory, PlayerShip, Position, SalvagePod, ShipControlInput, SimulationEvent,
    SimulationEvents, StationTurrets, TestSector, ThrusterState, TurretMode, Velocity,
    initialize_ship_runtime, recompute_ship_derived, register_ship_entity, set_turret_mode,
    spawn_salvage_pod, turret_mode,
};

/// A ship of the player without a pilot, lying in `sector`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moored {
    pub sector: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipChangeError {
    /// Not the ship the player flies.
    NotFlown,
    /// Docked, coupled, on a guided way or without its hull.
    NotFree,
    /// The builder is missing or out of reach.
    Builder(ConstructionError),
    /// No finished ship in this place.
    NothingFinished,
    /// The beams are still moving the ship.
    Moving,
    /// No mated coupling with this ship.
    NotCoupled,
    /// The partner is not a ship of the player.
    NotOwn,
}

/// Whether the flown ship may be left where it is.
fn free(world: &World, ship: Entity) -> bool {
    world.get::<DockedTo>(ship).is_none()
        && world.get::<Coupling>(ship).is_none()
        && world.get::<EscapePodEjected>(ship).is_none()
        && !world.get::<SalvagePod>(ship).is_some_and(|pod| pod.recall)
        && world
            .get::<Docks>(ship)
            .is_none_or(|docks| docks.active().is_none())
}

fn flown(world: &World, ship: Entity) -> Result<u32, ShipChangeError> {
    world
        .get_resource::<TestSector>()
        .filter(|sector| sector.player == ship)
        .map(|sector| sector.id)
        .ok_or(ShipChangeError::NotFlown)
}

/// Fly the finished ship in place `slot` of the builder next to `ship`
/// ([`crate::BuildSite::slot`]).  Returns the new ship.
pub fn take_over(
    world: &mut World,
    ship: Entity,
    builder: DockKind,
    slot: u8,
) -> Result<Entity, ShipChangeError> {
    flown(world, ship)?;
    if !free(world, ship) {
        return Err(ShipChangeError::NotFree);
    }
    let (sector, station) = builder_for(world, ship, builder).map_err(ShipChangeError::Builder)?;
    let construction = world.get_resource_or_init::<Construction>();
    let index = construction
        .find(builder, sector, station.position, slot)
        .ok_or(ShipChangeError::NothingFinished)?;
    let site = construction.sites[index];
    if matches!(site.phase, BuildPhase::Towing { .. }) {
        return Err(ShipChangeError::Moving);
    }
    let class: ShipClassId = site
        .finished_ship()
        .ok_or(ShipChangeError::NothingFinished)?;
    // A ship from the deck bay of a building ship comes out above the deck.
    let at = match site.dock() {
        Some(dock) if builder.is_ship() => station.world(dock.exit),
        _ => site.model_origin(),
    };
    world.resource_mut::<Construction>().sites.remove(index);
    let new = world
        .spawn((
            Position(at),
            Velocity(Vec3::ZERO),
            Heading::new(site.yaw, 0.0),
            Activity::Active,
        ))
        .id();
    initialize_ship_runtime(world, new, ship_class_by_id(class));
    if class == ShipClassId::Scout {
        spawn_salvage_pod(world, new, at + Vec3::new(24.0, -2.0, 0.0));
    }
    change_ship(world, ship, new, sector);
    Ok(new)
}

/// Fly `partner`, a moored ship to which `ship` is coupled.  The two stay
/// coupled.
pub fn board(world: &mut World, ship: Entity, partner: Entity) -> Result<(), ShipChangeError> {
    let sector = flown(world, ship)?;
    if !coupled(world, ship, partner) {
        return Err(ShipChangeError::NotCoupled);
    }
    if world.get::<Moored>(partner).is_none() {
        return Err(ShipChangeError::NotOwn);
    }
    if world.get::<EscapePodEjected>(ship).is_some()
        || world.get::<EscapePodEjected>(partner).is_some()
    {
        return Err(ShipChangeError::NotFree);
    }
    change_ship(world, ship, partner, sector);
    Ok(())
}

/// Whether `ship` and `partner` are mated: one of the two flew there and
/// reports the coupling, the other holds still.
fn coupled(world: &World, ship: Entity, partner: Entity) -> bool {
    let (Some(own), Some(other)) = (world.get::<Coupling>(ship), world.get::<Coupling>(partner))
    else {
        return false;
    };
    own.partner == partner
        && other.partner == ship
        // Not across sectors.
        && world.get::<Disabled>(partner).is_none()
        && [own.phase, other.phase].contains(&CouplingPhase::Coupled)
}

/// The moored ship which the flown `ship` could board now.
pub fn boardable(world: &World, ship: Entity) -> Option<Entity> {
    let partner = world.get::<Coupling>(ship)?.partner;
    (world.get::<Moored>(partner).is_some() && coupled(world, ship, partner)).then_some(partner)
}

/// The player leaves `old` and flies `new`.  `old` stays moored in `sector`.
fn change_ship(world: &mut World, old: Entity, new: Entity, sector: u32) {
    // The docks a pilot knows go with the pilot.
    if let Some(mut docks) = world.entity_mut(old).take::<Docks>() {
        for site in &mut docks.sites {
            site.phase = DockPhase::Free;
            site.doors = [0.0; MAX_DOORS];
            site.reach = 0.0;
            site.speed = 0.0;
        }
        world.entity_mut(new).insert(docks);
    }

    // The ship left behind lies still and does not fight.
    for (entity, mut container) in containers_of(world, old) {
        if container.link == FreightLink::Fetching(old) {
            container.link = FreightLink::Free;
            world.entity_mut(entity).insert(container);
        }
    }
    crate::terminal::cancel_hand_out(world, old);
    if let Some(mut pod) = world.get_mut::<SalvagePod>(old) {
        pod.recall = false;
    }
    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(old) {
        for hardpoint in &mut inventory.hardpoints {
            hardpoint.triggered = false;
            hardpoint.target = None;
        }
    }
    // The pilot's choice for the turrets moves over with them.
    let mode = turret_mode(world, old);
    set_turret_mode(world, old, TurretMode::Off);
    let mut old_ship = world.entity_mut(old);
    old_ship.remove::<(PlayerShip, ShipControlInput, Attackers)>();
    old_ship.insert(Moored { sector });
    if let Some(mut velocity) = world.get_mut::<Velocity>(old) {
        velocity.0 = Vec3::ZERO;
    }
    if let Some(mut thrusters) = world.get_mut::<ThrusterState>(old) {
        *thrusters = ThrusterState::default();
    }

    let mut new_ship = world.entity_mut(new);
    new_ship.remove::<(Moored, ShipControlInput)>();
    new_ship.insert((PlayerShip, Activity::Active));
    world.resource_mut::<TestSector>().player = new;
    set_turret_mode(world, new, mode);
    register_ship_entity(world, old);
    register_ship_entity(world, new);

    // A station's grudge follows the pilot, not the empty hull.
    let mut stations = world.query::<&mut Grievances>();
    for mut grievances in stations.iter_mut(world) {
        for grievance in grievances.0.iter_mut().filter(|g| g.ship == old) {
            grievance.ship = new;
        }
    }
    let mut stations = world.query::<&mut StationTurrets>();
    for mut turrets in stations.iter_mut(world) {
        for turret in &mut turrets.0 {
            if turret.target == Some(old) {
                turret.target = None;
            }
        }
    }
    let mut inventories = world.query::<&mut ModuleInventory>();
    for mut inventory in inventories.iter_mut(world) {
        for hardpoint in &mut inventory.hardpoints {
            if hardpoint.target == Some(old) {
                hardpoint.target = None;
            }
        }
    }
    recompute_ship_derived(world, old);
    recompute_ship_derived(world, new);
    if let Some(mut events) = world.get_resource_mut::<SimulationEvents>() {
        events
            .items
            .push(SimulationEvent::ShipChanged { from: old, to: new });
    }
}

/// Show the moored ships and freighters of `sector` to the simulation and hide
/// all others, with everything attached to them.
pub fn sync_moorings(world: &mut World, sector: u32) {
    let mut ships = world.query::<(Entity, &Moored, Has<Disabled>)>();
    let mut changed = ships
        .iter(world)
        .filter(|(_, moored, hidden)| (moored.sector != sector) != *hidden)
        .map(|(entity, moored, _)| (entity, moored.sector != sector))
        .collect::<Vec<_>>();
    let mut freighters = world.query::<(Entity, &crate::Freighter, Has<Disabled>)>();
    changed.extend(
        freighters
            .iter(world)
            .filter(|(_, freighter, hidden)| (freighter.sector != sector) != *hidden)
            .map(|(entity, freighter, _)| (entity, freighter.sector != sector)),
    );
    for (ship, hide) in changed {
        let mut entity = world.entity_mut(ship);
        if hide {
            entity.insert_recursive::<Children>(Disabled);
        } else {
            entity.remove_recursive::<Children, Disabled>();
        }
    }
}

/// Where the containers clamped to `ship` are: with a moored ship in its
/// sector, otherwise in `current`.
pub(crate) fn sector_of(world: &World, ship: Entity, current: u32) -> u32 {
    world
        .get::<crate::Freighter>(ship)
        .map(|freighter| freighter.sector)
        .or_else(|| world.get::<Moored>(ship).map(|moored| moored.sector))
        .unwrap_or(current)
}
