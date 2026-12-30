//! State of the weapons in a running fight, in side tables like `motion.rs` so
//! that older saves stay loadable: a save without rows loads with turrets in
//! defense, no attackers, no effects and no running beams.
//!
//! Projectiles, mines and decoys are kept by `ordnance.rs`.  What turrets
//! chose for themselves (`auto_target`) is not saved: the next step chooses
//! anew.

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_simulation::{
    Attacker, Attackers, CombatEffects, DockKind, Heading, Installation, Position, SustainedBeam,
    SustainedBeams, TurretMode, spawn_installation, weapon_by_id,
};
use rusqlite::{Connection, OptionalExtension};

use crate::snapshot::{F32Bits, Vec3Bits};
use crate::{PersistenceError, Result, StableIdRegistry};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS ship_turret_mode (
    ship_id TEXT PRIMARY KEY,
    mode TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS ship_attackers (
    ship_id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    attacker TEXT NOT NULL,
    seconds INTEGER NOT NULL,
    PRIMARY KEY(ship_id, ordinal)
);
CREATE TABLE IF NOT EXISTS combat_effects (
    owner TEXT PRIMARY KEY,
    shield_off INTEGER NOT NULL,
    turrets_off INTEGER NOT NULL,
    drive_off INTEGER NOT NULL,
    slow INTEGER NOT NULL,
    slow_factor INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS sustained_beam_luck (
    ship_id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    luck INTEGER NOT NULL,
    PRIMARY KEY(ship_id, ordinal)
);
CREATE TABLE IF NOT EXISTS sustained_beams (
    ship_id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    hardpoint_index INTEGER NOT NULL,
    weapon_id TEXT NOT NULL,
    target TEXT NOT NULL,
    elapsed_ticks INTEGER NOT NULL,
    total_ticks INTEGER NOT NULL,
    from_x INTEGER NOT NULL,
    from_y INTEGER NOT NULL,
    from_z INTEGER NOT NULL,
    to_x INTEGER NOT NULL,
    to_y INTEGER NOT NULL,
    to_z INTEGER NOT NULL,
    PRIMARY KEY(ship_id, ordinal)
);
CREATE TABLE IF NOT EXISTS weapon_runtime_progress (
    weapon_runtime_id TEXT PRIMARY KEY,
    reload_progress INTEGER NOT NULL,
    mining_buffer INTEGER NOT NULL,
    station_target TEXT
);";

/// Table name and row order, for the checksum and for clearing.
pub(crate) const TABLES: &[(&str, &str)] = &[
    ("ship_turret_mode", "ship_id"),
    ("ship_attackers", "ship_id, ordinal"),
    ("combat_effects", "owner"),
    ("sustained_beams", "ship_id, ordinal"),
    ("weapon_runtime_progress", "weapon_runtime_id"),
    ("sustained_beam_luck", "ship_id, ordinal"),
];

/// Marks a reference to a modelled station.  Those have no stable ID; they are
/// found by sector, kind and place, and placed if they are not there yet.
const STATION_PREFIX: &str = "@station:";

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid combat state".to_string())
}

fn finite(bits: u32) -> Result<f32> {
    let value = f32::from_bits(bits);
    value.is_finite().then_some(value).ok_or_else(invalid)
}

pub(crate) fn station_ref(world: &World, entity: Entity) -> Option<String> {
    let station = world.get::<Installation>(entity)?;
    let position = world.get::<Position>(entity)?.0;
    let yaw = world.get::<Heading>(entity)?.yaw;
    let kind = DockKind::ALL
        .iter()
        .position(|kind| *kind == station.kind)?;
    let [x, y, z] = position.to_array().map(f32::to_bits);
    Some(format!(
        "{STATION_PREFIX}{}:{kind}:{x}:{y}:{z}:{}",
        station.sector,
        yaw.to_bits()
    ))
}

/// How a save names `entity`: its stable ID if it is part of the save, or the
/// place of a modelled station.  `None` for everything else.
pub(crate) fn entity_ref(
    world: &World,
    ids: &StableIdRegistry,
    saved: &[&str],
    entity: Entity,
) -> Option<String> {
    match ids.entity_id(entity) {
        Some(id) => saved.contains(&id).then(|| id.to_string()),
        None => station_ref(world, entity),
    }
}

pub(crate) fn resolve_ref(
    world: &mut World,
    ids: &StableIdRegistry,
    reference: &str,
) -> Result<Entity> {
    let Some(place) = reference.strip_prefix(STATION_PREFIX) else {
        return ids
            .entity(reference)
            .ok_or_else(|| PersistenceError::MissingStableId(reference.to_string()));
    };
    let numbers = place
        .split(':')
        .map(|value| value.parse::<u32>().map_err(|_| invalid()))
        .collect::<Result<Vec<_>>>()?;
    let [sector, kind, x, y, z, yaw] = <[u32; 6]>::try_from(numbers).map_err(|_| invalid())?;
    let kind = *DockKind::ALL.get(kind as usize).ok_or_else(invalid)?;
    let position = Vec3::new(finite(x)?, finite(y)?, finite(z)?);
    Ok(spawn_installation(
        world,
        kind,
        sector,
        position,
        finite(yaw)?,
    ))
}

/// What a weapon mount carries beyond its `weapon_runtime` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct WeaponProgress {
    pub reload_progress: F32Bits,
    pub mining_buffer: F32Bits,
    /// An assigned target that is a modelled station.
    pub station_target: Option<String>,
}

impl WeaponProgress {
    /// Mounts without progress leave no row.
    pub fn write(&self, connection: &Connection, runtime_id: &str) -> Result<()> {
        if *self == Self::default() {
            return Ok(());
        }
        connection.execute(
            "INSERT INTO weapon_runtime_progress(weapon_runtime_id, reload_progress, mining_buffer, station_target) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                runtime_id,
                self.reload_progress.0,
                self.mining_buffer.0,
                self.station_target
            ],
        )?;
        Ok(())
    }

    pub fn read(connection: &Connection, runtime_id: &str) -> Result<Self> {
        Ok(connection
            .query_row(
                "SELECT reload_progress, mining_buffer, station_target FROM weapon_runtime_progress WHERE weapon_runtime_id = ?1",
                [runtime_id],
                |row| {
                    Ok(Self {
                        reload_progress: F32Bits(row.get(0)?),
                        mining_buffer: F32Bits(row.get(1)?),
                        station_target: row.get(2)?,
                    })
                },
            )
            .optional()?
            .unwrap_or_default())
    }
}

#[derive(Debug, Clone, PartialEq)]
struct AttackerRow {
    ship: String,
    ordinal: u32,
    attacker: String,
    seconds: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct EffectRow {
    owner: String,
    /// Shield, turrets, drive, slow and the slow factor.
    values: [u32; 5],
}

#[derive(Debug, Clone, PartialEq)]
struct BeamRow {
    ship: String,
    ordinal: u32,
    hardpoint_index: u32,
    weapon_id: String,
    target: String,
    elapsed_ticks: u32,
    total_ticks: u32,
    luck: F32Bits,
    from: Vec3Bits,
    to: Vec3Bits,
}

/// Rows in the order the database gives them back.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CombatSnapshot {
    /// Ships whose turrets are not in the default mode.
    modes: Vec<(String, String)>,
    attackers: Vec<AttackerRow>,
    effects: Vec<EffectRow>,
    beams: Vec<BeamRow>,
}

impl CombatSnapshot {
    /// What refers to something outside the save is left out.
    pub fn capture(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Self {
        let mut snapshot = Self::default();
        for &id in saved {
            let Some(entity) = ids.entity(id) else {
                continue;
            };
            if let Some(mode) = world.get::<TurretMode>(entity)
                && *mode != TurretMode::default()
            {
                snapshot.modes.push((id.to_string(), mode.id().to_string()));
            }
            if let Some(attackers) = world.get::<Attackers>(entity) {
                let known = attackers.0.iter().filter_map(|attacker| {
                    let reference = entity_ref(world, ids, saved, attacker.entity)?;
                    Some((reference, attacker.seconds))
                });
                for (ordinal, (attacker, seconds)) in known.enumerate() {
                    snapshot.attackers.push(AttackerRow {
                        ship: id.to_string(),
                        ordinal: ordinal as u32,
                        attacker,
                        seconds: seconds.to_bits(),
                    });
                }
            }
            if let Some(beams) = world.get::<SustainedBeams>(entity) {
                let known = beams.beams.iter().filter_map(|beam| {
                    let target = entity_ref(world, ids, saved, beam.target)?;
                    Some((beam, target))
                });
                for (ordinal, (beam, target)) in known.enumerate() {
                    snapshot.beams.push(BeamRow {
                        ship: id.to_string(),
                        ordinal: ordinal as u32,
                        hardpoint_index: beam.hardpoint_index as u32,
                        weapon_id: beam.weapon.id.to_string(),
                        target,
                        elapsed_ticks: beam.elapsed_ticks,
                        total_ticks: beam.total_ticks,
                        luck: F32Bits::new(beam.luck),
                        from: Vec3Bits::new(beam.from),
                        to: Vec3Bits::new(beam.to),
                    });
                }
            }
        }
        // Ships, stations of the sector and modelled stations alike.
        for entity in world.iter_entities() {
            let Some(effects) = entity.get::<CombatEffects>() else {
                continue;
            };
            let Some(owner) = entity_ref(world, ids, saved, entity.id()) else {
                continue;
            };
            snapshot.effects.push(EffectRow {
                owner,
                values: [
                    effects.shield_off,
                    effects.turrets_off,
                    effects.drive_off,
                    effects.slow,
                    effects.slow_factor,
                ]
                .map(f32::to_bits),
            });
        }
        snapshot.modes.sort();
        snapshot
            .attackers
            .sort_by(|a, b| (&a.ship, a.ordinal).cmp(&(&b.ship, b.ordinal)));
        snapshot.effects.sort_by(|a, b| a.owner.cmp(&b.owner));
        snapshot
            .beams
            .sort_by(|a, b| (&a.ship, a.ordinal).cmp(&(&b.ship, b.ordinal)));
        snapshot
    }

    pub fn restore(&self, world: &mut World, ids: &StableIdRegistry) -> Result<()> {
        for (ship, mode) in &self.modes {
            let ship = resolve_ref(world, ids, ship)?;
            let mode = TurretMode::from_id(mode).ok_or_else(invalid)?;
            world.entity_mut(ship).insert(mode);
        }
        for row in &self.attackers {
            let ship = resolve_ref(world, ids, &row.ship)?;
            let attacker = Attacker {
                entity: resolve_ref(world, ids, &row.attacker)?,
                seconds: finite(row.seconds)?,
            };
            let mut ship = world.entity_mut(ship);
            match ship.get_mut::<Attackers>() {
                Some(mut attackers) => attackers.0.push(attacker),
                None => {
                    ship.insert(Attackers(vec![attacker]));
                }
            }
        }
        for row in &self.effects {
            let owner = resolve_ref(world, ids, &row.owner)?;
            let [shield_off, turrets_off, drive_off, slow, slow_factor] = row.values;
            world.entity_mut(owner).insert(CombatEffects {
                shield_off: finite(shield_off)?,
                turrets_off: finite(turrets_off)?,
                drive_off: finite(drive_off)?,
                slow: finite(slow)?,
                slow_factor: finite(slow_factor)?,
            });
        }
        for row in &self.beams {
            let ship = resolve_ref(world, ids, &row.ship)?;
            let point = |bits: Vec3Bits| -> Result<Vec3> {
                Ok(Vec3::new(
                    finite(bits.x.0)?,
                    finite(bits.y.0)?,
                    finite(bits.z.0)?,
                ))
            };
            let beam = SustainedBeam {
                hardpoint_index: row.hardpoint_index as usize,
                weapon: weapon_by_id(&row.weapon_id)
                    .ok_or_else(|| PersistenceError::UnknownContentId(row.weapon_id.clone()))?,
                target: resolve_ref(world, ids, &row.target)?,
                elapsed_ticks: row.elapsed_ticks,
                total_ticks: row.total_ticks,
                luck: finite(row.luck.0)?,
                from: point(row.from)?,
                to: point(row.to)?,
            };
            if beam.total_ticks == 0 || beam.elapsed_ticks >= beam.total_ticks {
                return Err(invalid());
            }
            let mut ship = world.entity_mut(ship);
            match ship.get_mut::<SustainedBeams>() {
                Some(mut beams) => beams.beams.push(beam),
                None => {
                    ship.insert(SustainedBeams { beams: vec![beam] });
                }
            }
        }
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        for (ship, mode) in &self.modes {
            connection.execute(
                "INSERT INTO ship_turret_mode(ship_id, mode) VALUES (?1, ?2)",
                [ship, mode],
            )?;
        }
        for row in &self.attackers {
            connection.execute(
                "INSERT INTO ship_attackers(ship_id, ordinal, attacker, seconds) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![row.ship, row.ordinal, row.attacker, row.seconds],
            )?;
        }
        for row in &self.effects {
            let [shield, turrets, drive, slow, factor] = row.values;
            connection.execute(
                "INSERT INTO combat_effects(owner, shield_off, turrets_off, drive_off, slow, slow_factor) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![row.owner, shield, turrets, drive, slow, factor],
            )?;
        }
        for row in &self.beams {
            connection.execute(
                "INSERT INTO sustained_beams(ship_id, ordinal, hardpoint_index, weapon_id, target, elapsed_ticks, total_ticks, from_x, from_y, from_z, to_x, to_y, to_z) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                rusqlite::params![
                    row.ship,
                    row.ordinal,
                    row.hardpoint_index,
                    row.weapon_id,
                    row.target,
                    row.elapsed_ticks,
                    row.total_ticks,
                    row.from.x.0,
                    row.from.y.0,
                    row.from.z.0,
                    row.to.x.0,
                    row.to.y.0,
                    row.to.z.0
                ],
            )?;
            if row.luck != F32Bits::new(0.0) {
                connection.execute(
                    "INSERT INTO sustained_beam_luck(ship_id, ordinal, luck) VALUES (?1, ?2, ?3)",
                    rusqlite::params![row.ship, row.ordinal, row.luck.0],
                )?;
            }
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        let modes = rows(
            connection,
            "SELECT ship_id, mode FROM ship_turret_mode ORDER BY ship_id",
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let attackers = rows(
            connection,
            "SELECT ship_id, ordinal, attacker, seconds FROM ship_attackers ORDER BY ship_id, ordinal",
            |row| {
                Ok(AttackerRow {
                    ship: row.get(0)?,
                    ordinal: row.get(1)?,
                    attacker: row.get(2)?,
                    seconds: row.get(3)?,
                })
            },
        )?;
        let effects = rows(
            connection,
            "SELECT owner, shield_off, turrets_off, drive_off, slow, slow_factor FROM combat_effects ORDER BY owner",
            |row| {
                Ok(EffectRow {
                    owner: row.get(0)?,
                    values: [
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ],
                })
            },
        )?;
        let beams = rows(
            connection,
            "SELECT ship_id, ordinal, hardpoint_index, weapon_id, target, elapsed_ticks, total_ticks, from_x, from_y, from_z, to_x, to_y, to_z, luck FROM sustained_beams LEFT JOIN sustained_beam_luck USING (ship_id, ordinal) ORDER BY ship_id, ordinal",
            |row| {
                let point = |first: usize| -> rusqlite::Result<Vec3Bits> {
                    Ok(Vec3Bits {
                        x: F32Bits(row.get(first)?),
                        y: F32Bits(row.get(first + 1)?),
                        z: F32Bits(row.get(first + 2)?),
                    })
                };
                Ok(BeamRow {
                    ship: row.get(0)?,
                    ordinal: row.get(1)?,
                    hardpoint_index: row.get(2)?,
                    weapon_id: row.get(3)?,
                    target: row.get(4)?,
                    elapsed_ticks: row.get(5)?,
                    total_ticks: row.get(6)?,
                    from: point(7)?,
                    to: point(10)?,
                    luck: row
                        .get::<_, Option<u32>>(13)?
                        .map_or_else(|| F32Bits::new(0.0), F32Bits),
                })
            },
        )?;
        Ok(Self {
            modes,
            attackers,
            effects,
            beams,
        })
    }
}

fn rows<T>(
    connection: &Connection,
    sql: &str,
    map: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement
        .query_map([], map)?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}
