//! Shields which are not full: their charge and the delay before they
//! recharge, of the ships of the loaded and of other sectors.  What else
//! makes up a shield follows from the ship, and full shields have no row.
//!
//! The tables lie outside the versioned migration; they are created on open and
//! only hashed into the save checksum when they hold rows, so older saves load
//! unchanged and with full shields.

use bevy_ecs::prelude::World;
use navpoint_simulation::{SectorStore, ShieldState};
use rusqlite::Connection;

use crate::{PersistenceError, Result, StableIdRegistry};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS ship_shields (
    ship_id TEXT PRIMARY KEY,
    current_bits INTEGER NOT NULL,
    delay_bits INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS inactive_ship_shields (
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    current_bits INTEGER NOT NULL,
    delay_bits INTEGER NOT NULL,
    PRIMARY KEY (numeric_sector_id, npc_ordinal)
);";

/// The tables with their row order, for the checksum.
pub(crate) const TABLES: [(&str, &str); 2] = [
    ("ship_shields", "ship_id"),
    ("inactive_ship_shields", "numeric_sector_id, npc_ordinal"),
];

/// Bits of charge and delay, `None` for a full shield.
fn worn(shield: &ShieldState) -> Option<[u32; 2]> {
    (shield.current != shield.max || shield.delay_remaining != 0.0)
        .then(|| [shield.current.to_bits(), shield.delay_remaining.to_bits()])
}

fn set(shield: &mut ShieldState, [current, delay]: [u32; 2]) -> Result<()> {
    let (current, delay) = (f32::from_bits(current), f32::from_bits(delay));
    let valid = |value: f32| value.is_finite() && value >= 0.0;
    if !valid(current) || !valid(delay) || current > shield.max {
        return Err(damaged());
    }
    shield.current = current;
    shield.delay_remaining = delay;
    Ok(())
}

fn damaged() -> PersistenceError {
    PersistenceError::InvalidState("damaged shield state".to_string())
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ShieldSnapshot {
    ships: Vec<(String, [u32; 2])>,
    /// Sector, place among its ships, charge and delay.
    stored: Vec<(u32, u32, [u32; 2])>,
}

impl ShieldSnapshot {
    pub fn capture(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Self {
        let mut ships = saved
            .iter()
            .filter_map(|&ship_id| {
                let shield = world.get::<ShieldState>(ids.entity(ship_id)?)?;
                Some((ship_id.to_string(), worn(shield)?))
            })
            .collect::<Vec<_>>();
        ships.sort();
        let mut stored = world
            .get_resource::<SectorStore>()
            .map_or_else(Vec::new, |store| {
                store
                    .sectors
                    .values()
                    .flat_map(|sector| {
                        sector.npcs.iter().enumerate().filter_map(|(place, npc)| {
                            Some((sector.id, place as u32, worn(&npc.shield)?))
                        })
                    })
                    .collect()
            });
        stored.sort();
        Self { ships, stored }
    }

    /// Call after the ships of all sectors are restored.
    pub fn restore(&self, world: &mut World, ids: &StableIdRegistry) -> Result<()> {
        for (ship_id, values) in &self.ships {
            let ship = ids
                .entity(ship_id)
                .ok_or_else(|| PersistenceError::MissingStableId(ship_id.clone()))?;
            let mut shield = world.get_mut::<ShieldState>(ship).ok_or_else(damaged)?;
            set(&mut shield, *values)?;
        }
        for &(sector, place, values) in &self.stored {
            let mut store = world
                .get_resource_mut::<SectorStore>()
                .ok_or_else(damaged)?;
            let npc = store
                .sectors
                .get_mut(&sector)
                .and_then(|sector| sector.npcs.get_mut(place as usize))
                .ok_or_else(damaged)?;
            set(&mut npc.shield, values)?;
        }
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        for (ship_id, [current, delay]) in &self.ships {
            connection.execute(
                "INSERT INTO ship_shields(ship_id, current_bits, delay_bits) VALUES (?1, ?2, ?3)",
                rusqlite::params![ship_id, current, delay],
            )?;
        }
        for (sector, place, [current, delay]) in &self.stored {
            connection.execute(
                "INSERT INTO inactive_ship_shields(numeric_sector_id, npc_ordinal, current_bits, delay_bits) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![sector, place, current, delay],
            )?;
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        let mut statement = connection.prepare(
            "SELECT ship_id, current_bits, delay_bits FROM ship_shields ORDER BY ship_id",
        )?;
        let ships = statement
            .query_map([], |row| Ok((row.get(0)?, [row.get(1)?, row.get(2)?])))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut statement = connection.prepare(
            "SELECT numeric_sector_id, npc_ordinal, current_bits, delay_bits FROM inactive_ship_shields ORDER BY numeric_sector_id, npc_ordinal",
        )?;
        let stored = statement
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, [row.get(2)?, row.get(3)?]))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self { ships, stored })
    }
}
