//! The weapons of the player ship: every mount with weapon, variant, size and
//! ammunition, and while docked the exchange of a mount's weapon.  Changes go
//! through [`SimulationCommand::SwapWeapon`].

use bevy::prelude::*;
use navpoint_simulation::{
    CombatEffects, DockedTo, HardpointDefinition, HardpointType, MODULE_DEFINITIONS,
    ModuleDefinition, ModuleInventory, ModuleSize, PlayerShip, ShipClassDefinition, ShipState,
    SimulationCommand, TurretMode, WeaponDefinition, combat_effects, queue_command, turret_mode,
};

use crate::{
    AppScreen,
    actions::{CommandFeedback, M2Action},
    hud,
    settings_store::UserSettings,
};

/// Distance of the panel from the lower edge: docked it sits above the dock
/// line, in flight above the station warning as well.
const BOTTOM_DOCKED: f32 = 76.0;
const BOTTOM_FLYING: f32 = 124.0;
const BUTTONS_WIDTH: f32 = 3.0 * hud::ACTION_BUTTON_WIDTH + 2.0 * hud::PANEL_GAP;

/// The mount the docked buttons work on and the weapon chosen for it but not
/// yet mounted.
#[derive(Resource, Default)]
pub(crate) struct ArmorySelection {
    mount: usize,
    preview: Option<&'static ModuleDefinition>,
}

/// The weapons a mount takes, one module per weapon, sorted by weapon, variant
/// and size.
pub(crate) fn candidates(mount: &HardpointDefinition) -> Vec<&'static ModuleDefinition> {
    let mut list: Vec<&'static ModuleDefinition> = Vec::new();
    for module in MODULE_DEFINITIONS {
        let Some(weapon) = module.weapon else {
            continue;
        };
        if mount.accepts(module)
            && !list
                .iter()
                .any(|known| known.weapon.is_some_and(|known| known.id == weapon.id))
        {
            list.push(module);
        }
    }
    list.sort_by_key(|module| sort_key(module));
    list
}

fn sort_key(module: &ModuleDefinition) -> (u8, bool, u8, u8) {
    module.weapon.map_or((u8::MAX, false, 0, 0), |weapon| {
        (
            weapon.family as u8,
            weapon.rotating,
            weapon.variant as u8,
            weapon.size as u8,
        )
    })
}

/// The mounts of a hull which take weapons at all.
pub(crate) fn weapon_mounts(class: &ShipClassDefinition) -> Vec<usize> {
    (0..class.hardpoint_definitions.len())
        .filter(|&index| !candidates(&class.hardpoint_definitions[index]).is_empty())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Weapon,
    Variant,
    Size,
}

/// The next choice after `current` in `list` (sorted as [`candidates`]).  A
/// weapon step keeps variant and size if the new weapon has them, a variant
/// step keeps the size.
pub(crate) fn step_choice(
    list: &[&'static ModuleDefinition],
    current: Option<&'static ModuleDefinition>,
    step: Step,
) -> Option<&'static ModuleDefinition> {
    let Some(now) = current.and_then(|module| module.weapon) else {
        return list.first().copied();
    };
    let group = |weapon: &WeaponDefinition| (weapon.family as u8, weapon.rotating);
    let value = |weapon: &WeaponDefinition| match step {
        Step::Weapon => u16::from(group(weapon).0) * 2 + u16::from(group(weapon).1),
        Step::Variant => weapon.variant as u16,
        Step::Size => weapon.size as u16,
    };
    let in_scope = |weapon: &WeaponDefinition| match step {
        Step::Weapon => true,
        Step::Variant => group(weapon) == group(now),
        Step::Size => group(weapon) == group(now) && weapon.variant == now.variant,
    };
    let scope = || {
        list.iter()
            .copied()
            .filter(|module| module.weapon.is_some_and(in_scope))
    };
    let values = scope().filter_map(|module| module.weapon.map(value));
    let next = values
        .clone()
        .filter(|&candidate| candidate > value(now))
        .min()
        .or_else(|| values.min());
    let Some(next) = next else {
        return list.first().copied();
    };
    scope()
        .filter(|module| module.weapon.is_some_and(|weapon| value(weapon) == next))
        .min_by_key(|module| {
            module.weapon.map_or((true, true), |weapon| {
                (weapon.variant != now.variant, weapon.size != now.size)
            })
        })
}

pub(crate) fn size_letter(size: ModuleSize) -> &'static str {
    match size {
        ModuleSize::Small => "S",
        ModuleSize::Medium => "M",
        ModuleSize::Large => "L",
    }
}

/// Weapon, variant and size.
pub(crate) fn weapon_name(weapon: &WeaponDefinition) -> String {
    format!(
        "{} {} {}",
        weapon.family.name(),
        weapon.variant.name(),
        size_letter(weapon.size)
    )
}

/// What is left to fire: rounds in the magazine, or nothing to count.
fn ammunition(weapon: &WeaponDefinition, rounds: u32) -> String {
    if !weapon.uses_ammo() {
        return "Munition keine".to_string();
    }
    let kind = weapon
        .ammo
        .map_or(String::new(), |ammo| format!(" {}", ammo.name));
    format!("Munition {rounds}/{}{kind}", weapon.ammo_capacity)
}

fn mount_name(mount: &HardpointDefinition) -> &'static str {
    match mount.hardpoint_type {
        _ if mount.is_rotating() => "Turm",
        HardpointType::FixedForward => "Bug",
        _ => "Aussen",
    }
}

fn effects_line(effects: CombatEffects) -> Option<String> {
    let mut parts = Vec::new();
    for (seconds, text) in [
        (effects.shield_off, "Schild aus"),
        (effects.turrets_off, "Tuerme aus"),
        (effects.drive_off, "Antrieb aus"),
        (effects.slow, "gebremst"),
    ] {
        if seconds > 0.0 {
            parts.push(format!("{text} {:.0}s", seconds.ceil()));
        }
    }
    (!parts.is_empty()).then(|| format!("WIRKUNG: {}", parts.join(", ")))
}

/// The text of the panel.
pub(crate) fn describe(
    state: &ShipState,
    inventory: &ModuleInventory,
    mode: TurretMode,
    effects: CombatEffects,
    selection: &ArmorySelection,
    docked: bool,
) -> String {
    let mut lines = vec![format!("BEWAFFNUNG | Tuerme: {} (Q)", mode.name())];
    lines.extend(effects_line(effects));
    let mounts = weapon_mounts(state.class);
    let selected = mounts.get(selection.mount % mounts.len().max(1)).copied();
    for &index in &mounts {
        let definition = &state.class.hardpoint_definitions[index];
        let hardpoint = inventory.hardpoints.get(index);
        let weapon = hardpoint
            .and_then(|hardpoint| hardpoint.module_instance_id)
            .and_then(|id| inventory.module(id))
            .and_then(|module| module.definition.weapon);
        // In flight the panel stays small: empty mounts only matter docked.
        if weapon.is_none() && !docked {
            continue;
        }
        let fitted = weapon.map_or_else(
            || "leer".to_string(),
            |weapon| {
                let rounds = hardpoint.map_or(0, |hardpoint| hardpoint.ammo);
                format!("{} | {}", weapon_name(weapon), ammunition(weapon, rounds))
            },
        );
        let marker = if docked && selected == Some(index) {
            ">"
        } else {
            " "
        };
        lines.push(format!(
            "{marker}{} {}: {fitted}",
            index + 1,
            mount_name(definition)
        ));
    }
    if docked {
        lines.push(match selection.preview.and_then(|module| module.weapon) {
            Some(weapon) => format!(
                "Wahl: {} | Schaden {:.0} | Reichweite {:.0}",
                weapon_name(weapon),
                weapon.damage,
                weapon.range
            ),
            None => "Wahl: Taste 2-4, dann 5 montieren".to_string(),
        });
    }
    lines.join("\n")
}

/// Handle one of the docked buttons.
pub(crate) fn perform(world: &mut World, action: M2Action) {
    let mut players = world
        .query_filtered::<(Entity, &ShipState, &ModuleInventory, Has<DockedTo>), With<PlayerShip>>(
        );
    let Some((player, state, inventory, docked)) = players.iter(world).next() else {
        return;
    };
    let class = state.class;
    let mounts = weapon_mounts(class);
    let fitted = mounts
        .iter()
        .map(|&index| {
            inventory
                .hardpoints
                .get(index)
                .and_then(|hardpoint| hardpoint.module_instance_id)
                .and_then(|id| inventory.module(id))
                .map(|module| module.definition)
        })
        .collect::<Vec<_>>();
    world.init_resource::<CommandFeedback>();
    if !docked {
        world.resource_mut::<CommandFeedback>().last_error =
            Some("ARMORY: dock before changing weapons".to_string());
        return;
    }
    if mounts.is_empty() {
        world.resource_mut::<CommandFeedback>().last_error =
            Some("ARMORY: this hull has no weapon mount".to_string());
        return;
    }
    world.init_resource::<ArmorySelection>();
    let slot = world.resource::<ArmorySelection>().mount % mounts.len();
    let index = mounts[slot];
    let list = candidates(&class.hardpoint_definitions[index]);
    // A choice made for another hull does not carry over.
    let preview = world
        .resource::<ArmorySelection>()
        .preview
        .filter(|module| list.iter().any(|known| std::ptr::eq(*known, *module)));
    let step = match action {
        M2Action::ArmoryMount => {
            let mut selection = world.resource_mut::<ArmorySelection>();
            selection.mount = (slot + 1) % mounts.len();
            selection.preview = None;
            return;
        }
        M2Action::ArmoryWeapon => Step::Weapon,
        M2Action::ArmoryVariant => Step::Variant,
        M2Action::ArmorySize => Step::Size,
        M2Action::ArmoryApply => {
            let Some(module) = preview else {
                world.resource_mut::<CommandFeedback>().last_error =
                    Some("ARMORY: choose a weapon first".to_string());
                return;
            };
            queue_command(
                world,
                SimulationCommand::SwapWeapon {
                    ship: player,
                    hardpoint_index: index,
                    definition: Some(module),
                },
            );
            return;
        }
        M2Action::ArmoryRemove => {
            if fitted[slot].is_some() {
                queue_command(
                    world,
                    SimulationCommand::SwapWeapon {
                        ship: player,
                        hardpoint_index: index,
                        definition: None,
                    },
                );
            }
            return;
        }
        _ => return,
    };
    let current = preview.or_else(|| {
        // The mounted module may be a twin of the listed one.
        let weapon = fitted[slot]?.weapon?;
        list.iter()
            .copied()
            .find(|module| module.weapon.is_some_and(|known| known.id == weapon.id))
    });
    let next = step_choice(&list, current, step);
    world.resource_mut::<ArmorySelection>().preview = next;
}

#[derive(Component)]
pub(crate) struct ArmoryPanel;

#[derive(Component)]
pub(crate) struct ArmoryText;

fn root_node(scale: f32, docked: bool) -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        width: percent(100.0),
        bottom: px(if docked { BOTTOM_DOCKED } else { BOTTOM_FLYING } * scale),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

pub(crate) fn spawn_armory_panel(mut commands: Commands, user: Res<UserSettings>) {
    let scale = hud::scaled(user.ui_scale);
    commands.spawn((
        ArmoryPanel,
        root_node(scale, false),
        Pickable::IGNORE,
        ZIndex(4),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(hud::PANEL_GAP),
                padding: UiRect::all(px(6.0)),
                border_radius: BorderRadius::all(px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.055, 0.09, 0.85)),
            Pickable::IGNORE,
            children![
                (ArmoryText, hud::text("", 10.0, scale, Justify::Left)),
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: px(hud::PANEL_GAP),
                        row_gap: px(hud::PANEL_GAP),
                        max_width: px(BUTTONS_WIDTH * scale),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![
                        hud::action_button(M2Action::ArmoryMount, "FASSUNG 1", scale, true),
                        hud::action_button(M2Action::ArmoryWeapon, "WAFFE 2", scale, true),
                        hud::action_button(M2Action::ArmoryVariant, "VARIANTE 3", scale, true),
                        hud::action_button(M2Action::ArmorySize, "GROESSE 4", scale, true),
                        hud::action_button(M2Action::ArmoryApply, "MONTIEREN 5", scale, true),
                        hud::action_button(M2Action::ArmoryRemove, "ABBAUEN 6", scale, true),
                    ],
                ),
            ],
        )],
    ));
}

/// Show the panel in the sector and keep its text and place current.
pub(crate) fn update_armory_panel(world: &mut World) {
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    let mut players = world.query::<(Entity, Has<PlayerShip>, Has<DockedTo>)>();
    let player = players
        .iter(world)
        .find(|(_, player, _)| *player)
        .map(|(entity, _, docked)| (entity, docked));
    let shown = player.filter(|_| in_sector).and_then(|(player, docked)| {
        let state = world.get::<ShipState>(player)?;
        let inventory = world.get::<ModuleInventory>(player)?;
        let selection = world.get_resource::<ArmorySelection>()?;
        let text = describe(
            state,
            inventory,
            turret_mode(world, player),
            combat_effects(world, player),
            selection,
            docked,
        );
        Some((text, docked))
    });
    let scale = hud::scaled(
        world
            .get_resource::<UserSettings>()
            .map_or(1.0, |user| user.ui_scale),
    );
    let mut panels = world.query_filtered::<&mut Node, With<ArmoryPanel>>();
    for mut node in panels.iter_mut(world) {
        let mut next = root_node(scale, shown.as_ref().is_some_and(|(_, docked)| *docked));
        if shown.is_some() {
            next.display = Display::Flex;
        }
        if *node != next {
            *node = next;
        }
    }
    let Some((label, _)) = shown else {
        return;
    };
    let mut texts = world.query_filtered::<&mut Text, With<ArmoryText>>();
    for mut text in texts.iter_mut(world) {
        if text.as_str() != label {
            **text = label.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use navpoint_simulation::{
        CommandQueue, CommandResults, HAULER_SHIP_CLASS, MINER_SHIP_CLASS, SCOUT_SHIP_CLASS,
        STANDARD_SHIP_CLASS, TestSector, WEAPON_DEFINITIONS, execute_queued, spawn_test_sector,
    };
    use std::collections::BTreeSet;

    const CLASSES: [&ShipClassDefinition; 4] = [
        &SCOUT_SHIP_CLASS,
        &STANDARD_SHIP_CLASS,
        &MINER_SHIP_CLASS,
        &HAULER_SHIP_CLASS,
    ];

    #[test]
    fn every_weapon_that_fits_a_mount_can_be_chosen() {
        let mut fitting = BTreeSet::new();
        for class in CLASSES {
            for index in weapon_mounts(class) {
                let mount = &class.hardpoint_definitions[index];
                let list = candidates(mount);
                let wanted = list.iter().map(|module| module.id).collect::<BTreeSet<_>>();
                // Everything the three buttons lead to, from the first press.
                let mut found = BTreeSet::new();
                let mut open = vec![step_choice(&list, None, Step::Weapon).unwrap()];
                while let Some(module) = open.pop() {
                    if !found.insert(module.id) {
                        continue;
                    }
                    for step in [Step::Weapon, Step::Variant, Step::Size] {
                        open.push(step_choice(&list, Some(module), step).unwrap());
                    }
                }
                assert_eq!(found, wanted, "{:?} mount {index}", class.id);
                for module in &list {
                    assert!(mount.accepts(module));
                    fitting.insert(module.weapon.unwrap().id);
                }
            }
        }
        // Whatever no hull can carry is one of the large fixed guns.
        for weapon in WEAPON_DEFINITIONS {
            if !fitting.contains(weapon.id) {
                assert!(
                    weapon.size == ModuleSize::Large && !weapon.rotating,
                    "{} fits no mount",
                    weapon.id
                );
            }
        }
    }

    fn docked_world() -> (World, Entity) {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        world.init_resource::<ArmorySelection>();
        let sector = world.resource::<TestSector>().clone();
        let player = sector.player;
        world.entity_mut(player).insert(DockedTo {
            station: sector.stations[0],
        });
        (world, player)
    }

    fn fitted(world: &World, ship: Entity, index: usize) -> Option<&'static WeaponDefinition> {
        let inventory = world.get::<ModuleInventory>(ship)?;
        let id = inventory.hardpoints[index].module_instance_id?;
        inventory.module(id)?.definition.weapon
    }

    fn press(world: &mut World, action: M2Action) {
        perform(world, action);
        execute_queued(world);
        for result in &world.resource::<CommandResults>().items {
            assert!(result.result.is_ok(), "{result:?}");
        }
        world.resource_mut::<CommandResults>().clear();
    }

    #[test]
    fn the_docked_buttons_change_and_remove_a_weapon() {
        let (mut world, player) = docked_world();
        let before = fitted(&world, player, 0).unwrap();
        press(&mut world, M2Action::ArmoryWeapon);
        let chosen = world
            .resource::<ArmorySelection>()
            .preview
            .and_then(|module| module.weapon)
            .unwrap();
        assert_ne!(chosen.family, before.family);
        // Choosing alone changes nothing on the ship.
        assert_eq!(fitted(&world, player, 0).unwrap().id, before.id);
        press(&mut world, M2Action::ArmoryApply);
        assert_eq!(fitted(&world, player, 0).unwrap().id, chosen.id);
        press(&mut world, M2Action::ArmoryRemove);
        assert!(fitted(&world, player, 0).is_none());

        // The next mount is the empty external one of the standard hull.
        press(&mut world, M2Action::ArmoryMount);
        press(&mut world, M2Action::ArmoryWeapon);
        press(&mut world, M2Action::ArmoryApply);
        assert!(fitted(&world, player, 1).is_some());
    }

    #[test]
    fn weapons_are_only_changed_while_docked() {
        let (mut world, player) = docked_world();
        world.entity_mut(player).remove::<DockedTo>();
        perform(&mut world, M2Action::ArmoryRemove);
        assert!(world.resource::<CommandQueue>().is_empty());
        assert!(
            world
                .resource::<CommandFeedback>()
                .last_error
                .as_deref()
                .is_some_and(|error| error.contains("dock"))
        );
    }

    #[test]
    fn the_panel_names_weapon_variant_size_and_ammunition() {
        let (mut world, player) = docked_world();
        world.init_resource::<UserSettings>();
        world
            .run_system_once(spawn_armory_panel)
            .expect("spawn the panel");
        let text = |world: &mut World| {
            update_armory_panel(world);
            let mut texts = world.query_filtered::<&Text, With<ArmoryText>>();
            texts.single(world).unwrap().0.clone()
        };
        let shown = text(&mut world);
        assert!(shown.contains("Tuerme: Verteidigen"), "{shown}");
        assert!(
            shown.contains("Pulslaser Grundform S | Munition keine"),
            "{shown}"
        );
        assert!(shown.contains("Aussen: leer"), "{shown}");
        assert!(shown.contains("Turm: "), "{shown}");

        let cannon = candidates(&STANDARD_SHIP_CLASS.hardpoint_definitions[0])
            .into_iter()
            .find(|module| module.weapon.is_some_and(WeaponDefinition::uses_ammo))
            .unwrap();
        queue_command(
            &mut world,
            SimulationCommand::SwapWeapon {
                ship: player,
                hardpoint_index: 0,
                definition: Some(cannon),
            },
        );
        execute_queued(&mut world);
        let weapon = cannon.weapon.unwrap();
        let shown = text(&mut world);
        assert!(shown.contains(&weapon_name(weapon)), "{shown}");
        assert!(
            shown.contains(&format!("Munition 0/{}", weapon.ammo_capacity)),
            "{shown}"
        );

        world.insert_resource(AppScreen::MainMenu);
        update_armory_panel(&mut world);
        let mut panels = world.query_filtered::<&Node, With<ArmoryPanel>>();
        assert_eq!(panels.single(&world).unwrap().display, Display::None);
    }
}
