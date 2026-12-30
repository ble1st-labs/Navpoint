//! Kopplung zweier Schiffe an ihren Luftschleusen.
//!
//! Das anfliegende Schiff wird wie beim Stationsdocking geführt: erst zu
//! einem Punkt vor der Schleuse, dann geradeaus heran.  Danach fährt die
//! Harmonika-Schleusenbrücke aus, erst dann gilt das Paar als gekoppelt.  Der
//! Partner hält still, das Paar bleibt liegen, bis einer der beiden die
//! Kopplung löst.
//!
//! Schiffe ab Klasse M liegen Bord an Bord.  Ein S-Schiff legt dagegen mit
//! dem Cockpit voran im rechten Winkel an die Flankenschleuse seines Partners;
//! die Brücke passt ihre Mündung der Cockpitgröße an ([`bow_port`]).  Beim
//! Ablegen setzt ein solches Paar erst gerade auseinander, bevor der Pilot
//! wieder steuert.

use crate::fleet::model_of;
use bevy_ecs::prelude::*;
use bevy_math::{EulerRot, Mat3, Quat, Vec2, Vec3};

use crate::{
    DockedTo, Docks, EscapePodEjected, Heading, NpcMiner, NpcShip, NpcTrader, Position, SalvagePod,
    ShipClassId, ShipState, SimulationEvent, SimulationEvents, Station, ThrusterState, Velocity,
};

/// Farthest way from where a ship is to where it will lie.
pub const COUPLING_RANGE: f32 = 90.0;
/// Fastest a ship may be when its pilot asks to couple.
pub const COUPLING_MAX_SPEED: f32 = 60.0;
/// Distance beside the mated position from which the ship closes in.
pub const COUPLING_STANDOFF: f32 = 20.0;
/// Room left between the two hulls.
pub const COUPLING_GAP: f32 = 1.5;
/// A manoeuvre that has not arrived after this long is given up.
pub const COUPLING_TIMEOUT: f32 = 60.0;
/// Time the airlock bridge takes to reach out, and to draw back.
pub const COUPLING_BRIDGE_SECONDS: f32 = 1.5;
/// Cross section of the bridge at a flank airlock.
pub const COUPLING_HATCH: Vec2 = Vec2::splat(3.0);
/// Room a turning ship keeps beyond its own reach.
const KEEP_OUT_MARGIN: f32 = 1.0;
/// Tolerance on the faces of the keep out box.
const FACE_TOLERANCE: f32 = 0.05;

const GUIDE_SPEED: f32 = 12.0;
const GUIDE_ACCELERATION: f32 = 6.0;
const ALIGN_RATE: f32 = 0.9;

const SCOUT_AIRLOCKS: [Vec3; 2] = [Vec3::new(4.1, -0.2, -1.4), Vec3::new(-4.1, -0.2, -1.4)];
const STANDARD_AIRLOCKS: [Vec3; 2] = [Vec3::new(7.0, 0.3, -2.2), Vec3::new(-7.0, 0.3, -2.2)];
const MINER_AIRLOCKS: [Vec3; 2] = [Vec3::new(15.75, 0.4, -23.0), Vec3::new(-15.75, 0.4, -23.0)];
const HAULER_AIRLOCKS: [Vec3; 4] = [
    Vec3::new(15.0, -2.5, -47.8),
    Vec3::new(-15.0, -2.5, -47.8),
    Vec3::new(14.0, -4.5, 64.0),
    Vec3::new(-14.0, -4.5, 64.0),
];

/// Outer face of every airlock in ship coordinates (+X right, -Z forward).
/// Airlocks sit on the flanks, so the sign of `x` is the way out.  They match
/// `LAYOUT["airlocks"]` of the models, which a test of the game checks.
pub const fn airlocks(class: ShipClassId) -> &'static [Vec3] {
    match class {
        ShipClassId::Scout => &SCOUT_AIRLOCKS,
        ShipClassId::Standard => &STANDARD_AIRLOCKS,
        ShipClassId::Miner => &MINER_AIRLOCKS,
        ShipClassId::Hauler => &HAULER_AIRLOCKS,
        // The small fighters have none yet.
        _ => match model_of(class) {
            Some(model) => model.airlocks,
            None => &[],
        },
    }
}

/// Half width of everything a hull carries: nacelles, arms and containers.
pub const fn coupling_half_beam(class: ShipClassId) -> f32 {
    match class {
        ShipClassId::Scout => 13.2,
        ShipClassId::Standard => 12.7,
        ShipClassId::Miner => 16.8,
        ShipClassId::Hauler => 26.2,
        _ => match model_of(class) {
            Some(model) => model.half_beam(),
            None => 0.0,
        },
    }
}

/// Everything a hull carries, as a box in ship coordinates.
pub const fn coupling_box(class: ShipClassId) -> (Vec3, Vec3) {
    match class {
        ShipClassId::Scout => (
            Vec3::new(-13.24, -1.99, -14.74),
            Vec3::new(13.24, 3.8, 13.5),
        ),
        ShipClassId::Standard => (
            Vec3::new(-12.7, -2.69, -16.29),
            Vec3::new(12.7, 4.548, 15.8),
        ),
        ShipClassId::Miner => (
            Vec3::new(-16.8, -4.84, -51.2),
            Vec3::new(16.8, 13.559, 58.0),
        ),
        ShipClassId::Hauler => (
            Vec3::new(-26.14, -10.24, -86.24),
            Vec3::new(26.14, 21.119, 86.75),
        ),
        _ => match model_of(class) {
            Some(model) => (model.reach_min, model.reach_max),
            None => (Vec3::ZERO, Vec3::ZERO),
        },
    }
}

/// Where the airlock bridge meets the cockpit of an S ship.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BowPort {
    /// Centre of the mouth: the middle of the cockpit, in ship coordinates.
    pub at: Vec3,
    /// Width and height of the cockpit the mouth closes around.
    pub mouth: Vec2,
}

const fn bow(y: f32, z: f32, width: f32, height: f32) -> Option<BowPort> {
    Some(BowPort {
        at: Vec3::new(0.0, y, z),
        mouth: Vec2::new(width, height),
    })
}

/// The cockpit of an S ship, `None` from size M.  The places match the cockpit
/// capsules of the models (`LAYOUT["cockpit"]`), which a test of the game
/// checks; the sizes are the bounds of the capsule models.
pub const fn bow_port(class: ShipClassId) -> Option<BowPort> {
    match class {
        ShipClassId::Scout => bow(1.2, -3.3, 2.6, 2.4),
        ShipClassId::Standard => bow(2.4, -8.0, 4.2, 3.4),
        ShipClassId::Depesche => bow(2.4, -7.2, 2.6, 3.3),
        ShipClassId::Sperber => bow(2.3, -3.8, 2.1, 3.6),
        ShipClassId::Habicht => bow(2.6, -6.4, 3.0, 3.6),
        ShipClassId::Storch => bow(3.4, -5.2, 4.2, 3.9),
        ShipClassId::Schwalbe => bow(2.0, -9.6, 3.4, 3.3),
        ShipClassId::Maulwurf | ShipClassId::Libelle => bow(3.9, -6.8, 4.4, 4.4),
        _ => None,
    }
}

/// The place of a ship at which it couples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CouplingPort {
    /// Index into [`airlocks`] of the own class.
    Airlock(usize),
    /// The cockpit of an S ship, nose first.
    Bow,
}

/// A port in ship coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortFrame {
    pub at: Vec3,
    /// The way out of the port.
    pub out: Vec3,
    /// How far the whole ship reaches that way from its origin.
    pub extent: f32,
}

/// `None` for a port the class does not have.
pub fn port_frame(class: ShipClassId, port: CouplingPort) -> Option<PortFrame> {
    match port {
        CouplingPort::Airlock(index) => {
            let at = *airlocks(class).get(index)?;
            Some(PortFrame {
                at,
                out: Vec3::new(at.x.signum(), 0.0, 0.0),
                extent: coupling_half_beam(class),
            })
        }
        CouplingPort::Bow => Some(PortFrame {
            at: bow_port(class)?.at,
            out: Vec3::NEG_Z,
            extent: -coupling_box(class).0.z,
        }),
    }
}

/// Which ports of a ship of `class` and its partner of class `other` fit each
/// other: an S ship goes nose first to a flank airlock, the one which asks
/// for it if both could; from size M on two flanks meet.
fn port_pairs(class: ShipClassId, other: ShipClassId) -> Vec<(CouplingPort, CouplingPort)> {
    let flanks = |class| (0..airlocks(class).len()).map(CouplingPort::Airlock);
    let small = |class| bow_port(class).is_some();
    if small(class) && !airlocks(other).is_empty() {
        flanks(other)
            .map(|theirs| (CouplingPort::Bow, theirs))
            .collect()
    } else if small(other) {
        flanks(class).map(|own| (own, CouplingPort::Bow)).collect()
    } else if small(class) {
        Vec::new()
    } else {
        flanks(class)
            .flat_map(|own| flanks(other).map(move |theirs| (own, theirs)))
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CouplingPhase {
    /// The partner of a guided ship: it holds still.
    Holding,
    /// Flying to the point beside the partner.
    Approach,
    /// Closing in on the airlock.
    Entering,
    /// Mated.
    Coupled,
    /// In place, the airlock bridge is reaching out.
    Bridging,
    /// The bridge is drawing back.
    Retracting,
    /// A nose first pair backs apart before the pilot steers again.
    Departing,
}

/// Held by both ships of a pair.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Coupling {
    pub partner: Entity,
    pub phase: CouplingPhase,
    /// The own side of the pair.
    pub port: CouplingPort,
    /// Time the manoeuvre has taken; while the bridge moves, how far it is out
    /// in seconds.
    pub seconds: f32,
    /// Speed along the guided path.
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CouplingError {
    SameShip,
    /// Gone, ejected, docked at a station or otherwise not able to couple.
    Unavailable,
    /// One of the two is already part of a pair.
    Busy,
    /// Neither has an airlock the other could use.
    NoAirlock,
    /// The ship flies itself and cannot be the one that moves.
    NotPilotable,
    OutOfRange,
    TooFast,
}

impl std::fmt::Display for CouplingError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::SameShip => "a ship cannot couple with itself",
            Self::Unavailable => "the ship cannot couple now",
            Self::Busy => "the ship is already coupled",
            Self::NoAirlock => "neither ship has an airlock for the other",
            Self::NotPilotable => "the ship flies itself and cannot approach",
            Self::OutOfRange => "the partner is out of range",
            Self::TooFast => "the ship is too fast to couple",
        })
    }
}

impl std::error::Error for CouplingError {}

/// Whether the ship could be part of a new pair; returns its class.
fn available(world: &World, ship: Entity) -> Result<ShipClassId, CouplingError> {
    let class = world
        .get::<ShipState>(ship)
        .map(|state| state.class.id)
        .ok_or(CouplingError::Unavailable)?;
    if world.get::<Coupling>(ship).is_some() {
        return Err(CouplingError::Busy);
    }
    let manoeuvring = world
        .get::<Docks>(ship)
        .is_some_and(|docks| docks.active().is_some());
    if world.get::<Position>(ship).is_none()
        || world.get::<Heading>(ship).is_none()
        || world.get::<EscapePodEjected>(ship).is_some()
        || world.get::<DockedTo>(ship).is_some()
        || world.get::<SalvagePod>(ship).is_some_and(|pod| pod.recall)
        || manoeuvring
    {
        return Err(CouplingError::Unavailable);
    }
    Ok(class)
}

fn pilotable(world: &World, ship: Entity) -> bool {
    world.get::<NpcShip>(ship).is_none()
        && world.get::<NpcTrader>(ship).is_none()
        && world.get::<NpcMiner>(ship).is_none()
}

/// Heading, about the up axis, of a horizontal way in ship coordinates.
fn yaw_of(way: Vec3) -> f32 {
    (-way.x).atan2(-way.z)
}

/// Where a ship of `class` lies when its port `own` meets port `theirs` of a
/// partner at `position` with `rotation`: position, rotation and the way out
/// of the partner's port.  The two look at each other, the whole of each ship
/// stays on its own side of the gap, and the bridge spans the rest.
fn mated(
    class: ShipClassId,
    own: CouplingPort,
    partner: ShipClassId,
    theirs: CouplingPort,
    position: Vec3,
    rotation: Quat,
) -> Option<(Vec3, Quat, Vec3)> {
    let own = port_frame(class, own)?;
    let theirs = port_frame(partner, theirs)?;
    let facing = rotation * Quat::from_rotation_y(yaw_of(-theirs.out) - yaw_of(own.out));
    let out = rotation * theirs.out;
    let between = own.extent + theirs.extent + COUPLING_GAP;
    let bridge = between - own.at.dot(own.out) - theirs.at.dot(theirs.out);
    let at = position + rotation * theirs.at + out * bridge - facing * own.at;
    Some((at, facing, out))
}

/// Where `ship` lies, or will lie, at its partner.
pub fn coupled_pose(world: &World, ship: Entity) -> Option<(Vec3, Quat, Vec3)> {
    let coupling = world.get::<Coupling>(ship)?;
    let other = world.get::<Coupling>(coupling.partner)?;
    mated(
        world.get::<ShipState>(ship)?.class.id,
        coupling.port,
        world.get::<ShipState>(coupling.partner)?.class.id,
        other.port,
        world.get::<Position>(coupling.partner)?.0,
        world.get::<Heading>(coupling.partner)?.rotation(),
    )
}

/// The ports of the two which ask for the shortest manoeuvre, and its length.
fn best_pair(
    world: &World,
    ship: Entity,
    class: ShipClassId,
    partner: Entity,
    other: ShipClassId,
) -> Option<(CouplingPort, CouplingPort, f32)> {
    let from = world.get::<Position>(ship)?.0;
    let heading = world.get::<Heading>(ship)?.rotation();
    let position = world.get::<Position>(partner)?.0;
    let rotation = world.get::<Heading>(partner)?.rotation();
    let mut best: Option<(f32, CouplingPort, CouplingPort, f32)> = None;
    for (own, theirs) in port_pairs(class, other) {
        let (at, facing, _) = mated(class, own, other, theirs, position, rotation)?;
        let distance = from.distance(at);
        // A turn costs as much as a few units of way.
        let cost = distance + 10.0 * heading.angle_between(facing);
        if best.is_none_or(|(so_far, ..)| cost < so_far) {
            best = Some((cost, own, theirs, distance));
        }
    }
    best.map(|(_, own, theirs, distance)| (own, theirs, distance))
}

/// How far the farthest corner of a ship is from its origin.
fn reach(class: ShipClassId) -> f32 {
    let (min, max) = coupling_box(class);
    min.abs().max(max.abs()).length()
}

/// Whether a ship at `from`, turned by `turn` against the partner, lies wholly
/// over, under, beside or beyond it along an axis other than `axis`.
fn passes_along(
    class: ShipClassId,
    partner: ShipClassId,
    from: Vec3,
    turn: Quat,
    axis: usize,
) -> bool {
    let (min, max) = coupling_box(class);
    let centre = from + turn * ((min + max) / 2.0);
    let half = Mat3::from_quat(turn).abs() * ((max - min) / 2.0);
    let (low, high) = coupling_box(partner);
    (0..3).any(|i| i != axis && (centre[i] - half[i] >= high[i] || centre[i] + half[i] <= low[i]))
}

/// The point a guided ship makes for in the frame of its partner: the point
/// `standoff` in front of the port, or a corner on the way around the box in
/// which a turning ship could touch the partner.  The second value says whether
/// the ship is outside that box and may turn.  `passing` ships can move along
/// the way of the port without meeting the partner.
fn route(
    from: Vec3,
    standoff: Vec3,
    out: Vec3,
    low: Vec3,
    high: Vec3,
    passing: bool,
) -> (Vec3, bool) {
    let axis = if out.x.abs() > 0.5 { 0 } else { 2 };
    let side = out[axis].signum();
    let (face, far_face) = if side > 0.0 {
        (high[axis], -low[axis])
    } else {
        (-low[axis], high[axis])
    };
    let beside =
        |i: usize| from[i] <= low[i] + FACE_TOLERANCE || from[i] >= high[i] - FACE_TOLERANCE;
    let inside = (0..3).all(|i| !beside(i));
    let mut corner = from;
    if side * from[axis] >= face - FACE_TOLERANCE {
        // Already in front of the port.
        return (standoff, true);
    } else if (0..3).any(|i| i != axis && beside(i)) {
        corner[axis] = standoff[axis];
    } else if !inside {
        // Behind the partner: over or under it.
        corner.y = if from.y >= (low.y + high.y) / 2.0 {
            high.y
        } else {
            low.y
        };
    } else {
        // Close to the hull: straight away from it, without turning.
        corner[axis] = if passing || side * from[axis] > 0.0 {
            standoff[axis]
        } else {
            -side * far_face
        };
    }
    (corner, !inside)
}

/// The point in front of the port from which a ship closes in, or to which it
/// backs off, and for nose first pairs the way there around the partner.
fn waypoint(
    world: &World,
    ship: Entity,
    at: Vec3,
    out: Vec3,
    from: Vec3,
) -> Option<(Vec3, Vec3, bool)> {
    let coupling = world.get::<Coupling>(ship)?;
    let other = world.get::<Coupling>(coupling.partner)?;
    if coupling.port != CouplingPort::Bow && other.port != CouplingPort::Bow {
        let standoff = at + out * COUPLING_STANDOFF;
        return Some((standoff, standoff, true));
    }
    let class = world.get::<ShipState>(ship)?.class.id;
    let partner = world.get::<ShipState>(coupling.partner)?.class.id;
    let position = world.get::<Position>(coupling.partner)?.0;
    let rotation = world.get::<Heading>(coupling.partner)?.rotation();
    let local = |point: Vec3| rotation.inverse() * (point - position);
    let room = Vec3::splat(reach(class) + KEEP_OUT_MARGIN);
    let (min, max) = coupling_box(partner);
    let (low, high) = (min - room, max + room);
    let way = port_frame(partner, other.port)?.out;
    let axis = if way.x.abs() > 0.5 { 0 } else { 2 };
    let face = if way[axis] > 0.0 {
        high[axis]
    } else {
        -low[axis]
    };
    // Far enough out that the ship may turn there.
    let distance = (face - local(at).dot(way)).max(COUPLING_STANDOFF);
    let standoff = at + out * distance;
    let turn = rotation.inverse() * world.get::<Heading>(ship)?.rotation();
    let passing = passes_along(class, partner, local(from), turn, axis);
    let (next, clear) = route(local(from), local(standoff), way, low, high, passing);
    Some((standoff, position + rotation * next, clear))
}

/// The airlock bridge of a pair, from the flank airlock to the other port.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bridge {
    /// At the flank airlock.
    pub root: Vec3,
    /// Where the mouth is now.
    pub tip: Vec3,
    /// From `root` towards the other port.
    pub way: Vec3,
    pub up: Vec3,
    /// Width and height at the root.
    pub hatch: Vec2,
    /// Width and height of the mouth.
    pub mouth: Vec2,
    /// `0..=1`; the pair is coupled only at `1`.
    pub extension: f32,
}

/// The bridge of the pair `ship` flies in; `None` for the partner which holds
/// still and while no bridge is out.
pub fn coupling_bridge(world: &World, ship: Entity) -> Option<Bridge> {
    let coupling = world.get::<Coupling>(ship)?;
    let extension = match coupling.phase {
        CouplingPhase::Coupled => 1.0,
        CouplingPhase::Bridging | CouplingPhase::Retracting => {
            (coupling.seconds / COUPLING_BRIDGE_SECONDS).clamp(0.0, 1.0)
        }
        _ => return None,
    };
    let other = world.get::<Coupling>(coupling.partner)?;
    let end = |ship: Entity, port: CouplingPort| {
        let class = world.get::<ShipState>(ship)?.class.id;
        let rotation = world.get::<Heading>(ship)?.rotation();
        let at = world.get::<Position>(ship)?.0 + rotation * port_frame(class, port)?.at;
        let size = match port {
            CouplingPort::Bow => bow_port(class)?.mouth,
            CouplingPort::Airlock(_) => COUPLING_HATCH,
        };
        Some((at, size, rotation * Vec3::Y))
    };
    let own = end(ship, coupling.port)?;
    let theirs = end(coupling.partner, other.port)?;
    // The bridge comes out of the flank airlock.
    let (root, far) = if matches!(other.port, CouplingPort::Airlock(_)) {
        (theirs, own)
    } else {
        (own, theirs)
    };
    Some(Bridge {
        root: root.0,
        tip: root.0.lerp(far.0, extension),
        way: (far.0 - root.0).normalize_or_zero(),
        up: root.2,
        hatch: root.1,
        mouth: root.1.lerp(far.1, extension),
        extension,
    })
}

fn hold_still(world: &mut World, ship: Entity) {
    if let Some(mut velocity) = world.get_mut::<Velocity>(ship) {
        velocity.0 = Vec3::ZERO;
    }
    if let Some(mut thrusters) = world.get_mut::<ThrusterState>(ship) {
        *thrusters = ThrusterState::default();
    }
}

fn announce(world: &mut World, event: SimulationEvent) {
    if let Some(mut events) = world.get_resource_mut::<SimulationEvents>() {
        events.items.push(event);
    }
}

/// `ship` flies to `partner` and mates with it.
pub fn request_coupling(
    world: &mut World,
    ship: Entity,
    partner: Entity,
) -> Result<(), CouplingError> {
    if ship == partner {
        return Err(CouplingError::SameShip);
    }
    let class = available(world, ship)?;
    let other = available(world, partner)?;
    if !pilotable(world, ship) {
        return Err(CouplingError::NotPilotable);
    }
    let speed = world.get::<Velocity>(ship).map_or(0.0, |v| v.0.length());
    if speed > COUPLING_MAX_SPEED {
        return Err(CouplingError::TooFast);
    }
    let (own, theirs, distance) =
        best_pair(world, ship, class, partner, other).ok_or(CouplingError::NoAirlock)?;
    if distance > COUPLING_RANGE {
        return Err(CouplingError::OutOfRange);
    }
    let pair = |partner, phase, port| Coupling {
        partner,
        phase,
        port,
        seconds: 0.0,
        speed: 0.0,
    };
    world
        .entity_mut(ship)
        .insert(pair(partner, CouplingPhase::Approach, own));
    world
        .entity_mut(partner)
        .insert(pair(ship, CouplingPhase::Holding, theirs));
    hold_still(world, partner);
    Ok(())
}

/// Ask to end the coupling of `ship`, mated or still approaching.  A bridge
/// which is out draws back first, and a nose first pair then backs apart
/// before the pilot steers again.  Returns whether there was a coupling.
pub fn release_coupling(world: &mut World, ship: Entity) -> bool {
    let Some(own) = world.get::<Coupling>(ship).copied() else {
        return false;
    };
    // The manoeuvre is kept by the ship which flies it.
    let other = world.get::<Coupling>(own.partner).copied();
    let (flown, mut coupling, held) = match other {
        Some(other) if own.phase == CouplingPhase::Holding => (own.partner, other, own),
        Some(other) => (ship, own, other),
        None => {
            end_coupling(world, ship);
            return true;
        }
    };
    let nose_first = coupling.port == CouplingPort::Bow || held.port == CouplingPort::Bow;
    match coupling.phase {
        CouplingPhase::Coupled => {
            coupling.phase = CouplingPhase::Retracting;
            coupling.seconds = COUPLING_BRIDGE_SECONDS;
        }
        CouplingPhase::Bridging => coupling.phase = CouplingPhase::Retracting,
        CouplingPhase::Entering if nose_first => {
            coupling.phase = CouplingPhase::Departing;
            coupling.seconds = 0.0;
            coupling.speed = 0.0;
        }
        CouplingPhase::Retracting | CouplingPhase::Departing => return true,
        CouplingPhase::Entering | CouplingPhase::Approach | CouplingPhase::Holding => {
            end_coupling(world, ship);
            return true;
        }
    }
    world.entity_mut(flown).insert(coupling);
    true
}

/// Part the pair of `ship` at once.  Both ships stay where they are.
fn end_coupling(world: &mut World, ship: Entity) {
    let Some(partner) = world.get::<Coupling>(ship).map(|coupling| coupling.partner) else {
        return;
    };
    world.entity_mut(ship).remove::<Coupling>();
    hold_still(world, ship);
    if let Ok(mut entity) = world.get_entity_mut(partner)
        && entity
            .get::<Coupling>()
            .is_some_and(|coupling| coupling.partner == ship)
    {
        entity.remove::<Coupling>();
    }
    announce(world, SimulationEvent::Uncoupled { ship, partner });
}

/// Whether the ship is near enough to a station for `E` to dock there.
fn at_station(world: &mut World, ship: Entity) -> bool {
    let Some(position) = world.get::<Position>(ship).map(|position| position.0) else {
        return false;
    };
    let mut stations = world.query::<(&Station, &Position)>();
    stations
        .iter(world)
        .any(|(station, place)| place.0.distance(position) <= station.docking_radius)
}

/// The closest ship `ship` could couple with now.  Next to a station there is
/// none, `E` belongs to the station there.
pub fn coupling_candidate(world: &mut World, ship: Entity) -> Option<Entity> {
    if at_station(world, ship) {
        return None;
    }
    let class = available(world, ship).ok()?;
    let speed = world.get::<Velocity>(ship).map_or(0.0, |v| v.0.length());
    if !pilotable(world, ship) || speed > COUPLING_MAX_SPEED {
        return None;
    }
    let others = {
        let mut ships = world.query_filtered::<Entity, With<ShipState>>();
        ships
            .iter(world)
            .filter(|&other| other != ship)
            .collect::<Vec<_>>()
    };
    others
        .into_iter()
        .filter_map(|other| {
            let their = available(world, other).ok()?;
            let (_, _, distance) = best_pair(world, ship, class, other, their)?;
            (distance <= COUPLING_RANGE).then_some((distance, other))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.to_bits().cmp(&b.1.to_bits())))
        .map(|(_, other)| other)
}

/// `E` away from docks and stations: couple with the closest ship in range.
pub(crate) fn couple_nearest(world: &mut World, ship: Entity) {
    if let Some(other) = coupling_candidate(world, ship) {
        // A refusal here only means there is nothing to do.
        let _ = request_coupling(world, ship, other);
    }
}

/// Release the pairs that cannot stay together: a partner gone or ejected,
/// or a manoeuvre that does not arrive.
pub(crate) fn check_couplings(world: &mut World) {
    let pairs = {
        let mut ships = world.query::<(Entity, &Coupling)>();
        let mut pairs = ships
            .iter(world)
            .map(|(ship, coupling)| (ship, *coupling))
            .collect::<Vec<_>>();
        pairs.sort_by_key(|(ship, _)| ship.to_bits());
        pairs
    };
    for (ship, coupling) in pairs {
        let partner = coupling.partner;
        let mutual = world
            .get_entity(partner)
            .ok()
            .and_then(|entity| entity.get::<Coupling>().map(|other| other.partner == ship))
            .unwrap_or(false);
        let broken = !mutual
            || [ship, partner].iter().any(|&entity| {
                world.get::<EscapePodEjected>(entity).is_some()
                    || world.get::<DockedTo>(entity).is_some()
                    || world.get::<ShipState>(entity).is_none()
            })
            || (matches!(
                coupling.phase,
                CouplingPhase::Approach | CouplingPhase::Entering | CouplingPhase::Departing
            ) && coupling.seconds > COUPLING_TIMEOUT);
        if broken {
            end_coupling(world, ship);
        }
    }
}

/// One tick of the coupling of a player ship.  Returns `true` while it, not
/// the pilot, moves the ship.
pub(crate) fn fly_coupling(world: &mut World, ship: Entity, delta: f32) -> bool {
    let Some(mut coupling) = world.get::<Coupling>(ship).copied() else {
        return false;
    };
    if coupling.phase == CouplingPhase::Holding {
        hold_still(world, ship);
        return true;
    }
    let (Some((at, facing, out)), Some(position), Some(heading)) = (
        coupled_pose(world, ship),
        world.get::<Position>(ship).map(|position| position.0),
        world.get::<Heading>(ship).copied(),
    ) else {
        hold_still(world, ship);
        return true;
    };
    let heading_of = |rotation: Quat| {
        let (yaw, pitch, roll) = rotation.to_euler(EulerRot::YXZ);
        Heading {
            yaw: yaw.rem_euclid(core::f32::consts::TAU),
            pitch,
            roll,
        }
    };
    if matches!(
        coupling.phase,
        CouplingPhase::Coupled | CouplingPhase::Bridging | CouplingPhase::Retracting
    ) {
        world
            .entity_mut(ship)
            .insert((Position(at), heading_of(facing)));
        hold_still(world, ship);
        match coupling.phase {
            CouplingPhase::Bridging => {
                coupling.seconds += delta;
                if coupling.seconds >= COUPLING_BRIDGE_SECONDS {
                    coupling.phase = CouplingPhase::Coupled;
                    coupling.seconds = COUPLING_BRIDGE_SECONDS;
                    announce(
                        world,
                        SimulationEvent::Coupled {
                            ship,
                            partner: coupling.partner,
                        },
                    );
                }
                world.entity_mut(ship).insert(coupling);
            }
            CouplingPhase::Retracting => {
                coupling.seconds -= delta;
                if coupling.seconds > 0.0 {
                    world.entity_mut(ship).insert(coupling);
                    return true;
                }
                let nose_first = coupling.port == CouplingPort::Bow
                    || world
                        .get::<Coupling>(coupling.partner)
                        .is_some_and(|other| other.port == CouplingPort::Bow);
                if nose_first {
                    coupling.phase = CouplingPhase::Departing;
                    coupling.seconds = 0.0;
                    coupling.speed = 0.0;
                    world.entity_mut(ship).insert(coupling);
                } else {
                    end_coupling(world, ship);
                }
            }
            _ => {}
        }
        return true;
    }

    let Some((standoff, next_point, clear)) = waypoint(world, ship, at, out, position) else {
        hold_still(world, ship);
        return true;
    };
    let goal = match coupling.phase {
        CouplingPhase::Approach => next_point,
        CouplingPhase::Departing => standoff,
        _ => at,
    };
    let distance = position.distance(goal);
    let previous = coupling.speed;
    let limit = (2.0 * GUIDE_ACCELERATION * distance)
        .sqrt()
        .clamp(0.5, GUIDE_SPEED);
    coupling.speed = (coupling.speed + GUIDE_ACCELERATION * delta).min(limit);
    let direction = (goal - position).normalize_or_zero();
    let arrived = distance <= coupling.speed * delta;
    let next = if arrived {
        goal
    } else {
        position + direction * coupling.speed * delta
    };

    let rotation = heading.rotation();
    let angle = rotation.angle_between(facing);
    // Turning close to the partner would sweep through its hull.
    let turns = coupling.phase != CouplingPhase::Approach || clear;
    let aligned = turns && angle <= ALIGN_RATE * delta;
    let turned = if !turns {
        rotation
    } else if aligned {
        facing
    } else {
        rotation.slerp(facing, ALIGN_RATE * delta / angle)
    };
    // Thrust for presentation, in the ship's frame; braking fires against travel.
    let local = turned.inverse() * direction;
    let sign = if coupling.speed < previous { -1.0 } else { 1.0 };
    let thrust = if arrived {
        Vec3::ZERO
    } else {
        Vec3::new(local.x, local.y, -local.z) * sign
    };
    let velocity = if arrived {
        Vec3::ZERO
    } else {
        direction * coupling.speed
    };
    coupling.seconds += delta;
    let mut parted = false;
    if arrived {
        coupling.speed = 0.0;
        match coupling.phase {
            // Corners of the way around the partner are only passed.
            CouplingPhase::Approach if aligned && goal.distance(standoff) < FACE_TOLERANCE => {
                coupling.phase = CouplingPhase::Entering;
            }
            CouplingPhase::Entering if aligned => {
                coupling.phase = CouplingPhase::Bridging;
                coupling.seconds = 0.0;
            }
            CouplingPhase::Departing => parted = true,
            _ => {}
        }
    }
    world.entity_mut(ship).insert((
        coupling,
        Position(next),
        Velocity(velocity),
        heading_of(turned),
        ThrusterState {
            thrust,
            ..ThrusterState::default()
        },
    ));
    if parted {
        end_coupling(world, ship);
    }
    true
}
