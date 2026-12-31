//! Vocabulary of the weapon catalog: families, variants, damage types, how a
//! shot travels, special effects and the ammunition types.
//!
//! The numbers come from `docs/universal-loadouts.md` §4 and, for ammunition,
//! `docs/trade-concept.md` §3.2.  The definitions themselves are built in
//! [`crate::weapon_catalog`].

/// Weapon family.  Fixed and turret versions share the family; they differ in
/// [`crate::WeaponDefinition::rotating`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponFamily {
    PulseLaser,
    HeavyLaser,
    Autocannon,
    Railgun,
    SwarmMissile,
    GuidedMissile,
    Torpedo,
    MineLayer,
    PointDefense,
    DefensePulse,
    MiningBeam,
}

impl WeaponFamily {
    pub const ALL: [Self; 11] = [
        Self::PulseLaser,
        Self::HeavyLaser,
        Self::Autocannon,
        Self::Railgun,
        Self::SwarmMissile,
        Self::GuidedMissile,
        Self::Torpedo,
        Self::MineLayer,
        Self::PointDefense,
        Self::DefensePulse,
        Self::MiningBeam,
    ];

    /// Stable identifier for saves and the content database.
    pub const fn id(self) -> &'static str {
        match self {
            Self::PulseLaser => "pulse_laser",
            Self::HeavyLaser => "heavy_laser",
            Self::Autocannon => "autocannon",
            Self::Railgun => "railgun",
            Self::SwarmMissile => "swarm_missile",
            Self::GuidedMissile => "guided_missile",
            Self::Torpedo => "torpedo",
            Self::MineLayer => "mine_layer",
            Self::PointDefense => "point_defense",
            Self::DefensePulse => "defense_pulse",
            Self::MiningBeam => "mining_beam",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::PulseLaser => "Pulslaser",
            Self::HeavyLaser => "Schwerer Laser",
            Self::Autocannon => "Autokanone",
            Self::Railgun => "Railkanone",
            Self::SwarmMissile => "Schwarmraketen",
            Self::GuidedMissile => "Lenkraketen",
            Self::Torpedo => "Torpedo",
            Self::MineLayer => "Minenwerfer",
            Self::PointDefense => "Punktverteidigung",
            Self::DefensePulse => "Defense Pulse",
            Self::MiningBeam => "Bergbaustrahl",
        }
    }

    /// Missile, torpedo and mine launchers fit fixed and rotating mounts and
    /// only ever fire on the player's order.
    pub const fn is_launcher(self) -> bool {
        matches!(
            self,
            Self::SwarmMissile | Self::GuidedMissile | Self::Torpedo | Self::MineLayer
        )
    }
}

/// Base form (`Base`) or one of the variants of `docs/universal-loadouts.md`
/// §4.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponVariant {
    Base,
    // Pulse laser
    RapidFire,
    Breaker,
    LongRange,
    // Heavy laser
    Lance,
    Cutter,
    Overloader,
    // Autocannon
    Storm,
    Precision,
    ArmorPiercing,
    // Railgun
    HeavyShot,
    Penetrator,
    FastLoader,
    // Swarm
    Hunter,
    Area,
    Dense,
    // Guided missile
    Tracker,
    ShieldBreaker,
    Hardened,
    // Torpedo
    Siege,
    Emp,
    Light,
    // Mines
    Proximity,
    Lure,
    Sticky,
    // Point defense
    Laser,
    Flak,
    CloseGuard,
    // Defense pulse
    Sentry,
    Bulwark,
    Stunner,
    // Mining beam
    BlastDrill,
    FineBeam,
    WideBeam,
}

impl WeaponVariant {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::RapidFire => "rapid",
            Self::Breaker => "breaker",
            Self::LongRange => "long",
            Self::Lance => "lance",
            Self::Cutter => "cutter",
            Self::Overloader => "overload",
            Self::Storm => "storm",
            Self::Precision => "precision",
            Self::ArmorPiercing => "ap",
            Self::HeavyShot => "heavy",
            Self::Penetrator => "penetrator",
            Self::FastLoader => "fastload",
            Self::Hunter => "hunter",
            Self::Area => "area",
            Self::Dense => "dense",
            Self::Tracker => "tracker",
            Self::ShieldBreaker => "breaker",
            Self::Hardened => "hardened",
            Self::Siege => "siege",
            Self::Emp => "emp",
            Self::Light => "light",
            Self::Proximity => "proximity",
            Self::Lure => "lure",
            Self::Sticky => "sticky",
            Self::Laser => "laser",
            Self::Flak => "flak",
            Self::CloseGuard => "close",
            Self::Sentry => "sentry",
            Self::Bulwark => "bulwark",
            Self::Stunner => "stunner",
            Self::BlastDrill => "blast",
            Self::FineBeam => "fine",
            Self::WideBeam => "wide",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Base => "Grundform",
            Self::RapidFire => "Schnellfeuer",
            Self::Breaker => "Brecher",
            Self::LongRange => "Fernpuls",
            Self::Lance => "Lanze",
            Self::Cutter => "Schneider",
            Self::Overloader => "Ueberlader",
            Self::Storm => "Sturm",
            Self::Precision => "Praezision",
            Self::ArmorPiercing => "Panzerbrecher",
            Self::HeavyShot => "Wuchtgeschoss",
            Self::Penetrator => "Durchschlag",
            Self::FastLoader => "Schnelllader",
            Self::Hunter => "Jaeger",
            Self::Area => "Flaeche",
            Self::Dense => "Dichtschwarm",
            Self::Tracker => "Verfolger",
            Self::ShieldBreaker => "Schildknacker",
            Self::Hardened => "Stoerfest",
            Self::Siege => "Belagerung",
            Self::Emp => "EMP",
            Self::Light => "Leichttorpedo",
            Self::Proximity => "Naeherung",
            Self::Lure => "Lockmine",
            Self::Sticky => "Haftmine",
            Self::Laser => "Laser",
            Self::Flak => "Flak",
            Self::CloseGuard => "Nahwaechter",
            Self::Sentry => "Wachfeuer",
            Self::Bulwark => "Bollwerk",
            Self::Stunner => "Laehmer",
            Self::BlastDrill => "Sprengbohrer",
            Self::FineBeam => "Feinstrahl",
            Self::WideBeam => "Weitstrahl",
        }
    }
}

/// Damage type with its factors against shield and hull (§4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    Energy,
    Kinetic,
    Explosive,
}

impl DamageType {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Energy => "energy",
            Self::Kinetic => "kinetic",
            Self::Explosive => "explosive",
        }
    }

    pub const fn shield_factor(self) -> f32 {
        match self {
            Self::Energy => 1.25,
            Self::Kinetic => 0.7,
            Self::Explosive => 1.0,
        }
    }

    pub const fn hull_factor(self) -> f32 {
        match self {
            Self::Energy => 0.8,
            Self::Kinetic => 1.25,
            Self::Explosive => 1.0,
        }
    }
}

/// Factors of a variant on top of its damage type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageModifiers {
    /// Against shields.
    pub shield: f32,
    /// Against hull.
    pub hull: f32,
    /// Against ships, shield and hull alike.
    pub ship: f32,
    /// Against stations.
    pub station: f32,
}

impl DamageModifiers {
    pub const NEUTRAL: Self = Self {
        shield: 1.0,
        hull: 1.0,
        ship: 1.0,
        station: 1.0,
    };
}

/// How a shot reaches its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Delivery {
    /// Hits at once.
    Instant,
    /// Unguided projectile with `speed` in u/s.
    Projectile { speed: f32 },
    /// Homing missile with `speed` in u/s and `turn_rate` in rad/s.
    Homing { speed: f32, turn_rate: f32 },
    /// Laid behind the ship; `range` of the weapon is the trigger radius.
    Mine,
}

/// What a weapon does beyond its damage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeaponEffect {
    /// The shots scatter (Sturm).
    Scatter,
    /// Continuous beam instead of a single hit; `damage` is the total.
    SustainedBeam { seconds: f32 },
    /// The own shield is off after the shot (Ueberlader).
    OwnShieldDown { seconds: f32 },
    /// A second target behind the first takes this share (Durchschlag).
    Pierce { damage_fraction: f32 },
    /// Turrets and drive of the target are off (EMP torpedo).
    Emp { seconds: f32 },
    /// The drive of the target is off (Laehmer).
    DisableDrive { seconds: f32 },
    /// The mine sticks to the target and slows it (Haftmine).
    Slow { speed_factor: f32, seconds: f32 },
    /// The mine looks like a cargo crate from outside (Lockmine).
    DisguisedAsCargo,
    /// Ignores every second decoy (Stoerfest).
    IgnoresEverySecondDecoy,
    /// Hard for point defense to shoot down (Dichtschwarm).
    HardToIntercept,
    /// Part of the mined amount is lost (Sprengbohrer).
    MiningLoss { fraction: f32 },
    /// Extracts the most valuable ore first (Feinstrahl).
    PrefersValuableOre,
}

/// One ammunition type.  One unit of trade is a pack of `pack_size` rounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmmoDefinition {
    /// The goods ID of `docs/trade-concept.md` §3.2.
    pub id: &'static str,
    pub name: &'static str,
    pub pack_size: u32,
    /// Volume, mass and base price of one pack.
    pub pack_volume: f32,
    pub pack_mass: f32,
    pub pack_price: f32,
    /// Material for one pack when a docked ship makes it itself.
    pub alloy_per_pack: f32,
    pub ore_per_pack: f32,
    /// Rounds a docked ship makes per second and mount.
    pub rounds_per_second: f32,
}

macro_rules! ammo {
    ($name:ident, $id:literal, $label:literal, $pack:expr, $volume:expr, $mass:expr, $price:expr,
     $material:expr, $rate:expr) => {
        pub static $name: AmmoDefinition = AmmoDefinition {
            id: $id,
            name: $label,
            pack_size: $pack,
            pack_volume: $volume,
            pack_mass: $mass,
            pack_price: $price,
            alloy_per_pack: $material,
            ore_per_pack: $material,
            rounds_per_second: $rate,
        };
    };
}

// Material: one Alloy and one Ore per 82 credits of base price, the rate of
// the decoy recipe.
#[rustfmt::skip]
mod table {
    use super::AmmoDefinition;

    ammo!(CANNON_AMMO,      "cannon_ammo",      "Kanonenmunition",     20, 0.1,  0.2,   22.0,  0.25, 40.0);
    ammo!(AP_AMMO,          "ap_ammo",          "Panzerbrecher",       10, 0.1,  0.3,   47.0,  0.6,  20.0);
    ammo!(RAIL_SLUG,        "rail_slug",        "Railgeschoss",         4, 0.5,  1.0,   79.0,  1.0,   2.0);
    ammo!(RAIL_HEAVY,       "rail_heavy",       "Wuchtgeschoss",        4, 0.5,  1.5,  125.0,  1.5,   2.0);
    ammo!(RAIL_PENETRATOR,  "rail_penetrator",  "Durchschlagsgeschoss", 4, 0.5,  1.0,  175.0,  2.1,   2.0);
    ammo!(SWARM_PACK,       "swarm_pack",       "Schwarmpaket",         1, 1.0,  2.0,  275.0,  3.35,  0.5);
    ammo!(SWARM_HUNTER,     "swarm_hunter",     "Jaegerschwarm",        1, 1.0,  2.0,  430.0,  5.25,  0.5);
    ammo!(SWARM_AREA,       "swarm_area",       "Flaechenschwarm",      1, 1.0,  2.0,  315.0,  3.85,  0.5);
    ammo!(SWARM_DENSE,      "swarm_dense",      "Dichtschwarm",         1, 1.5,  3.0,  420.0,  5.1,   0.5);
    ammo!(MISSILE,          "missile",          "Lenkrakete",           1, 1.0,  2.0,  430.0,  5.25,  0.5);
    ammo!(MISSILE_CHASER,   "missile_chaser",   "Verfolgerrakete",      1, 1.0,  2.0,  470.0,  5.75,  0.5);
    ammo!(MISSILE_BREAKER,  "missile_breaker",  "Schildknacker",        1, 1.0,  2.0,  480.0,  5.85,  0.5);
    ammo!(MISSILE_HARDENED, "missile_hardened", "Stoerfeste Rakete",    1, 1.0,  2.0,  770.0,  9.4,   0.5);
    ammo!(TORPEDO,          "torpedo",          "Torpedo",              1, 4.0,  8.0, 1120.0, 13.65,  0.1);
    ammo!(TORPEDO_SIEGE,    "torpedo_siege",    "Belagerungstorpedo",   1, 4.0, 10.0, 1300.0, 15.85,  0.1);
    ammo!(TORPEDO_EMP,      "torpedo_emp",      "EMP-Torpedo",          1, 4.0,  8.0, 1320.0, 16.1,   0.1);
    ammo!(TORPEDO_LIGHT,    "torpedo_light",    "Leichttorpedo",        1, 2.5,  5.0,  745.0,  9.1,   0.1);
    ammo!(MINE_CONTACT,     "mine_contact",     "Kontaktmine",          1, 1.0,  2.0,   84.0,  1.0,   0.5);
    ammo!(MINE_PROXIMITY,   "mine_proximity",   "Naeherungsmine",       1, 1.0,  2.0,  185.0,  2.25,  0.5);
    ammo!(MINE_LURE,        "mine_lure",        "Lockmine",             1, 1.0,  2.0,  305.0,  3.7,   0.5);
    ammo!(MINE_STICKY,      "mine_sticky",      "Haftmine",             1, 1.0,  2.0,  155.0,  1.9,   0.5);
    ammo!(PD_AMMO,          "pd_ammo",          "Abwehrmunition",      40, 0.1,  0.2,   22.0,  0.25, 20.0);
    ammo!(FLAK_AMMO,        "flak_ammo",        "Flakmunition",        20, 0.2,  0.4,   47.0,  0.6,  10.0);
    // Fabricated by `equipment`, not by a weapon mount.
    ammo!(DECOY_AMMO,       "decoy",            "Taeuschkoerper",      10, 0.2,  0.4,   82.0,  1.0,   2.5);
}
pub use table::*;

/// All ammunition types in the order of the trade concept.
pub static AMMO_DEFINITIONS: &[&AmmoDefinition] = &[
    &CANNON_AMMO,
    &AP_AMMO,
    &RAIL_SLUG,
    &RAIL_HEAVY,
    &RAIL_PENETRATOR,
    &SWARM_PACK,
    &SWARM_HUNTER,
    &SWARM_AREA,
    &SWARM_DENSE,
    &MISSILE,
    &MISSILE_CHASER,
    &MISSILE_BREAKER,
    &MISSILE_HARDENED,
    &TORPEDO,
    &TORPEDO_SIEGE,
    &TORPEDO_EMP,
    &TORPEDO_LIGHT,
    &MINE_CONTACT,
    &MINE_PROXIMITY,
    &MINE_LURE,
    &MINE_STICKY,
    &PD_AMMO,
    &FLAK_AMMO,
    &DECOY_AMMO,
];

pub fn ammo_by_id(id: &str) -> Option<&'static AmmoDefinition> {
    AMMO_DEFINITIONS.iter().copied().find(|ammo| ammo.id == id)
}
