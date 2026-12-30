//! Everything that flies or lies in wait: rail slugs, rockets, torpedoes,
//! mines and decoys, and what point defense does to them
//! (`docs/universal-loadouts.md` §4.5).
//!
//! All of them are entities of their own, move on simulation time and are
//! handled in the order of their id.  A change of sector stores them with their
//! sector and saves keep them, see [`crate::ordnance`].

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::accuracy;
use crate::collision::ship_spheres;
use crate::definitions::{HardpointDefinition, WeaponDefinition};
use crate::hardpoints::{
    hardpoint_to_ship_direction, local_to_world_direction, ship_to_hardpoint_direction,
    world_to_local_direction,
};
use crate::installation::{StationFrame, installation_frame, ray_entry, stations_in};
use crate::mining::{Asteroid, ray_sphere_hit};
use crate::ship_stats::ShipSize;
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::turrets::{
    CombatEvent, Hit, PendingShot, WeaponSource, announce_miss, announce_shot, apply_hits,
    push_combat_event,
};
use crate::weapon_geometry::{angle_between, clamp_direction_to_arc};
use crate::weapons::{Delivery, WeaponEffect, WeaponFamily};
use crate::yard::held_hulls;
use crate::{EscapePodEjected, Heading, Position, TestSector, Velocity};

/// A mine that nothing set off disappears after this time.
pub const MINE_LIFETIME_SECONDS: f32 = 120.0;
/// A homing projectile flies this many times its range before it burns out.
pub const HOMING_REACH_FACTOR: f32 = 1.5;
/// Half angle of the cone the rockets of a swarm leave in.
pub const SWARM_SPREAD: f32 = 0.08;
/// Body of a station without hit boxes (the M1 stations).
pub const PLAIN_STATION_RADIUS: f32 = 20.0;
pub const DECOY_SPEED: f32 = 150.0;
pub const DECOY_LIFETIME_SECONDS: f32 = 4.0;
/// A homing projectile sees a decoy up to this distance.
pub const DECOY_LURE_RANGE: f32 = 500.0;
const DECOY_RADIUS: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileKind {
    Slug,
    SwarmRocket,
    Missile,
    Torpedo,
    Mine,
}

/// A projectile or mine in the resident sector.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Projectile {
    /// Rising launch number; fixes the order of everything that happens.
    pub id: u64,
    pub kind: ProjectileKind,
    pub weapon: &'static WeaponDefinition,
    pub owner: Entity,
    pub source: WeaponSource,
    pub hardpoint_index: usize,
    /// What it was fired at, or the decoy that lured it.  `None` for mines and
    /// for a projectile whose target is gone.
    pub target: Option<Entity>,
    pub position: Vec3,
    /// Unit direction of flight; for a mine the nose of the ship that laid it.
    pub direction: Vec3,
    /// Damage of this one projectile, before the factors.
    pub damage: f32,
    /// What point defense has to deal to destroy it.
    pub hitpoints: f32,
    pub remaining_seconds: f32,
    /// Decides which ships it goes past, see [`crate::accuracy`].
    pub luck: f32,
    /// The ship a penetrator already went through.
    pub(crate) pierced: Option<Entity>,
    pub(crate) last_salvo: u64,
    pub(crate) salvos_met: u32,
}

impl Projectile {
    pub fn weapon_id(&self) -> &'static str {
        self.weapon.id
    }

    pub fn speed(&self) -> f32 {
        match self.weapon.delivery {
            Delivery::Projectile { speed } | Delivery::Homing { speed, .. } => speed,
            Delivery::Instant | Delivery::Mine => 0.0,
        }
    }

    pub fn velocity(&self) -> Vec3 {
        self.direction * self.speed()
    }

    /// Whether `viewer` takes this for a cargo crate: a lure mine of somebody
    /// else.
    pub fn appears_as_cargo(&self, viewer: Entity) -> bool {
        self.owner != viewer && self.weapon.effect == Some(WeaponEffect::DisguisedAsCargo)
    }
}

/// A hot sphere thrown out to draw homing projectiles off its ship.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Decoy {
    pub id: u64,
    pub owner: Entity,
    pub salvo: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub remaining_seconds: f32,
    /// A projectile is already after it.
    pub claimed: bool,
}

/// The last launch number and decoy salvo handed out.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ProjectileCounter {
    pub next: u64,
    pub salvo: u64,
}

fn next_id(world: &mut World) -> u64 {
    world.init_resource::<ProjectileCounter>();
    let mut counter = world.resource_mut::<ProjectileCounter>();
    counter.next += 1;
    counter.next
}

pub(crate) fn kind_of(weapon: &WeaponDefinition) -> ProjectileKind {
    match weapon.family {
        WeaponFamily::SwarmMissile => ProjectileKind::SwarmRocket,
        WeaponFamily::GuidedMissile => ProjectileKind::Missile,
        WeaponFamily::Torpedo => ProjectileKind::Torpedo,
        WeaponFamily::MineLayer => ProjectileKind::Mine,
        _ => ProjectileKind::Slug,
    }
}

/// Sized so that point defense of small size stops a guided missile with one
/// hit, medium size a torpedo with two hits and everything smaller with one;
/// a mine lies still and takes its time.
fn hitpoints(weapon: &WeaponDefinition) -> f32 {
    if weapon.effect == Some(WeaponEffect::HardToIntercept) {
        return 8.0;
    }
    match kind_of(weapon) {
        ProjectileKind::Slug | ProjectileKind::SwarmRocket => 4.0,
        ProjectileKind::Missile => 7.0,
        ProjectileKind::Mine => 12.0,
        ProjectileKind::Torpedo => 14.0,
    }
}

fn mount_of(world: &World, shot: &PendingShot) -> Option<&'static HardpointDefinition> {
    let class = world.get::<ShipState>(shot.owner)?.class;
    let inventory = world.get::<crate::ModuleInventory>(shot.owner)?;
    let hardpoint = inventory.hardpoints.get(shot.hardpoint_index)?;
    class.hardpoint_definitions.get(hardpoint.definition_index)
}

/// Where a shot of `speed` meets a target that keeps its velocity; the target
/// itself when it cannot be caught.
pub fn intercept_point(muzzle: Vec3, target: Vec3, velocity: Vec3, speed: f32) -> Vec3 {
    let offset = target - muzzle;
    let a = velocity.length_squared() - speed * speed;
    let b = 2.0 * offset.dot(velocity);
    let c = offset.length_squared();
    let time = if a.abs() < 1e-3 {
        (b < 0.0).then_some(-c / b)
    } else {
        let discriminant = b * b - 4.0 * a * c;
        (discriminant >= 0.0).then(|| {
            let root = discriminant.sqrt();
            let (first, second) = ((-b - root) / (2.0 * a), (-b + root) / (2.0 * a));
            match (first > 0.0, second > 0.0) {
                (true, true) => first.min(second),
                (true, false) => first,
                _ => second,
            }
        })
    };
    match time {
        Some(time) if time.is_finite() && time > 0.0 => target + velocity * time,
        _ => target,
    }
}

/// Direction a projectile leaves the mount in: at its target, or at the lead
/// point of an unguided one, as far as the arc of the mount allows.
fn launch_direction(world: &World, shot: &PendingShot) -> Vec3 {
    let Some(mut aim) = installation_frame(world, shot.target)
        .map(|station| station.hit_point(shot.muzzle_position, None))
        .or_else(|| world.get::<Position>(shot.target).map(|p| p.0))
    else {
        return shot.direction;
    };
    if let Delivery::Projectile { speed } = shot.weapon.delivery
        && let Some(velocity) = world.get::<Velocity>(shot.target)
    {
        aim = intercept_point(shot.muzzle_position, aim, velocity.0, speed);
    }
    let direction = (aim - shot.muzzle_position).normalize_or_zero();
    if direction == Vec3::ZERO {
        return shot.direction;
    }
    let (Some(definition), Some(heading)) =
        (mount_of(world, shot), world.get::<Heading>(shot.owner))
    else {
        return direction;
    };
    let local =
        ship_to_hardpoint_direction(world_to_local_direction(direction, *heading), definition);
    let clamped = clamp_direction_to_arc(local, &definition.arc_for(shot.weapon));
    local_to_world_direction(hardpoint_to_ship_direction(clamped, definition), *heading)
}

/// The direction past the target of a shot that misses it, or `None` if its
/// luck does not miss it.  An unguided shot passes where the target will be.
fn miss_direction(world: &World, shot: &PendingShot, speed: f32, luck: f32) -> Option<Vec3> {
    let size = accuracy::target_size(world, shot.target);
    if !accuracy::misses(shot.weapon, luck, size) {
        return None;
    }
    let class = world.get::<ShipState>(shot.target)?.class.id;
    let mut aim = world.get::<Position>(shot.target)?.0;
    if let Some(velocity) = world.get::<Velocity>(shot.target) {
        aim = intercept_point(shot.muzzle_position, aim, velocity.0, speed);
    }
    let turn = accuracy::miss_turn(shot.weapon, luck, size);
    (accuracy::passing_point(shot.muzzle_position, aim, class, turn) - shot.muzzle_position)
        .try_normalize()
}

/// Turn a solved shot into its projectiles; a swarm leaves as many.  One that
/// misses flies past its target and does not home.
pub(crate) fn launch(world: &mut World, shot: &PendingShot, luck: f32) {
    let (speed, homing) = match shot.weapon.delivery {
        Delivery::Projectile { speed } => (speed, false),
        Delivery::Homing { speed, .. } => (speed, true),
        Delivery::Instant | Delivery::Mine => return,
    };
    announce_shot(world, shot);
    let past = miss_direction(world, shot, speed, luck);
    if past.is_some() {
        let size = accuracy::target_size(world, shot.target);
        announce_miss(world, shot, accuracy::miss_turn(shot.weapon, luck, size));
    }
    let direction = past.unwrap_or_else(|| launch_direction(world, shot));
    let target = past.is_none().then_some(shot.target);
    let reach = if homing { HOMING_REACH_FACTOR } else { 1.0 };
    let count = if shot.weapon.family == WeaponFamily::SwarmMissile {
        shot.weapon.projectiles.max(1)
    } else {
        1
    };
    let right = direction.any_orthonormal_vector();
    let up = direction.cross(right);
    for index in 0..count {
        let direction = if count > 1 {
            let (sin, cos) =
                (core::f32::consts::TAU * f32::from(index) / f32::from(count)).sin_cos();
            (direction + (right * cos + up * sin) * SWARM_SPREAD.tan()).normalize_or_zero()
        } else {
            direction
        };
        let id = next_id(world);
        world.spawn(Projectile {
            id,
            kind: kind_of(shot.weapon),
            weapon: shot.weapon,
            owner: shot.owner,
            source: shot.source,
            hardpoint_index: shot.hardpoint_index,
            target,
            position: shot.muzzle_position,
            direction,
            damage: shot.damage / f32::from(count),
            hitpoints: hitpoints(shot.weapon),
            remaining_seconds: shot.weapon.range * reach / speed,
            luck,
            pierced: None,
            last_salvo: 0,
            salvos_met: 0,
        });
    }
}

/// Lay a mine just astern of the ship.
pub(crate) fn lay_mine(world: &mut World, shot: &PendingShot) {
    let (Some(position), Some(heading), Some(state)) = (
        world.get::<Position>(shot.owner).map(|p| p.0),
        world.get::<Heading>(shot.owner).copied(),
        world.get::<ShipState>(shot.owner),
    ) else {
        return;
    };
    let astern = crate::hull_spheres(state.class.id)
        .iter()
        .map(|&(z, radius)| z + radius)
        .fold(0.0, f32::max);
    let position = position - heading.forward() * (astern + 5.0);
    let id = next_id(world);
    world.spawn(Projectile {
        id,
        kind: ProjectileKind::Mine,
        weapon: shot.weapon,
        owner: shot.owner,
        source: shot.source,
        hardpoint_index: shot.hardpoint_index,
        target: None,
        position,
        direction: heading.forward(),
        damage: shot.damage,
        hitpoints: hitpoints(shot.weapon),
        remaining_seconds: MINE_LIFETIME_SECONDS,
        luck: 0.0,
        pierced: None,
        last_salvo: 0,
        salvos_met: 0,
    });
    push_combat_event(
        world,
        CombatEvent::MineLaid {
            owner: shot.owner,
            weapon: shot.weapon,
            position,
        },
    );
}

/// Throw `count` decoys out to all sides of `ship` as one salvo.
pub(crate) fn spawn_decoys(world: &mut World, ship: Entity, count: u32) {
    let (Some(position), Some(heading)) = (
        world.get::<Position>(ship).map(|p| p.0),
        world.get::<Heading>(ship).copied(),
    ) else {
        return;
    };
    let carried = world.get::<Velocity>(ship).map_or(Vec3::ZERO, |v| v.0);
    world.init_resource::<ProjectileCounter>();
    let salvo = {
        let mut counter = world.resource_mut::<ProjectileCounter>();
        counter.salvo += 1;
        counter.salvo
    };
    for index in 0..count {
        let angle = core::f32::consts::TAU * index as f32 / count as f32;
        let (sin, cos) = angle.sin_cos();
        // Mostly sideways and astern, alternating above and below.
        let lift = if index % 2 == 0 { 0.35 } else { -0.35 };
        let out = local_to_world_direction(Vec3::new(sin, lift, cos).normalize(), heading);
        let id = next_id(world);
        world.spawn(Decoy {
            id,
            owner: ship,
            salvo,
            position,
            velocity: carried + out * DECOY_SPEED,
            remaining_seconds: DECOY_LIFETIME_SECONDS,
            claimed: false,
        });
    }
}

/// Remove every projectile, mine and decoy.
pub fn clear_projectiles(world: &mut World) {
    let mut found = world
        .query_filtered::<Entity, Or<(With<Projectile>, With<Decoy>)>>()
        .iter(world)
        .collect::<Vec<_>>();
    found.sort_by_key(|entity| entity.to_bits());
    for entity in found {
        world.despawn(entity);
    }
}

/// Something a projectile can run into.
struct Obstacle {
    entity: Entity,
    /// Size of a ship, `None` for everything else.
    size: Option<ShipSize>,
    body: Body,
}

enum Body {
    Ship {
        center: Vec3,
        spheres: Vec<(Vec3, f32)>,
    },
    Station(StationFrame),
    /// A finished ship held by a shipyard: it stops shots and takes no damage.
    Held(crate::tractor::Obstacle),
    PlainStation(Vec3),
    Asteroid(Vec3, f32),
}

impl Obstacle {
    /// Whether `projectile` goes past this ship: it neither touches it nor
    /// sets off beside it, and its blast spares it.
    fn dodges(&self, projectile: &Projectile) -> bool {
        self.size
            .is_some_and(|size| accuracy::misses(projectile.weapon, projectile.luck, Some(size)))
    }

    /// Distance from `point` to the hull, zero inside.
    fn distance(&self, point: Vec3) -> f32 {
        match &self.body {
            Body::Ship { spheres, .. } => spheres
                .iter()
                .map(|&(center, radius)| (center.distance(point) - radius).max(0.0))
                .fold(f32::MAX, f32::min),
            Body::Station(station) => {
                let local = station.local(point);
                station
                    .hull()
                    .iter()
                    .map(|b| local.distance(local.clamp(b.min, b.max)))
                    .fold(f32::MAX, f32::min)
            }
            Body::Held(hull) => {
                let local = hull.rotation.inverse() * (point - hull.position);
                hull.hull
                    .iter()
                    .map(|b| local.distance(local.clamp(b.min, b.max)))
                    .fold(f32::MAX, f32::min)
            }
            Body::PlainStation(center) => (center.distance(point) - PLAIN_STATION_RADIUS).max(0.0),
            Body::Asteroid(center, radius) => (center.distance(point) - radius).max(0.0),
        }
    }

    /// Distance along the ray at which it enters the body.
    fn entry(&self, from: Vec3, direction: Vec3) -> Option<f32> {
        match &self.body {
            Body::Ship { spheres, .. } => spheres
                .iter()
                .filter_map(|&(center, radius)| sphere_entry(from, direction, center, radius))
                .min_by(f32::total_cmp),
            Body::Station(station) => {
                let local = station.local(from);
                let direction = station.rotation().inverse() * direction;
                station
                    .hull()
                    .iter()
                    .filter_map(|&b| ray_entry(local, direction, b))
                    .min_by(f32::total_cmp)
            }
            Body::Held(hull) => {
                let inverse = hull.rotation.inverse();
                let local = inverse * (from - hull.position);
                hull.hull
                    .iter()
                    .filter_map(|&b| ray_entry(local, inverse * direction, b))
                    .min_by(f32::total_cmp)
            }
            Body::PlainStation(center) => {
                sphere_entry(from, direction, *center, PLAIN_STATION_RADIUS)
            }
            Body::Asteroid(center, radius) => sphere_entry(from, direction, *center, *radius),
        }
    }

    fn aim_point(&self, from: Vec3) -> Vec3 {
        match &self.body {
            Body::Ship { center, .. } => *center,
            Body::Station(station) => station.hit_point(from, None),
            Body::Held(hull) => hull.position,
            Body::PlainStation(center) | Body::Asteroid(center, _) => *center,
        }
    }
}

fn sphere_entry(from: Vec3, direction: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    if from.distance_squared(center) <= radius * radius {
        return Some(0.0);
    }
    ray_sphere_hit(from, direction, center, radius)
}

/// Ships and stations that can be hit, and asteroids that are in the way.
fn obstacles(world: &mut World) -> Vec<Obstacle> {
    let mut ships = world
        .query_filtered::<(Entity, &ShipState), Without<EscapePodEjected>>()
        .iter(world)
        .filter(|(_, state)| state.hull > 0.0)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    ships.sort_by_key(|entity| entity.to_bits());
    let mut found = ships
        .into_iter()
        .filter_map(|entity| {
            // Docked ships have no spheres.
            let spheres = ship_spheres(world, entity)?;
            let center = world.get::<Position>(entity)?.0;
            Some(Obstacle {
                entity,
                size: accuracy::target_size(world, entity),
                body: Body::Ship { center, spheres },
            })
        })
        .collect::<Vec<_>>();
    if let Some(sector) = world
        .get_resource::<TestSector>()
        .map(|s| (s.id, s.stations.clone()))
    {
        let (sector, plain) = sector;
        found.extend(
            stations_in(world, sector)
                .into_iter()
                .filter(|frame| world.get::<StationHull>(frame.entity).is_some())
                .map(|frame| Obstacle {
                    entity: frame.entity,
                    size: None,
                    body: Body::Station(frame),
                }),
        );
        for entity in plain {
            if world.get::<StationHull>(entity).is_some()
                && world.get::<crate::Installation>(entity).is_none()
                && let Some(position) = world.get::<Position>(entity)
            {
                found.push(Obstacle {
                    entity,
                    size: None,
                    body: Body::PlainStation(position.0),
                });
            }
        }
    }
    if let Some(sector) = world.get_resource::<TestSector>().map(|s| s.id) {
        found.extend(held_hulls(world, sector).into_iter().map(|hull| Obstacle {
            entity: Entity::PLACEHOLDER,
            size: None,
            body: Body::Held(hull),
        }));
    }
    let mut asteroids = world
        .query::<(Entity, &Position, &Asteroid)>()
        .iter(world)
        .map(|(entity, position, asteroid)| Obstacle {
            entity,
            size: None,
            body: Body::Asteroid(position.0, asteroid.radius),
        })
        .collect::<Vec<_>>();
    asteroids.sort_by_key(|obstacle| obstacle.entity.to_bits());
    found.extend(asteroids);
    found
}

fn steer(direction: Vec3, desired: Vec3, max_angle: f32) -> Vec3 {
    if angle_between(direction, desired) <= max_angle {
        return desired;
    }
    let axis = direction
        .cross(desired)
        .try_normalize()
        .unwrap_or_else(|| direction.any_orthonormal_vector());
    (Quat::from_axis_angle(axis, max_angle) * direction).normalize_or_zero()
}

/// The explosion of `projectile` at `point`: every hull within its radius but
/// that of its owner takes the damage, unless a station shields it.
fn explode(world: &mut World, projectile: &Projectile, point: Vec3, obstacles: &[Obstacle]) {
    let radius = projectile.weapon.blast_radius;
    let hits = obstacles
        .iter()
        .filter(|obstacle| {
            obstacle.entity != projectile.owner
                && !obstacle.dodges(projectile)
                && !matches!(obstacle.body, Body::Asteroid(..) | Body::Held(_))
                && obstacle.distance(point) <= radius
        })
        .filter(|obstacle| {
            !obstacles.iter().any(|wall| match wall.body {
                Body::Station(station) if wall.entity != obstacle.entity => {
                    station.blocks(point, obstacle.aim_point(point))
                }
                Body::Held(hull) => hull.blocks(point, obstacle.aim_point(point)),
                _ => false,
            })
        })
        .map(|obstacle| (obstacle.entity, hit_of(projectile)))
        .collect::<Vec<_>>();
    apply_hits(world, &hits);
}

fn hit_of(projectile: &Projectile) -> Hit {
    Hit {
        damage: projectile.damage,
        weapon: projectile.weapon,
        owner: projectile.owner,
        source: projectile.source,
    }
}

fn impact(world: &mut World, projectile: &Projectile, target: Option<Entity>, position: Vec3) {
    push_combat_event(
        world,
        CombatEvent::ProjectileImpact {
            weapon: projectile.weapon,
            owner: projectile.owner,
            target,
            position,
        },
    );
}

/// Offer the decoys of its target to every homing projectile.  Each decoy
/// draws one; a hardened one ignores every second salvo it meets.
fn lure(world: &mut World, projectiles: &mut [(Entity, Projectile)]) {
    let mut decoys = world
        .query::<(Entity, &Decoy)>()
        .iter(world)
        .map(|(entity, decoy)| (entity, *decoy))
        .collect::<Vec<_>>();
    if decoys.is_empty() {
        return;
    }
    decoys.sort_by_key(|(_, decoy)| decoy.id);
    let salvo_count = decoys.iter().map(|(_, d)| d.salvo).max().unwrap_or(0);
    for (_, projectile) in projectiles.iter_mut() {
        if !matches!(projectile.weapon.delivery, Delivery::Homing { .. }) {
            continue;
        }
        for salvo in projectile.last_salvo + 1..=salvo_count {
            let Some(owner) = projectile.target else {
                break;
            };
            let in_reach = |decoy: &Decoy| {
                decoy.salvo == salvo
                    && decoy.owner == owner
                    && decoy.position.distance(projectile.position) <= DECOY_LURE_RANGE
            };
            if !decoys.iter().any(|(_, decoy)| in_reach(decoy)) {
                continue;
            }
            projectile.last_salvo = salvo;
            projectile.salvos_met += 1;
            if projectile.weapon.effect == Some(WeaponEffect::IgnoresEverySecondDecoy)
                && projectile.salvos_met % 2 == 1
            {
                continue;
            }
            let nearest = decoys
                .iter_mut()
                .filter(|(_, decoy)| !decoy.claimed && in_reach(decoy))
                .min_by(|a, b| {
                    a.1.position
                        .distance_squared(projectile.position)
                        .total_cmp(&b.1.position.distance_squared(projectile.position))
                });
            if let Some((entity, decoy)) = nearest {
                decoy.claimed = true;
                projectile.target = Some(*entity);
                push_combat_event(
                    world,
                    CombatEvent::ProjectileDecoyed {
                        weapon: projectile.weapon,
                        position: projectile.position,
                    },
                );
            }
        }
    }
    for (entity, decoy) in decoys {
        if let Some(mut live) = world.get_mut::<Decoy>(entity) {
            live.claimed = decoy.claimed;
        }
    }
}

/// Move decoys and projectiles one step and let whatever they reach take it.
pub(crate) fn advance_projectiles(world: &mut World, dt: f32) {
    let mut decoys = world
        .query::<(Entity, &Decoy)>()
        .iter(world)
        .map(|(entity, decoy)| (decoy.id, entity))
        .collect::<Vec<_>>();
    decoys.sort_unstable_by_key(|(id, _)| *id);
    for (_, entity) in decoys {
        let Some(mut decoy) = world.get_mut::<Decoy>(entity) else {
            continue;
        };
        let velocity = decoy.velocity;
        decoy.position += velocity * dt;
        decoy.remaining_seconds -= dt;
        if decoy.remaining_seconds <= 0.0 {
            world.despawn(entity);
        }
    }

    let mut projectiles = world
        .query::<(Entity, &Projectile)>()
        .iter(world)
        .map(|(entity, projectile)| (entity, projectile.clone()))
        .collect::<Vec<_>>();
    if projectiles.is_empty() {
        return;
    }
    projectiles.sort_by_key(|(_, projectile)| projectile.id);
    lure(world, &mut projectiles);
    let obstacles = obstacles(world);

    for (entity, mut projectile) in projectiles {
        let spent = if projectile.kind == ProjectileKind::Mine {
            step_mine(world, &projectile, &obstacles)
        } else {
            step_flight(world, &mut projectile, &obstacles, dt)
        };
        projectile.remaining_seconds -= dt;
        if spent || projectile.remaining_seconds <= 0.0 {
            world.despawn(entity);
        } else if let Some(mut live) = world.get_mut::<Projectile>(entity) {
            *live = projectile;
        }
    }
}

/// Whether the mine went off: any ship but its owner within the trigger radius.
fn step_mine(world: &mut World, mine: &Projectile, obstacles: &[Obstacle]) -> bool {
    let Some(victim) = obstacles
        .iter()
        .filter(|obstacle| {
            obstacle.entity != mine.owner && matches!(obstacle.body, Body::Ship { .. })
        })
        .map(|obstacle| (obstacle.entity, obstacle.distance(mine.position)))
        .filter(|&(_, distance)| distance <= mine.weapon.range)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
    else {
        return false;
    };
    impact(world, mine, Some(victim), mine.position);
    if mine.weapon.blast_radius > 0.0 {
        explode(world, mine, mine.position, obstacles);
    } else {
        apply_hits(world, &[(victim, hit_of(mine))]);
    }
    true
}

/// Whether the projectile is used up.
fn step_flight(
    world: &mut World,
    projectile: &mut Projectile,
    obstacles: &[Obstacle],
    dt: f32,
) -> bool {
    let from = projectile.position;
    let mut decoy = None;
    let mut target = None;
    if let Some(entity) = projectile.target {
        if let Some(found) = world.get::<Decoy>(entity) {
            decoy = Some((entity, found.position));
        } else {
            target = obstacles.iter().find(|obstacle| obstacle.entity == entity);
            if target.is_none() {
                projectile.target = None;
            }
        }
    }
    if let Delivery::Homing { turn_rate, .. } = projectile.weapon.delivery
        && let Some(aim) = decoy
            .map(|(_, position)| position)
            .or_else(|| target.map(|obstacle| obstacle.aim_point(from)))
        && let Some(desired) = (aim - from).try_normalize()
    {
        projectile.direction = steer(projectile.direction, desired, turn_rate * dt);
    }
    let direction = projectile.direction;
    let length = projectile.speed() * dt;

    // A station's own projectiles do not pass through its hull either.
    let hit = obstacles
        .iter()
        .filter(|obstacle| {
            (obstacle.entity != projectile.owner || matches!(obstacle.body, Body::Station(_)))
                && Some(obstacle.entity) != projectile.pierced
                && !obstacle.dodges(projectile)
        })
        .filter_map(|obstacle| {
            obstacle
                .entry(from, direction)
                .filter(|&along| along <= length)
                .map(|along| (along, obstacle))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let decoy_hit = decoy.and_then(|(entity, position)| {
        sphere_entry(from, direction, position, DECOY_RADIUS)
            .filter(|&along| along <= length)
            .map(|along| (entity, along))
    });
    if let Some((decoy, along)) = decoy_hit
        && hit.as_ref().is_none_or(|(hull, _)| along <= *hull)
    {
        world.despawn(decoy);
        return true;
    }

    let Some((along, obstacle)) = hit else {
        projectile.position = from + direction * length;
        // A blast warhead goes off when it comes close to its target.
        if projectile.weapon.blast_radius > 0.0
            && let Some(target) = target
            && target.distance(projectile.position) <= projectile.weapon.blast_radius * 0.5
        {
            impact(world, projectile, Some(target.entity), projectile.position);
            explode(world, projectile, projectile.position, obstacles);
            return true;
        }
        return false;
    };
    let point = from + direction * along;
    let rock = matches!(obstacle.body, Body::Asteroid(..) | Body::Held(_));
    // Nobody is hit by running into a rock, a held ship or back into the own
    // station.
    let wall = rock || obstacle.entity == projectile.owner;
    impact(world, projectile, (!wall).then_some(obstacle.entity), point);
    if projectile.weapon.blast_radius > 0.0 {
        explode(world, projectile, point, obstacles);
        return true;
    }
    if wall {
        return true;
    }
    apply_hits(world, &[(obstacle.entity, hit_of(projectile))]);
    // A penetrator goes on through one ship.
    if let Some(WeaponEffect::Pierce { damage_fraction }) = projectile.weapon.effect
        && projectile.pierced.is_none()
        && matches!(obstacle.body, Body::Ship { .. })
    {
        projectile.pierced = Some(obstacle.entity);
        projectile.damage *= damage_fraction;
        projectile.target = None;
        projectile.position = point;
        return false;
    }
    true
}

/// A point defense shot: its damage counts as it is against the hit points of
/// a projectile; flak reaches every threat around it.
pub(crate) fn intercept(world: &mut World, shot: &PendingShot) {
    let Some(aimed) = world.get::<Projectile>(shot.target) else {
        return;
    };
    let center = aimed.position;
    push_combat_event(
        world,
        CombatEvent::PointDefenseFired {
            owner: shot.owner,
            hardpoint_index: shot.hardpoint_index,
            weapon: shot.weapon,
            from: shot.muzzle_position,
            to: center,
        },
    );
    let radius = shot.weapon.blast_radius;
    let mut hit = world
        .query::<(Entity, &Projectile)>()
        .iter(world)
        .filter(|(entity, projectile)| {
            *entity == shot.target
                || (radius > 0.0
                    && projectile.position.distance(center) <= radius
                    && crate::fire_control::threatens(world, shot.owner, projectile))
        })
        .map(|(entity, projectile)| (projectile.id, entity))
        .collect::<Vec<_>>();
    hit.sort_unstable_by_key(|(id, _)| *id);
    for (_, entity) in hit {
        let Some(mut projectile) = world.get_mut::<Projectile>(entity) else {
            continue;
        };
        projectile.hitpoints -= shot.damage;
        if projectile.hitpoints > 0.0 {
            continue;
        }
        let (weapon, position) = (projectile.weapon, projectile.position);
        world.despawn(entity);
        push_combat_event(
            world,
            CombatEvent::ProjectileIntercepted {
                weapon,
                by: shot.owner,
                position,
            },
        );
    }
}
