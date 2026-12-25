use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::FontSize,
    ui::Pressed,
    ui_widgets::{
        Activate, ActivateOnPress, Button, Slider, SliderDragState, SliderOrientation,
        SliderPrecision, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick, observe,
        slider_self_update,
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

#[derive(Component)]
struct ThrottleSlider;

#[derive(Component)]
struct ThrottleThumb;

#[derive(Component)]
struct ThrottleLabel;

#[derive(Component)]
struct TurnButton(f32);

#[derive(Component)]
struct PitchButton(f32);

#[derive(Component)]
struct ActionButton;

#[derive(Component)]
struct DockButton;

pub(crate) struct ControlPlugin;

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_controls).add_systems(
            Update,
            (read_input, update_slider, update_buttons, update_dock_label).chain(),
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
                    align_items: AlignItems::FlexEnd,
                    row_gap: px(16),
                    ..default()
                },
                children![
                    (
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(16),
                            ..default()
                        },
                        children![pitch_button("STEIGEN", 1.0), pitch_button("SINKEN", -1.0)],
                    ),
                    dock_button(),
                    (
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(16),
                            ..default()
                        },
                        children![turn_button("LINKS", 1.0), turn_button("RECHTS", -1.0)],
                    ),
                ],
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

fn turn_button(label: &str, direction: f32) -> impl Bundle {
    (TurnButton(direction), action_button(label))
}

fn pitch_button(label: &str, direction: f32) -> impl Bundle {
    (PitchButton(direction), action_button(label))
}

fn dock_button() -> impl Bundle {
    (
        DockButton,
        ActivateOnPress,
        observe(dock_on_activate),
        action_button("DOCKEN"),
    )
}

fn dock_on_activate(_activate: On<Activate>, mut control: ResMut<ControlInput>) {
    control.dock_requested = true;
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

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    sliders: Query<&SliderValue, With<ThrottleSlider>>,
    buttons: Query<(&TurnButton, Has<Pressed>)>,
    pitch_buttons: Query<(&PitchButton, Has<Pressed>)>,
    mut control: ResMut<ControlInput>,
    mut exit: MessageWriter<AppExit>,
) {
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
    let mut button_turn = 0.0;
    for (button, pressed) in &buttons {
        if pressed {
            button_turn += button.0;
        }
    }

    let raise = keys.pressed(KeyCode::KeyR);
    let lower = keys.pressed(KeyCode::KeyF);
    let keyboard_pitch = match (raise, lower) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    let mut button_pitch = 0.0;
    for (button, pressed) in &pitch_buttons {
        if pressed {
            button_pitch += button.0;
        }
    }

    let (throttle, turn, pitch) = merge_control(
        keyboard_throttle,
        slider_throttle,
        keyboard_turn,
        button_turn,
        keyboard_pitch,
        button_pitch,
    );
    control.throttle = throttle;
    control.turn = turn;
    control.pitch = pitch;
    control.dock_requested |= keys.just_pressed(KeyCode::KeyE);
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn merge_control(
    keyboard_throttle: f32,
    slider_throttle: f32,
    keyboard_turn: f32,
    button_turn: f32,
    keyboard_pitch: f32,
    button_pitch: f32,
) -> (f32, f32, f32) {
    let throttle = if keyboard_throttle == 0.0 {
        slider_throttle
    } else {
        keyboard_throttle
    };
    (
        throttle.clamp(-1.0, 1.0),
        (keyboard_turn + button_turn).clamp(-1.0, 1.0),
        (keyboard_pitch + button_pitch).clamp(-1.0, 1.0),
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
    use super::merge_control;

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
}
