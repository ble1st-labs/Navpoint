use super::*;
use navpoint_simulation::{
    HAULER_SHIP_CLASS, HardpointType, MINER_HARDPOINTS, SCOUT_SHIP_CLASS, STANDARD_SHIP_CLASS,
    ShipClassDefinition,
};

const NO_ALIASES: &[&str] = &[];
const NO_ALTERNATIVE_KINDS: &[HardpointKind] = &[];
const EXTERNAL_ALTERNATIVES: &[HardpointKind] = &[HardpointKind::Fixed, HardpointKind::Turret];

const M2_SHIP_NOTE: &str = "Implemented bezeichnet die vorhandene M2-Simulationsklasse. Das Katalogmesh ist eine separate Viewer-Darstellung; Hardpoint-Definitionen werden direkt referenziert und ihre Default-Waffen werden nicht gespawnt.";
const CONCEPT_SHIP_NOTE: &str = "Concept: nur prozedurale Viewer-Geometrie und Hardpoint-Metadaten. Dokumentiert sind Namen/Klassen/Anzahlen, nicht Koordinaten oder Klassenbudgets; IDs und Transforms sind Katalogvorschläge ohne Spielmechanik oder Modulfreigabe.";
const CONCEPT_WEAPON_NOTE: &str = "Concept: nur separate prozedurale Viewer-Geometrie und Mount-/Muzzle-Metadaten. Keine Simulationsdefinition, Modulfreigabe, automatische Montage oder Feuerlogik.";
const FIXED_PULSE_NOTE: &str = "Implemented bezieht sich auf die M2-Waffe fixed_pulse und ihr bestehendes Render-Mesh. Die universellen Namen/H50-Aliase sind Katalogzuordnungen, keine neuen universellen Moduldefinitionen oder Whitelist-Freigaben.";
const FIXED_H40_NOTE: &str = "Concept-Gehäusemodell: 40/20 und scout_fixed_pulse_module sind M2-Bestand; die universelle H40-Bezeichnung und diese separate Viewer-Geometrie sind Konzept. Sie referenziert bewusst dieselbe Waffen-ID fixed_pulse wie H50, bleibt aber ein eigenes Gehäusemodell.";
const TURRET_PULSE_NOTE: &str = "Implemented bezieht sich auf die M2-Waffe turret_pulse und ihr bestehendes Render-Mesh. Die universellen Namen/H70-Aliase sind Katalogzuordnungen, keine neuen universellen Moduldefinitionen oder Whitelist-Freigaben.";
const DEFENSE_MEDIUM_NOTE: &str = "Concept-Modell der universellen Defense-Pulse-Familie. Nur einzelne M-Werte und die weiterverwendete Waffen-ID turret_pulse sind laut Quelle M2-Bestand (station_defense); Familie, Geometrie und Schiffsnutzung bleiben Konzept. station_defense wird nicht als Alias auf dieses neue Modell umgedeutet.";

struct M2ShipSpec {
    id: &'static str,
    display_name: &'static str,
    aliases: &'static [&'static str],
    class: &'static ShipClassDefinition,
    class_definition_name: &'static str,
    hardpoints_definition_name: &'static str,
    role: ShipRole,
}

const M2_SHIPS: &[M2ShipSpec] = &[
    M2ShipSpec {
        id: "ship.m2.standard",
        display_name: "Standard",
        aliases: &["standard", "ship.standard", "standard_class"],
        class: &STANDARD_SHIP_CLASS,
        class_definition_name: "STANDARD_SHIP_CLASS",
        hardpoints_definition_name: "STANDARD_HARDPOINTS",
        role: ShipRole::M2Standard,
    },
    M2ShipSpec {
        id: "ship.m2.scout",
        display_name: "Scout",
        aliases: &["scout", "ship.scout", "scout_class"],
        class: &SCOUT_SHIP_CLASS,
        class_definition_name: "SCOUT_SHIP_CLASS",
        hardpoints_definition_name: "SCOUT_HARDPOINTS",
        role: ShipRole::M2Scout,
    },
    M2ShipSpec {
        id: "ship.m2.hauler",
        display_name: "Hauler",
        aliases: &["hauler", "ship.hauler", "hauler_class"],
        class: &HAULER_SHIP_CLASS,
        class_definition_name: "HAULER_SHIP_CLASS",
        hardpoints_definition_name: "HAULER_HARDPOINTS",
        role: ShipRole::M2Hauler,
    },
];

struct ConceptShipSpec {
    id: &'static str,
    display_name: &'static str,
    number: u8,
    class_section: u8,
    class_id: &'static str,
    class_name: &'static str,
    geometry: ShipGeometry,
    counts: HardpointCounts,
    switchable_external: bool,
}

macro_rules! concept_ship {
    ($id:literal, $name:literal, $number:expr, $section:expr, $class_id:literal, $class_name:literal, $geometry:expr, $counts:expr) => {
        ConceptShipSpec {
            id: $id,
            display_name: $name,
            number: $number,
            class_section: $section,
            class_id: $class_id,
            class_name: $class_name,
            geometry: $geometry,
            counts: $counts,
            switchable_external: false,
        }
    };
    ($id:literal, $name:literal, $number:expr, $section:expr, $class_id:literal, $class_name:literal, $geometry:expr, $counts:expr, switchable) => {
        ConceptShipSpec {
            id: $id,
            display_name: $name,
            number: $number,
            class_section: $section,
            class_id: $class_id,
            class_name: $class_name,
            geometry: $geometry,
            counts: $counts,
            switchable_external: true,
        }
    };
}

const CONCEPT_SHIPS: &[ConceptShipSpec] = &[
    concept_ship!(
        "ship.concept.01.werft",
        "Werft",
        1,
        1,
        "bauschiff",
        "Bauschiff",
        concept_geometry(ShipRole::Shipyard, 0, 123.2, 39.6, 26.4, 4),
        HardpointCounts::ftmu(0, 1, 0, 4)
    ),
    concept_ship!(
        "ship.concept.02.reparaturwerft",
        "Reparaturwerft",
        2,
        1,
        "bauschiff",
        "Bauschiff",
        concept_geometry(ShipRole::Shipyard, 1, 114.4, 37.4, 24.2, 3),
        HardpointCounts::ftmu(0, 2, 0, 3)
    ),
    concept_ship!(
        "ship.concept.03.bergungswerft",
        "Bergungswerft",
        3,
        1,
        "bauschiff",
        "Bauschiff",
        concept_geometry(ShipRole::Shipyard, 2, 118.8, 41.8, 26.4, 4),
        HardpointCounts::ftmu(0, 1, 0, 4)
    ),
    concept_ship!(
        "ship.concept.04.sturmpfeil",
        "Sturmpfeil",
        4,
        2,
        "jaeger",
        "Jäger",
        concept_geometry(ShipRole::Fighter, 0, 24.0, 7.0, 5.0, 2),
        HardpointCounts::ftmu(2, 0, 2, 0)
    ),
    concept_ship!(
        "ship.concept.05.pfeil",
        "Pfeil",
        5,
        2,
        "jaeger",
        "Jäger",
        concept_geometry(ShipRole::Fighter, 1, 22.0, 6.0, 4.0, 1),
        HardpointCounts::ftmu(2, 0, 0, 0)
    ),
    concept_ship!(
        "ship.concept.06.spaehpfeil",
        "Spähpfeil",
        6,
        2,
        "jaeger",
        "Jäger",
        concept_geometry(ShipRole::Fighter, 2, 23.0, 7.0, 4.0, 3),
        HardpointCounts::ftmu(1, 0, 0, 2)
    ),
    concept_ship!(
        "ship.concept.07.karawane",
        "Karawane",
        7,
        3,
        "haendler",
        "Händler",
        concept_geometry(ShipRole::Trader, 0, 162.0, 54.0, 37.8, 6),
        HardpointCounts::ftmu(0, 2, 0, 6)
    ),
    concept_ship!(
        "ship.concept.08.kontor",
        "Kontor",
        8,
        3,
        "haendler",
        "Händler",
        concept_geometry(ShipRole::Trader, 1, 96.8, 33.0, 22.0, 3),
        HardpointCounts::ftmu(0, 1, 0, 2)
    ),
    concept_ship!(
        "ship.concept.09.kurier",
        "Kurier",
        9,
        3,
        "haendler",
        "Händler",
        concept_geometry(ShipRole::Trader, 2, 28.0, 9.0, 6.0, 1),
        HardpointCounts::ftmu(0, 1, 0, 1)
    ),
    concept_ship!(
        "ship.concept.10.vermessungsstern",
        "Vermessungsstern",
        10,
        4,
        "schuerfschiff",
        "Schürfschiff",
        concept_geometry(ShipRole::Survey, 0, 101.2, 35.2, 19.8, 4),
        HardpointCounts::ftmu(0, 1, 0, 4)
    ),
    concept_ship!(
        "ship.concept.11.schuerfer",
        "Schürfer",
        11,
        4,
        "schuerfschiff",
        "Schürfschiff",
        concept_geometry(ShipRole::Survey, 1, 110.0, 39.6, 24.2, 3),
        HardpointCounts::ftmu(0, 1, 0, 3)
    ),
    concept_ship!(
        "ship.concept.12.gassammler",
        "Gassammler",
        12,
        4,
        "schuerfschiff",
        "Schürfschiff",
        concept_geometry(ShipRole::Survey, 2, 105.6, 37.4, 26.4, 3),
        HardpointCounts::ftmu(0, 1, 0, 3)
    ),
    concept_ship!(
        "ship.concept.13.wechselwerk",
        "Wechselwerk",
        13,
        5,
        "multiklass",
        "Multiklass",
        concept_geometry(ShipRole::Multirole, 0, 64.0, 22.4, 12.8, 4),
        HardpointCounts::new(0, 0, 0, 0, 4),
        switchable
    ),
    concept_ship!(
        "ship.concept.14.allrounder",
        "Allrounder",
        14,
        5,
        "multiklass",
        "Multiklass",
        concept_geometry(ShipRole::Multirole, 1, 96.8, 35.2, 22.0, 3),
        HardpointCounts::ftmu(1, 1, 0, 3)
    ),
    concept_ship!(
        "ship.concept.15.dauerwache",
        "Dauerwache",
        15,
        6,
        "fregatte",
        "Fregatte",
        concept_geometry(ShipRole::Frigate, 0, 156.6, 48.6, 27.0, 3),
        HardpointCounts::ftmu(2, 2, 0, 3)
    ),
    concept_ship!(
        "ship.concept.16.tiefenjaeger",
        "Tiefenjäger",
        16,
        6,
        "fregatte",
        "Fregatte",
        concept_geometry(ShipRole::Frigate, 1, 151.2, 45.9, 27.0, 4),
        HardpointCounts::ftmu(2, 1, 2, 2)
    ),
    concept_ship!(
        "ship.concept.17.konvoischild",
        "Konvoischild",
        17,
        6,
        "fregatte",
        "Fregatte",
        concept_geometry(ShipRole::Frigate, 2, 162.0, 51.3, 29.7, 4),
        HardpointCounts::ftmu(0, 2, 2, 2)
    ),
    concept_ship!(
        "ship.concept.18.kuestenschwarm",
        "Küstenschwarm",
        18,
        7,
        "korvette",
        "Korvette",
        concept_geometry(ShipRole::Corvette, 0, 60.8, 19.2, 11.2, 4),
        HardpointCounts::ftmu(0, 1, 4, 1)
    ),
    concept_ship!(
        "ship.concept.19.kuestenspeer",
        "Küstenspeer",
        19,
        7,
        "korvette",
        "Korvette",
        concept_geometry(ShipRole::Corvette, 1, 57.6, 17.6, 11.2, 2),
        HardpointCounts::ftmu(2, 1, 0, 1)
    ),
    concept_ship!(
        "ship.concept.20.tarnessel",
        "Tarnessel",
        20,
        7,
        "korvette",
        "Korvette",
        concept_geometry(ShipRole::Corvette, 2, 59.2, 19.2, 9.6, 3),
        HardpointCounts::ftmu(1, 1, 0, 2)
    ),
    concept_ship!(
        "ship.concept.21.glaskanne",
        "Glaskanne",
        21,
        8,
        "kanonenboot",
        "Kanonenboot",
        concept_geometry(ShipRole::Gunboat, 0, 54.4, 20.8, 11.2, 4),
        HardpointCounts::ftmu(4, 1, 2, 0)
    ),
    concept_ship!(
        "ship.concept.22.salve",
        "Salve",
        22,
        8,
        "kanonenboot",
        "Kanonenboot",
        concept_geometry(ShipRole::Gunboat, 1, 51.2, 19.2, 9.6, 6),
        HardpointCounts::ftmu(0, 1, 6, 0)
    ),
    concept_ship!(
        "ship.concept.23.aussenpostentank",
        "Außenpostentank",
        23,
        9,
        "tankschiff",
        "Tankschiff",
        concept_geometry(ShipRole::Tanker, 0, 172.8, 59.4, 40.5, 6),
        HardpointCounts::ftmu(0, 2, 0, 6)
    ),
    concept_ship!(
        "ship.concept.24.tanker",
        "Tanker",
        24,
        9,
        "tankschiff",
        "Tankschiff",
        concept_geometry(ShipRole::Tanker, 1, 156.6, 54.0, 37.8, 4),
        HardpointCounts::ftmu(0, 2, 0, 4)
    ),
    concept_ship!(
        "ship.concept.25.kronentraeger",
        "Kronenträger",
        25,
        10,
        "traeger",
        "Träger",
        concept_geometry(ShipRole::Carrier, 0, 252.0, 90.0, 42.0, 8),
        HardpointCounts::ftmu(0, 4, 0, 8)
    ),
    concept_ship!(
        "ship.concept.26.landungsfalke",
        "Landungsfalke",
        26,
        10,
        "traeger",
        "Träger",
        concept_geometry(ShipRole::Carrier, 1, 228.0, 84.0, 45.0, 6),
        HardpointCounts::ftmu(0, 2, 0, 6)
    ),
    concept_ship!(
        "ship.concept.27.luftschild",
        "Luftschild",
        27,
        11,
        "zerstoerer",
        "Zerstörer",
        concept_geometry(ShipRole::Destroyer, 0, 216.0, 66.0, 36.0, 4),
        HardpointCounts::ftmu(2, 2, 4, 2)
    ),
    concept_ship!(
        "ship.concept.28.sturmgeleit",
        "Sturmgeleit",
        28,
        11,
        "zerstoerer",
        "Zerstörer",
        concept_geometry(ShipRole::Destroyer, 1, 210.0, 63.0, 36.0, 4),
        HardpointCounts::ftmu(4, 2, 2, 2)
    ),
    concept_ship!(
        "ship.concept.29.minengeleit",
        "Minengeleit",
        29,
        12,
        "minenabwehr",
        "Minenabwehr",
        concept_geometry(ShipRole::MineCountermeasure, 0, 118.8, 44.0, 19.8, 4),
        HardpointCounts::ftmu(0, 2, 0, 4)
    ),
    concept_ship!(
        "ship.concept.30.minenjaeger",
        "Minenjäger",
        30,
        12,
        "minenabwehr",
        "Minenabwehr",
        concept_geometry(ShipRole::MineCountermeasure, 1, 110.0, 39.6, 19.8, 4),
        HardpointCounts::ftmu(0, 1, 0, 4)
    ),
];

struct WeaponSpec {
    id: &'static str,
    display_name: &'static str,
    aliases: &'static [&'static str],
    family: WeaponFamily,
    size: WeaponSize,
    housing: WeaponHousing,
    status: ModelStatus,
    simulation_weapon_id: Option<&'static str>,
    compatible_hardpoint: HardpointKind,
    defense: bool,
}

macro_rules! weapon {
    ($id:literal, $name:literal, $aliases:expr, $family:expr, $size:expr, $housing:expr, $status:expr, $simulation_id:expr, $compatible:expr, $defense:expr) => {
        WeaponSpec {
            id: $id,
            display_name: $name,
            aliases: $aliases,
            family: $family,
            size: $size,
            housing: $housing,
            status: $status,
            simulation_weapon_id: $simulation_id,
            compatible_hardpoint: $compatible,
            defense: $defense,
        }
    };
}

const WEAPONS: &[WeaponSpec] = &[
    weapon!(
        "fixed_pulse",
        "Fixed Pulse 1-S · H50 / fixed_pulse",
        &[
            "weapon.fixed_pulse_1.s",
            "weapon.fixed_pulse_1.s.h50",
            "fixed_pulse_module"
        ],
        WeaponFamily::FixedPulse,
        WeaponSize::Small,
        WeaponHousing::H50,
        ModelStatus::Implemented,
        Some("fixed_pulse"),
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.fixed_pulse_1.s.h40",
        "Fixed Pulse 1-S · H40",
        &["fixed_pulse_h40"],
        WeaponFamily::FixedPulse,
        WeaponSize::Small,
        WeaponHousing::H40,
        ModelStatus::Concept,
        Some("fixed_pulse"),
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.fixed_pulse_1.m",
        "Fixed Pulse 1-M",
        NO_ALIASES,
        WeaponFamily::FixedPulse,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.fixed_pulse_1.l",
        "Fixed Pulse 1-L",
        NO_ALIASES,
        WeaponFamily::FixedPulse,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "turret_pulse",
        "Turret Pulse 1-S · H70 / turret_pulse",
        &[
            "weapon.turret_pulse_1.s",
            "weapon.turret_pulse_1.s.h70",
            "turret_pulse_module"
        ],
        WeaponFamily::TurretPulse,
        WeaponSize::Small,
        WeaponHousing::H70,
        ModelStatus::Implemented,
        Some("turret_pulse"),
        HardpointKind::Turret,
        false
    ),
    weapon!(
        "weapon.turret_pulse_1.m",
        "Turret Pulse 1-M",
        NO_ALIASES,
        WeaponFamily::TurretPulse,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        false
    ),
    weapon!(
        "weapon.turret_pulse_1.l",
        "Turret Pulse 1-L",
        NO_ALIASES,
        WeaponFamily::TurretPulse,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        false
    ),
    weapon!(
        "weapon.defense_pulse_1.s",
        "Defense Pulse 1-S",
        NO_ALIASES,
        WeaponFamily::DefensePulse,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        true
    ),
    weapon!(
        "weapon.defense_pulse_1.m",
        "Defense Pulse 1-M",
        NO_ALIASES,
        WeaponFamily::DefensePulse,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        Some("turret_pulse"),
        HardpointKind::Turret,
        true
    ),
    weapon!(
        "weapon.defense_pulse_1.l",
        "Defense Pulse 1-L",
        NO_ALIASES,
        WeaponFamily::DefensePulse,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        true
    ),
    weapon!(
        "weapon.missile_1.s",
        "Missile 1-S",
        NO_ALIASES,
        WeaponFamily::Missile,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Missile,
        false
    ),
    weapon!(
        "weapon.missile_1.m",
        "Missile 1-M",
        NO_ALIASES,
        WeaponFamily::Missile,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Missile,
        false
    ),
    weapon!(
        "weapon.missile_1.l",
        "Missile 1-L",
        NO_ALIASES,
        WeaponFamily::Missile,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Missile,
        false
    ),
    weapon!(
        "weapon.heavy_fixed_energy_1.s",
        "Heavy Fixed Energy 1-S",
        NO_ALIASES,
        WeaponFamily::HeavyFixedEnergy,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.heavy_fixed_energy_1.m",
        "Heavy Fixed Energy 1-M",
        NO_ALIASES,
        WeaponFamily::HeavyFixedEnergy,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.heavy_fixed_energy_1.l",
        "Heavy Fixed Energy 1-L",
        NO_ALIASES,
        WeaponFamily::HeavyFixedEnergy,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.heavy_fixed_cannon_1.s",
        "Heavy Fixed Cannon 1-S",
        NO_ALIASES,
        WeaponFamily::HeavyFixedCannon,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.heavy_fixed_cannon_1.m",
        "Heavy Fixed Cannon 1-M",
        NO_ALIASES,
        WeaponFamily::HeavyFixedCannon,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.heavy_fixed_cannon_1.l",
        "Heavy Fixed Cannon 1-L",
        NO_ALIASES,
        WeaponFamily::HeavyFixedCannon,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.mining_beam_fixed_1.s",
        "Mining Beam 1-F-S",
        NO_ALIASES,
        WeaponFamily::MiningBeamFixed,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.mining_beam_fixed_1.m",
        "Mining Beam 1-F-M",
        NO_ALIASES,
        WeaponFamily::MiningBeamFixed,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.mining_beam_fixed_1.l",
        "Mining Beam 1-F-L",
        NO_ALIASES,
        WeaponFamily::MiningBeamFixed,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Fixed,
        false
    ),
    weapon!(
        "weapon.mining_beam_turret_1.s",
        "Mining Beam 1-T-S",
        NO_ALIASES,
        WeaponFamily::MiningBeamTurret,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        false
    ),
    weapon!(
        "weapon.mining_beam_turret_1.m",
        "Mining Beam 1-T-M",
        NO_ALIASES,
        WeaponFamily::MiningBeamTurret,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        false
    ),
    weapon!(
        "weapon.mining_beam_turret_1.l",
        "Mining Beam 1-T-L",
        NO_ALIASES,
        WeaponFamily::MiningBeamTurret,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        false
    ),
    weapon!(
        "weapon.point_defense_1.s",
        "Point Defense 1-S",
        NO_ALIASES,
        WeaponFamily::PointDefense,
        WeaponSize::Small,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        true
    ),
    weapon!(
        "weapon.point_defense_1.m",
        "Point Defense 1-M",
        NO_ALIASES,
        WeaponFamily::PointDefense,
        WeaponSize::Medium,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        true
    ),
    weapon!(
        "weapon.point_defense_1.l",
        "Point Defense 1-L",
        NO_ALIASES,
        WeaponFamily::PointDefense,
        WeaponSize::Large,
        WeaponHousing::Standard,
        ModelStatus::Concept,
        None,
        HardpointKind::Turret,
        true
    ),
];

pub(crate) fn build_entries() -> Vec<ModelCatalogEntry> {
    let mut entries = Vec::with_capacity(61);
    entries.extend(M2_SHIPS.iter().map(build_m2_ship));
    entries.extend(CONCEPT_SHIPS.iter().map(build_concept_ship));
    entries.extend(WEAPONS.iter().map(build_weapon));
    entries
}

fn simulation_hardpoints(
    definitions: &'static [navpoint_simulation::HardpointDefinition],
) -> Vec<HardpointMetadata> {
    definitions
        .iter()
        .map(|definition| HardpointMetadata {
            id: definition.id.to_owned(),
            kind: match definition.hardpoint_type {
                HardpointType::FixedForward => HardpointKind::Fixed,
                HardpointType::RotatingTurret => HardpointKind::Turret,
                HardpointType::External if definition.is_rotating() => HardpointKind::Turret,
                HardpointType::External => HardpointKind::Fixed,
                HardpointType::Utility => HardpointKind::Utility,
            },
            local_position: definition.local_position,
            local_direction: definition.local_direction,
            transform_source: HardpointTransformSource::SimulationDefinition,
            simulation_definition: Some(definition),
            alternative_kinds: NO_ALTERNATIVE_KINDS,
        })
        .collect()
}

fn build_m2_ship(spec: &M2ShipSpec) -> ModelCatalogEntry {
    let hardpoints = simulation_hardpoints(spec.class.hardpoint_definitions);
    let physical_counts = counts_of(&hardpoints);
    ModelCatalogEntry {
        id: spec.id,
        display_name: spec.display_name,
        aliases: spec.aliases,
        category: ModelCategory::Ship,
        status: ModelStatus::Implemented,
        source: SourceMetadata {
            reference: format!(
                "crates/simulation/src/definitions.rs: {} / {}; crates/game/src/models.rs: spawn_ship; crates/game/src/hardpoint_view.rs: spawn_view",
                spec.class_definition_name, spec.hardpoints_definition_name
            ),
            note: M2_SHIP_NOTE,
        },
        geometry: GeometryParameters::Ship(m2_geometry(spec.role)),
        ship_class: Some(ShipClassMetadata {
            id: spec.class.id.as_str(),
            display_name: spec.class.name,
            physical_counts,
            configurations: vec![HardpointConfiguration {
                id: "default",
                counts: physical_counts,
                note: "Aus den exakten M2-Hardpointdefinitionen abgeleitet; externe rotierende Plätze zählen als T, externe feste als F.",
            }],
        }),
        hardpoints,
        weapon: None,
    }
}

fn build_concept_ship(spec: &ConceptShipSpec) -> ModelCatalogEntry {
    let hardpoints = if spec.id == "ship.concept.11.schuerfer" {
        simulation_hardpoints(MINER_HARDPOINTS)
    } else {
        concept_hardpoints(spec)
    };
    let configurations = if spec.switchable_external {
        vec![
            HardpointConfiguration {
                id: "fixed",
                counts: HardpointCounts::ftmu(4, 0, 0, 0),
                note: "Vier universelle externe Plätze in der dokumentierten Fest-Konfiguration; keine zusätzlichen physischen Slots.",
            },
            HardpointConfiguration {
                id: "rotating",
                counts: HardpointCounts::ftmu(0, 4, 0, 0),
                note: "Dieselben vier externen Plätze in der dokumentierten Drehbar-Konfiguration; Wechsellogik ist nicht implementiert.",
            },
        ]
    } else {
        vec![HardpointConfiguration {
            id: "default",
            counts: spec.counts,
            note: if spec.id == "ship.concept.11.schuerfer" {
                "Dokumentierte F/T/M/U-Anzahlen; die vier Hardpoint-Transforms referenzieren exakt MINER_HARDPOINTS, die Concept-Geometrie und Concept-Klassenmetadaten bleiben eigenständig."
            } else {
                "Dokumentierte F/T/M/U-Anzahlen; lokale IDs und Transforms sind deterministische Katalogvorschläge."
            },
        }]
    };
    ModelCatalogEntry {
        id: spec.id,
        display_name: spec.display_name,
        aliases: NO_ALIASES,
        category: ModelCategory::Ship,
        status: ModelStatus::Concept,
        source: SourceMetadata {
            reference: if spec.id == "ship.concept.11.schuerfer" {
                format!(
                    "crates/simulation/src/definitions.rs: MINER_HARDPOINTS (nur Hardpoint-Transforms, nicht MINER_SHIP_CLASS); docs/ship-concepts.md §{}, {:02} – {}; docs/universal-loadouts.md §6, Klassentabelle {}, {:02} – {}",
                    spec.class_section,
                    spec.number,
                    spec.display_name,
                    spec.class_section,
                    spec.number,
                    spec.display_name
                )
            } else {
                format!(
                    "docs/ship-concepts.md §{}, {:02} – {} (Rolle/Hardpoints); docs/universal-loadouts.md §6, Klassentabelle {}, {:02} – {} (HP-Spalte)",
                    spec.class_section,
                    spec.number,
                    spec.display_name,
                    spec.class_section,
                    spec.number,
                    spec.display_name
                )
            },
            note: if spec.id == "ship.concept.11.schuerfer" {
                "Concept-Viewergeometrie; die vier Hardpoints referenzieren exakt MINER_HARDPOINTS. Das ändert nicht den Concept-Status dieses Katalogmeshes und ist keine zusätzliche Modul- oder Gerätefreigabe."
            } else {
                CONCEPT_SHIP_NOTE
            },
        },
        geometry: GeometryParameters::Ship(spec.geometry),
        ship_class: Some(ShipClassMetadata {
            id: spec.class_id,
            display_name: spec.class_name,
            physical_counts: spec.counts,
            configurations,
        }),
        hardpoints,
        weapon: None,
    }
}

fn build_weapon(spec: &WeaponSpec) -> ModelCatalogEntry {
    let geometry = weapon_geometry(spec.family, spec.size, spec.housing);
    let muzzle_z = -(geometry.body_dimensions.z * 0.5 + geometry.barrel_length);
    let legacy_reference = if spec.status == ModelStatus::Implemented {
        "; docs/universal-loadouts.md §5 (Legacy-Zuordnung); crates/simulation/src/definitions.rs (Waffen-ID); crates/game/src/hardpoint_view.rs (bestehendes Modul-Mesh)"
    } else {
        ""
    };
    ModelCatalogEntry {
        id: spec.id,
        display_name: spec.display_name,
        aliases: spec.aliases,
        category: ModelCategory::Weapon,
        status: spec.status,
        source: SourceMetadata {
            reference: format!(
                "docs/universal-loadouts.md §4, Universeller Waffenkatalog: {} / {}{}",
                spec.family.document_name(),
                spec.size.as_str(),
                legacy_reference
            ),
            note: weapon_note(spec),
        },
        geometry: GeometryParameters::Weapon(geometry),
        ship_class: None,
        hardpoints: Vec::new(),
        weapon: Some(WeaponModelMetadata {
            simulation_weapon_id: spec.simulation_weapon_id,
            compatible_hardpoint: spec.compatible_hardpoint,
            defense: spec.defense,
            mount: CatalogTransform::identity(),
            muzzle: CatalogTransform::new(Vec3::new(0.0, 0.0, muzzle_z), Quat::IDENTITY),
        }),
    }
}

fn weapon_note(spec: &WeaponSpec) -> &'static str {
    match spec.id {
        "fixed_pulse" => FIXED_PULSE_NOTE,
        "weapon.fixed_pulse_1.s.h40" => FIXED_H40_NOTE,
        "turret_pulse" => TURRET_PULSE_NOTE,
        "weapon.defense_pulse_1.m" => DEFENSE_MEDIUM_NOTE,
        _ => CONCEPT_WEAPON_NOTE,
    }
}

fn counts_of(hardpoints: &[HardpointMetadata]) -> HardpointCounts {
    let mut counts = HardpointCounts::default();
    for hardpoint in hardpoints {
        match hardpoint.kind {
            HardpointKind::Fixed => counts.fixed += 1,
            HardpointKind::Turret => counts.turret += 1,
            HardpointKind::Missile => counts.missile += 1,
            HardpointKind::Utility => counts.utility += 1,
            HardpointKind::External => counts.external += 1,
        }
    }
    counts
}

fn concept_hardpoints(spec: &ConceptShipSpec) -> Vec<HardpointMetadata> {
    let mut hardpoints = Vec::with_capacity(spec.counts.total());
    for (kind, count) in [
        (HardpointKind::Fixed, spec.counts.fixed),
        (HardpointKind::Turret, spec.counts.turret),
        (HardpointKind::Missile, spec.counts.missile),
        (HardpointKind::Utility, spec.counts.utility),
        (HardpointKind::External, spec.counts.external),
    ] {
        for index in 0..count {
            hardpoints.push(HardpointMetadata {
                id: format!("{}.{}.{}", spec.id, kind.as_str(), index),
                kind,
                local_position: concept_hardpoint_position(spec.geometry, kind, index, count),
                local_direction: Vec3::NEG_Z,
                transform_source: HardpointTransformSource::CatalogProposal,
                simulation_definition: None,
                alternative_kinds: if kind == HardpointKind::External {
                    EXTERNAL_ALTERNATIVES
                } else {
                    NO_ALTERNATIVE_KINDS
                },
            });
        }
    }
    hardpoints
}

fn concept_hardpoint_position(
    geometry: ShipGeometry,
    kind: HardpointKind,
    index: usize,
    count: usize,
) -> Vec3 {
    let side = if index % 2 == 0 { -1.0 } else { 1.0 };
    let row = (index / 2) as f32;
    let length = geometry.length;
    let width = geometry.body_width;
    let height = geometry.body_height;
    let carrier_deck = if geometry.role == ShipRole::Carrier {
        2.0
    } else {
        0.0
    };
    let dorsal = height * 0.72 + geometry.tail_height * 0.22 + carrier_deck;
    match kind {
        HardpointKind::Fixed if count == 1 => Vec3::new(0.0, -height * 0.15, -length * 0.38),
        HardpointKind::Fixed => Vec3::new(
            side * (width * 0.32 + row * 0.6),
            -height * 0.12,
            -length * 0.34 + row * 1.8,
        ),
        HardpointKind::Turret if count == 1 => Vec3::new(0.0, dorsal, 0.0),
        HardpointKind::Turret => Vec3::new(
            side * width * 0.30,
            dorsal + row * 0.9,
            -length * 0.08 + row * 2.2,
        ),
        HardpointKind::Missile => Vec3::new(
            side * (width * 0.58 + 0.8),
            -height * 0.05 + row * 0.8,
            length * 0.02 + row * 1.8,
        ),
        HardpointKind::Utility if count == 1 => {
            Vec3::new(width * 0.62, height * 0.20, length * 0.18)
        }
        HardpointKind::Utility => Vec3::new(
            side * (width * 0.60 + 1.0 + row * 0.35),
            height * 0.12 + (index / 2) as f32 % 2.0 * 0.9,
            length * 0.30 - row * 1.7,
        ),
        HardpointKind::External => Vec3::new(
            side * geometry.wing_span * 0.30,
            dorsal * 0.75,
            -length * 0.12 + row * length * 0.24,
        ),
    }
}

const fn m2_geometry(role: ShipRole) -> ShipGeometry {
    ShipGeometry {
        role,
        variant: 0,
        length: 28.0,
        body_width: 10.0,
        body_height: 10.0,
        nose_length: 28.0,
        wing_span: 26.0,
        wing_chord: 9.0,
        wing_sweep_radians: 0.0,
        tail_height: 8.0,
        engine_count: 2,
        engine_radius: 1.5,
        engine_length: 5.0,
        detail_count: 0,
    }
}

const fn concept_geometry(
    role: ShipRole,
    variant: u8,
    length: f32,
    body_width: f32,
    body_height: f32,
    detail_count: u8,
) -> ShipGeometry {
    let (wing_factor, chord_factor, sweep, nose_factor, tail_factor, engines) = match role {
        ShipRole::Shipyard => (2.0, 0.30, 0.0, 0.18, 0.50, 2),
        ShipRole::Fighter => (2.8, 0.26, 0.35, 0.48, 0.65, 2),
        ShipRole::Trader => (1.8, 0.36, 0.08, 0.22, 0.55, 2),
        ShipRole::Survey => (2.0, 0.30, 0.0, 0.28, 0.40, 2),
        ShipRole::Multirole => (2.3, 0.32, 0.15, 0.32, 0.55, 2),
        ShipRole::Frigate => (2.4, 0.34, 0.18, 0.36, 0.80, 3),
        ShipRole::Corvette => (2.5, 0.28, 0.28, 0.42, 0.60, 2),
        ShipRole::Gunboat => (2.2, 0.38, 0.10, 0.25, 0.45, 2),
        ShipRole::Tanker => (1.7, 0.42, 0.0, 0.18, 0.40, 2),
        ShipRole::Carrier => (3.0, 0.72, 0.0, 0.16, 0.35, 4),
        ShipRole::Destroyer => (2.5, 0.42, 0.12, 0.34, 0.85, 3),
        ShipRole::MineCountermeasure => (3.2, 0.40, 0.0, 0.25, 0.35, 2),
        ShipRole::M2Standard | ShipRole::M2Scout | ShipRole::M2Hauler => {
            (2.6, 0.32, 0.0, 1.0, 0.8, 2)
        }
    };
    ShipGeometry {
        role,
        variant,
        length,
        body_width,
        body_height,
        nose_length: length * nose_factor,
        wing_span: body_width * wing_factor,
        wing_chord: length * chord_factor,
        wing_sweep_radians: sweep,
        tail_height: body_height * tail_factor,
        engine_count: engines,
        engine_radius: body_width * 0.09,
        engine_length: length * 0.16,
        detail_count,
    }
}

fn weapon_geometry(
    family: WeaponFamily,
    size: WeaponSize,
    housing: WeaponHousing,
) -> WeaponGeometry {
    if family == WeaponFamily::FixedPulse
        && size == WeaponSize::Small
        && housing == WeaponHousing::H50
    {
        return WeaponGeometry {
            family,
            size,
            housing,
            body_dimensions: Vec3::new(1.4, 1.0, 4.0),
            barrel_length: 0.0,
            barrel_radius: 0.0,
            detail_count: 0,
        };
    }
    if family == WeaponFamily::TurretPulse
        && size == WeaponSize::Small
        && housing == WeaponHousing::H70
    {
        return WeaponGeometry {
            family,
            size,
            housing,
            body_dimensions: Vec3::new(1.2, 1.2, 5.0),
            barrel_length: 0.0,
            barrel_radius: 0.0,
            detail_count: 0,
        };
    }

    let (body, barrel_length, barrel_radius, base_details) = match family {
        WeaponFamily::FixedPulse => (Vec3::new(1.6, 1.1, 4.4), 1.8, 0.28, 1),
        WeaponFamily::TurretPulse => (Vec3::new(1.8, 1.4, 4.8), 2.0, 0.30, 2),
        WeaponFamily::DefensePulse => (Vec3::new(1.7, 1.3, 4.2), 1.8, 0.26, 2),
        WeaponFamily::Missile => (Vec3::new(2.4, 1.8, 5.0), 0.8, 0.45, 2),
        WeaponFamily::HeavyFixedEnergy => (Vec3::new(2.0, 1.6, 5.4), 3.0, 0.38, 2),
        WeaponFamily::HeavyFixedCannon => (Vec3::new(2.4, 1.8, 6.0), 3.8, 0.42, 2),
        WeaponFamily::MiningBeamFixed => (Vec3::new(1.8, 1.4, 4.0), 2.2, 0.50, 3),
        WeaponFamily::MiningBeamTurret => (Vec3::new(2.0, 1.6, 4.4), 2.4, 0.52, 3),
        WeaponFamily::PointDefense => (Vec3::new(1.4, 1.2, 3.2), 1.4, 0.18, 2),
    };
    let (scale, size_details) = match size {
        WeaponSize::Small => (0.8, 0),
        WeaponSize::Medium => (1.0, 1),
        WeaponSize::Large => (1.25, 2),
    };
    WeaponGeometry {
        family,
        size,
        housing,
        body_dimensions: body * scale,
        barrel_length: barrel_length * scale,
        barrel_radius: barrel_radius * scale,
        detail_count: base_details + size_details,
    }
}
