//! Ausfahrbares Landefahrwerk der Schiffe, die in Buchten landen.  Eingefahren
//! ist es nicht zu sehen.  Im Modellviewer schaltet ein Knopf, im Sektor fährt
//! der Lotse es beim Buchtanflug selbst aus.  Nur Darstellung.

use bevy::{asset::AssetServer, gltf::GltfAssetLabel, prelude::*};
use navpoint_simulation::{Docks, EscapePodEjected, PlayerShip, ShipState};

use crate::fleet_assets::FleetShipLodState;
use crate::model_catalog::CatalogModelRoot;
use crate::scout_asset::ScoutRuntimeAttached;
use crate::ship_layouts::{ViewerShip, layout, shown_asset_id};

pub(crate) const STRUT_MODEL: &str = "parts/part.v3.gear_strut.lod0.glb";
pub(crate) const FOOT_MODEL: &str = "parts/part.v3.gear_foot.lod0.glb";
/// Height of the foot plate below the strut.
const FOOT_HEIGHT: f32 = 0.3;
const GEAR_SECONDS: f32 = 1.5;

/// Gear of one ship; `progress` runs from retracted (0) to extended (1).
#[derive(Component)]
pub(crate) struct LandingGear {
    pub(crate) extended: bool,
    progress: f32,
}

/// One leg below its well; `length` is that of the extended strut.
#[derive(Component)]
pub(crate) struct GearLeg {
    length: f32,
}

#[derive(Component)]
pub(crate) struct GearStrut;

#[derive(Component)]
pub(crate) struct GearFoot;

/// Strut scale and foot offset at `progress`.
fn leg_pose(length: f32, progress: f32) -> (f32, f32) {
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let reach = length * eased;
    (reach.max(0.001), -reach)
}

/// Give `ship` the legs of `asset_id`, if it has any.
pub(crate) fn spawn_gear(
    commands: &mut Commands,
    server: Option<&AssetServer>,
    ship: Entity,
    asset_id: &str,
    extended: bool,
) {
    let Some(ship_layout) = layout(asset_id).filter(|layout| !layout.gear.is_empty()) else {
        return;
    };
    let progress = if extended { 1.0 } else { 0.0 };
    commands
        .entity(ship)
        .insert(LandingGear { extended, progress });
    for &top in ship_layout.gear {
        let length = top.y - ship_layout.ground - FOOT_HEIGHT;
        let (stretch, drop) = leg_pose(length, progress);
        let visibility = if extended {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        commands
            .spawn((
                ChildOf(ship),
                GearLeg { length },
                Transform::from_translation(top),
                visibility,
            ))
            .with_children(|leg| {
                let mut strut = leg.spawn((
                    GearStrut,
                    Transform::from_scale(Vec3::new(1.0, stretch, 1.0)),
                    Visibility::Inherited,
                ));
                let load = |path: &'static str| {
                    server.map(|server| {
                        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path)))
                    })
                };
                if let Some(model) = load(STRUT_MODEL) {
                    strut.with_child((model, Visibility::Inherited));
                }
                let mut foot = leg.spawn((
                    GearFoot,
                    Transform::from_xyz(0.0, drop, 0.0),
                    Visibility::Inherited,
                ));
                if let Some(model) = load(FOOT_MODEL) {
                    foot.with_child((model, Visibility::Inherited));
                }
            });
    }
}

type ShipsWithoutGear<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static CatalogModelRoot>,
        Option<&'static ViewerShip>,
        Option<&'static FleetShipLodState>,
        Has<ScoutRuntimeAttached>,
    ),
    Without<LandingGear>,
>;

pub(crate) fn attach_landing_gear(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    ships: ShipsWithoutGear,
) {
    for (ship, catalog, viewer, fleet, scout) in &ships {
        let Some(asset_id) =
            shown_asset_id(catalog, viewer, fleet).or(scout.then_some("ship.m2.scout"))
        else {
            continue;
        };
        spawn_gear(&mut commands, server.as_deref(), ship, asset_id, false);
    }
}

/// In the sector the gear is down from the request for a bay until the ship has
/// left it.
pub(crate) fn follow_dock_gear(
    mut ships: Query<(&mut LandingGear, &Docks, &ShipState), With<PlayerShip>>,
) {
    for (mut gear, docks, state) in &mut ships {
        let wanted = docks.active().is_some_and(|site| {
            site.assigned_berth(state.class.id)
                .is_some_and(|berth| berth.door.is_some())
        });
        if gear.extended != wanted {
            gear.extended = wanted;
        }
    }
}

pub(crate) fn toggle_gear(world: &mut World, ship: Entity) {
    if let Some(mut gear) = world.get_mut::<LandingGear>(ship) {
        gear.extended = !gear.extended;
    }
}

/// Whether the gear of `ship` is down or on its way; `None` without gear.
pub(crate) fn is_extended(world: &World, ship: Entity) -> Option<bool> {
    world.get::<LandingGear>(ship).map(|gear| gear.extended)
}

type LegParts<'w, 's> =
    Query<'w, 's, (&'static mut Transform, Has<GearStrut>), Or<(With<GearStrut>, With<GearFoot>)>>;

pub(crate) fn animate_landing_gear(
    time: Res<Time>,
    mut ships: Query<(&mut LandingGear, &Children, Has<EscapePodEjected>)>,
    mut legs: Query<(&GearLeg, &Children, &mut Visibility)>,
    mut parts: LegParts,
) {
    for (mut gear, children, ejected) in &mut ships {
        let step = if gear.extended { 1.0 } else { -1.0 } * time.delta_secs() / GEAR_SECONDS;
        let progress = (gear.progress + step).clamp(0.0, 1.0);
        if gear.progress != progress {
            gear.progress = progress;
        }
        for &child in children {
            let Ok((leg, pieces, mut visibility)) = legs.get_mut(child) else {
                continue;
            };
            visibility.set_if_neq(if progress > 0.0 && !ejected {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            let (stretch, drop) = leg_pose(leg.length, progress);
            for &piece in pieces {
                if let Ok((mut transform, strut)) = parts.get_mut(piece) {
                    if strut {
                        transform.scale.y = stretch;
                    } else {
                        transform.translation.y = drop;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{DockKind, DockPhase, TestSector, spawn_dock, spawn_game_sector};
    use std::time::Duration;

    fn run(world: &mut World, animate: bevy::ecs::system::SystemId, seconds: f32) {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        world.run_system(animate).unwrap();
    }

    /// Lowest point of every visible leg in ship coordinates.
    fn soles(world: &mut World) -> Vec<f32> {
        let legs = world
            .query::<(&GearLeg, &Transform, &Children, &Visibility)>()
            .iter(world)
            .filter(|(.., visibility)| **visibility != Visibility::Hidden)
            .map(|(_, top, children, _)| (top.translation.y, children.to_vec()))
            .collect::<Vec<_>>();
        legs.into_iter()
            .map(|(top, children)| {
                let foot = children
                    .into_iter()
                    .find(|&child| world.get::<GearFoot>(child).is_some())
                    .unwrap();
                top + world.get::<Transform>(foot).unwrap().translation.y - FOOT_HEIGHT
            })
            .collect()
    }

    #[test]
    fn legs_come_out_down_to_the_ground_and_vanish_when_retracted() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let ship = world
            .spawn((ViewerShip("ship.concept.05.pfeil"), Transform::default()))
            .id();
        let attach = world.register_system(attach_landing_gear);
        let animate = world.register_system(animate_landing_gear);
        world.run_system(attach).unwrap();
        run(&mut world, animate, 0.1);
        assert!(soles(&mut world).is_empty());

        toggle_gear(&mut world, ship);
        run(&mut world, animate, GEAR_SECONDS);
        let ground = layout("ship.concept.05.pfeil").unwrap().ground;
        let soles_down = soles(&mut world);
        assert_eq!(soles_down.len(), 3);
        assert!(soles_down.iter().all(|sole| (sole - ground).abs() < 1e-4));

        toggle_gear(&mut world, ship);
        run(&mut world, animate, GEAR_SECONDS);
        assert!(soles(&mut world).is_empty());
    }

    #[test]
    fn the_scout_lowers_its_gear_for_a_bay_and_raises_it_after_leaving() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        world
            .entity_mut(player)
            .insert((ViewerShip("ship.m2.scout"), Transform::default()));
        spawn_dock(
            &mut world,
            player,
            DockKind::Amboss,
            Vec3::new(400.0, 0.0, 0.0),
        );
        let attach = world.register_system(attach_landing_gear);
        let follow = world.register_system(follow_dock_gear);
        world.run_system(attach).unwrap();
        for (phase, down) in [
            (DockPhase::Free, false),
            (DockPhase::Assigned, true),
            (DockPhase::Aligning, true),
            (DockPhase::Entering, true),
            (DockPhase::Docked, true),
            (DockPhase::Leaving, true),
            (DockPhase::Free, false),
        ] {
            world.get_mut::<Docks>(player).unwrap().sites[0].phase = phase;
            world.run_system(follow).unwrap();
            assert_eq!(is_extended(&world, player), Some(down), "{phase:?}");
        }
    }

    #[test]
    fn gear_parts_exist() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for path in [STRUT_MODEL, FOOT_MODEL] {
            assert!(runtime.join(path).is_file(), "{path}");
        }
    }
}
