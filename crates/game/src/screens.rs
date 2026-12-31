//! Application screens and the input barrier between them.
//!
//! The sector is deliberately initialized on the first transition to
//! [`AppScreen::Sector`].  Menu and viewer frames never call the simulation
//! boundary, and every transition clears latched input before FixedUpdate can
//! perform catch-up steps.

use crate::{
    actions::{self, ActionRequests, CommandFeedback, TargetControlState, WeaponControlState},
    controls,
    hardpoint_view::ArcViewSettings,
    logging,
    model_viewer::{self, ModelViewerState},
    settings::SettingsState,
};
use bevy::{input::mouse::MouseButton, prelude::*, ui_widgets::Activate};
use navpoint_simulation::{
    Asteroid, ControlInput, EscapePodRequestQueue, FOOD_CARGO, Heading, JumpGate, NpcShip,
    ORE_CARGO, PlayerShip, Position, ShipControlInput, ShowroomShip, Station, TestSector,
    cargo_aboard, recompute_ship_derived, spawn_game_sector, stow_cargo,
};

/// The top-level application state.  `MainMenu` is the default so constructing
/// the app cannot accidentally start the sector simulation.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    #[default]
    MainMenu,
    Sector,
    ModelViewer,
}

#[derive(Resource, Default)]
pub(crate) struct ScreenRequests {
    requested: Option<AppScreen>,
}

impl ScreenRequests {
    pub(crate) fn request(&mut self, screen: AppScreen) {
        self.requested = Some(screen);
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScreenButton(pub(crate) AppScreen);

/// The single render camera is reused by all screens.  Screen-specific systems
/// are the only writers of its transform.
#[derive(Component)]
pub(crate) struct AppCamera;

pub(crate) struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AppScreen>()
            .init_resource::<ScreenRequests>()
            // ControlInput is an input resource, not sector content.  It must
            // exist while the lazy sector is still absent.
            .init_resource::<ControlInput>()
            .add_observer(activate_screen_button)
            .add_systems(Update, sync_sector_visibility);
    }
}

pub(crate) fn in_sector(screen: Res<AppScreen>) -> bool {
    *screen == AppScreen::Sector
}

pub(crate) fn in_sector_or_viewer(screen: Res<AppScreen>) -> bool {
    matches!(*screen, AppScreen::Sector | AppScreen::ModelViewer)
}

pub(crate) fn activate_screen_button(
    activate: On<Activate>,
    buttons: Query<&ScreenButton>,
    screen: Res<AppScreen>,
    settings: Res<SettingsState>,
    mut requests: ResMut<ScreenRequests>,
) {
    if settings.open {
        return;
    }
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    if button.0 != *screen {
        requests.request(button.0);
    }
}

/// Escape retains the old application-exit behavior in the sector and menu;
/// in the viewer it returns to the menu instead.  Settings owns Escape while
/// its modal is open (see `controls::read_input`).
pub(crate) fn read_screen_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<AppScreen>,
    settings: Res<SettingsState>,
    mut requests: ResMut<ScreenRequests>,
    mut exit: MessageWriter<AppExit>,
) {
    if settings.open || !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    match *screen {
        AppScreen::ModelViewer => requests.request(AppScreen::MainMenu),
        AppScreen::MainMenu | AppScreen::Sector => {
            exit.write(AppExit::Success);
        }
    }
}

/// Apply a requested transition in PreUpdate, after picking observers and
/// before action/flight readers and before RunFixedMainLoop.
pub(crate) fn apply_screen_request(world: &mut World) {
    let next = world
        .get_resource_mut::<ScreenRequests>()
        .and_then(|mut requests| requests.requested.take());
    let Some(next) = next else {
        return;
    };
    let previous = world
        .get_resource::<AppScreen>()
        .map_or(AppScreen::MainMenu, |screen| *screen);
    if next == previous {
        return;
    }

    let had_sector = world.get_resource::<TestSector>().is_some();
    if previous == AppScreen::ModelViewer {
        model_viewer::leave_viewer(world);
    }
    if let Some(mut settings) = world.get_resource_mut::<SettingsState>() {
        settings.open = false;
    }

    neutralize_inputs(world);
    // Beams and flashes only advance in the sector; none may stay behind.
    if previous == AppScreen::Sector {
        crate::ordnance::clear_effects(world);
    }

    if next == AppScreen::Sector && !had_sector {
        initialize_sector(world);
    }
    if next == AppScreen::ModelViewer {
        model_viewer::enter_viewer(world);
    }

    // A sector that already exists is paused, not reset. Legitimate FIFO
    // commands, results and events are preserved; pending arming commands and
    // latched flight/dock input were neutralized above. The appended disarm
    // commands still execute before weapon solving on the next sector tick.
    if had_sector {
        actions::disarm_weapons(world);
    }

    if let Some(mut screen) = world.get_resource_mut::<AppScreen>() {
        *screen = next;
    }
    update_camera_for_screen(world, next);
}

pub(crate) fn initialize_sector(world: &mut World) {
    spawn_game_sector(world);
    // The playable ship is the Holk for now, to try the dock arm (§4.15).
    let player = world.resource::<TestSector>().player;
    navpoint_simulation::initialize_ship_runtime(
        world,
        player,
        &navpoint_simulation::HAULER_SHIP_CLASS,
    );
    load_starting_cargo(world);
    if let Some(at) = world
        .get::<navpoint_simulation::Position>(player)
        .map(|p| p.0)
    {
        // The dock ship waits off the starboard side (§4.14).
        let amboss = navpoint_simulation::DockKind::Amboss;
        navpoint_simulation::spawn_dock(world, player, amboss, at + Vec3::new(130.0, -20.0, 20.0));
        spawn_stations(world, player);
    }
    // The stations produce and consume from now on, order what they are short
    // of, and freighters carry it.
    world.insert_resource(navpoint_simulation::Industry::default());
    world.insert_resource(navpoint_simulation::OrderBook::default());
    navpoint_simulation::spawn_home_fleet(world);
    prepare_freighters();
    // The building ship for stations waits in the blue sector.
    navpoint_simulation::place_station(
        world,
        navpoint_simulation::DockKind::Polier,
        navpoint_simulation::BLUE_SECTOR,
        POLIER_PLACE,
        0.0,
    );
    load_building_material(world);
    // 3 stationary test ships ahead of the Scout spawn (-180, 0, 140) so
    // 360° shield absorption, collapse, recharge, and turret fire can be tested.
    navpoint_simulation::spawn_stationary_target_npc(
        world,
        &navpoint_simulation::SCOUT_SHIP_CLASS,
        Vec3::new(-225.0, 0.0, 25.0),
    );
    navpoint_simulation::spawn_stationary_target_npc(
        world,
        &navpoint_simulation::STANDARD_SHIP_CLASS,
        Vec3::new(-180.0, 0.0, 20.0),
    );
    navpoint_simulation::spawn_stationary_target_npc(
        world,
        &navpoint_simulation::HAULER_SHIP_CLASS,
        Vec3::new(-125.0, 18.0, 25.0),
    );
    // Last, so the ships above keep their places in the list.
    spawn_refinery_miners(world);
    navpoint_simulation::spawn_gas_collectors(world);
    // Visuals and hardpoint views are presented by `present_sector` on the
    // first in-sector frame (the simulation bumped SectorGeneration).
    logging::log_sector_initialized(world);
}

/// Find the ways of the freighters before they first need one, beside the game.
pub(crate) fn prepare_freighters() {
    std::thread::spawn(|| {
        navpoint_simulation::prepare_haul_plans(&navpoint_simulation::HOME_FREIGHTERS);
    });
}

/// Where the miners of the refinery start, beside the asteroid.
const REFINERY_MINER_PLACES: [Vec3; 2] =
    [Vec3::new(131.0, 10.0, -62.0), Vec3::new(-51.0, 10.0, -62.0)];

/// Two miners which bring the refinery the ore of the home asteroid.
fn spawn_refinery_miners(world: &mut World) {
    for place in REFINERY_MINER_PLACES {
        let miner = navpoint_simulation::spawn_delivery_miner(
            world,
            place,
            0,
            navpoint_simulation::DockKind::Refinery,
        );
        world.resource_mut::<TestSector>().npcs.push(miner);
    }
}

/// The stations stand on two wide rings around the start, their gates towards
/// -Z (docs/station-design.md).  They are up to 660 wide; the sector grows to
/// hold them.
fn spawn_stations(world: &mut World, player: Entity) {
    for (kind, at) in station_places() {
        navpoint_simulation::spawn_dock(world, player, kind, at);
    }
    let sector = world.resource::<TestSector>().id;
    navpoint_simulation::fit_sector_bounds(world, sector);
}

/// Where the stations of the home sector stand; the Amboss is not among them.
fn station_places() -> Vec<(navpoint_simulation::DockKind, Vec3)> {
    use navpoint_simulation::DockKind;
    let ring = |kinds: &[DockKind], radius: f32, turn: f32| {
        let count = kinds.len() as f32;
        kinds
            .iter()
            .enumerate()
            .map(|(index, &kind)| {
                let angle = core::f32::consts::TAU * (index as f32 + turn) / count;
                (kind, Vec3::new(angle.sin(), 0.0, -angle.cos()) * radius)
            })
            .collect::<Vec<_>>()
    };
    let mut places = ring(
        &[
            DockKind::Trade,
            DockKind::Refinery,
            DockKind::Exchange,
            DockKind::Industry,
            DockKind::Depot,
            DockKind::Habitat,
            DockKind::Guard,
            DockKind::Headquarters,
            DockKind::Research,
            DockKind::Farm,
            DockKind::Outfitter,
        ],
        INNER_RING,
        0.0,
    );
    places.extend(ring(
        &[
            DockKind::Chemistry,
            DockKind::Electronics,
            DockKind::Arsenal,
            DockKind::Manufactory,
            DockKind::Shipyard,
        ],
        OUTER_RING,
        0.5,
    ));
    // Inside the inner ring: the salvage station to port (§4.15), the customs
    // station behind the jumpgates, platforms on the flanks, a beacon above
    // each gate and the two other satellites.
    places.extend([
        (DockKind::Salvage, Vec3::new(-760.0, 0.0, 140.0)),
        (DockKind::SectorHq, Vec3::new(0.0, 0.0, 850.0)),
        (DockKind::PlatformLight, Vec3::new(-700.0, 0.0, 520.0)),
        (DockKind::PlatformMedium, Vec3::new(700.0, 0.0, 520.0)),
        (DockKind::PlatformHeavy, Vec3::new(750.0, 0.0, -450.0)),
        (DockKind::SatelliteRelay, Vec3::new(-250.0, 130.0, -600.0)),
        (DockKind::SatelliteSurvey, Vec3::new(250.0, 110.0, -700.0)),
        (DockKind::SatelliteBeacon, Vec3::new(-420.0, 80.0, 420.0)),
        (DockKind::SatelliteBeacon, Vec3::new(0.0, 80.0, 420.0)),
        (DockKind::SatelliteBeacon, Vec3::new(420.0, 80.0, 420.0)),
    ]);
    places
}

const INNER_RING: f32 = 1_500.0;
const OUTER_RING: f32 = 2_300.0;
/// Where the Polier stands in the blue sector.
const POLIER_PLACE: Vec3 = Vec3::new(250.0, 0.0, -150.0);
/// Building goods in the terminal of the shipyard at the start, in the order of
/// [`navpoint_simulation::BUILD_GOODS`]: enough for a Horst and a few small
/// ships.
const YARD_STOCK: [f32; 4] = [120.0, 150.0, 90.0, 60.0];
/// And aboard the player ship: a Wachboje or two satellites at the Polier.
const START_MATERIAL: [f32; 4] = [8.0, 10.0, 8.0, 4.0];

/// Goods to build with, so that building can be tried right away.
fn load_building_material(world: &mut World) {
    use navpoint_simulation::{BUILD_GOODS, CARGO_CLASSES, CargoHold, DockKind, TerminalStocks};
    let goods = |hold: &mut CargoHold, quantities: [f32; 4]| {
        for (good, quantity) in BUILD_GOODS.into_iter().zip(quantities) {
            let class = CARGO_CLASSES.iter().find(|class| class.id == good);
            let loaded = class.is_some_and(|class| hold.add(class, quantity).is_ok());
            debug_assert!(loaded, "no room for {quantity} {good}");
        }
    };
    let mut stock = CargoHold::unlimited();
    goods(&mut stock, YARD_STOCK);
    world
        .get_resource_or_init::<TerminalStocks>()
        .stocks
        .insert(
            TerminalStocks::key(navpoint_simulation::HOME_SECTOR, DockKind::Shipyard),
            stock.stacks,
        );
    let player = world.resource::<TestSector>().player;
    if let Some(mut aboard) = cargo_aboard(world, player) {
        goods(&mut aboard, START_MATERIAL);
        stow_cargo(world, player, &aboard);
    }
    recompute_ship_derived(world, player);
}

/// Some cargo, so that the cargo rule can be tried right away.
pub(crate) fn load_starting_cargo(world: &mut World) {
    let player = world.resource::<TestSector>().player;
    // Hull first, what does not fit goes into the ship's containers.
    if let Some(mut aboard) = cargo_aboard(world, player) {
        let loaded = aboard
            .add(&FOOD_CARGO, 110.0)
            .and_then(|()| aboard.add(&ORE_CARGO, 5.0));
        debug_assert!(loaded.is_ok(), "starting load must fit the ship");
        stow_cargo(world, player, &aboard);
    }
    recompute_ship_derived(world, player);
}

/// Clear latched input without resetting the sector or discarding legitimate
/// FIFO commands, results and events. Pending weapon-arming commands are
/// filtered using the same rule as the existing settings modal; persistent
/// weapon gates are handled separately by the disarm commands in
/// `apply_screen_request`.
fn neutralize_inputs(world: &mut World) {
    controls::neutralize_controls(world);

    let mut ship_inputs = world.query::<&mut ShipControlInput>();
    for mut input in ship_inputs.iter_mut(world) {
        input.0 = ControlInput::default();
    }
    if let Some(mut keys) = world.get_resource_mut::<ButtonInput<KeyCode>>() {
        keys.reset_all();
    }
    if let Some(mut buttons) = world.get_resource_mut::<ButtonInput<MouseButton>>() {
        buttons.reset_all();
    }
    if let Some(mut requests) = world.get_resource_mut::<ActionRequests>() {
        requests.items.clear();
    }
    if let Some(mut queue) = world.get_resource_mut::<EscapePodRequestQueue>() {
        queue.clear();
    }
    actions::clear_pending_weapon_arming_commands(world);
    if let Some(mut feedback) = world.get_resource_mut::<CommandFeedback>() {
        *feedback = CommandFeedback::default();
    }
    if let Some(mut targets) = world.get_resource_mut::<TargetControlState>() {
        *targets = TargetControlState::default();
    }
    if let Some(mut weapons) = world.get_resource_mut::<WeaponControlState>() {
        weapons.armed = false;
        weapons.settings_open = false;
    }
    if let Some(mut arcs) = world.get_resource_mut::<ArcViewSettings>() {
        *arcs = ArcViewSettings::default();
    }
    model_viewer::neutralize_pointers(world);
}

fn update_camera_for_screen(world: &mut World, screen: AppScreen) {
    let transform = match screen {
        AppScreen::MainMenu => Some(menu_camera_transform()),
        AppScreen::Sector => sector_camera_transform(world),
        AppScreen::ModelViewer => world
            .get_resource::<ModelViewerState>()
            .map(|state| state.camera().transform()),
    };
    let Some(transform) = transform else {
        return;
    };
    let mut cameras = world.query_filtered::<&mut Transform, With<AppCamera>>();
    for mut camera in cameras.iter_mut(world) {
        *camera = transform;
    }
}

pub(crate) fn menu_camera_transform() -> Transform {
    Transform::from_xyz(0.0, 18.0, 70.0).looking_at(Vec3::ZERO, Vec3::Y)
}

pub(crate) fn sector_camera_transform(world: &World) -> Option<Transform> {
    let sector = world.get_resource::<TestSector>()?.clone();
    let position = world.get::<Position>(sector.player)?.0;
    let heading = *world.get::<Heading>(sector.player)?;
    let zoom = world
        .get_resource::<crate::zoom::SectorCameraZoom>()
        .map_or(crate::zoom::DEFAULT_ZOOM_FACTOR, |zoom| zoom.factor());
    let chase = camera_transform(position, heading, zoom);
    let orbit = world
        .get_resource::<crate::zoom::CameraOrbit>()
        .copied()
        .unwrap_or_default();
    Some(orbit.apply(chase, position, heading.rotation()))
}

/// Chase camera: the complete rig — eye offset behind/above and the look
/// target ahead — is scaled by the [`crate::zoom::SectorCameraZoom`] factor,
/// so zooming changes only the distance, never the view direction.
pub(crate) fn camera_transform(position: Vec3, heading: Heading, zoom: f32) -> Transform {
    // The rig is fixed to the ship, so the view rolls and loops with it.
    let rotation = heading.rotation();
    let eye = position + rotation * Vec3::new(0.0, 80.0, 140.0) * zoom;
    let target = position + rotation * Vec3::new(0.0, 0.0, -50.0) * zoom;
    Transform::from_translation(eye).looking_at(target, rotation * Vec3::Y)
}

type SectorVisibilityFilter = Or<(
    With<PlayerShip>,
    With<NpcShip>,
    With<Station>,
    With<ShowroomShip>,
    With<JumpGate>,
    With<Asteroid>,
    With<crate::escape_capsules::Wreck>,
    With<navpoint_simulation::Projectile>,
    With<navpoint_simulation::Decoy>,
)>;

/// Hide the complete sector hierarchy outside the sector screen.  Hardpoint
/// views are children of these owners and therefore inherit the same gate.
fn sync_sector_visibility(
    screen: Res<AppScreen>,
    mut roots: Query<&mut Visibility, SectorVisibilityFilter>,
) {
    let visible = if *screen == AppScreen::Sector {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut roots {
        if *visibility != visible {
            *visibility = visible;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{
        CombatEvent, CombatEvents, DockKind, Docks, HOME_SECTOR, QUAY_APPROACH, QuayShip,
        SectorBounds, ShipClassId, ShipState, line_of_sight, stations_in,
    };

    /// Corners of everything a station takes up: its hit boxes and the room of
    /// every ship at every berth.
    fn footprint(kind: DockKind) -> (Vec3, Vec3) {
        let mut low = Vec3::splat(-20.0);
        let mut high = Vec3::splat(20.0);
        for b in kind.spec().hull {
            low = low.min(b.min);
            high = high.max(b.max);
        }
        for quay in kind.spec().quays {
            let ship = QuayShip::of(ShipClassId::Hauler).unwrap();
            let rest = quay.berth(ShipClassId::Hauler).unwrap().rest;
            let end = rest + Vec3::new(quay.side() * ship.bow, 0.0, 0.0);
            low = low.min(end - Vec3::splat(ship.half_width));
            high = high.max(end + Vec3::new(0.0, 0.0, QUAY_APPROACH + ship.half_width));
        }
        for berth in kind.berths() {
            low = low.min(berth.approach);
            high = high.max(berth.approach);
        }
        (low, high)
    }

    fn apart(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> bool {
        a.1.cmplt(b.0).any() || b.1.cmplt(a.0).any()
    }

    #[test]
    fn the_stations_keep_clear_of_each_other_and_of_the_start() {
        let places = station_places();
        let area = |(kind, at): (DockKind, Vec3)| {
            let (low, high) = footprint(kind);
            (at + low, at + high)
        };
        for (index, &a) in places.iter().enumerate() {
            for &b in &places[index + 1..] {
                assert!(apart(area(a), area(b)), "{a:?} overlaps {b:?}");
            }
        }
        // The start, the target ships, the asteroid and the three jumpgates.
        for (spot, room) in [
            (Vec3::new(-180.0, 0.0, 140.0), 150.0),
            (Vec3::new(-180.0, 0.0, 20.0), 120.0),
            (Vec3::new(40.0, 10.0, -10.0), 60.0),
            (Vec3::new(-420.0, 0.0, 420.0), 60.0),
            (Vec3::new(0.0, 0.0, 420.0), 60.0),
            (Vec3::new(420.0, 0.0, 420.0), 60.0),
        ] {
            let spot = (spot - Vec3::splat(room), spot + Vec3::splat(room));
            for &place in &places {
                // Beacons stand above their gates.
                if place.0 != DockKind::SatelliteBeacon {
                    assert!(apart(area(place), spot), "{place:?} crowds {spot:?}");
                }
            }
        }
    }

    /// In the sector as the game sets it up, the miners find their way to the
    /// refinery and back.
    #[test]
    fn the_refinery_miners_deliver_in_the_home_sector() {
        use navpoint_simulation::{MiningPhase, NpcMiner};
        let mut world = World::new();
        initialize_sector(&mut world);
        let miners = world
            .query::<(Entity, &NpcMiner)>()
            .iter(&world)
            .filter(|(_, miner)| miner.deliver == Some(DockKind::Refinery))
            .map(|(entity, _)| entity)
            .collect::<Vec<_>>();
        assert_eq!(miners.len(), 2);

        let mut delivered = [None; 2];
        let mut before = miners
            .iter()
            .map(|&miner| world.get::<NpcMiner>(miner).unwrap().phase)
            .collect::<Vec<_>>();
        for second in 0..600 {
            for _ in 0..60 {
                navpoint_simulation::step(&mut world);
            }
            world
                .resource_mut::<navpoint_simulation::SimulationEvents>()
                .items
                .clear();
            for (index, &miner) in miners.iter().enumerate() {
                let phase = world.get::<NpcMiner>(miner).unwrap().phase;
                if before[index] == MiningPhase::GoToSellStation
                    && phase != MiningPhase::GoToSellStation
                {
                    delivered[index].get_or_insert(second);
                }
                before[index] = phase;
            }
            if delivered.iter().all(Option::is_some) {
                break;
            }
        }
        assert!(delivered.iter().all(Option::is_some), "{delivered:?}");
        assert!(
            !world
                .resource::<navpoint_simulation::Industry>()
                .jobs
                .is_empty()
        );
    }

    #[test]
    fn the_home_sector_holds_every_station_and_leaves_the_routes_free() {
        let mut world = World::new();
        initialize_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        let docks = world.get::<Docks>(player).unwrap().sites.len();
        let stations = stations_in(&mut world, HOME_SECTOR);
        // The Polier stands in the blue sector.
        assert_eq!(stations.len() + 1, docks);
        let polier = stations_in(&mut world, navpoint_simulation::BLUE_SECTOR);
        assert_eq!(polier.len(), 1);
        assert_eq!(polier[0].kind, DockKind::Polier);
        // Every kind once; three beacons.
        for kind in DockKind::ALL {
            let count = stations.iter().filter(|s| s.kind == kind).count();
            let wanted = match kind {
                DockKind::Polier => 0,
                DockKind::SatelliteBeacon => 3,
                _ => 1,
            };
            assert_eq!(count, wanted, "{kind:?}");
        }
        let bounds = world.resource::<SectorBounds>().half_extents;
        for station in stations {
            let (low, high) = footprint(station.kind);
            let reach = (station.position + low)
                .abs()
                .max((station.position + high).abs());
            assert!(reach.cmple(bounds).all(), "{:?} {reach}", station.kind);
        }
        // The patrols of the two home NPCs.
        for (from, to) in [
            (Vec3::new(0.0, 40.0, 140.0), Vec3::new(-360.0, 40.0, 140.0)),
            (
                Vec3::new(360.0, -80.0, -220.0),
                Vec3::new(360.0, -80.0, 220.0),
            ),
        ] {
            assert!(line_of_sight(&mut world, HOME_SECTOR, from, to));
        }
        // Traders and miners fly between these stations, gates and asteroids.
        // Only the dock ship beside the start lies on a lane; they pass it.
        let lanes = [
            Vec3::new(-180.0, 0.0, 0.0),
            Vec3::new(220.0, 120.0, -160.0),
            Vec3::new(-260.0, -100.0, -280.0),
            Vec3::new(40.0, 10.0, -10.0),
            Vec3::new(-420.0, 0.0, 420.0),
            Vec3::new(0.0, 0.0, 420.0),
            Vec3::new(420.0, 0.0, 420.0),
        ];
        let fixed = stations_in(&mut world, HOME_SECTOR)
            .into_iter()
            .filter(|station| station.kind != DockKind::Amboss)
            .collect::<Vec<_>>();
        for from in lanes {
            for station in stations_in(&mut world, HOME_SECTOR) {
                assert!(!station.covers(from, 8.0), "{:?} {from}", station.kind);
            }
            for to in lanes {
                for station in &fixed {
                    assert!(
                        !station.blocks(from, to),
                        "{:?} at {} blocks {from} - {to}",
                        station.kind,
                        station.position
                    );
                }
            }
        }
    }

    #[test]
    fn the_armed_home_sector_is_not_a_battlefield() {
        let mut world = World::new();
        initialize_sector(&mut world);
        let sector = world.resource::<TestSector>().clone();
        let hulls = |world: &World| {
            sector
                .npcs
                .iter()
                .chain([&sector.player])
                // A trader may have left through a gate.
                .filter_map(|&ship| {
                    let state = world.get::<ShipState>(ship)?;
                    Some((ship, state.hull, state.hull_max))
                })
                .collect::<Vec<_>>()
        };
        for _ in 0..30 * 60 {
            navpoint_simulation::step(&mut world);
            for event in world.resource_mut::<CombatEvents>().drain() {
                assert!(
                    !matches!(
                        event,
                        CombatEvent::WeaponFired { .. } | CombatEvent::StationHostile { .. }
                    ),
                    "{event:?}"
                );
            }
        }
        assert!(hulls(&world).iter().all(|&(_, hull, max)| hull == max));
    }

    /// Ships waiting for a berth stand clear of the straight ways and the
    /// idle places of the freighters between the stations of the home sector.
    #[test]
    fn holding_places_of_the_home_sector_are_off_the_freighter_ways() {
        use navpoint_simulation::{HOME_FREIGHTERS, haul_plan, holding_points, spawn_installation};

        let mut world = World::new();
        let places = station_places();
        for &(kind, at) in &places {
            spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
        }
        let holding = places
            .iter()
            .flat_map(|&(kind, position)| {
                let station = navpoint_simulation::StationRef {
                    sector: HOME_SECTOR,
                    position,
                };
                holding_points(&mut world, station)
                    .expect("station")
                    .map(|point| (kind, point))
            })
            .collect::<Vec<_>>();
        let frames = stations_in(&mut world, HOME_SECTOR);
        let mut closest = f32::INFINITY;
        for class in HOME_FREIGHTERS {
            let size = navpoint_simulation::native_size(class);
            let waits = frames
                .iter()
                .filter(|frame| frame.kind.spec().terminal.is_some())
                .filter_map(|frame| Some(frame.world(haul_plan(frame.kind, class, size)?.far)))
                .collect::<Vec<_>>();
            for (index, &start) in waits.iter().enumerate() {
                for &end in &waits[index + 1..] {
                    let along = end - start;
                    for &(_, point) in &holding {
                        let t =
                            ((point - start).dot(along) / along.length_squared()).clamp(0.0, 1.0);
                        closest = closest.min(point.distance(start + along * t));
                    }
                }
            }
        }
        assert!(
            closest > 60.0,
            "a waiting ship is {closest} from a freighter way"
        );
    }
}
