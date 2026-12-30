//! Balance revision of a save (`docs/reactors.md`).
//!
//! Revision 2 brought the reactors and the higher hull values.  A save without
//! a revision is from before: its derived values are checked against the values
//! of then, and it is brought to the current ones while loading.  A damaged hull
//! keeps its share, a full one stays full.

use navpoint_simulation::{
    DockKind, ModuleDefinition, ModuleInstance, ShipClassDefinition, ShipClassId, ShipDerivedState,
    ShipState, installation_hull_max, ship_class_by_id,
};
use rusqlite::{Connection, OptionalExtension};

use crate::snapshot::{EnergyStateSnapshot, F32Bits, ShipStateSnapshot};
use crate::{PersistenceError, Result};

pub(crate) const CURRENT: u32 = 2;

pub(crate) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS save_rules (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    revision INTEGER NOT NULL
);";

/// Hull points of a station of the prototype before revision 2.
const OLD_STATION_HULL: f32 = 1_000.0;
/// Its energy per second before revision 2.
const OLD_STATION_PRODUCTION: f32 = 20.0;

pub(crate) fn read(connection: &Connection) -> Result<u32> {
    let revision = connection
        .query_row("SELECT revision FROM save_rules WHERE id = 1", [], |row| {
            row.get::<_, u32>(0)
        })
        .optional()?
        .unwrap_or(1);
    if revision == 0 || revision > CURRENT {
        return Err(PersistenceError::InvalidState(format!(
            "save has unknown balance revision {revision}"
        )));
    }
    Ok(revision)
}

/// Writes nothing for revision 1, which has no row.
pub(crate) fn write(connection: &Connection, revision: u32) -> Result<()> {
    if revision > 1 {
        connection.execute(
            "INSERT INTO save_rules(id, revision) VALUES (1, ?1)",
            [revision],
        )?;
    }
    Ok(())
}

pub(crate) fn is_old(revision: u32) -> bool {
    revision < 2
}

/// Mass, hull points and energy per second of a module before revision 2.
fn old_module(definition: &ModuleDefinition) -> (f32, f32, f32) {
    match definition.id {
        "standard_generator" => (80.0, 40.0, 60.0),
        "scout_generator" => (60.0, 30.0, 50.0),
        "hauler_generator" => (120.0, 80.0, 80.0),
        "miner_generator" => (110.0, 70.0, 90.0),
        _ => (
            definition.mass,
            definition.hull_max,
            definition.energy_production,
        ),
    }
}

/// Bare hull and dry mass of a class before revision 2.
fn old_class(class: ShipClassId) -> (f32, f32) {
    match class {
        ShipClassId::Standard => (500.0, 1_000.0),
        ShipClassId::Scout => (320.0, 700.0),
        ShipClassId::Hauler => (900.0, 1_800.0),
        ShipClassId::Miner => (620.0, 1_200.0),
        // Added later: no older save holds one of them.
        _ => {
            let class = ship_class_by_id(class);
            (class.hull_max, class.mass_dry)
        }
    }
}

/// Derived values a ship with these installed modules had before revision 2.
pub(crate) struct OldShip {
    hull_max: f32,
    mass_dry: f32,
    module_mass: f32,
    energy_production: f32,
}

impl OldShip {
    /// `installed` as saved, before weapons are taken off narrowed mounts.
    pub fn new(class: &ShipClassDefinition, installed: &[ModuleInstance]) -> Self {
        let (hull, mass_dry) = old_class(class.id);
        let values = || {
            installed
                .iter()
                .map(|module| (old_module(module.definition), module.active))
        };
        let module_hull: f32 = values().map(|((_, hull, _), _)| hull).sum();
        let production: f32 = values()
            .filter(|(_, active)| *active)
            .map(|((_, _, production), _)| production)
            .sum();
        Self {
            hull_max: hull + module_hull,
            mass_dry,
            module_mass: values().map(|((mass, _, _), _)| mass).sum(),
            energy_production: class.energy_production + production,
        }
    }

    /// The hull of a ship that had `hull` points of the old maximum.
    pub fn hull(&self, hull: f32, new_max: f32) -> f32 {
        scaled_hull(hull, self.hull_max, new_max)
    }

    /// Check the saved values of an old save.  `current` is what the same ship
    /// derives to now, which holds for everything that did not change.
    pub fn check(
        &self,
        class: &ShipClassDefinition,
        current: &ShipDerivedState,
        saved: &ShipStateSnapshot,
        energy: &EnergyStateSnapshot,
    ) -> Result<()> {
        // The cargo mass of the current values includes carried containers.
        let total_mass = self.mass_dry + self.module_mass + current.cargo_mass;
        let matches = saved.hull_max == F32Bits::new(self.hull_max)
            && saved.mass_dry == F32Bits::new(self.mass_dry)
            && saved.reference_mass == F32Bits::new(class.reference_mass)
            && saved.module_mass == F32Bits::new(self.module_mass)
            && saved.cargo_mass == F32Bits::new(current.cargo_mass)
            && (saved.total_mass.get() - total_mass).abs() <= 0.01
            && energy.capacity == F32Bits::new(current.energy_capacity)
            && energy.generation_rate == F32Bits::new(self.energy_production);
        if matches {
            Ok(())
        } else {
            Err(PersistenceError::DerivedStateMismatch(
                "ship state of an old save".to_string(),
            ))
        }
    }
}

/// Set the current derived values on an old ship.
pub(crate) fn upgrade_state(state: &mut ShipState, old: &OldShip, current: &ShipDerivedState) {
    state.hull = old.hull(state.hull, current.hull_max);
    state.hull_max = current.hull_max;
    state.mass_dry = state.class.mass_dry;
    state.reference_mass = state.class.reference_mass;
    state.module_mass = current.module_mass;
    state.cargo_mass = current.cargo_mass;
    state.total_mass = current.total_mass;
    state.mass_factor = current.mass_factor;
}

/// Module hit points may not exceed what the module has now.
pub(crate) fn clamp_module_hull(module: &mut ModuleInstance) {
    module.hull = module.hull.min(module.definition.hull_max);
}

fn scaled_hull(hull: f32, old_max: f32, new_max: f32) -> f32 {
    if hull >= old_max {
        new_max
    } else {
        hull / old_max * new_max
    }
}

/// Hull and maximum of a station of the prototype from an old save.
pub(crate) fn station_hull(hull: f32, hull_max: f32) -> (f32, f32) {
    if hull_max != OLD_STATION_HULL {
        return (hull, hull_max);
    }
    let new_max = navpoint_simulation::STATION_HULL_MAX;
    (scaled_hull(hull, hull_max, new_max), new_max)
}

/// Energy per second of a station of the prototype from an old save: the new
/// reactor in place of the old base value, its modules on top as before.
pub(crate) fn station_production(rate: f32) -> f32 {
    rate + (navpoint_simulation::STATION_ENERGY_PRODUCTION - OLD_STATION_PRODUCTION)
}

/// Hull points of a modelled station from an old save.
pub(crate) fn installation_hull(kind: DockKind, hull: f32) -> f32 {
    let old_max = match kind {
        DockKind::SatelliteRelay | DockKind::SatelliteSurvey | DockKind::SatelliteBeacon => 300.0,
        DockKind::PlatformLight => 600.0,
        DockKind::PlatformMedium => 1_200.0,
        DockKind::PlatformHeavy => 2_400.0,
        DockKind::Guard | DockKind::Headquarters => 6_000.0,
        _ => 3_000.0,
    };
    scaled_hull(hull, old_max, installation_hull_max(kind))
}
