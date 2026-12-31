use bevy::ecs::system::RunSystemOnce;
use bevy::ui_widgets::Activate;
use navpoint_simulation::{
    CommandQueue, CommandResults, HAULER_SHIP_CLASS, Position, ShipClassId, SimulationEvents,
    fit_sector_bounds, initialize_ship_runtime, spawn_dock, spawn_test_sector, step,
};

use super::*;
use crate::actions::{
    ActionRequests, WeaponControlState, activate_action, process_action_requests,
    read_action_keyboard,
};

const YARD: DockKind = DockKind::Shipyard;
const AT: Vec3 = Vec3::new(0.0, 900.0, 0.0);
const KEYS: [(KeyCode, M2Action); 5] = [
    (KeyCode::Digit7, M2Action::BuildProduct),
    (KeyCode::Digit8, M2Action::BuildOrder),
    (KeyCode::Digit9, M2Action::BuildDeliver),
    (KeyCode::Digit0, M2Action::BuildCancel),
    (KeyCode::Enter, M2Action::ShipConfirm),
];

/// A Holk next to a shipyard whose terminal holds `stock` of every good.
fn yard_world(stock: f32) -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    initialize_ship_runtime(&mut world, player, &HAULER_SHIP_CLASS);
    spawn_dock(&mut world, player, YARD, AT);
    let here = world.resource::<TestSector>().id;
    fit_sector_bounds(&mut world, here);
    world.get_mut::<Position>(player).unwrap().0 = AT + Vec3::Y * 200.0;
    let mut hold = CargoHold::unlimited();
    for index in 0..4 {
        if stock > 0.0 {
            hold.add(good_class(index).unwrap(), stock).unwrap();
        }
    }
    world
        .get_resource_or_init::<TerminalStocks>()
        .stocks
        .insert(TerminalStocks::key(here, YARD), hold.stacks);
    world.init_resource::<CommandFeedback>();
    world.init_resource::<BuildSelection>();
    world
}

fn queued(world: &World) -> Vec<SimulationCommand> {
    world
        .get_resource::<CommandQueue>()
        .map_or_else(Vec::new, |queue| queue.commands.iter().copied().collect())
}

/// Press, step and expect every command to be taken.
fn press(world: &mut World, action: M2Action) {
    perform(world, action);
    step(world);
    for result in &world.resource::<CommandResults>().items {
        assert!(result.result.is_ok(), "{result:?}");
    }
    world.resource_mut::<CommandResults>().clear();
    world.resource_mut::<SimulationEvents>().items.clear();
}

fn site(world: &World) -> BuildSite {
    world.resource::<Construction>().sites[0]
}

/// One finished ship, so that Enter has something to do.
fn finished_world() -> World {
    let mut world = yard_world(100.0);
    press(&mut world, M2Action::BuildOrder);
    press(&mut world, M2Action::BuildDeliver);
    let site = &mut world.resource_mut::<Construction>().sites[0];
    site.phase = BuildPhase::Holding;
    world
}

#[test]
fn every_key_asks_for_the_same_command_as_its_button() {
    for (key, action) in KEYS {
        // A collecting order for 9 and 0, a finished ship for Enter.
        let make = || {
            if action == M2Action::ShipConfirm {
                return finished_world();
            }
            let mut world = yard_world(1.0);
            press(&mut world, M2Action::BuildOrder);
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

        // The button carries the same action and is activated through the
        // same request as the key.
        let mut by_button = make();
        with_panel(&mut by_button);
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

        assert_eq!(queued(&by_key), queued(&by_button), "{action:?}");
        if action == M2Action::BuildProduct {
            assert_eq!(
                by_key.resource::<BuildSelection>().product,
                by_button.resource::<BuildSelection>().product
            );
            assert!(by_key.resource::<BuildSelection>().product.is_some());
        } else {
            assert_eq!(queued(&by_key).len(), 1, "{action:?}");
        }
    }
}

/// The panel with its buttons, without a window.
fn with_panel(world: &mut World) {
    world.insert_resource(UserSettings::default());
    world.run_system_once(spawn_build_panel).unwrap();
}

#[test]
fn the_keys_do_nothing_outside_the_sector() {
    let mut world = finished_world();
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
    assert_eq!(world.resource::<BuildSelection>().product, None);
}

fn text_and_buttons(world: &mut World) -> (String, bool, bool, bool) {
    update_build_panel(world);
    let text = world
        .query_filtered::<&Text, With<BuildText>>()
        .single(world)
        .unwrap()
        .to_string();
    let display = |node: &Node| node.display != Display::None;
    let panel = display(
        world
            .query_filtered::<&Node, With<BuildPanel>>()
            .single(world)
            .unwrap(),
    );
    let building = display(
        world
            .query_filtered::<&Node, With<BuildButtons>>()
            .single(world)
            .unwrap(),
    );
    let confirm = display(
        world
            .query_filtered::<&Node, With<ConfirmButtons>>()
            .single(world)
            .unwrap(),
    );
    (text, panel, building, confirm)
}

#[test]
fn an_order_is_delivered_built_and_taken_over() {
    let mut world = yard_world(100.0);
    with_panel(&mut world);
    let old = world.resource::<TestSector>().player;

    let (text, panel, building, confirm) = text_and_buttons(&mut world);
    assert!(panel && building && !confirm);
    assert!(text.contains("BAUEN: Werft"), "{text}");
    assert!(
        text.contains("Wahl (7): Lotse\n  Schiff, Bauzeit 30 s"),
        "{text}"
    );
    assert!(text.contains("Lager:    100 / 100 / 100 / 100"), "{text}");
    assert!(text.contains(": frei"), "{text}");

    // Seven steps on to the next product.
    press(&mut world, M2Action::BuildProduct);
    let chosen = world.resource::<BuildSelection>().product.unwrap();
    assert_ne!(chosen, BuildProduct::Ship(ShipClassId::Scout));
    press(&mut world, M2Action::BuildOrder);
    assert_eq!(site(&world).product, chosen);
    let (text, ..) = text_and_buttons(&mut world);
    assert!(text.contains("sammelt: 0/"), "{text}");

    press(&mut world, M2Action::BuildCancel);
    assert!(world.resource::<Construction>().sites.is_empty());
    press(&mut world, M2Action::BuildOrder);

    press(&mut world, M2Action::BuildDeliver);
    assert_eq!(site(&world).delivered, site(&world).required());
    let (text, _, _, confirm) = text_and_buttons(&mut world);
    assert!(text.contains("im Bau"), "{text}");
    assert!(!confirm);

    for _ in 0..60 * 400 {
        step(&mut world);
        if matches!(site(&world).phase, BuildPhase::Parked { .. }) {
            break;
        }
    }
    world.resource_mut::<SimulationEvents>().items.clear();
    let (text, _, _, confirm) = text_and_buttons(&mut world);
    assert!(text.contains("ABHOLBEREIT"), "{text}");
    assert!(confirm);

    press(&mut world, M2Action::ShipConfirm);
    let new = world.resource::<TestSector>().player;
    assert_ne!(new, old);
    let BuildProduct::Ship(class) = chosen else {
        panic!("a shipyard builds ships");
    };
    assert_eq!(world.get::<ShipState>(new).unwrap().class.id, class);
    assert!(world.resource::<Construction>().sites.is_empty());
}

#[test]
fn without_a_builder_the_panel_is_hidden_and_the_keys_say_why() {
    let mut world = yard_world(0.0);
    with_panel(&mut world);
    let player = world.resource::<TestSector>().player;
    world.get_mut::<Position>(player).unwrap().0 = AT + Vec3::Y * 900.0;
    update_build_panel(&mut world);
    let node = world
        .query_filtered::<&Node, With<BuildPanel>>()
        .single(&world)
        .unwrap();
    assert_eq!(node.display, Display::None);
    for (_, action) in KEYS {
        world.resource_mut::<CommandFeedback>().last_error = None;
        perform(&mut world, action);
        assert!(world.resource::<CommandFeedback>().last_error.is_some());
    }
    assert!(queued(&world).is_empty());
}

#[test]
fn missing_goods_are_taken_from_the_stock_first_and_then_from_the_hold() {
    let mut world = yard_world(4.0);
    let player = world.resource::<TestSector>().player;
    let mut hold = CargoHold::unlimited();
    for index in 0..4 {
        hold.add(good_class(index).unwrap(), 3.0).unwrap();
    }
    world.entity_mut(player).insert(hold);
    press(&mut world, M2Action::BuildOrder);
    perform(&mut world, M2Action::BuildDeliver);
    let sources = queued(&world)
        .iter()
        .filter_map(|command| match command {
            SimulationCommand::DeliverBuildMaterial { source, .. } => Some(*source),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(sources, [MaterialSource::Stock, MaterialSource::Ship]);
    step(&mut world);
    let site = site(&world);
    let required = site.required();
    assert_eq!(site.delivered, required.map(|n| n.min(7)));
}

#[test]
fn outcomes_are_told_in_words() {
    let command = SimulationCommand::OrderBuild {
        ship: Entity::PLACEHOLDER,
        builder: YARD,
        product: BuildProduct::Ship(ShipClassId::Scout),
    };
    assert_eq!(
        message(&command, &Ok(CommandSuccess::BuildOrdered(1))),
        Some(Ok("BAU: Auftrag angenommen".to_string()))
    );
    assert_eq!(
        message(
            &command,
            &Err(CommandError::Construction(ConstructionError::SlotBusy))
        ),
        Some(Err("BAU: kein passendes Dock frei".to_string()))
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
