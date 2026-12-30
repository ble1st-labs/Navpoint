//! Darstellung der Kopplung zweier Schiffe: die HUD-Zeile und der Schlauch
//! zwischen den Schleusen.  Die Regeln stehen in `navpoint_simulation`.

use bevy::prelude::*;
use navpoint_simulation::{
    Coupling, CouplingPhase, Heading, Position, ShipState, TestSector, airlocks, coupling_candidate,
};

/// The line which only offers to couple.  A dock in reach speaks instead of
/// it, because `E` belongs to the dock there.
pub(crate) const OFFER: &str = "SCHIFF IN REICHWEITE - E: Koppeln";

/// The HUD line about coupling; empty when there is nothing to say.
#[derive(Resource, Default)]
pub(crate) struct CouplingHint(pub(crate) String);

/// Tube between the airlocks of a mated or closing pair, held by the ship
/// which flies.
#[derive(Component)]
pub(crate) struct CouplingTube {
    ship: Entity,
}

/// ASCII like the other HUD text.
fn hint(own: Option<&Coupling>, partner: Option<&Coupling>, in_range: bool) -> &'static str {
    match own.map(|coupling| coupling.phase) {
        Some(CouplingPhase::Approach) => "KOPPLUNG - Anflug an die Schleuse - E: Abbrechen",
        Some(CouplingPhase::Entering) => "KOPPLUNG - Schleusen schliessen an - E: Abbrechen",
        Some(CouplingPhase::Coupled) => "GEKOPPELT - E: Trennen",
        Some(CouplingPhase::Holding) => match partner.map(|coupling| coupling.phase) {
            Some(CouplingPhase::Coupled) => "GEKOPPELT - E: Trennen",
            _ => "SCHIFF KOPPELT AN - E: Abbrechen",
        },
        None if in_range => OFFER,
        None => "",
    }
}

pub(crate) fn update_coupling_hint(world: &mut World) {
    let Some(player) = world
        .get_resource::<TestSector>()
        .map(|sector| sector.player)
    else {
        return;
    };
    let own = world.get::<Coupling>(player).copied();
    let partner = own.and_then(|coupling| world.get::<Coupling>(coupling.partner).copied());
    let in_range = own.is_none() && coupling_candidate(world, player).is_some();
    let line = hint(own.as_ref(), partner.as_ref(), in_range);
    let mut shown = world.get_resource_or_init::<CouplingHint>();
    if shown.0 != line {
        shown.0 = line.to_string();
    }
}

/// Both ends of the tube in the world.
fn ends(world: &World, ship: Entity, coupling: &Coupling) -> Option<(Vec3, Vec3)> {
    let end = |ship: Entity, airlock: usize| {
        let local = *airlocks(world.get::<ShipState>(ship)?.class.id).get(airlock)?;
        let rotation = world.get::<Heading>(ship)?.rotation();
        Some(world.get::<Position>(ship)?.0 + rotation * local)
    };
    let other = world.get::<Coupling>(coupling.partner)?;
    Some((
        end(ship, coupling.airlock)?,
        end(coupling.partner, other.airlock)?,
    ))
}

fn tube_transform(from: Vec3, to: Vec3) -> Transform {
    let way = to - from;
    Transform {
        translation: from + way / 2.0,
        rotation: Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z)),
        scale: Vec3::new(1.6, 1.6, way.length().max(0.1)),
    }
}

pub(crate) fn update_coupling_tubes(world: &mut World) {
    let wanted: Vec<(Entity, Transform)> = {
        let mut ships = world.query::<(Entity, &Coupling)>();
        let pairs: Vec<_> = ships
            .iter(world)
            .filter(|(_, coupling)| {
                matches!(
                    coupling.phase,
                    CouplingPhase::Entering | CouplingPhase::Coupled
                )
            })
            .map(|(ship, coupling)| (ship, *coupling))
            .collect();
        pairs
            .into_iter()
            .filter_map(|(ship, coupling)| {
                let (from, to) = ends(world, ship, &coupling)?;
                // While closing in the tube reaches out from the partner.
                let from = if coupling.phase == CouplingPhase::Coupled {
                    from
                } else {
                    to.lerp(from, 0.5)
                };
                Some((ship, tube_transform(from, to)))
            })
            .collect()
    };
    let tubes: Vec<(Entity, Entity)> = world
        .query::<(Entity, &CouplingTube)>()
        .iter(world)
        .map(|(entity, tube)| (entity, tube.ship))
        .collect();
    for &(entity, ship) in &tubes {
        match wanted.iter().find(|(wanted, _)| *wanted == ship) {
            Some(&(_, transform)) => {
                world.entity_mut(entity).insert(transform);
            }
            None => {
                world.despawn(entity);
            }
        }
    }
    for (ship, transform) in wanted {
        if tubes.iter().any(|&(_, shown)| shown == ship) {
            continue;
        }
        // Headless tests have no meshes; the entity alone stands for the tube.
        let tube = world.spawn((CouplingTube { ship }, transform, Visibility::default()));
        let id = tube.id();
        let world = tube.into_world_mut();
        if world.contains_resource::<Assets<Mesh>>()
            && world.contains_resource::<Assets<StandardMaterial>>()
        {
            let mesh = world
                .resource_mut::<Assets<Mesh>>()
                .add(Cuboid::new(1.0, 1.0, 1.0));
            let material = world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    base_color: Color::srgb(0.62, 0.64, 0.66),
                    perceptual_roughness: 0.8,
                    ..default()
                });
            world
                .entity_mut(id)
                .insert((Mesh3d(mesh), MeshMaterial3d(material)));
        }
    }
}

#[cfg(test)]
mod tests {
    use navpoint_simulation::{
        HAULER_SHIP_CLASS, ShipClassId, airlocks, request_coupling, spawn_ship_with_class,
        spawn_test_sector, step,
    };

    use super::*;

    #[test]
    fn the_airlocks_of_the_rules_match_the_models() {
        for (asset_id, class) in [
            ("ship.m2.scout", ShipClassId::Scout),
            ("ship.m2.standard", ShipClassId::Standard),
            ("ship.concept.11.schuerfer", ShipClassId::Miner),
            ("ship.m2.hauler", ShipClassId::Hauler),
        ] {
            let shown = crate::ship_layouts::layout(asset_id).expect("layout");
            let rules = airlocks(class);
            assert_eq!(shown.airlocks.len(), rules.len(), "{asset_id}");
            for at in rules {
                assert!(
                    shown
                        .airlocks
                        .iter()
                        .any(|shown| shown.distance(*at) < 0.01),
                    "{asset_id}: no airlock at {at}"
                );
            }
        }
    }

    #[test]
    fn a_tube_joins_a_mated_pair_and_goes_with_it() {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        let start = world.get::<Position>(player).unwrap().0;
        let partner = spawn_ship_with_class(&mut world, &HAULER_SHIP_CLASS, start + Vec3::X * 60.0);
        request_coupling(&mut world, player, partner).unwrap();
        for _ in 0..60 * 30 {
            step(&mut world);
        }
        update_coupling_tubes(&mut world);
        update_coupling_hint(&mut world);
        let tubes = world.query::<&CouplingTube>().iter(&world).count();
        assert_eq!(tubes, 1);
        assert_eq!(world.resource::<CouplingHint>().0, "GEKOPPELT - E: Trennen");

        navpoint_simulation::release_coupling(&mut world, player);
        update_coupling_tubes(&mut world);
        assert_eq!(world.query::<&CouplingTube>().iter(&world).count(), 0);
    }
}
