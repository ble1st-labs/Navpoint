pub mod accuracy;
mod beams;
pub mod build_costs;
pub mod cargo;
pub mod collision;
mod combat_orders;
pub mod commands;
pub mod commands_fleet;
pub mod construction;
mod container_rig_data;
pub mod containers;
pub mod coupling;
pub mod definitions;
pub mod docking;
pub mod economy;
pub mod effects;
pub mod energy;
pub mod equipment;
pub mod escape_pods;
pub mod fire_control;
pub mod fleet;
pub mod flight;
pub mod freight;
pub mod gas;
pub mod goods;
pub mod hardpoints;
pub mod haul_plan;
pub mod haulers;
pub mod industry;
pub mod installation;
pub mod mining;
pub mod modules;
pub mod moorings;
pub mod muzzle_contract_v0;
pub mod muzzle_ray_v0;
pub mod orders;
pub mod ordnance;
pub mod player_orders;
mod pod_beam;
pub mod projectiles;
pub mod reactor;
pub mod salvage;
pub mod sectors;
pub mod shields;
mod ship_model_data;
pub mod ship_stats;
pub mod showroom;
mod showroom_data;
pub mod state;
mod station_data;
pub mod station_layout;
pub mod station_modules;
pub mod station_recipes;
pub mod station_turrets;
pub mod terminal;
pub mod tractor;
mod traffic_control;
/// Static direction-coverage metrics for headless verification, not runtime firing.
pub mod turret_coverage;
pub mod turrets;
pub mod weapon_catalog;
pub mod weapon_geometry;
pub mod weapons;
pub mod yard;

pub use accuracy::*;
pub use beams::{BEAM_PULSE_TICKS, SustainedBeam, SustainedBeams};
pub use build_costs::*;
pub use cargo::*;
pub use collision::hull_spheres;
pub use combat_orders::{
    DETECTION_RANGE, ENGAGE_LEASH, ESCORT_LEASH, GUARD_LEASH, PATROL_LEASH, REFUGE_RADIUS,
    RETREAT_HULL, STANDOFF_FACTOR, STANDOFF_LIMITS,
};
pub use commands::*;
pub use commands_fleet::*;
pub use construction::*;
pub use containers::*;
pub use coupling::{
    BowPort, Bridge, COUPLING_BRIDGE_SECONDS, COUPLING_GAP, COUPLING_HATCH, COUPLING_MAX_SPEED,
    COUPLING_RANGE, COUPLING_STANDOFF, COUPLING_TIMEOUT, Coupling, CouplingError, CouplingPhase,
    CouplingPort, PortFrame, airlocks, bow_port, coupled_pose, coupling_box, coupling_bridge,
    coupling_candidate, coupling_half_beam, port_frame, release_coupling, request_coupling,
};
pub use definitions::*;
pub use docking::{
    BAY_Z, Berth, DockKind, DockPhase, DockSite, Docks, GUIDE_CAPTURE_RANGE, GUIDE_REQUEST_RANGE,
    MAX_DOORS, spawn_dock,
};
pub use economy::*;
pub use effects::*;
pub use energy::*;
pub use equipment::*;
pub use escape_pods::*;
pub use fire_control::*;
pub use fleet::{Capsule, ShipModel, Socket, SocketKind, model_of};
pub use flight::*;
pub use freight::*;
pub use gas::*;
pub use goods::*;
pub use hardpoints::*;
pub use haul_plan::*;
pub use haulers::*;
pub use industry::*;
pub use installation::*;
pub use mining::*;
pub use modules::*;
pub use moorings::{Moored, ShipChangeError, boardable, sync_moorings};
pub use orders::*;
pub use ordnance::*;
pub use player_orders::*;
pub use pod_beam::{POD_BEAM_RANGE, POD_DOOR, POD_MOUTH, POD_MOUTH_SIZE, POD_SLOTS};
pub use projectiles::*;
pub use reactor::*;
pub use salvage::{SalvagePod, SalvageRequestQueue, queue_salvage_toggle, spawn_salvage_pod};
pub use sectors::*;
pub use shields::*;
pub use ship_stats::*;
pub use showroom::*;
pub use state::*;
pub use station_layout::*;
pub use station_modules::*;
pub use station_recipes::*;
pub use station_turrets::*;
pub use terminal::*;
pub use tractor::*;
pub use traffic_control::{HOLDING_SLOTS, StationRef, control_point, holding_points, station_ref};
pub use turrets::*;
pub use weapon_catalog::*;
pub use weapon_geometry::*;
pub use weapons::*;
pub use yard::{TOW_LEGS, TOW_SPEED, berth_takes, ship_bounds};

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::{EulerRot, Quat, Vec3};

pub const FIXED_DELTA_SECONDS: f32 = 1.0 / 60.0;
/// Hull radius of the Standard NPCs.
pub(crate) const NPC_HULL_RADIUS: f32 = 8.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Position(pub Vec3);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Velocity(pub Vec3);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Heading {
    pub yaw: f32,
    pub pitch: f32,
    /// Bank around the nose axis; positive lifts the starboard side.
    pub roll: f32,
}

impl Heading {
    pub const fn new(yaw: f32, pitch: f32) -> Self {
        Self {
            yaw,
            pitch,
            roll: 0.0,
        }
    }

    pub fn rotation(self) -> Quat {
        Quat::from_rotation_y(self.yaw)
            * Quat::from_rotation_x(self.pitch)
            * Quat::from_rotation_z(self.roll)
    }

    /// Turn around the ship's own axes by the given angles (radians).
    pub fn rotate(&mut self, turn: f32, pitch: f32, roll: f32) {
        use core::f32::consts::{PI, TAU};
        // Pure nose up/down, and pure turning while level, stay plain angle sums.
        if roll == 0.0 && self.roll == 0.0 && (turn == 0.0 || (pitch == 0.0 && self.pitch == 0.0)) {
            self.yaw = (self.yaw + turn).rem_euclid(TAU);
            if pitch != 0.0 {
                self.pitch = (self.pitch + pitch + PI).rem_euclid(TAU) - PI;
            }
            return;
        }
        let rotation = (self.rotation()
            * Quat::from_rotation_y(turn)
            * Quat::from_rotation_x(pitch)
            * Quat::from_rotation_z(roll))
        .normalize();
        let (yaw, pitch, roll) = rotation.to_euler(EulerRot::YXZ);
        *self = Self {
            yaw: yaw.rem_euclid(TAU),
            pitch,
            roll,
        };
    }

    pub fn forward(self) -> Vec3 {
        let cos_pitch = self.pitch.cos();
        Vec3::new(
            -self.yaw.sin() * cos_pitch,
            self.pitch.sin(),
            -self.yaw.cos() * cos_pitch,
        )
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Active,
    Inactive,
}

#[derive(Component, Debug)]
pub struct PlayerShip;

#[derive(Component, Debug, Clone, Copy)]
pub struct Station {
    pub docking_radius: f32,
    pub id: usize,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcShip {
    pub waypoints: [Vec3; 2],
    pub target_index: usize,
    pub arrival_radius: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockedTo {
    pub station: Entity,
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct SectorBounds {
    pub half_extents: Vec3,
}

impl Default for SectorBounds {
    fn default() -> Self {
        Self {
            half_extents: Vec3::new(600.0, 250.0, 600.0),
        }
    }
}

/// M1 configuration remains source-compatible.  The player_* fields are the
/// legacy Standard-class adapter; their defaults are exactly
/// `FlightDefinition::STANDARD`.
#[derive(Resource, Debug, Clone, Copy)]
pub struct SimulationConfig {
    pub fixed_delta_seconds: f32,
    pub activation_radius: f32,
    pub player_acceleration: f32,
    pub player_max_speed: f32,
    pub player_brake_deceleration: f32,
    pub player_brake_input_deceleration: f32,
    pub player_turn_speed: f32,
    pub player_pitch_speed: f32,
    pub player_max_pitch: f32,
    pub npc_speed: f32,
    pub inactive_motion_scale: f32,
    pub undock_offset: f32,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            fixed_delta_seconds: FIXED_DELTA_SECONDS,
            activation_radius: 240.0,
            player_acceleration: 480.0,
            player_max_speed: 320.0,
            player_brake_deceleration: 160.0,
            player_brake_input_deceleration: 480.0,
            player_turn_speed: 2.5,
            player_pitch_speed: 1.8,
            player_max_pitch: 1.2,
            npc_speed: 84.0,
            inactive_motion_scale: 0.2,
            undock_offset: 46.0,
        }
    }
}

/// Legacy M1 control input resource.  It applies ONLY to
/// `TestSector::player` (bit-for-bit M1 behavior).  Dynamic ships use the
/// per-ship [`ShipControlInput`] component instead.
///
/// Note: Bevy 0.20 enforces resource uniqueness (`Resource: Component` and an
/// `IsResource` hook removes the value when it is inserted on a second
/// entity), so this type cannot double as a per-ship component; the separate
/// [`ShipControlInput`] component carries the same fields for dynamic ships.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ControlInput {
    pub throttle: f32,
    pub turn: f32,
    pub pitch: f32,
    /// Positive rolls to port.
    pub roll: f32,
    pub dock_requested: bool,
}

/// Per-ship control input component for dynamic ships (every registered ship
/// except `TestSector::player`, which keeps using the legacy [`ControlInput`]
/// resource).  Initialized to no input by the supplied spawn helpers
/// (`spawn_ship_with_class`/`spawn_standard_ship`); a registered ship without
/// the component defaults to no input.  `dock_requested` is a one-shot flag
/// reset independently per ship at the end of every step.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct ShipControlInput(pub ControlInput);

impl core::ops::Deref for ShipControlInput {
    type Target = ControlInput;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl core::ops::DerefMut for ShipControlInput {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<ControlInput> for ShipControlInput {
    fn from(input: ControlInput) -> Self {
        Self(input)
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub enum SimulationEvent {
    Docked {
        station: Entity,
    },
    Undocked {
        station: Entity,
    },
    EscapePodEjected {
        ship: Entity,
    },
    /// The player left `from`, which stays moored, and flies `to`.
    ShipChanged {
        from: Entity,
        to: Entity,
    },
    /// The airlocks of `ship` and `partner` are mated.
    Coupled {
        ship: Entity,
        partner: Entity,
    },
    /// The coupling of the two ended, mated or not.
    Uncoupled {
        ship: Entity,
        partner: Entity,
    },
    EscapePodEjectionFailed {
        ship: Entity,
        error: EscapePodError,
    },
    /// The resident sector changed from `from` to `to` through a jumpgate.
    SectorTransition {
        from: u32,
        to: u32,
    },
    /// A bay was refused or given up: `ship` still carries or fetches freight
    /// containers, which do not fit through.
    DockingRefusedContainers {
        ship: Entity,
    },
    /// The goods of an order the player carried are booked at its receiver.
    OrderDelivered {
        order: u32,
        good: &'static str,
        units: u32,
    },
    /// An NPC trader bought (`bought == true`) or sold (`bought == false`)
    /// cargo at a station in `sector`.
    NpcTrade {
        npc: Entity,
        station: Entity,
        sector: u32,
        cargo_id: &'static str,
        quantity: f32,
        bought: bool,
    },
    /// An NPC trader jumped from `from` to `to` through a jumpgate.
    NpcSectorTransition {
        from: u32,
        to: u32,
    },
    /// A ship is built in the deck bay the pilot asked for.
    DockingRefusedConstruction {
        ship: Entity,
    },
    /// A builder finished `product` in its dock `slot`.  A station then stands
    /// on its own, a ship stays in the dock.
    ConstructionFinished {
        builder: DockKind,
        sector: u32,
        slot: u8,
        product: BuildProduct,
    },
    /// An NPC miner extracted whole Ore units from an asteroid.
    OreMined {
        miner: Entity,
        asteroid_id: usize,
        sector: u32,
        quantity: f32,
    },
}

#[derive(Resource, Debug, Default)]
pub struct SimulationEvents {
    pub items: Vec<SimulationEvent>,
}

/// Handle of the one resident sector.  Exactly one sector is loaded at a
/// time; `id` names it, `player` is the persistent player entity that
/// survives sector transitions, and stations/npcs/gates are the content of the
/// resident sector only.  Clone instead of copying.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct TestSector {
    pub id: u32,
    pub player: Entity,
    pub stations: Vec<Entity>,
    pub npcs: Vec<Entity>,
    pub gates: Vec<Entity>,
}

/// Explicit dynamic membership used by every simulation phase.  The fixed
/// `TestSector` remains the legacy/default content handle; helper-spawned
/// entities are added here instead of being discovered by only some queries.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct SectorRegistry {
    pub ships: Vec<Entity>,
    pub stations: Vec<Entity>,
    pub npcs: Vec<Entity>,
}

impl SectorRegistry {
    fn push_unique(entities: &mut Vec<Entity>, entity: Entity) {
        if !entities.contains(&entity) {
            entities.push(entity);
        }
    }

    pub fn register_ship(&mut self, entity: Entity) {
        Self::push_unique(&mut self.ships, entity);
    }

    pub fn register_station(&mut self, entity: Entity) {
        Self::push_unique(&mut self.stations, entity);
    }

    pub fn register_npc(&mut self, entity: Entity) {
        Self::push_unique(&mut self.npcs, entity);
    }
}

pub fn register_ship_entity(world: &mut World, entity: Entity) {
    world.init_resource::<SectorRegistry>();
    world.resource_mut::<SectorRegistry>().register_ship(entity);
}

pub fn register_station_entity(world: &mut World, entity: Entity) {
    world.init_resource::<SectorRegistry>();
    world
        .resource_mut::<SectorRegistry>()
        .register_station(entity);
}

pub fn register_npc_entity(world: &mut World, entity: Entity) {
    world.init_resource::<SectorRegistry>();
    world.resource_mut::<SectorRegistry>().register_npc(entity);
}

pub fn spawn_test_sector(world: &mut World) {
    // Preserve helpers registered before the first sector, but make an actual
    // sector respawn start with fresh membership rather than processing stale
    // entities from the previous sector.
    if world.get_resource::<TestSector>().is_some() {
        world.insert_resource(SectorRegistry::default());
    } else {
        world.init_resource::<SectorRegistry>();
    }
    world.insert_resource(SectorBounds::default());
    world.insert_resource(SimulationConfig::default());
    world.init_resource::<ControlInput>();
    world.init_resource::<SimulationEvents>();
    world.init_resource::<EscapePodRequestQueue>();
    world.init_resource::<TractorHolds>();
    world.init_resource::<CombatEvents>();
    world.init_resource::<CommandQueue>();
    world.init_resource::<CommandResults>();
    world.insert_resource(GameStockMode(false));
    world.insert_resource(SectorStore::default());
    world.insert_resource(Construction::default());
    world.remove_resource::<GasClouds>();
    world.remove_resource::<GasRequestQueue>();
    reset_ordnance(world);
    world.init_resource::<sectors::OffscreenWorld>();

    let player = world
        .spawn((
            Position(Vec3::new(-180.0, 0.0, 140.0)),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            PlayerShip,
            Activity::Active,
        ))
        .id();
    initialize_ship_runtime(world, player, &STANDARD_SHIP_CLASS);
    register_ship_entity(world, player);
    world.insert_resource(TestSector {
        id: HOME_SECTOR,
        player,
        stations: Vec::new(),
        npcs: Vec::new(),
        gates: Vec::new(),
    });
    load_sector(world, HOME_SECTOR);
}

/// Content entry point for the real game.  The test sector remains completely
/// inert/empty; only this explicit game setup seeds a small finite stock so the
/// UI can load cargo and run the default Ore -> Alloy recipe.
pub fn spawn_game_sector(world: &mut World) {
    spawn_test_sector(world);
    world.insert_resource(GameStockMode(true));
    let sector = world.resource::<TestSector>().clone();
    // The playable sector uses the Scout as its main ship.  The shared test
    // fixture and both NPC classes remain Standard for regression compatibility.
    initialize_ship_runtime(world, sector.player, &SCOUT_SHIP_CLASS);
    for station in &sector.stations {
        apply_game_stock(world, *station);
    }
    if let Some(&trader_npc) = sector.npcs.first() {
        attach_default_trader(world, trader_npc);
    }
    spawn_asteroid(
        world,
        0,
        HOME_ASTEROID_POSITION,
        DEFAULT_ASTEROID_RADIUS,
        DEFAULT_ASTEROID_ORE,
    );
    let miner = spawn_mining_ship(world, HOME_MINER_POSITION, 0);
    world.resource_mut::<TestSector>().npcs.push(miner);
    world.insert_resource(GasClouds::game());
    // Two free containers within tractor range of the start.
    let start = world
        .get::<Position>(sector.player)
        .map_or(Vec3::ZERO, |position| position.0);
    for (size, offset, class, quantity) in [
        (
            FreightSize::Small,
            Vec3::new(-55.0, -12.0, -30.0),
            &FOOD_CARGO,
            30.0,
        ),
        (
            FreightSize::Large,
            Vec3::new(55.0, -14.0, -50.0),
            &ORE_CARGO,
            40.0,
        ),
    ] {
        let load = CargoStack::new(class, quantity);
        let spawned = spawn_freight_container(world, size, start + offset, Some(load));
        debug_assert!(spawned.is_some(), "the start load fits its container");
    }
}

/// Deterministic per-ship PRNG state for NPCs that continuously navigate to
/// random 3D points inside the active [`SectorBounds`].  When `roam_sectors`
/// is set, the ship periodically flies to a jumpgate, transitions into a
/// connected sector (`HOME`/`BLUE`/`AMBER`), keeps wandering there, and
/// returns later.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct NpcRandomNav {
    pub rng_state: u64,
    pub roam_sectors: bool,
    pub hops_until_jump: u8,
    pub pending_jump_target: Option<u32>,
}

impl NpcRandomNav {
    pub const fn new(seed: u64, roam_sectors: bool) -> Self {
        Self {
            rng_state: seed,
            roam_sectors,
            hops_until_jump: if roam_sectors { 1 } else { 0 },
            pending_jump_target: None,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        // SplitMix64: fast, deterministic, zero external dependencies.
        self.rng_state = self.rng_state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1_u64 << 24) as f32)
    }

    pub fn next_point(&mut self, bounds: Vec3) -> Vec3 {
        let margin = Vec3::new(
            (bounds.x * 0.85).max(1.0),
            (bounds.y * 0.80).max(1.0),
            (bounds.z * 0.85).max(1.0),
        );
        Vec3::new(
            (self.next_unit() * 2.0 - 1.0) * margin.x,
            (self.next_unit() * 2.0 - 1.0) * margin.y,
            (self.next_unit() * 2.0 - 1.0) * margin.z,
        )
    }

    pub fn pick_gate_target(&mut self, current_sector: u32) -> Option<u32> {
        let targets = npc_gate_target_sectors(current_sector);
        if targets.is_empty() {
            return None;
        }
        let idx = (self.next_u64() as usize) % targets.len();
        Some(targets[idx])
    }
}

/// Spawn one stationary target NPC ship of `class` at `position` (zero
/// velocity, degenerate `[position, position]` waypoints) for shield/combat
/// testing.
pub fn spawn_stationary_target_npc(
    world: &mut World,
    class: &'static ShipClassDefinition,
    position: Vec3,
) -> Entity {
    let entity = world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            NpcShip {
                waypoints: [position, position],
                target_index: 0,
                arrival_radius: 18.0,
            },
            Activity::Active,
        ))
        .id();
    initialize_ship_runtime(world, entity, class);
    register_npc_entity(world, entity);
    world.resource_mut::<TestSector>().npcs.push(entity);
    entity
}

/// Spawn `count` autonomous test NPC ships that continuously fly toward
/// deterministic random 3D waypoints inside [`SectorBounds`].
pub fn spawn_random_nav_npcs(world: &mut World, count: usize, seed: u64) -> Vec<Entity> {
    spawn_roaming_random_nav_npcs(world, count, 0, seed)
}

/// Spawn `count` deterministic random-navigation NPC ships in the resident
/// sector, marking the first `roamer_count` ships to travel across jumpgates
/// into connected sectors (`HOME`, `BLUE`, `AMBER`) and return.
pub fn spawn_roaming_random_nav_npcs(
    world: &mut World,
    count: usize,
    roamer_count: usize,
    seed: u64,
) -> Vec<Entity> {
    let bounds = world
        .get_resource::<SectorBounds>()
        .copied()
        .unwrap_or_default()
        .half_extents;
    let speed = world
        .get_resource::<SimulationConfig>()
        .copied()
        .unwrap_or_default()
        .npc_speed;
    let mut spawned = Vec::with_capacity(count);
    for index in 0..count {
        let roam = index < roamer_count;
        let mut nav = NpcRandomNav::new(
            seed ^ (index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
            roam,
        );
        if roam {
            // Stagger departure across 1..=2 waypoints so roamers trickle
            // through gates naturally instead of leaving in one clump.
            nav.hops_until_jump = 1 + ((nav.next_u64() & 1) as u8);
        }
        let start = nav.next_point(bounds);
        let target = nav.next_point(bounds);
        let dir = (target - start).normalize_or_zero();
        let initial_vel = dir * speed;
        let heading = heading_along(if dir == Vec3::ZERO { Vec3::NEG_Z } else { dir });
        let entity = world
            .spawn((
                Position(start),
                Velocity(initial_vel),
                heading,
                NpcShip {
                    waypoints: [start, target],
                    target_index: 1,
                    arrival_radius: 18.0,
                },
                Activity::Active,
                nav,
            ))
            .id();
        initialize_ship_runtime(world, entity, &STANDARD_SHIP_CLASS);
        register_npc_entity(world, entity);
        world.resource_mut::<TestSector>().npcs.push(entity);
        spawned.push(entity);
    }
    spawned
}

/// Spawn a station with finite cargo, coherent energy/hull state, and inert
/// M2 modules.  Defense has no target, enable, trigger, or auto-acquisition by
/// default; repair and production likewise require explicit commands.
pub fn spawn_station(world: &mut World, id: usize, position: Vec3) -> Entity {
    let mut modules = StationModuleInventory::new();
    let defense_module = configure_default_station_modules(&mut modules)
        .expect("static station module definitions must be valid");
    let defense = StationDefense::new(&STATION_DEFENSE_HARDPOINT, defense_module);
    let entity = world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            Station {
                docking_radius: 75.0,
                id,
            },
            Activity::Active,
            finite_station_inventory(),
            StationBufferCapacity::default(),
            modules,
            defense,
            StationTrade::default(),
            StationHull::new(STATION_HULL_MAX),
            EnergyState::full(STATION_ENERGY_CAPACITY, STATION_ENERGY_PRODUCTION),
        ))
        .id();
    register_station_entity(world, entity);
    entity
}

/// The common headless simulation boundary used by the app and tests.
pub fn step(world: &mut World) {
    world.init_resource::<CommandQueue>();
    world.init_resource::<CommandResults>();
    world.init_resource::<CombatEvents>();
    // One-shot pod requests share the same fixed-step boundary as commands.
    // Processing them first also rejects any older commands for that NPC in
    // the same tick through the central ejected-entity command barrier.
    process_escape_pod_requests(world);
    freight::process_container_requests(world);
    salvage::process_salvage_requests(world);
    gas::process_gas_requests(world);
    let sector = world.resource::<TestSector>().clone();
    let config = *world.resource::<SimulationConfig>();
    let legacy_input = *world.resource::<ControlInput>();
    let bounds = world.resource::<SectorBounds>().half_extents;
    let mut registry = world
        .get_resource::<SectorRegistry>()
        .cloned()
        .unwrap_or_default();
    SectorRegistry::push_unique(&mut registry.ships, sector.player);
    for &station in &sector.stations {
        SectorRegistry::push_unique(&mut registry.stations, station);
    }
    for &npc in &sector.npcs {
        SectorRegistry::push_unique(&mut registry.npcs, npc);
    }
    // Freighters of other sectors are out of the world, too.
    registry
        .npcs
        .retain(|&npc| world.get::<Disabled>(npc).is_none());
    let mut ships = player_ship_entities(&sector, &registry);
    // Moored ships of other sectors are out of the world until it is loaded.
    ships.retain(|&ship| world.get::<Disabled>(ship).is_none());
    // A dual-registered NPC must not re-enter player flight or docking after
    // ejection. Keep the full list only for the one-shot input reset below.
    let flight_ships = ships
        .iter()
        .copied()
        .filter(|ship| world.get::<EscapePodEjected>(*ship).is_none())
        .collect::<Vec<_>>();
    let modular_ships = all_modular_ship_entities(&sector, &registry)
        .into_iter()
        .filter(|ship| world.get::<Disabled>(*ship).is_none())
        .filter(|ship| world.get::<EscapePodEjected>(*ship).is_none())
        .collect::<Vec<_>>();
    let stations = station_entities(&sector, &registry);

    // 1. Commands and docking, followed by derived mass/capacities.  A command
    // queued with a dock request therefore sees the newly docked state.  Every
    // ship uses its own input: the legacy resource only for `sector.player`,
    // the per-ship `ControlInput` component for dynamic ships.
    coupling::check_couplings(world);
    for ship in &flight_ships {
        let input = control_input_for(world, sector.player, *ship, legacy_input);
        // `E` ends a coupling first.  Otherwise it belongs to a dock or
        // station near by, and only away from those does it ask the nearest
        // ship.
        if input.dock_requested && coupling::release_coupling(world, *ship) {
            continue;
        }
        // A ship of one's own right at hand goes before a dock further off.
        if input.dock_requested
            && coupling::coupling_candidate(world, *ship)
                .is_some_and(|other| world.get::<Moored>(other).is_some())
        {
            coupling::couple_nearest(world, *ship);
            continue;
        }
        if input.dock_requested && docking::request_dock(world, *ship) {
            continue;
        }
        if !toggle_docking(world, *ship, &stations, config, input.dock_requested)
            && input.dock_requested
        {
            coupling::couple_nearest(world, *ship);
        }
    }
    for ship in &modular_ships {
        recompute_ship_derived(world, *ship);
    }
    // Pre-station command batch: non-cargo commands plus explicit
    // before-station cargo (`CargoTransferBeforeStation`) in original FIFO
    // order, so an unload can feed a later production start in the same tick.
    // Post-station cargo (`CargoTransfer`, the documented default) is deferred
    // to phase 7 after station modules.
    let deferred_cargo = execute_queued_before_station(world);
    for ship in &modular_ships {
        recompute_ship_derived(world, *ship);
    }

    // 2. Passive cooldowns and shield delays advance once before requests.
    // Charge has no independent timer and advances only by allocated energy below.
    for ship in &modular_ships {
        advance_ship_weapon_timers(world, *ship, config.fixed_delta_seconds);
        advance_ship_shield_timers(world, *ship, config.fixed_delta_seconds);
        equipment::advance_equipment(world, *ship, config.fixed_delta_seconds);
        equipment::advance_ammo_fabrication(world, *ship, config.fixed_delta_seconds);
    }
    effects::advance_effects(world, config.fixed_delta_seconds);
    fire_control::advance_attackers(world, config.fixed_delta_seconds);
    beams::fade_mining_beams(world, config.fixed_delta_seconds);
    for station in &stations {
        advance_station_weapon_timers(world, *station, config.fixed_delta_seconds);
    }

    // 3. Targets/requests and prioritized energy.  Propulsion remains the
    // first request/tier; weapon charge is transferred exactly once here.
    // Turrets, point defense and mining beams choose their targets first.
    for ship in &modular_ships {
        fire_control::select_targets(world, *ship);
    }
    for ship in &modular_ships {
        let input = control_input_for(world, sector.player, *ship, legacy_input);
        advance_ship_energy(world, *ship, input, config.fixed_delta_seconds);
    }
    for station in &stations {
        advance_station_energy(world, *station, config.fixed_delta_seconds);
    }

    // 4. Legacy flight for player/dynamic ships only; NPCs are moved by
    // `update_npcs` in phase 8. Ejected dual-registered NPCs are excluded here
    // too, so their pod drift is integrated exactly once in phase 8. Then 5.
    // target validation/rotation and a stable volley for every modular ship.
    for ship in &flight_ships {
        // Moored ships under orders are flown by `commands_fleet` in phase 8.
        if *ship != sector.player && commands_fleet::under_orders(world, *ship) {
            continue;
        }
        let input = control_input_for(world, sector.player, *ship, legacy_input);
        update_player(world, *ship, config, input, bounds);
    }
    let mut shots = Vec::new();
    for ship in &modular_ships {
        solve_ship_weapons(world, *ship, config.fixed_delta_seconds, &mut shots);
    }
    for station in &stations {
        solve_station_weapons(world, *station, config.fixed_delta_seconds, &mut shots);
    }
    step_station_turrets(world, sector.id, config.fixed_delta_seconds, &mut shots);
    resolve_volley(world, &shots);
    projectiles::advance_projectiles(world, config.fixed_delta_seconds);
    beams::advance_beams(world);

    // 6. Station modules, then building and the station economy of every
    // sector, then 7. atomic cargo/mass refresh.  Production output is
    // committed by the station transaction before this refresh.
    for station in &stations {
        advance_station_modules(world, *station, config.fixed_delta_seconds);
    }
    construction::advance_construction(world);
    industry::advance_industry(world);
    gas::advance_gas(world);
    // Station production/delivery is committed before the post-station cargo
    // phase.  Only post-station (`CargoTransfer`) commands run here, in their
    // original FIFO order; explicit before-station cargo already ran with the
    // pre-station batch in phase 1.  Transfers change holds, followed by the
    // required mass refresh.
    execute_queued_after_station(world, deferred_cargo);
    for ship in &modular_ships {
        recompute_ship_derived(world, *ship);
    }

    // 8. Legacy activity/NPC motion remains unchanged and follows combat.
    // Freighters fly their own ways, see [`haulers`].
    let walkers = registry
        .npcs
        .iter()
        .copied()
        .filter(|&npc| world.get::<Freighter>(npc).is_none())
        .collect::<Vec<_>>();
    update_activity(world, &sector, config, &walkers);
    update_npcs(world, config, bounds, &walkers);
    update_escape_pods(world, config, bounds, &registry.npcs);
    if !registry.npcs.contains(&sector.player) {
        update_escape_pods(world, config, bounds, &[sector.player]);
    }
    advance_npc_traders_and_inactive_sectors(world, config, bounds);
    commands_fleet::advance_fleet(world, config);
    resolve_asteroid_collisions(world, bounds);
    collision::resolve_ship_collisions(world, &registry.npcs);
    collision::resolve_station_collisions(world, config);
    // Tractor beams: every system below adds the grips of this tick.
    world.get_resource_or_init::<TractorHolds>().0.clear();
    haulers::advance_haulers(world, config.fixed_delta_seconds);
    commands_fleet::economy::advance_exchanges(world, config.fixed_delta_seconds);
    salvage::update_salvage(world, config);
    pod_beam::update_pod_beam(world, config.fixed_delta_seconds);
    freight::update_containers(world, config);
    terminal::update_terminals(world, config);
    yard::advance_yard(world, config.fixed_delta_seconds);
    collision::resolve_drifter_collisions(world, config);

    // 9. One-shot input reset, independently per ship and on the legacy
    // resource.  Explicit weapon triggers are persistent until their own FIFO
    // command changes them; event streams are append-only until their caller
    // clears them, matching SimulationEvents.
    world.resource_mut::<ControlInput>().dock_requested = false;
    for ship in &ships {
        if let Some(mut input) = world.get_mut::<ShipControlInput>(*ship) {
            input.dock_requested = false;
        }
    }

    // 10. Prototype jumpgate check: advance charge/cooldown timers, then only
    // the player triggers a one-sector transition on a ready gate (at most one
    // jump per step).  A docked player never jumps.
    advance_jumpgates(world, config.fixed_delta_seconds);
    if world.get::<DockedTo>(sector.player).is_none() {
        let player_position = position(world, sector.player);
        for gate_entity in sector.gates.iter().copied() {
            let Some(gate) = world.get::<JumpGate>(gate_entity) else {
                continue;
            };
            if !gate.is_ready() {
                continue;
            }
            let gate_position = position(world, gate_entity);
            if player_position.distance_squared(gate_position)
                <= gate.trigger_radius * gate.trigger_radius
            {
                transition_to_sector(world, gate.target_sector);
                break;
            }
        }
    }
}

/// Resolve the control input for one ship in one step.  The legacy resource
/// applies ONLY to `sector.player` (preserving bit-for-bit M1 behavior);
/// every dynamic ship uses its own [`ShipControlInput`] component, defaulting
/// to no input when the component is absent.
fn control_input_for(
    world: &World,
    player: Entity,
    ship: Entity,
    legacy_input: ControlInput,
) -> ControlInput {
    if ship == player {
        legacy_input
    } else {
        world
            .get::<ShipControlInput>(ship)
            .map_or_else(ControlInput::default, |input| input.0)
    }
}

fn player_ship_entities(sector: &TestSector, registry: &SectorRegistry) -> Vec<Entity> {
    let mut entities = registry.ships.clone();
    if !entities.contains(&sector.player) {
        entities.push(sector.player);
    }
    entities.sort_by_key(|entity| entity.to_bits());
    entities.dedup();
    entities
}

/// Every entity that carries ship-level modular state (player ships, dynamic
/// ships, and NPCs).  NPCs must participate in the same energy, weapon-timer,
/// weapon-solving, and derived-stat phases as player ships; only their
/// movement is driven by `update_npcs` instead of `update_player`.
fn all_modular_ship_entities(sector: &TestSector, registry: &SectorRegistry) -> Vec<Entity> {
    let mut entities = player_ship_entities(sector, registry);
    for npc in registry.npcs.iter().chain(sector.npcs.iter()) {
        if !entities.contains(npc) {
            entities.push(*npc);
        }
    }
    entities.sort_by_key(|entity| entity.to_bits());
    entities.dedup();
    entities
}

fn station_entities(sector: &TestSector, registry: &SectorRegistry) -> Vec<Entity> {
    let mut entities = registry.stations.clone();
    for &station in &sector.stations {
        if !entities.contains(&station) {
            entities.push(station);
        }
    }
    entities.sort_by_key(|entity| entity.to_bits());
    entities.dedup();
    entities
}

fn toggle_docking(
    world: &mut World,
    ship: Entity,
    stations: &[Entity],
    config: SimulationConfig,
    requested: bool,
) -> bool {
    if !requested {
        return false;
    }

    if let Some(docked) = world.get::<DockedTo>(ship).copied() {
        // Required before undocking, especially after direct cargo edits.
        recompute_ship_derived(world, ship);
        let station_position = position(world, docked.station);
        let _ = world.entity_mut(ship).remove::<DockedTo>();
        set_motion(
            world,
            ship,
            station_position + Vec3::Y * config.undock_offset,
            Vec3::ZERO,
        );
        world
            .resource_mut::<SimulationEvents>()
            .items
            .push(SimulationEvent::Undocked {
                station: docked.station,
            });
        return true;
    }

    let player_position = position(world, ship);
    let mut nearest = None;
    for entity in stations.iter().copied() {
        let station = *world
            .get::<Station>(entity)
            .expect("station component missing");
        let distance_squared = player_position.distance_squared(position(world, entity));
        if distance_squared <= station.docking_radius * station.docking_radius
            && nearest.is_none_or(|(_, best): (Entity, f32)| distance_squared < best)
        {
            nearest = Some((entity, distance_squared));
        }
    }

    if let Some((station_entity, _)) = nearest {
        let station_position = position(world, station_entity);
        world.entity_mut(ship).insert(DockedTo {
            station: station_entity,
        });
        set_motion(world, ship, station_position, Vec3::ZERO);
        recompute_ship_derived(world, ship);
        world
            .resource_mut::<SimulationEvents>()
            .items
            .push(SimulationEvent::Docked {
                station: station_entity,
            });
    }
    nearest.is_some()
}

fn update_player(
    world: &mut World,
    ship: Entity,
    config: SimulationConfig,
    control: ControlInput,
    bounds: Vec3,
) {
    update_player_flight(world, ship, config, control, bounds);
}

fn update_activity(
    world: &mut World,
    sector: &TestSector,
    config: SimulationConfig,
    npcs: &[Entity],
) {
    let player_position = position(world, sector.player);
    let activation_radius_squared = config.activation_radius * config.activation_radius;

    for entity in npcs.iter().copied() {
        if world.get::<EscapePodEjected>(entity).is_some()
            || world.get::<NpcTrader>(entity).is_some()
            || world.get::<NpcMiner>(entity).is_some()
            || world
                .get::<NpcRandomNav>(entity)
                .is_some_and(|nav| nav.pending_jump_target.is_some())
        {
            continue;
        }
        let activity = if position(world, entity).distance_squared(player_position)
            <= activation_radius_squared
        {
            Activity::Active
        } else {
            Activity::Inactive
        };
        *world
            .get_mut::<Activity>(entity)
            .expect("activity component missing") = activity;
    }
}

fn update_npcs(world: &mut World, config: SimulationConfig, bounds: Vec3, npcs: &[Entity]) {
    let stations = match world.get_resource::<TestSector>().map(|sector| sector.id) {
        Some(sector) => stations_in(world, sector),
        None => Vec::new(),
    };
    for entity in npcs.iter().copied() {
        if world.get::<EscapePodEjected>(entity).is_some()
            // A coupling partner holds still.
            || world.get::<Coupling>(entity).is_some()
            || world.get::<NpcTrader>(entity).is_some()
            || world.get::<NpcMiner>(entity).is_some()
            || commands_fleet::under_orders(world, entity)
            || world
                .get::<NpcRandomNav>(entity)
                .is_some_and(|nav| nav.pending_jump_target.is_some())
        {
            continue;
        }
        if effects::drift_without_drive(world, entity, config.fixed_delta_seconds, bounds) {
            continue;
        }
        let npc_speed = config.npc_speed * effects::speed_factor(world, entity);
        let current_position = position(world, entity);
        let current_velocity = velocity(world, entity);
        let activity = *world
            .get::<Activity>(entity)
            .expect("activity component missing");

        let is_random_nav = world.get::<NpcRandomNav>(entity).is_some();
        if activity == Activity::Inactive && !is_random_nav {
            let next_position = current_position
                + current_velocity * config.fixed_delta_seconds * config.inactive_motion_scale;
            let (next_position, next_velocity) =
                clamp_motion(next_position, current_velocity, bounds);
            set_motion(world, entity, next_position, next_velocity);
            sync_npc_heading(world, entity, next_velocity);
            continue;
        }

        let mut npc = *world.get::<NpcShip>(entity).expect("NPC component missing");
        let target = npc.waypoints[npc.target_index];
        // A waypoint inside a station can never be reached: go on.
        let blocked = stations
            .iter()
            .any(|station| station.covers(target, NPC_HULL_RADIUS));
        if blocked
            || current_position.distance_squared(target) <= npc.arrival_radius * npc.arrival_radius
        {
            let current_sector = world
                .get_resource::<TestSector>()
                .map_or(HOME_SECTOR, |s| s.id);
            if let Some(mut nav) = world.get_mut::<NpcRandomNav>(entity) {
                if nav.roam_sectors {
                    if nav.hops_until_jump == 0 {
                        nav.pending_jump_target = nav.pick_gate_target(current_sector);
                    } else {
                        nav.hops_until_jump -= 1;
                    }
                }
                let next_point = nav.next_point(bounds);
                npc.waypoints[npc.target_index] = next_point;
                if let Some(mut live_npc) = world.get_mut::<NpcShip>(entity) {
                    live_npc.waypoints[npc.target_index] = next_point;
                }
            } else {
                npc.target_index = (npc.target_index + 1) % npc.waypoints.len();
                world
                    .get_mut::<NpcShip>(entity)
                    .expect("NPC component missing")
                    .target_index = npc.target_index;
            }
        }

        let target = npc.waypoints[npc.target_index];
        let aim = way_around(&stations, current_position, target, NPC_HULL_RADIUS);
        let desired_velocity = (aim - current_position).normalize_or_zero() * npc_speed;
        let blend = (config.fixed_delta_seconds * 3.0).clamp(0.0, 1.0);
        let next_velocity = current_velocity.lerp(desired_velocity, blend);
        let next_position = current_position + next_velocity * config.fixed_delta_seconds;
        let (next_position, next_velocity) = clamp_motion(next_position, next_velocity, bounds);
        set_motion(world, entity, next_position, next_velocity);
        sync_npc_heading(world, entity, next_velocity);
    }
}

/// Keep the added target/rendering heading in sync with the unchanged legacy
/// NPC velocity.  Pure vertical motion has no defined yaw, so the previous
/// yaw is retained while pitch still reflects the velocity.
fn sync_npc_heading(world: &mut World, entity: Entity, velocity: Vec3) {
    if velocity.length_squared() <= 0.0 {
        return;
    }
    let horizontal = velocity.x.hypot(velocity.z);
    let pitch = velocity.y.atan2(horizontal);
    if let Some(mut heading) = world.get_mut::<Heading>(entity) {
        if horizontal > 0.0 {
            heading.yaw = (-velocity.x).atan2(-velocity.z);
        }
        heading.pitch = pitch;
    }
}

pub fn clamp_motion(position: Vec3, velocity: Vec3, bounds: Vec3) -> (Vec3, Vec3) {
    let clamped = position.clamp(-bounds, bounds);
    let mut adjusted_velocity = velocity;
    if clamped.x != position.x {
        adjusted_velocity.x = 0.0;
    }
    if clamped.y != position.y {
        adjusted_velocity.y = 0.0;
    }
    if clamped.z != position.z {
        adjusted_velocity.z = 0.0;
    }
    (clamped, adjusted_velocity)
}

pub fn position(world: &World, entity: Entity) -> Vec3 {
    world
        .get::<Position>(entity)
        .expect("position component missing")
        .0
}

pub fn velocity(world: &World, entity: Entity) -> Vec3 {
    world
        .get::<Velocity>(entity)
        .expect("velocity component missing")
        .0
}

pub fn set_motion(world: &mut World, entity: Entity, position: Vec3, velocity: Vec3) {
    world
        .get_mut::<Position>(entity)
        .expect("position component missing")
        .0 = position;
    world
        .get_mut::<Velocity>(entity)
        .expect("velocity component missing")
        .0 = velocity;
}
