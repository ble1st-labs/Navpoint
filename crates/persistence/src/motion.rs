//! Bewegungszustand von Schiffen (Manöverdüsen, Haupttriebwerk, Kapsel) in einer
//! Zusatztabelle außerhalb der versionierten Migration, damit vorhandene
//! Spielstände ladbar bleiben.

use bevy_ecs::prelude::{Entity, World};
use navpoint_simulation::{EscapePodDrift, EscapePodEjected, MainDriveOff, ThrusterState};
use rusqlite::{Connection, OptionalExtension};

use crate::snapshot::F32Bits;
use crate::{PersistenceError, Result};

pub(crate) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_motion_state (
    ship_id TEXT PRIMARY KEY,
    thrusters BLOB,
    main_drive_off INTEGER NOT NULL,
    escape_pod INTEGER NOT NULL,
    drift_ticks INTEGER
);";

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct MotionSnapshot {
    /// Velocity, thrust direction, turn and pitch of the thrusters.
    pub thrusters: Option<[F32Bits; 8]>,
    pub main_drive_off: bool,
    pub escape_pod: bool,
    pub drift_ticks: Option<u32>,
}

impl MotionSnapshot {
    pub fn capture(world: &World, ship: Entity) -> Self {
        let thrusters = world
            .get::<ThrusterState>(ship)
            .filter(|state| **state != ThrusterState::default())
            .map(|state| {
                let (v, t) = (state.velocity, state.thrust);
                [v.x, v.y, v.z, t.x, t.y, t.z, state.turn, state.pitch].map(F32Bits::new)
            });
        Self {
            thrusters,
            main_drive_off: world.get::<MainDriveOff>(ship).is_some(),
            escape_pod: world.get::<EscapePodEjected>(ship).is_some(),
            drift_ticks: world
                .get::<EscapePodDrift>(ship)
                .map(|drift| drift.remaining_ticks),
        }
    }

    pub fn restore(&self, world: &mut World, ship: Entity) {
        let mut entity = world.entity_mut(ship);
        if let Some(values) = self.thrusters {
            let v = values.map(F32Bits::get);
            entity.insert(ThrusterState {
                velocity: [v[0], v[1], v[2]].into(),
                thrust: [v[3], v[4], v[5]].into(),
                turn: v[6],
                pitch: v[7],
            });
        }
        if self.main_drive_off {
            entity.insert(MainDriveOff);
        }
        if self.escape_pod {
            entity.insert(EscapePodEjected);
        }
        if let Some(remaining_ticks) = self.drift_ticks {
            entity.insert(EscapePodDrift { remaining_ticks });
        }
    }

    /// Ships in the default state leave no row, so older saves stay unchanged.
    pub fn write(&self, connection: &Connection, ship_id: &str) -> Result<()> {
        if *self == Self::default() {
            return Ok(());
        }
        let thrusters = self.thrusters.map(|values| {
            values
                .iter()
                .flat_map(|value| value.get().to_bits().to_le_bytes())
                .collect::<Vec<u8>>()
        });
        connection.execute(
            "INSERT INTO ship_motion_state(ship_id, thrusters, main_drive_off, escape_pod, drift_ticks) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                ship_id,
                thrusters,
                self.main_drive_off,
                self.escape_pod,
                self.drift_ticks
            ],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, ship_id: &str) -> Result<Self> {
        let row = connection
            .query_row(
                "SELECT thrusters, main_drive_off, escape_pod, drift_ticks FROM ship_motion_state WHERE ship_id = ?1",
                [ship_id],
                |row| {
                    Ok((
                        row.get::<_, Option<Vec<u8>>>(0)?,
                        row.get::<_, bool>(1)?,
                        row.get::<_, bool>(2)?,
                        row.get::<_, Option<u32>>(3)?,
                    ))
                },
            )
            .optional()?;
        let Some((blob, main_drive_off, escape_pod, drift_ticks)) = row else {
            return Ok(Self::default());
        };
        let thrusters = blob
            .map(|bytes| {
                let values: Vec<F32Bits> = bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| F32Bits::new(f32::from_bits(u32::from_le_bytes(*c))))
                    .collect();
                <[F32Bits; 8]>::try_from(values).map_err(|_| {
                    PersistenceError::InvalidState("invalid thruster state".to_string())
                })
            })
            .transpose()?;
        Ok(Self {
            thrusters,
            main_drive_off,
            escape_pod,
            drift_ticks,
        })
    }
}
