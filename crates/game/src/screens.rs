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

fn initialize_sector(world: &mut World) {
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
        // The salvage station lies to port, its arm towards the start (§4.15).
        let salvage = navpoint_simulation::DockKind::Salvage;
        navpoint_simulation::spawn_dock(world, player, salvage, Vec3::new(-480.0, 0.0, 140.0));
        spawn_stations(world, player);
    }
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
    // Visuals and hardpoint views are presented by `present_sector` on the
    // first in-sector frame (the simulation bumped SectorGeneration).
    logging::log_sector_initialized(world);
}

/// The stations stand on a wide ring around the start, their bays towards -Z
/// (docs/station-design.md).  The sector grows to hold them.
fn spawn_stations(world: &mut World, player: Entity) {
    use navpoint_simulation::DockKind;
    world
        .resource_mut::<navpoint_simulation::SectorBounds>()
        .half_extents = Vec3::new(STATION_RING + 600.0, 400.0, STATION_RING + 600.0);
    let stations = [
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
    ];
    for (index, kind) in stations.into_iter().enumerate() {
        let angle = core::f32::consts::TAU * index as f32 / stations.len() as f32;
        let at = Vec3::new(angle.sin(), 0.0, -angle.cos()) * STATION_RING;
        navpoint_simulation::spawn_dock(world, player, kind, at);
    }
    // Inside the ring: the customs station behind the jumpgates, platforms on
    // the flanks, a beacon above each gate and the two other satellites.
    for (kind, at) in [
        (DockKind::SectorHq, Vec3::new(0.0, 0.0, 820.0)),
        (DockKind::PlatformLight, Vec3::new(-700.0, 0.0, 520.0)),
        (DockKind::PlatformMedium, Vec3::new(700.0, 0.0, 520.0)),
        (DockKind::PlatformHeavy, Vec3::new(750.0, 0.0, -450.0)),
        (DockKind::SatelliteRelay, Vec3::new(-250.0, 130.0, -600.0)),
        (DockKind::SatelliteSurvey, Vec3::new(250.0, 110.0, -700.0)),
        (DockKind::SatelliteBeacon, Vec3::new(-420.0, 80.0, 420.0)),
        (DockKind::SatelliteBeacon, Vec3::new(0.0, 80.0, 420.0)),
        (DockKind::SatelliteBeacon, Vec3::new(420.0, 80.0, 420.0)),
    ] {
        navpoint_simulation::spawn_dock(world, player, kind, at);
    }
}

const STATION_RING: f32 = 1_400.0;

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
