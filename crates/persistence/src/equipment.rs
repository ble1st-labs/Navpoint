//! Ausrüstung in beiden Datenbanken.
//!
//! Spielstand: `ship_equipment_state` hält je Schiff die Belegung der freien
//! U-Plätze und das Täuschkörpermagazin.  Wie die anderen Zusatztabellen ist sie
//! neben der versionierten Migration angelegt, damit alte Spielstände ladbar
//! bleiben; ein Schiff ohne Zeile bekommt die Standardbelegung.
//!
//! Content: `ship_equipment`, `utility_equipment` und `decoy_ammunition` liegen
//! wie `ship_stats` außerhalb des Content-Hashs und werden bei jedem Öffnen aus
//! dem Code neu geschrieben.

use bevy_ecs::prelude::{Entity, World};
use navpoint_simulation::{
    DECOY_ALLOY_COST, DECOY_ORE_COST, DECOY_SALVO_COOLDOWN_SECONDS, DECOYS_PER_LAUNCHER,
    DECOYS_PER_SECOND, SHIP_STATS, ShipClassId, ShipEquipment, ShipSize, Utility, decoy_capacity,
    decoy_launchers, scanner_range, ship_fit,
};
use rusqlite::{Connection, OptionalExtension};

use crate::{PersistenceError, Result};

pub(crate) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_equipment_state (
    ship_id TEXT PRIMARY KEY,
    utility TEXT NOT NULL,
    decoys INTEGER NOT NULL,
    decoy_cooldown INTEGER NOT NULL,
    reload_progress INTEGER NOT NULL
);";

/// Leerer U-Platz im gespeicherten Text.
const EMPTY: &str = "-";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EquipmentSnapshot {
    /// Kennungen der U-Plätze, mit `,` verbunden.
    utility: String,
    decoys: u32,
    decoy_cooldown: u32,
    reload_progress: u32,
}

impl EquipmentSnapshot {
    pub fn capture(world: &World, ship: Entity) -> Option<Self> {
        world.get::<ShipEquipment>(ship).map(Self::from_component)
    }

    pub fn standard(class: ShipClassId) -> Self {
        Self::from_component(&ShipEquipment::standard(class))
    }

    fn from_component(equipment: &ShipEquipment) -> Self {
        Self {
            utility: equipment
                .utility
                .iter()
                .map(|slot| slot.map_or(EMPTY, Utility::id))
                .collect::<Vec<_>>()
                .join(","),
            decoys: equipment.decoys,
            decoy_cooldown: equipment.decoy_cooldown.to_bits(),
            reload_progress: equipment.reload_progress.to_bits(),
        }
    }

    pub fn component(&self) -> Result<ShipEquipment> {
        let invalid = || PersistenceError::InvalidState("invalid equipment state".to_string());
        let utility = if self.utility.is_empty() {
            Vec::new()
        } else {
            self.utility
                .split(',')
                .map(|id| match id {
                    EMPTY => Ok(None),
                    id => Utility::from_id(id).map(Some).ok_or_else(invalid),
                })
                .collect::<Result<Vec<_>>>()?
        };
        Ok(ShipEquipment {
            utility,
            decoys: self.decoys,
            decoy_cooldown: f32::from_bits(self.decoy_cooldown),
            reload_progress: f32::from_bits(self.reload_progress),
        })
    }

    pub fn write(&self, connection: &Connection, ship_id: &str) -> Result<()> {
        connection.execute(
            "INSERT INTO ship_equipment_state(ship_id, utility, decoys, decoy_cooldown, reload_progress) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                ship_id,
                self.utility,
                self.decoys,
                self.decoy_cooldown,
                self.reload_progress
            ],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, ship_id: &str) -> Result<Option<Self>> {
        Ok(connection
            .query_row(
                "SELECT utility, decoys, decoy_cooldown, reload_progress FROM ship_equipment_state WHERE ship_id = ?1",
                [ship_id],
                |row| {
                    Ok(Self {
                        utility: row.get(0)?,
                        decoys: row.get(1)?,
                        decoy_cooldown: row.get(2)?,
                        reload_progress: row.get(3)?,
                    })
                },
            )
            .optional()?)
    }
}

const RECREATE_CONTENT: &str = "DROP TABLE IF EXISTS ship_equipment;
CREATE TABLE ship_equipment (
    asset_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    utility_slots INTEGER NOT NULL CHECK (utility_slots > 0),
    default_utility TEXT NOT NULL,
    scanner_range REAL NOT NULL CHECK (scanner_range > 0),
    decoy_launchers INTEGER NOT NULL CHECK (decoy_launchers > 0),
    decoy_capacity INTEGER NOT NULL CHECK (decoy_capacity > 0)
);
DROP TABLE IF EXISTS utility_equipment;
CREATE TABLE utility_equipment (
    equipment_id TEXT NOT NULL,
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L')),
    name TEXT NOT NULL,
    energy_per_second REAL NOT NULL CHECK (energy_per_second >= 0),
    range REAL NOT NULL CHECK (range >= 0),
    duration_seconds REAL NOT NULL CHECK (duration_seconds >= 0),
    cooldown_seconds REAL NOT NULL CHECK (cooldown_seconds >= 0),
    magnitude REAL NOT NULL CHECK (magnitude >= 0),
    magnitude_meaning TEXT NOT NULL,
    effective INTEGER NOT NULL CHECK (effective IN (0, 1)),
    PRIMARY KEY (equipment_id, size)
);
DROP TABLE IF EXISTS decoy_ammunition;
CREATE TABLE decoy_ammunition (
    ammunition_id TEXT PRIMARY KEY,
    alloy_per_unit REAL NOT NULL CHECK (alloy_per_unit > 0),
    ore_per_unit REAL NOT NULL CHECK (ore_per_unit > 0),
    units_per_second REAL NOT NULL CHECK (units_per_second > 0),
    units_per_launcher INTEGER NOT NULL CHECK (units_per_launcher > 0),
    salvo_cooldown_seconds REAL NOT NULL CHECK (salvo_cooldown_seconds >= 0)
);";

pub(crate) fn sync_equipment(content: &mut Connection) -> Result<()> {
    let transaction = content.transaction()?;
    transaction.execute_batch(RECREATE_CONTENT)?;
    for stats in SHIP_STATS {
        let fit = ship_fit(stats.asset_id).ok_or_else(|| {
            PersistenceError::InvalidState(format!("{} has no equipment", stats.asset_id))
        })?;
        let default_utility = fit
            .hardpoint_slots
            .iter()
            .map(|utility| utility.id())
            .chain(fit.free_slots.iter().map(|s| s.map_or(EMPTY, Utility::id)))
            .collect::<Vec<_>>()
            .join(",");
        transaction.execute(
            "INSERT INTO ship_equipment(asset_id, name, utility_slots, default_utility, scanner_range, decoy_launchers, decoy_capacity) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                stats.asset_id,
                stats.name,
                fit.slot_count(),
                default_utility,
                scanner_range(stats.size),
                decoy_launchers(stats.asset_id, stats.size),
                decoy_capacity(stats.asset_id, stats.size)
            ],
        )?;
    }
    for utility in Utility::ALL {
        for size in [ShipSize::Small, ShipSize::Medium, ShipSize::Large] {
            if !utility.fits(size) {
                continue;
            }
            let values = utility.values(size);
            transaction.execute(
                "INSERT INTO utility_equipment(equipment_id, size, name, energy_per_second, range, duration_seconds, cooldown_seconds, magnitude, magnitude_meaning, effective) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                rusqlite::params![
                    utility.id(),
                    size.as_str(),
                    utility.name(),
                    values.energy_per_second,
                    values.range,
                    values.duration_seconds,
                    values.cooldown_seconds,
                    values.magnitude,
                    utility.magnitude_label(),
                    utility.has_effect()
                ],
            )?;
        }
    }
    transaction.execute(
        "INSERT INTO decoy_ammunition(ammunition_id, alloy_per_unit, ore_per_unit, units_per_second, units_per_launcher, salvo_cooldown_seconds) VALUES ('ammunition.decoy', ?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            DECOY_ALLOY_COST,
            DECOY_ORE_COST,
            DECOYS_PER_SECOND,
            DECOYS_PER_LAUNCHER,
            DECOY_SALVO_COOLDOWN_SECONDS
        ],
    )?;
    transaction.commit()?;
    Ok(())
}
