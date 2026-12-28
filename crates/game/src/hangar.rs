//! Verschlossene Docks (design.md §4.9): Panzerplatten fahren seitlich vom
//! Deck, danach steigt ein kleines Schiff waagerecht
//! und senkrecht heraus.  Der Ablauf hängt nur an einer
//! [`HangarSpec`], damit Stationen ihn später nutzen können.  Derzeit eine
//! reine Darstellung im Modellviewer ohne Regeln in der Simulation.

use bevy::{asset::AssetServer, prelude::*};

use crate::fleet_assets::FleetShipLodState;
use crate::model_catalog::CatalogModelRoot;
use crate::thrusters::{DRIFT_SECONDS, Thrusting, drift_progress};

pub(crate) const DOOR: &str = "construction_ships/part.v3.blast_door.lod0.glb";
const SCOUT_HULL: &str = "scout_capsule/ship.m2.scout.lod0.glb";
const SCOUT_COCKPIT: &str = "scout_capsule/utility.escape_capsule.scout.lod0.glb";

/// Time the doors need to open before the craft may move.
const DOOR_SECONDS: f32 = 3.0;
const TOTAL_SECONDS: f32 = DOOR_SECONDS + DRIFT_SECONDS;

/// One closed dock bay in carrier-local coordinates.
pub(crate) struct HangarSpec {
    /// Centres of the closed leaves and the way each one slides.
    doors: [(Vec3, Vec3); 4],
    /// Where the craft rests inside the bay.
    cradle: Vec3,
    /// Height gained straight up out of the bay; the craft stays level.
    rise: f32,
}

/// Closed leaves lie flush in the deck, whose top is at `y 5`.
const LEAF_Y: f32 = 5.3;
/// The inner leaves rise this far to ride over the outer ones.
const LEAF_LIFT: f32 = 0.8;

/// How far a leaf has moved at `open` (`0..=1`): sideways, and for an inner
/// leaf first away from the hull, along `out`.
pub(crate) fn leaf_shift(slide: Vec3, open: f32, out: Vec3) -> Vec3 {
    let inner = slide.x.abs() > 10.0;
    let lift = if inner {
        LEAF_LIFT * (open * 6.0).min(1.0)
    } else {
        0.0
    };
    slide * open + out * lift
}

/// Two telescoping leaves per side; the inner one rides on top and both end up
/// stacked on the shoulder.
const fn bay(z: f32) -> HangarSpec {
    HangarSpec {
        doors: [
            (Vec3::new(-11.625, LEAF_Y, z), Vec3::new(-7.75, 0.0, 0.0)),
            (Vec3::new(-3.875, LEAF_Y, z), Vec3::new(-15.5, 0.0, 0.0)),
            (Vec3::new(3.875, LEAF_Y, z), Vec3::new(15.5, 0.0, 0.0)),
            (Vec3::new(11.625, LEAF_Y, z), Vec3::new(7.75, 0.0, 0.0)),
        ],
        cradle: Vec3::new(0.0, -1.5, z),
        rise: 34.0,
    }
}

/// Amboss: mirrors the bays in `scripts/blender/v3/build_ships.py::werft`.
const AMBOSS: [HangarSpec; 2] = [bay(-26.0), bay(16.0)];

/// Closed centres and slides of the leaves over a bay at `(x, z)`.
pub(crate) fn bay_doors(x: f32, z: f32) -> [(Vec3, Vec3); 4] {
    bay(z)
        .doors
        .map(|(closed, slide)| (closed + Vec3::X * x, slide))
}

fn hangar_bays(asset_id: &str) -> &'static [HangarSpec] {
    if asset_id == "ship.concept.01.werft" {
        &AMBOSS
    } else {
        &[]
    }
}

/// Progress of the sequence; it runs forwards to launch and backwards to dock.
#[derive(Component, Default)]
pub(crate) struct Hangar {
    time: f32,
    open: bool,
    /// Direction of the last frame, to notice a turn-around.
    was_open: bool,
}

#[derive(Component)]
pub(crate) struct HangarDoor {
    closed: Vec3,
    slide: Vec3,
}

#[derive(Component)]
pub(crate) struct HangarCraft {
    cradle: Vec3,
    rise: f32,
}

/// Door opening and flight progress (both `0..=1`) at `time`.
fn pose(time: f32) -> (f32, f32) {
    let door = (time / DOOR_SECONDS).clamp(0.0, 1.0);
    let door = door * door * (3.0 - 2.0 * door);
    (door, drift_progress(time - DOOR_SECONDS))
}

type Carriers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static FleetShipLodState>,
        Option<&'static CatalogModelRoot>,
    ),
    Without<Hangar>,
>;

pub(crate) fn attach_hangars(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    carriers: Carriers,
) {
    let Some(server) = server else {
        return;
    };
    let scene =
        |path: &'static str| WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path)));
    for (carrier, fleet, catalog) in &carriers {
        let asset_id = match (catalog, fleet) {
            (Some(model), _) => model.entry.id,
            (None, Some(state)) => state.asset_id,
            (None, None) => continue,
        };
        let bays = hangar_bays(asset_id);
        if bays.is_empty() {
            continue;
        }
        commands.entity(carrier).insert(Hangar::default());
        // All bays open together.
        for (closed, slide) in bays.iter().flat_map(|bay| bay.doors) {
            commands.spawn((
                ChildOf(carrier),
                HangarDoor { closed, slide },
                Transform::from_translation(closed),
                Visibility::Inherited,
                scene(DOOR),
            ));
        }
        for spec in bays {
            commands.spawn((
                ChildOf(carrier),
                HangarCraft {
                    cradle: spec.cradle,
                    rise: spec.rise,
                },
                Transform::from_translation(spec.cradle),
                Visibility::Inherited,
                children![
                    (
                        Transform::default(),
                        Visibility::Inherited,
                        scene(SCOUT_HULL)
                    ),
                    (
                        Transform::from_xyz(0.0, 1.2, -3.3),
                        Visibility::Inherited,
                        scene(SCOUT_COCKPIT)
                    ),
                ],
            ));
        }
    }
}

/// Thrust of a craft entering or leaving a dock (design.md §4.9): leaving, the
/// ventral nozzles push it out; docking, the dorsal ones push it in and the
/// ventral ones brake it.  Later station docks use the same rule.
fn dock_thrust(launching: bool) -> Thrusting {
    let ventral = [Vec3::new(-2.5, -1.8, 3.0), Vec3::new(2.5, -1.8, 3.0)];
    let dorsal = [Vec3::new(-2.0, 1.9, 5.0), Vec3::new(2.0, 1.9, 5.0)];
    if launching {
        Thrusting::new(ventral, dorsal, Vec3::NEG_Y, 0.7)
    } else {
        Thrusting::new(dorsal, ventral, Vec3::Y, 0.7)
    }
}

pub(crate) fn toggle_hangar(world: &mut World, carrier: Entity) {
    if let Some(mut hangar) = world.get_mut::<Hangar>(carrier) {
        hangar.open = !hangar.open;
    }
}

pub(crate) fn animate_hangars(
    mut commands: Commands,
    time: Res<Time>,
    mut hangars: Query<(&mut Hangar, &Children)>,
    mut doors: Query<(&HangarDoor, &mut Transform), Without<HangarCraft>>,
    mut craft: Query<(&HangarCraft, &mut Transform), Without<HangarDoor>>,
) {
    for (mut hangar, children) in &mut hangars {
        let before = hangar.time;
        let step = if hangar.open { 1.0 } else { -1.0 } * time.delta_secs();
        hangar.time = (hangar.time + step).clamp(0.0, TOTAL_SECONDS);
        let (door, flight) = pose(hangar.time);
        let turned = hangar.was_open != hangar.open;
        hangar.was_open = hangar.open;
        // The craft starts to move, or turns around on its way.
        let starts = (hangar.open && before <= DOOR_SECONDS && hangar.time > DOOR_SECONDS)
            || (turned && hangar.time > DOOR_SECONDS);
        for child in children.iter() {
            if let Ok((leaf, mut transform)) = doors.get_mut(child) {
                transform.translation = leaf.closed + leaf_shift(leaf.slide, door, Vec3::Y);
            } else if let Ok((ship, mut transform)) = craft.get_mut(child) {
                transform.translation = ship.cradle + Vec3::Y * ship.rise * flight;
                if starts {
                    commands.entity(child).insert(dock_thrust(hangar.open));
                } else if !hangar.open && hangar.time <= DOOR_SECONDS {
                    commands.entity(child).remove::<Thrusting>();
                }
            }
        }
    }
}

/// Whether the dock of `carrier` is open or opening; `None` without a dock.
pub(crate) fn is_open(world: &World, carrier: Entity) -> Option<bool> {
    world.get::<Hangar>(carrier).map(|hangar| hangar.open)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doors_are_fully_open_before_the_craft_moves() {
        assert_eq!(pose(0.0), (0.0, 0.0));
        assert_eq!(pose(DOOR_SECONDS), (1.0, 0.0));
        assert_eq!(pose(TOTAL_SECONDS), (1.0, 1.0));
    }

    #[test]
    fn a_scout_fits_each_bay_and_rises_through_the_open_deck() {
        // Scout bounds x +-13, y -1.75..3.8, z -14.5..13.4; bays are 38 u long.
        for (bay, centre) in AMBOSS.iter().zip([-26.0_f32, 16.0]) {
            assert!(bay.cradle.z - 14.5 > centre - 19.0 && bay.cradle.z + 13.4 < centre + 19.0);
            // It ends above the stacked deck leaves (top at y = 6.8).
            assert!(bay.cradle.y + bay.rise - 1.75 > 6.8);
        }
    }

    #[test]
    fn the_craft_shows_thrust_leaving_and_docking() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let craft = world
            .spawn((
                HangarCraft {
                    cradle: Vec3::ZERO,
                    rise: 30.0,
                },
                Transform::default(),
            ))
            .id();
        let carrier = world.spawn(Hangar::default()).add_child(craft).id();
        let animate = world.register_system(animate_hangars);
        let run = |world: &mut World, seconds: f32| {
            let step = std::time::Duration::from_secs_f32(seconds);
            world.resource_mut::<Time>().advance_by(step);
            world.run_system(animate).unwrap();
            world.get::<Thrusting>(craft).map(Thrusting::exhaust)
        };

        toggle_hangar(&mut world, carrier);
        assert_eq!(run(&mut world, 1.0), None, "the doors open first");
        assert_eq!(run(&mut world, TOTAL_SECONDS), Some(Vec3::NEG_Y));
        toggle_hangar(&mut world, carrier);
        assert_eq!(run(&mut world, 1.0), Some(Vec3::Y));
        assert_eq!(run(&mut world, TOTAL_SECONDS), None, "landed");
    }

    #[test]
    fn door_and_craft_assets_exist() {
        for path in [DOOR, SCOUT_HULL, SCOUT_COCKPIT] {
            let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/runtime")
                .join(path);
            assert!(full.is_file(), "missing asset {}", full.display());
        }
    }
}
