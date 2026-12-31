//! Turrets of the modelled stations, platforms included.  Every mount in
//! [`StationSpec::turrets`](crate::StationSpec) carries one turret, solved by
//! the same [`solve_weapon`] as ship turrets.  A station only shoots ships that
//! hit it (remembered for [`GRIEVANCE_SECONDS`]) or that are marked
//! [`Hostile`].  The turrets draw their charge from the reactors of their
//! station ([`station_reactor`]), which feed all of them at once.  Small and
//! medium mounts carry pulse turrets, the large ones the heavy weapons of
//! [`STATION_LARGE_WEAPONS`] in turn.  No turret ever runs out of rounds.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::definitions::{
    DEFENSE_TYPES, FiringArc, HardpointDefinition, HardpointType, MEDIUM_LARGE, ModuleSize,
    NO_WEAPON_IDS, TURRET_PULSE_L_WEAPON, TURRET_PULSE_M_WEAPON, TURRET_PULSE_WEAPON,
    WeaponDefinition,
};
use crate::docking::{DockKind, DockPhase, Docks};
use crate::energy::{ConsumerId, EnergyState};
use crate::hardpoints::{
    hardpoint_to_ship_direction, ship_to_hardpoint_direction, world_to_local_direction,
};
use crate::installation::{Installation, StationFrame, stations_in};
use crate::reactor::station_reactor;
use crate::state::ShipState;
use crate::station_layout::TurretMount;
use crate::station_modules::StationHull;
use crate::tractor::Obstacle;
use crate::turrets::{
    CombatEvent, PendingShot, WeaponContext, WeaponSource, WeaponState, advance_weapon_cooldown,
    apply_allocated_charge, charge_request_for_state, push_combat_event, solve_weapon,
};
use crate::weapon_catalog::weapon_by_id;
use crate::yard::{held_hulls, hulls_block};
use crate::{DockedTo, EscapePodEjected, Heading, Position, TestSector};

/// How long a station remembers a ship after its last hit.
pub const GRIEVANCE_SECONDS: f32 = 60.0;
/// How far below the plane of its mount a turret can aim (radians).
pub const TURRET_DEPRESSION: f32 = 0.35;

/// Marks a ship as an enemy of every station.  Nothing in the shipped content
/// sets it yet and it is not saved.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hostile;

/// Runtime state of one turret.  The order in [`StationTurrets`] is the order
/// of the mounts in the station's spec.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turret {
    /// Station-local direction of the barrels.
    pub aim_direction: Vec3,
    pub charge: f32,
    pub cooldown_remaining: f32,
    pub ammo: u32,
    /// Chosen anew every step; not saved.
    pub target: Option<Entity>,
}

impl Turret {
    fn new(weapon: &WeaponDefinition) -> Self {
        Self {
            aim_direction: Vec3::NEG_Z,
            charge: 0.0,
            cooldown_remaining: 0.0,
            ammo: weapon.ammo_capacity,
            target: None,
        }
    }
}

impl WeaponState for Turret {
    fn weapon_target(&self) -> Option<Entity> {
        self.target
    }

    fn weapon_enabled(&self) -> bool {
        true
    }

    fn weapon_triggered(&self) -> bool {
        true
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

/// All turrets of one station entity; empty for unarmed ones.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct StationTurrets(pub Vec<Turret>);

impl StationTurrets {
    pub fn new(kind: DockKind) -> Self {
        Self(
            (0..kind.spec().turrets.len())
                .map(|index| Turret::new(turret_weapon(kind, index)))
                .collect(),
        )
    }
}

/// A ship this station is angry with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grievance {
    pub ship: Entity,
    pub seconds: f32,
}

#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct Grievances(pub Vec<Grievance>);

pub fn installation_hull_max(kind: DockKind) -> f32 {
    match kind {
        DockKind::SatelliteRelay | DockKind::SatelliteSurvey | DockKind::SatelliteBeacon => 420.0,
        DockKind::PlatformLight => 840.0,
        DockKind::PlatformMedium => 1_680.0,
        DockKind::PlatformHeavy => 3_360.0,
        DockKind::Guard | DockKind::Headquarters => 8_400.0,
        _ => 4_200.0,
    }
}

/// The weapons of the large mounts of a station, dealt out in the order of
/// its mounts.
pub const STATION_LARGE_WEAPONS: [&str; 4] = [
    "weapon.heavy_laser.base.l",
    "weapon.torpedo.base.l",
    "weapon.railgun.base.l",
    "weapon.missile.base.l",
];

/// The weapon on mount `index` of a station of `kind`.
pub fn turret_weapon(kind: DockKind, index: usize) -> &'static WeaponDefinition {
    let mounts = kind.spec().turrets;
    match mounts.get(index).map(|mount| mount.size) {
        Some(ModuleSize::Small) | None => &TURRET_PULSE_WEAPON,
        Some(ModuleSize::Medium) => &TURRET_PULSE_M_WEAPON,
        Some(ModuleSize::Large) => {
            let nth = mounts[..index]
                .iter()
                .filter(|mount| mount.size == ModuleSize::Large)
                .count();
            weapon_by_id(STATION_LARGE_WEAPONS[nth % STATION_LARGE_WEAPONS.len()])
                .unwrap_or(&TURRET_PULSE_L_WEAPON)
        }
    }
}

/// Height of the gun above its socket, `TURRET_LIFT` in
/// `scripts/blender/v3/stations/common.py`.
pub fn turret_lift(size: ModuleSize) -> f32 {
    match size {
        ModuleSize::Small => 2.4,
        ModuleSize::Medium => 3.6,
        ModuleSize::Large => 5.6,
    }
}

/// Muzzle of a mount in station coordinates.
pub fn turret_muzzle(mount: &TurretMount) -> Vec3 {
    mount.position + mount.up() * turret_lift(mount.size)
}

/// A turret mount as a hardpoint: full traverse around the facing of the
/// mount, elevation from a little below its plane up to the facing itself.
const fn mount_definition(
    up: Vec3,
    max_range: f32,
    rotation_speed: f32,
    weapon: &'static WeaponDefinition,
) -> HardpointDefinition {
    HardpointDefinition {
        id: "station_turret",
        hardpoint_type: HardpointType::RotatingTurret,
        local_position: Vec3::ZERO,
        local_direction: Vec3::NEG_Z,
        local_up: up,
        accepted_module_types: DEFENSE_TYPES,
        accepted_sizes: MEDIUM_LARGE,
        accepted_weapon_ids: NO_WEAPON_IDS,
        firing_arc: FiringArc {
            min_range: 2.0,
            max_range,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: core::f32::consts::FRAC_PI_2,
            min_pitch: Some(-TURRET_DEPRESSION),
        },
        rotation_speed,
        aim_tolerance: 0.035,
        weapon: Some(weapon),
    }
}

/// By size (S, M, L), up-facing before down-facing.
static MOUNTS: [[HardpointDefinition; 2]; 3] = [
    [
        mount_definition(Vec3::Y, 500.0, 1.5, &TURRET_PULSE_WEAPON),
        mount_definition(Vec3::NEG_Y, 500.0, 1.5, &TURRET_PULSE_WEAPON),
    ],
    [
        mount_definition(Vec3::Y, 650.0, 1.0, &TURRET_PULSE_M_WEAPON),
        mount_definition(Vec3::NEG_Y, 650.0, 1.0, &TURRET_PULSE_M_WEAPON),
    ],
    [
        mount_definition(Vec3::Y, 800.0, 0.7, &TURRET_PULSE_L_WEAPON),
        mount_definition(Vec3::NEG_Y, 800.0, 0.7, &TURRET_PULSE_L_WEAPON),
    ],
];

/// The hardpoint of a mount: arc, range and turning speed.
pub fn turret_hardpoint(mount: &TurretMount) -> &'static HardpointDefinition {
    let size = match mount.size {
        ModuleSize::Small => 0,
        ModuleSize::Medium => 1,
        ModuleSize::Large => 2,
    };
    &MOUNTS[size][usize::from(mount.up().y < 0.0)]
}

/// Barrel direction of a resting turret, for drawing: yaw and pitch in the
/// frame of its mount.
pub fn turret_angles(mount: &TurretMount, aim_direction: Vec3) -> (f32, f32) {
    crate::definitions::local_yaw_pitch(ship_to_hardpoint_direction(
        aim_direction,
        turret_hardpoint(mount),
    ))
}

/// The station was hit by `attacker`.  Only armed stations that still stand
/// take note.
pub(crate) fn provoke(world: &mut World, station: Entity, attacker: Entity) {
    let armed = world
        .get::<StationTurrets>(station)
        .is_some_and(|turrets| !turrets.0.is_empty());
    let standing = world
        .get::<StationHull>(station)
        .is_some_and(|hull| hull.hull > 0.0);
    if !armed || !standing || world.get::<ShipState>(attacker).is_none() {
        return;
    }
    let Some(mut grievances) = world.get_mut::<Grievances>(station) else {
        return;
    };
    if let Some(known) = grievances.0.iter_mut().find(|g| g.ship == attacker) {
        known.seconds = GRIEVANCE_SECONDS;
        return;
    }
    grievances.0.push(Grievance {
        ship: attacker,
        seconds: GRIEVANCE_SECONDS,
    });
    push_combat_event(
        world,
        CombatEvent::StationHostile {
            station,
            ship: attacker,
        },
    );
}

/// A ship turrets may shoot at.
struct Ship {
    entity: Entity,
    position: Vec3,
    hostile: bool,
}

/// Ships that fly or stand exposed: no escape pods, wrecks or ships inside a
/// bay.
fn ships(world: &mut World) -> Vec<Ship> {
    let mut found = world
        .query_filtered::<(
            Entity,
            &Position,
            &ShipState,
            Option<&Docks>,
            Has<Hostile>,
        ), (Without<EscapePodEjected>, Without<DockedTo>)>()
        .iter(world)
        .filter(|(_, _, state, docks, _)| {
            let inside = docks.and_then(|docks| docks.active()).is_some_and(|site| {
                site.phase == DockPhase::Docked
                    && site
                        .assigned_berth(state.class.id)
                        .is_some_and(|berth| berth.door.is_some())
            });
            state.hull > 0.0 && !inside
        })
        .map(|(entity, position, _, _, hostile)| Ship {
            entity,
            position: position.0,
            hostile,
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|ship| ship.entity.to_bits());
    found
}

/// Nearest of `enemies` that the mount can reach, aim at and see.
fn choose_target(
    station: &StationFrame,
    mount: &TurretMount,
    weapon: &WeaponDefinition,
    enemies: &[&Ship],
    blockers: &[StationFrame],
    held: &[Obstacle],
) -> Option<(Entity, Vec3)> {
    let definition = turret_hardpoint(mount);
    let arc = definition.arc_for(weapon);
    let muzzle = station.world(turret_muzzle(mount));
    let heading = Heading::new(station.yaw, 0.0);
    enemies
        .iter()
        .map(|ship| (ship, ship.position.distance(muzzle)))
        .filter(|&(ship, distance)| {
            let local = world_to_local_direction(ship.position - muzzle, heading);
            arc.contains_local_direction(ship_to_hardpoint_direction(local, definition), distance)
                && !blockers
                    .iter()
                    .any(|blocker| blocker.blocks(muzzle, ship.position))
                && !hulls_block(held, muzzle, ship.position)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(ship, _)| (ship.entity, ship.position))
}

/// Forget old grievances and, in the resident sector, let every turret pick a
/// target, turn, charge and fire.  Turrets of other sectors only cool down.
pub(crate) fn step_station_turrets(
    world: &mut World,
    resident: u32,
    fixed_delta_seconds: f32,
    shots: &mut Vec<PendingShot>,
) {
    let dt = fixed_delta_seconds;
    let mut stations = world
        .query_filtered::<(Entity, &Installation), With<StationTurrets>>()
        .iter(world)
        .map(|(entity, station)| (entity, station.sector))
        .collect::<Vec<_>>();
    if stations.is_empty() {
        return;
    }
    stations.sort_by_key(|(entity, _)| entity.to_bits());
    let ships = ships(world);
    let any_marked = ships.iter().any(|ship| ship.hostile);
    let mut frames: Option<Vec<StationFrame>> = None;
    let held = held_hulls(world, resident);

    for (entity, sector) in stations {
        let Some(mut grievances) = world.get::<Grievances>(entity).cloned() else {
            continue;
        };
        for grievance in &mut grievances.0 {
            grievance.seconds -= dt;
        }
        // Pods, wrecks and ships that left the sector are forgotten.
        grievances.0.retain(|g| {
            g.seconds > 0.0
                && world.get::<ShipState>(g.ship).is_some()
                && world.get::<EscapePodEjected>(g.ship).is_none()
        });
        let Some(mut turrets) = world.get::<StationTurrets>(entity).cloned() else {
            continue;
        };
        let standing = world
            .get::<StationHull>(entity)
            .is_some_and(|hull| hull.hull > 0.0);
        let calm = grievances.0.is_empty() && !(sector == resident && any_marked);
        let enemies = if sector == resident && standing && !calm {
            ships
                .iter()
                .filter(|ship| ship.hostile || grievances.0.iter().any(|g| g.ship == ship.entity))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let station = (!enemies.is_empty()).then(|| {
            let frames = frames.get_or_insert_with(|| stations_in(world, resident));
            frames.iter().copied().find(|f| f.entity == entity)
        });
        let station = station.flatten();

        let disrupted = crate::effects::turrets_are_off(world, entity);
        // Every turret picks its target and asks for charge, then the reactor
        // hands out what it makes in this step.
        let mut aimed = Vec::new();
        let mut requests = Vec::new();
        for (index, turret) in turrets.0.iter_mut().enumerate() {
            advance_weapon_cooldown(turret, dt);
            turret.target = None;
            let Some(station) = station.filter(|_| !disrupted) else {
                continue;
            };
            let Some(mount) = station.kind.spec().turrets.get(index) else {
                continue;
            };
            let blockers = frames.as_deref().unwrap_or_default();
            let weapon = turret_weapon(station.kind, index);
            let Some((target, position)) =
                choose_target(&station, mount, weapon, &enemies, blockers, &held)
            else {
                continue;
            };
            turret.target = Some(target);
            let definition = turret_hardpoint(mount);
            let context = WeaponContext {
                source: WeaponSource::Station,
                owner: entity,
                hardpoint_index: index,
                owner_position: station.world(turret_muzzle(mount)),
                heading: Heading::new(station.yaw, 0.0),
                definition,
                weapon,
                module_active: true,
                owner_docked: false,
                target_position: Some(position),
                target_damageable: true,
                self_occlusion_boxes: &[],
                fixed_delta_seconds: dt,
            };
            // The same rate as on a fully supplied ship.
            requests.extend(charge_request_for_state(
                turret,
                &context,
                ConsumerId::Hardpoint(entity, index),
                index,
                dt,
            ));
            aimed.push((index, context));
        }
        if let Some(reactor) = station.and_then(|station| station_reactor(station.kind)) {
            // Stations store nothing: what is not drawn is gone.
            let mut ledger = EnergyState::new(0.0, reactor.energy(), 0.0);
            ledger.advance(&requests, dt);
            for (index, context) in aimed {
                let turret = &mut turrets.0[index];
                if let Some(consumer) = ledger.consumer(ConsumerId::Hardpoint(entity, index)) {
                    apply_allocated_charge(turret, context.weapon, consumer.allocated_energy);
                }
                shots.extend(solve_weapon(turret, &context).shot);
            }
        }
        world.entity_mut(entity).insert((turrets, grievances));
    }
}

/// Stations of the current sector that are after `ship`, with the seconds
/// their grievance still lasts (zero for a ship that is only marked).
pub fn hostile_stations(world: &mut World, ship: Entity) -> Vec<(Entity, DockKind, f32)> {
    let Some(sector) = world.get_resource::<TestSector>().map(|s| s.id) else {
        return Vec::new();
    };
    let mut found = world
        .query::<(
            Entity,
            &Installation,
            &StationHull,
            &Grievances,
            &StationTurrets,
        )>()
        .iter(world)
        .filter(|(_, station, hull, ..)| station.sector == sector && hull.hull > 0.0)
        .filter_map(|(entity, station, _, grievances, turrets)| {
            let remembered = grievances.0.iter().find(|g| g.ship == ship);
            let aimed_at = turrets.0.iter().any(|turret| turret.target == Some(ship));
            (remembered.is_some() || aimed_at).then(|| {
                let seconds = remembered.map_or(0.0, |g| g.seconds);
                (entity, station.kind, seconds)
            })
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|(entity, ..)| entity.to_bits());
    found
}

/// What of a station has to survive a save: it is found again by sector, kind
/// and position.
#[derive(Debug, Clone, PartialEq)]
pub struct InstallationState {
    pub sector: u32,
    pub kind: DockKind,
    pub position: Vec3,
    pub yaw: f32,
    pub hull: f32,
    pub turrets: Vec<Turret>,
    pub grievances: Vec<Grievance>,
}

/// The stations that differ from a freshly placed one, in a stable order.
pub fn installation_states(world: &World) -> Vec<InstallationState> {
    let mut found = world
        .iter_entities()
        .filter_map(|entity| {
            let station = entity.get::<Installation>()?;
            let hull = entity.get::<StationHull>()?;
            let turrets = entity.get::<StationTurrets>()?;
            let grievances = entity.get::<Grievances>()?;
            let fresh = StationTurrets::new(station.kind);
            let turrets = turrets
                .0
                .iter()
                .map(|&turret| Turret {
                    target: None,
                    ..turret
                })
                .collect::<Vec<_>>();
            if hull.hull >= hull.hull_max && grievances.0.is_empty() && turrets == fresh.0 {
                return None;
            }
            Some(InstallationState {
                sector: station.sector,
                kind: station.kind,
                position: entity.get::<Position>()?.0,
                yaw: entity.get::<Heading>()?.yaw,
                hull: hull.hull,
                turrets,
                grievances: grievances.0.clone(),
            })
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|state| {
        let p = state.position;
        (
            state.sector,
            state.kind as u8,
            [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()],
        )
    });
    found
}

/// Put a saved state on the station at its place, placing it if needed.
pub fn apply_installation_state(world: &mut World, state: &InstallationState) {
    let station = crate::installation::spawn_installation(
        world,
        state.kind,
        state.sector,
        state.position,
        state.yaw,
    );
    let Some(mut hull) = world.get_mut::<StationHull>(station) else {
        return;
    };
    hull.hull = state.hull.clamp(0.0, hull.hull_max);
    if let Some(mut turrets) = world.get_mut::<StationTurrets>(station) {
        for (turret, saved) in turrets.0.iter_mut().zip(&state.turrets) {
            *turret = *saved;
        }
    }
    if let Some(mut grievances) = world.get_mut::<Grievances>(station) {
        grievances.0.clone_from(&state.grievances);
    }
}

/// Direction of the barrels in station coordinates, for the rest frame of
/// `mount` given yaw and pitch.
pub fn turret_direction(mount: &TurretMount, yaw: f32, pitch: f32) -> Vec3 {
    hardpoint_to_ship_direction(
        crate::definitions::direction_from_local_yaw_pitch(yaw, pitch),
        turret_hardpoint(mount),
    )
}
