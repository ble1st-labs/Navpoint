//! Bauanimation: ein fertiges Modell wird aus seinen Teilen zusammengesetzt.
//!
//! Die GLBs enthalten je Material ein Netz; die Bauteile liegen darin als
//! getrennte Körper.  Beim Start wird jedes sichtbare Netz danach zerlegt, die
//! Teile werden zu Baugruppen geordnet (große zuerst und von innen nach außen,
//! Fenster und Triebwerksglühen zuletzt), und das Original bleibt so lange
//! verborgen.  Die großen Körper wachsen in ihre Länge, die übrigen Teile
//! rücken von außen heran; alles glüht kurz nach.  Am Ende verschwinden die Baugruppen und das Original erscheint
//! wieder.  Nur Darstellung; eine Bauregel in der Simulation gibt es nicht.

use std::collections::HashMap;

use bevy::{
    asset::{AssetServer, RenderAssetUsages},
    gltf::{GltfAssetLabel, GltfMaterialName},
    math::Affine3A,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
    world_serialization::WorldAssetRoot,
};

/// Share of the time and most steps of the phases: large bodies, medium
/// parts, details, lights.  Each step is drawn as one mesh per material.
const PHASES: [(f32, usize); 4] = [(0.5, 10), (0.25, 7), (0.17, 5), (0.08, 2)];
/// Seconds a small step needs to move into place.
const FLY_SECONDS: f32 = 0.45;
/// Seconds a step still glows once it is in place.
const GLOW_SECONDS: f32 = 0.35;
/// How far out a step starts, as a share of its distance from the centre.
const SPREAD: f32 = 0.18;
const DRONES: usize = 5;
const DRONE_MODEL: &str = "drones/drone.v3.mend.lod0.glb";

/// The one model under construction.
#[derive(Resource, Default)]
pub(crate) struct BuildState(Option<Site>);

struct Site {
    model: Entity,
    /// Visibility of the model before it was hidden.
    shown: Visibility,
    holder: Entity,
    elapsed: f32,
    duration: f32,
    /// Largest side of the model.
    extent: f32,
    /// Where the latest step sits, in model coordinates.
    focus: Vec3,
}

#[derive(Component)]
pub(crate) struct BuildStep {
    /// Seconds after the start.
    at: f32,
    /// Seconds until the step is in place.
    span: f32,
    centre: Vec3,
    /// The point that stays put while the step moves in.
    anchor: Vec3,
    /// Axis along which a large body grows; other steps come from outside.
    grows: Option<usize>,
}

/// A mesh of a step, waiting to take its own material.
#[derive(Component)]
pub(crate) struct Glowing {
    until: f32,
    material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct BuildDrone(usize);

#[derive(Component)]
pub(crate) struct WeldSpark(usize);

/// Whether `model` is being built.
pub(crate) fn is_building(world: &World, model: Entity) -> bool {
    world
        .get_resource::<BuildState>()
        .is_some_and(|state| state.0.as_ref().is_some_and(|site| site.model == model))
}

/// Viewer button and key: start building `model`, or show it finished.
pub(crate) fn toggle_build(world: &mut World, model: Entity) {
    if is_building(world, model) {
        finish_build(world);
    } else {
        finish_build(world);
        start_build(world, model);
    }
}

/// End a running build and show the finished model again.
pub(crate) fn finish_build(world: &mut World) {
    let Some(site) = world
        .get_resource_mut::<BuildState>()
        .and_then(|mut state| state.0.take())
    else {
        return;
    };
    if let Some(mut visibility) = world.get_mut::<Visibility>(site.model) {
        *visibility = site.shown;
    }
    if world.get_entity(site.holder).is_ok() {
        world.despawn(site.holder);
    }
}

/// A separate body of one mesh.
struct Part {
    /// Index into the collected meshes.
    source: usize,
    triangles: Vec<[usize; 3]>,
    low: Vec3,
    high: Vec3,
    /// Window or engine glow: switched on last.
    finishing: bool,
}

impl Part {
    fn centre(&self) -> Vec3 {
        (self.low + self.high) * 0.5
    }
}

/// Vertex data of a visible mesh, moved into model coordinates.
struct Source {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    material: Handle<StandardMaterial>,
}

/// Every visible mesh below `entity` with its place relative to the model.
fn collect(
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
        collect(world, child, place * local, out);
    }
}

fn read(mesh: &Mesh, place: Affine3A, material: Handle<StandardMaterial>) -> Option<Source> {
    let attribute = |id| mesh.try_attribute(id).ok();
    let positions: Vec<Vec3> = attribute(Mesh::ATTRIBUTE_POSITION.id)?
        .as_float3()?
        .iter()
        .map(|&p| place.transform_point3(Vec3::from_array(p)))
        .collect();
    let turn = place.matrix3.inverse().transpose();
    let normals = attribute(Mesh::ATTRIBUTE_NORMAL.id)
        .and_then(VertexAttributeValues::as_float3)
        .map(|normals| {
            normals
                .iter()
                .map(|&n| Vec3::from(turn * Vec3::from_array(n).to_vec3a()).normalize_or_zero())
                .collect()
        })
        .unwrap_or_else(|| vec![Vec3::Y; positions.len()]);
    let uvs = match attribute(Mesh::ATTRIBUTE_UV_0.id) {
        Some(VertexAttributeValues::Float32x2(uvs)) => uvs.clone(),
        _ => Vec::new(),
    };
    let colors = match attribute(Mesh::ATTRIBUTE_COLOR.id) {
        Some(VertexAttributeValues::Float32x4(colors)) => colors.clone(),
        _ => Vec::new(),
    };
    Some(Source {
        positions,
        normals,
        uvs,
        colors,
        material,
    })
}

fn root_of(parents: &mut [usize], mut node: usize) -> usize {
    while parents[node] != node {
        parents[node] = parents[parents[node]];
        node = parents[node];
    }
    node
}

/// The separate bodies of a mesh: triangles that share a corner position.
fn split(mesh: &Mesh, source: &Source, index: usize, finishing: bool) -> Vec<Part> {
    let corners: Vec<usize> = match mesh.try_indices_option() {
        Ok(Some(indices)) => indices.iter().collect(),
        _ => (0..source.positions.len()).collect(),
    };
    let mut welded = HashMap::new();
    let ids: Vec<usize> = source
        .positions
        .iter()
        .map(|p| {
            let key = (*p * 500.0).round().as_ivec3();
            let next = welded.len();
            *welded.entry(key).or_insert(next)
        })
        .collect();
    let mut parents: Vec<usize> = (0..welded.len()).collect();
    let triangles: Vec<[usize; 3]> = corners.as_chunks::<3>().0.to_vec();
    for triangle in &triangles {
        for &corner in &triangle[1..] {
            let a = root_of(&mut parents, ids[triangle[0]]);
            let b = root_of(&mut parents, ids[corner]);
            parents[a] = b;
        }
    }
    let mut parts: HashMap<usize, Part> = HashMap::new();
    let mut order = Vec::new();
    for triangle in triangles {
        let key = root_of(&mut parents, ids[triangle[0]]);
        let part = parts.entry(key).or_insert_with(|| {
            order.push(key);
            Part {
                source: index,
                triangles: Vec::new(),
                low: Vec3::INFINITY,
                high: Vec3::NEG_INFINITY,
                finishing,
            }
        });
        for corner in triangle {
            part.low = part.low.min(source.positions[corner]);
            part.high = part.high.max(source.positions[corner]);
        }
        part.triangles.push(triangle);
    }
    order
        .into_iter()
        .filter_map(|key| parts.remove(&key))
        .collect()
}

/// One step: the parts it takes and its share of the whole time.
struct Step {
    parts: std::ops::Range<usize>,
    phase: usize,
    /// Start and duration of its slot, as shares of the whole time.
    at: f32,
    slot: f32,
}

/// Order of construction: large bodies first, from the middle outwards,
/// lights and glows at the end.  Sorts `parts` and cuts them into steps.
fn plan(parts: &mut [Part], middle: Vec3, diagonal: f32) -> Vec<Step> {
    let phase = |part: &Part| {
        let size = (part.high - part.low).length();
        if part.finishing {
            3
        } else if size >= 0.3 * diagonal {
            0
        } else if size >= 0.08 * diagonal {
            1
        } else {
            2
        }
    };
    parts.sort_by(|a, b| {
        phase(a).cmp(&phase(b)).then(
            a.centre()
                .distance(middle)
                .total_cmp(&b.centre().distance(middle)),
        )
    });
    let counts: [usize; 4] =
        core::array::from_fn(|i| parts.iter().filter(|part| phase(part) == i).count());
    // Phases without parts leave their time to the others.
    let whole: f32 = PHASES
        .iter()
        .zip(counts)
        .filter(|&(_, count)| count > 0)
        .map(|((share, _), _)| share)
        .sum();
    let mut steps = Vec::new();
    let (mut first, mut at) = (0, 0.0);
    for (index, ((share, most), count)) in PHASES.into_iter().zip(counts).enumerate() {
        if count == 0 {
            continue;
        }
        let used = count.min(most);
        let ranges: Vec<_> = (0..used)
            .map(|step| first + step * count / used..first + (step + 1) * count / used)
            .collect();
        // Large bodies take time by their size, so that the hull is seen
        // growing; the other steps follow each other evenly.
        let weights: Vec<f32> = ranges
            .iter()
            .map(|range| match index {
                0 => parts[range.clone()]
                    .iter()
                    .map(|part| (part.high - part.low).length())
                    .sum(),
                _ => 1.0,
            })
            .collect();
        let total: f32 = weights.iter().sum();
        for (range, weight) in ranges.into_iter().zip(weights) {
            let slot = share / whole * weight / total;
            steps.push(Step {
                parts: range,
                phase: index,
                at,
                slot,
            });
            at += slot;
        }
        first += count;
    }
    steps
}

/// Where a step is, `done` (0 to 1) of its way in.
fn placed(step: &BuildStep, done: f32) -> Transform {
    let left = 1.0 - done.clamp(0.0, 1.0);
    let mut scale = Vec3::ONE;
    match step.grows {
        Some(axis) => scale[axis] = (1.0 - left * left).max(0.02),
        // Scaled about the middle, so that every part moves in from outside.
        None => scale = Vec3::splat(1.0 + SPREAD * left * left * left),
    }
    Transform {
        translation: step.anchor * (Vec3::ONE - scale),
        scale,
        ..default()
    }
}

/// One mesh of the given parts, all from `source`.  `mirrored` sources keep
/// their faces outwards by turning the winding.
fn join(source: &Source, parts: &[&Part], mirrored: bool) -> Mesh {
    let mut map = HashMap::new();
    let mut taken = Vec::new();
    let mut indices = Vec::new();
    for part in parts {
        for triangle in &part.triangles {
            let mut corners = triangle.map(|corner| {
                *map.entry(corner).or_insert_with(|| {
                    taken.push(corner);
                    (taken.len() - 1) as u32
                })
            });
            if mirrored {
                corners.swap(1, 2);
            }
            indices.extend(corners);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        taken
            .iter()
            .map(|&i| source.positions[i].to_array())
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        taken
            .iter()
            .map(|&i| source.normals[i].to_array())
            .collect::<Vec<_>>(),
    );
    if !source.uvs.is_empty() {
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_UV_0,
            taken.iter().map(|&i| source.uvs[i]).collect::<Vec<_>>(),
        );
    }
    if !source.colors.is_empty() {
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            taken.iter().map(|&i| source.colors[i]).collect::<Vec<_>>(),
        );
    }
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn start_build(world: &mut World, model: Entity) {
    let mut found = Vec::new();
    collect(world, model, Affine3A::IDENTITY, &mut found);
    let mut sources = Vec::new();
    let mut mirrored = Vec::new();
    let mut parts = Vec::new();
    let Some(meshes) = world.get_resource::<Assets<Mesh>>() else {
        return;
    };
    for (entity, place, mesh, material) in found {
        let Some(mesh) = meshes.get(&mesh) else {
            continue;
        };
        let Some(source) = read(mesh, place, material) else {
            continue;
        };
        let finishing = world
            .get::<GltfMaterialName>(entity)
            .is_some_and(|name| name.0.contains("Window") || name.0.contains("Engine"));
        parts.extend(split(mesh, &source, sources.len(), finishing));
        sources.push(source);
        mirrored.push(place.matrix3.determinant() < 0.0);
    }
    // Nothing loaded yet: leave the model alone.
    if parts.is_empty() {
        return;
    }
    let low = parts.iter().fold(Vec3::INFINITY, |low, p| low.min(p.low));
    let high = parts
        .iter()
        .fold(Vec3::NEG_INFINITY, |high, p| high.max(p.high));
    let middle = (low + high) * 0.5;
    let extent = (high - low).max_element();
    let steps = plan(&mut parts, middle, (high - low).length());
    let duration = (extent / 40.0).clamp(8.0, 14.0);
    // The last step still has to move in and cool down.
    let building = duration - FLY_SECONDS - GLOW_SECONDS;

    let glow = world
        .get_resource_or_init::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(1.0, 0.25, 0.02),
            ..default()
        });
    let place = world.get::<Transform>(model).copied().unwrap_or_default();
    let holder = world.spawn((place, Visibility::Inherited)).id();
    for step in &steps {
        let group = &parts[step.parts.clone()];
        let centre = group.iter().map(Part::centre).sum::<Vec3>() / group.len() as f32;
        let low = group.iter().fold(Vec3::INFINITY, |low, p| low.min(p.low));
        let high = group
            .iter()
            .fold(Vec3::NEG_INFINITY, |high, p| high.max(p.high));
        let size = high - low;
        // Long bodies grow from the stern forwards, wide and tall ones from
        // the middle of the model both ways.
        let (grows, anchor) = match step.phase {
            0 if size.z >= size.x && size.z >= size.y => {
                (Some(2), Vec3::new(middle.x, middle.y, high.z))
            }
            0 if size.x >= size.y => (Some(0), middle),
            0 => (Some(1), middle),
            _ => (None, middle),
        };
        let at = step.at * building;
        let span = if grows.is_some() {
            (step.slot * building).max(FLY_SECONDS)
        } else {
            FLY_SECONDS
        };
        let entity = world
            .spawn((
                ChildOf(holder),
                BuildStep {
                    at,
                    span,
                    centre,
                    anchor,
                    grows,
                },
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        for (index, source) in sources.iter().enumerate() {
            let own: Vec<&Part> = group.iter().filter(|part| part.source == index).collect();
            if own.is_empty() {
                continue;
            }
            let mesh =
                world
                    .resource_mut::<Assets<Mesh>>()
                    .add(join(source, &own, mirrored[index]));
            world.spawn((
                ChildOf(entity),
                Mesh3d(mesh),
                MeshMaterial3d(glow.clone()),
                Glowing {
                    until: at + span + GLOW_SECONDS,
                    material: source.material.clone(),
                },
                Transform::default(),
                Visibility::Inherited,
            ));
        }
    }
    spawn_drones(world, holder, glow, extent);

    let shown = world
        .get::<Visibility>(model)
        .copied()
        .unwrap_or(Visibility::Inherited);
    if let Some(mut visibility) = world.get_mut::<Visibility>(model) {
        *visibility = Visibility::Hidden;
    }
    world.get_resource_or_init::<BuildState>().0 = Some(Site {
        model,
        shown,
        holder,
        elapsed: 0.0,
        duration,
        extent,
        focus: middle,
    });
}

/// A few repair drones with welding sparks around the latest step.
fn spawn_drones(world: &mut World, holder: Entity, glow: Handle<StandardMaterial>, extent: f32) {
    let spark = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::from_length((extent / 180.0).clamp(0.25, 1.5)));
    let scene = world
        .get_resource::<AssetServer>()
        .map(|server| server.load(GltfAssetLabel::Scene(0).from_asset(DRONE_MODEL.to_string())));
    for index in 0..DRONES {
        let drone = world
            .spawn((
                ChildOf(holder),
                BuildDrone(index),
                // Large enough to be seen next to a station.
                Transform::from_scale(Vec3::splat((extent / 90.0).clamp(0.6, 3.0))),
                Visibility::Inherited,
            ))
            .id();
        if let Some(scene) = &scene {
            world.spawn((
                ChildOf(drone),
                WorldAssetRoot(scene.clone()),
                Transform::default(),
                Visibility::Inherited,
            ));
        }
        world.spawn((
            ChildOf(holder),
            WeldSpark(index),
            Mesh3d(spark.clone()),
            MeshMaterial3d(glow.clone()),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
}

/// Where drone `index` hovers around `focus`.
fn hover(focus: Vec3, index: usize, elapsed: f32, extent: f32) -> Vec3 {
    let angle = index as f32 / DRONES as f32 * core::f32::consts::TAU + elapsed * 0.8;
    let radius = extent * 0.16 + 8.0;
    focus + Vec3::new(angle.cos(), 0.35 + 0.25 * (angle * 2.0).sin(), angle.sin()) * radius
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn animate_build(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<BuildState>,
    models: Query<(), Without<BuildStep>>,
    mut steps: Query<(&BuildStep, &mut Transform, &mut Visibility)>,
    glowing: Query<(Entity, &Glowing)>,
    mut drones: Query<(&BuildDrone, &mut Transform), Without<BuildStep>>,
    mut sparks: Query<
        (&WeldSpark, &mut Transform, &mut Visibility),
        (Without<BuildStep>, Without<BuildDrone>),
    >,
) {
    let Some(site) = state.0.as_mut() else {
        return;
    };
    site.elapsed += time.delta_secs();
    // Done, or the model is gone (the viewer moved on or closed).
    if site.elapsed >= site.duration || models.get(site.model).is_err() {
        let (model, shown, holder) = (site.model, site.shown, site.holder);
        state.0 = None;
        commands.entity(holder).try_despawn();
        if let Ok(mut entity) = commands.get_entity(model) {
            entity.try_insert(shown);
        }
        return;
    }
    let elapsed = site.elapsed;
    let mut latest = 0.0;
    for (step, mut transform, mut visibility) in &mut steps {
        if elapsed < step.at {
            continue;
        }
        if step.at >= latest {
            latest = step.at;
            site.focus = step.centre;
        }
        visibility.set_if_neq(Visibility::Inherited);
        *transform = placed(step, (elapsed - step.at) / step.span);
    }
    for (entity, glow) in &glowing {
        if elapsed >= glow.until {
            commands
                .entity(entity)
                .insert(MeshMaterial3d(glow.material.clone()))
                .remove::<Glowing>();
        }
    }
    let ease = 1.0 - (-4.0 * time.delta_secs()).exp();
    let mut places = [Vec3::ZERO; DRONES];
    for (drone, mut transform) in &mut drones {
        let target = hover(site.focus, drone.0, elapsed, site.extent);
        transform.translation = if transform.translation == Vec3::ZERO {
            target
        } else {
            transform.translation.lerp(target, ease)
        };
        transform.look_at(site.focus, Vec3::Y);
        places[drone.0] = transform.translation;
    }
    for (spark, mut transform, mut visibility) in &mut sparks {
        // Flicker somewhere between the drone and its work.
        let beat = (elapsed * 17.0) as usize + spark.0 * 3;
        let reach = 0.55 + 0.1 * (beat % 4) as f32;
        transform.translation = places[spark.0].lerp(site.focus, reach);
        transform.rotation = Quat::from_rotation_y(beat as f32);
        visibility.set_if_neq(if beat.is_multiple_of(3) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn model(world: &mut World) -> Entity {
        world.init_resource::<Time>();
        world.init_resource::<BuildState>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        // A large body and two small ones, all in one mesh like a GLB.
        let mut mesh = Mesh::from(Cuboid::new(20.0, 4.0, 40.0));
        for x in [-14.0, 14.0] {
            let small = Mesh::from(Cuboid::from_length(2.0)).translated_by(Vec3::new(x, 0.0, 0.0));
            mesh.merge(&small).unwrap();
        }
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        let root = world
            .spawn((Transform::from_xyz(5.0, 0.0, 0.0), Visibility::Visible))
            .id();
        world.spawn((
            ChildOf(root),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Inherited,
        ));
        root
    }

    fn run(world: &mut World, seconds: f32) {
        let animate = world.register_system(animate_build);
        for _ in 0..(seconds * 20.0) as u32 {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(50));
            world.run_system(animate).unwrap();
        }
    }

    fn count<T: Component>(world: &mut World) -> usize {
        world.query::<&T>().iter(world).count()
    }

    #[test]
    fn a_model_is_built_from_its_parts_and_shown_again() {
        let mut world = World::new();
        let root = model(&mut world);
        toggle_build(&mut world, root);
        assert!(is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Hidden));
        assert_eq!(count::<BuildStep>(&mut world), 3);
        assert_eq!(count::<BuildDrone>(&mut world), DRONES);
        // The large body is the first step and grows from its stern.
        let first = world
            .query::<&BuildStep>()
            .iter(&world)
            .find(|step| step.at == 0.0)
            .unwrap();
        assert!(first.centre.length() < 0.01);
        assert_eq!(first.grows, Some(2));
        let start = placed(first, 0.0);
        assert!(start.scale.z < 0.1 && start.scale.x == 1.0);
        assert!((start.transform_point(Vec3::new(0.0, 0.0, 20.0)).z - 20.0).abs() < 0.01);
        assert_eq!(placed(first, 1.0), Transform::default());
        // It takes about half of the whole time.
        assert!(first.span > 3.0, "{}", first.span);

        run(&mut world, 5.0);
        assert!(is_building(&world, root));
        run(&mut world, 4.0);
        assert!(!is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Visible));
        assert_eq!(count::<BuildStep>(&mut world), 0);
        assert_eq!(count::<BuildDrone>(&mut world), 0);
    }

    #[test]
    fn building_can_be_stopped_and_ends_with_its_model() {
        let mut world = World::new();
        let root = model(&mut world);
        toggle_build(&mut world, root);
        toggle_build(&mut world, root);
        assert!(!is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Visible));
        assert_eq!(count::<BuildStep>(&mut world), 0);

        toggle_build(&mut world, root);
        world.despawn(root);
        run(&mut world, 0.1);
        assert_eq!(count::<BuildStep>(&mut world), 0);
        assert_eq!(count::<BuildDrone>(&mut world), 0);
    }
}
