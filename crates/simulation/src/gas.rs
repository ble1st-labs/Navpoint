//! Gas clouds and the ships which collect from them (`docs/orders.md` §4).
//!
//! The clouds of all sectors are the [`GasClouds`] resource, not entities, so
//! they regenerate the same whatever sector is loaded.  A cloud holds whole
//! units and gains one every `seconds_per_unit` seconds up to its capacity: it
//! can be emptied, but never for good.
//!
//! Only the ships with a fixed gas scoop collect ([`gas_scoop_rate`]).  An NPC
//! gas collector is an [`NpcMiner`] on such a ship: `asteroid_id` numbers its
//! cloud, `Mining` is the suction, `GoToSellStation` the way to `deliver`, and
//! `ore_buffer` holds the started unit.  So it is stored and saved as every
//! miner.  Ships of the player are told by [`queue_gas_request`].

use std::collections::{HashMap, VecDeque};

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::installation::sector_bounds_of;
use crate::{
    AMBER_SECTOR, Activity, CargoHold, DELIVERY_RADIUS, DockKind, DockedTo, EscapePodEjected,
    FIXED_DELTA_SECONDS, GameStockMode, HOME_SECTOR, Heading, INDUSTRY_TICKS_PER_SECOND,
    MiningBeams, MiningPhase, NpcMiner, NpcShip, PlayerShip, Position, ShipClassDefinition,
    ShipClassId, ShipState, StationFrame, StoredNpc, TerminalStocks, TestSector, Velocity,
    cargo_aboard, delivery_place, delivery_station, good_class, heading_along,
    initialize_ship_runtime, register_npc_entity, ship_class_by_id, step_miner_kinematics,
    stock_rule, stow_cargo,
};

/// The good a cloud gives.
pub const GAS_GOOD: &str = "gas";
/// The stations which take gas; of two equally short ones the first.
pub const GAS_CONSUMERS: [DockKind; 2] = [DockKind::Chemistry, DockKind::Refinery];
/// How close to the delivery place of a terminal the player hands gas over.
pub const GAS_UNLOAD_RANGE: f32 = 200.0;
/// Cruise speed of the NPC gas collectors.
pub const GAS_COLLECTOR_SPEED: f32 = 140.0;

/// Number of the cloud of the home sector, where the NPC collectors work.
pub const HOME_CLOUD: u32 = 0;
pub const HOME_CLOUD_POSITION: Vec3 = Vec3::new(420.0, 80.0, -420.0);
/// Number of the cloud of the amber sector.
pub const AMBER_CLOUD: u32 = 1;
pub const AMBER_CLOUD_POSITION: Vec3 = Vec3::new(-300.0, 80.0, -380.0);

/// Units per second the scoop of a class takes in; `None` without a scoop.
/// Pelikan and Libelle together bring about 680 units an hour; the stations of
/// the game need 469.
pub const fn gas_scoop_rate(class: ShipClassId) -> Option<f32> {
    match class {
        ShipClassId::Pelikan => Some(0.12),
        ShipClassId::Libelle => Some(0.08),
        _ => None,
    }
}

/// One gas cloud, a sphere without hitbox.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasCloud {
    pub sector: u32,
    pub id: u32,
    pub position: Vec3,
    pub radius: f32,
    /// Whole units which can be taken in now.
    pub units: u32,
    pub capacity: u32,
    pub seconds_per_unit: u32,
}

impl GasCloud {
    const fn full(
        sector: u32,
        id: u32,
        position: Vec3,
        capacity: u32,
        seconds_per_unit: u32,
    ) -> Self {
        Self {
            sector,
            id,
            position,
            radius: 150.0,
            units: capacity,
            capacity,
            seconds_per_unit,
        }
    }

    pub fn holds(&self, point: Vec3) -> bool {
        self.position.distance_squared(point) <= self.radius * self.radius
    }
}

/// The clouds of all sectors and their clock.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct GasClouds {
    /// Seconds run.
    pub second: u64,
    /// Steps into the running second.
    pub tick: u32,
    pub clouds: Vec<GasCloud>,
}

impl GasClouds {
    /// The clouds of a new game.  The home cloud regains 720 units an hour,
    /// more than all stations need; the amber one holds more and fills slower.
    pub fn game() -> Self {
        Self {
            second: 0,
            tick: 0,
            clouds: vec![
                GasCloud::full(HOME_SECTOR, HOME_CLOUD, HOME_CLOUD_POSITION, 1_200, 5),
                GasCloud::full(AMBER_SECTOR, AMBER_CLOUD, AMBER_CLOUD_POSITION, 2_000, 10),
            ],
        }
    }

    pub fn cloud(&self, sector: u32, id: u32) -> Option<&GasCloud> {
        self.clouds
            .iter()
            .find(|cloud| cloud.sector == sector && cloud.id == id)
    }

    pub(crate) fn cloud_mut(&mut self, sector: u32, id: u32) -> Option<&mut GasCloud> {
        self.clouds
            .iter_mut()
            .find(|cloud| cloud.sector == sector && cloud.id == id)
    }
}

/// The running scoop of a ship of the player.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct GasScoop {
    /// The started unit.
    pub buffer: f32,
}

/// What the player asks of a gas collector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasRequest {
    Start,
    Stop,
    /// Hand the gas aboard to the refinery or chemical works next to the ship.
    Unload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasError {
    /// Not a ship of the player in the world.
    NotOwnShip,
    NoScoop,
    Docked,
    NotInCloud,
    TanksFull,
    NoGasAboard,
    /// No refinery or chemical works within [`GAS_UNLOAD_RANGE`].
    NoStation,
    StationFull,
}

/// The requests of this step, in order.
#[derive(Resource, Debug, Default)]
pub struct GasRequestQueue(VecDeque<(Entity, GasRequest)>);

/// Carried out at the start of the next step; a refused one does nothing.
/// [`gas_scoop_refusal`] and [`gas_unload_target`] tell beforehand.
pub fn queue_gas_request(world: &mut World, ship: Entity, request: GasRequest) {
    world
        .get_resource_or_init::<GasRequestQueue>()
        .0
        .push_back((ship, request));
}

pub(crate) fn process_gas_requests(world: &mut World) {
    let Some(mut queue) = world.get_resource_mut::<GasRequestQueue>() else {
        return;
    };
    let requests = std::mem::take(&mut queue.0);
    for (ship, request) in requests {
        match request {
            GasRequest::Start => {
                if gas_scoop_refusal(world, ship).is_none() && world.get::<GasScoop>(ship).is_none()
                {
                    world.entity_mut(ship).insert(GasScoop::default());
                }
            }
            GasRequest::Stop => {
                if let Ok(mut ship) = world.get_entity_mut(ship) {
                    ship.remove::<GasScoop>();
                }
            }
            GasRequest::Unload => {
                let _ = unload_gas(world, ship);
            }
        }
    }
}

/// Whole units of gas which still fit into `cargo`.
pub fn free_gas_units(cargo: &CargoHold) -> u32 {
    let Some(class) = good_class(GAS_GOOD) else {
        return 0;
    };
    let by_volume = cargo.remaining_volume() / class.unit_volume;
    let by_mass = cargo.remaining_mass() / class.unit_mass;
    by_volume.min(by_mass).floor().max(0.0) as u32
}

pub(crate) fn gas_aboard(cargo: &CargoHold) -> u32 {
    good_class(GAS_GOOD).map_or(0, |class| cargo.quantity(class).floor() as u32)
}

fn own_collector(world: &World, ship: Entity) -> Result<f32, GasError> {
    if world.get::<PlayerShip>(ship).is_none() || world.get::<EscapePodEjected>(ship).is_some() {
        return Err(GasError::NotOwnShip);
    }
    world
        .get::<ShipState>(ship)
        .and_then(|state| gas_scoop_rate(state.class.id))
        .ok_or(GasError::NoScoop)
}

/// The cloud of the resident sector around `ship`.
fn cloud_around(world: &World, ship: Entity) -> Option<u32> {
    let sector = world.get_resource::<TestSector>()?.id;
    let at = world.get::<Position>(ship)?.0;
    world
        .get_resource::<GasClouds>()?
        .clouds
        .iter()
        .find(|cloud| cloud.sector == sector && cloud.holds(at))
        .map(|cloud| cloud.id)
}

/// Why the scoop of `ship` cannot run now.
pub fn gas_scoop_refusal(world: &mut World, ship: Entity) -> Option<GasError> {
    if let Err(error) = own_collector(world, ship) {
        return Some(error);
    }
    if world.get::<DockedTo>(ship).is_some() {
        return Some(GasError::Docked);
    }
    if cloud_around(world, ship).is_none() {
        return Some(GasError::NotInCloud);
    }
    let full = cargo_aboard(world, ship).is_none_or(|cargo| free_gas_units(&cargo) == 0);
    full.then_some(GasError::TanksFull)
}

/// Units of gas the station lacks to its target; `0` without a standing one.
pub fn gas_wanted(world: &mut World, sector: u32, kind: DockKind) -> u32 {
    if delivery_station(world, sector, kind).is_none() {
        return 0;
    }
    let Some(rule) = stock_rule(kind, GAS_GOOD) else {
        return 0;
    };
    let have = world
        .get_resource::<TerminalStocks>()
        .map_or(0, |stocks| stocks.units(sector, kind, rule.class));
    rule.target.saturating_sub(have)
}

/// The station which lacks the largest part of its target, and all that lacks.
pub(crate) fn neediest(world: &mut World, sector: u32) -> (Option<DockKind>, u32) {
    let mut best: Option<(DockKind, f64)> = None;
    let mut total = 0;
    for kind in GAS_CONSUMERS {
        let wanted = gas_wanted(world, sector, kind);
        if wanted == 0 {
            continue;
        }
        total += wanted;
        let target = stock_rule(kind, GAS_GOOD).map_or(1, |rule| rule.target);
        let share = f64::from(wanted) / f64::from(target.max(1));
        if best.is_none_or(|(_, other)| share > other) {
            best = Some((kind, share));
        }
    }
    (best.map(|(kind, _)| kind), total)
}

/// Book up to what the station lacks from `cargo` into its stock.
pub(crate) fn hand_over(
    world: &mut World,
    sector: u32,
    kind: DockKind,
    cargo: &mut CargoHold,
) -> u32 {
    let units = gas_aboard(cargo).min(gas_wanted(world, sector, kind));
    let Some(class) = good_class(GAS_GOOD) else {
        return 0;
    };
    if units == 0 || cargo.remove(class, units as f32).is_err() {
        return 0;
    }
    world
        .get_resource_or_init::<TerminalStocks>()
        .put(sector, kind, class, units);
    units
}

/// The station which would take the gas of `ship` where it is now.
pub fn gas_unload_target(world: &mut World, ship: Entity) -> Result<DockKind, GasError> {
    own_collector(world, ship)?;
    let sector = world
        .get_resource::<TestSector>()
        .ok_or(GasError::NoStation)?
        .id;
    let at = world.get::<Position>(ship).ok_or(GasError::NotOwnShip)?.0;
    if cargo_aboard(world, ship).is_none_or(|cargo| gas_aboard(&cargo) == 0) {
        return Err(GasError::NoGasAboard);
    }
    let mut full = false;
    for kind in GAS_CONSUMERS {
        let Some(station) = delivery_station(world, sector, kind) else {
            continue;
        };
        if delivery_place(&station).distance(at) > GAS_UNLOAD_RANGE {
            continue;
        }
        if gas_wanted(world, sector, kind) > 0 {
            return Ok(kind);
        }
        full = true;
    }
    Err(if full {
        GasError::StationFull
    } else {
        GasError::NoStation
    })
}

/// Hand the gas aboard over, at most what the station lacks.
pub fn unload_gas(world: &mut World, ship: Entity) -> Result<(DockKind, u32), GasError> {
    let kind = gas_unload_target(world, ship)?;
    let sector = world.resource::<TestSector>().id;
    let mut cargo = cargo_aboard(world, ship).ok_or(GasError::NotOwnShip)?;
    let units = hand_over(world, sector, kind, &mut cargo);
    stow_cargo(world, ship, &cargo);
    Ok((kind, units))
}

/// Move whole units from the cloud into `cargo`; `buffer` keeps the rest.
pub(crate) fn suck(cloud: &mut GasCloud, cargo: &mut CargoHold, buffer: &mut f32, amount: f32) {
    let Some(class) = good_class(GAS_GOOD) else {
        return;
    };
    if cloud.units == 0 || free_gas_units(cargo) == 0 {
        return;
    }
    *buffer += amount;
    let units = (buffer.floor() as u32)
        .min(cloud.units)
        .min(free_gas_units(cargo));
    if units > 0 && cargo.add(class, units as f32).is_ok() {
        cloud.units -= units;
        *buffer -= units as f32;
    }
}

/// One step of the clouds and of the scoops of the player's ships.
pub(crate) fn advance_gas(world: &mut World) {
    let Some(mut gas) = world.get_resource_mut::<GasClouds>() else {
        return;
    };
    gas.tick += 1;
    if gas.tick >= INDUSTRY_TICKS_PER_SECOND {
        gas.tick = 0;
        gas.second += 1;
        let second = gas.second;
        for cloud in &mut gas.clouds {
            if second.is_multiple_of(u64::from(cloud.seconds_per_unit.max(1))) {
                cloud.units = cloud.capacity.min(cloud.units.saturating_add(1));
            }
        }
    }

    let mut ships = world
        .query_filtered::<Entity, With<GasScoop>>()
        .iter(world)
        .collect::<Vec<_>>();
    ships.sort_by_key(|ship| ship.to_bits());
    for ship in ships {
        if gas_scoop_refusal(world, ship).is_some() {
            world.entity_mut(ship).remove::<GasScoop>();
            continue;
        }
        let (Ok(rate), Some(id), Some(mut cargo)) = (
            own_collector(world, ship),
            cloud_around(world, ship),
            cargo_aboard(world, ship),
        ) else {
            continue;
        };
        let sector = world.resource::<TestSector>().id;
        let mut scoop = world.get::<GasScoop>(ship).copied().unwrap_or_default();
        let before = gas_aboard(&cargo);
        if let Some(cloud) = world.resource_mut::<GasClouds>().cloud_mut(sector, id) {
            suck(
                cloud,
                &mut cargo,
                &mut scoop.buffer,
                rate * FIXED_DELTA_SECONDS,
            );
        }
        if gas_aboard(&cargo) != before {
            stow_cargo(world, ship, &cargo);
        }
        world.entity_mut(ship).insert(scoop);
    }
}

/// One step of an NPC collector, in the resident sector or not.  It fills its
/// tanks, waits until the stations lack at least half of the load, delivers and
/// returns.  `avoid` are the stations to fly around.
#[allow(clippy::too_many_arguments)]
fn step_collector(
    world: &mut World,
    sector: u32,
    avoid: &[StationFrame],
    miner: &mut NpcMiner,
    pos: &mut Vec3,
    vel: &mut Vec3,
    heading: &mut Heading,
    cargo: &mut CargoHold,
    rate: f32,
    speed: f32,
    dt: f32,
) {
    let cloud = world
        .get_resource::<GasClouds>()
        .and_then(|gas| gas.cloud(miner.home_sector, miner.asteroid_id as u32))
        .copied()
        .filter(|cloud| cloud.sector == sector);
    // The bounds of the sector it is in, not of the loaded one.
    let bounds = sector_bounds_of(world, sector);
    match miner.phase {
        MiningPhase::Mining if cloud.is_some_and(|cloud| cloud.holds(*pos)) => {
            *vel = Vec3::ZERO;
            if let Some(cloud) = world
                .resource_mut::<GasClouds>()
                .cloud_mut(sector, miner.asteroid_id as u32)
            {
                suck(cloud, cargo, &mut miner.ore_buffer, rate * dt);
            }
            let held = gas_aboard(cargo);
            if held > 0 && free_gas_units(cargo) == 0 {
                let (station, wanted) = neediest(world, sector);
                if station.is_some() && wanted >= held.div_ceil(2) {
                    miner.deliver = station;
                    miner.phase = MiningPhase::GoToSellStation;
                }
            }
        }
        MiningPhase::GoToSellStation => {
            let target = miner
                .deliver
                .and_then(|kind| Some((kind, delivery_station(world, sector, kind)?)));
            let Some((kind, station)) = target else {
                // It no longer stands.
                match neediest(world, sector).0 {
                    Some(other) => miner.deliver = Some(other),
                    None => miner.phase = MiningPhase::GoToAsteroid,
                }
                *vel = Vec3::ZERO;
                return;
            };
            let place = delivery_place(&station);
            if step_miner_kinematics(
                avoid,
                pos,
                vel,
                heading,
                place,
                DELIVERY_RADIUS,
                speed,
                dt,
                bounds,
            ) {
                hand_over(world, sector, kind, cargo);
                match neediest(world, sector).0 {
                    Some(other) if other != kind && gas_aboard(cargo) > 0 => {
                        miner.deliver = Some(other);
                    }
                    _ => miner.phase = MiningPhase::GoToAsteroid,
                }
            }
        }
        _ => {
            miner.phase = MiningPhase::GoToAsteroid;
            let Some(cloud) = cloud else {
                *vel = Vec3::ZERO;
                return;
            };
            if step_miner_kinematics(
                avoid,
                pos,
                vel,
                heading,
                cloud.position,
                cloud.radius * 0.5,
                speed,
                dt,
                bounds,
            ) {
                *vel = Vec3::ZERO;
                miner.phase = MiningPhase::Mining;
            }
        }
    }
}

/// [`step_collector`] for an NPC of the resident sector.
pub(crate) fn step_resident_collector(
    world: &mut World,
    sector: u32,
    avoid: &[StationFrame],
    npc: Entity,
    rate: f32,
    speed: f32,
    dt: f32,
) {
    let (Some(mut miner), Some(mut cargo), Some(mut heading)) = (
        world.get::<NpcMiner>(npc).copied(),
        cargo_aboard(world, npc),
        world.get::<Heading>(npc).copied(),
    ) else {
        return;
    };
    let mut pos = crate::position(world, npc);
    let mut vel = crate::velocity(world, npc);
    let before = gas_aboard(&cargo);
    step_collector(
        world,
        sector,
        avoid,
        &mut miner,
        &mut pos,
        &mut vel,
        &mut heading,
        &mut cargo,
        rate,
        speed,
        dt,
    );
    if gas_aboard(&cargo) != before {
        stow_cargo(world, npc, &cargo);
    }
    crate::set_motion(world, npc, pos, vel);
    world.entity_mut(npc).insert((miner, heading));
}

/// [`step_collector`] for an NPC of a sector which is not loaded.
pub(crate) fn step_stored_collector(
    world: &mut World,
    sector: u32,
    npc: &mut StoredNpc,
    rate: f32,
    dt: f32,
) {
    let Some(mut miner) = npc.miner else {
        return;
    };
    let mut cargo = npc.cargo_aboard();
    let before = gas_aboard(&cargo);
    let speed = miner.speed;
    step_collector(
        world,
        sector,
        &[],
        &mut miner,
        &mut npc.position,
        &mut npc.velocity,
        &mut npc.heading,
        &mut cargo,
        rate,
        speed,
        dt,
    );
    if gas_aboard(&cargo) != before {
        npc.stow_cargo(&cargo);
    }
    npc.miner = Some(miner);
}

/// Spawn an NPC gas collector of `class` which works the cloud `cloud` of the
/// resident sector, and list it in the sector.
pub fn spawn_gas_collector(
    world: &mut World,
    class: &'static ShipClassDefinition,
    position: Vec3,
    cloud: u32,
) -> Entity {
    let sector = world.resource::<TestSector>().id;
    let goal = world
        .get_resource::<GasClouds>()
        .and_then(|gas| gas.cloud(sector, cloud))
        .map_or(position, |cloud| cloud.position);
    let entity = world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            heading_along(goal - position),
            NpcShip {
                waypoints: [position, goal],
                target_index: 1,
                arrival_radius: 14.0,
            },
            NpcMiner {
                home_sector: sector,
                sell_sector: sector,
                asteroid_id: cloud as usize,
                speed: GAS_COLLECTOR_SPEED,
                deliver: Some(GAS_CONSUMERS[0]),
                ..NpcMiner::default_ore_miner()
            },
            MiningBeams::default(),
            Activity::Active,
        ))
        .id();
    initialize_ship_runtime(world, entity, class);
    register_npc_entity(world, entity);
    world.resource_mut::<TestSector>().npcs.push(entity);
    entity
}

/// The collectors of the home sector: one Pelikan and one Libelle beside their
/// cloud.  The home sector has to be loaded.
pub fn spawn_gas_collectors(world: &mut World) -> [Entity; 2] {
    [
        (ShipClassId::Pelikan, Vec3::new(-60.0, 0.0, 90.0)),
        (ShipClassId::Libelle, Vec3::new(60.0, 0.0, 90.0)),
    ]
    .map(|(class, offset)| {
        let at = HOME_CLOUD_POSITION + offset;
        spawn_gas_collector(world, ship_class_by_id(class), at, HOME_CLOUD)
    })
}

/// Take the gas state of a loaded game over into the running world; `ships`
/// pairs each loaded ship with its new entity.  A game saved without clouds
/// gets full ones.
pub fn adopt_gas_state(
    live: &mut World,
    loaded: &World,
    ships: impl IntoIterator<Item = (Entity, Entity)>,
) {
    let game = loaded
        .get_resource::<GameStockMode>()
        .is_some_and(|mode| mode.0);
    match loaded.get_resource::<GasClouds>() {
        Some(gas) => live.insert_resource(gas.clone()),
        None if game => live.insert_resource(GasClouds::game()),
        None => {
            live.remove_resource::<GasClouds>();
        }
    }
    live.remove_resource::<GasRequestQueue>();
    let scoops = ships
        .into_iter()
        .filter_map(|(old, new)| Some((new, *loaded.get::<GasScoop>(old)?)))
        .collect::<HashMap<_, _>>();
    for (ship, scoop) in scoops {
        live.entity_mut(ship).insert(scoop);
    }
}
