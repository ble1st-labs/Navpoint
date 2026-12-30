//! Kopplung zweier Schiffe an ihren Luftschleusen.
//!
//! Das anfliegende Schiff wird wie beim Stationsdocking geführt: erst zu
//! einem Punkt neben dem Partner, dann geradeaus an die Schleuse.  Der Partner
//! hält still, ein gekoppeltes Paar bleibt liegen, bis einer der beiden die
//! Kopplung löst.  Die Schiffe liegen Bord an Bord mit so viel Abstand, dass
//! ihre Rümpfe sich nicht durchdringen; den Spalt überbrückt ein Schlauch.

use crate::fleet::model_of;
use bevy_ecs::prelude::*;
use bevy_math::{EulerRot, Quat, Vec3};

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
pub const COUPLING_TIMEOUT: f32 = 30.0;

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
}

/// Held by both ships of a pair.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Coupling {
    pub partner: Entity,
    pub phase: CouplingPhase,
    /// Index into [`airlocks`] of the own class.
    pub airlock: usize,
    /// Time the manoeuvre has taken.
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

/// Where a ship of `class` lies when its airlock `own` meets airlock `theirs`
/// of a partner at `position` with `rotation`: position, rotation and the way
/// out of the partner's airlock.
fn mated(
    class: ShipClassId,
    own: usize,
    partner: ShipClassId,
    theirs: usize,
    position: Vec3,
    rotation: Quat,
) -> Option<(Vec3, Quat, Vec3)> {
    let own = *airlocks(class).get(own)?;
    let theirs = *airlocks(partner).get(theirs)?;
    // The two airlocks face each other: alongside, or turned end for end.
    let turn = if own.x * theirs.x < 0.0 {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_y(core::f32::consts::PI)
    };
    let facing = rotation * turn;
    let out = rotation * Vec3::new(theirs.x.signum(), 0.0, 0.0);
    let between = coupling_half_beam(class) + coupling_half_beam(partner) + COUPLING_GAP;
    let tube = between - own.x.abs() - theirs.x.abs();
    let at = position + rotation * theirs + out * tube - facing * own;
    Some((at, facing, out))
}

/// Where `ship` lies, or will lie, at its partner.
pub fn coupled_pose(world: &World, ship: Entity) -> Option<(Vec3, Quat, Vec3)> {
    let coupling = world.get::<Coupling>(ship)?;
    let other = world.get::<Coupling>(coupling.partner)?;
    mated(
        world.get::<ShipState>(ship)?.class.id,
        coupling.airlock,
        world.get::<ShipState>(coupling.partner)?.class.id,
        other.airlock,
        world.get::<Position>(coupling.partner)?.0,
        world.get::<Heading>(coupling.partner)?.rotation(),
    )
}

/// The airlocks of the two which ask for the shortest manoeuvre, and its
/// length.
fn best_pair(
    world: &World,
    ship: Entity,
    class: ShipClassId,
    partner: Entity,
    other: ShipClassId,
) -> Option<(usize, usize, f32)> {
    let from = world.get::<Position>(ship)?.0;
    let heading = world.get::<Heading>(ship)?.rotation();
    let position = world.get::<Position>(partner)?.0;
    let rotation = world.get::<Heading>(partner)?.rotation();
    let mut best: Option<(f32, usize, usize, f32)> = None;
    for own in 0..airlocks(class).len() {
        for theirs in 0..airlocks(other).len() {
            let (at, facing, _) = mated(class, own, other, theirs, position, rotation)?;
            let distance = from.distance(at);
            // A turn costs as much as a few units of way.
            let cost = distance + 10.0 * heading.angle_between(facing);
            if best.is_none_or(|(so_far, ..)| cost < so_far) {
                best = Some((cost, own, theirs, distance));
            }
        }
    }
    best.map(|(_, own, theirs, distance)| (own, theirs, distance))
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
        best_pair(world, ship, class, partner, other).ok_or(CouplingError::Unavailable)?;
    if distance > COUPLING_RANGE {
        return Err(CouplingError::OutOfRange);
    }
    let pair = |partner, phase, airlock| Coupling {
        partner,
        phase,
        airlock,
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

/// End the coupling of `ship`, mated or still approaching.  Both ships stay
/// where they are.  Returns whether there was one.
pub fn release_coupling(world: &mut World, ship: Entity) -> bool {
    let Some(partner) = world.get::<Coupling>(ship).map(|coupling| coupling.partner) else {
        return false;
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
    true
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
                CouplingPhase::Approach | CouplingPhase::Entering
            ) && coupling.seconds > COUPLING_TIMEOUT);
        if broken {
            release_coupling(world, ship);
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
    if coupling.phase == CouplingPhase::Coupled {
        world
            .entity_mut(ship)
            .insert((Position(at), heading_of(facing)));
        hold_still(world, ship);
        return true;
    }

    let goal = if coupling.phase == CouplingPhase::Approach {
        at + out * COUPLING_STANDOFF
    } else {
        at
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
    let aligned = angle <= ALIGN_RATE * delta;
    let turned = if aligned {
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
    if arrived {
        coupling.speed = 0.0;
        match coupling.phase {
            CouplingPhase::Approach if aligned => coupling.phase = CouplingPhase::Entering,
            CouplingPhase::Entering if aligned => {
                coupling.phase = CouplingPhase::Coupled;
                announce(
                    world,
                    SimulationEvent::Coupled {
                        ship,
                        partner: coupling.partner,
                    },
                );
            }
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
    true
}
