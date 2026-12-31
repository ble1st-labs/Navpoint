//! Frachtterminals (docs/station-design.md §12): Die Strahlen einer Station holen
//! jeden freien, ruhenden Container in ihrem Fangfeld in eine Zelle und geben ihn
//! auf Wunsch wieder aus.  Eingelagerte Container bleiben eigene Dinge mit
//! eigener Ladung.  Ware lässt sich zwischen ihnen, dem Laderaum eines dort
//! angedockten Schiffs und dem Stationsbestand umbuchen; Preise und Handel gibt
//! es noch nicht.

use std::collections::{BTreeMap, VecDeque};

use bevy_ecs::prelude::*;
use bevy_math::{Mat3, Vec3};

use crate::cargo::{
    CargoError, CargoHold, CargoStack, CargoTransferDirection, CargoTransferReceipt,
    StationPermissions, transfer_cargo_between,
};
use crate::containers::RELEASE_DISTANCE;
use crate::definitions::{CargoClassDefinition, LocalAabb};
use crate::docking::{DockKind, DockPhase, Docks};
use crate::freight::{FreightContainer, FreightLink, FreightSize, cargo_aboard, stow_cargo};
use crate::installation::{StationFrame, segment_hits_box, stations_in};
use crate::station_layout::Terminal;
use crate::tractor::{
    GripBox, Obstacle, StationTow, obstacles, station_emitters, station_grip, tow_by_station,
};
use crate::{ContainerPhase, Position, SimulationCommand, SimulationConfig, TestSector};

/// So schnell ziehen die Stationsstrahlen.
pub const TERMINAL_SPEED: f32 = 8.0;
/// So weit über das Feld hinaus fasst das Terminal zu: So weit treibt ein
/// abgeworfener Container.
pub const CATCH_MARGIN: f32 = RELEASE_DISTANCE;
/// Abstand der vier Kleincontainer von der Zellenmitte.
const QUARTER: f32 = 3.2;
/// Kleincontainer stehen so weit hinter der offenen Zellenfläche.
const FACE_GAP: f32 = 1.0;
/// So viele Zellen werden für einen neuen Container ausprobiert.
const TRIES: usize = 3;
/// Schrittweite und Schrittzahl der Probefahrt vor dem Annehmen.
const REHEARSAL_STEP: f32 = 2.0;
const REHEARSAL_STEPS: usize = 200;
/// Ticks bis zum nächsten Versuch an einem Container, den keine Probefahrt
/// ans Ziel gebracht hat.
const RETRY_TICKS: u32 = 60;

/// Container, für die gerade keine Probefahrt ans Ziel kommt: Lage beim Versuch
/// und Wartezeit.  Nur ein Zwischenspeicher.
#[derive(Resource, Debug, Default)]
struct Refused(BTreeMap<u32, (Vec3, u32)>);

/// Die Wege der gehaltenen Container, wie die Probefahrt sie gefunden hat, in
/// Stationskoordinaten.  Nur ein Zwischenspeicher; nach dem Laden wird neu
/// probiert.
#[derive(Resource, Debug, Default)]
struct Paths(BTreeMap<u32, VecDeque<Vec3>>);

/// Ein Platz in der Zellenwand der Station `station` im Sektor des Containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSlot {
    pub station: DockKind,
    pub cell: u8,
    /// Viertel der Zelle für Kleincontainer (0..4); Großcontainer: 0.
    pub quarter: u8,
}

// ---------------------------------------------------------------------------
// Geometry, in station coordinates
// ---------------------------------------------------------------------------

/// Wo das Terminal Container annimmt und Schiffe bedient.
pub fn terminal_zone(terminal: &Terminal) -> LocalAabb {
    let half = terminal.field * 0.5;
    let (mut low, mut high) = (terminal.at.y - half.y, terminal.at.y + half.y);
    // Mehrreihige Zellenwände ragen über das Feld hinaus.
    for cell in terminal.cells {
        low = low.min(cell.centre.y - 7.0);
        high = high.max(cell.centre.y + 7.0);
    }
    let margin = CATCH_MARGIN;
    LocalAabb::new(
        Vec3::new(terminal.at.x - half.x - margin, low - margin, terminal.at.z),
        Vec3::new(
            terminal.at.x + half.x + margin,
            high + margin,
            terminal.at.z + terminal.field.z + margin,
        ),
    )
}

pub(crate) fn inside(b: &LocalAabb, p: Vec3) -> bool {
    p.cmpge(b.min).all() && p.cmple(b.max).all()
}

/// Quadermitte eines eingelagerten Containers.
pub fn stored_centre(terminal: &Terminal, slot: CellSlot, size: FreightSize) -> Option<Vec3> {
    let cell = terminal.cells.get(usize::from(slot.cell))?;
    Some(match size {
        FreightSize::Large => cell.centre,
        FreightSize::Small => {
            let x = if slot.quarter & 1 == 0 {
                -QUARTER
            } else {
                QUARTER
            };
            let y = if slot.quarter & 2 == 0 {
                -QUARTER
            } else {
                QUARTER
            };
            let z = terminal.at.z - FACE_GAP - size.shape().half.z;
            Vec3::new(cell.centre.x + x, cell.centre.y + y, z)
        }
    })
}

/// Ausgabepunkt gerade vor dem Platz `home`.
pub fn delivery_point(terminal: &Terminal, home: Vec3) -> Vec3 {
    let out = (terminal.field.z * 0.6).clamp(30.0, 60.0);
    Vec3::new(home.x, home.y, terminal.at.z + out)
}

/// Vor dieser Ebene wird quer gefahren, dahinter gerade ein- und ausgeschoben.
fn staging_z(terminal: &Terminal, slot: CellSlot, size: FreightSize) -> f32 {
    let mouth = terminal
        .cells
        .get(usize::from(slot.cell))
        .map_or(terminal.at.z, |cell| cell.mouth.z);
    mouth.max(terminal.at.z + size.shape().half.z + 1.0)
}

/// Die Hüllen rund um das Terminal, um die halben Maße des bewegten Quaders
/// vergrößert: Seine Mitte darf sie nicht kreuzen.
pub(crate) struct Walls {
    pub(crate) boxes: Vec<LocalAabb>,
    /// Ecken um fremde Hüllen, als Wegpunkte.
    pub(crate) corners: Vec<Vec3>,
}

impl Walls {
    fn new(station: &StationFrame, others: &[Obstacle], half: Vec3) -> Self {
        // Flächen dürfen sich berühren.
        let grown = |min: Vec3, max: Vec3| {
            LocalAabb::new(
                min - half + Vec3::splat(1e-3),
                max + half - Vec3::splat(1e-3),
            )
        };
        let mut boxes = station
            .hull()
            .iter()
            .map(|b| grown(b.min, b.max))
            .collect::<Vec<_>>();
        let mut corners = Vec::new();
        let inverse = station.rotation().inverse();
        for other in others {
            if other.position.distance(station.position) > station.radius + other.radius {
                continue;
            }
            let turn = inverse * other.rotation;
            let extent = Mat3::from_quat(turn);
            let extent = Mat3::from_cols(
                extent.x_axis.abs(),
                extent.y_axis.abs(),
                extent.z_axis.abs(),
            );
            let origin = station.local(other.position);
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for b in other.hull {
                let centre = origin + turn * ((b.min + b.max) * 0.5);
                let size = extent * ((b.max - b.min) * 0.5);
                let wall = grown(centre - size, centre + size);
                low = low.min(wall.min);
                high = high.max(wall.max);
                boxes.push(wall);
            }
            if !other.hull.is_empty() {
                let (low, high) = (low - Vec3::splat(0.5), high + Vec3::splat(0.5));
                corners.extend((0..8_u32).map(|i| {
                    let pick = |bit: u32, axis: usize| {
                        if i & bit == 0 { low[axis] } else { high[axis] }
                    };
                    Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2))
                }));
            }
        }
        Self { boxes, corners }
    }

    pub(crate) fn clear(&self, from: Vec3, to: Vec3) -> bool {
        !self.boxes.iter().any(|&b| segment_hits_box(from, to, b))
    }

    /// Nächster Punkt des kürzesten freien Wegs von `from` nach `goal`: das
    /// Ziel selbst oder ein Umweg.  `None`, wenn alles verstellt ist.
    pub(crate) fn waypoint(
        &self,
        terminal: &Terminal,
        half: Vec3,
        from: Vec3,
        goal: Vec3,
    ) -> Option<Vec3> {
        if self.clear(from, goal) {
            return Some(goal);
        }
        let zone = terminal_zone(terminal);
        let stage = terminal.at.z + half.z + 2.0;
        let far = zone.max.z + half.z;
        // Zwischen den Gabelzinken.
        let lane = terminal.field.x * 0.5 - half.x - 1.0;
        let x_in = from.x.clamp(terminal.at.x - lane, terminal.at.x + lane);
        let mut nodes = vec![
            from,
            goal,
            Vec3::new(from.x, from.y, stage),
            Vec3::new(from.x, from.y, far),
            Vec3::new(goal.x, goal.y, far),
            Vec3::new(x_in, from.y, from.z),
            Vec3::new(x_in, from.y, stage),
            Vec3::new(x_in, goal.y, stage),
        ];
        for y in [zone.min.y - half.y, zone.max.y + half.y] {
            nodes.push(Vec3::new(from.x, y, from.z));
            nodes.push(Vec3::new(from.x, y, stage));
            nodes.push(Vec3::new(goal.x, y, stage));
        }
        nodes.extend(&self.corners);
        // Dijkstra vom Start aus; Sichtlinien werden erst bei Bedarf geprüft.
        let mut length = vec![f32::MAX; nodes.len()];
        let mut previous = vec![0; nodes.len()];
        let mut done = vec![false; nodes.len()];
        length[0] = 0.0;
        while let Some(here) = (0..nodes.len())
            .filter(|&i| !done[i] && length[i] < f32::MAX)
            .min_by(|&a, &b| length[a].total_cmp(&length[b]))
        {
            if here == 1 {
                break;
            }
            done[here] = true;
            for next in 0..nodes.len() {
                let total = length[here] + nodes[here].distance(nodes[next]);
                if !done[next] && total < length[next] && self.clear(nodes[here], nodes[next]) {
                    length[next] = total;
                    previous[next] = here;
                }
            }
        }
        if length[1] == f32::MAX {
            return None;
        }
        let mut path = vec![1];
        while let Some(&last) = path.last().filter(|&&last| last != 0) {
            path.push(previous[last]);
        }
        path.iter()
            .rev()
            .map(|&index| nodes[index])
            .find(|point| point.distance(from) > 0.05)
    }
}

/// Quadermitte eines Containers an der Station, in Stationskoordinaten.
fn local_centre(station: &StationFrame, container: &FreightContainer) -> Vec3 {
    let offset = station.rotation() * container.size.shape().offset;
    station.local(container.unit.position + offset)
}

/// Die nächste Station dieser Art; an ihr hängt ein Container mit einem Platz
/// dieser Art.
pub(crate) fn station_of(
    stations: &[StationFrame],
    kind: DockKind,
    at: Vec3,
) -> Option<&StationFrame> {
    stations
        .iter()
        .filter(|station| station.kind == kind)
        .min_by(|a, b| {
            a.position
                .distance_squared(at)
                .total_cmp(&b.position.distance_squared(at))
        })
}

/// Alle Container des Sektors, nach Nummer.
pub(crate) fn containers_in(world: &mut World, sector: u32) -> Vec<(Entity, FreightContainer)> {
    let mut found = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .filter(|(_, container)| container.sector == sector)
        .map(|(entity, container)| (entity, container.clone()))
        .collect::<Vec<_>>();
    found.sort_by_key(|(_, container)| container.id);
    found
}

/// Die Container, die zum Terminal von `station` gehören, in Zellen oder in
/// Bewegung.
pub fn terminal_containers(
    world: &mut World,
    station: &StationFrame,
) -> Vec<(Entity, FreightContainer)> {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return Vec::new();
    };
    let stations = stations_in(world, sector);
    let mut found = containers_in(world, sector);
    found.retain(|(_, container)| {
        container.link.slot().is_some_and(|slot| {
            station_of(&stations, slot.station, container.unit.position)
                .is_some_and(|owner| owner.entity == station.entity)
        })
    });
    found
}

/// Ziehende Strahlen dieser Liste; höchstens `Terminal::emitters`.
fn moving(held: &[(Entity, FreightContainer)]) -> usize {
    held.iter()
        .filter(|(_, c)| {
            matches!(
                c.link,
                FreightLink::Stowing(_) | FreightLink::HandingOut { .. }
            )
        })
        .count()
}

/// Die Station, in deren Fangfeld `point` liegt.
pub fn terminal_station_at(world: &mut World, point: Vec3) -> Option<StationFrame> {
    let sector = world.get_resource::<TestSector>()?.id;
    stations_in(world, sector).into_iter().find(|station| {
        station
            .kind
            .spec()
            .terminal
            .is_some_and(|terminal| inside(&terminal_zone(&terminal), station.local(point)))
    })
}

/// Ob `ship` an einem Kai oder in einer Bucht dieser Station liegt.
pub fn is_docked_at(world: &World, ship: Entity, station: &StationFrame) -> bool {
    let sector = world
        .get_resource::<TestSector>()
        .map_or(u32::MAX, |sector| sector.id);
    world
        .get::<Docks>(ship)
        .and_then(Docks::active)
        .is_some_and(|site| {
            site.phase == DockPhase::Docked
                && site.sector == sector
                && site.kind == station.kind
                && site.position == station.position
        })
}

// ---------------------------------------------------------------------------
// Moving containers
// ---------------------------------------------------------------------------

/// Wohin die Strahlen den Quader mit der Mitte `centre` auf dem Weg von oder
/// zu seinem Platz `home` ziehen dürfen, das Beste zuerst; alles in
/// Stationskoordinaten.
fn route(
    walls: &Walls,
    terminal: &Terminal,
    size: FreightSize,
    slot: CellSlot,
    centre: Vec3,
    leaving: bool,
) -> Vec<Vec3> {
    let Some(home) = stored_centre(terminal, slot, size) else {
        return Vec::new();
    };
    let half = size.shape().half;
    let in_lane = (centre.truncate() - home.truncate()).length() < 0.05;
    let goal = if leaving {
        delivery_point(terminal, home)
    } else if in_lane {
        home
    } else {
        Vec3::new(home.x, home.y, staging_z(terminal, slot, size))
    };
    let mut goals = Vec::new();
    goals.extend(walls.waypoint(terminal, half, centre, goal));
    // Verliert der gerade Weg den Griff, geht es Achse für Achse weiter.
    for axis in [2, 0, 1] {
        let mut point = centre;
        point[axis] = goal[axis];
        if point.distance(centre) > 0.05 && walls.clear(centre, point) {
            goals.push(point);
        }
    }
    goals
}

/// Was die Strahlen einer Station für einen Container wissen müssen.
pub(crate) struct Reach<'a> {
    station: &'a StationFrame,
    terminal: &'a Terminal,
    emitters: Vec<(Vec3, Vec3)>,
    others: Vec<Obstacle>,
    walls: Walls,
    size: FreightSize,
}

impl<'a> Reach<'a> {
    pub(crate) fn new(
        world: &mut World,
        station: &'a StationFrame,
        terminal: &'a Terminal,
        entity: Entity,
        size: FreightSize,
    ) -> Self {
        let others = obstacles(world, &[station.entity, entity]);
        Self {
            station,
            terminal,
            emitters: station_emitters(station),
            walls: Walls::new(station, &others, size.shape().half),
            others,
            size,
        }
    }

    fn grips(&self, centre: Vec3) -> bool {
        let object = GripBox {
            centre: self.station.world(centre),
            rotation: self.station.rotation(),
            half: self.size.shape().half,
        };
        station_grip(self.station, &self.emitters, &self.others, &[], &object).is_some()
    }

    /// Der Weg mit durchgehendem Griff von `from` in den Platz `slot` oder,
    /// mit `leaving`, hinaus zum Ausgabepunkt.
    pub(crate) fn rehearse(
        &self,
        slot: CellSlot,
        from: Vec3,
        leaving: bool,
    ) -> Option<VecDeque<Vec3>> {
        let home = stored_centre(self.terminal, slot, self.size)?;
        let target = if leaving {
            delivery_point(self.terminal, home)
        } else {
            home
        };
        let mut centre = from;
        let mut path = VecDeque::new();
        if !self.grips(centre) {
            return None;
        }
        for _ in 0..REHEARSAL_STEPS {
            if centre.distance(target) < 0.02 {
                return Some(path);
            }
            centre = route(&self.walls, self.terminal, self.size, slot, centre, leaving)
                .into_iter()
                .map(|goal| {
                    let step = goal - centre;
                    if step.length() <= REHEARSAL_STEP {
                        goal
                    } else {
                        centre + step.normalize() * REHEARSAL_STEP
                    }
                })
                .find(|&next| self.grips(next))?;
            path.push_back(centre);
        }
        None
    }
}

// ---------------------------------------------------------------------------
// One tick
// ---------------------------------------------------------------------------

/// Ein Tick der Strahlen an einem Container mit Platz.  `false` ohne
/// Vierpunktgriff: Dann bleibt alles, wie es ist.
fn haul(
    world: &mut World,
    station: &StationFrame,
    terminal: &Terminal,
    entity: Entity,
    container: &mut FreightContainer,
    delta: f32,
) -> bool {
    let (slot, to, leaving) = match container.link {
        FreightLink::Stowing(slot) => (slot, None, false),
        FreightLink::HandingOut { slot, to } => (slot, to, true),
        _ => return false,
    };
    let Some(home) = stored_centre(terminal, slot, container.size) else {
        return false;
    };
    let shape = container.size.shape();
    let rotation = station.rotation();
    let centre = local_centre(station, container);
    let target = if leaving {
        delivery_point(terminal, home)
    } else {
        home
    };
    let reach = Reach::new(world, station, terminal, entity, container.size);
    let mut path = world
        .resource_mut::<Paths>()
        .0
        .remove(&container.id)
        .unwrap_or_default();
    while path
        .front()
        .is_some_and(|point| point.distance(centre) < 0.02)
    {
        path.pop_front();
    }
    // Ein neuer Weg nach dem Laden, mit neuem Ziel oder wenn etwas im Weg steht.
    let lost = path.back().is_none_or(|end| end.distance(target) >= 0.02)
        || path
            .front()
            .is_none_or(|&point| !reach.walls.clear(centre, point));
    if lost
        && centre.distance(target) >= 0.02
        && !world.resource::<Refused>().0.contains_key(&container.id)
    {
        match reach.rehearse(slot, centre, leaving) {
            Some(found) => path = found,
            None => {
                path.clear();
                let wait = (container.unit.position, RETRY_TICKS);
                world.resource_mut::<Refused>().0.insert(container.id, wait);
            }
        }
    }
    // Der nächste Schritt; sonst, über eine schmale Lücke ohne Griff, gleich
    // der nächste erprobte Punkt.
    let goals = path.front().map(|&point| {
        let step = point - centre;
        let fine = TERMINAL_SPEED * delta;
        let near = if step.length() <= fine {
            point
        } else {
            centre + step.normalize() * fine
        };
        [station.world(near), station.world(point)]
    });
    let Some(moved) = tow_by_station(
        world,
        station,
        StationTow {
            object: entity,
            object_box: shape.at(container.unit.position, rotation),
            goals: goals.as_ref().map_or(&[], |goals| goals.as_slice()),
            reach: REHEARSAL_STEP,
            closed: &[],
        },
    ) else {
        return false;
    };
    let arrived = station.local(moved).distance(target) < 0.02;
    let moved = if arrived {
        station.world(target)
    } else {
        moved
    };
    container.unit.position = moved - rotation * shape.offset;
    container.unit.phase = ContainerPhase::Floating;
    if !arrived {
        world.resource_mut::<Paths>().0.insert(container.id, path);
    } else if leaving {
        container.link = FreightLink::Offered;
        if let Some(ship) = to {
            world.entity_mut(entity).insert(container.clone());
            if crate::freight::hand_to_ship(world, ship, entity)
                && let Some(taken) = world.get::<FreightContainer>(entity)
            {
                *container = taken.clone();
            }
        }
    } else {
        container.link = FreightLink::Stored(slot);
    }
    true
}

/// Freie Plätze für einen Container bei `from`, die besten zuerst: angebrochene
/// Zellen vor leeren, dann die nächste.
pub(crate) fn free_slots(
    kind: DockKind,
    terminal: &Terminal,
    held: &[(Entity, FreightContainer)],
    waiting: &[(Vec3, Vec3)],
    size: FreightSize,
    from: Vec3,
) -> Vec<CellSlot> {
    let mut slots = Vec::new();
    for (index, cell) in terminal.cells.iter().enumerate() {
        let inside = held
            .iter()
            .filter_map(|(_, c)| Some((c.link.slot()?, c.size)))
            .filter(|(slot, _)| usize::from(slot.cell) == index)
            .collect::<Vec<_>>();
        if inside.iter().any(|&(_, other)| other == FreightSize::Large)
            || (size == FreightSize::Large && !inside.is_empty())
        {
            continue;
        }
        let quarters = if size == FreightSize::Large { 1 } else { 4 };
        let free = (0..quarters).find_map(|quarter| {
            let slot = CellSlot {
                station: kind,
                cell: index as u8,
                quarter,
            };
            let home = stored_centre(terminal, slot, size)?;
            // Nicht durch einen Container, der vor dem Platz wartet.
            let half = size.shape().half;
            let blocked = waiting.iter().any(|&(centre, other)| {
                (centre.x - home.x).abs() < half.x + other.x
                    && (centre.y - home.y).abs() < half.y + other.y
                    && centre.z < delivery_point(terminal, home).z + other.z
            });
            (!inside.iter().any(|(s, _)| s.quarter == quarter) && !blocked).then_some(slot)
        });
        if let Some(slot) = free {
            let distance = cell.mouth.distance(from);
            slots.push((inside.is_empty(), distance, index, slot));
        }
    }
    slots.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    slots.into_iter().map(|(.., slot)| slot).collect()
}

/// Ein Tick aller Terminals des Sektors: gehaltene Container weiterziehen,
/// dann freie aus dem Fangfeld annehmen.
pub(crate) fn update_terminals(world: &mut World, config: SimulationConfig) {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    let stations = stations_in(world, sector);
    if !stations.iter().any(|s| s.kind.spec().terminal.is_some()) {
        return;
    }
    let delta = config.fixed_delta_seconds;
    world.init_resource::<Paths>();
    world.init_resource::<Refused>();
    world.resource_mut::<Refused>().0.retain(|_, (_, wait)| {
        *wait -= 1;
        *wait > 0
    });
    let all = containers_in(world, sector);
    let claimed = crate::haulers::claimed(world);
    for station in &stations {
        let Some(terminal) = station.kind.spec().terminal else {
            continue;
        };
        // Stationen stehen weit auseinander: Kein Container betrifft zwei.
        let zone = terminal_zone(&terminal);
        let mut held = Vec::new();
        let mut waiting = Vec::new();
        let mut free = Vec::new();
        for (entity, container) in &all {
            let entity = *entity;
            match container.link.slot() {
                Some(slot) => {
                    if station_of(&stations, slot.station, container.unit.position)
                        .is_some_and(|owner| owner.entity == station.entity)
                    {
                        held.push((entity, container.clone()));
                    }
                }
                None if container.link.is_free() => {
                    let centre = local_centre(station, container);
                    if !inside(&zone, centre) {
                        continue;
                    }
                    waiting.push((centre, container.size.shape().half));
                    if container.link == FreightLink::Free
                        && container.unit.phase == ContainerPhase::Floating
                    {
                        free.push((centre.distance(terminal.at), entity, container.clone()));
                    }
                }
                None => {}
            }
        }

        // What a freighter exchanges takes beams, too; it moves it itself.
        let mut active = held.iter().filter(|(_, c)| claimed.contains(&c.id)).count();
        for (entity, container) in &mut held {
            if claimed.contains(&container.id) {
                continue;
            }
            if active >= terminal.emitters {
                break;
            }
            if matches!(
                container.link,
                FreightLink::Stowing(_) | FreightLink::HandingOut { .. }
            ) {
                active += 1;
                haul(world, station, &terminal, *entity, container, delta);
                world.entity_mut(*entity).insert(container.clone());
            }
        }

        free.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.id.cmp(&b.2.id)));
        for (_, entity, mut container) in free {
            if active >= terminal.emitters {
                break;
            }
            let centre = local_centre(station, &container);
            let refused = world.resource::<Refused>().0.get(&container.id);
            if refused.is_some_and(|&(at, _)| at == container.unit.position) {
                continue;
            }
            let reach = Reach::new(world, station, &terminal, entity, container.size);
            // Was in einer Hülle steckt, wird nicht angefasst.
            if !reach.walls.clear(centre, centre) {
                continue;
            }
            // Die eigene Lage zählt nicht als Hindernis.
            let waiting = waiting
                .iter()
                .copied()
                .filter(|&(other, _)| other.distance(centre) > 1e-3)
                .collect::<Vec<_>>();
            let slots = free_slots(
                station.kind,
                &terminal,
                &held,
                &waiting,
                container.size,
                centre,
            );
            if slots.is_empty() {
                continue;
            }
            let found = slots
                .into_iter()
                .take(TRIES)
                .find_map(|slot| Some((slot, reach.rehearse(slot, centre, false)?)));
            let Some((slot, path)) = found else {
                let wait = (container.unit.position, RETRY_TICKS);
                world.resource_mut::<Refused>().0.insert(container.id, wait);
                continue;
            };
            world.resource_mut::<Paths>().0.insert(container.id, path);
            container.link = FreightLink::Stowing(slot);
            if haul(world, station, &terminal, entity, &mut container, delta) {
                active += 1;
                world.entity_mut(entity).insert(container.clone());
                held.push((entity, container));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Handing out
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalError {
    /// Keinen Container mit dieser Nummer gibt es im Sektor.
    UnknownContainer,
    /// Er steht in keiner Zelle.
    NotStored,
    /// Das Schiff ist weder im Fangfeld noch an der Station angedockt.
    NotAtStation,
    /// Umbuchen geht nur an der Station angedockt.
    NotDocked,
    /// Alle Strahlen des Terminals ziehen schon.
    BeamsBusy,
    /// Kein eingelagerter Container passt zu dem, was verlangt wurde.
    NothingSuitable,
    Cargo(CargoError),
}

impl From<CargoError> for TerminalError {
    fn from(error: CargoError) -> Self {
        Self::Cargo(error)
    }
}

/// Container `id` in seiner Zelle und die Station, der er dort gehört.
fn stored(
    world: &mut World,
    id: u32,
) -> Result<(Entity, FreightContainer, CellSlot, StationFrame), TerminalError> {
    let sector = world
        .get_resource::<TestSector>()
        .ok_or(TerminalError::UnknownContainer)?
        .id;
    let (entity, container) = containers_in(world, sector)
        .into_iter()
        .find(|(_, container)| container.id == id)
        .ok_or(TerminalError::UnknownContainer)?;
    let FreightLink::Stored(slot) = container.link else {
        return Err(TerminalError::NotStored);
    };
    let stations = stations_in(world, sector);
    let station = *station_of(&stations, slot.station, container.unit.position)
        .ok_or(TerminalError::NotStored)?;
    Ok((entity, container, slot, station))
}

fn beams_free(world: &mut World, station: &StationFrame) -> bool {
    let emitters = station
        .kind
        .spec()
        .terminal
        .map_or(0, |terminal| terminal.emitters);
    moving(&terminal_containers(world, station)) < emitters
}

/// Den eingelagerten Container `id` an den Ausgabepunkt schieben lassen.  Mit
/// `to` holt ihn dieses Schiff dort ab, sonst wartet er.
pub(crate) fn start_hand_out(
    world: &mut World,
    ship: Entity,
    id: u32,
    to: Option<Entity>,
) -> Result<(), TerminalError> {
    let (entity, mut container, slot, station) = stored(world, id)?;
    let near = world.get::<Position>(ship).is_some_and(|position| {
        station
            .kind
            .spec()
            .terminal
            .is_some_and(|t| inside(&terminal_zone(&t), station.local(position.0)))
    });
    if !near && !is_docked_at(world, ship, &station) {
        return Err(TerminalError::NotAtStation);
    }
    if !beams_free(world, &station) {
        return Err(TerminalError::BeamsBusy);
    }
    container.link = FreightLink::HandingOut { slot, to };
    world.entity_mut(entity).insert(container);
    Ok(())
}

/// Ausgabe für `ship`: Der Container wartet danach am Ausgabepunkt, bis ihn ein
/// Schiff mit dem Traktorstrahl holt.
pub fn hand_out_container(world: &mut World, ship: Entity, id: u32) -> Result<(), TerminalError> {
    start_hand_out(world, ship, id, None)
}

/// Ein Schiff im Fangfeld, das holen will und nichts Freies findet, bekommt
/// einen eingelagerten Container: erst die eigene Größe, dann den nächsten.
pub(crate) fn hand_out_for(world: &mut World, ship: Entity, fits: impl Fn(FreightSize) -> bool) {
    let (Some(position), Some(native)) = (
        world.get::<Position>(ship).map(|position| position.0),
        world
            .get::<crate::ShipState>(ship)
            .map(|state| crate::freight::native_size(state.class.id)),
    ) else {
        return;
    };
    let Some(station) = terminal_station_at(world, position) else {
        return;
    };
    let mut held = terminal_containers(world, &station);
    if held
        .iter()
        .any(|(_, c)| matches!(c.link, FreightLink::HandingOut { to: Some(to), .. } if to == ship))
    {
        return;
    }
    held.retain(|(_, c)| matches!(c.link, FreightLink::Stored(_)) && fits(c.size));
    let best = held.iter().min_by(|(_, a), (_, b)| {
        let rank = |c: &FreightContainer| (c.size != native, c.unit.position.distance(position));
        let (a_rank, b_rank) = (rank(a), rank(b));
        a_rank
            .0
            .cmp(&b_rank.0)
            .then(a_rank.1.total_cmp(&b_rank.1))
            .then(a.id.cmp(&b.id))
    });
    if let Some(id) = best.map(|(_, c)| c.id) {
        // Belegte Strahlen: beim nächsten Versuch.
        let _ = start_hand_out(world, ship, id, Some(ship));
    }
}

// ---------------------------------------------------------------------------
// What the controls ask for
// ---------------------------------------------------------------------------

/// Das Terminal, das `ship` gerade bedienen kann: an dessen Station es
/// angedockt ist, sonst in dessen Fangfeld es liegt.
pub fn terminal_for(world: &mut World, ship: Entity) -> Option<StationFrame> {
    let sector = world.get_resource::<TestSector>()?.id;
    let position = world.get::<Position>(ship)?.0;
    stations_in(world, sector)
        .into_iter()
        .find(|station| {
            station.kind.spec().terminal.is_some() && is_docked_at(world, ship, station)
        })
        .or_else(|| terminal_station_at(world, position))
}

/// Die eingelagerten Container von `station`, nach Nummer.
pub fn stored_containers(world: &mut World, station: &StationFrame) -> Vec<FreightContainer> {
    terminal_containers(world, station)
        .into_iter()
        .map(|(_, container)| container)
        .filter(|container| matches!(container.link, FreightLink::Stored(_)))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalAction {
    /// Einen eingelagerten Container ausgeben lassen.
    HandOut,
    /// Ware aus dem Schiff in einen Container umbuchen.
    Fill,
    /// Ware aus einem Container ins Schiff umbuchen.
    Empty,
}

/// Die Befehle, für die eine Bedientaste steht.  Ausgegeben wird zuerst die
/// eigene Größe; gefüllt und geleert wird der erste Container nach Nummer, bei
/// dem sich etwas bewegen lässt.
pub fn terminal_commands(
    world: &mut World,
    ship: Entity,
    action: TerminalAction,
) -> Result<Vec<SimulationCommand>, TerminalError> {
    let station = terminal_for(world, ship).ok_or(TerminalError::NotAtStation)?;
    let mut stored = stored_containers(world, &station);
    if action == TerminalAction::HandOut {
        let native = world
            .get::<crate::ShipState>(ship)
            .map(|state| crate::freight::native_size(state.class.id));
        stored.sort_by_key(|container| (Some(container.size) != native, container.id));
        let first = stored.first().ok_or(TerminalError::NothingSuitable)?;
        return Ok(vec![SimulationCommand::HandOutContainer {
            ship,
            container: first.id,
        }]);
    }
    if !is_docked_at(world, ship, &station) {
        return Err(TerminalError::NotDocked);
    }
    let aboard = cargo_aboard(world, ship).ok_or(CargoError::MissingInventory)?;
    for container in stored {
        let (plan, direction) = if action == TerminalAction::Fill {
            let inside = container_hold(&container);
            (
                transfer_plan(&aboard.stacks, &inside),
                CargoTransferDirection::Unload,
            )
        } else {
            (
                transfer_plan(&container.unit.cargo, &aboard),
                CargoTransferDirection::Load,
            )
        };
        if plan.is_empty() {
            continue;
        }
        return Ok(plan
            .into_iter()
            .map(|stack| SimulationCommand::ContainerTransfer {
                ship,
                container: container.id,
                class: stack.class,
                quantity: stack.quantity,
                direction,
            })
            .collect());
    }
    Err(TerminalError::NothingSuitable)
}

/// Das Schiff will doch nicht: Was für es unterwegs ist, wartet dann am
/// Ausgabepunkt.  `true`, wenn etwas unterwegs war.
pub(crate) fn cancel_hand_out(world: &mut World, ship: Entity) -> bool {
    let mut cancelled = false;
    let mut containers = world.query::<&mut FreightContainer>();
    for mut container in containers.iter_mut(world) {
        if let FreightLink::HandingOut { slot, to } = container.link
            && to == Some(ship)
        {
            container.link = FreightLink::HandingOut { slot, to: None };
            cancelled = true;
        }
    }
    cancelled
}

// ---------------------------------------------------------------------------
// Filling and emptying
// ---------------------------------------------------------------------------

/// Der Inhalt eines Containers als Laderaum.
pub fn container_hold(container: &FreightContainer) -> CargoHold {
    let mut hold = CargoHold::new(container.size.volume(), f32::INFINITY);
    hold.stacks.clone_from(&container.unit.cargo);
    hold.volume_capacity = hold.volume_capacity.max(hold.used_volume());
    hold
}

/// Was von `from` noch nach `to` passt, in der Reihenfolge der Stapel: ganze
/// Stapel oder ganze Einheiten.
pub fn transfer_plan(from: &[CargoStack], to: &CargoHold) -> Vec<CargoStack> {
    let mut after = to.clone();
    from.iter()
        .filter_map(|stack| {
            let room = (after.remaining_volume() / stack.class.unit_volume)
                .min(after.remaining_mass() / stack.class.unit_mass);
            let mut amount = if stack.quantity <= room {
                stack.quantity
            } else {
                room.floor()
            };
            if amount > 0.0 && after.add(stack.class, amount).is_err() {
                amount = (amount - 1.0).floor();
                after.add(stack.class, amount).ok()?;
            }
            (amount > 0.0).then(|| CargoStack::new(stack.class, amount))
        })
        .collect()
}

/// Ware zwischen dem Laderaum eines angedockten Schiffs (Rumpf und angedockte
/// Container) und dem eingelagerten Container `id` umbuchen: `Load` ins Schiff,
/// `Unload` in den Container.
pub fn transfer_container_cargo(
    world: &mut World,
    ship: Entity,
    id: u32,
    class: &'static CargoClassDefinition,
    quantity: f32,
    direction: CargoTransferDirection,
) -> Result<CargoTransferReceipt, TerminalError> {
    let (entity, mut container, _, station) = stored(world, id)?;
    if !is_docked_at(world, ship, &station) {
        return Err(TerminalError::NotDocked);
    }
    let mut aboard = cargo_aboard(world, ship).ok_or(CargoError::MissingInventory)?;
    let mut inside = container_hold(&container);
    let receipt = transfer_cargo_between(
        &mut aboard,
        &mut inside,
        class,
        quantity,
        direction,
        &StationPermissions::default(),
    )?;
    stow_cargo(world, ship, &aboard);
    container.unit.cargo = inside.stacks;
    world.entity_mut(entity).insert(container);
    Ok(receipt)
}

/// Der Warenbestand der Stationen mit Terminal, je Sektor und Art.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct TerminalStocks {
    /// Schlüssel: Sektor und Index in [`DockKind::ALL`].
    pub stocks: BTreeMap<(u32, usize), Vec<CargoStack>>,
}

impl TerminalStocks {
    pub fn key(sector: u32, kind: DockKind) -> (u32, usize) {
        let index = DockKind::ALL.iter().position(|&other| other == kind);
        (sector, index.unwrap_or_default())
    }

    pub fn of(&self, sector: u32, kind: DockKind) -> &[CargoStack] {
        self.stocks
            .get(&Self::key(sector, kind))
            .map_or(&[], Vec::as_slice)
    }

    /// Whole units of `class` in the stock of this station.
    pub fn units(&self, sector: u32, kind: DockKind, class: &CargoClassDefinition) -> u32 {
        self.of(sector, kind)
            .iter()
            .filter(|stack| stack.class.id == class.id)
            .map(|stack| stack.quantity)
            .sum::<f32>()
            .floor() as u32
    }

    /// Put `units` into the stock of this station.
    pub fn put(
        &mut self,
        sector: u32,
        kind: DockKind,
        class: &'static CargoClassDefinition,
        units: u32,
    ) {
        if units == 0 {
            return;
        }
        let stacks = self.stocks.entry(Self::key(sector, kind)).or_default();
        match stacks.iter_mut().find(|stack| stack.class.id == class.id) {
            Some(stack) => stack.quantity += units as f32,
            None => stacks.push(CargoStack::new(class, units as f32)),
        }
    }

    /// Take up to `units` whole units out of the stock of this station and
    /// return how many it were.
    pub fn take(
        &mut self,
        sector: u32,
        kind: DockKind,
        class: &CargoClassDefinition,
        units: u32,
    ) -> u32 {
        let taken = self.units(sector, kind, class).min(units);
        if taken == 0 {
            return 0;
        }
        let key = Self::key(sector, kind);
        let Some(stacks) = self.stocks.get_mut(&key) else {
            return 0;
        };
        let mut left = taken as f32;
        for stack in stacks.iter_mut().filter(|stack| stack.class.id == class.id) {
            let part = stack.quantity.min(left);
            stack.quantity -= part;
            left -= part;
        }
        stacks.retain(|stack| stack.quantity > 0.0);
        if stacks.is_empty() {
            self.stocks.remove(&key);
        }
        taken
    }
}

/// Ware zwischen dem Container `id` und dem Bestand seiner Station umbuchen:
/// `Load` in den Container, `Unload` in den Bestand.
fn transfer_with_stock(
    world: &mut World,
    id: u32,
    class: &'static CargoClassDefinition,
    quantity: f32,
    direction: CargoTransferDirection,
) -> Result<CargoTransferReceipt, TerminalError> {
    let (entity, mut container, _, station) = stored(world, id)?;
    let key = TerminalStocks::key(container.sector, station.kind);
    let mut stock = CargoHold::unlimited();
    if let Some(stacks) = world
        .get_resource_or_init::<TerminalStocks>()
        .stocks
        .get(&key)
    {
        stock.stacks.clone_from(stacks);
    }
    let mut inside = container_hold(&container);
    let receipt = transfer_cargo_between(
        &mut inside,
        &mut stock,
        class,
        quantity,
        direction,
        &StationPermissions::default(),
    )?;
    container.unit.cargo = inside.stacks;
    world.entity_mut(entity).insert(container);
    let mut stocks = world.resource_mut::<TerminalStocks>();
    if stock.stacks.is_empty() {
        stocks.stocks.remove(&key);
    } else {
        stocks.stocks.insert(key, stock.stacks);
    }
    Ok(receipt)
}

/// Den eingelagerten Container aus dem Stationsbestand füllen.
pub fn fill_from_stock(
    world: &mut World,
    id: u32,
    class: &'static CargoClassDefinition,
    quantity: f32,
) -> Result<CargoTransferReceipt, TerminalError> {
    transfer_with_stock(world, id, class, quantity, CargoTransferDirection::Load)
}

/// Den eingelagerten Container in den Stationsbestand leeren.
pub fn empty_into_stock(
    world: &mut World,
    id: u32,
    class: &'static CargoClassDefinition,
    quantity: f32,
) -> Result<CargoTransferReceipt, TerminalError> {
    transfer_with_stock(world, id, class, quantity, CargoTransferDirection::Unload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installation::spawn_installation;

    /// Die Zellen von `kind`, für die keine Probefahrt hinein oder hinaus kommt:
    /// groß jede Zelle, klein alle Viertel der ersten und letzten.
    fn unreachable(kind: DockKind) -> Vec<String> {
        let Some(terminal) = kind.spec().terminal else {
            return Vec::new();
        };
        let mut world = World::new();
        spawn_installation(&mut world, kind, 0, Vec3::ZERO, 0.0);
        let station = stations_in(&mut world, 0)[0];
        let from = terminal.at + Vec3::new(0.0, 0.0, terminal.field.z * 0.75);
        let last = terminal.cells.len().saturating_sub(1);
        let mut missing = Vec::new();
        for size in [FreightSize::Large, FreightSize::Small] {
            let entity = Entity::PLACEHOLDER;
            let reach = Reach::new(&mut world, &station, &terminal, entity, size);
            for cell in 0..terminal.cells.len() {
                let quarters = match size {
                    FreightSize::Large => 1,
                    FreightSize::Small if cell == 0 || cell == last => 4,
                    FreightSize::Small => 0,
                };
                for quarter in 0..quarters {
                    let slot = CellSlot {
                        station: kind,
                        cell: cell as u8,
                        quarter,
                    };
                    let home = stored_centre(&terminal, slot, size).unwrap();
                    for (way, start, leaving) in [("in", from, false), ("out", home, true)] {
                        if reach.rehearse(slot, start, leaving).is_none() {
                            missing.push(format!("{kind:?} {size:?} {way} {cell}.{quarter}"));
                        }
                    }
                }
            }
        }
        missing
    }

    #[test]
    fn every_cell_has_a_way_with_a_grip_in_and_out() {
        let missing = std::thread::scope(|scope| {
            DockKind::ALL
                .map(|kind| scope.spawn(move || unreachable(kind)))
                .into_iter()
                .flat_map(|thread| thread.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }
}
