//! Where a freighter halts before a freight terminal, and the ways of the
//! containers between its places and the cells (`docs/trade-concept.md` §5.9).
//!
//! Every ship class which carries containers halts before every terminal: it
//! turns, comes straight in from far out and stops where no part of it touches
//! the station and the station beams hold each of its containers on the whole
//! way.  Where no such place is near, it halts further out with longer beams.
//! It never takes a berth.
//!
//! Everything is in station coordinates and depends only on the kind of the
//! station and the class of the ship, so it is found once and kept.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::containers::hold_point;
use crate::definitions::{LocalAabb, ShipClassId, ship_class_by_id};
use crate::docking::DockKind;
use crate::fleet::model_of;
use crate::freight::{FreightSize, freight_rig, native_size};
use crate::installation::{StationFrame, spawn_installation, stations_in};
use crate::station_layout::Terminal;
use crate::terminal::{CellSlot, Reach, Walls, stored_centre, terminal_zone};
use crate::tractor::{GripBox, Obstacle, station_emitters, station_grip};
use crate::yard::ship_bounds;

/// The ship stays this far beyond the gate.
const GATE_CLEARANCE: f32 = 14.0;
/// Room left between the ship and a hull box on its way in.
const HULL_CLEARANCE: f32 = 3.0;
/// The straight run in is at least this long.
const RUN_IN: f32 = 60.0;
/// Further out than the nearest possible halt, in the order they are tried.
const EXTRA: [f32; 8] = [0.0, 20.0, 40.0, 70.0, 110.0, 160.0, 240.0, 360.0];
/// Turns against the station: backed in first, then nose first, then sideways.
const YAWS: [f32; 4] = [
    core::f32::consts::PI,
    0.0,
    core::f32::consts::FRAC_PI_2,
    -core::f32::consts::FRAC_PI_2,
];
/// Shifts across the fork and up or down.
const ASIDE: [f32; 5] = [0.0, -30.0, 30.0, -60.0, 60.0];
const RISE: [f32; 5] = [0.0, -20.0, 20.0, -45.0, 45.0];
/// Step length and number of steps of a way while it is tried.
const STEP: f32 = 3.0;
const STEPS: usize = 400;

/// The way of one container of a freighter.
#[derive(Debug, Clone, PartialEq)]
pub struct BerthWay {
    /// Box centre of the container in its place on the ship.
    pub berth: Vec3,
    /// From where the container's own thrusters take over to the gate, both
    /// included.
    pub way: Vec<Vec3>,
}

/// How a ship of one class serves one kind of station.
#[derive(Debug, Clone, PartialEq)]
pub struct HaulPlan {
    /// Turn of the ship against the station.
    pub yaw: f32,
    /// Ship origin at the halt.
    pub halt: Vec3,
    /// Ship origin where the straight run in starts.
    pub far: Vec3,
    /// One per container place of the ship.
    pub berths: Vec<BerthWay>,
}

/// The point every container passes between the ship and the cells.
pub fn haul_gate(terminal: &Terminal) -> Vec3 {
    terminal.at + Vec3::new(0.0, 0.0, terminal.field.z * 0.75)
}

fn size_key(size: FreightSize) -> u8 {
    match size {
        FreightSize::Small => 0,
        FreightSize::Large => 1,
    }
}

fn kind_key(kind: DockKind) -> usize {
    DockKind::ALL
        .iter()
        .position(|&other| other == kind)
        .unwrap_or_default()
}

/// A station of `kind` alone at the origin.
fn alone(kind: DockKind) -> (World, StationFrame) {
    let mut world = World::new();
    spawn_installation(&mut world, kind, 0, Vec3::ZERO, 0.0);
    let station = stations_in(&mut world, 0)[0];
    (world, station)
}

type Cache<K, V> = OnceLock<Mutex<BTreeMap<K, Option<&'static V>>>>;

fn cached<K: Ord + Copy, V: ?Sized>(
    cache: &'static Cache<K, V>,
    key: K,
    make: impl FnOnce() -> Option<Box<V>>,
) -> Option<&'static V> {
    let cache = cache.get_or_init(Mutex::default);
    if let Some(&found) = cache.lock().ok()?.get(&key) {
        return found;
    }
    // Without the lock: finding one takes a while, and all find the same.
    let made: Option<&'static V> = make().map(|value| &*Box::leak(value));
    *cache.lock().ok()?.entry(key).or_insert(made)
}

/// The way of a container of `size` from the gate of a station of `kind` into
/// cell `cell`, box centres, to its place `quarter`.
pub fn cell_way(
    kind: DockKind,
    cell: u8,
    quarter: u8,
    size: FreightSize,
) -> Option<&'static [Vec3]> {
    static WAYS: Cache<(usize, u8, u8, u8), [Vec3]> = OnceLock::new();
    cached(
        &WAYS,
        (kind_key(kind), cell, quarter, size_key(size)),
        || {
            let terminal = kind.spec().terminal?;
            let (mut world, station) = alone(kind);
            let reach = Reach::new(&mut world, &station, &terminal, Entity::PLACEHOLDER, size);
            let slot = CellSlot {
                station: kind,
                cell,
                quarter,
            };
            stored_centre(&terminal, slot, size)?;
            let gate = haul_gate(&terminal);
            let mut way = vec![gate];
            way.extend(reach.rehearse(slot, gate, false)?);
            Some(way.into_boxed_slice())
        },
    )
}

/// The boxes of a ship of `class` carrying containers of `size`, ship
/// coordinates: everything that must not touch a station.
pub fn ship_extent(class: ShipClassId, size: FreightSize) -> LocalAabb {
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    let mut add = |min: Vec3, max: Vec3| {
        low = low.min(min);
        high = high.max(max);
    };
    if let Some(model) = model_of(class) {
        add(model.reach_min, model.reach_max);
    }
    // The hull as modelled.
    let bounds = ship_bounds(class);
    add(bounds.min, bounds.max);
    let rig = freight_rig(class, size);
    let shape = size.shape();
    for (berth, &home) in rig.berths.iter().enumerate() {
        for at in [home, hold_point(rig, berth)] {
            add(
                at + shape.offset - shape.half,
                at + shape.offset + shape.half,
            );
        }
    }
    LocalAabb::new(low, high)
}

/// The box `b` of a ship halted at `halt` with `yaw`, in station coordinates.
/// The turns are quarter turns, so it stays a box.
pub fn placed(b: LocalAabb, halt: Vec3, yaw: f32) -> LocalAabb {
    let turn = Quat::from_rotation_y(yaw);
    let (a, b) = (halt + turn * b.min, halt + turn * b.max);
    LocalAabb::new(a.min(b), a.max(b))
}

/// One try: the ship at `halt`.
struct Try<'a> {
    station: &'a StationFrame,
    terminal: &'a Terminal,
    emitters: &'a [(Vec3, Vec3)],
    class: ShipClassId,
    size: FreightSize,
    halt: Vec3,
    yaw: f32,
}

impl Try<'_> {
    fn centre(&self, on_ship: Vec3) -> Vec3 {
        self.halt + Quat::from_rotation_y(self.yaw) * (on_ship + self.size.shape().offset)
    }

    fn hull(&self) -> Obstacle {
        let hull = ship_class_by_id(self.class).self_occlusion_boxes;
        Obstacle {
            position: self.halt,
            rotation: Quat::from_rotation_y(self.yaw),
            radius: hull
                .iter()
                .map(|b| b.min.abs().max(b.max.abs()).length())
                .fold(0.0, f32::max),
            hull,
        }
    }

    fn grips(&self, others: &[Obstacle], centre: Vec3) -> bool {
        let object = GripBox {
            centre,
            rotation: Quat::IDENTITY,
            half: self.size.shape().half,
        };
        station_grip(self.station, self.emitters, others, &[], &object).is_some()
    }

    /// What the box of the container of place `own` must not run into, its
    /// centre taken as a point.
    fn walls(&self, own: usize) -> Walls {
        let shape = self.size.shape();
        let half = shape.half;
        let grown = |b: LocalAabb| {
            LocalAabb::new(
                b.min - half + Vec3::splat(1e-3),
                b.max + half - Vec3::splat(1e-3),
            )
        };
        let mut boxes = self
            .station
            .hull()
            .iter()
            .map(|&b| grown(b))
            .collect::<Vec<_>>();
        let rig = freight_rig(self.class, self.size);
        let mut ship = ship_class_by_id(self.class)
            .self_occlusion_boxes
            .iter()
            .map(|&b| grown(placed(b, self.halt, self.yaw)))
            .collect::<Vec<_>>();
        ship.extend(
            rig.berths
                .iter()
                .enumerate()
                .filter(|&(berth, _)| berth != own)
                .map(|(_, &home)| {
                    let centre = self.centre(home);
                    let turned = placed(LocalAabb::new(-half, half), Vec3::ZERO, self.yaw);
                    grown(LocalAabb::new(centre + turned.min, centre + turned.max))
                }),
        );
        let (low, high) = ship.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), b| {
            (low.min(b.min), high.max(b.max))
        });
        let (low, high) = (low - Vec3::splat(0.5), high + Vec3::splat(0.5));
        let corners = (0..8_u32)
            .map(|i| {
                let pick = |bit: u32, axis: usize| {
                    if i & bit == 0 { low[axis] } else { high[axis] }
                };
                Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2))
            })
            .collect();
        boxes.extend(ship);
        Walls { boxes, corners }
    }

    /// Whether the ship, lying at the halt, hides no container from the beams
    /// on its way between the gate and any cell.
    fn leaves_the_cells_in_reach(&self) -> bool {
        let others = [self.hull()];
        let quarters = match self.size {
            FreightSize::Large => 1,
            FreightSize::Small => 4,
        };
        (0..self.terminal.cells.len() as u8).all(|cell| {
            (0..quarters).all(|quarter| {
                cell_way(self.station.kind, cell, quarter, self.size)
                    .is_none_or(|way| way.iter().all(|&centre| self.grips(&others, centre)))
            })
        })
    }

    /// The way of the container of place `berth` to the gate, with a grip of
    /// the station beams all along.
    fn way(&self, berth: usize) -> Option<BerthWay> {
        let rig = freight_rig(self.class, self.size);
        let others = [self.hull()];
        let mut centre = self.centre(hold_point(rig, berth));
        if !self.grips(&others, centre) {
            return None;
        }
        let walls = self.walls(berth);
        let gate = haul_gate(self.terminal);
        let half = self.size.shape().half;
        let mut way = vec![centre];
        let mut aim = None;
        for _ in 0..STEPS {
            if centre.distance(gate) < 0.02 {
                return Some(BerthWay {
                    berth: self.centre(rig.berths[berth]),
                    way,
                });
            }
            let toward = |goal: Vec3| {
                let step = goal - centre;
                if step.length() <= STEP {
                    goal
                } else {
                    centre + step.normalize() * STEP
                }
            };
            // Keep to one waypoint until it is reached: looking for one is
            // the costly part.
            let kept = aim
                .filter(|&goal: &Vec3| centre.distance(goal) > 0.05)
                .map(toward)
                .filter(|&next| self.grips(&others, next));
            if let Some(next) = kept {
                centre = next;
                way.push(centre);
                continue;
            }
            let mut goals = Vec::new();
            goals.extend(walls.waypoint(self.terminal, half, centre, gate));
            // Where the straight way loses the grip, one axis at a time.
            for axis in [2, 0, 1] {
                let mut point = centre;
                point[axis] = gate[axis];
                if point.distance(centre) > 0.05 && walls.clear(centre, point) {
                    goals.push(point);
                }
            }
            let (goal, next) = goals
                .into_iter()
                .map(|goal| (goal, toward(goal)))
                .find(|&(_, next)| self.grips(&others, next))?;
            aim = Some(goal);
            centre = next;
            way.push(centre);
        }
        None
    }
}

/// The nearest halt on the line through `aside` and `rise`: beyond the gate
/// and clear of every hull box from there outwards.
fn nearest_halt(
    station: &StationFrame,
    terminal: &Terminal,
    extent: LocalAabb,
    aside: f32,
    rise: f32,
) -> Vec3 {
    let (x, y) = (terminal.at.x + aside, rise);
    let low = Vec3::new(x, y, 0.0) + extent.min;
    let high = Vec3::new(x, y, 0.0) + extent.max;
    let mut front = haul_gate(terminal).z + GATE_CLEARANCE;
    for b in station.hull() {
        let across = low.x < b.max.x + HULL_CLEARANCE
            && high.x > b.min.x - HULL_CLEARANCE
            && low.y < b.max.y + HULL_CLEARANCE
            && high.y > b.min.y - HULL_CLEARANCE;
        if across {
            front = front.max(b.max.z + HULL_CLEARANCE);
        }
    }
    Vec3::new(x, y, front - extent.min.z)
}

fn find(kind: DockKind, class: ShipClassId, size: FreightSize) -> Option<HaulPlan> {
    let terminal = kind.spec().terminal?;
    let (_world, station) = alone(kind);
    let emitters = station_emitters(&station);
    let rig = freight_rig(class, size);
    let extent = ship_extent(class, size);
    let shape = size.shape();
    // The places of the containers at the height of the field.
    let height = (0..rig.berths.len())
        .map(|berth| hold_point(rig, berth).y + shape.offset.y)
        .sum::<f32>()
        / rig.berths.len().max(1) as f32;
    // The whole field length out from the fork, the longest hull fits.
    let radius = station.radius;
    for extra in EXTRA {
        for yaw in YAWS {
            let turned = placed(extent, Vec3::ZERO, yaw);
            for aside in ASIDE {
                for rise in RISE {
                    let mut halt = nearest_halt(
                        &station,
                        &terminal,
                        turned,
                        aside,
                        terminal.at.y - height + rise,
                    );
                    halt.z += extra;
                    let attempt = Try {
                        station: &station,
                        terminal: &terminal,
                        emitters: &emitters,
                        class,
                        size,
                        halt,
                        yaw,
                    };
                    let ways = (0..rig.berths.len())
                        .map(|berth| attempt.way(berth))
                        .collect::<Option<Vec<_>>>();
                    let Some(berths) = ways else {
                        continue;
                    };
                    if !attempt.leaves_the_cells_in_reach() {
                        continue;
                    }
                    let reach = extent.min.abs().max(extent.max.abs()).length();
                    let far = halt.z + RUN_IN;
                    let far = far.max(terminal_zone(&terminal).max.z + reach);
                    let far = far.max(radius + reach);
                    return Some(HaulPlan {
                        yaw,
                        halt,
                        far: Vec3::new(halt.x, halt.y, far),
                        berths,
                    });
                }
            }
        }
    }
    None
}

/// How a ship of `class` with containers of `size` serves a station of `kind`;
/// `None` for one without a terminal.
pub fn haul_plan(
    kind: DockKind,
    class: ShipClassId,
    size: FreightSize,
) -> Option<&'static HaulPlan> {
    static PLANS: Cache<(usize, usize, u8), HaulPlan> = OnceLock::new();
    cached(
        &PLANS,
        (kind_key(kind), class as usize, size_key(size)),
        || find(kind, class, size).map(Box::new),
    )
}

/// Find the plans of `classes` for every terminal ahead of their first use:
/// finding one takes up to half a second, too long for a step of the running
/// game.  Call from a thread of its own.
pub fn prepare_haul_plans(classes: &[ShipClassId]) {
    for &class in classes {
        for kind in DockKind::ALL {
            haul_plan(kind, class, native_size(class));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::SHIP_CLASSES;
    use crate::installation::segment_hits_box;

    fn overlaps(a: LocalAabb, b: LocalAabb) -> bool {
        a.min.cmplt(b.max).all() && a.max.cmpgt(b.min).all()
    }

    #[test]
    fn every_class_halts_clear_before_every_terminal() {
        let kinds = DockKind::ALL
            .into_iter()
            .filter(|kind| kind.spec().terminal.is_some())
            .collect::<Vec<_>>();
        let failed = std::thread::scope(|scope| {
            // Two threads, to keep the machine cool.
            let workers = kinds
                .chunks(kinds.len().div_ceil(2))
                .map(|chunk| {
                    scope.spawn(move || {
                        let mut failed = Vec::new();
                        for &kind in chunk {
                            for class in SHIP_CLASSES.iter().map(|class| class.id) {
                                let size = native_size(class);
                                let Some(plan) = haul_plan(kind, class, size) else {
                                    failed.push(format!("{kind:?} {class:?}: no halt"));
                                    continue;
                                };
                                let extent = placed(ship_extent(class, size), Vec3::ZERO, plan.yaw);
                                // The whole straight run in.
                                let swept =
                                    LocalAabb::new(plan.halt + extent.min, plan.far + extent.max);
                                let station = alone(kind).1;
                                if station.hull().iter().any(|&b| overlaps(swept, b)) {
                                    failed.push(format!("{kind:?} {class:?}: touches the hull"));
                                }
                                // No way of a container leads through the station.
                                for way in &plan.berths {
                                    let through = way.way.windows(2).any(|pair| {
                                        station
                                            .hull()
                                            .iter()
                                            .any(|&b| segment_hits_box(pair[0], pair[1], b))
                                    });
                                    if through {
                                        failed
                                            .push(format!("{kind:?} {class:?}: way through hull"));
                                    }
                                }
                            }
                            for cell in 0..kind.spec().terminal.map_or(0, |t| t.cells.len()) {
                                for size in [FreightSize::Small, FreightSize::Large] {
                                    if cell_way(kind, cell as u8, 0, size).is_none() {
                                        failed.push(format!("{kind:?} cell {cell} {size:?}"));
                                    }
                                }
                            }
                        }
                        failed
                    })
                })
                .collect::<Vec<_>>();
            workers
                .into_iter()
                .flat_map(|worker| worker.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }
}
