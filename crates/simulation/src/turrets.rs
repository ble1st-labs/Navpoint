//! Deterministic, explicit-target weapon solving for ships and stations.
//!
//! The solver fires at the target it is given; who chooses it stands in
//! [`crate::fire_control`].  [`resolve_volley`] then turns every shot into an
//! instant hit, a projectile, a mine, a beam or a point defense hit.  A mount charges only from its prioritized `EnergyState`
//! allocation; firing consumes the local stored charge, never a second raw
//! capacitor draw.  All directions stored by mounts are owner-local.
//!
//! Pure arc/geometry solving lives in [`crate::weapon_geometry`] so the
//! combat geometry rules remain independently testable without ECS.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::accuracy;
use crate::beams::{self, has_running_beam};
use crate::definitions::{
    EnergyPriority, HardpointDefinition, LocalAabb, WeaponDefinition, validate_hardpoint_rest,
};
use crate::effects::{apply_effect, shield_is_off, turrets_are_off};
use crate::energy::{ConsumerId, ConsumerState, EnergyConsumerRequest, EnergyState};
use crate::fire_control::{FireControl, fire_control, mount_view, record_attack, turret_mode};
use crate::hardpoints::{
    HardpointInstance, StationDefense, hardpoint_frame_basis, hardpoint_to_ship_direction,
    local_to_world_direction, ship_to_hardpoint_direction, world_to_local_direction,
};
use crate::installation::{Installation, installation_frame, stations_in};
use crate::mining::{Asteroid, asteroid_surface_point};
use crate::modules::ModuleInventory;
use crate::projectiles::{self, Projectile};
use crate::shields::ShieldState;
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::weapon_geometry::{
    aim_within_tolerance, angle_between, clamp_direction_to_arc, direction_occluded_by_self,
    energy_boundary_tolerance, occlusion_origin_local, range_within_arc, rotate_towards_in_arc,
    time_boundary_tolerance,
};
use crate::weapons::{Delivery, WeaponEffect, WeaponFamily};
use crate::{DockedTo, Heading, Position};

/// Common mutable view used by the ship and station solvers.
pub trait WeaponState {
    fn weapon_target(&self) -> Option<Entity>;
    fn weapon_enabled(&self) -> bool;
    fn weapon_triggered(&self) -> bool;
    fn weapon_aim_direction(&self) -> Vec3;
    fn set_weapon_aim_direction(&mut self, direction: Vec3);
    fn weapon_charge(&self) -> f32;
    fn set_weapon_charge(&mut self, charge: f32);
    fn weapon_cooldown(&self) -> f32;
    fn set_weapon_cooldown(&mut self, cooldown: f32);
    fn weapon_ammo(&self) -> u32;
    fn set_weapon_ammo(&mut self, ammo: u32);
}

impl WeaponState for crate::hardpoints::HardpointInstance {
    fn weapon_target(&self) -> Option<Entity> {
        self.target
    }

    fn weapon_enabled(&self) -> bool {
        self.enabled
    }

    fn weapon_triggered(&self) -> bool {
        self.triggered
    }

    fn weapon_aim_direction(&self) -> Vec3 {
        self.aim_direction
    }

    fn set_weapon_aim_direction(&mut self, direction: Vec3) {
        self.aim_direction = direction;
    }

    fn weapon_charge(&self) -> f32 {
        self.charge
    }

    fn set_weapon_charge(&mut self, charge: f32) {
        self.charge = charge;
    }

    fn weapon_cooldown(&self) -> f32 {
        self.cooldown_remaining
    }

    fn set_weapon_cooldown(&mut self, cooldown: f32) {
        self.cooldown_remaining = cooldown;
    }

    fn weapon_ammo(&self) -> u32 {
        self.ammo
    }

    fn set_weapon_ammo(&mut self, ammo: u32) {
        self.ammo = ammo;
    }
}

impl WeaponState for StationDefense {
    fn weapon_target(&self) -> Option<Entity> {
        self.target
    }

    fn weapon_enabled(&self) -> bool {
        self.enabled
    }

    fn weapon_triggered(&self) -> bool {
        self.triggered
    }

    fn weapon_aim_direction(&self) -> Vec3 {
        self.aim_direction
    }

    fn set_weapon_aim_direction(&mut self, direction: Vec3) {
        self.aim_direction = direction;
    }

    fn weapon_charge(&self) -> f32 {
        self.charge
    }

    fn set_weapon_charge(&mut self, charge: f32) {
        self.charge = charge;
    }

    fn weapon_cooldown(&self) -> f32 {
        self.cooldown_remaining
    }

    fn set_weapon_cooldown(&mut self, cooldown: f32) {
        self.cooldown_remaining = cooldown;
    }

    fn weapon_ammo(&self) -> u32 {
        self.ammo
    }

    fn set_weapon_ammo(&mut self, ammo: u32) {
        self.ammo = ammo;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponError {
    UnknownHardpoint,
    UnknownWeapon,
    UnsupportedOwner,
    InvalidTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSource {
    Ship,
    Station,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingShot {
    pub source: WeaponSource,
    pub owner: Entity,
    pub hardpoint_index: usize,
    pub target: Entity,
    pub weapon_id: &'static str,
    /// The weapon that fired: damage type, delivery and effect.
    pub weapon: &'static WeaponDefinition,
    /// Damage before the factors of damage type and variant, see
    /// [`apply_volley`].
    pub damage: f32,
    pub muzzle_position: Vec3,
    /// Current world firing direction.  Fixed mounts use owner forward;
    /// rotating mounts use their simulated local aim direction.
    pub direction: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireBlockReason {
    ModuleInactive,
    Disabled,
    NotTriggered,
    NoTarget,
    Docked,
    NoAmmo,
    InvalidTarget,
    OutOfRange,
    OutsideArc,
    AimTolerance,
    SelfOccluded,
    Cooldown,
    InsufficientCharge,
    InvalidWeapon,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeaponStep {
    pub shot: Option<PendingShot>,
    pub blocked: Option<FireBlockReason>,
    pub distance: Option<f32>,
    /// Error against the original, unclamped desired direction.  Fixed
    /// mounts deliberately leave this as `None` and do not use aim tolerance.
    pub aim_error: Option<f32>,
}

impl WeaponStep {
    fn blocked(reason: FireBlockReason) -> Self {
        Self {
            shot: None,
            blocked: Some(reason),
            distance: None,
            aim_error: None,
        }
    }
}

/// Input snapshot for one mount.  Keeping this explicit makes the solver
/// useful for headless tests as well as the ECS step.
pub struct WeaponContext {
    pub source: WeaponSource,
    pub owner: Entity,
    pub hardpoint_index: usize,
    pub owner_position: Vec3,
    pub heading: Heading,
    pub definition: &'static HardpointDefinition,
    pub weapon: &'static WeaponDefinition,
    pub module_active: bool,
    pub owner_docked: bool,
    pub target_position: Option<Vec3>,
    pub target_damageable: bool,
    pub self_occlusion_boxes: &'static [LocalAabb],
    pub fixed_delta_seconds: f32,
}

impl WeaponContext {
    /// Whether a shot uses up a round: ship weapons with ammunition only.
    fn uses_magazine(&self) -> bool {
        self.source == WeaponSource::Ship && self.weapon.uses_ammo()
    }
}

/// Append-only combat/station events.  This is separate from the legacy
/// exhaustive `SimulationEvent` enum so existing game match statements stay
/// source-compatible; callers can clear it explicitly just like the old log.
#[derive(Debug, Clone, PartialEq)]
pub enum CombatEvent {
    WeaponFired {
        shot: PendingShot,
    },
    /// A fired shot that goes past its target, a ship.  Follows its
    /// `WeaponFired`; `end` is where its line leaves off, clear of the hull.
    ShotMissed {
        owner: Entity,
        hardpoint_index: usize,
        target: Entity,
        weapon: &'static WeaponDefinition,
        end: Vec3,
    },
    ShieldDamaged {
        target: Entity,
        requested_damage: f32,
        absorbed_damage: f32,
        shield_remaining: f32,
        collapsed: bool,
    },
    HullDamaged {
        target: Entity,
        requested_damage: f32,
        applied_damage: f32,
        hull_remaining: f32,
    },
    /// A station with turrets now counts `ship` as hostile: it was shot.
    StationHostile {
        station: Entity,
        ship: Entity,
    },
    RepairApplied {
        station: Entity,
        ship: Entity,
        hull_repaired: f32,
        module_hull_repaired: f32,
    },
    ProductionStarted {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    ProductionCompleted {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    ProductionOutputPending {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    ProductionOutputDelivered {
        station: Entity,
        module_instance_id: u64,
        recipe: &'static str,
    },
    /// A mine now lies at `position`.
    MineLaid {
        owner: Entity,
        weapon: &'static WeaponDefinition,
        position: Vec3,
    },
    /// A projectile or mine struck or went off; `target` is `None` for rock.
    ProjectileImpact {
        weapon: &'static WeaponDefinition,
        owner: Entity,
        target: Option<Entity>,
        position: Vec3,
    },
    /// Point defense shot a projectile or mine down.
    ProjectileIntercepted {
        weapon: &'static WeaponDefinition,
        by: Entity,
        position: Vec3,
    },
    /// A decoy drew a homing projectile off its target.
    ProjectileDecoyed {
        weapon: &'static WeaponDefinition,
        position: Vec3,
    },
    /// A point defense shot, from its muzzle to the projectile it aimed at.
    PointDefenseFired {
        owner: Entity,
        hardpoint_index: usize,
        weapon: &'static WeaponDefinition,
        from: Vec3,
        to: Vec3,
    },
    /// A lasting effect started on `target`.
    EffectApplied {
        target: Entity,
        effect: WeaponEffect,
        seconds: f32,
    },
}

pub type WeaponEvent = CombatEvent;
pub type StationEvent = CombatEvent;

#[derive(Resource, Debug, Default)]
pub struct CombatEvents {
    pub items: Vec<CombatEvent>,
}

impl CombatEvents {
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Drain events in emission order.  Until this explicit ownership transfer
    /// (or `clear`) the stream remains append-only; steps never drop old events.
    pub fn drain(&mut self) -> std::vec::Drain<'_, CombatEvent> {
        self.items.drain(..)
    }
}

pub fn push_combat_event(world: &mut World, event: CombatEvent) {
    world.init_resource::<CombatEvents>();
    world.resource_mut::<CombatEvents>().items.push(event);
}

fn valid_weapon(weapon: &WeaponDefinition) -> bool {
    [
        weapon.charge_time_seconds,
        weapon.cooldown_seconds,
        weapon.damage,
        weapon.charge_energy,
        weapon.shot_energy,
        weapon.required_charge_energy(),
        weapon.range,
    ]
    .iter()
    .all(|value| value.is_finite() && *value >= 0.0)
        && weapon.damage > 0.0
}

/// What kind of thing a mount is asked to deal with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetKind {
    /// A ship or station.
    Vessel,
    /// A projectile for point defense or an asteroid for a mining beam.
    Object,
    /// None yet: point defense charges ahead of time.
    Ahead,
}

fn basic_charge_gate<S: WeaponState>(
    state: &S,
    context: &WeaponContext,
    kind: TargetKind,
) -> Result<(), FireBlockReason> {
    if validate_hardpoint_rest(context.definition).is_err() {
        return Err(FireBlockReason::InvalidWeapon);
    }
    if !context.module_active {
        return Err(FireBlockReason::ModuleInactive);
    }
    if !state.weapon_enabled() {
        return Err(FireBlockReason::Disabled);
    }
    if !state.weapon_triggered() {
        return Err(FireBlockReason::NotTriggered);
    }
    if context.owner_docked {
        return Err(FireBlockReason::Docked);
    }
    // Station turrets and station defense are supplied without limit.
    if context.uses_magazine() && state.weapon_ammo() == 0 {
        return Err(FireBlockReason::NoAmmo);
    }
    if !valid_weapon(context.weapon) {
        return Err(FireBlockReason::InvalidWeapon);
    }
    // A mine is laid without a target.
    if kind == TargetKind::Ahead || context.weapon.delivery == Delivery::Mine {
        return Ok(());
    }
    let Some(target) = state.weapon_target() else {
        return Err(FireBlockReason::NoTarget);
    };
    if target == context.owner || context.target_position.is_none() {
        return Err(FireBlockReason::InvalidTarget);
    }
    // Destroyed or incoherent targets are not valid new charge/shot targets.
    // Already-collected volleys are handled separately by `apply_volley`.
    if !context.target_damageable {
        return Err(FireBlockReason::InvalidTarget);
    }
    if kind == TargetKind::Vessel && !context.weapon.targets_ships() {
        return Err(FireBlockReason::InvalidTarget);
    }
    Ok(())
}

/// Basic conditions for requesting charge.  Range, actual-target arc, aim
/// error, target hull, and cooldown are firing gates, not reasons to discard
/// already stored charge.  Thus a turret may finish charging while tracking
/// or cooling down, but cannot fire until every firing gate passes.
pub fn charge_request_for_state<S: WeaponState>(
    state: &S,
    context: &WeaponContext,
    consumer_id: ConsumerId,
    definition_order: usize,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    charge_request(
        state,
        context,
        TargetKind::Vessel,
        consumer_id,
        definition_order,
        fixed_delta_seconds,
    )
}

fn charge_request<S: WeaponState>(
    state: &S,
    context: &WeaponContext,
    kind: TargetKind,
    consumer_id: ConsumerId,
    definition_order: usize,
    fixed_delta_seconds: f32,
) -> Option<EnergyConsumerRequest> {
    if basic_charge_gate(state, context, kind).is_err()
        || !fixed_delta_seconds.is_finite()
        || fixed_delta_seconds <= 0.0
    {
        return None;
    }
    let required = context.weapon.required_charge_energy();
    let current = state.weapon_charge();
    if !required.is_finite()
        || required < 0.0
        || !current.is_finite()
        || current < 0.0
        || current >= required
        || required == 0.0
    {
        return None;
    }
    let remaining = required - current;
    let dt = fixed_delta_seconds;
    let nominal_rate = if context.weapon.charge_time_seconds > 0.0 {
        // This is charge_energy/charge_time for every current definition;
        // nonzero shot_energy is folded into the same allocation ledger.
        required / context.weapon.charge_time_seconds
    } else {
        remaining / dt
    };
    let nominal_energy = if context.weapon.charge_time_seconds > 0.0 {
        nominal_rate * dt
    } else {
        remaining
    };
    // At a exact fixed-step boundary, accumulated f32 additions can leave a
    // few-ulps remainder.  Request that remainder in this tick rather than
    // adding an extra tick.  The exact override keeps the capacitor ledger in
    // lockstep with the local charge store; partial allocations still advance
    // only by energy actually allocated.
    let tolerance = energy_boundary_tolerance(required, nominal_energy);
    let requested_energy = if remaining <= nominal_energy + tolerance {
        remaining
    } else {
        nominal_energy
    };
    let requested_rate = requested_energy / dt;
    if !requested_rate.is_finite()
        || requested_rate <= 0.0
        || !requested_energy.is_finite()
        || requested_energy <= 0.0
    {
        return None;
    }
    Some(
        EnergyConsumerRequest::new(
            consumer_id,
            EnergyPriority::WeaponsDefense,
            definition_order,
            requested_rate,
        )
        .with_exact_energy(requested_energy),
    )
}

/// Add exactly the energy allocated by `EnergyState` to a mount's local
/// store.  No capacitor mutation occurs here.
pub fn apply_allocated_charge<S: WeaponState>(
    state: &mut S,
    weapon: &WeaponDefinition,
    allocated_energy: f32,
) {
    if !allocated_energy.is_finite() || allocated_energy <= 0.0 {
        return;
    }
    let required = weapon.required_charge_energy();
    if !required.is_finite() || required <= 0.0 {
        state.set_weapon_charge(0.0);
        return;
    }
    let current = if state.weapon_charge().is_finite() {
        state.weapon_charge().max(0.0)
    } else {
        0.0
    };
    let remaining = (required - current).max(0.0);
    let next = (current + allocated_energy).min(required);
    // The request is capped to the exact remaining energy.  If that whole
    // remainder was allocated, assign the exact boundary even when the final
    // f32 addition rounds one ulp below it.  A partial allocation never gets
    // this snap and therefore cannot create charge from nothing.
    let reached = allocated_energy >= remaining || next >= required;
    state.set_weapon_charge(if reached { required } else { next });
}

fn target_hull(world: &World, target: Entity) -> Option<(f32, f32)> {
    if let Some(state) = world.get::<ShipState>(target) {
        return Some((state.hull, state.hull_max));
    }
    world
        .get::<StationHull>(target)
        .map(|state| (state.hull, state.hull_max))
}

fn target_is_damageable(world: &World, target: Entity) -> bool {
    target_hull(world, target).is_some_and(|(hull, hull_max)| {
        hull.is_finite() && hull_max.is_finite() && hull > 0.0 && hull_max > 0.0 && hull <= hull_max
    })
}

#[derive(Debug, Clone, Copy)]
struct MountIdentity {
    source: WeaponSource,
    owner: Entity,
    hardpoint_index: usize,
}

fn context_for_mount(
    world: &World,
    identity: MountIdentity,
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    module_active: bool,
    target: Option<Entity>,
    fixed_delta_seconds: f32,
) -> WeaponContext {
    let owner_position = world
        .get::<Position>(identity.owner)
        .map_or(Vec3::ZERO, |p| p.0);
    let heading = world
        .get::<Heading>(identity.owner)
        .copied()
        .unwrap_or_else(|| Heading::new(0.0, 0.0));
    let projectile = target.and_then(|entity| world.get::<Projectile>(entity));
    let asteroid = target.and_then(|entity| world.get::<Asteroid>(entity));
    // A station is aimed at on its hull, not at its origin deep inside, an
    // asteroid on the surface that faces the mount.
    let target_position = target.and_then(|entity| {
        if let Some(projectile) = projectile {
            return Some(projectile.position);
        }
        let muzzle = crate::hardpoints::muzzle_world_position(owner_position, heading, definition);
        if let Some(asteroid) = asteroid {
            let center = world.get::<Position>(entity)?.0;
            return Some(asteroid_surface_point(muzzle, center, asteroid.radius));
        }
        let station = installation_frame(world, entity);
        station.map_or_else(
            || world.get::<Position>(entity).map(|p| p.0),
            |station| {
                let along = (!definition.is_rotating())
                    .then(|| local_to_world_direction(Vec3::NEG_Z, heading));
                Some(station.hit_point(muzzle, along))
            },
        )
    });
    let target_damageable = projectile.is_some()
        || asteroid.is_some_and(|asteroid| asteroid.ore_remaining > 0.0)
        || target.is_some_and(|entity| target_is_damageable(world, entity));
    let self_occlusion_boxes: &'static [LocalAabb] = if identity.source == WeaponSource::Ship {
        world
            .get::<ShipState>(identity.owner)
            .map_or(&[], |state| state.class.self_occlusion_boxes)
    } else {
        &[]
    };
    WeaponContext {
        source: identity.source,
        owner: identity.owner,
        hardpoint_index: identity.hardpoint_index,
        owner_position,
        heading,
        definition,
        weapon,
        module_active,
        owner_docked: identity.source == WeaponSource::Ship
            && world.get::<DockedTo>(identity.owner).is_some(),
        target_position,
        target_damageable,
        self_occlusion_boxes,
        fixed_delta_seconds,
    }
}

/// One occupied weapon mount as the solver sees it this step.
struct ShipMount {
    view: HardpointInstance,
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    control: FireControl,
    module_id: u64,
    module_active: bool,
    definition_order: usize,
}

/// `None` for an empty mount and for a rotating one knocked out by an EMP.
fn ship_mount(
    world: &World,
    ship: Entity,
    inventory: &ModuleInventory,
    index: usize,
) -> Option<ShipMount> {
    let class = world.get::<ShipState>(ship)?.class;
    let hardpoint = inventory.hardpoints.get(index)?;
    let module = inventory.module(hardpoint.module_instance_id?)?;
    let weapon = module.definition.weapon?;
    let definition = class
        .hardpoint_definitions
        .get(hardpoint.definition_index)?;
    if definition.is_rotating() && turrets_are_off(world, ship) {
        return None;
    }
    let control = fire_control(world, ship, definition, weapon);
    Some(ShipMount {
        view: mount_view(hardpoint, control, turret_mode(world, ship)),
        definition,
        weapon,
        control,
        module_id: module.instance_id,
        module_active: module.active,
        definition_order: module.definition.definition_order,
    })
}

fn target_kind(control: FireControl) -> TargetKind {
    match control {
        FireControl::PointDefense | FireControl::Mining => TargetKind::Object,
        FireControl::Manual | FireControl::Turret => TargetKind::Vessel,
    }
}

/// Build the charge requests of one ship's mounts that may fire.
pub fn ship_weapon_charge_requests(
    world: &World,
    ship: Entity,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    let Some(inventory) = world.get::<ModuleInventory>(ship) else {
        return Vec::new();
    };
    let mut requests = Vec::new();
    for index in 0..inventory.hardpoints.len() {
        let Some(mount) = ship_mount(world, ship, inventory, index) else {
            continue;
        };
        let context = context_for_mount(
            world,
            MountIdentity {
                source: WeaponSource::Ship,
                owner: ship,
                hardpoint_index: index,
            },
            mount.definition,
            mount.weapon,
            mount.module_active,
            mount.view.target,
            fixed_delta_seconds,
        );
        // Point defense is charged before anything comes at it.
        let kind = if mount.control == FireControl::PointDefense {
            TargetKind::Ahead
        } else {
            target_kind(mount.control)
        };
        if let Some(request) = charge_request(
            &mount.view,
            &context,
            kind,
            ConsumerId::Hardpoint(ship, index),
            mount.definition_order,
            fixed_delta_seconds,
        ) {
            requests.push(request);
        }
    }
    requests
}

/// Build the station defense charge request using the same basic gate and
/// rate calculation as ship weapons.
pub fn station_weapon_charge_requests(
    world: &World,
    station: Entity,
    fixed_delta_seconds: f32,
) -> Vec<EnergyConsumerRequest> {
    let Some(defense) = world.get::<StationDefense>(station) else {
        return Vec::new();
    };
    if turrets_are_off(world, station) {
        return Vec::new();
    }
    let Some(definition) = defense.definition else {
        return Vec::new();
    };
    let Some(module_id) = defense.module_instance_id else {
        return Vec::new();
    };
    let Some(inventory) = world.get::<crate::modules::StationModuleInventory>(station) else {
        return Vec::new();
    };
    let Some(module) = inventory.module(module_id) else {
        return Vec::new();
    };
    let Some(weapon) = module.definition.weapon else {
        return Vec::new();
    };
    let context = context_for_mount(
        world,
        MountIdentity {
            source: WeaponSource::Station,
            owner: station,
            hardpoint_index: defense.definition_index,
        },
        definition,
        weapon,
        module.active,
        defense.target,
        fixed_delta_seconds,
    );
    charge_request_for_state(
        defense,
        &context,
        ConsumerId::StationDefense(station),
        module.definition.definition_order,
        fixed_delta_seconds,
    )
    .into_iter()
    .collect()
}

pub fn apply_ship_charge_allocations(world: &mut World, ship: Entity, consumers: &[ConsumerState]) {
    let Some(mut inventory) = world.get::<ModuleInventory>(ship).cloned() else {
        return;
    };
    let Some(state) = world.get::<ShipState>(ship).map(|state| state.class) else {
        return;
    };
    let mount_weapons = inventory
        .hardpoints
        .iter()
        .map(|hardpoint| {
            let weapon = hardpoint
                .module_instance_id
                .and_then(|module_id| inventory.module(module_id))
                .and_then(|module| module.definition.weapon);
            (hardpoint.definition_index, weapon)
        })
        .collect::<Vec<_>>();
    for (index, hardpoint) in inventory.hardpoints.iter_mut().enumerate() {
        let Some(consumer) = consumers
            .iter()
            .find(|consumer| consumer.id == ConsumerId::Hardpoint(ship, index))
        else {
            continue;
        };
        let (definition_index, weapon) = mount_weapons[index];
        let Some(weapon) = weapon else {
            continue;
        };
        // Keep the class association explicit for content tools and avoid a
        // stale definition index silently selecting another weapon's arc.
        if state.hardpoint_definitions.get(definition_index).is_none() {
            continue;
        }
        apply_allocated_charge(hardpoint, weapon, consumer.allocated_energy);
    }
    world.entity_mut(ship).insert(inventory);
}

pub fn apply_station_charge_allocations(
    world: &mut World,
    station: Entity,
    consumers: &[ConsumerState],
) {
    let Some(mut defense) = world.get::<StationDefense>(station).cloned() else {
        return;
    };
    let Some(consumer) = consumers
        .iter()
        .find(|consumer| consumer.id == ConsumerId::StationDefense(station))
    else {
        return;
    };
    let Some(module_id) = defense.module_instance_id else {
        return;
    };
    let Some(inventory) = world.get::<crate::modules::StationModuleInventory>(station) else {
        return;
    };
    let Some(module) = inventory.module(module_id) else {
        return;
    };
    let Some(weapon) = module.definition.weapon else {
        return;
    };
    apply_allocated_charge(&mut defense, weapon, consumer.allocated_energy);
    world.entity_mut(station).insert(defense);
}

/// Passive cooldown advancement happens once, before request construction.
/// Charge itself has no independent timer and advances only by allocation.
/// An invalid (non-finite or non-positive) delta is rejected explicitly: the
/// cooldown is left completely untouched instead of running the clearing
/// logic with a zero delta.
pub fn advance_weapon_cooldown<S: WeaponState>(state: &mut S, fixed_delta_seconds: f32) {
    if !fixed_delta_seconds.is_finite() || fixed_delta_seconds <= 0.0 {
        return;
    }
    let dt = fixed_delta_seconds;
    let current = state.weapon_cooldown();
    let next = if !current.is_finite() {
        0.0
    } else if current <= dt + time_boundary_tolerance(current, dt) {
        // Exact-remainder accounting for values such as 0.1 seconds at 60 Hz:
        // six subtractions may leave a few-ulps residue, not a seventh tick.
        0.0
    } else {
        (current - dt).max(0.0)
    };
    state.set_weapon_cooldown(next);
}

pub fn advance_ship_weapon_timers(world: &mut World, ship: Entity, fixed_delta_seconds: f32) {
    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(ship) {
        for hardpoint in &mut inventory.hardpoints {
            advance_weapon_cooldown(hardpoint, fixed_delta_seconds);
        }
    }
}

pub fn advance_station_weapon_timers(world: &mut World, station: Entity, fixed_delta_seconds: f32) {
    if let Some(mut defense) = world.get_mut::<StationDefense>(station) {
        advance_weapon_cooldown(&mut *defense, fixed_delta_seconds);
    }
}

/// Solve one mount and, if every gate passes, mutate only its local shot
/// state and return a pending shot.  Hull damage is deliberately deferred to
/// [`apply_volley`].
pub fn solve_weapon<S: WeaponState>(state: &mut S, context: &WeaponContext) -> WeaponStep {
    solve_mount(state, context, TargetKind::Vessel)
}

fn solve_mount<S: WeaponState>(
    state: &mut S,
    context: &WeaponContext,
    kind: TargetKind,
) -> WeaponStep {
    // Rotating turrets track their explicitly assigned target smoothly even
    // before firing is enabled/triggered or charged, without firing or drawing
    // charge, ammo, or cooldown.
    let gate = basic_charge_gate(state, context, kind);
    if let Err(reason) = gate {
        if context.definition.is_rotating()
            && !context.owner_docked
            && state.weapon_target().is_some()
            && let Some(target_position) = context.target_position
        {
            let muzzle_position = crate::hardpoints::muzzle_world_position(
                context.owner_position,
                context.heading,
                context.definition,
            );
            let offset = target_position - muzzle_position;
            let distance = offset.length();
            if distance.is_finite() && distance > 0.0 {
                let desired_world = offset / distance;
                let desired_ship =
                    world_to_local_direction(desired_world, context.heading).normalize_or_zero();
                let desired_local = ship_to_hardpoint_direction(desired_ship, context.definition);
                let arc = &context.definition.arc_for(context.weapon);
                let clamped_local = clamp_direction_to_arc(desired_local, arc);
                let current = state.weapon_aim_direction().normalize_or_zero();
                let current_local = ship_to_hardpoint_direction(current, context.definition);
                let max_angle =
                    context.definition.turn_rate(context.weapon) * context.fixed_delta_seconds;
                let hint_ship = hardpoint_frame_basis(context.definition).0;
                let hint = ship_to_hardpoint_direction(hint_ship, context.definition);
                let next_local =
                    rotate_towards_in_arc(current_local, clamped_local, max_angle, arc, hint);
                let next = hardpoint_to_ship_direction(next_local, context.definition);
                state.set_weapon_aim_direction(next);
            }
        }
        return WeaponStep::blocked(reason);
    }
    if context.weapon.delivery == Delivery::Mine {
        return solve_mine_layer(state, context);
    }
    let Some(target) = state.weapon_target() else {
        return WeaponStep::blocked(FireBlockReason::NoTarget);
    };
    let Some(target_position) = context.target_position else {
        return WeaponStep::blocked(FireBlockReason::InvalidTarget);
    };
    let muzzle_position = crate::hardpoints::muzzle_world_position(
        context.owner_position,
        context.heading,
        context.definition,
    );
    let offset = target_position - muzzle_position;
    let distance = offset.length();
    if !distance.is_finite() || distance <= 0.0 {
        return WeaponStep::blocked(FireBlockReason::InvalidTarget);
    }
    let desired_world = offset / distance;
    let desired_ship = world_to_local_direction(desired_world, context.heading).normalize_or_zero();
    let desired_local = ship_to_hardpoint_direction(desired_ship, context.definition);
    let rotating = context.definition.is_rotating();
    let arc = context.definition.arc_for(context.weapon);
    let mut aim_error = None;
    let mut firing_local = Vec3::NEG_Z;
    let mut aim_recovering = false;

    if rotating {
        let arc = &arc;
        let clamped_local = clamp_direction_to_arc(desired_local, arc);
        let current = state.weapon_aim_direction().normalize_or_zero();
        let current_local = ship_to_hardpoint_direction(current, context.definition);
        let max_angle = context.definition.turn_rate(context.weapon) * context.fixed_delta_seconds;
        let hint_ship = hardpoint_frame_basis(context.definition).0;
        let hint = ship_to_hardpoint_direction(hint_ship, context.definition);
        // An aim that starts the tick outside the arc is invalid: it recovers
        // under the rotation budget (never an unbudgeted snap) and this tick
        // is explicitly no-fire, even when the target itself lies in arc.
        aim_recovering = !arc.contains_direction(current_local);
        let next_local = rotate_towards_in_arc(current_local, clamped_local, max_angle, arc, hint);
        let next = hardpoint_to_ship_direction(next_local, context.definition);
        state.set_weapon_aim_direction(next);
        let error = angle_between(next, desired_ship);
        aim_error = Some(error);
        firing_local = next;
    }

    let mut result = WeaponStep {
        shot: None,
        blocked: None,
        distance: Some(distance),
        aim_error,
    };
    if aim_recovering {
        result.blocked = Some(FireBlockReason::OutsideArc);
        return result;
    }
    if !range_within_arc(&arc, distance) {
        result.blocked = Some(FireBlockReason::OutOfRange);
        return result;
    }
    if !arc.contains_local_direction(desired_local, distance) {
        result.blocked = Some(FireBlockReason::OutsideArc);
        return result;
    }
    if rotating
        && !aim_error
            .is_some_and(|error| aim_within_tolerance(error, context.definition.aim_tolerance))
    {
        result.blocked = Some(FireBlockReason::AimTolerance);
        return result;
    }
    if direction_occluded_by_self(
        occlusion_origin_local(context.definition),
        firing_local,
        distance,
        context.self_occlusion_boxes,
    ) {
        result.blocked = Some(FireBlockReason::SelfOccluded);
        return result;
    }
    let cooldown = state.weapon_cooldown();
    if !cooldown.is_finite()
        || cooldown > time_boundary_tolerance(cooldown, context.fixed_delta_seconds)
    {
        result.blocked = Some(FireBlockReason::Cooldown);
        return result;
    }
    let required = context.weapon.required_charge_energy();
    let charge = state.weapon_charge();
    if !required.is_finite() || required < 0.0 || !charge.is_finite() || charge < required {
        result.blocked = Some(FireBlockReason::InsufficientCharge);
        return result;
    }
    if !context.target_damageable {
        result.blocked = Some(FireBlockReason::InvalidTarget);
        return result;
    }

    if context.uses_magazine() {
        let ammo = state.weapon_ammo().saturating_sub(1);
        state.set_weapon_ammo(ammo);
    }
    state.set_weapon_charge((charge - required).max(0.0));
    state.set_weapon_cooldown(context.weapon.cooldown_seconds.max(0.0));
    let direction = if rotating {
        local_to_world_direction(firing_local, context.heading)
    } else {
        // FixedForward and External fixed weapons never rotate and never
        // require zero aim error; their own actual-target arc is the gate.
        local_to_world_direction(Vec3::NEG_Z, context.heading)
    };
    result.shot = Some(PendingShot {
        source: context.source,
        owner: context.owner,
        hardpoint_index: context.hardpoint_index,
        target,
        weapon_id: context.weapon.id,
        weapon: context.weapon,
        damage: context.weapon.damage,
        muzzle_position,
        direction,
    });
    result
}

/// A mine layer only needs its charge and cooldown; the shot names the own
/// ship, there is no target.
fn solve_mine_layer<S: WeaponState>(state: &mut S, context: &WeaponContext) -> WeaponStep {
    let cooldown = state.weapon_cooldown();
    if !cooldown.is_finite()
        || cooldown > time_boundary_tolerance(cooldown, context.fixed_delta_seconds)
    {
        return WeaponStep::blocked(FireBlockReason::Cooldown);
    }
    let required = context.weapon.required_charge_energy();
    let charge = state.weapon_charge();
    if !charge.is_finite() || charge < required {
        return WeaponStep::blocked(FireBlockReason::InsufficientCharge);
    }
    if context.uses_magazine() {
        state.set_weapon_ammo(state.weapon_ammo().saturating_sub(1));
    }
    state.set_weapon_charge((charge - required).max(0.0));
    state.set_weapon_cooldown(context.weapon.cooldown_seconds.max(0.0));
    let muzzle_position = crate::hardpoints::muzzle_world_position(
        context.owner_position,
        context.heading,
        context.definition,
    );
    WeaponStep {
        shot: Some(PendingShot {
            source: context.source,
            owner: context.owner,
            hardpoint_index: context.hardpoint_index,
            target: context.owner,
            weapon_id: context.weapon.id,
            weapon: context.weapon,
            damage: context.weapon.damage,
            muzzle_position,
            direction: local_to_world_direction(Vec3::Z, context.heading),
        }),
        blocked: None,
        distance: None,
        aim_error: None,
    }
}

/// Whether the continuous demand of a weapon module was not met this step.
fn underpowered(world: &World, ship: Entity, module_id: u64) -> bool {
    world
        .get::<EnergyState>(ship)
        .and_then(|energy| energy.supply_ratio(ConsumerId::Module(module_id)))
        .is_some_and(|ratio| ratio < 1.0 - 1e-4)
}

/// Solve all occupied mounts on one ship in vector order, then commit the
/// inventory once.  No hull is changed until the stable volley is applied.
pub fn solve_ship_weapons(
    world: &mut World,
    ship: Entity,
    fixed_delta_seconds: f32,
    shots: &mut Vec<PendingShot>,
) {
    let Some(mut inventory) = world.get::<ModuleInventory>(ship).cloned() else {
        return;
    };
    for index in 0..inventory.hardpoints.len() {
        let Some(mut mount) = ship_mount(world, ship, &inventory, index) else {
            continue;
        };
        if underpowered(world, ship, mount.module_id) || has_running_beam(world, ship, index) {
            continue;
        }
        let context = context_for_mount(
            world,
            MountIdentity {
                source: WeaponSource::Ship,
                owner: ship,
                hardpoint_index: index,
            },
            mount.definition,
            mount.weapon,
            mount.module_active,
            mount.view.target,
            fixed_delta_seconds,
        );
        let result = solve_mount(&mut mount.view, &context, target_kind(mount.control));
        // No fire through a station: the mount keeps aiming but the shot and
        // what it would have cost are taken back.  A mine drops where it is.
        let blocked = result.shot.is_some_and(|shot| {
            shot.weapon.delivery != Delivery::Mine
                && context
                    .target_position
                    .is_some_and(|aim| station_in_the_way(world, &shot, aim))
        });
        let hardpoint = &mut inventory.hardpoints[index];
        hardpoint.aim_direction = mount.view.aim_direction;
        if !blocked {
            hardpoint.charge = mount.view.charge;
            hardpoint.ammo = mount.view.ammo;
            hardpoint.cooldown_remaining = mount.view.cooldown_remaining;
            shots.extend(result.shot);
        }
    }
    world.entity_mut(ship).insert(inventory);
}

/// Whether another station or a held ship stands between muzzle and `aim`.
fn station_in_the_way(world: &mut World, shot: &PendingShot, aim: Vec3) -> bool {
    let Some(sector) = world.get_resource::<crate::TestSector>().map(|s| s.id) else {
        return false;
    };
    stations_in(world, sector)
        .iter()
        .any(|station| station.entity != shot.target && station.blocks(shot.muzzle_position, aim))
        || crate::yard::hulls_block(
            &crate::yard::held_hulls(world, sector),
            shot.muzzle_position,
            aim,
        )
}

/// Station defense entry point using the exact same [`solve_weapon`] path.
pub fn solve_station_weapons(
    world: &mut World,
    station: Entity,
    fixed_delta_seconds: f32,
    shots: &mut Vec<PendingShot>,
) {
    let Some(mut defense) = world.get::<StationDefense>(station).cloned() else {
        return;
    };
    let Some(definition) = defense.definition else {
        return;
    };
    let Some(module_id) = defense.module_instance_id else {
        return;
    };
    let Some(inventory) = world.get::<crate::modules::StationModuleInventory>(station) else {
        return;
    };
    let Some(module) = inventory.module(module_id) else {
        return;
    };
    let Some(weapon) = module.definition.weapon else {
        return;
    };
    if turrets_are_off(world, station) {
        return;
    }
    let context = context_for_mount(
        world,
        MountIdentity {
            source: WeaponSource::Station,
            owner: station,
            hardpoint_index: defense.definition_index,
        },
        definition,
        weapon,
        module.active,
        defense.target,
        fixed_delta_seconds,
    );
    let before = (defense.charge, defense.ammo, defense.cooldown_remaining);
    if let Some(shot) = solve_weapon(&mut defense, &context).shot {
        if context
            .target_position
            .is_some_and(|aim| station_in_the_way(world, &shot, aim))
        {
            (defense.charge, defense.ammo, defense.cooldown_remaining) = before;
        } else {
            shots.push(shot);
        }
    }
    world.entity_mut(station).insert(defense);
}

/// One hit on its way into a target.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hit {
    pub damage: f32,
    pub weapon: &'static WeaponDefinition,
    pub owner: Entity,
    pub source: WeaponSource,
}

/// What a volley does to one target.
#[derive(Debug, Clone, Copy, PartialEq)]
struct DamageSplit {
    /// What the shots ask of the shield, after its factors.
    shield_requested: f32,
    /// What the shield takes; at most what it has.
    shield: f32,
    /// What goes to the hull, after its factors.
    hull: f32,
    /// Plain damage of all shots; a hit on an empty shield still delays it.
    raw: f32,
}

/// Run the hits in order through a shield of `shield` points.  Each shot's
/// damage is multiplied by the shield factor while it meets the shield; what
/// gets through is multiplied by the hull factor.
fn split_damage(hits: &[Hit], shield: f32, is_ship: bool) -> DamageSplit {
    let available = if shield.is_finite() {
        shield.max(0.0)
    } else {
        0.0
    };
    let mut remaining = available;
    let mut split = DamageSplit {
        shield_requested: 0.0,
        shield: 0.0,
        hull: 0.0,
        raw: 0.0,
    };
    for hit in hits {
        let modifiers = hit.weapon.modifiers;
        let damage = hit.damage
            * if is_ship {
                modifiers.ship
            } else {
                modifiers.station
            };
        if !damage.is_finite() || damage <= 0.0 {
            continue;
        }
        split.raw += damage;
        let shield_factor = hit.weapon.shield_multiplier();
        let hull_factor = hit.weapon.hull_multiplier();
        let mut through = damage;
        if available > 0.0 && shield_factor > 0.0 {
            let asked = damage * shield_factor;
            split.shield_requested += asked;
            if asked <= remaining {
                remaining -= asked;
                split.shield += asked;
                through = 0.0;
            } else {
                through = damage - remaining / shield_factor;
                split.shield += remaining;
                remaining = 0.0;
            }
        }
        split.hull += through * hull_factor;
    }
    // An exhausted shield takes exactly what it had, free of rounding.
    if remaining <= 0.0 {
        split.shield = available;
    }
    split
}

/// The shot leaves the mount: event and what firing does to the shooter.
pub(crate) fn announce_shot(world: &mut World, shot: &PendingShot) {
    push_combat_event(world, CombatEvent::WeaponFired { shot: *shot });
    if let Some(effect @ WeaponEffect::OwnShieldDown { .. }) = shot.weapon.effect {
        apply_effect(world, shot.owner, effect);
    }
}

/// Tell that `shot` goes past its target.  Shooting at a ship is an attack
/// even without a hit, so its turrets answer.  `turn` picks the side.
pub(crate) fn announce_miss(world: &mut World, shot: &PendingShot, turn: f32) {
    record_attack(world, shot.target, shot.owner);
    let Some(end) = world.get::<Position>(shot.target).and_then(|position| {
        accuracy::miss_end(world, shot.muzzle_position, position.0, shot.target, turn)
    }) else {
        return;
    };
    push_combat_event(
        world,
        CombatEvent::ShotMissed {
            owner: shot.owner,
            hardpoint_index: shot.hardpoint_index,
            target: shot.target,
            weapon: shot.weapon,
            end,
        },
    );
}

/// Every other shot of a scattering gun misses a ship beyond half its range.
fn scatters_past(world: &World, shot: &PendingShot) -> bool {
    if shot.weapon.effect != Some(WeaponEffect::Scatter) || shot.source != WeaponSource::Ship {
        return false;
    }
    let Some(target) = world
        .get::<ShipState>(shot.target)
        .and(world.get::<Position>(shot.target))
    else {
        return false;
    };
    target.0.distance(shot.muzzle_position) > shot.weapon.range * 0.5
        && world
            .get::<ModuleInventory>(shot.owner)
            .and_then(|inventory| inventory.hardpoints.get(shot.hardpoint_index))
            .is_some_and(|hardpoint| hardpoint.ammo % 2 == 0)
}

/// What the shots of one step turn into, by the kind of weapon.  Instant hits
/// are gathered into one volley; projectiles, mines and beams strike later.
/// Here, in the order of the shots, the big weapons draw whether they hit
/// (see [`crate::accuracy`]).
pub fn resolve_volley(world: &mut World, shots: &[PendingShot]) {
    let mut instant = Vec::new();
    for shot in shots {
        match (shot.weapon.family, shot.weapon.delivery) {
            (WeaponFamily::PointDefense, _) => projectiles::intercept(world, shot),
            (WeaponFamily::MiningBeam, _) => beams::mine(world, shot),
            (_, Delivery::Mine) => projectiles::lay_mine(world, shot),
            (_, Delivery::Projectile { .. } | Delivery::Homing { .. }) => {
                let luck = accuracy::draw_luck(world, shot.weapon);
                projectiles::launch(world, shot, luck);
            }
            (_, Delivery::Instant) => {
                let luck = accuracy::draw_luck(world, shot.weapon);
                let size = accuracy::target_size(world, shot.target);
                if let Some(WeaponEffect::SustainedBeam { seconds }) = shot.weapon.effect {
                    beams::start_beam(world, shot, seconds, luck);
                } else if scatters_past(world, shot) {
                    announce_shot(world, shot);
                    announce_miss(world, shot, 0.0);
                } else if accuracy::misses(shot.weapon, luck, size) {
                    announce_shot(world, shot);
                    announce_miss(world, shot, accuracy::miss_turn(shot.weapon, luck, size));
                } else {
                    instant.push(*shot);
                }
            }
        }
    }
    apply_volley(world, &instant);
}

/// Apply a stable volley of shots that hit at once, whatever the delivery and
/// hit chance of their weapon; the step uses [`resolve_volley`].  Shots are
/// collected before any hull mutation, so simultaneous shots cannot depend on
/// hash iteration or clamping order.
pub fn apply_volley(world: &mut World, shots: &[PendingShot]) {
    let mut hits = Vec::with_capacity(shots.len());
    for shot in shots {
        announce_shot(world, shot);
        hits.push((
            shot.target,
            Hit {
                damage: shot.damage,
                weapon: shot.weapon,
                owner: shot.owner,
                source: shot.source,
            },
        ));
    }
    apply_hits(world, &hits);
}

/// Damage and effects of simultaneous hits.  The hits on each target are
/// gathered in first-seen order and applied once.
pub(crate) fn apply_hits(world: &mut World, hits: &[(Entity, Hit)]) {
    if hits.is_empty() {
        return;
    }
    let mut volleys: Vec<(Entity, Vec<Hit>)> = Vec::new();
    for &(target, hit) in hits {
        if hit.source == WeaponSource::Ship {
            crate::station_turrets::provoke(world, target, hit.owner);
        }
        record_attack(world, target, hit.owner);
        if let Some((_, known)) = volleys.iter_mut().find(|(entity, _)| *entity == target) {
            known.push(hit);
        } else {
            volleys.push((target, vec![hit]));
        }
    }

    for (target, hits) in volleys {
        let Some((old_hull, hull_max)) = target_hull(world, target) else {
            continue;
        };
        if !old_hull.is_finite() || !hull_max.is_finite() || hull_max < 0.0 {
            continue;
        }
        let is_ship = world.get::<ShipState>(target).is_some();
        let is_station = !is_ship && world.get::<StationHull>(target).is_some();
        let shielded = is_ship && !shield_is_off(world, target);
        let shield = if shielded {
            world
                .get::<ShieldState>(target)
                .map_or(0.0, |shield| shield.current)
        } else {
            0.0
        };
        let split = split_damage(&hits, shield, is_ship);
        if !split.raw.is_finite() || split.raw <= 0.0 {
            continue;
        }
        let hull_requested = split.hull;
        if shielded && let Some(mut shield) = world.get_mut::<ShieldState>(target) {
            let amount = if split.shield > 0.0 {
                split.shield
            } else {
                split.raw
            };
            let outcome = shield.absorb_damage(amount);
            let shield_remaining = shield.current;
            if outcome.absorbed > 0.0 {
                push_combat_event(
                    world,
                    CombatEvent::ShieldDamaged {
                        target,
                        requested_damage: split.shield_requested,
                        absorbed_damage: outcome.absorbed,
                        shield_remaining,
                        collapsed: outcome.collapsed,
                    },
                );
            }
        }
        let new_hull = (old_hull - hull_requested).max(0.0).min(hull_max);
        let applied_damage = (old_hull - new_hull).max(0.0);
        if let Some(mut state) = world.get_mut::<ShipState>(target) {
            state.hull = new_hull;
        } else if let Some(mut state) = world.get_mut::<StationHull>(target) {
            state.hull = new_hull;
        } else {
            continue;
        }
        // WeaponFired events above still describe an already-collected
        // simultaneous volley, but a zero-applied-damage hull event is noise
        // and must not make a destroyed target look newly damageable.
        if applied_damage > 0.0 {
            push_combat_event(
                world,
                CombatEvent::HullDamaged {
                    target,
                    requested_damage: hull_requested,
                    applied_damage,
                    hull_remaining: new_hull,
                },
            );
        }

        // Lasting effects on the target; firing already did the shooter's.
        for hit in &hits {
            if let Some(effect) = hit.weapon.effect
                && !matches!(effect, WeaponEffect::OwnShieldDown { .. })
                && new_hull > 0.0
            {
                apply_effect(world, target, effect);
            }
        }

        // In live game mode, reaching 0 hull triggers real destruction:
        // player and NPC ships abandon into their escape pod;
        // stations are destroyed and despawned from the sector.
        let game_mode = world
            .get_resource::<crate::GameStockMode>()
            .is_some_and(|mode| mode.0);
        if game_mode && new_hull <= 0.0 {
            if is_ship {
                if world.get::<crate::EscapePodEjected>(target).is_none()
                    && crate::escape_pods::abandon_ship(world, target).is_ok()
                {
                    if let Some(mut beams) = world.get_mut::<crate::MiningBeams>(target) {
                        beams.beams.clear();
                    }
                    world.init_resource::<crate::SimulationEvents>();
                    world
                        .resource_mut::<crate::SimulationEvents>()
                        .items
                        .push(crate::SimulationEvent::EscapePodEjected { ship: target });
                }
            } else if is_station && world.get::<Installation>(target).is_some() {
                // The wreck stays; its turrets fall silent.
                crate::escape_pods::clear_target_references(world, target);
            } else if is_station {
                crate::escape_pods::clear_target_references(world, target);
                let docked_ships = {
                    let mut q = world.query::<(Entity, &DockedTo)>();
                    q.iter(world)
                        .filter(|(_, d)| d.station == target)
                        .map(|(e, _)| e)
                        .collect::<Vec<_>>()
                };
                for ship in docked_ships {
                    world.entity_mut(ship).remove::<DockedTo>();
                }
                if let Some(mut sector) = world.get_resource_mut::<crate::TestSector>() {
                    sector.stations.retain(|&s| s != target);
                }
                if let Some(mut registry) = world.get_resource_mut::<crate::SectorRegistry>() {
                    registry.stations.retain(|&s| s != target);
                }
                if let Ok(entity_mut) = world.get_entity_mut(target) {
                    entity_mut.despawn();
                }
            }
        }
    }
}

/// Public read-only hull view used by tests and the later game HUD.
pub fn hull_state(world: &World, entity: Entity) -> Option<(f32, f32)> {
    target_hull(world, entity)
}
