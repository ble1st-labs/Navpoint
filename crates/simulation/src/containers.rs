//! Bewegung der Außencontainer (design.md §4.11): Abgedockte Container driften
//! ab und bleiben stehen.  Zurück holt sie nur der Traktorstrahl; die letzten
//! Meter fliegen sie mit eigenen Schubdüsen, und nur an ein stehendes Schiff.
//!
//! Die Funktionen hängen nur von [`ContainerRig`] und [`ShipPose`] ab, damit
//! der Modellviewer denselben Ablauf zeigt wie der Sektor.  Wem ein Container
//! gerade dient, steht in `freight`.

use crate::fleet::native_rig;
use bevy_math::{Quat, Vec3};

pub use crate::container_rig_data::*;
use crate::definitions::{LocalAabb, ShipClassId};
use crate::installation::segment_hits_hull;
use crate::tractor::{Grip, ObjectShape, Obstacle, four_point_grip};
use crate::{CargoStack, Heading};

pub const LARGE_CONTAINER_VOLUME: f32 = 100.0;
pub const SMALL_CONTAINER_VOLUME: f32 = 30.0;

/// Released containers drift this far and stand still after this long.
pub const RELEASE_DISTANCE: f32 = 30.0;
pub const RELEASE_SECONDS: f32 = 10.0;
const RELEASE_BRAKE_SECONDS: f32 = 3.0;
/// A tractor beam reaches this far from the ship's centre.
pub const TRACTOR_RANGE: f32 = 100.0;
/// How far the beams of a ship with `rig` reach from its centre.  A long ship
/// has places which lie farther out than [`TRACTOR_RANGE`]; it still fetches
/// what it has just let go of there.
pub(crate) fn tractor_reach(rig: &ContainerRig) -> f32 {
    let farthest = rig
        .berths
        .iter()
        .map(|berth| berth.length())
        .fold(0.0, f32::max);
    TRACTOR_RANGE.max(farthest + RELEASE_DISTANCE + 5.0)
}

/// What a beam already holds may be this much farther, on its way round.
const HELD_SLACK: f32 = 20.0;
/// Two large containers this far apart along the ship do not overlap.
const PAST_CONTAINER: f32 = 27.0;
pub const TRACTOR_SPEED: f32 = 14.0;
/// This close to its hold point a container needs no beam.
pub const NEAR_RANGE: f32 = 6.0;
/// Final approach under the container's own thrusters.
pub const DOCK_SPEED: f32 = 3.0;
/// A ship slower than this counts as standing still.
pub const STATIONARY_SPEED: f32 = 0.5;

/// A tractor beam emitter on the hull.
#[derive(Debug, PartialEq)]
pub struct Projector {
    pub position: Vec3,
    /// Outward normal of the hull face it sits in.
    pub facing: Vec3,
    pub radius: f32,
}

/// Where the containers of one kind of ship sit and how they are fetched.
/// Coordinates are ship-local (+Y up, -Z forward).  The values come from
/// `assets/container_rigs.json`.
#[derive(Debug, PartialEq)]
pub struct ContainerRig {
    pub berths: &'static [Vec3],
    /// Capacity of one container.
    pub volume: f32,
    /// Side berths are approached from outboard, all others from below.
    pub side: bool,
    /// Distance from the berth to the point a container waits at.
    pub hold_gap: f32,
    /// Half extents of the hull that fetched containers fly around.
    pub hull: Vec3,
    /// So many distant objects the beams hold at once.
    pub holds: usize,
    /// Hit boxes of the ship itself, which stop its beams.
    pub occluders: &'static [&'static [LocalAabb]],
    /// Emitters all around the ship; each hold uses up to four of them.
    pub projectors: &'static [Projector],
}

impl ContainerRig {
    /// Whether the straight line `from..to`, in ship coordinates, leads
    /// through the ship.
    pub fn blocks(&self, from: Vec3, to: Vec3) -> bool {
        self.occluders
            .iter()
            .any(|boxes| segment_hits_hull(boxes, from, to))
    }
}

/// What besides the ship itself stops its beams.
#[derive(Debug, Clone, Copy, Default)]
pub struct Surroundings<'a> {
    /// Boxes of the containers clamped to the ship, in its coordinates.
    pub carried: &'a [LocalAabb],
    /// Other hulls, in world coordinates.
    pub obstacles: &'a [Obstacle],
}

/// What one tick of [`advance_containers`] did.
#[derive(Debug, Default)]
pub struct Towing {
    /// Units that reached their berth; they are no longer in the list.
    pub docked: Vec<ContainerUnit>,
    /// The beams' grips by berth, in ship coordinates.
    pub grips: Vec<(usize, Grip)>,
}

/// The four-point grip of the ship's emitters on an object of `shape` at the
/// world position `position`.  It hangs with the attitude of the ship.
pub fn ship_grip(
    rig: &ContainerRig,
    pose: &ShipPose,
    shape: ObjectShape,
    position: Vec3,
    around: &Surroundings,
) -> Option<Grip> {
    let mut emitters = [(Vec3::ZERO, Vec3::ZERO); 32];
    let count = rig.projectors.len().min(emitters.len());
    for (slot, projector) in emitters.iter_mut().zip(rig.projectors) {
        *slot = (projector.position, projector.facing);
    }
    let object = shape.at(pose.local(position), Quat::IDENTITY);
    four_point_grip(&object, &emitters[..count], |from, to| {
        rig.blocks(from, to)
            || segment_hits_hull(around.carried, from, to)
            || around
                .obstacles
                .iter()
                .any(|other| other.blocks(pose.world(from), pose.world(to)))
    })
}

pub fn container_rig(class: ShipClassId) -> &'static ContainerRig {
    match class {
        ShipClassId::Scout => &SCOUT_RIG,
        ShipClassId::Miner => &MINER_RIG,
        ShipClassId::Hauler => &HAULER_RIG,
        ShipClassId::Standard => &STANDARD_RIG,
        _ => native_rig(class).expect("every class has a container rig"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipPose {
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
}

impl ShipPose {
    pub fn stationary(&self) -> bool {
        self.velocity.length() < STATIONARY_SPEED
    }

    pub fn new(position: Vec3, heading: Heading, velocity: Vec3) -> Self {
        Self {
            position,
            rotation: heading.rotation(),
            velocity,
        }
    }

    pub fn world(&self, local: Vec3) -> Vec3 {
        self.position + self.rotation * local
    }

    pub fn local(&self, world: Vec3) -> Vec3 {
        self.rotation.inverse() * (world - self.position)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContainerPhase {
    /// Just released, still moving away under its own thrusters.
    Drifting {
        elapsed: f32,
        velocity: Vec3,
    },
    Floating,
    /// Pulled or held by a tractor beam (or already waiting near the ship).
    Towed {
        beam: Option<usize>,
    },
    /// Final approach into the berth under its own thrusters.
    Docking,
}

/// One container away from its berth.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerUnit {
    pub berth: usize,
    pub position: Vec3,
    pub phase: ContainerPhase,
    /// Capacity of the rig it was released from and what is inside.
    pub volume: f32,
    pub mass: f32,
    pub cargo: Vec<CargoStack>,
}

fn dock_axis(rig: &ContainerRig, berth: Vec3) -> Vec3 {
    if rig.side {
        Vec3::X * berth.x.signum()
    } else {
        Vec3::NEG_Y
    }
}

/// Ship-local point a fetched container waits at before the final approach.
pub fn hold_point(rig: &ContainerRig, berth: usize) -> Vec3 {
    let berth = rig.berths[berth];
    berth + dock_axis(rig, berth) * rig.hold_gap
}

/// Next ship-local waypoint from `from` to the hold point.  It stays outside the
/// hull box and passes below, or outboard of, what is already clamped on, so
/// that the emitters keep sight of the container.
fn route(rig: &ContainerRig, berth: usize, from: Vec3) -> Vec3 {
    const MARGIN: f32 = 4.0;
    let hold = hold_point(rig, berth);
    let axis = dock_axis(rig, rig.berths[berth]);
    let face = rig.hull.dot(axis.abs()) + 1.0;
    // Depth below the belly, or distance outboard, that is free to cross.
    let lane = if rig.side { face } else { hold.dot(axis) };
    let depth = from.dot(axis);
    // A berth beside the keel is reached from its own side only: what hangs on
    // the other one hides the space below it from every emitter.  Cross in
    // front of or behind the containers.
    let beside = if rig.side { 0.0 } else { hold.x.signum() };
    let inward = rig.berths[berth].x != 0.0 && (from.x - hold.x) * beside < -0.1;
    if inward && depth >= face {
        if depth < lane - 0.1 {
            return from + axis * (lane - depth);
        }
        let ahead = if from.z > hold.z { 1.0 } else { -1.0 };
        let across_keel = from.x * beside < -0.1;
        return if across_keel && (from.z - hold.z).abs() < PAST_CONTAINER - 0.1 {
            Vec3::new(from.x, from.y, hold.z + ahead * PAST_CONTAINER)
        } else {
            Vec3::new(hold.x, from.y, from.z)
        };
    }
    if depth >= lane - 0.1 {
        return hold;
    }
    let across = if rig.side { Vec3::Y } else { Vec3::X };
    let clear = rig.hull.dot(across) + MARGIN;
    let off = from.dot(across);
    let side = if off.abs() < 0.1 {
        hold.dot(across)
    } else {
        off
    };
    let sign = if side < 0.0 { -1.0 } else { 1.0 };
    if off.abs() >= clear - 0.1 {
        // Past the hull: straight for its corner on the docking side.
        let mut corner = from + axis * (lane + 1.0 - depth) + across * (sign * clear - off);
        corner.z = hold.z;
        corner
    } else if depth >= face {
        // Already on the docking side: further out, then across.
        from + axis * (lane - depth)
    } else {
        // First clear the hull sideways, then go round.
        from + across * (sign * clear - off)
    }
}

fn step_towards(from: Vec3, to: Vec3, distance: f32) -> Vec3 {
    let delta = to - from;
    if delta.length() <= distance {
        to
    } else {
        from + delta.normalize() * distance
    }
}

/// Release the containers in `berths`, drifting away from the hull.
pub fn release_unit(rig: &ContainerRig, pose: &ShipPose, berth: usize) -> ContainerUnit {
    let local = rig.berths[berth];
    // Slightly apart so that neighbours do not drift as one block.
    let away = (dock_axis(rig, local) + Vec3::Z * (local.z / 200.0)).normalize();
    // Constant speed, then linear braking: the distance adds up exactly.
    let speed = RELEASE_DISTANCE / (RELEASE_SECONDS - RELEASE_BRAKE_SECONDS / 2.0);
    ContainerUnit {
        berth,
        position: pose.world(local),
        phase: ContainerPhase::Drifting {
            elapsed: 0.0,
            velocity: pose.rotation * away * speed,
        },
        volume: rig.volume,
        mass: 0.0,
        cargo: Vec::new(),
    }
}

/// Advance all containers of one ship.  With `recall` the tractor beams fetch
/// them; `shapes` gives the size of each unit.  A beam only moves what it holds
/// at four points, and only to a place where it can still hold it.
pub fn advance_containers(
    rig: &ContainerRig,
    pose: &ShipPose,
    units: &mut Vec<ContainerUnit>,
    shapes: &[ObjectShape],
    around: &Surroundings,
    recall: bool,
    delta: f32,
) -> Towing {
    // What the beams hold travels along with the ship.
    let carry = pose.velocity * delta;
    let grips: Vec<Option<Grip>> = units
        .iter()
        .zip(shapes)
        .map(|(unit, &shape)| {
            let near = unit
                .position
                .distance(pose.world(hold_point(rig, unit.berth)));
            let held = matches!(unit.phase, ContainerPhase::Towed { beam: Some(_) });
            let reach = tractor_reach(rig) + if held { HELD_SLACK } else { 0.0 };
            // A moving ship needs a beam even for containers close by.
            let wanted = recall
                && (near > NEAR_RANGE || !pose.stationary())
                && unit.position.distance(pose.position) <= reach;
            wanted
                .then(|| ship_grip(rig, pose, shape, unit.position + carry, around))
                .flatten()
        })
        .collect();
    // Each beam keeps what it holds, otherwise takes the nearest.
    let mut beams: Vec<Option<usize>> = vec![None; units.len()];
    for number in 0..rig.holds {
        let chosen = (0..units.len())
            .filter(|&index| grips[index].is_some() && beams[index].is_none())
            .min_by(|&a, &b| {
                let rank = |index: usize| {
                    let unit = &units[index];
                    let held = unit.phase == ContainerPhase::Towed { beam: Some(number) };
                    (!held, unit.position.distance(pose.position))
                };
                let (a, b) = (rank(a), rank(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            });
        if let Some(index) = chosen {
            beams[index] = Some(number);
        }
    }

    let mut towing = Towing::default();
    let mut index = 0;
    units.retain_mut(|unit| {
        let this = index;
        index += 1;
        if let ContainerPhase::Drifting { elapsed, velocity } = &mut unit.phase {
            *elapsed += delta;
            let left = RELEASE_SECONDS - *elapsed;
            let factor = (left / RELEASE_BRAKE_SECONDS).clamp(0.0, 1.0);
            unit.position += *velocity * factor * delta;
            if *elapsed >= RELEASE_SECONDS {
                unit.phase = ContainerPhase::Floating;
            }
            if !recall {
                return true;
            }
        }
        if !recall {
            unit.phase = ContainerPhase::Floating;
            return true;
        }
        let hold = pose.world(hold_point(rig, unit.berth));
        let berth = pose.world(rig.berths[unit.berth]);
        let beam = beams[this];
        if unit.phase == ContainerPhase::Docking {
            if pose.stationary() {
                unit.position = step_towards(unit.position, berth, DOCK_SPEED * delta);
                if unit.position.distance(berth) > 0.05 {
                    return true;
                }
                towing.docked.push(unit.clone());
                return false;
            }
            // The ship moved off: back into the beam's care.
            unit.phase = ContainerPhase::Towed { beam };
        }
        if beam.is_some() || (pose.stationary() && unit.position.distance(hold) <= NEAR_RANGE) {
            let mut grip = grips[this].filter(|_| beam.is_some());
            if beam.is_some() {
                unit.position += carry;
            }
            let target = pose.world(route(rig, unit.berth, pose.local(unit.position)));
            let next = step_towards(unit.position, target, TRACTOR_SPEED * delta);
            if beam.is_none() {
                unit.position = next;
            } else if let Some(kept) = ship_grip(rig, pose, shapes[this], next, around) {
                unit.position = next;
                grip = Some(kept);
            }
            towing.grips.extend(grip.map(|grip| (unit.berth, grip)));
            unit.phase = ContainerPhase::Towed { beam };
            if pose.stationary() && unit.position.distance(hold) < 0.1 {
                unit.phase = ContainerPhase::Docking;
            }
        } else if !matches!(unit.phase, ContainerPhase::Drifting { .. }) {
            unit.phase = ContainerPhase::Floating;
        }
        true
    });
    towing
}
