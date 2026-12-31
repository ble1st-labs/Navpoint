//! Building ships and stations (`docs/station-design.md` §11.7).
//!
//! The shipyard builds ships in its three docks, the Amboss builds small ships
//! in its deck bay and platforms and satellites beside itself, the Polier
//! builds stations, platforms and satellites.  A player ship near the builder
//! orders a product, brings its goods in as many loads as it likes and may
//! cancel as long as building has not begun.  [`Construction`] holds the sites
//! of all sectors, so building goes on wherever the player is.
//!
//! A finished station is placed and can be docked at.  A finished ship is held
//! in its dock ([`BuildPhase::Holding`]) and, at the shipyard, towed into a
//! delivery berth ([`crate::yard`]); the player takes it over with
//! [`crate::moorings`].

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::build_costs::{BUILD_GOODS, build_cost, station_build_cost};
use crate::cargo::{CargoHold, CargoStack};
use crate::definitions::{CARGO_CLASSES, LocalAabb, ShipClassId};
use crate::docking::{DockKind, DockPhase, DockSite, Docks};
use crate::freight::{cargo_aboard, stow_cargo};
use crate::installation::{StationFrame, fit_sector_bounds, spawn_installation, stations_in};
use crate::mining::Asteroid;
use crate::sectors::sector_has_planet;
use crate::ship_stats::{SHIP_STATS, ShipSize, ShipStats};
use crate::state::ShipState;
use crate::station_layout::BuildDock;
use crate::terminal::TerminalStocks;
use crate::yard::keep_out;
use crate::{Position, SimulationEvent, SimulationEvents, TestSector};

/// Simulation steps per second of building time.
pub const BUILD_TICKS_PER_SECOND: u32 = 60;
/// Orders, deliveries and cancellations reach this far from the hull of the
/// builder.
pub const BUILD_ORDER_RANGE: f32 = 300.0;
/// Free space between a new station and its builder.
pub const BUILD_SITE_GAP: f32 = 60.0;
/// Free space between a new station and everything else.
const CLEARANCE: f32 = 40.0;
/// Room kept around a gate or a station of the prototype.
const PLACE_RADIUS: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildProduct {
    Ship(ShipClassId),
    Station(DockKind),
}

impl BuildProduct {
    /// Quantities in the order of [`BUILD_GOODS`] and the building time in
    /// seconds; `None` for the two ships among the [`DockKind`]s.
    pub fn cost(self) -> Option<([u32; 4], u32)> {
        match self {
            Self::Ship(class) => {
                let cost = build_cost(stats_of(class)?.asset_id)?;
                Some((
                    [
                        cost.hull_sections,
                        cost.structures,
                        cost.electronics,
                        cost.power_cells,
                    ],
                    cost.seconds,
                ))
            }
            Self::Station(kind) => {
                let cost = station_build_cost(kind)?;
                Some((
                    [
                        cost.hull_sections,
                        cost.structures,
                        cost.electronics,
                        cost.power_cells,
                    ],
                    cost.seconds,
                ))
            }
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ship(class) => stats_of(class).map_or("?", |stats| stats.name),
            Self::Station(kind) => kind.name(),
        }
    }
}

fn stats_of(class: ShipClassId) -> Option<&'static ShipStats> {
    SHIP_STATS.iter().find(|stats| stats.class == Some(class))
}

/// Whether `builder` builds `product` at all.
pub fn builds(builder: DockKind, product: BuildProduct) -> bool {
    match (builder, product) {
        (DockKind::Shipyard, BuildProduct::Ship(_)) => true,
        // What fits into its deck bay.
        (DockKind::Amboss, BuildProduct::Ship(class)) => {
            stats_of(class).is_some_and(|stats| stats.size == ShipSize::Small)
        }
        (DockKind::Amboss, BuildProduct::Station(kind)) => matches!(
            kind,
            DockKind::PlatformLight
                | DockKind::PlatformMedium
                | DockKind::PlatformHeavy
                | DockKind::SatelliteRelay
                | DockKind::SatelliteSurvey
                | DockKind::SatelliteBeacon
        ),
        (DockKind::Polier, BuildProduct::Station(kind)) => !kind.is_ship(),
        _ => false,
    }
}

/// The docks of `builder` that take `product`, by their index.  The large dock
/// of the shipyard takes ships from class L on, the small ones the rest.
pub fn fitting_docks(builder: DockKind, product: BuildProduct) -> impl Iterator<Item = usize> {
    let large = match product {
        BuildProduct::Ship(class) if builder == DockKind::Shipyard => Some(
            stats_of(class)
                .is_some_and(|stats| !matches!(stats.size, ShipSize::Small | ShipSize::Medium)),
        ),
        _ => None,
    };
    builder
        .spec()
        .docks
        .iter()
        .enumerate()
        .filter(move |(_, dock)| builds(builder, product) && large.is_none_or(|l| l == dock.large))
        .map(|(index, _)| index)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildPhase {
    /// Goods are still missing; only now the order can be cancelled.
    Collecting,
    /// Being built for so many steps.
    Building { ticks: u32 },
    /// A finished ship, held in its dock.
    Holding,
    /// On leg `leg` (below [`TOW_LEGS`](crate::TOW_LEGS)) of the way into
    /// delivery berth `berth` of [`StationSpec::delivery`](crate::StationSpec).
    Towing { berth: u8, leg: u8 },
    /// In delivery berth `berth`, until it is taken over.
    Parked { berth: u8 },
}

/// One order in one dock of a builder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildSite {
    pub builder: DockKind,
    pub sector: u32,
    /// Where the builder stands; with its kind it tells which station it is.
    pub builder_position: Vec3,
    /// Index into [`StationSpec::docks`](crate::StationSpec).  A ship which
    /// has left its dock for a delivery berth has the number of docks plus the
    /// index of that berth, so that the dock takes the next order.
    pub slot: u8,
    pub product: BuildProduct,
    /// Goods brought so far, in the order of [`BUILD_GOODS`].
    pub delivered: [u32; 4],
    pub phase: BuildPhase,
    /// Where the product is: for a ship the middle of its model's box (bow
    /// along the yaw, at first the centre of the dock), for a station its
    /// origin.
    pub position: Vec3,
    pub yaw: f32,
}

impl BuildSite {
    pub fn required(&self) -> [u32; 4] {
        self.product.cost().map_or([0; 4], |(goods, _)| goods)
    }

    pub fn missing(&self) -> [u32; 4] {
        let required = self.required();
        core::array::from_fn(|i| required[i].saturating_sub(self.delivered[i]))
    }

    pub fn total_ticks(&self) -> u32 {
        self.product
            .cost()
            .map_or(0, |(_, seconds)| seconds * BUILD_TICKS_PER_SECOND)
    }

    /// Share of the building work that is done, `0..=1`.
    pub fn progress(&self) -> f32 {
        match self.phase {
            BuildPhase::Collecting => 0.0,
            BuildPhase::Building { ticks } => {
                (ticks as f32 / self.total_ticks().max(1) as f32).min(1.0)
            }
            BuildPhase::Holding | BuildPhase::Towing { .. } | BuildPhase::Parked { .. } => 1.0,
        }
    }

    pub fn dock(&self) -> Option<&'static BuildDock> {
        self.builder.spec().docks.get(usize::from(self.slot))
    }

    /// The order of the sites, which the save keeps.
    pub fn key(&self) -> (u32, usize, [u32; 3], u8) {
        let kind = DockKind::ALL.iter().position(|&kind| kind == self.builder);
        (
            self.sector,
            kind.unwrap_or_default(),
            self.builder_position.to_array().map(f32::to_bits),
            self.slot,
        )
    }
}

/// The building sites of all sectors, sorted by [`BuildSite::key`].
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Construction {
    pub sites: Vec<BuildSite>,
}

impl Construction {
    pub fn insert(&mut self, site: BuildSite) {
        let at = self.sites.partition_point(|other| other.key() < site.key());
        self.sites.insert(at, site);
    }

    /// The order in dock `slot` of the builder of this kind at `position`.
    pub fn find(&self, builder: DockKind, sector: u32, position: Vec3, slot: u8) -> Option<usize> {
        self.sites.iter().position(|site| {
            site.builder == builder
                && site.sector == sector
                && site.builder_position == position
                && site.slot == slot
        })
    }
}

/// Where the goods of a delivery come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialSource {
    /// Hull and mounted containers of the ship.
    Ship,
    /// The terminal stock of the builder.
    Stock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstructionError {
    UnknownShip,
    /// The sector has no builder of this kind.
    NoBuilder,
    OutOfRange,
    CannotBuild,
    /// Every dock that takes the product is taken.
    SlotBusy,
    /// A second station of this kind with a terminal in the sector: stock and
    /// cells are kept per kind and sector.
    AlreadyExists,
    /// A ship uses the deck bay of the Amboss.
    BayOccupied,
    /// Every building place around the builder is taken.
    NoSite,
    /// A trade station serves a planet; this sector has none.
    NotPlanetSector,
    /// Nothing is ordered in this dock.
    NoOrder,
    /// Building has begun.
    NotCollecting,
    NothingToDeliver,
    /// The ship has no room for the goods of the cancelled order.
    NoRoom,
}

fn current_sector(world: &World) -> Result<u32, ConstructionError> {
    world
        .get_resource::<TestSector>()
        .map(|sector| sector.id)
        .ok_or(ConstructionError::NoBuilder)
}

fn hull_distance(station: &StationFrame, point: Vec3) -> f32 {
    let p = station.local(point);
    station
        .hull()
        .iter()
        .map(|b| p.clamp(b.min, b.max).distance(p))
        .fold(f32::INFINITY, f32::min)
}

/// The closest builder of any kind which takes orders of `ship` from where it
/// is: its kind and where it stands.
pub fn builder_near(world: &mut World, ship: Entity) -> Option<(DockKind, Vec3)> {
    let sector = current_sector(world).ok()?;
    let at = world.get::<Position>(ship)?.0;
    stations_in(world, sector)
        .into_iter()
        .filter(|station| BUILDERS.contains(&station.kind))
        .map(|station| (hull_distance(&station, at), station))
        .filter(|(distance, _)| *distance <= BUILD_ORDER_RANGE)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, station)| (station.kind, station.position))
}

/// Everything which builds, see [`builds`].
pub const BUILDERS: [DockKind; 3] = [DockKind::Shipyard, DockKind::Amboss, DockKind::Polier];

/// Everything `builder` builds: ships in the order of [`SHIP_STATS`], then
/// stations in the order of [`DockKind::ALL`].
pub fn products(builder: DockKind) -> Vec<BuildProduct> {
    SHIP_STATS
        .iter()
        .filter_map(|stats| stats.class.map(BuildProduct::Ship))
        .chain(DockKind::ALL.iter().copied().map(BuildProduct::Station))
        .filter(|&product| builds(builder, product) && product.cost().is_some())
        .collect()
}

/// The builder of kind `builder` next to `ship`.
pub(crate) fn builder_for(
    world: &mut World,
    ship: Entity,
    builder: DockKind,
) -> Result<(u32, StationFrame), ConstructionError> {
    let sector = current_sector(world)?;
    if world.get::<ShipState>(ship).is_none() {
        return Err(ConstructionError::UnknownShip);
    }
    let at = world
        .get::<Position>(ship)
        .ok_or(ConstructionError::UnknownShip)?
        .0;
    let (station, distance) = stations_in(world, sector)
        .into_iter()
        .filter(|station| station.kind == builder)
        .map(|station| (station, hull_distance(&station, at)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or(ConstructionError::NoBuilder)?;
    if distance > BUILD_ORDER_RANGE {
        return Err(ConstructionError::OutOfRange);
    }
    Ok((sector, station))
}

fn bay_occupied(world: &mut World, sector: u32, station: &StationFrame) -> bool {
    world.query::<&Docks>().iter(world).any(|docks| {
        docks.sites.iter().any(|site| {
            site.kind == DockKind::Amboss
                && site.sector == sector
                && site.position == station.position
                && site.phase != DockPhase::Free
        })
    })
}

fn bounds(boxes: &[LocalAabb]) -> LocalAabb {
    let (min, max) = boxes.iter().fold((Vec3::MAX, Vec3::MIN), |(min, max), b| {
        (min.min(b.min), max.max(b.max))
    });
    LocalAabb::new(min, max)
}

/// The box around `b`, turned by `yaw` and moved to `position`.
pub(crate) fn turned_box(b: LocalAabb, position: Vec3, yaw: f32) -> LocalAabb {
    let turn = bevy_math::Quat::from_rotation_y(yaw);
    let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
    for corner in 0..8_u32 {
        let pick = |axis: usize| {
            if corner & (1 << axis) == 0 {
                b.min[axis]
            } else {
                b.max[axis]
            }
        };
        let point = position + turn * Vec3::new(pick(0), pick(1), pick(2));
        min = min.min(point);
        max = max.max(point);
    }
    LocalAabb::new(min, max)
}

/// The box around `b`, given in a frame at `position` turned by `yaw`, in the
/// frame of `station`.
fn box_seen_from(station: &StationFrame, position: Vec3, yaw: f32, b: LocalAabb) -> LocalAabb {
    turned_box(b, station.local(position), yaw - station.yaw)
}

/// Gaps to the builder at which a new station is tried, the closest first.
const PLACE_GAPS: [f32; 3] = [
    BUILD_SITE_GAP,
    BUILD_SITE_GAP + 250.0,
    BUILD_SITE_GAP + 500.0,
];

/// The first of the fixed building places around `builder` where a station of
/// `kind` has room: ahead of the bow, to starboard, to port and aft, then the
/// same further out.  Neither the new station nor another may stand in the
/// room the other keeps free for its berths, docks and delivery berths.
fn free_place(
    world: &mut World,
    sites: &[BuildSite],
    sector: u32,
    builder: &StationFrame,
    kind: DockKind,
) -> Option<Vec3> {
    let own = bounds(builder.hull());
    let new = bounds(kind.spec().hull);
    let new_ways = keep_out(kind);
    // Hulls of all stations, the builder's among them, standing or ordered,
    // and what they keep free.
    let mut others = stations_in(world, sector)
        .into_iter()
        .map(|station| (station.kind, station.position, station.yaw))
        .collect::<Vec<_>>();
    others.extend(
        sites
            .iter()
            .filter(|site| site.sector == sector)
            .filter_map(|site| match site.product {
                BuildProduct::Station(other) => Some((other, site.position, site.yaw)),
                BuildProduct::Ship(_) => None,
            }),
    );
    let mut hulls = Vec::new();
    let mut ways = Vec::new();
    for (other, position, yaw) in others {
        let hull = bounds(other.spec().hull);
        hulls.push(box_seen_from(builder, position, yaw, hull));
        ways.extend(
            keep_out(other)
                .into_iter()
                .map(|b| box_seen_from(builder, position, yaw, b)),
        );
    }
    let mut places = crate::sectors::fixed_places(sector)
        .into_iter()
        .map(|at| (at, PLACE_RADIUS))
        .collect::<Vec<_>>();
    places.extend(
        world
            .query::<(&Asteroid, &Position)>()
            .iter(world)
            .map(|(asteroid, position)| (position.0, asteroid.radius)),
    );
    for (at, radius) in places {
        let cube = LocalAabb::new(Vec3::splat(-radius), Vec3::splat(radius));
        hulls.push(box_seen_from(builder, at, 0.0, cube));
    }
    let meets = |b: LocalAabb, boxes: &[LocalAabb], clearance: f32| {
        let low = b.min - Vec3::splat(clearance);
        let high = b.max + Vec3::splat(clearance);
        boxes
            .iter()
            .any(|other| low.cmplt(other.max).all() && high.cmpgt(other.min).all())
    };
    PLACE_GAPS
        .into_iter()
        .flat_map(|gap| {
            [
                Vec3::new(0.0, 0.0, own.min.z - gap - new.max.z),
                Vec3::new(own.max.x + gap - new.min.x, 0.0, 0.0),
                Vec3::new(own.min.x - gap - new.max.x, 0.0, 0.0),
                Vec3::new(0.0, 0.0, own.max.z + gap - new.min.z),
            ]
        })
        .find(|&place| {
            let shifted = |b: LocalAabb| LocalAabb::new(b.min + place, b.max + place);
            let hull = shifted(new);
            !meets(hull, &hulls, CLEARANCE)
                && !meets(hull, &ways, 0.0)
                && !new_ways.iter().any(|&b| meets(shifted(b), &hulls, 0.0))
        })
        .map(|place| builder.world(place))
}

/// Order `product` from the builder of kind `builder` next to `ship`.  Returns
/// the dock that takes it.
pub fn order_build(
    world: &mut World,
    ship: Entity,
    builder: DockKind,
    product: BuildProduct,
) -> Result<u8, ConstructionError> {
    let (sector, station) = builder_for(world, ship, builder)?;
    if !builds(builder, product) || product.cost().is_none() {
        return Err(ConstructionError::CannotBuild);
    }
    // Only ordering is refused; a trade station of an older save stays.
    if product == BuildProduct::Station(DockKind::Trade) && !sector_has_planet(world, sector) {
        return Err(ConstructionError::NotPlanetSector);
    }
    let sites = world.get_resource_or_init::<Construction>().sites.clone();
    let slot = fitting_docks(builder, product)
        .find(|&slot| {
            !sites.iter().any(|site| {
                site.builder == builder
                    && site.sector == sector
                    && site.builder_position == station.position
                    && usize::from(site.slot) == slot
            })
        })
        .ok_or(ConstructionError::SlotBusy)?;
    let position = match product {
        BuildProduct::Ship(_) => {
            if builder == DockKind::Amboss && bay_occupied(world, sector, &station) {
                return Err(ConstructionError::BayOccupied);
            }
            station.world(builder.spec().docks[slot].centre)
        }
        BuildProduct::Station(kind) => {
            let exists = kind.spec().terminal.is_some()
                && (stations_in(world, sector)
                    .iter()
                    .any(|other| other.kind == kind)
                    || sites
                        .iter()
                        .any(|site| site.sector == sector && site.product == product));
            if exists {
                return Err(ConstructionError::AlreadyExists);
            }
            free_place(world, &sites, sector, &station, kind).ok_or(ConstructionError::NoSite)?
        }
    };
    let slot = slot as u8;
    world.resource_mut::<Construction>().insert(BuildSite {
        builder,
        sector,
        builder_position: station.position,
        slot,
        product,
        delivered: [0; 4],
        phase: BuildPhase::Collecting,
        position,
        yaw: station.yaw,
    });
    Ok(slot)
}

/// The order in dock `slot` of the builder next to `ship`, if it still
/// collects goods.
fn collecting(
    world: &mut World,
    ship: Entity,
    builder: DockKind,
    slot: u8,
) -> Result<(usize, BuildSite), ConstructionError> {
    let (sector, station) = builder_for(world, ship, builder)?;
    let construction = world.get_resource_or_init::<Construction>();
    let index = construction
        .find(builder, sector, station.position, slot)
        .ok_or(ConstructionError::NoOrder)?;
    let site = construction.sites[index];
    if site.phase != BuildPhase::Collecting {
        return Err(ConstructionError::NotCollecting);
    }
    Ok((index, site))
}

fn goods_class(index: usize) -> &'static crate::CargoClassDefinition {
    CARGO_CLASSES
        .iter()
        .find(|class| class.id == BUILD_GOODS[index])
        .expect("every building good is a cargo class")
}

/// Take what is missing and at hand out of `hold`, in whole units.
fn take(hold: &mut CargoHold, missing: [u32; 4]) -> [u32; 4] {
    core::array::from_fn(|i| {
        let class = goods_class(i);
        let amount = (hold.quantity(class).floor() as u32).min(missing[i]);
        if amount > 0 && hold.remove(class, amount as f32).is_ok() {
            amount
        } else {
            0
        }
    })
}

/// Bring as much of the missing goods as `source` holds.  Returns `true` if
/// nothing is missing any more and building begins.
pub fn deliver_material(
    world: &mut World,
    ship: Entity,
    builder: DockKind,
    slot: u8,
    source: MaterialSource,
) -> Result<bool, ConstructionError> {
    let (index, mut site) = collecting(world, ship, builder, slot)?;
    let taken = match source {
        MaterialSource::Ship => {
            let mut aboard = cargo_aboard(world, ship).ok_or(ConstructionError::UnknownShip)?;
            let taken = take(&mut aboard, site.missing());
            if taken != [0; 4] {
                stow_cargo(world, ship, &aboard);
            }
            taken
        }
        MaterialSource::Stock => {
            let key = TerminalStocks::key(site.sector, builder);
            let mut stock = CargoHold::unlimited();
            let mut stocks = world.get_resource_or_init::<TerminalStocks>();
            if let Some(stacks) = stocks.stocks.get(&key) {
                stock.stacks.clone_from(stacks);
            }
            let taken = take(&mut stock, site.missing());
            stock
                .stacks
                .retain(|stack: &CargoStack| stack.quantity > 0.0);
            if stock.stacks.is_empty() {
                stocks.stocks.remove(&key);
            } else {
                stocks.stocks.insert(key, stock.stacks);
            }
            taken
        }
    };
    if taken == [0; 4] {
        return Err(ConstructionError::NothingToDeliver);
    }
    site.delivered = core::array::from_fn(|i| site.delivered[i] + taken[i]);
    let complete = site.missing() == [0; 4];
    if complete {
        site.phase = BuildPhase::Building { ticks: 0 };
    }
    world.resource_mut::<Construction>().sites[index] = site;
    Ok(complete)
}

/// Give an order up before building begins.  What was brought goes back into
/// the ship, all of it or nothing happens.
pub fn cancel_build(
    world: &mut World,
    ship: Entity,
    builder: DockKind,
    slot: u8,
) -> Result<(), ConstructionError> {
    let (index, site) = collecting(world, ship, builder, slot)?;
    if site.delivered != [0; 4] {
        let mut aboard = cargo_aboard(world, ship).ok_or(ConstructionError::UnknownShip)?;
        for (i, &amount) in site.delivered.iter().enumerate() {
            if amount > 0 && aboard.add(goods_class(i), amount as f32).is_err() {
                return Err(ConstructionError::NoRoom);
            }
        }
        stow_cargo(world, ship, &aboard);
    }
    world.resource_mut::<Construction>().sites.remove(index);
    Ok(())
}

/// Put up a station and give every player ship which knows docks its dock.
pub fn place_station(world: &mut World, kind: DockKind, sector: u32, position: Vec3, yaw: f32) {
    spawn_installation(world, kind, sector, position, yaw);
    let mut ships = world
        .query_filtered::<Entity, With<Docks>>()
        .iter(world)
        .collect::<Vec<_>>();
    ships.sort_by_key(|ship| ship.to_bits());
    let current = world.get_resource::<TestSector>().cloned();
    if let Some(current) = &current
        && !ships.contains(&current.player)
    {
        ships.push(current.player);
    }
    let dock = DockSite {
        yaw,
        ..DockSite::new(kind, sector, position)
    };
    for ship in ships {
        match world.get_mut::<Docks>(ship) {
            Some(mut docks) => docks.sites.push(dock.clone()),
            None => {
                world.entity_mut(ship).insert(Docks {
                    sites: vec![dock.clone()],
                });
            }
        }
    }
    if current.is_some_and(|current| current.id == sector) {
        fit_sector_bounds(world, sector);
    }
}

/// One step of building, in every sector.
pub(crate) fn advance_construction(world: &mut World) {
    let Some(mut construction) = world.get_resource_mut::<Construction>() else {
        return;
    };
    let mut finished = Vec::new();
    for site in &mut construction.sites {
        let BuildPhase::Building { ticks } = site.phase else {
            continue;
        };
        let ticks = ticks + 1;
        site.phase = if ticks < site.total_ticks() {
            BuildPhase::Building { ticks }
        } else {
            finished.push(*site);
            BuildPhase::Holding
        };
    }
    if finished.is_empty() {
        return;
    }
    // A station stands on its own; only ships stay in their dock.
    construction.sites.retain(|site| {
        !(matches!(site.product, BuildProduct::Station(_)) && site.phase == BuildPhase::Holding)
    });
    for site in finished {
        if let BuildProduct::Station(kind) = site.product {
            place_station(world, kind, site.sector, site.position, site.yaw);
        }
        world.get_resource_or_init::<SimulationEvents>().items.push(
            SimulationEvent::ConstructionFinished {
                builder: site.builder,
                sector: site.sector,
                slot: site.slot,
                product: site.product,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::model_of;

    /// A new station stands neither in the way of another nor has one in its
    /// own: the Polier beside the delivery berths of a shipyard.
    #[test]
    fn building_places_keep_berths_and_delivery_ways_free() {
        let yard = DockKind::Shipyard;
        for (from, kind) in [
            (Vec3::new(0.0, 0.0, 700.0), DockKind::PlatformHeavy),
            (Vec3::new(400.0, 0.0, 300.0), DockKind::SatelliteRelay),
            (Vec3::new(-450.0, 0.0, 100.0), DockKind::PlatformLight),
            (Vec3::new(0.0, 0.0, -600.0), DockKind::Refinery),
        ] {
            let mut world = World::new();
            spawn_installation(&mut world, yard, 0, Vec3::ZERO, 0.0);
            spawn_installation(&mut world, DockKind::Polier, 0, from, 0.0);
            let builder = stations_in(&mut world, 0)[1];
            let place = free_place(&mut world, &[], 0, &builder, kind);
            let Some(place) = place else {
                panic!("{kind:?} finds no place");
            };
            let hull = turned_box(bounds(kind.spec().hull), place, 0.0);
            let meets =
                |a: LocalAabb, b: LocalAabb| a.min.cmplt(b.max).all() && a.max.cmpgt(b.min).all();
            for way in keep_out(yard) {
                assert!(!meets(hull, way), "{kind:?} at {place} blocks the yard");
            }
            for way in keep_out(kind) {
                assert!(
                    !meets(turned_box(way, place, 0.0), bounds(yard.spec().hull)),
                    "{kind:?} at {place} has the yard in its way"
                );
            }
        }
    }

    #[test]
    fn every_ship_fits_the_docks_that_take_it() {
        for stats in SHIP_STATS {
            let Some(class) = stats.class else {
                continue;
            };
            let product = BuildProduct::Ship(class);
            assert!(product.cost().is_some(), "{}", stats.asset_id);
            let docks = fitting_docks(DockKind::Shipyard, product).count();
            assert!(docks > 0, "{}", stats.asset_id);
            // The four hand written classes have no model bounds.
            let Some(model) = model_of(class) else {
                continue;
            };
            let size = model.max - model.min;
            for builder in [DockKind::Shipyard, DockKind::Amboss] {
                for slot in fitting_docks(builder, product) {
                    let dock = &builder.spec().docks[slot];
                    let room = dock.clear.max - dock.clear.min;
                    assert!(
                        size.cmple(room).all(),
                        "{} {size} does not fit {builder:?} {} {room}",
                        stats.asset_id,
                        dock.name
                    );
                }
            }
        }
    }
}
