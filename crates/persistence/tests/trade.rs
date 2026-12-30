#[allow(dead_code)]
mod common;

use std::collections::BTreeSet;

use navpoint_persistence::SqlitePersistence;
use navpoint_simulation::{GOODS, ModuleSize, RecipeOutput, STATION_RECIPES};
use rusqlite::Connection;

use common::paths;

fn count(connection: &Connection, table: &str) -> usize {
    connection
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .expect("count")
}

/// Every row of the three tables, compared with the constants.
fn assert_tables_hold_the_constants(connection: &Connection) {
    assert_eq!(count(connection, "trade_goods"), GOODS.len());
    for good in GOODS {
        let row: (String, String, f32, f32, String, bool, u32) = connection
            .query_row(
                "SELECT name, tier, unit_volume, unit_mass, storage, restricted, base_price FROM trade_goods WHERE good_id = ?1",
                [good.id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                },
            )
            .unwrap_or_else(|error| panic!("{}: {error}", good.id));
        let expected = (
            good.name.to_string(),
            good.tier.key().to_string(),
            good.unit_volume,
            good.unit_mass,
            good.storage.key().to_string(),
            good.restricted,
            good.base_price,
        );
        assert_eq!(row, expected, "{}", good.id);
    }

    assert_eq!(count(connection, "station_recipes"), STATION_RECIPES.len());
    let inputs: usize = STATION_RECIPES.iter().map(|r| r.inputs.len()).sum();
    assert_eq!(count(connection, "station_recipe_inputs"), inputs);
    for recipe in STATION_RECIPES {
        let row: (
            String,
            String,
            String,
            String,
            Option<String>,
            u32,
            u32,
            u32,
        ) = connection
            .query_row(
                "SELECT station, line_group, output_kind, output_id, output_size, quantity, seconds, energy_per_second FROM station_recipes WHERE recipe_id = ?1",
                [recipe.id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                },
            )
            .unwrap_or_else(|error| panic!("{}: {error}", recipe.id));
        let (kind, output, size) = match recipe.output {
            RecipeOutput::Good(id) => ("good", id, None),
            RecipeOutput::Module { family, size } => {
                let size = match size {
                    ModuleSize::Small => "s",
                    ModuleSize::Medium => "m",
                    ModuleSize::Large => "l",
                };
                ("module", family, Some(size.to_string()))
            }
            RecipeOutput::Reactor(id) => ("reactor", id, None),
        };
        let expected = (
            recipe.station.asset_key().expect("station").to_string(),
            recipe.line_group.to_string(),
            kind.to_string(),
            output.to_string(),
            size,
            recipe.quantity,
            recipe.seconds,
            recipe.energy_per_second,
        );
        assert_eq!(row, expected, "{}", recipe.id);

        let stored: BTreeSet<(String, u32)> = connection
            .prepare("SELECT good_id, quantity FROM station_recipe_inputs WHERE recipe_id = ?1")
            .expect("query")
            .query_map([recipe.id], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("rows")
            .collect::<Result<_, _>>()
            .expect("values");
        let expected: BTreeSet<(String, u32)> = recipe
            .inputs
            .iter()
            .map(|&(good, quantity)| (good.to_string(), quantity))
            .collect();
        assert_eq!(stored, expected, "{}", recipe.id);
    }
}

#[test]
fn content_database_holds_goods_and_station_recipes() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let first = SqlitePersistence::open(paths.clone()).expect("open store");
    let hash = first.content_manifest().content_hash.clone();
    drop(first);
    let connection = Connection::open(&paths.content).expect("content connection");
    assert_tables_hold_the_constants(&connection);

    // Reopening rewrites the tables instead of adding to them.
    let second = SqlitePersistence::open(paths.clone()).expect("reopen store");
    assert_eq!(second.content_manifest().content_hash, hash);
    drop(second);
    assert_tables_hold_the_constants(&connection);
}

#[test]
fn an_older_content_database_is_completed_and_keeps_its_hash() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let first = SqlitePersistence::open(paths.clone()).expect("open store");
    let hash = first.content_manifest().content_hash.clone();
    drop(first);
    let connection = Connection::open(&paths.content).expect("content connection");
    connection
        .execute_batch(
            "DROP TABLE station_recipe_inputs; DROP TABLE station_recipes; DROP TABLE trade_goods;",
        )
        .expect("database from before the trade data");

    let second = SqlitePersistence::open(paths.clone()).expect("reopen store");
    assert_eq!(second.content_manifest().content_hash, hash);
    drop(second);
    assert_tables_hold_the_constants(&connection);

    // Rows changed by hand are reset.
    connection
        .execute("UPDATE trade_goods SET base_price = 1", [])
        .expect("change prices");
    drop(SqlitePersistence::open(paths).expect("third open"));
    assert_tables_hold_the_constants(&connection);
}
