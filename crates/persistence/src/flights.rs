//! Flights and orders: the order board, the freighters with their phase and
//! the containers they have under way, and the trade flights of NPC ships.
//! The ships themselves and the containers are saved like all others; where a
//! freighter halts follows from its class and the station.
//!
//! The tables lie outside the versioned migration; they are created on open and
//! only hashed into the save checksum when they hold rows, so older saves load
//! unchanged: without order board and freighters.

use bevy_ecs::prelude::{Entity, World};
use navpoint_simulation::{
    CARGO_CLASSES, Carrier, Freighter, Hauler, HaulerPhase, Haulers, Leg, NpcTradePhase, NpcTrader,
    Order, OrderBook, OrderState, SHIP_CLASSES, SwapMove, good_by_id,
};
use rusqlite::{Connection, OptionalExtension};

use crate::construction::{dock_index, dock_kind};
use crate::{PersistenceError, Result, StableIdRegistry};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS flight_boards (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    freighters INTEGER NOT NULL,
    orders INTEGER NOT NULL,
    last_order INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS flight_orders (
    id INTEGER PRIMARY KEY,
    sector INTEGER NOT NULL,
    good TEXT NOT NULL,
    amount INTEGER NOT NULL,
    from_station INTEGER NOT NULL,
    to_station INTEGER NOT NULL,
    state INTEGER NOT NULL,
    carrier INTEGER NOT NULL,
    carrier_value INTEGER NOT NULL,
    created INTEGER NOT NULL,
    container INTEGER
);
CREATE TABLE IF NOT EXISTS flight_haulers (
    id INTEGER PRIMARY KEY,
    sector INTEGER NOT NULL,
    class_id TEXT NOT NULL,
    ship_id TEXT,
    phase INTEGER NOT NULL,
    leg INTEGER NOT NULL,
    timer INTEGER NOT NULL,
    source INTEGER NOT NULL,
    dest INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS flight_hauler_orders (
    hauler INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    order_id INTEGER NOT NULL,
    PRIMARY KEY(hauler, ordinal)
);
CREATE TABLE IF NOT EXISTS flight_hauler_moves (
    hauler INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    container INTEGER NOT NULL,
    berth INTEGER NOT NULL,
    cell INTEGER NOT NULL,
    quarter INTEGER NOT NULL,
    to_station INTEGER NOT NULL,
    done INTEGER NOT NULL,
    PRIMARY KEY(hauler, ordinal)
);
CREATE TABLE IF NOT EXISTS flight_ships (
    ship_id TEXT PRIMARY KEY,
    hauler INTEGER NOT NULL,
    sector INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS flight_traders (
    ship_id TEXT PRIMARY KEY,
    home_sector INTEGER NOT NULL,
    sell_sector INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    phase INTEGER NOT NULL,
    arrival_radius INTEGER NOT NULL,
    speed INTEGER NOT NULL
);";

/// The tables with their order, for the checksum and for clearing.
pub(crate) const TABLES: [(&str, &str); 7] = [
    ("flight_boards", "id"),
    ("flight_orders", "id"),
    ("flight_haulers", "id"),
    ("flight_hauler_orders", "hauler, ordinal"),
    ("flight_hauler_moves", "hauler, ordinal"),
    ("flight_ships", "ship_id"),
    ("flight_traders", "ship_id"),
];

pub(crate) const PHASES: [HaulerPhase; 7] = [
    HaulerPhase::Cruise,
    HaulerPhase::Wait,
    HaulerPhase::Turn,
    HaulerPhase::Enter,
    HaulerPhase::Swap,
    HaulerPhase::Leave,
    HaulerPhase::Lost,
];
pub(crate) const LEGS: [Leg; 3] = [Leg::Idle, Leg::Source, Leg::Dest];
const TRADE_PHASES: [NpcTradePhase; 4] = [
    NpcTradePhase::GoToBuyStation,
    NpcTradePhase::GoToOutboundGate,
    NpcTradePhase::GoToSellStation,
    NpcTradePhase::GoToReturnGate,
];

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid flight or order".to_string())
}

pub(crate) fn code<T: PartialEq>(all: &[T], value: T) -> u32 {
    all.iter()
        .position(|other| *other == value)
        .unwrap_or_default() as u32
}

pub(crate) fn decode<T: Copy>(all: &[T], code: u32) -> Result<T> {
    all.get(code as usize).copied().ok_or_else(invalid)
}

/// State and carrier of an order as three numbers.
fn encode_state(state: OrderState) -> Result<(u32, u32, i64)> {
    let carrier = |carrier| -> Result<(u32, i64)> {
        let wide = |value: u64| i64::try_from(value).map_err(|_| invalid());
        Ok(match carrier {
            Carrier::Timed { arrives } => (1, wide(arrives)?),
            Carrier::Hauler(id) => (2, i64::from(id)),
            Carrier::Player { until } => (3, wide(until)?),
        })
    };
    Ok(match state {
        OrderState::Waiting => (0, 0, 0),
        OrderState::Ready => (1, 0, 0),
        OrderState::Assigned(by) => {
            let (kind, value) = carrier(by)?;
            (2, kind, value)
        }
        OrderState::Underway(by) => {
            let (kind, value) = carrier(by)?;
            (3, kind, value)
        }
    })
}

fn decode_state(state: u32, kind: u32, value: i64) -> Result<OrderState> {
    let carrier = || -> Result<Carrier> {
        let value = u64::try_from(value).map_err(|_| invalid())?;
        Ok(match kind {
            1 => Carrier::Timed { arrives: value },
            2 => Carrier::Hauler(u32::try_from(value).map_err(|_| invalid())?),
            3 => Carrier::Player { until: value },
            _ => return Err(invalid()),
        })
    };
    Ok(match (state, kind) {
        (0, 0) => OrderState::Waiting,
        (1, 0) => OrderState::Ready,
        (2, _) => OrderState::Assigned(carrier()?),
        (3, _) => OrderState::Underway(carrier()?),
        _ => return Err(invalid()),
    })
}

#[derive(Debug, Clone, PartialEq)]
struct OrderRow {
    id: u32,
    sector: u32,
    good: String,
    amount: u32,
    from: u32,
    to: u32,
    state: (u32, u32, i64),
    created: i64,
    container: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
struct MoveRow {
    container: u32,
    berth: u8,
    cell: u8,
    quarter: u8,
    to_station: bool,
    done: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct HaulerRow {
    id: u32,
    sector: u32,
    class_id: String,
    ship_id: Option<String>,
    phase: u32,
    leg: u32,
    timer: u32,
    source: u32,
    dest: u32,
    orders: Vec<u32>,
    moves: Vec<MoveRow>,
}

#[derive(Debug, Clone, PartialEq)]
struct ShipRow {
    ship_id: String,
    hauler: u32,
    sector: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct TraderRow {
    ship_id: String,
    home_sector: u32,
    sell_sector: u32,
    cargo_id: String,
    quantity: u32,
    phase: u32,
    arrival_radius: u32,
    speed: u32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct FlightSnapshot {
    /// Whether there are freighters, and an order board with its last number.
    freighters: bool,
    board: Option<u32>,
    orders: Vec<OrderRow>,
    haulers: Vec<HaulerRow>,
    ships: Vec<ShipRow>,
    traders: Vec<TraderRow>,
}

impl FlightSnapshot {
    /// The flights of the `saved` ships and all orders.
    pub fn capture(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Result<Self> {
        let stable = |ship: Entity| {
            ids.entity_id(ship)
                .filter(|id| saved.contains(id))
                .map(str::to_string)
                .ok_or_else(|| {
                    PersistenceError::InvalidState("a freighter is not saved".to_string())
                })
        };
        let mut found = Self::default();
        if let Some(book) = world.get_resource::<OrderBook>() {
            found.board = Some(book.last_id);
            for order in &book.orders {
                found.orders.push(OrderRow {
                    id: order.id,
                    sector: order.sector,
                    good: order.good.to_string(),
                    amount: order.amount,
                    from: dock_index(order.from),
                    to: dock_index(order.to),
                    state: encode_state(order.state)?,
                    created: i64::try_from(order.created).map_err(|_| invalid())?,
                    container: order.container,
                });
            }
        }
        if let Some(haulers) = world.get_resource::<Haulers>() {
            found.freighters = true;
            for hauler in &haulers.list {
                found.haulers.push(HaulerRow {
                    id: hauler.id,
                    sector: hauler.sector,
                    class_id: hauler.class.as_str().to_string(),
                    ship_id: hauler.ship.map(stable).transpose()?,
                    phase: code(&PHASES, hauler.phase),
                    leg: code(&LEGS, hauler.leg),
                    timer: hauler.timer.to_bits(),
                    source: dock_index(hauler.source),
                    dest: dock_index(hauler.dest),
                    orders: hauler.orders.clone(),
                    moves: hauler
                        .moves
                        .iter()
                        .map(|m| MoveRow {
                            container: m.container,
                            berth: m.berth,
                            cell: m.cell,
                            quarter: m.quarter,
                            to_station: m.to_station,
                            done: m.done.to_bits(),
                        })
                        .collect(),
                });
            }
        }
        for &ship_id in saved {
            let Some(ship) = ids.entity(ship_id) else {
                continue;
            };
            if let Some(freighter) = world.get::<Freighter>(ship) {
                found.ships.push(ShipRow {
                    ship_id: ship_id.to_string(),
                    hauler: freighter.id,
                    sector: freighter.sector,
                });
            }
            if let Some(trader) = world.get::<NpcTrader>(ship) {
                found.traders.push(TraderRow {
                    ship_id: ship_id.to_string(),
                    home_sector: trader.home_sector,
                    sell_sector: trader.sell_sector,
                    cargo_id: trader.cargo_id.to_string(),
                    quantity: trader.quantity.to_bits(),
                    phase: code(&TRADE_PHASES, trader.phase),
                    arrival_radius: trader.arrival_radius.to_bits(),
                    speed: trader.speed.to_bits(),
                });
            }
        }
        found.ships.sort_by(|a, b| a.ship_id.cmp(&b.ship_id));
        found.traders.sort_by(|a, b| a.ship_id.cmp(&b.ship_id));
        Ok(found)
    }

    /// Call once the ships are restored and before those of other sectors are
    /// hidden.
    pub fn restore(&self, world: &mut World, ids: &StableIdRegistry) -> Result<()> {
        let ship = |id: &str| {
            ids.entity(id)
                .ok_or_else(|| PersistenceError::MissingStableId(id.to_string()))
        };
        world.remove_resource::<OrderBook>();
        world.remove_resource::<Haulers>();
        if let Some(last_id) = self.board {
            let orders = self
                .orders
                .iter()
                .map(|row| {
                    Ok(Order {
                        id: row.id,
                        sector: row.sector,
                        good: good_by_id(&row.good).ok_or_else(invalid)?.id,
                        amount: row.amount,
                        from: dock_kind(row.from)?,
                        to: dock_kind(row.to)?,
                        state: decode_state(row.state.0, row.state.1, row.state.2)?,
                        created: u64::try_from(row.created).map_err(|_| invalid())?,
                        container: row.container,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            if orders.windows(2).any(|pair| pair[0].id >= pair[1].id)
                || orders.last().is_some_and(|order| order.id > last_id)
            {
                return Err(invalid());
            }
            world.insert_resource(OrderBook { last_id, orders });
        }
        if self.freighters {
            let list = self
                .haulers
                .iter()
                .map(|row| {
                    let class = SHIP_CLASSES
                        .iter()
                        .find(|class| class.id.as_str() == row.class_id)
                        .ok_or_else(|| PersistenceError::UnknownContentId(row.class_id.clone()))?;
                    let timer = f32::from_bits(row.timer);
                    if !timer.is_finite() {
                        return Err(invalid());
                    }
                    Ok(Hauler {
                        id: row.id,
                        sector: row.sector,
                        class: class.id,
                        ship: row.ship_id.as_deref().map(ship).transpose()?,
                        phase: decode(&PHASES, row.phase)?,
                        leg: decode(&LEGS, row.leg)?,
                        timer,
                        source: dock_kind(row.source)?,
                        dest: dock_kind(row.dest)?,
                        orders: row.orders.clone(),
                        moves: row
                            .moves
                            .iter()
                            .map(|m| SwapMove {
                                container: m.container,
                                berth: m.berth,
                                cell: m.cell,
                                quarter: m.quarter,
                                to_station: m.to_station,
                                done: f32::from_bits(m.done),
                            })
                            .collect(),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            world.insert_resource(Haulers { list });
        }
        for row in &self.ships {
            world.entity_mut(ship(&row.ship_id)?).insert(Freighter {
                id: row.hauler,
                sector: row.sector,
            });
        }
        for row in &self.traders {
            let trader = NpcTrader {
                home_sector: row.home_sector,
                sell_sector: row.sell_sector,
                cargo_id: CARGO_CLASSES
                    .iter()
                    .find(|class| class.id == row.cargo_id)
                    .ok_or_else(|| PersistenceError::UnknownContentId(row.cargo_id.clone()))?
                    .id,
                quantity: f32::from_bits(row.quantity),
                phase: decode(&TRADE_PHASES, row.phase)?,
                arrival_radius: f32::from_bits(row.arrival_radius),
                speed: f32::from_bits(row.speed),
            };
            world.entity_mut(ship(&row.ship_id)?).insert(trader);
        }
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        if self.freighters || self.board.is_some() {
            connection.execute(
                "INSERT INTO flight_boards(id, freighters, orders, last_order) VALUES (1, ?1, ?2, ?3)",
                rusqlite::params![
                    self.freighters,
                    self.board.is_some(),
                    self.board.unwrap_or(0)
                ],
            )?;
        }
        for order in &self.orders {
            connection.execute(
                "INSERT INTO flight_orders(id, sector, good, amount, from_station, to_station, state, carrier, carrier_value, created, container) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    order.id,
                    order.sector,
                    order.good,
                    order.amount,
                    order.from,
                    order.to,
                    order.state.0,
                    order.state.1,
                    order.state.2,
                    order.created,
                    order.container
                ],
            )?;
        }
        for hauler in &self.haulers {
            connection.execute(
                "INSERT INTO flight_haulers(id, sector, class_id, ship_id, phase, leg, timer, source, dest) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    hauler.id,
                    hauler.sector,
                    hauler.class_id,
                    hauler.ship_id,
                    hauler.phase,
                    hauler.leg,
                    hauler.timer,
                    hauler.source,
                    hauler.dest
                ],
            )?;
            for (ordinal, order) in hauler.orders.iter().enumerate() {
                connection.execute(
                    "INSERT INTO flight_hauler_orders(hauler, ordinal, order_id) VALUES (?1, ?2, ?3)",
                    rusqlite::params![hauler.id, ordinal as u32, order],
                )?;
            }
            for (ordinal, m) in hauler.moves.iter().enumerate() {
                connection.execute(
                    "INSERT INTO flight_hauler_moves(hauler, ordinal, container, berth, cell, quarter, to_station, done) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        hauler.id,
                        ordinal as u32,
                        m.container,
                        m.berth,
                        m.cell,
                        m.quarter,
                        m.to_station,
                        m.done
                    ],
                )?;
            }
        }
        for ship in &self.ships {
            connection.execute(
                "INSERT INTO flight_ships(ship_id, hauler, sector) VALUES (?1, ?2, ?3)",
                rusqlite::params![ship.ship_id, ship.hauler, ship.sector],
            )?;
        }
        for trader in &self.traders {
            connection.execute(
                "INSERT INTO flight_traders(ship_id, home_sector, sell_sector, cargo_id, quantity, phase, arrival_radius, speed) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                rusqlite::params![
                    trader.ship_id,
                    trader.home_sector,
                    trader.sell_sector,
                    trader.cargo_id,
                    trader.quantity,
                    trader.phase,
                    trader.arrival_radius,
                    trader.speed
                ],
            )?;
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        fn all<T>(
            connection: &Connection,
            sql: &str,
            row: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
        ) -> Result<Vec<T>> {
            let mut statement = connection.prepare(sql)?;
            let rows = statement.query_map([], row)?;
            Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
        }
        let boards = connection
            .query_row(
                "SELECT freighters, orders, last_order FROM flight_boards WHERE id = 1",
                [],
                |row| {
                    Ok((
                        row.get::<_, bool>(0)?,
                        row.get::<_, bool>(1)?,
                        row.get::<_, u32>(2)?,
                    ))
                },
            )
            .optional()?;
        let orders = all(
            connection,
            "SELECT id, sector, good, amount, from_station, to_station, state, carrier, carrier_value, created, container FROM flight_orders ORDER BY id",
            |row| {
                Ok(OrderRow {
                    id: row.get(0)?,
                    sector: row.get(1)?,
                    good: row.get(2)?,
                    amount: row.get(3)?,
                    from: row.get(4)?,
                    to: row.get(5)?,
                    state: (row.get(6)?, row.get(7)?, row.get(8)?),
                    created: row.get(9)?,
                    container: row.get(10)?,
                })
            },
        )?;
        let mut haulers = all(
            connection,
            "SELECT id, sector, class_id, ship_id, phase, leg, timer, source, dest FROM flight_haulers ORDER BY id",
            |row| {
                Ok(HaulerRow {
                    id: row.get(0)?,
                    sector: row.get(1)?,
                    class_id: row.get(2)?,
                    ship_id: row.get(3)?,
                    phase: row.get(4)?,
                    leg: row.get(5)?,
                    timer: row.get(6)?,
                    source: row.get(7)?,
                    dest: row.get(8)?,
                    orders: Vec::new(),
                    moves: Vec::new(),
                })
            },
        )?;
        for (hauler, order) in all(
            connection,
            "SELECT hauler, order_id FROM flight_hauler_orders ORDER BY hauler, ordinal",
            |row| Ok((row.get::<_, u32>(0)?, row.get(1)?)),
        )? {
            haulers
                .iter_mut()
                .find(|row| row.id == hauler)
                .ok_or_else(invalid)?
                .orders
                .push(order);
        }
        for (hauler, moved) in all(
            connection,
            "SELECT hauler, container, berth, cell, quarter, to_station, done FROM flight_hauler_moves ORDER BY hauler, ordinal",
            |row| {
                Ok((
                    row.get::<_, u32>(0)?,
                    MoveRow {
                        container: row.get(1)?,
                        berth: row.get(2)?,
                        cell: row.get(3)?,
                        quarter: row.get(4)?,
                        to_station: row.get(5)?,
                        done: row.get(6)?,
                    },
                ))
            },
        )? {
            haulers
                .iter_mut()
                .find(|row| row.id == hauler)
                .ok_or_else(invalid)?
                .moves
                .push(moved);
        }
        Ok(Self {
            freighters: boards.is_some_and(|(freighters, ..)| freighters),
            board: boards.and_then(|(_, orders, last)| orders.then_some(last)),
            orders,
            haulers,
            ships: all(
                connection,
                "SELECT ship_id, hauler, sector FROM flight_ships ORDER BY ship_id",
                |row| {
                    Ok(ShipRow {
                        ship_id: row.get(0)?,
                        hauler: row.get(1)?,
                        sector: row.get(2)?,
                    })
                },
            )?,
            traders: all(
                connection,
                "SELECT ship_id, home_sector, sell_sector, cargo_id, quantity, phase, arrival_radius, speed FROM flight_traders ORDER BY ship_id",
                |row| {
                    Ok(TraderRow {
                        ship_id: row.get(0)?,
                        home_sector: row.get(1)?,
                        sell_sector: row.get(2)?,
                        cargo_id: row.get(3)?,
                        quantity: row.get(4)?,
                        phase: row.get(5)?,
                        arrival_radius: row.get(6)?,
                        speed: row.get(7)?,
                    })
                },
            )?,
        })
    }
}
