//! What the stations make (`docs/trade-concept.md` §4): one recipe per good,
//! per module family and size, and per reactor.
//!
//! Data only: nothing produces yet, and the number of lines per group
//! (`docs/trade-concept.md` §5.4) comes with the production.

use crate::definitions::ModuleSize::{self, Large, Medium, Small};
use crate::docking::DockKind;

/// What one run of a recipe yields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeOutput {
    /// A good of [`crate::GOODS`].
    Good(&'static str),
    /// A module or weapon instance; variants cost the same as the base form.
    Module {
        family: &'static str,
        size: ModuleSize,
    },
    /// A reactor module ID, `module.reactor.<variant>.<level>`.
    Reactor(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationRecipe {
    /// `<station>.<output>`; a second recipe of a good also names its input.
    pub id: &'static str,
    pub station: DockKind,
    /// Lines of a station only take the recipes of their group.
    pub line_group: &'static str,
    pub output: RecipeOutput,
    /// Units per run.
    pub quantity: u32,
    /// Goods taken per run, as `(good_id, quantity)`.
    pub inputs: &'static [(&'static str, u32)],
    pub seconds: u32,
    pub energy_per_second: u32,
}

const fn good(id: &'static str) -> RecipeOutput {
    RecipeOutput::Good(id)
}

const fn module(family: &'static str, size: ModuleSize) -> RecipeOutput {
    RecipeOutput::Module { family, size }
}

macro_rules! recipe {
    ($id:literal, $station:ident, $group:literal, $output:expr, $quantity:literal, $inputs:expr,
     $seconds:literal, $energy:literal) => {
        StationRecipe {
            id: $id,
            station: DockKind::$station,
            line_group: $group,
            output: $output,
            quantity: $quantity,
            inputs: $inputs,
            seconds: $seconds,
            energy_per_second: $energy,
        }
    };
}

/// A reactor takes `count` of each of its four parts.
macro_rules! reactor {
    ($variant:literal, $level:literal, $count:literal, $seconds:literal) => {
        StationRecipe {
            id: concat!("industry.reactor.", $variant, ".", $level),
            station: DockKind::Industry,
            line_group: "modules",
            output: RecipeOutput::Reactor(concat!("module.reactor.", $variant, ".", $level)),
            quantity: 1,
            inputs: &[
                ("structure", $count),
                ("electronics", $count),
                ("power_cell", $count),
                ("coolant", $count),
            ],
            seconds: $seconds,
            energy_per_second: 32,
        }
    };
}

/// All recipes, station by station.  Of two recipes of a good the first sets
/// its base price.
#[rustfmt::skip]
pub const STATION_RECIPES: &[StationRecipe] = &[
    // Raffinerie
    recipe!("refinery.alloy", Refinery, "ore", good("alloy"), 1, &[("ore", 2)], 20, 16),
    recipe!("refinery.alloy.salvage", Refinery, "ore", good("alloy"), 1, &[("salvage", 3)], 30, 16),
    recipe!("refinery.water", Refinery, "ice", good("water"), 2, &[("ice", 4)], 20, 24),
    recipe!("refinery.silicon", Refinery, "mineral", good("silicon"), 1, &[("silicate", 2)], 30, 18),
    recipe!("refinery.fuel", Refinery, "mineral", good("fuel"), 1, &[("gas", 2)], 30, 18),
    recipe!("refinery.coolant", Refinery, "cooling", good("coolant"), 1, &[("water", 1), ("gas", 1)], 20, 14),
    recipe!("refinery.hull_plate", Refinery, "plate", good("hull_plate"), 1, &[("alloy", 2), ("polymer", 1)], 40, 20),
    // Chemiewerk
    recipe!("chemistry.polymer", Chemistry, "polymer", good("polymer"), 1, &[("gas", 2), ("water", 1)], 30, 16),
    recipe!("chemistry.nutrients", Chemistry, "nutrients", good("nutrients"), 2, &[("gas", 1), ("water", 1)], 20, 12),
    recipe!("chemistry.propellant", Chemistry, "propellant", good("propellant"), 2, &[("fuel", 1), ("polymer", 1)], 30, 20),
    recipe!("chemistry.bio_extract", Chemistry, "extract", good("bio_extract"), 1, &[("herbs", 3), ("water", 1)], 40, 16),
    // Farm
    recipe!("farm.crops", Farm, "field", good("crops"), 3, &[("water", 1), ("nutrients", 1)], 60, 10),
    recipe!("farm.fiber", Farm, "garden", good("fiber"), 2, &[("water", 1), ("nutrients", 1)], 60, 10),
    recipe!("farm.herbs", Farm, "garden", good("herbs"), 2, &[("water", 1), ("nutrients", 1)], 80, 12),
    recipe!("farm.food", Farm, "kitchen", good("food"), 3, &[("crops", 2), ("water", 1)], 40, 10),
    // Elektronikwerk
    recipe!("electronics.wafer", Electronics, "wafer", good("wafer"), 2, &[("silicon", 1), ("water", 1)], 40, 24),
    recipe!("electronics.optics", Electronics, "optics", good("optics"), 1, &[("crystal_raw", 1), ("silicon", 1)], 50, 24),
    recipe!("electronics.electronics", Electronics, "board", good("electronics"), 1, &[("wafer", 2), ("alloy", 1), ("polymer", 1)], 40, 24),
    recipe!("electronics.sensor_unit", Electronics, "optics", good("sensor_unit"), 1, &[("electronics", 1), ("optics", 1)], 50, 24),
    recipe!("electronics.capacitor.s", Electronics, "modules", module("capacitor", Small), 1, &[("structure", 1), ("electronics", 2), ("coolant", 2)], 100, 24),
    recipe!("electronics.capacitor.m", Electronics, "modules", module("capacitor", Medium), 1, &[("structure", 2), ("electronics", 4), ("coolant", 4)], 150, 24),
    recipe!("electronics.capacitor.l", Electronics, "modules", module("capacitor", Large), 1, &[("structure", 4), ("electronics", 8), ("coolant", 8)], 300, 24),
    recipe!("electronics.survey.s", Electronics, "modules", module("survey", Small), 1, &[("structure", 1), ("electronics", 1), ("sensor_unit", 1)], 100, 24),
    recipe!("electronics.survey.m", Electronics, "modules", module("survey", Medium), 1, &[("structure", 2), ("electronics", 2), ("sensor_unit", 2)], 150, 24),
    recipe!("electronics.survey.l", Electronics, "modules", module("survey", Large), 1, &[("structure", 4), ("electronics", 4), ("sensor_unit", 4)], 300, 24),
    recipe!("electronics.transfer.s", Electronics, "modules", module("transfer", Small), 1, &[("structure", 2), ("electronics", 1), ("power_cell", 1)], 100, 24),
    recipe!("electronics.transfer.m", Electronics, "modules", module("transfer", Medium), 1, &[("structure", 4), ("electronics", 2), ("power_cell", 2)], 150, 24),
    recipe!("electronics.transfer.l", Electronics, "modules", module("transfer", Large), 1, &[("structure", 8), ("electronics", 4), ("power_cell", 4)], 300, 24),
    recipe!("electronics.utility.s", Electronics, "modules", module("utility", Small), 1, &[("structure", 1), ("electronics", 2)], 80, 24),
    recipe!("electronics.utility.m", Electronics, "modules", module("utility", Medium), 1, &[("structure", 2), ("electronics", 4)], 120, 24),
    recipe!("electronics.utility.l", Electronics, "modules", module("utility", Large), 1, &[("structure", 4), ("electronics", 8)], 240, 24),
    // Industriewerk
    recipe!("industry.structure", Industry, "structure", good("structure"), 1, &[("alloy", 2)], 30, 16),
    recipe!("industry.power_cell", Industry, "cell", good("power_cell"), 1, &[("fuel", 1), ("alloy", 1)], 30, 20),
    recipe!("industry.repair_kit", Industry, "kit", good("repair_kit"), 2, &[("structure", 1), ("electronics", 1), ("polymer", 1)], 60, 24),
    recipe!("industry.mining_beam.s", Industry, "modules", module("mining_beam", Small), 1, &[("structure", 1), ("electronics", 1), ("power_cell", 1)], 80, 24),
    recipe!("industry.mining_beam.m", Industry, "modules", module("mining_beam", Medium), 1, &[("structure", 2), ("electronics", 2), ("power_cell", 2)], 120, 24),
    recipe!("industry.mining_beam.l", Industry, "modules", module("mining_beam", Large), 1, &[("structure", 4), ("electronics", 4), ("power_cell", 4)], 240, 24),
    recipe!("industry.mining_beam_turret.s", Industry, "modules", module("mining_beam_turret", Small), 1, &[("structure", 2), ("electronics", 1), ("power_cell", 1)], 80, 24),
    recipe!("industry.mining_beam_turret.m", Industry, "modules", module("mining_beam_turret", Medium), 1, &[("structure", 3), ("electronics", 2), ("power_cell", 2)], 120, 24),
    recipe!("industry.mining_beam_turret.l", Industry, "modules", module("mining_beam_turret", Large), 1, &[("structure", 6), ("electronics", 4), ("power_cell", 4)], 240, 24),
    recipe!("industry.engine.s", Industry, "modules", module("engine", Small), 1, &[("structure", 3), ("electronics", 2), ("power_cell", 2)], 150, 32),
    recipe!("industry.engine.m", Industry, "modules", module("engine", Medium), 1, &[("structure", 6), ("electronics", 4), ("power_cell", 4)], 225, 32),
    recipe!("industry.engine.l", Industry, "modules", module("engine", Large), 1, &[("structure", 12), ("electronics", 8), ("power_cell", 8)], 450, 32),
    recipe!("industry.cargo.s", Industry, "modules", module("cargo", Small), 1, &[("structure", 2)], 60, 24),
    recipe!("industry.cargo.m", Industry, "modules", module("cargo", Medium), 1, &[("structure", 4)], 90, 24),
    recipe!("industry.cargo.l", Industry, "modules", module("cargo", Large), 1, &[("structure", 8)], 180, 24),
    recipe!("industry.mining.s", Industry, "modules", module("mining", Small), 1, &[("structure", 1), ("electronics", 1), ("optics", 1)], 100, 24),
    recipe!("industry.mining.m", Industry, "modules", module("mining", Medium), 1, &[("structure", 2), ("electronics", 2), ("optics", 2)], 150, 24),
    recipe!("industry.mining.l", Industry, "modules", module("mining", Large), 1, &[("structure", 4), ("electronics", 4), ("optics", 4)], 300, 24),
    // Werft
    recipe!("shipyard.hull_section", Shipyard, "section", good("hull_section"), 1, &[("structure", 2), ("hull_plate", 2)], 120, 32),
    recipe!("shipyard.production.s", Shipyard, "modules", module("production", Small), 1, &[("structure", 4), ("electronics", 2), ("power_cell", 1)], 150, 32),
    recipe!("shipyard.production.m", Shipyard, "modules", module("production", Medium), 1, &[("structure", 8), ("electronics", 4), ("power_cell", 2)], 225, 32),
    recipe!("shipyard.production.l", Shipyard, "modules", module("production", Large), 1, &[("structure", 16), ("electronics", 8), ("power_cell", 4)], 450, 32),
    recipe!("shipyard.repair.s", Shipyard, "modules", module("repair", Small), 1, &[("structure", 2), ("electronics", 1), ("sensor_unit", 1)], 100, 32),
    recipe!("shipyard.repair.m", Shipyard, "modules", module("repair", Medium), 1, &[("structure", 4), ("electronics", 2), ("sensor_unit", 2)], 150, 32),
    recipe!("shipyard.repair.l", Shipyard, "modules", module("repair", Large), 1, &[("structure", 8), ("electronics", 4), ("sensor_unit", 4)], 300, 32),
    recipe!("shipyard.construction.s", Shipyard, "modules", module("construction", Small), 1, &[("structure", 4), ("electronics", 2), ("power_cell", 2)], 200, 32),
    recipe!("shipyard.construction.m", Shipyard, "modules", module("construction", Medium), 1, &[("structure", 8), ("electronics", 4), ("power_cell", 4)], 300, 32),
    recipe!("shipyard.construction.l", Shipyard, "modules", module("construction", Large), 1, &[("structure", 16), ("electronics", 8), ("power_cell", 8)], 600, 32),
    recipe!("shipyard.hangar.s", Shipyard, "modules", module("hangar", Small), 1, &[("electronics", 1), ("power_cell", 1), ("hull_section", 2)], 300, 32),
    recipe!("shipyard.hangar.m", Shipyard, "modules", module("hangar", Medium), 1, &[("electronics", 2), ("power_cell", 2), ("hull_section", 4)], 450, 32),
    recipe!("shipyard.hangar.l", Shipyard, "modules", module("hangar", Large), 1, &[("electronics", 4), ("power_cell", 4), ("hull_section", 8)], 900, 32),
    // Arsenal
    recipe!("arsenal.cannon_ammo", Arsenal, "ammo", good("cannon_ammo"), 10, &[("alloy", 1), ("propellant", 1)], 40, 20),
    recipe!("arsenal.ap_ammo", Arsenal, "ammo", good("ap_ammo"), 6, &[("alloy", 2), ("propellant", 1)], 50, 20),
    recipe!("arsenal.rail_slug", Arsenal, "ammo", good("rail_slug"), 4, &[("alloy", 2), ("power_cell", 1)], 60, 24),
    recipe!("arsenal.rail_heavy", Arsenal, "ammo", good("rail_heavy"), 3, &[("alloy", 3), ("power_cell", 1)], 60, 24),
    recipe!("arsenal.rail_penetrator", Arsenal, "ammo", good("rail_penetrator"), 3, &[("alloy", 2), ("structure", 1), ("power_cell", 1)], 80, 24),
    recipe!("arsenal.swarm_pack", Arsenal, "ammo", good("swarm_pack"), 4, &[("structure", 1), ("electronics", 1), ("propellant", 2)], 80, 24),
    recipe!("arsenal.swarm_hunter", Arsenal, "ammo", good("swarm_hunter"), 4, &[("structure", 1), ("sensor_unit", 1), ("propellant", 2)], 100, 24),
    recipe!("arsenal.swarm_area", Arsenal, "ammo", good("swarm_area"), 4, &[("structure", 1), ("electronics", 1), ("propellant", 3)], 100, 24),
    recipe!("arsenal.swarm_dense", Arsenal, "ammo", good("swarm_dense"), 3, &[("structure", 1), ("electronics", 1), ("propellant", 3)], 100, 24),
    recipe!("arsenal.missile", Arsenal, "ammo", good("missile"), 4, &[("structure", 1), ("sensor_unit", 1), ("propellant", 2)], 100, 24),
    recipe!("arsenal.missile_chaser", Arsenal, "ammo", good("missile_chaser"), 4, &[("structure", 1), ("sensor_unit", 1), ("propellant", 3)], 120, 24),
    recipe!("arsenal.missile_breaker", Arsenal, "ammo", good("missile_breaker"), 4, &[("structure", 1), ("sensor_unit", 1), ("propellant", 2), ("power_cell", 1)], 120, 24),
    recipe!("arsenal.missile_hardened", Arsenal, "ammo", good("missile_hardened"), 3, &[("structure", 1), ("sensor_unit", 1), ("electronics", 1), ("propellant", 2)], 120, 24),
    recipe!("arsenal.torpedo", Arsenal, "ammo", good("torpedo"), 2, &[("structure", 2), ("sensor_unit", 1), ("propellant", 4)], 160, 32),
    recipe!("arsenal.torpedo_siege", Arsenal, "ammo", good("torpedo_siege"), 2, &[("structure", 3), ("sensor_unit", 1), ("propellant", 5)], 180, 32),
    recipe!("arsenal.torpedo_emp", Arsenal, "ammo", good("torpedo_emp"), 2, &[("structure", 2), ("sensor_unit", 1), ("power_cell", 3), ("propellant", 3)], 180, 32),
    recipe!("arsenal.torpedo_light", Arsenal, "ammo", good("torpedo_light"), 3, &[("structure", 2), ("sensor_unit", 1), ("propellant", 4)], 140, 32),
    recipe!("arsenal.mine_contact", Arsenal, "ammo", good("mine_contact"), 6, &[("structure", 1), ("propellant", 2)], 60, 20),
    recipe!("arsenal.mine_proximity", Arsenal, "ammo", good("mine_proximity"), 6, &[("structure", 1), ("electronics", 1), ("propellant", 2)], 80, 20),
    recipe!("arsenal.mine_lure", Arsenal, "ammo", good("mine_lure"), 4, &[("structure", 1), ("electronics", 1), ("polymer", 1), ("propellant", 2)], 80, 20),
    recipe!("arsenal.mine_sticky", Arsenal, "ammo", good("mine_sticky"), 5, &[("structure", 1), ("polymer", 2), ("propellant", 2)], 80, 20),
    recipe!("arsenal.pd_ammo", Arsenal, "ammo", good("pd_ammo"), 10, &[("alloy", 1), ("propellant", 1)], 40, 20),
    recipe!("arsenal.flak_ammo", Arsenal, "ammo", good("flak_ammo"), 8, &[("alloy", 1), ("propellant", 2)], 50, 20),
    recipe!("arsenal.decoy", Arsenal, "ammo", good("decoy"), 1, &[("alloy", 1), ("ore", 1)], 40, 16),
    recipe!("arsenal.pulse_laser.s", Arsenal, "weapons", module("pulse_laser", Small), 1, &[("structure", 1), ("electronics", 1)], 80, 24),
    recipe!("arsenal.pulse_laser.m", Arsenal, "weapons", module("pulse_laser", Medium), 1, &[("structure", 2), ("electronics", 2)], 120, 24),
    recipe!("arsenal.pulse_laser.l", Arsenal, "weapons", module("pulse_laser", Large), 1, &[("structure", 4), ("electronics", 4)], 240, 24),
    recipe!("arsenal.pulse_turret.s", Arsenal, "weapons", module("pulse_turret", Small), 1, &[("structure", 2), ("electronics", 1)], 80, 24),
    recipe!("arsenal.pulse_turret.m", Arsenal, "weapons", module("pulse_turret", Medium), 1, &[("structure", 3), ("electronics", 2)], 120, 24),
    recipe!("arsenal.pulse_turret.l", Arsenal, "weapons", module("pulse_turret", Large), 1, &[("structure", 6), ("electronics", 4)], 240, 24),
    recipe!("arsenal.defense_pulse.s", Arsenal, "weapons", module("defense_pulse", Small), 1, &[("structure", 1), ("electronics", 2), ("power_cell", 1)], 80, 24),
    recipe!("arsenal.defense_pulse.m", Arsenal, "weapons", module("defense_pulse", Medium), 1, &[("structure", 2), ("electronics", 3), ("power_cell", 2)], 120, 24),
    recipe!("arsenal.defense_pulse.l", Arsenal, "weapons", module("defense_pulse", Large), 1, &[("structure", 4), ("electronics", 6), ("power_cell", 4)], 240, 24),
    recipe!("arsenal.point_defense.s", Arsenal, "weapons", module("point_defense", Small), 1, &[("structure", 1), ("electronics", 2)], 80, 24),
    recipe!("arsenal.point_defense.m", Arsenal, "weapons", module("point_defense", Medium), 1, &[("structure", 2), ("electronics", 3)], 120, 24),
    recipe!("arsenal.point_defense.l", Arsenal, "weapons", module("point_defense", Large), 1, &[("structure", 4), ("electronics", 6)], 240, 24),
    recipe!("arsenal.missile.s", Arsenal, "weapons", module("missile", Small), 1, &[("structure", 2), ("electronics", 2)], 80, 24),
    recipe!("arsenal.missile.m", Arsenal, "weapons", module("missile", Medium), 1, &[("structure", 3), ("electronics", 3)], 120, 24),
    recipe!("arsenal.missile.l", Arsenal, "weapons", module("missile", Large), 1, &[("structure", 6), ("electronics", 6)], 240, 24),
    recipe!("arsenal.heavy_laser.s", Arsenal, "weapons", module("heavy_laser", Small), 1, &[("structure", 2), ("electronics", 2), ("power_cell", 2)], 80, 24),
    recipe!("arsenal.heavy_laser.m", Arsenal, "weapons", module("heavy_laser", Medium), 1, &[("structure", 4), ("electronics", 3), ("power_cell", 3)], 120, 24),
    recipe!("arsenal.heavy_laser.l", Arsenal, "weapons", module("heavy_laser", Large), 1, &[("structure", 8), ("electronics", 6), ("power_cell", 6)], 240, 24),
    recipe!("arsenal.railgun.s", Arsenal, "weapons", module("railgun", Small), 1, &[("structure", 3), ("electronics", 1)], 80, 24),
    recipe!("arsenal.railgun.m", Arsenal, "weapons", module("railgun", Medium), 1, &[("structure", 5), ("electronics", 2)], 120, 24),
    recipe!("arsenal.railgun.l", Arsenal, "weapons", module("railgun", Large), 1, &[("structure", 10), ("electronics", 4)], 240, 24),
    recipe!("arsenal.autocannon.s", Arsenal, "weapons", module("autocannon", Small), 1, &[("structure", 2), ("electronics", 1)], 80, 24),
    recipe!("arsenal.autocannon.m", Arsenal, "weapons", module("autocannon", Medium), 1, &[("structure", 4), ("electronics", 2)], 120, 24),
    recipe!("arsenal.autocannon.l", Arsenal, "weapons", module("autocannon", Large), 1, &[("structure", 8), ("electronics", 4)], 240, 24),
    recipe!("arsenal.autocannon_turret.s", Arsenal, "weapons", module("autocannon_turret", Small), 1, &[("structure", 3), ("electronics", 1)], 80, 24),
    recipe!("arsenal.autocannon_turret.m", Arsenal, "weapons", module("autocannon_turret", Medium), 1, &[("structure", 5), ("electronics", 2)], 120, 24),
    recipe!("arsenal.autocannon_turret.l", Arsenal, "weapons", module("autocannon_turret", Large), 1, &[("structure", 10), ("electronics", 4)], 240, 24),
    recipe!("arsenal.swarm.s", Arsenal, "weapons", module("swarm", Small), 1, &[("structure", 2), ("electronics", 2)], 80, 24),
    recipe!("arsenal.swarm.m", Arsenal, "weapons", module("swarm", Medium), 1, &[("structure", 3), ("electronics", 3)], 120, 24),
    recipe!("arsenal.torpedo.l", Arsenal, "weapons", module("torpedo", Large), 1, &[("structure", 10), ("electronics", 4), ("power_cell", 2)], 240, 24),
    recipe!("arsenal.mine.s", Arsenal, "weapons", module("mine", Small), 1, &[("structure", 3), ("electronics", 1)], 80, 24),
    recipe!("arsenal.mine.m", Arsenal, "weapons", module("mine", Medium), 1, &[("structure", 5), ("electronics", 2)], 120, 24),
    recipe!("arsenal.mine.l", Arsenal, "weapons", module("mine", Large), 1, &[("structure", 10), ("electronics", 4)], 240, 24),
    // Manufaktur
    recipe!("manufactory.mash", Manufactory, "still", good("mash"), 2, &[("crops", 3), ("water", 1)], 100, 8),
    recipe!("manufactory.spirits", Manufactory, "still", good("spirits"), 1, &[("mash", 2), ("polymer", 1)], 200, 8),
    recipe!("manufactory.textile", Manufactory, "atelier", good("textile"), 2, &[("fiber", 3), ("polymer", 1)], 60, 16),
    recipe!("manufactory.fashion", Manufactory, "atelier", good("fashion"), 1, &[("textile", 2), ("herbs", 1)], 100, 16),
    recipe!("manufactory.delicacies", Manufactory, "kitchen", good("delicacies"), 2, &[("crops", 2), ("herbs", 2), ("water", 1)], 80, 12),
    recipe!("manufactory.perfume", Manufactory, "kitchen", good("perfume"), 2, &[("bio_extract", 1), ("polymer", 1), ("water", 1)], 80, 12),
    recipe!("manufactory.gemstone", Manufactory, "jeweller", good("gemstone"), 1, &[("crystal_raw", 2)], 80, 16),
    recipe!("manufactory.jewelry", Manufactory, "jeweller", good("jewelry"), 1, &[("gemstone", 1), ("alloy", 1)], 150, 24),
    recipe!("manufactory.holo_art", Manufactory, "jeweller", good("holo_art"), 1, &[("optics", 1), ("electronics", 1)], 120, 24),
    // Habitat
    recipe!("habitat.medicine", Habitat, "medicine", good("medicine"), 4, &[("bio_extract", 1), ("polymer", 1), ("water", 1)], 80, 16),
    // Reaktoren (Industriewerk)
    reactor!("standard", 1, 1, 150),
    reactor!("high_output", 1, 2, 150),
    reactor!("light", 1, 1, 150),
    reactor!("standard", 2, 2, 150),
    reactor!("high_output", 2, 2, 150),
    reactor!("light", 2, 1, 150),
    reactor!("standard", 3, 2, 150),
    reactor!("high_output", 3, 3, 150),
    reactor!("light", 3, 1, 150),
    reactor!("standard", 4, 2, 225),
    reactor!("high_output", 4, 4, 225),
    reactor!("light", 4, 1, 225),
    reactor!("standard", 5, 3, 225),
    reactor!("high_output", 5, 4, 225),
    reactor!("light", 5, 2, 225),
    reactor!("standard", 6, 3, 225),
    reactor!("high_output", 6, 5, 225),
    reactor!("light", 6, 2, 225),
    reactor!("standard", 7, 4, 225),
    reactor!("high_output", 7, 5, 225),
    reactor!("light", 7, 2, 225),
    reactor!("standard", 8, 4, 450),
    reactor!("high_output", 8, 6, 450),
    reactor!("light", 8, 3, 450),
    reactor!("standard", 9, 5, 450),
    reactor!("high_output", 9, 8, 450),
    reactor!("light", 9, 3, 450),
    reactor!("standard", 10, 6, 450),
    reactor!("high_output", 10, 9, 450),
    reactor!("light", 10, 3, 450),
];

/// The recipes of one kind of station; most kinds have none.
pub fn recipes_for(station: DockKind) -> impl Iterator<Item = &'static StationRecipe> {
    STATION_RECIPES
        .iter()
        .filter(move |recipe| recipe.station == station)
}
