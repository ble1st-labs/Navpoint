use super::*;
use bevy::mesh::{ConeMeshBuilder, CylinderMeshBuilder, MeshBuilder};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Resource, Clone)]
struct CatalogMaterials {
    implemented_hull: Handle<StandardMaterial>,
    concept_hull: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
    engine: Handle<StandardMaterial>,
    weapon: Handle<StandardMaterial>,
    weapon_dark: Handle<StandardMaterial>,
    fixed_marker: Handle<StandardMaterial>,
    turret_marker: Handle<StandardMaterial>,
    missile_marker: Handle<StandardMaterial>,
    utility_marker: Handle<StandardMaterial>,
    external_marker: Handle<StandardMaterial>,
}

pub(crate) fn spawn_entry(
    world: &mut World,
    entry: &'static ModelCatalogEntry,
    transform: Transform,
) -> Entity {
    let materials = catalog_materials(world);
    let root = world
        .spawn((CatalogModelRoot { entry }, transform, Visibility::Visible))
        .id();
    match entry.geometry {
        GeometryParameters::Ship(ship) => spawn_ship(world, root, entry, ship, &materials),
        GeometryParameters::Weapon(weapon) => {
            spawn_weapon(world, root, entry, weapon, &materials);
        }
    }
    root
}

fn catalog_materials(world: &mut World) -> CatalogMaterials {
    if let Some(materials) = world.get_resource::<CatalogMaterials>() {
        return materials.clone();
    }
    let materials = {
        let mut assets = world.resource_mut::<Assets<StandardMaterial>>();
        CatalogMaterials {
            implemented_hull: material(&mut assets, Color::srgb(0.12, 0.32, 0.48), false),
            concept_hull: material(&mut assets, Color::srgb(0.30, 0.22, 0.46), false),
            dark: material(&mut assets, Color::srgb(0.045, 0.065, 0.10), false),
            accent: material(&mut assets, Color::srgb(0.20, 0.65, 0.78), false),
            engine: material(&mut assets, Color::srgb(0.35, 0.85, 1.0), true),
            weapon: material(&mut assets, Color::srgb(0.62, 0.43, 0.18), false),
            weapon_dark: material(&mut assets, Color::srgb(0.12, 0.14, 0.17), false),
            fixed_marker: material(&mut assets, Color::srgb(1.0, 0.62, 0.16), true),
            turret_marker: material(&mut assets, Color::srgb(0.25, 1.0, 0.60), true),
            missile_marker: material(&mut assets, Color::srgb(1.0, 0.25, 0.30), true),
            utility_marker: material(&mut assets, Color::srgb(0.35, 0.65, 1.0), true),
            external_marker: material(&mut assets, Color::srgb(1.0, 0.90, 0.25), true),
        }
    };
    world.insert_resource(materials.clone());
    materials
}

fn material(
    assets: &mut Assets<StandardMaterial>,
    color: Color,
    unlit: bool,
) -> Handle<StandardMaterial> {
    assets.add(StandardMaterial {
        base_color: color,
        metallic: 0.35,
        perceptual_roughness: 0.42,
        unlit,
        ..default()
    })
}

fn spawn_mesh(
    world: &mut World,
    parent: Entity,
    mesh: impl Into<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
    role: CatalogGeometryRole,
) -> Entity {
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    world
        .spawn((
            ChildOf(parent),
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            transform,
            Visibility::Visible,
            CatalogGeometryPart { role },
        ))
        .id()
}

fn spawn_ship(
    world: &mut World,
    root: Entity,
    entry: &'static ModelCatalogEntry,
    geometry: ShipGeometry,
    materials: &CatalogMaterials,
) {
    if matches!(
        geometry.role,
        ShipRole::M2Standard | ShipRole::M2Scout | ShipRole::M2Hauler
    ) {
        spawn_m2_ship(world, root, geometry, materials);
    } else {
        spawn_concept_ship(world, root, geometry, materials);
    }
    for hardpoint in &entry.hardpoints {
        spawn_hardpoint(world, root, hardpoint, materials);
    }
}

fn spawn_m2_ship(
    world: &mut World,
    root: Entity,
    geometry: ShipGeometry,
    materials: &CatalogMaterials,
) {
    // These are the exact shape parameters and local transforms used by the
    // current `models.rs::spawn_ship`. The cone keeps Bevy's current default
    // resolution; all newly added concept geometry uses explicit low resolutions.
    spawn_mesh(
        world,
        root,
        Cone::new(geometry.body_width * 0.5, geometry.length),
        &materials.implemented_hull,
        Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        CatalogGeometryRole::ShipHull,
    );
    spawn_mesh(
        world,
        root,
        Cuboid::new(geometry.wing_span, 1.5, geometry.wing_chord),
        &materials.implemented_hull,
        Transform::from_xyz(0.0, 0.0, 6.0),
        CatalogGeometryRole::ShipDetail,
    );
    spawn_mesh(
        world,
        root,
        Cuboid::new(1.5, geometry.tail_height, 7.0),
        &materials.dark,
        Transform::from_xyz(0.0, 4.0, 9.0),
        CatalogGeometryRole::ShipDetail,
    );
    for x in [-4.0, 4.0] {
        spawn_mesh(
            world,
            root,
            Cuboid::new(3.0, 3.0, geometry.engine_length),
            &materials.engine,
            Transform::from_xyz(x, 0.0, 12.0),
            CatalogGeometryRole::ShipDetail,
        );
    }
}

fn spawn_concept_ship(
    world: &mut World,
    root: Entity,
    geometry: ShipGeometry,
    materials: &CatalogMaterials,
) {
    let body_length = geometry.length - geometry.nose_length;
    spawn_mesh(
        world,
        root,
        Cuboid::new(geometry.body_width, geometry.body_height, body_length),
        &materials.concept_hull,
        Transform::from_xyz(0.0, 0.0, geometry.nose_length * 0.5),
        CatalogGeometryRole::ShipHull,
    );
    let nose_resolution = match geometry.role {
        ShipRole::Fighter | ShipRole::Corvette => 4,
        ShipRole::Frigate | ShipRole::Destroyer => 6,
        _ => 8,
    };
    spawn_mesh(
        world,
        root,
        ConeMeshBuilder::new(
            geometry.body_width.min(geometry.body_height) * 0.5,
            geometry.nose_length,
            nose_resolution,
        )
        .build(),
        &materials.concept_hull,
        Transform::from_xyz(0.0, 0.0, (geometry.nose_length - geometry.length) * 0.5)
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        CatalogGeometryRole::ShipHull,
    );

    let wing_width = (geometry.wing_span - geometry.body_width) * 0.5;
    for side in [-1.0, 1.0] {
        spawn_mesh(
            world,
            root,
            Cuboid::new(
                wing_width,
                (geometry.body_height * 0.10).max(0.35),
                geometry.wing_chord,
            ),
            &materials.accent,
            Transform::from_xyz(
                side * (geometry.body_width * 0.5 + wing_width * 0.5),
                -geometry.body_height * 0.08,
                geometry.length * 0.10,
            )
            .with_rotation(Quat::from_rotation_y(side * geometry.wing_sweep_radians)),
            CatalogGeometryRole::ShipDetail,
        );
    }
    spawn_mesh(
        world,
        root,
        Cuboid::new(0.8, geometry.tail_height, geometry.wing_chord * 0.55),
        &materials.dark,
        Transform::from_xyz(
            0.0,
            geometry.body_height * 0.5 + geometry.tail_height * 0.5,
            geometry.length * 0.28,
        ),
        CatalogGeometryRole::ShipDetail,
    );

    for index in 0..geometry.engine_count {
        let fraction = if geometry.engine_count == 1 {
            0.0
        } else {
            index as f32 / f32::from(geometry.engine_count - 1) * 2.0 - 1.0
        };
        spawn_mesh(
            world,
            root,
            CylinderMeshBuilder::new(geometry.engine_radius, geometry.engine_length, 8).build(),
            &materials.engine,
            Transform::from_xyz(
                fraction * geometry.body_width * 0.32,
                -geometry.body_height * 0.12,
                geometry.length * 0.5 - geometry.engine_length * 0.20,
            )
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
            CatalogGeometryRole::ShipDetail,
        );
    }
    spawn_role_details(world, root, geometry, materials);
}

fn spawn_role_details(
    world: &mut World,
    root: Entity,
    geometry: ShipGeometry,
    materials: &CatalogMaterials,
) {
    let length = geometry.length;
    let width = geometry.body_width;
    let height = geometry.body_height;
    match geometry.role {
        ShipRole::Shipyard => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(1.0, 1.0, length * 0.22),
                    &materials.accent,
                    Transform::from_xyz(
                        side * (width * 0.65 + 1.5),
                        height * 0.15 + row * 0.8,
                        -length * 0.10 + row * 2.0,
                    )
                    .with_rotation(Quat::from_rotation_z(side * 0.15)),
                    CatalogGeometryRole::ShipDetail,
                );
            }
            spawn_mesh(
                world,
                root,
                Cuboid::new(geometry.wing_span * 0.72, 0.8, 1.2),
                &materials.dark,
                Transform::from_xyz(
                    0.0,
                    height * 0.75 + geometry.tail_height * 0.3,
                    length * 0.12,
                ),
                CatalogGeometryRole::ShipDetail,
            );
        }
        ShipRole::Fighter => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(
                        0.45,
                        geometry.tail_height * 0.55,
                        geometry.wing_chord * 0.35,
                    ),
                    &materials.dark,
                    Transform::from_xyz(
                        side * (width * 0.45 + row * 0.4),
                        height * 0.25,
                        length * (0.18 + row * 0.05),
                    )
                    .with_rotation(Quat::from_rotation_y(side * geometry.wing_sweep_radians)),
                    CatalogGeometryRole::ShipDetail,
                );
            }
            if geometry.variant >= 2 {
                spawn_mesh(
                    world,
                    root,
                    CylinderMeshBuilder::new(width * 0.18, 0.8, 8).build(),
                    &materials.accent,
                    Transform::from_xyz(0.0, height * 0.75, -length * 0.05),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::Trader => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.22, height * 0.38, length * 0.12),
                    &materials.dark,
                    Transform::from_xyz(
                        side * width * 0.58,
                        -height * 0.05 + row % 2.0 * height * 0.35,
                        -length * 0.12 + index as f32 * length * 0.07,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::Survey => {
            spawn_mesh(
                world,
                root,
                CylinderMeshBuilder::new(0.35, geometry.tail_height + 2.0, 6).build(),
                &materials.dark,
                Transform::from_xyz(0.0, height * 0.5 + geometry.tail_height * 0.5, 0.0),
                CatalogGeometryRole::ShipDetail,
            );
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                if geometry.variant == 2 {
                    spawn_mesh(
                        world,
                        root,
                        CylinderMeshBuilder::new(width * 0.10, length * 0.30, 8).build(),
                        &materials.accent,
                        Transform::from_xyz(
                            side * width * 0.58,
                            row * height * 0.25,
                            length * 0.08,
                        )
                        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                        CatalogGeometryRole::ShipDetail,
                    );
                } else {
                    spawn_mesh(
                        world,
                        root,
                        Cuboid::new(width * 0.20, 0.55, length * 0.16),
                        &materials.accent,
                        Transform::from_xyz(
                            side * width * 0.52,
                            height * 0.55 + row * 0.6,
                            -length * 0.10 + row * 2.0,
                        )
                        .with_rotation(Quat::from_rotation_z(side * 0.25)),
                        CatalogGeometryRole::ShipDetail,
                    );
                }
            }
            spawn_mesh(
                world,
                root,
                ConeMeshBuilder::new(width * 0.18, 1.0, 8).build(),
                &materials.accent,
                Transform::from_xyz(0.0, height * 0.5 + geometry.tail_height + 2.0, 0.0),
                CatalogGeometryRole::ShipDetail,
            );
        }
        ShipRole::Multirole => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(
                        width * (0.18 + 0.03 * f32::from(geometry.variant)),
                        height * 0.42,
                        length * 0.18,
                    ),
                    &materials.accent,
                    Transform::from_xyz(
                        side * width * 0.62,
                        row * height * 0.18,
                        -length * 0.12 + row * length * 0.16,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::Frigate => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.20, height * 0.30, length * 0.22),
                    &materials.accent,
                    Transform::from_xyz(
                        side * width * 0.58,
                        -height * 0.10 + row * 0.5,
                        -length * 0.08 + row * length * 0.14,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
            spawn_mesh(
                world,
                root,
                Cuboid::new(0.7, geometry.tail_height * 1.2, length * 0.20),
                &materials.dark,
                Transform::from_xyz(0.0, height * 0.65, length * 0.18),
                CatalogGeometryRole::ShipDetail,
            );
        }
        ShipRole::Corvette => {
            for side in [-1.0, 1.0] {
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.16, height * 0.28, length * 0.40),
                    &materials.accent,
                    Transform::from_xyz(side * width * 0.35, 0.0, -length * 0.32)
                        .with_rotation(Quat::from_rotation_y(side * 0.08)),
                    CatalogGeometryRole::ShipDetail,
                );
            }
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(0.5, geometry.tail_height * 0.45, geometry.wing_chord * 0.30),
                    &materials.dark,
                    Transform::from_xyz(
                        side * width * (0.45 + 0.08 * index as f32),
                        height * 0.20,
                        length * 0.18,
                    )
                    .with_rotation(Quat::from_rotation_y(
                        side * (0.25 + 0.10 * f32::from(geometry.variant)),
                    )),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::Gunboat => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.16, height * 0.55, length * 0.16),
                    &materials.dark,
                    Transform::from_xyz(
                        side * width * 0.52,
                        row * height * 0.15,
                        -length * 0.16 + row * length * 0.18,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
            spawn_mesh(
                world,
                root,
                Cuboid::new(width * 1.15, height * 0.35, length * 0.24),
                &materials.accent,
                Transform::from_xyz(0.0, height * 0.42, length * 0.30),
                CatalogGeometryRole::ShipDetail,
            );
        }
        ShipRole::Tanker => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    CylinderMeshBuilder::new(width * 0.12, length * 0.42, 8).build(),
                    &materials.accent,
                    Transform::from_xyz(
                        side * width * 0.48,
                        height * 0.45 + row * width * 0.18,
                        length * 0.04,
                    )
                    .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::Carrier => {
            spawn_mesh(
                world,
                root,
                Cuboid::new(geometry.wing_span, 0.8, length * 0.82),
                &materials.dark,
                Transform::from_xyz(0.0, height * 0.55 + 1.0, 0.0),
                CatalogGeometryRole::ShipHull,
            );
            spawn_mesh(
                world,
                root,
                Cuboid::new(width * 0.18, geometry.tail_height * 1.2, length * 0.14),
                &materials.accent,
                Transform::from_xyz(
                    width * 0.22,
                    height * 0.55 + geometry.tail_height * 0.6 + 1.0,
                    length * 0.18,
                ),
                CatalogGeometryRole::ShipDetail,
            );
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.16, height * 0.32, length * 0.12),
                    &materials.concept_hull,
                    Transform::from_xyz(
                        side * width * 0.55,
                        -height * 0.10,
                        -length * 0.20 + row * length * 0.16,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::Destroyer => {
            spawn_mesh(
                world,
                root,
                Cuboid::new(width * 1.25, 0.7, length * 0.72),
                &materials.dark,
                Transform::from_xyz(0.0, height * 0.55, length * 0.03),
                CatalogGeometryRole::ShipDetail,
            );
            spawn_mesh(
                world,
                root,
                CylinderMeshBuilder::new(0.45, geometry.tail_height * 1.5, 6).build(),
                &materials.accent,
                Transform::from_xyz(0.0, height * 0.75, -length * 0.04),
                CatalogGeometryRole::ShipDetail,
            );
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.22, 0.6, length * 0.18),
                    &materials.accent,
                    Transform::from_xyz(
                        side * width * 0.62,
                        height * 0.35 + row * 0.5,
                        -length * 0.12 + row * length * 0.18,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::MineCountermeasure => {
            for side in [-1.0, 1.0] {
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(width * 0.28, height * 0.65, length * 0.78),
                    &materials.concept_hull,
                    Transform::from_xyz(
                        side * geometry.wing_span * 0.28,
                        -height * 0.10,
                        length * 0.05,
                    ),
                    CatalogGeometryRole::ShipHull,
                );
            }
            for z in [-length * 0.18, length * 0.22] {
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(geometry.wing_span * 0.65, 0.6, 1.0),
                    &materials.accent,
                    Transform::from_xyz(0.0, height * 0.20, z),
                    CatalogGeometryRole::ShipDetail,
                );
            }
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    root,
                    Cuboid::new(1.0, 1.0, 1.8),
                    &materials.dark,
                    Transform::from_xyz(
                        side * geometry.wing_span * 0.20,
                        height * 0.45 + row * 0.5,
                        -length * 0.18 + row * length * 0.20,
                    ),
                    CatalogGeometryRole::ShipDetail,
                );
            }
        }
        ShipRole::M2Standard | ShipRole::M2Scout | ShipRole::M2Hauler => {}
    }
}

fn spawn_hardpoint(
    world: &mut World,
    parent: Entity,
    hardpoint: &'static HardpointMetadata,
    materials: &CatalogMaterials,
) {
    let entity = world
        .spawn((
            ChildOf(parent),
            Transform::from_translation(hardpoint.local_position)
                .with_rotation(direction_rotation(hardpoint.local_direction)),
            Visibility::Visible,
        ))
        .id();
    let (mesh, material): (Mesh, Handle<StandardMaterial>) = match hardpoint.kind {
        HardpointKind::Fixed => (
            Cuboid::new(0.55, 0.55, 1.4).into(),
            materials.fixed_marker.clone(),
        ),
        HardpointKind::Turret => (
            CylinderMeshBuilder::new(0.65, 0.35, 8).build(),
            materials.turret_marker.clone(),
        ),
        HardpointKind::Missile => (
            Cuboid::new(0.9, 0.75, 1.5).into(),
            materials.missile_marker.clone(),
        ),
        HardpointKind::Utility => (
            Cuboid::new(0.85, 0.85, 0.85).into(),
            materials.utility_marker.clone(),
        ),
        HardpointKind::External => (
            CylinderMeshBuilder::new(0.75, 0.30, 4).build(),
            materials.external_marker.clone(),
        ),
    };
    let marker = spawn_mesh(
        world,
        entity,
        mesh,
        &material,
        Transform::default(),
        CatalogGeometryRole::HardpointMarker,
    );
    world.entity_mut(entity).insert(CatalogHardpoint {
        definition: hardpoint,
        marker,
    });
}

fn direction_rotation(direction: Vec3) -> Quat {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_arc(Vec3::NEG_Z, direction)
    }
}

fn spawn_weapon(
    world: &mut World,
    root: Entity,
    entry: &'static ModelCatalogEntry,
    geometry: WeaponGeometry,
    materials: &CatalogMaterials,
) {
    let metadata = entry
        .weapon
        .expect("weapon geometry requires weapon metadata");
    let mount = world
        .spawn((
            ChildOf(root),
            CatalogWeaponMount,
            metadata.mount.to_transform(),
            Visibility::Visible,
        ))
        .id();
    spawn_mesh(
        world,
        mount,
        Cuboid::new(
            geometry.body_dimensions.x,
            geometry.body_dimensions.y,
            geometry.body_dimensions.z,
        ),
        &materials.weapon,
        Transform::default(),
        CatalogGeometryRole::WeaponBody,
    );

    if matches!(
        geometry.family,
        WeaponFamily::TurretPulse
            | WeaponFamily::DefensePulse
            | WeaponFamily::MiningBeamTurret
            | WeaponFamily::PointDefense
    ) && geometry.barrel_length > 0.0
    {
        spawn_mesh(
            world,
            mount,
            CylinderMeshBuilder::new(geometry.body_dimensions.x * 0.65, 0.45, 8).build(),
            &materials.weapon_dark,
            Transform::from_xyz(0.0, -geometry.body_dimensions.y * 0.75, 0.0),
            CatalogGeometryRole::WeaponDetail,
        );
    }

    if geometry.barrel_length > 0.0 && geometry.family != WeaponFamily::Missile {
        spawn_mesh(
            world,
            mount,
            CylinderMeshBuilder::new(geometry.barrel_radius, geometry.barrel_length, 8).build(),
            &materials.weapon_dark,
            Transform::from_xyz(
                0.0,
                0.0,
                -(geometry.body_dimensions.z * 0.5 + geometry.barrel_length * 0.5),
            )
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
            CatalogGeometryRole::WeaponBody,
        );
    }
    spawn_weapon_details(
        world,
        mount,
        geometry,
        materials,
        metadata.muzzle.translation.z,
    );
    let _muzzle = world
        .spawn((
            ChildOf(mount),
            CatalogMuzzle,
            metadata.muzzle.to_transform(),
            Visibility::Visible,
        ))
        .id();
}

fn spawn_weapon_details(
    world: &mut World,
    mount: Entity,
    geometry: WeaponGeometry,
    materials: &CatalogMaterials,
    muzzle_z: f32,
) {
    let body = geometry.body_dimensions;
    match geometry.family {
        WeaponFamily::Missile => {
            for index in 0..geometry.detail_count {
                let column = (index % 2) as f32 - 0.5;
                let row = (index / 2) as f32 - 0.5;
                let tube_length = body.z * 0.70 + geometry.barrel_length;
                spawn_mesh(
                    world,
                    mount,
                    CylinderMeshBuilder::new(geometry.barrel_radius * 0.55, tube_length, 6).build(),
                    &materials.weapon_dark,
                    Transform::from_xyz(
                        column * body.x * 0.55,
                        row * body.y * 0.50,
                        muzzle_z + tube_length * 0.5,
                    )
                    .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                    CatalogGeometryRole::WeaponDetail,
                );
            }
        }
        WeaponFamily::MiningBeamFixed | WeaponFamily::MiningBeamTurret => {
            for index in 0..geometry.detail_count {
                let angle = index as f32 / f32::from(geometry.detail_count) * TAU;
                spawn_mesh(
                    world,
                    mount,
                    Cuboid::new(0.18, 0.18, geometry.barrel_length * 0.72),
                    &materials.accent,
                    Transform::from_xyz(
                        angle.cos() * geometry.barrel_radius * 1.4,
                        angle.sin() * geometry.barrel_radius * 1.4,
                        muzzle_z + geometry.barrel_length * 0.36,
                    ),
                    CatalogGeometryRole::WeaponDetail,
                );
            }
        }
        WeaponFamily::PointDefense => {
            for index in 0..geometry.detail_count {
                let offset = (index as f32 - (geometry.detail_count - 1) as f32 * 0.5)
                    * geometry.barrel_radius
                    * 2.4;
                spawn_mesh(
                    world,
                    mount,
                    CylinderMeshBuilder::new(
                        geometry.barrel_radius * 0.55,
                        geometry.barrel_length,
                        6,
                    )
                    .build(),
                    &materials.weapon_dark,
                    Transform::from_xyz(offset, 0.0, muzzle_z + geometry.barrel_length * 0.5)
                        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                    CatalogGeometryRole::WeaponDetail,
                );
            }
        }
        _ => {
            for index in 0..geometry.detail_count {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let row = (index / 2) as f32;
                spawn_mesh(
                    world,
                    mount,
                    Cuboid::new(body.x * 0.18, body.y * 0.55, body.z * 0.20),
                    &materials.weapon_dark,
                    Transform::from_xyz(
                        side * body.x * 0.58,
                        0.0,
                        -body.z * 0.25 + row * body.z * 0.25,
                    ),
                    CatalogGeometryRole::WeaponDetail,
                );
            }
        }
    }

    if matches!(
        geometry.family,
        WeaponFamily::HeavyFixedCannon | WeaponFamily::HeavyFixedEnergy
    ) {
        spawn_mesh(
            world,
            mount,
            Cuboid::new(
                geometry.barrel_radius * 3.0,
                geometry.barrel_radius * 3.0,
                geometry.barrel_length * 0.18,
            ),
            &materials.accent,
            Transform::from_xyz(0.0, 0.0, muzzle_z + geometry.barrel_length * 0.09),
            CatalogGeometryRole::WeaponDetail,
        );
    }
}
