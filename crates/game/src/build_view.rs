//! Darstellung eines Rohbaus (`docs/station-design.md` §11.8): die Netze des
//! fertigen Modells werden einmal gelesen, nach dem Bauplan in Stücke
//! zerlegt und danach nur noch ein- und ausgeblendet.  Sektor
//! (`construction_view`) und Modellviewer (`build_anim`) benutzen denselben
//! Rohbau; er zeigt genau den Zustand zu einem Zeitpunkt der Bauzeit.

use bevy::{
    asset::{AssetServer, RenderAssetUsages},
    gltf::{GltfAssetLabel, GltfMaterialName},
    math::Affine3A,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
    world_serialization::WorldAssetRoot,
};

use crate::build_crew::{Crew, radius};
use crate::build_plan::{Plan, SCAFFOLD, Source, Vertex};

const SMALL_DRONE: &str = "drones/drone.v3.mend.lod0.glb";
const HEAVY_DRONE: &str = "drones/drone.v3.mend_heavy.lod0.glb";
/// The largest section a large drone brings, and where it hangs below the
/// drone.
const SECTION: Vec3 = Vec3::new(7.0, 0.8, 8.0);
const SECTION_DROP: f32 = 3.3;

/// The meshes of a finished model, read for the plan.
#[derive(Default)]
pub(crate) struct Collected {
    pub sources: Vec<Source>,
    /// Material and attributes of every source.
    looks: Vec<Look>,
}

#[derive(Clone)]
struct Look {
    material: Handle<StandardMaterial>,
    uvs: bool,
    colors: bool,
}

impl Collected {
    pub(crate) fn add(
        &mut self,
        source: Source,
        material: Handle<StandardMaterial>,
        uvs: bool,
        colors: bool,
    ) {
        self.sources.push(source);
        self.looks.push(Look {
            material,
            uvs,
            colors,
        });
    }
}

/// Every visible mesh below `entity` with its place relative to the model.
fn meshes_below(
    world: &World,
    entity: Entity,
    place: Affine3A,
    out: &mut Vec<(Entity, Affine3A, Handle<Mesh>, Handle<StandardMaterial>)>,
) {
    if let (Some(mesh), Some(material)) = (
        world.get::<Mesh3d>(entity),
        world.get::<MeshMaterial3d<StandardMaterial>>(entity),
    ) {
        out.push((entity, place, mesh.0.clone(), material.0.clone()));
    }
    let Some(children) = world.get::<Children>(entity) else {
        return;
    };
    for child in children.iter() {
        if world.get::<Visibility>(child) == Some(&Visibility::Hidden) {
            continue;
        }
        let local = world
            .get::<Transform>(child)
            .map_or(Affine3A::IDENTITY, Transform::compute_affine);
        meshes_below(world, child, place * local, out);
    }
}

/// The vertex data of a mesh, moved into model coordinates.
fn read(mesh: &Mesh, place: Affine3A) -> Option<(Source, bool, bool)> {
    let attribute = |id| mesh.try_attribute(id).ok();
    let positions = attribute(Mesh::ATTRIBUTE_POSITION.id)?.as_float3()?;
    let normals = attribute(Mesh::ATTRIBUTE_NORMAL.id).and_then(VertexAttributeValues::as_float3);
    let uvs = match attribute(Mesh::ATTRIBUTE_UV_0.id) {
        Some(VertexAttributeValues::Float32x2(uvs)) => Some(uvs),
        _ => None,
    };
    let colors = match attribute(Mesh::ATTRIBUTE_COLOR.id) {
        Some(VertexAttributeValues::Float32x4(colors)) => Some(colors),
        _ => None,
    };
    let turn = place.matrix3.inverse().transpose();
    let vertices: Vec<Vertex> = positions
        .iter()
        .enumerate()
        .map(|(i, &p)| Vertex {
            position: place.transform_point3(Vec3::from_array(p)),
            normal: normals.map_or(Vec3::Y, |n| {
                Vec3::from(turn * Vec3::from_array(n[i]).to_vec3a()).normalize_or_zero()
            }),
            uv: uvs.map_or(Vec2::ZERO, |uv| Vec2::from_array(uv[i])),
            color: colors.map_or([1.0; 4], |c| c[i]),
        })
        .collect();
    let corners: Vec<u32> = match mesh.try_indices_option() {
        Ok(Some(indices)) => indices.iter().map(|i| i as u32).collect(),
        _ => (0..vertices.len() as u32).collect(),
    };
    let mut triangles: Vec<[u32; 3]> = corners.as_chunks::<3>().0.to_vec();
    // Mirrored places keep their faces outwards.
    if place.matrix3.determinant() < 0.0 {
        for triangle in &mut triangles {
            triangle.swap(1, 2);
        }
    }
    Some((
        Source {
            vertices,
            triangles,
            finishing: false,
        },
        uvs.is_some(),
        colors.is_some(),
    ))
}

/// Read every visible mesh of `model`, relative to the model itself.
pub(crate) fn collect(world: &World, model: Entity) -> Collected {
    let mut found = Vec::new();
    meshes_below(world, model, Affine3A::IDENTITY, &mut found);
    let mut collected = Collected::default();
    let Some(meshes) = world.get_resource::<Assets<Mesh>>() else {
        return collected;
    };
    for (entity, place, mesh, material) in found {
        let Some((mut source, uvs, colors)) = meshes.get(&mesh).and_then(|mesh| read(mesh, place))
        else {
            continue;
        };
        source.finishing = world
            .get::<GltfMaterialName>(entity)
            .is_some_and(|name| name.0.contains("Window") || name.0.contains("Engine"));
        collected.add(source, material, uvs, colors);
    }
    collected
}

/// Materials of all sites.
#[derive(Resource, Clone)]
pub(crate) struct SiteMaterials {
    /// What has just been welded.
    pub glow: Handle<StandardMaterial>,
    pub scaffold: Handle<StandardMaterial>,
    pub beam: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
}

fn materials(world: &mut World) -> SiteMaterials {
    if let Some(materials) = world.get_resource::<SiteMaterials>() {
        return materials.clone();
    }
    let mut assets = world.get_resource_or_init::<Assets<StandardMaterial>>();
    let glow = assets.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.25, 0.18),
        emissive: LinearRgba::rgb(0.7, 0.22, 0.02),
        ..default()
    });
    let scaffold = assets.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.6, 0.22),
        emissive: LinearRgba::rgb(0.09, 0.065, 0.01),
        metallic: 0.3,
        perceptual_roughness: 0.6,
        ..default()
    });
    let beam = assets.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.85, 1.0),
        emissive: LinearRgba::rgb(1.5, 3.2, 5.0),
        unlit: true,
        ..default()
    });
    let cube = world
        .get_resource_or_init::<Assets<Mesh>>()
        .add(Cuboid::from_length(1.0));
    let materials = SiteMaterials {
        glow,
        scaffold,
        beam,
        cube,
    };
    world.insert_resource(materials.clone());
    materials
}

/// One mesh of the building plan.
#[derive(Component)]
pub(crate) struct SitePiece;

#[derive(Component)]
pub(crate) struct SiteDrone;

#[derive(Component)]
pub(crate) struct SiteSection;

#[derive(Component)]
pub(crate) struct SiteBeam;

#[derive(Component)]
pub(crate) struct SiteSpark;

struct DroneView {
    body: Entity,
    section: Option<Entity>,
    beam: Entity,
    spark: Entity,
}

/// The unfinished product with its drones, below one holder at the place of
/// the model.
pub(crate) struct Rig {
    pub holder: Entity,
    pub plan: Plan,
    pub crew: Crew,
    pieces: Vec<(Entity, Handle<StandardMaterial>)>,
    drones: Vec<DroneView>,
}

fn piece_mesh(piece: &crate::build_plan::Piece, look: Option<&Look>) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        piece
            .vertices
            .iter()
            .map(|v| v.position.to_array())
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        piece
            .vertices
            .iter()
            .map(|v| v.normal.to_array())
            .collect::<Vec<_>>(),
    );
    if look.is_some_and(|look| look.uvs) {
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_UV_0,
            piece
                .vertices
                .iter()
                .map(|v| v.uv.to_array())
                .collect::<Vec<_>>(),
        );
    }
    if look.is_some_and(|look| look.colors) {
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            piece.vertices.iter().map(|v| v.color).collect::<Vec<_>>(),
        );
    }
    mesh.insert_indices(Indices::U32(
        piece.triangles.iter().flatten().copied().collect(),
    ));
    mesh
}

/// Spawn the rig of `plan` at `place`, everything hidden until
/// [`Rig::show`].
pub(crate) fn spawn_rig(
    world: &mut World,
    collected: &Collected,
    plan: Plan,
    crew: Crew,
    place: Transform,
) -> Rig {
    let materials = materials(world);
    let holder = world.spawn((place, Visibility::Inherited)).id();
    let mut pieces = Vec::with_capacity(plan.pieces.len());
    for piece in &plan.pieces {
        let look = collected.looks.get(piece.source);
        let material = match look {
            Some(look) if piece.source != SCAFFOLD => look.material.clone(),
            _ => materials.scaffold.clone(),
        };
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(piece_mesh(piece, look));
        let entity = world
            .spawn((
                ChildOf(holder),
                SitePiece,
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        pieces.push((entity, material));
    }
    // Sections look like the first skin of the model.
    let section_material = plan
        .pieces
        .iter()
        .find_map(|piece| collected.looks.get(piece.source))
        .map_or_else(|| materials.scaffold.clone(), |look| look.material.clone());
    // Small products get small sections.
    let section_size = SECTION * ((plan.high - plan.low).max_element() / 40.0).clamp(0.3, 1.0);
    let scene = |world: &World, path: &'static str| {
        world
            .get_resource::<AssetServer>()
            .map(|server| server.load(GltfAssetLabel::Scene(0).from_asset(path)))
    };
    let mut drones = Vec::new();
    for route in &crew.routes {
        let body = world
            .spawn((
                ChildOf(holder),
                SiteDrone,
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        let path = if route.heavy {
            HEAVY_DRONE
        } else {
            SMALL_DRONE
        };
        if let Some(scene) = scene(world, path) {
            world.spawn((
                ChildOf(body),
                WorldAssetRoot(scene),
                Transform::default(),
                Visibility::Inherited,
            ));
        }
        let section = route.heavy.then(|| {
            world
                .spawn((
                    ChildOf(body),
                    SiteSection,
                    Mesh3d(materials.cube.clone()),
                    MeshMaterial3d(section_material.clone()),
                    Transform::from_xyz(0.0, -SECTION_DROP, 0.0).with_scale(section_size),
                    Visibility::Hidden,
                ))
                .id()
        });
        let [beam, spark] = [true, false].map(|is_beam| {
            let mut entity = world.spawn((
                ChildOf(holder),
                Mesh3d(materials.cube.clone()),
                MeshMaterial3d(materials.beam.clone()),
                Transform::default(),
                Visibility::Hidden,
            ));
            if is_beam {
                entity.insert(SiteBeam);
            } else {
                entity.insert(SiteSpark);
            }
            entity.id()
        });
        drones.push(DroneView {
            body,
            section,
            beam,
            spark,
        });
    }
    Rig {
        holder,
        plan,
        crew,
        pieces,
        drones,
    }
}

fn set<C: Component<Mutability = bevy::ecs::component::Mutable> + PartialEq>(
    world: &mut World,
    entity: Entity,
    value: C,
) {
    if let Some(mut current) = world.get_mut::<C>(entity) {
        current.set_if_neq(value);
    }
}

fn shown(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Turn `-Z` to `forward`.
fn looking(forward: Vec3) -> Quat {
    let up = if forward.normalize_or_zero().y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    Transform::IDENTITY.looking_to(forward, up).rotation
}

impl Rig {
    /// Show the state `time` seconds into the building time.
    pub(crate) fn show(&self, world: &mut World, time: f32) {
        let glow = materials(world).glow;
        let work = self.crew.work(time);
        for (piece, (entity, material)) in self.plan.pieces.iter().zip(&self.pieces) {
            let stands = self.plan.stands(piece, work);
            set(world, *entity, shown(stands));
            // The scaffold does not glow.
            let hot = stands && piece.source != SCAFFOLD && self.plan.glows(piece, work);
            let material = if hot { &glow } else { material };
            set(world, *entity, MeshMaterial3d(material.clone()));
        }
        // Drones only exist behind a hatch which is shut or open.
        let cover = self.crew.cover;
        let out = time >= cover * 0.5 && time <= self.crew.shut - cover * 0.5;
        for (route, drone) in self.crew.routes.iter().zip(&self.drones) {
            let pose = route.pose(time);
            set(world, drone.body, shown(out));
            set(
                world,
                drone.body,
                Transform::from_translation(pose.at).with_rotation(looking(pose.forward)),
            );
            if let Some(section) = drone.section {
                set(world, section, shown(pose.carry));
            }
            let work = pose.work.filter(|_| out);
            let flicker = (time * 14.0) as usize + route.hatch * 2;
            set(
                world,
                drone.beam,
                shown(work.is_some() && !flicker.is_multiple_of(4)),
            );
            set(world, drone.spark, shown(work.is_some()));
            let Some(target) = work else {
                continue;
            };
            let nose = pose.at + (target - pose.at).normalize_or_zero() * radius(route.heavy) * 0.8;
            let length = nose.distance(target).max(0.1);
            set(
                world,
                drone.beam,
                Transform {
                    translation: (nose + target) / 2.0,
                    rotation: looking(target - nose),
                    scale: Vec3::new(0.18, 0.18, length),
                },
            );
            set(
                world,
                drone.spark,
                Transform {
                    translation: target,
                    rotation: Quat::from_rotation_y(flicker as f32)
                        * Quat::from_rotation_x(flicker as f32 * 0.7),
                    scale: Vec3::splat(0.6 + 0.3 * (flicker % 3) as f32),
                },
            );
        }
    }

    pub(crate) fn despawn(&self, world: &mut World) {
        if world.get_entity(self.holder).is_ok() {
            world.despawn(self.holder);
        }
    }
}
