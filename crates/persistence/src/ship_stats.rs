//! The `ship_stats` table of the content database (`docs/ship-stats.md`).
//!
//! It lies outside the versioned migration and outside the content hash: saves
//! pin that hash, so hashed rows would lock out every existing save.  The table
//! only mirrors [`SHIP_STATS`] and is rewritten on every open, which also fills
//! content files written before it existed.

use navpoint_simulation::SHIP_STATS;
use rusqlite::Connection;

use crate::Result;

const RECREATE_TABLE: &str = "DROP TABLE IF EXISTS ship_stats;
CREATE TABLE ship_stats (
    asset_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L', 'XL', 'XXL')),
    ship_class_id TEXT,
    hull_max REAL NOT NULL CHECK (hull_max > 0),
    cargo_hull_volume REAL NOT NULL CHECK (cargo_hull_volume >= 0),
    shield_max REAL NOT NULL CHECK (shield_max >= 0)
);";

pub(crate) fn sync_ship_stats(content: &mut Connection) -> Result<()> {
    let transaction = content.transaction()?;
    transaction.execute_batch(RECREATE_TABLE)?;
    for stats in SHIP_STATS {
        transaction.execute(
            "INSERT INTO ship_stats(asset_id, name, size, ship_class_id, hull_max, cargo_hull_volume, shield_max) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                stats.asset_id,
                stats.name,
                stats.size.as_str(),
                stats.class.map(|class| class.as_str()),
                stats.hull_max,
                stats.cargo_hull_volume,
                stats.shield_max
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}
