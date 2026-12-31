//! The freighters which carry the orders of the board ([`crate::orders`],
//! `docs/trade-concept.md` §5.9).
//!
//! A freighter is a lasting ship without a pilot.  It flies to the sender,
//! halts before its freight terminal without taking a berth, and there the
//! station beams exchange containers: empty ones in, full ones out, as with
//! swap bodies.  At the receiver the other way round.  Every freighter keeps as
//! many containers as it has places.
//!
//! Freighters live in [`crate::SectorRegistry::npcs`], not in the content of
//! the loaded sector: they stay in the world and are [`Disabled`] elsewhere.
//! Their way is flown in every sector alike; only the exchange of containers is
//! a matter of time where the player is not.
//!
//! [`Disabled`]: bevy_ecs::entity_disabling::Disabled

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::cargo::CargoStack;
use crate::containers::{ContainerPhase, ContainerUnit};
use crate::definitions::{ModuleSlot, ShipClassId, ship_class_by_id};
use crate::docking::DockKind;
use crate::economy::good_class;
use crate::freight::{
    FreightContainer, FreightLink, FreightSize, freight_rig, native_size, release_containers,
};
use crate::haul_plan::{HaulPlan, cell_way, haul_plan, ship_extent};
use crate::industry::economy_sites;
use crate::installation::{StationFrame, stations_in, way_around};
use crate::modules::ModuleInventory;
use crate::orders::{Carrier, OrderBook, OrderState, order_rank};
use crate::player_orders::kept_on_board;
use crate::terminal::{
    CellSlot, TerminalStocks, containers_in, free_slots, station_of, stored_centre,
};
use crate::tractor::{
    Grip, GripBox, Obstacle, TractorHold, TractorHolds, station_emitters, station_grip,
};
use crate::{
    Activity, Coupling, DockedTo, EscapePodEjected, HOME_SECTOR, Heading, NpcShip, Position,
    ShipState, TestSector, Velocity, initialize_ship_runtime, recompute_ship_derived,
    register_npc_entity, set_motion, weapon_module_for,
};

/// The freighters of the home sector.
pub const HOME_FREIGHTERS: [ShipClassId; 4] = [
    ShipClassId::Kogge,
    ShipClassId::Hauler,
    ShipClassId::Kogge,
    ShipClassId::Galeone,
];
/// Speed between the stations.
pub const CRUISE_SPEED: f32 = 180.0;
/// Speed of the straight run to and from the halt.
pub const MANOEUVRE_SPEED: f32 = 40.0;
/// Turn rate on the spot before the run in.
const TURN_RATE: f32 = 1.2;
/// How fast the station beams and the thrusters of a container move it.
pub const EXCHANGE_SPEED: f32 = 16.0;
const THRUST_SPEED: f32 = 6.0;
/// Time an exchange takes where the player is not.
pub const AWAY_EXCHANGE_SECONDS: f32 = 90.0;
/// An exchange in which nothing moves for this long is given up.
pub const EXCHANGE_PATIENCE_SECONDS: f32 = 180.0;
/// A destroyed freighter is replaced after this long.
pub const REPLACE_SECONDS: f32 = 600.0;
/// Empty containers a station keeps for freighters, as long as this many cells
/// stay free.
const SPARES: usize = 2;
const FREE_CELLS: usize = 4;

/// Marks the ship of a freighter.  It stays on the wreck, which belongs to
/// the sector it drifts in.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Freighter {
    pub id: u32,
    pub sector: u32,
}

/// Which station a freighter is busy with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    /// Without work: by the trade station.
    Idle,
    Source,
    Dest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaulerPhase {
    /// Flying to the waiting point of the station of its leg.
    Cruise,
    /// There, until there is work or the terminal is free.
    Wait,
    /// Turning for the run in.
    Turn,
    /// Moving straight to the halt.
    Enter,
    /// Exchanging containers.
    Swap,
    /// Moving straight out again.
    Leave,
    /// Destroyed, until the replacement.
    Lost,
}

impl HaulerPhase {
    /// Whether the freighter holds the terminal of its station.
    pub fn at_terminal(self) -> bool {
        matches!(self, Self::Turn | Self::Enter | Self::Swap | Self::Leave)
    }
}

/// A container on its way between the freighter and a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwapMove {
    pub container: u32,
    /// Place on the ship.
    pub berth: u8,
    pub cell: u8,
    pub quarter: u8,
    pub to_station: bool,
    /// Distance covered along the way.
    pub done: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hauler {
    pub id: u32,
    pub sector: u32,
    pub class: ShipClassId,
    /// `None` once destroyed, until replaced.
    pub ship: Option<Entity>,
    pub phase: HaulerPhase,
    pub leg: Leg,
    /// Seconds: idle time since the last look for work, time without progress
    /// in an exchange, time of an exchange elsewhere, or until replaced.
    pub timer: f32,
    pub source: DockKind,
    pub dest: DockKind,
    /// The orders it carries or fetches, by number.
    pub orders: Vec<u32>,
    pub moves: Vec<SwapMove>,
}

impl Hauler {
    /// The station of the current leg.
    pub fn target(&self) -> DockKind {
        match self.leg {
            Leg::Idle => DockKind::Trade,
            Leg::Source => self.source,
            Leg::Dest => self.dest,
        }
    }

    /// Container places.
    pub fn places(&self) -> usize {
        freight_rig(self.class, native_size(self.class))
            .berths
            .len()
    }
}

/// The freighters of all sectors, by number.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Haulers {
    pub list: Vec<Hauler>,
}

/// The containers which freighters and ships on contract have under way; the
/// terminals leave them.
pub(crate) fn claimed(world: &World) -> BTreeSet<u32> {
    let mut claimed: BTreeSet<u32> = crate::commands_fleet::economy::contract_moves(world);
    if let Some(haulers) = world.get_resource::<Haulers>() {
        claimed.extend(
            haulers
                .list
                .iter()
                .flat_map(|hauler| hauler.moves.iter().map(|m| m.container)),
        );
    }
    claimed
}

// ---------------------------------------------------------------------------
// Ships
// ---------------------------------------------------------------------------

/// Freighters carry no weapons but point defence.
fn arm_point_defense(world: &mut World, ship: Entity, class: ShipClassId) {
    let class = ship_class_by_id(class);
    let mut inventory = ModuleInventory::empty(class);
    for entry in class.standard_loadout {
        if matches!(entry.slot, ModuleSlot::Internal(_)) {
            let _ = inventory.mount(class, entry.module, entry.slot, true);
        }
    }
    for index in 0..class.hardpoint_definitions.len() {
        for id in [
            "weapon.point_defense.base.s",
            "weapon.point_defense.base.m",
            "weapon.point_defense.base.l",
        ] {
            let Some(module) = weapon_module_for(id) else {
                continue;
            };
            let slot = ModuleSlot::Hardpoint(index);
            if inventory.mount(class, module, slot, true).is_ok() {
                break;
            }
        }
    }
    world.entity_mut(ship).insert(inventory);
    recompute_ship_derived(world, ship);
}

/// The station of `kind` in `sector`, standing or not.
pub(crate) fn frame_of(world: &mut World, sector: u32, kind: DockKind) -> Option<StationFrame> {
    stations_in(world, sector)
        .into_iter()
        .find(|station| station.kind == kind)
}

/// Where a freighter without work waits.
pub(crate) fn idle_place(world: &mut World, sector: u32, id: u32, class: ShipClassId) -> Vec3 {
    let station = frame_of(world, sector, DockKind::Trade)
        .or_else(|| stations_in(world, sector).into_iter().next());
    let side = (id % 4) as f32 - 1.5;
    let beside = Vec3::new(side * 200.0, 90.0, 120.0);
    let plan = station.and_then(|s| Some((s, haul_plan(s.kind, class, native_size(class))?)));
    match plan {
        Some((station, plan)) => station.world(plan.far + beside),
        None => station.map_or(beside * 4.0, |s| s.position + beside * 4.0),
    }
}

/// A new freighter ship of `class` with number `id` waiting in `sector`.
fn spawn_freighter(world: &mut World, id: u32, sector: u32, class: ShipClassId) -> Entity {
    let at = idle_place(world, sector, id, class);
    let ship = world
        .spawn((
            Position(at),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            Activity::Active,
            NpcShip {
                waypoints: [at, at],
                target_index: 0,
                arrival_radius: 1.0,
            },
        ))
        .id();
    initialize_ship_runtime(world, ship, ship_class_by_id(class));
    world.entity_mut(ship).insert(Freighter { id, sector });
    arm_point_defense(world, ship, class);
    // The containers were fitted for the loaded sector.
    let heading = Heading::new(0.0, 0.0).rotation();
    let rig = freight_rig(class, native_size(class));
    for mut container in world.query::<&mut FreightContainer>().iter_mut(world) {
        if container.link == FreightLink::Mounted(ship) {
            container.sector = sector;
            if let Some(&home) = rig.berths.get(container.unit.berth) {
                container.unit.position = at + heading * home;
            }
        }
    }
    register_npc_entity(world, ship);
    if let Some(current) = world.get_resource::<TestSector>().map(|s| s.id) {
        crate::moorings::sync_moorings(world, current);
    }
    ship
}

/// Add a freighter of `class` to `sector` and return its number.
pub fn add_freighter(world: &mut World, sector: u32, class: ShipClassId) -> u32 {
    let id = world
        .get_resource_or_init::<Haulers>()
        .list
        .iter()
        .map(|hauler| hauler.id)
        .max()
        .unwrap_or(0)
        + 1;
    let ship = spawn_freighter(world, id, sector, class);
    world.resource_mut::<Haulers>().list.push(Hauler {
        id,
        sector,
        class,
        ship: Some(ship),
        phase: HaulerPhase::Wait,
        leg: Leg::Idle,
        timer: 0.0,
        source: DockKind::Trade,
        dest: DockKind::Trade,
        orders: Vec::new(),
        moves: Vec::new(),
    });
    id
}

/// The freighters of the home sector and the spare containers of its
/// stations.
pub fn spawn_home_fleet(world: &mut World) {
    for class in HOME_FREIGHTERS {
        add_freighter(world, HOME_SECTOR, class);
    }
    seed_spare_containers(world, HOME_SECTOR);
}

/// Give every terminal of `sector` up to two empty large containers, as long as
/// four cells stay free.
pub fn seed_spare_containers(world: &mut World, sector: u32) {
    for station in stations_in(world, sector) {
        while spares(world, sector, &station, station.position).len() < SPARES
            && add_spare(world, sector, &station).is_some()
        {}
    }
}

/// The empty large containers in the cells of `station`, the nearest to `from`
/// first.
pub(crate) fn spares(
    world: &mut World,
    sector: u32,
    station: &StationFrame,
    from: Vec3,
) -> Vec<(Entity, FreightContainer)> {
    let mut found = cell_holders(world, sector, station);
    found.retain(|(_, c)| is_spare(c, FreightSize::Large));
    found.sort_by(|a, b| {
        let near = |c: &FreightContainer| c.unit.position.distance(from);
        near(&a.1).total_cmp(&near(&b.1)).then(a.1.id.cmp(&b.1.id))
    });
    found
}

/// The cell in which `station` can set out a further empty large container, as
/// long as four cells stay free.
pub(crate) fn spare_slot(
    world: &mut World,
    sector: u32,
    station: &StationFrame,
) -> Option<CellSlot> {
    let terminal = station.kind.spec().terminal?;
    let held = cell_holders(world, sector, station);
    let size = FreightSize::Large;
    let slots = free_slots(station.kind, &terminal, &held, &[], size, terminal.at);
    slots.first().copied().filter(|_| slots.len() > FREE_CELLS)
}

/// Set out an empty large container in a cell of `station` and return its
/// number.
pub(crate) fn add_spare(world: &mut World, sector: u32, station: &StationFrame) -> Option<u32> {
    let size = FreightSize::Large;
    let terminal = station.kind.spec().terminal?;
    let slot = spare_slot(world, sector, station)?;
    let centre = stored_centre(&terminal, slot, size)?;
    let id = crate::freight::next_container_id(world);
    let position = station.world(centre) - station.rotation() * size.shape().offset;
    world.spawn(FreightContainer {
        id,
        sector,
        size,
        link: FreightLink::Stored(slot),
        unit: ContainerUnit {
            berth: 0,
            position,
            phase: ContainerPhase::Floating,
            volume: 0.0,
            mass: 0.0,
            cargo: Vec::new(),
        },
    });
    Some(id)
}

// ---------------------------------------------------------------------------
// Containers
// ---------------------------------------------------------------------------

/// The containers which have or claim a cell of `station`.
fn cell_holders(
    world: &mut World,
    sector: u32,
    station: &StationFrame,
) -> Vec<(Entity, FreightContainer)> {
    let stations = stations_in(world, sector);
    let mut found = containers_in(world, sector);
    found.retain(|(_, container)| {
        container.link.slot().is_some_and(|slot| {
            station_of(&stations, slot.station, container.unit.position)
                .is_some_and(|owner| owner.entity == station.entity)
        })
    });
    found
}

/// An empty container standing in a cell.
fn is_spare(container: &FreightContainer, size: FreightSize) -> bool {
    matches!(container.link, FreightLink::Stored(_))
        && container.size == size
        && container.unit.cargo.is_empty()
}

fn container_by_id(world: &mut World, id: u32) -> Option<(Entity, FreightContainer)> {
    world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .find(|(_, container)| container.id == id)
        .map(|(entity, container)| (entity, container.clone()))
}

pub(crate) fn mounted(world: &mut World, ship: Entity) -> Vec<(Entity, FreightContainer)> {
    let mut found = crate::freight::containers_of(world, ship);
    found.retain(|(_, container)| container.link == FreightLink::Mounted(ship));
    found
}

// ---------------------------------------------------------------------------
// The way of a moved container
// ---------------------------------------------------------------------------

/// Box centres from start to end of a move, station coordinates.
fn move_way(
    plan: &HaulPlan,
    station: DockKind,
    size: FreightSize,
    m: &SwapMove,
) -> Option<Vec<Vec3>> {
    let berth = plan.berths.get(usize::from(m.berth))?;
    let cell = cell_way(station, m.cell, m.quarter, size)?;
    let mut way = vec![berth.berth];
    way.extend_from_slice(&berth.way);
    way.extend_from_slice(&cell[1..]);
    if !m.to_station {
        way.reverse();
    }
    Some(way)
}

/// The point `distance` along `way` and the index of its stretch.
fn point_at(way: &[Vec3], distance: f32) -> (Vec3, usize) {
    let mut left = distance.max(0.0);
    for (index, pair) in way.windows(2).enumerate() {
        let length = pair[0].distance(pair[1]);
        if left <= length && length > 0.0 {
            return (pair[0].lerp(pair[1], left / length), index);
        }
        left -= length;
    }
    let last = way.last().copied().unwrap_or_default();
    (last, way.len().saturating_sub(2))
}

fn way_length(way: &[Vec3]) -> f32 {
    way.windows(2).map(|p| p[0].distance(p[1])).sum()
}

/// Whether another ship than the freighter `own` lies where the box of a
/// container of `half` would be at `centre`.
fn in_the_way(world: &mut World, own: Entity, centre: Vec3, half: Vec3) -> bool {
    let margin = half.length();
    world
        .query_filtered::<(Entity, &ShipState, &Position, &Heading), (
            Without<EscapePodEjected>,
            Without<DockedTo>,
        )>()
        .iter(world)
        .any(|(ship, state, position, heading)| {
            if ship == own {
                return false;
            }
            let local = heading.rotation().inverse() * (centre - position.0);
            state.class.self_occlusion_boxes.iter().any(|b| {
                local.cmpgt(b.min - margin).all() && local.cmplt(b.max + margin).all()
            })
        })
}

/// The stretch of a way a beam was placed on: to the station and how far.
type BeamSample = (bool, u32);

/// The beams drawn to the moved containers, by container: where they were
/// placed and the grip there, if any.  Only what is shown.
#[derive(Resource, Debug, Default)]
struct HaulBeams(BTreeMap<u32, (BeamSample, Option<(Grip, Vec3)>)>);

/// Distance along a way after which the beams are placed anew.
const BEAM_SPACING: f32 = 4.0;

/// Show the station beams on a container at `centre`, station coordinates.
/// The ways are chosen such that the beams reach them.
fn show_beams(
    world: &mut World,
    station: &StationFrame,
    own: Entity,
    entity: Entity,
    m: &SwapMove,
    centre: Vec3,
    half: Vec3,
) {
    let sample = (m.done / BEAM_SPACING) as u32;
    let cached = world
        .get_resource::<HaulBeams>()
        .and_then(|cache| cache.0.get(&m.container))
        .filter(|(at, _)| *at == (m.to_station, sample))
        .map(|&(_, found)| found);
    let found = cached.unwrap_or_else(|| {
        let ship = world
            .get::<ShipState>(own)
            .map(|state| state.class.self_occlusion_boxes)
            .zip(world.get::<Position>(own).map(|p| p.0))
            .zip(world.get::<Heading>(own).copied())
            .map(|((hull, position), heading)| Obstacle {
                position,
                rotation: heading.rotation(),
                radius: hull
                    .iter()
                    .map(|b| b.min.abs().max(b.max.abs()).length())
                    .fold(0.0, f32::max),
                hull,
            });
        let object = GripBox {
            centre: station.world(centre),
            rotation: station.rotation(),
            half,
        };
        let others = ship.as_slice();
        let found = station_grip(station, &station_emitters(station), others, &[], &object)
            .map(|grip| (grip, centre));
        world
            .get_resource_or_init::<HaulBeams>()
            .0
            .insert(m.container, ((m.to_station, sample), found));
        found
    });
    let Some((grip, at)) = found else {
        return;
    };
    // The grip points travel with the container.
    let turn = station.rotation();
    let moved = turn * (centre - at);
    let grip = grip.map(|mut beam| {
        beam.point += turn.inverse() * moved;
        beam
    });
    let emitters = station_emitters(station);
    let hold = TractorHold::new(
        station.entity,
        entity,
        &grip,
        |index| emitters[index].0,
        |point| station.world(point),
    );
    world.get_resource_or_init::<TractorHolds>().0.push(hold);
}

/// Advance one move by `delta` seconds.  `Some(true)` when it arrived,
/// `Some(false)` when it moved, `None` while a ship is in the way.
fn advance_move(
    world: &mut World,
    station: &StationFrame,
    plan: &HaulPlan,
    own: Entity,
    size: FreightSize,
    m: &mut SwapMove,
    delta: f32,
) -> Option<bool> {
    let way = move_way(plan, station.kind, size, m)?;
    let (entity, mut container) = container_by_id(world, m.container)?;
    let total = way_length(&way);
    let (_, from) = point_at(&way, m.done);
    // Between its place on the ship and the point beside it the container
    // flies on its own thrusters.
    let thrusting = if m.to_station {
        from == 0
    } else {
        from + 2 >= way.len()
    };
    let speed = if thrusting {
        THRUST_SPEED
    } else {
        EXCHANGE_SPEED
    };
    let done = (m.done + speed * delta).min(total);
    let (centre, _) = point_at(&way, done);
    let half = size.shape().half;
    if in_the_way(world, own, station.world(centre), half) {
        return None;
    }
    m.done = done;
    container.unit.position = station.world(centre) - station.rotation() * size.shape().offset;
    container.unit.phase = ContainerPhase::Floating;
    world.entity_mut(entity).insert(container);
    if !thrusting {
        show_beams(world, station, own, entity, m, centre, half);
    }
    Some(done >= total)
}

/// A move reached its end: store or clamp on, and book what arrived.
fn complete_move(world: &mut World, hauler: &mut Hauler, station: &StationFrame, m: SwapMove) {
    let Some((entity, mut container)) = container_by_id(world, m.container) else {
        return;
    };
    let slot = CellSlot {
        station: station.kind,
        cell: m.cell,
        quarter: m.quarter,
    };
    let size = container.size;
    if m.to_station {
        container.link = FreightLink::Stored(slot);
        if let Some(terminal) = station.kind.spec().terminal
            && let Some(centre) = stored_centre(&terminal, slot, size)
        {
            container.unit.position =
                station.world(centre) - station.rotation() * size.shape().offset;
        }
        // Goods are booked when their container is stored.
        let delivered = hauler.orders.iter().copied().find(|&id| {
            world.resource::<OrderBook>().get(id).is_some_and(|order| {
                order.container == Some(m.container)
                    && order.to == station.kind
                    && matches!(order.state, OrderState::Underway(_))
            })
        });
        if let Some(id) = delivered {
            unload(world, hauler, id, &mut container);
        }
    } else if let Some(ship) = hauler.ship {
        container.link = FreightLink::Mounted(ship);
        container.unit.berth = usize::from(m.berth);
        if let (Some(position), Some(heading), Some(&home)) = (
            world.get::<Position>(ship).map(|p| p.0),
            world.get::<Heading>(ship).copied(),
            freight_rig(hauler.class, size)
                .berths
                .get(usize::from(m.berth)),
        ) {
            container.unit.position = position + heading.rotation() * home;
        }
    }
    world.entity_mut(entity).insert(container);
    if let Some(ship) = hauler.ship {
        recompute_ship_derived(world, ship);
    }
}

/// Book the goods of order `id` out of `container` into the stock of its
/// receiver; the order is done.
fn unload(world: &mut World, hauler: &mut Hauler, id: u32, container: &mut FreightContainer) {
    let Some(order) = world.resource_mut::<OrderBook>().remove(id) else {
        return;
    };
    let cargo = std::mem::take(&mut container.unit.cargo);
    let mut stocks = world.get_resource_or_init::<TerminalStocks>();
    for stack in cargo {
        stocks.put(
            order.sector,
            order.to,
            stack.class,
            stack.quantity.floor() as u32,
        );
    }
    hauler.orders.retain(|&other| other != id);
}

/// Put the goods of order `id` into `container`.
fn load(world: &mut World, hauler: &Hauler, id: u32, container: &mut FreightContainer) {
    let Some(order) = world.resource_mut::<OrderBook>().get(id).cloned() else {
        return;
    };
    let Some(class) = good_class(order.good) else {
        return;
    };
    container.unit.cargo = vec![CargoStack::new(class, order.amount as f32)];
    if let Some(order) = world.resource_mut::<OrderBook>().get_mut(id) {
        order.state = OrderState::Underway(Carrier::Hauler(hauler.id));
        order.container = Some(container.id);
    }
}

// ---------------------------------------------------------------------------
// The exchange at a terminal
// ---------------------------------------------------------------------------

/// The orders of `hauler` still to be loaded.
pub(crate) fn to_load(world: &World, hauler: &Hauler) -> Vec<u32> {
    let book = world.resource::<OrderBook>();
    hauler
        .orders
        .iter()
        .copied()
        .filter(|&id| {
            book.get(id).is_some_and(|order| {
                order.state == OrderState::Assigned(Carrier::Hauler(hauler.id))
            })
        })
        .collect()
}

/// The containers holding loaded orders of `hauler`.
fn loaded(world: &World, hauler: &Hauler) -> BTreeSet<u32> {
    let book = world.resource::<OrderBook>();
    hauler
        .orders
        .iter()
        .filter_map(|&id| book.get(id))
        .filter(|order| matches!(order.state, OrderState::Underway(_)))
        .filter_map(|order| order.container)
        .collect()
}

/// Start the next move the exchange needs; `false` if there is none to start.
fn start_move(world: &mut World, hauler: &mut Hauler, station: &StationFrame) -> bool {
    let (Some(ship), Some(terminal)) = (hauler.ship, station.kind.spec().terminal) else {
        return false;
    };
    let size = native_size(hauler.class);
    let held = cell_holders(world, hauler.sector, station);
    let pulling = held
        .iter()
        .filter(|(_, c)| {
            matches!(
                c.link,
                FreightLink::Stowing(_) | FreightLink::HandingOut { .. }
            )
        })
        .count();
    if pulling >= terminal.emitters {
        return false;
    }
    let spares = held
        .iter()
        .filter(|(_, c)| is_spare(c, size))
        .cloned()
        .collect::<Vec<_>>();
    let aboard = mounted(world, ship);
    let free_berth = (0..hauler.places()).find(|&berth| {
        !aboard.iter().any(|(_, c)| c.unit.berth == berth)
            && !hauler
                .moves
                .iter()
                .any(|m| !m.to_station && usize::from(m.berth) == berth)
    });
    let Some(plan) = haul_plan(station.kind, hauler.class, size) else {
        return false;
    };
    // The first free cell which the beams can reach.
    let cell_for = |from: Vec3| {
        free_slots(station.kind, &terminal, &held, &[], size, from)
            .into_iter()
            .find(|slot| cell_way(station.kind, slot.cell, slot.quarter, size).is_some())
    };
    let away = |container: &FreightContainer| {
        let berth = container.unit.berth;
        let slot = cell_for(plan.berths.get(berth)?.berth)?;
        Some((container.id, berth, slot, true))
    };
    let back = |container: &FreightContainer, berth: usize| {
        let slot = container.link.slot()?;
        cell_way(station.kind, slot.cell, slot.quarter, size)?;
        Some((container.id, berth, slot, false))
    };

    let mut fill = None;
    let next = match hauler.leg {
        Leg::Source => {
            let pending = to_load(world, hauler);
            let order = pending.first().copied();
            match (order, free_berth, spares.first()) {
                (Some(order), Some(berth), Some((_, spare))) => {
                    fill = Some(order);
                    back(spare, berth)
                }
                _ => {
                    let free = hauler.places().saturating_sub(
                        aboard.len() + hauler.moves.iter().filter(|m| !m.to_station).count(),
                    );
                    let coming = hauler.moves.iter().filter(|m| m.to_station).count();
                    let needed = !pending.is_empty()
                        && (pending.len() > free || spares.len() + coming < pending.len());
                    if needed {
                        aboard
                            .iter()
                            .find(|(_, c)| c.unit.cargo.is_empty())
                            .and_then(|(_, c)| away(c))
                    } else if pending.is_empty() {
                        free_berth
                            .zip(spares.first())
                            .and_then(|(berth, (_, spare))| back(spare, berth))
                    } else {
                        None
                    }
                }
            }
        }
        Leg::Dest => {
            let full = loaded(world, hauler);
            aboard
                .iter()
                .filter(|(_, c)| full.contains(&c.id))
                .find_map(|(_, c)| away(c))
                .or_else(|| {
                    free_berth
                        .zip(spares.first())
                        .and_then(|(berth, (_, spare))| back(spare, berth))
                })
        }
        Leg::Idle => None,
    };
    let Some((id, berth, slot, to_station)) = next else {
        return false;
    };
    let Some((entity, mut container)) = container_by_id(world, id) else {
        return false;
    };
    if to_station {
        container.link = FreightLink::Stowing(slot);
    } else {
        if let Some(order) = fill {
            load(world, hauler, order, &mut container);
        }
        container.link = FreightLink::HandingOut {
            slot,
            to: Some(ship),
        };
    }
    world.entity_mut(entity).insert(container);
    // It no longer weighs on the ship, also for a save made after this step.
    if to_station {
        recompute_ship_derived(world, ship);
    }
    hauler.moves.push(SwapMove {
        container: id,
        berth: berth as u8,
        cell: slot.cell,
        quarter: slot.quarter,
        to_station,
        done: 0.0,
    });
    true
}

/// Whether nothing is left to exchange.
fn exchanged(world: &mut World, hauler: &Hauler, station: &StationFrame) -> bool {
    let Some(ship) = hauler.ship else {
        return true;
    };
    if !hauler.moves.is_empty() {
        return false;
    }
    let work = match hauler.leg {
        Leg::Source => !to_load(world, hauler).is_empty(),
        Leg::Dest => !loaded(world, hauler).is_empty(),
        Leg::Idle => false,
    };
    if work {
        return false;
    }
    let size = native_size(hauler.class);
    mounted(world, ship).len() >= hauler.places()
        || !cell_holders(world, hauler.sector, station)
            .iter()
            .any(|(_, c)| is_spare(c, size))
}

/// Finish every move at once, as before the player leaves the sector or an
/// exchange is given up.
pub(crate) fn finish_moves(world: &mut World, hauler: &mut Hauler, station: &StationFrame) {
    for m in std::mem::take(&mut hauler.moves) {
        complete_move(world, hauler, station, m);
    }
}

/// Orders not loaded go back to the board.
fn give_back(world: &mut World, hauler: &mut Hauler) {
    let pending = to_load(world, hauler);
    let mut book = world.resource_mut::<OrderBook>();
    for &id in &pending {
        if let Some(order) = book.get_mut(id) {
            order.state = OrderState::Ready;
        }
    }
    hauler.orders.retain(|id| !pending.contains(id));
}

/// One tick of the exchange with the beams.
pub(crate) fn exchange(world: &mut World, hauler: &mut Hauler, station: &StationFrame, delta: f32) {
    let size = native_size(hauler.class);
    let Some(plan) = haul_plan(station.kind, hauler.class, size) else {
        hauler.phase = HaulerPhase::Leave;
        return;
    };
    let Some(ship) = hauler.ship else {
        return;
    };
    let mut progress = false;
    let mut arrived = Vec::new();
    for index in 0..hauler.moves.len() {
        let mut m = hauler.moves[index];
        if let Some(end) = advance_move(world, station, plan, ship, size, &mut m, delta) {
            progress = true;
            hauler.moves[index] = m;
            if end {
                arrived.push(m.container);
            }
        }
    }
    for id in arrived {
        if let Some(index) = hauler.moves.iter().position(|m| m.container == id) {
            let m = hauler.moves.remove(index);
            complete_move(world, hauler, station, m);
        }
    }
    let emitters = station.kind.spec().terminal.map_or(0, |t| t.emitters);
    while hauler.moves.len() < emitters && start_move(world, hauler, station) {
        progress = true;
    }
    if exchanged(world, hauler, station) {
        hauler.phase = HaulerPhase::Leave;
        hauler.timer = 0.0;
        return;
    }
    hauler.timer = if progress { 0.0 } else { hauler.timer + delta };
    if hauler.timer >= EXCHANGE_PATIENCE_SECONDS {
        finish_moves(world, hauler, station);
        if hauler.leg == Leg::Source {
            give_back(world, hauler);
        }
        hauler.phase = HaulerPhase::Leave;
        hauler.timer = 0.0;
    }
}

/// The exchange where the player is not: at once, after its time.
pub(crate) fn exchange_away(world: &mut World, hauler: &mut Hauler, station: &StationFrame) {
    let Some(ship) = hauler.ship else {
        return;
    };
    let size = native_size(hauler.class);
    match hauler.leg {
        Leg::Source => {
            for id in to_load(world, hauler) {
                let empty = mounted(world, ship)
                    .into_iter()
                    .find(|(_, c)| c.unit.cargo.is_empty())
                    .or_else(|| fetch_spare(world, hauler, station));
                let Some((entity, mut container)) = empty else {
                    break;
                };
                load(world, hauler, id, &mut container);
                world.entity_mut(entity).insert(container);
            }
            give_back(world, hauler);
        }
        Leg::Dest => {
            for id in hauler.orders.clone() {
                let carried = world
                    .resource::<OrderBook>()
                    .get(id)
                    .filter(|order| order.to == station.kind)
                    .and_then(|order| order.container);
                let Some((entity, mut container)) = carried.and_then(|c| container_by_id(world, c))
                else {
                    continue;
                };
                unload(world, hauler, id, &mut container);
                world.entity_mut(entity).insert(container);
            }
        }
        Leg::Idle => {}
    }
    // Containers lost on the way are replaced from the spares of the station.
    while mounted(world, ship).len() < hauler.places() {
        let Some((entity, container)) = fetch_spare(world, hauler, station) else {
            break;
        };
        debug_assert!(native_size(hauler.class) == size);
        world.entity_mut(entity).insert(container);
    }
    recompute_ship_derived(world, ship);
}

/// Clamp a spare container of the station onto a free place of the freighter.
fn fetch_spare(
    world: &mut World,
    hauler: &Hauler,
    station: &StationFrame,
) -> Option<(Entity, FreightContainer)> {
    let ship = hauler.ship?;
    let size = native_size(hauler.class);
    let aboard = mounted(world, ship);
    let berth = (0..hauler.places()).find(|&b| !aboard.iter().any(|(_, c)| c.unit.berth == b))?;
    let (entity, mut container) = cell_holders(world, hauler.sector, station)
        .into_iter()
        .find(|(_, c)| is_spare(c, size))?;
    container.link = FreightLink::Mounted(ship);
    container.unit.berth = berth;
    world.entity_mut(entity).insert(container.clone());
    Some((entity, container))
}

/// Before the player leaves `sector`: containers between freighter and cell
/// arrive at once, so that none is lost.
pub(crate) fn settle_haulers(world: &mut World, sector: u32) {
    let Some(mut haulers) = world.remove_resource::<Haulers>() else {
        return;
    };
    for hauler in haulers.list.iter_mut().filter(|h| h.sector == sector) {
        if !hauler.moves.is_empty()
            && let Some(station) = frame_of(world, sector, hauler.target())
        {
            finish_moves(world, hauler, &station);
        }
        if hauler.phase == HaulerPhase::Swap {
            hauler.timer = 0.0;
        }
    }
    world.insert_resource(haulers);
}

/// Every contract moves its own containers, see
/// [`crate::commands_fleet::economy`].
pub(crate) fn settle(world: &mut World, sector: u32) {
    settle_haulers(world, sector);
    crate::commands_fleet::economy::settle_contracts(world, sector);
}

// ---------------------------------------------------------------------------
// Flying
// ---------------------------------------------------------------------------

/// The farthest a ship of `class` reaches from its origin.
pub(crate) fn reach(class: ShipClassId) -> f32 {
    let extent = ship_extent(class, native_size(class));
    extent.min.abs().max(extent.max.abs()).length()
}

fn wrap(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// Turn towards `yaw` and `pitch`; `true` when there.
fn turn(world: &mut World, ship: Entity, yaw: f32, pitch: f32, step: f32) -> bool {
    let Some(mut heading) = world.get_mut::<Heading>(ship) else {
        return true;
    };
    let (by_yaw, by_pitch) = (wrap(yaw - heading.yaw), pitch - heading.pitch);
    heading.yaw = wrap(heading.yaw + by_yaw.clamp(-step, step));
    heading.pitch += by_pitch.clamp(-step, step);
    heading.roll = 0.0;
    by_yaw.abs() <= step && by_pitch.abs() <= step
}

/// Fly towards `goal` around the stations; `true` when there.
fn cruise(
    world: &mut World,
    ship: Entity,
    class: ShipClassId,
    stations: &[StationFrame],
    goal: Vec3,
    delta: f32,
) -> bool {
    let Some(from) = world.get::<Position>(ship).map(|p| p.0) else {
        return false;
    };
    let distance = from.distance(goal);
    if distance < 0.01 {
        set_motion(world, ship, goal, Vec3::ZERO);
        return true;
    }
    let aim = way_around(stations, from, goal, reach(class));
    let speed = (distance * 1.5).clamp(8.0, CRUISE_SPEED);
    let to_aim = aim - from;
    let length = to_aim.length();
    if length < 1e-3 {
        return false;
    }
    let step = (speed * delta).min(length);
    let direction = to_aim / length;
    let arrived = aim == goal && step >= distance;
    let next = if arrived {
        goal
    } else {
        from + direction * step
    };
    let velocity = if arrived {
        Vec3::ZERO
    } else {
        direction * speed
    };
    set_motion(world, ship, next, velocity);
    if !arrived && distance > 2.0 {
        let heading = crate::sectors::heading_along(direction);
        turn(world, ship, heading.yaw, heading.pitch, 3.0 * delta);
    }
    arrived
}

/// Move straight to `goal` without turning; `true` when there.
fn shift(world: &mut World, ship: Entity, goal: Vec3, delta: f32) -> bool {
    let Some(from) = world.get::<Position>(ship).map(|p| p.0) else {
        return false;
    };
    let distance = from.distance(goal);
    let speed = distance.clamp(4.0, MANOEUVRE_SPEED);
    if distance <= speed * delta {
        set_motion(world, ship, goal, Vec3::ZERO);
        return true;
    }
    let direction = (goal - from) / distance;
    set_motion(
        world,
        ship,
        from + direction * speed * delta,
        direction * speed,
    );
    false
}

// ---------------------------------------------------------------------------
// Work
// ---------------------------------------------------------------------------

/// Take the most pressing ready order of the sector, and with it the next ones
/// of the same way, as many as the freighter has places.
pub(crate) fn assign(
    world: &mut World,
    hauler: &mut Hauler,
    sites: &BTreeSet<(u32, usize)>,
    take: usize,
) -> bool {
    let size = native_size(hauler.class);
    let sector = hauler.sector;
    let serves = |kind: DockKind| {
        sites.contains(&TerminalStocks::key(sector, kind))
            && haul_plan(kind, hauler.class, size).is_some()
    };
    let mut ready = world
        .resource::<OrderBook>()
        .orders
        .iter()
        .filter(|order| {
            order.sector == sector
                && order.state == OrderState::Ready
                && !kept_on_board(world, order)
                && good_class(order.good)
                    .is_some_and(|class| order.amount as f32 * class.unit_volume <= size.volume())
        })
        .map(|order| (order_rank(world, order), order.id, order.from, order.to))
        .collect::<Vec<_>>();
    ready.sort_by(|a, b| a.0.compare(&b.0));
    let Some(&(_, _, from, to)) = ready
        .iter()
        .find(|(.., from, to)| serves(*from) && serves(*to))
    else {
        return false;
    };
    let ids = ready
        .iter()
        .filter(|&&(.., f, t)| f == from && t == to)
        .map(|&(_, id, ..)| id)
        .take(take.min(hauler.places()))
        .collect::<Vec<_>>();
    let mut book = world.resource_mut::<OrderBook>();
    for &id in &ids {
        if let Some(order) = book.get_mut(id) {
            order.state = OrderState::Assigned(Carrier::Hauler(hauler.id));
        }
    }
    hauler.orders = ids;
    hauler.source = from;
    hauler.dest = to;
    hauler.leg = Leg::Source;
    hauler.phase = HaulerPhase::Cruise;
    hauler.timer = 0.0;
    true
}

/// Forget orders which lapsed and turn back with goods nobody takes any more.
/// `stored` is a ship of a sector which is not loaded: its containers are data
/// and cannot be lost.
pub(crate) fn check_orders(
    world: &mut World,
    hauler: &mut Hauler,
    sites: &BTreeSet<(u32, usize)>,
    stored: bool,
) {
    let stands = |kind| sites.contains(&TerminalStocks::key(hauler.sector, kind));
    // A loaded container which is gone takes its order with it.
    let moving = hauler
        .moves
        .iter()
        .map(|m| m.container)
        .collect::<BTreeSet<_>>();
    let taken = hauler
        .orders
        .iter()
        .copied()
        .filter(|_| !stored)
        .filter(|&id| {
            let container = world
                .resource::<OrderBook>()
                .get(id)
                .filter(|order| matches!(order.state, OrderState::Underway(_)))
                .and_then(|order| order.container);
            container.is_some_and(|c| {
                !moving.contains(&c)
                    && container_by_id(world, c).is_none_or(|(_, found)| {
                        hauler
                            .ship
                            .is_none_or(|ship| found.link != FreightLink::Mounted(ship))
                    })
            })
        })
        .collect::<Vec<_>>();
    let mut book = world.resource_mut::<OrderBook>();
    for id in taken {
        book.remove(id);
    }
    hauler.orders.retain(|&id| book.get(id).is_some());

    if hauler.leg == Leg::Idle {
        return;
    }
    // The receiver is destroyed: what is loaded goes back to the sender.
    if !hauler.orders.is_empty() && !stands(hauler.dest) {
        let back = hauler.source;
        for &id in &hauler.orders {
            if let Some(order) = book.get_mut(id) {
                order.to = back;
            }
        }
        if !stands(back) || back == hauler.dest {
            for id in std::mem::take(&mut hauler.orders) {
                book.remove(id);
            }
        } else {
            hauler.dest = back;
        }
    }
}

/// The next leg once the freighter is out of the terminal, or has no business
/// there.
pub(crate) fn depart(world: &mut World, hauler: &mut Hauler) {
    if hauler.leg == Leg::Source {
        give_back(world, hauler);
    }
    hauler.leg = if hauler.orders.is_empty() {
        Leg::Idle
    } else {
        Leg::Dest
    };
    hauler.phase = HaulerPhase::Cruise;
    hauler.timer = 0.0;
}

/// Where the freighter goes and what another one needs of the same terminal.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Other {
    pub id: u32,
    pub sector: u32,
    pub target: DockKind,
    pub leg: Leg,
    pub phase: HaulerPhase,
}

impl Other {
    pub(crate) fn of(hauler: &Hauler) -> Self {
        Self {
            id: hauler.id,
            sector: hauler.sector,
            target: hauler.target(),
            leg: hauler.leg,
            phase: hauler.phase,
        }
    }
}

pub(crate) fn freighter_others(world: &World) -> Vec<Other> {
    world
        .get_resource::<Haulers>()
        .map_or_else(Vec::new, |haulers| {
            haulers.list.iter().map(Other::of).collect()
        })
}

/// Where `hauler` heads at `station`: the far point of its run in, where it
/// queues while the terminal is taken, and whether it is its turn.
pub(crate) fn terminal_spot(
    hauler: &Hauler,
    others: &[Other],
    station: &StationFrame,
    plan: &HaulPlan,
) -> (Vec3, Vec3, bool) {
    let far = station.world(plan.far);
    // Another one at the terminal, or before this one in the queue.
    let kind = hauler.target();
    let same = |other: &&Other| {
        other.sector == hauler.sector
            && other.id != hauler.id
            && other.leg != Leg::Idle
            && other.target == kind
    };
    let busy = others.iter().filter(same).any(|o| o.phase.at_terminal());
    let ahead = others
        .iter()
        .filter(same)
        .filter(|o| o.id < hauler.id && o.phase == HaulerPhase::Wait)
        .count();
    let aside = (ahead + 1) as f32 * (2.0 * reach(hauler.class) + 20.0);
    let queue = far + station.rotation() * Vec3::new(aside, 0.0, 0.0);
    (far, queue, !busy && ahead == 0)
}

/// One freighter for `delta` seconds.
fn advance(
    world: &mut World,
    hauler: &mut Hauler,
    others: &[Other],
    sites: &BTreeSet<(u32, usize)>,
    stations: &[StationFrame],
    resident: bool,
    delta: f32,
) {
    let Some(ship) = hauler.ship else {
        return;
    };
    check_orders(world, hauler, sites, false);
    // A coupled freighter holds still.
    if resident && world.get::<Coupling>(ship).is_some() {
        set_velocity_zero(world, ship);
        return;
    }
    let size = native_size(hauler.class);
    let kind = hauler.target();
    let station = stations
        .iter()
        .find(|station| {
            station.kind == kind && sites.contains(&TerminalStocks::key(hauler.sector, kind))
        })
        .copied();
    let plan = station.and_then(|_| haul_plan(kind, hauler.class, size));
    let (Some(station), Some(plan)) = (station, plan) else {
        // Its station is gone.
        if hauler.leg != Leg::Idle {
            hauler.moves.clear();
            depart(world, hauler);
        }
        return;
    };
    let (far, queue, free) = terminal_spot(hauler, others, &station, plan);
    match hauler.phase {
        HaulerPhase::Cruise | HaulerPhase::Wait if hauler.leg == Leg::Idle => {
            hauler.timer += delta;
            if hauler.timer >= 1.0 {
                hauler.timer = 0.0;
                if assign(world, hauler, sites, usize::MAX) {
                    return;
                }
            }
            let place = idle_place(world, hauler.sector, hauler.id, hauler.class);
            let there = cruise(world, ship, hauler.class, stations, place, delta);
            hauler.phase = if there {
                HaulerPhase::Wait
            } else {
                HaulerPhase::Cruise
            };
        }
        HaulerPhase::Cruise => {
            let goal = if free { far } else { queue };
            if cruise(world, ship, hauler.class, stations, goal, delta) {
                hauler.phase = HaulerPhase::Wait;
            }
        }
        HaulerPhase::Wait => {
            let at = world.get::<Position>(ship).map_or(far, |p| p.0);
            if free {
                hauler.phase = if at.distance(far) < 1.0 {
                    HaulerPhase::Turn
                } else {
                    HaulerPhase::Cruise
                };
            } else if at.distance(queue) > 1.0 {
                cruise(world, ship, hauler.class, stations, queue, delta);
            }
        }
        HaulerPhase::Turn => {
            let yaw = wrap(station.yaw + plan.yaw);
            if turn(world, ship, yaw, 0.0, TURN_RATE * delta) {
                hauler.phase = HaulerPhase::Enter;
            }
        }
        HaulerPhase::Enter => {
            if shift(world, ship, station.world(plan.halt), delta) {
                hauler.phase = HaulerPhase::Swap;
                hauler.timer = 0.0;
            }
        }
        HaulerPhase::Swap if resident => exchange(world, hauler, &station, delta),
        HaulerPhase::Swap => {
            hauler.timer += delta;
            if hauler.timer >= AWAY_EXCHANGE_SECONDS {
                exchange_away(world, hauler, &station);
                hauler.phase = HaulerPhase::Leave;
                hauler.timer = 0.0;
            }
        }
        HaulerPhase::Leave => {
            if shift(world, ship, far, delta) {
                depart(world, hauler);
            }
        }
        HaulerPhase::Lost => {}
    }
}

fn set_velocity_zero(world: &mut World, ship: Entity) {
    if let Some(mut velocity) = world.get_mut::<Velocity>(ship) {
        velocity.0 = Vec3::ZERO;
    }
}

/// Whether the ship of a freighter is destroyed or gone.
pub(crate) fn wrecked(world: &World, ship: Entity) -> bool {
    world.get::<EscapePodEjected>(ship).is_some()
        || world
            .get::<ShipState>(ship)
            .is_none_or(|state| state.hull <= 0.0)
}

/// The ship of `hauler` is lost: its containers drift off as loot, the orders
/// it had not loaded go back to the board.
fn lose(world: &mut World, hauler: &mut Hauler, ship: Entity) {
    give_back(world, hauler);
    let mut book = world.resource_mut::<OrderBook>();
    for id in std::mem::take(&mut hauler.orders) {
        book.remove(id);
    }
    for m in std::mem::take(&mut hauler.moves) {
        if let Some((entity, mut container)) = container_by_id(world, m.container) {
            container.link = FreightLink::Free;
            container.unit.phase = ContainerPhase::Floating;
            world.entity_mut(entity).insert(container);
        }
    }
    if world.get_entity(ship).is_ok() {
        release_containers(world, ship);
    }
    hauler.ship = None;
    hauler.phase = HaulerPhase::Lost;
    hauler.leg = Leg::Idle;
    hauler.timer = REPLACE_SECONDS;
}

/// `delta` seconds of all freighters.  Does nothing without [`Haulers`] and an
/// order board.
pub fn advance_haulers(world: &mut World, delta: f32) {
    if world.get_resource::<OrderBook>().is_none() {
        return;
    }
    let Some(mut haulers) = world.remove_resource::<Haulers>() else {
        return;
    };
    let current = world.get_resource::<TestSector>().map(|sector| sector.id);
    let sites = economy_sites(world)
        .into_iter()
        .map(|(sector, kind)| TerminalStocks::key(sector, kind))
        .collect::<BTreeSet<_>>();
    let mut stations = BTreeMap::new();
    let contracts = crate::commands_fleet::economy::contract_others(world);
    for index in 0..haulers.list.len() {
        let mut others = haulers.list.iter().map(Other::of).collect::<Vec<_>>();
        others.extend_from_slice(&contracts);
        let hauler = &mut haulers.list[index];
        if let Some(ship) = hauler.ship
            && wrecked(world, ship)
        {
            lose(world, hauler, ship);
        }
        if hauler.phase == HaulerPhase::Lost {
            hauler.timer -= delta;
            if hauler.timer <= 0.0 {
                hauler.ship = Some(spawn_freighter(
                    world,
                    hauler.id,
                    hauler.sector,
                    hauler.class,
                ));
                hauler.phase = HaulerPhase::Wait;
                hauler.timer = 0.0;
            }
            continue;
        }
        // Every station is in the way, not only those of the economy.
        let near = stations
            .entry(hauler.sector)
            .or_insert_with(|| stations_in(world, hauler.sector));
        let resident = current == Some(hauler.sector);
        advance(world, hauler, &others, &sites, near, resident, delta);
    }
    world.insert_resource(haulers);
}
