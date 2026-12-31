//! Attaches the released weapon GLB models (`assets/runtime/weapons/`) onto
//! the `HardpointView` mounts, replacing the code-built cuboids once loaded.
//! Utility modules such as the mining laser keep their cuboid.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    FiringArc, MODULE_DEFINITIONS, ModuleSize, WEAPON_DEFINITIONS, WeaponDefinition, WeaponFamily,
};

use crate::hardpoint_view::HardpointView;

/// The asset ID of a weapon's model.  The four hand-written pulse weapons are
/// the base forms of the two pulse groups.
pub(crate) fn weapon_asset_id(weapon: &WeaponDefinition) -> String {
    let size = match weapon.size {
        ModuleSize::Small => "s",
        ModuleSize::Medium => "m",
        ModuleSize::Large => "l",
    };
    if weapon.id.starts_with("weapon.") {
        return weapon.id.to_string();
    }
    let group = if weapon.rotating {
        "pulse_turret"
    } else {
        "pulse_laser"
    };
    format!("weapon.{group}.base.{size}")
}

/// LOD0 path of every weapon model by weapon ID, relative to `assets/runtime`.
static WEAPON_GLBS: LazyLock<BTreeMap<&'static str, &'static str>> = LazyLock::new(|| {
    WEAPON_DEFINITIONS
        .iter()
        .map(|weapon| {
            let path = format!("weapons/{}.lod0.glb", weapon_asset_id(weapon));
            (weapon.id, &*path.leak())
        })
        .collect()
});

pub(crate) fn weapon_glb(weapon_id: &str) -> Option<&'static str> {
    WEAPON_GLBS.get(weapon_id).copied()
}

/// The model of the weapon which the module `module_id` carries.
pub(crate) fn weapon_glb_for_module(module_id: &str) -> Option<&'static str> {
    let module = MODULE_DEFINITIONS
        .iter()
        .find(|module| module.id == module_id)?;
    weapon_glb(module.weapon?.id)
}

fn is_mine_layer(module_id: &str) -> bool {
    MODULE_DEFINITIONS.iter().any(|module| {
        module.id == module_id
            && module
                .weapon
                .is_some_and(|weapon| weapon.family == WeaponFamily::MineLayer)
    })
}

/// The `MUZZLE_*` nodes of the model on a `HardpointView::module_mesh`.
#[derive(Component, Debug, Clone)]
pub(crate) struct MuzzleNodes(pub(crate) Vec<Entity>);

/// Marks a spawned weapon GLB child entity attached to a `HardpointView`'s
/// module/pivot entity.
#[derive(Component)]
pub(crate) struct WeaponGltfVisual;

/// Tracks which module definition ID currently has its GLB attached to a
/// `HardpointView::module_mesh` entity.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub(crate) struct WeaponGltfAttached(pub(crate) &'static str);

/// Cached GLB pivot entities inside an articulated rotating turret:
/// `yaw` rotates strictly left/right around +Y; `pitch` rotates strictly
/// up/down around local +X.  The turret base (`Mount`) never tilts.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ArticulatedTurretPivots {
    pub(crate) yaw: Entity,
    pub(crate) pitch: Entity,
}

/// Highest elevation a turret model is drawn at.
pub(crate) const MAX_TURRET_PITCH: f32 = 1.0;

/// The barrel goes as far below its mounting plane as the mount may aim; a
/// mount without a lower limit of its own stays level.
pub(crate) fn clamp_turret_pitch(pitch: f32, arc: &FiringArc) -> f32 {
    pitch.clamp(arc.min_pitch.unwrap_or(0.0), MAX_TURRET_PITCH)
}

/// Decompose a ship-local canonical aim direction (`-Z` forward, `+Y` up,
/// `+X` right) into exact `(yaw, pitch)` angles matching the turret GLB rig:
/// `Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Vec3::NEG_Z == aim`.
pub(crate) fn turret_yaw_pitch(aim: Vec3) -> (f32, f32) {
    let dir = navpoint_simulation::normalized_local_direction(aim);
    let horiz = dir.x.hypot(dir.z);
    let yaw = if horiz > 1e-6 {
        (-dir.x).atan2(-dir.z)
    } else {
        0.0
    };
    let pitch = dir.y.atan2(horiz);
    (yaw, pitch)
}

pub(crate) fn find_muzzles(
    children_query: &Query<&Children>,
    names: &Query<&Name>,
    root: Entity,
    found: &mut Vec<Entity>,
) {
    let Ok(children) = children_query.get(root) else {
        return;
    };
    for child in children.iter() {
        if names
            .get(child)
            .is_ok_and(|name| name.as_str().starts_with("MUZZLE_"))
        {
            found.push(child);
        }
        find_muzzles(children_query, names, child, found);
    }
}

/// Remember where the barrels of an attached model end, once its scene exists.
pub(crate) fn sync_muzzle_nodes(
    mut commands: Commands,
    views: Query<&HardpointView>,
    attached: Query<(), (With<WeaponGltfAttached>, Without<MuzzleNodes>)>,
    children_query: Query<&Children>,
    names: Query<&Name>,
) {
    for view in &views {
        if !attached.contains(view.module_mesh) {
            continue;
        }
        let mut found = Vec::new();
        find_muzzles(&children_query, &names, view.module_mesh, &mut found);
        if !found.is_empty() {
            commands.entity(view.module_mesh).insert(MuzzleNodes(found));
        }
    }
}

pub(crate) fn find_named_descendant(
    children_query: &Query<&Children>,
    names: &Query<&Name>,
    root: Entity,
    target: &str,
) -> Option<Entity> {
    let children = children_query.get(root).ok()?;
    for child in children.iter() {
        if names.get(child).is_ok_and(|name| name.as_str() == target) {
            return Some(child);
        }
        if let Some(found) = find_named_descendant(children_query, names, child, target) {
            return Some(found);
        }
    }
    None
}

/// Discover `PIVOT_YAW` / `PIVOT_PITCH` nodes inside newly instantiated turret
/// GLB scenes and drive only yaw on the turret ring and pitch on the weapon
/// cradle while keeping the base plate (`Mount`) flat on the ship hull.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_articulated_turrets(
    mut commands: Commands,
    views: Query<&HardpointView>,
    ships: Query<&navpoint_simulation::ModuleInventory>,
    stations: Query<&navpoint_simulation::StationDefense>,
    attached: Query<&WeaponGltfAttached>,
    cached: Query<&ArticulatedTurretPivots>,
    children_query: Query<&Children>,
    names: Query<&Name>,
    mut transforms: Query<&mut Transform>,
) {
    for view in &views {
        if !view.definition.is_rotating() || !attached.contains(view.module_mesh) {
            continue;
        }
        // Keep the turret base plate strictly flush in its mount rest frame
        // (identity on +Y dorsal decks; ±90° roll around Z on ±X hull walls).
        let rest_rot = crate::hardpoint_view::mount_rest_rotation(view.definition);
        if let Ok(mut base_tf) = transforms.get_mut(view.module_mesh)
            && base_tf.rotation != rest_rot
        {
            base_tf.rotation = rest_rot;
        }

        let pivots = if let Ok(p) = cached.get(view.module_mesh) {
            *p
        } else {
            let (Some(yaw), Some(pitch)) = (
                find_named_descendant(&children_query, &names, view.module_mesh, "PIVOT_YAW"),
                find_named_descendant(&children_query, &names, view.module_mesh, "PIVOT_PITCH"),
            ) else {
                continue;
            };
            let discovered = ArticulatedTurretPivots { yaw, pitch };
            commands.entity(view.module_mesh).insert(discovered);
            discovered
        };

        let aim = if view.station {
            stations.get(view.owner).ok().map(|d| d.aim_direction)
        } else {
            ships
                .get(view.owner)
                .ok()
                .and_then(|inv| inv.hardpoints.get(view.hardpoint_index))
                .map(|hp| hp.aim_direction)
        };
        let Some(aim) = aim else {
            continue;
        };
        let mount_local_aim =
            navpoint_simulation::ship_to_hardpoint_direction(aim, view.definition);
        // A mine layer drops astern from its rest position.
        let (yaw, raw_pitch) = if view.module_definition_id.is_some_and(is_mine_layer) {
            (0.0, 0.0)
        } else {
            turret_yaw_pitch(mount_local_aim)
        };
        // Never draw a barrel below what its mount may aim at.
        let pitch = clamp_turret_pitch(raw_pitch, &view.definition.firing_arc);
        let yaw_rot = Quat::from_rotation_y(yaw);
        let pitch_rot = Quat::from_rotation_x(pitch);
        if let Ok(mut yaw_tf) = transforms.get_mut(pivots.yaw)
            && yaw_tf.rotation != yaw_rot
        {
            yaw_tf.rotation = yaw_rot;
        }
        if let Ok(mut pitch_tf) = transforms.get_mut(pivots.pitch)
            && pitch_tf.rotation != pitch_rot
        {
            pitch_tf.rotation = pitch_rot;
        }
    }
}

enum WeaponLoadState {
    Loading(Handle<Gltf>),
    Ready(Handle<WorldAsset>),
    Failed,
}

#[derive(Resource, Default)]
pub(crate) struct WeaponModelCache {
    entries: HashMap<&'static str, WeaponLoadState>,
}

/// Resolve in-flight GLB loads and attach released weapon/utility scenes onto
/// matching `HardpointView::module_mesh` entities.  Without an `AssetServer`
/// (headless tests) this is a no-op and the procedural fallback stays intact.
pub(crate) fn sync_weapon_models(world: &mut World) {
    if world.get_resource::<AssetServer>().is_none() {
        return;
    }
    world.init_resource::<WeaponModelCache>();

    // Collect every hardpoint view whose module maps to a released GLB.
    let views = {
        let mut query = world.query::<&HardpointView>();
        query
            .iter(world)
            .filter_map(|view| {
                let module_id = view.module_definition_id?;
                let asset_path = weapon_glb_for_module(module_id)?;
                Some((view.module_mesh, module_id, asset_path))
            })
            .collect::<Vec<_>>()
    };

    if views.is_empty() {
        return;
    }

    // Ensure every needed asset path has been requested once.
    let mut to_load = Vec::new();
    {
        let cache = world.resource::<WeaponModelCache>();
        for &(_, _, path) in &views {
            if !cache.entries.contains_key(path) && !to_load.contains(&path) {
                to_load.push(path);
            }
        }
    }
    for path in to_load {
        let handle = world.resource::<AssetServer>().load::<Gltf>(path);
        world
            .resource_mut::<WeaponModelCache>()
            .entries
            .insert(path, WeaponLoadState::Loading(handle));
    }

    // Advance any in-flight GLB loads.
    let loading = world
        .resource::<WeaponModelCache>()
        .entries
        .iter()
        .filter_map(|(&path, state)| match state {
            WeaponLoadState::Loading(handle) => Some((path, handle.clone())),
            _ => None,
        })
        .collect::<Vec<_>>();

    for (path, handle) in loading {
        let maybe_scene = world
            .get_resource::<Assets<Gltf>>()
            .and_then(|gltfs| gltfs.get(&handle))
            .map(|gltf| gltf.default_scene.clone());

        match maybe_scene {
            Some(Some(scene)) => {
                world
                    .resource_mut::<WeaponModelCache>()
                    .entries
                    .insert(path, WeaponLoadState::Ready(scene));
                bevy::log::info!(
                    target: "navpoint::models",
                    asset = path,
                    "Runtime weapon/utility hardpoint model loaded"
                );
            }
            Some(None) => {
                bevy::log::error!(
                    target: "navpoint::models",
                    asset = path,
                    "Runtime weapon model has no default scene; keeping procedural fallback"
                );
                world
                    .resource_mut::<WeaponModelCache>()
                    .entries
                    .insert(path, WeaponLoadState::Failed);
            }
            None => {
                if world
                    .resource::<AssetServer>()
                    .get_load_state(&handle)
                    .is_some_and(|s| s.is_failed())
                {
                    bevy::log::error!(
                        target: "navpoint::models",
                        asset = path,
                        "Runtime weapon model failed to load; keeping procedural fallback"
                    );
                    world
                        .resource_mut::<WeaponModelCache>()
                        .entries
                        .insert(path, WeaponLoadState::Failed);
                }
            }
        }
    }

    // Attach ready scenes onto any mount that doesn't already display them.
    for (module_mesh, module_id, path) in views {
        let already_attached = world
            .get::<WeaponGltfAttached>(module_mesh)
            .is_some_and(|attached| attached.0 == module_id);
        if already_attached {
            continue;
        }
        let Some(scene) = world
            .resource::<WeaponModelCache>()
            .entries
            .get(path)
            .and_then(|state| match state {
                WeaponLoadState::Ready(scene) => Some(scene.clone()),
                _ => None,
            })
        else {
            continue;
        };

        // Remove any previous GLB child if a different module was mounted here.
        let stale_children = {
            let mut query =
                world.query_filtered::<Entity, (With<WeaponGltfVisual>, With<ChildOf>)>();
            query
                .iter(world)
                .filter(|&e| {
                    world
                        .get::<ChildOf>(e)
                        .is_some_and(|c| c.parent() == module_mesh)
                })
                .collect::<Vec<_>>()
        };
        for child in stale_children {
            if let Ok(e) = world.get_entity_mut(child) {
                e.despawn();
            }
        }

        // Replace placeholder cuboid mesh with the real GLB scene child.
        if let Ok(mut mesh_entity) = world.get_entity_mut(module_mesh) {
            mesh_entity.remove::<(
                Mesh3d,
                MeshMaterial3d<StandardMaterial>,
                ArticulatedTurretPivots,
                MuzzleNodes,
            )>();
            mesh_entity.insert(WeaponGltfAttached(module_id));
        }
        world.spawn((
            ChildOf(module_mesh),
            WorldAssetRoot(scene),
            Visibility::Inherited,
            WeaponGltfVisual,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turret_yaw_pitch_reconstructs_exact_3d_aim_directions() {
        for aim in [
            Vec3::NEG_Z,
            Vec3::new(1.0, 0.0, -1.0),
            Vec3::new(-1.0, 0.0, -1.0),
            Vec3::new(0.4, 0.7, -0.5),
            Vec3::new(-0.6, -0.5, -0.6),
            Vec3::new(0.8, 0.3, 0.5),
            Vec3::new(-0.8, -0.2, 0.5),
        ] {
            let expected = aim.normalize();
            let (yaw, pitch) = turret_yaw_pitch(expected);
            let actual = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Vec3::NEG_Z;
            assert!(
                (actual - expected).length() < 1e-4,
                "aim={expected:?} yaw={yaw} pitch={pitch} actual={actual:?}"
            );
        }
        // A ship turret is drawn down to its limit, a mount without one level.
        let ship = navpoint_simulation::STANDARD_HARDPOINTS[2].firing_arc;
        let depression = navpoint_simulation::SHIP_TURRET_DEPRESSION;
        assert_eq!(clamp_turret_pitch(-0.7, &ship), -depression);
        assert_eq!(clamp_turret_pitch(1.8, &ship), MAX_TURRET_PITCH);
        assert!((clamp_turret_pitch(0.45, &ship) - 0.45).abs() < 1e-6);
        let unlimited = FiringArc::default();
        assert_eq!(clamp_turret_pitch(-0.7, &unlimited), 0.0);

        // Verify 90° port/starboard hull-wall mounts reconstruct exact ship-local
        // ventral (-Y) and outward (±X) aim directions via rest_rot * yaw * pitch.
        for (def, aim) in [
            (
                &navpoint_simulation::HAULER_HARDPOINTS[1],
                Vec3::new(-0.5, -0.8, -0.3),
            ),
            (
                &navpoint_simulation::HAULER_HARDPOINTS[2],
                Vec3::new(0.6, -0.7, 0.4),
            ),
        ] {
            let expected = aim.normalize();
            let rest_rot = crate::hardpoint_view::mount_rest_rotation(def);
            let local = navpoint_simulation::ship_to_hardpoint_direction(expected, def);
            let (yaw, pitch) = turret_yaw_pitch(local);
            assert!(
                pitch >= 0.0,
                "outward target must have non-negative pitch in side-mount frame"
            );
            let actual =
                rest_rot * Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Vec3::NEG_Z;
            assert!(
                (actual - expected).length() < 1e-4,
                "side turret {}: expected={expected:?} actual={actual:?}",
                def.id
            );
        }
    }

    #[test]
    fn every_weapon_has_a_released_model() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for module in MODULE_DEFINITIONS {
            let Some(weapon) = module.weapon else {
                assert_eq!(weapon_glb_for_module(module.id), None, "{}", module.id);
                continue;
            };
            let rel = weapon_glb_for_module(module.id).expect("mapped GLB path");
            let path = runtime.join(rel);
            let bytes = std::fs::read(&path).unwrap_or_else(|error| {
                panic!(
                    "{}: missing released weapon asset {}: {error}",
                    weapon.id,
                    path.display()
                )
            });
            assert_eq!(&bytes[0..4], b"glTF", "{}", path.display());
        }
        assert_eq!(
            weapon_glb("fixed_pulse"),
            Some("weapons/weapon.pulse_laser.base.s.lod0.glb")
        );
        assert_eq!(
            weapon_glb("turret_pulse_l"),
            Some("weapons/weapon.pulse_turret.base.l.lod0.glb")
        );
    }
}
