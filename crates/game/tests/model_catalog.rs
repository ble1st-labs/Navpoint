use bevy::{ecs::resource::IsResource, prelude::*};
use navpoint::model_catalog::{
    CatalogGeometryPart, CatalogGeometryRole, CatalogHardpoint, CatalogModelRoot, CatalogMuzzle,
    CatalogWeaponMount, DOCUMENTED_CONCEPT_CLASS_COUNT, DOCUMENTED_CONCEPT_SHIP_COUNT,
    DOCUMENTED_WEAPON_FAMILY_SIZE_COUNT, GeometryParameters, HardpointCounts, HardpointKind,
    HardpointTransformSource, ModelCatalogError, ModelCategory, ModelStatus, ShipRole,
    WeaponFamily, WeaponHousing, WeaponSize, catalog_entries, catalog_entry, despawn_catalog_model,
    spawn_catalog_model,
};
use navpoint_simulation::{
    FIXED_PULSE_WEAPON, HAULER_HARDPOINTS, HardpointDefinition, HardpointType, MINER_HARDPOINTS,
    SCOUT_HARDPOINTS, STANDARD_HARDPOINTS, TURRET_PULSE_WEAPON,
};
use std::collections::{BTreeSet, HashSet};

const SHIP_DOCUMENT: &str = include_str!("../../../docs/ship-concepts.md");
const LOADOUT_DOCUMENT: &str = include_str!("../../../docs/universal-loadouts.md");

const EXPECTED_CONCEPT_SHIPS: &[(&str, &str, u8, &str, &str, HardpointCounts)] = &[
    (
        "ship.concept.01.werft",
        "Werft",
        1,
        "bauschiff",
        "Bauschiff",
        HardpointCounts::ftmu(0, 2, 0, 4),
    ),
    (
        "ship.concept.02.reparaturwerft",
        "Reparaturwerft",
        2,
        "bauschiff",
        "Bauschiff",
        HardpointCounts::ftmu(0, 3, 0, 3),
    ),
    (
        "ship.concept.03.bergungswerft",
        "Bergungswerft",
        3,
        "bauschiff",
        "Bauschiff",
        HardpointCounts::ftmu(0, 2, 0, 4),
    ),
    (
        "ship.concept.04.sturmpfeil",
        "Sturmpfeil",
        4,
        "jaeger",
        "Jäger",
        HardpointCounts::ftmu(2, 0, 2, 0),
    ),
    (
        "ship.concept.05.pfeil",
        "Pfeil",
        5,
        "jaeger",
        "Jäger",
        HardpointCounts::ftmu(2, 0, 0, 0),
    ),
    (
        "ship.concept.06.spaehpfeil",
        "Spähpfeil",
        6,
        "jaeger",
        "Jäger",
        HardpointCounts::ftmu(1, 0, 0, 2),
    ),
    (
        "ship.concept.07.karawane",
        "Karawane",
        7,
        "haendler",
        "Händler",
        HardpointCounts::ftmu(0, 4, 0, 6),
    ),
    (
        "ship.concept.08.kontor",
        "Kontor",
        8,
        "haendler",
        "Händler",
        HardpointCounts::ftmu(0, 2, 0, 2),
    ),
    (
        "ship.concept.09.kurier",
        "Kurier",
        9,
        "haendler",
        "Händler",
        HardpointCounts::ftmu(0, 1, 0, 1),
    ),
    (
        "ship.concept.10.vermessungsstern",
        "Vermessungsstern",
        10,
        "schuerfschiff",
        "Schürfschiff",
        HardpointCounts::ftmu(0, 2, 0, 4),
    ),
    (
        "ship.concept.11.schuerfer",
        "Schürfer",
        11,
        "schuerfschiff",
        "Schürfschiff",
        HardpointCounts::ftmu(0, 2, 0, 3),
    ),
    (
        "ship.concept.12.gassammler",
        "Gassammler",
        12,
        "schuerfschiff",
        "Schürfschiff",
        HardpointCounts::ftmu(0, 2, 0, 3),
    ),
    (
        "ship.concept.13.wechselwerk",
        "Wechselwerk",
        13,
        "multiklass",
        "Multiklass",
        HardpointCounts::new(0, 0, 0, 0, 4),
    ),
    (
        "ship.concept.14.allrounder",
        "Allrounder",
        14,
        "multiklass",
        "Multiklass",
        HardpointCounts::ftmu(1, 2, 0, 3),
    ),
    (
        "ship.concept.15.dauerwache",
        "Dauerwache",
        15,
        "fregatte",
        "Fregatte",
        HardpointCounts::ftmu(2, 5, 0, 3),
    ),
    (
        "ship.concept.16.tiefenjaeger",
        "Tiefenjäger",
        16,
        "fregatte",
        "Fregatte",
        HardpointCounts::ftmu(2, 4, 2, 2),
    ),
    (
        "ship.concept.17.konvoischild",
        "Konvoischild",
        17,
        "fregatte",
        "Fregatte",
        HardpointCounts::ftmu(0, 6, 2, 2),
    ),
    (
        "ship.concept.18.kuestenschwarm",
        "Küstenschwarm",
        18,
        "korvette",
        "Korvette",
        HardpointCounts::ftmu(0, 2, 4, 1),
    ),
    (
        "ship.concept.19.kuestenspeer",
        "Küstenspeer",
        19,
        "korvette",
        "Korvette",
        HardpointCounts::ftmu(2, 2, 0, 1),
    ),
    (
        "ship.concept.20.tarnessel",
        "Tarnessel",
        20,
        "korvette",
        "Korvette",
        HardpointCounts::ftmu(1, 2, 0, 2),
    ),
    (
        "ship.concept.21.glaskanne",
        "Glaskanne",
        21,
        "kanonenboot",
        "Kanonenboot",
        HardpointCounts::ftmu(4, 1, 2, 0),
    ),
    (
        "ship.concept.22.salve",
        "Salve",
        22,
        "kanonenboot",
        "Kanonenboot",
        HardpointCounts::ftmu(0, 1, 6, 0),
    ),
    (
        "ship.concept.23.aussenpostentank",
        "Außenpostentank",
        23,
        "tankschiff",
        "Tankschiff",
        HardpointCounts::ftmu(0, 3, 0, 6),
    ),
    (
        "ship.concept.24.tanker",
        "Tanker",
        24,
        "tankschiff",
        "Tankschiff",
        HardpointCounts::ftmu(0, 4, 0, 4),
    ),
    (
        "ship.concept.25.kronentraeger",
        "Kronenträger",
        25,
        "traeger",
        "Träger",
        HardpointCounts::ftmu(0, 8, 0, 8),
    ),
    (
        "ship.concept.26.landungsfalke",
        "Landungsfalke",
        26,
        "traeger",
        "Träger",
        HardpointCounts::ftmu(0, 6, 0, 6),
    ),
    (
        "ship.concept.27.luftschild",
        "Luftschild",
        27,
        "zerstoerer",
        "Zerstörer",
        HardpointCounts::ftmu(2, 8, 4, 2),
    ),
    (
        "ship.concept.28.sturmgeleit",
        "Sturmgeleit",
        28,
        "zerstoerer",
        "Zerstörer",
        HardpointCounts::ftmu(4, 6, 2, 2),
    ),
    (
        "ship.concept.29.minengeleit",
        "Minengeleit",
        29,
        "minenabwehr",
        "Minenabwehr",
        HardpointCounts::ftmu(0, 4, 0, 4),
    ),
    (
        "ship.concept.30.minenjaeger",
        "Minenjäger",
        30,
        "minenabwehr",
        "Minenabwehr",
        HardpointCounts::ftmu(0, 2, 0, 4),
    ),
];

const WEAPON_FAMILIES: &[WeaponFamily] = &[
    WeaponFamily::FixedPulse,
    WeaponFamily::TurretPulse,
    WeaponFamily::DefensePulse,
    WeaponFamily::Missile,
    WeaponFamily::HeavyFixedEnergy,
    WeaponFamily::HeavyFixedCannon,
    WeaponFamily::MiningBeamFixed,
    WeaponFamily::MiningBeamTurret,
    WeaponFamily::PointDefense,
];

fn normalized(source: &str) -> String {
    source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

// Bevy 0.20 stores each resource on its own entity. Model cleanup assertions
// intentionally exclude those persistent resource entities, not model children.
fn non_resource_entity_count(world: &World) -> usize {
    world
        .iter_entities()
        .filter(|entity| entity.get::<IsResource>().is_none())
        .count()
}

fn leftover_entities(world: &World) -> Vec<String> {
    world
        .iter_entities()
        .filter(|entity| entity.get::<IsResource>().is_none())
        .map(|entity| {
            let id = entity.id();
            let components = world
                .inspect_entity(id)
                .map(|components| {
                    components
                        .map(|(_, info)| format!("{:?}", info.name()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            format!("{id:?}: {components:?}")
        })
        .collect()
}

fn descendants(world: &World, root: Entity) -> Vec<Entity> {
    fn visit(world: &World, entity: Entity, output: &mut Vec<Entity>) {
        output.push(entity);
        if let Some(children) = world.get::<Children>(entity) {
            for child in children.iter() {
                visit(world, child, output);
            }
        }
    }

    let mut output = Vec::new();
    visit(world, root, &mut output);
    output
}

fn entities_with<T: Component>(world: &World, entities: &[Entity]) -> Vec<Entity> {
    entities
        .iter()
        .copied()
        .filter(|entity| world.get::<T>(*entity).is_some())
        .collect()
}

fn geometry_roles(world: &World, entities: &[Entity]) -> Vec<CatalogGeometryRole> {
    entities
        .iter()
        .filter_map(|entity| world.get::<CatalogGeometryPart>(*entity))
        .map(|part| part.role)
        .collect()
}

fn assert_real_low_poly_meshes(world: &World, entities: &[Entity], entry_id: &str) {
    let meshes = world.resource::<Assets<Mesh>>();
    let mut mesh_count = 0;
    for entity in entities {
        let Some(mesh) = world.get::<Mesh3d>(*entity) else {
            continue;
        };
        let asset = meshes
            .get(&mesh.0)
            .unwrap_or_else(|| panic!("missing mesh asset for {} on {entity}", entry_id));
        let vertices = asset.count_vertices();
        assert!(
            (3..=128).contains(&vertices),
            "{} has non-low-poly/empty mesh with {vertices} vertices",
            entry_id
        );
        assert!(
            asset.indices().is_some_and(|indices| !indices.is_empty()),
            "{} has a mesh without indices",
            entry_id
        );
        mesh_count += 1;
    }
    assert!(mesh_count > 0, "{} spawned no real meshes", entry_id);
}

fn expected_weapon_mount(family: WeaponFamily) -> HardpointKind {
    match family {
        WeaponFamily::FixedPulse
        | WeaponFamily::HeavyFixedEnergy
        | WeaponFamily::HeavyFixedCannon
        | WeaponFamily::MiningBeamFixed => HardpointKind::Fixed,
        WeaponFamily::TurretPulse
        | WeaponFamily::DefensePulse
        | WeaponFamily::MiningBeamTurret
        | WeaponFamily::PointDefense => HardpointKind::Turret,
        WeaponFamily::Missile => HardpointKind::Missile,
    }
}

#[test]
fn concept_ship_source_coverage_counts_and_classes_are_complete() {
    assert_eq!(EXPECTED_CONCEPT_SHIPS.len(), DOCUMENTED_CONCEPT_SHIP_COUNT);
    let entries = catalog_entries()
        .iter()
        .filter(|entry| {
            entry.status == ModelStatus::Concept && entry.category == ModelCategory::Ship
        })
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), DOCUMENTED_CONCEPT_SHIP_COUNT);
    let normalized_ships = normalized(SHIP_DOCUMENT);
    let normalized_loadouts = normalized(LOADOUT_DOCUMENT);
    let mut classes = BTreeSet::new();

    for (id, name, number, class_id, class_name, counts) in EXPECTED_CONCEPT_SHIPS {
        let entry = catalog_entry(id).unwrap_or_else(|| panic!("missing concept ship {id}"));
        assert_eq!(entry.display_name, *name);
        assert_eq!(entry.category, ModelCategory::Ship);
        assert_eq!(entry.status, ModelStatus::Concept);
        assert_eq!(entry.hardpoint_counts(), *counts, "{id}");
        let class = entry.ship_class.as_ref().expect("ship class metadata");
        assert_eq!(class.id, *class_id);
        assert_eq!(class.display_name, *class_name);
        assert_eq!(class.physical_counts, *counts);
        classes.insert(class.id);
        assert!(SHIP_DOCUMENT.contains(name), "ship source lacks {name}");
        assert!(
            LOADOUT_DOCUMENT.contains(name),
            "loadout source lacks {name}"
        );
        assert!(entry.source.reference.contains("docs/ship-concepts.md"));
        assert!(
            entry
                .source
                .reference
                .contains("docs/universal-loadouts.md")
        );

        if *number == 13 {
            assert!(normalized_ships.contains("4universelleexternePlätze"));
            assert_eq!(class.configurations.len(), 2);
            assert_eq!(class.configurations[0].id, "fixed");
            assert_eq!(
                class.configurations[0].counts,
                HardpointCounts::ftmu(4, 0, 0, 0)
            );
            assert_eq!(class.configurations[1].id, "rotating");
            assert_eq!(
                class.configurations[1].counts,
                HardpointCounts::ftmu(0, 4, 0, 0)
            );
            assert!(entry.hardpoints.iter().all(|hardpoint| {
                hardpoint.kind == HardpointKind::External
                    && hardpoint.alternative_kinds == [HardpointKind::Fixed, HardpointKind::Turret]
            }));
        } else {
            let ship_cell = normalized(&format!(
                "**Hardpoints:** `{}F · {}T · {}M · {}U`",
                counts.fixed, counts.turret, counts.missile, counts.utility
            ));
            let loadout_cell = normalized(&format!(
                "| {:02} – {} | {}F·{}T·{}M·{}U |",
                number, name, counts.fixed, counts.turret, counts.missile, counts.utility
            ));
            assert!(
                normalized_ships.contains(&ship_cell),
                "ship HP cell mismatch for {id}"
            );
            assert!(
                normalized_loadouts.contains(&loadout_cell),
                "loadout HP cell mismatch for {id}: {}",
                loadout_cell
            );
            assert_eq!(class.configurations.len(), 1);
            assert_eq!(class.configurations[0].id, "default");
            assert_eq!(class.configurations[0].counts, *counts);
        }

        for hardpoint in &entry.hardpoints {
            if *number != 11 {
                assert_eq!(
                    hardpoint.transform_source,
                    HardpointTransformSource::CatalogProposal
                );
                assert!(hardpoint.simulation_definition.is_none());
            }
            assert!(hardpoint.local_position.is_finite());
            assert!(hardpoint.local_direction.is_finite());
            assert!(hardpoint.local_direction.length_squared() > 0.0);
        }
    }

    assert_eq!(classes.len(), DOCUMENTED_CONCEPT_CLASS_COUNT);
    assert_eq!(
        classes,
        [
            "bauschiff",
            "jaeger",
            "haendler",
            "schuerfschiff",
            "multiklass",
            "fregatte",
            "korvette",
            "kanonenboot",
            "tankschiff",
            "traeger",
            "zerstoerer",
            "minenabwehr",
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn m2_ship_entries_reference_exact_simulation_hardpoints() {
    let cases: &[(
        &str,
        &str,
        &[HardpointDefinition],
        HardpointCounts,
        ShipRole,
    )] = &[
        (
            "ship.m2.standard",
            "STANDARD_HARDPOINTS",
            STANDARD_HARDPOINTS,
            HardpointCounts::ftmu(2, 1, 0, 0),
            ShipRole::M2Standard,
        ),
        (
            "ship.m2.scout",
            "SCOUT_HARDPOINTS",
            SCOUT_HARDPOINTS,
            HardpointCounts::ftmu(1, 1, 0, 0),
            ShipRole::M2Scout,
        ),
        (
            "ship.m2.hauler",
            "HAULER_HARDPOINTS",
            HAULER_HARDPOINTS,
            HardpointCounts::ftmu(0, 3, 0, 0),
            ShipRole::M2Hauler,
        ),
    ];

    for (id, definitions_name, definitions, counts, role) in cases {
        let entry = catalog_entry(id).expect("M2 ship entry");
        assert_eq!(entry.status, ModelStatus::Implemented);
        assert_eq!(entry.hardpoint_counts(), *counts);
        assert_eq!(entry.ship_class.as_ref().unwrap().physical_counts, *counts);
        assert_eq!(entry.ship_geometry().unwrap().role, *role);
        assert!(entry.source.reference.contains(definitions_name));
        assert_eq!(entry.hardpoints.len(), definitions.len());
        let geometry = entry.ship_geometry().unwrap();
        assert_eq!(geometry.length, 28.0);
        assert_eq!(geometry.wing_span, 26.0);
        assert_eq!(geometry.wing_chord, 9.0);
        assert_eq!(geometry.tail_height, 8.0);
        assert_eq!(geometry.engine_count, 2);
        assert_eq!(geometry.engine_radius, 1.5);
        assert_eq!(geometry.engine_length, 5.0);

        for (actual, expected) in entry.hardpoints.iter().zip(definitions.iter()) {
            assert!(std::ptr::eq(
                actual.simulation_definition.unwrap(),
                expected
            ));
            assert_eq!(actual.id, expected.id);
            assert_eq!(actual.local_position, expected.local_position);
            assert_eq!(actual.local_direction, expected.local_direction);
            assert_eq!(
                actual.transform_source,
                HardpointTransformSource::SimulationDefinition
            );
            let expected_kind = match expected.hardpoint_type {
                HardpointType::FixedForward => HardpointKind::Fixed,
                HardpointType::RotatingTurret => HardpointKind::Turret,
                HardpointType::External if expected.rotation_speed > 0.0 => HardpointKind::Turret,
                HardpointType::External => HardpointKind::Fixed,
                HardpointType::Utility => HardpointKind::Utility,
            };
            assert_eq!(actual.kind, expected_kind);
        }
    }

    assert_eq!(catalog_entry("standard").unwrap().id, "ship.m2.standard");
    assert_eq!(catalog_entry("scout").unwrap().id, "ship.m2.scout");
    assert_eq!(catalog_entry("hauler").unwrap().id, "ship.m2.hauler");
}

#[test]
fn schuerfer_catalog_hardpoints_reference_exact_miner_definitions() {
    let entry = catalog_entry("ship.concept.11.schuerfer").expect("Schürfer entry");
    assert_eq!(entry.status, ModelStatus::Concept);
    assert!(entry.source.reference.contains("MINER_HARDPOINTS"));
    assert!(!entry.source.reference.contains("MINER_SHIP_CLASS /"));
    assert_eq!(entry.hardpoints.len(), MINER_HARDPOINTS.len());
    let expected_counts = HardpointCounts::ftmu(0, 2, 0, 3);
    assert_eq!(entry.hardpoint_counts(), expected_counts);
    let class = entry
        .ship_class
        .as_ref()
        .expect("miner ship class metadata");
    assert_eq!(class.physical_counts, expected_counts);
    assert_eq!(class.configurations.len(), 1);
    assert_eq!(class.configurations[0].id, "default");
    assert_eq!(class.configurations[0].counts, expected_counts);
    assert!(class.configurations[0].note.contains("MINER_HARDPOINTS"));
    assert!(!class.configurations[0].note.contains("Katalogvorschläge"));
    assert_eq!(class.id, "schuerfschiff");
    assert_eq!(class.display_name, "Schürfschiff");

    for (actual, expected) in entry.hardpoints.iter().zip(MINER_HARDPOINTS.iter()) {
        assert!(std::ptr::eq(
            actual.simulation_definition.unwrap(),
            expected
        ));
        assert_eq!(actual.id, expected.id);
        assert_eq!(actual.local_position, expected.local_position);
        assert_eq!(actual.local_direction, expected.local_direction);
        assert_eq!(
            actual.transform_source,
            HardpointTransformSource::SimulationDefinition
        );
        assert!(actual.alternative_kinds.is_empty());
        let expected_kind = match expected.hardpoint_type {
            HardpointType::FixedForward => HardpointKind::Fixed,
            HardpointType::RotatingTurret => HardpointKind::Turret,
            HardpointType::External if expected.rotation_speed > 0.0 => HardpointKind::Turret,
            HardpointType::External => HardpointKind::Fixed,
            HardpointType::Utility => HardpointKind::Utility,
        };
        assert_eq!(actual.kind, expected_kind);
    }
}

#[test]
fn weapon_source_coverage_includes_every_family_size_and_h40() {
    let weapons = catalog_entries()
        .iter()
        .filter(|entry| entry.category == ModelCategory::Weapon)
        .collect::<Vec<_>>();
    assert_eq!(
        WEAPON_FAMILIES.len() * 3,
        DOCUMENTED_WEAPON_FAMILY_SIZE_COUNT
    );
    assert_eq!(weapons.len(), DOCUMENTED_WEAPON_FAMILY_SIZE_COUNT + 1);
    let mut model_keys = HashSet::new();

    for family in WEAPON_FAMILIES {
        assert!(LOADOUT_DOCUMENT.contains(family.document_name()));
        for size in [WeaponSize::Small, WeaponSize::Medium, WeaponSize::Large] {
            let matching = weapons
                .iter()
                .filter(|entry| {
                    let geometry = entry.weapon_geometry().unwrap();
                    geometry.family == *family && geometry.size == size
                })
                .collect::<Vec<_>>();
            let expected_models =
                if *family == WeaponFamily::FixedPulse && size == WeaponSize::Small {
                    2
                } else {
                    1
                };
            assert_eq!(
                matching.len(),
                expected_models,
                "wrong model count for {} {}",
                family.document_name(),
                size.as_str()
            );
            for entry in matching {
                let geometry = entry.weapon_geometry().unwrap();
                let metadata = entry.weapon.unwrap();
                assert!(model_keys.insert((geometry.family, geometry.size, geometry.housing)));
                assert_eq!(
                    metadata.compatible_hardpoint,
                    expected_weapon_mount(*family)
                );
                assert_eq!(
                    metadata.defense,
                    matches!(
                        *family,
                        WeaponFamily::DefensePulse | WeaponFamily::PointDefense
                    )
                );
                assert!(entry.source.reference.contains(family.document_name()));
                assert!(entry.source.reference.contains(size.as_str()));
                assert!(entry.hardpoints.is_empty());
                assert!(entry.ship_class.is_none());
                assert!(metadata.mount.forward().distance(Vec3::NEG_Z) < 1e-6);
                assert!(metadata.muzzle.forward().distance(Vec3::NEG_Z) < 1e-6);
                assert!(metadata.muzzle.translation.z < 0.0);
                let expected_status = match entry.id {
                    "fixed_pulse" | "turret_pulse" => ModelStatus::Implemented,
                    _ => ModelStatus::Concept,
                };
                assert_eq!(entry.status, expected_status, "{}", entry.id);
            }
        }
    }
    assert_eq!(model_keys.len(), weapons.len());

    let fixed_small = weapons
        .iter()
        .filter(|entry| {
            let geometry = entry.weapon_geometry().unwrap();
            geometry.family == WeaponFamily::FixedPulse && geometry.size == WeaponSize::Small
        })
        .map(|entry| entry.weapon_geometry().unwrap().housing)
        .collect::<HashSet<_>>();
    assert_eq!(
        fixed_small,
        HashSet::from([WeaponHousing::H40, WeaponHousing::H50])
    );

    let fixed = catalog_entry("fixed_pulse").unwrap();
    assert_eq!(fixed.id, "fixed_pulse");
    assert_eq!(
        fixed.weapon.unwrap().simulation_weapon_id,
        Some(FIXED_PULSE_WEAPON.id)
    );
    assert_eq!(
        catalog_entry("weapon.fixed_pulse_1.s").unwrap().id,
        "fixed_pulse"
    );
    assert_eq!(
        fixed.weapon_geometry().unwrap().body_dimensions,
        Vec3::new(1.4, 1.0, 4.0)
    );
    assert_eq!(fixed.weapon_geometry().unwrap().barrel_length, 0.0);
    let turret = catalog_entry("turret_pulse").unwrap();
    assert_eq!(
        turret.weapon.unwrap().simulation_weapon_id,
        Some(TURRET_PULSE_WEAPON.id)
    );
    assert_eq!(
        catalog_entry("weapon.turret_pulse_1.s").unwrap().id,
        "turret_pulse"
    );
    assert_eq!(
        turret.weapon_geometry().unwrap().body_dimensions,
        Vec3::new(1.2, 1.2, 5.0)
    );
    assert_eq!(turret.weapon_geometry().unwrap().barrel_length, 0.0);
    assert_eq!(
        catalog_entry("fixed_pulse").unwrap().id,
        catalog_entry("fixed_pulse_module").unwrap().id
    );
    assert_eq!(
        catalog_entry("turret_pulse").unwrap().id,
        catalog_entry("turret_pulse_module").unwrap().id
    );
    assert!(catalog_entry("station_defense").is_none());
}

#[test]
fn canonical_ids_aliases_hardpoint_ids_and_entry_invariants_are_unique() {
    let entries = catalog_entries();
    assert_eq!(entries.len(), 61);
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.category == ModelCategory::Ship)
            .count(),
        33
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.category == ModelCategory::Weapon)
            .count(),
        28
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.status == ModelStatus::Implemented)
            .count(),
        5
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.status == ModelStatus::Concept)
            .count(),
        56
    );

    let canonical = entries
        .iter()
        .map(|entry| entry.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(canonical.len(), entries.len());
    let mut aliases = BTreeSet::new();
    let mut hardpoint_ids = BTreeSet::new();
    for entry in entries {
        assert!(!entry.id.is_empty());
        assert!(!entry.display_name.is_empty());
        assert!(!entry.source.reference.is_empty());
        assert!(!entry.source.note.is_empty());
        assert!(catalog_entry(entry.id).is_some_and(|found| std::ptr::eq(found, entry)));
        for alias in entry.aliases {
            assert!(
                !canonical.contains(alias),
                "alias collides with canonical ID: {alias}"
            );
            assert!(aliases.insert(*alias), "duplicate alias: {alias}");
            assert!(catalog_entry(alias).is_some_and(|found| std::ptr::eq(found, entry)));
        }
        for hardpoint in &entry.hardpoints {
            assert!(
                hardpoint_ids.insert(hardpoint.id.as_str()),
                "duplicate hardpoint ID: {}",
                hardpoint.id
            );
        }
        for (index, hardpoint) in entry.hardpoints.iter().enumerate() {
            for other in &entry.hardpoints[..index] {
                assert!(
                    hardpoint.local_position.distance(other.local_position) > 1e-4,
                    "stacked hardpoint markers in {}: {} and {}",
                    entry.id,
                    hardpoint.id,
                    other.id
                );
            }
        }

        match (&entry.geometry, entry.category) {
            (GeometryParameters::Ship(geometry), ModelCategory::Ship) => {
                assert!(entry.ship_class.is_some());
                assert!(entry.weapon.is_none());
                assert!(geometry.length > 0.0 && geometry.length.is_finite());
                assert!(geometry.body_width > 0.0 && geometry.body_width.is_finite());
                assert!(geometry.body_height > 0.0 && geometry.body_height.is_finite());
                assert!(geometry.nose_length > 0.0 && geometry.nose_length <= geometry.length);
                assert!(geometry.wing_span >= geometry.body_width);
                assert!(geometry.wing_chord > 0.0 && geometry.wing_chord.is_finite());
                assert!(geometry.engine_count > 0);
                assert!(geometry.engine_radius > 0.0 && geometry.engine_radius.is_finite());
                assert!(geometry.engine_length > 0.0 && geometry.engine_length.is_finite());
                assert_eq!(
                    entry.ship_class.as_ref().unwrap().physical_counts,
                    entry.hardpoint_counts()
                );
            }
            (GeometryParameters::Weapon(geometry), ModelCategory::Weapon) => {
                assert!(entry.ship_class.is_none());
                assert!(entry.weapon.is_some());
                assert!(entry.hardpoints.is_empty());
                assert!(geometry.body_dimensions.is_finite());
                assert!(geometry.body_dimensions.cmpgt(Vec3::ZERO).all());
                assert!(geometry.barrel_length >= 0.0 && geometry.barrel_length.is_finite());
                assert!(geometry.barrel_radius >= 0.0 && geometry.barrel_radius.is_finite());
                if geometry.barrel_length > 0.0 {
                    assert!(geometry.barrel_radius > 0.0);
                }
            }
            _ => panic!("category/geometry mismatch for {}", entry.id),
        }
    }
    assert!(catalog_entry("not.a.catalog.model").is_none());
}

#[test]
fn every_entry_spawns_real_geometry_and_ships_have_only_visible_hardpoint_markers() {
    let mut world = World::new();
    for entry in catalog_entries() {
        let root = spawn_catalog_model(&mut world, entry.id, Transform::default())
            .unwrap_or_else(|error| panic!("spawn {}: {error}", entry.id));
        assert!(std::ptr::eq(
            world.get::<CatalogModelRoot>(root).unwrap().entry,
            entry
        ));
        let entities = descendants(&world, root);
        assert_real_low_poly_meshes(&world, &entities, entry.id);
        let roles = geometry_roles(&world, &entities);

        match entry.category {
            ModelCategory::Ship => {
                assert!(
                    roles.contains(&CatalogGeometryRole::ShipHull),
                    "{}",
                    entry.id
                );
                assert!(
                    !roles.contains(&CatalogGeometryRole::WeaponBody),
                    "{}",
                    entry.id
                );
                assert!(
                    !roles.contains(&CatalogGeometryRole::WeaponDetail),
                    "{}",
                    entry.id
                );
                assert!(entities_with::<CatalogWeaponMount>(&world, &entities).is_empty());
                assert!(entities_with::<CatalogMuzzle>(&world, &entities).is_empty());
                let spawned_hardpoints = entities_with::<CatalogHardpoint>(&world, &entities);
                assert_eq!(
                    spawned_hardpoints.len(),
                    entry.hardpoints.len(),
                    "{}",
                    entry.id
                );
                for hardpoint_entity in spawned_hardpoints {
                    let hardpoint = world.get::<CatalogHardpoint>(hardpoint_entity).unwrap();
                    let expected = entry
                        .hardpoints
                        .iter()
                        .find(|candidate| candidate.id == hardpoint.definition.id)
                        .unwrap();
                    assert!(std::ptr::eq(hardpoint.definition, expected));
                    assert_eq!(
                        world.get::<ChildOf>(hardpoint_entity).unwrap().parent(),
                        root
                    );
                    let transform = world.get::<Transform>(hardpoint_entity).unwrap();
                    assert_eq!(transform.translation, expected.local_position);
                    let direction = transform.rotation * Vec3::NEG_Z;
                    assert!(direction.distance(expected.local_direction.normalize()) < 1e-5);
                    let marker = hardpoint.marker;
                    assert!(entities.contains(&marker));
                    assert_eq!(
                        world.get::<ChildOf>(marker).unwrap().parent(),
                        hardpoint_entity
                    );
                    assert_eq!(world.get::<Visibility>(marker), Some(&Visibility::Visible));
                    assert!(world.get::<Mesh3d>(marker).is_some());
                    assert_eq!(
                        world.get::<CatalogGeometryPart>(marker).unwrap().role,
                        CatalogGeometryRole::HardpointMarker
                    );
                }
            }
            ModelCategory::Weapon => {
                assert!(
                    roles.contains(&CatalogGeometryRole::WeaponBody),
                    "{}",
                    entry.id
                );
                assert!(!roles.contains(&CatalogGeometryRole::ShipHull));
                assert!(!roles.contains(&CatalogGeometryRole::ShipDetail));
                assert!(!roles.contains(&CatalogGeometryRole::HardpointMarker));
                assert!(entities_with::<CatalogHardpoint>(&world, &entities).is_empty());
            }
        }

        let removed = despawn_catalog_model(&mut world, root).unwrap();
        assert_eq!(removed, entities.len());
        assert!(
            entities
                .iter()
                .all(|entity| !world.entities().contains(*entity))
        );
    }
    assert_eq!(
        non_resource_entity_count(&world),
        0,
        "{:#?}",
        leftover_entities(&world)
    );
}

#[test]
fn spawned_m2_hardpoint_transforms_match_simulation_and_ignore_default_weapons() {
    let mut world = World::new();
    for (id, definitions) in [
        ("ship.m2.standard", STANDARD_HARDPOINTS),
        ("ship.m2.scout", SCOUT_HARDPOINTS),
        ("ship.m2.hauler", HAULER_HARDPOINTS),
    ] {
        let root = spawn_catalog_model(&mut world, id, Transform::default()).unwrap();
        let entities = descendants(&world, root);
        for definition in definitions {
            let hardpoint_entity = entities
                .iter()
                .copied()
                .find(|entity| {
                    world
                        .get::<CatalogHardpoint>(*entity)
                        .is_some_and(|hardpoint| hardpoint.definition.id == definition.id)
                })
                .unwrap_or_else(|| panic!("missing spawned hardpoint {}", definition.id));
            let hardpoint = world.get::<CatalogHardpoint>(hardpoint_entity).unwrap();
            assert!(std::ptr::eq(
                hardpoint.definition.simulation_definition.unwrap(),
                definition
            ));
            let transform = world.get::<Transform>(hardpoint_entity).unwrap();
            assert_eq!(transform.translation, definition.local_position);
            assert!((transform.rotation * Vec3::NEG_Z).distance(definition.local_direction) < 1e-6);
            assert_eq!(
                world.get::<Visibility>(hardpoint.marker),
                Some(&Visibility::Visible)
            );
        }
        assert!(!geometry_roles(&world, &entities).contains(&CatalogGeometryRole::WeaponBody));
        assert!(!geometry_roles(&world, &entities).contains(&CatalogGeometryRole::WeaponDetail));
        despawn_catalog_model(&mut world, root).unwrap();
    }
}

#[test]
fn weapons_spawn_independently_with_explicit_mount_and_canonical_muzzle() {
    let mut world = World::new();
    let root_transform =
        Transform::from_xyz(10.0, 20.0, 30.0).with_rotation(Quat::from_rotation_y(0.4));
    for entry in catalog_entries()
        .iter()
        .filter(|entry| entry.category == ModelCategory::Weapon)
    {
        let root = spawn_catalog_model(&mut world, entry.id, root_transform).unwrap();
        assert!(world.get::<ChildOf>(root).is_none());
        assert_eq!(world.get::<Transform>(root), Some(&root_transform));
        let entities = descendants(&world, root);
        let mounts = entities_with::<CatalogWeaponMount>(&world, &entities);
        let muzzles = entities_with::<CatalogMuzzle>(&world, &entities);
        assert_eq!(mounts.len(), 1, "{}", entry.id);
        assert_eq!(muzzles.len(), 1, "{}", entry.id);
        let mount = mounts[0];
        let muzzle = muzzles[0];
        let metadata = entry.weapon.unwrap();
        assert_eq!(world.get::<ChildOf>(mount).unwrap().parent(), root);
        assert_eq!(world.get::<ChildOf>(muzzle).unwrap().parent(), mount);
        assert_eq!(
            world.get::<Transform>(mount),
            Some(&metadata.mount.to_transform())
        );
        assert_eq!(
            world.get::<Transform>(muzzle),
            Some(&metadata.muzzle.to_transform())
        );
        let muzzle_transform = world.get::<Transform>(muzzle).unwrap();
        assert!((muzzle_transform.rotation * Vec3::NEG_Z).distance(Vec3::NEG_Z) < 1e-6);
        assert!(entities_with::<CatalogHardpoint>(&world, &entities).is_empty());
        despawn_catalog_model(&mut world, root).unwrap();
    }
}

#[test]
fn spawn_despawn_aliases_errors_and_independent_roots_behave() {
    let mut world = World::new();
    assert_eq!(
        spawn_catalog_model(&mut world, "missing", Transform::default()).unwrap_err(),
        ModelCatalogError::UnknownModelId("missing".to_owned())
    );
    assert_eq!(
        non_resource_entity_count(&world),
        0,
        "{:#?}",
        leftover_entities(&world)
    );
    let unrelated = world.spawn_empty().id();
    assert_eq!(
        despawn_catalog_model(&mut world, unrelated).unwrap_err(),
        ModelCatalogError::NotCatalogRoot(unrelated)
    );
    assert!(world.entities().contains(unrelated));

    let ship = spawn_catalog_model(
        &mut world,
        "ship.standard",
        Transform::from_xyz(1.0, 2.0, 3.0),
    )
    .unwrap();
    let weapon = spawn_catalog_model(
        &mut world,
        "weapon.fixed_pulse_1.s",
        Transform::from_xyz(4.0, 5.0, 6.0),
    )
    .unwrap();
    assert_eq!(
        world.get::<CatalogModelRoot>(ship).unwrap().entry.id,
        "ship.m2.standard"
    );
    assert_eq!(
        world.get::<CatalogModelRoot>(weapon).unwrap().entry.id,
        "fixed_pulse"
    );
    let ship_entities = descendants(&world, ship);
    let weapon_entities = descendants(&world, weapon);
    assert_eq!(
        despawn_catalog_model(&mut world, ship).unwrap(),
        ship_entities.len()
    );
    assert!(
        ship_entities
            .iter()
            .all(|entity| !world.entities().contains(*entity))
    );
    assert!(
        weapon_entities
            .iter()
            .all(|entity| world.entities().contains(*entity))
    );
    assert!(world.entities().contains(unrelated));
    assert_eq!(
        despawn_catalog_model(&mut world, ship).unwrap_err(),
        ModelCatalogError::NotCatalogRoot(ship)
    );
    assert_eq!(
        despawn_catalog_model(&mut world, weapon).unwrap(),
        weapon_entities.len()
    );
    assert!(
        weapon_entities
            .iter()
            .all(|entity| !world.entities().contains(*entity))
    );
    world.despawn(unrelated);
    assert_eq!(
        non_resource_entity_count(&world),
        0,
        "{:#?}",
        leftover_entities(&world)
    );
}

#[test]
fn implemented_and_concept_status_notes_are_explicit() {
    for entry in catalog_entries() {
        match entry.status {
            ModelStatus::Implemented => {
                assert!(entry.source.note.contains("M2"), "{}", entry.id);
                assert!(matches!(
                    entry.id,
                    "ship.m2.standard"
                        | "ship.m2.scout"
                        | "ship.m2.hauler"
                        | "fixed_pulse"
                        | "turret_pulse"
                ));
            }
            ModelStatus::Concept => {
                assert!(entry.source.note.contains("Concept"), "{}", entry.id);
                if entry.category == ModelCategory::Ship {
                    let simulation_hardpoints = entry
                        .hardpoints
                        .iter()
                        .filter(|hardpoint| hardpoint.simulation_definition.is_some())
                        .count();
                    if entry.id == "ship.concept.11.schuerfer" {
                        assert_eq!(simulation_hardpoints, MINER_HARDPOINTS.len());
                        assert!(entry.source.note.contains("MINER_HARDPOINTS"));
                    } else {
                        assert_eq!(simulation_hardpoints, 0, "{}", entry.id);
                    }
                }
            }
        }
    }
}
