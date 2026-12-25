use crate::logging::LogBuffer;
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::{FontSize, Justify, LineBreak, TextLayout},
    ui::Pressed,
    ui_widgets::{Activate, ActivateOnPress, Button, observe},
};

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);

#[derive(Resource, Default)]
pub(crate) struct SettingsState {
    pub(crate) open: bool,
    status: String,
}

#[derive(Component)]
struct SettingsWindow;

#[derive(Component)]
struct SettingsStatus;

#[derive(Component)]
struct SettingsAction;

#[derive(Component)]
struct OpenSettingsButton;

#[derive(Component)]
struct ExportLogsButton;

#[derive(Component)]
struct CloseSettingsButton;

pub(crate) struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsState>()
            .add_systems(Startup, spawn_settings)
            .add_systems(
                Update,
                (sync_settings_window, update_settings_buttons).chain(),
            );
    }
}

fn spawn_settings(
    mut commands: Commands,
    buffer: Res<LogBuffer>,
    mut state: ResMut<SettingsState>,
) {
    let mut menu_node = button_node(148.0, 56.0);
    menu_node.position_type = PositionType::Absolute;
    menu_node.top = px(16);
    menu_node.right = px(16);
    commands.spawn((
        OpenSettingsButton,
        ActivateOnPress,
        observe(open_settings),
        action_button("MENU", menu_node),
    ));

    let status = format!(
        "{} Eintraege im Puffer | {} verworfen",
        buffer.len(),
        buffer.dropped()
    );
    state.status = status.clone();
    commands.spawn((
        SettingsWindow,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.005, 0.01, 0.02, 0.9)),
        Pickable::default(),
        ZIndex(20),
        children![(
            Node {
                width: px(540.0),
                max_width: percent(90),
                padding: UiRect::all(px(24)),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
            Pickable::default(),
            children![
                text("EINSTELLUNGEN", 30.0),
                text(
                    "Logging: Navpoint TRACE | Bevy-Standardfilter | 50.000 / 16 MiB",
                    17.0
                ),
                (
                    SettingsStatus,
                    Node {
                        width: percent(100),
                        min_height: px(72),
                        ..default()
                    },
                    text(&status, 16.0),
                ),
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(16),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![
                        (
                            ExportLogsButton,
                            ActivateOnPress,
                            observe(export_logs),
                            action_button("LOG EXPORTIEREN", button_node(250.0, 64.0)),
                        ),
                        (
                            CloseSettingsButton,
                            ActivateOnPress,
                            observe(close_settings),
                            action_button("SCHLIESSEN", button_node(180.0, 64.0)),
                        ),
                    ],
                ),
            ],
        )],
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
        TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
    )
}

fn button_node(width: f32, height: f32) -> Node {
    Node {
        width: px(width),
        height: px(height),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(12)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn action_button(label: &str, node: Node) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        SettingsAction,
        node,
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 19.0)],
    )
}

fn open_settings(
    _activate: On<Activate>,
    mut state: ResMut<SettingsState>,
    buffer: Res<LogBuffer>,
) {
    state.open = true;
    state.status = format!(
        "{} Eintraege im Puffer | {} verworfen\nExport als .log-Datei im App-Datenverzeichnis.",
        buffer.len(),
        buffer.dropped()
    );
    bevy::log::info!(
        target: "navpoint::settings",
        retained = buffer.len() as u64,
        dropped = buffer.dropped(),
        "Settings opened"
    );
}

fn close_settings(_activate: On<Activate>, mut state: ResMut<SettingsState>) {
    state.open = false;
    bevy::log::info!(target: "navpoint::settings", "Settings closed");
}

fn export_logs(_activate: On<Activate>, buffer: Res<LogBuffer>, mut state: ResMut<SettingsState>) {
    bevy::log::info!(target: "navpoint::settings", "Log export requested");
    match buffer.export() {
        Ok(path) => {
            state.status = format!("Export erfolgreich:\n{}", path.display());
            bevy::log::info!(
                target: "navpoint::settings",
                path = ?path,
                "Log export succeeded"
            );
        }
        Err(error) => {
            state.status = format!("Export fehlgeschlagen:\n{error}");
            bevy::log::error!(
                target: "navpoint::settings",
                error = ?error,
                "Log export failed"
            );
        }
    }
}

fn sync_settings_window(
    state: Res<SettingsState>,
    mut windows: Query<&mut Node, With<SettingsWindow>>,
    mut statuses: Query<&mut Text, With<SettingsStatus>>,
) {
    for mut node in &mut windows {
        node.display = if state.open {
            Display::Flex
        } else {
            Display::None
        };
    }
    if state.is_changed() && state.open {
        for mut text in &mut statuses {
            **text = state.status.clone();
        }
    }
}

fn update_settings_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<SettingsAction>>,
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
