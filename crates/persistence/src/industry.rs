//! The running production of the station economy.  The stocks themselves are
//! in `terminal_stock`.
//!
//! The tables lie outside the versioned migration; they are created on open and
//! only hashed into the save checksum when they hold rows, so older saves load
//! unchanged.  Such a save has no clock: it loads without an [`Industry`].

use bevy_ecs::prelude::World;
use navpoint_simulation::{
    INDUSTRY_TICKS_PER_SECOND, Industry, LineJob, STATION_RECIPES, line_groups,
};
use rusqlite::{Connection, OptionalExtension};

use crate::construction::{dock_index, dock_kind};
use crate::{PersistenceError, Result};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS industry_clock (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    second INTEGER NOT NULL,
    tick INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS industry_lines (
    sector INTEGER NOT NULL,
    station INTEGER NOT NULL,
    line INTEGER NOT NULL,
    recipe_id TEXT NOT NULL,
    remaining INTEGER NOT NULL,
    PRIMARY KEY(sector, station, line)
);";

/// One busy line; the station as its index in
/// [`navpoint_simulation::DockKind::ALL`].
#[derive(Debug, Clone, PartialEq)]
struct LineSnapshot {
    sector: u32,
    station: u32,
    line: u8,
    recipe_id: String,
    remaining: u32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct IndustrySnapshot {
    /// Seconds run and steps into the next; `None` without an economy.
    clock: Option<(u64, u32)>,
    lines: Vec<LineSnapshot>,
}

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid production line".to_string())
}

impl LineSnapshot {
    /// The key and job, if the recipe belongs on this line.
    fn job(&self) -> Result<((u32, usize, u8), LineJob)> {
        let station = dock_kind(self.station)?;
        let recipe = STATION_RECIPES
            .iter()
            .find(|recipe| recipe.id == self.recipe_id)
            .ok_or_else(|| PersistenceError::UnknownContentId(self.recipe_id.clone()))?;
        let fits = recipe.station == station
            && line_groups(station).nth(usize::from(self.line)) == Some(recipe.line_group)
            && (1..=recipe.seconds).contains(&self.remaining);
        if !fits {
            return Err(invalid());
        }
        Ok((
            (self.sector, dock_index(station) as usize, self.line),
            LineJob {
                recipe,
                remaining: self.remaining,
            },
        ))
    }
}

impl IndustrySnapshot {
    pub fn capture(world: &World) -> Self {
        let Some(industry) = world.get_resource::<Industry>() else {
            return Self::default();
        };
        Self {
            clock: Some((industry.second, industry.tick)),
            lines: industry
                .jobs
                .iter()
                .map(|(&(sector, station, line), job)| LineSnapshot {
                    sector,
                    station: station as u32,
                    line,
                    recipe_id: job.recipe.id.to_string(),
                    remaining: job.remaining,
                })
                .collect(),
        }
    }

    pub fn restore(&self, world: &mut World) -> Result<()> {
        let Some((second, tick)) = self.clock else {
            if !self.lines.is_empty() {
                return Err(invalid());
            }
            world.remove_resource::<Industry>();
            return Ok(());
        };
        if tick >= INDUSTRY_TICKS_PER_SECOND {
            return Err(invalid());
        }
        let jobs = self
            .lines
            .iter()
            .map(LineSnapshot::job)
            .collect::<Result<_>>()?;
        world.insert_resource(Industry { second, tick, jobs });
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        if let Some((second, tick)) = self.clock {
            connection.execute(
                "INSERT INTO industry_clock(id, second, tick) VALUES (1, ?1, ?2)",
                rusqlite::params![i64::try_from(second).map_err(|_| invalid())?, tick],
            )?;
        }
        for line in &self.lines {
            connection.execute(
                "INSERT INTO industry_lines(sector, station, line, recipe_id, remaining) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![
                    line.sector,
                    line.station,
                    line.line,
                    line.recipe_id,
                    line.remaining
                ],
            )?;
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        let clock = connection
            .query_row(
                "SELECT second, tick FROM industry_clock WHERE id = 1",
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
            "SELECT sector, station, line, recipe_id, remaining FROM industry_lines ORDER BY sector, station, line",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(LineSnapshot {
                sector: row.get(0)?,
                station: row.get(1)?,
                line: row.get(2)?,
                recipe_id: row.get(3)?,
                remaining: row.get(4)?,
            })
        })?;
        Ok(Self {
            clock,
            lines: rows.collect::<std::result::Result<Vec<_>, _>>()?,
        })
    }
}
