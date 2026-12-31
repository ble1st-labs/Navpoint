//! The data of the station economy (`docs/trade-concept.md` §5.4, §5.8, §5.10):
//! production lines, who consumes what, and how much of each good a station
//! keeps.  The numbers are those of `scripts/trade_balance.py`.
//! [`crate::industry`] runs them.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::definitions::{CARGO_CLASSES, CargoClassDefinition};
use crate::docking::DockKind;
use crate::goods::{GOODS, GoodDefinition, GoodTier, good_by_id};
use crate::station_recipes::{RecipeOutput, STATION_RECIPES, StationRecipe, recipes_for};

/// Production lines per station and line group.  The lines for modules and
/// weapons are missing: instances are not built yet.
pub const PRODUCTION_LINES: &[(DockKind, &[(&str, u8)])] = &[
    (
        DockKind::Refinery,
        &[
            ("ore", 6),
            ("ice", 4),
            ("mineral", 3),
            ("cooling", 1),
            ("plate", 3),
        ],
    ),
    (
        DockKind::Chemistry,
        &[
            ("polymer", 3),
            ("nutrients", 2),
            ("propellant", 2),
            ("extract", 1),
        ],
    ),
    (
        DockKind::Farm,
        &[("field", 4), ("garden", 2), ("kitchen", 1)],
    ),
    (
        DockKind::Electronics,
        &[("wafer", 2), ("optics", 1), ("board", 2)],
    ),
    (
        DockKind::Industry,
        &[("structure", 3), ("cell", 1), ("kit", 1)],
    ),
    (DockKind::Shipyard, &[("section", 3)]),
    (DockKind::Arsenal, &[("ammo", 4)]),
    (
        DockKind::Manufactory,
        &[
            ("still", 2),
            ("atelier", 1),
            ("kitchen", 1),
            ("jeweller", 1),
        ],
    ),
    (DockKind::Habitat, &[("medicine", 1)]),
];

/// The manned stations which pay upkeep, one kind each.
pub const MANNED_STATIONS: [DockKind; 18] = [
    DockKind::Trade,
    DockKind::Refinery,
    DockKind::Exchange,
    DockKind::Industry,
    DockKind::Depot,
    DockKind::Habitat,
    DockKind::Guard,
    DockKind::Headquarters,
    DockKind::Research,
    DockKind::Farm,
    DockKind::Outfitter,
    DockKind::Chemistry,
    DockKind::Electronics,
    DockKind::Arsenal,
    DockKind::Manufactory,
    DockKind::Shipyard,
    DockKind::Salvage,
    DockKind::SectorHq,
];

/// Upkeep of every manned station per hour.
pub const UPKEEP: &[(&str, f64)] = &[
    ("power_cell", 1.0),
    ("coolant", 1.0),
    ("water", 2.0),
    ("food", 2.0),
    ("repair_kit", 0.25),
];

const HABITAT_DEMAND: &[(&str, f64)] = &[
    ("food", 150.0),
    ("water", 40.0),
    ("medicine", 16.0),
    ("spirits", 8.0),
    ("delicacies", 10.0),
    ("fashion", 3.0),
    ("perfume", 3.0),
    ("jewelry", 1.0),
    ("holo_art", 1.0),
];

/// Each of the two headquarters takes half of what both need.
const HEADQUARTERS_DEMAND: &[(&str, f64)] = &[
    ("delicacies", 1.0),
    ("spirits", 1.0),
    ("jewelry", 0.25),
    ("holo_art", 0.25),
    ("perfume", 0.5),
    ("fashion", 0.25),
];

const GUARD_DEMAND: &[(&str, f64)] = &[("medicine", 4.0), ("repair_kit", 4.0), ("power_cell", 4.0)];

const RESEARCH_DEMAND: &[(&str, f64)] = &[
    ("sensor_unit", 3.0),
    ("optics", 2.0),
    ("electronics", 3.0),
    ("gemstone", 1.0),
];

/// What the planet takes from its trade station per hour (§5.10).  It stands
/// for the passengers and, while nothing shoots from stock, for the fights.
pub const PLANET_DEMAND: &[(&str, f64)] = &[
    ("food", 20.0),
    ("medicine", 30.0),
    ("repair_kit", 20.0),
    ("spirits", 6.0),
    ("delicacies", 10.0),
    ("perfume", 4.0),
    ("fashion", 4.0),
    ("jewelry", 2.0),
    ("holo_art", 2.0),
    ("cannon_ammo", 120.0),
    ("ap_ammo", 45.0),
    ("rail_slug", 12.0),
    ("rail_heavy", 6.0),
    ("rail_penetrator", 6.0),
    ("swarm_pack", 8.0),
    ("swarm_hunter", 4.0),
    ("swarm_area", 4.0),
    ("swarm_dense", 3.0),
    ("missile", 8.0),
    ("missile_chaser", 4.0),
    ("missile_breaker", 4.0),
    ("missile_hardened", 3.0),
    ("torpedo", 3.0),
    ("torpedo_siege", 1.5),
    ("torpedo_emp", 1.5),
    ("torpedo_light", 2.5),
    ("mine_contact", 4.0),
    ("mine_proximity", 4.0),
    ("mine_lure", 2.0),
    ("mine_sticky", 4.0),
    ("pd_ammo", 12.0),
    ("flak_ammo", 12.0),
    ("decoy", 12.8),
];

/// What the shipyard holds ready for building.
pub const YARD_STORE: &[(&str, u32)] = &[
    ("hull_section", 32),
    ("structure", 40),
    ("electronics", 20),
    ("power_cell", 14),
];

/// Hours of consumption a consumer fills up to: recipe inputs, population and
/// planet, and upkeep.
const INPUT_HOURS: f64 = 4.0;
const UPKEEP_HOURS: f64 = 12.0;
/// A consumer orders when it holds less than this many hours.
const REORDER_HOURS: f64 = 1.0;
/// A producer makes its goods up to this many hours of the need of all.
const OUTPUT_HOURS: f64 = 2.0;
/// No output stock is kept smaller than this.
const MIN_OUTPUT: u32 = 5;
/// Volume of the large container one order fills.
pub const ORDER_VOLUME: f32 = 100.0;

/// How one station keeps one good.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StockRule {
    pub good: &'static str,
    pub class: &'static CargoClassDefinition,
    /// The station has a recipe for it: its lines fill it up to `target`, and
    /// it is never ordered.
    pub made_here: bool,
    /// What the lines of the station take per hour at the need of the game.
    pub input_per_hour: f64,
    /// Upkeep per hour, gone for good.
    pub upkeep_per_hour: f64,
    /// Population, staff and research per hour, gone for good.
    pub demand_per_hour: f64,
    /// What the planet takes per hour; only in a sector with a planet.
    pub planet_per_hour: f64,
    pub target: u32,
    /// Below this stock it is ordered; `0` for what is made here.
    pub reorder: u32,
}

impl StockRule {
    /// Gone for good per hour at a station in a sector with or without planet.
    pub fn consumed_per_hour(&self, planet: bool) -> f64 {
        let planet = if planet { self.planet_per_hour } else { 0.0 };
        self.upkeep_per_hour + self.demand_per_hour + planet
    }

    /// Raw goods arrive on their own up to the target (§5.8), ore only to a
    /// station which holds less than an hour of it.
    pub fn inflow_per_hour(&self) -> f64 {
        let raw = good_by_id(self.good).is_some_and(|good| good.tier == GoodTier::Raw);
        if raw { self.input_per_hour } else { 0.0 }
    }

    /// All this station takes of it per hour, its own lines included.
    pub fn taken_per_hour(&self) -> f64 {
        self.input_per_hour + self.consumed_per_hour(true)
    }
}

/// The cargo class of a good; there is one for every good.
pub fn good_class(good: &str) -> Option<&'static CargoClassDefinition> {
    CARGO_CLASSES.iter().copied().find(|class| class.id == good)
}

/// Units of `good` in one large container.
pub fn container_units(good: &GoodDefinition) -> u32 {
    (f64::from(ORDER_VOLUME) / f64::from(good.unit_volume) + 1e-3).floor() as u32
}

/// The lines of a station, in the order [`crate::industry`] numbers them: the
/// group of each.
pub fn line_groups(kind: DockKind) -> impl Iterator<Item = &'static str> {
    PRODUCTION_LINES
        .iter()
        .filter(move |(station, _)| *station == kind)
        .flat_map(|(_, groups)| groups.iter())
        .flat_map(|&(group, count)| std::iter::repeat_n(group, usize::from(count)))
}

/// The recipe which sets price and need of `good`: the first one.
pub fn primary_recipe(good: &str) -> Option<&'static StationRecipe> {
    STATION_RECIPES
        .iter()
        .find(|recipe| matches!(recipe.output, RecipeOutput::Good(id) if id == good))
}

/// The station which makes `good`; raw goods have none.
pub fn producer(good: &str) -> Option<DockKind> {
    primary_recipe(good).map(|recipe| recipe.station)
}

struct Economy {
    /// Units per hour of every good which the game consumes, directly or as an
    /// input on the way.
    need: BTreeMap<&'static str, f64>,
    /// By the index of the station in [`DockKind::ALL`].
    rules: Vec<Vec<StockRule>>,
}

fn economy() -> &'static Economy {
    static ECONOMY: OnceLock<Economy> = OnceLock::new();
    ECONOMY.get_or_init(build)
}

/// Units of `good` per hour which the whole game needs.
pub fn game_need(good: &str) -> f64 {
    economy().need.get(good).copied().unwrap_or(0.0)
}

/// What a station of `kind` keeps, in the order of [`GOODS`]; empty for those
/// without economy.
pub fn stock_rules(kind: DockKind) -> &'static [StockRule] {
    let index = DockKind::ALL.iter().position(|&other| other == kind);
    index.map_or(&[], |index| economy().rules[index].as_slice())
}

/// The rule of a station for one good.
pub fn stock_rule(kind: DockKind, good: &str) -> Option<&'static StockRule> {
    stock_rules(kind).iter().find(|rule| rule.good == good)
}

/// Share of the time the lines of one group are busy at the need of the game.
pub fn utilisation(kind: DockKind, group: &str) -> f64 {
    let lines = line_groups(kind).filter(|&other| other == group).count();
    let seconds: f64 = recipes_for(kind)
        .filter(|recipe| recipe.line_group == group)
        .filter_map(|recipe| {
            let RecipeOutput::Good(good) = recipe.output else {
                return None;
            };
            (primary_recipe(good) == Some(recipe))
                .then(|| game_need(good) / f64::from(recipe.quantity) * f64::from(recipe.seconds))
        })
        .sum();
    seconds / (lines.max(1) as f64 * 3600.0)
}

fn all_final_demand() -> impl Iterator<Item = (&'static str, f64)> {
    let upkeep = MANNED_STATIONS.iter().flat_map(|_| UPKEEP);
    upkeep
        .chain(HABITAT_DEMAND)
        .chain(HEADQUARTERS_DEMAND)
        .chain(HEADQUARTERS_DEMAND)
        .chain(GUARD_DEMAND)
        .chain(RESEARCH_DEMAND)
        .chain(PLANET_DEMAND)
        .copied()
}

fn need_of(
    good: &'static str,
    demand: &BTreeMap<&'static str, f64>,
    need: &mut BTreeMap<&'static str, f64>,
) -> f64 {
    if let Some(&known) = need.get(good) {
        return known;
    }
    let mut total = demand.get(good).copied().unwrap_or(0.0);
    // The recipes have no cycles, so this ends.
    for other in GOODS {
        let Some(recipe) = primary_recipe(other.id) else {
            continue;
        };
        for &(input, quantity) in recipe.inputs {
            if input == good {
                total += need_of(other.id, demand, need) / f64::from(recipe.quantity)
                    * f64::from(quantity);
            }
        }
    }
    need.insert(good, total);
    total
}

/// Amounts by good, before targets are set.
#[derive(Default, Clone, Copy)]
struct Draft {
    made_here: bool,
    input: f64,
    upkeep: f64,
    demand: f64,
    planet: f64,
    store: u32,
}

fn draft(kind: DockKind, need: &BTreeMap<&'static str, f64>) -> BTreeMap<&'static str, Draft> {
    let mut drafts = BTreeMap::<&'static str, Draft>::new();
    let has_lines = line_groups(kind).next().is_some();
    for recipe in recipes_for(kind).filter(|_| has_lines) {
        let RecipeOutput::Good(good) = recipe.output else {
            continue;
        };
        drafts.entry(good).or_default().made_here = true;
        if primary_recipe(good) != Some(recipe) {
            continue;
        }
        let runs = need.get(good).copied().unwrap_or(0.0) / f64::from(recipe.quantity);
        for &(input, quantity) in recipe.inputs {
            drafts.entry(input).or_default().input += runs * f64::from(quantity);
        }
    }
    let mut add = |list: &[(&'static str, f64)], field: fn(&mut Draft) -> &mut f64| {
        for &(good, amount) in list {
            *field(drafts.entry(good).or_default()) += amount;
        }
    };
    if MANNED_STATIONS.contains(&kind) {
        add(UPKEEP, |draft| &mut draft.upkeep);
    }
    let demand = match kind {
        DockKind::Habitat => HABITAT_DEMAND,
        DockKind::Headquarters | DockKind::SectorHq => HEADQUARTERS_DEMAND,
        DockKind::Guard => GUARD_DEMAND,
        DockKind::Research => RESEARCH_DEMAND,
        _ => &[],
    };
    add(demand, |draft| &mut draft.demand);
    if kind == DockKind::Trade {
        add(PLANET_DEMAND, |draft| &mut draft.planet);
    }
    if kind == DockKind::Shipyard {
        for &(good, amount) in YARD_STORE {
            drafts.entry(good).or_default().store = amount;
        }
    }
    drafts
}

/// Whole units, without the noise of the sums before.
fn units(amount: f64) -> u32 {
    (amount - 1e-6).ceil().max(0.0) as u32
}

/// What a consumer fills up to and below what it orders.
fn consumer_limits(good: &GoodDefinition, draft: &Draft) -> (u32, u32) {
    let target = units(draft.input * INPUT_HOURS)
        + units(draft.upkeep * UPKEEP_HOURS)
        + units(draft.demand * INPUT_HOURS)
        + units(draft.planet * INPUT_HOURS)
        + draft.store;
    if target == 0 {
        // An input nobody needs steadily, as the plates of the shipyard: one
        // container of it.
        let target = container_units(good);
        return (target, target / 4);
    }
    let hourly = draft.input + draft.upkeep + draft.demand + draft.planet;
    (target, units(hourly * REORDER_HOURS) + draft.store)
}

fn build() -> Economy {
    let mut demand = BTreeMap::new();
    for (good, amount) in all_final_demand() {
        *demand.entry(good).or_insert(0.0) += amount;
    }
    let mut need = BTreeMap::new();
    for good in GOODS {
        need_of(good.id, &demand, &mut need);
    }
    let drafts = DockKind::ALL.map(|kind| draft(kind, &need));
    // The largest amount one order can ask of each good.
    let mut largest = BTreeMap::<&str, u32>::new();
    for (good, draft) in drafts.iter().flatten() {
        let Some(good) = good_by_id(good).filter(|_| !draft.made_here) else {
            continue;
        };
        let lot = consumer_limits(good, draft).0.min(container_units(good));
        let slot = largest.entry(good.id).or_default();
        *slot = (*slot).max(lot);
    }
    let rules = drafts
        .into_iter()
        .map(|drafts| {
            GOODS
                .iter()
                .filter_map(|good| {
                    let draft = drafts.get(good.id)?;
                    let class = good_class(good.id)?;
                    let (target, reorder) = if draft.made_here {
                        let hours = units(need.get(good.id).copied().unwrap_or(0.0) * OUTPUT_HOURS);
                        let order = largest.get(good.id).copied().unwrap_or(0);
                        (hours.max(order).max(draft.store).max(MIN_OUTPUT), 0)
                    } else {
                        consumer_limits(good, draft)
                    };
                    Some(StockRule {
                        good: good.id,
                        class,
                        made_here: draft.made_here,
                        input_per_hour: draft.input,
                        upkeep_per_hour: draft.upkeep,
                        demand_per_hour: draft.demand,
                        planet_per_hour: draft.planet,
                        target,
                        reorder,
                    })
                })
                .collect()
        })
        .collect();
    Economy { need, rules }
}
