//! Kapselbergung (design.md §4.13): Der Traktorstrahl holt eine fremde
//! Rettungskapsel unter das Schiff.  Bewegung und Andocken sind die der
//! Container; eigene Kapseln sind nie ein Bergungsziel.

use std::collections::VecDeque;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::containers::{
    ContainerPhase, ContainerRig, ContainerUnit, ShipPose, Surroundings, advance_containers,
    release_unit, tractor_reach,
};
use crate::definitions::ShipClassId;
use crate::freight::{FreightLink, FreightSize, carried_boxes, containers_of};
use crate::state::ShipState;
use crate::tractor::{ObjectShape, TractorHold, TractorHolds, obstacles, pod_shape};
use crate::{
    DockedTo, EscapePodEjected, Heading, Position, SCOUT_RIG, SimulationConfig, TestSector,
    Velocity,
};

/// The medium pod the beams grip.
pub const SALVAGE_POD_SHAPE: ObjectShape = pod_shape(ShipClassId::Standard);

/// The pod takes the scout's container niche while that is empty.
pub static POD_NICHE_RIG: ContainerRig = ContainerRig {
    berths: &[Vec3::new(0.0, -1.15, 1.0)],
    volume: 0.0,
    side: false,
    hold_gap: 9.0,
    hull: Vec3::new(13.0, 1.8, 14.5),
    holds: 1,
    occluders: SCOUT_RIG.occluders,
    projectors: SCOUT_RIG.projectors,
};

/// Otherwise it is clamped right below the container.
pub static POD_BELOW_RIG: ContainerRig = ContainerRig {
    berths: &[Vec3::new(0.0, -4.6, 1.0)],
    volume: 0.0,
    side: false,
    hold_gap: 7.0,
    hull: Vec3::new(13.0, 3.0, 14.5),
    holds: 1,
    occluders: SCOUT_RIG.occluders,
    projectors: SCOUT_RIG.projectors,
};

/// The one medium pod a ship can recover, tracked on that ship.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct SalvagePod {
    pub sector: u32,
    /// A capsule of this very ship, which it can never take in.
    pub own: bool,
    /// The tractor beam is fetching it.
    pub recall: bool,
    /// Clamped below the ship; `true` while it sits in the container niche.
    pub mounted: Option<bool>,
    pub unit: ContainerUnit,
}

impl SalvagePod {
    pub fn rig(&self, niche_free: bool) -> &'static ContainerRig {
        if self.mounted.unwrap_or(niche_free) {
            &POD_NICHE_RIG
        } else {
            &POD_BELOW_RIG
        }
    }

    /// While the pod is held, the containers cannot be released or fetched.
    pub fn blocks_containers(&self) -> bool {
        self.recall || self.mounted.is_some()
    }
}

#[derive(Resource, Debug, Default)]
pub struct SalvageRequestQueue {
    requests: VecDeque<Entity>,
}

/// Fetch the pod, stop fetching it, or let a mounted one go.
pub fn queue_salvage_toggle(world: &mut World, ship: Entity) {
    world.init_resource::<SalvageRequestQueue>();
    world
        .resource_mut::<SalvageRequestQueue>()
        .requests
        .push_back(ship);
}

/// Put a foreign medium pod adrift at `position` for `ship` to recover.
pub fn spawn_salvage_pod(world: &mut World, ship: Entity, position: Vec3) {
    let sector = world.resource::<TestSector>().id;
    world.entity_mut(ship).insert(SalvagePod {
        sector,
        own: false,
        recall: false,
        mounted: None,
        unit: ContainerUnit {
            berth: 0,
            position,
            phase: ContainerPhase::Floating,
            volume: 0.0,
            mass: 0.0,
            cargo: Vec::new(),
        },
    });
}

fn pose_of(world: &World, ship: Entity) -> Option<ShipPose> {
    Some(ShipPose::new(
        world.get::<Position>(ship)?.0,
        *world.get::<Heading>(ship)?,
        world.get::<Velocity>(ship)?.0,
    ))
}

/// The pod takes the scout's container place while no container sits in it.
fn niche_free(world: &mut World, ship: Entity) -> bool {
    !containers_of(world, ship)
        .iter()
        .any(|(_, c)| c.link == FreightLink::Mounted(ship) && c.unit.berth == 0)
}

pub(crate) fn process_salvage_requests(world: &mut World) {
    let Some(mut queue) = world.get_resource_mut::<SalvageRequestQueue>() else {
        return;
    };
    for ship in std::mem::take(&mut queue.requests) {
        let scout = world
            .get::<ShipState>(ship)
            .is_some_and(|state| state.class.id == ShipClassId::Scout);
        // The beams do one job at a time, and a large container below the
        // scout leaves no room for a capsule.
        let containers = containers_of(world, ship);
        let fetching_containers = containers
            .iter()
            .any(|(_, c)| c.link == FreightLink::Fetching(ship));
        if !scout
            || containers.iter().any(|(_, c)| c.size == FreightSize::Large)
            || world.get::<EscapePodEjected>(ship).is_some()
            || world.get::<DockedTo>(ship).is_some()
            || world
                .get::<crate::docking::Docks>(ship)
                .is_some_and(crate::docking::Docks::in_berth)
        {
            continue;
        }
        let pose = pose_of(world, ship);
        let free = niche_free(world, ship);
        let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
        let (Some(pose), Some(mut pod)) = (pose, world.get_mut::<SalvagePod>(ship)) else {
            continue;
        };
        if pod.own || Some(pod.sector) != sector {
            continue;
        }
        if pod.mounted.is_some() {
            let rig = pod.rig(free);
            pod.unit = release_unit(rig, &pose, 0);
            pod.mounted = None;
        } else if pod.recall {
            pod.recall = false;
        } else if !fetching_containers {
            let reach = tractor_reach(pod.rig(free));
            pod.recall = pod.unit.position.distance(pose.position) <= reach;
        }
    }
}

pub(crate) fn update_salvage(world: &mut World, config: SimulationConfig) {
    let Some((sector, ship)) = world.get_resource::<TestSector>().map(|s| (s.id, s.player)) else {
        return;
    };
    let Some(pose) = pose_of(world, ship) else {
        return;
    };
    let free = niche_free(world, ship);
    let ejected = world.get::<EscapePodEjected>(ship).is_some();
    let Some(mut pod) = world.get_mut::<SalvagePod>(ship) else {
        return;
    };
    if ejected {
        pod.recall = false;
        pod.mounted = None;
    }
    let rig = pod.rig(free);
    if pod.mounted.is_some() {
        // A clamped pod travels with the ship, also through a jump gate.
        pod.sector = sector;
        pod.unit.position = pose.world(rig.berths[0]);
        return;
    }
    if pod.sector != sector {
        pod.recall = false;
        return;
    }
    let mut units = vec![pod.unit.clone()];
    let recall = pod.recall;
    let carried = carried_boxes(world, ship);
    let others = obstacles(world, &[ship]);
    let around = Surroundings {
        carried: &carried,
        obstacles: &others,
    };
    let towing = advance_containers(
        rig,
        &pose,
        &mut units,
        &[SALVAGE_POD_SHAPE],
        &around,
        recall,
        config.fixed_delta_seconds,
    );
    for (_, grip) in &towing.grips {
        let hold = TractorHold::new(
            ship,
            ship,
            grip,
            |index| rig.projectors[index].position,
            |local| pose.world(local),
        );
        world.get_resource_or_init::<TractorHolds>().0.push(hold);
    }
    let Some(mut pod) = world.get_mut::<SalvagePod>(ship) else {
        return;
    };
    if let Some(mut unit) = towing.docked.into_iter().next() {
        unit.phase = ContainerPhase::Floating;
        pod.mounted = Some(free);
        pod.recall = false;
        pod.unit = unit;
    } else if let Some(unit) = units.pop() {
        pod.unit = unit;
    }
}
