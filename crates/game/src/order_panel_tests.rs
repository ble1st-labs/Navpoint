use bevy::ecs::system::RunSystemOnce;
use bevy::ui_widgets::Activate;
use navpoint_simulation::{
    CommandQueue, CommandResults, DockedTo, HOME_SECTOR, Position, ShipClassId, SimulationEvents,
    add_freighter, despawn_containers_of, fit_sector_bounds, good_class, spawn_game_sector,
    spawn_installation, step,
};

use super::*;
use crate::actions::{
    ActionRequests, WeaponControlState, activate_action, process_action_requests,
    read_action_keyboard,
};

const FROM: DockKind = DockKind::Refinery;
const TO: DockKind = DockKind::Industry;
const KEYS: [(KeyCode, M2Action); 4] = [
    (KeyCode::F1, M2Action::BoardToggle),
    (KeyCode::F2, M2Action::BoardSelect),
    (KeyCode::F3, M2Action::OrderAccept),
    (KeyCode::F4, M2Action::OrderReturn),
];

fn player(world: &World) -> Entity {
    world.resource::<TestSector>().player
}

fn fly_to(world: &mut World, kind: DockKind) {
    let station = navpoint_simulation::stations_in(world, HOME_SECTOR)
        .into_iter()
        .find(|station| station.kind == kind)
        .unwrap();
    let terminal = kind.spec().terminal.unwrap();
    let front = terminal.at + Vec3::new(0.0, 25.0, terminal.field.z * 0.75);
    let ship = player(world);
    world.get_mut::<Position>(ship).unwrap().0 = station.world(front);
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * 60 {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CommandResults>().clear();
    }
}

/// Sender and receiver of alloy, the empty Scout in front of the sender and
/// orders on the board.
fn board_world() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    for (kind, at) in [
        (FROM, Vec3::new(0.0, 0.0, -1_800.0)),
        (TO, Vec3::new(1_800.0, 0.0, -1_800.0)),
        (DockKind::Trade, Vec3::new(-1_800.0, 0.0, 0.0)),
    ] {
        spawn_installation(&mut world, kind, HOME_SECTOR, at, 0.0);
    }
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.insert_resource(Industry::without_start_stock());
    world.insert_resource(OrderBook::default());
    world.init_resource::<TerminalStocks>();
    add_freighter(&mut world, HOME_SECTOR, ShipClassId::Kogge);
    let mut stocks = world.resource_mut::<TerminalStocks>();
    stocks.put(HOME_SECTOR, FROM, good_class("alloy").unwrap(), 500);
    let ship = player(&world);
    despawn_containers_of(&mut world, ship);
    world.entity_mut(ship).remove::<DockedTo>();
    fly_to(&mut world, FROM);
    world.init_resource::<CommandFeedback>();
    world.init_resource::<BoardView>();
    run(&mut world, 3);
    world
}

fn queued(world: &World) -> Vec<SimulationCommand> {
    world
        .get_resource::<CommandQueue>()
        .map_or_else(Vec::new, |queue| queue.commands.iter().copied().collect())
}

/// Press, step and expect every command to be taken.
fn press(world: &mut World, action: M2Action) {
    world.resource_mut::<CommandFeedback>().last_error = None;
    perform(world, action);
    assert_eq!(world.resource::<CommandFeedback>().last_error, None);
    step(world);
    for result in &world.resource::<CommandResults>().items {
        assert!(result.result.is_ok(), "{result:?}");
    }
    world.resource_mut::<CommandResults>().clear();
    world.resource_mut::<SimulationEvents>().items.clear();
}

/// The panel with its buttons, without a window.
fn with_panel(world: &mut World) {
    world.insert_resource(UserSettings::default());
    world.run_system_once(spawn_order_panel).unwrap();
}

/// The text of the panel, `None` while it is hidden.
fn shown(world: &mut World) -> Option<String> {
    update_order_panel(world);
    let node = world
        .query_filtered::<&Node, With<OrderPanel>>()
        .single(world)
        .unwrap();
    if node.display == Display::None {
        return None;
    }
    let text = world
        .query_filtered::<&Text, With<OrderText>>()
        .single(world)
        .unwrap();
    Some(text.to_string())
}

#[test]
fn every_key_asks_for_the_same_as_its_button() {
    for (key, action) in KEYS {
        let make = || {
            let mut world = board_world();
            // Open for the other three keys, an own order for F4.
            if action != M2Action::BoardToggle {
                press(&mut world, M2Action::BoardToggle);
            }
            if action == M2Action::OrderReturn {
                press(&mut world, M2Action::OrderAccept);
            }
            world
        };
        let mut by_key = make();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(key);
        by_key.insert_resource(keys);
        by_key.init_resource::<WeaponControlState>();
        by_key.init_resource::<ActionRequests>();
        by_key.run_system_once(read_action_keyboard).unwrap();
        by_key.run_system_once(process_action_requests).unwrap();

        let mut by_button = make();
        with_panel(&mut by_button);
        // Opening has its button next to the terminal buttons, too.
        let button = by_button
            .query::<(Entity, &M2Action)>()
            .iter(&by_button)
            .find_map(|(entity, a)| (*a == action).then_some(entity))
            .expect("a button for every key");
        by_button.init_resource::<WeaponControlState>();
        by_button.init_resource::<ActionRequests>();
        by_button.add_observer(activate_action);
        by_button.trigger(Activate { entity: button });
        by_button.flush();
        by_button.run_system_once(process_action_requests).unwrap();

        assert_eq!(queued(&by_key).len(), queued(&by_button).len());
        match action {
            M2Action::BoardToggle => {
                assert!(by_key.resource::<BoardView>().open);
                assert!(by_button.resource::<BoardView>().open);
            }
            M2Action::BoardSelect => {
                let picked = by_key.resource::<BoardView>().selected;
                assert!(picked.is_some());
                assert_eq!(picked, by_button.resource::<BoardView>().selected);
            }
            _ => assert_eq!(queued(&by_key).len(), 1, "{action:?}"),
        }
    }
}

#[test]
fn the_keys_do_nothing_outside_the_sector() {
    let mut world = board_world();
    world.insert_resource(AppScreen::MainMenu);
    world.init_resource::<WeaponControlState>();
    world.init_resource::<ActionRequests>();
    let mut keys = ButtonInput::<KeyCode>::default();
    for (key, _) in KEYS {
        keys.press(key);
    }
    world.insert_resource(keys);
    world.run_system_once(read_action_keyboard).unwrap();
    world.run_system_once(process_action_requests).unwrap();
    assert!(queued(&world).is_empty());
    assert!(!world.resource::<BoardView>().open);
}

#[test]
fn the_board_shows_stock_and_orders_and_an_order_is_taken_and_given_back() {
    let mut world = board_world();
    with_panel(&mut world);
    assert_eq!(shown(&mut world), None, "closed until asked for");
    press(&mut world, M2Action::BoardToggle);
    let text = shown(&mut world).unwrap();
    assert!(text.contains("BRETT Raffinerie"), "{text}");
    let target = navpoint_simulation::stock_rule(FROM, "alloy")
        .unwrap()
        .target;
    let have =
        world
            .resource::<TerminalStocks>()
            .units(HOME_SECTOR, FROM, good_class("alloy").unwrap());
    assert!(text.contains(&format!("{have}/{target}")), "{text}");
    assert!(text.contains("LIEFERN hierher"), "{text}");
    assert!(text.contains("ABHOLEN von hier"), "{text}");
    assert!(text.contains("nach Industriewerk"), "{text}");
    assert!(text.contains("bereit"), "{text}");

    press(&mut world, M2Action::OrderAccept);
    let id = world.resource::<BoardView>().selected.unwrap();
    let text = shown(&mut world).unwrap();
    assert!(text.contains(&format!("DEIN #{id}")), "{text}");
    assert!(text.contains("DEINER, noch 10:00"), "{text}");
    assert!(text.contains("Der Container kommt"), "{text}");

    press(&mut world, M2Action::OrderReturn);
    let text = shown(&mut world).unwrap();
    assert!(!text.contains("DEIN #"), "{text}");

    // At the receiver the same order stands as a delivery.
    fly_to(&mut world, TO);
    let text = shown(&mut world).unwrap();
    assert!(text.contains("BRETT Industriewerk"), "{text}");
    assert!(text.contains("von Raffinerie"), "{text}");
}

#[test]
fn a_loaded_order_names_where_to_drop_it_and_a_full_ship_is_told() {
    let mut world = board_world();
    with_panel(&mut world);
    press(&mut world, M2Action::BoardToggle);
    press(&mut world, M2Action::OrderAccept);
    run(&mut world, 30);
    let text = shown(&mut world).unwrap();
    assert!(text.contains("DEINER, geladen"), "{text}");
    assert!(text.contains("Bei Industriewerk abwerfen (C)"), "{text}");

    // A second one: the only place is taken.
    press(&mut world, M2Action::BoardSelect);
    press(&mut world, M2Action::OrderAccept);
    run(&mut world, 2);
    let text = shown(&mut world).unwrap();
    assert!(
        text.contains("Kein Platz fuer Grosscontainer (C)"),
        "{text}"
    );
}

#[test]
fn away_from_a_terminal_the_board_is_hidden_and_the_keys_say_why() {
    let mut world = board_world();
    with_panel(&mut world);
    press(&mut world, M2Action::BoardToggle);
    let ship = player(&world);
    world.get_mut::<Position>(ship).unwrap().0 = Vec3::new(0.0, 900.0, 0.0);
    assert_eq!(shown(&mut world), None);
    assert!(!covers(&mut world));
    for (_, action) in KEYS {
        world.resource_mut::<CommandFeedback>().last_error = None;
        perform(&mut world, action);
        assert!(world.resource::<CommandFeedback>().last_error.is_some());
    }
    assert!(queued(&world).is_empty());
}

#[test]
fn nothing_is_taken_while_the_board_is_closed() {
    let mut world = board_world();
    perform(&mut world, M2Action::OrderAccept);
    assert_eq!(
        world.resource::<CommandFeedback>().last_error.as_deref(),
        Some("BRETT: erst oeffnen (F1)")
    );
    assert!(queued(&world).is_empty());
}

#[test]
fn outcomes_are_told_in_words() {
    let command = SimulationCommand::AcceptOrder {
        ship: Entity::PLACEHOLDER,
        order: 7,
    };
    assert_eq!(
        message(&command, &Ok(CommandSuccess::OrderAccepted)),
        Some(Ok("AUFTRAG #7 angenommen".to_string()))
    );
    assert_eq!(
        message(&command, &Err(CommandError::Order(OrderError::NotReady))),
        Some(Err("AUFTRAG #7 ist nicht bereit".to_string()))
    );
    assert_eq!(
        message(
            &SimulationCommand::Uncouple {
                ship: Entity::PLACEHOLDER
            },
            &Ok(CommandSuccess::Uncoupled)
        ),
        None
    );
}
