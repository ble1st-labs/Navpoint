//! Bauanimation im Modellviewer: das gezeigte Modell wird mit demselben
//! Bauplan und denselben Drohnen wie im Sektor (`build_view`) in wenigen
//! Sekunden aufgebaut.  Die Klappen stehen hier frei hinter dem Modell; eine
//! Bauregel gehört nicht dazu.

use bevy::prelude::*;

use crate::build_crew::{Crew, Hatch, Surroundings};
use crate::build_plan::Plan;
use crate::build_view::{Rig, collect, spawn_rig};

/// Models longer than this also get the large drones.
const LARGE_MODEL: f32 = 90.0;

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

/// Whether `model` is being built.
pub(crate) fn is_building(world: &World, model: Entity) -> bool {
    world
        .get_resource::<BuildState>()
        .is_some_and(|state| state.0.as_ref().is_some_and(|p| p.model == model))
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

/// End a running build and show the finished model again.
pub(crate) fn finish_build(world: &mut World) {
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

/// Hatches behind and below the stern.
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

pub(crate) fn animate_build(world: &mut World) {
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
        finish_build(world);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::build_view::{SiteDrone, SitePiece};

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
        for x in [-10.5, 10.5] {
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
}
