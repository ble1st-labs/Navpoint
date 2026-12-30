//! Simulation-owned hardpoint representation and low-budget arc gizmos.
//!
//! The view never chooses targets or decides whether a weapon may fire.  Mount
//! transforms come from immutable definitions and turret pivots come only from
//! the current simulated local aim direction.

use bevy::prelude::*;
use navpoint_simulation::{
    EscapePodEjected, HardpointDefinition, HardpointType, Heading, ModuleDefinition,
    ModuleInventory, NpcShip, PlayerShip, Position, STATION_DEFENSE_HARDPOINT, ShipState, Station,
    StationDefense, StationModuleInventory, TestSector, direction_from_local_yaw_pitch,
    hardpoint_to_world_direction, muzzle_world_position, normalized_local_direction,
};
use std::collections::HashSet;

/// The number of line segments used for each of the two displayed arc axes.
/// This is deliberately fixed so drawing cost does not depend on arc angle.
pub(crate) const ARC_SEGMENTS: usize = 4;

const PLAYER_ARC_COLOR: Color = Color::srgba(0.20, 0.65, 0.85, 0.35);
const NPC_ARC_COLOR: Color = Color::srgba(0.25, 0.75, 0.45, 0.28);
const STATION_ARC_COLOR: Color = Color::srgba(0.85, 0.55, 0.20, 0.30);

#[derive(Resource, Clone)]
pub(crate) struct HardpointAssets {
    marker_mesh: Handle<Mesh>,
    fixed_mesh: Handle<Mesh>,
    turret_mesh: Handle<Mesh>,
    marker_material: Handle<StandardMaterial>,
    fixed_material: Handle<StandardMaterial>,
    turret_material: Handle<StandardMaterial>,
}

impl HardpointAssets {
    /// The mesh follows the mount: launchers also sit on fixed mounts.
    fn module_assets(
        &self,
        definition: &HardpointDefinition,
    ) -> (Handle<Mesh>, Handle<StandardMaterial>) {
        if definition.hardpoint_type == HardpointType::Utility {
            return (self.fixed_mesh.clone(), self.fixed_material.clone());
        }
        if definition.is_rotating() {
            (self.turret_mesh.clone(), self.turret_material.clone())
        } else {
            (self.fixed_mesh.clone(), self.fixed_material.clone())
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ArcViewSettings {
    pub(crate) player: bool,
    pub(crate) npcs: bool,
    pub(crate) stations: bool,
}

#[derive(Component)]
pub(crate) struct HardpointView {
    pub(crate) owner: Entity,
    pub(crate) hardpoint_index: usize,
    pub(crate) definition_index: usize,
    pub(crate) definition: &'static HardpointDefinition,
    pub(crate) station: bool,
    pub(crate) marker: Entity,
    pub(crate) pivot: Entity,
    pub(crate) module_mesh: Entity,
    pub(crate) occupied: Option<u64>,
    pub(crate) module_definition_id: Option<&'static str>,
}

#[derive(Component)]
pub(crate) struct HardpointMarker;

#[derive(Component)]
pub(crate) struct HardpointModuleMesh;

#[derive(Component)]
pub(crate) struct HardpointAimPivot {
    pub(crate) owner: Entity,
    pub(crate) hardpoint_index: usize,
    pub(crate) station: bool,
    pub(crate) rotating: bool,
}

pub(crate) struct HardpointViewPlugin;

impl Plugin for HardpointViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArcViewSettings>();
    }
}

/// Rotation in the owner-local canonical frame.  In particular, this is not a
/// yaw/pitch approximation and does not contain any target or firing logic.
pub(crate) fn aim_rotation(direction: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::NEG_Z, normalized_local_direction(direction))
}

/// Full rest orientation of a hardpoint mount, mapping canonical `(+X, +Y, -Z)`
/// to `(right, up, forward)` from `hardpoint_frame_basis(definition)`.
/// Dorsal mounts return identity; 90° port/starboard wall turrets roll `±90°`
/// around Z so local `+Y` (the turret yaw axis) points outward along `±X`.
pub(crate) fn mount_rest_rotation(definition: &HardpointDefinition) -> Quat {
    let (right, up, forward) = navpoint_simulation::hardpoint_frame_basis(definition);
    Quat::from_mat3(&Mat3::from_cols(right, up, -forward))
}

fn visibility(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn marker_is_visible(definition: &HardpointDefinition, occupied: Option<u64>) -> bool {
    occupied.is_none() && definition.hardpoint_type != HardpointType::FixedForward
}

fn ensure_assets(world: &mut World) -> HardpointAssets {
    if let Some(assets) = world.get_resource::<HardpointAssets>() {
        return assets.clone();
    }

    let (marker_mesh, fixed_mesh, turret_mesh) = {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        (
            meshes.add(Cuboid::new(0.8, 0.8, 0.8)),
            meshes.add(Cuboid::new(1.4, 1.0, 4.0)),
            meshes.add(Cuboid::new(1.2, 1.2, 5.0)),
        )
    };
    let (marker_material, fixed_material, turret_material) = {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        (
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.35, 0.9, 1.0),
                unlit: true,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.95, 0.65, 0.2),
                metallic: 0.25,
                perceptual_roughness: 0.45,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.3, 1.0, 0.65),
                metallic: 0.25,
                perceptual_roughness: 0.45,
                ..default()
            }),
        )
    };
    let assets = HardpointAssets {
        marker_mesh,
        fixed_mesh,
        turret_mesh,
        marker_material,
        fixed_material,
        turret_material,
    };
    world.insert_resource(assets.clone());
    assets
}

/// Remove every hardpoint view hierarchy (root, marker, pivot, module mesh)
/// attached to `owner`, used when an escape pod ejects.
pub(crate) fn despawn_hardpoint_views_for_owner(world: &mut World, owner: Entity) {
    let views = {
        let mut query = world.query::<(Entity, &HardpointView)>();
        query
            .iter(world)
            .filter(|(_, view)| view.owner == owner)
            .map(|(entity, view)| (entity, view.marker, view.pivot, view.module_mesh))
            .collect::<Vec<_>>()
    };
    for (view_entity, marker, pivot, module_mesh) in views {
        for child in [marker, pivot, module_mesh] {
            if let Ok(entity_mut) = world.get_entity_mut(child) {
                entity_mut.despawn();
            }
        }
        if let Ok(entity_mut) = world.get_entity_mut(view_entity) {
            entity_mut.despawn();
        }
    }
}

/// Spawn the complete, reusable view hierarchy for the current test sector.
/// It is idempotent, which also makes headless fixture setup straightforward.
pub(crate) fn spawn_hardpoint_views(world: &mut World) {
    let assets = ensure_assets(world);
    let sector = world.resource::<TestSector>().clone();
    let mut existing = {
        let mut query = world.query::<&HardpointView>();
        query
            .iter(world)
            .map(|view| (view.owner, view.hardpoint_index, view.station))
            .collect::<HashSet<_>>()
    };

    let others = world
        .query_filtered::<Entity, With<ShipState>>()
        .iter(world)
        .collect::<Vec<_>>();
    // Views already built are skipped, so ships named twice do not matter.
    for owner in std::iter::once(sector.player)
        .chain(sector.npcs)
        .chain(others)
    {
        spawn_ship_views(world, owner, &assets, &mut existing);
    }
    for station in sector.stations {
        spawn_station_view(world, station, &assets, &mut existing);
    }
}

fn spawn_ship_views(
    world: &mut World,
    owner: Entity,
    assets: &HardpointAssets,
    existing: &mut HashSet<(Entity, usize, bool)>,
) {
    if world.get::<EscapePodEjected>(owner).is_some() {
        return;
    }
    let Some(state) = world.get::<ShipState>(owner) else {
        return;
    };
    let Some(inventory) = world.get::<ModuleInventory>(owner) else {
        return;
    };
    let class = state.class;
    let hardpoints = inventory.hardpoints.clone();
    let modules = inventory.modules.clone();
    for (index, hardpoint) in hardpoints.iter().enumerate() {
        let Some(definition) = class.hardpoint_definitions.get(hardpoint.definition_index) else {
            continue;
        };
        let module = hardpoint
            .module_instance_id
            .and_then(|id| modules.iter().find(|module| module.instance_id == id))
            .map(|module| module.definition);
        spawn_view(
            world,
            owner,
            index,
            hardpoint.definition_index,
            definition,
            hardpoint.module_instance_id,
            module,
            hardpoint.aim_direction,
            false,
            assets,
            existing,
        );
    }
}

fn spawn_station_view(
    world: &mut World,
    owner: Entity,
    assets: &HardpointAssets,
    existing: &mut HashSet<(Entity, usize, bool)>,
) {
    let Some(defense) = world.get::<StationDefense>(owner).cloned() else {
        return;
    };
    let modules = world.get::<StationModuleInventory>(owner).cloned();
    let definition = defense.definition.unwrap_or(&STATION_DEFENSE_HARDPOINT);
    let module = defense.module_instance_id.and_then(|id| {
        modules
            .as_ref()
            .and_then(|modules| modules.module(id))
            .map(|module| module.definition)
    });
    spawn_view(
        world,
        owner,
        0,
        defense.definition_index,
        definition,
        defense.module_instance_id,
        module,
        defense.aim_direction,
        true,
        assets,
        existing,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_view(
    world: &mut World,
    owner: Entity,
    hardpoint_index: usize,
    definition_index: usize,
    definition: &'static HardpointDefinition,
    occupied: Option<u64>,
    module: Option<&'static ModuleDefinition>,
    aim_direction: Vec3,
    station: bool,
    assets: &HardpointAssets,
    existing: &mut HashSet<(Entity, usize, bool)>,
) {
    let key = (owner, hardpoint_index, station);
    if existing.contains(&key) {
        return;
    }

    // The root translation is the definition coordinate verbatim.  No render
    // offset is introduced to compensate for the M1 base meshes.
    let root = world
        .spawn((
            ChildOf(owner),
            Transform::from_translation(definition.local_position),
            Visibility::Inherited,
        ))
        .id();
    let marker_visible = marker_is_visible(definition, occupied);
    let marker = world
        .spawn((
            ChildOf(root),
            HardpointMarker,
            Mesh3d(assets.marker_mesh.clone()),
            MeshMaterial3d(assets.marker_material.clone()),
            Transform::from_rotation(mount_rest_rotation(definition)),
            visibility(marker_visible),
        ))
        .id();

    let rotating = definition.is_rotating();
    let initial_rotation = if rotating {
        aim_rotation(aim_direction)
    } else {
        mount_rest_rotation(definition)
    };
    let module_visible = module.is_some();
    let (mesh, material) = assets.module_assets(definition);
    // The visible module is also the aim pivot.  Keeping the rotation on the
    // mesh entity makes the fixed/rotating contract direct and avoids an extra
    // transform-only entity for every mount.
    let module_mesh = world
        .spawn((
            ChildOf(root),
            HardpointAimPivot {
                owner,
                hardpoint_index,
                station,
                rotating,
            },
            HardpointModuleMesh,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_rotation(initial_rotation),
            visibility(module_visible),
        ))
        .id();
    let pivot = module_mesh;
    world.entity_mut(root).insert(HardpointView {
        owner,
        hardpoint_index,
        definition_index,
        definition,
        station,
        marker,
        pivot,
        module_mesh,
        occupied,
        module_definition_id: module.map(|module| module.id),
    });
    existing.insert(key);
}

struct ViewSnapshot {
    definition: &'static HardpointDefinition,
    definition_index: usize,
    occupied: Option<u64>,
    module: Option<&'static ModuleDefinition>,
}

/// Reconcile only changed occupancy/definition state.  Mesh and material
/// assets are shared handles; no asset is created in this system.
pub(crate) fn reconcile_hardpoint_views(
    mut commands: Commands,
    assets: Option<Res<HardpointAssets>>,
    ships: Query<(&ShipState, &ModuleInventory)>,
    stations: Query<(&StationDefense, &StationModuleInventory)>,
    attached: Query<&crate::weapon_assets::WeaponGltfAttached>,
    mut views: Query<(Entity, &mut HardpointView)>,
) {
    let Some(assets) = assets else {
        return;
    };
    for (view_entity, mut view) in &mut views {
        let snapshot = if view.station {
            let Ok((defense, modules)) = stations.get(view.owner) else {
                continue;
            };
            ViewSnapshot {
                definition: defense.definition.unwrap_or(&STATION_DEFENSE_HARDPOINT),
                definition_index: defense.definition_index,
                occupied: defense.module_instance_id,
                module: defense
                    .module_instance_id
                    .and_then(|id| modules.module(id))
                    .map(|module| module.definition),
            }
        } else {
            let Ok((state, inventory)) = ships.get(view.owner) else {
                continue;
            };
            let Some(hardpoint) = inventory.hardpoints.get(view.hardpoint_index) else {
                continue;
            };
            let Some(definition) = state
                .class
                .hardpoint_definitions
                .get(hardpoint.definition_index)
            else {
                continue;
            };
            ViewSnapshot {
                definition,
                definition_index: hardpoint.definition_index,
                occupied: hardpoint.module_instance_id,
                module: hardpoint
                    .module_instance_id
                    .and_then(|id| inventory.module(id))
                    .map(|module| module.definition),
            }
        };

        let module_definition_id = snapshot.module.map(|module| module.id);
        let definition_changed = view.definition.id != snapshot.definition.id
            || view.definition_index != snapshot.definition_index;
        if !definition_changed
            && view.occupied == snapshot.occupied
            && view.module_definition_id == module_definition_id
        {
            continue;
        }

        if definition_changed {
            commands
                .entity(view_entity)
                .insert(Transform::from_translation(
                    snapshot.definition.local_position,
                ));
            commands
                .entity(view.marker)
                .insert(Transform::from_rotation(mount_rest_rotation(
                    snapshot.definition,
                )));
            commands.entity(view.pivot).insert(HardpointAimPivot {
                owner: view.owner,
                hardpoint_index: view.hardpoint_index,
                station: view.station,
                rotating: snapshot.definition.is_rotating(),
            });
            if !snapshot.definition.is_rotating() {
                commands
                    .entity(view.pivot)
                    .insert(Transform::from_rotation(mount_rest_rotation(
                        snapshot.definition,
                    )));
            }
        }

        let module_visible = snapshot.module.is_some();
        let marker_visible = marker_is_visible(snapshot.definition, snapshot.occupied);
        commands
            .entity(view.marker)
            .insert(visibility(marker_visible));
        let gltf_matches = attached
            .get(view.module_mesh)
            .is_ok_and(|a| module_definition_id == Some(a.0));
        if gltf_matches {
            commands
                .entity(view.module_mesh)
                .insert(visibility(module_visible));
        } else {
            let (mesh, material) = assets.module_assets(snapshot.definition);
            commands.entity(view.module_mesh).insert((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                visibility(module_visible),
            ));
        }

        view.definition = snapshot.definition;
        view.definition_index = snapshot.definition_index;
        view.occupied = snapshot.occupied;
        view.module_definition_id = module_definition_id;
        // Rotating pivots are intentionally not assigned here.  The dedicated
        // aim system below is the sole writer of their simulated aim rotation.
    }
}

/// Synchronize rotating pivots from the current simulation state only.  Fixed
/// pivots are deliberately excluded, so changing a fixed instance's aim value
/// cannot rotate its rendered module.
pub(crate) fn sync_aim_pivots(
    ships: Query<&ModuleInventory>,
    stations: Query<&StationDefense>,
    mut pivots: Query<
        (&HardpointAimPivot, &mut Transform),
        Without<crate::weapon_assets::WeaponGltfAttached>,
    >,
) {
    for (pivot, mut transform) in &mut pivots {
        if !pivot.rotating {
            continue;
        }
        let aim = if pivot.station {
            stations
                .get(pivot.owner)
                .ok()
                .map(|defense| defense.aim_direction)
        } else {
            ships
                .get(pivot.owner)
                .ok()
                .and_then(|inventory| inventory.hardpoints.get(pivot.hardpoint_index))
                .map(|hardpoint| hardpoint.aim_direction)
        };
        if let Some(aim) = aim {
            let rotation = aim_rotation(aim);
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
        }
    }
}

/// Emit a fixed-budget 3D range/arc representation in world space.  The arc is
/// expressed in the definition's own rest frame, exactly as in the simulator.
pub(crate) fn visit_arc_lines(
    owner_position: Vec3,
    heading: Heading,
    definition: &HardpointDefinition,
    mut emit: impl FnMut(Vec3, Vec3),
) {
    let arc = definition.firing_arc;
    if !arc.min_range.is_finite()
        || !arc.max_range.is_finite()
        || !arc.yaw_half_angle.is_finite()
        || !arc.pitch_half_angle.is_finite()
        || arc.min_range < 0.0
        || arc.max_range < arc.min_range
        || arc.yaw_half_angle < 0.0
        || arc.pitch_half_angle < 0.0
    {
        return;
    }
    let muzzle = muzzle_world_position(owner_position, heading, definition);
    let direction = |yaw: f32, pitch: f32| {
        hardpoint_to_world_direction(
            direction_from_local_yaw_pitch(yaw, pitch),
            heading,
            definition,
        )
    };
    let point = |yaw: f32, pitch: f32, range: f32| muzzle + direction(yaw, pitch) * range;

    let lower_pitch = arc.lower_pitch_bound();
    let upper_pitch = arc.upper_pitch_bound();
    if !lower_pitch.is_finite() || !upper_pitch.is_finite() || lower_pitch > upper_pitch {
        return;
    }
    let center_pitch = 0.0_f32.clamp(lower_pitch, upper_pitch);

    // Center range line and four corner range lines.
    emit(
        point(0.0, center_pitch, arc.min_range),
        point(0.0, center_pitch, arc.max_range),
    );
    for yaw_sign in [-1.0, 1.0] {
        for pitch in [lower_pitch, upper_pitch] {
            let yaw = yaw_sign * arc.yaw_half_angle;
            emit(
                point(yaw, pitch, arc.min_range),
                point(yaw, pitch, arc.max_range),
            );
        }
    }

    // One horizontal and one vertical arc at max range; Y is never discarded.
    for index in 0..ARC_SEGMENTS {
        let first = index as f32 / ARC_SEGMENTS as f32;
        let second = (index + 1) as f32 / ARC_SEGMENTS as f32;
        let yaw_first = -arc.yaw_half_angle + 2.0 * arc.yaw_half_angle * first;
        let yaw_second = -arc.yaw_half_angle + 2.0 * arc.yaw_half_angle * second;
        emit(
            point(yaw_first, lower_pitch.max(0.0), arc.max_range),
            point(yaw_second, lower_pitch.max(0.0), arc.max_range),
        );
        let pitch_first = lower_pitch + (upper_pitch - lower_pitch) * first;
        let pitch_second = lower_pitch + (upper_pitch - lower_pitch) * second;
        emit(
            point(0.0, pitch_first, arc.max_range),
            point(0.0, pitch_second, arc.max_range),
        );
    }
}

type ShipArcData = (
    &'static Position,
    &'static Heading,
    &'static ShipState,
    &'static ModuleInventory,
    Has<PlayerShip>,
    Has<NpcShip>,
    Has<EscapePodEjected>,
);

pub(crate) fn draw_hardpoint_arcs(
    mut gizmos: Gizmos,
    settings: Res<ArcViewSettings>,
    ships: Query<ShipArcData>,
    stations: Query<(&Position, &Heading, &StationDefense), With<Station>>,
) {
    for (position, heading, state, inventory, is_player, is_npc, is_ejected) in &ships {
        let show = !is_ejected
            && ((is_player && settings.player) || (is_npc && !is_player && settings.npcs));
        if !show {
            continue;
        }
        let color = if is_player {
            PLAYER_ARC_COLOR
        } else {
            NPC_ARC_COLOR
        };
        for hardpoint in &inventory.hardpoints {
            let Some(definition) = state
                .class
                .hardpoint_definitions
                .get(hardpoint.definition_index)
            else {
                continue;
            };
            // A mounted weapon brings its own reach.
            let weapon = hardpoint
                .module_instance_id
                .and_then(|id| inventory.module(id))
                .and_then(|module| module.definition.weapon);
            let definition = weapon.map_or(*definition, |weapon| HardpointDefinition {
                firing_arc: definition.arc_for(weapon),
                ..*definition
            });
            visit_arc_lines(position.0, *heading, &definition, |start, end| {
                gizmos.line(start, end, color);
            });
        }
    }

    if !settings.stations {
        return;
    }
    for (position, heading, defense) in &stations {
        let definition = defense.definition.unwrap_or(&STATION_DEFENSE_HARDPOINT);
        visit_arc_lines(position.0, *heading, definition, |start, end| {
            gizmos.line(start, end, STATION_ARC_COLOR);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ARC_SEGMENTS, ArcViewSettings, HardpointAimPivot, HardpointAssets, HardpointMarker,
        HardpointModuleMesh, HardpointView, NPC_ARC_COLOR, PLAYER_ARC_COLOR, STATION_ARC_COLOR,
        aim_rotation, reconcile_hardpoint_views, spawn_hardpoint_views, sync_aim_pivots,
        visit_arc_lines,
    };
    use bevy::prelude::*;
    use navpoint_simulation::{
        DockedTo, HardpointType, ModuleInventory, STANDARD_HARDPOINTS, TestSector, angle_between,
        mount_module_at, spawn_test_sector, unmount_module,
    };

    fn app_with_views() -> App {
        let mut app = App::new();
        app.world_mut().init_resource::<Assets<Mesh>>();
        app.world_mut().init_resource::<Assets<StandardMaterial>>();
        spawn_test_sector(app.world_mut());
        spawn_hardpoint_views(app.world_mut());
        app
    }

    fn view(app: &App, owner: Entity, index: usize) -> &HardpointView {
        app.world()
            .iter_entities()
            .filter_map(|entity| entity.get::<HardpointView>())
            .find(|view| view.owner == owner && view.hardpoint_index == index && !view.station)
            .expect("ship hardpoint view")
    }

    #[test]
    fn aim_rotation_maps_canonical_forward_to_simulated_aim() {
        for direction in [
            Vec3::NEG_Z,
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
            Vec3::new(0.3, -0.4, -0.8).normalize(),
        ] {
            let rotated = aim_rotation(direction) * Vec3::NEG_Z;
            assert!(angle_between(rotated, direction) < 1e-5, "{direction:?}");
        }
    }

    #[test]
    fn rotating_pivots_follow_aim_but_fixed_pivots_never_rotate() {
        let mut app = app_with_views();
        let sector = app.world().resource::<TestSector>().clone();
        let player = sector.player;
        let fixed = view(&app, player, 0).pivot;
        let rotating = view(&app, player, 2).pivot;
        let fixed_before = app
            .world()
            .entity(fixed)
            .get::<Transform>()
            .unwrap()
            .rotation;
        {
            let mut inventory = app.world_mut().get_mut::<ModuleInventory>(player).unwrap();
            inventory.hardpoints[0].aim_direction = Vec3::X;
            inventory.hardpoints[2].aim_direction = Vec3::new(0.2, 0.3, -0.9).normalize();
        }
        let expected = app
            .world()
            .get::<ModuleInventory>(player)
            .unwrap()
            .hardpoints[2]
            .aim_direction;
        app.add_systems(Update, sync_aim_pivots);
        app.update();

        assert_eq!(
            app.world()
                .entity(fixed)
                .get::<Transform>()
                .unwrap()
                .rotation,
            fixed_before
        );
        let rotation = app
            .world()
            .entity(rotating)
            .get::<Transform>()
            .unwrap()
            .rotation;
        assert!(angle_between(rotation * Vec3::NEG_Z, expected) < 1e-5);
    }

    #[test]
    fn occupancy_reconciles_visibility_without_respawning_view_entities() {
        let mut app = app_with_views();
        let sector = app.world().resource::<TestSector>().clone();
        let player = sector.player;
        let station = sector.stations[0];
        let empty = view(&app, player, 1);
        let marker = empty.marker;
        let pivot = empty.pivot;
        let mesh = empty.module_mesh;
        assert_eq!(
            app.world().entity(marker).get::<Visibility>(),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            app.world().entity(mesh).get::<Visibility>(),
            Some(&Visibility::Hidden)
        );

        app.world_mut()
            .entity_mut(player)
            .insert(DockedTo { station });
        let id = mount_module_at(
            app.world_mut(),
            player,
            &navpoint_simulation::FIXED_WEAPON_MODULE,
            1,
        )
        .unwrap();
        app.add_systems(Update, reconcile_hardpoint_views);
        app.update();
        assert_eq!(
            app.world().entity(marker).get::<Visibility>(),
            Some(&Visibility::Hidden)
        );
        assert_eq!(
            app.world().entity(mesh).get::<Visibility>(),
            Some(&Visibility::Inherited)
        );
        assert_eq!(view(&app, player, 1).marker, marker);
        assert_eq!(view(&app, player, 1).pivot, pivot);
        assert_eq!(view(&app, player, 1).module_mesh, mesh);

        unmount_module(app.world_mut(), player, id).unwrap();
        app.update();
        assert_eq!(
            app.world().entity(marker).get::<Visibility>(),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            app.world().entity(mesh).get::<Visibility>(),
            Some(&Visibility::Hidden)
        );
        assert_eq!(view(&app, player, 1).module_mesh, mesh);
    }

    #[test]
    fn arc_geometry_has_a_fixed_budget_and_uses_definition_muzzle() {
        let definition = &STANDARD_HARDPOINTS[2];
        let owner_position = Vec3::new(4.0, 5.0, 6.0);
        let heading = navpoint_simulation::Heading::new(0.3, -0.2);
        let mut lines = Vec::new();
        visit_arc_lines(owner_position, heading, definition, |start, end| {
            lines.push((start, end));
        });
        assert_eq!(ARC_SEGMENTS, 4);
        assert_eq!(lines.len(), 1 + 4 + 2 * ARC_SEGMENTS);
        assert_eq!(lines.len(), 13);
        assert_eq!(STANDARD_HARDPOINTS.len() * lines.len(), 39);
        let expected =
            navpoint_simulation::muzzle_world_position(owner_position, heading, definition);
        let center_direction =
            navpoint_simulation::hardpoint_to_world_direction(Vec3::NEG_Z, heading, definition);
        let expected_start = expected + center_direction * definition.firing_arc.min_range;
        assert!(lines[0].0.distance(expected_start) < 1e-4);
        assert_eq!(definition.hardpoint_type, HardpointType::RotatingTurret);
    }

    #[test]
    fn arc_defaults_are_off_and_colors_are_restrained() {
        let settings = ArcViewSettings::default();
        assert!(!settings.player);
        assert!(!settings.npcs);
        assert!(!settings.stations);
        for color in [PLAYER_ARC_COLOR, NPC_ARC_COLOR, STATION_ARC_COLOR] {
            let alpha = color.to_srgba().alpha;
            assert!(alpha > 0.0 && alpha <= 0.35);
        }
    }

    #[test]
    fn view_hierarchy_uses_owner_and_exact_local_position() {
        let app = app_with_views();
        let sector = app.world().resource::<TestSector>().clone();
        let view = view(&app, sector.player, 1);
        let root = app
            .world()
            .entity(view.module_mesh)
            .get::<ChildOf>()
            .unwrap()
            .parent();
        let owner = app.world().entity(root).get::<ChildOf>().unwrap().parent();
        assert_eq!(owner, sector.player);
        assert_eq!(view.pivot, view.module_mesh);
        let root_transform = app.world().entity(root).get::<Transform>().unwrap();
        assert_eq!(
            root_transform.translation,
            STANDARD_HARDPOINTS[1].local_position
        );
        assert!(
            app.world()
                .entity(view.marker)
                .contains::<HardpointMarker>()
        );
        assert!(
            app.world()
                .entity(view.module_mesh)
                .contains::<HardpointModuleMesh>()
        );
        assert!(
            app.world()
                .entity(view.pivot)
                .contains::<HardpointAimPivot>()
        );
        assert!(app.world().get_resource::<HardpointAssets>().is_some());
    }
}
