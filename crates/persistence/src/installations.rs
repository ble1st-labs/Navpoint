//! Zustand der Stationstürme (Hülle, Türme, Groll) in Zusatztabellen wie
//! `motion.rs`, damit vorhandene Spielstände ladbar bleiben.  Eine Station wird
//! über Sektor, Art und Lage wiedergefunden; Baken gibt es mehrfach.

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_simulation::{
    DockKind, Grievance, InstallationState, Turret, apply_installation_state, installation_states,
};
use rusqlite::Connection;

use crate::{PersistenceError, Result, StableIdRegistry};

pub(crate) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS installation_state (
    sector INTEGER NOT NULL,
    station INTEGER NOT NULL,
    x INTEGER NOT NULL,
    y INTEGER NOT NULL,
    z INTEGER NOT NULL,
    yaw INTEGER NOT NULL,
    hull INTEGER NOT NULL,
    turrets BLOB NOT NULL,
    PRIMARY KEY(sector, station, x, y, z)
);";

pub(crate) const CREATE_GRIEVANCE_TABLE: &str =
    "CREATE TABLE IF NOT EXISTS installation_grievance (
    sector INTEGER NOT NULL,
    station INTEGER NOT NULL,
    x INTEGER NOT NULL,
    y INTEGER NOT NULL,
    z INTEGER NOT NULL,
    ship_id TEXT NOT NULL,
    seconds INTEGER NOT NULL,
    PRIMARY KEY(sector, station, x, y, z, ship_id)
);";

/// Bytes je Turm: Richtung, Ladung, Cooldown und Munition.
const TURRET_BYTES: usize = 6 * 4;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct InstallationSnapshot {
    sector: u32,
    station: u32,
    position: [u32; 3],
    yaw: u32,
    hull: u32,
    turrets: Vec<u8>,
    /// Schiffs-ID und verbleibende Sekunden.
    grievances: Vec<(String, u32)>,
}

impl InstallationSnapshot {
    /// Grievances against ships that are not part of the save are dropped.
    pub fn capture_all(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Vec<Self> {
        installation_states(world)
            .into_iter()
            .map(|state| {
                let mut grievances = state
                    .grievances
                    .iter()
                    .filter_map(|grievance| {
                        let id = ids.entity_id(grievance.ship)?;
                        saved
                            .contains(&id)
                            .then(|| (id.to_string(), grievance.seconds.to_bits()))
                    })
                    .collect::<Vec<_>>();
                // The order in which the database gives them back.
                grievances.sort();
                Self {
                    sector: state.sector,
                    station: state.kind as u32,
                    position: state.position.to_array().map(f32::to_bits),
                    yaw: state.yaw.to_bits(),
                    hull: state.hull.to_bits(),
                    turrets: state
                        .turrets
                        .iter()
                        .flat_map(|turret| {
                            let aim = turret.aim_direction;
                            [
                                aim.x.to_bits(),
                                aim.y.to_bits(),
                                aim.z.to_bits(),
                                turret.charge.to_bits(),
                                turret.cooldown_remaining.to_bits(),
                                turret.ammo,
                            ]
                        })
                        .flat_map(u32::to_le_bytes)
                        .collect(),
                    grievances,
                }
            })
            .collect()
    }

    fn state(&self, ids: &StableIdRegistry) -> Result<InstallationState> {
        let invalid = || PersistenceError::InvalidState("invalid station state".to_string());
        let finite = |bits: u32| {
            let value = f32::from_bits(bits);
            value.is_finite().then_some(value).ok_or_else(invalid)
        };
        let kind = *DockKind::ALL
            .get(self.station as usize)
            .ok_or_else(invalid)?;
        let (chunks, rest) = self.turrets.as_chunks::<TURRET_BYTES>();
        if !rest.is_empty() {
            return Err(invalid());
        }
        let turrets = chunks
            .iter()
            .map(|chunk| {
                let word = |index: usize| {
                    let start = index * 4;
                    let mut bytes = [0; 4];
                    bytes.copy_from_slice(&chunk[start..start + 4]);
                    u32::from_le_bytes(bytes)
                };
                Ok(Turret {
                    aim_direction: Vec3::new(finite(word(0))?, finite(word(1))?, finite(word(2))?),
                    charge: finite(word(3))?,
                    cooldown_remaining: finite(word(4))?,
                    ammo: word(5),
                    target: None,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let grievances = self
            .grievances
            .iter()
            .map(|(id, seconds)| {
                Ok(Grievance {
                    ship: ids
                        .entity(id)
                        .ok_or_else(|| PersistenceError::MissingStableId(id.clone()))?,
                    seconds: finite(*seconds)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let [x, y, z] = self.position;
        Ok(InstallationState {
            sector: self.sector,
            kind,
            position: Vec3::new(finite(x)?, finite(y)?, finite(z)?),
            yaw: finite(self.yaw)?,
            hull: finite(self.hull)?,
            turrets,
            grievances,
        })
    }

    /// `old_rules`: the hull points are those from before revision 2.
    pub fn restore_all(
        world: &mut World,
        ids: &StableIdRegistry,
        saved: &[Self],
        old_rules: bool,
    ) -> Result<()> {
        for station in saved {
            let mut state = station.state(ids)?;
            if old_rules {
                state.hull = crate::revision::installation_hull(state.kind, state.hull);
            }
            apply_installation_state(world, &state);
        }
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        let [x, y, z] = self.position;
        connection.execute(
            "INSERT INTO installation_state(sector, station, x, y, z, yaw, hull, turrets) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![self.sector, self.station, x, y, z, self.yaw, self.hull, self.turrets],
        )?;
        for (ship, seconds) in &self.grievances {
            connection.execute(
                "INSERT INTO installation_grievance(sector, station, x, y, z, ship_id, seconds) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![self.sector, self.station, x, y, z, ship, seconds],
            )?;
        }
        Ok(())
    }

    pub fn read_all(connection: &Connection) -> Result<Vec<Self>> {
        let mut grievances_of = connection.prepare(
            "SELECT ship_id, seconds FROM installation_grievance WHERE sector = ?1 AND station = ?2 AND x = ?3 AND y = ?4 AND z = ?5 ORDER BY ship_id",
        )?;
        let mut statement = connection.prepare(
            "SELECT sector, station, x, y, z, yaw, hull, turrets FROM installation_state ORDER BY sector, station, x, y, z",
        )?;
        let mut rows = statement.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let (sector, station): (u32, u32) = (row.get(0)?, row.get(1)?);
            let position: [u32; 3] = [row.get(2)?, row.get(3)?, row.get(4)?];
            let [x, y, z] = position;
            let grievances = grievances_of
                .query_map(rusqlite::params![sector, station, x, y, z], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            out.push(Self {
                sector,
                station,
                position,
                yaw: row.get(5)?,
                hull: row.get(6)?,
                turrets: row.get(7)?,
                grievances,
            });
        }
        Ok(out)
    }
}
