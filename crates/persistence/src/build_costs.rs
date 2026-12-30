//! The building cost tables of the content database (`docs/ship-stats.md`).
//!
//! Like [`crate::ship_stats`] they lie outside the versioned migration and the
//! content hash and are rewritten from the simulation on every open.

use navpoint_simulation::SHIP_BUILD_COSTS;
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
    transaction.commit()?;
    Ok(())
}
