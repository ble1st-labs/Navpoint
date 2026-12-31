//! The 22 ship classes built from their models (`docs/ship-stats.md`).
//!
//! The geometry comes from [`crate::ship_model_data`], hull, cargo and shield
//! values from [`SHIP_STATS`], reactors from [`SHIP_REACTORS`].  Written out
//! here are only the handling values and the rules that turn the size of a
//! ship into mounts, slots and standard equipment.  The four older classes
//! stay in [`crate::definitions`].

use bevy_math::Vec3;

use crate::containers::{
    AMBOSS_RIG, ContainerRig, LARGE_CONTAINER_VOLUME, Projector, SMALL_CONTAINER_VOLUME,
};
use crate::definitions::*;
use crate::reactor::{REACTOR_MODULES, SHIP_REACTORS, ShipReactor};
use crate::ship_model_data as data;
use crate::ship_stats::{SHIP_STATS, ShipSize, ShipStats};
use crate::weapon_catalog::{CATALOG_MODULES, TURRET_PULSE_M_MODULE};

/// How a weapon socket of a model is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketKind {
    /// Fires straight ahead.
    Fixed,
    Turret,
    /// Missile launcher that turns on its deck.
    Launcher,
    /// Missile pod on a flank, pointing forward.
    Pod,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Socket {
    /// Stable hardpoint ID, unique over all classes.
    pub id: &'static str,
    pub kind: SocketKind,
    pub at: Vec3,
}

/// The escape capsule a ship carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capsule {
    Cockpit,
    Medium,
    Large,
}

/// What a ship model fixes about its class.  Coordinates are ship-local
/// (+Y up, -Z forward).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipModel {
    pub asset_id: &'static str,
    /// Bounds of the hull model.
    pub min: Vec3,
    pub max: Vec3,
    /// Bounds with the outer containers in their berths.
    pub reach_min: Vec3,
    pub reach_max: Vec3,
    pub sockets: &'static [Socket],
    /// Boxes its own weapons cannot fire through; no mount lies inside one.
    pub hull: &'static [LocalAabb],
    /// Boxes its own tractor beams cannot pass; no projector lies inside one.
    pub beam_hull: &'static [LocalAabb],
    /// `(z, radius)` of the collision spheres.
    pub spheres: &'static [(f32, f32)],
    /// Centres of the containers in their berths.
    pub berths: &'static [Vec3],
    pub large_containers: bool,
    /// Berths in the flanks rather than under the belly.
    pub side_berths: bool,
    pub projectors: &'static [Projector],
    pub airlocks: &'static [Vec3],
    pub capsule: Capsule,
    /// Height of the landing gear below the origin, `0` without gear.
    pub ground: f32,
}

impl ShipModel {
    /// Half width of everything the hull carries.
    pub const fn half_beam(&self) -> f32 {
        larger(-self.reach_min.x, self.reach_max.x)
    }

    /// Ships of size S dock inside bays, larger ones outside at a quay or arm.
    pub const fn fits_a_bay(&self) -> bool {
        small(stats(self.asset_id).size)
    }
}

/// What a class has beyond its model and the tables.
#[derive(Debug, Clone, Copy)]
struct Handling {
    /// Top speed and yaw rate; the other flight values follow from them.
    speed: f32,
    turn: f32,
    shield_regen: f32,
    shield_delay: f32,
    /// So many of the first turrets also take large weapons.
    large_turrets: usize,
    /// Turrets that only take point defence.
    point_defense: bool,
    /// Distant containers the tractor beams hold at once.
    holds: usize,
    /// Mass of one unit of cargo volume.
    density: f32,
}

const fn handling(
    speed: f32,
    turn: f32,
    shield_regen: f32,
    shield_delay: f32,
    holds: usize,
) -> Handling {
    Handling {
        speed,
        turn,
        shield_regen,
        shield_delay,
        large_turrets: 0,
        point_defense: false,
        holds,
        density: 1.0,
    }
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut index = 0;
    while index < a.len() {
        if a[index] != b[index] {
            return false;
        }
        index += 1;
    }
    true
}

const fn stats(asset_id: &str) -> &'static ShipStats {
    let mut index = 0;
    while !same(SHIP_STATS[index].asset_id, asset_id) {
        index += 1;
    }
    &SHIP_STATS[index]
}

const fn reactors(asset_id: &str) -> &'static ShipReactor {
    let mut index = 0;
    while !same(SHIP_REACTORS[index].asset_id, asset_id) {
        index += 1;
    }
    &SHIP_REACTORS[index]
}

const fn small(size: ShipSize) -> bool {
    matches!(size, ShipSize::Small)
}

const fn big(size: ShipSize) -> bool {
    !matches!(size, ShipSize::Small | ShipSize::Medium)
}

// ---------------------------------------------------------------------------
// Flight
// ---------------------------------------------------------------------------

const fn rounded(value: f32, step: f32) -> f32 {
    (value / step + 0.5) as i32 as f32 * step
}

const fn flight(size: ShipSize, handling: Handling) -> FlightDefinition {
    FlightDefinition {
        acceleration: rounded(handling.speed * 1.45, 10.0),
        max_speed: handling.speed,
        brake_deceleration: handling.speed * 0.5,
        brake_input_deceleration: handling.speed * 1.5,
        turn_speed: handling.turn,
        pitch_speed: rounded(handling.turn * 0.7, 0.05),
        max_pitch: match size {
            ShipSize::Small => 1.2,
            ShipSize::Medium => 1.05,
            ShipSize::Large => 0.95,
            ShipSize::ExtraLarge => 0.85,
            ShipSize::Huge => 0.75,
        },
    }
}

// ---------------------------------------------------------------------------
// Weapon mounts
// ---------------------------------------------------------------------------

/// Missile and torpedo launchers of one size or two; mine layers are not
/// missiles.
static LAUNCHERS_S: &[&str] = &[
    "weapon.swarm.base.s",
    "weapon.swarm.hunter.s",
    "weapon.swarm.area.s",
    "weapon.swarm.dense.s",
    "weapon.missile.base.s",
    "weapon.missile.tracker.s",
    "weapon.missile.breaker.s",
    "weapon.missile.hardened.s",
];
static LAUNCHERS_SM: &[&str] = &[
    "weapon.swarm.base.s",
    "weapon.swarm.hunter.s",
    "weapon.swarm.area.s",
    "weapon.swarm.dense.s",
    "weapon.missile.base.s",
    "weapon.missile.tracker.s",
    "weapon.missile.breaker.s",
    "weapon.missile.hardened.s",
    "weapon.swarm.base.m",
    "weapon.swarm.hunter.m",
    "weapon.swarm.area.m",
    "weapon.swarm.dense.m",
    "weapon.missile.base.m",
    "weapon.missile.tracker.m",
    "weapon.missile.breaker.m",
    "weapon.missile.hardened.m",
];
static LAUNCHERS_M: &[&str] = &[
    "weapon.swarm.base.m",
    "weapon.swarm.hunter.m",
    "weapon.swarm.area.m",
    "weapon.swarm.dense.m",
    "weapon.missile.base.m",
    "weapon.missile.tracker.m",
    "weapon.missile.breaker.m",
    "weapon.missile.hardened.m",
];
static POINT_DEFENSE_M: &[&str] = &[
    "weapon.point_defense.base.m",
    "weapon.point_defense.laser.m",
    "weapon.point_defense.flak.m",
    "weapon.point_defense.close.m",
];

const fn mount_sizes(size: ShipSize) -> &'static [ModuleSize] {
    match size {
        ShipSize::Small => SMALL_ONLY,
        ShipSize::Medium => SMALL_MEDIUM,
        _ => MEDIUM_ONLY,
    }
}

const fn turret_speed(size: ShipSize) -> f32 {
    match size {
        ShipSize::Small => 2.0,
        ShipSize::Medium => 1.5,
        ShipSize::Large => 1.0,
        ShipSize::ExtraLarge => 0.8,
        ShipSize::Huge => 0.7,
    }
}

/// The mount of `socket`; `turret` counts the turrets before it.
const fn mount(
    size: ShipSize,
    handling: Handling,
    socket: Socket,
    turret: usize,
) -> HardpointDefinition {
    let rotating = matches!(socket.kind, SocketKind::Turret | SocketKind::Launcher);
    let turret_socket = matches!(socket.kind, SocketKind::Turret);
    let large = turret_socket && turret < handling.large_turrets;
    let point_defense = turret_socket && handling.point_defense;
    let missile = matches!(socket.kind, SocketKind::Launcher | SocketKind::Pod);
    HardpointDefinition {
        id: socket.id,
        hardpoint_type: if rotating {
            HardpointType::RotatingTurret
        } else {
            HardpointType::FixedForward
        },
        local_position: socket.at,
        local_direction: Vec3::NEG_Z,
        local_up: Vec3::Y,
        accepted_module_types: if point_defense {
            DEFENSE_TYPES
        } else if turret_socket {
            WEAPON_OR_DEFENSE_TYPES
        } else {
            WEAPON_TYPES
        },
        accepted_sizes: if large {
            MEDIUM_LARGE
        } else if point_defense {
            MEDIUM_ONLY
        } else {
            mount_sizes(size)
        },
        accepted_weapon_ids: if point_defense {
            POINT_DEFENSE_M
        } else if !missile {
            NO_WEAPON_IDS
        } else {
            match size {
                ShipSize::Small => LAUNCHERS_S,
                ShipSize::Medium => LAUNCHERS_SM,
                _ => LAUNCHERS_M,
            }
        },
        firing_arc: if rotating {
            FiringArc {
                min_range: if big(size) { 5.0 } else { 2.0 },
                max_range: if small(size) { 425.0 } else { 400.0 },
                yaw_half_angle: core::f32::consts::PI,
                pitch_half_angle: 1.1,
                min_pitch: Some(-SHIP_TURRET_DEPRESSION),
            }
        } else {
            FiringArc {
                min_range: 0.0,
                max_range: 550.0,
                yaw_half_angle: 0.08,
                pitch_half_angle: 0.08,
                min_pitch: None,
            }
        },
        rotation_speed: if rotating { turret_speed(size) } else { 0.0 },
        aim_tolerance: if rotating { 0.035 } else { 0.0 },
        weapon: match socket.kind {
            SocketKind::Turret => Some(&TURRET_PULSE_WEAPON),
            SocketKind::Fixed => Some(&FIXED_PULSE_WEAPON),
            SocketKind::Launcher | SocketKind::Pod => None,
        },
    }
}

const fn mounts<const N: usize>(model: ShipModel, handling: Handling) -> [HardpointDefinition; N] {
    let size = stats(model.asset_id).size;
    let mut out = [mount(size, handling, model.sockets[0], 0); N];
    let mut turrets = 0;
    let mut index = 0;
    while index < N {
        let socket = model.sockets[index];
        out[index] = mount(size, handling, socket, turrets);
        if matches!(socket.kind, SocketKind::Turret) {
            turrets += 1;
        }
        index += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// Internal slots
// ---------------------------------------------------------------------------

/// Slot IDs of one class: engine, four reactors, capacitor, cargo, repair,
/// production.
type SlotIds = [&'static str; 9];

const fn slot_count(model: ShipModel) -> usize {
    let extra = if big(stats(model.asset_id).size) {
        2
    } else {
        0
    };
    3 + reactors(model.asset_id).count as usize + extra
}

const fn slot(
    id: &'static str,
    accepted_module_types: &'static [ModuleType],
    accepted_sizes: &'static [ModuleSize],
) -> ModuleSlotDefinition {
    ModuleSlotDefinition {
        id,
        accepted_module_types,
        accepted_sizes,
    }
}

/// Engine, reactors, capacitor, cargo and from size L repair and production.
const fn slots<const N: usize>(model: ShipModel, ids: SlotIds) -> [ModuleSlotDefinition; N] {
    let size = stats(model.asset_id).size;
    let count = reactors(model.asset_id).count as usize;
    let engine = if small(size) {
        SMALL_MEDIUM
    } else {
        MEDIUM_LARGE
    };
    // The sizes are the level cap of the ship's reactors.
    let reactor = match size {
        ShipSize::Small => SMALL_ONLY,
        ShipSize::Medium => SMALL_MEDIUM,
        _ => ALL_SIZES,
    };
    let store = if big(size) {
        MEDIUM_LARGE
    } else {
        SMALL_MEDIUM
    };
    let mut out = [slot(ids[0], ENGINE_TYPES, engine); N];
    let mut index = 0;
    while index < count {
        out[1 + index] = slot(ids[1 + index], GENERATOR_TYPES, reactor);
        index += 1;
    }
    out[1 + count] = slot(ids[5], CAPACITOR_TYPES, store);
    out[2 + count] = slot(ids[6], CARGO_TYPES, engine);
    if big(size) {
        out[3 + count] = slot(ids[7], REPAIR_TYPES, MEDIUM_LARGE);
        out[4 + count] = slot(ids[8], PRODUCTION_TYPES, LARGE_ONLY);
    }
    out
}

// ---------------------------------------------------------------------------
// Standard equipment and cargo
// ---------------------------------------------------------------------------

const fn engine(size: ShipSize) -> &'static ModuleDefinition {
    match size {
        ShipSize::Small => &SCOUT_ENGINE_MODULE,
        ShipSize::Medium => &MINER_ENGINE_MODULE,
        _ => &HAULER_ENGINE_MODULE,
    }
}

const fn capacitor(size: ShipSize) -> &'static ModuleDefinition {
    match size {
        ShipSize::Small => &SCOUT_CAPACITOR_MODULE,
        ShipSize::Medium => &MINER_CAPACITOR_MODULE,
        _ => &HAULER_CAPACITOR_MODULE,
    }
}

const fn cargo_module(size: ShipSize) -> &'static ModuleDefinition {
    match size {
        ShipSize::Small => &SCOUT_CARGO_MODULE,
        ShipSize::Medium => &CARGO_MODULE,
        _ => &HAULER_CARGO_MODULE,
    }
}

/// Hull hold and containers together.
const fn total_volume(model: ShipModel) -> f32 {
    let each = if model.large_containers {
        LARGE_CONTAINER_VOLUME
    } else {
        SMALL_CONTAINER_VOLUME
    };
    stats(model.asset_id).cargo_hull_volume + each * model.berths.len() as f32
}

/// Whether the standard cargo module is fitted: not where the whole hold is
/// smaller than the module, as on the small fighters.
const fn has_cargo_module(model: ShipModel) -> bool {
    total_volume(model) >= cargo_module(stats(model.asset_id).size).cargo_volume_capacity
}

/// Capacity of the class without the cargo module.
const fn class_cargo(model: ShipModel, handling: Handling) -> CargoCapacity {
    let fitted = if has_cargo_module(model) {
        cargo_module(stats(model.asset_id).size).cargo_volume_capacity
    } else {
        0.0
    };
    let volume = total_volume(model) - fitted;
    CargoCapacity {
        volume,
        mass: volume * handling.density,
    }
}

const fn catalog_module(id: &str) -> &'static ModuleDefinition {
    let mut index = 0;
    while !same(CATALOG_MODULES[index].id, id) {
        index += 1;
    }
    &CATALOG_MODULES[index]
}

/// The weapon a mount comes with.
const fn standard_weapon(
    size: ShipSize,
    handling: Handling,
    socket: Socket,
) -> &'static ModuleDefinition {
    match socket.kind {
        SocketKind::Turret if handling.point_defense => {
            catalog_module("module.point_defense.base.m")
        }
        SocketKind::Turret if big(size) => &TURRET_PULSE_M_MODULE,
        SocketKind::Turret => &TURRET_WEAPON_MODULE,
        SocketKind::Fixed if small(size) => &SCOUT_FIXED_WEAPON_MODULE,
        SocketKind::Fixed if big(size) => catalog_module("module.pulse_laser.base.m"),
        SocketKind::Fixed => &FIXED_WEAPON_MODULE,
        SocketKind::Launcher | SocketKind::Pod if small(size) => {
            catalog_module("module.missile.base.s")
        }
        SocketKind::Launcher | SocketKind::Pod => catalog_module("module.missile.base.m"),
    }
}

const fn loadout_count(model: ShipModel) -> usize {
    let cargo = if has_cargo_module(model) { 1 } else { 0 };
    2 + reactors(model.asset_id).count as usize + cargo + model.sockets.len()
}

const fn internal(module: &'static ModuleDefinition, index: usize) -> StandardLoadoutEntry {
    StandardLoadoutEntry {
        module,
        slot: ModuleSlot::Internal(index),
        active: true,
    }
}

/// Every internal slot but repair and production, and a weapon on every mount.
const fn loadout<const N: usize>(
    model: ShipModel,
    handling: Handling,
) -> [StandardLoadoutEntry; N] {
    let size = stats(model.asset_id).size;
    let ship = reactors(model.asset_id);
    let count = ship.count as usize;
    // Standard reactors come first in the list, level 1 at its start.
    let reactor = &REACTOR_MODULES[ship.level as usize - 1];
    let mut out = [internal(engine(size), 0); N];
    let mut next = 1;
    while next <= count {
        out[next] = internal(reactor, next);
        next += 1;
    }
    out[next] = internal(capacitor(size), count + 1);
    next += 1;
    if has_cargo_module(model) {
        out[next] = internal(cargo_module(size), count + 2);
        next += 1;
    }
    let mut index = 0;
    while index < model.sockets.len() {
        out[next + index] = StandardLoadoutEntry {
            module: standard_weapon(size, handling, model.sockets[index]),
            slot: ModuleSlot::Hardpoint(index),
            active: false,
        };
        index += 1;
    }
    out
}

const fn class(
    id: ShipClassId,
    model: ShipModel,
    handling: Handling,
    hardpoint_definitions: &'static [HardpointDefinition],
    internal_slots: &'static [ModuleSlotDefinition],
    standard_loadout: &'static [StandardLoadoutEntry],
) -> ShipClassDefinition {
    let stats = stats(model.asset_id);
    let size = stats.size;
    let mass_dry = rounded(stats.hull_max * 1.45, 10.0);
    let mut reference_mass = mass_dry;
    let mut index = 0;
    while index < standard_loadout.len() {
        reference_mass += standard_loadout[index].module.mass;
        index += 1;
    }
    ShipClassDefinition {
        id,
        name: stats.name,
        hull_max: stats.hull_max,
        mass_dry,
        reference_mass,
        cargo_capacity: class_cargo(model, handling),
        energy_capacity: match size {
            ShipSize::Small => 80.0,
            ShipSize::Medium => 120.0,
            _ => 240.0,
        },
        energy_production: match size {
            ShipSize::Small | ShipSize::Medium => 60.0,
            _ => 80.0,
        },
        flight: flight(size, handling),
        engine_definition: match size {
            ShipSize::Small => EngineDefinition::SCOUT,
            ShipSize::Medium => EngineDefinition::MINER,
            _ => EngineDefinition::HAULER,
        },
        shield: ShieldDefinition {
            max_shield: stats.shield_max,
            regen_rate: handling.shield_regen,
            energy_per_shield: 0.5,
            regen_delay_seconds: handling.shield_delay,
            collapse_extra_delay_seconds: 3.0,
        },
        self_occlusion_boxes: model.hull,
        hardpoint_definitions,
        internal_slots,
        standard_loadout,
    }
}

// ---------------------------------------------------------------------------
// Container rigs
// ---------------------------------------------------------------------------

/// The large models sit this far below the centre of their container.
const LARGE_ORIGIN: f32 = 1.15;

const fn larger(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// Berths as the rig counts them: where the container model's origin is.
const fn berths<const N: usize>(model: ShipModel) -> [Vec3; N] {
    let drop = if model.large_containers {
        LARGE_ORIGIN
    } else {
        0.0
    };
    let mut out = [Vec3::ZERO; N];
    let mut index = 0;
    while index < N {
        let at = model.berths[index];
        out[index] = Vec3::new(at.x, at.y - drop, at.z);
        index += 1;
    }
    out
}

const fn rig(
    model: ShipModel,
    holds: usize,
    berths: &'static [Vec3],
    occluders: &'static [&'static [LocalAabb]],
) -> ContainerRig {
    let half_x = larger(-model.min.x, model.max.x);
    let half_z = larger(-model.min.z, model.max.z);
    let (volume, box_half) = if model.large_containers {
        (LARGE_CONTAINER_VOLUME, Vec3::new(5.8, 6.15, 12.0))
    } else {
        (SMALL_CONTAINER_VOLUME, Vec3::new(2.0, 1.8, 4.0))
    };
    // Fetched containers pass outboard of the flanks or below the belly.
    let (hull, gap) = if model.side_berths {
        let outboard = larger(half_x - larger(-berths[0].x, berths[0].x), 0.0);
        (
            Vec3::new(half_x, larger(-model.min.y, model.max.y), half_z),
            outboard + box_half.x + 8.0,
        )
    } else {
        let below = larger(-model.min.y + berths[0].y, 0.0);
        (
            Vec3::new(half_x, -model.min.y, half_z),
            below + box_half.y + 4.0,
        )
    };
    ContainerRig {
        berths,
        volume,
        side: model.side_berths,
        hold_gap: larger(gap, 9.0),
        hull,
        holds,
        occluders,
        projectors: model.projectors,
    }
}

/// A ship built for small containers carries a large one under its belly, a
/// ship with four places or more two of them.
const fn hitch_count(model: ShipModel) -> usize {
    if model.berths.len() >= 4 { 2 } else { 1 }
}

const fn hitch_berths<const N: usize>(model: ShipModel) -> [Vec3; N] {
    let y = model.reach_min.y - 7.9;
    let mut out = [Vec3::new(0.0, y, (model.min.z + model.max.z) * 0.5); N];
    if N == 2 {
        out[0].z -= 14.0;
        out[1].z += 14.0;
    }
    out
}

const fn hitch(model: ShipModel, berths: &'static [Vec3], base: ContainerRig) -> ContainerRig {
    ContainerRig {
        berths,
        volume: LARGE_CONTAINER_VOLUME,
        side: false,
        hold_gap: 10.0,
        // Fetched containers pass below this box.
        hull: Vec3::new(
            larger(-model.min.x, model.max.x) + 6.0,
            -berths[0].y - 1.0,
            larger(-model.min.z, model.max.z),
        ),
        ..base
    }
}

// ---------------------------------------------------------------------------
// The classes
// ---------------------------------------------------------------------------

macro_rules! fleet {
    ($($module:ident = $variant:ident, $model:ident: $handling:expr;)*) => {
        $(
            pub(crate) mod $module {
                use super::*;

                const HANDLING: Handling = $handling;
                static MOUNTS: [HardpointDefinition; data::$model.sockets.len()] =
                    mounts(data::$model, HANDLING);
                static SLOTS: [ModuleSlotDefinition; slot_count(data::$model)] = slots(
                    data::$model,
                    [
                        concat!(stringify!($module), "_engine_bay"),
                        concat!(stringify!($module), "_generator_bay"),
                        concat!(stringify!($module), "_generator_bay_2"),
                        concat!(stringify!($module), "_generator_bay_3"),
                        concat!(stringify!($module), "_generator_bay_4"),
                        concat!(stringify!($module), "_capacitor_bay"),
                        concat!(stringify!($module), "_cargo_bay"),
                        concat!(stringify!($module), "_repair_bay"),
                        concat!(stringify!($module), "_production_bay"),
                    ],
                );
                static LOADOUT: [StandardLoadoutEntry; loadout_count(data::$model)] =
                    loadout(data::$model, HANDLING);
                pub(crate) static CLASS: ShipClassDefinition = class(
                    ShipClassId::$variant,
                    data::$model,
                    HANDLING,
                    &MOUNTS,
                    &SLOTS,
                    &LOADOUT,
                );

                static BERTHS: [Vec3; data::$model.berths.len()] = berths(data::$model);
                static HITCH_BERTHS: [Vec3; hitch_count(data::$model)] =
                    hitch_berths(data::$model);
                pub(crate) static RIG: ContainerRig = rig(
                    data::$model,
                    HANDLING.holds,
                    &BERTHS,
                    &[data::$model.beam_hull],
                );
                pub(crate) static HITCH: ContainerRig = hitch(
                    data::$model,
                    &HITCH_BERTHS,
                    rig(
                        data::$model,
                        HANDLING.holds,
                        &BERTHS,
                        &[data::$model.beam_hull],
                    ),
                );
            }
        )*

        /// The containers a ship of a model class comes with.
        pub(crate) const fn native_rig(id: ShipClassId) -> Option<&'static ContainerRig> {
            match id {
                $(
                    // The Amboss was rigged by hand, before it could be flown.
                    ShipClassId::$variant if matches!(id, ShipClassId::Amboss) => {
                        Some(&AMBOSS_RIG)
                    }
                    ShipClassId::$variant => Some(&$module::RIG),
                )*
                ShipClassId::Standard
                | ShipClassId::Scout
                | ShipClassId::Hauler
                | ShipClassId::Miner => None,
            }
        }

        /// Where a ship built for small containers carries a large one.
        pub(crate) const fn hitch_rig(id: ShipClassId) -> Option<&'static ContainerRig> {
            match id {
                $(ShipClassId::$variant if !data::$model.large_containers => Some(&$module::HITCH),)*
                _ => None,
            }
        }

        /// The model behind a class; `None` for the four hand written ones.
        pub const fn model_of(id: ShipClassId) -> Option<&'static ShipModel> {
            match id {
                $(ShipClassId::$variant => Some(&data::$model),)*
                ShipClassId::Standard
                | ShipClassId::Scout
                | ShipClassId::Hauler
                | ShipClassId::Miner => None,
            }
        }
    };
}

#[rustfmt::skip]
fleet! {
    meridian = Meridian, MERIDIAN: handling(250.0, 1.7, 35.0, 5.5, 2);
    passat = Passat, PASSAT: handling(310.0, 2.1, 30.0, 4.5, 1);
    horizont = Horizont, HORIZONT: Handling { large_turrets: 3, ..handling(230.0, 1.2, 60.0, 6.0, 3) };
    depesche = Depesche, DEPESCHE: handling(420.0, 3.0, 18.0, 3.0, 1);
    kogge = Kogge, KOGGE: handling(230.0, 1.5, 32.0, 5.5, 2);
    galeone = Galeone, GALEONE: Handling { large_turrets: 2, ..handling(200.0, 1.1, 50.0, 6.5, 4) };
    maulwurf = Maulwurf, MAULWURF: Handling { density: 2.0, ..handling(270.0, 2.5, 18.0, 3.0, 1) };
    sperber = Sperber, SPERBER: handling(420.0, 3.4, 16.0, 3.0, 1);
    hornisse = Hornisse, HORNISSE: handling(330.0, 2.4, 22.0, 4.0, 1);
    seeadler = Seeadler, SEEADLER: Handling { large_turrets: 4, ..handling(180.0, 0.8, 90.0, 7.5, 3) };
    horst = Horst, HORST: Handling { large_turrets: 6, ..handling(120.0, 0.4, 120.0, 8.5, 4) };
    amboss = Amboss, AMBOSS: handling(200.0, 1.3, 35.0, 5.5, 2);
    zisterne = Zisterne, ZISTERNE: Handling { large_turrets: 2, ..handling(180.0, 1.0, 45.0, 6.5, 2) };
    schwalbe = Schwalbe, SCHWALBE: handling(350.0, 2.8, 16.0, 3.0, 1);
    kranich = Kranich, KRANICH: handling(270.0, 1.7, 30.0, 5.5, 1);
    albatros = Albatros, ALBATROS: Handling { large_turrets: 2, ..handling(210.0, 1.2, 50.0, 6.5, 2) };
    storch = Storch, STORCH: handling(360.0, 2.9, 22.0, 3.0, 2);
    biber = Biber, BIBER: handling(230.0, 2.0, 30.0, 5.5, 4);
    habicht = Habicht, HABICHT: handling(370.0, 3.1, 24.0, 3.0, 1);
    pelikan = Pelikan, PELIKAN: handling(240.0, 1.6, 30.0, 5.5, 1);
    libelle = Libelle, LIBELLE: handling(290.0, 2.6, 16.0, 3.0, 1);
    polier = Polier, POLIER: Handling { point_defense: true, ..handling(130.0, 0.5, 80.0, 6.5, 4) };
}
