//! The initial main menu.  Settings remains the existing modal/plugin; this
//! module only provides its entry button and the other screen navigation.

use crate::{
    AppScreen,
    screens::ScreenButton,
    settings::open_settings,
    settings_store::{MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::{FontSize, Justify, LineBreak, TextLayout},
    ui::Pressed,
    ui_widgets::{Button, observe},
};

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const DISABLED: Color = Color::srgb(0.055, 0.075, 0.10);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const DISABLED_BORDER: Color = Color::srgb(0.16, 0.20, 0.25);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);
const DISABLED_TEXT: Color = Color::srgb(0.42, 0.48, 0.54);

#[derive(Component)]
pub(crate) struct MainMenuRoot;

#[derive(Component)]
struct MenuPanel;

#[derive(Component)]
struct MenuButton;

#[derive(Component)]
pub(crate) struct MainMenuSettingsButton;

#[derive(Component)]
pub(crate) struct FutureAreaPlaceholder;

#[derive(Component)]
struct MenuScaledText(f32);

#[derive(Component, Clone, Copy)]
struct MenuScaledNode {
    width: f32,
    height: Option<f32>,
    panel: bool,
}

pub(crate) struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_main_menu).add_systems(
            Update,
            (apply_menu_scale, sync_menu_visibility, update_menu_buttons).chain(),
        );
    }
}

fn scaled(value: f32) -> f32 {
    value.clamp(MIN_UI_SCALE, MAX_UI_SCALE)
}

fn text(value: &str, size: f32, scale: f32, color: Color) -> impl Bundle {
    (
        MenuScaledText(size),
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size * scale),
            ..default()
        },
        TextColor(color),
        TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
        Pickable::IGNORE,
    )
}

fn scaled_node(width: f32, height: Option<f32>, panel: bool) -> MenuScaledNode {
    MenuScaledNode {
        width,
        height,
        panel,
    }
}

fn button_node(width: f32, height: f32, scale: f32) -> Node {
    Node {
        width: px(width * scale),
        max_width: percent(100),
        height: px(height * scale),
        border: UiRect::all(px(2.0 * scale)),
        border_radius: BorderRadius::all(px(12.0 * scale)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn screen_button(screen: AppScreen, label: &str, scale: f32) -> impl Bundle {
    (
        ScreenButton(screen),
        MenuButton,
        Button,
        Hovered::default(),
        Pickable::default(),
        scaled_node(320.0, Some(72.0), false),
        button_node(320.0, 72.0, scale),
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 22.0, scale, TEXT)],
    )
}

fn settings_button(scale: f32) -> impl Bundle {
    (
        MenuButton,
        MainMenuSettingsButton,
        observe(open_settings),
        Button,
        Hovered::default(),
        Pickable::default(),
        scaled_node(320.0, Some(72.0), false),
        button_node(320.0, 72.0, scale),
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("Einstellungen", 22.0, scale, TEXT)],
    )
}

fn future_area_placeholder(scale: f32) -> impl Bundle {
    (
        FutureAreaPlaceholder,
        Pickable::IGNORE,
        scaled_node(320.0, Some(72.0), false),
        button_node(320.0, 72.0, scale),
        BorderColor::all(DISABLED_BORDER),
        BackgroundColor(DISABLED),
        children![text(
            "Zukuenftiger Bereich\n(geplant, deaktiviert)",
            15.0,
            scale,
            DISABLED_TEXT
        )],
    )
}

fn spawn_main_menu(mut commands: Commands, user: Res<UserSettings>) {
    let scale = scaled(user.ui_scale);
    commands.spawn((
        MainMenuRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(16.0 * scale)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.012, 0.022, 0.045)),
        Pickable::default(),
        ZIndex(8),
        children![(
            MenuPanel,
            scaled_node(430.0, None, true),
            Node {
                width: px(430.0 * scale),
                max_width: percent(100),
                max_height: percent(96),
                padding: UiRect::all(px(24.0 * scale)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(14.0 * scale),
                border: UiRect::all(px(2.0 * scale)),
                border_radius: BorderRadius::all(px(18.0 * scale)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
            Pickable::default(),
            children![
                text("NAVPOINT", 36.0, scale, TEXT),
                text("M2 Sektor - prozeduraler Modellkatalog", 14.0, scale, TEXT),
                screen_button(AppScreen::Sector, "Start", scale),
                settings_button(scale),
                screen_button(AppScreen::ModelViewer, "Modellviewer", scale),
                future_area_placeholder(scale),
            ],
        )],
    ));
}

fn apply_menu_scale(
    user: Res<UserSettings>,
    mut last_scale: Local<Option<f32>>,
    mut roots: Query<&mut Node, With<MainMenuRoot>>,
    mut nodes: Query<(&MenuScaledNode, &mut Node), Without<MainMenuRoot>>,
    mut texts: Query<(&MenuScaledText, &mut TextFont)>,
) {
    let scale = scaled(user.ui_scale);
    if last_scale.is_some_and(|last| last == scale) {
        return;
    }
    *last_scale = Some(scale);
    for mut root in &mut roots {
        root.padding = UiRect::all(px(16.0 * scale));
    }
    for (scaled, mut node) in &mut nodes {
        node.width = px(scaled.width * scale);
        if let Some(height) = scaled.height {
            node.height = px(height * scale);
        }
        node.border = UiRect::all(px(2.0 * scale));
        node.border_radius =
            BorderRadius::all(px((if scaled.panel { 18.0 } else { 12.0 }) * scale));
        if scaled.panel {
            node.padding = UiRect::all(px(24.0 * scale));
            node.row_gap = px(14.0 * scale);
        }
    }
    for (base_size, mut font) in &mut texts {
        font.font_size = FontSize::Px(base_size.0 * scale);
    }
}

fn sync_menu_visibility(screen: Res<AppScreen>, mut roots: Query<&mut Node, With<MainMenuRoot>>) {
    let display = if *screen == AppScreen::MainMenu {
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

fn update_menu_buttons(
    screen: Res<AppScreen>,
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<MenuButton>>,
) {
    if *screen != AppScreen::MainMenu {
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
