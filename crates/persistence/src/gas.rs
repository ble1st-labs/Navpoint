//! The gas clouds, their clock and the running scoops of the player's ships.
//! The NPC collectors are saved as the miners they are.
//!
//! The tables lie outside the versioned migration, like those of the industry:
//! older saves load unchanged and without clouds.

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_simulation::{GasCloud, GasClouds, GasScoop, INDUSTRY_TICKS_PER_SECOND};
use rusqlite::{Connection, OptionalExtension};

use crate::ids::StableIdRegistry;
use crate::{PersistenceError, Result};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS gas_clock (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    second INTEGER NOT NULL,
    tick INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS gas_clouds (
    ordinal INTEGER PRIMARY KEY,
    sector INTEGER NOT NULL,
    cloud INTEGER NOT NULL,
    x_bits INTEGER NOT NULL,
    y_bits INTEGER NOT NULL,
    z_bits INTEGER NOT NULL,
    radius_bits INTEGER NOT NULL,
    units INTEGER NOT NULL,
    capacity INTEGER NOT NULL,
    seconds_per_unit INTEGER NOT NULL,
    UNIQUE(sector, cloud)
);
CREATE TABLE IF NOT EXISTS gas_scoops (
    ship_id TEXT PRIMARY KEY,
    buffer_bits INTEGER NOT NULL
);";

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct GasSnapshot {
    /// Seconds run and steps into the next; `None` without clouds.
    clock: Option<(u64, u32)>,
    /// Sector, number, position and radius as bits, units, capacity and
    /// seconds per unit.
    clouds: Vec<[u32; 9]>,
    /// Ship and the bits of its started unit, sorted by ship.
    scoops: Vec<(String, u32)>,
}

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid gas state".to_string())
}

impl GasSnapshot {
    pub fn capture(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Self {
        let mut scoops = world
            .iter_entities()
            .filter_map(|entity| {
                let scoop = entity.get::<GasScoop>()?;
                let id = ids.entity_id(entity.id())?;
                saved
                    .contains(&id)
                    .then(|| (id.to_string(), scoop.buffer.to_bits()))
            })
            .collect::<Vec<_>>();
        scoops.sort();
        let Some(gas) = world.get_resource::<GasClouds>() else {
            return Self {
                scoops,
                ..Self::default()
            };
        };
        Self {
            clock: Some((gas.second, gas.tick)),
            clouds: gas
                .clouds
                .iter()
                .map(|cloud| {
                    [
                        cloud.sector,
                        cloud.id,
                        cloud.position.x.to_bits(),
                        cloud.position.y.to_bits(),
                        cloud.position.z.to_bits(),
                        cloud.radius.to_bits(),
                        cloud.units,
                        cloud.capacity,
                        cloud.seconds_per_unit,
                    ]
                })
                .collect(),
            scoops,
        }
    }

    /// The ships are those registered by the restore.
    pub fn restore(&self, world: &mut World, ids: &StableIdRegistry) -> Result<()> {
        for (ship, bits) in &self.scoops {
            let entity = ids.entity(ship).ok_or_else(invalid)?;
            let buffer = f32::from_bits(*bits);
            if !(0.0..2.0).contains(&buffer) {
                return Err(invalid());
            }
            world.entity_mut(entity).insert(GasScoop { buffer });
        }
        let Some((second, tick)) = self.clock else {
            if !self.clouds.is_empty() {
                return Err(invalid());
            }
            world.remove_resource::<GasClouds>();
            return Ok(());
        };
        if tick >= INDUSTRY_TICKS_PER_SECOND {
            return Err(invalid());
        }
        let mut clouds = Vec::with_capacity(self.clouds.len());
        for &[
            sector,
            id,
            x,
            y,
            z,
            radius,
            units,
            capacity,
            seconds_per_unit,
        ] in &self.clouds
        {
            let position = Vec3::new(f32::from_bits(x), f32::from_bits(y), f32::from_bits(z));
            let radius = f32::from_bits(radius);
            let valid = position.is_finite()
                && radius.is_finite()
                && radius > 0.0
                && units <= capacity
                && seconds_per_unit > 0;
            if !valid {
                return Err(invalid());
            }
            clouds.push(GasCloud {
                sector,
                id,
                position,
                radius,
                units,
                capacity,
                seconds_per_unit,
            });
        }
        world.insert_resource(GasClouds {
            second,
            tick,
            clouds,
        });
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        if let Some((second, tick)) = self.clock {
            connection.execute(
                "INSERT INTO gas_clock(id, second, tick) VALUES (1, ?1, ?2)",
                rusqlite::params![i64::try_from(second).map_err(|_| invalid())?, tick],
            )?;
        }
        for (ordinal, cloud) in (0_u32..).zip(&self.clouds) {
            let [sector, id, x, y, z, radius, units, capacity, spu] = *cloud;
            connection.execute(
                "INSERT INTO gas_clouds(ordinal, sector, cloud, x_bits, y_bits, z_bits, radius_bits, units, capacity, seconds_per_unit) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                rusqlite::params![ordinal, sector, id, x, y, z, radius, units, capacity, spu],
            )?;
        }
        for (ship, buffer) in &self.scoops {
            connection.execute(
                "INSERT INTO gas_scoops(ship_id, buffer_bits) VALUES (?1, ?2)",
                rusqlite::params![ship, buffer],
            )?;
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        let clock = connection
            .query_row(
                "SELECT second, tick FROM gas_clock WHERE id = 1",
                [],
                |row| Ok((row.get::<_, i64>(0)?, row.get(1)?)),
            )
            .optional()?
            .map(|(second, tick)| {
                u64::try_from(second)
                    .map(|second| (second, tick))
                    .map_err(|_| invalid())
            })
            .transpose()?;
        let mut statement = connection.prepare(
            "SELECT sector, cloud, x_bits, y_bits, z_bits, radius_bits, units, capacity, seconds_per_unit FROM gas_clouds ORDER BY ordinal",
        )?;
        let clouds = statement
            .query_map([], |row| {
                let mut cloud = [0_u32; 9];
                for (column, value) in cloud.iter_mut().enumerate() {
                    *value = row.get(column)?;
                }
                Ok(cloud)
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut statement =
            connection.prepare("SELECT ship_id, buffer_bits FROM gas_scoops ORDER BY ship_id")?;
        let scoops = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self {
            clock,
            clouds,
            scoops,
        })
    }
}
