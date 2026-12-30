//! Täuschkörper (docs/universal-loadouts.md): heiße, glühende Kugeln, die aus
//! den fest eingebauten Werfern auffächern, bremsen und nach wenigen Sekunden
//! verglühen.  Nur Darstellung im Modellviewer; Bestand, Verbrauch und
//! Fertigung gibt es in der Simulation noch nicht.

use bevy::prelude::*;

use crate::ship_layouts::{ShipLayout, layout};

/// Decoys one launcher ejects per salvo.
const PER_LAUNCHER: usize = 4;
/// Upper bound of the decoys alive at once, for weak devices.
const MAX_LIVE: usize = 48;
const LIFETIME: f32 = 3.2;
/// Share of the speed lost per second.
const DRAG: f32 = 1.3;

#[derive(Component)]
pub(crate) struct Decoy {
    velocity: Vec3,
    age: f32,
    lifetime: f32,
    radius: f32,
}

/// One sphere and three glow colours, shared by every decoy.
#[derive(Resource, Clone)]
pub(crate) struct DecoyAssets {
    mesh: Handle<Mesh>,
    glow: [Handle<StandardMaterial>; 3],
}

/// Colour stage at `age` of `lifetime`: white hot, orange, dull red.
fn stage(age: f32, lifetime: f32) -> usize {
    ((age / lifetime * 3.0) as usize).min(2)
}

/// The shared assets; `None` without a renderer, as in headless tests.
fn assets(world: &mut World) -> Option<DecoyAssets> {
    if let Some(assets) = world.get_resource::<DecoyAssets>() {
        return Some(assets.clone());
    }
    let mesh = world
        .get_resource_mut::<Assets<Mesh>>()?
        .add(Sphere::new(1.0).mesh().ico(1).ok()?);
    let mut materials = world.get_resource_mut::<Assets<StandardMaterial>>()?;
    // Unlit and at most 1: brighter values would wash out to white.
    let glow = [(1.0, 0.72, 0.18), (1.0, 0.28, 0.02), (0.55, 0.04, 0.01)].map(|(r, g, b)| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgb(r, g, b),
            unlit: true,
            ..default()
        })
    });
    let assets = DecoyAssets { mesh, glow };
    world.insert_resource(assets.clone());
    Some(assets)
}

/// Start velocity of decoy `index` of a launcher ejecting along `out`: away
/// from the hull, drifting aft and fanned out.  Deterministic.
fn velocity(out: Vec3, index: usize, speed: f32) -> Vec3 {
    let spread = index as f32 / (PER_LAUNCHER - 1) as f32 * 2.0 - 1.0;
    // Fan along the hull, alternating above and below the launcher's level.
    let along = if out.z == 0.0 { Vec3::Z } else { Vec3::X };
    let across = out.cross(along).normalize();
    let lift = if index % 2 == 0 { 0.35 } else { -0.15 };
    let lift = if across.y < 0.0 { -lift } else { lift };
    let direction = out + along * (0.7 * spread) + across * lift + Vec3::Z * 0.4;
    direction.normalize() * speed * (1.0 - 0.12 * (index % 3) as f32)
}

/// Eject one salvo from every launcher of `ship`, which shows `asset_id`.
pub(crate) fn launch(world: &mut World, ship: Entity, asset_id: &str) {
    let Some(&ShipLayout {
        min, max, decoys, ..
    }) = layout(asset_id)
    else {
        return;
    };
    let live = world.query::<&Decoy>().iter(world).count();
    if live + decoys.len() * PER_LAUNCHER > MAX_LIVE {
        return;
    }
    let length = max.z - min.z;
    let speed = 7.0 + length * 0.22;
    let radius = (length * 0.012).clamp(0.4, 2.8);
    let assets = assets(world);
    for launcher in decoys {
        for index in 0..PER_LAUNCHER {
            let mut decoy = world.spawn((
                ChildOf(ship),
                Decoy {
                    velocity: velocity(launcher.out, index, speed),
                    age: 0.0,
                    lifetime: LIFETIME - 0.2 * index as f32,
                    radius,
                },
                Transform::from_translation(launcher.mouth).with_scale(Vec3::splat(radius)),
                Visibility::Inherited,
            ));
            if let Some(assets) = &assets {
                decoy.insert((
                    Mesh3d(assets.mesh.clone()),
                    MeshMaterial3d(assets.glow[0].clone()),
                ));
            }
        }
    }
}

/// Remove every decoy, before something rebuilds the shown model.
pub(crate) fn clear(world: &mut World) {
    let live: Vec<_> = world
        .query_filtered::<Entity, With<Decoy>>()
        .iter(world)
        .collect();
    for decoy in live {
        world.despawn(decoy);
    }
}

pub(crate) fn animate_decoys(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<DecoyAssets>>,
    mut decoys: Query<(
        Entity,
        &mut Decoy,
        &mut Transform,
        Option<&mut MeshMaterial3d<StandardMaterial>>,
    )>,
) {
    let step = time.delta_secs();
    for (entity, mut decoy, mut transform, material) in &mut decoys {
        decoy.age += step;
        if decoy.age >= decoy.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += decoy.velocity * step;
        decoy.velocity *= (-DRAG * step).exp();
        // Burning down: shrinking and flickering a little.
        let left = 1.0 - decoy.age / decoy.lifetime;
        let flicker = 1.0 + 0.12 * (decoy.age * 37.0 + decoy.velocity.x).sin();
        transform.scale = Vec3::splat(decoy.radius * (0.25 + 0.75 * left.sqrt()) * flicker);
        if let (Some(assets), Some(mut material)) = (&assets, material) {
            let glow = &assets.glow[stage(decoy.age, decoy.lifetime)];
            if material.0 != *glow {
                material.0 = glow.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship_layouts::SHIP_LAYOUTS;
    use std::time::Duration;

    #[test]
    fn every_ship_has_launchers_that_eject_away_from_the_hull() {
        for ship in SHIP_LAYOUTS {
            assert!(ship.decoys.len() >= 2, "{}", ship.asset_id);
            assert!(ship.decoys.len() * PER_LAUNCHER <= MAX_LIVE);
            for launcher in ship.decoys {
                assert_eq!(launcher.out.length_squared(), 1.0);
                // Mouths sit on the hull, mirrored left and right.
                assert!(launcher.mouth.cmpge(ship.min - Vec3::splat(0.1)).all());
                assert!(launcher.mouth.cmple(ship.max + Vec3::splat(0.1)).all());
                for index in 0..PER_LAUNCHER {
                    let velocity = velocity(launcher.out, index, 10.0);
                    assert!(velocity.dot(launcher.out) > 3.0, "{}", ship.asset_id);
                }
            }
        }
    }

    #[test]
    fn a_salvo_fans_out_slows_down_and_burns_out() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let ship = world.spawn(Transform::default()).id();
        let asset_id = "ship.concept.05.pfeil";
        let animate = world.register_system(animate_decoys);
        launch(&mut world, ship, asset_id);
        let count = layout(asset_id).unwrap().decoys.len() * PER_LAUNCHER;
        assert_eq!(world.query::<&Decoy>().iter(&world).count(), count);

        let run = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system(animate).unwrap();
            world
                .query::<(&Decoy, &Transform)>()
                .iter(world)
                .map(|(decoy, transform)| (transform.translation, decoy.velocity.length()))
                .collect::<Vec<_>>()
        };
        let early = run(&mut world, 0.1);
        let later = run(&mut world, 1.0);
        assert!(later.iter().zip(&early).all(|(a, b)| a.1 < b.1), "braking");
        for (index, (position, _)) in later.iter().enumerate() {
            assert!(
                later[index + 1..].iter().all(|other| other.0 != *position),
                "decoys on top of each other"
            );
        }
        assert!(run(&mut world, LIFETIME).is_empty(), "burnt out");

        // Salvos stop at the limit and can be cleared at once.
        for _ in 0..20 {
            launch(&mut world, ship, asset_id);
        }
        let live = world.query::<&Decoy>().iter(&world).count();
        assert!(live <= MAX_LIVE && live >= count);
        clear(&mut world);
        assert_eq!(world.query::<&Decoy>().iter(&world).count(), 0);
    }
}
