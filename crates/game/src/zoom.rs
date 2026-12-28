//! Zoom der Sektor-Kamera: begrenzter Abstandsfaktor plus freigegebene
//! Touch-/Maus-Buttons zum Rein- und Rauszoomen.
//!
//! Der Faktor skaliert den festen Chase-Kamera-Offset aus
//! [`crate::screens::camera_transform`] vollständig, behält also Blickwinkel
//! und Zielpunkt bei. Die Buttons sind wie alle Aktionen release-aktiviert und
//! reagieren nur im Sektor-Screen bei geschlossenem Settings-Modal.

use crate::{
    AppScreen,
    settings::SettingsState,
    settings_store::{MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::{FontSize, Justify, LineBreak, TextLayout},
    ui::Pressed,
    ui_widgets::{Activate, Button},
};

pub(crate) const ZOOM_IN_FACTOR: f32 = 0.8;
pub(crate) const ZOOM_OUT_FACTOR: f32 = 1.25;
pub(crate) const MIN_ZOOM_FACTOR: f32 = 0.4;
pub(crate) const MAX_ZOOM_FACTOR: f32 = 2.5;
pub(crate) const DEFAULT_ZOOM_FACTOR: f32 = 1.0;
const ZOOM_BUTTON_SIZE: f32 = 54.0;
const ZOOM_BUTTON_LABEL: f32 = 24.0;
const ZOOM_PANEL_GAP: f32 = 8.0;
/// Right offset clears the compact joystick (180px) plus padding so the zoom
/// buttons sit beside the joystick instead of overlapping SAVE or DOCKEN.
const ZOOM_PANEL_RIGHT_OFFSET: f32 = 212.0;
const ZOOM_PANEL_BOTTOM_OFFSET: f32 = 20.0;

const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);

const ORBIT_SPEED: f32 = 1.5;
/// Raising the camera stops short of looking straight down.
const ORBIT_PITCH_MIN: f32 = -1.2;
const ORBIT_PITCH_MAX: f32 = 1.0;

/// How far the chase camera is swung around the ship (arrow keys).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct CameraOrbit {
    /// Positive looks further left.
    pub(crate) yaw: f32,
    /// Positive raises the camera.
    pub(crate) pitch: f32,
}

impl CameraOrbit {
    /// `turn` and `raise` are -1, 0 or 1.
    pub(crate) fn steer(&mut self, turn: f32, raise: f32, seconds: f32) {
        let step = ORBIT_SPEED * seconds;
        self.yaw = (self.yaw + turn * step).rem_euclid(core::f32::consts::TAU);
        self.pitch = (self.pitch + raise * step).clamp(ORBIT_PITCH_MIN, ORBIT_PITCH_MAX);
    }

    /// Swing the finished chase transform around the ship, so that the ship
    /// keeps its place on screen.
    pub(crate) fn apply(&self, mut chase: Transform, ship: Vec3, attitude: Quat) -> Transform {
        // Swung in the ship's own frame.
        let local = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch);
        let swing = attitude * local * attitude.inverse();
        chase.rotate_around(ship, swing);
        chase
    }
}

/// Arrow keys swing the sector camera, `Home` puts it back behind the ship.
pub(crate) fn read_orbit_keys(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    time: Res<Time>,
    settings: Option<Res<crate::settings::SettingsState>>,
    mut orbit: ResMut<CameraOrbit>,
) {
    let Some(keys) = keys else {
        return;
    };
    if settings.is_some_and(|settings| settings.open) {
        return;
    }
    if keys.just_pressed(KeyCode::Home) {
        *orbit = CameraOrbit::default();
    }
    let axis = |positive, negative| {
        f32::from(i8::from(keys.pressed(positive)) - i8::from(keys.pressed(negative)))
    };
    let turn = axis(KeyCode::ArrowLeft, KeyCode::ArrowRight);
    let raise = axis(KeyCode::ArrowUp, KeyCode::ArrowDown);
    if turn != 0.0 || raise != 0.0 {
        orbit.steer(turn, raise, time.delta_secs());
    }
}

/// Finite, begrenzter Abstandsfaktor der Sektor-Kamera.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct SectorCameraZoom {
    factor: f32,
}

impl Default for SectorCameraZoom {
    fn default() -> Self {
        Self {
            factor: DEFAULT_ZOOM_FACTOR,
        }
    }
}

impl SectorCameraZoom {
    pub(crate) fn factor(&self) -> f32 {
        self.factor
    }

    pub(crate) fn zoom_in(&mut self) {
        self.zoom_by(ZOOM_IN_FACTOR);
    }

    pub(crate) fn zoom_out(&mut self) {
        self.zoom_by(ZOOM_OUT_FACTOR);
    }

    /// Multipliziere den Faktor; nicht endliche oder nicht positive Werte
    /// werden ignoriert, das Ergebnis wird begrenzt.
    pub(crate) fn zoom_by(&mut self, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let current = if self.factor.is_finite() {
            self.factor
        } else {
            DEFAULT_ZOOM_FACTOR
        };
        let zoomed = current * factor;
        self.factor = if zoomed.is_finite() {
            zoomed.clamp(MIN_ZOOM_FACTOR, MAX_ZOOM_FACTOR)
        } else {
            DEFAULT_ZOOM_FACTOR
        };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZoomRequest {
    In,
    Out,
}

#[derive(Component)]
pub(crate) struct ZoomPanel;

#[derive(Component)]
struct ZoomButton;

#[derive(Component)]
struct ZoomAction(ZoomRequest);

#[derive(Component)]
struct ZoomScaledText(f32);

#[derive(Component, Clone, Copy)]
struct ZoomScaledNode {
    size: f32,
}

pub(crate) struct CameraZoomPlugin;

impl Plugin for CameraZoomPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SectorCameraZoom>()
            .init_resource::<CameraOrbit>()
            .add_observer(activate_zoom_button)
            .add_systems(Startup, spawn_zoom_ui)
            .add_systems(
                Update,
                (apply_zoom_scale, sync_zoom_visibility, update_zoom_buttons).chain(),
            );
    }
}

fn scaled(value: f32) -> f32 {
    value.clamp(MIN_UI_SCALE, MAX_UI_SCALE)
}

fn text(value: &str, size: f32, scale: f32) -> impl Bundle {
    (
        ZoomScaledText(size),
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size * scale),
            ..default()
        },
        TextColor(TEXT),
        TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
        Pickable::IGNORE,
    )
}

fn zoom_button(request: ZoomRequest, label: &str, scale: f32) -> impl Bundle {
    (
        ZoomButton,
        ZoomAction(request),
        Button,
        Hovered::default(),
        Pickable::default(),
        ZoomScaledNode {
            size: ZOOM_BUTTON_SIZE,
        },
        Node {
            width: px(ZOOM_BUTTON_SIZE * scale),
            height: px(ZOOM_BUTTON_SIZE * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, ZOOM_BUTTON_LABEL, scale)],
    )
}

/// Placed horizontally to the left of the touch joystick so it stays clear of
/// the action panel (top-right), DOCKEN button, and joystick.
fn zoom_panel_node(scale: f32) -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        bottom: px(ZOOM_PANEL_BOTTOM_OFFSET * scale),
        right: px(ZOOM_PANEL_RIGHT_OFFSET * scale),
        flex_direction: FlexDirection::Row,
        column_gap: px(ZOOM_PANEL_GAP * scale),
        ..default()
    }
}

fn spawn_zoom_ui(mut commands: Commands, user: Res<UserSettings>) {
    let scale = scaled(user.ui_scale);
    commands.spawn((
        ZoomPanel,
        zoom_panel_node(scale),
        Pickable::IGNORE,
        ZIndex(5),
        children![
            zoom_button(ZoomRequest::In, "+", scale),
            zoom_button(ZoomRequest::Out, "-", scale),
        ],
    ));
}

/// Bevy's standard Button/Activate path emits this on release, not on press.
fn activate_zoom_button(
    activate: On<Activate>,
    buttons: Query<&ZoomAction>,
    screen: Option<Res<AppScreen>>,
    settings: Option<Res<SettingsState>>,
    mut zoom: ResMut<SectorCameraZoom>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector)
        || settings.is_some_and(|settings| settings.open)
    {
        return;
    }
    if let Ok(action) = buttons.get(activate.entity) {
        match action.0 {
            ZoomRequest::In => zoom.zoom_in(),
            ZoomRequest::Out => zoom.zoom_out(),
        }
    }
}

fn apply_zoom_scale(
    user: Res<UserSettings>,
    mut last_scale: Local<Option<f32>>,
    mut panels: Query<&mut Node, With<ZoomPanel>>,
    mut nodes: Query<(&ZoomScaledNode, &mut Node), Without<ZoomPanel>>,
    mut texts: Query<(&ZoomScaledText, &mut TextFont)>,
) {
    let scale = scaled(user.ui_scale);
    if last_scale.is_some_and(|last| last == scale) {
        return;
    }
    *last_scale = Some(scale);
    for mut panel in &mut panels {
        let display = panel.display;
        *panel = zoom_panel_node(scale);
        panel.display = display;
    }
    for (scaled_node, mut node) in &mut nodes {
        node.width = px(scaled_node.size * scale);
        node.height = px(scaled_node.size * scale);
        node.border = UiRect::all(px(2.0 * scale));
        node.border_radius = BorderRadius::all(px(12.0 * scale));
    }
    for (base_size, mut font) in &mut texts {
        font.font_size = FontSize::Px(base_size.0 * scale);
    }
}

fn sync_zoom_visibility(screen: Res<AppScreen>, mut panels: Query<&mut Node, With<ZoomPanel>>) {
    let display = if *screen == AppScreen::Sector {
        Display::Flex
    } else {
        Display::None
    };
    for mut panel in &mut panels {
        if panel.display != display {
            panel.display = display;
        }
    }
}

fn update_zoom_buttons(
    screen: Res<AppScreen>,
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<ZoomButton>>,
) {
    if *screen != AppScreen::Sector {
        return;
    }
    for (hovered, pressed, mut color) in &mut buttons {
        let next = if pressed {
            BUTTON_PRESSED
        } else if hovered.get() {
            BUTTON_HOVERED
        } else {
            BUTTON
        };
        if color.0 != next {
            color.0 = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens;
    use bevy::{
        camera::NormalizedRenderTarget,
        picking::{
            backend::HitData,
            events::{PointerClick, PointerPress, PointerRelease},
            pointer::{Location, PointerId},
        },
        ui_widgets::ButtonPlugin,
    };
    use navpoint_simulation::{Heading, Position};
    use std::time::Duration;
    #[test]
    fn zoom_factor_is_finite_and_clamped() {
        let mut zoom = SectorCameraZoom::default();
        assert_eq!(zoom.factor(), DEFAULT_ZOOM_FACTOR);
        zoom.zoom_in();
        assert_eq!(zoom.factor(), DEFAULT_ZOOM_FACTOR * ZOOM_IN_FACTOR);
        for _ in 0..64 {
            zoom.zoom_in();
        }
        assert_eq!(zoom.factor(), MIN_ZOOM_FACTOR);
        for _ in 0..64 {
            zoom.zoom_out();
        }
        assert_eq!(zoom.factor(), MAX_ZOOM_FACTOR);
        zoom.zoom_by(f32::NAN);
        zoom.zoom_by(0.0);
        zoom.zoom_by(f32::NEG_INFINITY);
        assert_eq!(zoom.factor(), MAX_ZOOM_FACTOR);
        zoom.factor = f32::NAN;
        zoom.zoom_in();
        assert_eq!(zoom.factor(), DEFAULT_ZOOM_FACTOR * ZOOM_IN_FACTOR);
    }

    #[test]
    fn orbit_swings_around_the_ship_and_keeps_its_distance() {
        let ship = Vec3::new(10.0, 5.0, -20.0);
        let chase = screens::camera_transform(ship, Heading::new(0.0, 0.0), 1.0);
        let mut orbit = CameraOrbit::default();
        orbit.steer(1.0, 0.0, 1.0);
        let turned = orbit.apply(chase, ship, Quat::IDENTITY);
        assert!(
            (turned.translation.distance(ship) - chase.translation.distance(ship)).abs() < 1e-3
        );
        assert!(turned.forward().x < -0.5, "left arrow looks to the left");

        orbit = CameraOrbit::default();
        orbit.steer(0.0, 1.0, 0.5);
        assert!(orbit.apply(chase, ship, Quat::IDENTITY).translation.y > chase.translation.y);
        orbit.steer(0.0, -1.0, 10.0);
        assert_eq!(orbit.pitch, ORBIT_PITCH_MIN);
        assert!(orbit.apply(chase, ship, Quat::IDENTITY).translation.y < ship.y);
    }

    #[test]
    fn camera_transform_scales_the_chase_offset_completely() {
        let position = Position(Vec3::new(50.0, -20.0, 130.0));
        let heading = Heading::new(0.6, 0.2);
        let normal = screens::camera_transform(position.0, heading, DEFAULT_ZOOM_FACTOR);
        let near = screens::camera_transform(position.0, heading, 0.5);
        let close = |a: Vec3, b: Vec3| a.distance(b) < 1e-3;
        assert!(close(
            near.translation,
            position.0 + (normal.translation - position.0) * 0.5
        ));
        assert_eq!(near.rotation, normal.rotation);
        let far = screens::camera_transform(position.0, heading, 2.0);
        assert!(close(
            far.translation,
            position.0 + (normal.translation - position.0) * 2.0
        ));
    }

    fn pointer() -> Pointer {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1100,
                    height: 700,
                },
                position: Vec2::ZERO,
            },
        )
    }

    fn hit(camera: Entity) -> HitData {
        HitData {
            camera,
            depth: 0.0,
            position: None,
            normal: None,
            extra: None,
        }
    }

    fn zoom_button_entity(world: &mut World, request: ZoomRequest) -> Entity {
        let mut query = world.query::<(Entity, &ZoomAction)>();
        query
            .iter(world)
            .find_map(|(entity, action)| (action.0 == request).then_some(entity))
            .expect("zoom button should be spawned")
    }

    fn press(world: &mut World, entity: Entity) {
        let camera = world.spawn_empty().id();
        world.trigger(PointerPress {
            entity,
            pointer: pointer(),
            button: PointerButton::Primary,
            hit: hit(camera),
            count: 1,
        });
    }

    fn click(world: &mut World, entity: Entity) {
        let camera = world.spawn_empty().id();
        let pointer = pointer();
        world.trigger(PointerClick {
            entity,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit(camera),
            duration: Duration::from_millis(10),
            count: 1,
        });
        world.trigger(PointerRelease {
            entity,
            pointer,
            button: PointerButton::Primary,
            hit: hit(camera),
        });
    }

    /// Full release-activation cycle: press, one frame, then click/release
    /// and one more frame, exactly like the HUD button tests.
    fn activate(app: &mut App, entity: Entity) {
        press(app.world_mut(), entity);
        app.update();
        click(app.world_mut(), entity);
        app.update();
    }

    #[test]
    fn zoom_buttons_activate_on_release_only_in_the_sector_screen() {
        let mut app = App::new();
        app.add_plugins(ButtonPlugin)
            .add_plugins(CameraZoomPlugin)
            .init_resource::<UserSettings>()
            .insert_resource(AppScreen::Sector)
            .init_resource::<SettingsState>();
        app.update();
        let zoom_in = zoom_button_entity(app.world_mut(), ZoomRequest::In);
        let zoom_out = zoom_button_entity(app.world_mut(), ZoomRequest::Out);
        assert_eq!(
            app.world().resource::<SectorCameraZoom>().factor(),
            DEFAULT_ZOOM_FACTOR
        );

        press(app.world_mut(), zoom_in);
        app.update();
        // Activation happens on release, not on press.
        assert_eq!(
            app.world().resource::<SectorCameraZoom>().factor(),
            DEFAULT_ZOOM_FACTOR
        );
        click(app.world_mut(), zoom_in);
        app.update();
        assert_eq!(
            app.world().resource::<SectorCameraZoom>().factor(),
            DEFAULT_ZOOM_FACTOR * ZOOM_IN_FACTOR
        );
        activate(&mut app, zoom_out);
        activate(&mut app, zoom_out);
        assert_eq!(
            app.world().resource::<SectorCameraZoom>().factor(),
            ZOOM_IN_FACTOR * ZOOM_OUT_FACTOR * ZOOM_OUT_FACTOR
        );

        // Outside the sector screen and with an open settings modal the
        // buttons must stay inert.
        *app.world_mut().resource_mut::<AppScreen>() = AppScreen::MainMenu;
        activate(&mut app, zoom_in);
        assert_eq!(
            app.world().resource::<SectorCameraZoom>().factor(),
            ZOOM_IN_FACTOR * ZOOM_OUT_FACTOR * ZOOM_OUT_FACTOR
        );
        *app.world_mut().resource_mut::<AppScreen>() = AppScreen::Sector;
        app.world_mut().resource_mut::<SettingsState>().open = true;
        activate(&mut app, zoom_in);
        assert_eq!(
            app.world().resource::<SectorCameraZoom>().factor(),
            ZOOM_IN_FACTOR * ZOOM_OUT_FACTOR * ZOOM_OUT_FACTOR
        );
    }
}
