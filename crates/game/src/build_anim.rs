//! Bauanimation im Modellviewer: entweder wird das gezeigte Modell selbst
//! aufgebaut oder der Polier baut eine Wachstation vor seinem Bug. Beide Wege
//! benutzen denselben Bauplan und dieselben Drohnen wie im Sektor
//! (`build_view`). Eine Bauregel oder Materialbuchung gehört nicht dazu.

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    BUILD_GOODS, BUILD_SITE_GAP, BuildPhase, BuildProduct, BuildSite, DockKind, builds,
};

use crate::build_crew::{Crew, Hatch, Surroundings};
use crate::build_plan::Plan;
use crate::build_view::{Rig, collect, spawn_rig};
use crate::construction_view::{SETTLED, build_with_seconds, loaded, spawn_source};

/// Models longer than this also get the large drones.
const LARGE_MODEL: f32 = 90.0;
/// The large guard station uses the upper end of the viewer's 12–20 s range.
const STATION_PREVIEW_SECONDS: f32 = 20.0;
/// A broken asset request must not leave the viewer in Loading forever.
const STATION_LOAD_TIMEOUT_SECONDS: f32 = 30.0;

/// The one model under construction.
#[derive(Resource, Default)]
pub(crate) struct BuildState(Option<Preview>);

struct Preview {
    model: Entity,
    /// Visibility of the model before it was hidden.
    shown: Visibility,
    rig: Rig,
    elapsed: f32,
}

/// A station being built by a visible builder in the model viewer.
#[derive(Resource, Default)]
pub(crate) struct StationBuildState(Option<StationPreview>);

struct StationPreview {
    builder: Entity,
    source: Entity,
    site: BuildSite,
    stage: StationStage,
    elapsed: f32,
}

enum StationStage {
    Loading {
        meshes: usize,
        settled: u8,
        waited: f32,
    },
    Building(Rig),
}

/// A finished station which remains below its builder until the next demo or
/// a model change. The site also provides the combined camera frame.
#[derive(Component)]
struct StationProduct {
    site: BuildSite,
}

/// Whether `model` is being built, either directly or as the builder of a
/// station preview.
pub(crate) fn is_building(world: &World, model: Entity) -> bool {
    let direct = world
        .get_resource::<BuildState>()
        .is_some_and(|state| state.0.as_ref().is_some_and(|p| p.model == model));
    let station = world
        .get_resource::<StationBuildState>()
        .is_some_and(|state| state.0.as_ref().is_some_and(|p| p.builder == model));
    direct || station
}

/// Viewer button and key: start building `model`, or show it finished.  A
/// `ship` is built from the stern, everything else from the middle.
pub(crate) fn toggle_build(world: &mut World, model: Entity, ship: bool) {
    if is_building(world, model) {
        finish_build(world);
    } else {
        finish_build(world);
        start_build(world, model, ship);
    }
}

/// Build `product` with the visible Polier. A second press finishes the demo
/// and leaves the station below the builder. Starting again replaces it.
pub(crate) fn toggle_polier_build(world: &mut World, builder: Entity, product: DockKind) {
    let product = BuildProduct::Station(product);
    debug_assert!(builds(DockKind::Polier, product));
    let running = world
        .get_resource::<StationBuildState>()
        .is_some_and(|state| state.0.as_ref().is_some_and(|p| p.builder == builder));
    if running {
        finish_build(world);
        return;
    }
    finish_build(world);
    clear_station_products(world, builder);
    start_station_build(world, builder, product);
}

/// End running build animations and show their finished models. Finished
/// station sources stay below their builder until it is despawned or replaced.
pub(crate) fn finish_build(world: &mut World) {
    finish_model_build(world);
    let preview = world
        .get_resource_mut::<StationBuildState>()
        .and_then(|mut state| state.0.take());
    if let Some(preview) = preview {
        finish_station_build(world, preview);
    }
}

fn finish_model_build(world: &mut World) {
    let Some(preview) = world
        .get_resource_mut::<BuildState>()
        .and_then(|mut state| state.0.take())
    else {
        return;
    };
    if let Some(mut visibility) = world.get_mut::<Visibility>(preview.model) {
        *visibility = preview.shown;
    }
    preview.rig.despawn(world);
}

fn finish_station_build(world: &mut World, preview: StationPreview) {
    let StationPreview {
        source,
        site,
        stage,
        ..
    } = preview;
    if let StationStage::Building(rig) = stage {
        rig.despawn(world);
    }
    if world.get_entity(source).is_ok() {
        world.entity_mut(source).insert((
            Transform::from_translation(site.position)
                .with_rotation(Quat::from_rotation_y(site.yaw)),
            Visibility::Inherited,
        ));
    }
}

fn clear_station_products(world: &mut World, builder: Entity) {
    let products = world
        .query::<(Entity, &ChildOf, &StationProduct)>()
        .iter(world)
        .filter(|(_, child, _)| child.parent() == builder)
        .map(|(entity, _, _)| entity)
        .collect::<Vec<_>>();
    for product in products {
        world.despawn(product);
    }
}

/// Hatches behind and below the stern for the generic self-build preview.
fn hatches(plan: &Plan) -> Surroundings {
    let size = plan.high - plan.low;
    let middle = (plan.low.x + plan.high.x) / 2.0;
    let at = |x: f32, heavy: bool| Hatch {
        at: Vec3::new(middle + x, plan.low.y - 4.0, plan.high.z + 14.0),
        out: Vec3::NEG_Z,
        heavy,
    };
    let mut hatches: Vec<Hatch> = [-12.0, -6.0, 0.0, 6.0, 12.0].map(|x| at(x, false)).to_vec();
    if size.max_element() > LARGE_MODEL {
        hatches.truncate(3);
        hatches.extend([at(-28.0, true), at(28.0, true)]);
    }
    Surroundings {
        hatches,
        obstacles: Vec::new(),
        clear: None,
    }
}

fn start_build(world: &mut World, model: Entity, ship: bool) {
    let collected = collect(world, model);
    // Nothing loaded yet: leave the model alone.
    let Some(plan) = Plan::new(&collected.sources, ship) else {
        return;
    };
    let size = (plan.high - plan.low).max_element();
    let seconds = (size / 20.0).clamp(12.0, 20.0);
    let around = hatches(&plan);
    let crew = Crew::new(&plan, &around, seconds);
    let place = world.get::<Transform>(model).copied().unwrap_or_default();
    let rig = spawn_rig(world, &collected, plan, crew, place);
    rig.show(world, 0.0);

    let shown = world
        .get::<Visibility>(model)
        .copied()
        .unwrap_or(Visibility::Inherited);
    if let Some(mut visibility) = world.get_mut::<Visibility>(model) {
        *visibility = Visibility::Hidden;
    }
    world.get_resource_or_init::<BuildState>().0 = Some(Preview {
        model,
        shown,
        rig,
        elapsed: 0.0,
    });
}

/// The first free place used by the simulation: ahead of the Polier's bow.
fn station_site(product: BuildProduct) -> BuildSite {
    let builder = DockKind::Polier;
    debug_assert!(builds(builder, product));
    let BuildProduct::Station(kind) = product else {
        unreachable!("the Polier viewer preview builds stations only");
    };
    let z = |kind: DockKind, pick: fn(f32, f32) -> f32, from: f32| {
        kind.spec().hull.iter().fold(from, |value, bounds| {
            pick(value, pick(bounds.min.z, bounds.max.z))
        })
    };
    let ahead = z(builder, f32::min, f32::MAX) - BUILD_SITE_GAP - z(kind, f32::max, f32::MIN);
    BuildSite {
        builder,
        sector: 0,
        builder_position: Vec3::ZERO,
        slot: 0,
        product,
        delivered: [0; BUILD_GOODS.len()],
        phase: BuildPhase::Building { ticks: 0 },
        position: Vec3::new(0.0, 0.0, ahead),
        yaw: 0.0,
    }
}

fn start_station_build(world: &mut World, builder: Entity, product: BuildProduct) {
    if let Some(mut state) = world.get_resource_mut::<crate::model_viewer::ModelViewerState>() {
        state.set_last_error(None);
    }
    let site = station_site(product);
    let source = spawn_source(world, product);
    world.entity_mut(source).insert((
        StationProduct { site },
        ChildOf(builder),
        Transform::from_translation(site.position).with_rotation(Quat::from_rotation_y(site.yaw)),
        Visibility::Hidden,
    ));
    world.get_resource_or_init::<StationBuildState>().0 = Some(StationPreview {
        builder,
        source,
        site,
        stage: StationStage::Loading {
            meshes: 0,
            settled: 0,
            waited: 0.0,
        },
        elapsed: 0.0,
    });
}

pub(crate) fn animate_build(world: &mut World) {
    animate_model_build(world);
    animate_station_build(world);
}

fn animate_model_build(world: &mut World) {
    let delta = world.resource::<Time>().delta_secs();
    let Some(mut preview) = world.resource_mut::<BuildState>().0.take() else {
        return;
    };
    preview.elapsed += delta;
    // Done, or the model is gone (the viewer moved on or closed).
    let gone = world.get_entity(preview.model).is_err();
    let done = preview.elapsed >= preview.rig.crew.seconds;
    if !gone && !done {
        preview.rig.show(world, preview.elapsed);
    }
    world.resource_mut::<BuildState>().0 = Some(preview);
    if gone || done {
        finish_model_build(world);
    }
}

fn load_failed(world: &World, entity: Entity) -> bool {
    let failed = world.get::<WorldAssetRoot>(entity).is_some_and(|scene| {
        world.get_resource::<AssetServer>().is_some_and(|server| {
            server
                .get_load_state(&scene.0)
                .is_some_and(|state| state.is_failed())
        })
    });
    if failed {
        return true;
    }
    world
        .get::<Children>(entity)
        .into_iter()
        .flatten()
        .any(|child| load_failed(world, *child))
}

fn fail_station_build(world: &mut World, preview: StationPreview, message: &'static str) {
    let StationPreview { source, stage, .. } = preview;
    if let StationStage::Building(rig) = stage {
        rig.despawn(world);
    }
    if world.get_entity(source).is_ok() {
        world.despawn(source);
    }
    if let Some(mut state) = world.get_resource_mut::<crate::model_viewer::ModelViewerState>() {
        state.set_last_error(Some(message.to_string()));
        state.reset_station_camera();
    }
    bevy::log::error!(target: "navpoint::viewer", "{message}");
}

fn animate_station_build(world: &mut World) {
    let Some(mut preview) = world
        .get_resource_mut::<StationBuildState>()
        .and_then(|mut state| state.0.take())
    else {
        return;
    };
    if world.get_entity(preview.builder).is_err() || world.get_entity(preview.source).is_err() {
        if let StationStage::Building(rig) = preview.stage {
            rig.despawn(world);
        }
        return;
    }

    let delta = world.resource::<Time>().delta_secs();
    let mut ready = None;
    let mut failure = None;
    let done = match &mut preview.stage {
        StationStage::Loading {
            meshes,
            settled,
            waited,
        } => {
            *waited += delta;
            if load_failed(world, preview.source) || *waited >= STATION_LOAD_TIMEOUT_SECONDS {
                failure = Some("Wachstation konnte nicht geladen werden");
            } else {
                let found = loaded(world, preview.source);
                *settled = if found == Some(*meshes) {
                    *settled + 1
                } else {
                    0
                };
                *meshes = found.unwrap_or(0);
                if *settled >= SETTLED {
                    if *meshes == 0 {
                        failure = Some("Wachstation hat kein baubares Modell");
                    } else {
                        ready = build_with_seconds(
                            world,
                            preview.source,
                            &preview.site,
                            &[],
                            STATION_PREVIEW_SECONDS,
                        );
                        if ready.is_none() {
                            failure = Some("Wachstation hat kein baubares Modell");
                        }
                    }
                }
            }
            false
        }
        StationStage::Building(rig) => {
            preview.elapsed += delta;
            let done = preview.elapsed >= STATION_PREVIEW_SECONDS;
            if !done {
                rig.show(world, preview.elapsed);
            }
            done
        }
    };

    if let Some(message) = failure {
        fail_station_build(world, preview, message);
        return;
    }
    if let Some(rig) = ready {
        world
            .entity_mut(rig.holder)
            .insert(ChildOf(preview.builder));
        rig.show(world, 0.0);
        preview.stage = StationStage::Building(rig);
    }

    if done {
        finish_station_build(world, preview);
    } else {
        world.get_resource_or_init::<StationBuildState>().0 = Some(preview);
    }
}

impl StationBuildState {
    /// Opening of one of the builder's real hatches. Other drone bays keep
    /// their ordinary viewer behaviour; these hatches belong to the build rig.
    pub(crate) fn cover_open(&self, builder: Entity, at: Vec3) -> Option<f32> {
        let preview = self.0.as_ref()?;
        if preview.builder != builder {
            return None;
        }
        let dock = preview.site.dock()?;
        if !dock.hatches.iter().any(|hatch| hatch.at.distance(at) < 0.5) {
            return None;
        }
        let open = match &preview.stage {
            StationStage::Loading { .. } => 0.0,
            StationStage::Building(rig) => rig.crew.open(preview.elapsed),
        };
        Some(open * open * (3.0 - 2.0 * open))
    }
}

/// Source entity, combined target and distance for the builder/product scene.
/// Finishing the animation keeps the same source, so it does not reset zoom.
pub(crate) fn station_camera(world: &mut World, builder: Entity) -> Option<(Entity, Vec3, f32)> {
    let active = world.get_resource::<StationBuildState>().and_then(|state| {
        state
            .0
            .as_ref()
            .filter(|preview| preview.builder == builder)
            .map(|preview| (preview.source, preview.site))
    });
    let (source, site) = match active {
        Some(active) => active,
        None => {
            let mut query = world.query::<(Entity, &ChildOf, &StationProduct)>();
            query
                .iter(world)
                .find(|(_, child, _)| child.parent() == builder)
                .map(|(entity, _, product)| (entity, product.site))?
        }
    };
    let BuildProduct::Station(kind) = site.product else {
        return None;
    };
    let (target, distance) = scene_camera(site, kind);
    Some((source, target, distance))
}

fn scene_camera(site: BuildSite, product: DockKind) -> (Vec3, f32) {
    fn include(low: &mut Vec3, high: &mut Vec3, kind: DockKind, origin: Vec3, yaw: f32) {
        let rotation = Quat::from_rotation_y(yaw);
        for bounds in kind.spec().hull {
            for corner in 0..8 {
                let point = Vec3::new(
                    if corner & 1 == 0 {
                        bounds.min.x
                    } else {
                        bounds.max.x
                    },
                    if corner & 2 == 0 {
                        bounds.min.y
                    } else {
                        bounds.max.y
                    },
                    if corner & 4 == 0 {
                        bounds.min.z
                    } else {
                        bounds.max.z
                    },
                );
                let point = origin + rotation * point;
                *low = low.min(point);
                *high = high.max(point);
            }
        }
    }

    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    include(
        &mut low,
        &mut high,
        site.builder,
        site.builder_position,
        site.yaw,
    );
    include(&mut low, &mut high, product, site.position, site.yaw);
    let size = high - low;
    let target = (low + high) * 0.5;
    let distance = (size.x.max(size.z) * 1.15 + size.y).max(64.0);
    (target, distance)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::build_view::{SiteDrone, SitePiece};

    fn test_mesh(world: &mut World) -> (Handle<Mesh>, Handle<StandardMaterial>) {
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        // A large body and two small ones, all in one mesh like a GLB.
        let mut mesh = Mesh::from(Cuboid::new(20.0, 4.0, 40.0));
        for x in [-10.5, 10.5] {
            let small = Mesh::from(Cuboid::from_length(2.0)).translated_by(Vec3::new(x, 0.0, 0.0));
            mesh.merge(&small).unwrap();
        }
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        (mesh, material)
    }

    fn model(world: &mut World) -> Entity {
        world.init_resource::<Time>();
        world.init_resource::<BuildState>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        let (mesh, material) = test_mesh(world);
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

    fn station_world() -> (World, Entity) {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<BuildState>();
        world.init_resource::<StationBuildState>();
        world.init_resource::<crate::model_viewer::ModelViewerState>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        let builder = world
            .spawn((Transform::default(), Visibility::Visible))
            .id();
        (world, builder)
    }

    fn station_source(world: &mut World) -> Entity {
        world
            .query_filtered::<Entity, With<StationProduct>>()
            .iter(world)
            .next()
            .unwrap()
    }

    fn inject_station_mesh(world: &mut World, source: Entity) {
        let (mesh, material) = test_mesh(world);
        world.entity_mut(source).with_child((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Inherited,
        ));
    }

    fn settle_station(world: &mut World) {
        let animate = world.register_system(animate_build);
        // The first non-empty mesh count resets the settled counter.
        for _ in 0..=SETTLED {
            world.run_system(animate).unwrap();
        }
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
        toggle_build(&mut world, root, true);
        assert!(is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Hidden));
        assert!(count::<SitePiece>(&mut world) > 6);
        assert_eq!(count::<SiteDrone>(&mut world), 5);

        run(&mut world, 6.0);
        assert!(is_building(&world, root));
        run(&mut world, 10.0);
        assert!(!is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Visible));
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
    }

    #[test]
    fn building_can_be_stopped_and_ends_with_its_model() {
        let mut world = World::new();
        let root = model(&mut world);
        toggle_build(&mut world, root, true);
        toggle_build(&mut world, root, true);
        assert!(!is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Visible));
        assert_eq!(count::<SitePiece>(&mut world), 0);

        toggle_build(&mut world, root, true);
        world.despawn(root);
        run(&mut world, 0.1);
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
    }

    #[test]
    fn polier_builds_guard_with_its_own_drones_and_keeps_the_station() {
        let (mut world, builder) = station_world();
        toggle_polier_build(&mut world, builder, DockKind::Guard);
        assert!(is_building(&world, builder));
        assert_eq!(world.get::<Visibility>(builder), Some(&Visibility::Visible));

        let source = station_source(&mut world);
        let site = world.get::<StationProduct>(source).unwrap().site;
        assert_eq!(site.product, BuildProduct::Station(DockKind::Guard));
        assert!(site.position.z < -100.0);
        inject_station_mesh(&mut world, source);
        settle_station(&mut world);

        assert!(is_building(&world, builder));
        assert_eq!(count::<SiteDrone>(&mut world), 5);
        assert_eq!(world.get::<Visibility>(source), Some(&Visibility::Hidden));
        let state = world.resource::<StationBuildState>();
        let preview = state.0.as_ref().unwrap();
        let StationStage::Building(rig) = &preview.stage else {
            panic!("station did not leave the loading stage");
        };
        assert_eq!(
            rig.crew.routes.iter().filter(|route| route.heavy).count(),
            2
        );
        assert_eq!(
            rig.crew.routes.iter().filter(|route| !route.heavy).count(),
            3
        );
        let dock = site.dock().unwrap();
        for hatch in dock.hatches {
            assert!(state.cover_open(builder, hatch.at).is_some());
        }
        let ordinary = crate::ship_layouts::layout("ship.concept.39.polier")
            .unwrap()
            .drones
            .iter()
            .find(|hatch| {
                dock.hatches
                    .iter()
                    .all(|build| build.at.distance(hatch.at) >= 0.5)
            })
            .unwrap();
        assert!(state.cover_open(builder, ordinary.at).is_none());
        let (_, target, distance) = station_camera(&mut world, builder).unwrap();
        assert!(target.z < 0.0);
        assert!(distance > 64.0);

        // Leave one extra frame for floating-point accumulation at 20 Hz.
        run(&mut world, STATION_PREVIEW_SECONDS + 0.1);
        assert!(!is_building(&world, builder));
        assert_eq!(world.get::<Visibility>(builder), Some(&Visibility::Visible));
        assert_eq!(
            world.get::<Visibility>(source),
            Some(&Visibility::Inherited)
        );
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
        assert!(station_camera(&mut world, builder).is_some());

        // A new demo replaces the finished station instead of stacking copies.
        toggle_polier_build(&mut world, builder, DockKind::Guard);
        let replacement = station_source(&mut world);
        assert_ne!(replacement, source);
        assert!(world.get_entity(source).is_err());
        assert_eq!(count::<StationProduct>(&mut world), 1);
    }

    #[test]
    fn an_empty_station_source_reports_an_error_and_cleans_up() {
        let (mut world, builder) = station_world();
        toggle_polier_build(&mut world, builder, DockKind::Guard);
        let source = station_source(&mut world);

        run(&mut world, 0.2);

        assert!(!is_building(&world, builder));
        assert!(world.get_entity(source).is_err());
        assert_eq!(count::<StationProduct>(&mut world), 0);
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
        assert_eq!(
            world
                .resource::<crate::model_viewer::ModelViewerState>()
                .last_error(),
            Some("Wachstation hat kein baubares Modell")
        );

        // A new attempt clears the old error instead of sticking to it.
        toggle_polier_build(&mut world, builder, DockKind::Guard);
        assert_eq!(
            world
                .resource::<crate::model_viewer::ModelViewerState>()
                .last_error(),
            None
        );
    }

    #[test]
    fn a_station_load_timeout_reports_an_error() {
        let (mut world, builder) = station_world();
        toggle_polier_build(&mut world, builder, DockKind::Guard);
        let source = station_source(&mut world);
        world
            .entity_mut(source)
            .insert(crate::fleet_assets::FleetShipModelRequest {
                asset_id: "ship.concept.39.polier",
                use_lods: false,
            });
        {
            let mut state = world.resource_mut::<StationBuildState>();
            let preview = state.0.as_mut().unwrap();
            let StationStage::Loading { waited, .. } = &mut preview.stage else {
                panic!("station did not start in the loading stage");
            };
            *waited = STATION_LOAD_TIMEOUT_SECONDS;
        }

        run(&mut world, 0.1);

        assert!(!is_building(&world, builder));
        assert!(world.get_entity(source).is_err());
        assert_eq!(count::<StationProduct>(&mut world), 0);
        assert_eq!(
            world
                .resource::<crate::model_viewer::ModelViewerState>()
                .last_error(),
            Some("Wachstation konnte nicht geladen werden")
        );
    }

    #[test]
    fn station_preview_is_removed_with_its_builder() {
        let (mut world, builder) = station_world();
        toggle_polier_build(&mut world, builder, DockKind::Guard);
        let source = station_source(&mut world);
        inject_station_mesh(&mut world, source);
        settle_station(&mut world);
        assert_eq!(count::<SiteDrone>(&mut world), 5);

        world.despawn(builder);
        run(&mut world, 0.1);
        assert!(world.resource::<StationBuildState>().0.is_none());
        assert_eq!(count::<StationProduct>(&mut world), 0);
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
    }
}
