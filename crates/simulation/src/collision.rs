//! Kollision des Spielerschiffs mit anderen Schiffen.  Jede Klasse ist eine
//! Kette von Kugeln entlang der Längsachse; nur das Spielerschiff weicht, damit
//! die Routen der NPCs unverändert bleiben.

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::definitions::ShipClassId;
use crate::state::ShipState;
use crate::{DockedTo, EscapePodEjected, Heading, Position, TestSector, Velocity, set_motion};

/// `(z, radius)` along the ship, bow at negative z.
pub fn hull_spheres(class: ShipClassId) -> &'static [(f32, f32)] {
    match class {
        ShipClassId::Scout => &[(-9.0, 3.0), (0.0, 6.0), (8.0, 10.0)],
        ShipClassId::Miner => &[
            (-38.0, 13.0),
            (-18.0, 15.0),
            (4.0, 15.0),
            (26.0, 15.0),
            (44.0, 12.0),
        ],
        ShipClassId::Hauler => &[
            (-70.0, 16.0),
            (-40.0, 20.0),
            (-10.0, 22.0),
            (20.0, 22.0),
            (50.0, 22.0),
            (72.0, 20.0),
        ],
        ShipClassId::Standard => &[(0.0, 8.0)],
    }
}

fn spheres(world: &World, ship: Entity) -> Option<Vec<(Vec3, f32)>> {
    if world.get::<EscapePodEjected>(ship).is_some() || world.get::<DockedTo>(ship).is_some() {
        return None;
    }
    let position = world.get::<Position>(ship)?.0;
    let heading = *world.get::<Heading>(ship)?;
    let rotation = Quat::from_rotation_y(heading.yaw) * Quat::from_rotation_x(heading.pitch);
    let class = world.get::<ShipState>(ship)?.class.id;
    Some(
        hull_spheres(class)
            .iter()
            .map(|&(z, radius)| (position + rotation * (Vec3::Z * z), radius))
            .collect(),
    )
}

/// Push the player out of other ships and stop its motion towards them.
pub(crate) fn resolve_ship_collisions(world: &mut World, npcs: &[Entity]) {
    let Some(player) = world
        .get_resource::<TestSector>()
        .map(|sector| sector.player)
    else {
        return;
    };
    for &other in npcs {
        if other == player {
            continue;
        }
        let (Some(own), Some(theirs)) = (spheres(world, player), spheres(world, other)) else {
            continue;
        };
        // The deepest overlap decides the push.
        let mut deepest: Option<(f32, Vec3)> = None;
        for &(a, ra) in &own {
            for &(b, rb) in &theirs {
                let delta = a - b;
                let overlap = ra + rb - delta.length();
                if overlap > 0.0 && deepest.is_none_or(|(best, _)| overlap > best) {
                    deepest = Some((overlap, delta.try_normalize().unwrap_or(Vec3::Y)));
                }
            }
        }
        let Some((overlap, normal)) = deepest else {
            continue;
        };
        let (Some(position), Some(velocity)) = (
            world.get::<Position>(player).map(|p| p.0),
            world.get::<Velocity>(player).map(|v| v.0),
        ) else {
            return;
        };
        let velocity = velocity - normal * velocity.dot(normal).min(0.0);
        set_motion(world, player, position + normal * overlap, velocity);
    }
}
