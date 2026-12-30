//! The weapon catalog in the content database (`docs/universal-loadouts.md` §4):
//! `damage_types`, `ammunition_definitions`, `weapon_catalog` and
//! `weapon_modules`.
//!
//! Like [`crate::ship_stats`] the tables lie outside the versioned migration and
//! outside the content hash and are rewritten on every open.  So content files
//! written before the catalog get every weapon too, while their hashed tables,
//! and with them the saves that pin them, stay as they are.

use navpoint_simulation::{
    AMMO_DEFINITIONS, DamageType, Delivery, MODULE_DEFINITIONS, ModuleSize, WEAPON_DEFINITIONS,
    WeaponEffect,
};
use rusqlite::Connection;

use crate::Result;
use crate::content::{hardpoint_type_name, module_type_name};

const RECREATE_TABLES: &str = "DROP TABLE IF EXISTS weapon_modules;
DROP TABLE IF EXISTS weapon_catalog;
DROP TABLE IF EXISTS ammunition_definitions;
DROP TABLE IF EXISTS damage_types;
CREATE TABLE damage_types (
    damage_type TEXT PRIMARY KEY,
    shield_factor REAL NOT NULL CHECK (shield_factor > 0),
    hull_factor REAL NOT NULL CHECK (hull_factor > 0)
);
CREATE TABLE ammunition_definitions (
    ammunition_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    pack_size INTEGER NOT NULL CHECK (pack_size > 0),
    pack_volume REAL NOT NULL CHECK (pack_volume > 0),
    pack_mass REAL NOT NULL CHECK (pack_mass > 0),
    pack_price REAL NOT NULL CHECK (pack_price > 0),
    alloy_per_pack REAL NOT NULL CHECK (alloy_per_pack > 0),
    ore_per_pack REAL NOT NULL CHECK (ore_per_pack > 0),
    rounds_per_second REAL NOT NULL CHECK (rounds_per_second > 0)
);
CREATE TABLE weapon_catalog (
    weapon_id TEXT PRIMARY KEY,
    family TEXT NOT NULL,
    family_name TEXT NOT NULL,
    variant TEXT NOT NULL,
    variant_name TEXT NOT NULL,
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L')),
    rotating INTEGER NOT NULL CHECK (rotating IN (0, 1)),
    launcher INTEGER NOT NULL CHECK (launcher IN (0, 1)),
    charge_time_seconds REAL NOT NULL,
    cooldown_seconds REAL NOT NULL,
    ammo_capacity INTEGER NOT NULL CHECK (ammo_capacity >= 0),
    ammunition_id TEXT REFERENCES ammunition_definitions(ammunition_id),
    damage REAL NOT NULL,
    damage_type TEXT REFERENCES damage_types(damage_type),
    shield_modifier REAL NOT NULL,
    hull_modifier REAL NOT NULL,
    ship_modifier REAL NOT NULL,
    station_modifier REAL NOT NULL,
    range REAL NOT NULL CHECK (range > 0),
    delivery TEXT NOT NULL CHECK (delivery IN ('instant', 'projectile', 'homing', 'mine')),
    speed REAL,
    turn_rate REAL,
    projectiles INTEGER NOT NULL CHECK (projectiles > 0),
    blast_radius REAL NOT NULL,
    effect TEXT,
    effect_seconds REAL,
    effect_magnitude REAL,
    mining_rate REAL NOT NULL,
    charge_energy REAL NOT NULL,
    shot_energy REAL NOT NULL,
    idle_demand REAL NOT NULL,
    CHECK ((ammo_capacity > 0) = (ammunition_id IS NOT NULL))
);
CREATE TABLE weapon_modules (
    module_id TEXT PRIMARY KEY,
    weapon_id TEXT NOT NULL REFERENCES weapon_catalog(weapon_id),
    module_type TEXT NOT NULL,
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L')),
    mass REAL NOT NULL,
    hull_max REAL NOT NULL,
    energy_demand REAL NOT NULL,
    definition_order INTEGER NOT NULL,
    compatible_mounts TEXT NOT NULL
);";

pub(crate) fn size_name(size: ModuleSize) -> &'static str {
    match size {
        ModuleSize::Small => "S",
        ModuleSize::Medium => "M",
        ModuleSize::Large => "L",
    }
}

/// Text ID, duration and strength of a special effect.
fn effect_columns(
    effect: Option<WeaponEffect>,
) -> (Option<&'static str>, Option<f32>, Option<f32>) {
    let Some(effect) = effect else {
        return (None, None, None);
    };
    let (name, seconds, magnitude) = match effect {
        WeaponEffect::Scatter => ("scatter", None, None),
        WeaponEffect::SustainedBeam { seconds } => ("sustained_beam", Some(seconds), None),
        WeaponEffect::OwnShieldDown { seconds } => ("own_shield_down", Some(seconds), None),
        WeaponEffect::Pierce { damage_fraction } => ("pierce", None, Some(damage_fraction)),
        WeaponEffect::Emp { seconds } => ("emp", Some(seconds), None),
        WeaponEffect::DisableDrive { seconds } => ("disable_drive", Some(seconds), None),
        WeaponEffect::Slow {
            speed_factor,
            seconds,
        } => ("slow", Some(seconds), Some(speed_factor)),
        WeaponEffect::DisguisedAsCargo => ("disguised_as_cargo", None, None),
        WeaponEffect::IgnoresEverySecondDecoy => ("ignores_every_second_decoy", None, None),
        WeaponEffect::HardToIntercept => ("hard_to_intercept", None, None),
        WeaponEffect::MiningLoss { fraction } => ("mining_loss", None, Some(fraction)),
        WeaponEffect::PrefersValuableOre => ("prefers_valuable_ore", None, None),
    };
    (Some(name), seconds, magnitude)
}

pub(crate) fn sync_catalog(content: &mut Connection) -> Result<()> {
    let transaction = content.transaction()?;
    transaction.execute_batch(RECREATE_TABLES)?;
    for damage_type in [
        DamageType::Energy,
        DamageType::Kinetic,
        DamageType::Explosive,
    ] {
        transaction.execute(
            "INSERT INTO damage_types(damage_type, shield_factor, hull_factor) VALUES (?1, ?2, ?3)",
            rusqlite::params![
                damage_type.id(),
                damage_type.shield_factor(),
                damage_type.hull_factor()
            ],
        )?;
    }
    for ammo in AMMO_DEFINITIONS {
        transaction.execute(
            "INSERT INTO ammunition_definitions(ammunition_id, name, pack_size, pack_volume, pack_mass, pack_price, alloy_per_pack, ore_per_pack, rounds_per_second) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                ammo.id,
                ammo.name,
                ammo.pack_size,
                ammo.pack_volume,
                ammo.pack_mass,
                ammo.pack_price,
                ammo.alloy_per_pack,
                ammo.ore_per_pack,
                ammo.rounds_per_second
            ],
        )?;
    }
    for weapon in WEAPON_DEFINITIONS {
        let (delivery, speed, turn_rate) = match weapon.delivery {
            Delivery::Instant => ("instant", None, None),
            Delivery::Projectile { speed } => ("projectile", Some(speed), None),
            Delivery::Homing { speed, turn_rate } => ("homing", Some(speed), Some(turn_rate)),
            Delivery::Mine => ("mine", None, None),
        };
        let (effect, effect_seconds, effect_magnitude) = effect_columns(weapon.effect);
        transaction.execute(
            "INSERT INTO weapon_catalog(weapon_id, family, family_name, variant, variant_name, size, rotating, launcher, charge_time_seconds, cooldown_seconds, ammo_capacity, ammunition_id, damage, damage_type, shield_modifier, hull_modifier, ship_modifier, station_modifier, range, delivery, speed, turn_rate, projectiles, blast_radius, effect, effect_seconds, effect_magnitude, mining_rate, charge_energy, shot_energy, idle_demand) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31)",
            rusqlite::params![
                weapon.id,
                weapon.family.id(),
                weapon.family.name(),
                weapon.variant.id(),
                weapon.variant.name(),
                size_name(weapon.size),
                weapon.rotating,
                weapon.family.is_launcher(),
                weapon.charge_time_seconds,
                weapon.cooldown_seconds,
                weapon.ammo_capacity,
                weapon.ammo.map(|ammo| ammo.id),
                weapon.damage,
                weapon.damage_type.map(DamageType::id),
                weapon.modifiers.shield,
                weapon.modifiers.hull,
                weapon.modifiers.ship,
                weapon.modifiers.station,
                weapon.range,
                delivery,
                speed,
                turn_rate,
                weapon.projectiles,
                weapon.blast_radius,
                effect,
                effect_seconds,
                effect_magnitude,
                weapon.mining_rate,
                weapon.charge_energy,
                weapon.shot_energy,
                weapon.idle_demand
            ],
        )?;
    }
    for module in MODULE_DEFINITIONS {
        let Some(weapon) = module.weapon else {
            continue;
        };
        let mounts = module
            .compatible_hardpoint_types
            .iter()
            .map(|mount| hardpoint_type_name(*mount))
            .collect::<Vec<_>>()
            .join(",");
        transaction.execute(
            "INSERT INTO weapon_modules(module_id, weapon_id, module_type, size, mass, hull_max, energy_demand, definition_order, compatible_mounts) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                module.id,
                weapon.id,
                module_type_name(module.module_type),
                size_name(module.size),
                module.mass,
                module.hull_max,
                module.energy_demand,
                module.definition_order as i64,
                mounts
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}
