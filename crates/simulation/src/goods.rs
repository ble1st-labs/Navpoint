//! Every stackable good of the trade concept (`docs/trade-concept.md` §3.2).
//!
//! The stations store, make and consume these goods ([`crate::industry`]);
//! nothing trades them yet.  Modules and weapons are instances, not goods.
//! Every good is a cargo class of [`crate::CARGO_CLASSES`].

/// Value tier of a good (`docs/trade-concept.md` §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoodTier {
    Raw,
    Refined,
    Intermediate,
    Component,
    End,
    Ammo,
    Luxury,
}

impl GoodTier {
    /// Key in the content database.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Refined => "refined",
            Self::Intermediate => "intermediate",
            Self::Component => "component",
            Self::End => "end",
            Self::Ammo => "ammo",
            Self::Luxury => "luxury",
        }
    }
}

/// Kind of storage a good needs (`docs/trade-concept.md` §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageClass {
    Bulk,
    Tank,
    Cool,
    General,
    Secure,
}

impl StorageClass {
    /// Key in the content database, as in the document.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Bulk => "bulk",
            Self::Tank => "tank",
            Self::Cool => "cool",
            Self::General => "general",
            Self::Secure => "secure",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GoodDefinition {
    pub id: &'static str,
    /// German, ASCII as in [`crate::AmmoDefinition`].
    pub name: &'static str,
    pub tier: GoodTier,
    pub unit_volume: f32,
    pub unit_mass: f32,
    pub storage: StorageClass,
    /// Only with a licence; so far every kind of ammunition.
    pub restricted: bool,
    /// Credits per unit.
    pub base_price: u32,
}

macro_rules! good {
    ($id:literal, $name:literal, $tier:ident, $volume:literal, $mass:literal, $storage:ident, $price:literal) => {
        GoodDefinition {
            id: $id,
            name: $name,
            tier: GoodTier::$tier,
            unit_volume: $volume,
            unit_mass: $mass,
            storage: StorageClass::$storage,
            restricted: matches!(GoodTier::$tier, GoodTier::Ammo),
            base_price: $price,
        }
    };
}

/// All goods, tier by tier in the order of the document.
#[rustfmt::skip]
pub const GOODS: &[GoodDefinition] = &[
    // Raw
    good!("ore", "Erz", Raw, 2.0, 4.0, Bulk, 10),
    good!("ice", "Eis", Raw, 2.0, 3.0, Bulk, 8),
    good!("silicate", "Silikat", Raw, 2.0, 4.0, Bulk, 9),
    good!("gas", "Rohgas", Raw, 2.0, 1.0, Tank, 8),
    good!("crystal_raw", "Rohkristall", Raw, 1.0, 2.0, Bulk, 30),
    good!("salvage", "Schrott", Raw, 2.0, 4.0, Bulk, 7),
    // Refined
    good!("alloy", "Legierung", Refined, 1.5, 3.0, General, 38),
    good!("water", "Wasser", Refined, 1.0, 2.0, Tank, 30),
    good!("silicon", "Silizium", Refined, 1.0, 2.0, General, 38),
    good!("fuel", "Treibstoff", Refined, 1.0, 1.5, Tank, 35),
    good!("coolant", "Kuehlmittel", Refined, 1.0, 1.5, Tank, 66),
    good!("polymer", "Polymer", Refined, 1.0, 1.0, General, 82),
    good!("nutrients", "Naehrloesung", Refined, 1.0, 1.0, Tank, 33),
    // Intermediate
    good!("crops", "Feldfrucht", Intermediate, 1.0, 1.0, Cool, 37),
    good!("fiber", "Faser", Intermediate, 1.0, 0.5, General, 56),
    good!("herbs", "Kraeuter", Intermediate, 0.5, 0.5, Cool, 59),
    good!("hull_plate", "Panzerplatte", Intermediate, 2.0, 5.0, General, 270),
    good!("wafer", "Wafer", Intermediate, 0.5, 0.5, Secure, 63),
    good!("optics", "Optik", Intermediate, 0.5, 0.5, Secure, 130),
    good!("propellant", "Treibladung", Intermediate, 1.0, 1.0, Tank, 99),
    good!("bio_extract", "Bio-Extrakt", Intermediate, 0.5, 0.5, Cool, 345),
    good!("textile", "Gewebe", Intermediate, 1.0, 1.0, General, 210),
    good!("mash", "Maische", Intermediate, 1.0, 1.0, Tank, 120),
    good!("gemstone", "Schliffstein", Intermediate, 0.2, 0.2, Secure, 120),
    // Component
    good!("structure", "Strukturteil", Component, 3.0, 6.0, General, 125),
    good!("electronics", "Elektronik", Component, 1.0, 1.0, Secure, 385),
    good!("sensor_unit", "Sensoreinheit", Component, 1.0, 1.0, Secure, 795),
    good!("power_cell", "Energiezelle", Component, 1.0, 2.0, General, 120),
    good!("hull_section", "Rumpfsektion", Component, 12.0, 24.0, General, 1250),
    // End
    good!("food", "Nahrung", End, 1.0, 1.0, Cool, 54),
    good!("medicine", "Medikamente", End, 0.2, 0.2, Cool, 180),
    good!("repair_kit", "Reparatursatz", End, 1.0, 2.0, General, 455),
    // Ammo
    good!("cannon_ammo", "Kanonenmunition", Ammo, 0.1, 0.2, Secure, 22),
    good!("ap_ammo", "Panzerbrecher", Ammo, 0.1, 0.3, Secure, 47),
    good!("rail_slug", "Railgeschoss", Ammo, 0.5, 1.0, Secure, 79),
    good!("rail_heavy", "Wuchtgeschoss", Ammo, 0.5, 1.5, Secure, 125),
    good!("rail_penetrator", "Durchschlagsgeschoss", Ammo, 0.5, 1.0, Secure, 175),
    good!("swarm_pack", "Schwarmpaket", Ammo, 1.0, 2.0, Secure, 275),
    good!("swarm_hunter", "Jaegerschwarm", Ammo, 1.0, 2.0, Secure, 430),
    good!("swarm_area", "Flaechenschwarm", Ammo, 1.0, 2.0, Secure, 315),
    good!("swarm_dense", "Dichtschwarm", Ammo, 1.5, 3.0, Secure, 420),
    good!("missile", "Lenkrakete", Ammo, 1.0, 2.0, Secure, 430),
    good!("missile_chaser", "Verfolgerrakete", Ammo, 1.0, 2.0, Secure, 470),
    good!("missile_breaker", "Schildknacker", Ammo, 1.0, 2.0, Secure, 480),
    good!("missile_hardened", "Stoerfeste Rakete", Ammo, 1.0, 2.0, Secure, 770),
    good!("torpedo", "Torpedo", Ammo, 4.0, 8.0, Secure, 1120),
    good!("torpedo_siege", "Belagerungstorpedo", Ammo, 4.0, 10.0, Secure, 1300),
    good!("torpedo_emp", "EMP-Torpedo", Ammo, 4.0, 8.0, Secure, 1320),
    good!("torpedo_light", "Leichttorpedo", Ammo, 2.5, 5.0, Secure, 745),
    good!("mine_contact", "Kontaktmine", Ammo, 1.0, 2.0, Secure, 84),
    good!("mine_proximity", "Naeherungsmine", Ammo, 1.0, 2.0, Secure, 185),
    good!("mine_lure", "Lockmine", Ammo, 1.0, 2.0, Secure, 305),
    good!("mine_sticky", "Haftmine", Ammo, 1.0, 2.0, Secure, 155),
    good!("pd_ammo", "Abwehrmunition", Ammo, 0.1, 0.2, Secure, 22),
    good!("flak_ammo", "Flakmunition", Ammo, 0.2, 0.4, Secure, 47),
    good!("decoy", "Taeuschkoerper", Ammo, 0.2, 0.4, Secure, 82),
    // Luxury
    good!("spirits", "Edelbrand", Luxury, 1.0, 1.0, General, 680),
    good!("delicacies", "Delikatessen", Luxury, 0.5, 0.5, Cool, 235),
    good!("perfume", "Parfuem", Luxury, 0.2, 0.2, General, 470),
    good!("fashion", "Mode", Luxury, 1.0, 0.5, General, 990),
    good!("jewelry", "Schmuck", Luxury, 0.2, 0.3, Secure, 390),
    good!("holo_art", "Holo-Kunst", Luxury, 1.0, 1.0, Secure, 1090),
];

/// The good with this ID.
pub fn good_by_id(id: &str) -> Option<&'static GoodDefinition> {
    GOODS.iter().find(|good| good.id == id)
}
