//! Bewegung der Außencontainer (design.md §4.11): Abgedockte Container driften
//! ab und bleiben stehen.  Zurück holt sie nur der Traktorstrahl; die letzten
//! Meter fliegen sie mit eigenen Schubdüsen, und nur an ein stehendes Schiff.
//!
//! Die Funktionen hängen nur von [`ContainerRig`] und [`ShipPose`] ab, damit
//! der Modellviewer denselben Ablauf zeigt wie der Sektor.  Wem ein Container
//! gerade dient, steht in `freight`.

use bevy_math::{Quat, Vec3};

pub use crate::container_rig_data::*;
use crate::definitions::ShipClassId;
use crate::{CargoStack, Heading};

pub const LARGE_CONTAINER_VOLUME: f32 = 100.0;
pub const SMALL_CONTAINER_VOLUME: f32 = 30.0;

/// Released containers drift this far and stand still after this long.
pub const RELEASE_DISTANCE: f32 = 30.0;
pub const RELEASE_SECONDS: f32 = 10.0;
const RELEASE_BRAKE_SECONDS: f32 = 3.0;
/// A tractor beam reaches this far from the ship's centre.
pub const TRACTOR_RANGE: f32 = 100.0;
pub const TRACTOR_SPEED: f32 = 14.0;
/// This close to its hold point a container needs no beam.
pub const NEAR_RANGE: f32 = 12.0;
/// Final approach under the container's own thrusters.
pub const DOCK_SPEED: f32 = 3.0;
/// A ship slower than this counts as standing still.
pub const STATIONARY_SPEED: f32 = 0.5;

/// A tractor beam projector on the hull.
#[derive(Debug, PartialEq)]
pub struct Projector {
    pub position: Vec3,
    /// Outward normal of the hull face it sits in.
    pub facing: Vec3,
    pub radius: f32,
    /// Only berths with this sign of x, or all of them with 0.
    pub side: i8,
}

impl Projector {
    fn serves(&self, berth: Vec3) -> bool {
        self.side == 0 || f32::from(self.side) * berth.x > 0.0
    }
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
    /// Each pulls one distant container at a time.
    pub projectors: &'static [Projector],
}

pub fn container_rig(class: ShipClassId) -> &'static ContainerRig {
    match class {
        ShipClassId::Scout => &SCOUT_RIG,
        ShipClassId::Miner => &MINER_RIG,
        ShipClassId::Hauler => &HAULER_RIG,
        ShipClassId::Standard => &STANDARD_RIG,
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

/// Next ship-local waypoint from `from` to the hold point that stays outside the
/// hull box.
fn route(rig: &ContainerRig, berth: usize, from: Vec3) -> Vec3 {
    const MARGIN: f32 = 4.0;
    let hold = hold_point(rig, berth);
    let axis = dock_axis(rig, rig.berths[berth]);
    let face = rig.hull.dot(axis.abs()) + 1.0;
    if from.dot(axis) >= face {
        return hold;
    }
    // Not yet on the docking side: first clear the hull sideways, then go round.
    let across = if rig.side { Vec3::Y } else { Vec3::X };
    let clear = rig.hull.dot(across) + MARGIN;
    let off = from.dot(across);
    if off.abs() < clear - 0.1 {
        let sign = if off < 0.0 { -1.0 } else { 1.0 };
        from + across * (sign * clear - off)
    } else {
        from + axis * (face + 1.0 - from.dot(axis))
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
/// them; returns those that reached their berth and are removed from `units`.
pub fn advance_containers(
    rig: &ContainerRig,
    pose: &ShipPose,
    units: &mut Vec<ContainerUnit>,
    recall: bool,
    delta: f32,
) -> Vec<ContainerUnit> {
    // Each projector keeps what it pulls, otherwise takes the nearest.
    let wanting: Vec<usize> = (0..units.len())
        .filter(|&index| {
            let unit = &units[index];
            let near = unit
                .position
                .distance(pose.world(hold_point(rig, unit.berth)));
            // A moving ship needs a beam even for containers close by.
            recall
                && (near > NEAR_RANGE || !pose.stationary())
                && unit.position.distance(pose.position) <= TRACTOR_RANGE
        })
        .collect();
    let mut beams: Vec<Option<usize>> = vec![None; units.len()];
    for (number, projector) in rig.projectors.iter().enumerate() {
        let chosen = wanting
            .iter()
            .copied()
            .filter(|&index| {
                beams[index].is_none() && projector.serves(rig.berths[units[index].berth])
            })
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

    let mut docked = Vec::new();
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
                docked.push(unit.clone());
                return false;
            }
            // The ship moved off: back into the beam's care.
            unit.phase = ContainerPhase::Towed { beam };
        }
        if beam.is_some() || (pose.stationary() && unit.position.distance(hold) <= NEAR_RANGE) {
            // Whatever the beam holds travels along with the ship.
            if beam.is_some() {
                unit.position += pose.velocity * delta;
            }
            let target = pose.world(route(rig, unit.berth, pose.local(unit.position)));
            unit.position = step_towards(unit.position, target, TRACTOR_SPEED * delta);
            unit.phase = ContainerPhase::Towed { beam };
            if pose.stationary() && unit.position.distance(hold) < 0.1 {
                unit.phase = ContainerPhase::Docking;
            }
        } else if !matches!(unit.phase, ContainerPhase::Drifting { .. }) {
            unit.phase = ContainerPhase::Floating;
        }
        true
    });
    docked
}
