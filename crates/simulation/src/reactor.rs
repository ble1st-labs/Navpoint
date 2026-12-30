//! Reactors (`docs/reactors.md`): one curve of ten levels in three variants.
//!
//! A ship reactor is a module in a generator slot.  The size of the module
//! follows from its level (S 1–3, M 4–7, L 8–10), so the sizes a slot accepts
//! are the level cap of the ship.  The four generator modules the flyable
//! ships are built with are standard reactors too and keep their IDs.
//! Stations have fixed reactors of the same curve, see [`station_reactor`].

use crate::definitions::{
    ActivationRules, EnergyPriority, ModuleDefinition, ModuleSize, ModuleType, NO_MOUNTS,
};
use crate::docking::DockKind;
use crate::ship_stats::ShipSize;

/// Highest level of the curve.
pub const REACTOR_LEVELS: u8 = 10;

/// Energy per second, mass and module hull points of the standard variant,
/// level 1 first.
const CURVE: [(f32, f32, f32); REACTOR_LEVELS as usize] = [
    (30.0, 40.0, 20.0),
    (45.0, 55.0, 25.0),
    (60.0, 70.0, 30.0),
    (70.0, 85.0, 40.0),
    (80.0, 100.0, 50.0),
    (90.0, 110.0, 60.0),
    (100.0, 125.0, 70.0),
    (120.0, 150.0, 80.0),
    (140.0, 175.0, 90.0),
    (160.0, 200.0, 100.0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReactorVariant {
    Standard,
    HighOutput,
    Light,
}

impl ReactorVariant {
    pub const ALL: [Self; 3] = [Self::Standard, Self::HighOutput, Self::Light];

    /// Stable ID, part of the module IDs.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::HighOutput => "high_output",
            Self::Light => "light",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::HighOutput => "Hochleistung",
            Self::Light => "Leicht",
        }
    }

    pub const fn energy_factor(self) -> f32 {
        match self {
            Self::Standard => 1.0,
            Self::HighOutput => 1.4,
            Self::Light => 0.75,
        }
    }

    pub const fn mass_factor(self) -> f32 {
        match self {
            Self::Standard => 1.0,
            Self::HighOutput => 1.5,
            Self::Light => 0.6,
        }
    }
}

/// What a reactor module is: variant and level `1..=10`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reactor {
    pub variant: ReactorVariant,
    pub level: u8,
}

/// Position of `level` in the curve; levels outside are clamped.
const fn row(level: u8) -> usize {
    if level <= 1 {
        0
    } else if level >= REACTOR_LEVELS {
        REACTOR_LEVELS as usize - 1
    } else {
        level as usize - 1
    }
}

/// Energy units per second.
pub const fn reactor_energy(variant: ReactorVariant, level: u8) -> f32 {
    CURVE[row(level)].0 * variant.energy_factor()
}

pub const fn reactor_mass(variant: ReactorVariant, level: u8) -> f32 {
    CURVE[row(level)].1 * variant.mass_factor()
}

/// Hit points of the module; the same in every variant.
pub const fn reactor_hull(level: u8) -> f32 {
    CURVE[row(level)].2
}

pub const fn reactor_size(level: u8) -> ModuleSize {
    match level {
        0..=3 => ModuleSize::Small,
        4..=7 => ModuleSize::Medium,
        _ => ModuleSize::Large,
    }
}

/// Highest reactor level a ship of this size takes.
pub const fn reactor_level_cap(size: ShipSize) -> u8 {
    match size {
        ShipSize::Small => 3,
        ShipSize::Medium => 7,
        ShipSize::Large | ShipSize::ExtraLarge | ShipSize::Huge => REACTOR_LEVELS,
    }
}

/// A reactor module of the given ID, level and variant.
pub(crate) const fn reactor_definition(
    id: &'static str,
    variant: ReactorVariant,
    level: u8,
    definition_order: usize,
) -> ModuleDefinition {
    ModuleDefinition {
        id,
        module_type: ModuleType::Generator,
        size: reactor_size(level),
        mass: reactor_mass(variant, level),
        hull_max: reactor_hull(level),
        energy_demand: 0.0,
        energy_production: reactor_energy(variant, level),
        capacitor_capacity: 0.0,
        cargo_volume_capacity: 0.0,
        cargo_mass_capacity: 0.0,
        priority: EnergyPriority::Other,
        definition_order,
        compatible_hardpoint_types: NO_MOUNTS,
        activation_rules: ActivationRules::ACTIVE,
        weapon: None,
    }
}

macro_rules! ids {
    ($variant:literal) => {
        [
            concat!("module.reactor.", $variant, ".1"),
            concat!("module.reactor.", $variant, ".2"),
            concat!("module.reactor.", $variant, ".3"),
            concat!("module.reactor.", $variant, ".4"),
            concat!("module.reactor.", $variant, ".5"),
            concat!("module.reactor.", $variant, ".6"),
            concat!("module.reactor.", $variant, ".7"),
            concat!("module.reactor.", $variant, ".8"),
            concat!("module.reactor.", $variant, ".9"),
            concat!("module.reactor.", $variant, ".10"),
        ]
    };
}

/// In the order of [`ReactorVariant::ALL`].
const MODULE_IDS: [[&str; REACTOR_LEVELS as usize]; 3] =
    [ids!("standard"), ids!("high_output"), ids!("light")];

/// Number of reactor modules of the catalog.
pub(crate) const REACTOR_MODULE_COUNT: usize = 3 * REACTOR_LEVELS as usize;

/// Definition orders above every other module.
const DEFINITION_ORDER: usize = 500;

const fn expand() -> [ModuleDefinition; REACTOR_MODULE_COUNT] {
    let mut out = [reactor_definition("", ReactorVariant::Standard, 1, 0); REACTOR_MODULE_COUNT];
    let mut index = 0;
    while index < REACTOR_MODULE_COUNT {
        let variant = index / REACTOR_LEVELS as usize;
        let level = index % REACTOR_LEVELS as usize;
        out[index] = reactor_definition(
            MODULE_IDS[variant][level],
            ReactorVariant::ALL[variant],
            level as u8 + 1,
            DEFINITION_ORDER + index,
        );
        index += 1;
    }
    out
}

/// Every variant in every level.
pub static REACTOR_MODULES: [ModuleDefinition; REACTOR_MODULE_COUNT] = expand();

/// Levels of the standard reactors behind the older generator modules.
pub(crate) const STANDARD_GENERATOR_LEVEL: u8 = 3;
pub(crate) const SCOUT_GENERATOR_LEVEL: u8 = 3;
pub(crate) const HAULER_GENERATOR_LEVEL: u8 = 5;
pub(crate) const MINER_GENERATOR_LEVEL: u8 = 6;

/// The catalog module of this reactor, `None` for a level outside the curve.
pub fn reactor_module(variant: ReactorVariant, level: u8) -> Option<&'static ModuleDefinition> {
    if level == 0 || level > REACTOR_LEVELS {
        return None;
    }
    let variant = ReactorVariant::ALL.iter().position(|v| *v == variant)?;
    REACTOR_MODULES.get(variant * REACTOR_LEVELS as usize + row(level))
}

/// Which reactor `module` is, if it is one.
pub fn reactor_of(module: &ModuleDefinition) -> Option<Reactor> {
    let older = match module.id {
        "standard_generator" => Some(STANDARD_GENERATOR_LEVEL),
        "scout_generator" => Some(SCOUT_GENERATOR_LEVEL),
        "hauler_generator" => Some(HAULER_GENERATOR_LEVEL),
        "miner_generator" => Some(MINER_GENERATOR_LEVEL),
        _ => None,
    };
    if let Some(level) = older {
        return Some(Reactor {
            variant: ReactorVariant::Standard,
            level,
        });
    }
    REACTOR_MODULES
        .iter()
        .position(|reactor| reactor.id == module.id)
        .map(|index| Reactor {
            variant: ReactorVariant::ALL[index / REACTOR_LEVELS as usize],
            level: (index % REACTOR_LEVELS as usize) as u8 + 1,
        })
}

/// Standard reactors of one ship: how many generator slots and their level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShipReactor {
    pub asset_id: &'static str,
    pub count: u8,
    pub level: u8,
}

const fn ship(asset_id: &'static str, count: u8, level: u8) -> ShipReactor {
    ShipReactor {
        asset_id,
        count,
        level,
    }
}

/// All ships in the order of [`crate::SHIP_STATS`].
#[rustfmt::skip]
pub const SHIP_REACTORS: &[ShipReactor] = &[
    ship("ship.m2.scout",                     1, SCOUT_GENERATOR_LEVEL),    // Lotse
    ship("ship.m2.standard",                  1, STANDARD_GENERATOR_LEVEL), // Kompass
    ship("ship.concept.14.allrounder",        1, 5),  // Meridian
    ship("ship.concept.19.kuestenspeer",      1, 6),  // Passat
    ship("ship.concept.15.dauerwache",        2, 6),  // Horizont
    ship("ship.concept.09.kurier",            1, 3),  // Depesche
    ship("ship.concept.08.kontor",            1, 4),  // Kogge
    ship("ship.m2.hauler",                    1, HAULER_GENERATOR_LEVEL),   // Holk
    ship("ship.concept.07.karawane",          1, 8),  // Galeone
    ship("ship.concept.31.kleinschuerfer",    1, 3),  // Maulwurf
    ship("ship.concept.11.schuerfer",         1, MINER_GENERATOR_LEVEL),    // Dachs
    ship("ship.concept.05.pfeil",             1, 3),  // Sperber
    ship("ship.concept.21.glaskanne",         1, 6),  // Hornisse
    ship("ship.concept.28.sturmgeleit",       3, 7),  // Seeadler
    ship("ship.concept.25.kronentraeger",     4, 7),  // Horst
    ship("ship.concept.01.werft",             1, 6),  // Amboss
    ship("ship.concept.24.tanker",            1, 6),  // Zisterne
    ship("ship.concept.32.zubringer",         1, 2),  // Schwalbe
    ship("ship.concept.33.faehre",            1, 4),  // Kranich
    ship("ship.concept.34.liner",             1, 7),  // Albatros
    ship("ship.concept.35.rettung",           1, 3),  // Storch
    ship("ship.concept.36.schlepper",         1, 5),  // Biber
    ship("ship.concept.37.patrouille",        1, 3),  // Habicht
    ship("ship.concept.12.gassammler",        1, 3),  // Pelikan
    ship("ship.concept.38.kleingassammler",   1, 2),  // Libelle
    ship("ship.concept.39.polier",            3, 7),  // Polier
];

/// The standard reactors of the ship with this `asset_id`.
pub fn ship_reactor(asset_id: &str) -> Option<&'static ShipReactor> {
    SHIP_REACTORS
        .iter()
        .find(|reactor| reactor.asset_id == asset_id)
}

/// Fixed standard reactors of a station.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationReactor {
    pub count: u8,
    pub level: u8,
}

impl StationReactor {
    /// Energy units per second of all reactors together.
    pub const fn energy(self) -> f32 {
        self.count as f32 * reactor_energy(ReactorVariant::Standard, self.level)
    }
}

/// Reactor level of the three stations of the prototype ([`crate::Station`]).
pub const PROTOTYPE_STATION_REACTOR_LEVEL: u8 = 1;

/// The reactors of a modelled station, large enough to charge all its turrets
/// at once.  `None` for the Amboss, which is a ship.
pub const fn station_reactor(kind: DockKind) -> Option<StationReactor> {
    use DockKind as K;
    let (count, level) = match kind {
        K::Amboss | K::Polier => return None,
        // Unarmed, and the two small gun platforms.
        K::SatelliteRelay | K::SatelliteSurvey | K::SatelliteBeacon | K::PlatformLight => (1, 1),
        K::Salvage
        | K::Depot
        | K::Habitat
        | K::Farm
        | K::Research
        | K::Electronics
        | K::Manufactory => (1, 2),
        K::PlatformMedium => (1, 3),
        K::Refinery | K::Outfitter | K::Exchange | K::Chemistry | K::Shipyard => (1, 5),
        K::Trade | K::Industry | K::SectorHq | K::Arsenal => (1, 8),
        K::PlatformHeavy => (2, 6),
        K::Headquarters => (2, 8),
        K::Guard => (2, 10),
    };
    Some(StationReactor { count, level })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::{MODULE_DEFINITIONS, SHIP_CLASSES};
    use crate::equipment::class_fit;
    use crate::ship_stats::SHIP_STATS;
    use crate::station_turrets::turret_weapon;

    #[test]
    fn the_curve_has_ten_rising_levels_in_three_variants() {
        let standard: Vec<_> = (1..=REACTOR_LEVELS)
            .map(|level| reactor_energy(ReactorVariant::Standard, level))
            .collect();
        assert_eq!(
            standard,
            [
                30.0, 45.0, 60.0, 70.0, 80.0, 90.0, 100.0, 120.0, 140.0, 160.0
            ]
        );
        for variant in ReactorVariant::ALL {
            for level in 1..=REACTOR_LEVELS {
                let module = reactor_module(variant, level).unwrap();
                let base = reactor_module(ReactorVariant::Standard, level).unwrap();
                assert_eq!(reactor_of(module), Some(Reactor { variant, level }));
                assert_eq!(
                    module.energy_production,
                    base.energy_production * variant.energy_factor()
                );
                assert_eq!(module.mass, base.mass * variant.mass_factor());
                if level > 1 {
                    let lower = reactor_module(variant, level - 1).unwrap();
                    assert!(module.mass > lower.mass);
                }
            }
        }
        assert_eq!(reactor_module(ReactorVariant::Light, 0), None);
        assert_eq!(reactor_module(ReactorVariant::Light, 11), None);
    }

    #[test]
    fn every_ship_has_reactors_within_its_cap() {
        assert_eq!(SHIP_REACTORS.len(), SHIP_STATS.len());
        for (reactor, stats) in SHIP_REACTORS.iter().zip(SHIP_STATS) {
            assert_eq!(reactor.asset_id, stats.asset_id);
            assert!(reactor.count >= 1, "{}", stats.name);
            assert!(reactor.level >= 1, "{}", stats.name);
            assert!(
                reactor.level <= reactor_level_cap(stats.size),
                "{}",
                stats.name
            );
        }
    }

    #[test]
    fn the_flyable_classes_are_built_as_the_table_says() {
        for class in SHIP_CLASSES {
            let (size, fit) = class_fit(class.id);
            let wanted = ship_reactor(fit.asset_id).unwrap();
            let fitted: Vec<_> = class
                .standard_loadout
                .iter()
                .filter_map(|entry| reactor_of(entry.module))
                .collect();
            let slots: Vec<_> = class
                .internal_slots
                .iter()
                .filter(|slot| slot.accepted_module_types.contains(&ModuleType::Generator))
                .collect();
            assert_eq!(fitted.len(), wanted.count as usize, "{:?}", class.id);
            assert_eq!(slots.len(), wanted.count as usize, "{:?}", class.id);
            for reactor in fitted {
                assert_eq!(reactor.level, wanted.level, "{:?}", class.id);
                assert_eq!(reactor.variant, ReactorVariant::Standard);
            }
            // The sizes of the slot are the cap of the ship.
            for slot in slots {
                for level in 1..=REACTOR_LEVELS {
                    let module = reactor_module(ReactorVariant::Standard, level).unwrap();
                    assert_eq!(
                        slot.accepts(module),
                        level <= reactor_level_cap(size),
                        "{:?} level {level}",
                        class.id
                    );
                }
            }
        }
    }

    #[test]
    fn older_generator_modules_are_standard_reactors() {
        for module in MODULE_DEFINITIONS {
            let Some(reactor) = reactor_of(module) else {
                assert_ne!(module.module_type, ModuleType::Generator, "{}", module.id);
                continue;
            };
            let catalog = reactor_module(reactor.variant, reactor.level).unwrap();
            assert_eq!(module.mass, catalog.mass, "{}", module.id);
            assert_eq!(module.size, catalog.size, "{}", module.id);
            assert_eq!(module.hull_max, catalog.hull_max, "{}", module.id);
            assert_eq!(module.energy_production, catalog.energy_production);
        }
    }

    #[test]
    fn station_reactors_charge_all_turrets_at_once() {
        for kind in DockKind::ALL {
            let Some(reactor) = station_reactor(kind) else {
                assert!(kind.is_ship(), "{kind:?}");
                continue;
            };
            let demand: f32 = (0..kind.spec().turrets.len())
                .map(|index| {
                    let weapon = turret_weapon(kind, index);
                    weapon.required_charge_energy() / weapon.charge_time_seconds
                })
                .sum();
            assert!(
                reactor.energy() >= demand,
                "{kind:?}: {} < {demand}",
                reactor.energy()
            );
        }
    }
}
