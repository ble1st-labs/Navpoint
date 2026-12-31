//! Renders discrete visible Point-A-to-Point-B laser and turret shot beams
//! with glowing impact flashes, driven strictly by simulation `CombatEvent::WeaponFired`
//! events (never creating firing logic in presentation).

use bevy::prelude::*;
use navpoint_simulation::{
    Delivery, Installation, PendingShot, Position, WeaponDefinition, WeaponEffect, WeaponSource,
    installation_frame,
};

/// Visible duration in seconds for one discrete pulse shot (followed by the
/// weapon's simulation recharge/cooldown gap).
pub(crate) const COMBAT_BEAM_PULSE_SECONDS: f32 = 0.28;

/// Queue populated when `logging::drain_m2_events` observes `WeaponFired`;
/// the point is where a shot that misses leads instead of its target.
#[derive(Resource, Default)]
pub(crate) struct PendingWeaponBeams {
    pub(crate) shots: Vec<(PendingShot, Option<Vec3>)>,
}

impl PendingWeaponBeams {
    /// The newest shot of this mount goes past, to `end`.
    pub(crate) fn miss(&mut self, owner: Entity, hardpoint_index: usize, end: Vec3) {
        if let Some((_, past)) = self
            .shots
            .iter_mut()
            .rev()
            .find(|(shot, _)| shot.owner == owner && shot.hardpoint_index == hardpoint_index)
        {
            *past = Some(end);
        }
    }
}

struct ActiveCombatBeam {
    start: Vec3,
    end: Vec3,
    turret: bool,
    /// A miss flashes nowhere.
    impact: bool,
    remaining_seconds: f32,
}

#[derive(Resource, Default)]
pub(crate) struct ActiveCombatBeams {
    items: Vec<ActiveCombatBeam>,
}

#[derive(Resource)]
struct CombatBeamAssets {
    cylinder_mesh: Handle<Mesh>,
    impact_mesh: Handle<Mesh>,
    fixed_material: Handle<StandardMaterial>,
    turret_material: Handle<StandardMaterial>,
    impact_fixed_material: Handle<StandardMaterial>,
    impact_turret_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct CombatBeamVisual;

#[derive(Component)]
pub(crate) struct CombatImpactVisual;

fn ensure_assets(world: &mut World) -> &CombatBeamAssets {
    if world.get_resource::<CombatBeamAssets>().is_none() {
        let (cylinder_mesh, impact_mesh) = {
            let mut meshes = world.resource_mut::<Assets<Mesh>>();
            (
                meshes.add(Cylinder::new(0.32, 1.0)),
                meshes.add(Sphere::new(1.5)),
            )
        };
        let (fixed_material, turret_material, impact_fixed_material, impact_turret_material) = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            (
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.25, 0.92, 1.0),
                    emissive: LinearRgba::new(0.9, 4.4, 6.5, 1.0),
                    unlit: true,
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.35, 1.0, 0.55),
                    emissive: LinearRgba::new(1.0, 6.0, 2.0, 1.0),
                    unlit: true,
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.65, 0.98, 1.0),
                    emissive: LinearRgba::new(2.0, 6.0, 8.0, 1.0),
                    unlit: true,
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.7, 1.0, 0.72),
                    emissive: LinearRgba::new(2.2, 8.0, 3.0, 1.0),
                    unlit: true,
                    ..default()
                }),
            )
        };
        world.insert_resource(CombatBeamAssets {
            cylinder_mesh,
            impact_mesh,
            fixed_material,
            turret_material,
            impact_fixed_material,
            impact_turret_material,
        });
    }
    world.resource::<CombatBeamAssets>()
}

fn beam_transform(start: Vec3, end: Vec3, remaining_seconds: f32) -> Transform {
    let delta = end - start;
    let length = delta.length().max(0.001);
    let midpoint = (start + end) * 0.5;
    let direction = delta / length;
    let rotation = Quat::from_rotation_arc(Vec3::Y, direction);
    let intensity = (remaining_seconds / COMBAT_BEAM_PULSE_SECONDS).clamp(0.1, 1.0);
    let thickness = 0.4 + 1.1 * intensity;
    Transform::from_translation(midpoint)
        .with_rotation(rotation)
        .with_scale(Vec3::new(thickness, length, thickness))
}

/// Only weapons which hit at once draw a pulse; projectiles fly and sustained
/// beams are drawn while they run.
pub(crate) fn draws_pulse(weapon: &WeaponDefinition) -> bool {
    weapon.delivery == Delivery::Instant
        && !matches!(weapon.effect, Some(WeaponEffect::SustainedBeam { .. }))
}

/// A station shot is solved from the turret's pivot and drawn from the ends
/// of its barrels, a ship shot from the muzzles of its weapon model.
fn muzzle_tip(world: &mut World, shot: &PendingShot) -> Vec3 {
    if shot.source == WeaponSource::Ship
        && let Some(muzzle) =
            crate::ordnance::muzzle_position(world, shot.owner, shot.hardpoint_index)
    {
        return muzzle;
    }
    if shot.source == WeaponSource::Station
        && let Some(muzzle) =
            crate::station_turrets::muzzle_position(world, shot.owner, shot.hardpoint_index)
    {
        return muzzle;
    }
    let mount = (shot.source == WeaponSource::Station)
        .then(|| world.get::<Installation>(shot.owner))
        .flatten()
        .and_then(|station| station.kind.spec().turrets.get(shot.hardpoint_index));
    mount.map_or(shot.muzzle_position, |mount| {
        let reach = crate::station_turrets::barrel_reach(mount.size);
        shot.muzzle_position + shot.direction * reach
    })
}

/// Consume newly fired shots, advance fade timers, and sync pooled 3D laser
/// pulse cylinders and impact flashes.
pub(crate) fn sync_combat_beams(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .map_or(1.0 / 60.0, |time| time.delta_secs());
    world.init_resource::<PendingWeaponBeams>();
    world.init_resource::<ActiveCombatBeams>();

    let new_shots = std::mem::take(&mut world.resource_mut::<PendingWeaponBeams>().shots);
    let mut new_beams = Vec::with_capacity(new_shots.len());
    for (shot, past) in new_shots {
        // A station is hit on its hull, along the barrel if it points there.
        let end = past
            .or_else(|| {
                installation_frame(world, shot.target)
                    .map(|station| station.hit_point(shot.muzzle_position, Some(shot.direction)))
            })
            .or_else(|| world.get::<Position>(shot.target).map(|p| p.0))
            .unwrap_or_else(|| shot.muzzle_position + shot.direction.normalize_or_zero() * 250.0);
        new_beams.push(ActiveCombatBeam {
            start: muzzle_tip(world, &shot),
            end,
            turret: shot.weapon.rotating,
            impact: past.is_none(),
            remaining_seconds: COMBAT_BEAM_PULSE_SECONDS,
        });
    }

    let active_data = {
        let mut active = world.resource_mut::<ActiveCombatBeams>();
        for beam in &mut active.items {
            beam.remaining_seconds -= dt;
        }
        active.items.retain(|beam| beam.remaining_seconds > 0.0);
        active.items.extend(new_beams);
        active
            .items
            .iter()
            .map(|b| (b.start, b.end, b.turret, b.impact, b.remaining_seconds))
            .collect::<Vec<_>>()
    };

    let beam_entities = {
        let mut query = world.query_filtered::<Entity, With<CombatBeamVisual>>();
        query.iter(world).collect::<Vec<_>>()
    };
    let impact_entities = {
        let mut query = world.query_filtered::<Entity, With<CombatImpactVisual>>();
        query.iter(world).collect::<Vec<_>>()
    };

    if active_data.is_empty() && beam_entities.is_empty() && impact_entities.is_empty() {
        return;
    }

    let (cylinder_mesh, impact_mesh, fixed_mat, turret_mat, imp_fixed_mat, imp_turret_mat) = {
        let assets = ensure_assets(world);
        (
            assets.cylinder_mesh.clone(),
            assets.impact_mesh.clone(),
            assets.fixed_material.clone(),
            assets.turret_material.clone(),
            assets.impact_fixed_material.clone(),
            assets.impact_turret_material.clone(),
        )
    };

    let mut flashes = 0;
    for (index, &(start, end, is_turret, impact, remaining)) in active_data.iter().enumerate() {
        let tf = beam_transform(start, end, remaining);
        let mat = if is_turret {
            turret_mat.clone()
        } else {
            fixed_mat.clone()
        };
        if let Some(&entity) = beam_entities.get(index) {
            world
                .entity_mut(entity)
                .insert((tf, MeshMaterial3d(mat), Visibility::Visible));
        } else {
            world.spawn((
                Mesh3d(cylinder_mesh.clone()),
                MeshMaterial3d(mat),
                tf,
                Visibility::Visible,
                CombatBeamVisual,
            ));
        }

        if !impact {
            continue;
        }
        let imp_scale = 0.5 + 1.0 * (remaining / COMBAT_BEAM_PULSE_SECONDS).clamp(0.1, 1.0);
        let imp_tf = Transform::from_translation(end).with_scale(Vec3::splat(imp_scale));
        let imp_mat = if is_turret {
            imp_turret_mat.clone()
        } else {
            imp_fixed_mat.clone()
        };
        let slot = flashes;
        flashes += 1;
        if let Some(&entity) = impact_entities.get(slot) {
            world
                .entity_mut(entity)
                .insert((imp_tf, MeshMaterial3d(imp_mat), Visibility::Visible));
        } else {
            world.spawn((
                Mesh3d(impact_mesh.clone()),
                MeshMaterial3d(imp_mat),
                imp_tf,
                Visibility::Visible,
                CombatImpactVisual,
            ));
        }
    }

    for &entity in beam_entities.iter().skip(active_data.len()) {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
    for &entity in impact_entities.iter().skip(flashes) {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use navpoint_simulation::{
        CombatEvents, CommandResults, HitRandom, TestSector, WeaponSource, resolve_volley,
        spawn_test_sector, weapon_by_id,
    };

    use super::*;

    #[test]
    fn a_missing_shot_is_drawn_past_its_target_without_a_flash() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<crate::actions::CommandFeedback>();
        world.init_resource::<PendingWeaponBeams>();
        spawn_test_sector(&mut world);
        world.init_resource::<CommandResults>();
        let sector = world.resource::<TestSector>().clone();
        let (player, npc) = (sector.player, sector.npcs[0]);
        // A state whose next draw misses.
        let random = (0..)
            .map(|state| HitRandom { state })
            .find(|random| {
                let mut probe = *random;
                probe.draw() >= 0.75
            })
            .unwrap();
        world.insert_resource(random);
        world.resource_mut::<CombatEvents>().clear();
        let weapon = weapon_by_id("weapon.heavy_laser.base.l").unwrap();
        let muzzle = world.get::<Position>(player).unwrap().0;
        resolve_volley(
            &mut world,
            &[PendingShot {
                source: WeaponSource::Ship,
                owner: player,
                hardpoint_index: 0,
                target: npc,
                weapon_id: weapon.id,
                weapon,
                damage: weapon.damage,
                muzzle_position: muzzle,
                direction: Vec3::NEG_Z,
            }],
        );
        world
            .run_system_once(crate::logging::drain_m2_events)
            .unwrap();
        sync_combat_beams(&mut world);

        let target = world.get::<Position>(npc).unwrap().0;
        let beams = &world.resource::<ActiveCombatBeams>().items;
        let [beam] = &beams[..] else {
            panic!("one beam");
        };
        let line = (beam.end - beam.start).normalize();
        assert!((target - beam.start).cross(line).length() > 5.0);
        assert!(beam.end.distance(beam.start) > target.distance(beam.start));
        assert!(!beam.impact);
        assert_eq!(world.query::<&CombatImpactVisual>().iter(&world).count(), 0);
    }
}
