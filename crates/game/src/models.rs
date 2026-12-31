//! Lighting and the sector presentation.  Ships show released GLB models only
//! (see [`crate::fleet_assets`]).  Stations, jumpgates and asteroids have no
//! GLB and are built from code here.

use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;
use navpoint_simulation::{
    Activity, Asteroid, EscapePodEjected, Heading, Moored, NpcShip, PlayerShip, Position,
    ShipClassId, ShipState, Station, TestSector,
};

/// Marks an entity whose visuals have been set up.
#[derive(Component)]
pub(crate) struct Presented;

/// The class a ship was presented as; see [`strip_changed_ships`].
#[derive(Component)]
struct PresentedAs(ShipClassId);

/// Visual children of a jumpgate; the purple diamond placeholder.
#[derive(Component)]
pub(crate) struct GateVisual;

/// Visual marker for a rocky mineable asteroid.
#[derive(Component)]
pub(crate) struct AsteroidVisual;

#[derive(Component)]
struct EjectionVisualApplied;

#[derive(Clone)]
struct SharedMeshes {
    station_core: Handle<Mesh>,
    station_boom: Handle<Mesh>,
    station_panel: Handle<Mesh>,
    station_antenna: Handle<Mesh>,
    gate_diamond: Handle<Mesh>,
    asteroid_rock: Handle<Mesh>,
}

#[derive(Resource, Clone)]
struct SharedModels {
    meshes: SharedMeshes,
    dark: Handle<StandardMaterial>,
    panel: Handle<StandardMaterial>,
    gate: Handle<StandardMaterial>,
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

    // Also ships set by code which are neither the player nor an NPC.
    let others = world
        .query_filtered::<Entity, (With<ShipState>, With<Position>, With<Heading>)>()
        .iter(world)
        .collect::<Vec<_>>();
    for entity in std::iter::once(sector.player)
        .chain(sector.npcs.iter().copied())
        .chain(others)
    {
        present_ship(world, entity);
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
            station_core: assets.add(Cuboid::new(24.0, 24.0, 24.0)),
            station_boom: assets.add(Cuboid::new(70.0, 5.0, 5.0)),
            station_panel: assets.add(Cuboid::new(26.0, 2.0, 16.0)),
            station_antenna: assets.add(Cylinder::new(1.5, 24.0)),
            gate_diamond: assets.add(Cone::new(18.0, 36.0)),
            asteroid_rock: assets.add(build_faceted_asteroid_mesh()),
        }
    };
    let (dark, panel, gate, asteroid_rock) = {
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
            assets.add(model_material(Color::srgb(0.55, 0.3, 0.95))),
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
        gate,
        asteroid_rock,
    });
}

/// Set up one ship and ask for the released GLB of its class.  Idempotent:
/// re-presenting the sector after a transition does not attach a second model.
fn present_ship(world: &mut World, entity: Entity) {
    if world.get::<Presented>(entity).is_some() {
        return;
    }
    let position = world
        .get::<Position>(entity)
        .expect("ship position missing")
        .0;
    let heading = *world.get::<Heading>(entity).expect("ship heading missing");
    let class_id = world
        .get::<ShipState>(entity)
        .map_or(ShipClassId::Scout, |state| state.class.id);
    world.entity_mut(entity).insert((
        model_transform(position, heading.forward()),
        Presented,
        PresentedAs(class_id),
        Visibility::default(),
    ));
    match class_id {
        ShipClassId::Scout => crate::scout_asset::request_scout_model(world, entity),
        ShipClassId::Miner => crate::miner_asset::request_miner_model(world, entity),
        _ => {
            crate::fleet_assets::request_ship_model(
                world,
                entity,
                crate::fleet_assets::ship_asset_id_for_class(class_id),
                true,
            );
        }
    }
}

/// Take down everything shown of a ship whose class was changed in place, so
/// that the next presentation builds it anew, and of a moored ship whose sector
/// was left.  Whether there was any.
pub(crate) fn strip_changed_ships(world: &mut World) -> bool {
    let mut changed = world
        .query::<(Entity, &ShipState, &PresentedAs)>()
        .iter(world)
        .filter(|(_, state, shown)| state.class.id != shown.0)
        .map(|(entity, ..)| entity)
        .collect::<Vec<_>>();
    changed.extend(
        world
            .query_filtered::<Entity, (With<PresentedAs>, With<Disabled>)>()
            .iter(world),
    );
    for &ship in &changed {
        crate::hardpoint_view::despawn_hardpoint_views_for_owner(world, ship);
        // Its model may still be loading.
        crate::scout_asset::forget_owner(world, ship);
        crate::miner_asset::forget_owner(world, ship);
        let children = world
            .get::<Children>(ship)
            .map(|children| children.iter().collect::<Vec<_>>())
            .unwrap_or_default();
        for child in children {
            if let Ok(child) = world.get_entity_mut(child) {
                child.despawn();
            }
        }
        world
            .entity_mut(ship)
            .remove::<(
                Presented,
                PresentedAs,
                EjectionVisualApplied,
                crate::fleet_assets::FleetShipModelRequest,
                crate::fleet_assets::FleetShipLodState,
                crate::scout_asset::ScoutRuntimeAttached,
                crate::scout_asset::ScoutLodState,
                crate::miner_asset::MinerRuntimeAttached,
            )>()
            .remove::<(
                crate::cargo_containers::CargoContainersAttached,
                crate::cargo_containers::BerthedContainers,
                crate::projectors::ProjectorsAttached,
                crate::escape_capsules::ShipCapsules,
                crate::hangar::Hangar,
                crate::drones::DroneBays,
                crate::landing_gear::LandingGear,
                crate::rcs::ShipNozzles,
                crate::rcs::RcsBurst,
            )>();
    }
    !changed.is_empty()
}

/// Present one solid rocky asteroid scaled to its exact simulation collision radius.
fn present_asteroid(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    radius: f32,
    shared: &SharedModels,
) {
    if world.get::<Presented>(entity).is_some() {
        return;
    }
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        Presented,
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

/// Present one station; idempotent like [`present_ship`].
fn present_station(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    id: usize,
    shared: &SharedModels,
) {
    if world.get::<Presented>(entity).is_some() {
        return;
    }
    let primary = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(model_material(station_color(id)));
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        Presented,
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
    if world.get::<Presented>(entity).is_some() {
        return;
    }
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        Presented,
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

fn model_transform(position: Vec3, forward: Vec3) -> Transform {
    let forward = if forward.length_squared() > 0.0001 {
        forward.normalize()
    } else {
        Vec3::NEG_Z
    };
    Transform::from_translation(position).looking_at(position + forward, Vec3::Y)
}

type PlayerModelData = (&'static Position, &'static Heading, &'static mut Transform);
type NpcModelData = (&'static Position, &'static Heading, &'static mut Transform);
/// The flown ship and the moored ones, which keep their roll.
type PlayerModelFilter = (
    Or<(With<PlayerShip>, With<Moored>)>,
    With<Presented>,
    Without<NpcShip>,
);
type NpcModelFilter = (With<NpcShip>, With<Presented>, Without<PlayerShip>);

pub(crate) fn sync_models(
    mut players: Query<PlayerModelData, PlayerModelFilter>,
    mut npcs: Query<NpcModelData, NpcModelFilter>,
) {
    for (position, heading, mut transform) in &mut players {
        let next_tf = Transform::from_translation(position.0).with_rotation(heading.rotation());
        if *transform != next_tf {
            *transform = next_tf;
        }
    }
    for (position, heading, mut transform) in &mut npcs {
        // Heading is the simulation-owned render frame for owner-local M2
        // hardpoints; legacy NPC velocity integration is unchanged.
        let next_tf = model_transform(position.0, heading.forward());
        if *transform != next_tf {
            *transform = next_tf;
        }
    }
}

/// Apply the hull-to-pod presentation once per ejected owner.  The simulation
/// root stays visible so screen visibility and transform synchronization keep
/// working; hardpoint view hierarchies are removed completely and the hull
/// children are hidden.  [`crate::escape_capsules::launch_ejected_capsules`]
/// shows the released capsules again afterwards.
pub(crate) fn sync_escape_pod_visuals(world: &mut World) {
    let roots = world
        .query_filtered::<Entity, (
            With<Presented>,
            With<EscapePodEjected>,
            Without<EjectionVisualApplied>,
        )>()
        .iter(world)
        .collect::<Vec<_>>();
    for root in roots {
        crate::hardpoint_view::despawn_hardpoint_views_for_owner(world, root);
        let children = world
            .query::<(Entity, &ChildOf)>()
            .iter(world)
            .filter(|(_, child)| child.parent() == root)
            .map(|(entity, _)| entity)
            .collect::<Vec<_>>();
        for child in children {
            world.entity_mut(child).insert(Visibility::Hidden);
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

    fn direct_children(world: &mut World, root: Entity) -> Vec<Entity> {
        world
            .query::<(Entity, &ChildOf)>()
            .iter(world)
            .filter(|(_, child)| child.parent() == root)
            .map(|(entity, _)| entity)
            .collect()
    }

    #[test]
    fn only_entities_without_a_released_model_get_code_built_meshes() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        spawn_game_sector(&mut world);
        spawn_models(&mut world);
        let sector = world.resource::<TestSector>().clone();
        for ship in std::iter::once(sector.player).chain(sector.npcs.iter().copied()) {
            assert!(world.get::<Presented>(ship).is_some());
            assert!(direct_children(&mut world, ship).is_empty());
            // Every ship class has a released capsule.
            let class = world
                .get::<ShipState>(ship)
                .map_or(ShipClassId::Scout, |state| state.class.id);
            let asset = crate::fleet_assets::ship_asset_id_for_class(class);
            assert!(crate::escape_capsules::capsule_noun(asset).is_some());
        }
        // The jumpgate is presented as the purple diamond.
        assert_eq!(sector.gates.len(), 3);
        let gate_children = direct_children(&mut world, sector.gates[0]);
        assert_eq!(gate_children.len(), 2);
        for child in gate_children {
            assert!(world.get::<GateVisual>(child).is_some());
            assert!(world.get::<Mesh3d>(child).is_some());
        }
        for &station in &sector.stations {
            assert!(!direct_children(&mut world, station).is_empty());
        }
        let rocks = world
            .query_filtered::<&Mesh3d, With<AsteroidVisual>>()
            .iter(&world)
            .count();
        assert_eq!(rocks, world.query::<&Asteroid>().iter(&world).count());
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
    fn ejection_hides_hull_and_hardpoints() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        let npc = sector.npcs[0];
        // Stands for the attached GLB hull.
        let hull = world.spawn((ChildOf(npc), Visibility::Inherited)).id();

        queue_escape_pod_ejection(&mut world, npc);
        step(&mut world);
        sync_escape_pod_visuals(&mut world);

        // Hardpoint view entities for the ejected ship must be removed completely.
        let count_views = |world: &mut World| {
            let mut query = world.query::<&crate::hardpoint_view::HardpointView>();
            query.iter(world).filter(|view| view.owner == npc).count()
        };
        assert_eq!(
            count_views(&mut world),
            0,
            "hardpoints must be removed on escape pod eject"
        );
        // Re-running spawn_hardpoint_views must not recreate them either.
        spawn_hardpoint_views(&mut world);
        assert_eq!(
            count_views(&mut world),
            0,
            "hardpoints must not respawn on ejected ship"
        );
        assert_eq!(world.get::<Visibility>(hull), Some(&Visibility::Hidden));
        assert_ne!(world.get::<Visibility>(npc), Some(&Visibility::Hidden));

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
        // hardpoint roots.
        for _ in 0..3 {
            schedule.run(&mut world);
            assert_eq!(count_views(&mut world), 0);
            for child in direct_children(&mut world, npc) {
                assert_eq!(
                    world.get::<Visibility>(child),
                    Some(&Visibility::Hidden),
                    "child {child:?}"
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
