//! Projectiles, mines and decoys, of the loaded sector and of the stored ones,
//! the counter that numbers them and the random state of the hit chance.  Side tables like `combat.rs`: a save
//! without rows loads with nothing in flight.

use std::collections::BTreeMap;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_simulation::{
    Aim, DecoyState, HitRandom, Ordnance, OrdnanceRef, OrdnanceStore, ProjectileCounter,
    ProjectileState, WeaponSource, resident_ordnance, spawn_ordnance, weapon_by_id,
};
use rusqlite::{Connection, OptionalExtension, Row};

use crate::codec::{i64_to_u64, i64_to_usize, u64_to_i64, usize_to_i64};
use crate::combat::{entity_ref, resolve_ref};
use crate::snapshot::{F32Bits, Vec3Bits};
use crate::{PersistenceError, Result, StableIdRegistry};

pub(crate) const CREATE_TABLES: &str = "CREATE TABLE IF NOT EXISTS projectile_counter (
    slot INTEGER PRIMARY KEY,
    next INTEGER NOT NULL,
    salvo INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS projectiles (
    sector INTEGER NOT NULL,
    id INTEGER NOT NULL,
    weapon_id TEXT NOT NULL,
    owner TEXT NOT NULL,
    source TEXT NOT NULL,
    hardpoint_index INTEGER NOT NULL,
    target TEXT,
    target_decoy INTEGER,
    position_x INTEGER NOT NULL,
    position_y INTEGER NOT NULL,
    position_z INTEGER NOT NULL,
    direction_x INTEGER NOT NULL,
    direction_y INTEGER NOT NULL,
    direction_z INTEGER NOT NULL,
    damage INTEGER NOT NULL,
    hitpoints INTEGER NOT NULL,
    remaining_seconds INTEGER NOT NULL,
    pierced TEXT,
    last_salvo INTEGER NOT NULL,
    salvos_met INTEGER NOT NULL,
    PRIMARY KEY(sector, id)
);
CREATE TABLE IF NOT EXISTS projectile_luck (
    sector INTEGER NOT NULL,
    id INTEGER NOT NULL,
    luck INTEGER NOT NULL,
    PRIMARY KEY(sector, id)
);
CREATE TABLE IF NOT EXISTS hit_random (
    slot INTEGER PRIMARY KEY,
    state INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS decoys (
    sector INTEGER NOT NULL,
    id INTEGER NOT NULL,
    owner TEXT NOT NULL,
    salvo INTEGER NOT NULL,
    position_x INTEGER NOT NULL,
    position_y INTEGER NOT NULL,
    position_z INTEGER NOT NULL,
    velocity_x INTEGER NOT NULL,
    velocity_y INTEGER NOT NULL,
    velocity_z INTEGER NOT NULL,
    remaining_seconds INTEGER NOT NULL,
    claimed INTEGER NOT NULL,
    PRIMARY KEY(sector, id)
);";

/// Table name and row order, for the checksum and for clearing.
pub(crate) const TABLES: &[(&str, &str)] = &[
    ("projectile_counter", "slot"),
    ("projectiles", "sector, id"),
    ("decoys", "sector, id"),
    ("projectile_luck", "sector, id"),
    ("hit_random", "slot"),
];

/// The `sector` of what flies in the loaded one.
const RESIDENT: i64 = -1;
/// Something that is no longer anywhere.
const GONE: &str = "@gone";
/// A station or ship of a stored sector, by its place in it.
const STORED_STATION: &str = "@sector_station:";
const STORED_NPC: &str = "@sector_npc:";

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid projectile state".to_string())
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct OrdnanceSnapshot {
    counter: ProjectileCounter,
    random: HitRandom,
    /// By `sector` column: [`RESIDENT`] or the number of a stored sector.
    sectors: BTreeMap<i64, Ordnance<String>>,
}

impl OrdnanceSnapshot {
    pub fn capture(world: &World, ids: &StableIdRegistry, saved: &[&str]) -> Self {
        let name = |entity: Entity| {
            entity_ref(world, ids, saved, entity).unwrap_or_else(|| GONE.to_string())
        };
        let mut sectors = BTreeMap::new();
        let mut resident = resident_ordnance(world).map(|&entity| name(entity));
        for projectile in &mut resident.projectiles {
            // Loading gives it no target, so none is written.
            if projectile.target == Some(Aim::Body(GONE.to_string())) {
                projectile.target = None;
            }
        }
        if !resident.is_empty() {
            sectors.insert(RESIDENT, resident);
        }
        if let Some(store) = world.get_resource::<OrdnanceStore>() {
            for (&sector, ordnance) in &store.sectors {
                let named = ordnance.map(|&reference| match reference {
                    OrdnanceRef::Kept(entity) => name(entity),
                    OrdnanceRef::Station(index) => format!("{STORED_STATION}{index}"),
                    OrdnanceRef::Npc(index) => format!("{STORED_NPC}{index}"),
                    OrdnanceRef::Gone => GONE.to_string(),
                });
                if !named.is_empty() {
                    sectors.insert(i64::from(sector), named);
                }
            }
        }
        Self {
            counter: world
                .get_resource::<ProjectileCounter>()
                .copied()
                .unwrap_or_default(),
            random: world
                .get_resource::<HitRandom>()
                .copied()
                .unwrap_or_default(),
            sectors,
        }
    }

    /// Ships and stations have to be in `world` already.
    pub fn restore(&self, world: &mut World, ids: &StableIdRegistry) -> Result<()> {
        world.insert_resource(self.counter);
        world.insert_resource(self.random);
        let mut store = OrdnanceStore::default();
        for (&sector, ordnance) in &self.sectors {
            let mut failed = None;
            if sector == RESIDENT {
                let live = ordnance.map(|reference| {
                    if reference == GONE {
                        return Entity::PLACEHOLDER;
                    }
                    resolve_ref(world, ids, reference).unwrap_or_else(|error| {
                        failed.get_or_insert(error);
                        Entity::PLACEHOLDER
                    })
                });
                if let Some(error) = failed {
                    return Err(error);
                }
                spawn_ordnance(world, &live);
                continue;
            }
            let stored = ordnance.map(|reference| {
                stored_ref(world, ids, reference).unwrap_or_else(|error| {
                    failed.get_or_insert(error);
                    OrdnanceRef::Gone
                })
            });
            if let Some(error) = failed {
                return Err(error);
            }
            let sector = u32::try_from(sector).map_err(|_| invalid())?;
            store.sectors.insert(sector, stored);
        }
        world.insert_resource(store);
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        if self.counter != ProjectileCounter::default() {
            connection.execute(
                "INSERT INTO projectile_counter(slot, next, salvo) VALUES (0, ?1, ?2)",
                [
                    u64_to_i64(self.counter.next, "projectile number")?,
                    u64_to_i64(self.counter.salvo, "decoy salvo")?,
                ],
            )?;
        }
        // A game that has not drawn yet and a shot that cannot miss need no
        // rows, so such a save looks as it did before the hit chance.
        if self.random != HitRandom::default() {
            connection.execute(
                "INSERT INTO hit_random(slot, state) VALUES (0, ?1)",
                [self.random.state.cast_signed()],
            )?;
        }
        for (&sector, ordnance) in &self.sectors {
            for projectile in &ordnance.projectiles {
                write_projectile(connection, sector, projectile)?;
            }
            for decoy in &ordnance.decoys {
                write_decoy(connection, sector, decoy)?;
            }
        }
        Ok(())
    }

    pub fn read(connection: &Connection) -> Result<Self> {
        let counter = connection
            .query_row(
                "SELECT next, salvo FROM projectile_counter WHERE slot = 0",
                [],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?;
        let counter = match counter {
            Some((next, salvo)) => ProjectileCounter {
                next: i64_to_u64(next, "projectile number")?,
                salvo: i64_to_u64(salvo, "decoy salvo")?,
            },
            None => ProjectileCounter::default(),
        };
        let random = connection
            .query_row("SELECT state FROM hit_random WHERE slot = 0", [], |row| {
                row.get::<_, i64>(0)
            })
            .optional()?
            .map_or_else(HitRandom::default, |state| HitRandom {
                state: state.cast_unsigned(),
            });
        let mut sectors = BTreeMap::<i64, Ordnance<String>>::new();
        let mut statement = connection.prepare(
            "SELECT sector, id, weapon_id, owner, source, hardpoint_index, target, target_decoy, position_x, position_y, position_z, direction_x, direction_y, direction_z, damage, hitpoints, remaining_seconds, pierced, last_salvo, salvos_met, luck FROM projectiles LEFT JOIN projectile_luck USING (sector, id) ORDER BY sector, id",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let sector = row.get(0)?;
            sectors
                .entry(sector)
                .or_default()
                .projectiles
                .push(read_projectile(row)?);
        }
        let mut statement = connection.prepare(
            "SELECT sector, id, owner, salvo, position_x, position_y, position_z, velocity_x, velocity_y, velocity_z, remaining_seconds, claimed FROM decoys ORDER BY sector, id",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let sector = row.get(0)?;
            sectors.entry(sector).or_default().decoys.push(DecoyState {
                id: i64_to_u64(row.get(1)?, "decoy number")?,
                owner: row.get(2)?,
                salvo: i64_to_u64(row.get(3)?, "decoy salvo")?,
                position: point(row, 4)?,
                velocity: point(row, 7)?,
                remaining_seconds: number(row, 10)?,
                claimed: row.get(11)?,
            });
        }
        Ok(Self {
            counter,
            random,
            sectors,
        })
    }
}

fn stored_ref(world: &mut World, ids: &StableIdRegistry, reference: &str) -> Result<OrdnanceRef> {
    let place = |text: &str| text.parse::<usize>().map_err(|_| invalid());
    if reference == GONE {
        Ok(OrdnanceRef::Gone)
    } else if let Some(index) = reference.strip_prefix(STORED_STATION) {
        Ok(OrdnanceRef::Station(place(index)?))
    } else if let Some(index) = reference.strip_prefix(STORED_NPC) {
        Ok(OrdnanceRef::Npc(place(index)?))
    } else {
        Ok(OrdnanceRef::Kept(resolve_ref(world, ids, reference)?))
    }
}

fn number(row: &Row<'_>, column: usize) -> Result<f32> {
    let value = F32Bits(row.get(column)?).get();
    value.is_finite().then_some(value).ok_or_else(invalid)
}

pub(crate) fn finite_luck(value: f32) -> Result<f32> {
    value.is_finite().then_some(value).ok_or_else(invalid)
}

fn point(row: &Row<'_>, first: usize) -> Result<Vec3> {
    Ok(Vec3::new(
        number(row, first)?,
        number(row, first + 1)?,
        number(row, first + 2)?,
    ))
}

fn write_projectile(
    connection: &Connection,
    sector: i64,
    projectile: &ProjectileState<String>,
) -> Result<()> {
    let (target, target_decoy) = match &projectile.target {
        Some(Aim::Body(body)) => (Some(body.as_str()), None),
        Some(Aim::Decoy(id)) => (None, Some(u64_to_i64(*id, "decoy number")?)),
        None => (None, None),
    };
    let position = Vec3Bits::new(projectile.position);
    let direction = Vec3Bits::new(projectile.direction);
    connection.execute(
        "INSERT INTO projectiles(sector, id, weapon_id, owner, source, hardpoint_index, target, target_decoy, position_x, position_y, position_z, direction_x, direction_y, direction_z, damage, hitpoints, remaining_seconds, pierced, last_salvo, salvos_met) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
        rusqlite::params![
            sector,
            u64_to_i64(projectile.id, "projectile number")?,
            projectile.weapon.id,
            projectile.owner,
            match projectile.source {
                WeaponSource::Ship => "ship",
                WeaponSource::Station => "station",
            },
            usize_to_i64(projectile.hardpoint_index, "hardpoint index")?,
            target,
            target_decoy,
            position.x.0,
            position.y.0,
            position.z.0,
            direction.x.0,
            direction.y.0,
            direction.z.0,
            F32Bits::new(projectile.damage).0,
            F32Bits::new(projectile.hitpoints).0,
            F32Bits::new(projectile.remaining_seconds).0,
            projectile.pierced,
            u64_to_i64(projectile.last_salvo, "decoy salvo")?,
            projectile.salvos_met
        ],
    )?;
    if projectile.luck != 0.0 {
        connection.execute(
            "INSERT INTO projectile_luck(sector, id, luck) VALUES (?1, ?2, ?3)",
            rusqlite::params![
                sector,
                u64_to_i64(projectile.id, "projectile number")?,
                F32Bits::new(projectile.luck).0
            ],
        )?;
    }
    Ok(())
}

fn read_projectile(row: &Row<'_>) -> Result<ProjectileState<String>> {
    let weapon: String = row.get(2)?;
    let source: String = row.get(4)?;
    let target: Option<String> = row.get(6)?;
    let target_decoy: Option<i64> = row.get(7)?;
    Ok(ProjectileState {
        id: i64_to_u64(row.get(1)?, "projectile number")?,
        weapon: weapon_by_id(&weapon)
            .ok_or_else(|| PersistenceError::UnknownContentId(weapon.clone()))?,
        owner: row.get(3)?,
        source: match source.as_str() {
            "ship" => WeaponSource::Ship,
            "station" => WeaponSource::Station,
            _ => return Err(invalid()),
        },
        hardpoint_index: i64_to_usize(row.get(5)?, "hardpoint index")?,
        target: match (target, target_decoy) {
            (Some(body), None) => Some(Aim::Body(body)),
            (None, Some(id)) => Some(Aim::Decoy(i64_to_u64(id, "decoy number")?)),
            (None, None) => None,
            (Some(_), Some(_)) => return Err(invalid()),
        },
        position: point(row, 8)?,
        direction: point(row, 11)?,
        damage: number(row, 14)?,
        hitpoints: number(row, 15)?,
        remaining_seconds: number(row, 16)?,
        luck: match row.get(20)? {
            Some(bits) => finite_luck(F32Bits(bits).get())?,
            None => 0.0,
        },
        pierced: row.get(17)?,
        last_salvo: i64_to_u64(row.get(18)?, "decoy salvo")?,
        salvos_met: row.get(19)?,
    })
}

fn write_decoy(connection: &Connection, sector: i64, decoy: &DecoyState<String>) -> Result<()> {
    let position = Vec3Bits::new(decoy.position);
    let velocity = Vec3Bits::new(decoy.velocity);
    connection.execute(
        "INSERT INTO decoys(sector, id, owner, salvo, position_x, position_y, position_z, velocity_x, velocity_y, velocity_z, remaining_seconds, claimed) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        rusqlite::params![
            sector,
            u64_to_i64(decoy.id, "decoy number")?,
            decoy.owner,
            u64_to_i64(decoy.salvo, "decoy salvo")?,
            position.x.0,
            position.y.0,
            position.z.0,
            velocity.x.0,
            velocity.y.0,
            velocity.z.0,
            F32Bits::new(decoy.remaining_seconds).0,
            decoy.claimed
        ],
    )?;
    Ok(())
}
