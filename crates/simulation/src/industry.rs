//! The station economy (`docs/trade-concept.md` §5.8, §5.10): once a second
//! every standing station of every sector takes in raw goods, finishes and
//! starts production runs and consumes.  Its stock is [`TerminalStocks`].
//!
//! Stations are the [`Installation`] entities, which stay in the world whatever
//! sector is loaded, so there is no second path for sectors without the player.
//! Without the [`Industry`] resource nothing happens.  Goods are whole units;
//! a rate per hour is spread over the seconds without keeping remainders.
//! Nothing carries goods between stations yet.

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

use crate::docking::DockKind;
use crate::economy::{StockRule, game_need, good_class, line_groups, stock_rule, stock_rules};
use crate::installation::Installation;
use crate::sectors::sector_has_planet;
use crate::station_modules::StationHull;
use crate::station_recipes::{RecipeOutput, StationRecipe, recipes_for};
use crate::terminal::TerminalStocks;

/// Simulation steps per second of production.
pub const INDUSTRY_TICKS_PER_SECOND: u32 = 60;

/// The share of the golden ratio: its multiples spread evenly over 0..1.
const GOLDEN_SHARE: f64 = 0.618;
/// Numbers of the postings of one station in that sequence.
const START_STRIDE: usize = 64;

/// One production run on one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineJob {
    pub recipe: &'static StationRecipe,
    /// Seconds until the output is in the stock.
    pub remaining: u32,
}

/// The running production of all sectors.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct Industry {
    /// Seconds run.  The first one gives the standing stations their start
    /// stock.
    pub second: u64,
    /// Steps into the running second.
    pub tick: u32,
    /// The busy lines by sector, station (index in [`DockKind::ALL`]) and line
    /// (order of [`line_groups`]).  The inputs of a job are gone from the stock.
    pub jobs: BTreeMap<(u32, usize, u8), LineJob>,
}

impl Industry {
    /// An economy which gives no start stock.
    pub fn without_start_stock() -> Self {
        Self {
            second: 1,
            ..Self::default()
        }
    }
}

/// Goods which appeared in or vanished from the stock of one station.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Booking {
    pub sector: u32,
    pub station: DockKind,
    pub good: &'static str,
    pub units: u32,
}

/// What one second of production changed, in the order it happened.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndustryReport {
    /// Raw goods which arrived on their own.
    pub inflow: Vec<Booking>,
    /// Outputs of finished runs.
    pub produced: Vec<Booking>,
    /// Inputs of started runs.
    pub used: Vec<Booking>,
    /// Upkeep, demand and planet.
    pub consumed: Vec<Booking>,
}

/// The stations which take part, sorted by sector and kind: those with a stock
/// rule which still stand.  A destroyed station neither makes nor takes.
pub fn economy_sites(world: &mut World) -> Vec<(u32, DockKind)> {
    let sites = world
        .query::<(&Installation, Option<&StationHull>)>()
        .iter(world)
        .filter(|(_, hull)| hull.is_none_or(|hull| hull.hull > 0.0))
        .filter(|(station, _)| !stock_rules(station.kind).is_empty())
        .map(|(station, _)| TerminalStocks::key(station.sector, station.kind))
        .collect::<BTreeSet<_>>();
    sites
        .into_iter()
        .map(|(sector, kind)| (sector, DockKind::ALL[kind]))
        .collect()
}

/// Whole units of an hourly rate which fall into second `second`, counted from
/// 1.
fn due(second: u64, per_hour: f64) -> u32 {
    const SCALE: u128 = 1_000_000;
    let rate = (per_hour.max(0.0) * SCALE as f64).round() as u128;
    let by = |second: u64| u128::from(second) * rate / (3600 * SCALE);
    (by(second) - by(second.saturating_sub(1))) as u32
}

/// One step of production; every [`INDUSTRY_TICKS_PER_SECOND`] steps a second.
pub(crate) fn advance_industry(world: &mut World) {
    let Some(mut industry) = world.get_resource_mut::<Industry>() else {
        return;
    };
    industry.tick += 1;
    if industry.tick >= INDUSTRY_TICKS_PER_SECOND {
        industry.tick = 0;
        advance_industry_second(world);
    }
}

/// One second of production in every sector.  Does nothing without
/// [`Industry`].
pub fn advance_industry_second(world: &mut World) -> IndustryReport {
    let mut report = IndustryReport::default();
    if world.get_resource::<Industry>().is_none() {
        return report;
    }
    let sites = economy_sites(world)
        .into_iter()
        .map(|(sector, kind)| (sector, kind, sector_has_planet(world, sector)))
        .collect::<Vec<_>>();
    world.init_resource::<TerminalStocks>();
    world.resource_scope(|world, mut industry: Mut<Industry>| {
        let mut stocks = world.resource_mut::<TerminalStocks>();
        industry.second += 1;
        for (sector, kind, planet) in sites {
            let mut site = Site {
                sector,
                kind,
                stocks: &mut stocks,
                report: &mut report,
            };
            if industry.second == 1 {
                site.start_stock();
            }
            site.finish_runs(&mut industry);
            site.take_inflow(industry.second);
            site.consume(industry.second, planet);
            site.start_runs(&mut industry);
        }
    });
    crate::orders::advance_orders(world);
    report
}

struct Site<'a> {
    sector: u32,
    kind: DockKind,
    stocks: &'a mut TerminalStocks,
    report: &'a mut IndustryReport,
}

impl Site<'_> {
    fn have(&self, rule: &StockRule) -> u32 {
        self.stocks.units(self.sector, self.kind, rule.class)
    }

    fn booking(&self, rule: &StockRule, units: u32) -> Booking {
        Booking {
            sector: self.sector,
            station: self.kind,
            good: rule.good,
            units,
        }
    }

    fn put(&mut self, rule: &StockRule, units: u32) {
        self.stocks.put(self.sector, self.kind, rule.class, units);
    }

    fn take(&mut self, rule: &StockRule, units: u32) -> u32 {
        self.stocks.take(self.sector, self.kind, rule.class, units)
    }

    /// Every input and output, where nothing lies yet: between an hour of the
    /// need and the target.  A fixed sequence scatters the amounts, so that no
    /// station starts short and the orders set in one after the other.
    fn start_stock(&mut self) {
        let station = TerminalStocks::key(self.sector, self.kind).1;
        for (index, rule) in stock_rules(self.kind).iter().enumerate() {
            let hourly = if rule.made_here {
                game_need(rule.good)
            } else {
                rule.taken_per_hour()
            };
            let hour = ((hourly - 1e-6).ceil().max(0.0) as u32).min(rule.target);
            let number = station * START_STRIDE + index + 1;
            let share = (number as f64 * GOLDEN_SHARE).fract();
            let above = (f64::from(rule.target - hour) * share).floor() as u32;
            if self.have(rule) == 0 {
                self.put(rule, hour + above);
            }
        }
    }

    fn finish_runs(&mut self, industry: &mut Industry) {
        let (sector, index) = TerminalStocks::key(self.sector, self.kind);
        let mut finished = Vec::new();
        for (&line, job) in industry
            .jobs
            .range_mut((sector, index, 0)..=(sector, index, u8::MAX))
        {
            job.remaining = job.remaining.saturating_sub(1);
            if job.remaining == 0 {
                finished.push((line, job.recipe));
            }
        }
        for (line, recipe) in finished {
            industry.jobs.remove(&line);
            let RecipeOutput::Good(good) = recipe.output else {
                continue;
            };
            if let Some(rule) = stock_rule(self.kind, good) {
                self.put(rule, recipe.quantity);
                let booking = self.booking(rule, recipe.quantity);
                self.report.produced.push(booking);
            }
        }
    }

    fn take_inflow(&mut self, second: u64) {
        for rule in stock_rules(self.kind) {
            let amount = due(second, rule.inflow_per_hour());
            if amount == 0 {
                continue;
            }
            let have = self.have(rule);
            // Ore comes from the miners and gas from the collectors; the
            // inflow only helps out.
            if matches!(rule.good, "ore" | "gas") && have >= rule.reorder {
                continue;
            }
            let amount = amount.min(rule.target.saturating_sub(have));
            if amount > 0 {
                self.put(rule, amount);
                let booking = self.booking(rule, amount);
                self.report.inflow.push(booking);
            }
        }
    }

    fn consume(&mut self, second: u64, planet: bool) {
        for rule in stock_rules(self.kind) {
            let amount = due(second, rule.consumed_per_hour(planet));
            if amount == 0 {
                continue;
            }
            let taken = self.take(rule, amount);
            if taken > 0 {
                let booking = self.booking(rule, taken);
                self.report.consumed.push(booking);
            }
        }
    }

    /// Every free line takes the recipe of its group whose output is furthest
    /// below its target and whose inputs are there; of equals the first.
    fn start_runs(&mut self, industry: &mut Industry) {
        let (sector, index) = TerminalStocks::key(self.sector, self.kind);
        for (line, group) in (0_u8..).zip(line_groups(self.kind)) {
            if industry.jobs.contains_key(&(sector, index, line)) {
                continue;
            }
            // Output of the running jobs counts as if it were there.
            let pending = |good: &'static str| -> u32 {
                industry
                    .jobs
                    .range((sector, index, 0)..=(sector, index, u8::MAX))
                    .filter(|(_, job)| job.recipe.output == RecipeOutput::Good(good))
                    .map(|(_, job)| job.recipe.quantity)
                    .sum()
            };
            let mut best: Option<(&'static StationRecipe, u64, u64)> = None;
            for recipe in recipes_for(self.kind).filter(|recipe| recipe.line_group == group) {
                let RecipeOutput::Good(good) = recipe.output else {
                    continue;
                };
                let Some(rule) = stock_rule(self.kind, good) else {
                    continue;
                };
                let filled = u64::from(self.have(rule) + pending(good));
                let target = u64::from(rule.target);
                if filled >= target
                    || best.is_some_and(|(_, other, of)| filled * of >= other * target)
                {
                    continue;
                }
                let supplied = recipe.inputs.iter().all(|&(input, quantity)| {
                    good_class(input).is_some_and(|class| {
                        self.stocks.units(self.sector, self.kind, class) >= quantity
                    })
                });
                if supplied {
                    best = Some((recipe, filled, target));
                }
            }
            let Some((recipe, ..)) = best else {
                continue;
            };
            for &(input, quantity) in recipe.inputs {
                if let Some(class) = good_class(input) {
                    self.stocks.take(self.sector, self.kind, class, quantity);
                    self.report.used.push(Booking {
                        sector,
                        station: self.kind,
                        good: input,
                        units: quantity,
                    });
                }
            }
            industry.jobs.insert(
                (sector, index, line),
                LineJob {
                    recipe,
                    remaining: recipe.seconds,
                },
            );
        }
    }
}
