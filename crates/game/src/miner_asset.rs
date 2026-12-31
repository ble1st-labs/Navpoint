//! Loads the released runtime model `ship.concept.11.schuerfer` and attaches it
//! to every miner.

use bevy::{asset::AssetServer, prelude::*};

use crate::lod::LodModel;

/// Relative to the configured asset root (`assets/runtime`).
pub(crate) const MINER_LOD0_ASSET: &str = "mining_capsule/ship.concept.11.schuerfer.lod0.glb";
const MINER_LOD_ASSETS: [&str; 3] = [
    MINER_LOD0_ASSET,
    "mining_capsule/ship.concept.11.schuerfer.lod1.glb",
    "mining_capsule/ship.concept.11.schuerfer.lod2.glb",
];
/// Half the length of the hull.
const MINER_RADIUS: f32 = 58.0;

#[derive(Component)]
pub(crate) struct MinerGltfVisual;

#[derive(Component)]
pub(crate) struct MinerRuntimeAttached;

#[derive(Resource, Default)]
pub(crate) struct MinerModelRequests {
    gltf: Option<Handle<Gltf>>,
    scene: Option<Handle<WorldAsset>>,
    failed: bool,
    owners: Vec<Entity>,
}

fn attach_runtime_model(world: &mut World, owner: Entity, scene: &Handle<WorldAsset>) {
    let visual = world
        .spawn((
            ChildOf(owner),
            Transform::default(),
            Visibility::Visible,
            MinerGltfVisual,
        ))
        .id();
    let lod0 = world
        .spawn((
            ChildOf(visual),
            WorldAssetRoot(scene.clone()),
            Visibility::Inherited,
        ))
        .id();
    let paths = MINER_LOD_ASSETS.map(String::from);
    world
        .entity_mut(visual)
        .insert(LodModel::showing(paths, MINER_RADIUS, lod0));
    world.entity_mut(owner).insert(MinerRuntimeAttached);
}

pub(crate) fn request_miner_model(world: &mut World, owner: Entity) {
    if world.get::<MinerRuntimeAttached>(owner).is_some() {
        return;
    }
    world.init_resource::<MinerModelRequests>();
    if world
        .get_resource::<MinerModelRequests>()
        .is_some_and(|r| r.failed)
    {
        return;
    }
    if let Some(scene) = world
        .get_resource::<MinerModelRequests>()
        .and_then(|r| r.scene.clone())
    {
        attach_runtime_model(world, owner, &scene);
        return;
    }
    let needs_load = world
        .get_resource::<MinerModelRequests>()
        .is_some_and(|r| r.gltf.is_none());
    if needs_load {
        let Some(server) = world.get_resource::<AssetServer>() else {
            return;
        };
        world.resource_mut::<MinerModelRequests>().gltf = Some(server.load(MINER_LOD0_ASSET));
    }
    let mut requests = world.resource_mut::<MinerModelRequests>();
    if !requests.owners.contains(&owner) {
        requests.owners.push(owner);
    }
}

/// Drop a waiting request: the ship is no longer of this class.
pub(crate) fn forget_owner(world: &mut World, owner: Entity) {
    if let Some(mut requests) = world.get_resource_mut::<MinerModelRequests>() {
        requests.owners.retain(|&waiting| waiting != owner);
    }
}

/// Headless tests: treat the model as already loaded.
#[cfg(test)]
pub(crate) fn preload_scene(world: &mut World) {
    let mut requests = world.get_resource_or_init::<MinerModelRequests>();
    requests.scene = Some(Handle::default());
}

pub(crate) fn sync_miner_model(world: &mut World) {
    let Some(gltf_handle) = world
        .get_resource::<MinerModelRequests>()
        .and_then(|r| r.gltf.clone())
    else {
        return;
    };
    if world
        .get_resource::<MinerModelRequests>()
        .is_some_and(|r| r.scene.is_some())
    {
        return;
    }
    let Some(gltf) = world
        .get_resource::<Assets<Gltf>>()
        .and_then(|gltfs| gltfs.get(&gltf_handle))
    else {
        if let Some(server) = world.get_resource::<AssetServer>()
            && server
                .get_load_state(&gltf_handle)
                .is_some_and(|state| state.is_failed())
        {
            bevy::log::error!(
                target: "navpoint::models",
                asset = MINER_LOD0_ASSET,
                "Runtime miner model failed to load"
            );
            let mut requests = world.resource_mut::<MinerModelRequests>();
            requests.gltf = None;
            requests.failed = true;
            requests.owners.clear();
        }
        return;
    };
    let Some(scene) = gltf.default_scene.clone() else {
        bevy::log::error!(
            target: "navpoint::models",
            asset = MINER_LOD0_ASSET,
            "Runtime miner model has no default scene"
        );
        let mut requests = world.resource_mut::<MinerModelRequests>();
        requests.gltf = None;
        requests.failed = true;
        requests.owners.clear();
        return;
    };

    let owners = world.resource::<MinerModelRequests>().owners.clone();
    let owner_count = owners.len();
    for owner in owners {
        if world.get_entity(owner).is_ok() {
            attach_runtime_model(world, owner, &scene);
        }
    }
    let mut requests = world.resource_mut::<MinerModelRequests>();
    requests.scene = Some(scene);
    requests.owners.clear();
    bevy::log::info!(
        target: "navpoint::models",
        asset = MINER_LOD0_ASSET,
        owners = owner_count,
        "Runtime miner model attached"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miner_asset_paths_point_to_released_runtime_glbs() {
        for asset in MINER_LOD_ASSETS {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/runtime")
                .join(asset);
            let bytes = std::fs::read(&path).unwrap_or_else(|error| {
                panic!("missing released asset {}: {error}", path.display())
            });
            assert_eq!(
                &bytes[0..4],
                b"glTF",
                "not a binary glTF: {}",
                path.display()
            );
        }
    }
}
