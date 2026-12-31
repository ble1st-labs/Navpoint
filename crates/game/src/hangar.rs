//! Verschlossene Docks (design.md §4.9): die Tore fahren an der Hülle
//! auseinander, danach kommt ein kleines Schiff heraus – aus einer Deckbucht
//! senkrecht, aus einer Flankenbucht waagerecht zur Seite.  Ein gedocktes
//! Schiff wird entladen.  Der Ablauf hängt nur an einer [`HangarSpec`], damit
//! Stationen ihn später nutzen können.  Derzeit eine reine Darstellung ohne
//! Regeln in der Simulation.

use bevy::{asset::AssetServer, prelude::*};

use crate::fleet_assets::FleetShipLodState;
use crate::landing_gear::{LandingGear, spawn_gear};
use crate::model_catalog::CatalogModelRoot;
use crate::ship_layouts::{Bay, ViewerShip, layout, shown_asset_id};
use crate::thrusters::{DRIFT_SECONDS, Thrusting, drift_progress};

pub(crate) const DOOR: &str = "construction_ships/part.v3.blast_door.lod0.glb";
const FLANK_DOOR: &str = "parts/part.v3.bay_leaf_flank.lod0.glb";
const SCOUT_HULL: &str = "scout_capsule/ship.m2.scout.lod0.glb";
const SCOUT_COCKPIT: &str = "scout_capsule/utility.escape_capsule.scout.lod0.glb";
const SCOUT: &str = "ship.m2.scout";

/// Time the doors need to open before the craft may move.
const DOOR_SECONDS: f32 = 3.0;
const TOTAL_SECONDS: f32 = DOOR_SECONDS + DRIFT_SECONDS;

/// Height of a craft above the bay floor: it stands on its gear.
const REST_HEIGHT: f32 = 3.35;
/// Depth of a deck bay below its deck (`ships/common.py::DECK_BAY`).
const DECK_DEPTH: f32 = 16.0;
/// Distance of the parked craft from the face of a flank bay.
const FLANK_REST: f32 = 18.0;
/// Way a craft flies out of a flank bay.
const FLANK_TRAVEL: f32 = 44.0;
/// Way a craft rises out of a deck bay.
const DECK_RISE: f32 = 44.0;

/// One door leaf in carrier-local coordinates.
struct Leaf {
    closed: Vec3,
    slide: Vec3,
    /// Away from the hull, and how far the leaf steps out before it slides.
    out: Vec3,
    lift: f32,
    turn: Quat,
    model: &'static str,
}

/// One closed dock bay in carrier-local coordinates.
pub(crate) struct HangarSpec {
    leaves: Vec<Leaf>,
    /// Where the craft rests inside the bay.
    cradle: Vec3,
    /// From the cradle to the end of the flight; the craft stays level.
    travel: Vec3,
    /// Heading of the parked craft: nose out of a flank bay.
    yaw: f32,
}

/// Closed leaves lie flush in the Amboss deck, whose top is at `y 9`.
const LEAF_Y: f32 = 9.3;
pub(crate) const AMBOSS_DECK: f32 = 9.0;
/// Middle of the Amboss deck bay along the ship.
const AMBOSS_BAY_Z: f32 = -5.0;
/// The inner leaves rise this far to ride over the outer ones.
const LEAF_LIFT: f32 = 1.0;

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

/// Closed centres and slides of the leaves (9 x 70.4) over a bay at `(x, z)`:
/// two telescoping leaves per side, the inner one rides on top and both end up
/// stacked on the shoulder.
pub(crate) fn bay_doors(x: f32, z: f32) -> [(Vec3, Vec3); 4] {
    [(-13.5, -9.0), (-4.5, -18.0), (4.5, 18.0), (13.5, 9.0)]
        .map(|(at, slide)| (Vec3::new(x + at, LEAF_Y, z), Vec3::X * slide))
}

/// A bay below a deck whose top is at `centre.y`.
fn deck_bay(centre: Vec3, cradle_y: f32) -> HangarSpec {
    let raise = Vec3::Y * (centre.y - AMBOSS_DECK);
    HangarSpec {
        leaves: bay_doors(centre.x, centre.z)
            .map(|(closed, slide)| Leaf {
                closed: closed + raise,
                slide,
                out: Vec3::Y,
                lift: 0.0,
                turn: Quat::IDENTITY,
                model: DOOR,
            })
            .into(),
        cradle: Vec3::new(centre.x, cradle_y, centre.z),
        travel: Vec3::Y * DECK_RISE,
        yaw: 0.0,
    }
}

/// A bay entered through the face at `centre`, whose `y` is the floor.
fn flank_bay(side: f32, centre: Vec3) -> HangarSpec {
    let out = Vec3::X * side;
    let turn = if side < 0.0 {
        Quat::from_rotation_y(core::f32::consts::PI)
    } else {
        Quat::IDENTITY
    };
    HangarSpec {
        // The lower half (0.5 x 8 x 70.4) sinks, the upper one rises.
        leaves: [(4.0, -8.0), (12.0, 8.0)]
            .map(|(height, slide)| Leaf {
                closed: centre + out * 0.3 + Vec3::Y * height,
                slide: Vec3::Y * slide,
                out,
                lift: 0.4,
                turn,
                model: FLANK_DOOR,
            })
            .into(),
        cradle: centre - out * FLANK_REST + Vec3::Y * REST_HEIGHT,
        travel: out * FLANK_TRAVEL,
        yaw: -side * core::f32::consts::FRAC_PI_2,
    }
}

impl HangarSpec {
    /// Door leaves of the bay.
    #[cfg(test)]
    pub(crate) fn leaf_count(&self) -> usize {
        self.leaves.len()
    }
}

/// Amboss mirrors the bays in `scripts/blender/v3/build_ships.py::werft`, the
/// carriers take theirs from their layouts.
pub(crate) fn hangar_bays(asset_id: &str) -> Vec<HangarSpec> {
    if asset_id == "ship.concept.01.werft" {
        let deck = Vec3::new(0.0, AMBOSS_DECK, AMBOSS_BAY_Z);
        return vec![deck_bay(deck, deck.y - DECK_DEPTH + REST_HEIGHT)];
    }
    layout(asset_id)
        .map_or(&[][..], |ship| ship.bays)
        .iter()
        .map(|bay| match *bay {
            Bay::Deck { centre } => deck_bay(centre, centre.y - DECK_DEPTH + REST_HEIGHT),
            Bay::Flank { side, centre } => flank_bay(side, centre),
        })
        .collect()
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
    out: Vec3,
    lift: f32,
}

#[derive(Component)]
pub(crate) struct HangarCraft {
    cradle: Vec3,
    travel: Vec3,
}

/// The loaded ship of a [`HangarCraft`]; it only exists while the bay is used.
#[derive(Component)]
pub(crate) struct HangarCraftModel;

/// Door opening and flight progress (both `0..=1`) at `time`.
fn pose(time: f32) -> (f32, f32) {
    let door = (time / DOOR_SECONDS).clamp(0.0, 1.0);
    let door = door * door * (3.0 - 2.0 * door);
    (door, drift_progress(time - DOOR_SECONDS))
}

fn door_position(leaf: &HangarDoor, open: f32) -> Vec3 {
    leaf.closed
        + leaf_shift(leaf.slide, open, leaf.out)
        + leaf.out * leaf.lift * (open * 6.0).min(1.0)
}

type Carriers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static CatalogModelRoot>,
        Option<&'static ViewerShip>,
        Option<&'static FleetShipLodState>,
    ),
    Without<Hangar>,
>;

pub(crate) fn attach_hangars(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    carriers: Carriers,
) {
    for (carrier, catalog, viewer, fleet) in &carriers {
        let Some(asset_id) = shown_asset_id(catalog, viewer, fleet) else {
            continue;
        };
        let bays = hangar_bays(asset_id);
        if bays.is_empty() {
            continue;
        }
        commands.entity(carrier).insert(Hangar::default());
        // All bays open together.
        for leaf in bays.iter().flat_map(|bay| &bay.leaves) {
            let mut door = commands.spawn((
                ChildOf(carrier),
                HangarDoor {
                    closed: leaf.closed,
                    slide: leaf.slide,
                    out: leaf.out,
                    lift: leaf.lift,
                },
                Transform::from_translation(leaf.closed).with_rotation(leaf.turn),
                Visibility::Inherited,
            ));
            if let Some(server) = &server {
                door.insert(WorldAssetRoot(
                    server.load(GltfAssetLabel::Scene(0).from_asset(leaf.model)),
                ));
            }
        }
        for spec in &bays {
            commands.spawn((
                ChildOf(carrier),
                HangarCraft {
                    cradle: spec.cradle,
                    travel: spec.travel,
                },
                Transform::from_translation(spec.cradle)
                    .with_rotation(Quat::from_rotation_y(spec.yaw)),
                Visibility::Inherited,
            ));
        }
    }
}

/// Load the craft standing on its gear.
fn spawn_craft(commands: &mut Commands, server: Option<&AssetServer>, craft: Entity) {
    let model = commands
        .spawn((
            ChildOf(craft),
            HangarCraftModel,
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    if let Some(server) = server {
        let scene = |path: &'static str| {
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path)))
        };
        commands.entity(model).with_children(|ship| {
            ship.spawn((
                Transform::default(),
                Visibility::Inherited,
                scene(SCOUT_HULL),
            ));
            ship.spawn((
                Transform::from_xyz(0.0, 1.2, -3.3),
                Visibility::Inherited,
                scene(SCOUT_COCKPIT),
            ));
        });
    }
    spawn_gear(commands, server, model, SCOUT, true);
}

/// Thrust of a craft entering or leaving a dock (design.md §4.9): leaving, the
/// ventral nozzles push it out; docking, the dorsal ones push it in and the
/// ventral ones brake it.  Later station docks use the same rule.  Out of a
/// flank bay the stern nozzles push it, back in the bow nozzles do.
fn dock_thrust(launching: bool, sideways: bool) -> Thrusting {
    let pair = |x: f32, y: f32, z: f32| [Vec3::new(-x, y, z), Vec3::new(x, y, z)];
    let (from, to, exhaust) = if sideways {
        (pair(1.15, 0.0, 12.6), pair(1.15, -0.4, -12.5), Vec3::Z)
    } else {
        (pair(2.5, -1.8, 3.0), pair(2.0, 1.9, 5.0), Vec3::NEG_Y)
    };
    if launching {
        Thrusting::new(from, to, exhaust, 0.7)
    } else {
        Thrusting::new(to, from, -exhaust, 0.7)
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
    server: Option<Res<AssetServer>>,
    mut hangars: Query<(&mut Hangar, &Children)>,
    mut doors: Query<(&HangarDoor, &mut Transform), Without<HangarCraft>>,
    mut craft: Query<(&HangarCraft, &mut Transform, Option<&Children>), Without<HangarDoor>>,
    mut models: Query<Option<&mut LandingGear>, With<HangarCraftModel>>,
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
                transform.translation = door_position(leaf, door);
            } else if let Ok((ship, mut transform, parts)) = craft.get_mut(child) {
                transform.translation = ship.cradle + ship.travel * flight;
                if starts {
                    let sideways = ship.travel.x != 0.0;
                    commands
                        .entity(child)
                        .insert(dock_thrust(hangar.open, sideways));
                } else if !hangar.open && hangar.time <= DOOR_SECONDS {
                    commands.entity(child).remove::<Thrusting>();
                }
                let loaded = parts
                    .into_iter()
                    .flatten()
                    .copied()
                    .find(|&part| models.contains(part));
                match loaded {
                    Some(model) if hangar.time <= 0.0 => commands.entity(model).despawn(),
                    Some(model) => {
                        // The gear goes in once the craft has left the floor.
                        if let Ok(Some(mut gear)) = models.get_mut(model) {
                            gear.extended = flight < 0.02;
                        }
                    }
                    None if hangar.time > 0.0 => {
                        spawn_craft(&mut commands, server.as_deref(), child);
                    }
                    None => {}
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
    use crate::ship_layouts::SHIP_LAYOUTS;
    use std::time::Duration;

    /// Scout bounds with gear down.
    const LOW: Vec3 = Vec3::new(-13.3, -3.3, -14.8);
    const HIGH: Vec3 = Vec3::new(13.3, 3.8, 13.5);

    #[test]
    fn doors_are_fully_open_before_the_craft_moves() {
        assert_eq!(pose(0.0), (0.0, 0.0));
        assert_eq!(pose(DOOR_SECONDS), (1.0, 0.0));
        assert_eq!(pose(TOTAL_SECONDS), (1.0, 1.0));
    }

    #[test]
    fn a_scout_fits_each_bay_and_leaves_through_the_open_door() {
        let mut bays = 0;
        for ship in SHIP_LAYOUTS {
            for (bay, spec) in ship.bays.iter().zip(hangar_bays(ship.asset_id)) {
                bays += 1;
                let turn = Quat::from_rotation_y(spec.yaw);
                let (a, b) = (turn * LOW, turn * HIGH);
                let (low, high) = (spec.cradle + a.min(b), spec.cradle + a.max(b));
                let end = spec.cradle + spec.travel;
                match *bay {
                    Bay::Deck { centre } => {
                        assert!(low.x > centre.x - 18.0 && high.x < centre.x + 18.0);
                        assert!(low.z > centre.z - 35.0 && high.z < centre.z + 35.0);
                        assert!(low.y > centre.y - DECK_DEPTH && high.y < centre.y);
                        // Above the stacked deck leaves.
                        assert!(end.y + LOW.y > centre.y + 1.8, "{}", ship.asset_id);
                    }
                    Bay::Flank { side, centre } => {
                        assert!(low.z > centre.z - 35.0 && high.z < centre.z + 35.0);
                        assert!(low.y > centre.y && high.y < centre.y + 16.0);
                        let inner = centre.x - side * 36.0;
                        assert!(low.x > centre.x.min(inner) && high.x < centre.x.max(inner));
                        let (a, b) = (turn * LOW, turn * HIGH);
                        let nearest = (end + a.min(b)).x * side;
                        let nearest = nearest.min((end + a.max(b)).x * side);
                        assert!(nearest > centre.x * side, "still in the bay");
                    }
                }
            }
        }
        assert_eq!(bays, 2 + 1 + 1 + 2 + 4 + 8);
        let amboss = hangar_bays("ship.concept.01.werft");
        assert_eq!(amboss.len(), 1);
        let spec = &amboss[0];
        assert!(spec.cradle.y + spec.travel.y + LOW.y > AMBOSS_DECK + 1.8);
    }

    #[test]
    fn open_doors_leave_the_openings_free() {
        for ship in SHIP_LAYOUTS {
            for (bay, spec) in ship.bays.iter().zip(hangar_bays(ship.asset_id)) {
                for leaf in &spec.leaves {
                    let door = HangarDoor {
                        closed: leaf.closed,
                        slide: leaf.slide,
                        out: leaf.out,
                        lift: leaf.lift,
                    };
                    let open = door_position(&door, 1.0);
                    match *bay {
                        // Leaves are 9 wide, the opening 36.
                        Bay::Deck { centre } => assert!((open.x - centre.x).abs() >= 22.4),
                        // Halves are 8 high, the opening 16.
                        Bay::Flank { centre, .. } => {
                            assert!(
                                open.y + 4.0 <= centre.y + 0.01 || open.y - 4.0 >= centre.y + 15.99
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_craft_shows_thrust_and_is_unloaded_once_docked() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let carrier = world
            .spawn((
                ViewerShip("ship.concept.28.sturmgeleit"),
                Transform::default(),
            ))
            .id();
        let attach = world.register_system(attach_hangars);
        world.run_system(attach).unwrap();
        let animate = world.register_system(animate_hangars);
        let gear = world.register_system(crate::landing_gear::animate_landing_gear);
        let run = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system(animate).unwrap();
            world.run_system(gear).unwrap();
        };
        let craft = |world: &mut World| {
            world
                .query::<(&HangarCraft, Option<&Thrusting>)>()
                .iter(world)
                .map(|(craft, thrust)| (craft.travel.signum().x, thrust.map(Thrusting::exhaust)))
                .collect::<Vec<_>>()
        };
        let loaded = |world: &mut World| world.query::<&HangarCraftModel>().iter(world).count();
        run(&mut world, 0.1);
        assert_eq!(loaded(&mut world), 0, "nothing in the closed bays");
        assert_eq!(craft(&mut world).len(), 4);

        toggle_hangar(&mut world, carrier);
        run(&mut world, 1.0);
        assert_eq!(loaded(&mut world), 4);
        assert!(craft(&mut world).iter().all(|(_, thrust)| thrust.is_none()));
        run(&mut world, TOTAL_SECONDS);
        // Stern nozzles push the craft out, nose first.
        assert!(craft(&mut world).iter().all(|c| c.1 == Some(Vec3::Z)));
        toggle_hangar(&mut world, carrier);
        run(&mut world, 1.0);
        assert!(craft(&mut world).iter().all(|c| c.1 == Some(Vec3::NEG_Z)));
        run(&mut world, TOTAL_SECONDS);
        assert!(craft(&mut world).iter().all(|c| c.1.is_none()), "landed");
        assert_eq!(loaded(&mut world), 0, "docked ships are unloaded");
    }

    #[test]
    fn door_and_craft_assets_exist() {
        for path in [DOOR, FLANK_DOOR, SCOUT_HULL, SCOUT_COCKPIT] {
            let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/runtime")
                .join(path);
            assert!(full.is_file(), "missing asset {}", full.display());
        }
    }
}
