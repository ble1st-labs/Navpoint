//! Translucent 360-degree shield bubble visualization surrounding each ship,
//! driven strictly by simulation [`ShieldState`] and [`CombatEvent::ShieldDamaged`].

use navpoint_simulation::model_of;
use std::collections::HashMap;

use bevy::prelude::*;
use navpoint_simulation::{EscapePodEjected, ShieldState, ShipClassId, ShipState};

const HIT_FLASH_SECONDS: f32 = 0.45;
const COLLAPSE_FLASH_SECONDS: f32 = 0.55;

/// One observed shield hit forwarded from `logging::drain_m2_events`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShieldHitNotice {
    pub(crate) target: Entity,
    pub(crate) collapsed: bool,
}

/// Queue populated when `logging::drain_m2_events` observes `ShieldDamaged`.
#[derive(Resource, Default)]
pub(crate) struct PendingShieldHits {
    pub(crate) hits: Vec<ShieldHitNotice>,
}

#[derive(Resource)]
struct ShieldBubbleAssets {
    sphere_mesh: Handle<Mesh>,
}

/// Child entity rendering the translucent 360-degree shield ellipsoid around `owner`.
#[derive(Component)]
pub(crate) struct ShieldBubbleVisual {
    pub(crate) owner: Entity,
    material: Handle<StandardMaterial>,
    flash_remaining: f32,
    flash_duration: f32,
    collapse_flash: bool,
}

/// Ellipsoid half-extents enclosing the rendered hull of `class_id`.
/// The four older classes have fixed values, the others follow their model.
pub(crate) fn shield_bubble_radii(class_id: ShipClassId) -> Vec3 {
    match (model_of(class_id), class_id) {
        (Some(model), _) => Vec3::new(
            model.half_beam() * 1.1 + 3.0,
            model.max.y.max(-model.min.y) * 1.2 + 3.0,
            model.max.z.max(-model.min.z) * 1.08 + 4.0,
        ),
        (None, ShipClassId::Miner) => Vec3::new(26.0, 18.0, 62.0),
        (None, _) => Vec3::new(16.0, 8.2, 18.5),
    }
}

fn ensure_mesh(world: &mut World) -> Option<Handle<Mesh>> {
    if let Some(assets) = world.get_resource::<ShieldBubbleAssets>() {
        return Some(assets.sphere_mesh.clone());
    }
    let mesh = {
        let mut meshes = world.get_resource_mut::<Assets<Mesh>>()?;
        meshes.add(Sphere::new(1.0).mesh().uv(24, 16))
    };
    world.insert_resource(ShieldBubbleAssets {
        sphere_mesh: mesh.clone(),
    });
    Some(mesh)
}

fn bubble_color_and_emissive(
    fraction: f32,
    flash_ratio: f32,
    collapse_flash: bool,
) -> (Color, LinearRgba) {
    if collapse_flash && flash_ratio > 0.0 {
        let alpha = (0.48 * flash_ratio).clamp(0.0, 0.55);
        return (
            Color::srgba(1.0, 0.36, 0.14, alpha),
            LinearRgba::new(
                3.2 * flash_ratio,
                0.9 * flash_ratio,
                0.25 * flash_ratio,
                1.0,
            ),
        );
    }

    // Shift smoothly from cool cyan-blue to warm amber below 30% shield.
    let low_t = ((0.30 - fraction) / 0.30).clamp(0.0, 1.0);
    let base_r = 0.16 + (0.98 - 0.16) * low_t;
    let base_g = 0.72 + (0.52 - 0.72) * low_t;
    let base_b = 1.00 + (0.14 - 1.00) * low_t;

    let flash_boost = flash_ratio.clamp(0.0, 1.0);
    let r = (base_r + (0.75 - base_r) * flash_boost * 0.45).clamp(0.0, 1.0);
    let g = (base_g + (0.96 - base_g) * flash_boost * 0.45).clamp(0.0, 1.0);
    let b = (base_b + (1.00 - base_b) * flash_boost * 0.45).clamp(0.0, 1.0);
    let alpha = (0.38 * flash_boost).clamp(0.0, 0.42);

    let glow = 2.6 * flash_boost;
    (
        Color::srgba(r, g, b, alpha),
        LinearRgba::new(r * glow, g * glow, b * glow, 1.0),
    )
}

/// Spawn missing 360-degree shield bubbles for ships with [`ShieldState`] and
/// update visibility, color, and hit/collapse flash intensity every frame.
pub(crate) fn sync_shield_bubbles(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .map_or(1.0 / 60.0, |time| time.delta_secs());
    world.init_resource::<PendingShieldHits>();
    let hits = std::mem::take(&mut world.resource_mut::<PendingShieldHits>().hits);

    let Some(sphere_mesh) = ensure_mesh(world) else {
        return;
    };
    if world.get_resource::<Assets<StandardMaterial>>().is_none() {
        return;
    }

    // Map existing shield bubble entities by owner.
    let mut existing: HashMap<Entity, Entity> = {
        let mut query = world.query::<(Entity, &ShieldBubbleVisual)>();
        query
            .iter(world)
            .map(|(entity, visual)| (visual.owner, entity))
            .collect()
    };

    // Spawn a bubble child for every ship with ShieldState that doesn't have one yet.
    let ships_needing_bubble = {
        let mut query = world.query::<(Entity, &ShipState, &ShieldState)>();
        query
            .iter(world)
            .filter(|(entity, _, shield)| shield.max > 0.0 && !existing.contains_key(entity))
            .map(|(entity, state, shield)| (entity, state.class.id, shield.fraction()))
            .collect::<Vec<_>>()
    };

    for (owner, class_id, fraction) in ships_needing_bubble {
        let (base_color, emissive) = bubble_color_and_emissive(fraction, 0.0, false);
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color,
                emissive,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            });
        let radii = shield_bubble_radii(class_id);
        let bubble = world
            .spawn((
                ChildOf(owner),
                Mesh3d(sphere_mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_scale(radii),
                Visibility::Hidden,
                ShieldBubbleVisual {
                    owner,
                    material,
                    flash_remaining: 0.0,
                    flash_duration: HIT_FLASH_SECONDS,
                    collapse_flash: false,
                },
            ))
            .id();
        existing.insert(owner, bubble);
    }

    // Apply incoming shield hit flashes.
    for hit in hits {
        if let Some(&bubble_entity) = existing.get(&hit.target)
            && let Some(mut visual) = world.get_mut::<ShieldBubbleVisual>(bubble_entity)
        {
            if hit.collapsed {
                visual.flash_duration = COLLAPSE_FLASH_SECONDS;
                visual.flash_remaining = COLLAPSE_FLASH_SECONDS;
                visual.collapse_flash = true;
            } else {
                visual.flash_duration = HIT_FLASH_SECONDS;
                visual.flash_remaining = HIT_FLASH_SECONDS;
                visual.collapse_flash = false;
            }
        }
    }

    // Update all live shield bubbles.
    let updates = {
        let mut query = world.query::<(Entity, &ShieldBubbleVisual)>();
        query
            .iter(world)
            .map(|(bubble, visual)| {
                let ejected = world.get::<EscapePodEjected>(visual.owner).is_some();
                let shield = world.get::<ShieldState>(visual.owner).copied();
                (bubble, visual.material.clone(), ejected, shield)
            })
            .collect::<Vec<_>>()
    };

    for (bubble, material_handle, ejected, shield) in updates {
        let Some(shield) = shield else {
            if let Ok(entity_mut) = world.get_entity_mut(bubble) {
                entity_mut.despawn();
            }
            continue;
        };

        let (flash_ratio, collapse_flash) = {
            let Some(mut visual) = world.get_mut::<ShieldBubbleVisual>(bubble) else {
                continue;
            };
            if visual.flash_remaining > 0.0 {
                visual.flash_remaining = (visual.flash_remaining - dt).max(0.0);
            }
            let ratio = if visual.flash_duration > 0.0 {
                (visual.flash_remaining / visual.flash_duration).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (ratio, visual.collapse_flash)
        };

        let fraction = shield.fraction();
        let should_show = !ejected && shield.max > 0.0 && flash_ratio > 0.0;

        if let Some(mut vis) = world.get_mut::<Visibility>(bubble) {
            let target_vis = if should_show {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            if *vis != target_vis {
                *vis = target_vis;
            }
        }

        if should_show {
            let (base_color, emissive) =
                bubble_color_and_emissive(fraction, flash_ratio, collapse_flash);
            if let Some(mut material) = world
                .resource_mut::<Assets<StandardMaterial>>()
                .get_mut(&material_handle)
            {
                material.base_color = base_color;
                material.emissive = emissive;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{TestSector, spawn_game_sector};

    fn test_world() -> World {
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        spawn_game_sector(&mut world);
        world
    }

    #[test]
    fn shield_bubble_is_only_visible_on_shield_hit_and_hides_after_flash_or_eject() {
        let mut world = test_world();
        let player = world.resource::<TestSector>().player;

        // Undamaged ship: shield bubble stays hidden so the hull stays unobstructed.
        sync_shield_bubbles(&mut world);
        let bubble = {
            let mut q = world.query::<(Entity, &ShieldBubbleVisual)>();
            q.iter(&world)
                .find(|(_, v)| v.owner == player)
                .map(|(e, _)| e)
                .expect("player shield bubble spawned")
        };
        assert_eq!(
            *world.get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );

        // Normal shield hit: bubble flashes visible, then fades back to hidden.
        world
            .resource_mut::<PendingShieldHits>()
            .hits
            .push(ShieldHitNotice {
                target: player,
                collapsed: false,
            });
        sync_shield_bubbles(&mut world);
        assert_eq!(
            *world.get::<Visibility>(bubble).unwrap(),
            Visibility::Visible
        );
        for _ in 0..40 {
            sync_shield_bubbles(&mut world);
        }
        assert_eq!(
            *world.get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );

        // Collapse flash stays visible briefly, then hides.
        world.get_mut::<ShieldState>(player).unwrap().current = 0.0;
        world
            .resource_mut::<PendingShieldHits>()
            .hits
            .push(ShieldHitNotice {
                target: player,
                collapsed: true,
            });
        sync_shield_bubbles(&mut world);
        assert_eq!(
            *world.get::<Visibility>(bubble).unwrap(),
            Visibility::Visible
        );

        // Ejected escape pod hides the shield bubble immediately even mid-flash.
        world.entity_mut(player).insert(EscapePodEjected);
        sync_shield_bubbles(&mut world);
        assert_eq!(
            *world.get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );
    }
}
