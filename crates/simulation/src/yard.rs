//! Finished ships of a builder (`docs/station-design.md` §11.6, §11.7).  The
//! shipyard holds one in its dock with tractor beams, tows it into a free
//! delivery berth and keeps it there; without a berth it stays in its dock.  A
//! towed ship never turns: it leaves the dock aft, crosses in the open and
//! pulls straight into the berth.  Until it has left, it keeps its dock.
//!
//! A held ship is no entity: its place is [`BuildSite::position`].  It has no
//! hit points; ships, drifting things, shots and beams are stopped by its hull.
//! The same holds for what is still being built: the beams keep a ship in its
//! dock from the first step on, and the unfinished ship or station is in the
//! way with the hull it is going to have.

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::collision::ship_spheres;
use crate::construction::{BuildPhase, BuildProduct, BuildSite, Construction, turned_box};
use crate::definitions::{LocalAabb, SHIP_CLASSES, ShipClassId, ship_class_by_id};
use crate::docking::{DockKind, Docks};
use crate::fleet::model_of;
use crate::installation::{StationFrame, stations_in};
use crate::ship_stats::{SHIP_STATS, ShipSize};
use crate::state::ShipState;
use crate::station_layout::{BuildDock, DeliveryBerth, StationEmitter};
use crate::tractor::{
    GripBox, Obstacle, TractorHold, TractorHolds, entity_obstacles, station_emitters, station_grip,
};
use crate::{Position, TestSector};

/// Speed of a ship in the beams.
pub const TOW_SPEED: f32 = 16.0;
/// The beams brake with this before every corner.
const TOW_BRAKING: f32 = 4.0;
/// But never slower than this.
const TOW_SLOWEST: f32 = 2.0;
/// The beams wait while a flying ship is this close to the next step.
const TOW_MARGIN: f32 = 2.0;
/// Legs of the way from a dock into a berth: out of the dock, aft to the
/// crossing, across, and into the berth.
pub const TOW_LEGS: u8 = 4;

/// The box around the hull model of `class`, about its origin.
pub fn ship_bounds(class: ShipClassId) -> LocalAabb {
    let (min, max) = match (model_of(class), class) {
        (Some(model), _) => (model.min.to_array(), model.max.to_array()),
        // The four older models; the app tests them against their layouts.
        (None, ShipClassId::Scout) => ([-13.24, -1.99, -14.74], [13.24, 3.8, 13.5]),
        (None, ShipClassId::Standard) => ([-12.7, -2.69, -16.29], [12.7, 4.548, 15.8]),
        (None, ShipClassId::Hauler) => ([-26.14, -10.24, -86.24], [26.14, 21.119, 86.75]),
        (None, _) => ([-16.8, -4.84, -51.2], [16.8, 13.559, 58.0]),
    };
    LocalAabb::new(Vec3::from_array(min), Vec3::from_array(max))
}

fn middle(b: LocalAabb) -> Vec3 {
    (b.min + b.max) / 2.0
}

fn small_ship(class: ShipClassId) -> bool {
    SHIP_STATS.iter().any(|stats| {
        stats.class == Some(class) && matches!(stats.size, ShipSize::Small | ShipSize::Medium)
    })
}

impl BuildSite {
    fn ship(&self) -> Option<ShipClassId> {
        match self.product {
            BuildProduct::Ship(class) => Some(class),
            BuildProduct::Station(_) => None,
        }
    }

    /// The class of the ship, if it is built and waits to be taken over.
    pub fn finished_ship(&self) -> Option<ShipClassId> {
        matches!(
            self.phase,
            BuildPhase::Holding | BuildPhase::Towing { .. } | BuildPhase::Parked { .. }
        )
        .then(|| self.ship())
        .flatten()
    }

    /// Where the origin of the model is: [`BuildSite::position`] of a ship is
    /// the middle of the box around its hull.
    pub fn model_origin(&self) -> Vec3 {
        self.ship().map_or(self.position, |class| {
            self.position - Quat::from_rotation_y(self.yaw) * middle(ship_bounds(class))
        })
    }

    /// The delivery berth the ship is in or on its way to.
    pub fn berth(&self) -> Option<&'static DeliveryBerth> {
        match self.phase {
            BuildPhase::Towing { berth, .. } | BuildPhase::Parked { berth } => {
                self.builder.spec().delivery.get(usize::from(berth))
            }
            _ => None,
        }
    }

    fn same_builder(&self, other: &Self) -> bool {
        self.builder == other.builder
            && self.sector == other.sector
            && self.builder_position == other.builder_position
    }

    /// The ship in the dock or berth: finished, or still being built.
    fn docked_ship(&self) -> Option<ShipClassId> {
        match self.phase {
            BuildPhase::Building { .. } => self.ship(),
            _ => self.finished_ship(),
        }
    }

    /// The hull of the product, which is in the way of everything once
    /// building has begun.  A ship in the deck bay of a building ship lies
    /// inside that ship's own hull and is none.
    fn hull(&self) -> Option<Obstacle> {
        let hull = match (self.product, self.phase) {
            (BuildProduct::Station(kind), BuildPhase::Building { .. }) => kind.spec().hull,
            (BuildProduct::Ship(_), _) if !self.builder.is_ship() => {
                ship_class_by_id(self.docked_ship()?).self_occlusion_boxes
            }
            _ => return None,
        };
        Some(Obstacle {
            position: self.model_origin(),
            rotation: Quat::from_rotation_y(self.yaw),
            radius: hull
                .iter()
                .map(|b| b.min.abs().max(b.max.abs()).length())
                .fold(0.0, f32::max),
            hull,
        })
    }
}

/// The hulls of the ships and stations being built or held in `sector`.
pub(crate) fn held_hulls(world: &World, sector: u32) -> Vec<Obstacle> {
    world
        .get_resource::<Construction>()
        .map_or_else(Vec::new, |construction| {
            construction
                .sites
                .iter()
                .filter(|site| site.sector == sector)
                .filter_map(BuildSite::hull)
                .collect()
        })
}

/// Whether one of `hulls` stands between `from` and `to`.
pub(crate) fn hulls_block(hulls: &[Obstacle], from: Vec3, to: Vec3) -> bool {
    hulls.iter().any(|hull| hull.blocks(from, to))
}

/// Whether delivery berth `berth` takes ships of `class`.
pub fn berth_takes(berth: &DeliveryBerth, class: ShipClassId) -> bool {
    let bounds = ship_bounds(class);
    (berth.large || small_ship(class)) && (bounds.max - bounds.min).cmple(berth.size).all()
}

/// Where the ship turns off towards `berth`, aft of the station.
fn crossing(kind: DockKind, berth: &DeliveryBerth) -> f32 {
    kind.spec()
        .docks
        .iter()
        .find(|dock| dock.large == berth.large)
        .or(kind.spec().docks.first())
        .map_or(berth.centre.z, |dock| dock.exit.z)
}

/// The end of leg `leg` for a ship at `at`, in station coordinates.  Only the
/// first leg depends on the dock.
fn leg_end(
    kind: DockKind,
    berth: &DeliveryBerth,
    dock: Option<&BuildDock>,
    at: Vec3,
    leg: u8,
) -> Vec3 {
    let cross = crossing(kind, berth);
    match leg {
        0 => dock.map_or(at, |dock| dock.exit),
        1 => Vec3::new(at.x, at.y, cross),
        2 => Vec3::new(berth.centre.x, berth.centre.y, cross),
        _ => berth.centre,
    }
}

/// The corners of the way of a ship from `dock` into `berth`.
pub(crate) fn tow_way(kind: DockKind, dock: &BuildDock, berth: &DeliveryBerth) -> [Vec3; 5] {
    let mut way = [dock.centre; 5];
    for leg in 0..TOW_LEGS {
        let at = way[usize::from(leg)];
        way[usize::from(leg) + 1] = leg_end(kind, berth, Some(dock), at, leg);
    }
    way
}

fn overlap(a: LocalAabb, b: LocalAabb) -> bool {
    a.min.cmplt(b.max).all() && a.max.cmpgt(b.min).all()
}

/// The box of a ship of `class` lying in `berth`, in station coordinates.
fn parked_box(class: ShipClassId, berth: &DeliveryBerth) -> LocalAabb {
    let bounds = ship_bounds(class);
    let offset = berth.centre - middle(bounds);
    LocalAabb::new(bounds.min + offset, bounds.max + offset)
}

/// The room a player ship of `class` sweeps on its way into berth `index` of a
/// station of `kind`, in station coordinates.
pub(crate) fn player_box(kind: DockKind, index: usize, class: ShipClassId) -> Option<LocalAabb> {
    let berth = kind.berth(index, class)?;
    let bounds = ship_bounds(class);
    let rest = turned_box(bounds, berth.rest, berth.yaw);
    let approach = turned_box(bounds, berth.approach, berth.yaw);
    Some(LocalAabb::new(
        rest.min.min(approach.min),
        rest.max.max(approach.max),
    ))
}

/// Berths of `docks`, as `(dock, berth)`, which the pilot cannot use for a
/// ship of `class`: a finished ship is there, or a ship under orders has it.
pub(crate) fn closed_berths(
    world: &World,
    sector: u32,
    class: ShipClassId,
    docks: &Docks,
) -> Vec<(usize, usize)> {
    let mut closed = blocked_by_construction(world, sector, class, docks);
    closed.extend(crate::traffic_control::reserved_berths(
        world, sector, class, docks,
    ));
    closed
}

/// Berths of `docks`, as `(dock, berth)`, which a ship of `class` cannot use
/// because a finished ship lies or is being towed there.
pub(crate) fn blocked_by_construction(
    world: &World,
    sector: u32,
    class: ShipClassId,
    docks: &Docks,
) -> Vec<(usize, usize)> {
    let Some(construction) = world.get_resource::<Construction>() else {
        return Vec::new();
    };
    let mut closed = Vec::new();
    for site in &construction.sites {
        let (Some(ship), Some(berth)) = (site.finished_ship(), site.berth()) else {
            continue;
        };
        if site.sector != sector {
            continue;
        }
        let parked = parked_box(ship, berth);
        for (index, dock) in docks.sites.iter().enumerate() {
            if dock.kind != site.builder
                || dock.sector != sector
                || dock.position != site.builder_position
            {
                continue;
            }
            closed.extend(
                (0..dock.kind.berth_slots())
                    .filter(|&number| {
                        player_box(dock.kind, number, class)
                            .is_some_and(|player| overlap(player, parked))
                    })
                    .map(|number| (index, number)),
            );
        }
    }
    closed
}

/// The room player ships take at the berths of the builder of `site`.
fn claimed_berths(world: &mut World, site: &BuildSite) -> Vec<LocalAabb> {
    let mut claimed = Vec::new();
    for (docks, state) in world.query::<(&Docks, &ShipState)>().iter(world) {
        for dock in &docks.sites {
            if dock.kind == site.builder
                && dock.sector == site.sector
                && dock.position == site.builder_position
                && dock.phase != crate::DockPhase::Free
            {
                claimed.extend(player_box(dock.kind, dock.berth, state.class.id));
            }
        }
    }
    claimed
}

/// Send the next finished ship of every shipyard which tows none into a free
/// berth: small ships take the small berths first.
fn start_towing(world: &mut World, sites: &mut [BuildSite]) {
    for index in 0..sites.len() {
        let site = sites[index];
        let (Some(class), BuildPhase::Holding) = (site.finished_ship(), site.phase) else {
            continue;
        };
        let delivery = site.builder.spec().delivery;
        if delivery.is_empty()
            || sites.iter().any(|other| {
                site.same_builder(other) && matches!(other.phase, BuildPhase::Towing { .. })
            })
        {
            continue;
        }
        let claimed = claimed_berths(world, &site);
        let mut order = (0..delivery.len())
            .filter(|&number| berth_takes(&delivery[number], class))
            .collect::<Vec<_>>();
        order.sort_by_key(|&number| (delivery[number].large, number));
        let free = order.into_iter().find(|&number| {
            let taken = sites.iter().any(|other| {
                site.same_builder(other)
                    && matches!(
                        other.phase,
                        BuildPhase::Towing { berth, .. } | BuildPhase::Parked { berth }
                            if usize::from(berth) == number
                    )
            });
            let room = parked_box(class, &delivery[number]);
            !taken && !claimed.iter().any(|&player| overlap(player, room))
        });
        if let Some(number) = free {
            sites[index].phase = BuildPhase::Towing {
                berth: number as u8,
                leg: 0,
            };
        }
    }
}

/// The station of `site` in the loaded sector.
fn station_of(stations: &[StationFrame], site: &BuildSite) -> Option<StationFrame> {
    stations
        .iter()
        .copied()
        .find(|station| station.kind == site.builder && station.position == site.builder_position)
}

/// The box of the ship of `site` with its middle at `centre`.
fn grip_box(site: &BuildSite, class: ShipClassId, centre: Vec3) -> GripBox {
    let bounds = ship_bounds(class);
    GripBox {
        centre,
        rotation: Quat::from_rotation_y(site.yaw),
        half: (bounds.max - bounds.min) / 2.0,
    }
}

/// The four beams on the ship of `site` with its middle at `centre`: from the
/// projectors of its dock or berth if they can, else from any of the station.
fn yard_hold(
    world: &mut World,
    station: &StationFrame,
    site: &BuildSite,
    class: ShipClassId,
    centre: Vec3,
) -> Option<TractorHold> {
    let mut others = entity_obstacles(world, &[station.entity]);
    others.extend(
        world
            .resource::<Construction>()
            .sites
            .iter()
            .filter(|other| other.sector == site.sector && other.key() != site.key())
            .filter_map(BuildSite::hull),
    );
    let emitters = station_emitters(station);
    let near: &[StationEmitter] = match site.phase {
        BuildPhase::Building { .. } | BuildPhase::Holding => {
            site.dock().map_or(&[], |dock| dock.projectors)
        }
        BuildPhase::Parked { .. } => site.berth().map_or(&[], |berth| berth.projectors),
        _ => &[],
    };
    let near = near
        .iter()
        .filter_map(|p| emitters.iter().position(|&(at, _)| at == p.position))
        .collect::<Vec<_>>();
    let object = grip_box(site, class, centre);
    let restricted = near.iter().map(|&i| emitters[i]).collect::<Vec<_>>();
    let grip = station_grip(station, &restricted, &others, &[], &object)
        .map(|mut grip| {
            for beam in &mut grip {
                beam.emitter = near[beam.emitter];
            }
            grip
        })
        .or_else(|| station_grip(station, &emitters, &others, &[], &object))?;
    Some(TractorHold::new(
        station.entity,
        // A held ship is no entity.
        station.entity,
        &grip,
        |index| emitters[index].0,
        |local| station.world(local),
    ))
}

/// Whether a flying ship is in the way of the held ship at `centre`.  Ships at
/// a berth are left to the berths, which keep clear of each other.
fn in_the_way(world: &mut World, site: &BuildSite, class: ShipClassId, centre: Vec3) -> bool {
    let bounds = ship_bounds(class);
    let rotation = Quat::from_rotation_y(site.yaw);
    let origin = centre - rotation * middle(bounds);
    let inverse = rotation.inverse();
    let ships = world
        .query_filtered::<(Entity, Option<&Docks>), (With<ShipState>, With<Position>)>()
        .iter(world)
        .filter(|(_, docks)| !docks.is_some_and(Docks::in_berth))
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    let hull = ship_class_by_id(class).self_occlusion_boxes;
    ships.into_iter().any(|ship| {
        ship_spheres(world, ship).is_some_and(|spheres| {
            spheres.iter().any(|&(at, radius)| {
                let local = inverse * (at - origin);
                let reach = radius + TOW_MARGIN;
                hull.iter()
                    .any(|b| local.clamp(b.min, b.max).distance_squared(local) < reach * reach)
            })
        })
    })
}

/// One step of every towed ship.  In the loaded sector it moves only while the
/// beams keep their grip and nothing flies in its way.
fn move_towed(world: &mut World, sites: &mut [BuildSite], delta: f32) {
    let loaded = world.get_resource::<TestSector>().map(|sector| sector.id);
    let stations = loaded.map_or_else(Vec::new, |sector| stations_in(world, sector));
    for site in sites {
        let BuildPhase::Towing { berth, leg } = site.phase else {
            continue;
        };
        let (Some(class), Some(target)) = (site.finished_ship(), site.berth()) else {
            continue;
        };
        let turn = Quat::from_rotation_y(site.yaw);
        let at = turn.inverse() * (site.position - site.builder_position);
        let end = leg_end(site.builder, target, site.dock(), at, leg);
        let remaining = at.distance(end);
        let speed = (2.0 * TOW_BRAKING * remaining)
            .sqrt()
            .clamp(TOW_SLOWEST, TOW_SPEED);
        let arrived = remaining <= speed * delta;
        let next = if arrived {
            end
        } else {
            at + (end - at) / remaining * speed * delta
        };
        let next = site.builder_position + turn * next;
        if loaded == Some(site.sector)
            && let Some(station) = station_of(&stations, site)
            && (in_the_way(world, site, class, next)
                || yard_hold(world, &station, site, class, next).is_none())
        {
            continue;
        }
        site.position = next;
        if !arrived {
            continue;
        }
        // Out of the dock, the ship belongs to its berth and the dock is free.
        if leg == 0 {
            site.slot = (site.builder.spec().docks.len() + usize::from(berth)) as u8;
        }
        site.phase = if leg + 1 < TOW_LEGS {
            BuildPhase::Towing {
                berth,
                leg: leg + 1,
            }
        } else {
            BuildPhase::Parked { berth }
        };
    }
}

/// The beams on every ship of the loaded sector which is being built or held.
fn hold_ships(world: &mut World) {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    let stations = stations_in(world, sector);
    let sites = world.resource::<Construction>().sites.clone();
    for site in sites.iter().filter(|site| site.sector == sector) {
        let Some(class) = site.docked_ship() else {
            continue;
        };
        let Some(station) = station_of(&stations, site) else {
            continue;
        };
        if let Some(hold) = yard_hold(world, &station, site, class, site.position) {
            world.get_resource_or_init::<TractorHolds>().0.push(hold);
        }
    }
}

/// One step of the finished ships of all sectors.
pub(crate) fn advance_yard(world: &mut World, delta: f32) {
    let Some(mut sites) = world
        .get_resource::<Construction>()
        .filter(|c| c.sites.iter().any(|site| site.docked_ship().is_some()))
        .map(|c| c.sites.clone())
    else {
        return;
    };
    start_towing(world, &mut sites);
    move_towed(world, &mut sites, delta);
    sites.sort_by_key(BuildSite::key);
    world.resource_mut::<Construction>().sites = sites;
    hold_ships(world);
}

/// The room a station of `kind` keeps free around itself, in its own
/// coordinates: the ways into its berths, its terminal fork, its docks and its
/// delivery berths with the ways there.
pub(crate) fn keep_out(kind: DockKind) -> Vec<LocalAabb> {
    let spec = kind.spec();
    let mut boxes = Vec::new();
    let union = |a: LocalAabb, b: LocalAabb| LocalAabb::new(a.min.min(b.min), a.max.max(b.max));
    for index in 0..kind.berth_slots() {
        let way = SHIP_CLASSES
            .iter()
            .filter_map(|class| {
                let berth = kind.berth(index, class.id)?;
                let bounds = ship_bounds(class.id);
                Some(union(
                    turned_box(bounds, berth.rest, berth.yaw),
                    turned_box(bounds, berth.approach, berth.yaw),
                ))
            })
            .reduce(union);
        boxes.extend(way);
    }
    if let Some(terminal) = spec.terminal {
        let half = Vec3::new(terminal.field.x, terminal.field.y, 0.0) / 2.0;
        boxes.push(LocalAabb::new(
            terminal.at - half,
            terminal.at + half + Vec3::Z * terminal.field.z,
        ));
    }
    // A building ship lets its products out of its own hull.
    if kind.is_ship() {
        return boxes;
    }
    for dock in spec.docks {
        let half = (dock.clear.max - dock.clear.min) / 2.0;
        let exit = LocalAabb::new(dock.exit - half, dock.exit + half);
        boxes.push(union(dock.clear, exit));
        for berth in spec.delivery.iter().filter(|b| b.large || !dock.large) {
            let half = half.min(berth.size / 2.0);
            let way = tow_way(kind, dock, berth);
            boxes.extend(
                way.windows(2).skip(1).map(|leg| {
                    LocalAabb::new(leg[0].min(leg[1]) - half, leg[0].max(leg[1]) + half)
                }),
            );
        }
    }
    for berth in spec.delivery {
        boxes.push(LocalAabb::new(
            berth.centre - berth.size / 2.0,
            berth.centre + berth.size / 2.0,
        ));
    }
    boxes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::construction::fitting_docks;
    use crate::installation::spawn_installation;

    const YARD: DockKind = DockKind::Shipyard;
    const AT: Vec3 = Vec3::new(0.0, 900.0, 0.0);

    fn flyable() -> impl Iterator<Item = ShipClassId> {
        SHIP_STATS.iter().filter_map(|stats| stats.class)
    }

    fn holding(slot: u8, class: ShipClassId) -> BuildSite {
        BuildSite {
            builder: YARD,
            sector: 0,
            builder_position: AT,
            slot,
            product: BuildProduct::Ship(class),
            delivered: [0; 4],
            phase: BuildPhase::Holding,
            position: AT + YARD.spec().docks[usize::from(slot)].centre,
            yaw: 0.0,
        }
    }

    fn parked(berth: u8, class: ShipClassId) -> BuildSite {
        BuildSite {
            slot: (YARD.spec().docks.len() + usize::from(berth)) as u8,
            phase: BuildPhase::Parked { berth },
            position: AT + YARD.spec().delivery[usize::from(berth)].centre,
            ..holding(0, class)
        }
    }

    fn yard_world(sites: Vec<BuildSite>) -> World {
        let mut world = World::new();
        world.insert_resource(TestSector {
            id: 0,
            player: Entity::PLACEHOLDER,
            stations: Vec::new(),
            npcs: Vec::new(),
            gates: Vec::new(),
        });
        spawn_installation(&mut world, YARD, 0, AT, 0.0);
        let mut construction = Construction::default();
        for site in sites {
            construction.insert(site);
        }
        world.insert_resource(construction);
        world
    }

    fn tick(world: &mut World) {
        world.get_resource_or_init::<TractorHolds>().0.clear();
        advance_yard(world, 1.0 / 60.0);
    }

    /// The box of a ship of `class` with its middle at `centre`.
    fn around(class: ShipClassId, centre: Vec3) -> LocalAabb {
        let bounds = ship_bounds(class);
        let half = (bounds.max - bounds.min) / 2.0;
        LocalAabb::new(centre - half, centre + half)
    }

    /// Every class, from every dock that takes it into every berth that takes
    /// it: in its dock, the way there and in the berth it touches neither the
    /// station nor the room of another dock or berth.
    #[test]
    fn every_ship_has_a_clear_way_from_every_dock_into_every_berth() {
        let spec = YARD.spec();
        for class in flyable() {
            let docks = fitting_docks(YARD, BuildProduct::Ship(class)).collect::<Vec<_>>();
            assert!(!docks.is_empty(), "{class:?}");
            assert!(
                spec.delivery.iter().any(|berth| berth_takes(berth, class)),
                "{class:?} has no berth"
            );
            for &slot in &docks {
                let dock = &spec.docks[slot];
                let start = around(class, dock.centre);
                assert!(
                    start.min.cmpge(dock.clear.min).all() && start.max.cmple(dock.clear.max).all(),
                    "{class:?} does not fit {}",
                    dock.name
                );
                for (number, berth) in spec.delivery.iter().enumerate() {
                    if !berth_takes(berth, class) {
                        continue;
                    }
                    for (leg, ends) in tow_way(YARD, dock, berth).windows(2).enumerate() {
                        let a = around(class, ends[0]);
                        let b = around(class, ends[1]);
                        let swept = LocalAabb::new(a.min.min(b.min), a.max.max(b.max));
                        let what = format!("{class:?} {} {} leg {leg}", dock.name, berth.name);
                        // The box around a leg across is wider than what the
                        // ship sweeps.
                        for hit in spec.hull {
                            assert!(!overlap(swept, *hit), "{what} hits the station");
                        }
                        for (other, room) in spec.docks.iter().enumerate() {
                            assert!(
                                other == slot || !overlap(swept, room.clear),
                                "{what} crosses {}",
                                room.name
                            );
                        }
                        for (other, room) in spec.delivery.iter().enumerate() {
                            let half = room.size / 2.0;
                            let room = LocalAabb::new(room.centre - half, room.centre + half);
                            assert!(
                                other == number || !overlap(swept, room),
                                "{what} crosses another berth"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Every class is towed, from each kind of dock that takes it into the
    /// berth it prefers and into the last one, without ever losing the beams.
    #[test]
    fn every_ship_is_towed_from_its_dock_into_a_berth() {
        let spec = YARD.spec();
        for class in flyable() {
            let slot = fitting_docks(YARD, BuildProduct::Ship(class))
                .last()
                .unwrap();
            let takes = (0..spec.delivery.len())
                .filter(|&b| berth_takes(&spec.delivery[b], class))
                .collect::<Vec<_>>();
            let preferred = *takes
                .iter()
                .min_by_key(|&&b| (spec.delivery[b].large, b))
                .unwrap();
            for target in [preferred, *takes.last().unwrap()] {
                // Every other berth is taken by the largest ship it takes.
                let mut sites = vec![holding(slot as u8, class)];
                for &other in takes.iter().filter(|&&b| b != target) {
                    let filler = if spec.delivery[other].large {
                        ShipClassId::Horst
                    } else {
                        ShipClassId::Amboss
                    };
                    sites.push(parked(other as u8, filler));
                }
                let mut world = yard_world(sites);
                let station = stations_in(&mut world, 0)[0];
                let mut steps = 0;
                loop {
                    tick(&mut world);
                    steps += 1;
                    let sites = &world.resource::<Construction>().sites;
                    let site = *sites
                        .iter()
                        .find(|site| {
                            site.finished_ship() == Some(class)
                                && matches!(
                                    site.phase,
                                    BuildPhase::Towing { .. } | BuildPhase::Parked { .. }
                                )
                                && site.berth() == Some(&spec.delivery[target])
                        })
                        .unwrap_or_else(|| panic!("{class:?} is not on its way to {target}"));
                    // Held where it is, and it moved there with a grip.
                    assert!(
                        yard_hold(&mut world, &station, &site, class, site.position).is_some(),
                        "{class:?} into {target}: no grip at {}",
                        site.position - AT
                    );
                    if matches!(site.phase, BuildPhase::Parked { .. }) {
                        assert_eq!(site.position, AT + spec.delivery[target].centre);
                        assert_eq!(usize::from(site.slot), spec.docks.len() + target);
                        break;
                    }
                    assert!(
                        steps < 60 * 180,
                        "{class:?} stalls at {} {:?}",
                        site.position - AT,
                        site.phase
                    );
                }
            }
        }
    }

    #[test]
    fn a_ship_stays_in_its_dock_while_every_berth_is_taken() {
        let small = ShipClassId::Scout;
        let mut sites = vec![holding(1, small)];
        sites.extend((0..4).map(|berth| parked(berth, small)));
        let mut world = yard_world(sites);
        for _ in 0..600 {
            tick(&mut world);
        }
        let dock = AT + YARD.spec().docks[1].centre;
        let held = world.resource::<Construction>().sites[0];
        assert_eq!((held.phase, held.position), (BuildPhase::Holding, dock));
        // All five are held by beams.
        assert_eq!(world.resource::<TractorHolds>().0.len(), 5);

        // Berth C is collected: the waiting ship takes it.
        world
            .resource_mut::<Construction>()
            .sites
            .retain(|site| site.phase != BuildPhase::Parked { berth: 2 });
        tick(&mut world);
        assert_eq!(
            world.resource::<Construction>().sites[0].phase,
            BuildPhase::Towing { berth: 2, leg: 0 }
        );
    }

    #[test]
    fn what_is_being_built_is_held_and_in_the_way() {
        let building = BuildSite {
            phase: BuildPhase::Building { ticks: 1 },
            ..holding(0, ShipClassId::Horst)
        };
        let station = BuildSite {
            product: BuildProduct::Station(DockKind::Refinery),
            slot: 1,
            position: AT + Vec3::Z * -900.0,
            ..building
        };
        let mut world = yard_world(vec![building, station]);
        tick(&mut world);
        // Four beams on the ship in its dock, none on the station.
        let holds = world.resource::<TractorHolds>().0.len();
        assert_eq!(holds, 1);
        let hulls = held_hulls(&world, 0);
        assert_eq!(hulls.len(), 2);
        for site in [building, station] {
            let at = site.position;
            assert!(
                hulls_block(&hulls, at - Vec3::Y * 500.0, at + Vec3::Y * 500.0),
                "{:?} is not in the way",
                site.product
            );
        }
        // Nothing stands where nothing has been built yet.
        let collecting = BuildSite {
            phase: BuildPhase::Collecting,
            ..building
        };
        let mut world = yard_world(vec![collecting]);
        tick(&mut world);
        assert!(held_hulls(&world, 0).is_empty());
        assert!(world.resource::<TractorHolds>().0.is_empty());
    }

    #[test]
    fn full_berths_do_not_touch_each_other() {
        let spec = YARD.spec();
        let rooms = spec
            .delivery
            .iter()
            .map(|berth| {
                let largest = if berth.large {
                    ShipClassId::Horst
                } else {
                    ShipClassId::Amboss
                };
                parked_box(largest, berth)
            })
            .collect::<Vec<_>>();
        for (index, &room) in rooms.iter().enumerate() {
            assert!(spec.hull.iter().all(|&hit| !overlap(room, hit)), "{index}");
            assert!(
                rooms[index + 1..]
                    .iter()
                    .all(|&other| !overlap(room, other))
            );
        }
    }
}
