//! What building a ship or a station takes (`docs/ship-stats.md`): material
//! and time, per ship for the hull without modules and weapons.  Used by
//! [`crate::construction`] and mirrored into the content database.

use crate::docking::DockKind;

/// Goods of the trade concept (`docs/trade-concept.md`) a hull is built from,
/// in the order of [`BuildCost::goods`].
pub const BUILD_GOODS: [&str; 4] = ["hull_section", "structure", "electronics", "power_cell"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildCost {
    pub asset_id: &'static str,
    pub hull_sections: u32,
    pub structures: u32,
    pub electronics: u32,
    pub power_cells: u32,
    pub seconds: u32,
}

impl BuildCost {
    /// Every good with its quantity.
    pub fn goods(&self) -> impl Iterator<Item = (&'static str, u32)> {
        BUILD_GOODS.into_iter().zip([
            self.hull_sections,
            self.structures,
            self.electronics,
            self.power_cells,
        ])
    }
}

const fn cost(
    asset_id: &'static str,
    hull_sections: u32,
    structures: u32,
    electronics: u32,
    power_cells: u32,
    seconds: u32,
) -> BuildCost {
    BuildCost {
        asset_id,
        hull_sections,
        structures,
        electronics,
        power_cells,
        seconds,
    }
}

/// All ships in the order of [`crate::SHIP_STATS`].
#[rustfmt::skip]
pub const SHIP_BUILD_COSTS: &[BuildCost] = &[
    cost("ship.m2.scout",                            9,  11,  6,  4,  30), // Lotse
    cost("ship.m2.standard",                        14,  18,  6,  4,  30), // Kompass
    cost("ship.concept.14.allrounder",              20,  25, 12,  8,  60), // Meridian
    cost("ship.concept.19.kuestenspeer",            17,  21, 12,  8,  60), // Passat
    cost("ship.concept.15.dauerwache",              39,  49, 24, 16, 120), // Horizont
    cost("ship.concept.09.kurier",                   8,  10,  6,  4,  30), // Depesche
    cost("ship.concept.08.kontor",                  19,  24, 12,  8,  60), // Kogge
    cost("ship.m2.hauler",                          25,  32, 24, 16, 120), // Holk
    cost("ship.concept.07.karawane",                31,  39, 24, 16, 120), // Galeone
    cost("ship.concept.31.kleinschuerfer",          12,  15,  6,  4,  30), // Maulwurf
    cost("ship.concept.11.schuerfer",               17,  22, 12,  8,  60), // Dachs
    cost("ship.concept.05.pfeil",                    7,   9,  6,  4,  30), // Sperber
    cost("ship.concept.21.glaskanne",               10,  12, 12,  8,  60), // Hornisse
    cost("ship.concept.28.sturmgeleit",             62,  77, 48, 32, 240), // Seeadler
    cost("ship.concept.25.kronentraeger",           90, 113, 72, 48, 240), // Horst
    cost("ship.concept.01.werft",                   24,  30, 12,  8,  60), // Amboss
    cost("ship.concept.24.tanker",                  28,  35, 24, 16, 120), // Zisterne
    cost("ship.concept.32.zubringer",               10,  12,  6,  4,  30), // Schwalbe
    cost("ship.concept.33.faehre",                  18,  23, 12,  8,  60), // Kranich
    cost("ship.concept.34.liner",                   31,  39, 24, 16, 120), // Albatros
    cost("ship.concept.35.rettung",                 13,  16,  6,  4,  30), // Storch
    cost("ship.concept.36.schlepper",               21,  26, 12,  8,  60), // Biber
    cost("ship.concept.37.patrouille",              13,  17,  6,  4,  30), // Habicht
    cost("ship.concept.12.gassammler",              17,  22, 12,  8,  60), // Pelikan
    cost("ship.concept.38.kleingassammler",         11,  14,  6,  4,  30), // Libelle
    cost("ship.concept.39.polier",                  60,  75, 48, 32, 240), // Polier
];

/// What a station, platform or satellite takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationBuildCost {
    pub hull_sections: u32,
    pub structures: u32,
    pub electronics: u32,
    pub power_cells: u32,
    pub seconds: u32,
}

impl StationBuildCost {
    /// Every good with its quantity.
    pub fn goods(&self) -> impl Iterator<Item = (&'static str, u32)> {
        BUILD_GOODS.into_iter().zip([
            self.hull_sections,
            self.structures,
            self.electronics,
            self.power_cells,
        ])
    }
}

/// The building costs of a station of `kind`; `None` for the two ships among
/// the [`DockKind`]s.
pub const fn station_build_cost(kind: DockKind) -> Option<StationBuildCost> {
    use DockKind as K;
    let (hull_sections, structures, electronics, power_cells, seconds) = match kind {
        K::Amboss | K::Polier => return None,
        K::SatelliteRelay | K::SatelliteSurvey | K::SatelliteBeacon => (3, 4, 4, 2, 30),
        K::PlatformLight => (8, 10, 4, 4, 45),
        K::PlatformMedium => (16, 20, 8, 6, 90),
        K::PlatformHeavy => (32, 40, 16, 12, 180),
        K::Guard | K::Headquarters => (100, 125, 56, 40, 420),
        K::Salvage
        | K::Trade
        | K::Refinery
        | K::Industry
        | K::Depot
        | K::Habitat
        | K::Farm
        | K::Outfitter
        | K::Exchange
        | K::SectorHq
        | K::Research
        | K::Chemistry
        | K::Electronics
        | K::Arsenal
        | K::Manufactory
        | K::Shipyard => (60, 75, 32, 24, 300),
    };
    Some(StationBuildCost {
        hull_sections,
        structures,
        electronics,
        power_cells,
        seconds,
    })
}

/// The building costs of the ship with this `asset_id`.
pub fn build_cost(asset_id: &str) -> Option<&'static BuildCost> {
    SHIP_BUILD_COSTS
        .iter()
        .find(|cost| cost.asset_id == asset_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHIP_STATS;

    #[test]
    fn every_ship_has_building_costs() {
        assert_eq!(SHIP_BUILD_COSTS.len(), SHIP_STATS.len());
        for (cost, stats) in SHIP_BUILD_COSTS.iter().zip(SHIP_STATS) {
            assert_eq!(cost.asset_id, stats.asset_id);
            assert!(
                cost.goods().all(|(_, quantity)| quantity > 0),
                "{}",
                stats.name
            );
            assert!(cost.seconds > 0, "{}", stats.name);
        }
    }
}
