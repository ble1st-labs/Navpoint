//! The order board of the station at hand (`docs/orders.md` §7): stock and
//! target of every good, the deliveries to it and the pickups from it, and the
//! orders the player takes.  Changes go through [`SimulationCommand`]s; the
//! rules are in `navpoint_simulation`.
//!
//! `F1` (or `BRETT` next to the terminal buttons) opens it, `F2` chooses an
//! order, `F3` takes it and `F4` gives it back.

use bevy::prelude::*;
use navpoint_simulation::{
    Carrier, CommandError, CommandSuccess, DockKind, EscapePodEjected, FreightLink, FreightSize,
    Industry, Order, OrderBook, OrderError, OrderState, PickUp, SimulationCommand, TerminalStocks,
    TestSector, contract_ship, good_by_id, pick_up_state, place_free, queue_command, stock_rules,
    terminal_for,
};

use crate::{
    AppScreen,
    actions::{CommandFeedback, M2Action},
    build_panel, hud,
    settings_store::UserSettings,
};

/// Width of the text, two columns of goods.
const TEXT_WIDTH: f32 = 244.0;
/// Orders shown of each of the two lists; the chosen one is always among them.
const ROWS: usize = 3;
/// Characters of a good in the stock table.
const NAME: usize = 12;

/// Whether the board is open, and the chosen order.
#[derive(Resource, Default)]
pub(crate) struct BoardView {
    open: bool,
    selected: Option<u32>,
}

/// The station whose board is at hand.
#[derive(Clone, Copy)]
struct Station {
    ship: Entity,
    sector: u32,
    kind: DockKind,
}

impl Station {
    fn read(world: &mut World) -> Option<Self> {
        let sector = world.get_resource::<TestSector>()?;
        let (ship, sector) = (sector.player, sector.id);
        if world.get::<EscapePodEjected>(ship).is_some() {
            return None;
        }
        let kind = terminal_for(world, ship)?.kind;
        (!stock_rules(kind).is_empty()).then_some(Self { ship, sector, kind })
    }
}

/// Whether the open board stands where the building panel does.
pub(crate) fn covers(world: &mut World) -> bool {
    world
        .get_resource::<BoardView>()
        .is_some_and(|view| view.open)
        && Station::read(world).is_some()
}

fn own(order: &Order) -> bool {
    matches!(
        order.state,
        OrderState::Assigned(Carrier::Player { .. }) | OrderState::Underway(Carrier::Player { .. })
    )
}

/// The player's first, then what can be taken, then the rest.
fn rank(order: &Order) -> (u8, u32) {
    let group = match order.state {
        _ if own(order) => 0,
        OrderState::Ready => 1,
        OrderState::Assigned(_) => 2,
        OrderState::Waiting => 3,
        OrderState::Underway(_) => 4,
    };
    (group, order.id)
}

/// The deliveries to the station and the pickups from it, each in the order of
/// the list.
fn lists(world: &World, station: Station) -> [Vec<Order>; 2] {
    let mut lists = [Vec::new(), Vec::new()];
    let orders = world
        .get_resource::<OrderBook>()
        .into_iter()
        .flat_map(|book| &book.orders)
        .filter(|order| order.sector == station.sector);
    for order in orders {
        if order.to == station.kind {
            lists[0].push(order.clone());
        } else if order.from == station.kind {
            lists[1].push(order.clone());
        }
    }
    for list in &mut lists {
        list.sort_by_key(rank);
    }
    lists
}

/// The chosen order of the board: the one picked while it is listed, else the
/// first which is the player's or can be taken, else the first.
fn selected(world: &World, station: Station) -> Option<Order> {
    let picked = world.get_resource::<BoardView>()?.selected;
    let all = lists(world, station).concat();
    all.iter()
        .find(|order| Some(order.id) == picked)
        .or_else(|| all.iter().min_by_key(|order| rank(order).0.min(2)))
        .cloned()
}

fn second(world: &World) -> u64 {
    world.get_resource::<Industry>().map_or(0, |i| i.second)
}

fn good_name(order: &Order) -> &'static str {
    good_by_id(order.good).map_or(order.good, |good| good.name)
}

/// A freighter, or a ship flying the order by command (`contract_ship`).
fn carrier_name(id: u32) -> String {
    contract_ship(id).map_or_else(|| format!("Frachter {id}"), |ship| format!("Schiff {ship}"))
}

fn state_of(world: &World, order: &Order) -> String {
    let now = second(world);
    match order.state {
        OrderState::Waiting => "wartet auf Ware".to_string(),
        OrderState::Ready => "bereit".to_string(),
        OrderState::Assigned(Carrier::Player { until }) => {
            let left = until.saturating_sub(now);
            format!("DEINER, noch {}:{:02}", left / 60, left % 60)
        }
        OrderState::Underway(Carrier::Player { .. }) => "DEINER, geladen".to_string(),
        OrderState::Assigned(Carrier::Hauler(id)) => format!("{} holt", carrier_name(id)),
        OrderState::Underway(Carrier::Hauler(id)) => format!("bei {}", carrier_name(id)),
        OrderState::Assigned(Carrier::Timed { .. }) => "vergeben".to_string(),
        OrderState::Underway(Carrier::Timed { arrives }) => {
            format!("unterwegs, {} s", arrives.saturating_sub(now))
        }
    }
}

fn stock_table(world: &World, station: Station) -> Vec<String> {
    let cells = stock_rules(station.kind)
        .iter()
        .map(|rule| {
            let have = world.get_resource::<TerminalStocks>().map_or(0, |stocks| {
                stocks.units(station.sector, station.kind, rule.class)
            });
            let name = good_by_id(rule.good).map_or(rule.good, |good| good.name);
            let amount = format!("{have}/{}", rule.target);
            format!("{name:<NAME$.NAME$} {amount:>8}")
        })
        .collect::<Vec<_>>();
    cells.chunks(2).map(|pair| pair.join("  ")).collect()
}

/// One list of orders, [`ROWS`] of them around the chosen one.
fn order_rows(
    world: &World,
    title: &str,
    list: &[Order],
    chosen: Option<u32>,
    other: impl Fn(&Order) -> String,
) -> Vec<String> {
    let mut lines = vec![format!("{title} ({})", list.len())];
    let at = list
        .iter()
        .position(|order| Some(order.id) == chosen)
        .unwrap_or(0);
    let first = at.saturating_sub(ROWS - 1);
    for order in list.iter().skip(first).take(ROWS) {
        let marker = if Some(order.id) == chosen { ">" } else { " " };
        lines.push(format!(
            "{marker}#{} {} x{}, {}",
            order.id,
            good_name(order),
            order.amount,
            other(order)
        ));
        lines.push(format!("    {}", state_of(world, order)));
    }
    let shown = list.len().saturating_sub(first).min(ROWS);
    if list.len() > shown {
        lines.push(format!("    +{} weitere", list.len() - shown));
    }
    lines
}

/// What the player has to do next for one of his orders.
fn hint(world: &mut World, station: Station, order: &Order) -> String {
    let from = order.from.name();
    match order.state {
        OrderState::Assigned(_) => match pick_up_state(world, station.ship, order) {
            PickUp::Away => format!("Holen: ins Fangfeld {from}"),
            PickUp::Docked => "Holen: erst ablegen".to_string(),
            PickUp::NoRoom => "Kein Platz fuer Grosscontainer (C)".to_string(),
            PickUp::TooFar => "Holen: naeher an die Zellen".to_string(),
            PickUp::NoContainer => "Absender hat keinen Container".to_string(),
            PickUp::BeamsBusy => "Strahlen belegt, gleich".to_string(),
            PickUp::Coming => "Der Container kommt".to_string(),
        },
        _ => {
            let link = order.container.and_then(|id| {
                world
                    .query::<&navpoint_simulation::FreightContainer>()
                    .iter(world)
                    .find(|container| container.id == id)
                    .map(|container| container.link)
            });
            match link {
                Some(FreightLink::HandingOut { .. }) => "Der Container kommt".to_string(),
                Some(FreightLink::Offered) => "Container wartet: holen (K)".to_string(),
                _ => format!("Bei {} abwerfen (C)", order.to.name()),
            }
        }
    }
}

/// The text of the open board.
fn describe(world: &mut World, station: Station) -> String {
    let chosen = selected(world, station).map(|order| order.id);
    let mut lines = vec![format!("BRETT {}", station.kind.name())];
    lines.push("Bestand/Ziel".to_string());
    lines.extend(stock_table(world, station));
    let [deliveries, pickups] = lists(world, station);
    lines.push(String::new());
    lines.extend(order_rows(
        world,
        "LIEFERN hierher",
        &deliveries,
        chosen,
        |o| format!("von {}", o.from.name()),
    ));
    lines.extend(order_rows(
        world,
        "ABHOLEN von hier",
        &pickups,
        chosen,
        |o| format!("nach {}", o.to.name()),
    ));
    let mine = world
        .get_resource::<OrderBook>()
        .into_iter()
        .flat_map(|book| &book.orders)
        .filter(|order| own(order))
        .cloned()
        .collect::<Vec<_>>();
    if !mine.is_empty() {
        lines.push(String::new());
    }
    for order in &mine {
        lines.push(format!(
            "DEIN #{}: {} > {}",
            order.id,
            order.from.name(),
            order.to.name()
        ));
        lines.push(format!("  {}", hint(world, station, order)));
    }
    // Said before an order is taken, too.
    if mine.is_empty() && !place_free(world, station.ship, FreightSize::Large) {
        lines.push("Kein Platz fuer Grosscontainer (C)".to_string());
    }
    lines.join("\n")
}

/// Handle one of the board keys or buttons.
pub(crate) fn perform(world: &mut World, action: M2Action) {
    world.init_resource::<CommandFeedback>();
    world.init_resource::<BoardView>();
    let Some(station) = Station::read(world) else {
        refuse(world, "BRETT: kein Frachtterminal in Reichweite");
        return;
    };
    if action == M2Action::BoardToggle {
        let mut view = world.resource_mut::<BoardView>();
        view.open = !view.open;
        return;
    }
    // Nothing is taken or given back unseen.
    if !world.resource::<BoardView>().open {
        refuse(world, "BRETT: erst oeffnen (F1)");
        return;
    }
    let chosen = selected(world, station);
    let ship = station.ship;
    match action {
        M2Action::BoardSelect => {
            let all = lists(world, station).concat();
            let next = chosen.and_then(|chosen| {
                let at = all.iter().position(|order| order.id == chosen.id)?;
                Some(all[(at + 1) % all.len()].id)
            });
            world.resource_mut::<BoardView>().selected = next;
        }
        M2Action::OrderAccept => match chosen {
            Some(order) => {
                // The choice stays on it while the list reorders.
                world.resource_mut::<BoardView>().selected = Some(order.id);
                queue_command(
                    world,
                    SimulationCommand::AcceptOrder {
                        ship,
                        order: order.id,
                    },
                );
            }
            None => refuse(world, "AUFTRAG: keiner am Brett"),
        },
        M2Action::OrderReturn => {
            // The chosen one if it is the player's, else his first.
            let mine = chosen.filter(own).or_else(|| {
                world
                    .get_resource::<OrderBook>()?
                    .orders
                    .iter()
                    .find(|order| own(order))
                    .cloned()
            });
            match mine {
                Some(order) => queue_command(
                    world,
                    SimulationCommand::ReturnOrder {
                        ship,
                        order: order.id,
                    },
                ),
                None => refuse(world, "AUFTRAG: du hast keinen"),
            }
        }
        _ => {}
    }
}

fn refuse(world: &mut World, message: &str) {
    world.resource_mut::<CommandFeedback>().last_error = Some(message.to_string());
}

/// The HUD line for the outcome of an order command; `None` for all others.
/// `Err` carries a refusal.
pub(crate) fn message(
    command: &SimulationCommand,
    result: &Result<CommandSuccess, CommandError>,
) -> Option<Result<String, String>> {
    let number = match command {
        SimulationCommand::AcceptOrder { order, .. }
        | SimulationCommand::ReturnOrder { order, .. } => *order,
        _ => return None,
    };
    Some(match result {
        Ok(CommandSuccess::OrderAccepted) => Ok(format!("AUFTRAG #{number} angenommen")),
        Ok(_) => Ok(format!("AUFTRAG #{number} zurueckgegeben")),
        Err(CommandError::Order(error)) => {
            let reason = match error {
                OrderError::UnknownOrder => "gibt es nicht mehr",
                OrderError::NotFlown => "nur vom gesteuerten Schiff aus",
                OrderError::NotAtStation => "weder am Absender noch am Empfaenger",
                OrderError::NotReady => "ist nicht bereit",
                OrderError::NotAccepted => "ist nicht deiner",
            };
            Err(format!("AUFTRAG #{number} {reason}"))
        }
        Err(error) => Err(format!("AUFTRAG #{number}: {error:?}")),
    })
}

#[derive(Component)]
pub(crate) struct OrderPanel;

#[derive(Component)]
pub(crate) struct OrderText;

pub(crate) fn spawn_order_panel(mut commands: Commands, user: Res<UserSettings>) {
    let scale = hud::scaled(user.ui_scale);
    commands.spawn((
        OrderPanel,
        build_panel::root_node(scale),
        Pickable::IGNORE,
        ZIndex(3),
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
                (
                    Node {
                        max_width: px(TEXT_WIDTH * scale),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(OrderText, hud::text("", 9.0, scale, Justify::Left))],
                ),
                (
                    build_panel::button_row(scale),
                    Pickable::IGNORE,
                    children![
                        hud::action_button(M2Action::BoardSelect, "WAHL F2", scale, false),
                        hud::action_button(M2Action::OrderAccept, "ANNEHMEN F3", scale, false),
                        hud::action_button(M2Action::OrderReturn, "ZURUECK F4", scale, false),
                        hud::action_button(M2Action::BoardToggle, "ZU F1", scale, false),
                    ],
                ),
            ],
        )],
    ));
}

/// Show the board while it is open and a terminal is at hand.
pub(crate) fn update_order_panel(world: &mut World) {
    world.init_resource::<BoardView>();
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    let label = (in_sector && world.resource::<BoardView>().open)
        .then(|| Station::read(world).map(|station| describe(world, station)))
        .flatten();
    let scale = hud::scaled(
        world
            .get_resource::<UserSettings>()
            .map_or(1.0, |user| user.ui_scale),
    );
    let mut panels = world.query_filtered::<&mut Node, With<OrderPanel>>();
    for mut node in panels.iter_mut(world) {
        let mut next = build_panel::root_node(scale);
        if label.is_some() {
            next.display = Display::Flex;
        }
        if *node != next {
            *node = next;
        }
    }
    let Some(label) = label else {
        return;
    };
    let mut texts = world.query_filtered::<&mut Text, With<OrderText>>();
    for mut text in texts.iter_mut(world) {
        if text.as_str() != label {
            **text = label.clone();
        }
    }
}

#[cfg(test)]
#[path = "order_panel_tests.rs"]
mod tests;
