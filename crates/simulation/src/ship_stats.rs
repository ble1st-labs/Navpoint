//! Fixed hull, cargo and shield values of all 26 ships (`design.md` §3.1).
//!
//! This table is the single source of the `ship_stats` table in the content
//! database.  The classes of [`crate::fleet`] take their values from here; the
//! four older classes of [`crate::definitions`] are written out, and the tests
//! below keep both in step.  Explanations are in `docs/ship-stats.md`.

use crate::definitions::ShipClassId;

/// Size class of a ship (`design.md` §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipSize {
    Small,
    Medium,
    Large,
    ExtraLarge,
    Huge,
}

impl ShipSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Small => "S",
            Self::Medium => "M",
            Self::Large => "L",
            Self::ExtraLarge => "XL",
            Self::Huge => "XXL",
        }
    }
}

/// Fixed values of one ship.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipStats {
    pub asset_id: &'static str,
    pub name: &'static str,
    pub size: ShipSize,
    /// The simulation class; every ship has one.
    pub class: Option<ShipClassId>,
    /// Hit points of the bare hull, without the hit points of modules.
    pub hull_max: f32,
    /// Volume of the hull hold with the standard equipment.  Outer containers
    /// are units of their own and never count (`design.md` §4.11).
    pub cargo_hull_volume: f32,
    /// Capacity of the 360° shield.
    pub shield_max: f32,
}

const fn ship(
    asset_id: &'static str,
    name: &'static str,
    size: ShipSize,
    hull_max: f32,
    cargo_hull_volume: f32,
    shield_max: f32,
) -> ShipStats {
    ShipStats {
        asset_id,
        name,
        size,
        class: None,
        hull_max,
        cargo_hull_volume,
        shield_max,
    }
}

const fn flyable(class: ShipClassId, stats: ShipStats) -> ShipStats {
    ShipStats {
        class: Some(class),
        ..stats
    }
}

use ShipSize::{ExtraLarge as XL, Huge as XXL, Large as L, Medium as M, Small as S};

/// All ships in the order of `design.md` §3.1.
#[rustfmt::skip]
pub const SHIP_STATS: &[ShipStats] = &[
    //                                                                      hull    cargo   shield
    flyable(ShipClassId::Scout,
        ship("ship.m2.scout",                     "Lotse",     S,          450.0,  110.0,    160.0)),
    flyable(ShipClassId::Standard,
        ship("ship.m2.standard",                  "Kompass",   S,          700.0,  240.0,    260.0)),
    flyable(ShipClassId::Meridian,
        ship("ship.concept.14.allrounder",            "Meridian",  M,          980.0,  150.0,    700.0)),
    flyable(ShipClassId::Passat,
        ship("ship.concept.19.kuestenspeer",          "Passat",    M,          840.0,   60.0,    480.0)),
    flyable(ShipClassId::Horizont,
        ship("ship.concept.15.dauerwache",            "Horizont",  L,        1_960.0,  200.0,  2_200.0)),
    flyable(ShipClassId::Depesche,
        ship("ship.concept.09.kurier",                "Depesche",  S,          390.0,   60.0,    180.0)),
    flyable(ShipClassId::Kogge,
        ship("ship.concept.08.kontor",                "Kogge",     M,          950.0,  250.0,    650.0)),
    flyable(ShipClassId::Hauler,
        ship("ship.m2.hauler",                    "Holk",      L,          1_260.0,  200.0,  1_400.0)),
    flyable(ShipClassId::Galeone,
        ship("ship.concept.07.karawane",              "Galeone",   L,        1_540.0,  400.0,  1_700.0)),
    flyable(ShipClassId::Maulwurf,
        ship("ship.concept.31.kleinschuerfer",        "Maulwurf",  S,          590.0,   30.0,    200.0)),
    flyable(ShipClassId::Miner,
        ship("ship.concept.11.schuerfer",         "Dachs",     M,          870.0,    0.0,    650.0)),
    flyable(ShipClassId::Sperber,
        ship("ship.concept.05.pfeil",                 "Sperber",   S,          360.0,   10.0,    140.0)),
    flyable(ShipClassId::Hornisse,
        ship("ship.concept.21.glaskanne",             "Hornisse",  M,          490.0,   20.0,    240.0)),
    flyable(ShipClassId::Seeadler,
        ship("ship.concept.28.sturmgeleit",           "Seeadler",  XL,       3_080.0,  250.0,  4_000.0)),
    flyable(ShipClassId::Horst,
        ship("ship.concept.25.kronentraeger",         "Horst",     XXL,      4_500.0,  500.0,  6_000.0)),
    flyable(ShipClassId::Amboss,
        ship("ship.concept.01.werft",                 "Amboss",    M,          1_190.0,  160.0,    800.0)),
    flyable(ShipClassId::Zisterne,
        ship("ship.concept.24.tanker",                "Zisterne",  L,        1_400.0,  900.0,  1_600.0)),
    flyable(ShipClassId::Schwalbe,
        ship("ship.concept.32.zubringer",             "Schwalbe",  S,          480.0,   20.0,    180.0)),
    flyable(ShipClassId::Kranich,
        ship("ship.concept.33.faehre",                "Kranich",   M,          910.0,   80.0,    600.0)),
    flyable(ShipClassId::Albatros,
        ship("ship.concept.34.liner",                 "Albatros",  L,        1_540.0,  150.0,  1_500.0)),
    flyable(ShipClassId::Storch,
        ship("ship.concept.35.rettung",               "Storch",    S,          630.0,   40.0,    240.0)),
    flyable(ShipClassId::Biber,
        ship("ship.concept.36.schlepper",             "Biber",     M,          1_050.0,   40.0,    550.0)),
    flyable(ShipClassId::Habicht,
        ship("ship.concept.37.patrouille",            "Habicht",   S,          670.0,   20.0,    280.0)),
    flyable(ShipClassId::Pelikan,
        ship("ship.concept.12.gassammler",            "Pelikan",   M,          870.0,    0.0,    600.0)),
    flyable(ShipClassId::Libelle,
        ship("ship.concept.38.kleingassammler",       "Libelle",   S,          560.0,   30.0,    180.0)),
    flyable(ShipClassId::Polier,
        ship("ship.concept.39.polier",             "Polier",    XL,       3_000.0, 1_600.0,  3_000.0)),
];

/// The values of the ship with this `asset_id`.
pub fn ship_stats(asset_id: &str) -> Option<&'static ShipStats> {
    SHIP_STATS.iter().find(|stats| stats.asset_id == asset_id)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::definitions::{SHIP_CLASSES, ship_class_by_id};
    use crate::freight::hull_capacity;

    #[test]
    fn lists_all_ships_once() {
        assert_eq!(SHIP_STATS.len(), 26);
        let ids: BTreeSet<_> = SHIP_STATS.iter().map(|stats| stats.asset_id).collect();
        let names: BTreeSet<_> = SHIP_STATS.iter().map(|stats| stats.name).collect();
        assert_eq!(ids.len(), SHIP_STATS.len());
        assert_eq!(names.len(), SHIP_STATS.len());
        for stats in SHIP_STATS {
            assert!(stats.hull_max > 0.0, "{}", stats.name);
            assert!(stats.cargo_hull_volume >= 0.0, "{}", stats.name);
            assert!(stats.shield_max > 0.0, "{}", stats.name);
        }
    }

    #[test]
    fn flyable_ships_match_the_simulation() {
        let mut classes = 0;
        for stats in SHIP_STATS {
            let Some(id) = stats.class else { continue };
            let class = ship_class_by_id(id);
            let total = class.standard_cargo_capacity();
            let (hold, _) = hull_capacity(id, total.volume, total.mass);
            assert_eq!(stats.hull_max, class.hull_max, "{}", stats.name);
            assert_eq!(stats.cargo_hull_volume, hold, "{}", stats.name);
            assert_eq!(stats.shield_max, class.shield.max_shield, "{}", stats.name);
            classes += 1;
        }
        assert_eq!(classes, SHIP_CLASSES.len());
    }
}
