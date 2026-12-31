#[allow(dead_code)]
mod common;

use navpoint_persistence::SqlitePersistence;
use navpoint_simulation::{SHIP_BUILD_COSTS, build_cost};
use rusqlite::Connection;

use common::paths;

#[test]
fn content_database_holds_the_building_costs_of_every_ship() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    drop(SqlitePersistence::open(paths.clone()).expect("open store"));
    let connection = Connection::open(&paths.content).expect("content connection");

    let mut statement = connection
        .prepare("SELECT asset_id, good_id, quantity FROM ship_build_costs")
        .expect("query");
    let rows: Vec<(String, String, u32)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("values");
    assert_eq!(rows.len(), SHIP_BUILD_COSTS.len() * 4);
    for (asset_id, good_id, quantity) in rows {
        let cost = build_cost(&asset_id).expect("known ship");
        assert!(
            cost.goods()
                .any(|good| good == (good_id.as_str(), quantity))
        );
    }
    let times: u32 = connection
        .query_row("SELECT SUM(seconds) FROM ship_build_times", [], |row| {
            row.get(0)
        })
        .expect("build times");
    assert_eq!(
        times,
        SHIP_BUILD_COSTS
            .iter()
            .map(|cost| cost.seconds)
            .sum::<u32>()
    );
}
