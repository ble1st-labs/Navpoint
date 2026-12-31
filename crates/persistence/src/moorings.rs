//! Which ships of the player are moored, and in which sector.  The ships
//! themselves are saved like every other ship.
//!
//! The table lies outside the versioned migration; it is created on open and
//! only hashed into the save checksum when it holds rows, so older saves load
//! unchanged and without moored ships.

use bevy_ecs::prelude::World;
use navpoint_simulation::{Moored, TestSector, sync_moorings};
use rusqlite::Connection;

use crate::{Result, StableIdRegistry};

pub(crate) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS moored_ships (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL
);";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MooringSnapshot {
    ship_id: String,
    sector: u32,
}

impl MooringSnapshot {
    /// The moored ones among the `saved` ships, by their ids.
    pub fn capture_all(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Vec<Self> {
        let mut found = saved
            .iter()
            .filter_map(|&ship_id| {
                let moored = world.get::<Moored>(ids.entity(ship_id)?)?;
                Some(Self {
                    ship_id: ship_id.to_string(),
                    sector: moored.sector,
                })
            })
            .collect::<Vec<_>>();
        found.sort_by(|a, b| a.ship_id.cmp(&b.ship_id));
        found
    }

    /// Call once everything else is restored: the ships of other sectors are
    /// hidden from all further systems.
    pub fn restore_all(world: &mut World, ids: &StableIdRegistry, saved: &[Self]) -> Result<()> {
        for entry in saved {
            let ship = ids
                .entity(&entry.ship_id)
                .ok_or_else(|| crate::PersistenceError::MissingStableId(entry.ship_id.clone()))?;
            world.entity_mut(ship).insert(Moored {
                sector: entry.sector,
            });
        }
        if let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) {
            sync_moorings(world, sector);
        }
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        connection.execute(
            "INSERT INTO moored_ships(ship_id, sector) VALUES (?1, ?2)",
            rusqlite::params![self.ship_id, self.sector],
        )?;
        Ok(())
    }

    pub fn read_all(connection: &Connection) -> Result<Vec<Self>> {
        let mut statement =
            connection.prepare("SELECT ship_id, sector FROM moored_ships ORDER BY ship_id")?;
        let rows = statement.query_map([], |row| {
            Ok(Self {
                ship_id: row.get(0)?,
                sector: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }
}
