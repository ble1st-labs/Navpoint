//! Sektor-Definitionen, Jumpgates, persistenter Sektorzustand und der atomare
//! Sektorwechsel für den Prototyp.
//!
//! Es ist immer genau ein Sektor resident: [`load_sector`] speichert zuerst den
//! Zustand des aktuell geladenen Sektors in [`SectorStore`], verwirft die
//! zugehörigen ECS-Entitäten und lädt danach den Zielsektor aus [`SectorStore`]
//! (oder erzeugt ihn beim ersten Besuch frisch aus seinen statischen Specs).
//! Der Spieler ist kein Sektorinhalt und überlebt jeden Wechsel mit
//! vollständigem Zustand (Rumpf, Fracht, Module, Energie); nur Position und Kurs
//! werden am Ankunftspunkt neu gesetzt.
//!
//! Inaktive Sektoren in [`SectorStore`] werden bei jedem Simulationsschritt
//! weitergeführt (Stationsenergie/-module, Patrouillen-Bewegung und
//! sektorübergreifende NPC-Händler).

use std::collections::BTreeMap;

use crate::traffic_control::prototype_control_point;
use crate::{
    Activity, Asteroid, CargoClassDefinition, CargoHold, CombatEvents, EnergyState,
    EscapePodEjected, FreightContainer, FreightLink, Heading, MiningBeams, MiningPhase,
    ModuleInventory, NPC_HULL_RADIUS, NpcMiner, NpcShip, ORE_CARGO, Position, STANDARD_SHIP_CLASS,
    SectorRegistry, ShipControlInput, ShipState, SimulationConfig, SimulationEvent,
    SimulationEvents, Station, StationBufferCapacity, StationDefense, StationFrame, StationHull,
    StationInventory, StationModuleInventory, StationTrade, StoredAsteroid, TestSector, Velocity,
    advance_station_energy, advance_station_modules, cargo_aboard, cargo_with_containers,
    clamp_motion, emit_ore_mined, initialize_ship_runtime, mass_per_volume,
    miner_cargo_almost_full, mining_standoff_position, ore_wanted, push_out_of_asteroid,
    recompute_ship_derived, register_npc_entity, register_station_entity, ship_collision_radius,
    spawn_asteroid, spawn_station, stations_in, step_delivery, step_miner_kinematics,
    step_mining_extraction, stow_cargo, stow_in, way_around,
};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;

/// Sector id of the three-station start sector (M2 test sector content).
pub const HOME_SECTOR: u32 = 0;
/// Sector id of the second sector with a single blue station.
pub const BLUE_SECTOR: u32 = 1;
/// Sector id of the third sector (two stations, one patrol NPC, triangle links).
pub const AMBER_SECTOR: u32 = 2;
/// Sector id of the fourth sector: the large fleet showroom where all 33
/// released ship assets are lined up by size.  No NPC navigation ever leads here.
pub const SHOWROOM_SECTOR: u32 = 3;

/// Default trigger radius of a prototype jumpgate.
pub const GATE_TRIGGER_RADIUS: f32 = 60.0;
/// Distance between a gate and the arrival point of ships jumping in.  It is
/// deliberately larger than [`GATE_TRIGGER_RADIUS`] so an arrival cannot
/// trigger the return jump in the same step.
pub const GATE_ARRIVAL_OFFSET: f32 = 140.0;
/// Default full charge required before a jumpgate accepts a transit.
pub const GATE_CHARGE_MAX: f32 = 1.0;
/// Default charge rate per second while a jumpgate is not cooling down.
pub const GATE_CHARGE_RATE: f32 = 1.0;
/// Default cooldown duration after a completed player transit.
pub const GATE_COOLDOWN_DURATION: f32 = 2.0;
/// Minimum 3D clearance around an arrival position against stations and NPCs.
pub const GATE_EXIT_CLEARANCE: f32 = 30.0;

/// One jumpgate endpoint.  `arrival_offset` is applied to this gate's own
/// position when a ship arrives at this gate from the linked sector.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct JumpGate {
    pub target_sector: u32,
    pub trigger_radius: f32,
    pub arrival_offset: Vec3,
    pub charge: f32,
    pub charge_max: f32,
    pub charge_rate: f32,
    pub cooldown_remaining: f32,
    pub cooldown_duration: f32,
}

impl JumpGate {
    pub const fn ready(target_sector: u32, trigger_radius: f32, arrival_offset: Vec3) -> Self {
        Self {
            target_sector,
            trigger_radius,
            arrival_offset,
            charge: GATE_CHARGE_MAX,
            charge_max: GATE_CHARGE_MAX,
            charge_rate: GATE_CHARGE_RATE,
            cooldown_remaining: 0.0,
            cooldown_duration: GATE_COOLDOWN_DURATION,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.cooldown_remaining <= 0.0 && self.charge >= self.charge_max
    }
}

/// Human-readable short sector label for HUD display.
pub const fn sector_name(id: u32) -> &'static str {
    match id {
        HOME_SECTOR => "HOME",
        BLUE_SECTOR => "BLUE",
        AMBER_SECTOR => "AMBER",
        SHOWROOM_SECTOR => "FLEET",
        _ => "UNKNOWN",
    }
}

/// Default classification whether a built-in sector contains a planet.
pub const fn default_is_planet_sector(id: u32) -> bool {
    matches!(id, HOME_SECTOR | AMBER_SECTOR)
}

/// Whether sector `id` has a planet, resident or not.
pub fn sector_has_planet(world: &World, id: u32) -> bool {
    let resident = world.get_resource::<TestSector>().map(|sector| sector.id);
    let flag = if resident == Some(id) {
        world.get_resource::<IsPlanetSector>().map(|flag| flag.0)
    } else {
        world
            .get_resource::<SectorStore>()
            .and_then(|store| store.sectors.get(&id))
            .map(|sector| sector.is_planet_sector)
    };
    flag.unwrap_or_else(|| default_is_planet_sector(id))
}

/// Advance cooldown and charge timers for every jumpgate in the active sector.
pub fn advance_jumpgates(world: &mut World, dt: f32) {
    if dt <= 0.0 {
        return;
    }
    let Some(gates) = world
        .get_resource::<TestSector>()
        .map(|sector| sector.gates.clone())
    else {
        return;
    };
    for gate_entity in gates {
        if let Some(mut gate) = world.get_mut::<JumpGate>(gate_entity) {
            if gate.cooldown_remaining > 0.0 {
                gate.cooldown_remaining = (gate.cooldown_remaining - dt).max(0.0);
            } else if gate.charge < gate.charge_max {
                gate.charge = (gate.charge + gate.charge_rate * dt).min(gate.charge_max);
            }
        }
    }
}

/// Compute a deterministic safe arrival point in the currently loaded sector,
/// avoiding overlap with any station or NPC within [`GATE_EXIT_CLEARANCE`].
fn safe_arrival_position(world: &World, gate_position: Vec3, base_arrival: Vec3) -> Vec3 {
    let is_clear = |candidate: Vec3| -> bool {
        let Some(sector) = world.get_resource::<TestSector>() else {
            return true;
        };
        for &station in &sector.stations {
            let station_pos = crate::position(world, station);
            let min_dist = world
                .get::<Station>(station)
                .map_or(75.0, |s| s.docking_radius)
                + GATE_EXIT_CLEARANCE;
            if candidate.distance_squared(station_pos) < min_dist * min_dist {
                return false;
            }
        }
        for &npc in &sector.npcs {
            let npc_pos = crate::position(world, npc);
            if candidate.distance_squared(npc_pos) < GATE_EXIT_CLEARANCE * GATE_EXIT_CLEARANCE {
                return false;
            }
        }
        true
    };
    if is_clear(base_arrival) {
        return base_arrival;
    }
    let radius = GATE_ARRIVAL_OFFSET + 60.0;
    for i in 0..8 {
        let angle = (i as f32) * (std::f32::consts::TAU / 8.0);
        let candidate = gate_position + Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius);
        if is_clear(candidate) {
            return candidate;
        }
    }
    base_arrival + Vec3::Y * 60.0
}

/// The one resident sector.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActiveSector(pub u32);

/// Monotonic counter that is bumped by every [`load_sector`].  The
/// presentation layer compares it to detect sector changes without inspecting
/// simulation internals.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SectorGeneration(pub u64);

/// Game content mode: sectors loaded after [`crate::spawn_game_sector`] seed
/// their stations with the small finite stock; bare test sectors stay empty.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameStockMode(pub bool);

/// Whether the currently resident sector is classified as a planet sector.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IsPlanetSector(pub bool);

/// Phase of a cross-sector NPC cargo trader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcTradePhase {
    /// Fly to the buy station in `home_sector` and load cargo.
    GoToBuyStation,
    /// Fly to the jumpgate leading to `sell_sector`.
    GoToOutboundGate,
    /// Fly to the sell station in `sell_sector` and unload cargo.
    GoToSellStation,
    /// Fly to the jumpgate leading back to `home_sector`.
    GoToReturnGate,
}

/// Autonomous NPC trader that buys cargo in `home_sector`, jumps through the
/// jumpgate to `sell_sector`, sells the cargo at its station, and returns.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcTrader {
    pub home_sector: u32,
    pub sell_sector: u32,
    pub cargo_id: &'static str,
    pub quantity: f32,
    pub phase: NpcTradePhase,
    pub arrival_radius: f32,
    pub speed: f32,
}

impl NpcTrader {
    pub const fn default_ore_trader() -> Self {
        Self {
            home_sector: HOME_SECTOR,
            sell_sector: BLUE_SECTOR,
            cargo_id: ORE_CARGO.id,
            quantity: 5.0,
            phase: NpcTradePhase::GoToBuyStation,
            arrival_radius: 25.0,
            speed: 160.0,
        }
    }

    pub fn cargo_class(&self) -> &'static CargoClassDefinition {
        crate::CARGO_CLASSES
            .iter()
            .copied()
            .find(|c| c.id == self.cargo_id)
            .unwrap_or(&ORE_CARGO)
    }
}

/// Preserved state of a station in an inactive (non-resident) sector.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredStation {
    pub color_id: usize,
    pub position: Vec3,
    pub docking_radius: f32,
    pub inventory: StationInventory,
    pub buffer_capacity: StationBufferCapacity,
    pub modules: StationModuleInventory,
    pub defense: StationDefense,
    pub trade: StationTrade,
    pub hull: StationHull,
    pub energy: EnergyState,
}

/// Preserved state of an NPC ship in an inactive (non-resident) sector.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredNpc {
    pub position: Vec3,
    pub velocity: Vec3,
    pub heading: Heading,
    pub activity: Activity,
    pub npc: NpcShip,
    pub trader: Option<NpcTrader>,
    pub miner: Option<NpcMiner>,
    pub random_nav: Option<crate::NpcRandomNav>,
    pub state: ShipState,
    pub shield: crate::ShieldState,
    pub modules: ModuleInventory,
    /// The hull only; the containers clamped to the ship are listed below.
    pub cargo: CargoHold,
    pub containers: Vec<FreightContainer>,
    pub energy: EnergyState,
    pub control_input: Option<ShipControlInput>,
    /// Orders, see [`crate::commands_fleet`].
    pub fleet: Option<Box<crate::ShipOrders>>,
}

impl StoredNpc {
    /// Hull and containers as one hold.
    pub fn cargo_aboard(&self) -> CargoHold {
        let containers = self.containers.iter().collect::<Vec<_>>();
        cargo_with_containers(&self.cargo, mass_per_volume(self.state.class), &containers)
    }

    /// Book the difference between `after` and what is aboard.
    pub fn stow_cargo(&mut self, after: &CargoHold) {
        let mut containers = self.containers.iter_mut().collect::<Vec<_>>();
        stow_in(&mut self.cargo, &mut containers, after);
    }
}

/// Preserved and continuously simulated state of one non-resident sector.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredSectorState {
    pub id: u32,
    pub is_planet_sector: bool,
    pub tick: u64,
    pub stations: Vec<StoredStation>,
    pub npcs: Vec<StoredNpc>,
    pub asteroids: Vec<StoredAsteroid>,
}

/// In-memory store for all currently non-resident sectors so leaving a sector
/// never resets stock, production, or NPC state, and inactive sectors keep
/// advancing at every fixed simulation step.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct SectorStore {
    pub sectors: BTreeMap<u32, StoredSectorState>,
}

struct StationSpec {
    color_id: usize,
    position: Vec3,
}

struct NpcSpec {
    position: Vec3,
    velocity: Vec3,
    waypoints: [Vec3; 2],
    target_index: usize,
    arrival_radius: f32,
    active: bool,
}

struct GateSpec {
    position: Vec3,
    target_sector: u32,
}

const GATE_ARRIVAL_OFFSET_VEC: Vec3 = Vec3::new(0.0, 0.0, -GATE_ARRIVAL_OFFSET);

const HOME_STATIONS: [StationSpec; 3] = [
    StationSpec {
        color_id: 0,
        position: Vec3::new(-180.0, 0.0, 0.0),
    },
    StationSpec {
        color_id: 1,
        position: Vec3::new(220.0, 120.0, -160.0),
    },
    StationSpec {
        color_id: 2,
        position: Vec3::new(-260.0, -100.0, -280.0),
    },
];

const HOME_NPCS: [NpcSpec; 2] = [
    NpcSpec {
        position: Vec3::new(0.0, 40.0, 140.0),
        velocity: Vec3::new(-84.0, 0.0, 0.0),
        waypoints: [Vec3::new(0.0, 40.0, 140.0), Vec3::new(-360.0, 40.0, 140.0)],
        target_index: 1,
        arrival_radius: 12.0,
        active: true,
    },
    NpcSpec {
        position: Vec3::new(360.0, -80.0, -220.0),
        velocity: Vec3::new(0.0, 0.0, 64.0),
        waypoints: [
            Vec3::new(360.0, -80.0, -220.0),
            Vec3::new(360.0, -80.0, 220.0),
        ],
        target_index: 1,
        arrival_radius: 12.0,
        active: false,
    },
];

const HOME_GATES: [GateSpec; 3] = [
    GateSpec {
        position: Vec3::new(420.0, 0.0, 420.0),
        target_sector: BLUE_SECTOR,
    },
    GateSpec {
        position: Vec3::new(-420.0, 0.0, 420.0),
        target_sector: AMBER_SECTOR,
    },
    GateSpec {
        position: Vec3::new(0.0, 0.0, 420.0),
        target_sector: SHOWROOM_SECTOR,
    },
];

/// Return gate in the fleet showroom sector, placed well aft of the `Z = 0`
/// lineup so bow and stern of every displayed ship stay completely clear.
const SHOWROOM_GATES: [GateSpec; 1] = [GateSpec {
    position: crate::showroom::SHOWROOM_RETURN_GATE_POSITION,
    target_sector: HOME_SECTOR,
}];

/// The second sector: exactly one blue station and gates to home and amber.
const BLUE_STATIONS: [StationSpec; 1] = [StationSpec {
    color_id: 2,
    position: Vec3::new(-180.0, 0.0, 0.0),
}];

const BLUE_GATES: [GateSpec; 2] = [
    GateSpec {
        position: Vec3::new(420.0, 0.0, 420.0),
        target_sector: HOME_SECTOR,
    },
    GateSpec {
        position: Vec3::new(-420.0, 0.0, -420.0),
        target_sector: AMBER_SECTOR,
    },
];

/// The third sector: two stations, one patrol NPC, and gates to home and blue.
const AMBER_STATIONS: [StationSpec; 2] = [
    StationSpec {
        color_id: 0,
        position: Vec3::new(-220.0, 40.0, -80.0),
    },
    StationSpec {
        color_id: 1,
        position: Vec3::new(240.0, -60.0, 120.0),
    },
];

const AMBER_NPCS: [NpcSpec; 1] = [NpcSpec {
    position: Vec3::new(0.0, 20.0, 0.0),
    velocity: Vec3::new(72.0, 0.0, 0.0),
    waypoints: [Vec3::new(-240.0, 20.0, 0.0), Vec3::new(240.0, 20.0, 0.0)],
    target_index: 1,
    arrival_radius: 16.0,
    active: true,
}];

const AMBER_GATES: [GateSpec; 2] = [
    GateSpec {
        position: Vec3::new(-420.0, 0.0, 420.0),
        target_sector: HOME_SECTOR,
    },
    GateSpec {
        position: Vec3::new(420.0, 0.0, -420.0),
        target_sector: BLUE_SECTOR,
    },
];

/// Attach the default Ore cross-sector trader behavior to an NPC ship.
pub fn attach_default_trader(world: &mut World, npc: Entity) {
    world
        .entity_mut(npc)
        .insert(NpcTrader::default_ore_trader());
}

/// Heading that points the ship nose along `direction`, using the same
/// convention as the NPC heading sync.
pub fn heading_along(direction: Vec3) -> Heading {
    let direction = direction.normalize_or_zero();
    let horizontal = direction.x.hypot(direction.z);
    Heading::new(
        (-direction.x).atan2(-direction.z),
        direction.y.atan2(horizontal),
    )
}

/// Pack a single live station entity into a [`StoredStation`].
fn pack_station(world: &World, entity: Entity) -> Option<StoredStation> {
    let station = *world.get::<Station>(entity)?;
    Some(StoredStation {
        color_id: station.id,
        position: crate::position(world, entity),
        docking_radius: station.docking_radius,
        inventory: world.get::<StationInventory>(entity)?.clone(),
        buffer_capacity: *world.get::<StationBufferCapacity>(entity)?,
        modules: world.get::<StationModuleInventory>(entity)?.clone(),
        defense: world.get::<StationDefense>(entity)?.clone(),
        trade: world.get::<StationTrade>(entity)?.clone(),
        hull: *world.get::<StationHull>(entity)?,
        energy: world.get::<EnergyState>(entity)?.clone(),
    })
}

/// Pack a single live NPC entity into a [`StoredNpc`].
pub(crate) fn pack_npc(world: &World, entity: Entity) -> Option<StoredNpc> {
    if world.get::<EscapePodEjected>(entity).is_some() {
        return None;
    }
    let state = world.get::<ShipState>(entity)?.clone();
    let mut containers = world
        .iter_entities()
        .filter_map(|other| other.get::<FreightContainer>())
        .filter(|container| container.link == FreightLink::Mounted(entity))
        .cloned()
        .collect::<Vec<_>>();
    containers.sort_by_key(|container| (container.unit.berth, container.id));
    // The ship they are clamped to gets a new entity when it comes back.
    for container in &mut containers {
        container.link = FreightLink::Free;
    }
    let shield = world
        .get::<crate::ShieldState>(entity)
        .copied()
        .unwrap_or_else(|| crate::ShieldState::full(state.class.shield));
    Some(StoredNpc {
        position: crate::position(world, entity),
        velocity: crate::velocity(world, entity),
        heading: *world.get::<Heading>(entity)?,
        activity: *world.get::<Activity>(entity)?,
        npc: *world.get::<NpcShip>(entity)?,
        trader: world.get::<NpcTrader>(entity).copied(),
        miner: world.get::<NpcMiner>(entity).copied(),
        random_nav: world.get::<crate::NpcRandomNav>(entity).copied(),
        state,
        shield,
        modules: world.get::<ModuleInventory>(entity)?.clone(),
        cargo: world.get::<CargoHold>(entity)?.clone(),
        containers,
        energy: world.get::<EnergyState>(entity)?.clone(),
        control_input: world.get::<ShipControlInput>(entity).copied(),
        fleet: world
            .get::<crate::ShipOrders>(entity)
            .cloned()
            .map(Box::new),
    })
}

/// Spawn a [`StoredStation`] into the active world and register it.
fn spawn_stored_station(world: &mut World, stored: StoredStation) -> Entity {
    let entity = world
        .spawn((
            Position(stored.position),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            Station {
                docking_radius: stored.docking_radius,
                id: stored.color_id,
            },
            Activity::Active,
            stored.inventory,
            stored.buffer_capacity,
            stored.modules,
            stored.defense,
            stored.trade,
            stored.hull,
            stored.energy,
        ))
        .id();
    register_station_entity(world, entity);
    entity
}

/// Spawn a [`StoredNpc`] into the active world and register it.
pub(crate) fn spawn_stored_npc(world: &mut World, stored: StoredNpc) -> Entity {
    let entity = world
        .spawn((
            Position(stored.position),
            Velocity(stored.velocity),
            stored.heading,
            stored.npc,
            stored.activity,
            stored.state,
            stored.shield,
            stored.modules,
            stored.cargo,
            stored.energy,
        ))
        .id();
    if let Some(trader) = stored.trader {
        world.entity_mut(entity).insert(trader);
    }
    if let Some(miner) = stored.miner {
        world
            .entity_mut(entity)
            .insert((miner, MiningBeams::default()));
    }
    if let Some(nav) = stored.random_nav {
        world.entity_mut(entity).insert(nav);
    }
    if let Some(input) = stored.control_input {
        world.entity_mut(entity).insert(input);
    }
    if let Some(orders) = stored.fleet {
        world.entity_mut(entity).insert(*orders);
    }
    for mut container in stored.containers {
        container.link = FreightLink::Mounted(entity);
        world.spawn(container);
    }
    let class = world.get::<ShipState>(entity).map(|state| state.class.id);
    if let Some(class) = class {
        crate::equipment::equip(
            world,
            entity,
            crate::equipment::ShipEquipment::standard(class),
        );
    }
    recompute_ship_derived(world, entity);
    register_npc_entity(world, entity);
    entity
}

/// World in which the stations of inactive sectors are advanced.  Building one
/// costs far more than the work done in it, so it is kept between ticks and
/// emptied after every station.
#[derive(Resource, Default)]
pub(crate) struct OffscreenWorld(Option<World>);

/// One tick of station energy and modules (production, repair) off screen.
fn advance_stored_station(scratch: &mut World, station: &mut StoredStation, dt: f32) {
    let entity = spawn_stored_station(scratch, station.clone());
    advance_station_energy(scratch, entity, dt);
    advance_station_modules(scratch, entity, dt);
    if let Some(mut updated) = pack_station(scratch, entity) {
        // They name entities of the scratch world.  The next energy tick
        // rebuilds them, and saves never held them.
        updated.energy.consumers.clear();
        *station = updated;
    }
    scratch.despawn(entity);
    if let Some(mut registry) = scratch.get_resource_mut::<SectorRegistry>() {
        *registry = SectorRegistry::default();
    }
    if let Some(mut events) = scratch.get_resource_mut::<CombatEvents>() {
        events.items.clear();
    }
}

/// Create a fresh [`StoredSectorState`] for `id` (used when an NPC trader jumps
/// into a sector that the player has never visited yet).
fn create_fresh_stored_sector(id: u32, game_stock: bool) -> StoredSectorState {
    let mut temp = World::new();
    let stations = station_specs(id)
        .iter()
        .map(|spec| {
            let station = spawn_station(&mut temp, spec.color_id, spec.position);
            if game_stock {
                apply_game_stock(&mut temp, station);
            }
            pack_station(&temp, station).expect("fresh station packs")
        })
        .collect::<Vec<_>>();
    let npcs = npc_specs(id)
        .iter()
        .map(|spec| {
            let npc = spawn_sector_npc(&mut temp, spec);
            pack_npc(&temp, npc).expect("fresh npc packs")
        })
        .collect::<Vec<_>>();
    StoredSectorState {
        id,
        is_planet_sector: default_is_planet_sector(id),
        tick: 0,
        stations,
        npcs,
        asteroids: Vec::new(),
    }
}

/// A fresh stored sector whose containers have numbers of their own.
fn new_stored_sector(world: &mut World, id: u32, game_stock: bool) -> StoredSectorState {
    let mut sector = create_fresh_stored_sector(id, game_stock);
    let first = crate::freight::next_container_id(world);
    let containers = sector.npcs.iter_mut().flat_map(|npc| &mut npc.containers);
    for (number, container) in (first..).zip(containers) {
        container.id = number;
        container.sector = id;
    }
    sector
}

/// Store `npc` in the inactive sector `target`, creating it if it is new.
pub(crate) fn deposit_npc(world: &mut World, target: u32, game_stock: bool, mut npc: StoredNpc) {
    for container in &mut npc.containers {
        container.sector = target;
    }
    world.init_resource::<SectorStore>();
    if !world
        .resource::<SectorStore>()
        .sectors
        .contains_key(&target)
    {
        let sector = new_stored_sector(world, target, game_stock);
        world
            .resource_mut::<SectorStore>()
            .sectors
            .insert(target, sector);
    }
    if let Some(sector) = world.resource_mut::<SectorStore>().sectors.get_mut(&target) {
        sector.npcs.push(npc);
    }
}

/// Pack all live asteroid entities in deterministic id order.
fn pack_asteroids(world: &mut World) -> Vec<StoredAsteroid> {
    let mut query = world.query::<(&Position, &Asteroid)>();
    let mut asteroids = query
        .iter(world)
        .map(|(pos, ast)| StoredAsteroid {
            id: ast.id,
            position: pos.0,
            radius: ast.radius,
            ore_remaining: ast.ore_remaining,
            ore_max: ast.ore_max,
        })
        .collect::<Vec<_>>();
    asteroids.sort_by_key(|ast| ast.id);
    asteroids
}

/// Save the currently resident sector's mutable content into [`SectorStore`]
/// before despawning it.  [`SHOWROOM_SECTOR`] is a static display sector and
/// is never archived as a simulated gameplay sector.
fn archive_current_sector(world: &mut World) {
    let Some(sector) = world.get_resource::<TestSector>().cloned() else {
        return;
    };
    let (station_entities, stations): (Vec<_>, Vec<_>) = sector
        .stations
        .iter()
        .filter_map(|&entity| Some((entity, pack_station(world, entity)?)))
        .unzip();
    let (npc_entities, npcs): (Vec<_>, Vec<_>) = sector
        .npcs
        .iter()
        .filter_map(|&entity| Some((entity, pack_npc(world, entity)?)))
        .unzip();
    // What flies or lies in wait stays with the sector, whatever else it holds.
    let mut leaving = [sector.stations.as_slice(), &sector.npcs].concat();
    let mut freighters = world.query::<(Entity, &crate::Freighter)>();
    leaving.extend(
        freighters
            .iter(world)
            .filter(|(_, freighter)| freighter.sector == sector.id)
            .map(|(entity, _)| entity),
    );
    crate::ordnance::archive_ordnance(world, sector.id, &station_entities, &npc_entities, &leaving);
    if sector.id == SHOWROOM_SECTOR {
        return;
    }
    let asteroids = pack_asteroids(world);
    if sector.stations.is_empty() && sector.npcs.is_empty() && asteroids.is_empty() {
        return;
    }
    let previous_tick = world
        .get_resource::<SectorStore>()
        .and_then(|store| store.sectors.get(&sector.id))
        .map_or(0, |s| s.tick);
    let is_planet_sector = world
        .get_resource::<IsPlanetSector>()
        .map_or_else(|| default_is_planet_sector(sector.id), |flag| flag.0);
    world.init_resource::<SectorStore>();
    world.resource_mut::<SectorStore>().sectors.insert(
        sector.id,
        StoredSectorState {
            id: sector.id,
            is_planet_sector,
            tick: previous_tick,
            stations,
            npcs,
            asteroids,
        },
    );
}

/// Despawn the complete content of the currently loaded sector (stations,
/// NPCs, gates, asteroids).  The player and helper-spawned dynamic ships are
/// not sector content and survive; their registry membership is retained.
fn despawn_sector_content(world: &mut World) {
    let mut content = world
        .get_resource::<TestSector>()
        .map(|sector| {
            sector
                .stations
                .iter()
                .chain(&sector.npcs)
                .chain(&sector.gates)
                .copied()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let asteroid_entities = {
        let mut query = world.query_filtered::<Entity, With<Asteroid>>();
        query.iter(world).collect::<Vec<_>>()
    };
    content.extend(asteroid_entities);
    // Containers clamped to these ships were stored with them.
    for &entity in &content {
        crate::freight::despawn_containers_of(world, entity);
    }
    let showroom_entities = {
        let mut query = world.query_filtered::<Entity, With<crate::ShowroomShip>>();
        query.iter(world).collect::<Vec<_>>()
    };
    content.extend(showroom_entities);
    for entity in content.iter().copied() {
        if let Ok(entity_mut) = world.get_entity_mut(entity) {
            entity_mut.despawn();
        }
    }
    // No fight follows the player through a gate; what is in flight was
    // stored with the sector before.
    let fighting = world
        .iter_entities()
        .filter(|entity| {
            entity.contains::<crate::Attackers>() || entity.contains::<crate::SustainedBeams>()
        })
        .map(|entity| entity.id())
        .collect::<Vec<_>>();
    for entity in fighting {
        world
            .entity_mut(entity)
            .remove::<(crate::Attackers, crate::SustainedBeams)>();
    }
    if let Some(mut registry) = world.get_resource_mut::<crate::SectorRegistry>() {
        registry.stations.retain(|entity| !content.contains(entity));
        registry.npcs.retain(|entity| !content.contains(entity));
    }
}

/// Load exactly one sector as the resident sector.  The outgoing sector's
/// stations and NPCs are preserved in [`SectorStore`], and if `id` already
/// exists in [`SectorStore`], its exact state is restored instead of spawning
/// fresh specs.  The player entity is carried over unchanged.
pub fn load_sector(world: &mut World, id: u32) {
    if let Some(old) = world.get_resource::<TestSector>().map(|sector| sector.id) {
        crate::haulers::settle(world, old);
    }
    // Orders name their targets by entities of the sector they leave.
    crate::combat_orders::cease_all(world);
    archive_current_sector(world);
    despawn_sector_content(world);
    let player = world
        .get_resource::<TestSector>()
        .expect("player must exist before loading a sector")
        .player;
    let game_stock = world
        .get_resource::<GameStockMode>()
        .is_some_and(|mode| mode.0);

    world.init_resource::<SectorStore>();
    let existing = world.resource_mut::<SectorStore>().sectors.remove(&id);

    let (is_planet_sector, stations, npcs) = if let Some(stored) = existing {
        let is_planet = stored.is_planet_sector;
        let stations = stored
            .stations
            .into_iter()
            .map(|station| spawn_stored_station(world, station))
            .collect::<Vec<_>>();
        let npcs = stored
            .npcs
            .into_iter()
            .map(|npc| spawn_stored_npc(world, npc))
            .collect::<Vec<_>>();
        for ast in stored.asteroids {
            let entity = spawn_asteroid(world, ast.id, ast.position, ast.radius, ast.ore_max);
            if let Some(mut a) = world.get_mut::<Asteroid>(entity) {
                a.ore_remaining = ast.ore_remaining;
            }
        }
        (is_planet, stations, npcs)
    } else {
        let stations = station_specs(id)
            .iter()
            .map(|spec| spawn_station(world, spec.color_id, spec.position))
            .collect::<Vec<_>>();
        if game_stock {
            for station in &stations {
                apply_game_stock(world, *station);
            }
        }
        let npcs = npc_specs(id)
            .iter()
            .map(|spec| spawn_sector_npc(world, spec))
            .collect::<Vec<_>>();
        (default_is_planet_sector(id), stations, npcs)
    };
    crate::ordnance::restore_ordnance(world, id, &stations, &npcs);
    let gates = spawn_gates_for_sector(world, id);
    if id == SHOWROOM_SECTOR {
        crate::spawn_showroom_ships(world);
    }

    world.insert_resource(crate::SectorBounds {
        half_extents: crate::sector_bounds_half_extents(id),
    });
    // Stations stay in the world across transitions and may stand far out.
    crate::fit_sector_bounds(world, id);
    crate::sync_moorings(world, id);
    world.insert_resource(TestSector {
        id,
        player,
        stations,
        npcs,
        gates,
    });
    world.insert_resource(ActiveSector(id));
    world.insert_resource(IsPlanetSector(is_planet_sector));
    let generation = world
        .get_resource::<SectorGeneration>()
        .map_or(0, |counter| counter.0);
    world.insert_resource(SectorGeneration(generation + 1));
}

/// Spawn the deterministic prototype jumpgates of sector `id` and return
/// their entities.  Gates are static infrastructure without mutable state,
/// so consumers like the persistence restore may re-derive them at any time
/// instead of snapshotting them.
pub fn spawn_gates_for_sector(world: &mut World, id: u32) -> Vec<Entity> {
    gate_specs(id)
        .iter()
        .map(|spec| {
            world
                .spawn((
                    Position(spec.position),
                    Velocity(Vec3::ZERO),
                    Heading::new(0.0, 0.0),
                    JumpGate::ready(
                        spec.target_sector,
                        GATE_TRIGGER_RADIUS,
                        GATE_ARRIVAL_OFFSET_VEC,
                    ),
                    Activity::Active,
                ))
                .id()
        })
        .collect()
}

pub(crate) fn arrival_position_for_sector(target: u32, from: u32) -> Vec3 {
    gate_specs(target)
        .iter()
        .filter(|spec| spec.target_sector == from)
        .map(|spec| spec.position + GATE_ARRIVAL_OFFSET_VEC)
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or(Vec3::ZERO)
}

/// Atomically move the persistent player into the sector `target` through one
/// of its gates.  Only the player triggers prototype transitions and a docked
/// player never jumps.  The player is placed at the arrival point of the gate
/// in the target sector that links back to the current sector, with zero
/// velocity and the nose pointing at the sector center.  Hardpoint targets
/// that pointed into the previous sector are cleared deliberately.
///
/// Returns `true` when a transition happened.
pub fn transition_to_sector(world: &mut World, target: u32) -> bool {
    let Some(current) = world.get_resource::<TestSector>().cloned() else {
        return false;
    };
    if target == current.id {
        return false;
    }
    let player = current.player;
    if world.get::<crate::DockedTo>(player).is_some() {
        return false;
    }
    let from = current.id;
    load_sector(world, target);

    let sector = world.resource::<TestSector>().clone();
    let arrival_gate = sector
        .gates
        .iter()
        .copied()
        .filter(|gate| {
            world
                .get::<JumpGate>(*gate)
                .is_some_and(|g| g.target_sector == from)
        })
        .min_by(|a, b| {
            let pa = crate::position(world, *a) + world.get::<JumpGate>(*a).unwrap().arrival_offset;
            let pb = crate::position(world, *b) + world.get::<JumpGate>(*b).unwrap().arrival_offset;
            pa.length_squared().total_cmp(&pb.length_squared())
        });
    let arrival = if let Some(gate_entity) = arrival_gate {
        let gate_component = *world
            .get::<JumpGate>(gate_entity)
            .expect("gate component checked");
        let gate_pos = crate::position(world, gate_entity);
        let base_arrival = gate_pos + gate_component.arrival_offset;
        let safe = safe_arrival_position(world, gate_pos, base_arrival);
        if let Some(mut gate) = world.get_mut::<JumpGate>(gate_entity) {
            gate.cooldown_remaining = gate.cooldown_duration;
            gate.charge = 0.0;
        }
        safe
    } else {
        Vec3::ZERO
    };
    crate::set_motion(world, player, arrival, Vec3::ZERO);
    if let Some(mut heading) = world.get_mut::<Heading>(player) {
        *heading = heading_along(-arrival);
    }
    if let Some(mut inventory) = world.get_mut::<crate::ModuleInventory>(player) {
        for hardpoint in &mut inventory.hardpoints {
            hardpoint.target = None;
            hardpoint.auto_target = None;
        }
    }
    world
        .resource_mut::<SimulationEvents>()
        .items
        .push(SimulationEvent::SectorTransition { from, to: target });
    true
}

/// Transfer up to `requested` units of `class` atomically from `source` to
/// `destination`, respecting both source stock and destination capacity.
fn transfer_available_cargo(
    source: &mut CargoHold,
    destination: &mut CargoHold,
    class: &'static CargoClassDefinition,
    requested: f32,
) -> f32 {
    let available = source.quantity(class).min(requested).max(0.0);
    if available <= 0.0 {
        return 0.0;
    }
    let max_by_volume = if destination.volume_capacity.is_finite() && class.unit_volume > 0.0 {
        (destination.remaining_volume() / class.unit_volume).max(0.0)
    } else {
        available
    };
    let max_by_mass = if destination.mass_capacity.is_finite() && class.unit_mass > 0.0 {
        (destination.remaining_mass() / class.unit_mass).max(0.0)
    } else {
        available
    };
    let amount = available.min(max_by_volume).min(max_by_mass).floor();
    if amount <= 0.0 {
        return 0.0;
    }
    if source.remove(class, amount).is_err() {
        return 0.0;
    }
    if destination.add(class, amount).is_err() {
        let _ = source.add(class, amount);
        return 0.0;
    }
    amount
}

enum TraderStepOutcome {
    Stay,
    Jump {
        target_sector: u32,
        next_phase: NpcTradePhase,
    },
}

#[allow(clippy::too_many_arguments)]
fn step_trader_kinematics(
    stations: &[StationFrame],
    pos: &mut Vec3,
    vel: &mut Vec3,
    heading: &mut Heading,
    target_pos: Vec3,
    arrival_radius: f32,
    speed: f32,
    dt: f32,
    bounds: Vec3,
) -> bool {
    let to_target = target_pos - *pos;
    if to_target.length_squared() <= arrival_radius * arrival_radius {
        *vel = Vec3::ZERO;
        return true;
    }
    let aim = way_around(stations, *pos, target_pos, NPC_HULL_RADIUS);
    let desired_velocity = (aim - *pos).normalize_or_zero() * speed;
    let next_position = *pos + desired_velocity * dt;
    let (clamped_pos, clamped_vel) = clamp_motion(next_position, desired_velocity, bounds);
    *pos = clamped_pos;
    *vel = clamped_vel;
    if clamped_vel.length_squared() > 0.0 {
        *heading = heading_along(clamped_vel);
    }
    (*pos - target_pos).length_squared() <= arrival_radius * arrival_radius
}

enum MinerStepOutcome {
    Stay,
    Jump {
        target_sector: u32,
        next_phase: MiningPhase,
    },
}

fn step_miner_for_jump(
    world: &mut World,
    sector: &TestSector,
    bounds: Vec3,
    dt: f32,
    outbound_jumps: &mut Vec<(Entity, u32, StoredNpc)>,
) {
    let stations = stations_in(world, sector.id);
    // Clear any lingering mining beams on ejected pods so shots never freeze in space.
    for &npc in &sector.npcs {
        if world.get::<EscapePodEjected>(npc).is_some()
            && let Some(mut beams) = world.get_mut::<MiningBeams>(npc)
        {
            beams.beams.clear();
        }
    }

    let miner_entities = sector
        .npcs
        .iter()
        .copied()
        .filter(|npc| {
            world.get::<NpcMiner>(*npc).is_some()
                && !crate::commands_fleet::under_orders(world, *npc)
                && world.get::<EscapePodEjected>(*npc).is_none()
                && world.get::<crate::Coupling>(*npc).is_none()
        })
        .collect::<Vec<_>>();

    for npc in miner_entities {
        let Some(mut miner) = world.get::<NpcMiner>(npc).copied() else {
            continue;
        };
        if crate::effects::drift_without_drive(world, npc, dt, bounds) {
            if let Some(mut beams) = world.get_mut::<MiningBeams>(npc) {
                beams.beams.clear();
            }
            continue;
        }
        let speed = miner.speed * crate::effects::speed_factor(world, npc);
        // A gas collector works a cloud, not an asteroid.
        let scoop = world
            .get::<ShipState>(npc)
            .and_then(|state| crate::gas_scoop_rate(state.class.id));
        if let Some(rate) = scoop {
            crate::gas::step_resident_collector(world, sector.id, &stations, npc, rate, speed, dt);
            continue;
        }
        let mut pos = crate::position(world, npc);
        let mut vel = crate::velocity(world, npc);
        let mut heading = *world.get::<Heading>(npc).expect("heading missing");
        let mut beams = Vec::new();
        let mut mined_now = 0.0;

        let target_asteroid = {
            let mut query = world.query::<(Entity, &Position, &Asteroid)>();
            query
                .iter(world)
                .find(|(_, _, ast)| ast.id == miner.asteroid_id)
                .map(|(entity, ast_pos, ast)| (entity, ast_pos.0, ast.radius, ast.ore_remaining))
        };

        let outcome = match miner.phase {
            MiningPhase::GoToAsteroid if sector.id == miner.home_sector => {
                if let Some((_, ast_pos, _, ore_remaining)) = target_asteroid {
                    if ore_remaining <= 0.0 {
                        let held = cargo_aboard(world, npc).map_or(0.0, |c| c.quantity(&ORE_CARGO));
                        if held > 0.0 {
                            miner.phase = miner.unload_phase();
                        }
                    } else {
                        let standoff =
                            mining_standoff_position(pos, ast_pos, miner.standoff_distance);
                        if step_miner_kinematics(
                            &stations,
                            &mut pos,
                            &mut vel,
                            &mut heading,
                            standoff,
                            miner.arrival_radius,
                            speed,
                            dt,
                            bounds,
                        ) {
                            heading = heading_along(ast_pos - pos);
                            miner.phase = MiningPhase::Mining;
                        }
                    }
                }
                MinerStepOutcome::Stay
            }
            MiningPhase::Mining if sector.id == miner.home_sector => {
                vel = Vec3::ZERO;
                if let Some((ast_entity, ast_pos, ast_radius, mut ore_remaining)) = target_asteroid
                {
                    heading = heading_along(ast_pos - pos);
                    let class = world
                        .get::<ShipState>(npc)
                        .expect("miner state missing")
                        .class;
                    let mut inventory = world
                        .get::<ModuleInventory>(npc)
                        .expect("miner inventory missing")
                        .clone();
                    let mut cargo = cargo_aboard(world, npc).expect("miner cargo missing");
                    let prev_beams = world
                        .get::<MiningBeams>(npc)
                        .map(|b| b.beams.clone())
                        .unwrap_or_default();
                    // A delivering miner holds its fire once it has enough.
                    let wanted = miner
                        .deliver
                        .map(|kind| ore_wanted(world, sector.id, kind) as f32);
                    let enough = |held: f32| wanted.is_some_and(|wanted| held >= wanted);

                    if !enough(cargo.quantity(&ORE_CARGO)) {
                        let (active_beams, added) = step_mining_extraction(
                            &mut miner,
                            class,
                            &mut inventory,
                            &mut cargo,
                            &prev_beams,
                            pos,
                            heading,
                            ast_pos,
                            ast_radius,
                            &mut ore_remaining,
                            dt,
                        );
                        world.entity_mut(npc).insert(inventory);
                        beams = active_beams;
                        mined_now = added;
                        if added > 0.0 {
                            stow_cargo(world, npc, &cargo);
                            if let Some(mut ast) = world.get_mut::<Asteroid>(ast_entity) {
                                ast.ore_remaining = ore_remaining;
                            }
                        }
                    }
                    let held = cargo.quantity(&ORE_CARGO);
                    if miner_cargo_almost_full(&cargo, miner.full_threshold)
                        || (held > 0.0 && (ore_remaining <= 0.0 || enough(held)))
                    {
                        beams.clear();
                        miner.phase = miner.unload_phase();
                    }
                }
                MinerStepOutcome::Stay
            }
            MiningPhase::GoToOutboundGate => {
                if let Some(gate_spec) = gate_specs(sector.id)
                    .iter()
                    .find(|g| g.target_sector == miner.sell_sector)
                    && step_miner_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        gate_spec.position,
                        GATE_TRIGGER_RADIUS,
                        speed,
                        dt,
                        bounds,
                    )
                {
                    MinerStepOutcome::Jump {
                        target_sector: miner.sell_sector,
                        next_phase: MiningPhase::GoToSellStation,
                    }
                } else {
                    MinerStepOutcome::Stay
                }
            }
            MiningPhase::GoToSellStation
                if miner.deliver.is_some() && sector.id == miner.home_sector =>
            {
                let mut cargo = cargo_aboard(world, npc).expect("miner cargo missing");
                step_delivery(
                    world,
                    sector.id,
                    &stations,
                    &mut miner,
                    &mut pos,
                    &mut vel,
                    &mut heading,
                    &mut cargo,
                    speed,
                    dt,
                    bounds,
                );
                stow_cargo(world, npc, &cargo);
                MinerStepOutcome::Stay
            }
            MiningPhase::GoToSellStation if sector.id == miner.sell_sector => {
                if let Some(&station) = sector.stations.first() {
                    let control = prototype_control_point(crate::position(world, station));
                    if step_miner_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        control,
                        miner.arrival_radius,
                        speed,
                        dt,
                        bounds,
                    ) {
                        let mut npc_cargo = cargo_aboard(world, npc).unwrap();
                        let mut station_inv =
                            world.get::<StationInventory>(station).cloned().unwrap();
                        let held = npc_cargo.quantity(&ORE_CARGO);
                        let moved = transfer_available_cargo(
                            &mut npc_cargo,
                            &mut station_inv.cargo,
                            &ORE_CARGO,
                            held,
                        );
                        if moved > 0.0 {
                            stow_cargo(world, npc, &npc_cargo);
                            world.entity_mut(station).insert(station_inv);
                            world.resource_mut::<SimulationEvents>().items.push(
                                SimulationEvent::NpcTrade {
                                    npc,
                                    station,
                                    sector: sector.id,
                                    cargo_id: ORE_CARGO.id,
                                    quantity: moved,
                                    bought: false,
                                },
                            );
                        }
                        miner.phase = MiningPhase::GoToReturnGate;
                    }
                }
                MinerStepOutcome::Stay
            }
            MiningPhase::GoToReturnGate => {
                if let Some(gate_spec) = gate_specs(sector.id)
                    .iter()
                    .find(|g| g.target_sector == miner.home_sector)
                    && step_miner_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        gate_spec.position,
                        GATE_TRIGGER_RADIUS,
                        speed,
                        dt,
                        bounds,
                    )
                {
                    MinerStepOutcome::Jump {
                        target_sector: miner.home_sector,
                        next_phase: MiningPhase::GoToAsteroid,
                    }
                } else {
                    MinerStepOutcome::Stay
                }
            }
            _ => MinerStepOutcome::Stay,
        };

        crate::set_motion(world, npc, pos, vel);
        if let Some(mut h) = world.get_mut::<Heading>(npc) {
            *h = heading;
        }
        if let Some(mut m) = world.get_mut::<NpcMiner>(npc) {
            *m = miner;
        }
        if let Some(mut active_beams) = world.get_mut::<MiningBeams>(npc) {
            active_beams.beams = beams;
        } else {
            world.entity_mut(npc).insert(MiningBeams { beams });
        }
        emit_ore_mined(world, npc, miner.asteroid_id, sector.id, mined_now);

        if let MinerStepOutcome::Jump {
            target_sector,
            next_phase,
        } = outcome
            && target_sector != sector.id
            && let Some(mut packed) = pack_npc(world, npc)
        {
            if let Some(m) = &mut packed.miner {
                m.phase = next_phase;
            }
            let arrival = arrival_position_for_sector(target_sector, sector.id);
            packed.position = arrival;
            packed.velocity = Vec3::ZERO;
            packed.heading = heading_along(-arrival);
            outbound_jumps.push((npc, target_sector, packed));
        }
    }
}

/// Advance all NPC traders in the resident sector and advance every inactive
/// sector in [`SectorStore`] (station energy/modules, patrol NPCs, and
/// off-screen NPC traders).
pub fn advance_npc_traders_and_inactive_sectors(
    world: &mut World,
    config: SimulationConfig,
    bounds: Vec3,
) {
    let Some(sector) = world.get_resource::<TestSector>().cloned() else {
        return;
    };
    let game_stock = world
        .get_resource::<GameStockMode>()
        .is_some_and(|mode| mode.0);
    let dt = config.fixed_delta_seconds;

    let stations = stations_in(world, sector.id);

    // 1. Active-sector NPC traders.
    let mut outbound_jumps: Vec<(Entity, u32, StoredNpc)> = Vec::new();
    let trader_entities = sector
        .npcs
        .iter()
        .copied()
        .filter(|npc| {
            world.get::<NpcTrader>(*npc).is_some()
                && !crate::commands_fleet::under_orders(world, *npc)
                && world.get::<EscapePodEjected>(*npc).is_none()
                && world.get::<crate::Coupling>(*npc).is_none()
        })
        .collect::<Vec<_>>();

    for npc in trader_entities {
        let Some(mut trader) = world.get::<NpcTrader>(npc).copied() else {
            continue;
        };
        if crate::effects::drift_without_drive(world, npc, dt, bounds) {
            continue;
        }
        let speed = trader.speed * crate::effects::speed_factor(world, npc);
        let mut pos = crate::position(world, npc);
        let mut vel = crate::velocity(world, npc);
        let mut heading = *world.get::<Heading>(npc).expect("heading missing");

        let outcome = match trader.phase {
            NpcTradePhase::GoToBuyStation if sector.id == trader.home_sector => {
                if let Some(&station) = sector.stations.first() {
                    let station_pos = crate::position(world, station);
                    if step_trader_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        station_pos,
                        trader.arrival_radius,
                        speed,
                        dt,
                        bounds,
                    ) {
                        let class = trader.cargo_class();
                        let mut npc_cargo = cargo_aboard(world, npc).unwrap();
                        let mut station_inv =
                            world.get::<StationInventory>(station).cloned().unwrap();
                        let moved = transfer_available_cargo(
                            &mut station_inv.cargo,
                            &mut npc_cargo,
                            class,
                            trader.quantity,
                        );
                        if moved > 0.0 {
                            stow_cargo(world, npc, &npc_cargo);
                            world.entity_mut(station).insert(station_inv);
                            trader.phase = NpcTradePhase::GoToOutboundGate;
                            world.resource_mut::<SimulationEvents>().items.push(
                                SimulationEvent::NpcTrade {
                                    npc,
                                    station,
                                    sector: sector.id,
                                    cargo_id: trader.cargo_id,
                                    quantity: moved,
                                    bought: true,
                                },
                            );
                        }
                    }
                }
                TraderStepOutcome::Stay
            }
            NpcTradePhase::GoToOutboundGate => {
                if let Some(gate_spec) = gate_specs(sector.id)
                    .iter()
                    .find(|g| g.target_sector == trader.sell_sector)
                {
                    if step_trader_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        gate_spec.position,
                        GATE_TRIGGER_RADIUS,
                        speed,
                        dt,
                        bounds,
                    ) {
                        TraderStepOutcome::Jump {
                            target_sector: trader.sell_sector,
                            next_phase: NpcTradePhase::GoToSellStation,
                        }
                    } else {
                        TraderStepOutcome::Stay
                    }
                } else {
                    TraderStepOutcome::Stay
                }
            }
            NpcTradePhase::GoToSellStation if sector.id == trader.sell_sector => {
                if let Some(&station) = sector.stations.first() {
                    let station_pos = crate::position(world, station);
                    if step_trader_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        station_pos,
                        trader.arrival_radius,
                        speed,
                        dt,
                        bounds,
                    ) {
                        let class = trader.cargo_class();
                        let mut npc_cargo = cargo_aboard(world, npc).unwrap();
                        let mut station_inv =
                            world.get::<StationInventory>(station).cloned().unwrap();
                        let held = npc_cargo.quantity(class);
                        let moved = transfer_available_cargo(
                            &mut npc_cargo,
                            &mut station_inv.cargo,
                            class,
                            held,
                        );
                        if moved > 0.0 {
                            stow_cargo(world, npc, &npc_cargo);
                            world.entity_mut(station).insert(station_inv);
                            world.resource_mut::<SimulationEvents>().items.push(
                                SimulationEvent::NpcTrade {
                                    npc,
                                    station,
                                    sector: sector.id,
                                    cargo_id: trader.cargo_id,
                                    quantity: moved,
                                    bought: false,
                                },
                            );
                        }
                        trader.phase = NpcTradePhase::GoToReturnGate;
                    }
                }
                TraderStepOutcome::Stay
            }
            NpcTradePhase::GoToReturnGate => {
                if let Some(gate_spec) = gate_specs(sector.id)
                    .iter()
                    .find(|g| g.target_sector == trader.home_sector)
                {
                    if step_trader_kinematics(
                        &stations,
                        &mut pos,
                        &mut vel,
                        &mut heading,
                        gate_spec.position,
                        GATE_TRIGGER_RADIUS,
                        speed,
                        dt,
                        bounds,
                    ) {
                        TraderStepOutcome::Jump {
                            target_sector: trader.home_sector,
                            next_phase: NpcTradePhase::GoToBuyStation,
                        }
                    } else {
                        TraderStepOutcome::Stay
                    }
                } else {
                    TraderStepOutcome::Stay
                }
            }
            _ => TraderStepOutcome::Stay,
        };

        crate::set_motion(world, npc, pos, vel);
        if let Some(mut h) = world.get_mut::<Heading>(npc) {
            *h = heading;
        }
        if let Some(mut t) = world.get_mut::<NpcTrader>(npc) {
            *t = trader;
        }

        if let TraderStepOutcome::Jump {
            target_sector,
            next_phase,
        } = outcome
            && target_sector != sector.id
            && let Some(mut packed) = pack_npc(world, npc)
        {
            if let Some(t) = &mut packed.trader {
                t.phase = next_phase;
            }
            let arrival = arrival_position_for_sector(target_sector, sector.id);
            packed.position = arrival;
            packed.velocity = Vec3::ZERO;
            packed.heading = heading_along(-arrival);
            outbound_jumps.push((npc, target_sector, packed));
        }
    }

    step_miner_for_jump(world, &sector, bounds, dt, &mut outbound_jumps);
    step_roamers_for_jump(
        world,
        &sector,
        config.npc_speed,
        bounds,
        dt,
        &mut outbound_jumps,
    );

    for (npc, target_sector, packed) in outbound_jumps {
        // Despawn from active sector, containers included.
        crate::freight::despawn_containers_of(world, npc);
        if let Ok(entity_mut) = world.get_entity_mut(npc) {
            entity_mut.despawn();
        }
        world
            .resource_mut::<TestSector>()
            .npcs
            .retain(|entity| *entity != npc);
        if let Some(mut registry) = world.get_resource_mut::<crate::SectorRegistry>() {
            registry.npcs.retain(|entity| *entity != npc);
        }
        deposit_npc(world, target_sector, game_stock, packed);
        world
            .resource_mut::<SimulationEvents>()
            .items
            .push(SimulationEvent::NpcSectorTransition {
                from: sector.id,
                to: target_sector,
            });
    }

    // 2. Inactive sectors stored in SectorStore keep simulating every tick.
    // What flies or lies there only grows older.
    crate::ordnance::advance_stored_ordnance(world, dt);
    let active_id = sector.id;
    let inactive_ids = world
        .get_resource::<SectorStore>()
        .map(|store| store.sectors.keys().copied().collect::<Vec<_>>())
        .unwrap_or_default();

    let mut arriving_to_active: Vec<StoredNpc> = Vec::new();
    let mut cross_inactive_jumps: Vec<(u32, u32, StoredNpc)> = Vec::new();
    let mut trade_events: Vec<SimulationEvent> = Vec::new();
    let mut scratch = world
        .get_resource_or_init::<OffscreenWorld>()
        .0
        .take()
        .unwrap_or_default();

    for sector_id in inactive_ids {
        let Some(mut stored) = world
            .resource_mut::<SectorStore>()
            .sectors
            .remove(&sector_id)
        else {
            continue;
        };
        // Its own bounds, as it gets them when loaded, not those of the
        // loaded sector.
        let resident_bounds = bounds;
        let bounds = crate::installation::sector_bounds_of(world, sector_id);
        stored.tick += 1;

        // Advance station energy & modules (production/repair) off-screen.
        for station in &mut stored.stations {
            advance_stored_station(&mut scratch, station, dt);
        }

        // Advance NPCs & NPC traders off-screen.
        let mut remaining_npcs = Vec::with_capacity(stored.npcs.len());
        let mut departed = Vec::new();
        for (place, mut npc) in stored.npcs.drain(..).enumerate() {
            // Ships under orders are flown by `commands_fleet`.
            if npc
                .fleet
                .as_deref()
                .is_some_and(crate::ShipOrders::controls)
            {
                remaining_npcs.push(npc);
                continue;
            }
            if let Some(mut trader) = npc.trader {
                let outcome = match trader.phase {
                    NpcTradePhase::GoToBuyStation if sector_id == trader.home_sector => {
                        if let Some(station) = stored.stations.first_mut()
                            && step_trader_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                station.position,
                                trader.arrival_radius,
                                trader.speed,
                                dt,
                                bounds,
                            )
                        {
                            let class = trader.cargo_class();
                            let mut aboard = npc.cargo_aboard();
                            let moved = transfer_available_cargo(
                                &mut station.inventory.cargo,
                                &mut aboard,
                                class,
                                trader.quantity,
                            );
                            npc.stow_cargo(&aboard);
                            if moved > 0.0 {
                                trader.phase = NpcTradePhase::GoToOutboundGate;
                                trade_events.push(SimulationEvent::NpcTrade {
                                    npc: Entity::PLACEHOLDER,
                                    station: Entity::PLACEHOLDER,
                                    sector: sector_id,
                                    cargo_id: trader.cargo_id,
                                    quantity: moved,
                                    bought: true,
                                });
                            }
                        }
                        TraderStepOutcome::Stay
                    }
                    NpcTradePhase::GoToOutboundGate => {
                        if let Some(gate_spec) = gate_specs(sector_id)
                            .iter()
                            .find(|g| g.target_sector == trader.sell_sector)
                            && step_trader_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                gate_spec.position,
                                GATE_TRIGGER_RADIUS,
                                trader.speed,
                                dt,
                                bounds,
                            )
                        {
                            TraderStepOutcome::Jump {
                                target_sector: trader.sell_sector,
                                next_phase: NpcTradePhase::GoToSellStation,
                            }
                        } else {
                            TraderStepOutcome::Stay
                        }
                    }
                    NpcTradePhase::GoToSellStation if sector_id == trader.sell_sector => {
                        if let Some(station) = stored.stations.first_mut()
                            && step_trader_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                station.position,
                                trader.arrival_radius,
                                trader.speed,
                                dt,
                                bounds,
                            )
                        {
                            let class = trader.cargo_class();
                            let mut aboard = npc.cargo_aboard();
                            let held = aboard.quantity(class);
                            let moved = transfer_available_cargo(
                                &mut aboard,
                                &mut station.inventory.cargo,
                                class,
                                held,
                            );
                            npc.stow_cargo(&aboard);
                            if moved > 0.0 {
                                trade_events.push(SimulationEvent::NpcTrade {
                                    npc: Entity::PLACEHOLDER,
                                    station: Entity::PLACEHOLDER,
                                    sector: sector_id,
                                    cargo_id: trader.cargo_id,
                                    quantity: moved,
                                    bought: false,
                                });
                            }
                            trader.phase = NpcTradePhase::GoToReturnGate;
                        }
                        TraderStepOutcome::Stay
                    }
                    NpcTradePhase::GoToReturnGate => {
                        if let Some(gate_spec) = gate_specs(sector_id)
                            .iter()
                            .find(|g| g.target_sector == trader.home_sector)
                            && step_trader_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                gate_spec.position,
                                GATE_TRIGGER_RADIUS,
                                trader.speed,
                                dt,
                                bounds,
                            )
                        {
                            TraderStepOutcome::Jump {
                                target_sector: trader.home_sector,
                                next_phase: NpcTradePhase::GoToBuyStation,
                            }
                        } else {
                            TraderStepOutcome::Stay
                        }
                    }
                    _ => TraderStepOutcome::Stay,
                };
                npc.trader = Some(trader);
                if let TraderStepOutcome::Jump {
                    target_sector,
                    next_phase,
                } = outcome
                {
                    if let Some(t) = &mut npc.trader {
                        t.phase = next_phase;
                    }
                    let arrival = arrival_position_for_sector(target_sector, sector_id);
                    npc.position = arrival;
                    npc.velocity = Vec3::ZERO;
                    npc.heading = heading_along(-arrival);
                    trade_events.push(SimulationEvent::NpcSectorTransition {
                        from: sector_id,
                        to: target_sector,
                    });
                    departed.push(place);
                    if target_sector == active_id {
                        arriving_to_active.push(npc);
                    } else {
                        cross_inactive_jumps.push((sector_id, target_sector, npc));
                    }
                    continue;
                }
            } else if npc.miner.is_some()
                && let Some(rate) = crate::gas_scoop_rate(npc.state.class.id)
            {
                crate::gas::step_stored_collector(world, sector_id, &mut npc, rate, dt);
            } else if let Some(mut miner) = npc.miner {
                let outcome = match miner.phase {
                    MiningPhase::GoToAsteroid if sector_id == miner.home_sector => {
                        if let Some(ast) =
                            stored.asteroids.iter().find(|a| a.id == miner.asteroid_id)
                        {
                            if ast.ore_remaining <= 0.0 {
                                if npc.cargo_aboard().quantity(&ORE_CARGO) > 0.0 {
                                    miner.phase = miner.unload_phase();
                                }
                            } else {
                                let standoff = mining_standoff_position(
                                    npc.position,
                                    ast.position,
                                    miner.standoff_distance,
                                );
                                if step_miner_kinematics(
                                    &[],
                                    &mut npc.position,
                                    &mut npc.velocity,
                                    &mut npc.heading,
                                    standoff,
                                    miner.arrival_radius,
                                    miner.speed,
                                    dt,
                                    bounds,
                                ) {
                                    npc.heading = heading_along(ast.position - npc.position);
                                    miner.phase = MiningPhase::Mining;
                                }
                            }
                        }
                        MinerStepOutcome::Stay
                    }
                    MiningPhase::Mining if sector_id == miner.home_sector => {
                        npc.velocity = Vec3::ZERO;
                        if let Some(ast) = stored
                            .asteroids
                            .iter_mut()
                            .find(|a| a.id == miner.asteroid_id)
                        {
                            npc.heading = heading_along(ast.position - npc.position);
                            let mut aboard = npc.cargo_aboard();
                            let wanted = miner
                                .deliver
                                .map(|kind| ore_wanted(world, sector_id, kind) as f32);
                            let enough = |held: f32| wanted.is_some_and(|wanted| held >= wanted);
                            if !enough(aboard.quantity(&ORE_CARGO)) {
                                let (_, added) = step_mining_extraction(
                                    &mut miner,
                                    npc.state.class,
                                    &mut npc.modules,
                                    &mut aboard,
                                    &[],
                                    npc.position,
                                    npc.heading,
                                    ast.position,
                                    ast.radius,
                                    &mut ast.ore_remaining,
                                    dt,
                                );
                                npc.stow_cargo(&aboard);
                                if added > 0.0 {
                                    trade_events.push(SimulationEvent::OreMined {
                                        miner: Entity::PLACEHOLDER,
                                        asteroid_id: miner.asteroid_id,
                                        sector: sector_id,
                                        quantity: added,
                                    });
                                }
                            }
                            let held = aboard.quantity(&ORE_CARGO);
                            if miner_cargo_almost_full(&aboard, miner.full_threshold)
                                || (held > 0.0 && (ast.ore_remaining <= 0.0 || enough(held)))
                            {
                                miner.phase = miner.unload_phase();
                            }
                        }
                        MinerStepOutcome::Stay
                    }
                    MiningPhase::GoToOutboundGate => {
                        if let Some(gate_spec) = gate_specs(sector_id)
                            .iter()
                            .find(|g| g.target_sector == miner.sell_sector)
                            && step_miner_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                gate_spec.position,
                                GATE_TRIGGER_RADIUS,
                                miner.speed,
                                dt,
                                bounds,
                            )
                        {
                            MinerStepOutcome::Jump {
                                target_sector: miner.sell_sector,
                                next_phase: MiningPhase::GoToSellStation,
                            }
                        } else {
                            MinerStepOutcome::Stay
                        }
                    }
                    MiningPhase::GoToSellStation
                        if miner.deliver.is_some() && sector_id == miner.home_sector =>
                    {
                        let mut aboard = npc.cargo_aboard();
                        let speed = miner.speed;
                        step_delivery(
                            world,
                            sector_id,
                            &[],
                            &mut miner,
                            &mut npc.position,
                            &mut npc.velocity,
                            &mut npc.heading,
                            &mut aboard,
                            speed,
                            dt,
                            bounds,
                        );
                        npc.stow_cargo(&aboard);
                        MinerStepOutcome::Stay
                    }
                    MiningPhase::GoToSellStation if sector_id == miner.sell_sector => {
                        if let Some(station) = stored.stations.first_mut()
                            && step_miner_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                prototype_control_point(station.position),
                                miner.arrival_radius,
                                miner.speed,
                                dt,
                                bounds,
                            )
                        {
                            let mut aboard = npc.cargo_aboard();
                            let held = aboard.quantity(&ORE_CARGO);
                            let moved = transfer_available_cargo(
                                &mut aboard,
                                &mut station.inventory.cargo,
                                &ORE_CARGO,
                                held,
                            );
                            npc.stow_cargo(&aboard);
                            if moved > 0.0 {
                                trade_events.push(SimulationEvent::NpcTrade {
                                    npc: Entity::PLACEHOLDER,
                                    station: Entity::PLACEHOLDER,
                                    sector: sector_id,
                                    cargo_id: ORE_CARGO.id,
                                    quantity: moved,
                                    bought: false,
                                });
                            }
                            miner.phase = MiningPhase::GoToReturnGate;
                        }
                        MinerStepOutcome::Stay
                    }
                    MiningPhase::GoToReturnGate => {
                        if let Some(gate_spec) = gate_specs(sector_id)
                            .iter()
                            .find(|g| g.target_sector == miner.home_sector)
                            && step_miner_kinematics(
                                &[],
                                &mut npc.position,
                                &mut npc.velocity,
                                &mut npc.heading,
                                gate_spec.position,
                                GATE_TRIGGER_RADIUS,
                                miner.speed,
                                dt,
                                bounds,
                            )
                        {
                            MinerStepOutcome::Jump {
                                target_sector: miner.home_sector,
                                next_phase: MiningPhase::GoToAsteroid,
                            }
                        } else {
                            MinerStepOutcome::Stay
                        }
                    }
                    _ => MinerStepOutcome::Stay,
                };
                npc.miner = Some(miner);
                if let MinerStepOutcome::Jump {
                    target_sector,
                    next_phase,
                } = outcome
                {
                    if let Some(m) = &mut npc.miner {
                        m.phase = next_phase;
                    }
                    let arrival = arrival_position_for_sector(target_sector, sector_id);
                    npc.position = arrival;
                    npc.velocity = Vec3::ZERO;
                    npc.heading = heading_along(-arrival);
                    trade_events.push(SimulationEvent::NpcSectorTransition {
                        from: sector_id,
                        to: target_sector,
                    });
                    departed.push(place);
                    if target_sector == active_id {
                        arriving_to_active.push(npc);
                    } else {
                        cross_inactive_jumps.push((sector_id, target_sector, npc));
                    }
                    continue;
                }
                let radius = ship_collision_radius(npc.state.class);
                for ast in &stored.asteroids {
                    if let Some((next_pos, next_vel)) = push_out_of_asteroid(
                        npc.position,
                        npc.velocity,
                        radius,
                        ast.position,
                        ast.radius,
                    ) {
                        let (clamped_pos, clamped_vel) = clamp_motion(next_pos, next_vel, bounds);
                        npc.position = clamped_pos;
                        npc.velocity = clamped_vel;
                    }
                }
            } else if let Some(mut nav) = npc.random_nav {
                if let Some(target_sector) = nav.pending_jump_target {
                    if let Some(gate_spec) = gate_specs(sector_id)
                        .iter()
                        .find(|g| g.target_sector == target_sector)
                        && step_trader_kinematics(
                            &[],
                            &mut npc.position,
                            &mut npc.velocity,
                            &mut npc.heading,
                            gate_spec.position,
                            GATE_TRIGGER_RADIUS,
                            config.npc_speed,
                            dt,
                            bounds,
                        )
                    {
                        let arrival = arrival_position_for_sector(target_sector, sector_id);
                        nav.pending_jump_target = None;
                        nav.hops_until_jump = 1 + ((nav.next_u64() & 1) as u8);
                        let there = if target_sector == active_id {
                            resident_bounds
                        } else {
                            crate::installation::sector_bounds_of(world, target_sector)
                        };
                        let next_wp = nav.next_point(there);
                        npc.npc.waypoints[npc.npc.target_index] = next_wp;
                        npc.position = arrival;
                        npc.velocity = Vec3::ZERO;
                        npc.heading = heading_along(-arrival);
                        npc.random_nav = Some(nav);
                        trade_events.push(SimulationEvent::NpcSectorTransition {
                            from: sector_id,
                            to: target_sector,
                        });
                        departed.push(place);
                        if target_sector == active_id {
                            arriving_to_active.push(npc);
                        } else {
                            cross_inactive_jumps.push((sector_id, target_sector, npc));
                        }
                        continue;
                    }
                } else {
                    let target = npc.npc.waypoints[npc.npc.target_index];
                    if step_trader_kinematics(
                        &[],
                        &mut npc.position,
                        &mut npc.velocity,
                        &mut npc.heading,
                        target,
                        npc.npc.arrival_radius,
                        config.npc_speed,
                        dt,
                        bounds,
                    ) {
                        if nav.roam_sectors {
                            if nav.hops_until_jump == 0 {
                                nav.pending_jump_target = nav.pick_gate_target(sector_id);
                            } else {
                                nav.hops_until_jump -= 1;
                            }
                        }
                        npc.npc.waypoints[npc.npc.target_index] = nav.next_point(bounds);
                    }
                }
                npc.random_nav = Some(nav);
            } else {
                // Regular patrol NPC continues moving off-screen.
                let next_pos = npc.position + npc.velocity * dt * config.inactive_motion_scale;
                let (clamped_pos, clamped_vel) = clamp_motion(next_pos, npc.velocity, bounds);
                npc.position = clamped_pos;
                npc.velocity = clamped_vel;
                if clamped_vel.length_squared() > 0.0 {
                    npc.heading = heading_along(clamped_vel);
                }
            }
            remaining_npcs.push(npc);
        }
        stored.npcs = remaining_npcs;
        crate::ordnance::forget_stored_npcs(world, sector_id, &departed);

        world
            .resource_mut::<SectorStore>()
            .sectors
            .insert(sector_id, stored);
    }
    world.resource_mut::<OffscreenWorld>().0 = Some(scratch);

    for (_, target_sector, npc) in cross_inactive_jumps {
        deposit_npc(world, target_sector, game_stock, npc);
    }

    for npc in arriving_to_active {
        let entity = spawn_stored_npc(world, npc);
        world.resource_mut::<TestSector>().npcs.push(entity);
    }

    if !trade_events.is_empty() {
        world
            .resource_mut::<SimulationEvents>()
            .items
            .extend(trade_events);
    }
}

/// The small finite starting stock of game stations (see `spawn_game_sector`).
pub fn apply_game_stock(world: &mut World, station: Entity) {
    let mut inventory = world
        .get::<StationInventory>(station)
        .cloned()
        .expect("game station inventory missing");
    inventory
        .cargo
        .add(&ORE_CARGO, 20.0)
        .expect("initial ore fits finite station capacity");
    inventory
        .cargo
        .add(&crate::FOOD_CARGO, 8.0)
        .expect("initial food fits finite station capacity");
    inventory
        .cargo
        .add(&crate::ALLOY_CARGO, 4.0)
        .expect("initial alloy fits finite station capacity");
    world.entity_mut(station).insert(inventory);
}

/// Where the prototype stations and the gates of a sector stand; no station is
/// built there.
pub(crate) fn fixed_places(id: u32) -> Vec<Vec3> {
    station_specs(id)
        .iter()
        .map(|spec| spec.position)
        .chain(gate_specs(id).iter().map(|spec| spec.position))
        .collect()
}

fn station_specs(id: u32) -> &'static [StationSpec] {
    match id {
        HOME_SECTOR => &HOME_STATIONS,
        BLUE_SECTOR => &BLUE_STATIONS,
        AMBER_SECTOR => &AMBER_STATIONS,
        _ => &[],
    }
}

fn npc_specs(id: u32) -> &'static [NpcSpec] {
    match id {
        HOME_SECTOR => &HOME_NPCS,
        AMBER_SECTOR => &AMBER_NPCS,
        _ => &[],
    }
}

/// Connected sector IDs reachable via jumpgates from sector `id`.
pub fn gate_target_sectors(id: u32) -> Vec<u32> {
    gate_specs(id).iter().map(|g| g.target_sector).collect()
}

/// Connected sector IDs eligible for autonomous NPC navigation.  Excludes
/// [`SHOWROOM_SECTOR`] so no NPC trader, miner, or roamer ever jumps there.
pub fn npc_gate_target_sectors(id: u32) -> Vec<u32> {
    gate_specs(id)
        .iter()
        .map(|g| g.target_sector)
        .filter(|&target| target != SHOWROOM_SECTOR)
        .collect()
}

fn step_roamers_for_jump(
    world: &mut World,
    sector: &TestSector,
    speed: f32,
    bounds: Vec3,
    dt: f32,
    outbound_jumps: &mut Vec<(Entity, u32, StoredNpc)>,
) {
    let roamers = sector
        .npcs
        .iter()
        .copied()
        .filter_map(|npc| {
            if world.get::<EscapePodEjected>(npc).is_some()
                || crate::commands_fleet::under_orders(world, npc)
            {
                return None;
            }
            let nav = world.get::<crate::NpcRandomNav>(npc).copied()?;
            let target_sector = nav.pending_jump_target?;
            Some((npc, nav, target_sector))
        })
        .collect::<Vec<_>>();

    let stations = stations_in(world, sector.id);
    for (npc, mut nav, target_sector) in roamers {
        let Some(gate_spec) = gate_specs(sector.id)
            .iter()
            .find(|g| g.target_sector == target_sector)
        else {
            continue;
        };
        let mut pos = crate::position(world, npc);
        let mut vel = crate::velocity(world, npc);
        let mut heading = *world.get::<Heading>(npc).expect("heading missing");
        if crate::effects::drift_without_drive(world, npc, dt, bounds) {
            continue;
        }
        let speed = speed * crate::effects::speed_factor(world, npc);
        let reached = step_trader_kinematics(
            &stations,
            &mut pos,
            &mut vel,
            &mut heading,
            gate_spec.position,
            GATE_TRIGGER_RADIUS,
            speed,
            dt,
            bounds,
        );
        crate::set_motion(world, npc, pos, vel);
        if let Some(mut h) = world.get_mut::<Heading>(npc) {
            *h = heading;
        }
        if reached
            && target_sector != sector.id
            && let Some(mut packed) = pack_npc(world, npc)
        {
            let arrival = arrival_position_for_sector(target_sector, sector.id);
            nav.pending_jump_target = None;
            nav.hops_until_jump = 1 + ((nav.next_u64() & 1) as u8);
            let there = crate::installation::sector_bounds_of(world, target_sector);
            packed.npc.waypoints[packed.npc.target_index] = nav.next_point(there);
            packed.random_nav = Some(nav);
            packed.position = arrival;
            packed.velocity = Vec3::ZERO;
            packed.heading = heading_along(-arrival);
            outbound_jumps.push((npc, target_sector, packed));
        }
    }
}

fn gate_specs(id: u32) -> &'static [GateSpec] {
    match id {
        HOME_SECTOR => &HOME_GATES,
        BLUE_SECTOR => &BLUE_GATES,
        AMBER_SECTOR => &AMBER_GATES,
        SHOWROOM_SECTOR => &SHOWROOM_GATES,
        _ => &[],
    }
}

fn spawn_sector_npc(world: &mut World, spec: &NpcSpec) -> Entity {
    let entity = world
        .spawn((
            Position(spec.position),
            Velocity(spec.velocity),
            Heading::new(
                (-spec.velocity.x).atan2(-spec.velocity.z),
                spec.velocity
                    .y
                    .atan2(spec.velocity.x.hypot(spec.velocity.z)),
            ),
            NpcShip {
                waypoints: spec.waypoints,
                target_index: spec.target_index,
                arrival_radius: spec.arrival_radius,
            },
            if spec.active {
                Activity::Active
            } else {
                Activity::Inactive
            },
        ))
        .id();
    initialize_ship_runtime(world, entity, &STANDARD_SHIP_CLASS);
    register_npc_entity(world, entity);
    entity
}

/// The gate in `sector` that leads to `target`.
pub(crate) fn gate_position(sector: u32, target: u32) -> Option<Vec3> {
    gate_specs(sector)
        .iter()
        .find(|gate| gate.target_sector == target)
        .map(|gate| gate.position)
}

/// Where the prototype stations of a sector stand.
pub(crate) fn station_positions(sector: u32) -> Vec<Vec3> {
    station_specs(sector)
        .iter()
        .map(|spec| spec.position)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reused scratch world must give what a new world per station gave.
    #[test]
    fn a_reused_world_advances_stations_like_a_new_one() {
        let start: Vec<StoredStation> = [HOME_SECTOR, BLUE_SECTOR, AMBER_SECTOR]
            .into_iter()
            .flat_map(|id| create_fresh_stored_sector(id, true).stations)
            .collect();
        let (mut reused, mut fresh) = (start.clone(), start);
        let mut scratch = World::new();
        for _ in 0..600 {
            for station in &mut reused {
                advance_stored_station(&mut scratch, station, 1.0 / 60.0);
            }
            for station in &mut fresh {
                advance_stored_station(&mut World::new(), station, 1.0 / 60.0);
            }
        }
        assert_eq!(reused, fresh);
        assert!(scratch.resource::<SectorRegistry>().stations.is_empty());
    }
}
