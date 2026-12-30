//! The reactor tables of the content database (`docs/reactors.md`).
//!
//! Like [`crate::ship_stats`] they lie outside the versioned migration and the
//! content hash and are rewritten from the simulation on every open.

use navpoint_simulation::{
    DockKind, REACTOR_MODULES, SHIP_REACTORS, SHIP_STATS, installation_hull_max, reactor_level_cap,
    reactor_of, station_reactor,
};
use rusqlite::Connection;

use crate::Result;
use crate::catalog::size_name;

const RECREATE_TABLES: &str = "DROP TABLE IF EXISTS reactor_modules;
CREATE TABLE reactor_modules (
    module_id TEXT PRIMARY KEY,
    variant TEXT NOT NULL,
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 10),
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L')),
    mass REAL NOT NULL CHECK (mass > 0),
    hull_max REAL NOT NULL CHECK (hull_max > 0),
    energy_per_second REAL NOT NULL CHECK (energy_per_second > 0)
);
DROP TABLE IF EXISTS ship_reactors;
CREATE TABLE ship_reactors (
    asset_id TEXT PRIMARY KEY,
    reactor_count INTEGER NOT NULL CHECK (reactor_count > 0),
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 10),
    max_level INTEGER NOT NULL CHECK (max_level >= level)
);
DROP TABLE IF EXISTS station_reactors;
CREATE TABLE station_reactors (
    station TEXT PRIMARY KEY,
    reactor_count INTEGER NOT NULL CHECK (reactor_count > 0),
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 10),
    energy_per_second REAL NOT NULL CHECK (energy_per_second > 0),
    hull_max REAL NOT NULL CHECK (hull_max > 0)
);";

pub(crate) fn sync_reactors(content: &mut Connection) -> Result<()> {
    let transaction = content.transaction()?;
    transaction.execute_batch(RECREATE_TABLES)?;
    for module in &REACTOR_MODULES {
        let Some(reactor) = reactor_of(module) else {
            continue;
        };
        transaction.execute(
            "INSERT INTO reactor_modules(module_id, variant, level, size, mass, hull_max, energy_per_second) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                module.id,
                reactor.variant.id(),
                reactor.level,
                size_name(module.size),
                module.mass,
                module.hull_max,
                module.energy_production
            ],
        )?;
    }
    for (reactor, stats) in SHIP_REACTORS.iter().zip(SHIP_STATS) {
        transaction.execute(
            "INSERT INTO ship_reactors(asset_id, reactor_count, level, max_level) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                reactor.asset_id,
                reactor.count,
                reactor.level,
                reactor_level_cap(stats.size)
            ],
        )?;
    }
    for kind in DockKind::ALL {
        let (Some(key), Some(reactor)) = (kind.asset_key(), station_reactor(kind)) else {
            continue;
        };
        transaction.execute(
            "INSERT INTO station_reactors(station, reactor_count, level, energy_per_second, hull_max) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                key,
                reactor.count,
                reactor.level,
                reactor.energy(),
                installation_hull_max(kind)
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}
