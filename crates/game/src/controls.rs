use crate::settings::SettingsState;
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
use navpoint_simulation::{ControlInput, DockedTo, PlayerShip};

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const TRACK: Color = Color::srgb(0.12, 0.2, 0.28);
const THUMB: Color = Color::srgb(0.25, 0.8, 1.0);
const THUMB_ACTIVE: Color = Color::srgb(0.55, 0.9, 1.0);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);
const JOYSTICK_SIZE: f32 = 220.0;
const JOYSTICK_THUMB_SIZE: f32 = 72.0;
const JOYSTICK_TRAVEL: f32 = (JOYSTICK_SIZE - JOYSTICK_THUMB_SIZE) / 2.0;
const JOYSTICK_DEADZONE: f32 = 0.05;

#[derive(Component)]
struct ThrottleSlider;

#[derive(Component)]
struct ThrottleThumb;

#[derive(Component)]
struct ThrottleLabel;

#[derive(Component)]
struct FlightJoystick;

#[derive(Component)]
struct JoystickThumb;

#[derive(Component, Default)]
struct JoystickState {
    pointer: Option<PointerId>,
    value: Vec2,
}

#[derive(Component)]
struct ActionButton;

#[derive(Component)]
struct DockButton;

pub(crate) struct ControlPlugin;

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_controls)
            .add_observer(joystick_on_press)
            .add_observer(joystick_on_drag)
            .add_observer(joystick_on_release)
            .add_observer(joystick_on_cancel)
            .add_systems(
                Update,
                (
                    read_input,
                    update_slider,
                    update_joystick,
                    update_buttons,
                    update_dock_label,
                )
                    .chain(),
            );
    }
}

fn spawn_controls(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            padding: UiRect::all(px(16)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        children![
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(8),
                    padding: UiRect::all(px(12)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(PANEL),
                children![
                    text("GAS / BREMSE", 18.0),
                    (ThrottleLabel, text("0 %", 24.0)),
                    throttle_slider(),
                ],
            ),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(16),
                    ..default()
                },
                children![text("GIER / NICK", 18.0), dock_button(), flight_joystick()],
            ),
        ],
    ));
}

fn text(value: &str, size: f32) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(TEXT),
    )
}

fn action_button(label: &str) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        ActionButton,
        Node {
            width: px(132),
            height: px(72),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(12)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 22.0)],
    )
}

fn dock_button() -> impl Bundle {
    (
        DockButton,
        observe(dock_on_activate),
        action_button("DOCKEN"),
    )
}

fn dock_on_activate(_activate: On<Activate>, mut control: ResMut<ControlInput>) {
    control.dock_requested = true;
    bevy::log::info!(target: "navpoint::input", "Dock button activated");
}

fn flight_joystick() -> impl Bundle {
    let inset = JOYSTICK_TRAVEL;
    (
        Node {
            width: px(JOYSTICK_SIZE),
            height: px(JOYSTICK_SIZE),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(JOYSTICK_SIZE / 2.0)),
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
                width: px(JOYSTICK_THUMB_SIZE),
                height: px(JOYSTICK_THUMB_SIZE),
                border_radius: BorderRadius::all(px(JOYSTICK_THUMB_SIZE / 2.0)),
                ..default()
            },
            BackgroundColor(THUMB),
        )],
    )
}

fn throttle_slider() -> impl Bundle {
    (
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            width: px(72),
            height: px(200),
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
                Node {
                    width: px(12),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(TRACK),
            )),
            Spawn((
                Node {
                    display: Display::Flex,
                    position_type: PositionType::Absolute,
                    top: px(16),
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
                        width: px(56),
                        height: px(32),
                        position_type: PositionType::Absolute,
                        left: px(8),
                        bottom: percent(50),
                        border_radius: BorderRadius::all(px(8)),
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
    ui_scale: &UiScale,
    pointer_position: Vec2,
) -> Option<Vec2> {
    let normalized = node.normalize_point(
        *transform,
        pointer_position * target.scale_factor() / ui_scale.0,
    )?;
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
    ui_scale: Res<UiScale>,
) {
    let Ok((node, target, transform, mut state)) = joysticks.get_mut(press.entity) else {
        return;
    };
    press.propagate(false);
    if state.pointer.is_some() {
        return;
    }
    let Some(value) = joystick_point(node, target, transform, &ui_scale, press.pointer.position)
    else {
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
    ui_scale: Res<UiScale>,
) {
    let Ok((node, target, transform, mut state)) = joysticks.get_mut(drag.entity) else {
        return;
    };
    if state.pointer != Some(drag.pointer.id) {
        return;
    }
    drag.propagate(false);
    if let Some(value) = joystick_point(node, target, transform, &ui_scale, drag.pointer.position) {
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

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    sliders: Query<&SliderValue, With<ThrottleSlider>>,
    joysticks: Query<&JoystickState, With<FlightJoystick>>,
    mut control: ResMut<ControlInput>,
    mut settings: ResMut<SettingsState>,
    mut exit: MessageWriter<AppExit>,
) {
    if settings.open {
        control.throttle = 0.0;
        control.turn = 0.0;
        control.pitch = 0.0;
        control.dock_requested = false;
        if keys.just_pressed(KeyCode::Escape) {
            settings.open = false;
            bevy::log::info!(target: "navpoint::settings", "Settings closed with Escape");
        }
        return;
    }

    let forward = keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp);
    let brake = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown);
    let keyboard_throttle = match (forward, brake) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    let slider_throttle = sliders.iter().next().map_or(0.0, |value| value.0);

    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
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
    control.dock_requested |= keys.just_pressed(KeyCode::KeyE);
    if previous.throttle != control.throttle
        || previous.turn != control.turn
        || previous.pitch != control.pitch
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
    if keys.just_pressed(KeyCode::Escape) {
        bevy::log::info!(target: "navpoint::lifecycle", "Escape requested application exit");
        exit.write(AppExit::Success);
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

fn update_slider(
    sliders: Query<(&SliderValue, &SliderRange, &SliderDragState, &Hovered), With<ThrottleSlider>>,
    mut thumbs: Query<(&mut Node, &mut BackgroundColor), With<ThrottleThumb>>,
    mut labels: Query<&mut Text, With<ThrottleLabel>>,
) {
    for (value, range, drag_state, hovered) in &sliders {
        for (mut node, mut color) in &mut thumbs {
            node.bottom = percent(range.thumb_position(value.0) * 100.0);
            color.0 = if hovered.get() || drag_state.dragging {
                THUMB_ACTIVE
            } else {
                THUMB
            };
        }
        for mut label in &mut labels {
            let percentage = value.0 * 100.0;
            **label = if percentage > 0.0 {
                format!("SCHUB {percentage:.0} %")
            } else if percentage < 0.0 {
                format!("BREMSE {:.0} %", -percentage)
            } else {
                "NEUTRAL".to_string()
            };
        }
    }
}

fn update_joystick(
    joysticks: Query<&JoystickState, With<FlightJoystick>>,
    mut thumbs: Query<(&mut Node, &mut BackgroundColor), With<JoystickThumb>>,
) {
    for state in &joysticks {
        for (mut node, mut color) in &mut thumbs {
            node.left = px(JOYSTICK_TRAVEL + state.value.x * JOYSTICK_TRAVEL);
            node.top = px(JOYSTICK_TRAVEL + state.value.y * JOYSTICK_TRAVEL);
            color.0 = if state.pointer.is_some() {
                THUMB_ACTIVE
            } else {
                THUMB
            };
        }
    }
}

fn update_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<ActionButton>>,
) {
    for (hovered, pressed, mut color) in &mut buttons {
        color.0 = if pressed {
            BUTTON_PRESSED
        } else if hovered.get() {
            BUTTON_HOVERED
        } else {
            BUTTON
        };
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
        ControlInput, FlightJoystick, JOYSTICK_SIZE, JoystickState, dock_button, joystick_control,
        joystick_on_drag, joystick_on_press, joystick_on_release, merge_control,
        normalize_joystick,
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
    fn dock_button_activates_on_click_and_clears_pressed_state() {
        let mut app = App::new();
        app.init_resource::<ControlInput>()
            .add_plugins(ButtonPlugin);
        let camera = app.world_mut().spawn_empty().id();
        let button = app.world_mut().spawn(dock_button()).id();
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
            .init_resource::<UiScale>()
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
        app.world_mut().trigger(PointerPress {
            entity: joystick,
            pointer: pointer(Vec2::new(-55.0, -55.0)),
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
