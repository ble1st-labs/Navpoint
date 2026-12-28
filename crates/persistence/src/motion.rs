//! Bewegungszustand von Schiffen (Manöverdüsen, Haupttriebwerk, Kapsel) in einer
//! Zusatztabelle außerhalb der versionierten Migration, damit vorhandene
//! Spielstände ladbar bleiben.

use bevy_ecs::prelude::{Entity, World};
use navpoint_simulation::{
    CARGO_CLASSES, CargoStack, CarrierDock, ContainerPhase, ContainerUnit, DetachedContainers,
    DockPhase, EscapePodDrift, EscapePodEjected, Heading, MainDriveOff, SalvagePod, ThrusterState,
};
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
    /// Bank angle; only stored when the ship is rolled.
    pub roll: Option<F32Bits>,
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
            roll: world
                .get::<Heading>(ship)
                .filter(|heading| heading.roll != 0.0)
                .map(|heading| F32Bits::new(heading.roll)),
            thrusters,
            main_drive_off: world.get::<MainDriveOff>(ship).is_some(),
            escape_pod: world.get::<EscapePodEjected>(ship).is_some(),
            drift_ticks: world
                .get::<EscapePodDrift>(ship)
                .map(|drift| drift.remaining_ticks),
        }
    }

    pub fn restore(&self, world: &mut World, ship: Entity) {
        if let (Some(roll), Some(mut heading)) = (self.roll, world.get_mut::<Heading>(ship)) {
            heading.roll = roll.get();
        }
        let mut entity = world.entity_mut(ship);
        if let Some(values) = self.thrusters {
            let v = values.map(F32Bits::get);
            entity.insert(ThrusterState {
                velocity: [v[0], v[1], v[2]].into(),
                thrust: [v[3], v[4], v[5]].into(),
                turn: v[6],
                pitch: v[7],
                // Presentation only, set again by the next flight tick.
                roll: 0.0,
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
        if let Some(roll) = self.roll {
            connection.execute(
                "INSERT INTO ship_roll_state(ship_id, roll) VALUES (?1, ?2)",
                rusqlite::params![ship_id, roll.get().to_bits()],
            )?;
        }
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
        let roll = connection
            .query_row(
                "SELECT roll FROM ship_roll_state WHERE ship_id = ?1",
                [ship_id],
                |row| row.get::<_, u32>(0),
            )
            .optional()?
            .map(|bits| F32Bits::new(f32::from_bits(bits)));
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
            roll,
        })
    }
}

pub(crate) const CREATE_ROLL_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_roll_state (
    ship_id TEXT PRIMARY KEY,
    roll INTEGER NOT NULL
);";

pub(crate) const CREATE_CARGO_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_container_state (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL,
    recall INTEGER NOT NULL,
    units TEXT NOT NULL
);";

/// Detached containers.  Each unit is stored as comma separated integers (floats
/// as bit patterns) followed by `|class=bits` cargo entries; units are joined
/// with `;`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ContainerSnapshot {
    pub sector: u32,
    pub recall: bool,
    pub units: String,
}

fn encode(unit: &ContainerUnit) -> String {
    let (phase, elapsed, velocity) = match unit.phase {
        ContainerPhase::Drifting { elapsed, velocity } => (0, elapsed, velocity),
        ContainerPhase::Floating => (1, 0.0, Default::default()),
        ContainerPhase::Towed { beam: None } => (2, 0.0, Default::default()),
        ContainerPhase::Towed { beam: Some(beam) } => (3 + beam as u32, 0.0, Default::default()),
        ContainerPhase::Docking => (100, 0.0, Default::default()),
    };
    let p = unit.position;
    let floats = [
        elapsed,
        velocity.x,
        velocity.y,
        velocity.z,
        p.x,
        p.y,
        p.z,
        unit.volume,
        unit.mass,
    ]
    .map(|value| value.to_bits().to_string())
    .join(",");
    let mut out = format!("{},{phase},{floats}", unit.berth);
    for stack in &unit.cargo {
        out += &format!("|{}={}", stack.class.id, stack.quantity.to_bits());
    }
    out
}

fn decode(text: &str) -> Result<ContainerUnit> {
    let mut parts = text.split('|');
    let numbers = parts
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|value| value.parse::<u32>().map_err(|_| invalid()))
        .collect::<Result<Vec<_>>>()?;
    let numbers = <[u32; 11]>::try_from(numbers).map_err(|_| invalid())?;
    let [berth, phase, floats @ ..] = numbers;
    let [elapsed, vx, vy, vz, x, y, z, volume, mass] = floats.map(f32::from_bits);
    let phase = match phase {
        0 => ContainerPhase::Drifting {
            elapsed,
            velocity: [vx, vy, vz].into(),
        },
        1 => ContainerPhase::Floating,
        2 => ContainerPhase::Towed { beam: None },
        3..100 => ContainerPhase::Towed {
            beam: Some(phase as usize - 3),
        },
        100 => ContainerPhase::Docking,
        _ => return Err(invalid()),
    };
    let cargo = parts
        .map(|entry| {
            let (id, bits) = entry.split_once('=').ok_or_else(invalid)?;
            let quantity = f32::from_bits(bits.parse().map_err(|_| invalid())?);
            CARGO_CLASSES
                .iter()
                .find(|class| class.id == id)
                .map(|class| CargoStack::new(class, quantity))
                .ok_or_else(invalid)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(ContainerUnit {
        berth: berth as usize,
        position: [x, y, z].into(),
        phase,
        volume,
        mass,
        cargo,
    })
}

impl ContainerSnapshot {
    pub fn capture(world: &World, ship: Entity) -> Option<Self> {
        let detached = world.get::<DetachedContainers>(ship)?;
        Some(Self {
            sector: detached.sector,
            recall: detached.recall,
            units: detached
                .units
                .iter()
                .map(encode)
                .collect::<Vec<_>>()
                .join(";"),
        })
    }

    pub fn component(&self) -> Result<DetachedContainers> {
        Ok(DetachedContainers {
            sector: self.sector,
            recall: self.recall,
            units: self.units.split(';').map(decode).collect::<Result<_>>()?,
        })
    }

    pub fn write(&self, connection: &Connection, ship_id: &str) -> Result<()> {
        connection.execute(
            "INSERT INTO ship_container_state(ship_id, sector, recall, units) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![ship_id, self.sector, self.recall, self.units],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, ship_id: &str) -> Result<Option<Self>> {
        Ok(connection
            .query_row(
                "SELECT sector, recall, units FROM ship_container_state WHERE ship_id = ?1",
                [ship_id],
                |row| {
                    Ok(Self {
                        sector: row.get(0)?,
                        recall: row.get(1)?,
                        units: row.get(2)?,
                    })
                },
            )
            .optional()?)
    }
}

pub(crate) const CREATE_SALVAGE_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_salvage_state (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL,
    own INTEGER NOT NULL,
    recall INTEGER NOT NULL,
    mounted INTEGER,
    unit TEXT NOT NULL
);";

/// The recoverable pod of a ship, its motion encoded like a container.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SalvageSnapshot {
    sector: u32,
    own: bool,
    recall: bool,
    mounted: Option<bool>,
    unit: String,
}

impl SalvageSnapshot {
    pub fn capture(world: &World, ship: Entity) -> Option<Self> {
        let pod = world.get::<SalvagePod>(ship)?;
        Some(Self {
            sector: pod.sector,
            own: pod.own,
            recall: pod.recall,
            mounted: pod.mounted,
            unit: encode(&pod.unit),
        })
    }

    pub fn component(&self) -> Result<SalvagePod> {
        Ok(SalvagePod {
            sector: self.sector,
            own: self.own,
            recall: self.recall,
            mounted: self.mounted,
            unit: decode(&self.unit)?,
        })
    }

    pub fn write(&self, connection: &Connection, ship_id: &str) -> Result<()> {
        connection.execute(
            "INSERT INTO ship_salvage_state(ship_id, sector, own, recall, mounted, unit) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![ship_id, self.sector, self.own, self.recall, self.mounted, self.unit],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, ship_id: &str) -> Result<Option<Self>> {
        Ok(connection
            .query_row(
                "SELECT sector, own, recall, mounted, unit FROM ship_salvage_state WHERE ship_id = ?1",
                [ship_id],
                |row| {
                    Ok(Self {
                        sector: row.get(0)?,
                        own: row.get(1)?,
                        recall: row.get(2)?,
                        mounted: row.get(3)?,
                        unit: row.get(4)?,
                    })
                },
            )
            .optional()?)
    }
}

pub(crate) const CREATE_CARRIER_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_carrier_state (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL,
    phase INTEGER NOT NULL,
    bay INTEGER NOT NULL,
    data TEXT NOT NULL
);";

const DOCK_PHASES: [DockPhase; 6] = [
    DockPhase::Free,
    DockPhase::Assigned,
    DockPhase::Aligning,
    DockPhase::Descending,
    DockPhase::Docked,
    DockPhase::Rising,
];

/// The dock ship and the docking manoeuvre; `data` holds position, yaw, door
/// openings and speed as float bit patterns.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CarrierSnapshot {
    sector: u32,
    phase: u32,
    bay: u32,
    data: String,
}

impl CarrierSnapshot {
    pub fn capture(world: &World, ship: Entity) -> Option<Self> {
        let dock = world.get::<CarrierDock>(ship)?;
        let p = dock.position;
        let data = [
            p.x,
            p.y,
            p.z,
            dock.yaw,
            dock.doors[0],
            dock.doors[1],
            dock.speed,
        ]
        .map(|value| value.to_bits().to_string())
        .join(",");
        Some(Self {
            sector: dock.sector,
            phase: DOCK_PHASES.iter().position(|phase| *phase == dock.phase)? as u32,
            bay: dock.bay as u32,
            data,
        })
    }

    pub fn component(&self) -> Result<CarrierDock> {
        let invalid = || PersistenceError::InvalidState("invalid dock state".to_string());
        let values = self
            .data
            .split(',')
            .map(|value| value.parse().map(f32::from_bits).map_err(|_| invalid()))
            .collect::<Result<Vec<f32>>>()?;
        let [x, y, z, yaw, first, second, speed] =
            <[f32; 7]>::try_from(values).map_err(|_| invalid())?;
        if self.bay > 1 {
            return Err(invalid());
        }
        Ok(CarrierDock {
            sector: self.sector,
            position: [x, y, z].into(),
            yaw,
            phase: *DOCK_PHASES.get(self.phase as usize).ok_or_else(invalid)?,
            bay: self.bay as usize,
            doors: [first, second],
            speed,
        })
    }

    pub fn write(&self, connection: &Connection, ship_id: &str) -> Result<()> {
        connection.execute(
            "INSERT INTO ship_carrier_state(ship_id, sector, phase, bay, data) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![ship_id, self.sector, self.phase, self.bay, self.data],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, ship_id: &str) -> Result<Option<Self>> {
        Ok(connection
            .query_row(
                "SELECT sector, phase, bay, data FROM ship_carrier_state WHERE ship_id = ?1",
                [ship_id],
                |row| {
                    Ok(Self {
                        sector: row.get(0)?,
                        phase: row.get(1)?,
                        bay: row.get(2)?,
                        data: row.get(3)?,
                    })
                },
            )
            .optional()?)
    }
}

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid container state".to_string())
}
