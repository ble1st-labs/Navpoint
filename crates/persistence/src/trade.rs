//! The goods and station recipes of the content database
//! (`docs/trade-concept.md` §8.1).
//!
//! Like [`crate::build_costs`] the tables lie outside the versioned migration
//! and the content hash and are rewritten from the simulation on every open.

use navpoint_simulation::{GOODS, ModuleSize, RecipeOutput, STATION_RECIPES};
use rusqlite::Connection;

use crate::{PersistenceError, Result};

const RECREATE_TABLES: &str = "DROP TABLE IF EXISTS station_recipe_inputs;
DROP TABLE IF EXISTS station_recipes;
DROP TABLE IF EXISTS trade_goods;
CREATE TABLE trade_goods (
    good_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    tier TEXT NOT NULL CHECK (tier IN ('raw', 'refined', 'intermediate', 'component', 'end', 'ammo', 'luxury')),
    unit_volume REAL NOT NULL CHECK (unit_volume > 0),
    unit_mass REAL NOT NULL CHECK (unit_mass > 0),
    storage TEXT NOT NULL CHECK (storage IN ('bulk', 'tank', 'cool', 'general', 'secure')),
    restricted INTEGER NOT NULL CHECK (restricted IN (0, 1)),
    base_price INTEGER NOT NULL CHECK (base_price > 0)
);
CREATE TABLE station_recipes (
    recipe_id TEXT PRIMARY KEY,
    station TEXT NOT NULL,
    line_group TEXT NOT NULL,
    output_kind TEXT NOT NULL CHECK (output_kind IN ('good', 'module', 'reactor')),
    output_id TEXT NOT NULL,
    output_size TEXT CHECK (output_size IN ('s', 'm', 'l')),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    seconds INTEGER NOT NULL CHECK (seconds > 0),
    energy_per_second INTEGER NOT NULL CHECK (energy_per_second > 0),
    CHECK ((output_kind = 'module') = (output_size IS NOT NULL))
);
CREATE TABLE station_recipe_inputs (
    recipe_id TEXT NOT NULL REFERENCES station_recipes(recipe_id),
    good_id TEXT NOT NULL REFERENCES trade_goods(good_id),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (recipe_id, good_id)
);";

pub(crate) fn sync_trade(content: &mut Connection) -> Result<()> {
    let transaction = content.transaction()?;
    transaction.execute_batch(RECREATE_TABLES)?;
    for good in GOODS {
        transaction.execute(
            "INSERT INTO trade_goods(good_id, name, tier, unit_volume, unit_mass, storage, restricted, base_price) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                good.id,
                good.name,
                good.tier.key(),
                good.unit_volume,
                good.unit_mass,
                good.storage.key(),
                good.restricted,
                good.base_price
            ],
        )?;
    }
    for recipe in STATION_RECIPES {
        let station = recipe.station.asset_key().ok_or_else(|| {
            PersistenceError::InvalidState(format!("recipe {} has no station", recipe.id))
        })?;
        let (kind, output, size) = match recipe.output {
            RecipeOutput::Good(id) => ("good", id, None),
            RecipeOutput::Module { family, size } => ("module", family, Some(size_key(size))),
            RecipeOutput::Reactor(id) => ("reactor", id, None),
        };
        transaction.execute(
            "INSERT INTO station_recipes(recipe_id, station, line_group, output_kind, output_id, output_size, quantity, seconds, energy_per_second) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                recipe.id,
                station,
                recipe.line_group,
                kind,
                output,
                size,
                recipe.quantity,
                recipe.seconds,
                recipe.energy_per_second
            ],
        )?;
        for &(good_id, quantity) in recipe.inputs {
            transaction.execute(
                "INSERT INTO station_recipe_inputs(recipe_id, good_id, quantity) VALUES (?1, ?2, ?3)",
                rusqlite::params![recipe.id, good_id, quantity],
            )?;
        }
    }
    transaction.commit()?;
    Ok(())
}

const fn size_key(size: ModuleSize) -> &'static str {
    match size {
        ModuleSize::Small => "s",
        ModuleSize::Medium => "m",
        ModuleSize::Large => "l",
    }
}
