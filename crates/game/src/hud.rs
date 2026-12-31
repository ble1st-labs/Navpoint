//! Compact M2 HUD and release-activated action buttons.

use crate::{
    AppScreen,
    actions::{
        CommandFeedback, M2Action, ORE_TRANSFER_QUANTITY, TargetControlState, WeaponControlState,
    },
    hardpoint_view::ArcViewSettings,
    settings_store::{MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::{FontSize, Justify, LineBreak, TextLayout},
    ui::Pressed,
    ui_widgets::Button,
};
use navpoint_simulation::{
    CargoHold, DockedTo, EnergyState, FreightContainer, FreightLink, Installation, ModuleInventory,
    ModuleType, ORE_CARGO, PlayerShip, ShieldState, ShipClassId, ShipEquipment, ShipState, Station,
    StationHull, StationInventory, StationModuleInventory, TestSector, TurretMode,
    cargo_with_containers, class_fit, decoy_capacity, mass_per_volume, scanner_range,
};

const PANEL: Color = Color::srgb(0.025, 0.055, 0.09);
const BUTTON: Color = Color::srgb(0.08, 0.18, 0.26);
const BUTTON_HOVERED: Color = Color::srgb(0.12, 0.28, 0.38);
const BUTTON_PRESSED: Color = Color::srgb(0.2, 0.55, 0.65);
const BORDER: Color = Color::srgb(0.25, 0.45, 0.6);
const TEXT: Color = Color::srgb(0.85, 0.95, 1.0);
const ERROR: Color = Color::srgb(1.0, 0.55, 0.4);
pub(crate) const HUD_WIDTH: f32 = 480.0;
const HUD_MAX_HEIGHT: f32 = 160.0;
pub(crate) const ACTION_WIDTH: f32 = 320.0;
/// Four rows of buttons while docked.
const ACTION_MAX_HEIGHT: f32 = 200.0;
pub(crate) const ACTION_BUTTON_WIDTH: f32 = 96.0;
const ACTION_BUTTON_HEIGHT: f32 = 40.0;
const PANEL_PADDING: f32 = 8.0;
pub(crate) const PANEL_GAP: f32 = 5.0;
const UI_TOP: f32 = 76.0;
pub(crate) const UI_MARGIN: f32 = 16.0;
const HUD_REFRESH_SECONDS: f64 = 0.125;

#[derive(Component)]
pub(crate) struct HudPanel;

#[derive(Component)]
pub(crate) struct ActionPanel;

#[derive(Component)]
pub(crate) struct M2ActionButton {
    pub(crate) docked_only: bool,
}

#[derive(Component)]
pub(crate) struct M2ScaledText(pub(crate) f32);

#[derive(Component)]
pub(crate) struct HudSummaryText;

#[derive(Component)]
pub(crate) struct HudHardpointsText;

#[derive(Component)]
pub(crate) struct HudStationText;

#[derive(Component)]
pub(crate) struct HudFeedbackText;

#[derive(Component)]
struct ActionLabel;

pub(crate) struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UserSettings>()
            .add_systems(
                Startup,
                (
                    spawn_hud,
                    crate::armory::spawn_armory_panel,
                    crate::build_panel::spawn_build_panel,
                    crate::order_panel::spawn_order_panel,
                ),
            )
            .add_systems(
                Update,
                (
                    sync_hud_visibility,
                    crate::armory::update_armory_panel,
                    crate::build_panel::update_build_panel,
                    crate::order_panel::update_order_panel,
                ),
            );
    }
}

pub(crate) fn scaled(value: f32) -> f32 {
    value.clamp(MIN_UI_SCALE, MAX_UI_SCALE)
}

pub(crate) fn text(value: &str, size: f32, scale: f32, justify: Justify) -> impl Bundle {
    (
        M2ScaledText(size),
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size * scale),
            ..default()
        },
        TextColor(TEXT),
        TextLayout::new(justify, LineBreak::WordOrCharacter),
        Pickable::IGNORE,
    )
}

fn hud_node(scale: f32) -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        top: px(UI_TOP),
        left: px(UI_MARGIN * scale),
        width: px(HUD_WIDTH * scale),
        max_height: px(HUD_MAX_HEIGHT * scale),
        padding: UiRect::all(px(PANEL_PADDING * scale)),
        flex_direction: FlexDirection::Column,
        row_gap: px(3.0 * scale),
        border: UiRect::all(px(2.0 * scale)),
        border_radius: BorderRadius::all(px(8.0 * scale)),
        overflow: Overflow::clip(),
        ..default()
    }
}

fn action_node(scale: f32) -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        top: px(UI_TOP),
        right: px(UI_MARGIN * scale),
        width: px(ACTION_WIDTH * scale),
        max_height: px(ACTION_MAX_HEIGHT * scale),
        padding: UiRect::all(px(PANEL_PADDING * scale)),
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::FlexStart,
        align_content: AlignContent::FlexStart,
        column_gap: px(PANEL_GAP * scale),
        row_gap: px(PANEL_GAP * scale),
        border: UiRect::all(px(2.0 * scale)),
        border_radius: BorderRadius::all(px(8.0 * scale)),
        overflow: Overflow::clip(),
        ..default()
    }
}

pub(crate) fn action_button(
    action: M2Action,
    label: &str,
    scale: f32,
    docked_only: bool,
) -> impl Bundle {
    (
        M2ActionButton { docked_only },
        action,
        Button,
        Hovered::default(),
        Pickable::default(),
        Node {
            width: px(ACTION_BUTTON_WIDTH * scale),
            height: px(ACTION_BUTTON_HEIGHT * scale),
            border: UiRect::all(px(2.0 * scale)),
            border_radius: BorderRadius::all(px(8.0 * scale)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(BORDER),
        BackgroundColor(BUTTON),
        children![(ActionLabel, text(label, 10.0, scale, Justify::Center))],
    )
}

fn spawn_hud(mut commands: Commands, user: Res<UserSettings>) {
    let scale = scaled(user.ui_scale);
    commands.spawn((
        HudPanel,
        hud_node(scale),
        BackgroundColor(PANEL),
        BorderColor::all(BORDER),
        Pickable::IGNORE,
        ZIndex(5),
        children![
            (HudSummaryText, text("HULL --", 11.0, scale, Justify::Left)),
            (HudHardpointsText, text("HP --", 10.0, scale, Justify::Left),),
            (
                HudStationText,
                text("STATION --", 10.0, scale, Justify::Left),
            ),
            (HudFeedbackText, text("LAST --", 10.0, scale, Justify::Left),),
        ],
    ));
    commands.spawn((
        ActionPanel,
        action_node(scale),
        BackgroundColor(PANEL),
        BorderColor::all(BORDER),
        Pickable::IGNORE,
        ZIndex(5),
        children![
            action_button(M2Action::Fire, "FIRE:OFF", scale, false),
            action_button(M2Action::CycleTurretMode, "TUR:DEF", scale, false),
            action_button(M2Action::Target, "TARGET", scale, false),
            action_button(M2Action::Arcs, "ARCS:OFF", scale, false),
            action_button(M2Action::Eject, "EJECT X", scale, false),
            action_button(M2Action::Save, "SAVE F5", scale, false),
            action_button(M2Action::LoadGame, "LOAD F9", scale, false),
            action_button(M2Action::Module, "MOUNT", scale, true),
            action_button(M2Action::Load, "LOAD 5", scale, true),
            action_button(M2Action::Unload, "UNL 5", scale, true),
            action_button(M2Action::Repair, "REPAIR", scale, true),
            action_button(M2Action::Production, "PROD", scale, true),
        ],
    ));
}

type ScaleNodeData = (
    &'static mut Node,
    Has<HudPanel>,
    Has<ActionPanel>,
    Option<&'static M2ActionButton>,
);
type HudTextData = (
    &'static mut Text,
    &'static mut TextColor,
    Has<HudSummaryText>,
    Has<HudHardpointsText>,
    Has<HudStationText>,
    Has<HudFeedbackText>,
);
type HudVisibilityFilter = Or<(With<HudPanel>, With<ActionPanel>)>;

fn sync_hud_visibility(screen: Res<AppScreen>, mut panels: Query<&mut Node, HudVisibilityFilter>) {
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

/// Scale only the newly added local UI.  In particular, this never writes the
/// global UiScale resource or any of the M1 control components.
pub(crate) fn apply_m2_ui_scale(
    user: Res<UserSettings>,
    mut last_scale: Local<Option<f32>>,
    mut nodes: Query<ScaleNodeData>,
    mut texts: Query<(&M2ScaledText, &mut TextFont)>,
) {
    let scale = scaled(user.ui_scale);
    if last_scale.is_some_and(|last| last == scale) {
        return;
    }
    *last_scale = Some(scale);
    for (mut node, is_hud, is_action, button) in &mut nodes {
        let display = node.display;
        if is_hud {
            *node = hud_node(scale);
            node.display = display;
        }
        if is_action {
            *node = action_node(scale);
            node.display = display;
        }
        if button.is_some() {
            node.width = px(ACTION_BUTTON_WIDTH * scale);
            node.height = px(ACTION_BUTTON_HEIGHT * scale);
            node.border = UiRect::all(px(2.0 * scale));
            node.border_radius = BorderRadius::all(px(8.0 * scale));
        }
    }
    for (base_size, mut font) in &mut texts {
        font.font_size = FontSize::Px(base_size.0 * scale);
    }
}

type PlayerHudData = (
    Entity,
    &'static ShipState,
    Option<&'static ShieldState>,
    &'static EnergyState,
    &'static CargoHold,
    &'static ModuleInventory,
    Option<&'static DockedTo>,
    Option<&'static ShipEquipment>,
);
type StationHudData = (
    &'static Station,
    &'static StationModuleInventory,
    &'static StationInventory,
    &'static StationHull,
);

/// Scanner, decoy magazine and utility slots of the player ship.
fn equipment_line(class: ShipClassId, equipment: &ShipEquipment) -> String {
    let (size, fit) = class_fit(class);
    let slots = fit
        .hardpoint_slots
        .iter()
        .map(|utility| utility.name())
        .chain(
            equipment
                .utility
                .iter()
                .map(|slot| slot.map_or("-", |utility| utility.name())),
        )
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "\nSCAN {:.0} | DECOY {}/{} (J) | U {slots}",
        scanner_range(size),
        equipment.decoys,
        decoy_capacity(fit.asset_id, size),
    )
}

fn target_label(target: Option<Entity>, sector: &TestSector) -> String {
    let Some(target) = target else {
        return "NONE".to_string();
    };
    if target == sector.player {
        return "PLAYER".to_string();
    }
    if let Some(index) = sector.npcs.iter().position(|entity| *entity == target) {
        return format!("NPC{index}");
    }
    if let Some(index) = sector.stations.iter().position(|entity| *entity == target) {
        return format!("STATION{index}");
    }
    format!("ENTITY{}", target.to_bits())
}

/// Compact per-hardpoint target label (`N0`/`N1`/`S0`/`S1`/`S2`/`P`/`-`/`?`).
/// Long HP lines must not wrap or clip at 125% UI scale, so only the per-HP
/// lines use this short form; the summary and buttons keep the full
/// [`target_label`].
fn compact_target_label(target: Option<Entity>, sector: &TestSector) -> String {
    let Some(target) = target else {
        return "-".to_string();
    };
    if target == sector.player {
        return "P".to_string();
    }
    if let Some(index) = sector.npcs.iter().position(|entity| *entity == target) {
        return format!("N{index}");
    }
    if let Some(index) = sector.stations.iter().position(|entity| *entity == target) {
        return format!("S{index}");
    }
    "?".to_string()
}

fn first_module_id(inventory: &StationModuleInventory, module_type: ModuleType) -> Option<u64> {
    inventory
        .modules
        .iter()
        .enumerate()
        .filter(|(_, module)| module.definition.module_type == module_type)
        .min_by_key(|(index, module)| (module.definition.definition_order, *index))
        .map(|(_, module)| module.instance_id)
}

fn one_line(value: &str) -> String {
    value.replace(['\r', '\n'], " ")
}

/// Maximum Unicode scalar values of a feedback message before it is
/// ellipsized, keeping the HUD feedback a short single line at 125% UI scale.
const FEEDBACK_MAX_CHARS: usize = 72;

/// Collapse to a single line and truncate to `max_chars` chars, appending
/// three ASCII dots when truncated. Char-based truncation is UTF-8-safe: it
/// never splits a multi-byte codepoint.
fn ellipsize_line(value: &str, max_chars: usize) -> String {
    let single_line = one_line(value);
    let mut chars = single_line.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        let mut truncated = prefix;
        truncated.push_str("...");
        truncated
    } else {
        prefix
    }
}

/// Format and assign HUD text at 8 Hz.  The early return happens before any
/// simulation queries or string formatting, so ordinary frames are cheap.
#[allow(clippy::too_many_arguments)]
pub(crate) fn update_hud(
    time: Res<Time>,
    mut last_update: Local<Option<f64>>,
    sector: Option<Res<TestSector>>,
    feedback: Option<Res<CommandFeedback>>,
    players: Query<PlayerHudData, With<PlayerShip>>,
    other_ships: Query<(&ShipState, Option<&ShieldState>), Without<PlayerShip>>,
    stations: Query<StationHudData>,
    installations: Query<(&Installation, &StationHull)>,
    gates: Query<&navpoint_simulation::JumpGate>,
    containers: Query<&FreightContainer>,
    mut texts: Query<HudTextData>,
) {
    let now = time.elapsed_secs_f64();
    if last_update.is_some_and(|last| now - last < HUD_REFRESH_SECONDS) {
        return;
    }
    *last_update = Some(now);
    let Some(sector) = sector.as_deref() else {
        return;
    };
    let Ok((player, state, shield, energy, hull_cargo, inventory, docked, equipment)) =
        players.get(sector.player)
    else {
        return;
    };
    // The summary counts everything aboard, clamped containers included.
    let clamped = containers
        .iter()
        .filter(|container| container.link == FreightLink::Mounted(player))
        .collect::<Vec<_>>();
    let cargo = cargo_with_containers(hull_cargo, mass_per_volume(state.class), &clamped);

    let first_target = inventory
        .hardpoints
        .first()
        .and_then(|hardpoint| hardpoint.target);
    let target = if inventory
        .hardpoints
        .iter()
        .all(|hardpoint| hardpoint.target == first_target)
    {
        let label = first_target
            .and_then(|entity| installations.get(entity).ok())
            .map_or_else(
                || target_label(first_target, sector),
                |(station, _)| station.kind.name().to_uppercase(),
            );
        let hull_info = first_target.and_then(|entity| {
            if let Ok((ship, target_shield)) = other_ships.get(entity) {
                let pct = if ship.hull_max > 0.0 {
                    (ship.hull / ship.hull_max * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                if let Some(shd) = target_shield
                    && shd.max > 0.0
                {
                    let shd_pct = (shd.current / shd.max * 100.0).clamp(0.0, 100.0);
                    Some(format!(
                        " SHD {:.0}/{:.0} ({:.0}%) HULL {:.0}/{:.0} ({:.0}%)",
                        shd.current, shd.max, shd_pct, ship.hull, ship.hull_max, pct
                    ))
                } else {
                    Some(format!(
                        " HULL {:.0}/{:.0} ({:.0}%)",
                        ship.hull, ship.hull_max, pct
                    ))
                }
            } else if let Some(st_hull) = stations
                .get(entity)
                .map(|(_, _, _, hull)| hull)
                .ok()
                .or_else(|| installations.get(entity).map(|(_, hull)| hull).ok())
            {
                let pct = if st_hull.hull_max > 0.0 {
                    (st_hull.hull / st_hull.hull_max * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                Some(format!(
                    " HULL {:.0}/{:.0} ({:.0}%)",
                    st_hull.hull, st_hull.hull_max, pct
                ))
            } else {
                None
            }
        });
        match hull_info {
            Some(info) => format!("{label}{info}"),
            None => label,
        }
    } else {
        "MIXED".to_string()
    };
    let docked_label = docked.map_or_else(
        || "NONE".to_string(),
        |docked| target_label(Some(docked.station), sector),
    );
    let gate_links = sector
        .gates
        .iter()
        .filter_map(|&gate_entity| {
            let gate = gates.get(gate_entity).ok()?;
            let status = if gate.cooldown_remaining > 0.0 {
                format!("CD {:.1}s", gate.cooldown_remaining)
            } else if gate.charge < gate.charge_max {
                format!("CHG {:.0}%", (gate.charge / gate.charge_max) * 100.0)
            } else {
                "RDY".to_string()
            };
            Some(format!(
                "{}:{} {}",
                gate.target_sector,
                navpoint_simulation::sector_name(gate.target_sector),
                status
            ))
        })
        .collect::<Vec<_>>()
        .join(", ");
    let cargo_vol = if cargo.used_volume().abs() < 0.05 {
        0.0
    } else {
        cargo.used_volume()
    };
    let cargo_mass = if cargo.used_mass().abs() < 0.05 {
        0.0
    } else {
        cargo.used_mass()
    };
    let shield_text = shield.map_or_else(
        || "SHD --".to_string(),
        |s| format!("SHD {:.0}/{:.0}", s.current, s.max),
    );
    let summary = format!(
        "SEC {} ({}) -> [{}]\n{} {} | HULL {:.0}/{:.0} | EN {:.0}/{:.0} | PROP {:.2}\nMASS {:.0}/{:.0} | MF {:.3}\nCARGO V {:.0}/{:.0} | M {:.0}/{:.0}\nDOCK {} | TARGET {}",
        sector.id,
        navpoint_simulation::sector_name(sector.id),
        gate_links,
        state.class.name.to_uppercase(),
        shield_text,
        state.hull,
        state.hull_max,
        energy.stored,
        energy.capacity,
        state.propulsion_supply_ratio,
        state.total_mass,
        state.reference_mass,
        state.mass_factor,
        cargo_vol,
        cargo.volume_capacity,
        cargo_mass,
        cargo.mass_capacity,
        docked_label,
        target,
    );

    let equipment_text = equipment.map_or_else(String::new, |equipment| {
        equipment_line(state.class.id, equipment)
    });
    let summary = format!("{summary}{equipment_text}");

    let mut hardpoint_text = String::new();
    for (index, hardpoint) in inventory.hardpoints.iter().enumerate() {
        let module = hardpoint
            .module_instance_id
            .and_then(|id| inventory.module(id));
        let weapon = module.and_then(|module| module.definition.weapon);
        let module_name = module.map_or("EMPTY", |module| {
            if weapon.is_some_and(|weapon| weapon.family.is_launcher()) {
                "LAUNCH"
            } else if weapon.is_some_and(|weapon| weapon.rotating) {
                "TURRET"
            } else if module.definition.is_weapon() {
                "FIXED"
            } else {
                "MODULE"
            }
        });
        let active = module.is_some_and(|module| module.active);
        let required_charge = weapon.map_or(0.0, |weapon| weapon.required_charge_energy());
        let ammo = weapon.filter(|weapon| weapon.uses_ammo()).map_or_else(
            || "-".to_string(),
            |weapon| format!("{}/{}", hardpoint.ammo, weapon.ammo_capacity),
        );
        hardpoint_text.push_str(&format!(
            "HP{} {} A{} E{} T{} aim({:.1},{:.1},{:.1}) ch{:.1}/{:.1} cd{:.2} ammo{} tgt{}\n",
            index,
            module_name,
            u8::from(active),
            u8::from(hardpoint.enabled),
            u8::from(hardpoint.triggered),
            hardpoint.aim_direction.x,
            hardpoint.aim_direction.y,
            hardpoint.aim_direction.z,
            hardpoint.charge,
            required_charge,
            hardpoint.cooldown_remaining,
            ammo,
            if hardpoint.target.is_some_and(|t| installations.contains(t)) {
                "ST".to_string()
            } else {
                compact_target_label(hardpoint.target, sector)
            },
        ));
    }

    let mut station_text = "STATION: dock for repair/production".to_string();
    if let Some(docked) = docked
        && let Ok((station, modules, station_inventory, hull)) = stations.get(docked.station)
    {
        station_text = format!(
            "ST{} HULL {:.0}/{:.0} ORE {:.1}",
            station.id,
            hull.hull,
            hull.hull_max,
            station_inventory.cargo.quantity(&ORE_CARGO),
        );
        for module in &modules.modules {
            match module.definition.module_type {
                ModuleType::Repair => {
                    let progress = module
                        .repair
                        .target
                        .and_then(|target| {
                            let (_, state, _, _, _, inventory, _, _) =
                                players.get(target.ship).ok()?;
                            if let Some(instance_id) = target.target_module {
                                inventory.module(instance_id).map(|module| {
                                    format!("{:.0}/{:.0}", module.hull, module.hull_max())
                                })
                            } else {
                                Some(format!("{:.0}/{:.0}", state.hull, state.hull_max))
                            }
                        })
                        .unwrap_or_else(|| "--".to_string());
                    station_text.push_str(&format!(
                        "\nREP#{} A{}E{} H{}",
                        module.instance_id,
                        u8::from(module.active),
                        u8::from(module.repair.enabled),
                        progress,
                    ));
                }
                ModuleType::Production => {
                    let production = &module.production;
                    station_text.push_str(&format!(
                        "\nPROD#{} {:.0}% R{}E{} P{}",
                        module.instance_id,
                        production.progress_fraction() * 100.0,
                        u8::from(production.running),
                        u8::from(production.enabled),
                        production.pending_outputs.len(),
                    ));
                }
                _ => {}
            }
        }
    }

    let feedback_text = feedback
        .as_ref()
        .and_then(|feedback| {
            feedback
                .last_error
                .as_deref()
                .map(|error| format!("ERR {}", ellipsize_line(error, FEEDBACK_MAX_CHARS)))
                .or_else(|| {
                    feedback.last_result.as_deref().map(|result| {
                        format!("LAST {}", ellipsize_line(result, FEEDBACK_MAX_CHARS))
                    })
                })
        })
        .unwrap_or_else(|| "LAST --".to_string());

    for (mut text, mut color, is_summary, is_hardpoints, is_station, is_feedback) in &mut texts {
        if is_summary && text.as_str() != summary {
            **text = summary.clone();
        }
        if is_hardpoints && text.as_str() != hardpoint_text {
            **text = hardpoint_text.clone();
        }
        if is_station && text.as_str() != station_text {
            **text = station_text.clone();
        }
        if is_feedback {
            if text.as_str() != feedback_text {
                **text = feedback_text.clone();
            }
            let next_color = if feedback
                .as_ref()
                .is_some_and(|feedback| feedback.last_error.is_some())
            {
                ERROR
            } else {
                TEXT
            };
            if color.0 != next_color {
                color.0 = next_color;
            }
        }
    }
}

/// Update button labels and docked-only visibility at the same restrained
/// rate.  No command is generated by this read-only presentation system.
#[allow(clippy::too_many_arguments)] // Explicit Bevy system parameters keep the read-only data flow visible.
pub(crate) fn update_action_labels(
    time: Res<Time>,
    mut last_update: Local<Option<f64>>,
    sector: Option<Res<TestSector>>,
    arcs: Option<Res<ArcViewSettings>>,
    weapons: Option<Res<WeaponControlState>>,
    targets: Option<Res<TargetControlState>>,
    modes: Query<&TurretMode>,
    players: Query<(Entity, &ModuleInventory, Option<&DockedTo>), With<PlayerShip>>,
    stations: Query<&StationModuleInventory>,
    installations: Query<&Installation>,
    mut buttons: Query<(&M2Action, &M2ActionButton, &Children, &mut Node)>,
    mut texts: Query<&mut Text>,
    screen: Option<Res<AppScreen>>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector) {
        for (_, _, _, mut node) in &mut buttons {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    }
    let now = time.elapsed_secs_f64();
    if last_update.is_some_and(|last| now - last < HUD_REFRESH_SECONDS) {
        return;
    }
    *last_update = Some(now);
    let sector = sector.as_deref();
    let player = sector
        .map(|sector| sector.player)
        .or_else(|| players.iter().next().map(|(entity, _, _)| entity));
    let player_data = player.and_then(|player| players.get(player).ok());
    let docked_station = player_data
        .and_then(|(_, _, docked)| docked)
        .map(|docked| docked.station);
    let inventory = player_data.map(|(_, inventory, _)| inventory);
    let player_mode = player
        .and_then(|player| modes.get(player).ok())
        .copied()
        .unwrap_or_default();
    let station_modules = docked_station.and_then(|station| stations.get(station).ok());

    for (action, button, children, mut node) in &mut buttons {
        let next_display = if button.docked_only && docked_station.is_none() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != next_display {
            node.display = next_display;
        }
        let label = match action {
            M2Action::Fire => if weapons.as_ref().is_some_and(|weapons| weapons.armed) {
                "FIRE:ON"
            } else {
                "FIRE:OFF"
            }
            .to_string(),
            M2Action::CycleTurretMode => match player_mode {
                TurretMode::Defend => "TUR:DEF",
                TurretMode::MyTarget => "TUR:ZIEL",
                TurretMode::FireAtWill => "TUR:FREI",
                TurretMode::Off => "TUR:AUS",
            }
            .to_string(),
            M2Action::Target => targets
                .as_ref()
                .and_then(|targets| targets.selected)
                .map(|target| {
                    sector.map_or_else(
                        || format!("TGT {}", target.to_bits()),
                        |sector| {
                            let label = installations.get(target).map_or_else(
                                |_| target_label(Some(target), sector),
                                |station| station.kind.name().to_uppercase(),
                            );
                            format!("TGT {label}")
                        },
                    )
                })
                .unwrap_or_else(|| "TARGET".to_string()),
            M2Action::Arcs => if arcs.as_ref().is_some_and(|arcs| arcs.player) {
                "ARCS:ON"
            } else {
                "ARCS:OFF"
            }
            .to_string(),
            M2Action::Eject => "EJECT X".to_string(),
            M2Action::Save => "SAVE F5".to_string(),
            M2Action::LoadGame => "LOAD F9".to_string(),
            M2Action::Module => {
                let occupied = inventory
                    .and_then(|inventory| inventory.hardpoints.get(1))
                    .and_then(|hardpoint| hardpoint.module_instance_id)
                    .is_some();
                if occupied { "UNMOUNT" } else { "MOUNT" }.to_string()
            }
            M2Action::Load => format!("LOAD {}", ORE_TRANSFER_QUANTITY),
            M2Action::Unload => format!("UNL {}", ORE_TRANSFER_QUANTITY),
            M2Action::Repair => {
                let repair = station_modules.and_then(|modules| {
                    first_module_id(modules, ModuleType::Repair).and_then(|id| modules.module(id))
                });
                if repair
                    .is_some_and(|module| module.repair.enabled || module.repair.target.is_some())
                {
                    "REPAIR:X"
                } else {
                    "REPAIR"
                }
                .to_string()
            }
            M2Action::Production => {
                let production = station_modules.and_then(|modules| {
                    first_module_id(modules, ModuleType::Production)
                        .and_then(|id| modules.module(id))
                });
                match production {
                    Some(module) if module.production.running && module.production.enabled => {
                        "PROD:PAUSE"
                    }
                    Some(module) if module.production.running => "PROD:RESUME",
                    _ => "PROD:START",
                }
                .to_string()
            }
            M2Action::Disarm => "DISARM".to_string(),
            M2Action::ArmoryMount => "FASSUNG 1".to_string(),
            M2Action::ArmoryWeapon => "WAFFE 2".to_string(),
            M2Action::ArmoryVariant => "VARIANTE 3".to_string(),
            M2Action::ArmorySize => "GR./STUFE 4".to_string(),
            M2Action::ArmoryApply => "MONTIEREN 5".to_string(),
            M2Action::ArmoryRemove => "ABBAUEN 6".to_string(),
            M2Action::BuildProduct => "PRODUKT 7".to_string(),
            M2Action::BuildOrder => "AUFTRAG 8".to_string(),
            M2Action::BuildDeliver => "LIEFERN 9".to_string(),
            M2Action::BuildCancel => "ABBRUCH 0".to_string(),
            M2Action::BoardSelect => "WAHL F2".to_string(),
            M2Action::OrderAccept => "ANNEHMEN F3".to_string(),
            M2Action::OrderReturn => "ZURUECK F4".to_string(),
            // The build and order panels write what these do.
            M2Action::ShipConfirm | M2Action::BoardToggle => continue,
        };
        for child in children.iter() {
            if let Ok(mut text) = texts.get_mut(child)
                && text.as_str() != label
            {
                **text = label.clone();
            }
        }
    }
}

pub(crate) fn update_action_button_colors(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<M2ActionButton>>,
    screen: Option<Res<AppScreen>>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector) {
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
    use super::{
        ACTION_BUTTON_WIDTH, ActionPanel, FEEDBACK_MAX_CHARS, HudFeedbackText, HudHardpointsText,
        HudPanel, HudStationText, HudSummaryText, M2ActionButton, M2ScaledText, apply_m2_ui_scale,
        compact_target_label, ellipsize_line, spawn_hud, target_label, update_hud,
    };
    use crate::{
        actions::{ActionPlugin, CommandFeedback, M2Action, process_action_requests},
        hardpoint_view::ArcViewSettings,
        settings_store::{MAX_UI_SCALE, MIN_UI_SCALE, UserSettings},
    };
    use bevy::{
        camera::NormalizedRenderTarget,
        picking::{
            backend::HitData,
            events::PointerClick,
            pointer::{Location, PointerId},
        },
        prelude::*,
        text::FontSize,
        ui_widgets::ButtonPlugin,
    };
    use navpoint_simulation::{DockedTo, ShipState, TestSector, spawn_test_sector};
    use std::time::Duration;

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

    #[test]
    fn arc_button_starts_off_and_activates_exactly_once_on_release() {
        let mut app = App::new();
        app.add_plugins(ButtonPlugin)
            .add_plugins(ActionPlugin)
            .init_resource::<ArcViewSettings>()
            .init_resource::<UserSettings>()
            .add_systems(Startup, spawn_hud)
            .add_systems(Update, process_action_requests);
        spawn_test_sector(app.world_mut());
        app.update();

        let button = {
            let mut query = app.world_mut().query::<(Entity, &M2Action)>();
            query
                .iter(app.world())
                .find_map(|(entity, action)| (*action == M2Action::Arcs).then_some(entity))
                .expect("ARCS button should be spawned")
        };
        let children = app.world().entity(button).get::<Children>().unwrap();
        assert_eq!(
            app.world()
                .entity(children[0])
                .get::<Text>()
                .unwrap()
                .as_str(),
            "ARCS:OFF"
        );
        assert!(!app.world().resource::<ArcViewSettings>().player);

        let camera = app.world_mut().spawn_empty().id();
        let pointer = pointer(Vec2::ZERO);
        app.world_mut().trigger(PointerPress {
            entity: button,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit(camera),
            count: 1,
        });
        app.update();
        assert!(!app.world().resource::<ArcViewSettings>().player);

        app.world_mut().trigger(PointerClick {
            entity: button,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit(camera),
            duration: Duration::from_millis(10),
            count: 1,
        });
        app.world_mut().trigger(PointerRelease {
            entity: button,
            pointer,
            button: PointerButton::Primary,
            hit: hit(camera),
        });
        app.update();
        assert!(app.world().resource::<ArcViewSettings>().player);
    }

    #[test]
    fn hud_shows_m2_state_and_refreshes_at_eight_hz() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<CommandFeedback>()
            .add_systems(Update, update_hud);
        spawn_test_sector(app.world_mut());
        let sector = app.world().resource::<TestSector>().clone();
        app.world_mut().entity_mut(sector.player).insert(DockedTo {
            station: sector.stations[0],
        });
        let summary = app
            .world_mut()
            .spawn((HudSummaryText, Text::new(""), TextColor::default()))
            .id();
        let hardpoints = app
            .world_mut()
            .spawn((HudHardpointsText, Text::new(""), TextColor::default()))
            .id();
        let station = app
            .world_mut()
            .spawn((HudStationText, Text::new(""), TextColor::default()))
            .id();
        let feedback = app
            .world_mut()
            .spawn((HudFeedbackText, Text::new(""), TextColor::default()))
            .id();
        app.world_mut().resource_mut::<CommandFeedback>().last_error =
            Some("test command error".to_string());
        app.update();

        let summary_text = app.world().entity(summary).get::<Text>().unwrap().as_str();
        assert!(summary_text.contains("HULL"));
        assert!(summary_text.contains("EN"));
        assert!(summary_text.contains("PROP"));
        assert!(summary_text.contains("MASS"));
        assert!(summary_text.contains("MF"));
        assert!(summary_text.contains("CARGO V"));
        assert!(summary_text.contains("DOCK STATION0"));
        let hardpoint_text = app
            .world()
            .entity(hardpoints)
            .get::<Text>()
            .unwrap()
            .as_str();
        assert!(hardpoint_text.contains("HP0"));
        assert!(hardpoint_text.contains("HP1"));
        assert!(hardpoint_text.contains("HP2"));
        assert!(hardpoint_text.contains("aim("));
        assert!(hardpoint_text.contains("ammo"));
        let station_text = app.world().entity(station).get::<Text>().unwrap().as_str();
        assert!(station_text.contains("ST0"));
        assert!(station_text.contains("REP#"));
        assert!(station_text.contains("PROD#"));
        assert!(station_text.contains("ORE"));
        assert_eq!(
            app.world().entity(feedback).get::<Text>().unwrap().as_str(),
            "ERR test command error"
        );

        let before = summary_text.to_string();
        app.world_mut()
            .get_mut::<ShipState>(sector.player)
            .unwrap()
            .hull -= 1.0;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(50));
        app.update();
        assert_eq!(
            app.world().entity(summary).get::<Text>().unwrap().as_str(),
            before
        );
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(100));
        app.update();
        assert_ne!(
            app.world().entity(summary).get::<Text>().unwrap().as_str(),
            before
        );
    }

    #[test]
    fn local_m2_scale_preserves_global_ui_scale() {
        let mut app = App::new();
        app.insert_resource(UserSettings {
            ui_scale: MAX_UI_SCALE,
            show_fps: false,
        })
        .init_resource::<UiScale>()
        .add_systems(Update, apply_m2_ui_scale);
        let hud = app.world_mut().spawn((HudPanel, Node::default())).id();
        let action = app.world_mut().spawn((ActionPanel, Node::default())).id();
        let button = app
            .world_mut()
            .spawn((M2ActionButton { docked_only: false }, Node::default()))
            .id();
        let label = app
            .world_mut()
            .spawn((M2ScaledText(10.0), TextFont::default()))
            .id();
        app.update();
        assert_eq!(app.world().resource::<UiScale>().0, 1.0);
        assert_eq!(
            app.world().entity(hud).get::<Node>().unwrap().width,
            px(super::HUD_WIDTH * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(action).get::<Node>().unwrap().width,
            px(super::ACTION_WIDTH * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world().entity(button).get::<Node>().unwrap().width,
            px(ACTION_BUTTON_WIDTH * MAX_UI_SCALE)
        );
        assert_eq!(
            app.world()
                .entity(label)
                .get::<TextFont>()
                .unwrap()
                .font_size,
            FontSize::Px(10.0 * MAX_UI_SCALE)
        );

        app.world_mut().resource_mut::<UserSettings>().ui_scale = MIN_UI_SCALE;
        app.update();
        assert_eq!(app.world().resource::<UiScale>().0, 1.0);
        assert_eq!(
            app.world()
                .entity(label)
                .get::<TextFont>()
                .unwrap()
                .font_size,
            FontSize::Px(10.0 * MIN_UI_SCALE)
        );
    }

    #[test]
    fn compact_target_labels_are_short_while_full_labels_are_kept() {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let sector = world.resource::<TestSector>().clone();
        let unknown = world.spawn_empty().id();

        assert_eq!(compact_target_label(None, &sector), "-");
        assert_eq!(compact_target_label(Some(sector.player), &sector), "P");
        assert_eq!(compact_target_label(Some(sector.npcs[0]), &sector), "N0");
        assert_eq!(compact_target_label(Some(sector.npcs[1]), &sector), "N1");
        assert_eq!(
            compact_target_label(Some(sector.stations[0]), &sector),
            "S0"
        );
        assert_eq!(
            compact_target_label(Some(sector.stations[1]), &sector),
            "S1"
        );
        assert_eq!(
            compact_target_label(Some(sector.stations[2]), &sector),
            "S2"
        );
        assert_eq!(compact_target_label(Some(unknown), &sector), "?");
        for entity in sector
            .npcs
            .iter()
            .copied()
            .chain(sector.stations.iter().copied())
            .chain([sector.player, unknown])
        {
            assert!(compact_target_label(Some(entity), &sector).len() <= 2);
        }

        // The summary/buttons keep the full labels.
        assert_eq!(target_label(None, &sector), "NONE");
        assert_eq!(target_label(Some(sector.player), &sector), "PLAYER");
        assert_eq!(target_label(Some(sector.npcs[0]), &sector), "NPC0");
        assert_eq!(target_label(Some(sector.stations[0]), &sector), "STATION0");
    }

    #[test]
    fn ellipsize_line_bounds_utf8_safely_to_one_short_line() {
        assert_eq!(ellipsize_line("short", FEEDBACK_MAX_CHARS), "short");
        let exact: String = "x".repeat(FEEDBACK_MAX_CHARS);
        assert_eq!(ellipsize_line(&exact, FEEDBACK_MAX_CHARS), exact);
        let long: String = "x".repeat(FEEDBACK_MAX_CHARS + 1);
        let truncated = ellipsize_line(&long, FEEDBACK_MAX_CHARS);
        assert_eq!(truncated.chars().count(), FEEDBACK_MAX_CHARS + 3);
        assert!(truncated.ends_with("..."));

        // Multi-byte codepoints are never split.
        let multibyte: String = "ä".repeat(FEEDBACK_MAX_CHARS + 10);
        let truncated = ellipsize_line(&multibyte, FEEDBACK_MAX_CHARS);
        assert_eq!(truncated.chars().count(), FEEDBACK_MAX_CHARS + 3);
        assert!(truncated.ends_with("..."));
        assert!(truncated.is_char_boundary(truncated.len()));

        // Newlines collapse into a single line.
        assert_eq!(ellipsize_line("a\nb\rc", FEEDBACK_MAX_CHARS), "a b c");
    }

    #[test]
    fn hud_hp_lines_use_compact_targets_and_feedback_is_bounded() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<CommandFeedback>()
            .add_systems(Update, update_hud);
        spawn_test_sector(app.world_mut());
        let sector = app.world().resource::<TestSector>().clone();
        app.world_mut().entity_mut(sector.player).insert(DockedTo {
            station: sector.stations[0],
        });
        {
            let mut inventory = app
                .world()
                .get::<navpoint_simulation::ModuleInventory>(sector.player)
                .unwrap()
                .clone();
            for hardpoint in &mut inventory.hardpoints {
                hardpoint.target = Some(sector.stations[0]);
            }
            // Near-worst-case line: armed and fully charged turret with
            // negative aim components and an active cooldown.
            let turret = &mut inventory.hardpoints[2];
            turret.aim_direction = Vec3::new(-0.6, -0.6, -0.6);
            turret.charge = 12.0;
            turret.cooldown_remaining = 0.55;
            turret.enabled = true;
            turret.triggered = true;
            let module_id = turret.module_instance_id.unwrap();
            inventory.module_mut(module_id).unwrap().active = true;
            app.world_mut().entity_mut(sector.player).insert(inventory);
        }
        let summary = app
            .world_mut()
            .spawn((HudSummaryText, Text::new(""), TextColor::default()))
            .id();
        let hardpoints = app
            .world_mut()
            .spawn((HudHardpointsText, Text::new(""), TextColor::default()))
            .id();
        let station = app
            .world_mut()
            .spawn((HudStationText, Text::new(""), TextColor::default()))
            .id();
        let feedback = app
            .world_mut()
            .spawn((HudFeedbackText, Text::new(""), TextColor::default()))
            .id();
        let long_error = format!("{}\nsecond line", "Fehler äöü ".repeat(20));
        app.world_mut().resource_mut::<CommandFeedback>().last_error = Some(long_error);
        app.update();

        let hardpoint_text = app
            .world()
            .entity(hardpoints)
            .get::<Text>()
            .unwrap()
            .as_str()
            .to_string();
        // Per-HP lines use the compact label; the long full label is gone.
        assert!(hardpoint_text.contains("tgtS0"), "{hardpoint_text}");
        assert!(!hardpoint_text.contains("STATION"), "{hardpoint_text}");
        // Required state tokens are retained.
        assert!(hardpoint_text.contains("aim("));
        assert!(hardpoint_text.contains("ammo"));
        // Every HP line stays within the compact single-line budget, so it
        // cannot wrap or clip at 125% UI scale.
        for line in hardpoint_text.lines() {
            // Budget: the near-worst-case compact line measures 74 chars;
            // the old full `tgtSTATION0` label would push it to 80.
            assert!(
                line.chars().count() <= 76,
                "line too long ({}): {line}",
                line.chars().count()
            );
        }

        // The summary keeps the full target label.
        let summary_text = app.world().entity(summary).get::<Text>().unwrap().as_str();
        assert!(summary_text.contains("TARGET STATION0"));
        let station_text = app.world().entity(station).get::<Text>().unwrap().as_str();
        assert!(station_text.contains("PROD#"));

        // Feedback is a single UTF-8-safe line bounded to the prefix plus
        // FEEDBACK_MAX_CHARS and three ASCII dots.
        let feedback_text = app.world().entity(feedback).get::<Text>().unwrap().as_str();
        assert!(!feedback_text.contains('\n'));
        assert!(feedback_text.starts_with("ERR "));
        assert!(feedback_text.ends_with("..."));
        assert!(
            feedback_text.chars().count() <= 4 + FEEDBACK_MAX_CHARS + 3,
            "{feedback_text}"
        );
    }
}
