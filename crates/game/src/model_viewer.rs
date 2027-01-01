//! Viewer for the released models with an orbit camera and touch, mouse and
//! keyboard orbit controls.
//!
//! Model switches replace exactly one catalog hierarchy. The orbit target
//! defaults to the world origin; a builder preview can frame the builder and
//! its product together. Yaw/pitch are preserved on a model switch, while
//! distance is recomputed from the new entry's geometry so both ships and the
//! much smaller independent weapons remain usable. Leaving and re-entering
//! the viewer resets selection and the complete orbit to their defaults.

use crate::viewer_exhibits::{self, EXHIBITS, Exhibit, ExhibitRoot};
use crate::{
    AppScreen,
    model_catalog::{
        GeometryParameters, ModelCatalogEntry, ModelCatalogError, ModelCategory, ModelStatus,
        catalog_entries, despawn_catalog_model, spawn_catalog_model,
    },
    screens::{AppCamera, ScreenButton},
    settings::SettingsState,
    settings_store::{MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
};
use bevy::{
    picking::{
        hover::{Hovered, PointerCaptureMap},
        pointer::PointerId,
    },
    prelude::*,
    text::{FontSize, Justify, LineBreak, TextLayout},
    ui::Pressed,
    ui_widgets::{Activate, Button},
};
use navpoint_simulation::DockKind;
use std::{
    collections::{HashMap, VecDeque},
    sync::OnceLock,
};

pub const VIEWER_TARGET: Vec3 = Vec3::ZERO;
pub const MIN_ORBIT_DISTANCE: f32 = 3.0;
pub const MAX_ORBIT_DISTANCE: f32 = 1_600.0;
pub const MIN_ORBIT_PITCH: f32 = -1.35;
pub const MAX_ORBIT_PITCH: f32 = 1.35;
const DEFAULT_ORBIT_DISTANCE: f32 = 64.0;
const DEFAULT_ORBIT_YAW: f32 = 0.65;
const DEFAULT_ORBIT_PITCH: f32 = 0.35;
const DRAG_RADIANS_PER_PIXEL: f32 = 0.008;
const KEYBOARD_ORBIT_RADIANS_PER_SECOND: f32 = 1.8;
const ZOOM_IN_FACTOR: f32 = 0.8;
const ZOOM_OUT_FACTOR: f32 = 1.25;

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);
const CONCEPT: Color = Color::srgb(1.0, 0.72, 0.30);
const IMPLEMENTED: Color = Color::srgb(0.35, 0.95, 0.65);
const ERROR: Color = Color::srgb(1.0, 0.45, 0.35);
const POLIER_ID: &str = "ship.concept.39.polier";

/// Finite, clamped orbit parameters around a target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitCamera {
    target: Vec3,
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: VIEWER_TARGET,
            yaw: DEFAULT_ORBIT_YAW,
            pitch: DEFAULT_ORBIT_PITCH,
            distance: DEFAULT_ORBIT_DISTANCE,
        }
    }
}

impl OrbitCamera {
    pub fn target(&self) -> Vec3 {
        self.target
    }

    pub(crate) fn set_target(&mut self, target: Vec3) {
        self.target = if target.is_finite() {
            target
        } else {
            VIEWER_TARGET
        };
    }

    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// Orbit using screen-pixel deltas from mouse or touch dragging.
    pub fn orbit(&mut self, delta: Vec2) {
        if !delta.is_finite() {
            return;
        }
        self.orbit_radians(
            -delta.x * DRAG_RADIANS_PER_PIXEL,
            delta.y * DRAG_RADIANS_PER_PIXEL,
        );
    }

    /// Orbit using explicit angular deltas, used by keyboard controls.
    pub fn orbit_radians(&mut self, yaw_delta: f32, pitch_delta: f32) {
        if !yaw_delta.is_finite() || !pitch_delta.is_finite() {
            return;
        }
        let yaw = if self.yaw.is_finite() {
            self.yaw
        } else {
            DEFAULT_ORBIT_YAW
        };
        let pitch = if self.pitch.is_finite() {
            self.pitch
        } else {
            DEFAULT_ORBIT_PITCH
        };
        self.yaw = (yaw + yaw_delta).rem_euclid(std::f32::consts::TAU);
        if !self.yaw.is_finite() {
            self.yaw = DEFAULT_ORBIT_YAW;
        }
        self.pitch = (pitch + pitch_delta).clamp(MIN_ORBIT_PITCH, MAX_ORBIT_PITCH);
        if !self.pitch.is_finite() {
            self.pitch = DEFAULT_ORBIT_PITCH;
        }
    }

    /// Multiply distance by `factor`; values <= 0 or non-finite are ignored.
    pub fn zoom(&mut self, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let distance = if self.distance.is_finite() {
            self.distance
        } else {
            DEFAULT_ORBIT_DISTANCE
        };
        let zoomed = distance * factor;
        self.distance = if zoomed.is_finite() {
            zoomed.clamp(MIN_ORBIT_DISTANCE, MAX_ORBIT_DISTANCE)
        } else {
            DEFAULT_ORBIT_DISTANCE
        };
    }

    pub fn set_distance(&mut self, distance: f32) {
        self.distance = if distance.is_finite() {
            distance.clamp(MIN_ORBIT_DISTANCE, MAX_ORBIT_DISTANCE)
        } else {
            DEFAULT_ORBIT_DISTANCE
        };
    }

    /// Build a finite transform while keeping the target fixed.  Pitch limits
    /// keep the view direction away from the up-vector singularity.
    pub fn transform(&self) -> Transform {
        let target = if self.target.is_finite() {
            self.target
        } else {
            VIEWER_TARGET
        };
        let yaw = if self.yaw.is_finite() {
            self.yaw
        } else {
            DEFAULT_ORBIT_YAW
        };
        let pitch = if self.pitch.is_finite() {
            self.pitch.clamp(MIN_ORBIT_PITCH, MAX_ORBIT_PITCH)
        } else {
            DEFAULT_ORBIT_PITCH
        };
        let distance = if self.distance.is_finite() {
            self.distance.clamp(MIN_ORBIT_DISTANCE, MAX_ORBIT_DISTANCE)
        } else {
            DEFAULT_ORBIT_DISTANCE
        };
        let horizontal = distance * pitch.cos();
        let offset = Vec3::new(
            yaw.sin() * horizontal,
            distance * pitch.sin(),
            yaw.cos() * horizontal,
        );
        let transform = Transform::from_translation(target + offset).looking_at(target, Vec3::Y);
        if transform.is_finite() {
            transform
        } else {
            Self::default().transform()
        }
    }
}

/// Catalog entries with a released model, in catalog order.  The others are
/// catalog data only and are not shown.
pub(crate) fn viewer_entries() -> &'static [&'static ModelCatalogEntry] {
    static ENTRIES: OnceLock<Vec<&ModelCatalogEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        catalog_entries()
            .iter()
            .filter(|entry| crate::fleet_assets::has_released_model(entry))
            .collect()
    })
}

/// Runtime viewer state.  The root is an entity handle only; all model data
/// continues to come from the static catalog entry.
#[derive(Resource, Default)]
pub struct ModelViewerState {
    selected_index: usize,
    root: Option<Entity>,
    camera: OrbitCamera,
    last_error: Option<String>,
    /// Last builder/product frame applied to the camera. The source changes
    /// when a preview is replaced, not when its animation finishes.
    station_camera: Option<(Entity, Entity)>,
}

impl ModelViewerState {
    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn selected_entry(&self) -> &'static ModelCatalogEntry {
        viewer_entries()
            .get(self.selected_index)
            .unwrap_or(&viewer_entries()[0])
    }

    /// The shown model if the selection is past the catalog entries.
    pub fn selected_exhibit(&self) -> Option<&'static Exhibit> {
        self.selected_index
            .checked_sub(viewer_entries().len())
            .and_then(|index| EXHIBITS.get(index))
    }

    /// Asset id of the shown ship, from the catalog or the exhibits.
    pub(crate) fn selected_ship(&self) -> Option<&'static str> {
        match self.selected_exhibit() {
            Some(exhibit) => crate::ship_layouts::layout(exhibit.id).map(|ship| ship.asset_id),
            None => {
                let entry = self.selected_entry();
                (entry.category == ModelCategory::Ship).then_some(entry.id)
            }
        }
    }

    pub fn root(&self) -> Option<Entity> {
        self.root
    }

    pub fn camera(&self) -> &OrbitCamera {
        &self.camera
    }

    pub fn camera_mut(&mut self) -> &mut OrbitCamera {
        &mut self.camera
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub(crate) fn set_last_error(&mut self, error: Option<String>) {
        self.last_error = error;
    }

    /// Forget a removed builder/product scene and frame the selected model.
    pub(crate) fn reset_station_camera(&mut self) {
        self.station_camera = None;
        self.camera.set_target(VIEWER_TARGET);
        let distance = match self.selected_exhibit() {
            Some(exhibit) => exhibit.camera_distance(),
            None => recommended_distance(self.selected_entry()),
        };
        self.camera.set_distance(distance);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewerRequest {
    Previous,
    Next,
    /// To the first model of the category before the current one.
    PreviousGroup,
    NextGroup,
    ZoomIn,
    ZoomOut,
    ToggleContainers,
    ToggleCapsules,
    ToggleHangar,
    FireThrusters,
    ToggleDrones,
    ToggleGear,
    ToggleBuild,
    LaunchDecoys,
}

#[derive(Resource, Default)]
pub(crate) struct ViewerRequests {
    items: VecDeque<ViewerRequest>,
}

#[derive(Component)]
pub(crate) struct ViewerRoot;

#[derive(Component)]
pub(crate) struct ViewerDragSurface;

#[derive(Component, Default)]
pub(crate) struct ViewerPointerState {
    positions: HashMap<PointerId, Vec2>,
}

#[derive(Component)]
struct ViewerButton;

#[derive(Component)]
struct ViewerAction(ViewerRequest);

#[derive(Component)]
struct ViewerPanel;

#[derive(Component)]
struct ViewerNameText;

#[derive(Component)]
struct ViewerIdText;

#[derive(Component)]
struct ViewerCategoryText;

#[derive(Component)]
struct ViewerStatusText;

#[derive(Component)]
struct ViewerPositionText;

#[derive(Component)]
struct ViewerErrorText;

#[derive(Component)]
struct ViewerConceptWarning;

/// Jettison button, shown only for ships with external containers.
#[derive(Component)]
struct ViewerContainerButton;

#[derive(Component)]
struct ViewerContainerLabel;

/// Cockpit/capsule eject button, shown for every ship.
#[derive(Component)]
struct ViewerCapsuleButton;

#[derive(Component)]
struct ViewerCapsuleLabel;

/// Dock button, shown for carriers with a closed bay.
#[derive(Component)]
struct ViewerHangarButton;

#[derive(Component)]
struct ViewerHangarLabel;

/// Test button that fires every nozzle of the shown ship.
#[derive(Component)]
struct ViewerThrusterButton;

/// Decoy button, shown for every ship.
#[derive(Component)]
struct ViewerDecoyButton;

/// Drone button, shown for ships with drone hatches.
#[derive(Component)]
struct ViewerDroneButton;

#[derive(Component)]
struct ViewerDroneLabel;

/// Gear button, shown for ships that land in bays.
#[derive(Component)]
struct ViewerGearButton;

#[derive(Component)]
struct ViewerGearLabel;

/// Build animation button, shown for ships and stations.
#[derive(Component)]
struct ViewerBuildButton;

#[derive(Component)]
struct ViewerBuildLabel;

/// Last UI scale applied to this node's absolute offsets and margins.
#[derive(Component)]
struct ViewerScaledOffsets(f32);

#[derive(Component)]
struct ViewerScaledText(f32);

#[derive(Component, Clone, Copy)]
struct ViewerScaledNode {
    width: f32,
    height: Option<f32>,
    panel: bool,
}

pub(crate) struct ModelViewerPlugin;

impl Plugin for ModelViewerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ModelViewerState>()
            .init_resource::<ViewerRequests>()
            .init_resource::<crate::build_anim::BuildState>()
            .init_resource::<crate::build_anim::StationBuildState>()
            .add_systems(Update, crate::build_anim::animate_build)
            .add_systems(
                Update,
                (
                    crate::decoys::animate_decoys,
                    crate::decoys::drift_decoy_clouds,
                ),
            )
            .add_observer(activate_viewer_button)
            .add_observer(viewer_pointer_press)
            .add_observer(viewer_pointer_drag)
            .add_observer(viewer_pointer_release)
            .add_observer(viewer_pointer_cancel)
            .add_systems(Startup, spawn_viewer_ui)
            .add_systems(
                Update,
                (
                    apply_viewer_scale,
                    apply_viewer_offsets,
                    sync_viewer_visibility,
                    update_viewer_metadata,
                    update_viewer_buttons,
                    update_container_button,
                    update_capsule_button,
                    update_hangar_button,
                    update_thruster_button,
                    update_drone_button,
                    update_gear_button,
                    update_build_button,
                    update_station_camera,
                    update_decoy_button,
                )
                    .chain(),
            );
    }
}

fn scaled(value: f32) -> f32 {
    value.clamp(MIN_UI_SCALE, MAX_UI_SCALE)
}

/// Bevy's embedded default font does not cover the German catalog names and
/// typographic separators. Keep canonical catalog data unchanged and fold only
/// the rendered viewer text to the ASCII style used by the existing HUD.
pub(crate) fn ascii_ui_text(value: &str) -> String {
    let mut folded = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            'Ä' => folded.push_str("Ae"),
            'Ö' => folded.push_str("Oe"),
            'Ü' => folded.push_str("Ue"),
            'ä' => folded.push_str("ae"),
            'ö' => folded.push_str("oe"),
            'ü' => folded.push_str("ue"),
            'ß' => folded.push_str("ss"),
            '·' | '–' | '—' => folded.push('-'),
            character if character.is_ascii() => folded.push(character),
            _ => folded.push('?'),
        }
    }
    folded
}

fn text(value: &str, size: f32, scale: f32, color: Color, justify: Justify) -> impl Bundle {
    (
        ViewerScaledText(size),
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size * scale),
            ..default()
        },
        TextColor(color),
        TextLayout::new(justify, LineBreak::WordOrCharacter),
        Pickable::IGNORE,
    )
}

fn scaled_node(width: f32, height: Option<f32>, panel: bool) -> ViewerScaledNode {
    ViewerScaledNode {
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

fn action_button(request: ViewerRequest, label: &str, scale: f32) -> impl Bundle {
    (
        ViewerButton,
        ViewerAction(request),
        Button,
        Hovered::default(),
        Pickable::default(),
        scaled_node(72.0, Some(72.0), false),
        button_node(72.0, 72.0, scale),
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 24.0, scale, TEXT, Justify::Center)],
    )
}

fn edge_button(request: ViewerRequest, label: &str, left: bool, scale: f32) -> impl Bundle {
    (
        ViewerButton,
        ViewerAction(request),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(72.0, Some(96.0), false),
        Node {
            position_type: PositionType::Absolute,
            top: percent(50),
            left: if left { px(16.0 * scale) } else { Val::Auto },
            right: if left { Val::Auto } else { px(16.0 * scale) },
            width: px(72.0 * scale),
            height: px(96.0 * scale),
            margin: UiRect::top(px(-48.0 * scale)),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 30.0, scale, TEXT, Justify::Center)],
    )
}

/// Jumps by category, below the buttons for single models.
fn group_button(request: ViewerRequest, label: &str, left: bool, scale: f32) -> impl Bundle {
    (
        ViewerButton,
        ViewerAction(request),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(72.0, Some(56.0), false),
        Node {
            position_type: PositionType::Absolute,
            top: percent(50),
            left: if left { px(16.0 * scale) } else { Val::Auto },
            right: if left { Val::Auto } else { px(16.0 * scale) },
            width: px(72.0 * scale),
            height: px(56.0 * scale),
            margin: UiRect::top(px(56.0 * scale)),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(label, 22.0, scale, TEXT, Justify::Center)],
    )
}

fn container_button(scale: f32) -> impl Bundle {
    (
        ViewerContainerButton,
        ViewerButton,
        ViewerAction(ViewerRequest::ToggleContainers),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(96.0 * scale),
            right: px(104.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(
            ViewerContainerLabel,
            text("Container abdocken", 18.0, scale, TEXT, Justify::Center)
        )],
    )
}

fn capsule_button(scale: f32) -> impl Bundle {
    (
        ViewerCapsuleButton,
        ViewerButton,
        ViewerAction(ViewerRequest::ToggleCapsules),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(168.0 * scale),
            right: px(104.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(
            ViewerCapsuleLabel,
            text("Cockpit auswerfen", 18.0, scale, TEXT, Justify::Center)
        )],
    )
}

fn hangar_button(scale: f32) -> impl Bundle {
    (
        ViewerHangarButton,
        ViewerButton,
        ViewerAction(ViewerRequest::ToggleHangar),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(240.0 * scale),
            right: px(104.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(
            ViewerHangarLabel,
            text("Scout starten", 18.0, scale, TEXT, Justify::Center)
        )],
    )
}

fn thruster_button(scale: f32) -> impl Bundle {
    (
        ViewerThrusterButton,
        ViewerButton,
        ViewerAction(ViewerRequest::FireThrusters),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(312.0 * scale),
            right: px(104.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(
            "Alle Duesen zuenden",
            18.0,
            scale,
            TEXT,
            Justify::Center
        )],
    )
}

fn toggle_button<M: Component, L: Component>(
    markers: (M, L),
    request: ViewerRequest,
    top: f32,
    label: &str,
    scale: f32,
) -> impl Bundle {
    let (marker, label_marker) = markers;
    (
        marker,
        ViewerButton,
        ViewerAction(request),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(top * scale),
            right: px(104.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(
            label_marker,
            text(label, 18.0, scale, TEXT, Justify::Center)
        )],
    )
}

/// Build button beside the left category button and clear of the right-hand
/// ship controls. Its bottom anchor also keeps it above the help panel.
fn build_button(scale: f32) -> impl Bundle {
    (
        ViewerBuildButton,
        ViewerButton,
        ViewerAction(ViewerRequest::ToggleBuild),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: px(104.0 * scale),
            bottom: px(108.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(
            ViewerBuildLabel,
            text("Bauen", 18.0, scale, TEXT, Justify::Center)
        )],
    )
}

/// Show a toggle button while `state` is known and label it.
fn show_toggle<M: Component, L: Component>(
    world: &mut World,
    state: Option<bool>,
    labels: [&str; 2],
) {
    let display = if state.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    let label = labels[usize::from(state == Some(true))];
    for mut node in world.query_filtered::<&mut Node, With<M>>().iter_mut(world) {
        if node.display != display {
            node.display = display;
        }
    }
    for mut text in world.query_filtered::<&mut Text, With<L>>().iter_mut(world) {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

fn update_drone_button(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let Some(root) = world.resource::<ModelViewerState>().root else {
        return;
    };
    let state = crate::drones::is_deployed(world, root);
    show_toggle::<ViewerDroneButton, ViewerDroneLabel>(
        world,
        state,
        ["Drohnen abdocken", "Drohnen andocken"],
    );
}

fn update_gear_button(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let Some(root) = world.resource::<ModelViewerState>().root else {
        return;
    };
    let state = crate::landing_gear::is_extended(world, root);
    show_toggle::<ViewerGearButton, ViewerGearLabel>(
        world,
        state,
        ["Fahrwerk ausfahren", "Fahrwerk einfahren"],
    );
}

/// Ships and stations can be built.
fn buildable(state: &ModelViewerState) -> bool {
    state.selected_ship().is_some()
        || state
            .selected_exhibit()
            .is_some_and(|exhibit| exhibit.id.starts_with("station."))
}

fn update_build_button(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let state = world.resource::<ModelViewerState>();
    let Some(root) = state.root else {
        return;
    };
    let building = buildable(state).then(|| crate::build_anim::is_building(world, root));
    let labels = if state.selected_ship() == Some(POLIER_ID) {
        ["Wachstation bauen", "Bau abbrechen"]
    } else {
        ["Bauen", "Bau abbrechen"]
    };
    show_toggle::<ViewerBuildButton, ViewerBuildLabel>(world, building, labels);
}

/// Frame a builder and its station when the preview scene changes. Keeping
/// the last signature lets the player zoom and orbit freely between changes.
fn update_station_camera(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let Some(root) = world.resource::<ModelViewerState>().root else {
        return;
    };
    let Some((source, target, distance)) = crate::build_anim::station_camera(world, root) else {
        if world
            .resource::<ModelViewerState>()
            .station_camera
            .is_some()
        {
            world
                .resource_mut::<ModelViewerState>()
                .reset_station_camera();
        }
        return;
    };
    let signature = (root, source);
    if world.resource::<ModelViewerState>().station_camera == Some(signature) {
        return;
    }
    let mut state = world.resource_mut::<ModelViewerState>();
    state.station_camera = Some(signature);
    state.camera.set_target(target);
    state.camera.set_distance(distance);
}

fn update_thruster_button(
    state: Res<ModelViewerState>,
    mut buttons: Query<&mut Node, With<ViewerThrusterButton>>,
) {
    let display = if state.selected_ship().is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut buttons {
        if node.display != display {
            node.display = display;
        }
    }
}

fn update_decoy_button(
    state: Res<ModelViewerState>,
    mut buttons: Query<&mut Node, With<ViewerDecoyButton>>,
) {
    let display = if state.selected_ship().is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut buttons {
        if node.display != display {
            node.display = display;
        }
    }
}

fn update_hangar_button(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let Some(root) = world.resource::<ModelViewerState>().root else {
        return;
    };
    let open = crate::hangar::is_open(world, root);
    let display = if open.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    let label = if open == Some(true) {
        "Scout andocken"
    } else {
        "Scout starten"
    };
    for mut node in world
        .query_filtered::<&mut Node, With<ViewerHangarButton>>()
        .iter_mut(world)
    {
        if node.display != display {
            node.display = display;
        }
    }
    for mut text in world
        .query_filtered::<&mut Text, With<ViewerHangarLabel>>()
        .iter_mut(world)
    {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

/// Show the eject button for ships and keep its label current.
fn update_capsule_button(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let state = world.resource::<ModelViewerState>();
    let noun = state
        .selected_ship()
        .and_then(crate::escape_capsules::capsule_noun);
    let Some(root) = state.root else {
        return;
    };
    let display = if noun.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    let launched = crate::escape_capsules::is_launched(world, root);
    let verb = if launched { "andocken" } else { "auswerfen" };
    let label = format!("{} {verb}", noun.unwrap_or_default());
    for mut node in world
        .query_filtered::<&mut Node, With<ViewerCapsuleButton>>()
        .iter_mut(world)
    {
        if node.display != display {
            node.display = display;
        }
    }
    for mut text in world
        .query_filtered::<&mut Text, With<ViewerCapsuleLabel>>()
        .iter_mut(world)
    {
        if text.0 != label {
            text.0 = label.clone();
        }
    }
}

/// Show the jettison button for ships with containers and keep it current.
fn update_container_button(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen != AppScreen::ModelViewer)
    {
        return;
    }
    let Some(root) = world.resource::<ModelViewerState>().root else {
        return;
    };
    let display = if crate::cargo_containers::has_containers(world, root) {
        Display::Flex
    } else {
        Display::None
    };
    let label = crate::cargo_containers::viewer_label(world, root);
    for mut node in world
        .query_filtered::<&mut Node, With<ViewerContainerButton>>()
        .iter_mut(world)
    {
        if node.display != display {
            node.display = display;
        }
    }
    for mut text in world
        .query_filtered::<&mut Text, With<ViewerContainerLabel>>()
        .iter_mut(world)
    {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

fn back_button(scale: f32) -> impl Bundle {
    (
        ViewerButton,
        ScreenButton(AppScreen::MainMenu),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(180.0, Some(64.0), false),
        Node {
            position_type: PositionType::Absolute,
            top: px(16.0 * scale),
            right: px(16.0 * scale),
            width: px(180.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text("Hauptmenue", 18.0, scale, TEXT, Justify::Center)],
    )
}

/// In the top row, so that it does not cover the model.
fn decoy_button(scale: f32) -> impl Bundle {
    (
        ViewerDecoyButton,
        ViewerButton,
        ViewerAction(ViewerRequest::LaunchDecoys),
        Button,
        Hovered::default(),
        Pickable::default(),
        ViewerScaledOffsets(scale),
        scaled_node(260.0, Some(64.0), false),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(16.0 * scale),
            right: px(212.0 * scale),
            width: px(260.0 * scale),
            height: px(64.0 * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(12.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![text(
            "Taeuschkoerper werfen",
            18.0,
            scale,
            TEXT,
            Justify::Center
        )],
    )
}

fn spawn_viewer_ui(mut commands: Commands, user: Res<UserSettings>) {
    let scale = scaled(user.ui_scale);
    // This separate, lower-Z surface receives only empty-space drags.  Edge
    // buttons and information panels are pickable siblings above it, so their
    // clicks never become camera orbit input.
    commands.spawn((
        ViewerDragSurface,
        ViewerPointerState::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::default(),
        ZIndex(1),
    ));
    commands.spawn((
        ViewerRoot,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
        ZIndex(6),
        children![
            (
                ViewerPanel,
                ViewerScaledOffsets(scale),
                scaled_node(460.0, Some(268.0), true),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(16.0 * scale),
                    left: px(16.0 * scale),
                    width: px(460.0 * scale),
                    max_width: percent(72),
                    height: px(268.0 * scale),
                    padding: UiRect::all(px(14.0 * scale)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5.0 * scale),
                    border: UiRect::all(px(2.0 * scale)),
                    border_radius: BorderRadius::all(px(12.0 * scale)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(BORDER),
                Pickable::default(),
                children![
                    (
                        ViewerNameText,
                        text("Modell", 24.0, scale, TEXT, Justify::Left)
                    ),
                    (ViewerIdText, text("ID", 13.0, scale, TEXT, Justify::Left)),
                    (
                        ViewerCategoryText,
                        text("Kategorie", 16.0, scale, TEXT, Justify::Left)
                    ),
                    (
                        ViewerStatusText,
                        text("Status", 18.0, scale, TEXT, Justify::Left)
                    ),
                    (
                        ViewerPositionText,
                        text("Position", 13.0, scale, TEXT, Justify::Left)
                    ),
                    (
                        ViewerConceptWarning,
                        Node {
                            display: Display::None,
                            ..default()
                        },
                        children![text(
                            "Concept - nur Viewer, nicht installierbar",
                            14.0,
                            scale,
                            CONCEPT,
                            Justify::Left
                        )],
                    ),
                    (ViewerErrorText, text("", 13.0, scale, ERROR, Justify::Left)),
                ],
            ),
            back_button(scale),
            container_button(scale),
            capsule_button(scale),
            hangar_button(scale),
            thruster_button(scale),
            decoy_button(scale),
            toggle_button(
                (ViewerDroneButton, ViewerDroneLabel),
                ViewerRequest::ToggleDrones,
                384.0,
                "Drohnen abdocken",
                scale
            ),
            toggle_button(
                (ViewerGearButton, ViewerGearLabel),
                ViewerRequest::ToggleGear,
                456.0,
                "Fahrwerk ausfahren",
                scale
            ),
            build_button(scale),
            edge_button(ViewerRequest::Previous, "<", true, scale),
            edge_button(ViewerRequest::Next, ">", false, scale),
            group_button(ViewerRequest::PreviousGroup, "<<", true, scale),
            group_button(ViewerRequest::NextGroup, ">>", false, scale),
            (
                ViewerPanel,
                ViewerScaledOffsets(scale),
                scaled_node(440.0, Some(72.0), true),
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    bottom: px(16.0 * scale),
                    width: px(440.0 * scale),
                    max_width: percent(70),
                    height: px(72.0 * scale),
                    margin: UiRect::left(px(-220.0 * scale)),
                    padding: UiRect::all(px(10.0 * scale)),
                    border: UiRect::all(px(2.0 * scale)),
                    border_radius: BorderRadius::all(px(12.0 * scale)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(BORDER),
                Pickable::default(),
                children![text(
                    "Drag/Touch: Orbit - Pinch oder +/-: Zoom - WASD/Pfeile: Orbit - X: Drohnen - G: Fahrwerk - B: Bauen - T: Taeuschkoerper - Bild auf/ab oder << >>: Kategorie",
                    13.0,
                    scale,
                    TEXT,
                    Justify::Center
                )],
            ),
            (
                ViewerScaledOffsets(scale),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(16.0 * scale),
                    bottom: px(16.0 * scale),
                    flex_direction: FlexDirection::Row,
                    column_gap: px(8.0 * scale),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    action_button(ViewerRequest::ZoomOut, "-", scale),
                    action_button(ViewerRequest::ZoomIn, "+", scale),
                ],
            ),
        ],
    ));
}

fn activate_viewer_button(
    activate: On<Activate>,
    buttons: Query<&ViewerAction>,
    screen: Res<AppScreen>,
    settings: Res<SettingsState>,
    mut requests: ResMut<ViewerRequests>,
) {
    if *screen != AppScreen::ModelViewer || settings.open {
        return;
    }
    if let Ok(action) = buttons.get(activate.entity) {
        requests.items.push_back(action.0);
    }
}

pub(crate) fn process_viewer_requests(world: &mut World) {
    let requests = world
        .get_resource_mut::<ViewerRequests>()
        .map(|mut requests| std::mem::take(&mut requests.items))
        .unwrap_or_default();
    for request in requests {
        if world
            .get_resource::<AppScreen>()
            .is_none_or(|screen| *screen != AppScreen::ModelViewer)
            || world
                .get_resource::<SettingsState>()
                .is_some_and(|settings| settings.open)
        {
            continue;
        }
        // Anything that changes the model shows it finished first.
        if !matches!(
            request,
            ViewerRequest::ZoomIn | ViewerRequest::ZoomOut | ViewerRequest::ToggleBuild
        ) {
            crate::build_anim::finish_build(world);
        }
        // The build animation must not take the burning decoys apart.
        if request == ViewerRequest::ToggleBuild {
            crate::decoys::clear(world);
        }
        let result = match request {
            ViewerRequest::Previous => previous_model(world).map(|_| ()),
            ViewerRequest::Next => next_model(world).map(|_| ()),
            ViewerRequest::PreviousGroup => select_group(world, false),
            ViewerRequest::NextGroup => select_group(world, true),
            ViewerRequest::ZoomIn => {
                if let Some(mut state) = world.get_resource_mut::<ModelViewerState>() {
                    state.camera.zoom(ZOOM_IN_FACTOR);
                }
                Ok(())
            }
            ViewerRequest::ZoomOut => {
                if let Some(mut state) = world.get_resource_mut::<ModelViewerState>() {
                    state.camera.zoom(ZOOM_OUT_FACTOR);
                }
                Ok(())
            }
            ViewerRequest::ToggleCapsules => {
                if let Some(root) = world.resource::<ModelViewerState>().root {
                    crate::escape_capsules::toggle_capsules(world, root);
                }
                Ok(())
            }
            ViewerRequest::ToggleHangar => {
                if let Some(root) = world.resource::<ModelViewerState>().root {
                    crate::hangar::toggle_hangar(world, root);
                }
                Ok(())
            }
            ViewerRequest::FireThrusters => {
                if let Some(root) = world.resource::<ModelViewerState>().root {
                    crate::rcs::fire_all(world, root);
                }
                Ok(())
            }
            ViewerRequest::ToggleDrones => {
                if let Some(root) = world.resource::<ModelViewerState>().root {
                    crate::drones::toggle_drones(world, root);
                }
                Ok(())
            }
            ViewerRequest::ToggleGear => {
                if let Some(root) = world.resource::<ModelViewerState>().root {
                    crate::landing_gear::toggle_gear(world, root);
                }
                Ok(())
            }
            ViewerRequest::LaunchDecoys => {
                let state = world.resource::<ModelViewerState>();
                if let (Some(root), Some(asset_id)) = (state.root, state.selected_ship()) {
                    crate::decoys::launch(world, root, asset_id);
                }
                Ok(())
            }
            ViewerRequest::ToggleBuild => {
                let state = world.resource::<ModelViewerState>();
                if let Some(root) = state.root
                    && buildable(state)
                {
                    let selected = state.selected_ship();
                    let ship = selected.is_some();
                    if selected == Some(POLIER_ID) {
                        crate::build_anim::toggle_polier_build(world, root, DockKind::Guard);
                    } else {
                        crate::build_anim::toggle_build(world, root, ship);
                    }
                }
                Ok(())
            }
            ViewerRequest::ToggleContainers => {
                if let Some(root) = world.resource::<ModelViewerState>().root {
                    crate::cargo_containers::viewer_toggle(world, root);
                }
                Ok(())
            }
        };
        if let Err(error) = result {
            if let Some(mut state) = world.get_resource_mut::<ModelViewerState>() {
                state.last_error = Some(error.to_string());
            }
            bevy::log::error!(target: "navpoint::viewer", ?error, "Catalog viewer request failed");
        }
    }
}

/// Enter with deterministic initial selection and orbit.  Any stale root is
/// removed before the first real catalog spawn.
pub(crate) fn enter_viewer(world: &mut World) {
    if let Err(error) = replace_model(world, 0, true) {
        if let Some(mut state) = world.get_resource_mut::<ModelViewerState>() {
            state.last_error = Some(error.to_string());
        }
        bevy::log::error!(target: "navpoint::viewer", ?error, "Could not enter catalog viewer");
    }
}

pub(crate) fn leave_viewer(world: &mut World) {
    crate::build_anim::finish_build(world);
    let root = world
        .get_resource_mut::<ModelViewerState>()
        .and_then(|mut state| {
            state.station_camera = None;
            state.camera.set_target(VIEWER_TARGET);
            state.root.take()
        });
    if let Some(root) = root
        && let Err(error) = despawn_model(world, root)
    {
        bevy::log::error!(target: "navpoint::viewer", ?error, "Could not despawn viewer model");
    }
    neutralize_pointers(world);
}

/// Select the next canonical entry with deterministic wrapping.
pub fn next_model(world: &mut World) -> Result<Entity, ModelCatalogError> {
    select_relative(world, 1)
}

/// Select the previous canonical entry with deterministic wrapping.
pub fn previous_model(world: &mut World) -> Result<Entity, ModelCatalogError> {
    select_relative(world, -1)
}

/// The category of the model at `index`, as the panel names it.
fn category_of(index: usize) -> &'static str {
    match viewer_entries().get(index) {
        Some(entry) => match entry.category {
            ModelCategory::Ship => "Schiff",
            ModelCategory::Weapon => "Waffe",
        },
        None => EXHIBITS
            .get(index - viewer_entries().len())
            .map_or("", |exhibit| exhibit.category),
    }
}

/// First models of the runs of one category.
fn group_starts() -> Vec<usize> {
    (0..model_count())
        .filter(|&index| index == 0 || category_of(index) != category_of(index - 1))
        .collect()
}

/// Jump by category, wrapping at both ends.  Backwards goes to the start of
/// the current category first.
fn select_group(world: &mut World, forward: bool) -> Result<(), ModelCatalogError> {
    let current = world
        .get_resource::<ModelViewerState>()
        .map_or(0, |state| state.selected_index);
    let starts = group_starts();
    let next = if forward {
        starts.iter().copied().find(|&start| start > current)
    } else {
        starts.iter().copied().rfind(|&start| start < current)
    };
    let wrapped = if forward {
        starts.first()
    } else {
        starts.last()
    };
    let Some(index) = next.or_else(|| wrapped.copied()) else {
        return Ok(());
    };
    replace_model(world, index, false).map(|_| ())
}

fn select_relative(world: &mut World, direction: isize) -> Result<Entity, ModelCatalogError> {
    let len = model_count();
    if len == 0 {
        return Err(ModelCatalogError::UnknownModelId(
            "<empty catalog>".to_string(),
        ));
    }
    let current = world
        .get_resource::<ModelViewerState>()
        .map_or(0, |state| state.selected_index);
    let next = if direction >= 0 {
        (current + direction as usize) % len
    } else {
        (current + len - ((-direction) as usize % len)) % len
    };
    replace_model(world, next, false)
}

fn replace_model(
    world: &mut World,
    index: usize,
    reset_orbit: bool,
) -> Result<Entity, ModelCatalogError> {
    if index >= model_count() {
        return Err(ModelCatalogError::UnknownModelId(format!("index {index}")));
    }
    let previous = world
        .get_resource::<ModelViewerState>()
        .and_then(|state| state.root);
    if let Some(root) = previous {
        despawn_model(world, root)?;
        if let Some(mut state) = world.get_resource_mut::<ModelViewerState>() {
            state.root = None;
        }
    }

    if let Some(mut state) = world.get_resource_mut::<ModelViewerState>() {
        state.station_camera = None;
        state.camera.set_target(VIEWER_TARGET);
    }

    let Some(&entry) = viewer_entries().get(index) else {
        let exhibit = &EXHIBITS[index - viewer_entries().len()];
        let root = viewer_exhibits::spawn(world, exhibit);
        let mut state = world.resource_mut::<ModelViewerState>();
        state.selected_index = index;
        state.root = Some(root);
        state.last_error = None;
        if reset_orbit {
            state.camera = OrbitCamera::default();
        }
        state.camera.set_distance(
            exhibit
                .camera_distance()
                .clamp(MIN_ORBIT_DISTANCE, MAX_ORBIT_DISTANCE),
        );
        return Ok(root);
    };
    let root = spawn_catalog_model(world, entry.id, Transform::from_translation(VIEWER_TARGET))?;
    crate::fleet_assets::attach_catalog_runtime_assets(world, root, entry);
    let mut state = world.resource_mut::<ModelViewerState>();
    state.selected_index = index;
    state.root = Some(root);
    state.last_error = None;
    if reset_orbit {
        state.camera = OrbitCamera::default();
    }
    state.camera.set_distance(recommended_distance(entry));
    if entry.id == "ship.concept.01.werft" {
        // Look down onto the dock doors.
        state.camera = OrbitCamera::default();
        // The rebuilt ship is a third longer than its catalog entry.
        state.camera.set_distance(recommended_distance(entry) * 1.3);
        state.camera.orbit_radians(core::f32::consts::PI, 0.3);
    }
    Ok(root)
}

fn model_count() -> usize {
    viewer_entries().len() + EXHIBITS.len()
}

fn despawn_model(world: &mut World, root: Entity) -> Result<(), ModelCatalogError> {
    if world.get::<ExhibitRoot>(root).is_some() {
        world.despawn(root);
        return Ok(());
    }
    despawn_catalog_model(world, root).map(|_| ())
}

fn recommended_distance(entry: &ModelCatalogEntry) -> f32 {
    let distance = match entry.geometry {
        GeometryParameters::Ship(_) => crate::fleet_assets::fleet_ship_asset(entry.id)
            .map_or(DEFAULT_ORBIT_DISTANCE, |spec| {
                spec.length.max(spec.width) * 1.65 + spec.height
            }),
        GeometryParameters::Weapon(weapon) => {
            (weapon.body_dimensions.max_element() + weapon.barrel_length * 2.0) * 4.0
        }
    };
    distance.clamp(MIN_ORBIT_DISTANCE, MAX_ORBIT_DISTANCE)
}

pub(crate) fn read_keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    screen: Res<AppScreen>,
    settings: Res<SettingsState>,
    mut state: ResMut<ModelViewerState>,
    requests: Option<ResMut<ViewerRequests>>,
) {
    if *screen != AppScreen::ModelViewer || settings.open {
        return;
    }
    if let Some(mut requests) = requests {
        for (key, request) in [
            (KeyCode::KeyX, ViewerRequest::ToggleDrones),
            (KeyCode::KeyG, ViewerRequest::ToggleGear),
            (KeyCode::KeyB, ViewerRequest::ToggleBuild),
            (KeyCode::KeyT, ViewerRequest::LaunchDecoys),
            (KeyCode::PageUp, ViewerRequest::PreviousGroup),
            (KeyCode::PageDown, ViewerRequest::NextGroup),
        ] {
            if keys.just_pressed(key) {
                requests.items.push_back(request);
            }
        }
    }
    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    let up = keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp);
    let down = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown);
    let x = match (left, right) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    let y = match (up, down) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    if x != 0.0 || y != 0.0 {
        let delta = time.delta_secs() * KEYBOARD_ORBIT_RADIANS_PER_SECOND;
        state.camera.orbit_radians(x * delta, y * delta);
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        state.camera.zoom(ZOOM_IN_FACTOR);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        state.camera.zoom(ZOOM_OUT_FACTOR);
    }
}

pub(crate) fn sync_viewer_camera(
    screen: Res<AppScreen>,
    state: Res<ModelViewerState>,
    mut cameras: Query<&mut Transform, With<AppCamera>>,
) {
    if *screen != AppScreen::ModelViewer {
        return;
    }
    let transform = state.camera.transform();
    for mut camera in &mut cameras {
        *camera = transform;
    }
}

fn viewer_pointer_press(
    mut press: On<PointerPress>,
    screen: Res<AppScreen>,
    settings: Res<SettingsState>,
    mut surfaces: Query<&mut ViewerPointerState, With<ViewerDragSurface>>,
    mut captures: ResMut<PointerCaptureMap>,
) {
    if *screen != AppScreen::ModelViewer || settings.open || press.button != PointerButton::Primary
    {
        return;
    }
    let Ok(mut state) = surfaces.get_mut(press.entity) else {
        return;
    };
    press.propagate(false);
    state
        .positions
        .insert(press.pointer.id, press.pointer.position);
    captures.capture(press.pointer.id, press.entity, press.hit.clone());
}

fn viewer_pointer_drag(
    mut drag: On<PointerDrag>,
    screen: Res<AppScreen>,
    settings: Res<SettingsState>,
    mut surfaces: Query<&mut ViewerPointerState, With<ViewerDragSurface>>,
    mut viewer: ResMut<ModelViewerState>,
) {
    if *screen != AppScreen::ModelViewer || settings.open {
        return;
    }
    let Ok(mut state) = surfaces.get_mut(drag.entity) else {
        return;
    };
    let id = drag.pointer.id;
    if !state.positions.contains_key(&id) {
        return;
    }
    drag.propagate(false);
    let previous_positions = state.positions.clone();
    let previous = previous_positions
        .get(&id)
        .copied()
        .unwrap_or(drag.pointer.position);
    state.positions.insert(id, drag.pointer.position);

    if state.positions.len() == 1 {
        let position_delta = drag.pointer.position - previous;
        let delta = if drag.delta.is_finite() && drag.delta != Vec2::ZERO {
            drag.delta
        } else {
            position_delta
        };
        viewer.camera.orbit(delta);
        return;
    }
    if state.positions.len() != 2
        || !state
            .positions
            .keys()
            .all(|pointer| matches!(pointer, PointerId::Touch(_)))
    {
        return;
    }
    let ids = state.positions.keys().copied().collect::<Vec<_>>();
    let [first_id, second_id] = ids.as_slice() else {
        return;
    };
    let first_current = state.positions[first_id];
    let second_current = state.positions[second_id];
    let Some(first_previous) = previous_positions.get(first_id) else {
        return;
    };
    let Some(second_previous) = previous_positions.get(second_id) else {
        return;
    };
    let old_distance = first_previous.distance(*second_previous);
    let new_distance = first_current.distance(second_current);
    if old_distance > 0.001 && new_distance > 0.001 && new_distance.is_finite() {
        // Spreading fingers reduces camera distance (zoom in).
        viewer.camera.zoom(old_distance / new_distance);
    }
}

fn viewer_pointer_release(
    mut release: On<PointerRelease>,
    mut surfaces: Query<&mut ViewerPointerState, With<ViewerDragSurface>>,
    mut captures: ResMut<PointerCaptureMap>,
) {
    let Ok(mut state) = surfaces.get_mut(release.entity) else {
        return;
    };
    if state.positions.remove(&release.pointer.id).is_some() {
        release.propagate(false);
        captures.release(release.pointer.id);
    }
}

fn viewer_pointer_cancel(
    mut cancel: On<PointerCancel>,
    mut surfaces: Query<&mut ViewerPointerState, With<ViewerDragSurface>>,
    mut captures: ResMut<PointerCaptureMap>,
) {
    let Ok(mut state) = surfaces.get_mut(cancel.entity) else {
        return;
    };
    if state.positions.remove(&cancel.pointer.id).is_some() {
        cancel.propagate(false);
        captures.release(cancel.pointer.id);
    }
}

pub(crate) fn neutralize_pointers(world: &mut World) {
    let mut ids = Vec::new();
    let mut surfaces = world.query::<&mut ViewerPointerState>();
    for mut state in surfaces.iter_mut(world) {
        ids.extend(state.positions.keys().copied());
        state.positions.clear();
    }
    if let Some(mut captures) = world.get_resource_mut::<PointerCaptureMap>() {
        for id in ids {
            captures.release(id);
        }
    }
}

fn apply_viewer_scale(
    user: Res<UserSettings>,
    mut last_scale: Local<Option<f32>>,
    mut nodes: Query<(&ViewerScaledNode, &mut Node)>,
    mut texts: Query<(&ViewerScaledText, &mut TextFont)>,
) {
    let scale = scaled(user.ui_scale);
    if last_scale.is_some_and(|last| last == scale) {
        return;
    }
    *last_scale = Some(scale);
    for (scaled, mut node) in &mut nodes {
        node.width = px(scaled.width * scale);
        if let Some(height) = scaled.height {
            node.height = px(height * scale);
        }
        node.border = UiRect::all(px(2.0 * scale));
        node.border_radius = BorderRadius::all(px(12.0 * scale));
        if scaled.panel {
            node.padding = UiRect::all(px(14.0 * scale));
            node.row_gap = px(5.0 * scale);
        }
    }
    for (base_size, mut font) in &mut texts {
        font.font_size = FontSize::Px(base_size.0 * scale);
    }
}

fn scale_offset(value: &mut Val, factor: f32) {
    if let Val::Px(pixels) = value {
        *pixels *= factor;
    }
}

fn scale_margin(margin: &mut UiRect, factor: f32) {
    scale_offset(&mut margin.left, factor);
    scale_offset(&mut margin.right, factor);
    scale_offset(&mut margin.top, factor);
    scale_offset(&mut margin.bottom, factor);
}

/// Keep absolute anchors and margins in sync when the settings change after
/// Startup. Percentages and automatic anchors need no adjustment.
fn apply_viewer_offsets(
    user: Res<UserSettings>,
    mut nodes: Query<(&mut ViewerScaledOffsets, &mut Node)>,
) {
    let scale = scaled(user.ui_scale);
    for (mut previous, mut node) in &mut nodes {
        let factor = scale / previous.0;
        if factor == 1.0 {
            continue;
        }
        scale_offset(&mut node.left, factor);
        scale_offset(&mut node.right, factor);
        scale_offset(&mut node.top, factor);
        scale_offset(&mut node.bottom, factor);
        scale_offset(&mut node.column_gap, factor);
        scale_margin(&mut node.margin, factor);
        previous.0 = scale;
    }
}

type ViewerVisibilityFilter = Or<(With<ViewerRoot>, With<ViewerDragSurface>)>;

fn sync_viewer_visibility(
    screen: Res<AppScreen>,
    mut nodes: Query<&mut Node, ViewerVisibilityFilter>,
) {
    let display = if *screen == AppScreen::ModelViewer {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut nodes {
        node.display = display;
    }
}

type ViewerTextData = (
    &'static mut Text,
    &'static mut TextColor,
    Has<ViewerNameText>,
    Has<ViewerIdText>,
    Has<ViewerCategoryText>,
    Has<ViewerStatusText>,
    Has<ViewerPositionText>,
    Has<ViewerErrorText>,
);

fn update_viewer_metadata(
    screen: Res<AppScreen>,
    state: Res<ModelViewerState>,
    mut texts: Query<ViewerTextData>,
    mut warnings: Query<&mut Node, With<ViewerConceptWarning>>,
) {
    if *screen != AppScreen::ModelViewer {
        return;
    }
    let entry = state.selected_entry();
    let category = match entry.category {
        ModelCategory::Ship => "Schiff",
        ModelCategory::Weapon => "Waffe",
    };
    let status = match entry.status {
        ModelStatus::Implemented => "Implemented",
        ModelStatus::Concept => "Concept",
    };
    let target = state.camera.target();
    let position = format!(
        "Modell {}/{} - Ziel ({:.1}, {:.1}, {:.1})",
        state.selected_index + 1,
        model_count(),
        target.x,
        target.y,
        target.z
    );
    let exhibit = state.selected_exhibit();
    for (mut text, mut color, name, id, category_flag, status_flag, position_flag, error) in
        &mut texts
    {
        if name {
            **text = ascii_ui_text(exhibit.map_or(entry.display_name, |e| e.display_name));
        }
        if id {
            **text = exhibit.map_or(entry.id, |e| e.id).to_string();
        }
        if category_flag {
            **text = format!("Kategorie: {}", exhibit.map_or(category, |e| e.category));
        }
        if status_flag {
            let status = exhibit.map_or(status, |_| "Asset");
            **text = format!("Status: {status}");
            color.0 = if exhibit.is_none() && entry.status == ModelStatus::Concept {
                CONCEPT
            } else {
                IMPLEMENTED
            };
        }
        if position_flag {
            **text = position.clone();
        }
        if error {
            **text = ascii_ui_text(state.last_error.as_deref().unwrap_or_default());
        }
    }
    for mut node in &mut warnings {
        node.display = if exhibit.is_none() && entry.status == ModelStatus::Concept {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn update_viewer_buttons(
    screen: Res<AppScreen>,
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<ViewerButton>>,
) {
    if *screen != AppScreen::ModelViewer {
        return;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship_layouts::SHIP_LAYOUTS;

    #[derive(Debug, Clone, Copy)]
    struct TestRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
    }

    impl TestRect {
        fn overlaps(self, other: Self) -> bool {
            self.left < other.right
                && self.right > other.left
                && self.top < other.bottom
                && self.bottom > other.top
        }
    }

    fn pixels(value: &Val) -> f32 {
        match value {
            Val::Px(value) => *value,
            Val::Auto => 0.0,
            other => panic!("expected pixel value, got {other:?}"),
        }
    }

    fn axis(start: &Val, end: &Val, extent: f32, size: f32, margin: f32) -> (f32, f32) {
        let start = match start {
            Val::Px(value) => *value,
            Val::Percent(value) => extent * value / 100.0,
            Val::Auto => match end {
                Val::Px(value) => extent - value - size,
                Val::Percent(value) => extent * (1.0 - value / 100.0) - size,
                other => panic!("missing absolute anchor: {other:?}"),
            },
            other => panic!("unsupported absolute anchor: {other:?}"),
        } + margin;
        (start, start + size)
    }

    fn node_rect(node: &Node, width: f32, height: f32) -> TestRect {
        let node_width = pixels(&node.width);
        let node_height = pixels(&node.height);
        let (left, right) = axis(
            &node.left,
            &node.right,
            width,
            node_width,
            pixels(&node.margin.left),
        );
        let (top, bottom) = axis(
            &node.top,
            &node.bottom,
            height,
            node_height,
            pixels(&node.margin.top),
        );
        TestRect {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Every model of the viewer in turn: the new controls appear exactly on
    /// the ships that have hatches, gear or bays.
    #[test]
    fn drone_gear_and_bay_controls_follow_the_layouts() {
        let mut world = World::new();
        world.init_resource::<ModelViewerState>();
        world.init_resource::<ViewerRequests>();
        world.insert_resource(AppScreen::ModelViewer);
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        let drones = world.register_system(crate::drones::attach_drone_bays);
        let gear = world.register_system(crate::landing_gear::attach_landing_gear);
        let hangars = world.register_system(crate::hangar::attach_hangars);
        enter_viewer(&mut world);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..model_count() {
            for system in [drones, gear, hangars] {
                world.run_system(system).unwrap();
            }
            let state = world.resource::<ModelViewerState>();
            let root = state.root().unwrap();
            let ship = state.selected_ship();
            let layout = ship.and_then(crate::ship_layouts::layout);
            seen.extend(layout.map(|layout| layout.asset_id));
            let hatches = layout.is_some_and(|layout| !layout.drones.is_empty());
            let legs = layout.is_some_and(|layout| !layout.gear.is_empty());
            let bays = layout.is_some_and(|layout| !layout.bays.is_empty())
                || ship == Some("ship.concept.01.werft");
            assert_eq!(
                crate::drones::is_deployed(&world, root),
                hatches.then_some(false),
                "{ship:?}"
            );
            assert_eq!(
                crate::landing_gear::is_extended(&world, root),
                legs.then_some(false),
                "{ship:?}"
            );
            assert_eq!(
                crate::hangar::is_open(&world, root),
                bays.then_some(false),
                "{ship:?}"
            );
            let requests = &mut world.resource_mut::<ViewerRequests>().items;
            requests.extend([ViewerRequest::ToggleDrones, ViewerRequest::ToggleGear]);
            process_viewer_requests(&mut world);
            assert_eq!(
                crate::drones::is_deployed(&world, root),
                hatches.then_some(true)
            );
            assert_eq!(
                crate::landing_gear::is_extended(&world, root),
                legs.then_some(true)
            );
            // A salvo from every launcher of a ship, gone with the model.
            let mut flying = world.query::<&crate::decoys::Decoy>();
            assert_eq!(flying.iter(&world).count(), 0, "left over");
            let requests = &mut world.resource_mut::<ViewerRequests>().items;
            requests.push_back(ViewerRequest::LaunchDecoys);
            process_viewer_requests(&mut world);
            assert_eq!(
                flying.iter(&world).count(),
                layout.map_or(0, |layout| layout.decoys.len() * 4),
                "{ship:?}"
            );
            next_model(&mut world).unwrap();
        }
        assert_eq!(seen.len(), SHIP_LAYOUTS.len(), "every ship is shown");
    }

    #[test]
    fn category_jumps_reach_every_weapon_family_and_wrap() {
        let starts = group_starts();
        let names = starts
            .iter()
            .map(|&index| category_of(index))
            .collect::<Vec<_>>();
        for name in [
            "Turmwaffe Pulslaser",
            "Festwaffe Railkanone",
            "Werfer Torpedo",
            "Geschoss",
        ] {
            assert_eq!(
                names.iter().filter(|known| **known == name).count(),
                1,
                "{names:?}"
            );
        }
        let mut world = World::new();
        world.insert_resource(AppScreen::ModelViewer);
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<ModelViewerState>();
        enter_viewer(&mut world);
        let selected = |world: &World| world.resource::<ModelViewerState>().selected_index();
        for &start in starts.iter().skip(1) {
            select_group(&mut world, true).unwrap();
            assert_eq!(selected(&world), start);
        }
        select_group(&mut world, true).unwrap();
        assert_eq!(selected(&world), starts[0]);
        select_group(&mut world, false).unwrap();
        assert_eq!(selected(&world), starts[starts.len() - 1]);
        // From inside a category first back to its start.
        next_model(&mut world).unwrap();
        select_group(&mut world, false).unwrap();
        assert_eq!(selected(&world), starts[starts.len() - 1]);
    }

    /// No entry without a released GLB is listed.
    #[test]
    fn the_viewer_lists_the_released_models_only() {
        let count = |category| {
            viewer_entries()
                .iter()
                .filter(|entry| entry.category == category)
                .count()
        };
        assert_eq!(count(ModelCategory::Ship), 17);
        assert_eq!(count(ModelCategory::Weapon), 3);
        assert_eq!(model_count(), 20 + EXHIBITS.len());
    }

    #[test]
    fn polier_button_builds_guard_and_keeps_the_other_ship_functions() {
        let mut world = World::new();
        world.init_resource::<ModelViewerState>();
        world.init_resource::<ViewerRequests>();
        world.init_resource::<SettingsState>();
        world.init_resource::<Time>();
        world.init_resource::<crate::build_anim::BuildState>();
        world.init_resource::<crate::build_anim::StationBuildState>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.insert_resource(AppScreen::ModelViewer);
        world.insert_resource(UserSettings {
            ui_scale: 1.25,
            show_fps: false,
        });
        let ui = world.register_system(spawn_viewer_ui);
        world.run_system(ui).unwrap();

        let polier = viewer_entries().len()
            + EXHIBITS
                .iter()
                .position(|exhibit| exhibit.id == POLIER_ID)
                .unwrap();
        let root = replace_model(&mut world, polier, false).unwrap();
        let layout = crate::ship_layouts::layout(POLIER_ID).unwrap();
        assert_eq!(layout.containers.len(), 8);
        assert_eq!(layout.drones.len(), 18);
        assert_eq!(layout.decoys.len(), 4);
        assert_eq!(crate::escape_capsules::capsule_slots(POLIER_ID).len(), 6);
        assert_eq!(crate::rcs::nozzles(POLIER_ID).len(), 22);
        assert!(layout.gear.is_empty());
        assert!(layout.bays.is_empty());

        update_build_button(&mut world);
        let label = world
            .query_filtered::<&Text, With<ViewerBuildLabel>>()
            .iter(&world)
            .next()
            .unwrap()
            .0
            .clone();
        assert_eq!(label, "Wachstation bauen");
        let build = world
            .query_filtered::<Entity, With<ViewerBuildButton>>()
            .iter(&world)
            .next()
            .unwrap();
        let build_node = world.get::<Node>(build).unwrap().clone();
        assert_eq!(build_node.display, Display::Flex);
        assert_eq!(build_node.position_type, PositionType::Absolute);
        assert_eq!(build_node.left, px(130.0));
        assert_eq!(build_node.bottom, px(135.0));
        assert_eq!(build_node.height, px(80.0));
        // Check the build button against every absolute viewer button, even
        // currently hidden ones, and against both information panels.
        for window_height in [700.0, 600.0] {
            let build_rect = node_rect(&build_node, 1100.0, window_height);
            let mut buttons = world.query_filtered::<(Entity, &Node), With<ViewerButton>>();
            for (entity, node) in buttons.iter(&world) {
                if entity == build || node.position_type != PositionType::Absolute {
                    continue;
                }
                let other = node_rect(node, 1100.0, window_height);
                assert!(
                    !build_rect.overlaps(other),
                    "build {build_rect:?} overlaps button {entity:?} {other:?} at height {window_height}"
                );
            }
            let mut panels = world.query_filtered::<&Node, With<ViewerPanel>>();
            for node in panels.iter(&world) {
                let other = node_rect(node, 1100.0, window_height);
                assert!(
                    !build_rect.overlaps(other),
                    "build {build_rect:?} overlaps panel {other:?} at height {window_height}"
                );
            }
        }

        world
            .resource_mut::<ViewerRequests>()
            .items
            .push_back(ViewerRequest::ToggleBuild);
        process_viewer_requests(&mut world);
        assert!(crate::build_anim::is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Visible));
        assert!(crate::build_anim::station_camera(&mut world, root).is_some());
        update_station_camera(&mut world);
        let framed = world.resource::<ModelViewerState>().camera.distance();
        assert!(framed > 64.0);
        assert_ne!(
            world.resource::<ModelViewerState>().camera.target(),
            VIEWER_TARGET
        );
        let target = world.resource::<ModelViewerState>().camera.target();
        let metadata = world.register_system(update_viewer_metadata);
        world.run_system(metadata).unwrap();
        let position = world
            .query_filtered::<&Text, With<ViewerPositionText>>()
            .iter(&world)
            .next()
            .unwrap()
            .0
            .clone();
        assert_eq!(
            position,
            format!(
                "Modell {}/{} - Ziel ({:.1}, {:.1}, {:.1})",
                polier + 1,
                model_count(),
                target.x,
                target.y,
                target.z
            )
        );

        // An unchanged scene signature must not undo the player's zoom.
        world.resource_mut::<ModelViewerState>().camera.zoom(0.5);
        let zoomed = world.resource::<ModelViewerState>().camera.distance();
        update_station_camera(&mut world);
        assert_eq!(
            world.resource::<ModelViewerState>().camera.distance(),
            zoomed
        );
        update_build_button(&mut world);
        let label = world
            .query_filtered::<&Text, With<ViewerBuildLabel>>()
            .iter(&world)
            .next()
            .unwrap()
            .0
            .clone();
        assert_eq!(label, "Bau abbrechen");

        // A second press finishes the station preview without hiding the Polier.
        world
            .resource_mut::<ViewerRequests>()
            .items
            .push_back(ViewerRequest::ToggleBuild);
        process_viewer_requests(&mut world);
        assert!(!crate::build_anim::is_building(&world, root));
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Visible));
        update_station_camera(&mut world);
        assert_eq!(
            world.resource::<ModelViewerState>().camera.distance(),
            zoomed,
            "finishing the same scene must not reset manual zoom"
        );

        // Other ships keep the original self-build behaviour.
        let other = replace_model(&mut world, viewer_entries().len(), false).unwrap();
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let mut mesh = Mesh::from(Cuboid::new(20.0, 4.0, 40.0));
        for x in [-10.5, 10.5] {
            let small = Mesh::from(Cuboid::from_length(2.0)).translated_by(Vec3::new(x, 0.0, 0.0));
            mesh.merge(&small).unwrap();
        }
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        world.entity_mut(other).with_child((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Inherited,
        ));
        world
            .resource_mut::<ViewerRequests>()
            .items
            .push_back(ViewerRequest::ToggleBuild);
        process_viewer_requests(&mut world);
        assert!(crate::build_anim::is_building(&world, other));
        assert_eq!(world.get::<Visibility>(other), Some(&Visibility::Hidden));
    }

    #[test]
    fn failed_station_restores_the_selected_model_camera() {
        let mut world = World::new();
        world.init_resource::<ModelViewerState>();
        world.init_resource::<Time>();
        world.init_resource::<crate::build_anim::BuildState>();
        world.init_resource::<crate::build_anim::StationBuildState>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.insert_resource(AppScreen::ModelViewer);
        let polier = viewer_entries().len()
            + EXHIBITS
                .iter()
                .position(|exhibit| exhibit.id == POLIER_ID)
                .unwrap();
        let root = replace_model(&mut world, polier, false).unwrap();
        crate::build_anim::toggle_polier_build(&mut world, root, DockKind::Guard);
        update_station_camera(&mut world);
        assert!(
            world
                .resource::<ModelViewerState>()
                .station_camera
                .is_some()
        );
        assert_ne!(
            world.resource::<ModelViewerState>().camera.target(),
            VIEWER_TARGET
        );

        let animate = world.register_system(crate::build_anim::animate_build);
        for _ in 0..=crate::construction_view::SETTLED {
            world.run_system(animate).unwrap();
        }

        let state = world.resource::<ModelViewerState>();
        assert!(state.last_error().is_some());
        assert!(state.station_camera.is_none());
        assert_eq!(state.camera.target(), VIEWER_TARGET);
        let expected = EXHIBITS[polier - viewer_entries().len()]
            .camera_distance()
            .clamp(MIN_ORBIT_DISTANCE, MAX_ORBIT_DISTANCE);
        assert_eq!(state.camera.distance(), expected);
    }

    #[test]
    fn viewer_offsets_follow_live_scale_changes() {
        let mut world = World::new();
        world.insert_resource(UserSettings {
            ui_scale: 0.75,
            show_fps: false,
        });
        let ui = world.register_system(spawn_viewer_ui);
        let scale = world.register_system(apply_viewer_scale);
        let offsets = world.register_system(apply_viewer_offsets);
        world.run_system(ui).unwrap();
        world.run_system(scale).unwrap();
        world.run_system(offsets).unwrap();

        world.resource_mut::<UserSettings>().ui_scale = 1.25;
        world.run_system(scale).unwrap();
        world.run_system(offsets).unwrap();
        let build = world
            .query_filtered::<&Node, With<ViewerBuildButton>>()
            .iter(&world)
            .next()
            .unwrap()
            .clone();
        assert_eq!(build.left, px(130.0));
        assert_eq!(build.bottom, px(135.0));
        assert_eq!(build.width, px(325.0));
        assert_eq!(build.height, px(80.0));
        let mut actions = world.query::<(&ViewerAction, &Node)>();
        let group = actions
            .iter(&world)
            .find(|(action, _)| action.0 == ViewerRequest::PreviousGroup)
            .unwrap()
            .1;
        assert_eq!(group.left, px(20.0));
        assert_eq!(group.margin.top, px(70.0));
        let mut panels = world.query_filtered::<&Node, With<ViewerPanel>>();
        let help = panels
            .iter(&world)
            .find(|node| node.bottom == px(20.0))
            .unwrap();
        assert_eq!(help.margin.left, px(-275.0));

        world.resource_mut::<UserSettings>().ui_scale = 1.0;
        world.run_system(scale).unwrap();
        world.run_system(offsets).unwrap();
        let build = world
            .query_filtered::<&Node, With<ViewerBuildButton>>()
            .iter(&world)
            .next()
            .unwrap()
            .clone();
        assert_eq!(build.left, px(104.0));
        assert_eq!(build.bottom, px(108.0));
        assert_eq!(build.width, px(260.0));
        assert_eq!(build.height, px(64.0));
        let mut actions = world.query::<(&ViewerAction, &Node)>();
        let group = actions
            .iter(&world)
            .find(|(action, _)| action.0 == ViewerRequest::PreviousGroup)
            .unwrap()
            .1;
        assert_eq!(group.left, px(16.0));
        assert_eq!(group.margin.top, px(56.0));
    }

    #[test]
    fn x_g_b_and_t_request_drones_gear_build_and_decoys() {
        let mut world = World::new();
        world.init_resource::<ModelViewerState>();
        world.init_resource::<ViewerRequests>();
        world.init_resource::<SettingsState>();
        world.init_resource::<Time>();
        world.insert_resource(AppScreen::ModelViewer);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyX);
        keys.press(KeyCode::KeyG);
        keys.press(KeyCode::KeyB);
        keys.press(KeyCode::KeyT);
        world.insert_resource(keys);
        let read = world.register_system(read_keyboard_input);
        world.run_system(read).unwrap();
        assert_eq!(
            world.resource::<ViewerRequests>().items,
            [
                ViewerRequest::ToggleDrones,
                ViewerRequest::ToggleGear,
                ViewerRequest::ToggleBuild,
                ViewerRequest::LaunchDecoys
            ]
        );
    }
}
