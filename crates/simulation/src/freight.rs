//! Außencontainer als eigenständige Dinge (design.md §4.11, §4.14): Alles, was
//! abwerfbar ist, ist eine eigene Entität mit eigener Ladung.  Kein Container
//! gehört einem Schiff; jedes Schiff kann jeden mit dem Traktorstrahl holen.
//! Wie viele passen, hängt von seiner Größe ab.  Nur der Rumpfraum ist
//! Frachtraum des Schiffs.
//!
//! Laden, Entladen, Schürfen und Handel sehen über [`cargo_aboard`] Rumpf und
//! angedockte Container als einen Laderaum; [`stow_cargo`] bucht nur den
//! Unterschied zurück, sodass jeder Container seine Ladung behält.

use crate::fleet::{hitch_rig, model_of};
use std::collections::VecDeque;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::containers::{
    ContainerPhase, ContainerRig, ContainerUnit, LARGE_CONTAINER_VOLUME, MINER_RIG, SCOUT_RIG,
    SMALL_CONTAINER_VOLUME, STANDARD_RIG, ShipPose, Surroundings, advance_containers,
    container_rig, release_unit, tractor_reach,
};
use crate::definitions::{CargoClassDefinition, LocalAabb, ShipClassDefinition, ShipClassId};
use crate::state::ShipState;
use crate::terminal::CellSlot;
use crate::tractor::{
    LARGE_CONTAINER_SHAPE, ObjectShape, SMALL_CONTAINER_SHAPE, TractorHold, TractorHolds, obstacles,
};
use crate::{
    CargoHold, CargoStack, DockedTo, EscapePodEjected, HOME_SECTOR, Heading, Position, SalvagePod,
    SectorStore, SimulationConfig, TestSector, Velocity, recompute_ship_derived,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreightSize {
    Small,
    Large,
}

impl FreightSize {
    pub const fn volume(self) -> f32 {
        match self {
            Self::Small => SMALL_CONTAINER_VOLUME,
            Self::Large => LARGE_CONTAINER_VOLUME,
        }
    }

    /// The box the tractor beams grip.
    pub const fn shape(self) -> ObjectShape {
        match self {
            Self::Small => SMALL_CONTAINER_SHAPE,
            Self::Large => LARGE_CONTAINER_SHAPE,
        }
    }
}

/// Which ship is handling a container right now.  This is no ownership: a free
/// container can be taken by any ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreightLink {
    Free,
    /// The ship's tractor beam is bringing it in.
    Fetching(Entity),
    /// Clamped to the ship.
    Mounted(Entity),
    /// A station's beams are taking it to its cell (docs/station-design.md §12).
    Stowing(CellSlot),
    /// In its cell of a station's terminal.
    Stored(CellSlot),
    /// A station's beams are putting it out, for the ship `to` if given.
    HandingOut {
        slot: CellSlot,
        to: Option<Entity>,
    },
    /// Put out: it waits in front of its cell for any ship.
    Offered,
}

impl FreightLink {
    /// The ship whose beams or clamps hold it.
    pub fn ship(self) -> Option<Entity> {
        match self {
            Self::Fetching(ship) | Self::Mounted(ship) => Some(ship),
            _ => None,
        }
    }

    /// The terminal cell it has or is on its way to or from.
    pub fn slot(self) -> Option<CellSlot> {
        match self {
            Self::Stowing(slot) | Self::Stored(slot) | Self::HandingOut { slot, .. } => Some(slot),
            _ => None,
        }
    }

    /// Whether any ship may fetch it.
    pub fn is_free(self) -> bool {
        matches!(self, Self::Free | Self::Offered)
    }
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct FreightContainer {
    /// Stable number of this container, also its key in a save.
    pub id: u32,
    pub sector: u32,
    pub size: FreightSize,
    pub link: FreightLink,
    /// Position, movement and cargo; `berth` is the place on the ship holding
    /// it.  Its `volume` and `mass` stay 0: capacity comes from `size`.
    pub unit: ContainerUnit,
}

impl FreightContainer {
    pub fn load_volume(&self) -> f32 {
        self.unit.cargo.iter().map(CargoStack::volume).sum()
    }

    pub fn load_mass(&self) -> f32 {
        self.unit.cargo.iter().map(CargoStack::mass).sum()
    }
}

// ---------------------------------------------------------------------------
// Places on a ship
// ---------------------------------------------------------------------------

// A large container on a ship built for small ones hangs below the middle.
static SCOUT_LARGE: ContainerRig = hitch(
    &[Vec3::new(0.0, -9.9, 1.0)],
    19.0,
    14.5,
    ContainerRig {
        projectors: SCOUT_RIG.projectors,
        occluders: SCOUT_RIG.occluders,
        ..SCOUT_RIG
    },
);
static MINER_LARGE: ContainerRig = hitch(
    &[Vec3::new(0.0, -12.7, -3.0)],
    23.0,
    58.0,
    ContainerRig {
        projectors: MINER_RIG.projectors,
        occluders: MINER_RIG.occluders,
        ..MINER_RIG
    },
);

static STANDARD_LARGE: ContainerRig = hitch(
    &[Vec3::new(0.0, -10.5, 0.5)],
    15.0,
    20.0,
    ContainerRig {
        projectors: STANDARD_RIG.projectors,
        occluders: STANDARD_RIG.occluders,
        ..STANDARD_RIG
    },
);

const fn hitch(
    berths: &'static [Vec3],
    half_width: f32,
    half_length: f32,
    base: ContainerRig,
) -> ContainerRig {
    ContainerRig {
        berths,
        volume: LARGE_CONTAINER_VOLUME,
        side: false,
        hold_gap: 10.0,
        // Fetched containers pass below this box.
        hull: Vec3::new(half_width, -berths[0].y - 1.0, half_length),
        ..base
    }
}

/// Where a ship of `class` carries containers of `size`.
pub fn freight_rig(class: ShipClassId, size: FreightSize) -> &'static ContainerRig {
    match (class, size) {
        (ShipClassId::Scout, FreightSize::Large) => &SCOUT_LARGE,
        (ShipClassId::Miner, FreightSize::Large) => &MINER_LARGE,
        (ShipClassId::Standard, FreightSize::Large) => &STANDARD_LARGE,
        (_, FreightSize::Large) => hitch_rig(class).unwrap_or_else(|| container_rig(class)),
        _ => container_rig(class),
    }
}

/// The size of the containers a ship of `class` comes with.
pub fn native_size(class: ShipClassId) -> FreightSize {
    if container_rig(class).volume >= LARGE_CONTAINER_VOLUME {
        FreightSize::Large
    } else {
        FreightSize::Small
    }
}

/// Places of a ship: one on the scout, six on the hauler.
pub fn places(class: ShipClassId) -> usize {
    container_rig(class).berths.len()
}

/// Places one container of `size` takes: a large one needs both of the miner's.
pub fn places_taken(class: ShipClassId, size: FreightSize) -> usize {
    places(class) / freight_rig(class, size).berths.len()
}

/// The part of a ship's cargo capacity `(volume, mass)` that is the hull.  The
/// rest is its containers, which are entities of their own.
pub fn hull_capacity(class: ShipClassId, volume: f32, mass: f32) -> (f32, f32) {
    let rig = container_rig(class);
    let hull = (volume - rig.volume * rig.berths.len() as f32).max(0.0);
    let density = if volume > 0.0 && volume.is_finite() {
        mass / volume
    } else {
        1.0
    };
    (hull, hull * density)
}

/// Mass a ship may carry per unit of container volume.
pub fn mass_per_volume(class: &ShipClassDefinition) -> f32 {
    let total = class.standard_cargo_capacity();
    total.mass / total.volume
}

// ---------------------------------------------------------------------------
// Hull and containers as one hold
// ---------------------------------------------------------------------------

fn quantity(stacks: &[CargoStack], id: &str) -> f32 {
    stacks
        .iter()
        .filter(|stack| stack.class.id == id)
        .map(|stack| stack.quantity)
        .sum()
}

fn put(stacks: &mut Vec<CargoStack>, class: &'static CargoClassDefinition, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    match stacks.iter_mut().find(|stack| stack.class.id == class.id) {
        Some(stack) => stack.quantity += amount,
        None => stacks.push(CargoStack::new(class, amount)),
    }
}

/// Take up to `amount` out of `stacks`; returns what is still wanted.
fn pull(stacks: &mut Vec<CargoStack>, id: &str, mut amount: f32) -> f32 {
    for stack in stacks.iter_mut().filter(|stack| stack.class.id == id) {
        let taken = stack.quantity.min(amount);
        stack.quantity -= taken;
        amount -= taken;
    }
    stacks.retain(|stack| stack.quantity > 0.0);
    amount
}

/// Everything a ship can reach: its hull hold and the containers clamped to it.
pub fn cargo_with_containers(
    hull: &CargoHold,
    density: f32,
    containers: &[&FreightContainer],
) -> CargoHold {
    let mut all = hull.clone();
    for container in containers {
        for stack in &container.unit.cargo {
            put(&mut all.stacks, stack.class, stack.quantity);
        }
        all.volume_capacity += container.size.volume();
        all.mass_capacity += container.size.volume() * density;
    }
    // Containers with dense cargo from another ship may exceed the limits;
    // nothing more fits then, but the view stays valid.
    all.volume_capacity = all.volume_capacity.max(all.used_volume());
    all.mass_capacity = all.mass_capacity.max(all.used_mass());
    all
}

/// Write a changed [`cargo_with_containers`] view back.  Only the difference
/// moves: loading fills the hull first, then the containers in place order;
/// unloading empties them in reverse, then the hull.
pub fn stow_in(hull: &mut CargoHold, containers: &mut [&mut FreightContainer], after: &CargoHold) {
    containers.sort_by_key(|container| container.unit.berth);
    let mut before = hull.stacks.clone();
    for container in containers.iter() {
        for stack in &container.unit.cargo {
            put(&mut before, stack.class, stack.quantity);
        }
    }
    let mut classes: Vec<&'static CargoClassDefinition> = Vec::new();
    for stack in before.iter().chain(&after.stacks) {
        if !classes.iter().any(|class| class.id == stack.class.id) {
            classes.push(stack.class);
        }
    }
    for class in classes {
        let mut change = quantity(&after.stacks, class.id) - quantity(&before, class.id);
        if change < 0.0 {
            let mut wanted = -change;
            for container in containers.iter_mut().rev() {
                wanted = pull(&mut container.unit.cargo, class.id, wanted);
            }
            pull(&mut hull.stacks, class.id, wanted);
            continue;
        }
        // Whole units per compartment.
        let fits = |change: f32, room: f32| {
            let room = room.max(0.0);
            if change <= room { change } else { room.floor() }
        };
        let room = (hull.remaining_volume() / class.unit_volume)
            .min(hull.remaining_mass() / class.unit_mass);
        let taken = fits(change, room);
        put(&mut hull.stacks, class, taken);
        change -= taken;
        for container in containers.iter_mut() {
            let room = (container.size.volume() - container.load_volume()) / class.unit_volume;
            let taken = fits(change, room);
            put(&mut container.unit.cargo, class, taken);
            change -= taken;
        }
        // Whole units may not pack perfectly; a remainder goes to the last one.
        if change > 0.0 {
            match containers.last_mut() {
                Some(last) => put(&mut last.unit.cargo, class, change),
                None => put(&mut hull.stacks, class, change),
            }
        }
    }
}

/// The containers `ship` is pulling or carrying, in place order.
pub fn containers_of(world: &mut World, ship: Entity) -> Vec<(Entity, FreightContainer)> {
    let mut found = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .filter(|(_, container)| container.link.ship() == Some(ship))
        .map(|(entity, container)| (entity, container.clone()))
        .collect::<Vec<_>>();
    found.sort_by_key(|(_, container)| (container.unit.berth, container.id));
    found
}

fn mounted_on(world: &mut World, ship: Entity) -> Vec<(Entity, FreightContainer)> {
    let mut found = containers_of(world, ship);
    found.retain(|(_, container)| container.link == FreightLink::Mounted(ship));
    found
}

/// The boxes of the containers clamped to `ship`, in ship coordinates.  Its
/// tractor beams do not pass through them.
pub(crate) fn carried_boxes(world: &mut World, ship: Entity) -> Vec<LocalAabb> {
    let Some(class) = class_of(world, ship) else {
        return Vec::new();
    };
    mounted_on(world, ship)
        .iter()
        .filter_map(|(_, container)| {
            let home = freight_rig(class, container.size)
                .berths
                .get(container.unit.berth)?;
            let shape = container.size.shape();
            let centre = *home + shape.offset;
            Some(LocalAabb::new(centre - shape.half, centre + shape.half))
        })
        .collect()
}

/// Weight of the cargo in the containers clamped to `ship`.
pub fn carried_cargo_mass(world: &mut World, ship: Entity) -> f32 {
    mounted_on(world, ship)
        .iter()
        .map(|(_, container)| container.load_mass())
        .sum()
}

/// Hull and mounted containers of `ship` as one hold.
pub fn cargo_aboard(world: &mut World, ship: Entity) -> Option<CargoHold> {
    let density = mass_per_volume(world.get::<ShipState>(ship)?.class);
    let mounted = mounted_on(world, ship);
    let containers = mounted.iter().map(|(_, c)| c).collect::<Vec<_>>();
    Some(cargo_with_containers(
        world.get::<CargoHold>(ship)?,
        density,
        &containers,
    ))
}

/// Book the difference between `after` and what is aboard into hull and
/// containers of `ship`.
pub fn stow_cargo(world: &mut World, ship: Entity, after: &CargoHold) {
    let mut mounted = mounted_on(world, ship);
    let Some(mut hull) = world.get::<CargoHold>(ship).cloned() else {
        return;
    };
    {
        let mut containers = mounted.iter_mut().map(|(_, c)| c).collect::<Vec<_>>();
        stow_in(&mut hull, &mut containers, after);
    }
    world.entity_mut(ship).insert(hull);
    for (entity, container) in mounted {
        world.entity_mut(entity).insert(container);
    }
    recompute_ship_derived(world, ship);
}

// ---------------------------------------------------------------------------
// Creating and removing containers
// ---------------------------------------------------------------------------

/// The next unused container number, counting stored sectors too.
pub(crate) fn next_container_id(world: &mut World) -> u32 {
    let stored = world
        .get_resource::<SectorStore>()
        .into_iter()
        .flat_map(|store| store.sectors.values())
        .flat_map(|sector| &sector.npcs)
        .flat_map(|npc| &npc.containers)
        .map(|container| container.id)
        .max()
        .unwrap_or(0);
    let alive = world
        .query::<&FreightContainer>()
        .iter(world)
        .map(|container| container.id)
        .max()
        .unwrap_or(0);
    stored.max(alive) + 1
}

fn new_unit(berth: usize, position: Vec3, cargo: Option<CargoStack>) -> ContainerUnit {
    ContainerUnit {
        berth,
        position,
        phase: ContainerPhase::Floating,
        volume: 0.0,
        mass: 0.0,
        cargo: cargo.into_iter().collect(),
    }
}

/// Put a free container into the current sector.  Returns `None` if `cargo`
/// does not fit.
pub fn spawn_freight_container(
    world: &mut World,
    size: FreightSize,
    position: Vec3,
    cargo: Option<CargoStack>,
) -> Option<Entity> {
    if let Some(stack) = cargo
        && !(stack.quantity > 0.0 && stack.volume() <= size.volume())
    {
        return None;
    }
    let sector = world.get_resource::<TestSector>()?.id;
    let id = next_container_id(world);
    let entity = world.spawn(FreightContainer {
        id,
        sector,
        size,
        link: FreightLink::Free,
        unit: new_unit(0, position, cargo),
    });
    Some(entity.id())
}

/// Give a ship that just got its runtime the empty containers of its class.
/// What it carried before is removed with its old self.
pub(crate) fn fit_containers(world: &mut World, ship: Entity, class: &ShipClassDefinition) {
    for (entity, mut container) in containers_of(world, ship) {
        if container.link == FreightLink::Mounted(ship) {
            world.despawn(entity);
        } else {
            container.link = FreightLink::Free;
            container.unit.phase = ContainerPhase::Floating;
            world.entity_mut(entity).insert(container);
        }
    }
    let sector = world
        .get_resource::<TestSector>()
        .map_or(HOME_SECTOR, |sector| sector.id);
    let pose = pose_of(world, ship);
    let size = native_size(class.id);
    let first = next_container_id(world);
    for (berth, &home) in container_rig(class.id).berths.iter().enumerate() {
        let position = pose.map_or(home, |pose| pose.world(home));
        world.spawn(FreightContainer {
            id: first + berth as u32,
            sector,
            size,
            link: FreightLink::Mounted(ship),
            unit: new_unit(berth, position, None),
        });
    }
}

/// Remove the containers that leave the world together with `ship`, which is
/// stored away as data or removed.
pub fn despawn_containers_of(world: &mut World, ship: Entity) {
    for (entity, container) in containers_of(world, ship) {
        if container.link == FreightLink::Mounted(ship) {
            world.despawn(entity);
        }
    }
}

// ---------------------------------------------------------------------------
// Releasing and fetching
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
enum ContainerRequest {
    Toggle(Entity),
    PickUp(Entity),
}

#[derive(Resource, Debug, Default)]
pub struct ContainerRequestQueue {
    requests: VecDeque<ContainerRequest>,
}

fn queue(world: &mut World, request: ContainerRequest) {
    world.init_resource::<ContainerRequestQueue>();
    world
        .resource_mut::<ContainerRequestQueue>()
        .requests
        .push_back(request);
}

/// Release the containers of `ship`; without any, start fetching free ones;
/// while fetching, stop.
pub fn queue_container_toggle(world: &mut World, ship: Entity) {
    queue(world, ContainerRequest::Toggle(ship));
}

/// Fetch further free containers into the places still empty.
pub fn queue_container_pickup(world: &mut World, ship: Entity) {
    queue(world, ContainerRequest::PickUp(ship));
}

fn pose_of(world: &World, ship: Entity) -> Option<ShipPose> {
    Some(ShipPose::new(
        world.get::<Position>(ship)?.0,
        *world.get::<Heading>(ship)?,
        world.get::<Velocity>(ship)?.0,
    ))
}

fn class_of(world: &World, ship: Entity) -> Option<ShipClassId> {
    world.get::<ShipState>(ship).map(|state| state.class.id)
}

fn set_adrift(container: &mut FreightContainer) {
    container.link = FreightLink::Free;
    container.unit.phase = ContainerPhase::Floating;
}

/// Let go of everything `ship` pulls or carries: clamped containers drift off,
/// fetched ones stay where they are.
pub fn release_containers(world: &mut World, ship: Entity) {
    let pose = pose_of(world, ship);
    let class = class_of(world, ship);
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    for (entity, mut container) in containers_of(world, ship) {
        if let (FreightLink::Mounted(_), Some(pose), Some(class)) = (container.link, pose, class) {
            let rig = freight_rig(class, container.size);
            let berth = container.unit.berth.min(rig.berths.len() - 1);
            let cargo = std::mem::take(&mut container.unit.cargo);
            container.unit = release_unit(rig, &pose, berth);
            container.unit.volume = 0.0;
            container.unit.cargo = cargo;
            container.link = FreightLink::Free;
            container.sector = sector.map_or(container.sector, |current| {
                crate::moorings::sector_of(world, ship, current)
            });
        } else {
            set_adrift(&mut container);
        }
        world.entity_mut(entity).insert(container);
    }
    recompute_ship_derived(world, ship);
}

/// Whether the beams of `ship` are free for containers at all.
fn may_handle(world: &World, ship: Entity) -> bool {
    world.get::<EscapePodEjected>(ship).is_none()
        && world.get::<DockedTo>(ship).is_none()
        && !world
            .get::<crate::docking::Docks>(ship)
            .is_some_and(crate::docking::Docks::in_berth)
        // The beams do one job at a time, and a capsule hangs in the way.
        && !world
            .get::<SalvagePod>(ship)
            .is_some_and(SalvagePod::blocks_containers)
}

/// The places of a ship that are spoken for.
struct Room {
    class: ShipClassId,
    used: usize,
    berths: Vec<usize>,
}

impl Room {
    fn of(world: &mut World, ship: Entity, class: ShipClassId) -> Self {
        let held = containers_of(world, ship);
        Self {
            class,
            used: held.iter().map(|(_, c)| places_taken(class, c.size)).sum(),
            berths: held.iter().map(|(_, c)| c.unit.berth).collect(),
        }
    }

    /// The place a further container of `size` would take: the first free
    /// one.  The later ships take the free place next to `from` (ship
    /// coordinates), so that no container has to cross their wide hulls.
    fn berth_for(&self, size: FreightSize, from: Option<Vec3>) -> Option<usize> {
        if self.used + places_taken(self.class, size) > places(self.class) {
            return None;
        }
        let berths = freight_rig(self.class, size).berths;
        let mut free = (0..berths.len()).filter(|berth| !self.berths.contains(berth));
        match from.filter(|_| model_of(self.class).is_some()) {
            Some(from) => free.min_by(|&a, &b| {
                berths[a]
                    .distance_squared(from)
                    .total_cmp(&berths[b].distance_squared(from))
            }),
            None => free.next(),
        }
    }

    /// Set the beams of `ship` on `container`, if it still fits.
    fn take(
        &mut self,
        world: &mut World,
        ship: Entity,
        container: Entity,
        size: FreightSize,
    ) -> bool {
        let from = pose_of(world, ship)
            .zip(world.get::<FreightContainer>(container))
            .map(|(pose, container)| pose.local(container.unit.position));
        let Some(berth) = self.berth_for(size, from) else {
            return false;
        };
        let Some(mut taken) = world.get_mut::<FreightContainer>(container) else {
            return false;
        };
        taken.link = FreightLink::Fetching(ship);
        taken.unit.berth = berth;
        self.used += places_taken(self.class, size);
        self.berths.push(berth);
        true
    }
}

/// Whether `ship` has a place for one more container of `size`, counting what
/// the terminals are already putting out for it.
pub fn place_free(world: &mut World, ship: Entity, size: FreightSize) -> bool {
    let Some(class) = class_of(world, ship) else {
        return false;
    };
    let coming = world
        .query::<&FreightContainer>()
        .iter(world)
        .filter(|c| matches!(c.link, FreightLink::HandingOut { to: Some(to), .. } if to == ship))
        .map(|c| places_taken(class, c.size))
        .sum::<usize>();
    let mut room = Room::of(world, ship, class);
    room.used += coming;
    room.berth_for(size, None).is_some()
}

/// A terminal has put out `container` for `ship`: fetch it, if the ship still
/// can and is in reach.
pub(crate) fn hand_to_ship(world: &mut World, ship: Entity, container: Entity) -> bool {
    let (Some(class), Some(position), Some((size, at))) = (
        class_of(world, ship),
        world.get::<Position>(ship).map(|position| position.0),
        world
            .get::<FreightContainer>(container)
            .map(|c| (c.size, c.unit.position)),
    ) else {
        return false;
    };
    may_handle(world, ship)
        && position.distance(at) <= tractor_reach(freight_rig(class, size))
        && Room::of(world, ship, class).take(world, ship, container, size)
}

/// Send the beams after the nearest free containers that still fit.  Without
/// any, a terminal around the ship puts out a stored one.
fn fetch(world: &mut World, ship: Entity) {
    let (Some(pose), Some(class), Some(sector)) = (
        pose_of(world, ship),
        class_of(world, ship),
        world.get_resource::<TestSector>().map(|sector| sector.id),
    ) else {
        return;
    };
    let mut room = Room::of(world, ship, class);
    let mut free = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .filter(|(_, c)| c.link.is_free() && c.sector == sector)
        .map(|(entity, c)| {
            (
                entity,
                c.unit.position.distance(pose.position),
                c.id,
                c.size,
            )
        })
        .filter(|(_, distance, _, size)| *distance <= tractor_reach(freight_rig(class, *size)))
        .collect::<Vec<_>>();
    free.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
    let mut taken = false;
    for (entity, _, _, size) in free {
        taken |= room.take(world, ship, entity, size);
    }
    if !taken {
        crate::terminal::hand_out_for(world, ship, |size| room.berth_for(size, None).is_some());
    }
}

pub(crate) fn process_container_requests(world: &mut World) {
    let Some(mut queue) = world.get_resource_mut::<ContainerRequestQueue>() else {
        return;
    };
    for request in std::mem::take(&mut queue.requests) {
        let (ContainerRequest::Toggle(ship) | ContainerRequest::PickUp(ship)) = request;
        if !may_handle(world, ship) {
            continue;
        }
        if matches!(request, ContainerRequest::PickUp(_)) {
            fetch(world, ship);
            continue;
        }
        // Calling off also ends the wait for a stored container.
        let called_off = crate::terminal::cancel_hand_out(world, ship);
        let held = containers_of(world, ship);
        if held
            .iter()
            .any(|(_, c)| c.link == FreightLink::Fetching(ship))
        {
            for (entity, mut container) in held {
                if container.link == FreightLink::Fetching(ship) {
                    set_adrift(&mut container);
                    world.entity_mut(entity).insert(container);
                }
            }
        } else if called_off {
            continue;
        } else if held.is_empty() {
            fetch(world, ship);
        } else {
            release_containers(world, ship);
        }
    }
}

/// Move all containers: carried ones with their ship, fetched ones along the
/// beams, free ones in the current sector while they still drift.
pub(crate) fn update_containers(world: &mut World, config: SimulationConfig) {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    let delta = config.fixed_delta_seconds;
    let entries = world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .map(|(entity, container)| (entity, container.link, container.id))
        .collect::<Vec<_>>();

    let mut ships = entries
        .iter()
        .filter_map(|(_, link, _)| link.ship())
        .collect::<Vec<_>>();
    ships.sort_by_key(|ship| ship.to_bits());
    ships.dedup();
    // A wreck keeps nothing.
    for &ship in &ships {
        if world.get::<EscapePodEjected>(ship).is_some() {
            release_containers(world, ship);
        }
    }

    for &(entity, ..) in &entries {
        let Some(mut container) = world.get::<FreightContainer>(entity).cloned() else {
            continue;
        };
        let ship = container.link.ship();
        let towing = ship.and_then(|ship| {
            let rig = freight_rig(class_of(world, ship)?, container.size);
            Some((pose_of(world, ship)?, rig))
        });
        match (container.link, towing) {
            (FreightLink::Mounted(ship), Some((pose, rig))) => {
                // Carried along, also through a jump gate; a moored ship
                // keeps its own in its sector.
                container.sector = crate::moorings::sector_of(world, ship, sector);
                if let Some(&home) = rig.berths.get(container.unit.berth) {
                    container.unit.position = pose.world(home);
                }
            }
            // Handled per ship below, so that the beams share the work.
            (FreightLink::Fetching(_), Some(_)) if container.sector == sector => continue,
            // In a terminal's care; `update_terminals` moves it.
            (link, _) if link.slot().is_some() || link == FreightLink::Offered => continue,
            _ => {
                if container.link != FreightLink::Free {
                    set_adrift(&mut container);
                }
                if container.sector == sector {
                    // Only a drifting container still moves; rig and pose do
                    // not matter for that.
                    let pose = ShipPose::new(Vec3::ZERO, Heading::new(0.0, 0.0), Vec3::ZERO);
                    let mut unit = container.unit.clone();
                    unit.berth = 0;
                    let mut units = vec![unit];
                    advance_containers(
                        &SCOUT_RIG,
                        &pose,
                        &mut units,
                        &[container.size.shape()],
                        &Surroundings::default(),
                        false,
                        delta,
                    );
                    if let Some(mut unit) = units.pop() {
                        unit.berth = container.unit.berth;
                        container.unit = unit;
                    }
                }
            }
        }
        world.entity_mut(entity).insert(container);
    }

    for ship in ships {
        let fetching = containers_of(world, ship)
            .into_iter()
            .filter(|(_, c)| c.link == FreightLink::Fetching(ship))
            .collect::<Vec<_>>();
        let (Some(first), Some(pose), Some(class)) = (
            fetching.first(),
            pose_of(world, ship),
            class_of(world, ship),
        ) else {
            continue;
        };
        // All containers of one ship share one layout of places.
        let rig = freight_rig(class, first.1.size);
        let mut units = fetching
            .iter()
            .map(|(_, c)| c.unit.clone())
            .collect::<Vec<_>>();
        let shapes = fetching
            .iter()
            .map(|(_, c)| c.size.shape())
            .collect::<Vec<_>>();
        let carried = carried_boxes(world, ship);
        let others = obstacles(world, &[ship]);
        let around = Surroundings {
            carried: &carried,
            obstacles: &others,
        };
        let towing = advance_containers(rig, &pose, &mut units, &shapes, &around, true, delta);
        let arrived = !towing.docked.is_empty();
        for (entity, mut container) in fetching {
            let berth = container.unit.berth;
            if let Some((_, grip)) = towing.grips.iter().find(|(held, _)| *held == berth) {
                let hold = TractorHold::new(
                    ship,
                    entity,
                    grip,
                    |index| rig.projectors[index].position,
                    |local| pose.world(local),
                );
                world.get_resource_or_init::<TractorHolds>().0.push(hold);
            }
            if let Some(unit) = towing.docked.iter().find(|unit| unit.berth == berth) {
                container.unit = unit.clone();
                container.unit.phase = ContainerPhase::Floating;
                container.link = FreightLink::Mounted(ship);
            } else if let Some(unit) = units.iter().find(|unit| unit.berth == berth) {
                container.unit = unit.clone();
            }
            world.entity_mut(entity).insert(container);
        }
        if arrived {
            recompute_ship_derived(world, ship);
        }
    }
}
