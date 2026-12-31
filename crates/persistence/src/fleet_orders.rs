//! Orders of NPC and moored ships (`navpoint_simulation::commands_fleet`), with
//! their progress, and the text form of an order in a queued command.
//!
//! The tables lie outside the versioned migration; they are created on open and
//! only hashed into the save checksum when they hold rows, so older saves load
//! unchanged and without orders.
//!
//! A record is a list of numbers; floats are stored as their bits.  A ship
//! with a haul under way ([`HaulWork`]) has it appended, under its own version.

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_simulation::{
    DockStage, DockState, FleetAction, FleetCounter, FleetOrder, HaulWork, OrderMode, PatrolRoute,
    Reaction, ReactionKind, SectorStore, ShipOrders, Stance, StationRef, SwapMove, Target,
    TargetRequest, Task, stored_orders,
};
use rusqlite::{Connection, OptionalExtension};

use crate::construction::{dock_index, dock_kind};
use crate::flights::{LEGS, PHASES, code, decode};
use crate::{PersistenceError, Result, StableIdRegistry};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS fleet_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    next_ship INTEGER NOT NULL,
    next_ticket INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS ship_fleet_orders (
    ship_id TEXT PRIMARY KEY,
    data TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS inactive_fleet_orders (
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    data TEXT NOT NULL,
    PRIMARY KEY (numeric_sector_id, npc_ordinal)
);";

/// The tables with their row order, for the checksum.
pub(crate) const TABLES: [(&str, &str); 3] = [
    ("fleet_state", "id"),
    ("ship_fleet_orders", "ship_id"),
    ("inactive_fleet_orders", "numeric_sector_id, npc_ordinal"),
];

/// First number of a ship's record.
const VERSION: u32 = 1;
/// The same with the haul of the ship behind its tasks.
const VERSION_HAUL: u32 = 2;

fn damaged() -> PersistenceError {
    PersistenceError::InvalidState("damaged ship orders".to_string())
}

#[derive(Default)]
struct Writer(Vec<u32>);

impl Writer {
    fn number(&mut self, value: u32) {
        self.0.push(value);
    }

    fn vector(&mut self, value: Vec3) {
        self.0.extend(value.to_array().map(f32::to_bits));
    }

    fn station(&mut self, station: StationRef) {
        self.number(station.sector);
        self.vector(station.position);
    }

    fn target(&mut self, target: Target) {
        match target {
            Target::Ship(id) => {
                self.number(0);
                self.number(id);
            }
            Target::Station(station) => {
                self.number(1);
                self.station(station);
            }
        }
    }

    fn order<T: Copy>(&mut self, order: FleetOrder<T>, target: &mut impl FnMut(&mut Self, T)) {
        match order {
            FleetOrder::FlyTo { sector, point } => {
                self.number(0);
                self.number(sector);
                self.vector(point);
            }
            FleetOrder::Dock { station } => {
                self.number(1);
                self.station(station);
            }
            FleetOrder::Wait => self.number(2),
            FleetOrder::Patrol { sector, route } => {
                self.number(3);
                self.number(sector);
                self.number(u32::from(route.count));
                for &point in route.points() {
                    self.vector(point);
                }
            }
            FleetOrder::Guard { target: at } => {
                self.number(4);
                target(self, at);
            }
            FleetOrder::Escort { target: at } => {
                self.number(5);
                target(self, at);
            }
            FleetOrder::Attack { target: at } => {
                self.number(6);
                target(self, at);
            }
            FleetOrder::Flee => self.number(7),
            FleetOrder::Haul { sector } => {
                self.number(8);
                self.number(sector);
            }
            FleetOrder::Trade { sector } => {
                self.number(9);
                self.number(sector);
            }
            FleetOrder::Mine { sector, asteroid } => {
                self.number(10);
                self.number(sector);
                self.number(asteroid);
            }
            FleetOrder::Gas { sector, cloud } => {
                self.number(11);
                self.number(sector);
                self.number(cloud);
            }
        }
    }

    fn haul(&mut self, haul: &HaulWork) {
        self.number(haul.sector);
        self.number(code(&LEGS, haul.leg));
        self.number(code(&PHASES, haul.phase));
        self.number(haul.timer.to_bits());
        self.number(dock_index(haul.source));
        self.number(dock_index(haul.dest));
        self.number(haul.orders.len() as u32);
        for &order in &haul.orders {
            self.number(order);
        }
        self.number(haul.moves.len() as u32);
        for m in &haul.moves {
            self.number(m.container);
            self.number(u32::from(m.berth));
            self.number(u32::from(m.cell));
            self.number(u32::from(m.quarter));
            self.number(u32::from(m.to_station));
            self.number(m.done.to_bits());
        }
    }

    fn finish(self) -> String {
        self.0
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

struct Reader(std::vec::IntoIter<u32>);

impl Reader {
    fn new(data: &str) -> Result<Self> {
        let numbers = data
            .split(',')
            .map(|word| word.parse::<u32>().map_err(|_| damaged()))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self(numbers.into_iter()))
    }

    fn number(&mut self) -> Result<u32> {
        self.0.next().ok_or_else(damaged)
    }

    fn flag(&mut self) -> Result<bool> {
        match self.number()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(damaged()),
        }
    }

    fn vector(&mut self) -> Result<Vec3> {
        let vector = Vec3::new(
            f32::from_bits(self.number()?),
            f32::from_bits(self.number()?),
            f32::from_bits(self.number()?),
        );
        if vector.is_finite() {
            Ok(vector)
        } else {
            Err(damaged())
        }
    }

    fn station(&mut self) -> Result<StationRef> {
        Ok(StationRef {
            sector: self.number()?,
            position: self.vector()?,
        })
    }

    fn target(&mut self) -> Result<Target> {
        match self.number()? {
            0 => Ok(Target::Ship(self.number()?)),
            1 => Ok(Target::Station(self.station()?)),
            _ => Err(damaged()),
        }
    }

    fn order<T>(
        &mut self,
        target: &mut impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<FleetOrder<T>> {
        Ok(match self.number()? {
            0 => FleetOrder::FlyTo {
                sector: self.number()?,
                point: self.vector()?,
            },
            1 => FleetOrder::Dock {
                station: self.station()?,
            },
            2 => FleetOrder::Wait,
            3 => {
                let sector = self.number()?;
                let count = self.number()? as usize;
                if count > navpoint_simulation::PATROL_POINTS {
                    return Err(damaged());
                }
                let points = (0..count)
                    .map(|_| self.vector())
                    .collect::<Result<Vec<_>>>()?;
                FleetOrder::Patrol {
                    sector,
                    route: PatrolRoute::new(&points).ok_or_else(damaged)?,
                }
            }
            4 => FleetOrder::Guard {
                target: target(self)?,
            },
            5 => FleetOrder::Escort {
                target: target(self)?,
            },
            6 => FleetOrder::Attack {
                target: target(self)?,
            },
            7 => FleetOrder::Flee,
            8 => FleetOrder::Haul {
                sector: self.number()?,
            },
            9 => FleetOrder::Trade {
                sector: self.number()?,
            },
            10 => FleetOrder::Mine {
                sector: self.number()?,
                asteroid: self.number()?,
            },
            11 => FleetOrder::Gas {
                sector: self.number()?,
                cloud: self.number()?,
            },
            _ => return Err(damaged()),
        })
    }

    fn finite(&mut self) -> Result<f32> {
        let value = f32::from_bits(self.number()?);
        if value.is_finite() {
            Ok(value)
        } else {
            Err(damaged())
        }
    }

    fn small(&mut self) -> Result<u8> {
        u8::try_from(self.number()?).map_err(|_| damaged())
    }

    fn haul(&mut self) -> Result<HaulWork> {
        let mut haul = HaulWork::new(self.number()?);
        haul.leg = decode(&LEGS, self.number()?)?;
        haul.phase = decode(&PHASES, self.number()?)?;
        haul.timer = self.finite()?;
        haul.source = dock_kind(self.number()?)?;
        haul.dest = dock_kind(self.number()?)?;
        for _ in 0..self.number()? {
            haul.orders.push(self.number()?);
        }
        for _ in 0..self.number()? {
            haul.moves.push(SwapMove {
                container: self.number()?,
                berth: self.small()?,
                cell: self.small()?,
                quarter: self.small()?,
                to_station: self.flag()?,
                done: self.finite()?,
            });
        }
        Ok(haul)
    }

    fn finish(mut self) -> Result<()> {
        match self.0.next() {
            None => Ok(()),
            Some(_) => Err(damaged()),
        }
    }
}

fn stance_number(stance: Option<Stance>) -> u32 {
    match stance {
        None => 0,
        Some(Stance::Peaceful) => 1,
        Some(Stance::Defensive) => 2,
        Some(Stance::Aggressive) => 3,
    }
}

fn parse_stance(number: u32) -> Result<Option<Stance>> {
    Ok(match number {
        0 => None,
        1 => Some(Stance::Peaceful),
        2 => Some(Stance::Defensive),
        3 => Some(Stance::Aggressive),
        _ => return Err(damaged()),
    })
}

fn encode_orders(orders: &ShipOrders) -> String {
    let mut out = Writer::default();
    out.number(if orders.haul.is_some() {
        VERSION_HAUL
    } else {
        VERSION
    });
    out.number(orders.id);
    out.number(stance_number(orders.stance));
    out.number(u32::from(orders.holds));
    out.number(u32::from(orders.hold.is_some()));
    if let Some(hold) = orders.hold {
        out.vector(hold);
    }
    out.number(u32::from(orders.dock.is_some()));
    if let Some(dock) = orders.dock {
        out.station(dock.station);
        out.number(dock.ticket);
        let (tag, value) = match dock.stage {
            DockStage::Waiting { slot } => (0, slot.map_or(0, |slot| u32::from(slot) + 1)),
            DockStage::Approach { berth } => (1, berth),
            DockStage::Entering { berth } => (2, berth),
            DockStage::Docked { berth } => (3, berth),
            DockStage::Leaving { berth } => (4, berth),
        };
        out.number(tag);
        out.number(value);
    }
    out.number(u32::from(orders.reaction.is_some()));
    if let Some(reaction) = orders.reaction {
        out.number(match reaction.kind {
            ReactionKind::Retreat => 0,
            ReactionKind::Flee => 1,
            ReactionKind::Engage => 2,
        });
        out.number(u32::from(reaction.target.is_some()));
        if let Some(target) = reaction.target {
            out.target(target);
        }
        out.vector(reaction.anchor);
    }
    out.number(orders.tasks.len() as u32);
    for task in &orders.tasks {
        out.order(task.order, &mut Writer::target);
        out.number(task.step);
        out.number(u32::from(task.seen));
        // Only an order which older saves do not know has a buffer.
        if matches!(task.order, FleetOrder::Gas { .. }) {
            out.number(task.buffer.to_bits());
        }
    }
    if let Some(haul) = &orders.haul {
        out.haul(haul);
    }
    out.finish()
}

fn decode_orders(data: &str) -> Result<ShipOrders> {
    let mut input = Reader::new(data)?;
    let version = input.number()?;
    if version != VERSION && version != VERSION_HAUL {
        return Err(damaged());
    }
    let mut orders = ShipOrders::new(input.number()?);
    orders.stance = parse_stance(input.number()?)?;
    orders.holds = input.flag()?;
    if input.flag()? {
        orders.hold = Some(input.vector()?);
    }
    if input.flag()? {
        let station = input.station()?;
        let ticket = input.number()?;
        let tag = input.number()?;
        let value = input.number()?;
        let stage = match tag {
            0 => DockStage::Waiting {
                slot: match value.checked_sub(1) {
                    Some(slot) => Some(u8::try_from(slot).map_err(|_| damaged())?),
                    None => None,
                },
            },
            1 => DockStage::Approach { berth: value },
            2 => DockStage::Entering { berth: value },
            3 => DockStage::Docked { berth: value },
            4 => DockStage::Leaving { berth: value },
            _ => return Err(damaged()),
        };
        orders.dock = Some(DockState {
            station,
            stage,
            ticket,
        });
    }
    if input.flag()? {
        let kind = match input.number()? {
            0 => ReactionKind::Retreat,
            1 => ReactionKind::Flee,
            2 => ReactionKind::Engage,
            _ => return Err(damaged()),
        };
        let target = if input.flag()? {
            Some(input.target()?)
        } else {
            None
        };
        orders.reaction = Some(Reaction {
            kind,
            target,
            anchor: input.vector()?,
        });
    }
    let count = input.number()? as usize;
    if count > navpoint_simulation::MAX_TASKS {
        return Err(damaged());
    }
    for _ in 0..count {
        let order = input.order(&mut Reader::target)?;
        let step = input.number()?;
        let seen = input.flag()?;
        let buffer = if matches!(order, FleetOrder::Gas { .. }) {
            input.finite()?
        } else {
            0.0
        };
        orders.tasks.push(Task {
            order,
            step,
            seen,
            buffer,
        });
    }
    if version == VERSION_HAUL {
        orders.haul = Some(Box::new(input.haul()?));
    }
    input.finish()?;
    Ok(orders)
}

/// A queued action as text; a target ship is named separately.
pub(crate) fn encode_action(action: FleetAction) -> (String, Option<Entity>) {
    let mut out = Writer::default();
    let mut ship = None;
    match action {
        FleetAction::Order { order, mode } => {
            out.number(0);
            out.number(match mode {
                OrderMode::Replace => 0,
                OrderMode::Append => 1,
                OrderMode::Interrupt => 2,
            });
            out.order(order, &mut |out: &mut Writer, target| match target {
                TargetRequest::Ship(entity) => {
                    out.number(0);
                    ship = Some(entity);
                }
                TargetRequest::Station(station) => {
                    out.number(1);
                    out.station(station);
                }
            });
        }
        FleetAction::Stance(stance) => {
            out.number(1);
            out.number(stance_number(stance));
        }
        FleetAction::Release => out.number(2),
    }
    (out.finish(), ship)
}

pub(crate) fn decode_action(data: &str, ship: Option<Entity>) -> Result<FleetAction> {
    let mut input = Reader::new(data)?;
    let action = match input.number()? {
        0 => {
            let mode = match input.number()? {
                0 => OrderMode::Replace,
                1 => OrderMode::Append,
                2 => OrderMode::Interrupt,
                _ => return Err(damaged()),
            };
            let order = input.order(&mut |input: &mut Reader| match input.number()? {
                0 => ship.map(TargetRequest::Ship).ok_or_else(damaged),
                1 => Ok(TargetRequest::Station(input.station()?)),
                _ => Err(damaged()),
            })?;
            FleetAction::Order { order, mode }
        }
        1 => FleetAction::Stance(parse_stance(input.number()?)?),
        2 => FleetAction::Release,
        _ => return Err(damaged()),
    };
    input.finish()?;
    Ok(action)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct FleetSnapshot {
    /// Next ship number and next waiting number.
    counter: Option<(u32, u32)>,
    ships: Vec<(String, String)>,
    /// Sector, place among its ships, record.
    stored: Vec<(u32, u32, String)>,
}

impl FleetSnapshot {
    pub fn capture(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Self {
        let mut ships = saved
            .iter()
            .filter_map(|&ship_id| {
                let orders = world.get::<ShipOrders>(ids.entity(ship_id)?)?;
                Some((ship_id.to_string(), encode_orders(orders)))
            })
            .collect::<Vec<_>>();
        ships.sort();
        let mut stored = stored_orders(world)
            .into_iter()
            .map(|(sector, place, orders)| (sector, place as u32, encode_orders(orders)))
            .collect::<Vec<_>>();
        stored.sort();
        Self {
            counter: world
                .get_resource::<FleetCounter>()
                .map(|counter| (counter.next_ship, counter.next_ticket)),
            ships,
            stored,
        }
    }

    /// Call after the ships of all sectors are restored.
    pub fn restore(&self, world: &mut World, ids: &StableIdRegistry) -> Result<()> {
        if let Some((next_ship, next_ticket)) = self.counter {
            world.insert_resource(FleetCounter {
                next_ship,
                next_ticket,
            });
        }
        for (ship_id, data) in &self.ships {
            let ship = ids
                .entity(ship_id)
                .ok_or_else(|| PersistenceError::MissingStableId(ship_id.clone()))?;
            world.entity_mut(ship).insert(decode_orders(data)?);
        }
        for (sector, place, data) in &self.stored {
            let orders = decode_orders(data)?;
            let mut store = world
                .get_resource_mut::<SectorStore>()
                .ok_or_else(damaged)?;
            let npc = store
                .sectors
                .get_mut(sector)
                .and_then(|sector| sector.npcs.get_mut(*place as usize))
                .ok_or_else(damaged)?;
            npc.fleet = Some(Box::new(orders));
        }
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        if let Some((next_ship, next_ticket)) = self.counter {
            connection.execute(
                "INSERT INTO fleet_state(id, next_ship, next_ticket) VALUES (1, ?1, ?2)",
                rusqlite::params![next_ship, next_ticket],
            )?;
        }
        for (ship_id, data) in &self.ships {
            connection.execute(
                "INSERT INTO ship_fleet_orders(ship_id, data) VALUES (?1, ?2)",
                rusqlite::params![ship_id, data],
            )?;
        }
        for (sector, place, data) in &self.stored {
            connection.execute(
                "INSERT INTO inactive_fleet_orders(numeric_sector_id, npc_ordinal, data) VALUES (?1, ?2, ?3)",
                rusqlite::params![sector, place, data],
            )?;
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        let counter = connection
            .query_row(
                "SELECT next_ship, next_ticket FROM fleet_state WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let mut statement =
            connection.prepare("SELECT ship_id, data FROM ship_fleet_orders ORDER BY ship_id")?;
        let ships = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut statement = connection.prepare(
            "SELECT numeric_sector_id, npc_ordinal, data FROM inactive_fleet_orders ORDER BY numeric_sector_id, npc_ordinal",
        )?;
        let stored = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self {
            counter,
            ships,
            stored,
        })
    }
}
