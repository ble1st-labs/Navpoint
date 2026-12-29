//! Bewegungszustand von Schiffen (Manöverdüsen, Haupttriebwerk, Kapsel) in einer
//! Zusatztabelle außerhalb der versionierten Migration, damit vorhandene
//! Spielstände ladbar bleiben.

use bevy_ecs::prelude::{Entity, World};
use navpoint_simulation::{
    CARGO_CLASSES, CargoStack, ContainerPhase, ContainerUnit, DockKind, DockPhase, DockSite, Docks,
    EscapePodDrift, EscapePodEjected, FreightContainer, FreightLink, FreightSize, Heading,
    MAX_DOORS, MainDriveOff, SalvagePod, SectorStore, ThrusterState,
};
use rusqlite::{Connection, OptionalExtension};

use crate::snapshot::F32Bits;
use crate::{PersistenceError, Result, StableIdRegistry};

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

/// Tabelle früherer Stände; sie wird nicht mehr beschrieben, muss für deren
/// Prüfsumme aber existieren.
pub(crate) const CREATE_CARGO_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_container_state (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL,
    recall INTEGER NOT NULL,
    units TEXT NOT NULL
);";

/// Ein Eintrag je Außencontainer; seine Ladung steht in einer zweiten Tabelle.
/// `towed_by` nennt das Schiff, das ihn gerade zieht oder trägt, keinen
/// Eigentümer.
pub(crate) const CREATE_FREIGHT_TABLE: &str = "CREATE TABLE IF NOT EXISTS freight_containers (
    container_id INTEGER PRIMARY KEY,
    sector INTEGER NOT NULL,
    large INTEGER NOT NULL,
    towed_by TEXT,
    mounted INTEGER NOT NULL,
    stored_sector INTEGER,
    stored_npc INTEGER,
    unit TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS freight_container_cargo (
    container_id INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    PRIMARY KEY (container_id, ordinal),
    FOREIGN KEY (container_id) REFERENCES freight_containers(container_id) ON DELETE CASCADE
);";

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

/// Who handles a saved container.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FreightHolder {
    None,
    /// A saved ship, by its stable ID.
    Ship {
        id: String,
        mounted: bool,
    },
    /// Clamped to an NPC stored with an inactive sector.
    Stored {
        sector: u32,
        npc: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FreightSnapshot {
    pub id: u32,
    pub sector: u32,
    pub large: bool,
    pub holder: FreightHolder,
    /// Position and movement, without the cargo.
    unit: String,
    /// Cargo IDs and quantity bits, in stack order.
    cargo: Vec<(String, u32)>,
}

impl FreightSnapshot {
    fn new(container: &FreightContainer, holder: FreightHolder) -> Self {
        let mut unit = container.unit.clone();
        let cargo = std::mem::take(&mut unit.cargo)
            .into_iter()
            .map(|stack| (stack.class.id.to_string(), stack.quantity.to_bits()))
            .collect();
        Self {
            id: container.id,
            sector: container.sector,
            large: container.size == FreightSize::Large,
            holder,
            unit: encode(&unit),
            cargo,
        }
    }

    /// Every container of the world, including those stored with NPCs.
    /// `ships` are the stable IDs of the saved entities.
    pub fn capture_all(world: &World, ids: &StableIdRegistry, ships: &[&str]) -> Vec<Self> {
        let mut out = world
            .iter_entities()
            .filter_map(|entity| entity.get::<FreightContainer>())
            .map(|container| {
                let holder = container
                    .link
                    .ship()
                    .and_then(|ship| ids.entity_id(ship))
                    .filter(|id| ships.contains(id))
                    .map_or(FreightHolder::None, |id| FreightHolder::Ship {
                        id: id.to_string(),
                        mounted: matches!(container.link, FreightLink::Mounted(_)),
                    });
                Self::new(container, holder)
            })
            .collect::<Vec<_>>();
        if let Some(store) = world.get_resource::<SectorStore>() {
            for (&sector, state) in &store.sectors {
                for (npc, stored) in state.npcs.iter().enumerate() {
                    let holder = FreightHolder::Stored {
                        sector,
                        npc: npc as u32,
                    };
                    out.extend(
                        stored
                            .containers
                            .iter()
                            .map(|container| Self::new(container, holder.clone())),
                    );
                }
            }
        }
        out.sort_by_key(|snapshot| snapshot.id);
        out
    }

    /// The container without a ship; the caller links it.
    pub fn component(&self) -> Result<FreightContainer> {
        let mut unit = decode(&self.unit)?;
        unit.cargo = self
            .cargo
            .iter()
            .map(|(id, bits)| {
                let class = CARGO_CLASSES
                    .iter()
                    .find(|class| class.id == id)
                    .ok_or_else(invalid)?;
                Ok(CargoStack::new(class, f32::from_bits(*bits)))
            })
            .collect::<Result<_>>()?;
        Ok(FreightContainer {
            id: self.id,
            sector: self.sector,
            size: if self.large {
                FreightSize::Large
            } else {
                FreightSize::Small
            },
            link: FreightLink::Free,
            unit,
        })
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        let (towed_by, mounted, stored_sector, stored_npc) = match &self.holder {
            FreightHolder::None => (None, false, None, None),
            FreightHolder::Ship { id, mounted } => (Some(id.as_str()), *mounted, None, None),
            FreightHolder::Stored { sector, npc } => (None, true, Some(*sector), Some(*npc)),
        };
        connection.execute(
            "INSERT INTO freight_containers(container_id, sector, large, towed_by, mounted, stored_sector, stored_npc, unit) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![self.id, self.sector, self.large, towed_by, mounted, stored_sector, stored_npc, self.unit],
        )?;
        for (ordinal, (cargo_id, bits)) in self.cargo.iter().enumerate() {
            connection.execute(
                "INSERT INTO freight_container_cargo(container_id, ordinal, cargo_id, quantity) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![self.id, ordinal as u32, cargo_id, bits],
            )?;
        }
        Ok(())
    }

    pub fn read_all(connection: &Connection) -> Result<Vec<Self>> {
        let mut cargo_of = connection.prepare(
            "SELECT cargo_id, quantity FROM freight_container_cargo WHERE container_id = ?1 ORDER BY ordinal",
        )?;
        let mut statement = connection.prepare(
            "SELECT container_id, sector, large, towed_by, mounted, stored_sector, stored_npc, unit FROM freight_containers ORDER BY container_id",
        )?;
        let mut rows = statement.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let id: u32 = row.get(0)?;
            let towed_by: Option<String> = row.get(3)?;
            let stored: (Option<u32>, Option<u32>) = (row.get(5)?, row.get(6)?);
            let holder = match (towed_by, stored) {
                (Some(ship), (None, None)) => FreightHolder::Ship {
                    id: ship,
                    mounted: row.get(4)?,
                },
                (None, (Some(sector), Some(npc))) => FreightHolder::Stored { sector, npc },
                (None, (None, None)) => FreightHolder::None,
                _ => return Err(invalid()),
            };
            let cargo = cargo_of
                .query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            out.push(Self {
                id,
                sector: row.get(1)?,
                large: row.get(2)?,
                holder,
                unit: row.get(7)?,
                cargo,
            });
        }
        Ok(out)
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

pub(crate) const CREATE_DOCK_TABLE: &str = "CREATE TABLE IF NOT EXISTS ship_dock_state (
    ship_id TEXT PRIMARY KEY,
    sites TEXT NOT NULL
);";

const DOCK_PHASES: [DockPhase; 6] = [
    DockPhase::Free,
    DockPhase::Assigned,
    DockPhase::Aligning,
    DockPhase::Entering,
    DockPhase::Docked,
    DockPhase::Leaving,
];

/// The docks and a running manoeuvre.  Each site is stored as comma separated
/// integers (floats as bit patterns); sites are joined with `;`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DockSnapshot {
    sites: String,
}

fn encode_site(site: &DockSite) -> String {
    let p = site.position;
    let kind = DockKind::ALL.iter().position(|kind| *kind == site.kind);
    let phase = DOCK_PHASES.iter().position(|phase| *phase == site.phase);
    let head = [
        kind.unwrap_or_default() as u32,
        site.sector,
        phase.unwrap_or_default() as u32,
        site.berth as u32,
    ];
    let floats = [p.x, p.y, p.z, site.yaw]
        .into_iter()
        .chain(site.doors)
        .chain([site.reach, site.speed]);
    head.into_iter()
        .chain(floats.map(f32::to_bits))
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn decode_site(text: &str) -> Result<DockSite> {
    let invalid = || PersistenceError::InvalidState("invalid dock state".to_string());
    let numbers = text
        .split(',')
        .map(|value| value.parse::<u32>().map_err(|_| invalid()))
        .collect::<Result<Vec<_>>>()?;
    // Older saves hold four doors instead of `MAX_DOORS`.
    let [kind, sector, phase, berth, x, y, z, yaw, rest @ ..] = numbers.as_slice() else {
        return Err(invalid());
    };
    let (kind, sector, phase, berth) = (*kind, *sector, *phase, *berth);
    let [x, y, z, yaw] = [*x, *y, *z, *yaw].map(f32::from_bits);
    let [saved @ .., reach, speed] = rest else {
        return Err(invalid());
    };
    if saved.len() != 4 && saved.len() != MAX_DOORS {
        return Err(invalid());
    }
    let mut doors = [0.0; MAX_DOORS];
    for (door, value) in doors.iter_mut().zip(saved) {
        *door = f32::from_bits(*value);
    }
    let (reach, speed) = (f32::from_bits(*reach), f32::from_bits(*speed));
    let kind = *DockKind::ALL.get(kind as usize).ok_or_else(invalid)?;
    // Fixed berths first, then one per quay.
    if berth as usize >= kind.berth_slots().max(1) {
        return Err(invalid());
    }
    Ok(DockSite {
        kind,
        sector,
        position: [x, y, z].into(),
        yaw,
        phase: *DOCK_PHASES.get(phase as usize).ok_or_else(invalid)?,
        berth: berth as usize,
        doors,
        reach,
        speed,
    })
}

impl DockSnapshot {
    pub fn capture(world: &World, ship: Entity) -> Option<Self> {
        let docks = world.get::<Docks>(ship)?;
        Some(Self {
            sites: docks
                .sites
                .iter()
                .map(encode_site)
                .collect::<Vec<_>>()
                .join(";"),
        })
    }

    pub fn component(&self) -> Result<Docks> {
        Ok(Docks {
            sites: self
                .sites
                .split(';')
                .map(decode_site)
                .collect::<Result<_>>()?,
        })
    }

    pub fn write(&self, connection: &Connection, ship_id: &str) -> Result<()> {
        connection.execute(
            "INSERT INTO ship_dock_state(ship_id, sites) VALUES (?1, ?2)",
            rusqlite::params![ship_id, self.sites],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, ship_id: &str) -> Result<Option<Self>> {
        Ok(connection
            .query_row(
                "SELECT sites FROM ship_dock_state WHERE ship_id = ?1",
                [ship_id],
                |row| Ok(Self { sites: row.get(0)? }),
            )
            .optional()?)
    }
}

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid container state".to_string())
}
