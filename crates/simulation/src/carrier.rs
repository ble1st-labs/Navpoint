//! Andocken am Werftschiff Amboss (design.md §4.14).  Der Pilot fragt mit `E`
//! an und fliegt zum Anflugpunkt über der Bucht; ab dort übernimmt die
//! Leitführung: ausrichten, senkrecht absenken und wieder heraus.

use bevy_ecs::prelude::*;
use bevy_math::{EulerRot, Quat, Vec3};

use crate::containers::DetachedContainers;
use crate::definitions::ShipClassId;
use crate::salvage::SalvagePod;
use crate::state::ShipState;
use crate::{DockedTo, EscapePodEjected, Heading, Position, TestSector, ThrusterState, Velocity};

/// `E` asks for a bay this close to its approach point.
pub const GUIDE_REQUEST_RANGE: f32 = 150.0;
/// The guidance takes over this close to the approach point.
pub const GUIDE_CAPTURE_RANGE: f32 = 60.0;
/// Bay centres along the carrier, as modelled in `build_ships.py::werft`.
pub const BAY_Z: [f32; 2] = [-26.0, 16.0];
const CRADLE_Y: f32 = -1.2;
const APPROACH_Y: f32 = 32.5;
/// Above this the scout is clear of the deck and may still break off.
const CLEAR_Y: f32 = 10.0;
const GUIDE_SPEED: f32 = 12.0;
const GUIDE_ACCELERATION: f32 = 6.0;
const ALIGN_RATE: f32 = 0.9;
const DOOR_SECONDS: f32 = 3.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DockPhase {
    #[default]
    Free,
    /// A bay is assigned and open; the pilot flies to its approach point.
    Assigned,
    Aligning,
    Descending,
    Docked,
    Rising,
}

impl DockPhase {
    /// The guidance flies the ship.
    pub fn guided(self) -> bool {
        matches!(self, Self::Aligning | Self::Descending | Self::Rising)
    }

    /// The ship is aboard or on its way in or out: nothing may be released.
    pub fn in_bay(self) -> bool {
        matches!(self, Self::Descending | Self::Docked | Self::Rising)
    }
}

/// The dock ship a player ship knows about, tracked on that ship.  It stands
/// still, its bow towards `yaw`.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct CarrierDock {
    pub sector: u32,
    pub position: Vec3,
    pub yaw: f32,
    pub phase: DockPhase,
    pub bay: usize,
    /// How far the doors of each bay are open, `0..=1`.
    pub doors: [f32; 2],
    /// Speed along the guided path.
    pub speed: f32,
}

impl CarrierDock {
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    pub fn world(&self, local: Vec3) -> Vec3 {
        self.position + self.rotation() * local
    }

    pub fn local(&self, world: Vec3) -> Vec3 {
        self.rotation().inverse() * (world - self.position)
    }

    pub fn approach(&self, bay: usize) -> Vec3 {
        self.world(Vec3::new(0.0, APPROACH_Y, BAY_Z[bay]))
    }

    pub fn cradle(&self, bay: usize) -> Vec3 {
        self.world(Vec3::new(0.0, CRADLE_Y, BAY_Z[bay]))
    }

    pub fn nearest_bay(&self, from: Vec3) -> usize {
        usize::from(self.approach(1).distance(from) < self.approach(0).distance(from))
    }

    /// Next point towards the approach point that does not lead through the hull.
    fn route(&self, from: Vec3) -> Vec3 {
        let p = self.local(from);
        let goal = Vec3::new(0.0, APPROACH_Y, BAY_Z[self.bay]);
        if p.y >= APPROACH_Y - 0.5 {
            return self.world(goal);
        }
        // Below: first out past the flank, then up.
        if p.x.abs() < 44.0 && p.y < 12.0 && p.z.abs() < 100.0 {
            let side = if p.x < 0.0 { -45.0 } else { 45.0 };
            return self.world(Vec3::new(side, p.y, p.z));
        }
        self.world(Vec3::new(p.x, APPROACH_Y, p.z))
    }
}

/// Put a dock ship at `position` for `ship`, bow towards -Z.
pub fn spawn_carrier(world: &mut World, ship: Entity, position: Vec3) {
    let sector = world.resource::<TestSector>().id;
    world.entity_mut(ship).insert(CarrierDock {
        sector,
        position,
        yaw: 0.0,
        phase: DockPhase::Free,
        bay: 0,
        doors: [0.0; 2],
        speed: 0.0,
    });
}

/// Handle `E`.  Returns `true` if the request was meant for the dock ship.
pub(crate) fn request_dock(world: &mut World, ship: Entity) -> bool {
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    let allowed = world.get::<DockedTo>(ship).is_none()
        && world.get::<EscapePodEjected>(ship).is_none()
        && world
            .get::<ShipState>(ship)
            .is_some_and(|state| state.class.id == ShipClassId::Scout)
        && !world
            .get::<DetachedContainers>(ship)
            .is_some_and(|out| out.recall)
        && !world.get::<SalvagePod>(ship).is_some_and(|pod| pod.recall);
    let Some(position) = world.get::<Position>(ship).map(|position| position.0) else {
        return false;
    };
    let Some(mut dock) = world.get_mut::<CarrierDock>(ship) else {
        return false;
    };
    if Some(dock.sector) != sector {
        return false;
    }
    match dock.phase {
        DockPhase::Free => {
            let bay = dock.nearest_bay(position);
            if !allowed || dock.approach(bay).distance(position) > GUIDE_REQUEST_RANGE {
                return false;
            }
            dock.bay = bay;
            dock.phase = DockPhase::Assigned;
        }
        DockPhase::Assigned | DockPhase::Aligning => dock.phase = DockPhase::Free,
        DockPhase::Descending => {
            // Below the deck the manoeuvre is finished.
            if dock.local(position).y > CLEAR_Y {
                dock.phase = DockPhase::Rising;
            }
        }
        DockPhase::Docked => dock.phase = DockPhase::Rising,
        DockPhase::Rising => {}
    }
    true
}

/// One tick of the dock.  Returns `true` while it, not the pilot, moves the ship.
pub(crate) fn fly_dock(world: &mut World, ship: Entity, delta: f32) -> bool {
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    let ejected = world.get::<EscapePodEjected>(ship).is_some();
    let (Some(mut dock), Some(position), Some(heading)) = (
        world.get::<CarrierDock>(ship).cloned(),
        world.get::<Position>(ship).map(|position| position.0),
        world.get::<Heading>(ship).copied(),
    ) else {
        return false;
    };
    if Some(dock.sector) != sector {
        return false;
    }
    if ejected {
        dock.phase = DockPhase::Free;
    }
    let open = matches!(
        dock.phase,
        DockPhase::Assigned | DockPhase::Aligning | DockPhase::Descending | DockPhase::Rising
    );
    for bay in 0..2 {
        let target = if open && bay == dock.bay { 1.0 } else { 0.0 };
        let step = delta / DOOR_SECONDS;
        dock.doors[bay] += (target - dock.doors[bay]).clamp(-step, step);
    }
    if dock.phase == DockPhase::Assigned
        && dock.approach(dock.bay).distance(position) <= GUIDE_CAPTURE_RANGE
    {
        dock.phase = DockPhase::Aligning;
        dock.speed = 0.0;
    }

    let was_guided = dock.phase.guided() || dock.phase == DockPhase::Docked;
    let target = match dock.phase {
        DockPhase::Free | DockPhase::Assigned => None,
        DockPhase::Aligning => Some(dock.route(position)),
        DockPhase::Descending => Some(dock.cradle(dock.bay)),
        DockPhase::Docked => Some(position),
        // The doors open before the ship lifts off.
        DockPhase::Rising if dock.doors[dock.bay] < 1.0 => Some(position),
        DockPhase::Rising => Some(dock.approach(dock.bay)),
    };
    let Some(target) = target else {
        dock.speed = 0.0;
        world.entity_mut(ship).insert(dock);
        return false;
    };

    let goal = if dock.phase == DockPhase::Docked {
        dock.cradle(dock.bay)
    } else {
        target
    };
    let distance = position.distance(goal);
    let previous = dock.speed;
    let limit = (2.0 * GUIDE_ACCELERATION * distance)
        .sqrt()
        .clamp(0.5, GUIDE_SPEED);
    dock.speed = (dock.speed + GUIDE_ACCELERATION * delta).min(limit);
    let direction = (goal - position).normalize_or_zero();
    let arrived = distance <= dock.speed * delta;
    let next = if arrived {
        goal
    } else {
        position + direction * dock.speed * delta
    };

    let level = dock.rotation();
    let rotation = heading.rotation();
    let angle = rotation.angle_between(level);
    let turned = if angle <= ALIGN_RATE * delta {
        level
    } else {
        rotation.slerp(level, ALIGN_RATE * delta / angle)
    };
    let aligned = turned == level;
    let next_heading = if aligned {
        Heading::new(dock.yaw, 0.0)
    } else {
        let (yaw, pitch, roll) = turned.to_euler(EulerRot::YXZ);
        Heading {
            yaw: yaw.rem_euclid(core::f32::consts::TAU),
            pitch,
            roll,
        }
    };

    // Thrust for presentation, in the ship's frame; braking fires against travel.
    let local = turned.inverse() * direction;
    let sign = if dock.speed < previous { -1.0 } else { 1.0 };
    let thrust = if arrived {
        Vec3::ZERO
    } else {
        Vec3::new(local.x, local.y, -local.z) * sign
    };
    let velocity = if arrived {
        Vec3::ZERO
    } else {
        direction * dock.speed
    };
    if arrived {
        dock.speed = 0.0;
    }
    match dock.phase {
        DockPhase::Aligning
            if aligned
                && next.distance(dock.approach(dock.bay)) < 0.05
                && dock.doors[dock.bay] >= 1.0 =>
        {
            dock.phase = DockPhase::Descending;
        }
        DockPhase::Descending if arrived => {
            dock.phase = DockPhase::Docked;
            // A recovered pod is handed over to the dock ship.
            if world
                .get::<SalvagePod>(ship)
                .is_some_and(|pod| pod.mounted.is_some())
            {
                world.entity_mut(ship).remove::<SalvagePod>();
            }
        }
        DockPhase::Rising if arrived && dock.doors[dock.bay] >= 1.0 => dock.phase = DockPhase::Free,
        _ => {}
    }

    world.entity_mut(ship).insert((
        dock,
        Position(next),
        Velocity(velocity),
        next_heading,
        ThrusterState {
            thrust,
            ..ThrusterState::default()
        },
    ));
    was_guided
}

/// Keep a free ship out of the dock ship's hull.
pub(crate) fn resolve_carrier_collision(world: &mut World) {
    const MIN: Vec3 = Vec3::new(-28.0, -20.0, -90.0);
    const MAX: Vec3 = Vec3::new(28.0, 9.0, 84.0);
    let Some((sector, ship)) = world.get_resource::<TestSector>().map(|s| (s.id, s.player)) else {
        return;
    };
    let Some(dock) = world.get::<CarrierDock>(ship).cloned() else {
        return;
    };
    let Some(position) = world.get::<Position>(ship).map(|position| position.0) else {
        return;
    };
    if dock.sector != sector || !matches!(dock.phase, DockPhase::Free | DockPhase::Assigned) {
        return;
    }
    let p = dock.local(position);
    if p.cmple(MIN).any() || p.cmpge(MAX).any() {
        return;
    }
    // Out through the nearest face.
    let (axis, value) = (0..3)
        .flat_map(|axis| [(axis, MIN[axis]), (axis, MAX[axis])])
        .min_by(|a, b| (p[a.0] - a.1).abs().total_cmp(&(p[b.0] - b.1).abs()))
        .expect("six faces");
    let mut out = p;
    out[axis] = value;
    if let Some(mut position) = world.get_mut::<Position>(ship) {
        position.0 = dock.world(out);
    }
    if let Some(mut velocity) = world.get_mut::<Velocity>(ship) {
        let mut local = dock.rotation().inverse() * velocity.0;
        local[axis] = 0.0;
        velocity.0 = dock.rotation() * local;
    }
}
