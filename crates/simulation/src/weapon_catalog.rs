//! Every weapon of `docs/universal-loadouts.md` §4 in every variant and size,
//! with the module that carries it.
//!
//! One [`Row`] is one variant of one family with its values in S, M and L; the
//! definitions are expanded from the rows at compile time.  The four weapons
//! that existed before the catalog (`fixed_pulse`, `turret_pulse`,
//! `turret_pulse_m`, `turret_pulse_l`) keep their IDs and stay in
//! [`crate::definitions`]; their rows have no entry at those sizes.
//!
//! IDs are `weapon.<group>.<variant>.<s|m|l>` and `module.<…>` alike.

use crate::definitions::{ALL_WEAPON_MOUNTS, BASE_MODULE_DEFINITIONS};
use crate::definitions::{
    ActivationRules, DEFENSE_MODULE, EnergyPriority, FIXED_PULSE_WEAPON, FIXED_WEAPON_MOUNTS,
    ModuleDefinition, ModuleSize, ModuleType, TURRET_MOUNTS, TURRET_PULSE_L_WEAPON,
    TURRET_PULSE_M_WEAPON, TURRET_PULSE_WEAPON, WeaponDefinition,
};
use crate::reactor::{REACTOR_MODULE_COUNT, REACTOR_MODULES};
use crate::weapons::*;

/// Values of one size.
#[derive(Debug, Clone, Copy)]
struct Values {
    charge: f32,
    cooldown: f32,
    /// Magazine; `0` for weapons without ammunition.
    ammo: u32,
    damage: f32,
    energy: f32,
    range: f32,
    projectiles: u8,
    blast: f32,
    mining: f32,
}

const fn v(charge: f32, cooldown: f32, ammo: u32, damage: f32, energy: f32, range: f32) -> Values {
    Values {
        charge,
        cooldown,
        ammo,
        damage,
        energy,
        range,
        projectiles: 1,
        blast: 0.0,
        mining: 0.0,
    }
}

impl Values {
    /// Rockets per salvo or pulses per burst.
    const fn n(mut self, projectiles: u8) -> Self {
        self.projectiles = projectiles;
        self
    }

    const fn blast(mut self, radius: f32) -> Self {
        self.blast = radius;
        self
    }

    /// Mined units per second.
    const fn mine(mut self, rate: f32) -> Self {
        self.mining = rate;
        self
    }
}

/// What all sizes and variants of one mount group share.
#[derive(Debug, Clone, Copy)]
struct Group {
    family: WeaponFamily,
    rotating: bool,
    module_type: ModuleType,
    /// Module mass and hull points in S, M, L.
    housing: [(f32, f32); 3],
    /// Continuous demand in energy units per second in S, M, L.
    idle: [f32; 3],
}

const NO_IDLE: [f32; 3] = [0.0; 3];

const fn group(
    family: WeaponFamily,
    rotating: bool,
    module_type: ModuleType,
    housing: [(f32, f32); 3],
    idle: [f32; 3],
) -> Group {
    Group {
        family,
        rotating,
        module_type,
        housing,
        idle,
    }
}

use ModuleType::{Defense, Weapon};
use WeaponFamily as F;
use WeaponVariant as V;

#[rustfmt::skip]
mod groups {
    use super::*;

    pub const PULSE: Group = group(F::PulseLaser, false, Weapon, [(50.0, 25.0), (90.0, 45.0), (160.0, 80.0)], NO_IDLE);
    pub const PULSE_TURRET: Group = group(F::PulseLaser, true, Weapon, [(70.0, 35.0), (120.0, 60.0), (200.0, 100.0)], NO_IDLE);
    pub const HEAVY: Group = group(F::HeavyLaser, false, Weapon, [(70.0, 30.0), (140.0, 60.0), (240.0, 100.0)], NO_IDLE);
    pub const CANNON: Group = group(F::Autocannon, false, Weapon, [(50.0, 25.0), (100.0, 50.0), (170.0, 85.0)], NO_IDLE);
    pub const CANNON_TURRET: Group = group(F::Autocannon, true, Weapon, [(80.0, 40.0), (130.0, 65.0), (220.0, 110.0)], NO_IDLE);
    pub const RAIL: Group = group(F::Railgun, false, Weapon, [(100.0, 45.0), (180.0, 80.0), (320.0, 140.0)], NO_IDLE);
    pub const SWARM: Group = group(F::SwarmMissile, true, Weapon, [(45.0, 20.0), (90.0, 40.0), (160.0, 70.0)], NO_IDLE);
    pub const GUIDED: Group = group(F::GuidedMissile, true, Weapon, [(45.0, 20.0), (90.0, 40.0), (160.0, 70.0)], NO_IDLE);
    pub const TORPEDO_TUBE: Group = group(F::Torpedo, true, Weapon, [(0.0, 0.0), (0.0, 0.0), (200.0, 90.0)], NO_IDLE);
    pub const MINES: Group = group(F::MineLayer, true, Weapon, [(60.0, 30.0), (110.0, 50.0), (180.0, 80.0)], NO_IDLE);
    pub const POINT: Group = group(F::PointDefense, true, Defense, [(40.0, 20.0), (80.0, 40.0), (150.0, 75.0)], [2.0, 4.0, 8.0]);
    pub const DEFENSE: Group = group(F::DefensePulse, true, Defense, [(70.0, 35.0), (110.0, 50.0), (180.0, 80.0)], [8.0, 16.0, 24.0]);
    pub const MINING: Group = group(F::MiningBeam, false, Weapon, [(35.0, 15.0), (70.0, 30.0), (140.0, 60.0)], [4.0, 8.0, 16.0]);
    pub const MINING_TURRET: Group = group(F::MiningBeam, true, Weapon, [(55.0, 25.0), (90.0, 40.0), (160.0, 70.0)], [4.0, 8.0, 16.0]);
}
use groups::*;

#[derive(Debug, Clone, Copy)]
struct Ids {
    weapon: [&'static str; 3],
    module: [&'static str; 3],
}

macro_rules! ids {
    ($group:literal, $variant:literal) => {
        Ids {
            weapon: [
                concat!("weapon.", $group, ".", $variant, ".s"),
                concat!("weapon.", $group, ".", $variant, ".m"),
                concat!("weapon.", $group, ".", $variant, ".l"),
            ],
            module: [
                concat!("module.", $group, ".", $variant, ".s"),
                concat!("module.", $group, ".", $variant, ".m"),
                concat!("module.", $group, ".", $variant, ".l"),
            ],
        }
    };
}

#[derive(Debug, Clone, Copy)]
struct Row {
    ids: Ids,
    group: Group,
    variant: WeaponVariant,
    damage_type: Option<DamageType>,
    modifiers: DamageModifiers,
    delivery: Delivery,
    effect: Option<WeaponEffect>,
    ammo: Option<&'static AmmoDefinition>,
    sizes: [Option<Values>; 3],
}

const fn row(
    ids: Ids,
    group: Group,
    variant: WeaponVariant,
    damage_type: DamageType,
    sizes: [Option<Values>; 3],
) -> Row {
    Row {
        ids,
        group,
        variant,
        damage_type: Some(damage_type),
        modifiers: DamageModifiers::NEUTRAL,
        delivery: Delivery::Instant,
        effect: None,
        ammo: None,
        sizes,
    }
}

impl Row {
    const fn delivery(mut self, delivery: Delivery) -> Self {
        self.delivery = delivery;
        self
    }

    const fn effect(mut self, effect: WeaponEffect) -> Self {
        self.effect = Some(effect);
        self
    }

    const fn ammo(mut self, ammo: &'static AmmoDefinition) -> Self {
        self.ammo = Some(ammo);
        self
    }

    const fn shield(mut self, factor: f32) -> Self {
        self.modifiers.shield = factor;
        self
    }

    const fn hull(mut self, factor: f32) -> Self {
        self.modifiers.hull = factor;
        self
    }

    const fn targets(mut self, ship: f32, station: f32) -> Self {
        self.modifiers.ship = ship;
        self.modifiers.station = station;
        self
    }

    /// Mining beams have no damage type (§4.4): their damage counts as it is.
    const fn untyped(mut self) -> Self {
        self.damage_type = None;
        self
    }
}

const fn all(s: Values, m: Values, l: Values) -> [Option<Values>; 3] {
    [Some(s), Some(m), Some(l)]
}

const fn small_medium(s: Values, m: Values) -> [Option<Values>; 3] {
    [Some(s), Some(m), None]
}

const fn large(l: Values) -> [Option<Values>; 3] {
    [None, None, Some(l)]
}

use DamageType::{Energy, Explosive, Kinetic};

const RAIL_FLIGHT: Delivery = Delivery::Projectile { speed: 2500.0 };
const SWARM_FLIGHT: Delivery = Delivery::Homing {
    speed: 550.0,
    turn_rate: 3.0,
};
const HUNTER_FLIGHT: Delivery = Delivery::Homing {
    speed: 550.0,
    turn_rate: 5.0,
};
const MISSILE_FLIGHT: Delivery = Delivery::Homing {
    speed: 500.0,
    turn_rate: 2.0,
};
const TRACKER_FLIGHT: Delivery = Delivery::Homing {
    speed: 500.0,
    turn_rate: 3.5,
};
const TORPEDO_FLIGHT: Delivery = Delivery::Homing {
    speed: 250.0,
    turn_rate: 0.8,
};
const LIGHT_TORPEDO_FLIGHT: Delivery = Delivery::Homing {
    speed: 375.0,
    turn_rate: 1.4,
};

// Columns of `v`: charge s, cooldown s, magazine, damage, energy, range.
#[rustfmt::skip]
const ROWS: &[Row] = &[
    // Pulse laser, fixed.  The S base form is `fixed_pulse`.
    row(ids!("pulse_laser", "base"), PULSE, V::Base, Energy, [
        None,
        Some(v(0.90, 0.40, 0, 24.0, 16.0, 650.0).n(3)),
        Some(v(1.10, 0.50, 0, 40.0, 28.0, 800.0).n(3)),
    ]),
    row(ids!("pulse_laser", "rapid"), PULSE, V::RapidFire, Energy, all(
        v(0.45, 0.35, 0,  7.0,  5.0, 500.0).n(5),
        v(0.54, 0.40, 0, 13.0, 10.0, 650.0).n(5),
        v(0.66, 0.50, 0, 22.0, 17.0, 800.0).n(5),
    )),
    row(ids!("pulse_laser", "breaker"), PULSE, V::Breaker, Energy, all(
        v(1.05, 0.35, 0, 15.0, 12.0, 500.0).n(2),
        v(1.26, 0.40, 0, 30.0, 24.0, 650.0).n(2),
        v(1.54, 0.50, 0, 50.0, 42.0, 800.0).n(2),
    )).shield(1.25),
    row(ids!("pulse_laser", "long"), PULSE, V::LongRange, Energy, all(
        v(0.90, 0.35, 0, 11.0,  9.0,  700.0).n(3),
        v(1.08, 0.40, 0, 22.0, 18.0,  910.0).n(3),
        v(1.32, 0.50, 0, 36.0, 31.0, 1120.0).n(3),
    )),
    // Pulse laser, turret.  The base forms are `turret_pulse`, `_m`, `_l`.
    row(ids!("pulse_turret", "rapid"), PULSE_TURRET, V::RapidFire, Energy, all(
        v(0.66, 0.55, 0, 10.0,  7.0, 500.0).n(5),
        v(0.75, 0.60, 0, 18.0, 13.0, 650.0).n(5),
        v(0.87, 0.70, 0, 29.0, 22.0, 800.0).n(5),
    )),
    row(ids!("pulse_turret", "breaker"), PULSE_TURRET, V::Breaker, Energy, all(
        v(1.54, 0.55, 0, 23.0, 18.0, 500.0).n(2),
        v(1.75, 0.60, 0, 40.0, 33.0, 650.0).n(2),
        v(2.03, 0.70, 0, 65.0, 54.0, 800.0).n(2),
    )).shield(1.25),
    row(ids!("pulse_turret", "long"), PULSE_TURRET, V::LongRange, Energy, all(
        v(1.32, 0.55, 0, 16.0, 13.0,  700.0).n(3),
        v(1.50, 0.60, 0, 29.0, 24.0,  910.0).n(3),
        v(1.74, 0.70, 0, 47.0, 40.0, 1120.0).n(3),
    )),
    // Heavy laser.
    row(ids!("heavy_laser", "base"), HEAVY, V::Base, Energy, all(
        v(1.50, 0.90, 0,  35.0, 28.0,  700.0),
        v(2.00, 1.20, 0,  70.0, 55.0,  900.0),
        v(2.80, 1.60, 0, 120.0, 90.0, 1100.0),
    )),
    row(ids!("heavy_laser", "lance"), HEAVY, V::Lance, Energy, all(
        v(1.50, 0.90, 0,  30.0, 28.0, 1050.0),
        v(2.00, 1.20, 0,  60.0, 55.0, 1350.0),
        v(2.80, 1.60, 0, 102.0, 90.0, 1650.0),
    )),
    row(ids!("heavy_laser", "cutter"), HEAVY, V::Cutter, Energy, all(
        v(1.50, 0.90, 0,  42.0, 28.0, 420.0),
        v(2.00, 1.20, 0,  84.0, 55.0, 540.0),
        v(2.80, 1.60, 0, 144.0, 90.0, 660.0),
    )).effect(WeaponEffect::SustainedBeam { seconds: 1.5 }),
    row(ids!("heavy_laser", "overload"), HEAVY, V::Overloader, Energy, all(
        v(1.95, 0.90, 0,  56.0,  42.0,  700.0),
        v(2.60, 1.20, 0, 112.0,  83.0,  900.0),
        v(3.64, 1.60, 0, 192.0, 135.0, 1100.0),
    )).effect(WeaponEffect::OwnShieldDown { seconds: 3.0 }),
    // Autocannon, fixed.
    row(ids!("autocannon", "base"), CANNON, V::Base, Kinetic, all(
        v(0.0, 0.15, 400,  3.0, 0.0, 350.0),
        v(0.0, 0.20, 300,  6.0, 0.0, 450.0),
        v(0.0, 0.30, 200, 11.0, 0.0, 550.0),
    )).ammo(&CANNON_AMMO),
    row(ids!("autocannon", "storm"), CANNON, V::Storm, Kinetic, all(
        v(0.0, 0.09, 400, 2.0, 0.0, 350.0),
        v(0.0, 0.12, 300, 4.0, 0.0, 450.0),
        v(0.0, 0.18, 200, 8.0, 0.0, 550.0),
    )).ammo(&CANNON_AMMO).effect(WeaponEffect::Scatter),
    row(ids!("autocannon", "precision"), CANNON, V::Precision, Kinetic, all(
        v(0.0, 0.27, 400,  5.0, 0.0, 455.0),
        v(0.0, 0.36, 300, 10.0, 0.0, 585.0),
        v(0.0, 0.54, 200, 18.0, 0.0, 715.0),
    )).ammo(&CANNON_AMMO),
    row(ids!("autocannon", "ap"), CANNON, V::ArmorPiercing, Kinetic, all(
        v(0.0, 0.15, 200,  3.0, 0.0, 350.0),
        v(0.0, 0.20, 150,  6.0, 0.0, 450.0),
        v(0.0, 0.30, 100, 11.0, 0.0, 550.0),
    )).ammo(&AP_AMMO).hull(1.4),
    // Autocannon, turret: 30 % less damage.
    row(ids!("autocannon_turret", "base"), CANNON_TURRET, V::Base, Kinetic, all(
        v(0.0, 0.15, 400, 2.1, 0.0, 350.0),
        v(0.0, 0.20, 300, 4.2, 0.0, 450.0),
        v(0.0, 0.30, 200, 7.7, 0.0, 550.0),
    )).ammo(&CANNON_AMMO),
    row(ids!("autocannon_turret", "storm"), CANNON_TURRET, V::Storm, Kinetic, all(
        v(0.0, 0.09, 400, 1.4, 0.0, 350.0),
        v(0.0, 0.12, 300, 2.8, 0.0, 450.0),
        v(0.0, 0.18, 200, 5.6, 0.0, 550.0),
    )).ammo(&CANNON_AMMO).effect(WeaponEffect::Scatter),
    row(ids!("autocannon_turret", "precision"), CANNON_TURRET, V::Precision, Kinetic, all(
        v(0.0, 0.27, 400,  3.5, 0.0, 455.0),
        v(0.0, 0.36, 300,  7.0, 0.0, 585.0),
        v(0.0, 0.54, 200, 12.6, 0.0, 715.0),
    )).ammo(&CANNON_AMMO),
    row(ids!("autocannon_turret", "ap"), CANNON_TURRET, V::ArmorPiercing, Kinetic, all(
        v(0.0, 0.15, 200, 2.1, 0.0, 350.0),
        v(0.0, 0.20, 150, 4.2, 0.0, 450.0),
        v(0.0, 0.30, 100, 7.7, 0.0, 550.0),
    )).ammo(&AP_AMMO).hull(1.4),
    // Railgun.
    row(ids!("railgun", "base"), RAIL, V::Base, Kinetic, all(
        v(1.80, 1.40, 40,  55.0, 20.0, 1000.0),
        v(2.40, 1.90, 24, 100.0, 36.0, 1300.0),
        v(3.20, 2.60, 12, 180.0, 60.0, 1600.0),
    )).ammo(&RAIL_SLUG).delivery(RAIL_FLIGHT),
    row(ids!("railgun", "heavy"), RAIL, V::HeavyShot, Kinetic, all(
        v(2.16, 1.40, 40,  69.0, 24.0, 1000.0),
        v(2.88, 1.90, 24, 125.0, 43.0, 1300.0),
        v(3.84, 2.60, 12, 225.0, 72.0, 1600.0),
    )).ammo(&RAIL_HEAVY).delivery(RAIL_FLIGHT),
    row(ids!("railgun", "penetrator"), RAIL, V::Penetrator, Kinetic, all(
        v(1.80, 1.40, 40,  47.0, 20.0, 1000.0),
        v(2.40, 1.90, 24,  85.0, 36.0, 1300.0),
        v(3.20, 2.60, 12, 153.0, 60.0, 1600.0),
    )).ammo(&RAIL_PENETRATOR).delivery(RAIL_FLIGHT)
        .effect(WeaponEffect::Pierce { damage_fraction: 0.5 }),
    row(ids!("railgun", "fastload"), RAIL, V::FastLoader, Kinetic, all(
        v(1.26, 0.98, 50,  36.0, 14.0,  700.0),
        v(1.68, 1.33, 30,  65.0, 25.0,  910.0),
        v(2.24, 1.82, 15, 117.0, 42.0, 1120.0),
    )).ammo(&RAIL_SLUG).delivery(RAIL_FLIGHT),
    // Swarm missiles, S and M.  One round is one salvo.
    row(ids!("swarm", "base"), SWARM, V::Base, Explosive, small_medium(
        v(1.20, 1.60, 10, 36.0, 14.0, 600.0).n(6),
        v(1.60, 2.00,  8, 64.0, 26.0, 800.0).n(8),
    )).ammo(&SWARM_PACK).delivery(SWARM_FLIGHT),
    row(ids!("swarm", "hunter"), SWARM, V::Hunter, Explosive, small_medium(
        v(1.20, 1.60, 10, 29.0, 14.0, 600.0).n(6),
        v(1.60, 2.00,  8, 51.0, 26.0, 800.0).n(8),
    )).ammo(&SWARM_HUNTER).delivery(HUNTER_FLIGHT),
    row(ids!("swarm", "area"), SWARM, V::Area, Explosive, small_medium(
        v(1.20, 1.60, 10, 25.0, 14.0, 600.0).n(6).blast(60.0),
        v(1.60, 2.00,  8, 45.0, 26.0, 800.0).n(8).blast(90.0),
    )).ammo(&SWARM_AREA).delivery(SWARM_FLIGHT),
    row(ids!("swarm", "dense"), SWARM, V::Dense, Explosive, small_medium(
        v(1.50, 2.00, 8, 45.0, 18.0, 600.0).n(9),
        v(2.00, 2.50, 6, 80.0, 34.0, 800.0).n(12),
    )).ammo(&SWARM_DENSE).delivery(SWARM_FLIGHT).effect(WeaponEffect::HardToIntercept),
    // Guided missiles.
    row(ids!("missile", "base"), GUIDED, V::Base, Explosive, all(
        v(1.40, 1.80, 12, 30.0, 18.0,  900.0),
        v(1.80, 2.20,  8, 55.0, 32.0, 1200.0),
        v(2.40, 2.80,  6, 90.0, 52.0, 1500.0),
    )).ammo(&MISSILE).delivery(MISSILE_FLIGHT),
    row(ids!("missile", "tracker"), GUIDED, V::Tracker, Explosive, all(
        v(1.40, 1.80, 12, 26.0, 18.0,  900.0),
        v(1.80, 2.20,  8, 47.0, 32.0, 1200.0),
        v(2.40, 2.80,  6, 77.0, 52.0, 1500.0),
    )).ammo(&MISSILE_CHASER).delivery(TRACKER_FLIGHT),
    row(ids!("missile", "breaker"), GUIDED, V::ShieldBreaker, Explosive, all(
        v(1.40, 1.80, 12, 30.0, 18.0,  900.0),
        v(1.80, 2.20,  8, 55.0, 32.0, 1200.0),
        v(2.40, 2.80,  6, 90.0, 52.0, 1500.0),
    )).ammo(&MISSILE_BREAKER).delivery(MISSILE_FLIGHT).shield(1.5).hull(0.5),
    row(ids!("missile", "hardened"), GUIDED, V::Hardened, Explosive, all(
        v(1.40, 1.80, 9, 30.0, 18.0,  900.0),
        v(1.80, 2.20, 6, 55.0, 32.0, 1200.0),
        v(2.40, 2.80, 5, 90.0, 52.0, 1500.0),
    )).ammo(&MISSILE_HARDENED).delivery(MISSILE_FLIGHT)
        .effect(WeaponEffect::IgnoresEverySecondDecoy),
    // Torpedoes, L only.
    row(ids!("torpedo", "base"), TORPEDO_TUBE, V::Base, Explosive,
        large(v(4.0, 6.0, 3, 260.0, 80.0, 2000.0))
    ).ammo(&TORPEDO).delivery(TORPEDO_FLIGHT),
    row(ids!("torpedo", "siege"), TORPEDO_TUBE, V::Siege, Explosive,
        large(v(4.0, 6.0, 3, 260.0, 80.0, 2000.0))
    ).ammo(&TORPEDO_SIEGE).delivery(TORPEDO_FLIGHT).targets(0.7, 1.5),
    row(ids!("torpedo", "emp"), TORPEDO_TUBE, V::Emp, Explosive,
        large(v(4.0, 6.0, 3, 52.0, 80.0, 2000.0))
    ).ammo(&TORPEDO_EMP).delivery(TORPEDO_FLIGHT).effect(WeaponEffect::Emp { seconds: 5.0 }),
    row(ids!("torpedo", "light"), TORPEDO_TUBE, V::Light, Explosive,
        large(v(2.8, 4.2, 5, 156.0, 56.0, 2000.0))
    ).ammo(&TORPEDO_LIGHT).delivery(LIGHT_TORPEDO_FLIGHT),
    // Mine layers; the range is the trigger radius.
    row(ids!("mine", "base"), MINES, V::Base, Explosive, all(
        v(1.0, 2.0, 10,  40.0, 10.0, 30.0),
        v(1.2, 2.5,  8,  70.0, 18.0, 50.0),
        v(1.6, 3.0,  6, 120.0, 30.0, 80.0),
    )).ammo(&MINE_CONTACT).delivery(Delivery::Mine),
    row(ids!("mine", "proximity"), MINES, V::Proximity, Explosive, all(
        v(1.0, 2.0, 10, 28.0, 10.0,  60.0).blast(60.0),
        v(1.2, 2.5,  8, 49.0, 18.0, 100.0).blast(100.0),
        v(1.6, 3.0,  6, 84.0, 30.0, 160.0).blast(160.0),
    )).ammo(&MINE_PROXIMITY).delivery(Delivery::Mine),
    row(ids!("mine", "lure"), MINES, V::Lure, Explosive, all(
        v(1.0, 2.0, 5,  40.0, 10.0, 30.0),
        v(1.2, 2.5, 4,  70.0, 18.0, 50.0),
        v(1.6, 3.0, 3, 120.0, 30.0, 80.0),
    )).ammo(&MINE_LURE).delivery(Delivery::Mine).effect(WeaponEffect::DisguisedAsCargo),
    row(ids!("mine", "sticky"), MINES, V::Sticky, Explosive, all(
        v(1.0, 2.0, 10, 24.0, 10.0, 30.0),
        v(1.2, 2.5,  8, 42.0, 18.0, 50.0),
        v(1.6, 3.0,  6, 72.0, 30.0, 80.0),
    )).ammo(&MINE_STICKY).delivery(Delivery::Mine)
        .effect(WeaponEffect::Slow { speed_factor: 0.5, seconds: 5.0 }),
    // Point defense.
    row(ids!("point_defense", "base"), POINT, V::Base, Kinetic, all(
        v(0.35, 0.20, 160,  7.0, 3.0, 150.0),
        v(0.50, 0.28, 120,  10.0, 5.0, 200.0),
        v(0.70, 0.38,  90, 14.0, 8.0, 300.0),
    )).ammo(&PD_AMMO),
    row(ids!("point_defense", "laser"), POINT, V::Laser, Energy, all(
        v(0.49, 0.20, 0,  7.0, 3.0, 150.0),
        v(0.70, 0.28, 0,  10.0, 5.0, 200.0),
        v(0.98, 0.38, 0, 14.0, 8.0, 300.0),
    )),
    row(ids!("point_defense", "flak"), POINT, V::Flak, Kinetic, all(
        v(0.70, 0.20, 160,  11.0,  5.0, 150.0).blast(20.0),
        v(1.00, 0.28, 120, 16.0,  8.0, 200.0).blast(30.0),
        v(1.40, 0.38,  90, 22.0, 12.0, 300.0).blast(45.0),
    )).ammo(&FLAK_AMMO),
    row(ids!("point_defense", "close"), POINT, V::CloseGuard, Kinetic, all(
        v(0.21, 0.20, 160,  7.0, 2.0,  75.0),
        v(0.30, 0.28, 120,  10.0, 4.0, 100.0),
        v(0.42, 0.38,  90, 14.0, 6.0, 150.0),
    )).ammo(&PD_AMMO),
    // Defense pulse.
    row(ids!("defense_pulse", "base"), DEFENSE, V::Base, Energy, all(
        v(1.10, 0.55, 0, 18.0, 12.0, 500.0),
        v(1.10, 0.55, 0, 18.0, 12.0, 650.0),
        v(1.40, 0.70, 0, 32.0, 20.0, 800.0),
    )),
    row(ids!("defense_pulse", "sentry"), DEFENSE, V::Sentry, Energy, all(
        v(0.77, 0.55, 0, 13.0,  8.0, 500.0),
        v(0.77, 0.55, 0, 13.0,  8.0, 650.0),
        v(0.98, 0.70, 0, 22.0, 14.0, 800.0),
    )),
    row(ids!("defense_pulse", "bulwark"), DEFENSE, V::Bulwark, Energy, all(
        v(1.54, 0.55, 0, 27.0, 19.0, 500.0),
        v(1.54, 0.55, 0, 27.0, 19.0, 650.0),
        v(1.96, 0.70, 0, 48.0, 32.0, 800.0),
    )),
    row(ids!("defense_pulse", "stunner"), DEFENSE, V::Stunner, Energy, all(
        v(1.10, 0.55, 0,  7.0, 12.0, 500.0),
        v(1.10, 0.55, 0,  7.0, 12.0, 650.0),
        v(1.40, 0.70, 0, 13.0, 20.0, 800.0),
    )).effect(WeaponEffect::DisableDrive { seconds: 3.0 }),
    // Mining beams, fixed.
    row(ids!("mining_beam", "base"), MINING, V::Base, Energy, all(
        v(0.80, 0.40, 0,  6.0,  6.0, 160.0).mine(2.0),
        v(1.00, 0.50, 0, 12.0, 12.0, 220.0).mine(4.0),
        v(1.30, 0.70, 0, 24.0, 24.0, 300.0).mine(8.0),
    )).untyped(),
    row(ids!("mining_beam", "blast"), MINING, V::BlastDrill, Energy, all(
        v(0.80, 0.40, 0,  6.0,  9.0, 160.0).mine(3.0),
        v(1.00, 0.50, 0, 12.0, 18.0, 220.0).mine(6.0),
        v(1.30, 0.70, 0, 24.0, 36.0, 300.0).mine(12.0),
    )).untyped().effect(WeaponEffect::MiningLoss { fraction: 0.25 }),
    row(ids!("mining_beam", "fine"), MINING, V::FineBeam, Energy, all(
        v(0.80, 0.40, 0,  5.0,  6.0, 160.0).mine(1.5),
        v(1.00, 0.50, 0,  9.0, 12.0, 220.0).mine(3.0),
        v(1.30, 0.70, 0, 18.0, 24.0, 300.0).mine(6.0),
    )).untyped().effect(WeaponEffect::PrefersValuableOre),
    row(ids!("mining_beam", "wide"), MINING, V::WideBeam, Energy, all(
        v(0.80, 0.40, 0,  4.0,  6.0, 256.0).mine(1.4),
        v(1.00, 0.50, 0,  8.0, 12.0, 352.0).mine(2.8),
        v(1.30, 0.70, 0, 17.0, 24.0, 480.0).mine(5.6),
    )).untyped(),
    // Mining beams, turret.
    row(ids!("mining_beam_turret", "base"), MINING_TURRET, V::Base, Energy, all(
        v(1.10, 0.55, 0,  8.0,  9.0, 160.0).mine(2.0),
        v(1.30, 0.65, 0, 16.0, 16.0, 220.0).mine(4.0),
        v(1.60, 0.85, 0, 32.0, 30.0, 300.0).mine(8.0),
    )).untyped(),
    row(ids!("mining_beam_turret", "blast"), MINING_TURRET, V::BlastDrill, Energy, all(
        v(1.10, 0.55, 0,  8.0, 14.0, 160.0).mine(3.0),
        v(1.30, 0.65, 0, 16.0, 24.0, 220.0).mine(6.0),
        v(1.60, 0.85, 0, 32.0, 45.0, 300.0).mine(12.0),
    )).untyped().effect(WeaponEffect::MiningLoss { fraction: 0.25 }),
    row(ids!("mining_beam_turret", "fine"), MINING_TURRET, V::FineBeam, Energy, all(
        v(1.10, 0.55, 0,  6.0,  9.0, 160.0).mine(1.5),
        v(1.30, 0.65, 0, 12.0, 16.0, 220.0).mine(3.0),
        v(1.60, 0.85, 0, 24.0, 30.0, 300.0).mine(6.0),
    )).untyped().effect(WeaponEffect::PrefersValuableOre),
    row(ids!("mining_beam_turret", "wide"), MINING_TURRET, V::WideBeam, Energy, all(
        v(1.10, 0.55, 0,  6.0,  9.0, 256.0).mine(1.4),
        v(1.30, 0.65, 0, 11.0, 16.0, 352.0).mine(2.8),
        v(1.60, 0.85, 0, 22.0, 30.0, 480.0).mine(5.6),
    )).untyped(),
];

const fn count_definitions() -> usize {
    let mut count = 0;
    let mut row = 0;
    while row < ROWS.len() {
        let mut size = 0;
        while size < 3 {
            if ROWS[row].sizes[size].is_some() {
                count += 1;
            }
            size += 1;
        }
        row += 1;
    }
    count
}

/// Number of weapons built from the rows.
pub const CATALOG_LEN: usize = count_definitions();

const fn module_size(size: usize) -> ModuleSize {
    match size {
        0 => ModuleSize::Small,
        1 => ModuleSize::Medium,
        _ => ModuleSize::Large,
    }
}

const fn expand_weapons() -> [WeaponDefinition; CATALOG_LEN] {
    let mut out = [WeaponDefinition::PLAIN; CATALOG_LEN];
    let mut next = 0;
    let mut index = 0;
    while index < ROWS.len() {
        let row = ROWS[index];
        let mut size = 0;
        while size < 3 {
            if let Some(values) = row.sizes[size] {
                out[next] = WeaponDefinition {
                    id: row.ids.weapon[size],
                    family: row.group.family,
                    variant: row.variant,
                    size: module_size(size),
                    charge_time_seconds: values.charge,
                    cooldown_seconds: values.cooldown,
                    ammo_capacity: values.ammo,
                    ammo: row.ammo,
                    damage: values.damage,
                    damage_type: row.damage_type,
                    modifiers: row.modifiers,
                    range: values.range,
                    delivery: row.delivery,
                    projectiles: values.projectiles,
                    blast_radius: values.blast,
                    effect: row.effect,
                    mining_rate: values.mining,
                    rotating: row.group.rotating,
                    charge_energy: values.energy,
                    shot_energy: 0.0,
                    idle_demand: row.group.idle[size],
                };
                next += 1;
            }
            size += 1;
        }
        index += 1;
    }
    out
}

/// The weapons built from the rows.
pub static CATALOG_WEAPONS: [WeaponDefinition; CATALOG_LEN] = expand_weapons();

/// Definition orders of catalog modules start above every hand written one.
const CATALOG_DEFINITION_ORDER: usize = 100;

const fn weapon_module(
    id: &'static str,
    group: Group,
    size: usize,
    definition_order: usize,
    weapon: &'static WeaponDefinition,
) -> ModuleDefinition {
    ModuleDefinition {
        id,
        module_type: group.module_type,
        size: module_size(size),
        mass: group.housing[size].0,
        hull_max: group.housing[size].1,
        energy_demand: group.idle[size],
        energy_production: 0.0,
        capacitor_capacity: 0.0,
        cargo_volume_capacity: 0.0,
        cargo_mass_capacity: 0.0,
        priority: EnergyPriority::WeaponsDefense,
        definition_order,
        compatible_hardpoint_types: if group.family.is_launcher() {
            ALL_WEAPON_MOUNTS
        } else if group.rotating {
            TURRET_MOUNTS
        } else {
            FIXED_WEAPON_MOUNTS
        },
        activation_rules: ActivationRules::DISABLED,
        weapon: Some(weapon),
    }
}

const fn expand_modules() -> [ModuleDefinition; CATALOG_LEN] {
    let mut out = [DEFENSE_MODULE_PLACEHOLDER; CATALOG_LEN];
    let mut next = 0;
    let mut index = 0;
    while index < ROWS.len() {
        let row = ROWS[index];
        let mut size = 0;
        while size < 3 {
            if row.sizes[size].is_some() {
                out[next] = weapon_module(
                    row.ids.module[size],
                    row.group,
                    size,
                    CATALOG_DEFINITION_ORDER + next,
                    &CATALOG_WEAPONS[next],
                );
                next += 1;
            }
            size += 1;
        }
        index += 1;
    }
    out
}

/// Only fills the array before every entry is written.
const DEFENSE_MODULE_PLACEHOLDER: ModuleDefinition =
    weapon_module("", DEFENSE, 0, 0, &TURRET_PULSE_WEAPON);

/// The modules of [`CATALOG_WEAPONS`], in the same order.
pub static CATALOG_MODULES: [ModuleDefinition; CATALOG_LEN] = expand_modules();

/// Modules for the M and L forms of the turret pulse laser, which so far only
/// station turrets carried.
pub static TURRET_PULSE_M_MODULE: ModuleDefinition = weapon_module(
    "module.pulse_turret.base.m",
    PULSE_TURRET,
    1,
    CATALOG_DEFINITION_ORDER + CATALOG_LEN,
    &TURRET_PULSE_M_WEAPON,
);
pub static TURRET_PULSE_L_MODULE: ModuleDefinition = weapon_module(
    "module.pulse_turret.base.l",
    PULSE_TURRET,
    2,
    CATALOG_DEFINITION_ORDER + CATALOG_LEN + 1,
    &TURRET_PULSE_L_WEAPON,
);

/// Weapons that are written out in [`crate::definitions`].
const HAND_WRITTEN_WEAPONS: usize = 4;
pub const WEAPON_COUNT: usize = HAND_WRITTEN_WEAPONS + CATALOG_LEN;

const fn all_weapons() -> [&'static WeaponDefinition; WEAPON_COUNT] {
    let mut out: [&'static WeaponDefinition; WEAPON_COUNT] = [&FIXED_PULSE_WEAPON; WEAPON_COUNT];
    out[1] = &TURRET_PULSE_WEAPON;
    out[2] = &TURRET_PULSE_M_WEAPON;
    out[3] = &TURRET_PULSE_L_WEAPON;
    let mut index = 0;
    while index < CATALOG_LEN {
        out[HAND_WRITTEN_WEAPONS + index] = &CATALOG_WEAPONS[index];
        index += 1;
    }
    out
}

/// Every weapon of the game.
pub static WEAPON_DEFINITIONS: [&WeaponDefinition; WEAPON_COUNT] = all_weapons();

pub(crate) const MODULE_COUNT: usize =
    BASE_MODULE_DEFINITIONS.len() + CATALOG_LEN + 2 + REACTOR_MODULE_COUNT;

pub(crate) const fn all_modules() -> [&'static ModuleDefinition; MODULE_COUNT] {
    let mut out: [&'static ModuleDefinition; MODULE_COUNT] = [&DEFENSE_MODULE; MODULE_COUNT];
    let mut next = 0;
    while next < BASE_MODULE_DEFINITIONS.len() {
        out[next] = BASE_MODULE_DEFINITIONS[next];
        next += 1;
    }
    out[next] = &TURRET_PULSE_M_MODULE;
    out[next + 1] = &TURRET_PULSE_L_MODULE;
    let mut index = 0;
    while index < CATALOG_LEN {
        out[next + 2 + index] = &CATALOG_MODULES[index];
        index += 1;
    }
    let mut index = 0;
    while index < REACTOR_MODULE_COUNT {
        out[next + 2 + CATALOG_LEN + index] = &REACTOR_MODULES[index];
        index += 1;
    }
    out
}

/// The weapon with this ID.
pub fn weapon_by_id(id: &str) -> Option<&'static WeaponDefinition> {
    WEAPON_DEFINITIONS
        .iter()
        .copied()
        .find(|weapon| weapon.id == id)
}

/// The weapon of one family in one variant, mount and size.
pub fn find_weapon(
    family: WeaponFamily,
    variant: WeaponVariant,
    rotating: bool,
    size: ModuleSize,
) -> Option<&'static WeaponDefinition> {
    WEAPON_DEFINITIONS.iter().copied().find(|weapon| {
        weapon.family == family
            && weapon.variant == variant
            && weapon.rotating == rotating
            && weapon.size == size
    })
}

/// The first module that carries the weapon with this ID.  `turret_pulse` is
/// carried by `turret_pulse_module`, not by the station defense.
pub fn weapon_module_for(weapon_id: &str) -> Option<&'static ModuleDefinition> {
    crate::definitions::MODULE_DEFINITIONS
        .iter()
        .copied()
        .find(|module| module.weapon.is_some_and(|weapon| weapon.id == weapon_id))
}
