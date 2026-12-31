//! Ausrüstung aller Schiffe: U-Plätze, eingebauter Scanner und Täuschkörper
//! (`docs/universal-loadouts.md` §4a und §4b).
//!
//! Alle Zahlen sind Startwerte ohne Erprobung.  Die U-Plätze des Dachs sind
//! Hardpoints mit Bergbaulasern und werden wie jedes Modul geführt; die übrigen
//! Plätze stehen in [`ShipEquipment`].  Von den Modulen wirkt bisher nur der
//! Schildverstärker, die anderen brauchen Mechaniken, die es noch nicht gibt.

use bevy_ecs::prelude::*;

use crate::cargo::{CargoHold, StationInventory};
use crate::definitions::{ALLOY_CARGO, ORE_CARGO, ShipClassId};
use crate::modules::ModuleInventory;
use crate::shields::ShieldState;
use crate::ship_stats::{SHIP_STATS, ShipSize};
use crate::state::ShipState;
use crate::{DockPhase, DockedTo, Docks, EscapePodEjected, PlayerShip};

/// Zuwachs der Schildkapazität je Schildverstärker.
pub const SHIELD_BOOSTER_BONUS: f32 = 0.25;
/// Täuschkörper je Werfer und Salve.
pub const DECOYS_PER_LAUNCHER: u32 = 4;
pub const DECOY_SALVO_COOLDOWN_SECONDS: f32 = 3.0;
/// Fertigungsrezept je Täuschkörper (`1 Alloy + 1 Ore → 10`).
pub const DECOY_ALLOY_COST: f32 = 0.1;
pub const DECOY_ORE_COST: f32 = 0.1;
pub const DECOYS_PER_SECOND: f32 = 2.5;

/// Module für U-Plätze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Utility {
    Cloak,
    Jammer,
    Emp,
    ShieldBooster,
    Mining,
    Repair,
    Transfer,
    Hangar,
}

/// Werte eines Moduls in einer Größe.  Nicht zutreffende Werte sind `0`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UtilityValues {
    pub energy_per_second: f32,
    pub range: f32,
    pub duration_seconds: f32,
    pub cooldown_seconds: f32,
    /// Bedeutung je Modul, siehe [`Utility::magnitude_label`].
    pub magnitude: f32,
}

const fn values(
    energy_per_second: f32,
    range: f32,
    duration_seconds: f32,
    cooldown_seconds: f32,
    magnitude: f32,
) -> UtilityValues {
    UtilityValues {
        energy_per_second,
        range,
        duration_seconds,
        cooldown_seconds,
        magnitude,
    }
}

impl Utility {
    pub const ALL: [Self; 8] = [
        Self::Cloak,
        Self::Jammer,
        Self::Emp,
        Self::ShieldBooster,
        Self::Mining,
        Self::Repair,
        Self::Transfer,
        Self::Hangar,
    ];

    /// Stabile Kennung für Spielstände und Content-Datenbank.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Cloak => "utility.cloak",
            Self::Jammer => "utility.jammer",
            Self::Emp => "utility.emp",
            Self::ShieldBooster => "utility.shield_booster",
            Self::Mining => "utility.mining",
            Self::Repair => "utility.repair",
            Self::Transfer => "utility.transfer",
            Self::Hangar => "utility.hangar",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|utility| utility.id() == id)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Cloak => "Tarnung",
            Self::Jammer => "Stoersender",
            Self::Emp => "EMP",
            Self::ShieldBooster => "Schildverstaerker",
            Self::Mining => "Bergbau",
            Self::Repair => "Reparatur",
            Self::Transfer => "Transfer",
            Self::Hangar => "Hangar",
        }
    }

    pub const fn magnitude_label(self) -> &'static str {
        match self {
            Self::Cloak => "keine",
            Self::Jammer => "Faktor Erfassungsdauer",
            Self::Emp => "Ausfall in s",
            Self::ShieldBooster => "Anteil Schildkapazitaet",
            Self::Mining => "Einheiten je s",
            Self::Repair => "Huelle je s",
            Self::Transfer => "Volumen je s",
            Self::Hangar => "Hangarplaetze",
        }
    }

    /// Ob die Simulation das Modul schon auswertet.
    pub const fn has_effect(self) -> bool {
        matches!(self, Self::ShieldBooster)
    }

    /// Tarnung nur für S und M, Hangar erst ab L.
    pub const fn fits(self, size: ShipSize) -> bool {
        match self {
            Self::Cloak => matches!(size, ShipSize::Small | ShipSize::Medium),
            Self::Hangar => !matches!(size, ShipSize::Small | ShipSize::Medium),
            _ => true,
        }
    }

    /// Werte für S, M oder L; XL und XXL verwenden L.
    pub const fn values(self, size: ShipSize) -> UtilityValues {
        let row = match size {
            ShipSize::Small => 0,
            ShipSize::Medium => 1,
            _ => 2,
        };
        //           Energie  Reichweite  Dauer  Abklingen  Wirkung
        let table = match self {
            Self::Cloak => [
                values(20.0, 0.0, 20.0, 40.0, 0.0),
                values(32.0, 0.0, 15.0, 45.0, 0.0),
                values(0.0, 0.0, 0.0, 0.0, 0.0),
            ],
            Self::Jammer => [
                values(6.0, 500.0, 0.0, 0.0, 1.4),
                values(10.0, 650.0, 0.0, 0.0, 1.5),
                values(16.0, 800.0, 0.0, 0.0, 1.6),
            ],
            Self::Emp => [
                values(0.0, 200.0, 2.0, 30.0, 2.0),
                values(0.0, 300.0, 3.0, 35.0, 3.0),
                values(0.0, 400.0, 4.0, 40.0, 4.0),
            ],
            Self::ShieldBooster => [
                values(0.0, 0.0, 0.0, 0.0, SHIELD_BOOSTER_BONUS),
                values(0.0, 0.0, 0.0, 0.0, SHIELD_BOOSTER_BONUS),
                values(0.0, 0.0, 0.0, 0.0, SHIELD_BOOSTER_BONUS),
            ],
            Self::Mining => [
                values(8.0, 160.0, 0.0, 0.0, 2.0),
                values(16.0, 160.0, 0.0, 0.0, 4.0),
                values(32.0, 160.0, 0.0, 0.0, 8.0),
            ],
            Self::Repair => [
                values(12.0, 120.0, 0.0, 0.0, 30.0),
                values(24.0, 150.0, 0.0, 0.0, 60.0),
                values(48.0, 180.0, 0.0, 0.0, 120.0),
            ],
            Self::Transfer => [
                values(8.0, 150.0, 0.0, 0.0, 20.0),
                values(16.0, 350.0, 0.0, 0.0, 50.0),
                values(32.0, 600.0, 0.0, 0.0, 120.0),
            ],
            Self::Hangar => [
                values(0.0, 0.0, 0.0, 0.0, 0.0),
                values(0.0, 0.0, 0.0, 0.0, 0.0),
                values(64.0, 0.0, 0.0, 0.0, 4.0),
            ],
        };
        table[row]
    }
}

/// Reichweite des eingebauten Scanners.
pub const fn scanner_range(size: ShipSize) -> f32 {
    match size {
        ShipSize::Small => 1_200.0,
        ShipSize::Medium => 1_600.0,
        ShipSize::Large => 2_200.0,
        ShipSize::ExtraLarge => 2_800.0,
        ShipSize::Huge => 3_500.0,
    }
}

/// Werfer eines Schiffs: nach Größe, beim Amboss vier wie am Modell.
pub fn decoy_launchers(asset_id: &str, size: ShipSize) -> u32 {
    match size {
        _ if asset_id == "ship.concept.01.werft" => 4,
        ShipSize::Small | ShipSize::Medium => 2,
        _ => 4,
    }
}

/// Magazin: je Werfer ein Vorrat nach Größe.
pub fn decoy_capacity(asset_id: &str, size: ShipSize) -> u32 {
    let per_launcher = match size {
        ShipSize::Small => 12,
        ShipSize::Medium => 16,
        ShipSize::Large => 20,
        ShipSize::ExtraLarge => 24,
        ShipSize::Huge => 32,
    };
    decoy_launchers(asset_id, size) * per_launcher
}

/// Standardbelegung eines Schiffs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipFit {
    pub asset_id: &'static str,
    /// Ein Eintrag je U-Platz, der kein Hardpoint ist.
    pub free_slots: &'static [Option<Utility>],
    /// U-Plätze, die als Hardpoints mit Modulen geführt werden.
    pub hardpoint_slots: &'static [Utility],
}

impl ShipFit {
    pub const fn slot_count(&self) -> usize {
        self.free_slots.len() + self.hardpoint_slots.len()
    }
}

const fn fit(asset_id: &'static str, free_slots: &'static [Option<Utility>]) -> ShipFit {
    ShipFit {
        asset_id,
        free_slots,
        hardpoint_slots: &[],
    }
}

use Utility::{
    Cloak, Emp, Hangar, Jammer, Mining, Repair, ShieldBooster as Booster, Transfer as Trans,
};

/// Alle Schiffe in der Reihenfolge von [`SHIP_STATS`].
#[rustfmt::skip]
pub const SHIP_FITS: &[ShipFit] = &[
    fit("ship.m2.scout",                 &[None]),
    fit("ship.m2.standard",              &[None]),
    fit("ship.concept.14.allrounder",    &[Some(Mining), Some(Mining), Some(Repair)]),
    fit("ship.concept.19.kuestenspeer",  &[Some(Jammer)]),
    fit("ship.concept.15.dauerwache",    &[Some(Jammer), Some(Jammer), Some(Emp)]),
    fit("ship.concept.09.kurier",        &[Some(Cloak)]),
    fit("ship.concept.08.kontor",        &[Some(Trans), Some(Booster)]),
    fit("ship.m2.hauler",                &[Some(Trans), None]),
    fit("ship.concept.07.karawane",      &[Some(Trans), Some(Trans), Some(Trans), Some(Trans), Some(Jammer), Some(Jammer)]),
    fit("ship.concept.31.kleinschuerfer", &[Some(Mining)]),
    ShipFit {
        asset_id: "ship.concept.11.schuerfer",
        free_slots: &[],
        hardpoint_slots: &[Mining, Mining, Mining],
    },
    fit("ship.concept.05.pfeil",         &[Some(Jammer)]),
    fit("ship.concept.21.glaskanne",     &[Some(Cloak)]),
    fit("ship.concept.28.sturmgeleit",   &[Some(Jammer), Some(Emp)]),
    fit("ship.concept.25.kronentraeger", &[Some(Hangar), Some(Hangar), Some(Hangar), Some(Hangar), Some(Booster), Some(Booster), Some(Jammer), Some(Jammer)]),
    fit("ship.concept.01.werft",         &[Some(Repair), Some(Repair), Some(Trans), Some(Trans)]),
    fit("ship.concept.24.tanker",        &[Some(Trans), Some(Trans), Some(Trans), Some(Repair)]),
    fit("ship.concept.32.zubringer",     &[Some(Booster)]),
    fit("ship.concept.33.faehre",        &[Some(Booster)]),
    fit("ship.concept.34.liner",         &[Some(Booster), Some(Jammer)]),
    fit("ship.concept.35.rettung",       &[Some(Repair)]),
    fit("ship.concept.36.schlepper",     &[Some(Repair), Some(Trans)]),
    fit("ship.concept.37.patrouille",    &[Some(Jammer)]),
    // Der Gas-Scoop ist fest eingebaut (`crate::gas`), ihr U-Platz bleibt frei.
    fit("ship.concept.12.gassammler",    &[None]),
    fit("ship.concept.38.kleingassammler", &[None]),
    // Bauschiff wie der Amboss, zwei Plätze noch frei.
    fit("ship.concept.39.polier",        &[Some(Repair), Some(Repair), Some(Trans), Some(Trans), None, None]),
];

pub fn ship_fit(asset_id: &str) -> Option<&'static ShipFit> {
    SHIP_FITS.iter().find(|fit| fit.asset_id == asset_id)
}

/// Größe und Standardbelegung einer fliegbaren Klasse.
pub fn class_fit(class: ShipClassId) -> (ShipSize, &'static ShipFit) {
    SHIP_STATS
        .iter()
        .find(|stats| stats.class == Some(class))
        .and_then(|stats| Some((stats.size, ship_fit(stats.asset_id)?)))
        .expect("every flyable class has stats and a fit")
}

/// Veränderliche Ausrüstung eines Schiffs; wird mit dem Schiff gespeichert.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ShipEquipment {
    /// Belegung der U-Plätze, die keine Hardpoints sind.
    pub utility: Vec<Option<Utility>>,
    pub decoys: u32,
    pub decoy_cooldown: f32,
    /// Angefangener Täuschkörper der Nachfertigung, `0..1`.
    pub reload_progress: f32,
}

impl ShipEquipment {
    /// Standardbelegung mit vollem Magazin.
    pub fn standard(class: ShipClassId) -> Self {
        let (size, fit) = class_fit(class);
        Self {
            utility: fit.free_slots.to_vec(),
            decoys: decoy_capacity(fit.asset_id, size),
            decoy_cooldown: 0.0,
            reload_progress: 0.0,
        }
    }

    pub fn count(&self, utility: Utility) -> usize {
        self.utility
            .iter()
            .filter(|slot| **slot == Some(utility))
            .count()
    }

    /// Ob die Werte zur Klasse passen, etwa nach dem Laden.
    pub fn is_valid_for(&self, class: ShipClassId) -> bool {
        let (size, fit) = class_fit(class);
        self.utility.len() == fit.free_slots.len()
            && self
                .utility
                .iter()
                .flatten()
                .all(|utility| utility.fits(size))
            && self.decoys <= decoy_capacity(fit.asset_id, size)
            && self.decoy_cooldown.is_finite()
            && self.decoy_cooldown >= 0.0
            && self.reload_progress.is_finite()
            && (0.0..1.0).contains(&self.reload_progress)
    }
}

/// Ausrüstung setzen und ihre Wirkung anwenden.
pub fn equip(world: &mut World, ship: Entity, equipment: ShipEquipment) {
    world.entity_mut(ship).insert(equipment);
    apply_shield_boosters(world, ship);
}

fn apply_shield_boosters(world: &mut World, ship: Entity) {
    let (Some(state), Some(equipment)) = (
        world.get::<ShipState>(ship),
        world.get::<ShipEquipment>(ship),
    ) else {
        return;
    };
    let bonus = SHIELD_BOOSTER_BONUS * equipment.count(Utility::ShieldBooster) as f32;
    let max = state.class.shield.max_shield * (1.0 + bonus);
    if let Some(mut shield) = world.get_mut::<ShieldState>(ship) {
        shield.max = max;
        shield.current = shield.current.min(max);
    }
}

fn is_docked(world: &World, ship: Entity) -> bool {
    world.get::<DockedTo>(ship).is_some()
        || world
            .get::<Docks>(ship)
            .is_some_and(|docks| docks.sites.iter().any(|s| s.phase == DockPhase::Docked))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FitError {
    NotAPlayerShip,
    NotDocked,
    NoSuchSlot,
    WrongSize,
}

/// Einen U-Platz belegen oder leeren; nur angedockt und nur am eigenen Schiff.
pub fn fit_utility(
    world: &mut World,
    ship: Entity,
    slot: usize,
    utility: Option<Utility>,
) -> Result<(), FitError> {
    if world.get::<PlayerShip>(ship).is_none() {
        return Err(FitError::NotAPlayerShip);
    }
    let Some(class) = world.get::<ShipState>(ship).map(|state| state.class.id) else {
        return Err(FitError::NotAPlayerShip);
    };
    if !is_docked(world, ship) {
        return Err(FitError::NotDocked);
    }
    let (size, _) = class_fit(class);
    if utility.is_some_and(|utility| !utility.fits(size)) {
        return Err(FitError::WrongSize);
    }
    let Some(mut equipment) = world.get_mut::<ShipEquipment>(ship) else {
        return Err(FitError::NoSuchSlot);
    };
    let Some(entry) = equipment.utility.get_mut(slot) else {
        return Err(FitError::NoSuchSlot);
    };
    *entry = utility;
    apply_shield_boosters(world, ship);
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecoyError {
    NoLauncher,
    Empty,
    Reloading,
}

/// Eine Salve werfen; liefert die Zahl der Täuschkörper.
pub fn launch_decoys(world: &mut World, ship: Entity) -> Result<u32, DecoyError> {
    if world.get::<EscapePodEjected>(ship).is_some() {
        return Err(DecoyError::NoLauncher);
    }
    let Some(class) = world.get::<ShipState>(ship).map(|state| state.class.id) else {
        return Err(DecoyError::NoLauncher);
    };
    let (size, fit) = class_fit(class);
    let Some(mut equipment) = world.get_mut::<ShipEquipment>(ship) else {
        return Err(DecoyError::NoLauncher);
    };
    if equipment.decoys == 0 {
        return Err(DecoyError::Empty);
    }
    if equipment.decoy_cooldown > 0.0 {
        return Err(DecoyError::Reloading);
    }
    let salvo = equipment
        .decoys
        .min(decoy_launchers(fit.asset_id, size) * DECOYS_PER_LAUNCHER);
    equipment.decoys -= salvo;
    equipment.decoy_cooldown = DECOY_SALVO_COOLDOWN_SECONDS;
    crate::projectiles::spawn_decoys(world, ship, salvo);
    Ok(salvo)
}

/// Abklingzeit und Nachfertigung eines Schiffs.  Angedockt entstehen
/// Täuschkörper aus Alloy und Erz: aus dem Lager der Station, sonst aus dem
/// eigenen Frachtraum.
pub(crate) fn advance_equipment(world: &mut World, ship: Entity, dt: f32) {
    let Some(class) = world.get::<ShipState>(ship).map(|state| state.class.id) else {
        return;
    };
    let docked = is_docked(world, ship);
    let Some(equipment) = world.get::<ShipEquipment>(ship) else {
        return;
    };
    let (size, fit) = class_fit(class);
    let capacity = decoy_capacity(fit.asset_id, size);
    let mut decoys = equipment.decoys;
    let cooldown = (equipment.decoy_cooldown - dt).max(0.0);
    let mut progress = equipment.reload_progress;

    if docked && decoys < capacity {
        progress += DECOYS_PER_SECOND * dt;
        if progress >= 1.0 {
            if take_materials(world, ship, DECOY_ALLOY_COST, DECOY_ORE_COST) {
                decoys += 1;
                progress -= 1.0;
            } else {
                progress = 0.0;
            }
        }
    }
    if !docked || decoys >= capacity {
        progress = 0.0;
    }
    if let Some(mut equipment) = world.get_mut::<ShipEquipment>(ship) {
        // Unveränderte Werte sollen die Änderungserkennung nicht auslösen.
        if (decoys, cooldown, progress)
            != (
                equipment.decoys,
                equipment.decoy_cooldown,
                equipment.reload_progress,
            )
        {
            equipment.decoys = decoys;
            equipment.decoy_cooldown = cooldown;
            equipment.reload_progress = progress.clamp(0.0, 0.999);
        }
    }
}

/// Nachfertigung der Waffenmunition: angedockt füllt jede Fassung mit
/// Munitionswaffe ihr Magazin paketweise aus Alloy und Erz, mit demselben
/// Lagerzugriff wie die Täuschkörper.  Der Fortschritt zählt in Schuss und
/// verfällt beim Abdocken.
pub(crate) fn advance_ammo_fabrication(world: &mut World, ship: Entity, dt: f32) {
    let docked = is_docked(world, ship);
    let Some(inventory) = world.get::<ModuleInventory>(ship) else {
        return;
    };
    let mounts = inventory
        .hardpoints
        .iter()
        .enumerate()
        .filter_map(|(index, hardpoint)| {
            let weapon = hardpoint
                .module_instance_id
                .and_then(|id| inventory.module(id))
                .and_then(|module| module.definition.weapon)?;
            let ammo = weapon.ammo?;
            Some((
                index,
                ammo,
                weapon.ammo_capacity,
                hardpoint.ammo,
                hardpoint.reload_progress,
            ))
        })
        .collect::<Vec<_>>();
    for (index, ammo, capacity, mut rounds, before) in mounts {
        let mut progress = before;
        if docked && rounds < capacity {
            let batch = ammo.pack_size.min(capacity - rounds);
            progress += ammo.rounds_per_second * dt;
            if progress + 1e-4 >= batch as f32 {
                let packs = batch as f32 / ammo.pack_size as f32;
                if take_materials(
                    world,
                    ship,
                    ammo.alloy_per_pack * packs,
                    ammo.ore_per_pack * packs,
                ) {
                    rounds += batch;
                    progress = (progress - batch as f32).max(0.0);
                } else {
                    progress = 0.0;
                }
            }
        }
        if !docked || rounds >= capacity {
            progress = 0.0;
        }
        if let Some(mut inventory) = world.get_mut::<ModuleInventory>(ship) {
            // Unchanged values must not trigger change detection.
            let hardpoint = &inventory.hardpoints[index];
            if (rounds, progress) != (hardpoint.ammo, hardpoint.reload_progress) {
                let hardpoint = &mut inventory.hardpoints[index];
                hardpoint.ammo = rounds;
                hardpoint.reload_progress = progress;
            }
        }
    }
}

/// Material für eine Fertigung abbuchen: aus dem Lager der Station, sonst aus
/// dem eigenen Frachtraum.
fn take_materials(world: &mut World, ship: Entity, alloy_cost: f32, ore_cost: f32) -> bool {
    let take = |hold: &mut CargoHold| {
        // Toleranz für die Rundung vieler Zehntel.
        let enough = hold.quantity(&ALLOY_CARGO) >= alloy_cost - 1e-4
            && hold.quantity(&ORE_CARGO) >= ore_cost - 1e-4;
        if !enough {
            return false;
        }
        let alloy = alloy_cost.min(hold.quantity(&ALLOY_CARGO));
        let ore = ore_cost.min(hold.quantity(&ORE_CARGO));
        hold.remove(&ALLOY_CARGO, alloy).is_ok() && hold.remove(&ORE_CARGO, ore).is_ok()
    };
    if let Some(station) = world.get::<DockedTo>(ship).map(|docked| docked.station)
        && let Some(mut inventory) = world.get_mut::<StationInventory>(station)
        && take(&mut inventory.cargo)
    {
        return true;
    }
    world
        .get_mut::<CargoHold>(ship)
        .is_some_and(|mut hold| take(&mut hold))
}
