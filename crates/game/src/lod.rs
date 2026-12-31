//! Detailstufen nach Kameraabstand für Modelle mit drei GLBs (`design.md` §7):
//! Stationen, Plattformen, Satelliten, Amboss, Schürfer, Container und
//! Rettungskapseln.
//!
//! Geladen wird nur, was gebraucht wird.  Die bisherige Stufe bleibt sichtbar,
//! bis die neue eingehängt ist, und wird dann entfernt.  Alles Bewegliche
//! (Tore, Klammern, Türme, Projektoren, Container) sind eigene Entitäten
//! außerhalb der GLBs und vom Wechsel des Rumpfs nicht betroffen.

use bevy::{
    asset::AssetServer, gltf::GltfAssetLabel, prelude::*, world_serialization::WorldInstanceReady,
};

use crate::screens::AppCamera;

/// Distances at which LOD1 and LOD2 start, in model radii.
const ENTER: [f32; 2] = [4.0, 8.0];
/// The finer level returns only this share below its threshold.
const HYSTERESIS: f32 = 0.1;
/// Small satellites keep their detail up to a sensible distance.
const MIN_RADIUS: f32 = 25.0;
/// Radius used for small containers and capsules.  Larger than the models, so
/// that the player's own stay at LOD0 in the default view.
pub(crate) const SMALL_PART_RADIUS: f32 = 45.0;
/// The same for large containers, whose carrier is filmed from further out.
pub(crate) const LARGE_PART_RADIUS: f32 = 90.0;

/// The three files of a model, named after its LOD0.
fn levels(lod0: &str) -> [String; 3] {
    [0, 1, 2].map(|level| lod0.replace(".lod0.", &format!(".lod{level}.")))
}

/// Give `entity` a model which follows the camera distance.  LOD0 is there at
/// once, also where [`update_lods`] does not run (model viewer).
pub(crate) fn attach_lods(
    commands: &mut Commands,
    server: &AssetServer,
    entity: Entity,
    lod0: &str,
    radius: f32,
) {
    let visual = spawn_level(commands, server, entity, lod0, Visibility::Inherited);
    commands
        .entity(entity)
        .insert(LodModel::showing(levels(lod0), radius, visual));
}

/// The level for a model of `radius` at `distance`, coming from `current`.
pub(crate) fn level(distance: f32, current: usize, radius: f32) -> usize {
    let radius = radius.max(MIN_RADIUS);
    ENTER
        .iter()
        .enumerate()
        .take_while(|&(index, factor)| {
            let keep = if current > index {
                1.0 - HYSTERESIS
            } else {
                1.0
            };
            distance >= factor * radius * keep
        })
        .count()
}

/// The children of this entity which show one of three models.
#[derive(Component)]
pub(crate) struct LodModel {
    paths: [String; 3],
    radius: f32,
    /// Level and child that are visible.
    shown: Option<(usize, Entity)>,
    /// Level and hidden child that are still loading.
    pending: Option<(usize, Entity)>,
}

impl LodModel {
    /// The first level is chosen and loaded by [`update_lods`].
    pub(crate) fn new(paths: [String; 3], radius: f32) -> Self {
        Self {
            paths,
            radius,
            shown: None,
            pending: None,
        }
    }

    /// Start from a child that already shows the loaded LOD0.
    pub(crate) fn showing(paths: [String; 3], radius: f32, lod0: Entity) -> Self {
        Self {
            shown: Some((0, lod0)),
            ..Self::new(paths, radius)
        }
    }
}

/// The scene of a level has been spawned.
#[derive(Component)]
pub(crate) struct LodReady;

fn mark_ready(ready: On<WorldInstanceReady>, mut commands: Commands) {
    commands.entity(ready.entity).try_insert(LodReady);
}

fn spawn_level(
    commands: &mut Commands,
    server: &AssetServer,
    parent: Entity,
    path: &str,
    visibility: Visibility,
) -> Entity {
    let scene = server.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()));
    commands
        .spawn((ChildOf(parent), WorldAssetRoot(scene), visibility))
        .observe(mark_ready)
        .id()
}

pub(crate) fn update_lods(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    cameras: Query<&Transform, With<AppCamera>>,
    mut models: Query<(Entity, &GlobalTransform, &mut LodModel)>,
    ready: Query<(), With<LodReady>>,
) {
    let (Some(server), Some(camera)) = (server, cameras.iter().next()) else {
        return;
    };
    for (entity, place, mut model) in &mut models {
        // A new model has no propagated position yet.
        if model.is_added() {
            continue;
        }
        let distance = camera.translation.distance(place.translation());
        let current = model.pending.or(model.shown).map_or(0, |(level, _)| level);
        let wanted = level(distance, current, model.radius);
        let Some((shown, visual)) = model.shown else {
            let path = &model.paths[wanted];
            let visual = spawn_level(&mut commands, &server, entity, path, Visibility::Inherited);
            model.shown = Some((wanted, visual));
            continue;
        };
        if let Some((pending, next)) = model.pending {
            if pending != wanted {
                commands.entity(next).try_despawn();
                model.pending = None;
            } else if ready.contains(next) {
                commands.entity(next).insert(Visibility::Inherited);
                commands.entity(visual).try_despawn();
                model.shown = model.pending.take();
                continue;
            }
        }
        if wanted != shown && model.pending.is_none() {
            let path = &model.paths[wanted];
            let next = spawn_level(&mut commands, &server, entity, path, Visibility::Hidden);
            model.pending = Some((wanted, next));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_start_at_distances_scaled_by_the_size() {
        for radius in [60.0, 340.0] {
            assert_eq!(level(3.9 * radius, 0, radius), 0);
            assert_eq!(level(4.0 * radius, 0, radius), 1);
            assert_eq!(level(7.9 * radius, 0, radius), 1);
            assert_eq!(level(8.0 * radius, 0, radius), 2);
            assert_eq!(level(0.0, 2, radius), 0);
        }
        // Tiny models use the minimum radius.
        assert_eq!(level(99.0, 0, 8.0), 0);
        assert_eq!(level(100.0, 0, 8.0), 1);
    }

    #[test]
    fn a_boundary_does_not_flicker() {
        let radius = 100.0;
        assert_eq!(level(399.0, 1, radius), 1);
        assert_eq!(level(361.0, 1, radius), 1);
        assert_eq!(level(359.0, 1, radius), 0);
        assert_eq!(level(799.0, 2, radius), 2);
        assert_eq!(level(721.0, 2, radius), 2);
        assert_eq!(level(719.0, 2, radius), 1);
    }

    #[test]
    fn small_parts_keep_their_detail_in_the_default_view() {
        // The sector camera sits about 161 u from the ship, 290 u from a Holk.
        assert_eq!(level(161.0, 0, SMALL_PART_RADIUS), 0);
        assert_eq!(level(180.0, 0, SMALL_PART_RADIUS), 1);
        assert_eq!(level(360.0, 0, SMALL_PART_RADIUS), 2);
        assert_eq!(level(290.0, 0, LARGE_PART_RADIUS), 0);
        assert_eq!(level(360.0, 0, LARGE_PART_RADIUS), 1);
        assert_eq!(level(720.0, 0, LARGE_PART_RADIUS), 2);
    }

    #[test]
    fn the_levels_are_named_after_lod0() {
        assert_eq!(
            levels("a/b.lod0.glb"),
            ["a/b.lod0.glb", "a/b.lod1.glb", "a/b.lod2.glb"].map(String::from)
        );
    }

    #[test]
    fn an_attached_model_shows_lod0_without_an_update() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<WorldAsset>();
        let server = app.world().resource::<AssetServer>().clone();
        let root = app.world_mut().spawn(Transform::default()).id();
        attach_lods(
            &mut app.world_mut().commands(),
            &server,
            root,
            "a.lod0.glb",
            SMALL_PART_RADIUS,
        );
        app.world_mut().flush();
        let model = app.world().get::<LodModel>(root).unwrap();
        let (0, visual) = model.shown.unwrap() else {
            panic!("{:?}", model.shown);
        };
        assert!(app.world().get::<WorldAssetRoot>(visual).is_some());
        assert_eq!(app.world().get::<ChildOf>(visual).unwrap().parent(), root);
    }

    #[test]
    fn the_old_level_stays_until_the_new_one_is_spawned() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<WorldAsset>()
            .add_systems(Update, update_lods);
        let camera = app
            .world_mut()
            .spawn((AppCamera, Transform::default()))
            .id();
        let root = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                LodModel::new(["a.glb", "b.glb", "c.glb"].map(String::from), 100.0),
            ))
            .id();
        let state = |app: &App| {
            let model = app.world().get::<LodModel>(root).unwrap();
            (model.shown, model.pending)
        };
        let visibility = |app: &App, entity| *app.world().get::<Visibility>(entity).unwrap();
        app.update();
        app.update();
        let (Some((0, near)), None) = state(&app) else {
            panic!("{:?}", state(&app));
        };

        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation = Vec3::X * 900.0;
        app.update();
        app.update();
        let (Some((0, shown)), Some((2, far))) = state(&app) else {
            panic!("{:?}", state(&app));
        };
        assert_eq!(shown, near);
        assert_eq!(visibility(&app, near), Visibility::Inherited);
        assert_eq!(visibility(&app, far), Visibility::Hidden);

        app.world_mut().entity_mut(far).insert(LodReady);
        app.update();
        assert_eq!(state(&app), (Some((2, far)), None));
        assert_eq!(visibility(&app, far), Visibility::Inherited);
        assert!(app.world().get_entity(near).is_err());
    }
}
