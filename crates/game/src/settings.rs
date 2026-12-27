use crate::{
    AppScreen,
    actions::{ActionRequests, M2Action},
    logging::{LogBuffer, fps_smoothed},
    screens::ScreenButton,
    settings_store::{self, MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
};
use bevy::{
    diagnostic::DiagnosticsStore,
    picking::hover::Hovered,
    prelude::*,
    text::{FontSize, Justify, LineBreak, TextLayout},
    ui::Pressed,
    ui_widgets::{
        Activate, Button, Slider, SliderOrientation, SliderPrecision, SliderRange, SliderStep,
        SliderThumb, SliderValue, TrackClick, observe, slider_self_update,
    },
};

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);
const TRACK: Color = Color::srgb(0.12, 0.2, 0.28);
const THUMB: Color = Color::srgb(0.25, 0.8, 1.0);
const SAVE_DELAY_SECS: f64 = 0.5;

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

#[derive(Component)]
struct UiScaleSlider;

#[derive(Component)]
struct UiScaleThumb;

#[derive(Component)]
struct UiScaleLabel;

#[derive(Component)]
struct FpsToggleLabel;

#[derive(Component)]
struct FpsOverlay;

#[derive(Component)]
struct FpsValue;

#[derive(Component)]
struct SettingsTopBar;

pub(crate) struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsState>()
            .init_resource::<UserSettings>()
            .add_systems(PreStartup, restore_settings)
            .add_systems(Startup, spawn_settings)
            .add_systems(
                Update,
                (
                    update_top_bar_layout,
                    sync_settings_screen,
                    sync_settings_window,
                    update_ui_scale,
                    update_fps_overlay,
                    update_fps_toggle_label,
                    update_settings_buttons,
                    save_settings,
                )
                    .chain(),
            )
            .add_systems(Last, flush_settings_on_exit);
    }
}

fn spawn_settings(
    mut commands: Commands,
    buffer: Res<LogBuffer>,
    user: Res<UserSettings>,
    mut state: ResMut<SettingsState>,
) {
    commands.spawn((
        SettingsTopBar,
        top_bar_node(user.ui_scale),
        Pickable::IGNORE,
        ZIndex(10),
        children![
            (
                OpenSettingsButton,
                observe(open_settings),
                action_button("MENU", button_node(148.0, 56.0)),
            ),
            (
                ScreenButton(AppScreen::MainMenu),
                action_button("HAUPTMENUE", button_node(160.0, 56.0)),
            ),
            (
                FpsOverlay,
                Node {
                    display: if user.show_fps {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    padding: UiRect::axes(px(12), px(8)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(BORDER),
                Pickable::IGNORE,
                children![(FpsValue, text("FPS: --", 20.0))],
            ),
        ],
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
                width: px(680.0),
                max_width: percent(94),
                max_height: percent(94),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(16)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
            Pickable::default(),
            children![
                text("EINSTELLUNGEN", 26.0),
                text("LOG: NAVI TRACE | 50.000 / 16 MiB", 13.0),
                (
                    SettingsStatus,
                    Node {
                        width: percent(100),
                        min_height: px(36),
                        ..default()
                    },
                    text(&status, 14.0),
                ),
                (
                    Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(12),
                        row_gap: px(8),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        (
                            Node {
                                width: px(400.0),
                                max_width: percent(100),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4),
                                ..default()
                            },
                            children![
                                (
                                    UiScaleLabel,
                                    text(
                                        &format!("UI GROESSE: {:.0} %", user.ui_scale * 100.0),
                                        18.0,
                                    ),
                                ),
                                ui_scale_slider(user.ui_scale),
                            ],
                        ),
                        fps_toggle_button(user.show_fps),
                    ],
                ),
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(12),
                        row_gap: px(8),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![
                        (
                            ExportLogsButton,
                            observe(export_logs),
                            action_button("LOG EXPORTIEREN", button_node(220.0, 52.0)),
                        ),
                        (
                            CloseSettingsButton,
                            observe(close_settings),
                            action_button("SCHLIESSEN", button_node(160.0, 52.0)),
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

fn top_bar_node(scale: f32) -> Node {
    let centered = scale > 1.0;
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        top: px(16),
        left: px(0),
        right: px(0),
        justify_content: if centered {
            JustifyContent::Center
        } else {
            JustifyContent::SpaceBetween
        },
        align_items: AlignItems::FlexStart,
        column_gap: px(16),
        padding: if centered {
            UiRect::all(px(0))
        } else {
            UiRect::axes(px(16), px(0))
        },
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
        children![text(label, 18.0)],
    )
}

fn fps_toggle_button(show_fps: bool) -> impl Bundle {
    let label = if show_fps { "FPS: AN" } else { "FPS: AUS" };
    (
        Button,
        Hovered::default(),
        SettingsAction,
        observe(toggle_fps),
        button_node(160.0, 52.0),
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(FpsToggleLabel, text(label, 18.0))],
    )
}

fn ui_scale_slider(initial_scale: f32) -> impl Bundle {
    let initial_scale = initial_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
    let initial_thumb_position =
        (initial_scale - MIN_UI_SCALE) / (MAX_UI_SCALE - MIN_UI_SCALE) * 100.0;
    (
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            width: percent(100),
            height: px(28),
            ..default()
        },
        UiScaleSlider,
        Hovered::default(),
        Slider {
            track_click: TrackClick::Snap,
            orientation: SliderOrientation::Horizontal,
        },
        SliderValue(initial_scale),
        SliderRange::new(MIN_UI_SCALE, MAX_UI_SCALE),
        SliderStep(0.05),
        SliderPrecision(2),
        observe(slider_self_update),
        Children::spawn((
            Spawn((
                Node {
                    width: percent(100),
                    height: px(8),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(TRACK),
            )),
            Spawn((
                Node {
                    display: Display::Flex,
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(24),
                    top: px(0),
                    bottom: px(0),
                    ..default()
                },
                children![(
                    UiScaleThumb,
                    SliderThumb,
                    Node {
                        display: Display::Flex,
                        width: px(24),
                        height: px(24),
                        position_type: PositionType::Absolute,
                        left: percent(initial_thumb_position),
                        top: px(2),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(THUMB),
                )],
            )),
        )),
    )
}

pub(crate) fn open_settings(
    _activate: On<Activate>,
    mut state: ResMut<SettingsState>,
    buffer: Res<LogBuffer>,
    mut requests: Option<ResMut<ActionRequests>>,
) {
    state.open = true;
    if let Some(requests) = requests.as_deref_mut() {
        requests.push(M2Action::Disarm);
    }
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

fn toggle_fps(_activate: On<Activate>, mut user: ResMut<UserSettings>) {
    user.show_fps = !user.show_fps;
    bevy::log::info!(
        target: "navpoint::settings",
        enabled = user.show_fps,
        "FPS display toggled"
    );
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

fn update_top_bar_layout(
    user: Res<UserSettings>,
    mut last_scale: Local<Option<f32>>,
    mut top_bars: Query<&mut Node, With<SettingsTopBar>>,
) {
    if last_scale.is_some_and(|last| last == user.ui_scale) {
        return;
    }
    *last_scale = Some(user.ui_scale);
    for mut node in &mut top_bars {
        *node = top_bar_node(user.ui_scale);
    }
}

fn sync_settings_screen(
    screen: Option<Res<AppScreen>>,
    mut top_bars: Query<&mut Node, With<SettingsTopBar>>,
) {
    let display = if screen.is_some_and(|screen| *screen != AppScreen::Sector) {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut top_bars {
        if node.display != display {
            node.display = display;
        }
    }
}

fn sync_settings_window(
    state: Res<SettingsState>,
    mut windows: Query<&mut Node, With<SettingsWindow>>,
    mut statuses: Query<&mut Text, With<SettingsStatus>>,
) {
    let display = if state.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut windows {
        if node.display != display {
            node.display = display;
        }
    }
    if state.is_changed() && state.open {
        for mut text in &mut statuses {
            if text.as_str() != state.status {
                **text = state.status.clone();
            }
        }
    }
}

fn update_ui_scale(
    sliders: Query<(&SliderValue, &SliderRange), With<UiScaleSlider>>,
    mut user: ResMut<UserSettings>,
    mut thumbs: Query<&mut Node, With<UiScaleThumb>>,
    mut labels: Query<&mut Text, With<UiScaleLabel>>,
) {
    for (value, range) in &sliders {
        let scale = value.0.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
        if user.ui_scale != scale {
            user.ui_scale = scale;
            bevy::log::trace!(
                target: "navpoint::settings",
                scale,
                "UI scale changed"
            );
        }
        let left = percent(range.thumb_position(scale) * 100.0);
        for mut node in &mut thumbs {
            if node.left != left {
                node.left = left;
            }
        }
        let next_label = format!("UI GROESSE: {:.0} %", scale * 100.0);
        for mut label in &mut labels {
            if label.as_str() != next_label {
                **label = next_label.clone();
            }
        }
    }
}

fn update_fps_overlay(
    user: Res<UserSettings>,
    diagnostics: Res<DiagnosticsStore>,
    mut overlays: Query<&mut Node, With<FpsOverlay>>,
    mut values: Query<&mut Text, With<FpsValue>>,
) {
    let display = if user.show_fps {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut overlays {
        if node.display != display {
            node.display = display;
        }
    }
    if !user.show_fps {
        return;
    }
    let formatted = format_fps(fps_smoothed(&diagnostics));
    for mut text in &mut values {
        if text.as_str() != formatted {
            **text = formatted.clone();
        }
    }
}

fn format_fps(value: Option<f64>) -> String {
    value.map_or_else(|| "FPS: --".to_string(), |fps| format!("FPS: {fps:.1}"))
}

fn update_fps_toggle_label(
    user: Res<UserSettings>,
    mut labels: Query<&mut Text, With<FpsToggleLabel>>,
) {
    if !user.is_changed() {
        return;
    }
    for mut label in &mut labels {
        **label = if user.show_fps {
            "FPS: AN".to_string()
        } else {
            "FPS: AUS".to_string()
        };
    }
}

fn restore_settings(mut user: ResMut<UserSettings>) {
    let loaded = match settings_store::load() {
        Ok(loaded) => loaded,
        Err(error) => {
            bevy::log::error!(
                target: "navpoint::settings",
                ?error,
                "Settings load failed; using defaults"
            );
            UserSettings::default()
        }
    };
    *user.bypass_change_detection() = loaded;
    bevy::log::info!(
        target: "navpoint::settings",
        scale = loaded.ui_scale,
        show_fps = loaded.show_fps,
        "Settings restored"
    );
}

fn save_settings(time: Res<Time>, user: Res<UserSettings>, mut pending_since: Local<Option<f64>>) {
    let now = time.elapsed_secs_f64();
    if user.is_changed() {
        *pending_since = Some(now);
    }
    let Some(since) = *pending_since else {
        return;
    };
    if now - since < SAVE_DELAY_SECS {
        return;
    }
    *pending_since = None;
    store_settings(&user);
}

fn flush_settings_on_exit(mut exits: MessageReader<AppExit>, user: Res<UserSettings>) {
    if exits.read().next().is_some() {
        store_settings(&user);
    }
}

fn store_settings(user: &UserSettings) {
    match settings_store::save(user) {
        Ok(path) => {
            bevy::log::trace!(
                target: "navpoint::settings",
                path = ?path,
                scale = user.ui_scale,
                show_fps = user.show_fps,
                "Settings saved"
            );
        }
        Err(error) => {
            bevy::log::error!(
                target: "navpoint::settings",
                ?error,
                "Settings save failed"
            );
        }
    }
}

fn update_settings_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<SettingsAction>>,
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

#[cfg(test)]
mod tests {
    use super::{
        FpsOverlay, FpsValue, MAX_UI_SCALE, MIN_UI_SCALE, SettingsTopBar, UiScaleLabel,
        UiScaleSlider, UiScaleThumb, UserSettings, format_fps, fps_toggle_button, top_bar_node,
        update_fps_overlay, update_top_bar_layout, update_ui_scale,
    };
    use bevy::{
        diagnostic::DiagnosticsStore,
        prelude::*,
        ui_widgets::{Activate, ButtonPlugin, SliderRange, SliderValue},
    };

    #[test]
    fn top_bar_centers_only_when_controls_grow() {
        let mut app = App::new();
        app.insert_resource(UserSettings {
            ui_scale: 1.0,
            show_fps: false,
        })
        .add_systems(Update, update_top_bar_layout);
        let top_bar = app
            .world_mut()
            .spawn((SettingsTopBar, top_bar_node(1.0)))
            .id();

        app.update();
        assert_eq!(
            app.world()
                .entity(top_bar)
                .get::<Node>()
                .unwrap()
                .justify_content,
            JustifyContent::SpaceBetween
        );

        app.world_mut().resource_mut::<UserSettings>().ui_scale = MAX_UI_SCALE;
        app.update();
        assert_eq!(
            app.world()
                .entity(top_bar)
                .get::<Node>()
                .unwrap()
                .justify_content,
            JustifyContent::Center
        );

        app.world_mut().resource_mut::<UserSettings>().ui_scale = MIN_UI_SCALE;
        app.update();
        assert_eq!(
            app.world()
                .entity(top_bar)
                .get::<Node>()
                .unwrap()
                .justify_content,
            JustifyContent::SpaceBetween
        );
    }

    #[test]
    fn scale_slider_updates_user_setting_without_global_ui_scale() {
        let mut app = App::new();
        app.init_resource::<UserSettings>()
            .init_resource::<UiScale>()
            .add_systems(Update, update_ui_scale);
        let slider = app
            .world_mut()
            .spawn((
                UiScaleSlider,
                SliderValue(1.0),
                SliderRange::new(MIN_UI_SCALE, MAX_UI_SCALE),
            ))
            .id();
        let thumb = app.world_mut().spawn((UiScaleThumb, Node::default())).id();
        let label = app
            .world_mut()
            .spawn((UiScaleLabel, Text::new("UI GROESSE: 100 %")))
            .id();

        app.world_mut()
            .entity_mut(slider)
            .insert(SliderValue(MAX_UI_SCALE));
        app.update();

        assert_eq!(app.world().resource::<UiScale>().0, 1.0);
        assert_eq!(
            app.world().resource::<UserSettings>().ui_scale,
            MAX_UI_SCALE
        );
        assert_eq!(
            app.world().entity(thumb).get::<Node>().unwrap().left,
            percent(100)
        );
        assert_eq!(
            app.world().entity(label).get::<Text>().unwrap().as_str(),
            "UI GROESSE: 125 %"
        );

        app.world_mut()
            .entity_mut(slider)
            .insert(SliderValue(MIN_UI_SCALE));
        app.update();

        assert_eq!(app.world().resource::<UiScale>().0, 1.0);
        assert_eq!(
            app.world().resource::<UserSettings>().ui_scale,
            MIN_UI_SCALE
        );
        assert_eq!(
            app.world().entity(thumb).get::<Node>().unwrap().left,
            percent(0)
        );
        assert_eq!(
            app.world().entity(label).get::<Text>().unwrap().as_str(),
            "UI GROESSE: 75 %"
        );
    }

    #[test]
    fn fps_button_toggles_the_display_setting() {
        let mut app = App::new();
        app.init_resource::<UserSettings>()
            .add_plugins(ButtonPlugin);
        let button = app.world_mut().spawn(fps_toggle_button(false)).id();

        app.world_mut().trigger(Activate { entity: button });
        assert!(app.world().resource::<UserSettings>().show_fps);

        app.world_mut().trigger(Activate { entity: button });
        assert!(!app.world().resource::<UserSettings>().show_fps);
    }

    #[test]
    fn fps_overlay_follows_the_setting() {
        let mut app = App::new();
        app.init_resource::<UserSettings>()
            .init_resource::<DiagnosticsStore>()
            .add_systems(Update, update_fps_overlay);
        let overlay = app.world_mut().spawn((FpsOverlay, Node::default())).id();
        let value = app.world_mut().spawn((FpsValue, Text::new("FPS: --"))).id();

        app.update();
        assert_eq!(
            app.world().entity(overlay).get::<Node>().unwrap().display,
            Display::None
        );

        app.world_mut().resource_mut::<UserSettings>().show_fps = true;
        app.update();
        assert_eq!(
            app.world().entity(overlay).get::<Node>().unwrap().display,
            Display::Flex
        );
        assert_eq!(
            app.world().entity(value).get::<Text>().unwrap().as_str(),
            "FPS: --"
        );
        assert_eq!(format_fps(Some(59.94)), "FPS: 59.9");
    }
}
