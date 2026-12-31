//! Traktorstrahlen: Jeder Griff fasst ein Objekt an vier Punkten einer
//! Seitenfläche seines Quaders.  Jeden Punkt bedient ein Emitter, der zu ihm
//! zeigt und ihn frei sieht; kein Strahl führt durch eine Hülle.  Ohne
//! Vierpunktgriff wird nichts bewegt.
//!
//! Schiffe ([`crate::advance_containers`]) und Stationen ([`tow_by_station`])
//! tragen jeden aktiven Griff in [`TractorHolds`] ein; die App zeichnet daraus
//! die Strahlen und öffnet die Emitter.

use crate::fleet::{Capsule, model_of};
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::definitions::{LocalAabb, ShipClassId};
use crate::installation::{StationFrame, segment_hits_hull, stations_in};
use crate::state::ShipState;
use crate::{EscapePodEjected, Heading, Position, TestSector};

/// So weit liegen die Griffpunkte von der Flächenmitte zu den Kanten.
const INSET: f32 = 0.8;

/// Der Quader eines gehaltenen Objekts, im Koordinatensystem der Emitter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GripBox {
    pub centre: Vec3,
    pub rotation: Quat,
    pub half: Vec3,
}

/// Maße eines Objekts um seine Position, in seinen eigenen Koordinaten.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectShape {
    pub half: Vec3,
    /// Mitte des Quaders relativ zur Position (Ursprung des Modells).
    pub offset: Vec3,
}

impl ObjectShape {
    /// Der Quader bei `position` mit Lage `rotation`.
    pub fn at(&self, position: Vec3, rotation: Quat) -> GripBox {
        GripBox {
            centre: position + rotation * self.offset,
            rotation,
            half: self.half,
        }
    }
}

/// Wie in `build_ships.py::small_container`.
pub const SMALL_CONTAINER_SHAPE: ObjectShape = ObjectShape {
    half: Vec3::new(2.0, 1.8, 4.0),
    offset: Vec3::ZERO,
};
/// Wie in `build_ships.py::container`; der Ursprung liegt unter der Mitte.
pub const LARGE_CONTAINER_SHAPE: ObjectShape = ObjectShape {
    half: Vec3::new(5.8, 6.15, 12.0),
    offset: Vec3::new(0.0, 1.15, 0.0),
};

/// Die Rettungskapsel eines Schiffs der Klasse `class`.
pub const fn pod_shape(class: ShipClassId) -> ObjectShape {
    // The pod follows the capsule the model carries.
    let capsule = match (model_of(class), class) {
        (Some(model), _) => model.capsule,
        (None, ShipClassId::Scout) => Capsule::Cockpit,
        (None, ShipClassId::Hauler) => Capsule::Large,
        (None, _) => Capsule::Medium,
    };
    let half = match capsule {
        Capsule::Cockpit => Vec3::new(1.25, 1.1, 4.1),
        Capsule::Medium => Vec3::new(2.2, 1.5, 3.6),
        Capsule::Large => Vec3::new(3.1, 1.35, 4.9),
    };
    ObjectShape {
        half,
        offset: Vec3::ZERO,
    }
}

/// Ein Strahl eines Griffs: Emitterindex und Griffpunkt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GripBeam {
    pub emitter: usize,
    pub point: Vec3,
}

/// Vier Punkte einer Fläche, reihum: Benachbarte Einträge bilden den Rahmen.
pub type Grip = [GripBeam; 4];

/// Der Griff an `object`.  `emitters` sind `(Position, Richtung)`, `blocked`
/// sagt, ob die Strecke von einem Emitter zu einem Punkt durch eine Hülle
/// führt.  Unter den Flächen mit vier bedienbaren Punkten gewinnt die mit den
/// meisten verschiedenen Emittern, dann die am geradesten angestrahlte.
pub fn four_point_grip(
    object: &GripBox,
    emitters: &[(Vec3, Vec3)],
    blocked: impl Fn(Vec3, Vec3) -> bool,
) -> Option<Grip> {
    let mut best: Option<((usize, f32), Grip)> = None;
    for axis in 0..3 {
        for side in [-1.0, 1.0] {
            let mut normal = Vec3::ZERO;
            normal[axis] = side;
            let normal = object.rotation * normal;
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let points = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
                let mut local = Vec3::ZERO;
                local[axis] = side * object.half[axis];
                local[u] = a * INSET * object.half[u];
                local[v] = b * INSET * object.half[v];
                object.centre + object.rotation * local
            });
            let Some(candidates) = candidates(&points, normal, emitters, &blocked) else {
                continue;
            };
            let (chosen, distinct) = assign(&candidates);
            let frontal = (0..4)
                .map(|i| normal.dot((emitters[chosen[i]].0 - points[i]).normalize_or_zero()))
                .sum::<f32>();
            let score = (distinct, frontal);
            if best.as_ref().is_none_or(|(old, _)| {
                score.0 > old.0 || (score.0 == old.0 && score.1 > old.1 + 1e-3)
            }) {
                let grip = core::array::from_fn(|i| GripBeam {
                    emitter: chosen[i],
                    point: points[i],
                });
                best = Some((score, grip));
            }
        }
    }
    best.map(|(_, grip)| grip)
}

/// Je Punkt bis zu vier Emitter, die ihn frei von der Seite der Fläche her
/// sehen, der nächste zuerst.  `None`, wenn ein Punkt keinen hat.
fn candidates(
    points: &[Vec3; 4],
    normal: Vec3,
    emitters: &[(Vec3, Vec3)],
    blocked: &impl Fn(Vec3, Vec3) -> bool,
) -> Option<[Vec<usize>; 4]> {
    let mut found: [Vec<usize>; 4] = Default::default();
    for (point, list) in points.iter().zip(&mut found) {
        let mut near = emitters
            .iter()
            .enumerate()
            .filter(|(_, (position, facing))| {
                (*position - *point).dot(normal) > 0.05 && facing.dot(*point - *position) > 0.05
            })
            .map(|(index, (position, _))| (position.distance_squared(*point), index))
            .collect::<Vec<_>>();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // Vier Kandidaten reichen für vier verschiedene Emitter.
        list.extend(
            near.into_iter()
                .map(|(_, index)| index)
                .filter(|&index| !blocked(emitters[index].0, *point))
                .take(4),
        );
        if list.is_empty() {
            return None;
        }
    }
    Some(found)
}

/// Emitter je Punkt, möglichst viele verschiedene (bipartite Zuordnung), und
/// ihre Anzahl.
fn assign(candidates: &[Vec<usize>; 4]) -> ([usize; 4], usize) {
    fn augment(
        point: usize,
        candidates: &[Vec<usize>; 4],
        owner: &mut Vec<(usize, usize)>,
        seen: &mut Vec<usize>,
    ) -> bool {
        for &emitter in &candidates[point] {
            if seen.contains(&emitter) {
                continue;
            }
            seen.push(emitter);
            match owner.iter().position(|&(used, _)| used == emitter) {
                None => {
                    owner.push((emitter, point));
                    return true;
                }
                Some(slot) => {
                    if augment(owner[slot].1, candidates, owner, seen) {
                        owner[slot].1 = point;
                        return true;
                    }
                }
            }
        }
        false
    }
    let mut owner = Vec::with_capacity(4);
    for point in 0..4 {
        augment(point, candidates, &mut owner, &mut Vec::new());
    }
    let mut chosen = [usize::MAX; 4];
    for &(emitter, point) in &owner {
        chosen[point] = emitter;
    }
    for (point, emitter) in chosen.iter_mut().enumerate() {
        if *emitter == usize::MAX {
            *emitter = candidates[point][0];
        }
    }
    (chosen, owner.len())
}

// ---------------------------------------------------------------------------
// Active holds
// ---------------------------------------------------------------------------

/// Ein Strahl in Weltkoordinaten.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TractorBeam {
    /// Index in den Emittern des Halters: `ContainerRig::projectors` eines
    /// Schiffs oder `StationSpec::emitters` einer Station.
    pub emitter: usize,
    pub from: Vec3,
    pub to: Vec3,
}

/// Ein Vierpunktgriff dieses Ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TractorHold {
    /// Schiff oder Stationsentität, deren Emitter halten.
    pub holder: Entity,
    /// Gehaltener Container oder die Kapsel (ihr Schiff).
    pub object: Entity,
    /// Reihum: `beams[i].to` und `beams[(i + 1) % 4].to` bilden den Rahmen.
    pub beams: [TractorBeam; 4],
}

impl TractorHold {
    /// Der Griff `grip` aus dem Koordinatensystem der Emitter in die Welt.
    pub fn new(
        holder: Entity,
        object: Entity,
        grip: &Grip,
        emitter: impl Fn(usize) -> Vec3,
        world: impl Fn(Vec3) -> Vec3,
    ) -> Self {
        Self {
            holder,
            object,
            beams: grip.map(|beam| TractorBeam {
                emitter: beam.emitter,
                from: world(emitter(beam.emitter)),
                to: world(beam.point),
            }),
        }
    }
}

/// Alle Griffe des letzten Ticks.  Wird zu Beginn jedes Schritts geleert.
#[derive(Resource, Debug, Default)]
pub struct TractorHolds(pub Vec<TractorHold>);

// ---------------------------------------------------------------------------
// Hulls in the way
// ---------------------------------------------------------------------------

/// Eine fremde Hülle, die Strahlen aufhält.
#[derive(Debug, Clone, Copy)]
pub struct Obstacle {
    pub position: Vec3,
    pub rotation: Quat,
    /// Radius um `position`, der alle Boxen einschließt.
    pub radius: f32,
    pub hull: &'static [LocalAabb],
}

impl Obstacle {
    pub fn station(frame: &StationFrame) -> Self {
        Self {
            position: frame.position,
            rotation: frame.rotation(),
            radius: frame.radius,
            hull: frame.hull(),
        }
    }

    pub fn blocks(&self, from: Vec3, to: Vec3) -> bool {
        let line = to - from;
        let along = (self.position - from).dot(line) / line.length_squared().max(1e-6);
        let nearest = from + line * along.clamp(0.0, 1.0);
        if nearest.distance_squared(self.position) > self.radius * self.radius {
            return false;
        }
        let inverse = self.rotation.inverse();
        segment_hits_hull(
            self.hull,
            inverse * (from - self.position),
            inverse * (to - self.position),
        )
    }
}

/// Stationen und Schiffe des Sektors außer `except`, die Rohbauten und die
/// gehaltenen fertigen Schiffe.
pub fn obstacles(world: &mut World, except: &[Entity]) -> Vec<Obstacle> {
    let mut found = entity_obstacles(world, except);
    if let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) {
        found.extend(crate::yard::held_hulls(world, sector));
    }
    found
}

/// [`obstacles`] ohne die gehaltenen Schiffe.
pub(crate) fn entity_obstacles(world: &mut World, except: &[Entity]) -> Vec<Obstacle> {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return Vec::new();
    };
    let mut found = stations_in(world, sector)
        .iter()
        .filter(|station| !except.contains(&station.entity))
        .map(Obstacle::station)
        .collect::<Vec<_>>();
    found.extend(
        world
            .query_filtered::<(Entity, &ShipState, &Position, &Heading), Without<EscapePodEjected>>(
            )
            .iter(world)
            .filter(|(entity, ..)| !except.contains(entity))
            .map(|(_, state, position, heading)| {
                let hull = state.class.self_occlusion_boxes;
                Obstacle {
                    position: position.0,
                    rotation: heading.rotation(),
                    radius: hull
                        .iter()
                        .map(|b| b.min.abs().max(b.max.abs()).length())
                        .fold(0.0, f32::max),
                    hull,
                }
            }),
    );
    found
}

// ---------------------------------------------------------------------------
// Stations
// ---------------------------------------------------------------------------

/// Was die Emitter einer Station ziehen sollen.
#[derive(Debug, Clone, Copy)]
pub struct StationTow<'a> {
    /// Das gezogene Ding, für [`TractorHold::object`].
    pub object: Entity,
    /// Sein Quader in Weltkoordinaten.
    pub object_box: GripBox,
    /// Ziele für die Quadermitte, das bevorzugte zuerst.  Genommen wird das
    /// erste, bei dem der Griff erhalten bleibt.
    pub goals: &'a [Vec3],
    /// Strecke dieses Ticks.
    pub reach: f32,
    /// Geschlossene Tore in Stationskoordinaten, zusätzlich zur Hülle.
    pub closed: &'a [LocalAabb],
}

/// Emitter der Station als Ort und Blickrichtung, in Stationskoordinaten.
pub(crate) fn station_emitters(station: &StationFrame) -> Vec<(Vec3, Vec3)> {
    station
        .kind
        .spec()
        .emitters
        .iter()
        .map(|e| (e.position, e.facing))
        .collect()
}

/// Der Vierpunktgriff der Stationsstrahlen am Quader `object` (Weltkoordinaten).
pub(crate) fn station_grip(
    station: &StationFrame,
    emitters: &[(Vec3, Vec3)],
    others: &[Obstacle],
    closed: &[LocalAabb],
    object: &GripBox,
) -> Option<Grip> {
    let hull = station.hull();
    let local = GripBox {
        centre: station.local(object.centre),
        rotation: station.rotation().inverse() * object.rotation,
        half: object.half,
    };
    four_point_grip(&local, emitters, |from, to| {
        segment_hits_hull(hull, from, to)
            || segment_hits_hull(closed, from, to)
            || others
                .iter()
                .any(|other| other.blocks(station.world(from), station.world(to)))
    })
}

/// Ein Tick, in dem die Emitter von `station` ein Objekt geradewegs auf ein
/// Ziel zu ziehen.  Gibt die neue Quadermitte zurück (unverändert, wenn kein
/// Schritt den Griff erhält) und trägt den Griff in [`TractorHolds`] ein.
/// `None` ohne Vierpunktgriff: Das Objekt darf dann nicht bewegt werden.
pub fn tow_by_station(world: &mut World, station: &StationFrame, tow: StationTow) -> Option<Vec3> {
    let others = obstacles(world, &[station.entity, tow.object]);
    let emitters = station_emitters(station);
    let grip_at = |centre: Vec3| {
        let object = GripBox {
            centre,
            ..tow.object_box
        };
        station_grip(station, &emitters, &others, tow.closed, &object)
    };
    let mut held = (tow.object_box.centre, grip_at(tow.object_box.centre)?);
    for &goal in tow.goals {
        let step = goal - held.0;
        let next = if step.length() <= tow.reach {
            goal
        } else {
            held.0 + step.normalize() * tow.reach
        };
        if let Some(grip) = grip_at(next) {
            held = (next, grip);
            break;
        }
    }
    let hold = TractorHold::new(
        station.entity,
        tow.object,
        &held.1,
        |index| emitters[index].0,
        |local| station.world(local),
    );
    world.get_resource_or_init::<TractorHolds>().0.push(hold);
    Some(held.0)
}

// ---------------------------------------------------------------------------
// Ship hulls for the beams
// ---------------------------------------------------------------------------

const fn aabb(min: [f32; 3], max: [f32; 3]) -> LocalAabb {
    LocalAabb::new(Vec3::from_array(min), Vec3::from_array(max))
}

/// Kiel des Schürfers um die beiden Containernischen.
pub static MINER_KEEL_OCCLUSION: &[LocalAabb] = &[
    aabb([-4.2, -4.6, -24.0], [4.2, -3.5, -13.2]),
    aabb([-4.2, -4.6, -4.8], [4.2, -3.5, -1.2]),
    aabb([-4.2, -4.6, 7.2], [4.2, -3.5, 34.0]),
];

/// Rumpf und Containerrahmen des Haulers.  Anders als
/// `HAULER_SELF_OCCLUSION` ohne die Containerquader: Es zählen die Container,
/// die wirklich angedockt sind.
pub static HAULER_BEAM_HULL: &[LocalAabb] = &[
    // Command block, bridge, spine and engine block with its nozzles.
    aabb([-15.0, -10.0, -86.0], [15.0, 12.4, -38.0]),
    aabb([-13.9, 12.4, -64.0], [13.9, 13.2, -42.0]),
    aabb([-5.8, 13.2, -58.0], [5.8, 15.2, -47.0]),
    aabb([-8.1, -6.0, -40.0], [8.1, 12.6, 50.0]),
    aabb([-14.1, -8.8, 48.0], [14.1, 11.0, 84.0]),
    aabb([-10.3, -2.5, 84.0], [-0.1, 2.5, 86.7]),
    aabb([0.1, -2.5, 84.0], [10.3, 2.5, 86.7]),
    // Outboard nacelles.
    aabb([-25.8, 5.4, 48.0], [-16.2, 14.6, 84.0]),
    aabb([16.2, 5.4, 48.0], [25.8, 14.6, 84.0]),
    // Cargo hull above and below the niches.
    aabb([-18.4, 7.5, -37.5], [-8.0, 10.6, 44.0]),
    aabb([8.0, 7.5, -37.5], [18.4, 10.6, 44.0]),
    aabb([-18.4, -8.5, -37.5], [-8.0, -5.2, 44.0]),
    aabb([8.0, -8.5, -37.5], [18.4, -5.2, 44.0]),
    // Walls between the niches.
    aabb([-18.4, -5.2, -39.0], [-8.0, 7.5, -36.4]),
    aabb([8.0, -5.2, -39.0], [18.4, 7.5, -36.4]),
    aabb([-18.4, -5.2, -11.7], [-8.0, 7.5, -9.3]),
    aabb([8.0, -5.2, -11.7], [18.4, 7.5, -9.3]),
    aabb([-18.4, -5.2, 15.3], [-8.0, 7.5, 17.7]),
    aabb([8.0, -5.2, 15.3], [18.4, 7.5, 17.7]),
    aabb([-18.4, -5.2, 42.4], [-8.0, 7.5, 45.5]),
    aabb([8.0, -5.2, 42.4], [18.4, 7.5, 45.5]),
];

/// Der Kompass als Träger seiner zwei kleinen Container: Die Mulden im Bauch
/// bleiben frei.
pub static KOMPASS_BEAM_HULL: &[LocalAabb] = &[
    // Nose and midship before and behind the two berths.
    aabb([-3.0, -1.0, -16.0], [3.0, 0.2, -10.0]),
    aabb([-7.0, -2.4, -10.0], [7.0, 3.0, -3.6]),
    aabb([-7.0, -2.4, 4.6], [7.0, 3.0, 13.0]),
    aabb([-5.0, -1.6, 13.0], [5.0, 2.6, 14.6]),
    // Deck above the berths and the flanks beside them.
    aabb([-7.0, 1.1, -3.6], [7.0, 3.0, 4.6]),
    aabb([-7.0, -2.4, -3.6], [-4.6, 1.1, 4.6]),
    aabb([4.6, -2.4, -3.6], [7.0, 1.1, 4.6]),
    // Engine pods.
    aabb([-12.3, -1.4, 1.4], [-9.3, 1.6, 15.8]),
    aabb([9.3, -1.4, 1.4], [12.3, 1.6, 15.8]),
];

/// Der Amboss als Träger seiner vier Containerplätze.  Die vier Mulden unter
/// dem Bauch bleiben frei.
pub static AMBOSS_BEAM_HULL: &[LocalAabb] = &[
    // Nose.
    aabb([-8.0, -7.0, -87.0], [8.0, 4.0, -74.0]),
    aabb([-18.0, -13.0, -74.0], [18.0, 8.0, -60.0]),
    aabb([-27.0, -16.5, -60.0], [27.0, 8.8, -46.0]),
    // Midship below the bay floor, around the four niches.
    aabb([-29.0, -7.6, -46.0], [29.0, -7.0, 34.0]),
    aabb([-29.0, -18.0, -46.0], [29.0, -7.0, -30.5]),
    aabb([-29.0, -18.0, -5.55], [29.0, -7.0, -4.45]),
    aabb([-29.0, -18.0, 20.5], [29.0, -7.0, 34.0]),
    aabb([-29.0, -18.0, -30.5], [-13.5, -7.0, 20.5]),
    aabb([13.5, -18.0, -30.5], [29.0, -7.0, 20.5]),
    aabb([-1.5, -18.0, -30.5], [1.5, -7.0, 20.5]),
    // Walls and ends of the deck bay.
    aabb([-29.0, -7.0, -40.0], [-18.0, 8.95, 30.0]),
    aabb([18.0, -7.0, -40.0], [29.0, 8.95, 30.0]),
    aabb([-29.0, -7.0, -46.0], [29.0, 8.95, -40.0]),
    aabb([-29.0, -7.0, 30.0], [29.0, 8.95, 34.0]),
    // Stern, control deck and nacelles.
    aabb([-25.0, -16.0, 34.0], [25.0, 8.95, 46.0]),
    aabb([-21.0, -13.0, 46.0], [21.0, 8.95, 62.0]),
    aabb([-13.0, -7.0, 62.0], [13.0, 7.0, 77.0]),
    aabb([-5.0, 8.95, 37.0], [5.0, 14.0, 58.0]),
    aabb([-24.0, -4.0, 47.0], [-16.0, 4.0, 82.0]),
    aabb([16.0, -4.0, 47.0], [24.0, 4.0, 82.0]),
];
