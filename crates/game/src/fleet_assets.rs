//! Unified runtime GLB loader for ships (LOD0/LOD1/LOD2) and weapons across
//! Sector gameplay, the 4th Fleet Showroom sector, and the Model Viewer.
//!
//! Only released files are requested: the v3 ships, the few older tables rows
//! whose files still exist, and the turrets on their hardpoints.  Headless
//! tests without an `AssetServer` attach nothing.

use navpoint_simulation::model_of;
use std::collections::HashMap;

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{EscapePodEjected, Heading, Position, ShipClassId, ShowroomShip};

use crate::fleet_manifest_data::{
    FLEET_SHIP_ASSETS, FleetHardpointMount, FleetShipAssetSpec, WEAPON_ASSET_GLBS,
};
use crate::model_catalog::{ModelCatalogEntry, ModelCategory};
use crate::ship_layouts::V3_SHIP_ASSETS;

// The APK cannot be asked which files it holds, so the released files are
// listed here; a test keeps the lists in step with `assets/runtime`.

/// Ships of `FLEET_SHIP_ASSETS` with GLBs and no v3 row.
const RELEASED_SHIP_IDS: &[&str] = &[
    "ship.m2.scout",
    "ship.m2.hauler",
    "ship.concept.11.schuerfer",
    "ship.concept.01.werft",
];

/// Released weapon and turret models.
const RELEASED_WEAPON_GLBS: &[&str] = &[
    "weapons/weapon.pulse_turret.base.s.lod0.glb",
    "weapons/weapon.pulse_turret.base.m.lod0.glb",
    "weapons/weapon.pulse_turret.base.l.lod0.glb",
    "weapons/weapon.pulse_laser.base.l.lod0.glb",
];

const SHOWN_HEAVY_LASER: &str = "weapons/weapon.heavy_laser_turret.base.l.lod0.glb";
const SHOWN_RAILGUN: &str = "weapons/weapon.railgun_turret.base.l.lod0.glb";
const SHOWN_TORPEDO: &str = "weapons/weapon.torpedo.base.l.lod0.glb";
const SHOWN_MISSILE: &str = "weapons/weapon.missile.base.l.lod0.glb";

/// Sockets of large ships which show a large weapon instead of their pulse
/// turret in the model viewer and the showroom.  These are the mounts of the
/// simulation class which take large weapons; a flown ship shows what it has
/// mounted.
const SHOWN_LARGE_WEAPONS: &[(&str, &str)] = &[
    ("ship.concept.07.karawane.T.0", SHOWN_HEAVY_LASER),
    ("ship.concept.07.karawane.T.1", SHOWN_HEAVY_LASER),
    ("ship.concept.15.dauerwache.T.0", SHOWN_RAILGUN),
    ("ship.concept.15.dauerwache.T.1", SHOWN_RAILGUN),
    ("ship.concept.15.dauerwache.T.2", SHOWN_TORPEDO),
    ("ship.concept.24.tanker.T.0", SHOWN_MISSILE),
    ("ship.concept.24.tanker.T.1", SHOWN_MISSILE),
    ("ship.concept.25.kronentraeger.T.0", SHOWN_RAILGUN),
    ("ship.concept.25.kronentraeger.T.1", SHOWN_RAILGUN),
    ("ship.concept.25.kronentraeger.T.2", SHOWN_HEAVY_LASER),
    ("ship.concept.25.kronentraeger.T.3", SHOWN_HEAVY_LASER),
    ("ship.concept.25.kronentraeger.T.4", SHOWN_TORPEDO),
    ("ship.concept.25.kronentraeger.T.5", SHOWN_TORPEDO),
    ("ship.concept.28.sturmgeleit.T.0", SHOWN_TORPEDO),
    ("ship.concept.28.sturmgeleit.T.1", SHOWN_TORPEDO),
    ("ship.concept.28.sturmgeleit.T.2", SHOWN_HEAVY_LASER),
    ("ship.concept.28.sturmgeleit.T.3", SHOWN_HEAVY_LASER),
    ("ship.concept.34.liner.T.0", SHOWN_MISSILE),
    ("ship.concept.34.liner.T.1", SHOWN_MISSILE),
];

/// The model shown on the socket `mount`.
fn shown_weapon(mount: &FleetHardpointMount) -> &'static str {
    SHOWN_LARGE_WEAPONS
        .iter()
        .find(|(id, _)| *id == mount.id)
        .map_or(mount.weapon_glb, |&(_, glb)| glb)
}

/// Look up released GLB paths, real LOD0 dimensions, and hardpoint weapon
/// mounts for a canonical ship asset ID (`ship.m2.*` or `ship.concept.*`).  A
/// rebuilt v3 model replaces the older manifest data.
pub(crate) fn fleet_ship_asset(asset_id: &str) -> Option<&'static FleetShipAssetSpec> {
    let older = FLEET_SHIP_ASSETS
        .iter()
        .filter(|spec| RELEASED_SHIP_IDS.contains(&spec.asset_id));
    V3_SHIP_ASSETS
        .iter()
        .chain(older)
        .find(|spec| spec.asset_id == asset_id)
}

/// Look up the released `LOD0` GLB path for a canonical catalog weapon ID.
pub(crate) fn weapon_asset_glb(weapon_id: &str) -> Option<&'static str> {
    WEAPON_ASSET_GLBS.iter().find_map(|&(id, path)| {
        (id == weapon_id && RELEASED_WEAPON_GLBS.contains(&path)).then_some(path)
    })
}

/// The hardpoints of `spec` which carry a released weapon model.
fn released_mounts(spec: &FleetShipAssetSpec) -> impl Iterator<Item = &FleetHardpointMount> {
    spec.hardpoints
        .iter()
        .filter(|hp| RELEASED_WEAPON_GLBS.contains(&hp.weapon_glb))
}

/// Whether the viewer has a released GLB for a catalog entry.
pub(crate) fn has_released_model(entry: &ModelCatalogEntry) -> bool {
    match entry.category {
        ModelCategory::Ship => fleet_ship_asset(entry.id).is_some(),
        ModelCategory::Weapon => weapon_asset_glb(entry.id).is_some(),
    }
}

/// Map an active simulation `ShipClassId` to its canonical released ship asset ID.
pub(crate) const fn ship_asset_id_for_class(class_id: ShipClassId) -> &'static str {
    match class_id {
        ShipClassId::Scout => "ship.m2.scout",
        ShipClassId::Standard => "ship.m2.standard",
        ShipClassId::Miner => "ship.concept.11.schuerfer",
        ShipClassId::Hauler => "ship.m2.hauler",
        _ => match model_of(class_id) {
            Some(model) => model.asset_id,
            None => "ship.m2.scout",
        },
    }
}

/// Marks a spawned GLB visual scene child (ship hull or mounted weapon).
#[derive(Component)]
pub(crate) struct FleetGltfVisual;

/// Pending request to attach a released ship GLB (`LOD0`, plus optional
/// distance-based `LOD1`/`LOD2` switching) onto this entity.
#[derive(Component, Clone, Copy)]
pub(crate) struct FleetShipModelRequest {
    pub(crate) asset_id: &'static str,
    pub(crate) use_lods: bool,
}

/// Active ship GLB state tracking the currently attached LOD index and visual
/// child entity.
#[derive(Component)]
pub(crate) struct FleetShipLodState {
    pub(crate) asset_id: &'static str,
    pub(crate) lod: u8,
    pub(crate) visual: Entity,
    pub(crate) use_lods: bool,
}

/// Pending request to attach a released weapon/turret GLB scene onto this
/// hardpoint mount (or standalone weapon viewer root).
#[derive(Component, Clone, Copy)]
pub(crate) struct FleetWeaponMountRequest {
    pub(crate) weapon_glb: &'static str,
}

/// Marks a weapon mount whose released GLB scene has been attached.
#[derive(Component)]
pub(crate) struct FleetWeaponAttached;

/// Marks a [`ShowroomShip`] entity whose transform, ship GLB request, and
/// hardpoint weapon mounts have already been spawned.
#[derive(Component)]
pub(crate) struct ShowroomShipPresented;

enum GltfAssetState {
    Loading(Handle<Gltf>),
    Ready(Handle<WorldAsset>),
    Failed,
}

#[derive(Resource, Default)]
pub(crate) struct FleetAssetCache {
    entries: HashMap<&'static str, GltfAssetState>,
}

/// Request a released ship GLB for `owner`.  Idempotent per entity.
/// Without an `AssetServer` (headless tests) this is a no-op.
pub(crate) fn request_ship_model(
    world: &mut World,
    owner: Entity,
    asset_id: &'static str,
    use_lods: bool,
) {
    if world.get_resource::<AssetServer>().is_none() {
        return;
    }
    if fleet_ship_asset(asset_id).is_none() {
        return;
    }
    if world.get::<FleetShipLodState>(owner).is_some()
        || world.get::<FleetShipModelRequest>(owner).is_some()
    {
        return;
    }
    world
        .entity_mut(owner)
        .insert(FleetShipModelRequest { asset_id, use_lods });
}

/// Queue the GLB ship + weapon hardpoint mounts (or standalone weapon GLB) of a
/// viewer root when an `AssetServer` is present.
pub(crate) fn attach_catalog_runtime_assets(
    world: &mut World,
    root: Entity,
    entry: &'static ModelCatalogEntry,
) {
    if world.get_resource::<AssetServer>().is_none() {
        return;
    }
    match entry.category {
        ModelCategory::Ship => {
            if let Some(spec) = fleet_ship_asset(entry.id) {
                attach_viewer_ship(world, root, spec);
            }
        }
        ModelCategory::Weapon => {
            if let Some(weapon_glb) = weapon_asset_glb(entry.id) {
                world
                    .entity_mut(root)
                    .insert(FleetWeaponMountRequest { weapon_glb });
            }
        }
    }
}

/// Queue the hull of `spec` and the turrets on its sockets for a viewer root.
pub(crate) fn attach_viewer_ship(world: &mut World, root: Entity, spec: &FleetShipAssetSpec) {
    world.entity_mut(root).insert(FleetShipModelRequest {
        asset_id: spec.asset_id,
        use_lods: false,
    });
    for hp in released_mounts(spec) {
        world.spawn((
            Name::new(hp.id),
            ChildOf(root),
            Transform::from_translation(hp.local_position).with_rotation(hp.local_rotation),
            Visibility::Inherited,
            FleetWeaponMountRequest {
                weapon_glb: shown_weapon(hp),
            },
        ));
    }
}

/// Whether `path` is the `LOD0` model of a ship or weapon in the catalog.
#[cfg(test)]
pub(crate) fn is_catalog_model(path: &str) -> bool {
    V3_SHIP_ASSETS
        .iter()
        .chain(FLEET_SHIP_ASSETS)
        .any(|spec| spec.lod0_glb == path)
        || WEAPON_ASSET_GLBS.iter().any(|&(_, glb)| glb == path)
}

/// Present every [`ShowroomShip`] in the 4th Fleet Showroom sector with its
/// released ship GLB (with distance-based LODs) and all hardpoints equipped
/// with real weapon/turret GLBs at exact manifest transforms.
pub(crate) fn present_showroom_ships(world: &mut World) {
    let ships = {
        let mut query = world.query_filtered::<
            (Entity, &Position, &Heading, &ShowroomShip),
            Without<ShowroomShipPresented>,
        >();
        query
            .iter(world)
            .map(|(entity, pos, heading, ship)| (entity, pos.0, heading.forward(), ship.asset_id))
            .collect::<Vec<_>>()
    };
    if ships.is_empty() {
        return;
    }
    let has_asset_server = world.get_resource::<AssetServer>().is_some();

    for (entity, position, forward, asset_id) in ships {
        let forward = if forward.length_squared() > 0.0001 {
            forward.normalize()
        } else {
            Vec3::NEG_Z
        };
        let transform =
            Transform::from_translation(position).looking_at(position + forward, Vec3::Y);
        world
            .entity_mut(entity)
            .insert((transform, Visibility::default(), ShowroomShipPresented));

        if !has_asset_server {
            continue;
        }
        let Some(spec) = fleet_ship_asset(asset_id) else {
            continue;
        };
        world.entity_mut(entity).insert(FleetShipModelRequest {
            asset_id: spec.asset_id,
            use_lods: true,
        });
        for hp in released_mounts(spec) {
            world.spawn((
                Name::new(hp.id),
                ChildOf(entity),
                Transform::from_translation(hp.local_position).with_rotation(hp.local_rotation),
                Visibility::Inherited,
                FleetWeaponMountRequest {
                    weapon_glb: shown_weapon(hp),
                },
            ));
        }
    }
}

/// Headless tests: treat every released ship model as already loaded.
#[cfg(test)]
pub(crate) fn preload_ship_scenes(world: &mut World) {
    let mut cache = FleetAssetCache::default();
    for spec in V3_SHIP_ASSETS.iter().chain(FLEET_SHIP_ASSETS) {
        for path in [spec.lod0_glb, spec.lod1_glb, spec.lod2_glb] {
            cache
                .entries
                .insert(path, GltfAssetState::Ready(Handle::default()));
        }
    }
    world.insert_resource(cache);
}

fn ensure_glb_requested(world: &mut World, path: &'static str) {
    let already_known = world
        .resource::<FleetAssetCache>()
        .entries
        .contains_key(path);
    if already_known {
        return;
    }
    let handle = world.resource::<AssetServer>().load::<Gltf>(path);
    world
        .resource_mut::<FleetAssetCache>()
        .entries
        .insert(path, GltfAssetState::Loading(handle));
}

fn cached_scene(world: &World, path: &'static str) -> Option<Handle<WorldAsset>> {
    world
        .resource::<FleetAssetCache>()
        .entries
        .get(path)
        .and_then(|state| match state {
            GltfAssetState::Ready(scene) => Some(scene.clone()),
            _ => None,
        })
}

fn desired_lod_for_ship(distance: f32, current: u8, ship_length: f32) -> u8 {
    let scale = (ship_length / 28.0).clamp(1.0, 5.0);
    let lod1_enter = 200.0 * scale;
    let lod2_enter = 450.0 * scale;
    let hysteresis = 25.0 * scale;
    match current {
        0 => {
            if distance >= lod2_enter {
                2
            } else if distance >= lod1_enter {
                1
            } else {
                0
            }
        }
        1 => {
            if distance >= lod2_enter {
                2
            } else if distance < lod1_enter - hysteresis {
                0
            } else {
                1
            }
        }
        _ => {
            if distance < lod1_enter - hysteresis {
                0
            } else if distance < lod2_enter - hysteresis {
                1
            } else {
                2
            }
        }
    }
}

/// Resolve in-flight ship and weapon GLB loads, attach ready scenes to pending
/// ships, Showroom models, and Model Viewer roots, and perform distance-based
/// LOD switching for sector/showroom ships.
pub(crate) fn sync_fleet_assets(world: &mut World) {
    if world.get_resource::<AssetServer>().is_none() {
        return;
    }
    world.init_resource::<FleetAssetCache>();

    // 1. Kick off loads for every pending ship and weapon request.
    let ship_requests = {
        let mut query = world.query::<(Entity, &FleetShipModelRequest)>();
        query
            .iter(world)
            .map(|(entity, req)| (entity, *req))
            .collect::<Vec<_>>()
    };
    for &(_, req) in &ship_requests {
        if let Some(spec) = fleet_ship_asset(req.asset_id) {
            ensure_glb_requested(world, spec.lod0_glb);
            if req.use_lods {
                ensure_glb_requested(world, spec.lod1_glb);
                ensure_glb_requested(world, spec.lod2_glb);
            }
        }
    }

    let weapon_requests = {
        let mut query = world.query::<(Entity, &FleetWeaponMountRequest)>();
        query
            .iter(world)
            .map(|(entity, req)| (entity, *req))
            .collect::<Vec<_>>()
    };
    for &(_, req) in &weapon_requests {
        ensure_glb_requested(world, req.weapon_glb);
    }

    // 2. Poll every in-flight GLB load.
    let loading = world
        .resource::<FleetAssetCache>()
        .entries
        .iter()
        .filter_map(|(&path, state)| match state {
            GltfAssetState::Loading(handle) => Some((path, handle.clone())),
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
                    .resource_mut::<FleetAssetCache>()
                    .entries
                    .insert(path, GltfAssetState::Ready(scene));
            }
            Some(None) => {
                bevy::log::error!(
                    target: "navpoint::models",
                    asset = path,
                    "Runtime GLB has no default scene"
                );
                world
                    .resource_mut::<FleetAssetCache>()
                    .entries
                    .insert(path, GltfAssetState::Failed);
            }
            None => {
                if world
                    .resource::<AssetServer>()
                    .get_load_state(&handle)
                    .is_some_and(|state| state.is_failed())
                {
                    bevy::log::error!(
                        target: "navpoint::models",
                        asset = path,
                        "Runtime GLB failed to load"
                    );
                    world
                        .resource_mut::<FleetAssetCache>()
                        .entries
                        .insert(path, GltfAssetState::Failed);
                }
            }
        }
    }

    // 3. Attach ready ship GLB scenes.
    for (owner, req) in ship_requests {
        let Some(spec) = fleet_ship_asset(req.asset_id) else {
            continue;
        };
        let Some(scene) = cached_scene(world, spec.lod0_glb) else {
            continue;
        };
        if world.get_entity(owner).is_err() {
            continue;
        }
        let visibility = if world.get::<EscapePodEjected>(owner).is_some() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let visual = world
            .spawn((
                ChildOf(owner),
                WorldAssetRoot(scene),
                visibility,
                FleetGltfVisual,
            ))
            .id();
        if let Ok(mut entity_mut) = world.get_entity_mut(owner) {
            entity_mut.remove::<FleetShipModelRequest>();
            entity_mut.insert(FleetShipLodState {
                asset_id: spec.asset_id,
                lod: 0,
                visual,
                use_lods: req.use_lods,
            });
        }
    }

    // 4. Attach ready weapon GLB scenes onto hardpoint mounts & viewer weapon roots.
    for (mount, req) in weapon_requests {
        let Some(scene) = cached_scene(world, req.weapon_glb) else {
            continue;
        };
        if world.get_entity(mount).is_err() {
            continue;
        }
        world.spawn((
            ChildOf(mount),
            WorldAssetRoot(scene),
            Visibility::Inherited,
            FleetGltfVisual,
        ));
        if let Ok(mut entity_mut) = world.get_entity_mut(mount) {
            entity_mut.remove::<FleetWeaponMountRequest>();
            entity_mut.insert(FleetWeaponAttached);
        }
    }

    // 5. Distance-based LOD switching for ships with `use_lods == true`.
    let cam_pos = {
        let mut q = world.query_filtered::<&Transform, With<crate::screens::AppCamera>>();
        q.iter(world).next().map(|t| t.translation)
    };
    let Some(cam_pos) = cam_pos else {
        return;
    };

    let lod_updates = {
        let mut q = world
            .query_filtered::<(Entity, &Transform, &FleetShipLodState), Without<EscapePodEjected>>(
            );
        q.iter(world)
            .filter_map(|(owner, tf, state)| {
                if !state.use_lods {
                    return None;
                }
                let spec = fleet_ship_asset(state.asset_id)?;
                let dist = tf.translation.distance(cam_pos);
                let next_lod = desired_lod_for_ship(dist, state.lod, spec.length);
                if next_lod == state.lod {
                    return None;
                }
                let next_path = match next_lod {
                    0 => spec.lod0_glb,
                    1 => spec.lod1_glb,
                    _ => spec.lod2_glb,
                };
                let next_scene = cached_scene(world, next_path)?;
                Some((owner, state.visual, next_lod, next_scene))
            })
            .collect::<Vec<_>>()
    };

    for (owner, old_visual, next_lod, next_scene) in lod_updates {
        let visibility = world
            .get::<Visibility>(old_visual)
            .copied()
            .unwrap_or(Visibility::Inherited);
        if let Ok(entity) = world.get_entity_mut(old_visual) {
            entity.despawn();
        }
        let new_visual = world
            .spawn((
                ChildOf(owner),
                WorldAssetRoot(next_scene),
                visibility,
                FleetGltfVisual,
            ))
            .id();
        if let Some(mut state) = world.get_mut::<FleetShipLodState>(owner) {
            state.lod = next_lod;
            state.visual = new_visual;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_catalog::catalog_entries;

    fn assert_valid_glb(rel_path: &str) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/runtime")
            .join(rel_path);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("missing released GLB {}: {error}", path.display()));
        assert!(
            bytes.len() >= 4 && &bytes[0..4] == b"glTF",
            "not a binary glTF: {}",
            path.display()
        );
    }

    #[test]
    fn every_released_catalog_entry_maps_to_valid_glbs() {
        assert_eq!(FLEET_SHIP_ASSETS.len(), 33);
        assert_eq!(WEAPON_ASSET_GLBS.len(), 28);

        let (mut ships, mut weapons) = (0, 0);
        for entry in catalog_entries() {
            if !has_released_model(entry) {
                continue;
            }
            match entry.category {
                ModelCategory::Ship => {
                    ships += 1;
                    let spec = fleet_ship_asset(entry.id).unwrap();
                    assert_valid_glb(spec.lod0_glb);
                    assert_valid_glb(spec.lod1_glb);
                    assert_valid_glb(spec.lod2_glb);
                    for hp in released_mounts(spec) {
                        assert_valid_glb(hp.weapon_glb);
                        assert!(
                            (hp.local_rotation.length() - 1.0).abs() < 1e-3,
                            "non-unit hardpoint quaternion on {}/{}",
                            entry.id,
                            hp.id
                        );
                    }
                    // Rebuilt v3 models only mount turrets, all of them
                    // released.
                    if let Some(v3) = V3_SHIP_ASSETS.iter().find(|v3| v3.asset_id == entry.id) {
                        assert_eq!(
                            released_mounts(spec).count(),
                            v3.hardpoints.len(),
                            "hardpoint count mismatch for {}",
                            entry.id
                        );
                    }
                }
                ModelCategory::Weapon => {
                    weapons += 1;
                    assert_valid_glb(weapon_asset_glb(entry.id).unwrap());
                }
            }
        }
        assert_eq!((ships, weapons), (17, 3));
    }

    #[test]
    fn every_class_has_the_model_of_its_ship() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for class in navpoint_simulation::SHIP_CLASSES {
            let asset_id = ship_asset_id_for_class(class.id);
            let stats = navpoint_simulation::ship_stats(asset_id).expect(asset_id);
            assert_eq!(stats.class, Some(class.id), "{asset_id}");
            // The Scout and the Miner load their models on their own.
            if matches!(class.id, ShipClassId::Scout | ShipClassId::Miner) {
                continue;
            }
            let spec = fleet_ship_asset(asset_id).expect(asset_id);
            for glb in [spec.lod0_glb, spec.lod1_glb, spec.lod2_glb] {
                assert!(runtime.join(glb).is_file(), "{glb}");
            }
        }
    }

    #[test]
    fn large_ships_show_large_weapons_where_their_class_takes_them() {
        use navpoint_simulation::{ModuleSize, SHIP_STATS, ShipSize, ship_class_by_id};
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        // The Holk has its own mounts, the Polier only point defence.
        let large = SHIP_STATS.iter().filter(|stats| {
            !["ship.m2.hauler", "ship.concept.39.polier"].contains(&stats.asset_id)
                && matches!(
                    stats.size,
                    ShipSize::Large | ShipSize::ExtraLarge | ShipSize::Huge
                )
        });
        let mut entries = 0;
        for stats in large {
            let spec = fleet_ship_asset(stats.asset_id).expect(stats.asset_id);
            let shown = released_mounts(spec)
                .filter(|mount| shown_weapon(mount) != mount.weapon_glb)
                .inspect(|mount| assert!(runtime.join(shown_weapon(mount)).is_file()))
                .count();
            assert!(shown > 0, "{} shows no large weapon", stats.asset_id);
            let takes_large = ship_class_by_id(stats.class.expect("class"))
                .hardpoint_definitions
                .iter()
                .filter(|mount| mount.accepted_sizes.contains(&ModuleSize::Large))
                .count();
            assert_eq!(shown, takes_large, "{}", stats.asset_id);
            entries += shown;
        }
        // No entry names a socket of another ship or one that does not exist.
        assert_eq!(entries, SHOWN_LARGE_WEAPONS.len());
    }

    /// The hand-written lists name exactly the files of the tables that exist.
    #[test]
    fn released_lists_match_the_files_on_disk() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        let exists = |path: &str| runtime.join(path).is_file();
        for spec in FLEET_SHIP_ASSETS {
            let v3 = V3_SHIP_ASSETS.iter().any(|v3| v3.asset_id == spec.asset_id);
            if !v3 {
                assert_eq!(
                    fleet_ship_asset(spec.asset_id).is_some(),
                    exists(spec.lod0_glb),
                    "{}",
                    spec.asset_id
                );
            }
            for hp in spec.hardpoints {
                assert_eq!(
                    RELEASED_WEAPON_GLBS.contains(&hp.weapon_glb),
                    exists(hp.weapon_glb),
                    "{}",
                    hp.weapon_glb
                );
            }
        }
        for &(id, path) in WEAPON_ASSET_GLBS {
            assert_eq!(weapon_asset_glb(id).is_some(), exists(path), "{id}");
        }
    }

    #[test]
    fn fleet_ship_assets_are_sorted_by_length_matching_simulation_showroom() {
        assert_eq!(
            FLEET_SHIP_ASSETS.len(),
            navpoint_simulation::SHOWROOM_SHIPS.len()
        );
        for (game_spec, sim_spec) in FLEET_SHIP_ASSETS
            .iter()
            .zip(navpoint_simulation::SHOWROOM_SHIPS.iter())
        {
            assert_eq!(game_spec.asset_id, sim_spec.asset_id);
        }
    }
}
