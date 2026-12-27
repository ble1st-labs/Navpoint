//! Renders active simulation-owned Point-A-to-Point-B mining laser beams and
//! their surface impact glow on the target asteroid.

use bevy::prelude::*;
use navpoint_simulation::{MINING_BEAM_PULSE_SECONDS, MiningBeams};

#[derive(Resource)]
pub(crate) struct MiningBeamAssets {
    cylinder_mesh: Handle<Mesh>,
    impact_mesh: Handle<Mesh>,
    beam_material: Handle<StandardMaterial>,
    impact_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct MiningBeamVisual;

#[derive(Component)]
pub(crate) struct MiningImpactVisual;

fn ensure_assets(
    world: &mut World,
) -> (
    Handle<Mesh>,
    Handle<Mesh>,
    Handle<StandardMaterial>,
    Handle<StandardMaterial>,
) {
    if let Some(assets) = world.get_resource::<MiningBeamAssets>() {
        return (
            assets.cylinder_mesh.clone(),
            assets.impact_mesh.clone(),
            assets.beam_material.clone(),
            assets.impact_material.clone(),
        );
    }
    let (cylinder_mesh, impact_mesh) = {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        (
            meshes.add(Cylinder::new(0.45, 1.0)),
            meshes.add(Sphere::new(1.8)),
        )
    };
    let (beam_material, impact_material) = {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        (
            materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.72, 0.18),
                emissive: LinearRgba::new(4.5, 2.2, 0.35, 1.0),
                unlit: true,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.9, 0.45),
                emissive: LinearRgba::new(6.0, 3.8, 0.8, 1.0),
                unlit: true,
                ..default()
            }),
        )
    };
    world.insert_resource(MiningBeamAssets {
        cylinder_mesh: cylinder_mesh.clone(),
        impact_mesh: impact_mesh.clone(),
        beam_material: beam_material.clone(),
        impact_material: impact_material.clone(),
    });
    (cylinder_mesh, impact_mesh, beam_material, impact_material)
}

/// Transform for a unit-height Y-axis cylinder spanning exact Point A (`start`)
/// to Point B (`end`), tapering smoothly as the discrete pulse ends.
fn beam_transform(start: Vec3, end: Vec3, remaining_seconds: f32) -> Transform {
    let delta = end - start;
    let length = delta.length().max(0.001);
    let midpoint = (start + end) * 0.5;
    let direction = delta / length;
    let rotation = Quat::from_rotation_arc(Vec3::Y, direction);
    let intensity = (remaining_seconds / MINING_BEAM_PULSE_SECONDS).clamp(0.15, 1.0);
    let thickness = 0.45 + 0.9 * intensity;
    Transform::from_translation(midpoint)
        .with_rotation(rotation)
        .with_scale(Vec3::new(thickness, length, thickness))
}

/// Synchronize pooled 3D mining beam and surface impact visuals with every
/// active [`MiningBeams`] component produced by the simulation.
pub(crate) fn sync_mining_beams(world: &mut World) {
    let segments = {
        let mut query = world.query::<&MiningBeams>();
        let mut out = Vec::new();
        for active in query.iter(world) {
            for beam in &active.beams {
                out.push((beam.start, beam.end, beam.remaining_seconds));
            }
        }
        out
    };

    let beam_entities = {
        let mut query = world.query_filtered::<Entity, With<MiningBeamVisual>>();
        query.iter(world).collect::<Vec<_>>()
    };
    let impact_entities = {
        let mut query = world.query_filtered::<Entity, With<MiningImpactVisual>>();
        query.iter(world).collect::<Vec<_>>()
    };

    if segments.is_empty() && beam_entities.is_empty() && impact_entities.is_empty() {
        return;
    }

    let (cylinder_mesh, impact_mesh, beam_material, impact_material) = ensure_assets(world);

    // Update or spawn beams.
    for (index, &(start, end, remaining)) in segments.iter().enumerate() {
        let transform = beam_transform(start, end, remaining);
        if let Some(&entity) = beam_entities.get(index) {
            world
                .entity_mut(entity)
                .insert((transform, Visibility::Visible));
        } else {
            world.spawn((
                Mesh3d(cylinder_mesh.clone()),
                MeshMaterial3d(beam_material.clone()),
                transform,
                Visibility::Visible,
                MiningBeamVisual,
            ));
        }

        let impact_scale = 0.6 + 0.8 * (remaining / MINING_BEAM_PULSE_SECONDS).clamp(0.15, 1.0);
        let impact_tf = Transform::from_translation(end).with_scale(Vec3::splat(impact_scale));
        if let Some(&entity) = impact_entities.get(index) {
            world
                .entity_mut(entity)
                .insert((impact_tf, Visibility::Visible));
        } else {
            world.spawn((
                Mesh3d(impact_mesh.clone()),
                MeshMaterial3d(impact_material.clone()),
                impact_tf,
                Visibility::Visible,
                MiningImpactVisual,
            ));
        }
    }

    // Hide any unused pooled visuals when beams turn off (e.g. miner jumping to sell).
    for &entity in beam_entities.iter().skip(segments.len()) {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
    for &entity in impact_entities.iter().skip(segments.len()) {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
}
