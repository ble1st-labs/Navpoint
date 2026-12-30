//! The weapons and reactors of the player ship: every mount with weapon,
//! variant, size and ammunition, and while docked the exchange of a mount's
//! weapon or of a reactor.  Changes go through
//! [`SimulationCommand::SwapWeapon`] and [`SimulationCommand::SwapReactor`].

use bevy::prelude::*;
use navpoint_simulation::{
    CombatEffects, DockedTo, HardpointDefinition, HardpointType, MODULE_DEFINITIONS,
    ModuleDefinition, ModuleInventory, ModuleSize, ModuleType, PlayerShip, REACTOR_LEVELS,
    REACTOR_MODULES, Reactor, ReactorVariant, ShipClassDefinition, ShipState, SimulationCommand,
    TestSector, TurretMode, WeaponDefinition, combat_effects, queue_command, reactor_module,
    reactor_of, turret_mode,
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

/// The place the docked buttons work on (see [`places`]) and the module chosen
/// for it but not yet mounted.
#[derive(Resource, Default)]
pub(crate) struct ArmorySelection {
    place: usize,
    preview: Option<&'static ModuleDefinition>,
}

/// What the docked buttons can work on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// A weapon mount, by hardpoint index.
    Mount(usize),
    /// A generator slot, by internal slot index.
    Reactor(usize),
}

/// The generator slots of a hull.
pub(crate) fn reactor_slots(class: &ShipClassDefinition) -> Vec<usize> {
    (0..class.internal_slots.len())
        .filter(|&index| {
            class.internal_slots[index]
                .accepted_module_types
                .contains(&ModuleType::Generator)
        })
        .collect()
}

/// Weapon mounts first, then the reactors.
pub(crate) fn places(class: &ShipClassDefinition) -> Vec<Place> {
    weapon_mounts(class)
        .into_iter()
        .map(Place::Mount)
        .chain(reactor_slots(class).into_iter().map(Place::Reactor))
        .collect()
}

/// The reactors a generator slot takes.
pub(crate) fn reactor_candidates(
    class: &ShipClassDefinition,
    slot: usize,
) -> Vec<&'static ModuleDefinition> {
    REACTOR_MODULES
        .iter()
        .filter(|module| class.internal_slots[slot].accepts(module))
        .collect()
}

/// The next variant at the same level, or the next level of the same variant up
/// to what the slot takes.
pub(crate) fn step_reactor(
    list: &[&'static ModuleDefinition],
    current: Reactor,
    step: Step,
) -> Option<&'static ModuleDefinition> {
    let offered = |module: &&'static ModuleDefinition| list.iter().any(|m| m.id == module.id);
    match step {
        Step::Weapon => None,
        Step::Variant => {
            let at = ReactorVariant::ALL
                .iter()
                .position(|&variant| variant == current.variant)?;
            let next = ReactorVariant::ALL[(at + 1) % ReactorVariant::ALL.len()];
            reactor_module(next, current.level).filter(offered)
        }
        Step::Size => (1..=REACTOR_LEVELS)
            .map(|add| (current.level - 1 + add) % REACTOR_LEVELS + 1)
            .filter_map(|level| reactor_module(current.variant, level))
            .find(offered),
    }
}

fn reactor_name(reactor: Reactor) -> String {
    format!("{} Stufe {}", reactor.variant.name(), reactor.level)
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
    let places = places(state.class);
    let selected = places.get(selection.place % places.len().max(1)).copied();
    for index in weapon_mounts(state.class) {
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
        let marker = if docked && selected == Some(Place::Mount(index)) {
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
        let slots = reactor_slots(state.class);
        for (number, &slot) in slots.iter().enumerate() {
            let fitted = inventory
                .internal_occupancy
                .get(slot)
                .copied()
                .flatten()
                .and_then(|id| inventory.module(id))
                .and_then(|module| {
                    let reactor = reactor_of(module.definition)?;
                    Some(format!(
                        "{} | {:.0} Energie/s",
                        reactor_name(reactor),
                        module.definition.energy_production
                    ))
                })
                .unwrap_or_else(|| "leer".to_string());
            let marker = if selected == Some(Place::Reactor(slot)) {
                ">"
            } else {
                " "
            };
            let number = if slots.len() > 1 {
                format!(" {}", number + 1)
            } else {
                String::new()
            };
            lines.push(format!("{marker}Reaktor{number}: {fitted}"));
        }
        let preview = selection.preview.and_then(|module| {
            if let Some(weapon) = module.weapon {
                return Some(format!(
                    "Wahl: {} | Schaden {:.0} | Reichweite {:.0}",
                    weapon_name(weapon),
                    weapon.damage,
                    weapon.range
                ));
            }
            Some(format!(
                "Wahl: Reaktor {} | {:.0} Energie/s | Masse {:.0}",
                reactor_name(reactor_of(module)?),
                module.energy_production,
                module.mass
            ))
        });
        lines.push(preview.unwrap_or_else(|| {
            let keys = match selected {
                Some(Place::Reactor(_)) => "3-4",
                _ => "2-4",
            };
            format!("Wahl: Taste {keys}, dann 5 montieren")
        }));
    }
    lines.join("\n")
}

/// Handle one of the docked buttons.
pub(crate) fn perform(world: &mut World, action: M2Action) {
    let flown = world
        .get_resource::<TestSector>()
        .map(|sector| sector.player);
    let mut players = world
        .query_filtered::<(Entity, &ShipState, &ModuleInventory, Has<DockedTo>), With<PlayerShip>>(
        );
    // Ships set by code carry the marker too: the sector names the flown one.
    let found = flown
        .and_then(|flown| players.get(world, flown).ok())
        .or_else(|| players.iter(world).next());
    let Some((player, state, inventory, docked)) = found else {
        return;
    };
    let class = state.class;
    let places = places(class);
    let fitted = places
        .iter()
        .map(|&place| {
            let id = match place {
                Place::Mount(index) => inventory
                    .hardpoints
                    .get(index)
                    .and_then(|hardpoint| hardpoint.module_instance_id),
                Place::Reactor(slot) => inventory.internal_occupancy.get(slot).copied().flatten(),
            };
            id.and_then(|id| inventory.module(id))
                .map(|module| module.definition)
        })
        .collect::<Vec<_>>();
    world.init_resource::<CommandFeedback>();
    if !docked {
        refuse(world, "ARMORY: dock before changing weapons or reactors");
        return;
    }
    if places.is_empty() {
        refuse(
            world,
            "ARMORY: this hull has no weapon mount and no reactor",
        );
        return;
    }
    world.init_resource::<ArmorySelection>();
    let at = world.resource::<ArmorySelection>().place % places.len();
    if action == M2Action::ArmoryMount {
        let mut selection = world.resource_mut::<ArmorySelection>();
        selection.place = (at + 1) % places.len();
        selection.preview = None;
        return;
    }
    let list = match places[at] {
        Place::Mount(index) => candidates(&class.hardpoint_definitions[index]),
        Place::Reactor(slot) => reactor_candidates(class, slot),
    };
    // A choice made for another hull does not carry over.
    let preview = world
        .resource::<ArmorySelection>()
        .preview
        .filter(|module| list.iter().any(|known| std::ptr::eq(*known, *module)));
    let step = match action {
        M2Action::ArmoryWeapon => Step::Weapon,
        M2Action::ArmoryVariant => Step::Variant,
        M2Action::ArmorySize => Step::Size,
        M2Action::ArmoryApply => {
            let Some(module) = preview else {
                refuse(world, "ARMORY: choose a module first");
                return;
            };
            let command = match places[at] {
                Place::Mount(index) => SimulationCommand::SwapWeapon {
                    ship: player,
                    hardpoint_index: index,
                    definition: Some(module),
                },
                Place::Reactor(slot) => SimulationCommand::SwapReactor {
                    ship: player,
                    internal_index: slot,
                    definition: module,
                },
            };
            queue_command(world, command);
            return;
        }
        M2Action::ArmoryRemove => {
            match places[at] {
                Place::Mount(index) if fitted[at].is_some() => queue_command(
                    world,
                    SimulationCommand::SwapWeapon {
                        ship: player,
                        hardpoint_index: index,
                        definition: None,
                    },
                ),
                Place::Mount(_) => {}
                Place::Reactor(_) => refuse(world, "ARMORY: a reactor can only be exchanged"),
            }
            return;
        }
        _ => return,
    };
    let next = match places[at] {
        Place::Mount(_) => {
            let current = preview.or_else(|| {
                // The mounted module may be a twin of the listed one.
                let weapon = fitted[at]?.weapon?;
                list.iter()
                    .copied()
                    .find(|module| module.weapon.is_some_and(|known| known.id == weapon.id))
            });
            step_choice(&list, current, step)
        }
        Place::Reactor(_) => {
            if step == Step::Weapon {
                refuse(
                    world,
                    "ARMORY: choose a reactor with variant (3) and level (4)",
                );
                return;
            }
            let Some(current) = preview.or(fitted[at]).and_then(reactor_of) else {
                world.resource_mut::<ArmorySelection>().preview = list.first().copied();
                return;
            };
            step_reactor(&list, current, step)
        }
    };
    world.resource_mut::<ArmorySelection>().preview = next;
}

fn refuse(world: &mut World, message: &str) {
    world.resource_mut::<CommandFeedback>().last_error = Some(message.to_string());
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
                        hud::action_button(M2Action::ArmorySize, "GR./STUFE 4", scale, true),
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
    let flown = world
        .get_resource::<TestSector>()
        .map(|sector| sector.player);
    let mut players = world.query::<(Entity, Has<PlayerShip>, Has<DockedTo>)>();
    let player = flown
        .and_then(|flown| players.get(world, flown).ok())
        .filter(|(_, player, _)| *player)
        .or_else(|| players.iter(world).find(|(_, player, _)| *player))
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
        STANDARD_SHIP_CLASS, WEAPON_DEFINITIONS, execute_queued, spawn_test_sector,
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

    /// The panel reaches every mount and reactor of every hull, also the many
    /// of the Horst and the Seeadler: mount a weapon in each and take it out.
    #[test]
    fn the_docked_buttons_work_on_every_place_of_every_ship() {
        for class in navpoint_simulation::SHIP_CLASSES {
            let (mut world, player) = docked_world();
            navpoint_simulation::initialize_ship_runtime(&mut world, player, class);
            let places = places(class);
            for (at, &place) in places.iter().enumerate() {
                let what = format!("{} {place:?}", class.name);
                let state = world.get::<ShipState>(player).unwrap();
                let text = describe(
                    state,
                    world.get::<ModuleInventory>(player).unwrap(),
                    TurretMode::Off,
                    CombatEffects::default(),
                    world.resource::<ArmorySelection>(),
                    true,
                );
                let lines = text.lines().count();
                assert!(lines > places.len(), "{what}: {lines} lines");
                assert_eq!(
                    text.lines().filter(|line| line.starts_with('>')).count(),
                    1,
                    "{what}: {text}"
                );
                if let Place::Mount(index) = place {
                    press(&mut world, M2Action::ArmoryWeapon);
                    let chosen = world.resource::<ArmorySelection>().preview.expect(&what);
                    press(&mut world, M2Action::ArmoryApply);
                    assert_eq!(fitted(&world, player, index), chosen.weapon, "{what}");
                    press(&mut world, M2Action::ArmoryRemove);
                    assert!(fitted(&world, player, index).is_none(), "{what}");
                } else {
                    press(&mut world, M2Action::ArmoryVariant);
                    press(&mut world, M2Action::ArmoryApply);
                }
                press(&mut world, M2Action::ArmoryMount);
                assert_eq!(
                    world.resource::<ArmorySelection>().place % places.len(),
                    (at + 1) % places.len(),
                    "{what}"
                );
            }
        }
    }

    fn reactor(world: &World, ship: Entity) -> Reactor {
        let inventory = world.get::<ModuleInventory>(ship).unwrap();
        let slot = reactor_slots(world.get::<ShipState>(ship).unwrap().class)[0];
        let id = inventory.internal_occupancy[slot].unwrap();
        reactor_of(inventory.module(id).unwrap().definition).unwrap()
    }

    #[test]
    fn the_docked_buttons_change_the_reactor() {
        let (mut world, player) = docked_world();
        let class = world.get::<ShipState>(player).unwrap().class;
        let before = reactor(&world, player);
        assert_eq!(before.level, 3);
        let at = places(class)
            .iter()
            .position(|place| matches!(place, Place::Reactor(_)))
            .unwrap();
        for _ in 0..at {
            press(&mut world, M2Action::ArmoryMount);
        }
        press(&mut world, M2Action::ArmoryVariant);
        // The standard hull is size S: after level 3 it starts over.
        press(&mut world, M2Action::ArmorySize);
        assert_eq!(reactor(&world, player), before);
        press(&mut world, M2Action::ArmoryApply);
        assert_eq!(
            reactor(&world, player),
            Reactor {
                variant: ReactorVariant::HighOutput,
                level: 1
            }
        );
        // There is no flying without one.
        perform(&mut world, M2Action::ArmoryRemove);
        assert!(world.resource::<CommandQueue>().is_empty());
    }

    #[test]
    fn a_larger_ship_takes_higher_reactor_levels() {
        for (class, cap) in CLASSES.into_iter().zip([3, 3, 7, 10]) {
            for slot in reactor_slots(class) {
                let list = reactor_candidates(class, slot);
                assert_eq!(list.len(), 3 * cap, "{:?}", class.id);
            }
        }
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
