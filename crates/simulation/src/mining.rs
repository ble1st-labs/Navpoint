//! Asteroids (3D hitbox + collision resolution), Point-A-to-Point-B utility
//! mining lasers, and autonomous cross-sector mining ship behavior.
//!
//! All checks use full 3D `Vec3` coordinates where `Y` is height.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::{
    Activity, BLUE_SECTOR, CargoHold, DockKind, DockedTo, EscapePodEjected, HOME_SECTOR,
    HardpointDefinition, HardpointType, Heading, MINER_SHIP_CLASS, ModuleInventory, ModuleType,
    NPC_HULL_RADIUS, NpcShip, ORE_CARGO, Position, SectorBounds, ShipClassDefinition, ShipClassId,
    ShipState, SimulationConfig, SimulationEvent, SimulationEvents, StationFrame, StationHull,
    TerminalStocks, Velocity, clamp_motion, heading_along, initialize_ship_runtime, model_of,
    muzzle_world_position, register_npc_entity, stations_in, stock_rule, way_around,
};

/// Default asteroid radius in the start sector.
pub const DEFAULT_ASTEROID_RADIUS: f32 = 34.0;
/// Default asteroid ore reserve in the start sector.
pub const DEFAULT_ASTEROID_ORE: f32 = 5_000.0;
/// Default position of the ore asteroid in `HOME_SECTOR`.
pub const HOME_ASTEROID_POSITION: Vec3 = Vec3::new(40.0, 10.0, -10.0);
/// Default spawn position of the autonomous Schürfer mining ship in `HOME_SECTOR`.
pub const HOME_MINER_POSITION: Vec3 = Vec3::new(40.0, 10.0, 95.0);

/// Solid mineable asteroid with a 3D spherical collision hitbox.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Asteroid {
    pub id: usize,
    pub radius: f32,
    pub ore_remaining: f32,
    pub ore_max: f32,
}

impl Asteroid {
    pub const fn new(id: usize, radius: f32, ore_max: f32) -> Self {
        Self {
            id,
            radius,
            ore_remaining: ore_max,
            ore_max,
        }
    }
}

/// Archived state of an asteroid inside an inactive sector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoredAsteroid {
    pub id: usize,
    pub position: Vec3,
    pub radius: f32,
    pub ore_remaining: f32,
    pub ore_max: f32,
}

/// Duration in seconds that a single fired mining laser pulse stays visible.
pub const MINING_BEAM_PULSE_SECONDS: f32 = 0.35;
/// Per-beam recharge time in seconds before a utility mining laser fires again.
pub const MINING_LASER_CHARGE_SECONDS: f32 = 5.0;
/// Whole Ore units extracted by one discrete mining laser pulse.
pub const MINING_ORE_PER_PULSE: f32 = 3.0;

/// One active mining beam spanning exact 3D Point A (ship utility hardpoint)
/// to Point B (surface contact point on the asteroid hitbox).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MiningLaserBeam {
    pub hardpoint_index: usize,
    pub start: Vec3,
    pub end: Vec3,
    pub remaining_seconds: f32,
}

/// Active Point-A-to-Point-B mining beams emitted by a ship this tick.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct MiningBeams {
    pub beams: Vec<MiningLaserBeam>,
}

/// Lifecycle phase of an autonomous cross-sector mining ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiningPhase {
    /// Fly to standoff position near the target asteroid in `home_sector`.
    GoToAsteroid,
    /// Hold position, face the asteroid, fire utility mining beams (A -> B), and load Ore.
    Mining,
    /// Fly to the jumpgate leading to `sell_sector` (`BLUE_SECTOR`).
    GoToOutboundGate,
    /// Fly to the station in `sell_sector` (blue station) and sell all Ore.
    GoToSellStation,
    /// Fly to the jumpgate leading back to `home_sector` (`HOME_SECTOR`).
    GoToReturnGate,
}

impl MiningPhase {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::GoToAsteroid => 0,
            Self::Mining => 1,
            Self::GoToOutboundGate => 2,
            Self::GoToSellStation => 3,
            Self::GoToReturnGate => 4,
        }
    }

    pub const fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::GoToAsteroid,
            1 => Self::Mining,
            2 => Self::GoToOutboundGate,
            3 => Self::GoToSellStation,
            _ => Self::GoToReturnGate,
        }
    }
}

/// Autonomous mining ship controller.  Extracts Ore using active utility
/// mining hardpoints and jumps to `sell_sector` to sell at the blue station
/// once cargo reaches `full_threshold` of usable Ore capacity.  With
/// `deliver` set it stays in `home_sector` instead and supplies a station
/// there, only as long as that one lacks Ore.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcMiner {
    pub home_sector: u32,
    pub sell_sector: u32,
    pub asteroid_id: usize,
    pub phase: MiningPhase,
    pub mining_range: f32,
    pub standoff_distance: f32,
    pub arrival_radius: f32,
    pub speed: f32,
    /// Fraction of usable ore capacity that triggers the sell trip (e.g. 0.90).
    pub full_threshold: f32,
    /// Per-beam recharge time in seconds between discrete shots.
    pub charge_seconds: f32,
    /// Visible duration in seconds of a single fired pulse.
    pub pulse_seconds: f32,
    /// Whole Ore units extracted per discrete pulse.
    pub yield_per_pulse: f32,
    /// Fractional ore accumulator retained for compatibility/partial yields.
    pub ore_buffer: f32,
    /// The station of `home_sector` whose stock gets the Ore
    /// ([`crate::TerminalStocks`]); `None` sells in `sell_sector`.
    /// [`MiningPhase::GoToSellStation`] is then the way to this station.
    pub deliver: Option<DockKind>,
}

impl NpcMiner {
    pub const fn default_ore_miner() -> Self {
        Self {
            home_sector: HOME_SECTOR,
            sell_sector: BLUE_SECTOR,
            asteroid_id: 0,
            phase: MiningPhase::GoToAsteroid,
            mining_range: 160.0,
            standoff_distance: 100.0,
            arrival_radius: 14.0,
            speed: 140.0,
            full_threshold: 0.90,
            charge_seconds: MINING_LASER_CHARGE_SECONDS,
            pulse_seconds: MINING_BEAM_PULSE_SECONDS,
            yield_per_pulse: MINING_ORE_PER_PULSE,
            ore_buffer: 0.0,
            deliver: None,
        }
    }

    /// The phase which takes a load away.
    pub const fn unload_phase(&self) -> MiningPhase {
        match self.deliver {
            Some(_) => MiningPhase::GoToSellStation,
            None => MiningPhase::GoToOutboundGate,
        }
    }
}

/// Collision hitbox radius for a ship class in world units.
pub const fn ship_collision_radius(class: &ShipClassDefinition) -> f32 {
    match class.id {
        ShipClassId::Miner => 44.0,
        ShipClassId::Hauler => 52.0,
        ShipClassId::Standard => 14.0,
        ShipClassId::Scout => 12.0,
        // Between half the width and half the length of the model.
        _ => match model_of(class.id) {
            Some(model) => (model.reach_max.x + (model.max.z - model.min.z) * 0.5) * 0.5,
            None => 14.0,
        },
    }
}

/// Maximum whole units of Ore that fit inside `cargo` considering both volume
/// and mass limits.
pub fn max_ore_units(cargo: &CargoHold) -> f32 {
    let by_volume = if cargo.volume_capacity.is_finite() && ORE_CARGO.unit_volume > 0.0 {
        cargo.volume_capacity / ORE_CARGO.unit_volume
    } else {
        0.0
    };
    let by_mass = if cargo.mass_capacity.is_finite() && ORE_CARGO.unit_mass > 0.0 {
        cargo.mass_capacity / ORE_CARGO.unit_mass
    } else {
        0.0
    };
    by_volume.min(by_mass).floor().max(0.0)
}

/// Remaining whole units of Ore that can still be added to `cargo`.
pub fn free_ore_units(cargo: &CargoHold) -> f32 {
    let by_volume = if cargo.volume_capacity.is_finite() && ORE_CARGO.unit_volume > 0.0 {
        (cargo.remaining_volume() / ORE_CARGO.unit_volume).max(0.0)
    } else {
        0.0
    };
    let by_mass = if cargo.mass_capacity.is_finite() && ORE_CARGO.unit_mass > 0.0 {
        (cargo.remaining_mass() / ORE_CARGO.unit_mass).max(0.0)
    } else {
        0.0
    };
    by_volume.min(by_mass).floor().max(0.0)
}

/// Whether the miner's cargo hold is considered almost full and ready to sell.
pub fn miner_cargo_almost_full(cargo: &CargoHold, full_threshold: f32) -> bool {
    let capacity = max_ore_units(cargo);
    if capacity <= 0.0 {
        return false;
    }
    let held = cargo.quantity(&ORE_CARGO);
    held >= (capacity * full_threshold.clamp(0.1, 1.0)).ceil() || free_ore_units(cargo) <= 0.0
}

/// Exact 3D ray-sphere intersection distance from `origin` along unit `direction`.
/// Returns the closest non-negative distance `t` hitting the sphere surface.
pub fn ray_sphere_hit(origin: Vec3, direction: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    if radius <= 0.0 || !radius.is_finite() {
        return None;
    }
    let dir = direction.normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.length_squared() - radius * radius;
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let sqrt_d = discriminant.sqrt();
    let t_near = -b - sqrt_d;
    if t_near >= 0.0 {
        return Some(t_near);
    }
    let t_far = -b + sqrt_d;
    if t_far >= 0.0 { Some(t_far) } else { None }
}

/// Forward barrel tip offset matching `weapon.mining_beam_fixed_1.m.lod0.glb`.
pub const MINING_LASER_MUZZLE_FORWARD: f32 = 2.6;

/// The point of the asteroid's surface that faces `from`.
pub fn asteroid_surface_point(from: Vec3, center: Vec3, radius: f32) -> Vec3 {
    let outward = (from - center).normalize_or_zero();
    if from.distance(center) <= radius {
        from
    } else {
        center + outward * radius
    }
}

/// Compute a Point-A-to-Point-B mining laser beam starting at the front emitter
/// tip of the ship's utility hardpoint (`start`) and ending at the exact surface
/// contact point on the asteroid (`end`).
pub fn compute_mining_beam(
    ship_pos: Vec3,
    heading: Heading,
    hardpoint_index: usize,
    definition: &HardpointDefinition,
    asteroid_pos: Vec3,
    asteroid_radius: f32,
    max_range: f32,
) -> Option<MiningLaserBeam> {
    let mount_pos = muzzle_world_position(ship_pos, heading, definition);
    let forward =
        crate::local_to_world_direction(definition.local_direction, heading).normalize_or_zero();
    let start = mount_pos + forward * MINING_LASER_MUZZLE_FORWARD;
    let to_asteroid = asteroid_pos - start;
    let dir = to_asteroid.normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }
    let hit_distance = ray_sphere_hit(start, dir, asteroid_pos, asteroid_radius)?;
    if hit_distance > max_range {
        return None;
    }
    Some(MiningLaserBeam {
        hardpoint_index,
        start,
        end: start + dir * hit_distance,
        remaining_seconds: MINING_BEAM_PULSE_SECONDS,
    })
}

/// Compute all active Point-A-to-Point-B mining beams for a ship's installed,
/// active `Utility` mining hardpoints targeting the given asteroid.
pub fn active_mining_beams_for_ship(
    class: &ShipClassDefinition,
    inventory: &ModuleInventory,
    ship_pos: Vec3,
    heading: Heading,
    asteroid_pos: Vec3,
    asteroid_radius: f32,
    max_range: f32,
) -> Vec<MiningLaserBeam> {
    let mut beams = Vec::new();
    for (hp_index, hardpoint) in inventory.hardpoints.iter().enumerate() {
        let Some(definition) = class.hardpoint_definitions.get(hardpoint.definition_index) else {
            continue;
        };
        if definition.hardpoint_type != HardpointType::Utility || !hardpoint.enabled {
            continue;
        }
        let Some(module_id) = hardpoint.module_instance_id else {
            continue;
        };
        let is_active_mining_laser = inventory.modules.iter().any(|module| {
            module.instance_id == module_id
                && module.active
                && module.definition.module_type == ModuleType::Utility
                && module.definition.id == "mining_laser"
        });
        if !is_active_mining_laser {
            continue;
        }
        if let Some(beam) = compute_mining_beam(
            ship_pos,
            heading,
            hp_index,
            definition,
            asteroid_pos,
            asteroid_radius,
            max_range,
        ) {
            beams.push(beam);
        }
    }
    beams
}

/// Spawn one mineable asteroid entity into the world.
pub fn spawn_asteroid(
    world: &mut World,
    id: usize,
    position: Vec3,
    radius: f32,
    ore_max: f32,
) -> Entity {
    world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            Asteroid::new(id, radius, ore_max),
            Activity::Active,
        ))
        .id()
}

/// Spawn the autonomous Schürfer mining ship equipped with its 3 utility
/// mining laser hardpoints and defensive turret.
pub fn spawn_mining_ship(world: &mut World, position: Vec3, asteroid_id: usize) -> Entity {
    let heading = heading_along(HOME_ASTEROID_POSITION - position);
    let entity = world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            heading,
            NpcShip {
                waypoints: [position, HOME_ASTEROID_POSITION],
                target_index: 1,
                arrival_radius: 14.0,
            },
            NpcMiner {
                asteroid_id,
                ..NpcMiner::default_ore_miner()
            },
            MiningBeams::default(),
            Activity::Active,
        ))
        .id();
    initialize_ship_runtime(world, entity, &MINER_SHIP_CLASS);
    // Stagger initial laser charges across the 3 utility hardpoints so one
    // discrete beam fires immediately and each beam waits 5 seconds to recharge.
    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(entity) {
        let utility_indices = inventory
            .hardpoints
            .iter()
            .enumerate()
            .filter(|(_, hp)| {
                MINER_SHIP_CLASS
                    .hardpoint_definitions
                    .get(hp.definition_index)
                    .is_some_and(|def| def.hardpoint_type == HardpointType::Utility)
            })
            .map(|(idx, _)| idx)
            .collect::<Vec<_>>();
        let count = utility_indices.len().max(1) as f32;
        for (order, hp_idx) in utility_indices.into_iter().enumerate() {
            let fraction = 1.0 - (order as f32) / count;
            inventory.hardpoints[hp_idx].charge = MINING_LASER_CHARGE_SECONDS * fraction;
        }
    }
    register_npc_entity(world, entity);
    entity
}

/// Spawn a mining ship which supplies the station `station` of the home
/// sector instead of selling.
pub fn spawn_delivery_miner(
    world: &mut World,
    position: Vec3,
    asteroid_id: usize,
    station: DockKind,
) -> Entity {
    let entity = spawn_mining_ship(world, position, asteroid_id);
    if let Some(mut miner) = world.get_mut::<NpcMiner>(entity) {
        miner.deliver = Some(station);
        miner.sell_sector = miner.home_sector;
    }
    entity
}

/// How close to its delivery place a miner hands its load over.
pub const DELIVERY_RADIUS: f32 = 40.0;

/// The standing station of `kind` in `sector`.
pub(crate) fn delivery_station(
    world: &mut World,
    sector: u32,
    kind: DockKind,
) -> Option<StationFrame> {
    stations_in(world, sector).into_iter().find(|station| {
        station.kind == kind
            && world
                .get::<StationHull>(station.entity)
                .is_none_or(|hull| hull.hull > 0.0)
    })
}

/// Where a miner stops to hand its load over: in front of the freight
/// terminal.
pub fn delivery_place(station: &StationFrame) -> Vec3 {
    station
        .kind
        .spec()
        .terminal
        .map_or(station.position, |terminal| {
            station.world(terminal.at + Vec3::Z * (terminal.field.z * 0.75))
        })
}

/// Units of Ore the station still lacks to its target; `0` without a standing
/// station.
pub fn ore_wanted(world: &mut World, sector: u32, kind: DockKind) -> u32 {
    if delivery_station(world, sector, kind).is_none() {
        return 0;
    }
    let target = stock_rule(kind, ORE_CARGO.id).map_or(0, |rule| rule.target);
    let have = world
        .get_resource::<TerminalStocks>()
        .map_or(0, |stocks| stocks.units(sector, kind, &ORE_CARGO));
    target.saturating_sub(have)
}

/// One step of a miner on its way to its station, in the resident sector or
/// not.  There it books the Ore of `cargo` into the stock and turns back.
/// `avoid` are the stations to fly around.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_delivery(
    world: &mut World,
    sector: u32,
    avoid: &[StationFrame],
    miner: &mut NpcMiner,
    pos: &mut Vec3,
    vel: &mut Vec3,
    heading: &mut Heading,
    cargo: &mut CargoHold,
    speed: f32,
    dt: f32,
    bounds: Vec3,
) {
    let Some(kind) = miner.deliver else {
        return;
    };
    let Some(station) = delivery_station(world, sector, kind) else {
        *vel = Vec3::ZERO;
        return;
    };
    let place = delivery_place(&station);
    // Outside the resident sector `bounds` are those of another one, which may
    // not reach the station.
    let bounds = bounds.max(place.abs());
    if !step_miner_kinematics(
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
        return;
    }
    let units = cargo.quantity(&ORE_CARGO).floor();
    if units > 0.0 && cargo.remove(&ORE_CARGO, units).is_ok() {
        world
            .get_resource_or_init::<TerminalStocks>()
            .put(sector, kind, &ORE_CARGO, units as u32);
    }
    miner.phase = MiningPhase::GoToAsteroid;
}

/// Push a single moving sphere outside an asteroid hitbox and cancel inward
/// velocity along the 3D collision normal.
pub fn push_out_of_asteroid(
    pos: Vec3,
    vel: Vec3,
    ship_radius: f32,
    asteroid_pos: Vec3,
    asteroid_radius: f32,
) -> Option<(Vec3, Vec3)> {
    let min_dist = ship_radius + asteroid_radius;
    let delta = pos - asteroid_pos;
    let dist_sq = delta.length_squared();
    if dist_sq >= min_dist * min_dist {
        return None;
    }
    let normal = if dist_sq > 1e-8 {
        delta / dist_sq.sqrt()
    } else {
        Vec3::Z
    };
    let resolved_pos = asteroid_pos + normal * min_dist;
    let inward = vel.dot(normal);
    let resolved_vel = if inward < 0.0 {
        vel - normal * inward
    } else {
        vel
    };
    Some((resolved_pos, resolved_vel))
}

/// Resolve 3D hitbox collisions between every non-docked ship/NPC/pod in the
/// active sector and every asteroid in the active sector.
pub fn resolve_asteroid_collisions(world: &mut World, bounds: Vec3) {
    let asteroids = {
        let mut query = world.query::<(&Position, &Asteroid)>();
        query
            .iter(world)
            .map(|(pos, ast)| (pos.0, ast.radius))
            .collect::<Vec<_>>()
    };
    if asteroids.is_empty() {
        return;
    }

    let ships = {
        let mut query =
            world.query_filtered::<(Entity, &Position, &Velocity, Option<&ShipState>), Without<DockedTo>>();
        query
            .iter(world)
            .filter(|(entity, _, _, _)| {
                world.get::<Asteroid>(*entity).is_none()
                    && world.get::<crate::Station>(*entity).is_none()
                    && world.get::<crate::JumpGate>(*entity).is_none()
            })
            .map(|(entity, pos, vel, state)| {
                let radius = if world.get::<EscapePodEjected>(entity).is_some() {
                    4.0
                } else {
                    state.map_or(14.0, |s| ship_collision_radius(s.class))
                };
                (entity, pos.0, vel.0, radius)
            })
            .collect::<Vec<_>>()
    };

    for (entity, mut pos, mut vel, radius) in ships {
        let mut changed = false;
        for &(ast_pos, ast_radius) in &asteroids {
            if let Some((next_pos, next_vel)) =
                push_out_of_asteroid(pos, vel, radius, ast_pos, ast_radius)
            {
                let (clamped_pos, clamped_vel) = clamp_motion(next_pos, next_vel, bounds);
                pos = clamped_pos;
                vel = clamped_vel;
                changed = true;
            }
        }
        if changed {
            crate::set_motion(world, entity, pos, vel);
        }
    }
}

/// Stand-off mining point on the `+Z` approach side of an asteroid (or along
/// the current ship-to-asteroid radial direction so the ship never flies into
/// the asteroid).
pub fn mining_standoff_position(ship_pos: Vec3, asteroid_pos: Vec3, standoff: f32) -> Vec3 {
    let dir = (ship_pos - asteroid_pos).normalize_or_zero();
    let offset_dir = if dir == Vec3::ZERO { Vec3::Z } else { dir };
    asteroid_pos + offset_dir * standoff
}

/// Advance discrete per-beam 5-second charge cycles, fire single pulses
/// (Point A -> Point B), keep active pulses visible for `miner.pulse_seconds`,
/// and add mined Ore to `cargo`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_mining_extraction(
    miner: &mut NpcMiner,
    class: &ShipClassDefinition,
    inventory: &mut ModuleInventory,
    cargo: &mut CargoHold,
    existing_beams: &[MiningLaserBeam],
    ship_pos: Vec3,
    heading: Heading,
    asteroid_pos: Vec3,
    asteroid_radius: f32,
    asteroid_ore_remaining: &mut f32,
    dt: f32,
) -> (Vec<MiningLaserBeam>, f32) {
    // 1. Decay currently visible pulse beams and keep their A->B endpoints attached.
    let mut beams = Vec::new();
    for beam in existing_beams {
        let remaining = beam.remaining_seconds - dt;
        if remaining <= 0.0 {
            continue;
        }
        let Some(hardpoint) = inventory.hardpoints.get(beam.hardpoint_index) else {
            continue;
        };
        let Some(definition) = class.hardpoint_definitions.get(hardpoint.definition_index) else {
            continue;
        };
        if let Some(mut refreshed) = compute_mining_beam(
            ship_pos,
            heading,
            beam.hardpoint_index,
            definition,
            asteroid_pos,
            asteroid_radius,
            miner.mining_range,
        ) {
            refreshed.remaining_seconds = remaining;
            beams.push(refreshed);
        }
    }

    if *asteroid_ore_remaining <= 0.0 || free_ore_units(cargo) <= 0.0 {
        return (beams, 0.0);
    }

    // 2. Advance independent per-hardpoint charge timers and fire discrete pulses.
    let charge_target = miner.charge_seconds.max(0.1);
    let mut total_added = 0.0;
    for hp_index in 0..inventory.hardpoints.len() {
        let (def_index, enabled, module_id) = {
            let hp = &inventory.hardpoints[hp_index];
            (hp.definition_index, hp.enabled, hp.module_instance_id)
        };
        let Some(definition) = class.hardpoint_definitions.get(def_index) else {
            continue;
        };
        if definition.hardpoint_type != HardpointType::Utility || !enabled {
            continue;
        }
        let Some(module_id) = module_id else {
            continue;
        };
        let is_active_mining_laser = inventory.modules.iter().any(|module| {
            module.instance_id == module_id
                && module.active
                && module.definition.module_type == ModuleType::Utility
                && module.definition.id == "mining_laser"
        });
        if !is_active_mining_laser {
            continue;
        }

        inventory.hardpoints[hp_index].charge += dt;
        if inventory.hardpoints[hp_index].charge < charge_target {
            continue;
        }

        if let Some(mut beam) = compute_mining_beam(
            ship_pos,
            heading,
            hp_index,
            definition,
            asteroid_pos,
            asteroid_radius,
            miner.mining_range,
        ) {
            inventory.hardpoints[hp_index].charge = 0.0;
            beam.remaining_seconds = miner.pulse_seconds;
            beams.retain(|b| b.hardpoint_index != hp_index);
            beams.push(beam);

            let free = free_ore_units(cargo);
            let ore_this_shot = miner
                .yield_per_pulse
                .min(*asteroid_ore_remaining)
                .min(free)
                .floor();
            if ore_this_shot >= 1.0 && cargo.add(&ORE_CARGO, ore_this_shot).is_ok() {
                *asteroid_ore_remaining = (*asteroid_ore_remaining - ore_this_shot).max(0.0);
                total_added += ore_this_shot;
            }
        } else {
            // Keep charge capped at ready while out of range.
            inventory.hardpoints[hp_index].charge = charge_target;
        }
    }
    (beams, total_added)
}

/// Helper to emit an `OreMined` event safely into `SimulationEvents`.
pub(crate) fn emit_ore_mined(
    world: &mut World,
    miner: Entity,
    asteroid_id: usize,
    sector: u32,
    quantity: f32,
) {
    if quantity <= 0.0 {
        return;
    }
    if let Some(mut events) = world.get_resource_mut::<SimulationEvents>() {
        events.items.push(SimulationEvent::OreMined {
            miner,
            asteroid_id,
            sector,
            quantity,
        });
    }
}

/// Helper to satisfy `SectorBounds` re-use in tests.
pub fn default_sector_bounds() -> Vec3 {
    SectorBounds::default().half_extents
}

/// Helper to step simple straight-line miner motion toward `target_pos`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_miner_kinematics(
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

/// Compute mining config check helper.
pub fn default_step_dt() -> f32 {
    SimulationConfig::default().fixed_delta_seconds
}
