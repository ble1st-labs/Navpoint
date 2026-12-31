//! Bedienung und Anzeige des Frachtterminals (docs/station-design.md §12):
//! `N` lässt einen Container ausgeben, `I` füllt einen aus dem Schiff, `O`
//! leert einen ins Schiff.  Füllen und Leeren gehen nur angedockt.

use std::collections::BTreeSet;

use bevy::prelude::*;
use navpoint_simulation::{
    EscapePodEjected, FreightContainer, FreightLink, FreightSize, PlayerShip, TerminalAction,
    TerminalError, is_docked_at, queue_command, terminal_commands, terminal_containers,
    terminal_for,
};

use crate::{AppScreen, actions::CommandFeedback, settings::SettingsState};

/// Containerzeilen im HUD; der Rest wird nur gezählt.
const LINES: usize = 6;

/// Was das Terminal am Schiff des Spielers hält; `None` abseits jedes
/// Terminals.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct TerminalView(pub(crate) Option<String>);

fn players(world: &mut World) -> Vec<Entity> {
    world
        .query_filtered::<Entity, (With<PlayerShip>, Without<EscapePodEjected>)>()
        .iter(world)
        .collect()
}

pub(crate) fn read_terminal_keys(world: &mut World) {
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    let settings_open = world
        .get_resource::<SettingsState>()
        .is_some_and(|settings| settings.open);
    let Some(keys) = world.get_resource::<ButtonInput<KeyCode>>() else {
        return;
    };
    let pressed = [
        (KeyCode::KeyN, TerminalAction::HandOut),
        (KeyCode::KeyI, TerminalAction::Fill),
        (KeyCode::KeyO, TerminalAction::Empty),
    ]
    .into_iter()
    .filter(|(key, _)| keys.just_pressed(*key))
    .map(|(_, action)| action)
    .collect::<Vec<_>>();
    if !in_sector || settings_open {
        return;
    }
    for action in pressed {
        request_terminal(world, action);
    }
}

/// Queue what a terminal key stands for; without anything to do, say why.
pub(crate) fn request_terminal(world: &mut World, action: TerminalAction) {
    for player in players(world) {
        match terminal_commands(world, player, action) {
            Ok(commands) => {
                for command in commands {
                    queue_command(world, command);
                }
            }
            Err(error) => {
                if let Some(mut feedback) = world.get_resource_mut::<CommandFeedback>() {
                    feedback.last_error = Some(format!("TERMINAL: {}", reason(error)));
                }
            }
        }
    }
}

fn reason(error: TerminalError) -> &'static str {
    match error {
        TerminalError::NotAtStation => "kein Terminal in Reichweite",
        TerminalError::NotDocked => "Fuellen und Leeren nur angedockt",
        TerminalError::NothingSuitable => "kein passender Container eingelagert",
        TerminalError::BeamsBusy => "alle Strahlen belegt",
        TerminalError::UnknownContainer | TerminalError::NotStored => "Container nicht da",
        TerminalError::Cargo(_) => "Ware passt nicht",
    }
}

fn entry(container: &FreightContainer) -> String {
    let size = match container.size {
        FreightSize::Small => "klein",
        FreightSize::Large => "gross",
    };
    let cargo = if container.unit.cargo.is_empty() {
        "leer".to_string()
    } else {
        container
            .unit
            .cargo
            .iter()
            .map(|stack| format!("{} {:.0}", stack.class.name, stack.quantity))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let way = match container.link {
        FreightLink::Stowing(_) => " (wird eingelagert)",
        FreightLink::HandingOut { .. } => " (wird ausgegeben)",
        _ => "",
    };
    format!("#{} {size}: {cargo}{way}", container.id)
}

fn describe(world: &mut World, player: Entity) -> Option<String> {
    let station = terminal_for(world, player)?;
    let terminal = station.kind.spec().terminal?;
    let held = terminal_containers(world, &station);
    let cells = held
        .iter()
        .filter_map(|(_, c)| c.link.slot().map(|slot| slot.cell))
        .collect::<BTreeSet<_>>();
    let beams = held
        .iter()
        .filter(|(_, c)| !matches!(c.link, FreightLink::Stored(_)))
        .count();
    let mut text = format!(
        "TERMINAL {} | Zellen {}/{} | Strahlen {beams}/{}",
        station.kind.name().to_uppercase(),
        cells.len(),
        terminal.cells.len(),
        terminal.emitters,
    );
    for (_, container) in held.iter().take(LINES) {
        text += "\n";
        text += &entry(container);
    }
    if held.len() > LINES {
        text += &format!("\n+{} weitere", held.len() - LINES);
    }
    text += "\n";
    text += if is_docked_at(world, player, &station) {
        "I Fuellen | O Leeren | N Ausgeben"
    } else if station.kind.berth_slots() > 0 {
        "C Abgeben/Holen | N Ausgeben | Fuellen und Leeren angedockt"
    } else {
        "C Abgeben/Holen | N Ausgeben"
    };
    Some(text)
}

pub(crate) fn update_terminal_view(world: &mut World) {
    let player = players(world).first().copied();
    let view = TerminalView(player.and_then(|player| describe(world, player)));
    if world.get_resource::<TerminalView>() != Some(&view) {
        world.insert_resource(view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::world::World;
    use navpoint_simulation::{
        CommandQueue, DockKind, DockedTo, FreightSize, Position, TestSector, spawn_dock,
        spawn_freight_container, spawn_game_sector, step,
    };

    #[test]
    fn the_terminal_shows_its_containers_and_takes_requests() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        world.init_resource::<CommandFeedback>();
        let player = world.resource::<TestSector>().player;
        world.entity_mut(player).remove::<DockedTo>();
        world.entity_mut(player).insert(PlayerShip);
        update_terminal_view(&mut world);
        assert!(world.resource::<TerminalView>().0.is_none());

        let terminal = DockKind::Salvage.spec().terminal.unwrap();
        let at = Vec3::new(-700.0, 0.0, -700.0);
        spawn_dock(&mut world, player, DockKind::Salvage, at);
        let front = at + terminal.at + Vec3::Z * terminal.field.z * 0.75;
        world.get_mut::<Position>(player).unwrap().0 = front + Vec3::Y * 40.0;
        spawn_freight_container(&mut world, FreightSize::Small, front, None).unwrap();
        step(&mut world);
        update_terminal_view(&mut world);
        let shown = world.resource::<TerminalView>().0.clone().unwrap();
        assert!(shown.contains("klein: leer (wird eingelagert)"), "{shown}");

        request_terminal(&mut world, TerminalAction::Fill);
        let error = world.resource::<CommandFeedback>().last_error.clone();
        assert_eq!(error.unwrap(), "TERMINAL: Fuellen und Leeren nur angedockt");
        assert!(
            world
                .get_resource::<CommandQueue>()
                .is_none_or(|queue| queue.commands.is_empty())
        );
    }
}
