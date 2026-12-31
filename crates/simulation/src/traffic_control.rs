//! Die Leitstelle jeder Station (`docs/orders.md` §3): zentraler Anflugpunkt,
//! Liegeplätze und Halteplätze.  Wer andocken will, fliegt den Anflugpunkt an
//! und bekommt dort einen Platz zugewiesen; keiner steuert die Stationsmitte an.

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec2, Vec3};

use crate::commands_fleet::{DockStage, ShipOrders};
use crate::definitions::{LocalAabb, ShipClassId};
use crate::docking::{DockKind, DockPhase, DockSite, Docks};
use crate::installation::{Installation, StationFrame, stations_in};
use crate::sectors::{SectorStore, station_positions};
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::yard::{blocked_by_construction, player_box};
use crate::{Position, Station, TestSector};

/// So weit vor der Hülle liegt der Anflugpunkt einer Station.
const CONTROL_CLEARANCE: f32 = 80.0;
/// So weit über einer Station des Prototyps liegt er.
const PROTOTYPE_CONTROL_HEIGHT: f32 = 110.0;
/// Abstand der Halteplätze nebeneinander und übereinander.
const HOLDING_SPACING: Vec2 = Vec2::new(70.0, 60.0);
/// Höhe der unteren Reihe über dem Anflugpunkt: Darunter fliegen die Frachter
/// von Station zu Station.
const HOLDING_HEIGHT: f32 = 120.0;
/// So viele Halteplätze hat eine Station.
pub const HOLDING_SLOTS: u8 = 8;
/// Die Liegeplätze einer Station des Prototyps, um ihre Mitte.
const PROTOTYPE_BERTHS: [Vec3; 4] = [
    Vec3::new(45.0, 0.0, 0.0),
    Vec3::new(-45.0, 0.0, 0.0),
    Vec3::new(0.0, 0.0, 45.0),
    Vec3::new(0.0, 0.0, -45.0),
];
/// Höhe des Anflugpunkts über einem solchen Liegeplatz.
const PROTOTYPE_APPROACH: f32 = 35.0;

/// Eine Station, wie ein Befehl sie nennt: Sektor und Ort.  Stationen bewegen
/// sich nicht.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationRef {
    pub sector: u32,
    pub position: Vec3,
}

/// Eine Station mit allem, was die Leitstelle braucht.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Site {
    pub station: StationRef,
    /// Modellierte Station mit Liegeplätzen und Hülle.
    pub frame: Option<StationFrame>,
    /// Im geladenen Sektor und bei modellierten Stationen.
    pub entity: Option<Entity>,
    pub standing: bool,
}

/// Ein Liegeplatz in Weltkoordinaten.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BerthPose {
    pub approach: Vec3,
    pub rest: Vec3,
    pub yaw: f32,
    /// Hinter einem Buchttor.
    pub bay: bool,
}

/// Ein belegter Liegeplatz.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Reservation {
    pub station: StationRef,
    pub berth: u32,
    pub class: ShipClassId,
    /// [`ShipOrders::id`]; 0 für ein Schiff ohne Befehle (den Piloten).
    pub ship: u32,
}

/// Der Anflugpunkt einer Station des Prototyps bei `station`.
pub(crate) fn prototype_control_point(station: Vec3) -> Vec3 {
    station + Vec3::Y * PROTOTYPE_CONTROL_HEIGHT
}

impl Site {
    pub fn control_point(&self) -> Vec3 {
        self.frame.map_or_else(
            || prototype_control_point(self.station.position),
            |frame| {
                let front = frame.hull().iter().map(|b| b.min.z).fold(0.0_f32, f32::min);
                frame.world(Vec3::new(0.0, 0.0, front - CONTROL_CLEARANCE))
            },
        )
    }

    /// Halteplatz `slot`: über dem Anflugpunkt, vor der Station.  Hinter ihr,
    /// vor dem Frachtterminal, halten und warten die Frachter ([`crate::haulers`]).
    pub fn holding_point(&self, slot: u8) -> Vec3 {
        let across = (f32::from(slot % 4) - 1.5) * HOLDING_SPACING.x;
        let up = HOLDING_HEIGHT + f32::from(slot / 4) * HOLDING_SPACING.y;
        let turn = self.frame.map_or(Quat::IDENTITY, |frame| frame.rotation());
        self.control_point() + turn * Vec3::new(across, up, 0.0)
    }

    pub fn berth_count(&self) -> u32 {
        self.frame.map_or(PROTOTYPE_BERTHS.len() as u32, |frame| {
            frame.kind.berth_slots() as u32
        })
    }

    /// Liegeplatz `index` für ein Schiff der Klasse `class`, falls er passt.
    pub fn berth(&self, index: u32, class: ShipClassId) -> Option<BerthPose> {
        match self.frame {
            Some(frame) => {
                let berth = frame.kind.berth(index as usize, class)?;
                Some(BerthPose {
                    approach: frame.world(berth.approach),
                    rest: frame.world(berth.rest),
                    yaw: frame.yaw + berth.yaw,
                    bay: berth.door.is_some(),
                })
            }
            None => {
                let rest = self.station.position + *PROTOTYPE_BERTHS.get(index as usize)?;
                Some(BerthPose {
                    approach: rest + Vec3::Y * PROTOTYPE_APPROACH,
                    rest,
                    yaw: 0.0,
                    bay: false,
                })
            }
        }
    }

    /// Das Dock dieser Station, wie die Leitführung es braucht.
    pub fn dock_site(&self) -> Option<DockSite> {
        let frame = self.frame?;
        Some(DockSite {
            yaw: frame.yaw,
            ..DockSite::new(frame.kind, self.station.sector, frame.position)
        })
    }

    /// Ob die gerade Strecke an der Hülle vorbei in den Anflugpunkt führt.
    pub fn clear_line(&self, from: Vec3, to: Vec3) -> bool {
        self.frame.is_none_or(|frame| {
            // Der Amboss führt selbst um seinen Rumpf.
            frame.kind == DockKind::Amboss || !frame.blocks(from, to)
        })
    }
}

/// Alle Stationen von `sector`, modellierte zuerst, in fester Reihenfolge.
pub(crate) fn sites_of(world: &mut World, sector: u32) -> Vec<Site> {
    let mut sites = stations_in(world, sector)
        .into_iter()
        .map(|frame| Site {
            station: StationRef {
                sector,
                position: frame.position,
            },
            frame: Some(frame),
            entity: Some(frame.entity),
            standing: world
                .get::<StationHull>(frame.entity)
                .is_none_or(|hull| hull.hull > 0.0),
        })
        .collect::<Vec<_>>();
    sites.sort_by(|a, b| {
        let (a, b) = (a.station.position, b.station.position);
        a.x.total_cmp(&b.x)
            .then(a.y.total_cmp(&b.y))
            .then(a.z.total_cmp(&b.z))
    });
    let prototype = |position, entity, standing| Site {
        station: StationRef { sector, position },
        frame: None,
        entity,
        standing,
    };
    let resident = world.get_resource::<TestSector>().cloned();
    if let Some(resident) = resident.filter(|resident| resident.id == sector) {
        for station in resident.stations {
            if let Some(position) = world.get::<Position>(station) {
                let standing = world
                    .get::<StationHull>(station)
                    .is_none_or(|hull| hull.hull > 0.0);
                sites.push(prototype(position.0, Some(station), standing));
            }
        }
    } else if let Some(stored) = world
        .get_resource::<SectorStore>()
        .and_then(|store| store.sectors.get(&sector))
    {
        sites.extend(
            stored
                .stations
                .iter()
                .map(|station| prototype(station.position, None, station.hull.hull > 0.0)),
        );
    } else {
        sites.extend(
            station_positions(sector)
                .into_iter()
                .map(|position| prototype(position, None, true)),
        );
    }
    sites
}

pub(crate) fn resolve_station(world: &mut World, station: StationRef) -> Option<Site> {
    sites_of(world, station.sector)
        .into_iter()
        .find(|site| site.station.position == station.position)
}

/// Wie ein Befehl die Station `entity` nennt.
pub fn station_ref(world: &World, entity: Entity) -> Option<StationRef> {
    let position = world.get::<Position>(entity)?.0;
    let sector = match world.get::<Installation>(entity) {
        Some(installation) => installation.sector,
        None => {
            world.get::<Station>(entity)?;
            world.get_resource::<TestSector>()?.id
        }
    };
    Some(StationRef { sector, position })
}

/// Der zentrale Anflugpunkt der Station.
pub fn control_point(world: &mut World, station: StationRef) -> Option<Vec3> {
    resolve_station(world, station).map(|site| site.control_point())
}

/// Die Halteplätze, auf denen Schiffe auf einen Liegeplatz warten.
pub fn holding_points(
    world: &mut World,
    station: StationRef,
) -> Option<[Vec3; HOLDING_SLOTS as usize]> {
    resolve_station(world, station)
        .map(|site| std::array::from_fn(|slot| site.holding_point(slot as u8)))
}

/// Liegeplätze, die ein Pilot angesteuert hat: Schiffe mit Docks, deren
/// Befehle keinen Liegeplatz führen.
pub(crate) fn pilot_reservations(world: &mut World) -> Vec<Reservation> {
    let mut reservations = Vec::new();
    let mut ships = world.query::<(Entity, &Docks, &ShipState, Option<&ShipOrders>)>();
    for (_, docks, state, orders) in ships.iter(world) {
        if orders.is_some_and(|orders| orders.dock.is_some()) {
            continue;
        }
        for dock in &docks.sites {
            if dock.phase != DockPhase::Free {
                reservations.push(Reservation {
                    station: StationRef {
                        sector: dock.sector,
                        position: dock.position,
                    },
                    berth: dock.berth as u32,
                    class: state.class.id,
                    ship: 0,
                });
            }
        }
    }
    reservations
}

/// Ob die Räume zweier Liegeplätze derselben Station sich überschneiden.
fn collide(site: &Site, a: u32, a_class: ShipClassId, b: u32, b_class: ShipClassId) -> bool {
    if a == b {
        return true;
    }
    let Some(frame) = site.frame else {
        return false;
    };
    let overlap = |x: LocalAabb, y: LocalAabb| x.min.cmplt(y.max).all() && x.max.cmpgt(y.min).all();
    player_box(frame.kind, a as usize, a_class)
        .zip(player_box(frame.kind, b as usize, b_class))
        .is_some_and(|(x, y)| overlap(x, y))
}

/// Der nächste freie Liegeplatz für das Schiff `ship` bei `from`.
/// `containers` schließt Buchten aus: Außencontainer passen nicht durchs Tor.
#[allow(clippy::too_many_arguments)]
pub(crate) fn free_berth(
    world: &World,
    site: &Site,
    class: ShipClassId,
    ship: u32,
    from: Vec3,
    containers: bool,
    reservations: &[Reservation],
) -> Option<u32> {
    let built = site.dock_site().map_or_else(Vec::new, |dock| {
        let docks = Docks { sites: vec![dock] };
        blocked_by_construction(world, site.station.sector, class, &docks)
    });
    (0..site.berth_count())
        .filter(|&index| !built.contains(&(0, index as usize)))
        .filter_map(|index| Some((index, site.berth(index, class)?)))
        .filter(|(index, pose)| {
            !(pose.bay && containers)
                && !reservations.iter().any(|other| {
                    other.ship != ship
                        && other.station == site.station
                        && collide(site, *index, class, other.berth, other.class)
                })
        })
        .min_by(|a, b| {
            a.1.approach
                .distance_squared(from)
                .total_cmp(&b.1.approach.distance_squared(from))
        })
        .map(|(index, _)| index)
}

/// Liegeplätze von `docks`, als `(dock, berth)`, die befehligte Schiffe
/// belegen und ein Pilot deshalb nicht bekommt.
pub(crate) fn reserved_berths(
    world: &World,
    sector: u32,
    class: ShipClassId,
    docks: &Docks,
) -> Vec<(usize, usize)> {
    let reserved = |orders: &ShipOrders, class: ShipClassId| {
        let dock = orders.dock?;
        matches!(
            dock.stage,
            DockStage::Approach { .. }
                | DockStage::Entering { .. }
                | DockStage::Docked { .. }
                | DockStage::Leaving { .. }
        )
        .then_some((dock.station, dock.stage.berth()?, class))
    };
    let mut taken = world
        .iter_entities()
        .filter_map(|ship| reserved(ship.get::<ShipOrders>()?, ship.get::<ShipState>()?.class.id))
        .collect::<Vec<_>>();
    if let Some(store) = world.get_resource::<SectorStore>()
        && let Some(stored) = store.sectors.get(&sector)
    {
        taken.extend(
            stored
                .npcs
                .iter()
                .filter_map(|npc| reserved(npc.fleet.as_deref()?, npc.state.class.id)),
        );
    }
    let mut closed = Vec::new();
    for (station, berth, other) in taken {
        if station.sector != sector {
            continue;
        }
        for (index, dock) in docks.sites.iter().enumerate() {
            if dock.sector != sector || dock.position != station.position {
                continue;
            }
            let theirs = player_box(dock.kind, berth as usize, other);
            closed.extend(
                (0..dock.kind.berth_slots())
                    .filter(|&number| {
                        number == berth as usize
                            || player_box(dock.kind, number, class)
                                .zip(theirs)
                                .is_some_and(|(x, y)| {
                                    x.min.cmplt(y.max).all() && x.max.cmpgt(y.min).all()
                                })
                    })
                    .map(|number| (index, number)),
            );
        }
    }
    closed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::freight::native_size;
    use crate::haul_plan::{haul_plan, placed, ship_extent};
    use crate::haulers::HOME_FREIGHTERS;
    use crate::installation::spawn_installation;

    /// Room a waiting ship takes around its holding point.
    const WAITING: f32 = 30.0;

    fn around(point: Vec3) -> LocalAabb {
        LocalAabb::new(point - Vec3::splat(WAITING), point + Vec3::splat(WAITING))
    }

    fn overlaps(a: LocalAabb, b: LocalAabb) -> bool {
        a.min.cmplt(b.max).all() && a.max.cmpgt(b.min).all()
    }

    /// Where the freighters of a station halt, run in and queue, in station
    /// coordinates (`haulers`).
    fn freighter_room(kind: DockKind) -> Vec<LocalAabb> {
        let mut room = Vec::new();
        for class in HOME_FREIGHTERS {
            let size = native_size(class);
            let Some(plan) = haul_plan(kind, class, size) else {
                continue;
            };
            let extent = ship_extent(class, size);
            let halted = placed(extent, Vec3::ZERO, plan.yaw);
            // The straight run from the far point to the halt, and back.
            room.push(LocalAabb::new(
                plan.halt + halted.min,
                plan.far + halted.max,
            ));
            // Those waiting for the terminal stand beside the far point.
            let reach = extent.min.abs().max(extent.max.abs()).length();
            for ahead in 1..HOME_FREIGHTERS.len() {
                let at = plan.far + Vec3::X * ahead as f32 * (2.0 * reach + 20.0);
                room.push(LocalAabb::new(
                    at - Vec3::splat(reach),
                    at + Vec3::splat(reach),
                ));
            }
        }
        room
    }

    #[test]
    fn holding_places_stay_out_of_the_way_of_freighters_and_berths() {
        let mut failed = Vec::new();
        for kind in DockKind::ALL {
            let mut world = World::new();
            spawn_installation(&mut world, kind, 7, Vec3::ZERO, 0.0);
            let site = sites_of(&mut world, 7)[0];
            let mut room = freighter_room(kind);
            for index in 0..kind.berth_slots() {
                for class in HOME_FREIGHTERS {
                    room.extend(player_box(kind, index, class));
                }
            }
            let places = (0..HOLDING_SLOTS)
                .map(|slot| (format!("{slot}"), site.holding_point(slot)))
                .chain([("control".to_string(), site.control_point())]);
            for (name, point) in places {
                if room.iter().any(|&b| overlaps(around(point), b)) {
                    failed.push(format!("{kind:?} place {name} at {point}"));
                }
            }
        }
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }
}
