//! The order board of the station economy (`docs/trade-concept.md` §5.8).
//!
//! Once a second, after production ([`crate::advance_industry_second`]):
//! orders which can no longer end lapse, arrivals are booked, consumers order
//! what they are short of and producers reserve it.  An order carries one good,
//! at most one large container of it, from the station which makes it to one
//! which needs it.  A good is in exactly one place: in a stock, reserved in an
//! order, or in a container.
//!
//! In a sector with freighters ([`crate::Haulers`]) they take the ready orders;
//! elsewhere the goods arrive after the time the way takes.  Without the
//! [`OrderBook`] resource nothing is ordered.

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::docking::DockKind;
use crate::economy::{StockRule, container_units, good_class, producer, stock_rule, stock_rules};
use crate::goods::good_by_id;
use crate::haulers::Haulers;
use crate::industry::{Industry, economy_sites};
use crate::installation::Installation;
use crate::sectors::sector_has_planet;
use crate::terminal::TerminalStocks;

/// Speed at which goods travel where no freighter carries them.
pub const ORDER_SPEED: f32 = 180.0;
/// Loading and unloading on top of the way, in seconds.
pub const ORDER_HANDLING_SECONDS: u64 = 180;
/// An order is urgent when the stock lasts less than this many hours.
const URGENT_HOURS: f64 = 0.5;

/// Who takes an order from the sender to the receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carrier {
    /// No ship: the goods arrive at second `arrives` of the economy.
    Timed { arrives: u64 },
    /// The freighter with this number.
    Hauler(u32),
    /// The player, who has to load before second `until`.
    Player { until: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderState {
    /// The sender does not have the goods yet.
    Waiting,
    /// The amount is reserved.
    Ready,
    /// A carrier is on its way to load it; the amount is still reserved.
    Assigned(Carrier),
    /// The goods are with the carrier.
    Underway(Carrier),
}

impl OrderState {
    /// Whether the amount is held by the order itself: in no stock and in no
    /// container.
    pub fn holds_goods(self) -> bool {
        matches!(
            self,
            Self::Ready | Self::Assigned(_) | Self::Underway(Carrier::Timed { .. })
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u32,
    pub sector: u32,
    pub good: &'static str,
    /// Whole units.
    pub amount: u32,
    pub from: DockKind,
    pub to: DockKind,
    pub state: OrderState,
    /// Second of the economy in which it was placed.
    pub created: u64,
    /// The container which carries the goods, with a freighter.
    pub container: Option<u32>,
}

/// The open orders of all sectors.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct OrderBook {
    /// The number of the last order placed.
    pub last_id: u32,
    /// By number.
    pub orders: Vec<Order>,
}

impl OrderBook {
    pub fn get(&self, id: u32) -> Option<&Order> {
        self.orders
            .binary_search_by_key(&id, |order| order.id)
            .ok()
            .map(|index| &self.orders[index])
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Order> {
        self.orders
            .binary_search_by_key(&id, |order| order.id)
            .ok()
            .map(|index| &mut self.orders[index])
    }

    pub fn remove(&mut self, id: u32) -> Option<Order> {
        self.orders
            .binary_search_by_key(&id, |order| order.id)
            .ok()
            .map(|index| self.orders.remove(index))
    }

    /// Units of `good` which are ordered for this station, in any state.
    pub fn incoming(&self, sector: u32, to: DockKind, good: &str) -> u32 {
        self.orders
            .iter()
            .filter(|order| order.sector == sector && order.to == to && order.good == good)
            .map(|order| order.amount)
            .sum()
    }

    /// Units of `good` which are on their way to this station, loaded.
    pub fn underway(&self, sector: u32, to: DockKind, good: &str) -> u32 {
        self.orders
            .iter()
            .filter(|order| {
                order.sector == sector
                    && order.to == to
                    && order.good == good
                    && matches!(order.state, OrderState::Underway(_))
            })
            .map(|order| order.amount)
            .sum()
    }
}

/// How pressing an order is; the smallest first: urgent before normal, then
/// the one whose receiver runs out first, then the oldest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderRank {
    pub urgent: bool,
    /// Hours the receiver's stock and what is underway to it still last.
    pub hours: f64,
    pub created: u64,
    pub id: u32,
}

impl OrderRank {
    pub fn compare(&self, other: &Self) -> std::cmp::Ordering {
        other
            .urgent
            .cmp(&self.urgent)
            .then(self.hours.total_cmp(&other.hours))
            .then(self.created.cmp(&other.created))
            .then(self.id.cmp(&other.id))
    }
}

fn hourly(rule: &StockRule, planet: bool) -> f64 {
    rule.input_per_hour + rule.consumed_per_hour(planet)
}

/// The rank of `order` now.
pub fn order_rank(world: &World, order: &Order) -> OrderRank {
    let rate = stock_rule(order.to, order.good).map_or(0.0, |rule| {
        hourly(rule, sector_has_planet(world, order.sector))
    });
    let have = world
        .get_resource::<TerminalStocks>()
        .zip(good_class(order.good))
        .map_or(0, |(stocks, class)| {
            stocks.units(order.sector, order.to, class)
        });
    let underway = world
        .get_resource::<OrderBook>()
        .map_or(0, |book| book.underway(order.sector, order.to, order.good));
    let hours = if rate > 0.0 {
        f64::from(have + underway) / rate
    } else {
        f64::INFINITY
    };
    OrderRank {
        urgent: hours < URGENT_HOURS,
        hours,
        created: order.created,
        id: order.id,
    }
}

/// Where the station of `kind` in `sector` stands.
fn place_of(world: &mut World, sector: u32, kind: DockKind) -> Option<Vec3> {
    world
        .query::<(&Installation, &crate::Position)>()
        .iter(world)
        .find(|(station, _)| station.sector == sector && station.kind == kind)
        .map(|(_, position)| position.0)
}

/// Seconds the goods take from `from` to `to` without a ship.
fn travel_seconds(world: &mut World, sector: u32, from: DockKind, to: DockKind) -> u64 {
    let way = place_of(world, sector, from)
        .zip(place_of(world, sector, to))
        .map_or(0.0, |(a, b)| a.distance(b));
    (way / ORDER_SPEED).ceil() as u64 + ORDER_HANDLING_SECONDS
}

/// Orders whose sender or receiver is gone lapse, or their goods go back.
fn lapse(book: &mut OrderBook, stocks: &mut TerminalStocks, sites: &BTreeSet<(u32, usize)>) {
    let stands = |sector, kind| sites.contains(&TerminalStocks::key(sector, kind));
    let mut back = Vec::new();
    book.orders.retain(|order| {
        let loaded = matches!(order.state, OrderState::Underway(_));
        let by_ship = matches!(
            order.state,
            OrderState::Underway(Carrier::Hauler(_) | Carrier::Player { .. })
        );
        // Without its sender a reservation is lost with it.
        if !loaded && !stands(order.sector, order.from) {
            return false;
        }
        if stands(order.sector, order.to) || by_ship {
            // A carrier brings loaded goods back on its own.
            return true;
        }
        if order.state.holds_goods() && stands(order.sector, order.from) {
            back.push(order.clone());
        }
        false
    });
    for order in back {
        if let Some(class) = good_class(order.good) {
            stocks.put(order.sector, order.from, class, order.amount);
        }
    }
}

/// Place orders for every station which is short of something.
fn order_shortages(
    book: &mut OrderBook,
    stocks: &TerminalStocks,
    sites: &BTreeSet<(u32, usize)>,
    second: u64,
) {
    for &(sector, index) in sites {
        let kind = DockKind::ALL[index];
        for rule in stock_rules(kind) {
            if rule.reorder == 0 {
                continue;
            }
            let Some(from) = producer(rule.good).filter(|&from| from != kind) else {
                continue;
            };
            if !sites.contains(&TerminalStocks::key(sector, from)) {
                continue;
            }
            let have = stocks.units(sector, kind, rule.class);
            let expected = have + book.incoming(sector, kind, rule.good);
            if expected >= rule.reorder {
                continue;
            }
            let Some(lot) = good_by_id(rule.good).map(container_units) else {
                continue;
            };
            let mut missing = rule.target.saturating_sub(expected);
            while missing > 0 && lot > 0 {
                let amount = missing.min(lot);
                missing -= amount;
                book.last_id += 1;
                book.orders.push(Order {
                    id: book.last_id,
                    sector,
                    good: rule.good,
                    amount,
                    from,
                    to: kind,
                    state: OrderState::Waiting,
                    created: second,
                    container: None,
                });
            }
        }
    }
}

/// Reserve the goods of waiting orders, the most pressing first.  An order
/// which cannot be served holds back the later ones for the same good of the
/// same sender.
fn reserve(world: &mut World) {
    let book = world.resource::<OrderBook>();
    let mut waiting = book
        .orders
        .iter()
        .filter(|order| order.state == OrderState::Waiting)
        .map(|order| (order_rank(world, order), order.clone()))
        .collect::<Vec<_>>();
    waiting.sort_by(|a, b| a.0.compare(&b.0));
    let mut held_back = BTreeSet::new();
    let mut granted = BTreeMap::new();
    world.resource_scope(|world, mut stocks: Mut<TerminalStocks>| {
        for (rank, order) in waiting {
            let key = (
                order.sector,
                TerminalStocks::key(0, order.from).1,
                order.good,
            );
            let Some(class) = good_class(order.good).filter(|_| !held_back.contains(&key)) else {
                continue;
            };
            let have = stocks.units(order.sector, order.from, class);
            let amount = if have >= order.amount {
                order.amount
            } else if rank.urgent && have >= order.amount.div_ceil(4) {
                have
            } else {
                held_back.insert(key);
                continue;
            };
            stocks.take(order.sector, order.from, class, amount);
            granted.insert(order.id, amount);
        }
        let mut book = world.resource_mut::<OrderBook>();
        for (id, amount) in granted {
            if let Some(order) = book.get_mut(id) {
                order.amount = amount;
                order.state = OrderState::Ready;
            }
        }
    });
}

/// One second of the order board.  Does nothing without [`OrderBook`].
pub fn advance_orders(world: &mut World) {
    let Some(second) = world.get_resource::<Industry>().map(|i| i.second) else {
        return;
    };
    if world.get_resource::<OrderBook>().is_none() {
        return;
    }
    let sites = economy_sites(world)
        .into_iter()
        .map(|(sector, kind)| TerminalStocks::key(sector, kind))
        .collect::<BTreeSet<_>>();
    world.init_resource::<TerminalStocks>();
    world.resource_scope(|world, mut book: Mut<OrderBook>| {
        let mut stocks = world.resource_mut::<TerminalStocks>();
        lapse(&mut book, &mut stocks, &sites);
        // A player who does not load in time loses the order.
        for order in &mut book.orders {
            if let OrderState::Assigned(Carrier::Player { until }) = order.state
                && second >= until
            {
                order.state = OrderState::Ready;
            }
        }
        // Arrivals.
        book.orders.retain(|order| {
            let OrderState::Underway(Carrier::Timed { arrives }) = order.state else {
                return true;
            };
            if arrives > second {
                return true;
            }
            if let Some(class) = good_class(order.good) {
                stocks.put(order.sector, order.to, class, order.amount);
            }
            false
        });
        order_shortages(&mut book, &stocks, &sites, second);
    });
    reserve(world);

    // Where no freighter flies, the goods set out on their own.
    let flown = world
        .get_resource::<Haulers>()
        .map(|haulers| {
            haulers
                .list
                .iter()
                .map(|h| h.sector)
                .collect::<BTreeSet<_>>()
        })
        .unwrap_or_default();
    let ready = world
        .resource::<OrderBook>()
        .orders
        .iter()
        .filter(|order| order.state == OrderState::Ready && !flown.contains(&order.sector))
        .map(|order| (order.id, order.sector, order.from, order.to))
        .collect::<Vec<_>>();
    for (id, sector, from, to) in ready {
        let arrives = second + travel_seconds(world, sector, from, to);
        if let Some(order) = world.resource_mut::<OrderBook>().get_mut(id) {
            order.state = OrderState::Underway(Carrier::Timed { arrives });
        }
    }

    // The orders the player carries (`player_orders.rs`).
    crate::player_orders::advance_player_orders(world);
}
