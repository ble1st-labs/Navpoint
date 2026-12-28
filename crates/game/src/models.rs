use bevy::{
    mesh::{Capsule3dMeshBuilder, ConeMeshBuilder, CylinderMeshBuilder, MeshBuilder},
    prelude::*,
};
use navpoint_simulation::{
    Activity, Asteroid, DockedTo, EscapePodEjected, Heading, NpcMiner, NpcShip, PlayerShip,
    Position, ShipClassId, ShipState, Station, TestSector,
};

#[derive(Component)]
pub(crate) struct PrimaryMaterial(Handle<StandardMaterial>);

#[derive(Component)]
pub(crate) struct HullVisual;

#[derive(Component)]
pub(crate) struct ScoutVisual;

#[derive(Component)]
pub(crate) struct CapsuleVisual;

#[derive(Component)]
struct CapsuleMount {
    offset: Vec3,
}

/// Visual children of a jumpgate; the purple diamond placeholder.
#[derive(Component)]
pub(crate) struct GateVisual;

/// Visual marker for the procedural mining ship hull fallback.
#[derive(Component)]
pub(crate) struct MinerVisual;

/// Visual marker for a rocky mineable asteroid.
#[derive(Component)]
pub(crate) struct AsteroidVisual;

#[derive(Component)]
struct EjectionVisualApplied;

#[derive(Clone)]
struct SharedMeshes {
    ship_tail: Handle<Mesh>,
    scout_body: Handle<Mesh>,
    scout_wing: Handle<Mesh>,
    scout_engine: Handle<Mesh>,
    escape_capsule: Handle<Mesh>,
    escape_canopy: Handle<Mesh>,
    station_core: Handle<Mesh>,
    station_boom: Handle<Mesh>,
    station_panel: Handle<Mesh>,
    station_antenna: Handle<Mesh>,
    gate_diamond: Handle<Mesh>,
    miner_body: Handle<Mesh>,
    miner_prong: Handle<Mesh>,
    asteroid_rock: Handle<Mesh>,
}

#[derive(Resource, Clone)]
struct SharedModels {
    meshes: SharedMeshes,
    dark: Handle<StandardMaterial>,
    panel: Handle<StandardMaterial>,
    engine: Handle<StandardMaterial>,
    scout_accent: Handle<StandardMaterial>,
    capsule: Handle<StandardMaterial>,
    canopy: Handle<StandardMaterial>,
    gate: Handle<StandardMaterial>,
    miner_sand: Handle<StandardMaterial>,
    miner_hazard: Handle<StandardMaterial>,
    asteroid_rock: Handle<StandardMaterial>,
}

pub(crate) fn station_color(id: usize) -> Color {
    match id {
        0 => Color::srgb(1.0, 0.65, 0.2),
        1 => Color::srgb(0.9, 0.35, 0.8),
        2 => Color::srgb(0.3, 0.55, 1.0),
        _ => Color::WHITE,
    }
}

fn player_color(docked: bool) -> Color {
    if docked {
        Color::srgb(1.0, 0.85, 0.25)
    } else {
        Color::srgb(0.25, 0.8, 1.0)
    }
}

pub(crate) fn npc_color(activity: Activity) -> Color {
    match activity {
        Activity::Active => Color::srgb(0.3, 1.0, 0.55),
        Activity::Inactive => Color::srgb(0.55, 0.35, 0.75),
    }
}

fn model_material(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        metallic: 0.35,
        perceptual_roughness: 0.4,
        ..default()
    }
}

/// Marker for supplemental omnidirectional studio fill lights enabled in the
/// Model Viewer and the 4th Fleet Showroom sector so ships have no dark sides.
#[derive(Component)]
pub(crate) struct StudioFillLight {
    active_illuminance: f32,
}

const DEFAULT_AMBIENT_COLOR: Color = Color::srgb(0.45, 0.55, 0.75);
const DEFAULT_AMBIENT_BRIGHTNESS: f32 = 140.0;
const STUDIO_AMBIENT_COLOR: Color = Color::srgb(0.84, 0.89, 0.96);
const STUDIO_AMBIENT_BRIGHTNESS: f32 = 560.0;

/// Shared screen-independent lighting.  It is created once at application
/// startup so the menu and catalog viewer have the same basic illumination as
/// the lazily initialized sector.  In the Model Viewer and `SHOWROOM_SECTOR`,
/// [`sync_lighting_mode`] activates the surrounding studio fill rig and higher
/// neutral ambient light so every side (dorsal, ventral, port, starboard, bow,
/// stern) is evenly lit without harsh dark shadows.
pub(crate) fn spawn_lighting(world: &mut World) {
    world.insert_resource(GlobalAmbientLight {
        color: DEFAULT_AMBIENT_COLOR,
        brightness: DEFAULT_AMBIENT_BRIGHTNESS,
        ..default()
    });
    // Primary space key light (upper front-right).
    world.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::ZYX,
            0.0,
            1.0,
            -core::f32::consts::FRAC_PI_4,
        )),
    ));

    // Five supplemental studio fill lights covering all remaining directions
    // (opposite flank, bow/stern, and ventral underside).  Disabled outside
    // Model Viewer and Showroom so regular sectors keep their space contrast.
    let fill_lights = [
        (
            Vec3::new(-1.0, 0.65, -0.85),
            Color::srgb(0.96, 0.97, 1.0),
            3800.0,
        ),
        (
            Vec3::new(-0.9, 0.55, 0.9),
            Color::srgb(0.94, 0.97, 1.0),
            3400.0,
        ),
        (
            Vec3::new(0.9, 0.55, -0.9),
            Color::srgb(1.0, 0.97, 0.93),
            3400.0,
        ),
        (
            Vec3::new(-0.75, -0.85, 0.65),
            Color::srgb(0.88, 0.93, 1.0),
            3200.0,
        ),
        (
            Vec3::new(0.75, -0.85, -0.65),
            Color::srgb(0.92, 0.95, 1.0),
            3200.0,
        ),
    ];
    for (from_dir, color, active_illuminance) in fill_lights {
        world.spawn((
            StudioFillLight { active_illuminance },
            DirectionalLight {
                color,
                illuminance: 0.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(from_dir).looking_at(Vec3::ZERO, Vec3::Y),
            Visibility::Hidden,
        ));
    }
}

/// Enable omnidirectional studio lighting in the Model Viewer and in the 4th
/// Fleet Showroom sector; restore standard space lighting everywhere else.
pub(crate) fn sync_lighting_mode(
    screen: Res<crate::AppScreen>,
    active_sector: Option<Res<navpoint_simulation::ActiveSector>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fills: Query<(&StudioFillLight, &mut DirectionalLight, &mut Visibility)>,
) {
    let studio_active = *screen == crate::AppScreen::ModelViewer
        || (*screen == crate::AppScreen::Sector
            && active_sector.is_some_and(|s| s.0 == navpoint_simulation::SHOWROOM_SECTOR));

    let (target_color, target_brightness) = if studio_active {
        (STUDIO_AMBIENT_COLOR, STUDIO_AMBIENT_BRIGHTNESS)
    } else {
        (DEFAULT_AMBIENT_COLOR, DEFAULT_AMBIENT_BRIGHTNESS)
    };
    if ambient.color != target_color {
        ambient.color = target_color;
    }
    if (ambient.brightness - target_brightness).abs() > f32::EPSILON {
        ambient.brightness = target_brightness;
    }

    let target_vis = if studio_active {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (fill, mut light, mut visibility) in &mut fills {
        let target_lux = if studio_active {
            fill.active_illuminance
        } else {
            0.0
        };
        if (light.illuminance - target_lux).abs() > f32::EPSILON {
            light.illuminance = target_lux;
        }
        if *visibility != target_vis {
            *visibility = target_vis;
        }
    }
}

pub(crate) fn spawn_models(world: &mut World) {
    ensure_shared_models(world);
    let shared = world.resource::<SharedModels>().clone();
    let sector = world.resource::<TestSector>().clone();

    for &entity in &sector.stations {
        let position = world
            .get::<Position>(entity)
            .expect("station position missing")
            .0;
        let station = *world
            .get::<Station>(entity)
            .expect("station component missing");
        present_station(world, entity, position, station.id, &shared);
    }

    let player_position = world
        .get::<Position>(sector.player)
        .expect("player position missing")
        .0;
    let player_heading = *world
        .get::<Heading>(sector.player)
        .expect("player heading missing");
    present_ship(
        world,
        sector.player,
        player_position,
        player_heading.forward(),
        player_color(false),
        &shared,
    );

    for &entity in &sector.npcs {
        let position = world
            .get::<Position>(entity)
            .expect("NPC position missing")
            .0;
        let heading = *world.get::<Heading>(entity).expect("NPC heading missing");
        let activity = *world.get::<Activity>(entity).expect("NPC activity missing");
        let is_miner = world
            .get::<ShipState>(entity)
            .is_some_and(|state| state.class.id == ShipClassId::Miner);
        if is_miner {
            present_miner_ship(world, entity, position, heading.forward(), &shared);
        } else {
            present_ship(
                world,
                entity,
                position,
                heading.forward(),
                npc_color(activity),
                &shared,
            );
        }
    }

    for &entity in &sector.gates {
        let position = world
            .get::<Position>(entity)
            .expect("gate position missing")
            .0;
        present_gate(world, entity, position, &shared);
    }

    let asteroids = {
        let mut query = world.query::<(Entity, &Position, &Asteroid)>();
        query
            .iter(world)
            .map(|(e, pos, ast)| (e, pos.0, ast.radius))
            .collect::<Vec<_>>()
    };
    for (entity, position, radius) in asteroids {
        present_asteroid(world, entity, position, radius, &shared);
    }
}

/// Build a deterministic low-poly faceted rock mesh of approximate unit radius
/// so every face catches directional lighting and matches the spherical hitbox.
fn build_faceted_asteroid_mesh() -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().ico(2).expect("ico sphere");
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for pos in positions.iter_mut() {
            let p = Vec3::from_array(*pos);
            let wave = (p.x * 3.1 + p.y * 2.3).sin() * 0.08
                + (p.y * 4.7 - p.z * 2.9).cos() * 0.07
                + (p.z * 5.3 + p.x * 1.9).sin() * 0.05;
            let scale = (1.0 + wave).clamp(0.84, 1.08);
            *pos = (p * scale).to_array();
        }
    }
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// Build the shared meshes and materials once and keep them as a resource so
/// repeated presentations after sector transitions reuse the same handles.
fn ensure_shared_models(world: &mut World) {
    if world.get_resource::<SharedModels>().is_some() {
        return;
    }
    let meshes = {
        let mut assets = world.resource_mut::<Assets<Mesh>>();
        SharedMeshes {
            ship_tail: assets.add(Cuboid::new(1.5, 8.0, 7.0)),
            scout_body: assets.add(ConeMeshBuilder::new(2.8, 28.0, 5).build()),
            scout_wing: assets.add(ConeMeshBuilder::new(12.8, 18.0, 3).build()),
            scout_engine: assets.add(CylinderMeshBuilder::new(1.2, 5.0, 8).build()),
            escape_capsule: assets.add(Capsule3dMeshBuilder::new(1.0, 2.0, 8, 4).build()),
            escape_canopy: assets.add(Cuboid::new(1.4, 0.35, 1.8)),
            station_core: assets.add(Cuboid::new(24.0, 24.0, 24.0)),
            station_boom: assets.add(Cuboid::new(70.0, 5.0, 5.0)),
            station_panel: assets.add(Cuboid::new(26.0, 2.0, 16.0)),
            station_antenna: assets.add(Cylinder::new(1.5, 24.0)),
            gate_diamond: assets.add(Cone::new(18.0, 36.0)),
            miner_body: assets.add(Cuboid::new(9.2, 4.4, 37.0)),
            miner_prong: assets.add(Cuboid::new(3.6, 2.4, 44.0)),
            asteroid_rock: assets.add(build_faceted_asteroid_mesh()),
        }
    };
    let (
        dark,
        panel,
        engine,
        scout_accent,
        capsule,
        canopy,
        gate,
        miner_sand,
        miner_hazard,
        asteroid_rock,
    ) = {
        let mut assets = world.resource_mut::<Assets<StandardMaterial>>();
        (
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.055, 0.08, 0.12),
                metallic: 0.6,
                perceptual_roughness: 0.35,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.03, 0.12, 0.25),
                metallic: 0.4,
                perceptual_roughness: 0.45,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.4, 0.85, 1.0),
                unlit: true,
                ..default()
            }),
            assets.add(model_material(Color::srgb(0.38, 0.28, 0.58))),
            assets.add(model_material(Color::srgb(0.86, 0.88, 0.93))),
            assets.add(model_material(Color::srgb(0.03, 0.32, 0.40))),
            assets.add(model_material(Color::srgb(0.55, 0.3, 0.95))),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.56, 0.52, 0.44),
                metallic: 0.2,
                perceptual_roughness: 0.68,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.38, 0.08),
                metallic: 0.2,
                perceptual_roughness: 0.55,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.34, 0.29, 0.25),
                metallic: 0.12,
                perceptual_roughness: 0.88,
                ..default()
            }),
        )
    };
    world.insert_resource(SharedModels {
        meshes,
        dark,
        panel,
        engine,
        scout_accent,
        capsule,
        canopy,
        gate,
        miner_sand,
        miner_hazard,
        asteroid_rock,
    });
}

/// Present one ship with the scout model.  All ships use the scout hull for
/// now (the released runtime model replaces the procedural visuals once it
/// is loaded); per-ship colors stay as they are.  Idempotent: a ship that
/// already carries visuals is left untouched, so re-presenting the sector
/// after a transition does not duplicate anything.
fn present_ship(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    forward: Vec3,
    color: Color,
    shared: &SharedModels,
) {
    if world.get::<PrimaryMaterial>(entity).is_some() {
        return;
    }
    let primary = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(model_material(color));
    let capsule_offset = Vec3::new(0.0, 1.2, -2.0);
    world.entity_mut(entity).insert((
        model_transform(position, forward),
        PrimaryMaterial(primary.clone()),
        CapsuleMount {
            offset: capsule_offset,
        },
        Visibility::default(),
    ));

    spawn_scout_ship(world, entity, &primary, shared);
    spawn_capsule(world, entity, capsule_offset, 1.0, shared);
    // In the live app (`AssetServer` present), attach the ship's exact released
    // GLB model and hide the procedural fallback immediately so no procedural
    // ships appear on screen.  Headless tests without `AssetServer` keep the
    // deterministic fallback visible.
    let class_id = world
        .get::<ShipState>(entity)
        .map_or(ShipClassId::Scout, |state| state.class.id);
    if world.get_resource::<AssetServer>().is_some() {
        hide_procedural_scout_visuals(world, entity);
    }
    match class_id {
        ShipClassId::Scout => crate::scout_asset::request_scout_model(world, entity),
        ShipClassId::Standard | ShipClassId::Hauler => {
            crate::fleet_assets::request_ship_model(
                world,
                entity,
                crate::fleet_assets::ship_asset_id_for_class(class_id),
                true,
            );
        }
        ShipClassId::Miner => crate::miner_asset::request_miner_model(world, entity),
    }
}

/// Present the autonomous Schürfer mining ship (`ship.concept.11.schuerfer`),
/// attaching the released runtime GLB once loaded with a procedural catamaran
/// fallback.  Idempotent per entity.
fn present_miner_ship(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    forward: Vec3,
    shared: &SharedModels,
) {
    if world.get::<PrimaryMaterial>(entity).is_some() {
        return;
    }
    let capsule_offset = Vec3::new(0.0, 4.15, -1.2);
    world.entity_mut(entity).insert((
        model_transform(position, forward),
        PrimaryMaterial(shared.miner_sand.clone()),
        CapsuleMount {
            offset: capsule_offset,
        },
        Visibility::default(),
    ));
    let body = spawn_hull_child(
        world,
        entity,
        shared.meshes.miner_body.clone(),
        &shared.dark,
        Transform::from_xyz(0.0, 1.5, 3.0),
    );
    world.entity_mut(body).insert(MinerVisual);
    for side in [-5.3_f32, 5.3_f32] {
        spawn_hull_child(
            world,
            entity,
            shared.meshes.miner_prong.clone(),
            &shared.miner_sand,
            Transform::from_xyz(side, 0.4, -2.0),
        );
    }
    spawn_hull_child(
        world,
        entity,
        shared.meshes.station_panel.clone(),
        &shared.miner_hazard,
        Transform::from_xyz(0.0, 0.6, -21.0).with_scale(Vec3::new(0.5, 0.5, 0.3)),
    );
    spawn_capsule(world, entity, capsule_offset, 1.0, shared);
    if world.get_resource::<AssetServer>().is_some() {
        hide_procedural_scout_visuals(world, entity);
    }
    crate::miner_asset::request_miner_model(world, entity);
}

/// Present one solid rocky asteroid scaled to its exact simulation collision radius.
fn present_asteroid(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    radius: f32,
    shared: &SharedModels,
) {
    if world.get::<PrimaryMaterial>(entity).is_some() {
        return;
    }
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        PrimaryMaterial(shared.asteroid_rock.clone()),
        Visibility::default(),
    ));
    let rock = spawn_child(
        world,
        entity,
        shared.meshes.asteroid_rock.clone(),
        &shared.asteroid_rock,
        Transform::from_scale(Vec3::splat(radius)),
    );
    world.entity_mut(rock).insert(AsteroidVisual);
}

fn spawn_scout_ship(
    world: &mut World,
    entity: Entity,
    primary: &Handle<StandardMaterial>,
    shared: &SharedModels,
) {
    let body = spawn_hull_child(
        world,
        entity,
        shared.meshes.scout_body.clone(),
        primary,
        Transform::from_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2)),
    );
    world.entity_mut(body).insert(ScoutVisual);
    spawn_hull_child(
        world,
        entity,
        shared.meshes.scout_wing.clone(),
        &shared.scout_accent,
        Transform::from_xyz(0.0, 0.0, 4.0)
            .with_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1.0, 1.0, 0.06)),
    );
    spawn_hull_child(
        world,
        entity,
        shared.meshes.ship_tail.clone(),
        &shared.dark,
        Transform::from_xyz(0.0, 2.8, 10.0).with_scale(Vec3::new(0.7, 0.55, 0.8)),
    );
    for x in [-4.0, 4.0] {
        spawn_hull_child(
            world,
            entity,
            shared.meshes.scout_engine.clone(),
            &shared.engine,
            Transform::from_xyz(x, 0.0, 10.0)
                .with_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2)),
        );
    }
}

fn spawn_capsule(
    world: &mut World,
    entity: Entity,
    offset: Vec3,
    scale: f32,
    shared: &SharedModels,
) {
    let body = spawn_child(
        world,
        entity,
        shared.meshes.escape_capsule.clone(),
        &shared.capsule,
        Transform::from_translation(offset)
            .with_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::splat(scale)),
    );
    world.entity_mut(body).insert(CapsuleVisual);
    let canopy = spawn_child(
        world,
        entity,
        shared.meshes.escape_canopy.clone(),
        &shared.canopy,
        Transform::from_translation(offset + Vec3::new(0.0, 0.85 * scale, -0.25 * scale))
            .with_scale(Vec3::splat(scale)),
    );
    world.entity_mut(canopy).insert(CapsuleVisual);
}

/// Hide exactly the procedural hull and escape-capsule children of `owner`
/// after its runtime GLB model was attached.  Hardpoint views and any other
/// children keep their visibility, and the ejection logic can still unhide
/// the capsule children for the ejected-pod presentation.
pub(crate) fn hide_procedural_scout_visuals(world: &mut World, owner: Entity) {
    let children = {
        let mut query = world
            .query_filtered::<Entity, (With<ChildOf>, Or<(With<HullVisual>, With<CapsuleVisual>)>)>(
            );
        query
            .iter(world)
            .filter(|entity| {
                world
                    .get::<ChildOf>(*entity)
                    .is_some_and(|child| child.parent() == owner)
            })
            .collect::<Vec<_>>()
    };
    for child in children {
        world.entity_mut(child).insert(Visibility::Hidden);
    }
}

/// Present one station; idempotent like [`present_ship`].
fn present_station(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    id: usize,
    shared: &SharedModels,
) {
    if world.get::<PrimaryMaterial>(entity).is_some() {
        return;
    }
    let primary = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(model_material(station_color(id)));
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        PrimaryMaterial(primary.clone()),
        Visibility::default(),
    ));

    spawn_child(
        world,
        entity,
        shared.meshes.station_core.clone(),
        &primary,
        Transform::default(),
    );
    spawn_child(
        world,
        entity,
        shared.meshes.station_boom.clone(),
        &shared.dark,
        Transform::default(),
    );
    spawn_child(
        world,
        entity,
        shared.meshes.station_boom.clone(),
        &shared.dark,
        Transform::from_rotation(Quat::from_rotation_y(core::f32::consts::FRAC_PI_2)),
    );
    for (x, z, rotation) in [
        (-43.0, 0.0, Quat::IDENTITY),
        (43.0, 0.0, Quat::IDENTITY),
        (
            0.0,
            -43.0,
            Quat::from_rotation_y(core::f32::consts::FRAC_PI_2),
        ),
        (
            0.0,
            43.0,
            Quat::from_rotation_y(core::f32::consts::FRAC_PI_2),
        ),
    ] {
        spawn_child(
            world,
            entity,
            shared.meshes.station_panel.clone(),
            &shared.panel,
            Transform::from_xyz(x, 0.0, z).with_rotation(rotation),
        );
    }
    spawn_child(
        world,
        entity,
        shared.meshes.station_antenna.clone(),
        &shared.dark,
        Transform::from_xyz(0.0, 24.0, 0.0),
    );
}

/// Present one jumpgate as the purple diamond placeholder: two cones
/// tip to tip.  Idempotent like [`present_ship`].
fn present_gate(world: &mut World, entity: Entity, position: Vec3, shared: &SharedModels) {
    if world.get::<PrimaryMaterial>(entity).is_some() {
        return;
    }
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        PrimaryMaterial(shared.gate.clone()),
        Visibility::default(),
    ));
    let gate = &shared.gate;
    let mesh = shared.meshes.gate_diamond.clone();
    let upper = spawn_child(
        world,
        entity,
        mesh.clone(),
        gate,
        Transform::from_xyz(0.0, 18.0, 0.0),
    );
    world.entity_mut(upper).insert(GateVisual);
    let lower = spawn_child(
        world,
        entity,
        mesh,
        gate,
        Transform::from_xyz(0.0, -18.0, 0.0)
            .with_rotation(Quat::from_rotation_x(core::f32::consts::PI)),
    );
    world.entity_mut(lower).insert(GateVisual);
}

fn spawn_child(
    world: &mut World,
    parent: Entity,
    mesh: Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) -> Entity {
    world
        .spawn((
            ChildOf(parent),
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            transform,
            Visibility::Inherited,
        ))
        .id()
}

fn spawn_hull_child(
    world: &mut World,
    parent: Entity,
    mesh: Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) -> Entity {
    let child = spawn_child(world, parent, mesh, material, transform);
    world.entity_mut(child).insert(HullVisual);
    child
}

fn model_transform(position: Vec3, forward: Vec3) -> Transform {
    let forward = if forward.length_squared() > 0.0001 {
        forward.normalize()
    } else {
        Vec3::NEG_Z
    };
    Transform::from_translation(position).looking_at(position + forward, Vec3::Y)
}

type PlayerModelData = (
    &'static Position,
    &'static Heading,
    Option<&'static DockedTo>,
    &'static mut Transform,
    &'static PrimaryMaterial,
);
type NpcModelData = (
    &'static Position,
    &'static Heading,
    &'static Activity,
    &'static mut Transform,
    &'static PrimaryMaterial,
    Has<NpcMiner>,
);
type PlayerModelFilter = (With<PlayerShip>, Without<NpcShip>);
type NpcModelFilter = (With<NpcShip>, Without<PlayerShip>);

pub(crate) fn sync_models(
    mut players: Query<PlayerModelData, PlayerModelFilter>,
    mut npcs: Query<NpcModelData, NpcModelFilter>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (position, heading, docked, mut transform, primary) in &mut players {
        let next_tf = Transform::from_translation(position.0).with_rotation(heading.rotation());
        if *transform != next_tf {
            *transform = next_tf;
        }
        let next_color = player_color(docked.is_some());
        if materials
            .get(&primary.0)
            .is_some_and(|material| material.base_color != next_color)
            && let Some(mut material) = materials.get_mut(&primary.0)
        {
            material.base_color = next_color;
        }
    }
    for (position, heading, activity, mut transform, primary, is_miner) in &mut npcs {
        // Heading is the simulation-owned render frame for owner-local M2
        // hardpoints; legacy NPC velocity integration is unchanged.
        let next_tf = model_transform(position.0, heading.forward());
        if *transform != next_tf {
            *transform = next_tf;
        }
        if !is_miner {
            let next_color = npc_color(*activity);
            if materials
                .get(&primary.0)
                .is_some_and(|material| material.base_color != next_color)
                && let Some(mut material) = materials.get_mut(&primary.0)
            {
                material.base_color = next_color;
            }
        }
    }
}

/// Apply the hull-to-pod presentation once per ejected owner.  The simulation
/// root stays visible so screen visibility and transform synchronization keep
/// working; hardpoint view hierarchies are removed completely and only the
/// hull children are hidden.
pub(crate) fn sync_escape_pod_visuals(world: &mut World) {
    let roots = {
        let mut query = world.query_filtered::<
            (Entity, &CapsuleMount),
            (With<EscapePodEjected>, Without<EjectionVisualApplied>),
        >();
        query
            .iter(world)
            .map(|(entity, mount)| (entity, mount.offset))
            .collect::<Vec<_>>()
    };
    for (root, capsule_offset) in roots {
        crate::hardpoint_view::despawn_hardpoint_views_for_owner(world, root);
        let children = {
            let mut query = world.query::<(Entity, &ChildOf, Has<CapsuleVisual>)>();
            query
                .iter(world)
                .filter(|(_, child, _)| child.parent() == root)
                .map(|(entity, _, capsule)| (entity, capsule))
                .collect::<Vec<_>>()
        };
        for (child, capsule) in children {
            if capsule {
                world.entity_mut(child).insert(Visibility::Inherited);
                if let Some(mut transform) = world.get_mut::<Transform>(child) {
                    transform.translation -= capsule_offset;
                }
            } else {
                world.entity_mut(child).insert(Visibility::Hidden);
            }
        }
        world.entity_mut(root).insert(EjectionVisualApplied);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardpoint_view::{
        reconcile_hardpoint_views, spawn_hardpoint_views, sync_aim_pivots,
    };
    use navpoint_simulation::{queue_escape_pod_ejection, spawn_game_sector, step};

    fn world_with_models() -> World {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        spawn_game_sector(&mut world);
        spawn_models(&mut world);
        spawn_hardpoint_views(&mut world);
        world
    }

    fn direct_children(world: &mut World, root: Entity) -> Vec<(Entity, bool)> {
        let mut query = world.query::<(Entity, &ChildOf, Has<CapsuleVisual>)>();
        query
            .iter(world)
            .filter(|(_, child, _)| child.parent() == root)
            .map(|(entity, _, capsule)| (entity, capsule))
            .collect()
    }

    #[test]
    fn game_player_uses_scout_geometry_and_all_ships_have_a_capsule() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        let player_children = direct_children(&mut world, sector.player);
        assert_eq!(
            player_children
                .iter()
                .filter(|(entity, _)| world.get::<ScoutVisual>(*entity).is_some())
                .count(),
            1
        );
        assert_eq!(
            player_children
                .iter()
                .filter(|(_, capsule)| *capsule)
                .count(),
            2
        );
        assert_eq!(
            world.get::<CapsuleMount>(sector.player).unwrap().offset,
            Vec3::new(0.0, 1.2, -2.0)
        );
        // Patrol NPCs use the scout hull; mining ships use the Schürfer hull.
        for npc in &sector.npcs {
            let children = direct_children(&mut world, *npc);
            if world.get::<NpcMiner>(*npc).is_some() {
                assert_eq!(
                    children
                        .iter()
                        .filter(|(entity, _)| world.get::<MinerVisual>(*entity).is_some())
                        .count(),
                    1
                );
            } else {
                assert_eq!(
                    children
                        .iter()
                        .filter(|(entity, _)| world.get::<ScoutVisual>(*entity).is_some())
                        .count(),
                    1
                );
            }
            assert_eq!(children.iter().filter(|(_, capsule)| *capsule).count(), 2);
        }
        // The jumpgate is presented as the purple diamond placeholder.
        assert_eq!(sector.gates.len(), 3);
        let gate_children = direct_children(&mut world, sector.gates[0]);
        assert_eq!(
            gate_children
                .iter()
                .filter(|(entity, _)| world.get::<GateVisual>(*entity).is_some())
                .count(),
            2
        );
    }

    /// A child with `Visibility::Visible` would show through its hidden sector
    /// root and cover the model in the viewer.
    #[test]
    fn no_presented_child_overrides_its_hidden_root() {
        let mut world = world_with_models();
        let mut meshes = world.query_filtered::<&Visibility, (With<Mesh3d>, With<ChildOf>)>();
        let found = meshes.iter(&world).copied().collect::<Vec<_>>();
        assert!(!found.is_empty());
        assert!(!found.contains(&Visibility::Visible));
    }

    #[test]
    fn ejection_hides_hull_and_hardpoints_and_recenters_only_the_capsule() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        let npc = sector.npcs[0];
        let offset = world.get::<CapsuleMount>(npc).unwrap().offset;
        let children = direct_children(&mut world, npc);
        let body = children
            .iter()
            .find(|(entity, capsule)| {
                *capsule && world.get::<Transform>(*entity).unwrap().translation == offset
            })
            .map(|(entity, _)| *entity)
            .expect("stowed capsule body");
        assert!(
            children
                .iter()
                .any(|(entity, capsule)| { *capsule && *entity != body })
        );

        queue_escape_pod_ejection(&mut world, npc);
        step(&mut world);
        sync_escape_pod_visuals(&mut world);

        // Hardpoint view entities for the ejected ship must be removed completely.
        let remaining_hardpoints = {
            let mut query = world.query::<&crate::hardpoint_view::HardpointView>();
            query.iter(&world).filter(|view| view.owner == npc).count()
        };
        assert_eq!(
            remaining_hardpoints, 0,
            "hardpoints must be removed on escape pod eject"
        );
        // Re-running spawn_hardpoint_views must not recreate them either.
        spawn_hardpoint_views(&mut world);
        let recreated_hardpoints = {
            let mut query = world.query::<&crate::hardpoint_view::HardpointView>();
            query.iter(&world).filter(|view| view.owner == npc).count()
        };
        assert_eq!(
            recreated_hardpoints, 0,
            "hardpoints must not respawn on ejected ship"
        );

        for (child, capsule) in direct_children(&mut world, npc) {
            let visibility = world.get::<Visibility>(child).unwrap();
            if capsule {
                assert_eq!(visibility, &Visibility::Inherited);
            } else {
                assert_eq!(visibility, &Visibility::Hidden, "child {child:?}");
            }
        }
        assert_eq!(
            world.get::<Transform>(body).unwrap().translation,
            Vec3::ZERO
        );
        assert_ne!(world.get::<Visibility>(npc), Some(&Visibility::Hidden));

        let capsule_transforms = direct_children(&mut world, npc)
            .into_iter()
            .filter(|(_, capsule)| *capsule)
            .map(|(entity, _)| (entity, world.get::<Transform>(entity).unwrap().translation))
            .collect::<Vec<_>>();
        let mut schedule = Schedule::default();
        schedule.add_systems(
            (
                reconcile_hardpoint_views,
                sync_aim_pivots,
                sync_escape_pod_visuals,
            )
                .chain(),
        );

        // Several real reconcile/aim/visual frames must not re-show hull or
        // hardpoint roots and must never subtract the capsule offset twice.
        for _ in 0..3 {
            schedule.run(&mut world);
            for (child, capsule) in direct_children(&mut world, npc) {
                let visibility = world.get::<Visibility>(child).unwrap();
                if capsule {
                    assert_eq!(visibility, &Visibility::Inherited);
                } else {
                    assert_eq!(visibility, &Visibility::Hidden, "child {child:?}");
                }
            }
            for (entity, translation) in &capsule_transforms {
                assert_eq!(
                    world.get::<Transform>(*entity).unwrap().translation,
                    *translation
                );
            }
            assert_ne!(world.get::<Visibility>(npc), Some(&Visibility::Hidden));
        }
    }

    #[test]
    fn studio_lighting_activates_only_in_model_viewer_and_showroom_sector() {
        let mut world = World::new();
        spawn_lighting(&mut world);
        world.insert_resource(crate::AppScreen::MainMenu);
        world.insert_resource(navpoint_simulation::ActiveSector(
            navpoint_simulation::HOME_SECTOR,
        ));
        let mut schedule = Schedule::default();
        schedule.add_systems(sync_lighting_mode);

        let fill_count = |world: &mut World| -> (usize, usize) {
            let mut q =
                world.query_filtered::<(&DirectionalLight, &Visibility), With<StudioFillLight>>();
            let total = q.iter(world).count();
            let active = q
                .iter(world)
                .filter(|(l, v)| l.illuminance > 0.0 && **v == Visibility::Visible)
                .count();
            (total, active)
        };

        // MainMenu -> default lighting, fills off.
        schedule.run(&mut world);
        assert_eq!(fill_count(&mut world), (5, 0));
        assert_eq!(
            world.resource::<GlobalAmbientLight>().brightness,
            DEFAULT_AMBIENT_BRIGHTNESS
        );

        // ModelViewer -> studio omnidirectional lighting on.
        *world.resource_mut::<crate::AppScreen>() = crate::AppScreen::ModelViewer;
        schedule.run(&mut world);
        assert_eq!(fill_count(&mut world), (5, 5));
        assert_eq!(
            world.resource::<GlobalAmbientLight>().brightness,
            STUDIO_AMBIENT_BRIGHTNESS
        );

        // Regular sector (HOME) -> default space lighting.
        *world.resource_mut::<crate::AppScreen>() = crate::AppScreen::Sector;
        *world.resource_mut::<navpoint_simulation::ActiveSector>() =
            navpoint_simulation::ActiveSector(navpoint_simulation::HOME_SECTOR);
        schedule.run(&mut world);
        assert_eq!(fill_count(&mut world), (5, 0));
        assert_eq!(
            world.resource::<GlobalAmbientLight>().brightness,
            DEFAULT_AMBIENT_BRIGHTNESS
        );

        // Showroom sector (FLEET) -> studio omnidirectional lighting on.
        *world.resource_mut::<navpoint_simulation::ActiveSector>() =
            navpoint_simulation::ActiveSector(navpoint_simulation::SHOWROOM_SECTOR);
        schedule.run(&mut world);
        assert_eq!(fill_count(&mut world), (5, 5));
        assert_eq!(
            world.resource::<GlobalAmbientLight>().brightness,
            STUDIO_AMBIENT_BRIGHTNESS
        );
    }
}
