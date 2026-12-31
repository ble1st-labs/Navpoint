use crate::{
    AppScreen,
    settings::SettingsState,
    settings_store::{MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
};
use bevy::{
    picking::{
        hover::{Hovered, PointerCaptureMap},
        pointer::PointerId,
    },
    prelude::*,
    text::FontSize,
    ui::Pressed,
    ui_widgets::{
        Activate, Button, Slider, SliderDragState, SliderOrientation, SliderPrecision, SliderRange,
        SliderStep, SliderThumb, SliderValue, TrackClick, observe, slider_self_update,
    },
};
use navpoint_simulation::{
    ControlInput, DockedTo, FreightContainer, MainDriveOff, PlayerShip, ShipState, TerminalAction,
    ThrusterInput,
};

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const TRACK: Color = Color::srgb(0.12, 0.2, 0.28);
const THUMB: Color = Color::srgb(0.25, 0.8, 1.0);
const THUMB_ACTIVE: Color = Color::srgb(0.55, 0.9, 1.0);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);
const JOYSTICK_SIZE: f32 = 180.0;
const JOYSTICK_THUMB_SIZE: f32 = 64.0;
const JOYSTICK_TRAVEL: f32 = (JOYSTICK_SIZE - JOYSTICK_THUMB_SIZE) / 2.0;
const JOYSTICK_DEADZONE: f32 = 0.05;
const THROTTLE_PANEL_WIDTH: f32 = 180.0;
const THROTTLE_WIDTH: f32 = 72.0;
const THROTTLE_HEIGHT: f32 = 136.0;
const THROTTLE_TRACK_WIDTH: f32 = 12.0;
const THROTTLE_THUMB_WIDTH: f32 = 56.0;
const THROTTLE_THUMB_HEIGHT: f32 = 30.0;
// Match the absolute track inset to the thumb height so visual and drag travel agree.
const THROTTLE_TRACK_TOP: f32 = THROTTLE_THUMB_HEIGHT;
const THROTTLE_THUMB_INSET: f32 = 8.0;
const DOCK_BUTTON_WIDTH: f32 = 132.0;
const DOCK_BUTTON_HEIGHT: f32 = 52.0;
const TERMINAL_BUTTON_WIDTH: f32 = 84.0;
const CONTROL_BORDER: f32 = 2.0;
const CONTROL_RADIUS: f32 = 12.0;
const CONTROLS_PADDING: f32 = 16.0;
const PANEL_PADDING: f32 = 12.0;

#[derive(Component)]
pub(crate) struct ThrottleSlider;

#[derive(Component)]
struct ThrottleThumb;

#[derive(Component)]
struct ThrottleLabel;

#[derive(Component)]
pub(crate) struct FlightJoystick;

#[derive(Component)]
struct JoystickThumb;

#[derive(Component, Default)]
pub(crate) struct JoystickState {
    pointer: Option<PointerId>,
    value: Vec2,
}

#[derive(Component)]
struct ActionButton;

#[derive(Component)]
struct DockButton;

#[derive(Component)]
struct DriveButton;

/// Full-width button below the throttle slider.
#[derive(Component)]
struct PanelButton;

#[derive(Component)]
struct CargoButton;

#[derive(Component)]
struct PickupButton;

#[derive(Component)]
struct SalvageButton;

/// The buttons of a freight terminal, shown only next to one.
#[derive(Component)]
struct TerminalRow;

#[derive(Component, Clone, Copy)]
struct TerminalButton(TerminalAction);

/// A button of the terminal row, scaled with it.
#[derive(Component)]
struct TerminalSized;

#[derive(Component)]
struct ControlsRoot;

#[derive(Component)]
struct ThrottlePanel;

#[derive(Component)]
struct JoystickPanel;

#[derive(Component)]
struct JoystickLabel;

#[derive(Component)]
struct ThrottleTrack;

#[derive(Component)]
struct ThrottleThumbTrack;

#[derive(Component)]
struct ScaledText(f32);

type ControlNodeData = (
    &'static mut Node,
    Has<ControlsRoot>,
    Has<ThrottlePanel>,
    Has<JoystickPanel>,
    Has<ThrottleSlider>,
    Has<ThrottleTrack>,
    Has<ThrottleThumbTrack>,
    Has<ThrottleThumb>,
    Has<FlightJoystick>,
    Has<JoystickThumb>,
    Has<DockButton>,
    Has<PanelButton>,
    Has<TerminalSized>,
);

pub(crate) struct ControlPlugin;

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_controls)
            .add_observer(joystick_on_press)
            .add_observer(joystick_on_drag)
            .add_observer(joystick_on_release)
            .add_observer(joystick_on_cancel)
            .add_systems(Update, sync_controls_visibility)
            .add_systems(
                Update,
                (
                    apply_control_scale,
                    update_joystick_label,
                    update_slider,
                    update_joystick,
                    update_buttons,
                    update_dock_label,
                    update_drive_label,
                    update_cargo_label,
                    update_salvage_label,
                    update_terminal_row,
                )
                    .chain()
                    .run_if(crate::screens::in_sector),
            );
    }
}

fn adaptive_vertical_spacing(scale: f32) -> f32 {
    let compactness = ((scale - 1.0) / 0.25).clamp(0.0, 1.0);
    CONTROLS_PADDING * scale * (1.0 - 0.75 * compactness)
}

fn spawn_controls(mut commands: Commands, user: Res<UserSettings>) {
    let scale = user.ui_scale;
    commands.spawn((
        ControlsRoot,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            padding: UiRect::axes(
                px(CONTROLS_PADDING * scale),
                px(adaptive_vertical_spacing(scale)),
            ),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        children![
            (
                ThrottlePanel,
                Node {
                    width: px(THROTTLE_PANEL_WIDTH * scale),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(8.0 * scale),
                    padding: UiRect::all(px(PANEL_PADDING * scale)),
                    border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
                    ..default()
                },
                BackgroundColor(PANEL),
                children![
                    text("GAS / BREMSE", 18.0, scale),
                    (ThrottleLabel, text("0 %", 24.0, scale)),
                    throttle_slider(scale),
                    drive_button(scale),
                    cargo_button(scale),
                    pickup_button(scale),
                    salvage_button(scale),
                ],
            ),
            (
                JoystickPanel,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(adaptive_vertical_spacing(scale)),
                    ..default()
                },
                children![
                    (JoystickLabel, text("GIER / NICK", 18.0, scale)),
                    terminal_row(scale),
                    dock_button(scale),
                    flight_joystick(scale),
                ],
            ),
        ],
    ));
}

fn sync_controls_visibility(
    screen: Res<AppScreen>,
    mut roots: Query<&mut Node, With<ControlsRoot>>,
) {
    let display = if *screen == AppScreen::Sector {
        Display::Flex
    } else {
        Display::None
    };
    for mut root in &mut roots {
        if root.display != display {
            root.display = display;
        }
    }
}

fn text(value: &str, size: f32, scale: f32) -> impl Bundle {
    (
        ScaledText(size),
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size * scale),
            ..default()
        },
        TextColor(TEXT),
    )
}

fn action_button(label: &str, scale: f32) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        ActionButton,
        Node {
            width: px(DOCK_BUTTON_WIDTH * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 22.0, scale)],
    )
}

fn drive_button(scale: f32) -> impl Bundle {
    (
        DriveButton,
        PanelButton,
        ActionButton,
        Button,
        Hovered::default(),
        observe(drive_on_activate),
        Node {
            width: px((THROTTLE_PANEL_WIDTH - 2.0 * PANEL_PADDING) * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("ANTRIEB AN", 16.0, scale)],
    )
}

fn cargo_button(scale: f32) -> impl Bundle {
    (
        CargoButton,
        PanelButton,
        ActionButton,
        Button,
        Hovered::default(),
        observe(cargo_on_activate),
        Node {
            width: px((THROTTLE_PANEL_WIDTH - 2.0 * PANEL_PADDING) * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("CONTAINER ABDOCKEN", 14.0, scale)],
    )
}

/// Only shown while the ship holds containers and has places left.
fn pickup_button(scale: f32) -> impl Bundle {
    (
        PickupButton,
        PanelButton,
        ActionButton,
        Button,
        Hovered::default(),
        observe(pickup_on_activate),
        Node {
            display: Display::None,
            width: px((THROTTLE_PANEL_WIDTH - 2.0 * PANEL_PADDING) * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("CONTAINER DAZUHOLEN", 13.0, scale)],
    )
}

fn pickup_on_activate(_: On<Activate>, mut commands: Commands) {
    commands.queue(crate::cargo_containers::pick_up_player_containers);
}

fn terminal_row(scale: f32) -> impl Bundle {
    (
        TerminalRow,
        // The board button in a row of its own keeps the whole narrow enough
        // to stay clear of the panels in the middle.
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4.0),
            ..default()
        },
        children![
            board_button(scale),
            (
                Node {
                    column_gap: px(4.0),
                    ..default()
                },
                children![
                    terminal_button(TerminalAction::HandOut, "AUSGEBEN", scale),
                    terminal_button(TerminalAction::Fill, "FUELLEN", scale),
                    terminal_button(TerminalAction::Empty, "LEEREN", scale),
                ],
            ),
        ],
    )
}

fn terminal_button(action: TerminalAction, label: &str, scale: f32) -> impl Bundle {
    (
        TerminalButton(action),
        TerminalSized,
        ActionButton,
        Button,
        Hovered::default(),
        observe(terminal_on_activate),
        Node {
            width: px(TERMINAL_BUTTON_WIDTH * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 13.0, scale)],
    )
}

/// Opens the order board; the button carries the action of its key.
fn board_button(scale: f32) -> impl Bundle {
    (
        crate::actions::M2Action::BoardToggle,
        TerminalSized,
        ActionButton,
        Button,
        Hovered::default(),
        Node {
            width: px(TERMINAL_BUTTON_WIDTH * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("BRETT F1", 13.0, scale)],
    )
}

fn terminal_on_activate(
    activate: On<Activate>,
    buttons: Query<&TerminalButton>,
    mut commands: Commands,
) {
    if let Ok(&TerminalButton(action)) = buttons.get(activate.entity) {
        commands.queue(move |world: &mut World| {
            crate::freight_terminal::request_terminal(world, action);
        });
    }
}

fn update_terminal_row(
    view: Option<Res<crate::freight_terminal::TerminalView>>,
    mut rows: Query<&mut Node, With<TerminalRow>>,
) {
    let shown = view.is_some_and(|view| view.0.is_some());
    let display = if shown { Display::Flex } else { Display::None };
    for mut node in &mut rows {
        if node.display != display {
            node.display = display;
        }
    }
}

fn salvage_button(scale: f32) -> impl Bundle {
    (
        SalvageButton,
        PanelButton,
        ActionButton,
        Button,
        Hovered::default(),
        observe(salvage_on_activate),
        Node {
            width: px((THROTTLE_PANEL_WIDTH - 2.0 * PANEL_PADDING) * scale),
            height: px(DOCK_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(CONTROL_RADIUS * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("KAPSEL BERGEN", 14.0, scale)],
    )
}

fn cargo_on_activate(_: On<Activate>, mut commands: Commands) {
    commands.queue(crate::cargo_containers::toggle_player_containers);
}

fn toggle_main_drive(commands: &mut Commands, player: Entity, off: bool) {
    if off {
        commands.entity(player).remove::<MainDriveOff>();
    } else {
        commands.entity(player).insert(MainDriveOff);
    }
}

fn drive_on_activate(
    _: On<Activate>,
    mut commands: Commands,
    players: Query<(Entity, Has<MainDriveOff>), With<PlayerShip>>,
) {
    for (player, off) in &players {
        toggle_main_drive(&mut commands, player, off);
    }
}

fn salvage_on_activate(_: On<Activate>, mut commands: Commands) {
    commands.queue(crate::salvage_pod::toggle_player_salvage);
}

fn update_salvage_label(
    players: Query<Option<&navpoint_simulation::SalvagePod>, With<PlayerShip>>,
    buttons: Query<&Children, With<SalvageButton>>,
    mut texts: Query<&mut Text>,
) {
    let pod = players.iter().next().flatten();
    let label = crate::salvage_pod::action_label(pod).to_uppercase();
    for children in &buttons {
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child)
                && text.as_str() != label
            {
                **text = label.clone();
            }
        }
    }
}

fn update_cargo_label(
    players: Query<(Entity, &ShipState), With<PlayerShip>>,
    containers: Query<&FreightContainer>,
    buttons: Query<&Children, With<CargoButton>>,
    mut pickups: Query<&mut Node, With<PickupButton>>,
    mut texts: Query<&mut Text>,
) {
    let Some((player, state)) = players.iter().next() else {
        return;
    };
    let held = crate::cargo_containers::action_state(player, containers.iter());
    let label = crate::cargo_containers::action_label(held).to_uppercase();
    for children in &buttons {
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child)
                && text.as_str() != label
            {
                **text = label.clone();
            }
        }
    }
    let more = crate::cargo_containers::can_pick_up(player, state.class.id, containers.iter());
    let display = if more { Display::Flex } else { Display::None };
    for mut node in &mut pickups {
        if node.display != display {
            node.display = display;
        }
    }
}

fn update_drive_label(
    players: Query<Has<MainDriveOff>, With<PlayerShip>>,
    buttons: Query<&Children, With<DriveButton>>,
    mut texts: Query<&mut Text>,
) {
    let off = players.iter().next().unwrap_or(false);
    let label = if off { "NUR DUESEN" } else { "ANTRIEB AN" };
    for children in &buttons {
        for &child in children {
            if let Ok(mut text) = texts.get_mut(child)
                && text.as_str() != label
            {
                **text = label.to_string();
            }
        }
    }
}

fn dock_button(scale: f32) -> impl Bundle {
    (
        DockButton,
        observe(dock_on_activate),
        action_button("DOCKEN", scale),
    )
}

fn dock_on_activate(
    _activate: On<Activate>,
    mut control: ResMut<ControlInput>,
    screen: Option<Res<AppScreen>>,
    settings: Option<Res<SettingsState>>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector)
        || settings.is_some_and(|settings| settings.open)
    {
        return;
    }
    control.dock_requested = true;
    bevy::log::info!(target: "navpoint::input", "Dock button activated");
}

fn flight_joystick(scale: f32) -> impl Bundle {
    let inset = JOYSTICK_TRAVEL * scale;
    (
        Node {
            width: px(JOYSTICK_SIZE * scale),
            height: px(JOYSTICK_SIZE * scale),
            border: UiRect::all(px(CONTROL_BORDER * scale)),
            border_radius: BorderRadius::all(px(JOYSTICK_SIZE * scale / 2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(BORDER),
        FlightJoystick,
        JoystickState::default(),
        Pickable::default(),
        Hovered::default(),
        children![(
            JoystickThumb,
            Node {
                position_type: PositionType::Absolute,
                left: px(inset),
                top: px(inset),
                width: px(JOYSTICK_THUMB_SIZE * scale),
                height: px(JOYSTICK_THUMB_SIZE * scale),
                border_radius: BorderRadius::all(px(JOYSTICK_THUMB_SIZE * scale / 2.0)),
                ..default()
            },
            BackgroundColor(THUMB),
        )],
    )
}

fn throttle_slider(scale: f32) -> impl Bundle {
    (
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            width: px(THROTTLE_WIDTH * scale),
            height: px(THROTTLE_HEIGHT * scale),
            ..default()
        },
        ThrottleSlider,
        Hovered::default(),
        Slider {
            track_click: TrackClick::Snap,
            orientation: SliderOrientation::Vertical,
        },
        SliderValue(0.0),
        SliderRange::new(-1.0, 1.0),
        SliderStep(0.1),
        SliderPrecision(2),
        observe(slider_self_update),
        Children::spawn((
            Spawn((
                ThrottleTrack,
                Node {
                    width: px(THROTTLE_TRACK_WIDTH * scale),
                    border_radius: BorderRadius::all(px(THROTTLE_TRACK_WIDTH * scale / 2.0)),
                    ..default()
                },
                BackgroundColor(TRACK),
            )),
            Spawn((
                ThrottleThumbTrack,
                Node {
                    display: Display::Flex,
                    position_type: PositionType::Absolute,
                    top: px(THROTTLE_TRACK_TOP * scale),
                    bottom: px(0),
                    left: px(0),
                    right: px(0),
                    ..default()
                },
                children![(
                    ThrottleThumb,
                    SliderThumb,
                    Node {
                        display: Display::Flex,
                        width: px(THROTTLE_THUMB_WIDTH * scale),
                        height: px(THROTTLE_THUMB_HEIGHT * scale),
                        position_type: PositionType::Absolute,
                        left: px(THROTTLE_THUMB_INSET * scale),
                        bottom: percent(50),
                        border_radius: BorderRadius::all(px(THROTTLE_THUMB_INSET * scale)),
                        ..default()
                    },
                    BackgroundColor(THUMB),
                )],
            )),
        )),
    )
}

fn joystick_point(
    node: &ComputedNode,
    target: &ComputedUiRenderTargetInfo,
    transform: &UiGlobalTransform,
    pointer_position: Vec2,
) -> Option<Vec2> {
    let normalized = node.normalize_point(*transform, pointer_position * target.scale_factor())?;
    Some(normalize_joystick(normalized * 2.0))
}

fn normalize_joystick(value: Vec2) -> Vec2 {
    let length = value.length();
    if length <= JOYSTICK_DEADZONE {
        Vec2::ZERO
    } else if length > 1.0 {
        value / length
    } else {
        value
    }
}

fn joystick_control(value: Vec2) -> (f32, f32) {
    let value = normalize_joystick(value);
    (-value.x, -value.y)
}

fn joystick_on_press(
    mut press: On<PointerPress>,
    mut joysticks: Query<
        (
            &ComputedNode,
            &ComputedUiRenderTargetInfo,
            &UiGlobalTransform,
            &mut JoystickState,
        ),
        With<FlightJoystick>,
    >,
    mut capture_map: ResMut<PointerCaptureMap>,
    screen: Option<Res<AppScreen>>,
    settings: Option<Res<SettingsState>>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector)
        || settings.is_some_and(|settings| settings.open)
    {
        return;
    }
    let Ok((node, target, transform, mut state)) = joysticks.get_mut(press.entity) else {
        return;
    };
    press.propagate(false);
    if state.pointer.is_some() {
        return;
    }
    let Some(value) = joystick_point(node, target, transform, press.pointer.position) else {
        return;
    };
    state.pointer = Some(press.pointer.id);
    state.value = value;
    capture_map.capture(press.pointer.id, press.entity, press.hit.clone());
}

fn joystick_on_drag(
    mut drag: On<PointerDrag>,
    mut joysticks: Query<
        (
            &ComputedNode,
            &ComputedUiRenderTargetInfo,
            &UiGlobalTransform,
            &mut JoystickState,
        ),
        With<FlightJoystick>,
    >,
    screen: Option<Res<AppScreen>>,
    settings: Option<Res<SettingsState>>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector)
        || settings.is_some_and(|settings| settings.open)
    {
        return;
    }
    let Ok((node, target, transform, mut state)) = joysticks.get_mut(drag.entity) else {
        return;
    };
    if state.pointer != Some(drag.pointer.id) {
        return;
    }
    drag.propagate(false);
    if let Some(value) = joystick_point(node, target, transform, drag.pointer.position) {
        state.value = value;
    }
}

fn joystick_on_release(
    mut release: On<PointerRelease>,
    mut joysticks: Query<&mut JoystickState, With<FlightJoystick>>,
    mut capture_map: ResMut<PointerCaptureMap>,
) {
    let Ok(mut state) = joysticks.get_mut(release.entity) else {
        return;
    };
    if state.pointer == Some(release.pointer.id) {
        release.propagate(false);
        state.pointer = None;
        state.value = Vec2::ZERO;
        capture_map.release(release.pointer.id);
    }
}

fn joystick_on_cancel(
    mut cancel: On<PointerCancel>,
    mut joysticks: Query<&mut JoystickState, With<FlightJoystick>>,
    mut capture_map: ResMut<PointerCaptureMap>,
) {
    let Ok(mut state) = joysticks.get_mut(cancel.entity) else {
        return;
    };
    if state.pointer == Some(cancel.pointer.id) {
        cancel.propagate(false);
        state.pointer = None;
        state.value = Vec2::ZERO;
        capture_map.release(cancel.pointer.id);
    }
}

/// Capture flight/dock input once per frame.  This runs in the ordered
/// PreUpdate input chain (see `InputPipelinePlugin`), after picking observers
/// and before `RunFixedMainLoop`, so the modal neutralization below always
/// reaches the fixed steps of the same frame.  It is never added to
/// FixedUpdate: `just_pressed` readers belong to the variable-rate frame.
pub(crate) fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    sliders: Query<&SliderValue, With<ThrottleSlider>>,
    joysticks: Query<&JoystickState, With<FlightJoystick>>,
    mut control: ResMut<ControlInput>,
    mut settings: ResMut<SettingsState>,
    screen: Option<Res<AppScreen>>,
) {
    if settings.open {
        *control = ControlInput::default();
        if keys.just_pressed(KeyCode::Escape) {
            settings.open = false;
            bevy::log::info!(target: "navpoint::settings", "Settings closed with Escape");
        }
        return;
    }
    if screen.is_some_and(|screen| *screen != AppScreen::Sector) {
        *control = ControlInput::default();
        return;
    }

    // With Shift held the flight keys command the manoeuvring thrusters.
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let forward = keys.pressed(KeyCode::KeyW);
    let brake = keys.pressed(KeyCode::KeyS);
    let keyboard_throttle = match (forward, brake) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    let slider_throttle = sliders.iter().next().map_or(0.0, |value| value.0);

    let left = keys.pressed(KeyCode::KeyA);
    let right = keys.pressed(KeyCode::KeyD);
    let keyboard_turn = match (left, right) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };

    let raise = keys.pressed(KeyCode::KeyR);
    let lower = keys.pressed(KeyCode::KeyF);
    let keyboard_pitch = match (raise, lower) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    let (joystick_turn, joystick_pitch) = joysticks
        .iter()
        .next()
        .map_or((0.0, 0.0), |state| joystick_control(state.value));

    let (keyboard_throttle, keyboard_turn, keyboard_pitch) = if shift {
        (0.0, 0.0, 0.0)
    } else {
        (keyboard_throttle, keyboard_turn, keyboard_pitch)
    };
    let (throttle, turn, pitch) = merge_control(
        keyboard_throttle,
        slider_throttle,
        keyboard_turn,
        joystick_turn,
        keyboard_pitch,
        joystick_pitch,
    );
    let previous = *control;
    control.throttle = throttle;
    control.turn = turn;
    control.pitch = pitch;
    // `,` rolls to port, `.` to starboard.
    control.roll = if shift {
        0.0
    } else {
        f32::from(i8::from(keys.pressed(KeyCode::Comma)) - i8::from(keys.pressed(KeyCode::Period)))
    };
    control.dock_requested |= keys.just_pressed(KeyCode::KeyE);
    if previous.throttle != control.throttle
        || previous.turn != control.turn
        || previous.pitch != control.pitch
        || previous.roll != control.roll
        || previous.dock_requested != control.dock_requested
    {
        bevy::log::trace!(
            target: "navpoint::input",
            throttle = control.throttle,
            turn = control.turn,
            pitch = control.pitch,
            dock_requested = control.dock_requested,
            "Control input changed"
        );
    }
}

/// Shift + W/S, A/D, R/F: thrust forwards/back, left/right, up/down.
pub(crate) fn read_thruster_keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    screen: Option<Res<AppScreen>>,
    players: Query<(Entity, Has<MainDriveOff>), With<PlayerShip>>,
) {
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    let shift =
        in_sector && (keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight));
    let axis = |positive: KeyCode, negative: KeyCode| {
        let held = |key| shift && keys.pressed(key);
        f32::from(i8::from(held(positive)) - i8::from(held(negative)))
    };
    let input = ThrusterInput {
        surge: axis(KeyCode::KeyW, KeyCode::KeyS),
        strafe: axis(KeyCode::KeyD, KeyCode::KeyA),
        lift: axis(KeyCode::KeyR, KeyCode::KeyF),
    };
    for (player, off) in &players {
        commands.entity(player).insert(input);
        if in_sector && keys.just_pressed(KeyCode::KeyV) {
            toggle_main_drive(&mut commands, player, off);
        }
    }
}

/// Reset M1/M2 control widgets as well as the legacy input resource.  This is
/// called by the screen barrier, including when a pointer is still held during
/// a transition.
pub(crate) fn neutralize_controls(world: &mut World) {
    if let Some(mut control) = world.get_resource_mut::<ControlInput>() {
        *control = ControlInput::default();
    }
    let mut joysticks = world.query::<&mut JoystickState>();
    for mut state in joysticks.iter_mut(world) {
        state.pointer = None;
        state.value = Vec2::ZERO;
    }
    let sliders = world
        .query_filtered::<Entity, With<ThrottleSlider>>()
        .iter(world)
        .collect::<Vec<_>>();
    for entity in sliders {
        // SliderValue is an immutable component in Bevy 0.20; replacement via
        // entity_mut is the supported way to reset it outside slider observers.
        world.entity_mut(entity).insert(SliderValue(0.0));
    }
}

fn merge_control(
    keyboard_throttle: f32,
    slider_throttle: f32,
    keyboard_turn: f32,
    joystick_turn: f32,
    keyboard_pitch: f32,
    joystick_pitch: f32,
) -> (f32, f32, f32) {
    let throttle = if keyboard_throttle == 0.0 {
        slider_throttle
    } else {
        keyboard_throttle
    };
    (
        throttle.clamp(-1.0, 1.0),
        (keyboard_turn + joystick_turn).clamp(-1.0, 1.0),
        (keyboard_pitch + joystick_pitch).clamp(-1.0, 1.0),
    )
}

fn apply_control_scale(
    user: Res<UserSettings>,
    mut last_scale: Local<Option<f32>>,
    mut nodes: Query<ControlNodeData>,
    mut texts: Query<(&ScaledText, &mut TextFont)>,
) {
    let scale = user.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
    if last_scale.is_some_and(|last| last == scale) {
        return;
    }
    *last_scale = Some(scale);

    for (
        mut node,
        is_root,
        is_throttle_panel,
        is_joystick_panel,
        is_throttle,
        is_track,
        is_thumb_track,
        is_throttle_thumb,
        is_joystick,
        is_joystick_thumb,
        is_dock_button,
        is_panel_button,
        is_terminal_button,
    ) in &mut nodes
    {
        if is_terminal_button {
            node.width = px(TERMINAL_BUTTON_WIDTH * scale);
            node.height = px(DOCK_BUTTON_HEIGHT * scale);
            node.border = UiRect::all(px(CONTROL_BORDER * scale));
            node.border_radius = BorderRadius::all(px(CONTROL_RADIUS * scale));
        }
        if is_panel_button {
            node.width = px((THROTTLE_PANEL_WIDTH - 2.0 * PANEL_PADDING) * scale);
            node.height = px(DOCK_BUTTON_HEIGHT * scale);
            node.border = UiRect::all(px(CONTROL_BORDER * scale));
            node.border_radius = BorderRadius::all(px(CONTROL_RADIUS * scale));
        }
        if is_root {
            node.padding = UiRect::axes(
                px(CONTROLS_PADDING * scale),
                px(adaptive_vertical_spacing(scale)),
            );
        }
        if is_throttle_panel {
            node.width = px(THROTTLE_PANEL_WIDTH * scale);
            node.row_gap = px(8.0 * scale);
            node.padding = UiRect::all(px(PANEL_PADDING * scale));
            node.border_radius = BorderRadius::all(px(CONTROL_RADIUS * scale));
        }
        if is_joystick_panel {
            node.row_gap = px(adaptive_vertical_spacing(scale));
        }
        if is_throttle {
            node.width = px(THROTTLE_WIDTH * scale);
            node.height = px(THROTTLE_HEIGHT * scale);
        }
        if is_track {
            node.width = px(THROTTLE_TRACK_WIDTH * scale);
            node.border_radius = BorderRadius::all(px(THROTTLE_TRACK_WIDTH * scale / 2.0));
        }
        if is_thumb_track {
            node.top = px(THROTTLE_TRACK_TOP * scale);
        }
        if is_throttle_thumb {
            node.width = px(THROTTLE_THUMB_WIDTH * scale);
            node.height = px(THROTTLE_THUMB_HEIGHT * scale);
            node.left = px(THROTTLE_THUMB_INSET * scale);
            node.border_radius = BorderRadius::all(px(THROTTLE_THUMB_INSET * scale));
        }
        if is_joystick {
            node.width = px(JOYSTICK_SIZE * scale);
            node.height = px(JOYSTICK_SIZE * scale);
            node.border = UiRect::all(px(CONTROL_BORDER * scale));
            node.border_radius = BorderRadius::all(px(JOYSTICK_SIZE * scale / 2.0));
        }
        if is_joystick_thumb {
            node.left = px(JOYSTICK_TRAVEL * scale);
            node.top = px(JOYSTICK_TRAVEL * scale);
            node.width = px(JOYSTICK_THUMB_SIZE * scale);
            node.height = px(JOYSTICK_THUMB_SIZE * scale);
            node.border_radius = BorderRadius::all(px(JOYSTICK_THUMB_SIZE * scale / 2.0));
        }
        if is_dock_button {
            node.width = px(DOCK_BUTTON_WIDTH * scale);
            node.height = px(DOCK_BUTTON_HEIGHT * scale);
            node.border = UiRect::all(px(CONTROL_BORDER * scale));
            node.border_radius = BorderRadius::all(px(CONTROL_RADIUS * scale));
        }
    }
    for (base_size, mut font) in &mut texts {
        font.font_size = FontSize::Px(base_size.0 * scale);
    }
}

fn update_joystick_label(mut labels: Query<&mut Node, With<JoystickLabel>>) {
    // Keep the heading hidden so the right-hand controls never collide with
    // the top bar or action panel on compact phone landscape screens.
    for mut node in &mut labels {
        if node.display != Display::None {
            node.display = Display::None;
        }
    }
}

fn update_slider(
    sliders: Query<(&SliderValue, &SliderRange, &SliderDragState, &Hovered), With<ThrottleSlider>>,
    mut thumbs: Query<(&mut Node, &mut BackgroundColor), With<ThrottleThumb>>,
    mut labels: Query<&mut Text, With<ThrottleLabel>>,
) {
    for (value, range, drag_state, hovered) in &sliders {
        let bottom = percent(range.thumb_position(value.0) * 100.0);
        let next_color = if hovered.get() || drag_state.dragging {
            THUMB_ACTIVE
        } else {
            THUMB
        };
        for (mut node, mut color) in &mut thumbs {
            if node.bottom != bottom {
                node.bottom = bottom;
            }
            if color.0 != next_color {
                color.0 = next_color;
            }
        }
        let percentage = value.0 * 100.0;
        let next_label = if percentage > 0.0 {
            format!("SCHUB {percentage:.0} %")
        } else if percentage < 0.0 {
            format!("BREMSE {:.0} %", -percentage)
        } else {
            "NEUTRAL".to_string()
        };
        for mut label in &mut labels {
            if label.as_str() != next_label {
                **label = next_label.clone();
            }
        }
    }
}

fn update_joystick(
    joysticks: Query<&JoystickState, With<FlightJoystick>>,
    user: Res<UserSettings>,
    mut thumbs: Query<(&mut Node, &mut BackgroundColor), With<JoystickThumb>>,
) {
    let travel = JOYSTICK_TRAVEL * user.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
    for state in &joysticks {
        let left = px(travel + state.value.x * travel);
        let top = px(travel + state.value.y * travel);
        let next_color = if state.pointer.is_some() {
            THUMB_ACTIVE
        } else {
            THUMB
        };
        for (mut node, mut color) in &mut thumbs {
            if node.left != left {
                node.left = left;
            }
            if node.top != top {
                node.top = top;
            }
            if color.0 != next_color {
                color.0 = next_color;
            }
        }
    }
}

fn update_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<ActionButton>>,
) {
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

fn update_dock_label(
    players: Query<Option<&DockedTo>, With<PlayerShip>>,
    buttons: Query<&Children, With<DockButton>>,
    mut texts: Query<&mut Text>,
) {
    let docked = players.iter().next().is_some_and(|docked| docked.is_some());
    for children in &buttons {
        let Ok(mut text) = texts.get_mut(children[0]) else {
            continue;
        };
        **text = if docked {
            "UNDOCKEN".to_string()
        } else {
            "DOCKEN".to_string()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ControlInput, ControlsRoot, DOCK_BUTTON_WIDTH, DockButton, FlightJoystick, JOYSTICK_SIZE,
        JoystickLabel, JoystickPanel, JoystickState, MAX_UI_SCALE, MIN_UI_SCALE, ScaledText,
        THROTTLE_HEIGHT, THROTTLE_PANEL_WIDTH, THROTTLE_THUMB_HEIGHT, THROTTLE_TRACK_TOP,
        THROTTLE_WIDTH, ThrottlePanel, ThrottleSlider, UserSettings, apply_control_scale,
        dock_button, joystick_control, joystick_on_drag, joystick_on_press, joystick_on_release,
        merge_control, normalize_joystick, update_joystick_label,
    };
    use bevy::{
        camera::NormalizedRenderTarget,
        picking::{
            backend::HitData,
            events::PointerClick,
            hover::PointerCaptureMap,
            pointer::{Location, PointerId},
        },
        prelude::*,
        text::FontSize,
        ui::Pressed,
        ui_widgets::ButtonPlugin,
    };

    #[test]
    fn touch_and_keyboard_inputs_are_merged() {
        assert_eq!(
            merge_control(0.0, -0.5, 0.0, 1.0, 0.0, 1.0),
            (-0.5, 1.0, 1.0)
        );
        assert_eq!(
            merge_control(1.0, -0.5, -1.0, 1.0, 1.0, -1.0),
            (1.0, 0.0, 0.0)
        );
        assert_eq!(
            merge_control(0.0, 2.0, 0.0, 2.0, 0.0, -2.0),
            (1.0, 1.0, -1.0)
        );
    }

    #[test]
    fn control_scale_changes_nodes_without_changing_global_ui_scale() {
        assert_eq!(THROTTLE_TRACK_TOP, THROTTLE_THUMB_HEIGHT);
        let mut app = App::new();
        app.insert_resource(UserSettings {
            ui_scale: MAX_UI_SCALE,
            show_fps: false,
        })
        .init_resource::<UiScale>()
        .add_systems(Update, (apply_control_scale, update_joystick_label).chain());
        let joystick = app
            .world_mut()
            .spawn((FlightJoystick, Node::default()))
            .id();
        let throttle = app
            .world_mut()
            .spawn((ThrottleSlider, Node::default()))
            .id();
        let throttle_panel = app.world_mut().spawn((ThrottlePanel, Node::default())).id();
        let dock = app.world_mut().spawn((DockButton, Node::default())).id();
        let root = app.world_mut().spawn((ControlsRoot, Node::default())).id();
        let panel = app.world_mut().spawn((JoystickPanel, Node::default())).id();
        let axis_label = app.world_mut().spawn((JoystickLabel, Node::default())).id();
        let label = app
            .world_mut()
            .spawn((ScaledText(22.0), TextFont::default()))
            .id();

        app.update();

        assert_eq!(app.world().resource::<UiScale>().0, 1.0);
        assert_eq!(
            app.world().entity(joystick).get::<Node>().unwrap().width,
            px(JOYSTICK_SIZE * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(throttle).get::<Node>().unwrap().width,
            px(THROTTLE_WIDTH * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(throttle).get::<Node>().unwrap().height,
            px(THROTTLE_HEIGHT * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world()
                .entity(throttle_panel)
                .get::<Node>()
                .unwrap()
                .width,
            px(THROTTLE_PANEL_WIDTH * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(dock).get::<Node>().unwrap().width,
            px(DOCK_BUTTON_WIDTH * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(root).get::<Node>().unwrap().padding.top,
            px(5.0)
        );
        assert_eq!(
            app.world().entity(panel).get::<Node>().unwrap().row_gap,
            px(5.0)
        );
        assert_eq!(
            app.world()
                .entity(axis_label)
                .get::<Node>()
                .unwrap()
                .display,
            Display::None
        );
        assert_eq!(
            app.world()
                .entity(label)
                .get::<TextFont>()
                .unwrap()
                .font_size,
            FontSize::Px(22.0 * MAX_UI_SCALE)
        );

        app.world_mut().resource_mut::<UserSettings>().ui_scale = MIN_UI_SCALE;
        app.update();
        assert_eq!(app.world().resource::<UiScale>().0, 1.0);
        assert_eq!(
            app.world().entity(joystick).get::<Node>().unwrap().width,
            px(JOYSTICK_SIZE * MIN_UI_SCALE)
        );
        assert_eq!(
            app.world()
                .entity(throttle_panel)
                .get::<Node>()
                .unwrap()
                .width,
            px(THROTTLE_PANEL_WIDTH * MIN_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(root).get::<Node>().unwrap().padding.top,
            px(12.0)
        );
        assert_eq!(
            app.world().entity(panel).get::<Node>().unwrap().row_gap,
            px(12.0)
        );
        assert_eq!(
            app.world()
                .entity(axis_label)
                .get::<Node>()
                .unwrap()
                .display,
            Display::None
        );
    }

    #[test]
    fn dock_button_activates_on_click_and_clears_pressed_state() {
        let mut app = App::new();
        app.init_resource::<ControlInput>()
            .add_plugins(ButtonPlugin);
        let camera = app.world_mut().spawn_empty().id();
        let button = app.world_mut().spawn(dock_button(1.0)).id();
        let pointer = pointer(Vec2::ZERO);

        app.world_mut().trigger(PointerPress {
            entity: button,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit(camera),
            count: 1,
        });
        app.update();

        assert!(!app.world().resource::<ControlInput>().dock_requested);
        assert!(app.world().entity(button).contains::<Pressed>());

        app.world_mut().trigger(PointerClick {
            entity: button,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit(camera),
            duration: core::time::Duration::from_millis(10),
            count: 1,
        });
        app.world_mut().trigger(PointerRelease {
            entity: button,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit(camera),
        });
        app.update();

        assert!(app.world().resource::<ControlInput>().dock_requested);
        assert!(!app.world().entity(button).contains::<Pressed>());
    }

    #[test]
    fn joystick_axes_match_the_previous_direction_buttons() {
        assert_eq!(joystick_control(Vec2::new(-1.0, 0.0)), (1.0, 0.0));
        assert_eq!(joystick_control(Vec2::new(0.0, -1.0)), (0.0, 1.0));
        assert_eq!(joystick_control(Vec2::new(1.0, 0.0)), (-1.0, 0.0));
        assert_eq!(joystick_control(Vec2::new(0.0, 1.0)), (0.0, -1.0));
        assert_eq!(joystick_control(Vec2::ZERO), (0.0, 0.0));
    }

    #[test]
    fn joystick_has_a_deadzone_and_a_radial_limit() {
        assert_eq!(normalize_joystick(Vec2::new(0.01, 0.0)), Vec2::ZERO);
        assert_eq!(normalize_joystick(Vec2::new(2.0, 0.0)), Vec2::X);
        let diagonal = normalize_joystick(Vec2::new(2.0, 2.0));
        assert!((diagonal.length() - 1.0).abs() < 0.0001);
    }

    fn pointer(position: Vec2) -> Pointer {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1100,
                    height: 700,
                },
                position,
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

    fn joystick_app() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<PointerCaptureMap>()
            .add_observer(joystick_on_press)
            .add_observer(joystick_on_drag)
            .add_observer(joystick_on_release);
        let camera = app.world_mut().spawn_empty().id();
        let node = ComputedNode {
            size: Vec2::splat(JOYSTICK_SIZE),
            ..default()
        };
        let joystick = app
            .world_mut()
            .spawn((
                FlightJoystick,
                JoystickState::default(),
                node,
                ComputedUiRenderTargetInfo::default(),
                UiGlobalTransform::default(),
            ))
            .id();
        (app, joystick, camera)
    }

    #[test]
    fn press_drag_and_release_update_and_reset_the_joystick() {
        let (mut app, joystick, camera) = joystick_app();
        let half_radius = JOYSTICK_SIZE * 0.25;
        app.world_mut().trigger(PointerPress {
            entity: joystick,
            pointer: pointer(Vec2::new(-half_radius, -half_radius)),
            button: PointerButton::Primary,
            hit: hit(camera),
            count: 1,
        });
        {
            let state = app.world().entity(joystick).get::<JoystickState>().unwrap();
            assert_eq!(state.pointer, Some(PointerId::Mouse));
            assert_eq!(state.value, Vec2::new(-0.5, -0.5));
        }
        assert!(
            app.world()
                .resource::<PointerCaptureMap>()
                .get(&PointerId::Mouse)
                .is_some()
        );

        app.world_mut().trigger(PointerDrag {
            entity: joystick,
            pointer: pointer(Vec2::new(110.0, 0.0)),
            button: PointerButton::Primary,
            distance: Vec2::new(165.0, 55.0),
            delta: Vec2::new(165.0, 55.0),
        });
        assert_eq!(
            app.world()
                .entity(joystick)
                .get::<JoystickState>()
                .unwrap()
                .value,
            Vec2::X
        );

        app.world_mut().trigger(PointerRelease {
            entity: joystick,
            pointer: pointer(Vec2::new(110.0, 0.0)),
            button: PointerButton::Primary,
            hit: hit(camera),
        });
        {
            let state = app.world().entity(joystick).get::<JoystickState>().unwrap();
            assert_eq!(state.pointer, None);
            assert_eq!(state.value, Vec2::ZERO);
        }
        assert!(
            app.world()
                .resource::<PointerCaptureMap>()
                .get(&PointerId::Mouse)
                .is_none()
        );
    }
}
