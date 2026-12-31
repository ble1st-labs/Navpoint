use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const CONCEPT: &str = include_str!("../../../docs/trade-concept.md");

/// A world of stations only, without a start stock.
fn economy(kinds: &[DockKind]) -> World {
    let mut world = World::new();
    world.insert_resource(Industry::without_start_stock());
    world.init_resource::<TerminalStocks>();
    for (index, &kind) in kinds.iter().enumerate() {
        let at = Vec3::new(index as f32 * 2_000.0, 0.0, 0.0);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    world
}

fn stock(world: &mut World, kind: DockKind, good: &str, units: u32) {
    let class = good_class(good).unwrap();
    let mut stocks = world.resource_mut::<TerminalStocks>();
    stocks.take(HOME_SECTOR, kind, class, u32::MAX);
    stocks.put(HOME_SECTOR, kind, class, units);
}

fn have(world: &World, kind: DockKind, good: &str) -> u32 {
    world
        .resource::<TerminalStocks>()
        .units(HOME_SECTOR, kind, good_class(good).unwrap())
}

fn jobs_of(world: &World, good: &str) -> usize {
    world
        .resource::<Industry>()
        .jobs
        .values()
        .filter(|job| job.recipe.output == RecipeOutput::Good(good_by_id(good).unwrap().id))
        .count()
}

fn seconds(world: &mut World, count: u32) -> Vec<IndustryReport> {
    (0..count).map(|_| advance_industry_second(world)).collect()
}

fn total<'a>(bookings: impl Iterator<Item = &'a Booking>) -> BTreeMap<&'static str, u32> {
    let mut sum = BTreeMap::new();
    for booking in bookings {
        *sum.entry(booking.good).or_insert(0) += booking.units;
    }
    sum
}

#[test]
fn a_run_reserves_its_inputs_and_delivers_after_its_time() {
    let kind = DockKind::Industry;
    let mut world = economy(&[kind]);
    stock(&mut world, kind, "alloy", 10);

    seconds(&mut world, 1);
    // Three lines for structures; the cell line lacks fuel.
    assert_eq!(have(&world, kind, "alloy"), 4);
    assert_eq!(jobs_of(&world, "structure"), 3);
    assert_eq!(world.resource::<Industry>().jobs.len(), 3);

    seconds(&mut world, 29);
    assert_eq!(have(&world, kind, "structure"), 0);
    seconds(&mut world, 1);
    assert_eq!(have(&world, kind, "structure"), 3);
    // What was left makes two more runs.
    assert_eq!(have(&world, kind, "alloy"), 0);
    assert_eq!(jobs_of(&world, "structure"), 2);
    seconds(&mut world, 30);
    assert_eq!(have(&world, kind, "structure"), 5);
    assert!(world.resource::<Industry>().jobs.is_empty());
}

#[test]
fn lines_stop_at_the_target_of_their_output() {
    let kind = DockKind::Industry;
    let target = stock_rule(kind, "structure").unwrap().target;
    let mut world = economy(&[kind]);
    stock(&mut world, kind, "alloy", 100);
    stock(&mut world, kind, "structure", target);
    seconds(&mut world, 1);
    assert_eq!(jobs_of(&world, "structure"), 0);
    assert_eq!(have(&world, kind, "alloy"), 100);

    // One short: one line runs, its output counts while it runs.
    stock(&mut world, kind, "structure", target - 1);
    seconds(&mut world, 1);
    assert_eq!(jobs_of(&world, "structure"), 1);
    seconds(&mut world, 120);
    assert_eq!(have(&world, kind, "structure"), target);
}

#[test]
fn a_station_without_inputs_or_destroyed_stands_still() {
    let kind = DockKind::Industry;
    let mut world = economy(&[kind]);
    seconds(&mut world, 100);
    assert!(world.resource::<Industry>().jobs.is_empty());

    stock(&mut world, kind, "alloy", 10);
    stock(&mut world, kind, "food", 100);
    let station = stations_in(&mut world, HOME_SECTOR)[0].entity;
    let hull_max = world.get::<StationHull>(station).unwrap().hull_max;
    world.get_mut::<StationHull>(station).unwrap().hull = 0.0;
    seconds(&mut world, 3600);
    assert!(world.resource::<Industry>().jobs.is_empty());
    assert_eq!(have(&world, kind, "alloy"), 10);
    assert_eq!(have(&world, kind, "food"), 100);
    assert!(economy_sites(&mut world).is_empty());

    world.get_mut::<StationHull>(station).unwrap().hull = hull_max;
    seconds(&mut world, 3600);
    assert_eq!(have(&world, kind, "food"), 98);
}

#[test]
fn nothing_happens_without_the_economy_and_a_second_is_sixty_steps() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    spawn_installation(
        &mut world,
        DockKind::Industry,
        HOME_SECTOR,
        Vec3::new(0.0, 0.0, -3_000.0),
        0.0,
    );
    for _ in 0..120 {
        step(&mut world);
    }
    assert!(world.get_resource::<Industry>().is_none());
    assert!(world.get_resource::<TerminalStocks>().is_none());

    world.insert_resource(Industry::default());
    for _ in 0..59 {
        step(&mut world);
    }
    assert_eq!(world.resource::<Industry>().second, 0);
    step(&mut world);
    assert_eq!(world.resource::<Industry>().second, 1);
    assert!(!world.resource::<Industry>().jobs.is_empty());
}

#[test]
fn the_start_stock_is_scattered_between_an_hour_of_need_and_the_target() {
    let kinds = [DockKind::Trade, DockKind::Industry, DockKind::Habitat];
    let start = || {
        let mut world = economy(&kinds);
        // The first second of a new economy.
        world.insert_resource(Industry::default());
        let report = advance_industry_second(&mut world);
        (world, report)
    };
    let (world, report) = start();
    let mut shares = Vec::new();
    for kind in kinds {
        for rule in stock_rules(kind) {
            let hourly = if rule.made_here {
                game_need(rule.good)
            } else {
                rule.taken_per_hour()
            };
            let hour = ((hourly - 1e-6).ceil().max(0.0) as u32).min(rule.target);
            // What the first second used or consumed had been there.
            let gone: u32 = report
                .used
                .iter()
                .chain(&report.consumed)
                .filter(|b| b.station == kind && b.good == rule.good)
                .map(|b| b.units)
                .sum();
            let got = have(&world, kind, rule.good) + gone;
            assert!(
                (hour..=rule.target).contains(&got),
                "{kind:?} {}: {got} outside {hour}..={}",
                rule.good,
                rule.target
            );
            if rule.target > hour + 10 {
                shares.push(f64::from(got - hour) / f64::from(rule.target - hour));
            }
        }
    }
    // Spread over the whole span, not bunched at one end.
    assert!(shares.iter().any(|&share| share < 0.2));
    assert!(shares.iter().any(|&share| share > 0.8));
    assert_eq!(
        world.resource::<TerminalStocks>(),
        start().0.resource::<TerminalStocks>()
    );
}

#[test]
fn inflow_and_consumption_per_hour_are_exact() {
    // A trade station makes nothing, so its stock only falls by consumption.
    for (kind, sector) in [
        (DockKind::Trade, HOME_SECTOR),
        (DockKind::Trade, BLUE_SECTOR),
        (DockKind::Headquarters, HOME_SECTOR),
        (DockKind::Research, HOME_SECTOR),
    ] {
        let mut world = World::new();
        world.insert_resource(Industry::without_start_stock());
        world.init_resource::<TerminalStocks>();
        spawn_installation(&mut world, kind, sector, Vec3::ZERO, 0.0);
        for rule in stock_rules(kind) {
            world
                .resource_mut::<TerminalStocks>()
                .put(sector, kind, rule.class, 100_000);
        }
        let reports = seconds(&mut world, 4 * 3600);
        let consumed = total(reports.iter().flat_map(|report| &report.consumed));
        let planet = sector_has_planet(&world, sector);
        for rule in stock_rules(kind) {
            let expected = (rule.consumed_per_hour(planet) * 4.0 + 1e-3).floor() as u32;
            assert_eq!(
                consumed.get(rule.good).copied().unwrap_or(0),
                expected,
                "{kind:?} in {sector} {}",
                rule.good
            );
        }
    }

    let mut world = economy(&[DockKind::Refinery]);
    let reports = seconds(&mut world, 3600);
    let inflow = total(reports.iter().flat_map(|report| &report.inflow));
    for good in ["ore", "ice", "silicate", "gas"] {
        let rate = stock_rule(DockKind::Refinery, good)
            .unwrap()
            .inflow_per_hour();
        // Whole units: a fraction may fall into this hour or the next.
        let arrived = f64::from(inflow[good]);
        assert!((arrived - rate).abs() < 1.0, "{good} {arrived} {rate}");
    }
    assert_eq!(inflow.len(), 4);
}

#[test]
fn ore_flows_in_only_below_an_hour_and_the_rest_up_to_the_target() {
    let kind = DockKind::Refinery;
    let ore = *stock_rule(kind, "ore").unwrap();
    let ice = *stock_rule(kind, "ice").unwrap();
    assert_eq!((ore.reorder, ore.target), (418, 1669));
    let mut world = economy(&[kind]);
    // No line runs: the outputs are full.
    for rule in stock_rules(kind).iter().filter(|rule| rule.made_here) {
        stock(&mut world, kind, rule.good, rule.target);
    }
    stock(&mut world, kind, "ore", ore.reorder);
    stock(&mut world, kind, "ice", ice.target - 5);
    seconds(&mut world, 600);
    // Upkeep lowers some outputs, so single lines run; ore stays at most.
    assert!(have(&world, kind, "ore") <= ore.reorder);
    assert_eq!(have(&world, kind, "ice"), ice.target);

    stock(&mut world, kind, "ore", 0);
    seconds(&mut world, 3600);
    assert!(have(&world, kind, "ore") <= ore.reorder);
    assert!(have(&world, kind, "ore") > 0);
}

/// Every good is made from what is there, and nothing else appears or vanishes.
#[test]
fn stock_runs_and_reports_balance() {
    let mut world = World::new();
    world.insert_resource(Industry::default());
    for (index, kind) in MANNED_STATIONS.into_iter().enumerate() {
        let at = Vec3::new(index as f32 * 2_000.0, 0.0, 0.0);
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    seconds(&mut world, 1);
    let held = |world: &World| {
        let mut sum = BTreeMap::<&str, i64>::new();
        for stacks in world.resource::<TerminalStocks>().stocks.values() {
            for stack in stacks {
                assert_eq!(stack.quantity, stack.quantity.floor());
                *sum.entry(stack.class.id).or_default() += stack.quantity as i64;
            }
        }
        sum
    };
    let mut before = held(&world);
    for report in seconds(&mut world, 3 * 3600) {
        for booking in report.inflow.iter().chain(&report.produced) {
            *before.entry(booking.good).or_default() += i64::from(booking.units);
        }
        for booking in report.used.iter().chain(&report.consumed) {
            *before.entry(booking.good).or_default() -= i64::from(booking.units);
        }
    }
    before.retain(|_, units| *units != 0);
    assert_eq!(held(&world), before);
}

/// The same stations work the same, whether the player is there or not.
#[test]
fn production_runs_the_same_without_the_player_in_the_sector() {
    let run = |away: bool| {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        world.insert_resource(Industry::default());
        for (kind, at) in [
            (DockKind::Refinery, Vec3::new(0.0, 0.0, -3_000.0)),
            (DockKind::Chemistry, Vec3::new(3_000.0, 0.0, 0.0)),
            (DockKind::Trade, Vec3::new(-3_000.0, 0.0, 0.0)),
        ] {
            spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
        }
        if away {
            load_sector(&mut world, BLUE_SECTOR);
        }
        for _ in 0..90 * 60 {
            step(&mut world);
        }
        (
            world.resource::<Industry>().clone(),
            world.resource::<TerminalStocks>().clone(),
        )
    };
    let here = run(false);
    assert!(!here.0.jobs.is_empty());
    assert_eq!(here, run(false));
    assert_eq!(here, run(true));
}

/// A test sector with a refinery, the asteroid and one miner for it.
fn mining_world() -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    spawn_installation(
        &mut world,
        DockKind::Refinery,
        HOME_SECTOR,
        Vec3::new(811.0, 0.0, -1_262.0),
        0.0,
    );
    fit_sector_bounds(&mut world, HOME_SECTOR);
    spawn_asteroid(
        &mut world,
        0,
        HOME_ASTEROID_POSITION,
        DEFAULT_ASTEROID_RADIUS,
        DEFAULT_ASTEROID_ORE,
    );
    world.init_resource::<TerminalStocks>();
    let miner = spawn_delivery_miner(&mut world, HOME_MINER_POSITION, 0, DockKind::Refinery);
    world.resource_mut::<TestSector>().npcs.push(miner);
    (world, miner)
}

fn ore_left(world: &mut World) -> f32 {
    if let Some(store) = world.get_resource::<SectorStore>()
        && let Some(home) = store.sectors.get(&HOME_SECTOR)
    {
        return home.asteroids[0].ore_remaining;
    }
    let mut query = world.query::<&Asteroid>();
    query.single(world).unwrap().ore_remaining
}

#[test]
fn a_miner_supplies_the_refinery_here_and_away_and_stops_when_it_is_full() {
    let target = stock_rule(DockKind::Refinery, "ore").unwrap().target;
    for away in [false, true] {
        let (mut world, _) = mining_world();
        if away {
            load_sector(&mut world, BLUE_SECTOR);
        }
        let mut steps = 0;
        while have(&world, DockKind::Refinery, "ore") < 50 {
            step(&mut world);
            steps += 1;
            assert!(steps < 5 * 60 * 60, "away {away}: nothing delivered");
        }
        // What left the asteroid is in the stock or still aboard.
        let mined = DEFAULT_ASTEROID_ORE - ore_left(&mut world);
        let stored = have(&world, DockKind::Refinery, "ore") as f32;
        assert!(
            mined >= stored && mined - stored <= 30.0,
            "{mined} {stored}"
        );

        stock(&mut world, DockKind::Refinery, "ore", target);
        for _ in 0..120 * 60 {
            step(&mut world);
        }
        let left = ore_left(&mut world);
        for _ in 0..60 * 60 {
            step(&mut world);
        }
        assert_eq!(ore_left(&mut world), left, "away {away}: it goes on mining");
        // The load it had aboard is delivered at most once on top.
        assert!(have(&world, DockKind::Refinery, "ore") <= target + 30);
        // A delivering miner never jumps: it is still in the home sector.
        let at_home = if away {
            world.resource::<SectorStore>().sectors[&HOME_SECTOR]
                .npcs
                .iter()
                .any(|npc| npc.miner.is_some_and(|miner| miner.deliver.is_some()))
        } else {
            let npcs = &world.resource::<TestSector>().npcs;
            npcs.iter().any(|&npc| world.get::<NpcMiner>(npc).is_some())
        };
        assert!(at_home, "away {away}");
    }
}

#[test]
fn a_miner_without_a_standing_refinery_stays() {
    let (mut world, miner) = mining_world();
    assert_eq!(
        ore_wanted(&mut world, HOME_SECTOR, DockKind::Refinery),
        1669
    );
    let station = stations_in(&mut world, HOME_SECTOR)[0].entity;
    world.get_mut::<StationHull>(station).unwrap().hull = 0.0;
    assert_eq!(ore_wanted(&mut world, HOME_SECTOR, DockKind::Refinery), 0);
    for _ in 0..60 * 60 {
        step(&mut world);
    }
    assert_eq!(ore_left(&mut world), DEFAULT_ASTEROID_ORE);
    assert!(world.get::<NpcMiner>(miner).is_some());
}

#[test]
fn a_trade_station_is_only_ordered_in_a_planet_sector() {
    for (sector, planet) in [(BLUE_SECTOR, false), (AMBER_SECTOR, true)] {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        load_sector(&mut world, sector);
        assert_eq!(sector_has_planet(&world, sector), planet);
        let at = Vec3::new(0.0, 900.0, 0.0);
        spawn_installation(&mut world, DockKind::Polier, sector, at, 0.0);
        fit_sector_bounds(&mut world, sector);
        let ship = world.resource::<TestSector>().player;
        set_motion(&mut world, ship, at + Vec3::Y * 150.0, Vec3::ZERO);
        let order = order_build(
            &mut world,
            ship,
            DockKind::Polier,
            BuildProduct::Station(DockKind::Trade),
        );
        if planet {
            assert!(order.is_ok(), "{order:?}");
        } else {
            assert_eq!(order, Err(ConstructionError::NotPlanetSector));
        }
    }
    let world = World::new();
    assert!(sector_has_planet(&world, HOME_SECTOR));
}

/// The rows of a generated table of the concept, without its header.
fn table(name: &str) -> Vec<Vec<String>> {
    let start = format!("<!-- gen:{name} -->\n");
    let block = &CONCEPT[CONCEPT.find(&start).unwrap() + start.len()..];
    block[..block.find("<!-- /gen -->").unwrap()]
        .lines()
        .skip(2)
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().replace(['`', '*'], ""))
                .collect()
        })
        .collect()
}

fn number(cell: &str) -> f64 {
    let digits = cell
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ',')
        .map(|c| if c == ',' { '.' } else { c })
        .collect::<String>();
    digits.parse().unwrap_or_else(|_| panic!("number: {cell}"))
}

fn station(name: &str) -> DockKind {
    DockKind::ALL
        .into_iter()
        .find(|kind| kind.name() == name)
        .unwrap_or_else(|| panic!("station: {name}"))
}

/// The German names of the line groups, as `scripts/trade_balance.py` has them.
fn group(name: &str) -> &'static str {
    match name {
        "Erz/Schrott → Legierung" => "ore",
        "Eis → Wasser" => "ice",
        "Silizium, Treibstoff" => "mineral",
        "Kühlmittel" => "cooling",
        "Panzerplatte" => "plate",
        "Polymer" => "polymer",
        "Nährlösung" => "nutrients",
        "Treibladung" => "propellant",
        "Bio-Extrakt" => "extract",
        "Feldfrucht" => "field",
        "Faser, Kräuter" => "garden",
        "Küche" => "kitchen",
        "Wafer" => "wafer",
        "Optik, Sensoreinheit" => "optics",
        "Elektronik" => "board",
        "Strukturteil" => "structure",
        "Energiezelle" => "cell",
        "Reparatursatz" => "kit",
        "Rumpfsektion" => "section",
        "Munition" => "ammo",
        "Maische, Edelbrand" => "still",
        "Gewebe, Mode" => "atelier",
        "Schliffstein, Schmuck, Holo-Kunst" => "jeweller",
        "Medikamente" => "medicine",
        other => panic!("line group: {other}"),
    }
}

#[test]
fn lines_are_those_of_the_concept() {
    let mut expected = Vec::new();
    for row in table("lines") {
        if row[1] == "Module" || row[1] == "Waffen" {
            continue;
        }
        let count = number(row[2].split('×').next().unwrap()) as usize;
        expected.push((station(&row[0]), group(&row[1]), count));
    }
    let lines = PRODUCTION_LINES
        .iter()
        .flat_map(|&(kind, groups)| {
            groups
                .iter()
                .map(move |&(group, count)| (kind, group, usize::from(count)))
        })
        .collect::<Vec<_>>();
    assert_eq!(lines, expected);
    for (kind, group, count) in lines {
        assert_eq!(line_groups(kind).filter(|&g| g == group).count(), count);
        assert!(recipes_for(kind).any(|recipe| recipe.line_group == group));
    }
}

#[test]
fn utilisation_inflow_planet_and_ammunition_are_those_of_the_concept() {
    let mut checked = 0;
    for row in table("game-lines") {
        let kind = station(&row[0]);
        for part in row[1].split(" · ") {
            let (name, share) = part.trim_end_matches(" %").rsplit_once(' ').unwrap();
            let found = utilisation(kind, group(name));
            assert_eq!(
                (found * 100.0).round(),
                number(share),
                "{kind:?} {name} {found}"
            );
            assert!(found <= 0.8);
            checked += 1;
        }
    }
    let groups: usize = PRODUCTION_LINES.iter().map(|(_, g)| g.len()).sum();
    assert_eq!(checked, groups);

    let mut inflow = Vec::new();
    for kind in DockKind::ALL {
        for rule in stock_rules(kind) {
            if rule.inflow_per_hour() > 0.0 {
                inflow.push((rule.good, kind, rule.inflow_per_hour().round()));
            }
        }
    }
    let mut expected = table("inflow")
        .into_iter()
        .map(|row| {
            let good = good_by_id(&row[0]).unwrap().id;
            (good, station(&row[2]), number(&row[3]))
        })
        .collect::<Vec<_>>();
    let key = |entry: &(&'static str, DockKind, f64)| (entry.0, entry.1.name());
    inflow.sort_by_key(key);
    expected.sort_by_key(key);
    assert_eq!(inflow, expected);

    let trade = stock_rules(DockKind::Trade);
    let mut goods = 0;
    for row in table("planet") {
        let Some(good) = good_by_id(&row[0]) else {
            continue;
        };
        let rate = stock_rule(DockKind::Trade, good.id)
            .unwrap()
            .planet_per_hour;
        assert_eq!(rate, number(&row[3]), "{}", good.id);
        assert_eq!(producer(good.id), Some(station(&row[2])), "{}", good.id);
        let order = container_units(good).min((rate * 3.0).ceil() as u32);
        assert_eq!(f64::from(order), number(&row[4]), "{}", good.id);
        goods += 1;
    }
    let mut packs = 0.0;
    for row in table("ammo") {
        let rate = stock_rule(DockKind::Trade, &row[0])
            .unwrap()
            .planet_per_hour;
        assert_eq!(rate, number(row.last().unwrap()), "{}", row[0]);
        packs += rate;
        goods += 1;
    }
    assert_eq!(packs.round(), 286.0);
    assert_eq!(
        trade
            .iter()
            .filter(|rule| rule.planet_per_hour > 0.0)
            .count(),
        goods
    );
}

#[test]
fn targets_follow_the_concept() {
    let rule = |kind, good| {
        let rule = stock_rule(kind, good).unwrap();
        (rule.target, rule.reorder)
    };
    // Upkeep for twelve hours, inputs for four, ordered below one.
    assert_eq!(rule(DockKind::Depot, "water"), (24, 2));
    // The store of the shipyard, its upkeep on top.
    assert_eq!(rule(DockKind::Shipyard, "hull_section"), (32, 0));
    assert_eq!(rule(DockKind::Shipyard, "structure"), (40, 40));
    assert_eq!(rule(DockKind::Shipyard, "power_cell"), (26, 15));
    // Plates are only for hulls: a container at the shipyard, which the
    // refinery can fill.
    assert_eq!(rule(DockKind::Shipyard, "hull_plate"), (50, 12));
    assert_eq!(rule(DockKind::Refinery, "hull_plate"), (50, 0));
    // No order is larger than what its producer holds.
    for kind in DockKind::ALL {
        for wanted in stock_rules(kind).iter().filter(|rule| !rule.made_here) {
            let good = good_by_id(wanted.good).unwrap();
            let Some(maker) = producer(good.id) else {
                continue;
            };
            let made = stock_rule(maker, good.id).unwrap();
            assert!(
                made.target >= wanted.target.min(container_units(good)),
                "{kind:?} {}",
                good.id
            );
        }
    }
}

/// Time of one second of production and of a step with every station.
#[test]
#[ignore = "timing, run with --release -- --ignored --nocapture"]
fn time_of_the_economy() {
    let world = || {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        for (index, kind) in MANNED_STATIONS.into_iter().enumerate() {
            let angle = core::f32::consts::TAU * index as f32 / 18.0;
            let at = Vec3::new(angle.sin(), 0.0, -angle.cos()) * 3_000.0;
            spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
        }
        fit_sector_bounds(&mut world, HOME_SECTOR);
        world
    };
    let mut alone = world();
    alone.insert_resource(Industry::default());
    let (mut sum, mut worst) = (0.0_f64, 0.0_f64);
    for hour in 1..=4 {
        let mut produced = BTreeMap::<&str, u32>::new();
        for _ in 0..3600 {
            let start = std::time::Instant::now();
            let report = advance_industry_second(&mut alone);
            let took = start.elapsed().as_secs_f64() * 1e6;
            sum += took;
            worst = worst.max(took);
            for booking in report.produced {
                *produced.entry(booking.good).or_default() += booking.units;
            }
        }
        println!("produced in hour {hour}: {produced:?}");
    }
    println!(
        "industry second: mean {:.1} us, worst {worst:.1} us",
        sum / (4.0 * 3600.0)
    );

    for with in [false, true] {
        let mut world = world();
        if with {
            world.insert_resource(Industry::default());
        }
        let (mut sum, mut worst) = (0.0_f64, 0.0_f64);
        for _ in 0..3600 {
            let start = std::time::Instant::now();
            step(&mut world);
            let took = start.elapsed().as_secs_f64() * 1e3;
            sum += took;
            worst = worst.max(took);
            world.resource_mut::<SimulationEvents>().items.clear();
        }
        println!(
            "step with economy {with}: mean {:.3} ms, worst {worst:.3} ms",
            sum / 3600.0
        );
    }
}
