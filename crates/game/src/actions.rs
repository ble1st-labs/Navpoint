//! Release-activated game actions and their explicit simulation commands.

use crate::{AppScreen, hardpoint_view::ArcViewSettings, settings::SettingsState};
use bevy::{prelude::*, ui_widgets::Activate};
use navpoint_simulation::{
    CargoTransferCommand, CargoTransferDirection, CommandQueue, CommandResults, CommandSuccess,
    DockedTo, EscapePodEjected, EscapePodRequestQueue, FIXED_WEAPON_MODULE, FireControl,
    HardpointType, ModuleInventory, ModuleSlot, ModuleType, NpcShip, ORE_CARGO, PlayerShip,
    Position, ProductionStartCommand, RepairRequestCommand, ShipClassId, ShipState,
    SimulationCommand, Station, StationDefense, StationHull, StationModuleInventory,
    TURRET_WEAPON_MODULE, TestSector, TurretMode, fire_control, first_station_module,
    queue_cargo_transfer, queue_command, queue_escape_pod_ejection, queue_repair_request,
    queue_weapon_target, stations_in, turret_mode,
};
use std::collections::VecDeque;

pub(crate) const ORE_TRANSFER_QUANTITY: f32 = 5.0;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum M2Action {
    Fire,
    /// The next of the four turret modes.
    CycleTurretMode,
    Target,
    Arcs,
    Module,
    Load,
    Unload,
    Repair,
    Production,
    Eject,
    Save,
    LoadGame,
    Disarm,
    ArmoryMount,
    ArmoryWeapon,
    ArmoryVariant,
    ArmorySize,
    ArmoryApply,
    ArmoryRemove,
    /// Next product of the builder in reach.
    BuildProduct,
    /// Order it.
    BuildOrder,
    /// Bring the missing goods from the terminal and the hold.
    BuildDeliver,
    /// Give a collecting order up.
    BuildCancel,
    /// Board a coupled ship of one's own, or take a finished one over.
    ShipConfirm,
    /// Open or close the order board of the terminal at hand.
    BoardToggle,
    /// Choose the next order on the board.
    BoardSelect,
    /// Take the chosen order.
    OrderAccept,
    /// Give an own order back.
    OrderReturn,
}

#[derive(Resource, Default)]
pub(crate) struct ActionRequests {
    pub(crate) items: VecDeque<M2Action>,
}

impl ActionRequests {
    pub(crate) fn push(&mut self, action: M2Action) {
        self.items.push_back(action);
    }
}

#[derive(Resource, Default)]
pub(crate) struct CommandFeedback {
    pub(crate) last_error: Option<String>,
    pub(crate) last_result: Option<String>,
}

#[derive(Resource, Default)]
pub(crate) struct WeaponControlState {
    /// Last requested player-wide fire state.  It is reconciled with the
    /// simulation whenever no command/result is pending.
    pub(crate) armed: bool,
    pub(crate) settings_open: bool,
}

#[derive(Resource, Default)]
pub(crate) struct TargetControlState {
    pub(crate) selected: Option<Entity>,
}

pub(crate) struct ActionPlugin;

impl Plugin for ActionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActionRequests>()
            .init_resource::<CommandFeedback>()
            .init_resource::<WeaponControlState>()
            .init_resource::<TargetControlState>()
            .init_resource::<crate::armory::ArmorySelection>()
            .add_observer(activate_action);
    }
}

/// Bevy's standard Button/Activate path emits this on release, not on press.
pub(crate) fn activate_action(
    activate: On<Activate>,
    actions: Query<&M2Action>,
    mut requests: ResMut<ActionRequests>,
    screen: Option<Res<AppScreen>>,
    settings: Option<Res<SettingsState>>,
) {
    if screen.is_some_and(|screen| *screen != AppScreen::Sector)
        || settings.is_some_and(|settings| settings.open)
    {
        return;
    }
    if let Ok(action) = actions.get(activate.entity) {
        requests.push(*action);
    }
}

pub(crate) fn read_action_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Option<Res<SettingsState>>,
    screen: Option<Res<AppScreen>>,
    mut requests: ResMut<ActionRequests>,
) {
    if settings.is_some_and(|settings| settings.open)
        || screen.is_some_and(|screen| *screen != AppScreen::Sector)
    {
        return;
    }
    for (key, action) in [
        (KeyCode::Space, M2Action::Fire),
        (KeyCode::KeyQ, M2Action::CycleTurretMode),
        (KeyCode::KeyT, M2Action::Target),
        (KeyCode::KeyG, M2Action::Arcs),
        (KeyCode::KeyM, M2Action::Module),
        (KeyCode::KeyL, M2Action::Load),
        (KeyCode::KeyU, M2Action::Unload),
        (KeyCode::KeyH, M2Action::Repair),
        (KeyCode::KeyP, M2Action::Production),
        (KeyCode::KeyX, M2Action::Eject),
        (KeyCode::F1, M2Action::BoardToggle),
        (KeyCode::F2, M2Action::BoardSelect),
        (KeyCode::F3, M2Action::OrderAccept),
        (KeyCode::F4, M2Action::OrderReturn),
        (KeyCode::F5, M2Action::Save),
        (KeyCode::F9, M2Action::LoadGame),
        (KeyCode::Digit1, M2Action::ArmoryMount),
        (KeyCode::Digit2, M2Action::ArmoryWeapon),
        (KeyCode::Digit3, M2Action::ArmoryVariant),
        (KeyCode::Digit4, M2Action::ArmorySize),
        (KeyCode::Digit5, M2Action::ArmoryApply),
        (KeyCode::Digit6, M2Action::ArmoryRemove),
        (KeyCode::Digit7, M2Action::BuildProduct),
        (KeyCode::Digit8, M2Action::BuildOrder),
        (KeyCode::Digit9, M2Action::BuildDeliver),
        (KeyCode::Digit0, M2Action::BuildCancel),
        (KeyCode::Enter, M2Action::ShipConfirm),
        (KeyCode::NumpadEnter, M2Action::ShipConfirm),
    ] {
        if keys.just_pressed(key) {
            requests.push(action);
        }
    }
}

fn player_entity(world: &mut World) -> Option<Entity> {
    if let Some(sector) = world.get_resource::<TestSector>() {
        return Some(sector.player);
    }
    let mut query = world.query_filtered::<Entity, With<PlayerShip>>();
    query.iter(world).next()
}

fn docked_context(world: &mut World) -> Option<(Entity, Entity)> {
    let player = player_entity(world)?;
    let docked = world.get::<DockedTo>(player)?.station;
    Some((player, docked))
}

fn local_error(world: &mut World, message: impl Into<String>) {
    let message = message.into();
    bevy::log::error!(
        target: "navpoint::commands",
        error = ?message,
        "Game action rejected"
    );
    world.init_resource::<CommandFeedback>();
    world.resource_mut::<CommandFeedback>().last_error = Some(message);
}

/// Weapon mounts of `ship` with their module, and who pulls their trigger.
fn weapon_mounts(world: &World, ship: Entity) -> Vec<(usize, u64, FireControl)> {
    let (Some(state), Some(inventory)) = (
        world.get::<ShipState>(ship),
        world.get::<ModuleInventory>(ship),
    ) else {
        return Vec::new();
    };
    inventory
        .hardpoints
        .iter()
        .enumerate()
        .filter_map(|(index, hardpoint)| {
            let module = hardpoint
                .module_instance_id
                .and_then(|id| inventory.module(id))?;
            let weapon = module
                .definition
                .weapon
                .filter(|_| module.definition.is_weapon())?;
            let definition = state.class.hardpoint_definitions.get(index)?;
            Some((
                index,
                module.instance_id,
                fire_control(world, ship, definition, weapon),
            ))
        })
        .collect()
}

/// Fixed weapons, launchers, mines and mining beams wait for FIRE; turrets and
/// point defense act on their own.
fn on_trigger(control: FireControl) -> bool {
    matches!(control, FireControl::Manual | FireControl::Mining)
}

fn all_player_weapons_armed(world: &mut World) -> bool {
    let Some(player) = player_entity(world) else {
        return false;
    };
    let mounts = weapon_mounts(world, player);
    let Some(inventory) = world.get::<ModuleInventory>(player) else {
        return false;
    };
    let mut found = false;
    for (index, instance_id, control) in mounts {
        if !on_trigger(control) {
            continue;
        }
        found = true;
        let active = inventory
            .module(instance_id)
            .is_some_and(|module| module.active);
        let hardpoint = &inventory.hardpoints[index];
        if !active || !hardpoint.enabled || !hardpoint.triggered {
            return false;
        }
    }
    found
}

/// Keep the turrets and the point defense of the player ship switched on: they
/// have no trigger of their own, the turret mode tells them what to do.  Waits
/// until earlier commands have been carried out, and stays out of the way while
/// the settings are open.
pub(crate) fn arm_automatic_mounts(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_some_and(|screen| *screen != AppScreen::Sector)
        || world
            .get_resource::<SettingsState>()
            .is_some_and(|settings| settings.open)
        || !commands_settled(world)
    {
        return;
    }
    let Some(player) = player_entity(world) else {
        return;
    };
    if world.get::<EscapePodEjected>(player).is_some() {
        return;
    }
    let mounts = weapon_mounts(world, player);
    let Some(inventory) = world.get::<ModuleInventory>(player) else {
        return;
    };
    let mut commands = Vec::new();
    for (index, instance_id, control) in mounts {
        if on_trigger(control) {
            continue;
        }
        let Some(module) = inventory.module(instance_id) else {
            continue;
        };
        if !module.active {
            commands.push(SimulationCommand::SetModuleActive {
                ship: player,
                instance_id,
                active: true,
            });
        } else if !inventory.hardpoints[index].enabled {
            commands.push(SimulationCommand::SetWeaponEnabled {
                ship: player,
                hardpoint_index: index,
                enabled: true,
            });
        }
    }
    for command in commands {
        queue_command(world, command);
    }
}

fn commands_settled(world: &World) -> bool {
    world
        .get_resource::<CommandQueue>()
        .is_none_or(|queue| queue.is_empty())
        && world
            .get_resource::<CommandResults>()
            .is_none_or(|results| results.items.is_empty())
}

fn sync_weapon_intent_if_settled(world: &mut World) {
    if !commands_settled(world) {
        return;
    }
    let armed = all_player_weapons_armed(world);
    world.init_resource::<WeaponControlState>();
    world.resource_mut::<WeaponControlState>().armed = armed;
}

/// Remove pending weapon-arming commands from the FIFO queue.  When the
/// settings modal opens, any FIRE commands queued in a previous frame without
/// an intervening fixed-step execution must not survive the modal disarm:
/// otherwise they would execute after the disarm commands and re-arm weapons
/// while the menu is open.  Only arming commands (`active`/`enabled`/
/// `triggered` = true) are dropped; disarm and unrelated commands retain
/// their FIFO order.
pub(crate) fn clear_pending_weapon_arming_commands(world: &mut World) {
    let Some(mut queue) = world.get_resource_mut::<CommandQueue>() else {
        return;
    };
    queue.commands.retain(|command| {
        !matches!(
            command,
            SimulationCommand::SetModuleActive { active: true, .. }
                | SimulationCommand::SetWeaponEnabled { enabled: true, .. }
                | SimulationCommand::SetWeaponTrigger {
                    triggered: true,
                    ..
                }
                | SimulationCommand::SetStationDefenseEnabled { enabled: true, .. }
                | SimulationCommand::SetStationDefenseTrigger {
                    triggered: true,
                    ..
                }
        )
    });
}

/// Process requests in FIFO order.  This is an exclusive system so station
/// lookup uses the same public simulation helpers as headless users.
pub(crate) fn process_action_requests(world: &mut World) {
    // The exclusive system is also a hard barrier for requests synthesized by
    // tests or deferred observers: no M2 action is performed outside Sector.
    if world
        .get_resource::<AppScreen>()
        .is_some_and(|screen| *screen != AppScreen::Sector)
    {
        if let Some(mut requests) = world.get_resource_mut::<ActionRequests>() {
            requests.items.clear();
        }
        return;
    }
    world.init_resource::<ActionRequests>();
    world.init_resource::<CommandFeedback>();
    world.init_resource::<WeaponControlState>();
    world.init_resource::<TargetControlState>();
    world.init_resource::<ArcViewSettings>();

    sync_weapon_intent_if_settled(world);
    let settings_open = world
        .get_resource::<SettingsState>()
        .is_some_and(|settings| settings.open);
    if settings_open && let Some(mut queue) = world.get_resource_mut::<EscapePodRequestQueue>() {
        queue.clear();
    }
    let was_open = world
        .get_resource::<WeaponControlState>()
        .is_some_and(|state| state.settings_open);
    let has_disarm_request = world
        .get_resource::<ActionRequests>()
        .is_some_and(|requests| requests.items.contains(&M2Action::Disarm));
    if settings_open && !was_open && !has_disarm_request {
        clear_pending_weapon_arming_commands(world);
        disarm_weapons(world);
    }

    let requests = {
        let mut requests = world.resource_mut::<ActionRequests>();
        std::mem::take(&mut requests.items)
    };
    for action in requests {
        // The modal is a hard input barrier, including for requests that were
        // already queued when it opened.  Only the safety disarm may run.
        if settings_open && action != M2Action::Disarm {
            continue;
        }
        // A freshly accepted action replaces stale feedback so a result-less
        // action (for example ARCS) cannot leave an old red ERR forever.  A
        // local rejection below or a later failed command sets a new error.
        world.resource_mut::<CommandFeedback>().last_error = None;
        perform_action(world, action);
    }
    world.resource_mut::<WeaponControlState>().settings_open = settings_open;
}

/// Reapply the manual target selection to a freshly mounted hardpoint.
///
/// Mounting a module on an empty hardpoint installs fresh weapon state whose
/// target is `None`, so TARGET followed by MOUNT used to lose the assignment.
/// After a successful `ModuleMounted` result this queues an explicit
/// `AssignTarget` for the mounted slot through the normal command FIFO.  The
/// system runs in Update before `logging::drain_m2_events` drains the results;
/// the queued command executes in the next fixed step. This only reapplies
/// the existing `TargetControlState.selected`; it never acquires a target.
/// An ejected selection is rejected even before the app drains its event, so
/// the later selection cleanup cannot leave a stale reapplication behind.
pub(crate) fn reapply_target_after_mount(world: &mut World) {
    if world
        .get_resource::<AppScreen>()
        .is_some_and(|screen| *screen != AppScreen::Sector)
    {
        return;
    }
    let Some(selected) = world
        .get_resource::<TargetControlState>()
        .and_then(|state| state.selected)
    else {
        return;
    };
    if world.get::<EscapePodEjected>(selected).is_some() {
        return;
    }
    let Some(results) = world.get_resource::<CommandResults>() else {
        return;
    };
    let mut mounted = Vec::new();
    for result in &results.items {
        match (&result.command, &result.result) {
            (
                &SimulationCommand::MountModule {
                    ship,
                    slot: ModuleSlot::Hardpoint(hardpoint_index),
                    ..
                },
                Ok(CommandSuccess::ModuleMounted(_)),
            )
            | (
                &SimulationCommand::SwapWeapon {
                    ship,
                    hardpoint_index,
                    ..
                },
                Ok(CommandSuccess::WeaponSwapped(Some(_))),
            ) => mounted.push((ship, hardpoint_index)),
            _ => {}
        }
    }
    for (ship, hardpoint_index) in mounted {
        queue_weapon_target(world, ship, hardpoint_index, Some(selected));
    }
}

fn perform_action(world: &mut World, action: M2Action) {
    match action {
        M2Action::Fire => toggle_fire(world),
        M2Action::CycleTurretMode => cycle_turret_mode(world),
        M2Action::Target => cycle_target(world),
        M2Action::Arcs => toggle_arcs(world),
        M2Action::Module => toggle_external_weapon(world),
        M2Action::Load => transfer_ore(world, CargoTransferDirection::Load),
        M2Action::Unload => transfer_ore(world, CargoTransferDirection::Unload),
        M2Action::Repair => toggle_repair(world),
        M2Action::Production => toggle_production(world),
        M2Action::Eject => eject_target(world),
        M2Action::Save => save_game_action(world),
        M2Action::LoadGame => load_game_action(world),
        M2Action::Disarm => disarm_weapons(world),
        M2Action::ArmoryMount
        | M2Action::ArmoryWeapon
        | M2Action::ArmoryVariant
        | M2Action::ArmorySize
        | M2Action::ArmoryApply
        | M2Action::ArmoryRemove => crate::armory::perform(world, action),
        M2Action::BuildProduct
        | M2Action::BuildOrder
        | M2Action::BuildDeliver
        | M2Action::BuildCancel
        | M2Action::ShipConfirm => crate::build_panel::perform(world, action),
        M2Action::BoardToggle
        | M2Action::BoardSelect
        | M2Action::OrderAccept
        | M2Action::OrderReturn => crate::order_panel::perform(world, action),
    }
}

fn save_game_action(world: &mut World) {
    let outcome = crate::save_load::default_save_directory()
        .map_err(|e| format!("{e}"))
        .and_then(|dir| crate::save_load::save_game_to(world, &dir));
    world.init_resource::<CommandFeedback>();
    let mut feedback = world.resource_mut::<CommandFeedback>();
    match outcome {
        Ok(sector_id) => {
            info!(target: "navpoint::simulation", sector_id, "Game saved to SQLite");
            feedback.last_result = Some(format!("SAVE: OK (S{sector_id})"));
            feedback.last_error = None;
        }
        Err(error) => {
            error!(target: "navpoint::simulation", %error, "Game save failed");
            feedback.last_result = None;
            feedback.last_error = Some(format!("SAVE: {error}"));
        }
    }
}

fn load_game_action(world: &mut World) {
    let outcome = crate::save_load::default_save_directory()
        .map_err(|e| format!("{e}"))
        .and_then(|dir| crate::save_load::load_game_from(world, &dir));
    world.init_resource::<CommandFeedback>();
    let mut feedback = world.resource_mut::<CommandFeedback>();
    match outcome {
        Ok(sector_id) => {
            info!(target: "navpoint::simulation", sector_id, "Game loaded from SQLite");
            feedback.last_result = Some(format!("LOAD: OK (S{sector_id})"));
            feedback.last_error = None;
        }
        Err(error) => {
            error!(target: "navpoint::simulation", %error, "Game load failed");
            feedback.last_result = None;
            feedback.last_error = Some(format!("LOAD: {error}"));
        }
    }
}

fn eject_target(world: &mut World) {
    let selected = world
        .get_resource::<TargetControlState>()
        .and_then(|state| state.selected);
    let Some(target) = selected else {
        local_error(world, "EJECT: target an NPC first");
        return;
    };
    if world.get::<PlayerShip>(target).is_some() || world.get::<NpcShip>(target).is_none() {
        local_error(world, "EJECT: selected target is not an NPC");
        return;
    }
    if world.get::<EscapePodEjected>(target).is_some() {
        local_error(world, "EJECT: NPC has already ejected");
        return;
    }
    queue_escape_pod_ejection(world, target);
    world.init_resource::<CommandFeedback>();
    world.resource_mut::<CommandFeedback>().last_result = Some("EJECT requested".to_string());
    bevy::log::info!(
        target: "navpoint::input",
        player = ?player_entity(world),
        target = ?target,
        "Escape pod ejection requested"
    );
}

fn toggle_fire(world: &mut World) {
    let Some(player) = player_entity(world) else {
        local_error(world, "FIRE: no player ship");
        return;
    };
    world.init_resource::<WeaponControlState>();
    let enabled = !world.resource::<WeaponControlState>().armed;
    if world.get::<ModuleInventory>(player).is_none() {
        local_error(world, "FIRE: player has no module inventory");
        return;
    }
    let mounts = weapon_mounts(world, player)
        .into_iter()
        .filter(|&(_, _, control)| on_trigger(control))
        .collect::<Vec<_>>();
    if mounts.is_empty() {
        local_error(world, "FIRE: no weapons on the trigger");
        return;
    }

    // Keep this order stable: module gate, hardpoint gate, persistent trigger.
    for (index, instance_id, _) in mounts {
        queue_command(
            world,
            SimulationCommand::SetModuleActive {
                ship: player,
                instance_id,
                active: enabled,
            },
        );
        queue_command(
            world,
            SimulationCommand::SetWeaponEnabled {
                ship: player,
                hardpoint_index: index,
                enabled,
            },
        );
        queue_command(
            world,
            SimulationCommand::SetWeaponTrigger {
                ship: player,
                hardpoint_index: index,
                triggered: enabled,
            },
        );
    }
    world.resource_mut::<WeaponControlState>().armed = enabled;
    bevy::log::info!(
        target: "navpoint::input",
        player = ?player,
        enabled,
        "Player weapon fire toggled"
    );
}

/// Defend, my target, fire at will, off and again from the start.
fn cycle_turret_mode(world: &mut World) {
    let Some(player) = player_entity(world) else {
        local_error(world, "TURRET: no player ship");
        return;
    };
    // A mode that is still waiting in the queue counts as the current one.
    let current = world
        .get_resource::<CommandQueue>()
        .and_then(|queue| {
            queue
                .commands
                .iter()
                .rev()
                .find_map(|command| match command {
                    SimulationCommand::SetTurretMode { ship, mode } if *ship == player => {
                        Some(*mode)
                    }
                    _ => None,
                })
        })
        .unwrap_or_else(|| turret_mode(world, player));
    let index = TurretMode::ALL
        .iter()
        .position(|mode| *mode == current)
        .unwrap_or(0);
    let mode = TurretMode::ALL[(index + 1) % TurretMode::ALL.len()];
    queue_command(
        world,
        SimulationCommand::SetTurretMode { ship: player, mode },
    );
    world.init_resource::<CommandFeedback>();
    world.resource_mut::<CommandFeedback>().last_result = Some(format!("TURRET: {}", mode.name()));
    bevy::log::info!(
        target: "navpoint::input",
        mode = mode.id(),
        "Player turret mode changed"
    );
}

/// Modelled stations join the target list this close to the player.
const STATION_TARGET_RANGE: f32 = 900.0;

/// Modelled stations of the sector whose hull is in reach, nearest first.
/// Wrecks have nothing left to shoot.
fn nearby_installations(world: &mut World, sector: u32, player: Entity) -> Vec<Entity> {
    let Some(from) = world.get::<Position>(player).map(|position| position.0) else {
        return Vec::new();
    };
    let mut near = stations_in(world, sector)
        .into_iter()
        .filter(|station| {
            world
                .get::<StationHull>(station.entity)
                .is_some_and(|hull| hull.hull > 0.0)
        })
        .map(|station| {
            let distance = station.hit_point(from, None).distance(from);
            (station.entity, distance)
        })
        .filter(|&(_, distance)| distance <= STATION_TARGET_RANGE)
        .collect::<Vec<_>>();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near.into_iter().map(|(entity, _)| entity).collect()
}

/// The manual target order is NPCs in TestSector order, then stations in
/// TestSector order, then the modelled stations within reach.  No automatic
/// acquisition is done.
fn cycle_target(world: &mut World) {
    let Some(sector) = world.get_resource::<TestSector>().cloned() else {
        local_error(world, "TARGET: no TestSector");
        return;
    };
    let Some(player) = player_entity(world) else {
        local_error(world, "TARGET: no player ship");
        return;
    };
    let installations = nearby_installations(world, sector.id, player);
    let targets = sector
        .npcs
        .into_iter()
        .filter(|npc| world.get::<EscapePodEjected>(*npc).is_none())
        .chain(sector.stations)
        .chain(installations)
        .collect::<Vec<_>>();
    if targets.is_empty() {
        local_error(world, "TARGET: no NPC or station entities");
        return;
    }
    let Some(inventory) = world.get::<ModuleInventory>(player) else {
        local_error(world, "TARGET: player has no module inventory");
        return;
    };
    let hardpoint_count = inventory.hardpoints.len();
    world.init_resource::<TargetControlState>();
    // Derive the cursor from the current, filtered list. A separate index
    // becomes stale when ejection removes the selected NPC from that list.
    let selected = world.resource::<TargetControlState>().selected;
    let index = selected
        .and_then(|selected| targets.iter().position(|candidate| *candidate == selected))
        .map_or(0, |current| (current + 1) % targets.len());
    let target = targets[index];
    for hardpoint_index in 0..hardpoint_count {
        queue_weapon_target(world, player, hardpoint_index, Some(target));
    }
    world.resource_mut::<TargetControlState>().selected = Some(target);
    bevy::log::info!(
        target: "navpoint::input",
        player = ?player,
        target = ?target,
        hardpoints = hardpoint_count,
        "Manual target assigned"
    );
}

fn toggle_arcs(world: &mut World) {
    world.init_resource::<ArcViewSettings>();
    let mut settings = world.resource_mut::<ArcViewSettings>();
    settings.player = !settings.player;
    bevy::log::info!(
        target: "navpoint::input",
        player_arcs = settings.player,
        "Hardpoint arc visibility toggled"
    );
}

fn toggle_external_weapon(world: &mut World) {
    let Some((player, _station)) = docked_context(world) else {
        local_error(world, "MODULE: dock before changing hardpoint 1");
        return;
    };
    let definition = world.get::<ShipState>(player).and_then(|state| {
        let hardpoint = state.class.hardpoint_definitions.get(1)?;
        match (state.class.id, hardpoint.id) {
            (ShipClassId::Standard, "standard_external_fixed")
                if hardpoint.hardpoint_type == HardpointType::External
                    && !hardpoint.is_rotating() =>
            {
                Some(&FIXED_WEAPON_MODULE)
            }
            (ShipClassId::Scout, "scout_external_turret")
                if hardpoint.hardpoint_type == HardpointType::External
                    && hardpoint.is_rotating() =>
            {
                Some(&TURRET_WEAPON_MODULE)
            }
            _ => None,
        }
    });
    let Some(definition) = definition else {
        local_error(world, "MODULE: hardpoint 1 is unavailable for this class");
        return;
    };
    let occupant = world
        .get::<ModuleInventory>(player)
        .and_then(|inventory| inventory.hardpoints.get(1))
        .and_then(|hardpoint| hardpoint.module_instance_id);
    if let Some(instance_id) = occupant {
        queue_command(
            world,
            SimulationCommand::UnmountModule {
                ship: player,
                instance_id,
            },
        );
    } else {
        queue_command(
            world,
            SimulationCommand::MountModule {
                ship: player,
                definition,
                slot: ModuleSlot::Hardpoint(1),
            },
        );
    }
}

fn transfer_ore(world: &mut World, direction: CargoTransferDirection) {
    let Some((player, station)) = docked_context(world) else {
        local_error(world, "CARGO: dock before transferring Ore");
        return;
    };
    queue_cargo_transfer(
        world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ORE_CARGO,
            quantity: ORE_TRANSFER_QUANTITY,
            direction,
        },
    );
}

fn toggle_repair(world: &mut World) {
    let Some((player, station)) = docked_context(world) else {
        local_error(world, "REPAIR: dock before requesting repair");
        return;
    };
    let Some(instance_id) = first_station_module(world, station, ModuleType::Repair) else {
        local_error(world, "REPAIR: station has no repair module");
        return;
    };
    let cancel = world
        .get::<StationModuleInventory>(station)
        .and_then(|inventory| inventory.module(instance_id))
        .is_some_and(|module| module.repair.enabled || module.repair.target.is_some());
    if cancel {
        queue_command(
            world,
            SimulationCommand::CancelRepair {
                station,
                instance_id,
            },
        );
    } else {
        queue_command(
            world,
            SimulationCommand::SetStationModuleActive {
                station,
                instance_id,
                active: true,
            },
        );
        queue_repair_request(world, RepairRequestCommand::new(station, player));
    }
}

fn toggle_production(world: &mut World) {
    let Some((_player, station)) = docked_context(world) else {
        local_error(world, "PRODUCTION: dock before changing production");
        return;
    };
    let Some(instance_id) = first_station_module(world, station, ModuleType::Production) else {
        local_error(world, "PRODUCTION: station has no production module");
        return;
    };
    let state = world
        .get::<StationModuleInventory>(station)
        .and_then(|inventory| inventory.module(instance_id))
        .map(|module| {
            (
                module.active,
                module.production.running,
                module.production.enabled,
            )
        });
    let Some((active, running, enabled)) = state else {
        local_error(world, "PRODUCTION: production module disappeared");
        return;
    };
    if running {
        if !active {
            queue_command(
                world,
                SimulationCommand::SetStationModuleActive {
                    station,
                    instance_id,
                    active: true,
                },
            );
        }
        queue_command(
            world,
            SimulationCommand::SetProductionEnabled {
                station,
                instance_id,
                enabled: !enabled,
            },
        );
    } else {
        queue_command(
            world,
            SimulationCommand::SetStationModuleActive {
                station,
                instance_id,
                active: true,
            },
        );
        queue_command(
            world,
            SimulationCommand::StartProduction(ProductionStartCommand::default_recipe(
                station,
                instance_id,
            )),
        );
    }
}

/// Clear every active ship/station weapon gate through FIFO commands.  The
/// simulation remains the sole owner of the actual state; this function only
/// queues commands and never edits inventories directly.
pub(crate) fn disarm_weapons(world: &mut World) {
    let mut commands = Vec::new();
    {
        let mut query = world.query_filtered::<(
            Entity,
            &ShipState,
            &ModuleInventory,
            Has<navpoint_simulation::NpcMiner>,
        ), Without<EscapePodEjected>>();
        for (ship, state, inventory, is_npc_miner) in query.iter(world) {
            for (index, hardpoint) in inventory.hardpoints.iter().enumerate() {
                if is_npc_miner
                    && state
                        .class
                        .hardpoint_definitions
                        .get(hardpoint.definition_index)
                        .is_some_and(|def| {
                            def.hardpoint_type == navpoint_simulation::HardpointType::Utility
                        })
                {
                    continue;
                }
                let module_active = hardpoint
                    .module_instance_id
                    .and_then(|id| inventory.module(id))
                    .is_some_and(|module| module.active);
                if !hardpoint.triggered && !hardpoint.enabled && !module_active {
                    continue;
                }
                commands.push(SimulationCommand::SetWeaponTrigger {
                    ship,
                    hardpoint_index: index,
                    triggered: false,
                });
                commands.push(SimulationCommand::SetWeaponEnabled {
                    ship,
                    hardpoint_index: index,
                    enabled: false,
                });
            }
        }
    }
    {
        let mut query = world
            .query_filtered::<(Entity, &StationDefense, &StationModuleInventory), With<Station>>();
        for (station, defense, modules) in query.iter(world) {
            let module_active = defense
                .module_instance_id
                .and_then(|id| modules.module(id))
                .is_some_and(|module| module.active);
            if !defense.triggered && !defense.enabled && !module_active {
                continue;
            }
            commands.push(SimulationCommand::SetStationDefenseTrigger {
                station,
                triggered: false,
            });
            commands.push(SimulationCommand::SetStationDefenseEnabled {
                station,
                enabled: false,
            });
        }
    }
    let count = commands.len();
    for command in commands {
        queue_command(world, command);
    }
    world.init_resource::<WeaponControlState>();
    world.resource_mut::<WeaponControlState>().armed = false;
    bevy::log::info!(
        target: "navpoint::input",
        commands = count,
        "Persistent weapon triggers disarmed for settings"
    );
}

#[cfg(test)]
mod tests {
    use super::{
        ActionRequests, CommandFeedback, M2Action, TargetControlState, WeaponControlState,
        arm_automatic_mounts, cycle_target, disarm_weapons, perform_action,
        process_action_requests, reapply_target_after_mount, toggle_fire,
    };
    use crate::{hardpoint_view::ArcViewSettings, settings::SettingsState};
    use bevy::prelude::*;
    use navpoint_simulation::{
        CargoError, CommandError, CommandQueue, CommandResults, CommandSuccess, DockedTo,
        EscapePodEjected, EscapePodRequestQueue, ModuleInventory, ModuleSlot, SimulationCommand,
        StationModuleError, TURRET_WEAPON_MODULE, TestSector, TurretMode, execute_queued,
        spawn_game_sector, spawn_test_sector, step, turret_mode,
    };

    fn world() -> World {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        world.init_resource::<ActionRequests>();
        world.init_resource::<WeaponControlState>();
        world.init_resource::<TargetControlState>();
        world
    }

    #[test]
    fn manual_target_cycle_is_ordered_and_queues_every_hardpoint() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let player = sector.player;
        let count = world
            .get::<ModuleInventory>(player)
            .unwrap()
            .hardpoints
            .len();
        let expected = sector
            .npcs
            .into_iter()
            .chain(sector.stations)
            .collect::<Vec<_>>();
        for target in expected {
            world.resource_mut::<CommandQueue>().commands.clear();
            cycle_target(&mut world);
            let queue = world.resource::<CommandQueue>();
            assert_eq!(queue.len(), count);
            for (index, command) in queue.commands.iter().enumerate() {
                assert_eq!(
                    *command,
                    SimulationCommand::AssignTarget {
                        owner: player,
                        hardpoint_index: index,
                        target: Some(target),
                    }
                );
            }
        }
    }

    #[test]
    fn fire_queues_module_enable_and_persistent_trigger_in_fifo_order() {
        let mut world = world();
        let player = world.resource::<TestSector>().player;
        toggle_fire(&mut world);
        let queue = world.resource::<CommandQueue>();
        // Only the fixed gun on hardpoint 0; the turret follows its mode.
        assert_eq!(queue.len(), 3);
        for (index, command) in queue.commands.iter().enumerate() {
            let hardpoint_index = 0;
            match index % 3 {
                0 => assert!(matches!(
                    command,
                    SimulationCommand::SetModuleActive { ship, active: true, .. } if *ship == player
                )),
                1 => assert_eq!(
                    *command,
                    SimulationCommand::SetWeaponEnabled {
                        ship: player,
                        hardpoint_index,
                        enabled: true,
                    }
                ),
                _ => assert_eq!(
                    *command,
                    SimulationCommand::SetWeaponTrigger {
                        ship: player,
                        hardpoint_index,
                        triggered: true,
                    }
                ),
            }
        }
    }

    #[test]
    fn turrets_are_switched_on_without_fire_and_again_after_the_settings() {
        let mut world = world();
        let player = world.resource::<TestSector>().player;
        let turret_on = |world: &World| {
            let inventory = world.get::<ModuleInventory>(player).unwrap();
            let turret = &inventory.hardpoints[2];
            let module = inventory
                .module(turret.module_instance_id.unwrap())
                .unwrap();
            module.active && turret.enabled && !turret.triggered
        };
        let settle = |world: &mut World| {
            execute_queued(world);
            world.resource_mut::<CommandResults>().clear();
        };

        arm_automatic_mounts(&mut world);
        assert_eq!(world.resource::<CommandQueue>().len(), 1);
        // Nothing is queued twice while a command is still waiting.
        arm_automatic_mounts(&mut world);
        assert_eq!(world.resource::<CommandQueue>().len(), 1);
        settle(&mut world);
        assert!(turret_on(&world));
        arm_automatic_mounts(&mut world);
        assert!(world.resource::<CommandQueue>().is_empty());

        disarm_weapons(&mut world);
        settle(&mut world);
        assert!(!turret_on(&world));
        world.init_resource::<SettingsState>();
        world.resource_mut::<SettingsState>().open = true;
        arm_automatic_mounts(&mut world);
        assert!(world.resource::<CommandQueue>().is_empty());
        world.resource_mut::<SettingsState>().open = false;
        arm_automatic_mounts(&mut world);
        settle(&mut world);
        assert!(turret_on(&world));
    }

    #[test]
    fn the_turret_button_steps_through_the_four_modes() {
        let mut world = world();
        let player = world.resource::<TestSector>().player;
        let mut seen = Vec::new();
        for _ in 0..5 {
            perform_action(&mut world, M2Action::CycleTurretMode);
            execute_queued(&mut world);
            seen.push(turret_mode(&world, player));
        }
        assert_eq!(
            seen,
            [
                TurretMode::MyTarget,
                TurretMode::FireAtWill,
                TurretMode::Off,
                TurretMode::Defend,
                TurretMode::MyTarget,
            ]
        );
        // Two presses before a step still move two modes on.
        world.resource_mut::<CommandQueue>().commands.clear();
        perform_action(&mut world, M2Action::CycleTurretMode);
        perform_action(&mut world, M2Action::CycleTurretMode);
        execute_queued(&mut world);
        assert_eq!(turret_mode(&world, player), TurretMode::Off);
    }

    #[test]
    fn fire_commands_execute_and_toggle_back_off() {
        let mut world = world();
        let player = world.resource::<TestSector>().player;
        toggle_fire(&mut world);
        execute_queued(&mut world);
        {
            let inventory = world.get::<ModuleInventory>(player).unwrap();
            let fixed = &inventory.hardpoints[0];
            let module = inventory.module(fixed.module_instance_id.unwrap()).unwrap();
            assert!(module.active);
            assert!(fixed.enabled);
            assert!(fixed.triggered);
            let turret = &inventory.hardpoints[2];
            let module = inventory
                .module(turret.module_instance_id.unwrap())
                .unwrap();
            assert!(!module.active);
            assert!(!turret.triggered);
        }
        world
            .resource_mut::<navpoint_simulation::CommandResults>()
            .clear();
        toggle_fire(&mut world);
        execute_queued(&mut world);
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        for hardpoint in &inventory.hardpoints {
            let Some(module) = hardpoint
                .module_instance_id
                .and_then(|id| inventory.module(id))
            else {
                continue;
            };
            if module.definition.is_weapon() {
                assert!(!module.active);
                assert!(!hardpoint.enabled);
                assert!(!hardpoint.triggered);
            }
        }
    }

    #[test]
    fn docked_actions_execute_and_empty_stock_errors_are_preserved() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let player = sector.player;
        let station = sector.stations[0];
        world.entity_mut(player).insert(DockedTo { station });

        perform_action(&mut world, M2Action::Module);
        assert!(matches!(
            world.resource::<CommandQueue>().commands.front(),
            Some(SimulationCommand::MountModule {
                slot: navpoint_simulation::ModuleSlot::Hardpoint(1),
                ..
            })
        ));
        execute_queued(&mut world);
        assert!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1]
                .module_instance_id
                .is_some()
        );
        world
            .resource_mut::<navpoint_simulation::CommandResults>()
            .clear();
        perform_action(&mut world, M2Action::Module);
        assert!(matches!(
            world.resource::<CommandQueue>().commands.front(),
            Some(SimulationCommand::UnmountModule { .. })
        ));
        execute_queued(&mut world);
        assert!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1]
                .module_instance_id
                .is_none()
        );

        world
            .resource_mut::<navpoint_simulation::CommandResults>()
            .clear();
        perform_action(&mut world, M2Action::Load);
        perform_action(&mut world, M2Action::Production);
        execute_queued(&mut world);
        let results = &world
            .resource::<navpoint_simulation::CommandResults>()
            .items;
        assert_eq!(results.len(), 3);
        assert!(results.iter().any(|result| {
            result.result == Err(CommandError::Cargo(CargoError::InsufficientStock))
        }));
        assert!(results.iter().any(|result| {
            result.result
                == Err(CommandError::StationModule(StationModuleError::Cargo(
                    CargoError::InsufficientStock,
                )))
        }));
    }

    #[test]
    fn settings_open_disarms_through_commands_not_direct_mutation() {
        let mut world = world();
        let player = world.resource::<TestSector>().player;
        {
            let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
            inventory.hardpoints[0].enabled = true;
            inventory.hardpoints[0].triggered = true;
            let id = inventory.hardpoints[0].module_instance_id.unwrap();
            inventory.module_mut(id).unwrap().active = true;
        }
        world.init_resource::<SettingsState>();
        world.resource_mut::<SettingsState>().open = true;
        world.resource_mut::<ActionRequests>().push(M2Action::Fire);
        process_action_requests(&mut world);
        // No simulation step has run, so the actual state is still unchanged.
        assert!(world.get::<ModuleInventory>(player).unwrap().hardpoints[0].triggered);
        assert!(!world.resource::<CommandQueue>().is_empty());
        assert!(
            !world
                .resource::<CommandQueue>()
                .commands
                .iter()
                .any(|command| {
                    matches!(
                        command,
                        SimulationCommand::SetModuleActive { active: true, .. }
                    )
                })
        );
        execute_queued(&mut world);
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        assert!(!inventory.hardpoints[0].triggered);
        assert!(!inventory.hardpoints[0].enabled);
    }

    #[test]
    fn disarm_also_covers_active_npc_and_station_gates() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let npc = sector.npcs[0];
        world.get_mut::<ModuleInventory>(npc).unwrap().hardpoints[0].triggered = true;
        let station = sector.stations[0];
        world
            .get_mut::<navpoint_simulation::StationDefense>(station)
            .unwrap()
            .triggered = true;
        disarm_weapons(&mut world);
        let queue = world.resource::<CommandQueue>();
        assert!(queue.commands.iter().any(|command| matches!(
            command,
            SimulationCommand::SetWeaponTrigger { ship, triggered: false, .. } if *ship == npc
        )));
        assert!(queue.commands.iter().any(|command| matches!(
            command,
            SimulationCommand::SetStationDefenseTrigger { station: actual, triggered: false } if *actual == station
        )));
    }

    #[test]
    fn accepted_actions_clear_stale_error_and_local_rejection_replaces_it() {
        let mut world = world();
        world.init_resource::<CommandFeedback>();
        world.init_resource::<ArcViewSettings>();

        // A result-less action (ARCS) must not leave an old red ERR forever.
        world.resource_mut::<CommandFeedback>().last_error = Some("old error".to_string());
        world.resource_mut::<ActionRequests>().push(M2Action::Arcs);
        process_action_requests(&mut world);
        assert_eq!(world.resource::<CommandFeedback>().last_error, None);
        assert!(world.resource::<ArcViewSettings>().player);

        // A locally rejected action replaces the stale error with the new one.
        world.resource_mut::<CommandFeedback>().last_error = Some("old error".to_string());
        world.resource_mut::<ActionRequests>().push(M2Action::Load);
        process_action_requests(&mut world);
        assert_eq!(
            world.resource::<CommandFeedback>().last_error.as_deref(),
            Some("CARGO: dock before transferring Ore")
        );
    }

    #[test]
    fn modal_blocked_actions_do_not_clear_the_current_error() {
        let mut world = world();
        world.init_resource::<CommandFeedback>();
        world.init_resource::<SettingsState>();
        world.resource_mut::<SettingsState>().open = true;
        world.resource_mut::<CommandFeedback>().last_error = Some("keep me".to_string());
        world.resource_mut::<ActionRequests>().push(M2Action::Fire);
        process_action_requests(&mut world);
        assert_eq!(
            world.resource::<CommandFeedback>().last_error.as_deref(),
            Some("keep me")
        );
        assert!(world.resource::<CommandQueue>().is_empty());
    }

    #[test]
    fn mount_reapplies_the_selected_target_to_the_mounted_hardpoint() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let player = sector.player;
        let station = sector.stations[0];
        let target = sector.npcs[0];
        world.entity_mut(player).insert(DockedTo { station });

        // TARGET first: every hardpoint (including the empty hardpoint 1)
        // receives the manual selection.
        cycle_target(&mut world);
        execute_queued(&mut world);
        assert_eq!(
            world.resource::<TargetControlState>().selected,
            Some(target)
        );
        assert_eq!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1].target,
            Some(target)
        );
        assert!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1]
                .module_instance_id
                .is_none()
        );
        world.resource_mut::<CommandResults>().clear();
        world.resource_mut::<CommandQueue>().commands.clear();

        // MOUNT on the empty hardpoint 1 installs fresh weapon state whose
        // target is reset to None.
        perform_action(&mut world, M2Action::Module);
        execute_queued(&mut world);
        assert!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1]
                .module_instance_id
                .is_some()
        );
        assert_eq!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1].target,
            None
        );
        assert!(
            world
                .resource::<CommandResults>()
                .items
                .iter()
                .any(|result| matches!(
                    result.result,
                    Ok(navpoint_simulation::CommandSuccess::ModuleMounted(_))
                ))
        );

        // Before the results are drained, the ordered helper queues the
        // selected target back onto exactly the mounted hardpoint.
        reapply_target_after_mount(&mut world);
        let queue = world.resource::<CommandQueue>();
        assert_eq!(queue.len(), 1);
        assert_eq!(
            queue.commands.front(),
            Some(&SimulationCommand::AssignTarget {
                owner: player,
                hardpoint_index: 1,
                target: Some(target),
            })
        );
        execute_queued(&mut world);
        assert_eq!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1].target,
            Some(target)
        );
    }

    #[test]
    fn reapply_target_after_mount_is_inert_without_selection_or_success() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let player = sector.player;
        let station = sector.stations[0];
        world.entity_mut(player).insert(DockedTo { station });

        // No selection: nothing is queued even with a successful mount result.
        perform_action(&mut world, M2Action::Module);
        execute_queued(&mut world);
        reapply_target_after_mount(&mut world);
        assert!(world.resource::<CommandQueue>().is_empty());

        // A failed mount result never queues a reapply.
        world.resource_mut::<CommandResults>().clear();
        world.resource_mut::<TargetControlState>().selected = Some(sector.npcs[0]);
        world
            .resource_mut::<CommandResults>()
            .items
            .push(navpoint_simulation::CommandResult {
                command: SimulationCommand::MountModule {
                    ship: player,
                    definition: &navpoint_simulation::FIXED_WEAPON_MODULE,
                    slot: navpoint_simulation::ModuleSlot::Hardpoint(1),
                },
                result: Err(CommandError::Module(
                    navpoint_simulation::ModuleError::NotDocked,
                )),
            });
        reapply_target_after_mount(&mut world);
        assert!(world.resource::<CommandQueue>().is_empty());

        // Even a successful mount result must not reapply a selection whose
        // NPC was ejected before the app drained the corresponding event.
        let npc = sector.npcs[0];
        world.entity_mut(npc).insert(EscapePodEjected);
        world.resource_mut::<CommandResults>().clear();
        world
            .resource_mut::<CommandResults>()
            .items
            .push(navpoint_simulation::CommandResult {
                command: SimulationCommand::MountModule {
                    ship: player,
                    definition: &navpoint_simulation::FIXED_WEAPON_MODULE,
                    slot: navpoint_simulation::ModuleSlot::Hardpoint(1),
                },
                result: Ok(CommandSuccess::ModuleMounted(0)),
            });
        reapply_target_after_mount(&mut world);
        assert!(world.resource::<CommandQueue>().is_empty());
    }

    #[test]
    fn menu_open_clears_queued_fire_commands_before_disarm() {
        let mut world = world();
        let player = world.resource::<TestSector>().player;

        // Queue FIRE arming commands without executing them (simulating a
        // frame where no fixed-step ran between the keypress and the menu
        // opening).
        toggle_fire(&mut world);
        assert!(
            !world.resource::<CommandQueue>().is_empty(),
            "FIRE commands are pending"
        );

        // Open the settings menu.  The modal transition must drop the pending
        // arming commands so they cannot execute after the disarm.
        world.init_resource::<SettingsState>();
        world.resource_mut::<SettingsState>().open = true;
        process_action_requests(&mut world);

        let queue = world.resource::<CommandQueue>();
        assert!(
            !queue.commands.iter().any(|command| matches!(
                command,
                SimulationCommand::SetModuleActive { active: true, .. }
                    | SimulationCommand::SetWeaponEnabled { enabled: true, .. }
                    | SimulationCommand::SetWeaponTrigger {
                        triggered: true,
                        ..
                    }
            )),
            "no pending weapon-arming commands may survive the modal opening"
        );

        // After executing whatever remains, no weapon may be armed.
        execute_queued(&mut world);
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        for hardpoint in &inventory.hardpoints {
            let Some(module) = hardpoint
                .module_instance_id
                .and_then(|id| inventory.module(id))
            else {
                continue;
            };
            if module.definition.is_weapon() {
                assert!(!hardpoint.triggered, "weapon must not be triggered");
                assert!(!hardpoint.enabled, "weapon must not be enabled");
                assert!(!module.active, "weapon module must not be active");
            }
        }
    }

    #[test]
    fn eject_action_validates_target_and_target_cycle_skips_capsules() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let npc = sector.npcs[0];

        perform_action(&mut world, M2Action::Eject);
        assert_eq!(
            world.resource::<CommandFeedback>().last_error.as_deref(),
            Some("EJECT: target an NPC first")
        );
        world.resource_mut::<TargetControlState>().selected = Some(sector.stations[0]);
        perform_action(&mut world, M2Action::Eject);
        assert_eq!(
            world.resource::<CommandFeedback>().last_error.as_deref(),
            Some("EJECT: selected target is not an NPC")
        );

        world.resource_mut::<TargetControlState>().selected = Some(npc);
        perform_action(&mut world, M2Action::Eject);
        assert_eq!(world.resource::<EscapePodRequestQueue>().len(), 1);
        step(&mut world);
        assert!(world.get::<EscapePodEjected>(npc).is_some());

        world.resource_mut::<CommandQueue>().commands.clear();
        cycle_target(&mut world);
        assert_eq!(
            world.resource::<TargetControlState>().selected,
            Some(sector.npcs[1])
        );
        world.resource_mut::<TargetControlState>().selected = Some(npc);
        perform_action(&mut world, M2Action::Eject);
        assert_eq!(
            world.resource::<CommandFeedback>().last_error.as_deref(),
            Some("EJECT: NPC has already ejected")
        );
        assert!(world.resource::<EscapePodRequestQueue>().is_empty());
    }

    #[test]
    fn settings_barrier_clears_a_pending_ejection_before_the_next_step() {
        let mut world = world();
        let sector = world.resource::<TestSector>().clone();
        let npc = sector.npcs[0];
        world.resource_mut::<TargetControlState>().selected = Some(npc);
        perform_action(&mut world, M2Action::Eject);
        assert_eq!(world.resource::<EscapePodRequestQueue>().len(), 1);

        world.init_resource::<SettingsState>();
        world.resource_mut::<SettingsState>().open = true;
        process_action_requests(&mut world);
        assert!(world.resource::<EscapePodRequestQueue>().is_empty());
        step(&mut world);
        assert!(world.get::<EscapePodEjected>(npc).is_none());
    }

    #[test]
    fn game_scout_mount_action_uses_its_external_turret() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        let sector = world.resource::<TestSector>().clone();
        let player = sector.player;
        world.entity_mut(player).insert(DockedTo {
            station: sector.stations[0],
        });

        // Scout now starts with its dorsal turret mounted, so the first Module
        // press unmounts it and the second press remounts it.
        perform_action(&mut world, M2Action::Module);
        assert!(matches!(
            world.resource::<CommandQueue>().commands.front(),
            Some(SimulationCommand::UnmountModule { ship, .. }) if *ship == player
        ));
        execute_queued(&mut world);
        assert!(
            world.get::<ModuleInventory>(player).unwrap().hardpoints[1]
                .module_instance_id
                .is_none()
        );

        perform_action(&mut world, M2Action::Module);
        match world.resource::<CommandQueue>().commands.front() {
            Some(SimulationCommand::MountModule {
                definition,
                slot: ModuleSlot::Hardpoint(1),
                ..
            }) => assert!(std::ptr::eq(*definition, &TURRET_WEAPON_MODULE)),
            other => panic!("unexpected Scout mount command: {other:?}"),
        }
        execute_queued(&mut world);
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        let module_id = inventory.hardpoints[1].module_instance_id.unwrap();
        assert!(std::ptr::eq(
            inventory.module(module_id).unwrap().definition,
            &TURRET_WEAPON_MODULE
        ));
    }

    #[test]
    fn disarm_weapons_preserves_npc_miner_utility_lasers() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        let miner = *world
            .resource::<TestSector>()
            .npcs
            .iter()
            .find(|&&e| world.get::<navpoint_simulation::NpcMiner>(e).is_some())
            .expect("home miner");
        disarm_weapons(&mut world);
        execute_queued(&mut world);
        let state = world.get::<navpoint_simulation::ShipState>(miner).unwrap();
        let inv = world.get::<ModuleInventory>(miner).unwrap();
        let mut utility_count = 0;
        for hp in &inv.hardpoints {
            let def = &state.class.hardpoint_definitions[hp.definition_index];
            if def.hardpoint_type == navpoint_simulation::HardpointType::Utility {
                utility_count += 1;
                assert!(hp.enabled, "miner utility laser should remain enabled");
                assert!(
                    inv.module(hp.module_instance_id.unwrap()).unwrap().active,
                    "miner utility module should remain active"
                );
            }
        }
        assert_eq!(utility_count, 3);
    }
}
