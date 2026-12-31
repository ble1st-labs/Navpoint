//! The orders the player carries (`docs/orders.md` §7).
//!
//! The player takes a ready order at the terminal of its sender or receiver.
//! It stays reserved for [`PLAYER_ORDER_SECONDS`].  Once the flown ship lies
//! in the catch field of the sender with a place for a large container, the
//! station fills one and hands it out.  The goods are booked when that
//! container stands in a cell of the receiver.
//!
//! All that is kept is the order itself ([`Carrier::Player`] and its
//! container); this runs once a second after the order board.

use bevy_ecs::prelude::*;

use crate::cargo::CargoStack;
use crate::containers::tractor_reach;
use crate::docking::{DockKind, Docks};
use crate::economy::good_class;
use crate::freight::{FreightContainer, FreightLink, FreightSize, freight_rig, place_free};
use crate::haulers::{add_spare, spare_slot, spares};
use crate::industry::{Industry, economy_sites};
use crate::installation::{StationFrame, stations_in};
use crate::orders::{Carrier, Order, OrderBook, OrderState, order_rank};
use crate::terminal::{
    TerminalStocks, delivery_point, inside, start_hand_out, stored_centre, terminal_for,
    terminal_zone,
};
use crate::{
    DockedTo, EscapePodEjected, Position, SectorStore, ShipState, SimulationEvent,
    SimulationEvents, TestSector,
};

/// An accepted order stays reserved this long; then it goes back to the board.
pub const PLAYER_ORDER_SECONDS: u64 = 600;
/// Freighters leave a ready order on the board until this long after it was
/// placed, so that the player finds something to take.  Urgent orders they take
/// at once.
pub const BOARD_SECONDS: u64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    UnknownOrder,
    /// Only the flown ship takes orders.
    NotFlown,
    /// Neither the terminal of the sender nor that of the receiver is at hand.
    NotAtStation,
    /// Somebody has it, or the sender lacks the goods.
    NotReady,
    /// The player does not hold this order.
    NotAccepted,
}

/// Why the station does not hand out the container of an accepted order yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickUp {
    /// The ship is not in the catch field of the sender.
    Away,
    /// A docked ship cannot take containers.
    Docked,
    /// No place on the ship is free for a large container.
    NoRoom,
    /// The beams of the ship do not reach the cell.
    TooFar,
    /// No empty container and no cell to set one out.
    NoContainer,
    BeamsBusy,
    /// It comes within a second.
    Coming,
}

/// Whether freighters leave `order` on the board for the player.
pub fn kept_on_board(world: &World, order: &Order) -> bool {
    world
        .get_resource::<Industry>()
        .is_some_and(|industry| industry.second < order.created + BOARD_SECONDS)
        && !order_rank(world, order).urgent
}

/// The flown ship.
fn flown(world: &World) -> Option<(Entity, u32)> {
    world
        .get_resource::<TestSector>()
        .map(|sector| (sector.player, sector.id))
}

/// Take `order` for the player, at the terminal of one of its two ends.
pub fn accept_order(world: &mut World, ship: Entity, id: u32) -> Result<(), OrderError> {
    let (player, here) = flown(world).ok_or(OrderError::NotFlown)?;
    if ship != player {
        return Err(OrderError::NotFlown);
    }
    let order = world
        .get_resource::<OrderBook>()
        .and_then(|book| book.get(id))
        .cloned()
        .ok_or(OrderError::UnknownOrder)?;
    let station = terminal_for(world, ship).ok_or(OrderError::NotAtStation)?;
    if order.sector != here || (station.kind != order.from && station.kind != order.to) {
        return Err(OrderError::NotAtStation);
    }
    if order.state != OrderState::Ready {
        return Err(OrderError::NotReady);
    }
    let until = world.get_resource::<Industry>().map_or(0, |i| i.second) + PLAYER_ORDER_SECONDS;
    if let Some(order) = world.resource_mut::<OrderBook>().get_mut(id) {
        order.state = OrderState::Assigned(Carrier::Player { until });
    }
    Ok(())
}

/// Give an order of the player up.  Before loading it goes back to the board,
/// and so it does while its container has not left the sender.  After that it
/// lapses: the goods stay in the container, and the receiver orders anew.
pub fn return_order(world: &mut World, ship: Entity, id: u32) -> Result<(), OrderError> {
    if flown(world).is_none_or(|(player, _)| player != ship) {
        return Err(OrderError::NotFlown);
    }
    let order = world
        .get_resource::<OrderBook>()
        .and_then(|book| book.get(id))
        .cloned()
        .ok_or(OrderError::UnknownOrder)?;
    match order.state {
        OrderState::Assigned(Carrier::Player { .. }) => set_ready(world, id),
        OrderState::Underway(Carrier::Player { .. }) => {
            let held = order.container.and_then(|c| container_by_id(world, c));
            let at_sender = held
                .as_ref()
                .is_some_and(|(_, container)| stands_at(world, &order, container, order.from));
            match held {
                Some((entity, mut container)) if at_sender => {
                    // Back into its cell, the goods back into the reservation.
                    container.link = match container.link {
                        FreightLink::HandingOut { slot, .. } => FreightLink::Stowing(slot),
                        FreightLink::Offered => FreightLink::Free,
                        other => other,
                    };
                    take_back(world, &order, entity, container);
                }
                _ => {
                    world.resource_mut::<OrderBook>().remove(id);
                }
            }
        }
        _ => return Err(OrderError::NotAccepted),
    }
    Ok(())
}

fn set_ready(world: &mut World, id: u32) {
    if let Some(order) = world.resource_mut::<OrderBook>().get_mut(id) {
        order.state = OrderState::Ready;
        order.container = None;
    }
}

/// Whether `container` is still with the terminal of `kind`.
fn stands_at(
    world: &mut World,
    order: &Order,
    container: &FreightContainer,
    kind: DockKind,
) -> bool {
    if container.sector != order.sector {
        return false;
    }
    if let Some(slot) = container.link.slot() {
        return slot.station == kind;
    }
    container.link == FreightLink::Offered
        && station_in(world, order.sector, kind).is_some_and(|station| {
            station.kind.spec().terminal.is_some_and(|terminal| {
                inside(
                    &terminal_zone(&terminal),
                    station.local(container.unit.position),
                )
            })
        })
}

/// Move the goods of `order` out of `container` and return how many whole
/// units there were.
fn empty_out(order: &Order, container: &mut FreightContainer) -> u32 {
    let units = goods_in(order, container);
    let Some(class) = good_class(order.good) else {
        return 0;
    };
    let mut left = units as f32;
    for stack in &mut container.unit.cargo {
        if stack.class.id == class.id {
            let part = stack.quantity.min(left);
            stack.quantity -= part;
            left -= part;
        }
    }
    container.unit.cargo.retain(|stack| stack.quantity > 0.0);
    units
}

/// Whole units of the good of `order` in `container`.
fn goods_in(order: &Order, container: &FreightContainer) -> u32 {
    let Some(class) = good_class(order.good) else {
        return 0;
    };
    container
        .unit
        .cargo
        .iter()
        .filter(|stack| stack.class.id == class.id)
        .map(|stack| stack.quantity)
        .sum::<f32>()
        .floor() as u32
}

/// The goods of a loaded order go back into its reservation at the sender.
fn take_back(world: &mut World, order: &Order, entity: Entity, mut container: FreightContainer) {
    let units = empty_out(order, &mut container);
    world.entity_mut(entity).insert(container);
    if units == 0 {
        world.resource_mut::<OrderBook>().remove(order.id);
        return;
    }
    if let Some(open) = world.resource_mut::<OrderBook>().get_mut(order.id) {
        open.amount = units;
    }
    set_ready(world, order.id);
}

fn container_by_id(world: &mut World, id: u32) -> Option<(Entity, FreightContainer)> {
    world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .find(|(_, container)| container.id == id)
        .map(|(entity, container)| (entity, container.clone()))
}

/// Whether a ship of a stored sector carries the container.
fn stored_away(world: &World, id: u32) -> bool {
    world.get_resource::<SectorStore>().is_some_and(|store| {
        store
            .sectors
            .values()
            .flat_map(|sector| &sector.npcs)
            .flat_map(|npc| &npc.containers)
            .any(|container| container.id == id)
    })
}

fn station_in(world: &mut World, sector: u32, kind: DockKind) -> Option<StationFrame> {
    stations_in(world, sector)
        .into_iter()
        .find(|station| station.kind == kind)
}

/// Whether `ship` could take the container of `order` from its sender now.
pub fn pick_up_state(world: &mut World, ship: Entity, order: &Order) -> PickUp {
    let Some((_, here)) = flown(world) else {
        return PickUp::Away;
    };
    let station = station_in(world, order.sector, order.from).filter(|_| order.sector == here);
    let (Some(station), Some(position), Some(class)) = (
        station,
        world.get::<Position>(ship).map(|p| p.0),
        world.get::<ShipState>(ship).map(|state| state.class.id),
    ) else {
        return PickUp::Away;
    };
    let Some(terminal) = station.kind.spec().terminal else {
        return PickUp::Away;
    };
    if world.get::<DockedTo>(ship).is_some()
        || world.get::<Docks>(ship).is_some_and(Docks::in_berth)
    {
        // A berth of this station or a dock elsewhere.
        return PickUp::Docked;
    }
    if !inside(&terminal_zone(&terminal), station.local(position)) {
        return PickUp::Away;
    }
    let size = FreightSize::Large;
    if !place_free(world, ship, size) {
        return PickUp::NoRoom;
    }
    let slot = spares(world, order.sector, &station, position)
        .first()
        .and_then(|(_, container)| container.link.slot())
        .or_else(|| spare_slot(world, order.sector, &station));
    let Some(home) = slot.and_then(|slot| stored_centre(&terminal, slot, size)) else {
        return PickUp::NoContainer;
    };
    let at = station.world(delivery_point(&terminal, home));
    if position.distance(at) > tractor_reach(freight_rig(class, size)) {
        return PickUp::TooFar;
    }
    let busy = crate::terminal::terminal_containers(world, &station)
        .iter()
        .filter(|(_, c)| {
            matches!(
                c.link,
                FreightLink::Stowing(_) | FreightLink::HandingOut { .. }
            )
        })
        .count();
    if busy >= terminal.emitters {
        return PickUp::BeamsBusy;
    }
    PickUp::Coming
}

/// The sender fills a container and hands it out to `ship`.
fn load(world: &mut World, ship: Entity, order: &Order, until: u64) {
    if pick_up_state(world, ship, order) != PickUp::Coming {
        return;
    }
    let (Some(station), Some(class), Some(position)) = (
        station_in(world, order.sector, order.from),
        good_class(order.good),
        world.get::<Position>(ship).map(|p| p.0),
    ) else {
        return;
    };
    let id = spares(world, order.sector, &station, position)
        .first()
        .map(|(_, container)| container.id)
        .or_else(|| add_spare(world, order.sector, &station));
    let Some(id) = id else {
        return;
    };
    if start_hand_out(world, ship, id, Some(ship)).is_err() {
        return;
    }
    let Some((entity, mut container)) = container_by_id(world, id) else {
        return;
    };
    container.unit.cargo = vec![CargoStack::new(class, order.amount as f32)];
    world.entity_mut(entity).insert(container);
    if let Some(open) = world.resource_mut::<OrderBook>().get_mut(order.id) {
        open.state = OrderState::Underway(Carrier::Player { until });
        open.container = Some(id);
    }
}

/// A loaded order: book it where its container stands.
fn deliver(world: &mut World, ship: Entity, order: &mut Order) {
    let Some(carried) = order.container else {
        world.resource_mut::<OrderBook>().remove(order.id);
        return;
    };
    let Some((entity, mut container)) = container_by_id(world, carried) else {
        // Destroyed, or taken away with a ship of a stored sector.
        if !stored_away(world, carried) {
            world.resource_mut::<OrderBook>().remove(order.id);
        }
        return;
    };
    // Emptied by somebody: nothing is left to deliver.
    if goods_in(order, &container) == 0 {
        world.resource_mut::<OrderBook>().remove(order.id);
        return;
    }
    // A destroyed receiver: the goods go back to the sender.
    let stands = |sites: &[(u32, DockKind)], kind| sites.contains(&(order.sector, kind));
    let sites = economy_sites(world);
    if !stands(&sites, order.to) {
        if !stands(&sites, order.from) {
            world.resource_mut::<OrderBook>().remove(order.id);
            return;
        }
        order.to = order.from;
        if let Some(open) = world.resource_mut::<OrderBook>().get_mut(order.id) {
            open.to = order.from;
        }
    }
    let stored = matches!(container.link, FreightLink::Stored(_));
    if stored && stands_at(world, order, &container, order.to) {
        let units = empty_out(order, &mut container);
        world.entity_mut(entity).insert(container);
        if let Some(class) = good_class(order.good) {
            world.get_resource_or_init::<TerminalStocks>().put(
                order.sector,
                order.to,
                class,
                units,
            );
        }
        world.resource_mut::<OrderBook>().remove(order.id);
        if let Some(mut events) = world.get_resource_mut::<SimulationEvents>() {
            events.items.push(SimulationEvent::OrderDelivered {
                order: order.id,
                good: order.good,
                units,
            });
        }
    } else if stored && stands_at(world, order, &container, order.from) {
        take_back(world, order, entity, container);
    } else if container.link == FreightLink::Offered
        && stands_at(world, order, &container, order.from)
    {
        // Put out but not taken: the ship fetches it once it can.
        crate::freight::hand_to_ship(world, ship, entity);
    }
}

/// One second of the orders of the player.
pub(crate) fn advance_player_orders(world: &mut World) {
    let Some((ship, _)) = flown(world) else {
        return;
    };
    let held = world
        .get_resource::<OrderBook>()
        .into_iter()
        .flat_map(|book| &book.orders)
        .filter(|order| {
            matches!(
                order.state,
                OrderState::Assigned(Carrier::Player { .. })
                    | OrderState::Underway(Carrier::Player { .. })
            )
        })
        .cloned()
        .collect::<Vec<_>>();
    let lost = world.get::<EscapePodEjected>(ship).is_some();
    for mut order in held {
        match order.state {
            // A lost ship carries nothing any more; its goods are loot.
            OrderState::Assigned(_) if lost => set_ready(world, order.id),
            OrderState::Underway(_) if lost => {
                world.resource_mut::<OrderBook>().remove(order.id);
            }
            OrderState::Assigned(Carrier::Player { until }) => {
                load(world, ship, &order, until);
            }
            OrderState::Underway(_) => deliver(world, ship, &mut order),
            _ => {}
        }
    }
}
