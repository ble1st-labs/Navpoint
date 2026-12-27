//! Lädt das freigegebene Graybox-Runtime-Modell `ship.m2.scout` und ersetzt
//! die prozeduralen Scout-Meshes, sobald das Asset verfügbar ist.
//!
//! Alle Schiffe verwenden die Scout-Hülle, daher verwaltet dieses Modul
//! mehrere Eigentümer: Der GLB-Load startet genau einmal, die gelöste
//! Standard-Szene wird als Handle gehalten und für jeden angefragten
//! Eigentümer eingehängt (Handle-Klone teilen sich dasselbe Asset). Die
//! prozeduralen Meshes aus [`crate::models`] bleiben der deterministische
//! Fallback: Ohne `AssetServer` (Headless-Tests) oder bei fehlendem Asset
//! ändert sich an der Darstellung nichts. Erst wenn das GLB geladen ist,
//! werden die prozeduralen Rumpf- und Kapsel-Kinder desselben Schiffs
//! versteckt. Hardpoint-Ansichten und alle anderen Kinder bleiben sichtbar,
//! und die Rettungskapsel-Logik ([`crate::models::sync_escape_pod_visuals`])
//! versteckt das GLB bei einer Ejektion wie jeden anderen Rumpf-Anteil.

use bevy::{asset::AssetServer, prelude::*};

/// Relative to the configured asset root (`assets/runtime`); on Android the
/// Gradle assets source packs that directory into the APK unchanged.
pub(crate) const SCOUT_LOD0_ASSET: &str = "scout_capsule/ship.m2.scout.lod0.glb";

/// Loaded GLB scene attached to a scout hull; hidden by the ejection logic
/// like any other hull child.
#[derive(Component)]
pub(crate) struct ScoutGltfVisual;

/// Marks a ship that already carries the attached runtime model, so
/// re-presenting a sector never attaches a second scene.
#[derive(Component)]
pub(crate) struct ScoutRuntimeAttached;

/// Runtime-model bookkeeping.  `gltf` is the load in flight (or the loaded
/// source before the scene was extracted), `scene` the cached default scene
/// once available, `owners` the ships still waiting for it.
#[derive(Resource, Default)]
pub(crate) struct ScoutModelRequests {
    gltf: Option<Handle<Gltf>>,
    scene: Option<Handle<WorldAsset>>,
    failed: bool,
    owners: Vec<Entity>,
}

/// Attach the loaded scene to `owner` and hide exactly the procedural hull
/// and capsule children of that ship.
fn attach_runtime_model(world: &mut World, owner: Entity, scene: &Handle<WorldAsset>) {
    world.spawn((
        ChildOf(owner),
        WorldAssetRoot(scene.clone()),
        Visibility::Visible,
        ScoutGltfVisual,
    ));
    world.entity_mut(owner).insert(ScoutRuntimeAttached);
    crate::models::hide_procedural_scout_visuals(world, owner);
}

/// Request the runtime scout model for `owner`.  Idempotent per ship: an
/// already attached or already requested owner is skipped.  Without an
/// `AssetServer` (headless tests, headless embedders) this is a no-op and
/// the procedural fallback stays visible.
pub(crate) fn request_scout_model(world: &mut World, owner: Entity) {
    if world.get::<ScoutRuntimeAttached>(owner).is_some() {
        return;
    }
    world.init_resource::<ScoutModelRequests>();
    let failed = world
        .get_resource::<ScoutModelRequests>()
        .is_some_and(|requests| requests.failed);
    if failed {
        return;
    }
    if let Some(scene) = world
        .get_resource::<ScoutModelRequests>()
        .and_then(|requests| requests.scene.clone())
    {
        // The scene is already cached (e.g. ships presented after a sector
        // transition); attach immediately.
        attach_runtime_model(world, owner, &scene);
        return;
    }
    let needs_load = world
        .get_resource::<ScoutModelRequests>()
        .is_some_and(|requests| requests.gltf.is_none());
    if needs_load {
        let Some(server) = world.get_resource::<AssetServer>() else {
            return;
        };
        world.resource_mut::<ScoutModelRequests>().gltf = Some(server.load(SCOUT_LOD0_ASSET));
    }
    let mut requests = world.resource_mut::<ScoutModelRequests>();
    if !requests.owners.contains(&owner) {
        requests.owners.push(owner);
    }
}

/// Resolve the load once and attach the scene to every waiting owner.  Cheap
/// early return in every frame without a pending request; owned-world system
/// for the direct child access.
pub(crate) fn sync_scout_model(world: &mut World) {
    let Some(gltf_handle) = world
        .get_resource::<ScoutModelRequests>()
        .and_then(|requests| requests.gltf.clone())
    else {
        return;
    };
    let has_scene = world
        .get_resource::<ScoutModelRequests>()
        .is_some_and(|requests| requests.scene.is_some());
    if has_scene {
        return;
    }
    let Some(gltf) = world
        .get_resource::<Assets<Gltf>>()
        .and_then(|gltfs| gltfs.get(&gltf_handle))
    else {
        // A broken or missing runtime asset must not spin forever: drop the
        // requests once the server reports the failure and keep the
        // deterministic procedural fallback.
        if let Some(server) = world.get_resource::<AssetServer>()
            && server
                .get_load_state(&gltf_handle)
                .is_some_and(|state| state.is_failed())
        {
            bevy::log::error!(
                target: "navpoint::models",
                asset = SCOUT_LOD0_ASSET,
                "Runtime scout model failed to load; keeping procedural fallback"
            );
            let mut requests = world.resource_mut::<ScoutModelRequests>();
            requests.gltf = None;
            requests.failed = true;
            requests.owners.clear();
        }
        return;
    };
    let Some(scene) = gltf.default_scene.clone() else {
        bevy::log::error!(
            target: "navpoint::models",
            asset = SCOUT_LOD0_ASSET,
            "Runtime scout model has no default scene; keeping procedural fallback"
        );
        let mut requests = world.resource_mut::<ScoutModelRequests>();
        requests.gltf = None;
        requests.failed = true;
        requests.owners.clear();
        return;
    };

    let owners = world.resource::<ScoutModelRequests>().owners.clone();
    let owner_count = owners.len();
    for owner in owners {
        attach_runtime_model(world, owner, &scene);
    }
    let mut requests = world.resource_mut::<ScoutModelRequests>();
    requests.scene = Some(scene);
    requests.owners.clear();
    bevy::log::info!(
        target: "navpoint::models",
        asset = SCOUT_LOD0_ASSET,
        owners = owner_count,
        "Runtime scout model attached"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{self, CapsuleVisual, HullVisual};
    use navpoint_simulation::{ShipClassId, TestSector, spawn_game_sector};

    fn world_with_models() -> World {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Assets<Gltf>>();
        spawn_game_sector(&mut world);
        models::spawn_models(&mut world);
        world
    }

    fn direct_children(world: &mut World, root: Entity) -> Vec<Entity> {
        let mut query = world.query::<(Entity, &ChildOf)>();
        query
            .iter(world)
            .filter(|(_, child)| child.parent() == root)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn attach_all_pending(world: &mut World) {
        // Seed the requests exactly like the app would after queueing every
        // ship and resolving the load: a real reserved scene handle, a real
        // Gltf asset, and the sector's ships as owners.
        world.init_resource::<Assets<WorldAsset>>();
        let scene = world.resource_mut::<Assets<WorldAsset>>().reserve_handle();
        let handle = world.resource_mut::<Assets<Gltf>>().add(Gltf {
            scenes: vec![scene.clone()],
            named_scenes: Default::default(),
            meshes: Default::default(),
            named_meshes: Default::default(),
            materials: Default::default(),
            named_materials: Default::default(),
            nodes: Default::default(),
            named_nodes: Default::default(),
            skins: Default::default(),
            named_skins: Default::default(),
            default_scene: Some(scene),
            source: None,
        });
        let sector = world.resource::<TestSector>().clone();
        let owners = std::iter::once(sector.player)
            .chain(sector.npcs.iter().copied())
            .collect::<Vec<_>>();
        world.insert_resource(ScoutModelRequests {
            gltf: Some(handle),
            scene: None,
            failed: false,
            owners,
        });
        sync_scout_model(world);
    }

    /// The load path is relative to the asset root configured in `main`
    /// (`../../assets/runtime` from the crate manifest, the packed
    /// `assets/runtime` directory on Android).  This guards the hardcoded
    /// path against silent pipeline or manifest renames; loading itself is
    /// exercised by running the app (`Runtime scout model attached`).
    #[test]
    fn scout_asset_path_points_to_the_released_runtime_glb() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/runtime")
            .join(SCOUT_LOD0_ASSET);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("missing released asset {}: {error}", path.display()));
        assert_eq!(
            &bytes[0..4],
            b"glTF",
            "not a binary glTF: {}",
            path.display()
        );
    }

    #[test]
    fn without_asset_server_the_procedural_fallback_stays() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        assert_eq!(
            world
                .get::<navpoint_simulation::ShipState>(sector.player)
                .unwrap()
                .class
                .id,
            ShipClassId::Scout
        );
        // spawn_models already requested the model for every ship, but
        // without an AssetServer nothing was queued.
        assert!(
            world
                .get_resource::<ScoutModelRequests>()
                .unwrap()
                .owners
                .is_empty()
        );
        for ship in std::iter::once(sector.player).chain(sector.npcs.iter().copied()) {
            for child in direct_children(&mut world, ship) {
                assert_eq!(
                    world.get::<Visibility>(child).unwrap(),
                    &Visibility::Visible
                );
            }
        }
    }

    #[test]
    fn every_ship_requests_and_receives_the_runtime_model() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        // Without an AssetServer the requests queue stays empty; seeding it
        // like the app would queues every ship of the resident sector.
        attach_all_pending(&mut world);
        sync_scout_model(&mut world);

        for ship in std::iter::once(sector.player).chain(sector.npcs.iter().copied()) {
            let children = direct_children(&mut world, ship);
            assert!(
                children
                    .iter()
                    .any(|child| world.get::<ScoutGltfVisual>(*child).is_some()),
                "ship {ship:?} must carry the runtime model"
            );
            for child in children {
                let hull = world.get::<HullVisual>(child).is_some();
                let capsule = world.get::<CapsuleVisual>(child).is_some();
                let visibility = world.get::<Visibility>(child).unwrap();
                if hull || capsule {
                    assert_eq!(visibility, &Visibility::Hidden, "child {child:?}");
                } else {
                    assert_eq!(visibility, &Visibility::Visible, "child {child:?}");
                }
            }
        }
        assert!(
            world
                .get_resource::<ScoutModelRequests>()
                .unwrap()
                .owners
                .is_empty()
        );
        // A second request for an already attached ship is a no-op.
        let before = direct_children(&mut world, sector.player).len();
        request_scout_model(&mut world, sector.player);
        assert_eq!(direct_children(&mut world, sector.player).len(), before);
    }

    #[test]
    fn pending_request_waits_for_the_gltf_asset() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        // Simulate a queued owner without a loaded asset.
        {
            let mut requests = world.resource_mut::<ScoutModelRequests>();
            requests.gltf = Some(Handle::<Gltf>::default());
            requests.owners = vec![sector.player];
        }
        sync_scout_model(&mut world);

        // The Gltf asset store exists but the handle is not loaded yet: the
        // request stays and nothing is hidden or spawned.
        assert_eq!(
            world.get_resource::<ScoutModelRequests>().unwrap().owners,
            vec![sector.player]
        );
        assert!(
            !direct_children(&mut world, sector.player)
                .iter()
                .any(|child| world.get::<ScoutGltfVisual>(*child).is_some())
        );
    }

    #[test]
    fn ejection_after_attach_hides_the_gltf_and_shows_the_capsule() {
        let mut world = world_with_models();
        let sector = world.resource::<TestSector>().clone();
        attach_all_pending(&mut world);
        sync_scout_model(&mut world);

        world
            .entity_mut(sector.player)
            .insert(navpoint_simulation::EscapePodEjected);
        models::sync_escape_pod_visuals(&mut world);

        for child in direct_children(&mut world, sector.player) {
            let visibility = world.get::<Visibility>(child).unwrap();
            if world.get::<CapsuleVisual>(child).is_some() {
                assert_eq!(visibility, &Visibility::Visible, "child {child:?}");
            } else {
                assert_eq!(visibility, &Visibility::Hidden, "child {child:?}");
            }
        }
    }
}
