//! The building cost tables of the content database (`docs/ship-stats.md`).
//!
//! Like [`crate::ship_stats`] they lie outside the versioned migration and the
//! content hash and are rewritten from the simulation on every open.

use navpoint_simulation::{DockKind, SHIP_BUILD_COSTS, station_build_cost};
use rusqlite::Connection;

use crate::Result;

const RECREATE_TABLES: &str = "DROP TABLE IF EXISTS ship_build_costs;
CREATE TABLE ship_build_costs (
    asset_id TEXT NOT NULL,
    good_id TEXT NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (asset_id, good_id)
);
DROP TABLE IF EXISTS ship_build_times;
CREATE TABLE ship_build_times (
    asset_id TEXT PRIMARY KEY,
    seconds INTEGER NOT NULL CHECK (seconds > 0)
);
DROP TABLE IF EXISTS station_build_costs;
CREATE TABLE station_build_costs (
    station TEXT NOT NULL,
    good_id TEXT NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (station, good_id)
);
DROP TABLE IF EXISTS station_build_times;
CREATE TABLE station_build_times (
    station TEXT PRIMARY KEY,
    seconds INTEGER NOT NULL CHECK (seconds > 0)
);";

pub(crate) fn sync_build_costs(content: &mut Connection) -> Result<()> {
    let transaction = content.transaction()?;
    transaction.execute_batch(RECREATE_TABLES)?;
    for cost in SHIP_BUILD_COSTS {
        for (good_id, quantity) in cost.goods() {
            transaction.execute(
                "INSERT INTO ship_build_costs(asset_id, good_id, quantity) VALUES (?1, ?2, ?3)",
                rusqlite::params![cost.asset_id, good_id, quantity],
            )?;
        }
        transaction.execute(
            "INSERT INTO ship_build_times(asset_id, seconds) VALUES (?1, ?2)",
            rusqlite::params![cost.asset_id, cost.seconds],
        )?;
    }
    for kind in DockKind::ALL {
        let (Some(station), Some(cost)) = (kind.asset_key(), station_build_cost(kind)) else {
            continue;
        };
        for (good_id, quantity) in cost.goods() {
            transaction.execute(
                "INSERT INTO station_build_costs(station, good_id, quantity) VALUES (?1, ?2, ?3)",
                rusqlite::params![station, good_id, quantity],
            )?;
        }
        transaction.execute(
            "INSERT INTO station_build_times(station, seconds) VALUES (?1, ?2)",
            rusqlite::params![station, cost.seconds],
        )?;
    }
    transaction.commit()?;
    Ok(())
}
