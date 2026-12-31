//! Darstellung der Kopplung zweier Schiffe: die HUD-Zeile und die
//! Harmonika-Schleusenbrücke.  Die Regeln stehen in `navpoint_simulation`.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use navpoint_simulation::{
    Bridge, Coupling, CouplingPhase, Moored, TestSector, boardable, coupling_bridge,
    coupling_candidate,
};

/// The line which only offers to couple.  A dock in reach speaks instead of
/// it, because `E` belongs to the dock there.
pub(crate) const OFFER: &str = "SCHIFF IN REICHWEITE - E: Koppeln";
/// The offer for a ship of one's own, which `E` takes before any dock.
const OWN_OFFER: &str = "EIGENES SCHIFF IN REICHWEITE - E: Koppeln";

/// Folds of the bellows, always the same number: they open up as it reaches
/// out.
const FOLDS: usize = 9;
/// How much narrower the bellows is at the bottom of a fold.
const FOLD_DEPTH: f32 = 0.45;

/// The HUD line about coupling; empty when there is nothing to say.
#[derive(Resource, Default)]
pub(crate) struct CouplingHint(pub(crate) String);

/// The airlock bridge of a pair, held by the ship which flies.
#[derive(Component)]
pub(crate) struct CouplingTube {
    ship: Entity,
    /// Length and mouth of the mesh it has.
    shape: (f32, Vec2),
}

/// ASCII like the other HUD text.
fn hint(
    own: Option<&Coupling>,
    partner: Option<&Coupling>,
    in_range: bool,
    moored: bool,
) -> &'static str {
    let Some(own) = own else {
        return match (in_range, moored) {
            (false, _) => "",
            (true, false) => OFFER,
            (true, true) => OWN_OFFER,
        };
    };
    let holding = own.phase == CouplingPhase::Holding;
    let phase = if holding {
        partner.map_or(CouplingPhase::Approach, |partner| partner.phase)
    } else {
        own.phase
    };
    match phase {
        CouplingPhase::Approach | CouplingPhase::Entering if holding => {
            "SCHIFF KOPPELT AN - E: Abbrechen"
        }
        CouplingPhase::Approach => "KOPPLUNG - Anflug an die Schleuse - E: Abbrechen",
        CouplingPhase::Entering => "KOPPLUNG - Heranfahren - E: Abbrechen",
        CouplingPhase::Bridging => "KOPPLUNG - Schleusenbruecke faehrt aus - E: Abbrechen",
        CouplingPhase::Coupled if moored => "GEKOPPELT - Eingabe: Umsteigen, E: Trennen",
        CouplingPhase::Coupled => "GEKOPPELT - E: Trennen",
        CouplingPhase::Retracting => "KOPPLUNG - Schleusenbruecke faehrt ein",
        CouplingPhase::Departing => "KOPPLUNG - Ablegen",
        CouplingPhase::Holding => "",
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
    let candidate = own
        .is_none()
        .then(|| coupling_candidate(world, player))
        .flatten();
    let in_range = candidate.is_some();
    // Coupled to a ship of one's own, or one within reach.
    let moored = boardable(world, player).is_some()
        || candidate.is_some_and(|other| world.get::<Moored>(other).is_some());
    let line = hint(own.as_ref(), partner.as_ref(), in_range, moored);
    let mut shown = world.get_resource_or_init::<CouplingHint>();
    if shown.0 != line {
        shown.0 = line.to_string();
    }
}

/// Octagon of `size` in the plane `z`, counter-clockwise seen from `+Z`.
fn ring(size: Vec2, z: f32) -> [Vec3; 8] {
    let (x, y) = (size.x / 2.0, size.y / 2.0);
    let cut = x.min(y) * 0.45;
    [
        Vec3::new(x, -y + cut, z),
        Vec3::new(x, y - cut, z),
        Vec3::new(x - cut, y, z),
        Vec3::new(-x + cut, y, z),
        Vec3::new(-x, y - cut, z),
        Vec3::new(-x, -y + cut, z),
        Vec3::new(-x + cut, -y, z),
        Vec3::new(x - cut, -y, z),
    ]
}

#[derive(Default)]
struct Surface {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Surface {
    /// A closed belt from one ring to the next, flat shaded.
    fn belt(&mut self, from: [Vec3; 8], to: [Vec3; 8], color: Color) {
        let color = LinearRgba::from(color).to_f32_array();
        for side in 0..8 {
            let next = (side + 1) % 8;
            let corners = [from[side], from[next], to[next], to[side]];
            let normal = (corners[1] - corners[0])
                .cross(corners[3] - corners[0])
                .normalize_or(Vec3::Y);
            let first = self.positions.len() as u32;
            for corner in corners {
                self.positions.push(corner.to_array());
                self.normals.push(normal.to_array());
                self.colors.push(color);
            }
            self.indices
                .extend([0, 1, 2, 0, 2, 3].map(|index| first + index));
        }
    }
}

/// The bellows from the hatch at the origin to the mouth at `+Z length`, with
/// a collar at both ends.
fn bellows(length: f32, hatch: Vec2, mouth: Vec2) -> Mesh {
    let frame = Color::srgb(0.85, 0.47, 0.18);
    let folds = [Color::srgb(0.55, 0.57, 0.6), Color::srgb(0.33, 0.34, 0.37)];
    let mut surface = Surface::default();
    let steps = 2 * FOLDS;
    let at = |step: usize| {
        let part = step as f32 / steps as f32;
        // Every second ring is the bottom of a fold.
        let inward = if step % 2 == 1 { FOLD_DEPTH } else { 0.0 };
        ring(
            hatch.lerp(mouth, part) - Vec2::splat(inward * 2.0),
            length * part,
        )
    };
    for step in 0..steps {
        surface.belt(at(step), at(step + 1), folds[step % 2]);
    }
    for (size, from, to) in [
        (hatch, 0.0, 0.35_f32.min(length)),
        (mouth, (length - 0.35).max(0.0), length),
    ] {
        let outer = size + Vec2::splat(0.3);
        surface.belt(ring(outer, from), ring(outer, to), frame);
        surface.belt(ring(size, from), ring(outer, from), frame);
        surface.belt(ring(outer, to), ring(size, to), frame);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, surface.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, surface.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, surface.colors)
    .with_inserted_indices(Indices::U32(surface.indices))
}

/// Root of the bridge, its `+Z` towards the mouth.
fn bridge_transform(bridge: &Bridge) -> Transform {
    let z = bridge.way;
    let x = bridge.up.cross(z).normalize_or(Vec3::X);
    let y = z.cross(x);
    Transform::from_translation(bridge.root)
        .with_rotation(Quat::from_mat3(&Mat3::from_cols(x, y, z)))
}

pub(crate) fn update_coupling_tubes(world: &mut World) {
    let wanted: Vec<(Entity, Bridge)> = {
        let mut ships = world.query_filtered::<Entity, With<Coupling>>();
        let pairs: Vec<_> = ships.iter(world).collect();
        pairs
            .into_iter()
            .filter_map(|ship| Some((ship, coupling_bridge(world, ship)?)))
            .filter(|(_, bridge)| bridge.extension > 0.0)
            .collect()
    };
    let tubes: Vec<(Entity, Entity)> = world
        .query::<(Entity, &CouplingTube)>()
        .iter(world)
        .map(|(entity, tube)| (entity, tube.ship))
        .collect();
    for &(entity, ship) in &tubes {
        if !wanted.iter().any(|(wanted, _)| *wanted == ship) {
            world.despawn(entity);
        }
    }
    for (ship, bridge) in wanted {
        let entity = tubes
            .iter()
            .find(|&&(_, shown)| shown == ship)
            .map(|&(entity, _)| entity)
            .unwrap_or_else(|| {
                world
                    .spawn((
                        CouplingTube {
                            ship,
                            shape: (0.0, Vec2::ZERO),
                        },
                        Visibility::default(),
                    ))
                    .id()
            });
        let shape = (bridge.tip.distance(bridge.root), bridge.mouth);
        let changed = world
            .get::<CouplingTube>(entity)
            .is_some_and(|tube| tube.shape != shape);
        world.entity_mut(entity).insert(bridge_transform(&bridge));
        if !changed {
            continue;
        }
        if let Some(mut tube) = world.get_mut::<CouplingTube>(entity) {
            tube.shape = shape;
        }
        // Headless tests have no meshes; the entity alone stands for the bridge.
        if !world.contains_resource::<Assets<Mesh>>()
            || !world.contains_resource::<Assets<StandardMaterial>>()
        {
            continue;
        }
        let mesh =
            world
                .resource_mut::<Assets<Mesh>>()
                .add(bellows(shape.0, bridge.hatch, bridge.mouth));
        if world
            .get::<MeshMaterial3d<StandardMaterial>>(entity)
            .is_none()
        {
            let material = world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    perceptual_roughness: 0.8,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                });
            world.entity_mut(entity).insert(MeshMaterial3d(material));
        }
        world.entity_mut(entity).insert(Mesh3d(mesh));
    }
}

#[cfg(test)]
mod tests {
    use navpoint_simulation::{
        COUPLING_BRIDGE_SECONDS, HAULER_SHIP_CLASS, Position, SHIP_CLASSES, airlocks, bow_port,
        coupling_box, release_coupling, request_coupling, spawn_ship_with_class, spawn_test_sector,
        step,
    };

    use super::*;

    #[test]
    fn the_airlocks_of_the_rules_match_the_models() {
        for class in SHIP_CLASSES.iter().map(|class| class.id) {
            let asset_id = crate::fleet_assets::ship_asset_id_for_class(class);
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
            // The box the guidance keeps clear of covers the hull.
            let (min, max) = coupling_box(class);
            assert!(min.cmple(shown.min + 0.05).all(), "{asset_id}: {min}");
            assert!(max.cmpge(shown.max - 0.05).all(), "{asset_id}: {max}");
        }
    }

    #[test]
    fn the_bridge_mouths_sit_on_the_cockpits() {
        let mut small = 0;
        for class in SHIP_CLASSES.iter().map(|class| class.id) {
            let asset_id = crate::fleet_assets::ship_asset_id_for_class(class);
            let Some(port) = bow_port(class) else {
                continue;
            };
            small += 1;
            let capsules = crate::escape_capsules::capsule_slots(asset_id);
            let [cockpit] = capsules.as_slice() else {
                panic!("{asset_id}: no cockpit");
            };
            assert!(cockpit.cockpit, "{asset_id}");
            assert!(
                cockpit.anchor.distance(port.at) < 0.01,
                "{asset_id}: cockpit at {}",
                cockpit.anchor
            );
        }
        assert_eq!(small, 9);
    }

    fn tubes(world: &mut World) -> usize {
        world.query::<&CouplingTube>().iter(world).count()
    }

    #[test]
    fn the_bellows_reaches_out_to_the_cockpit_and_draws_back() {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        let start = world.get::<Position>(player).unwrap().0;
        let partner = spawn_ship_with_class(&mut world, &HAULER_SHIP_CLASS, start + Vec3::X * 60.0);
        request_coupling(&mut world, player, partner).unwrap();
        let mut lengths = Vec::new();
        for _ in 0..60 * 40 {
            step(&mut world);
            update_coupling_tubes(&mut world);
            if let Some(bridge) = coupling_bridge(&world, player) {
                lengths.push(bridge.extension);
            }
        }
        update_coupling_hint(&mut world);
        assert_eq!(tubes(&mut world), 1);
        assert_eq!(world.resource::<CouplingHint>().0, "GEKOPPELT - E: Trennen");
        assert!(lengths.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(lengths[0] < 0.05 && lengths.last() == Some(&1.0));

        release_coupling(&mut world, player);
        update_coupling_hint(&mut world);
        assert_eq!(
            world.resource::<CouplingHint>().0,
            "KOPPLUNG - Schleusenbruecke faehrt ein"
        );
        for _ in 0..(COUPLING_BRIDGE_SECONDS * 60.0) as usize + 2 {
            step(&mut world);
            update_coupling_tubes(&mut world);
        }
        update_coupling_hint(&mut world);
        assert_eq!(tubes(&mut world), 0);
        assert_eq!(world.resource::<CouplingHint>().0, "KOPPLUNG - Ablegen");
    }

    #[test]
    fn the_bellows_spans_from_the_hatch_to_its_mouth() {
        let mesh = bellows(12.0, Vec2::splat(3.0), Vec2::new(4.4, 4.4));
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|values| values.as_float3())
            .unwrap();
        let along = |axis: usize| {
            positions
                .iter()
                .map(move |p| p[axis])
                .fold((f32::MAX, f32::MIN), |(low, high), v| {
                    (low.min(v), high.max(v))
                })
        };
        assert_eq!(along(2), (0.0, 12.0));
        assert!((along(0).1 - 2.35).abs() < 1e-3);
    }
}
