//! Who fires at what without being told: the turret modes of a player ship,
//! the memory of its attackers, point defense and mining beams on weapon
//! mounts.  Every step picks anew, before energy is allocated.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::definitions::{HardpointDefinition, WeaponDefinition};
use crate::hardpoints::{
    HardpointInstance, muzzle_world_position, ship_to_hardpoint_direction, world_to_local_direction,
};
use crate::installation::{Installation, StationFrame, stations_in};
use crate::mining::{Asteroid, asteroid_surface_point};
use crate::modules::ModuleInventory;
use crate::projectiles::Projectile;
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::station_turrets::{GRIEVANCE_SECONDS, Grievances, Hostile, StationTurrets};
use crate::tractor::Obstacle;
use crate::weapon_geometry::{direction_occluded_by_self, occlusion_origin_local};
use crate::weapons::{Delivery, WeaponFamily};
use crate::yard::{held_hulls, hulls_block};
use crate::{DockedTo, EscapePodEjected, Heading, PlayerShip, Position, TestSector};

/// One setting for every rotating gun of a player ship.  Launchers, point
/// defense, mining beams and fixed weapons do not follow it.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TurretMode {
    /// Only at those who hit the ship within [`GRIEVANCE_SECONDS`].
    #[default]
    Defend,
    /// The selected target; a turret that cannot reach it acts as in
    /// [`Self::Defend`].
    MyTarget,
    /// Every enemy in reach and arc: marked [`Hostile`], an attacker, or a
    /// station that counts the ship as hostile.
    FireAtWill,
    /// Nothing, and the turrets draw no energy.
    Off,
}

impl TurretMode {
    pub const ALL: [Self; 4] = [Self::Defend, Self::MyTarget, Self::FireAtWill, Self::Off];

    /// Stable identifier for saves.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Defend => "defend",
            Self::MyTarget => "my_target",
            Self::FireAtWill => "fire_at_will",
            Self::Off => "off",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Defend => "Verteidigen",
            Self::MyTarget => "Mein Ziel",
            Self::FireAtWill => "Feuer frei",
            Self::Off => "Aus",
        }
    }
}

pub fn turret_mode(world: &World, ship: Entity) -> TurretMode {
    world.get::<TurretMode>(ship).copied().unwrap_or_default()
}

/// Set the mode of a player ship; `false` for anything else.
pub fn set_turret_mode(world: &mut World, ship: Entity, mode: TurretMode) -> bool {
    if world.get::<PlayerShip>(ship).is_none() || world.get::<ShipState>(ship).is_none() {
        return false;
    }
    world.entity_mut(ship).insert(mode);
    true
}

/// Who hit this player ship lately, ships and stations alike.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct Attackers(pub Vec<Attacker>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attacker {
    pub entity: Entity,
    pub seconds: f32,
}

/// `victim` was hit by `attacker`.  Only player ships take note.
pub fn record_attack(world: &mut World, victim: Entity, attacker: Entity) {
    // Remembered for the pilot, for ships under orders and for stations they guard.
    let remembered = world.get::<PlayerShip>(victim).is_some()
        || world.get::<crate::ShipOrders>(victim).is_some()
        || world.get::<crate::Station>(victim).is_some();
    if victim == attacker || !remembered {
        return;
    }
    let mut attackers = world.get::<Attackers>(victim).cloned().unwrap_or_default();
    match attackers
        .0
        .iter_mut()
        .find(|known| known.entity == attacker)
    {
        Some(known) => known.seconds = GRIEVANCE_SECONDS,
        None => attackers.0.push(Attacker {
            entity: attacker,
            seconds: GRIEVANCE_SECONDS,
        }),
    }
    world.entity_mut(victim).insert(attackers);
}

pub(crate) fn advance_attackers(world: &mut World, dt: f32) {
    let mut query = world.query::<&mut Attackers>();
    for mut attackers in query.iter_mut(world) {
        if attackers.0.is_empty() {
            continue;
        }
        for attacker in &mut attackers.0 {
            attacker.seconds -= dt;
        }
        attackers.0.retain(|attacker| attacker.seconds > 0.0);
    }
}

/// How a mount decides when to fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireControl {
    /// On the player's trigger at the player's target.
    Manual,
    /// A rotating gun of a player ship, following its [`TurretMode`].
    Turret,
    /// On its own against projectiles and mines.
    PointDefense,
    /// On the trigger, at the selected or nearest asteroid.
    Mining,
}

pub fn fire_control(
    world: &World,
    ship: Entity,
    definition: &HardpointDefinition,
    weapon: &WeaponDefinition,
) -> FireControl {
    match weapon.family {
        WeaponFamily::PointDefense => FireControl::PointDefense,
        WeaponFamily::MiningBeam => FireControl::Mining,
        family
            if !family.is_launcher()
                && definition.is_rotating()
                && world.get::<PlayerShip>(ship).is_some() =>
        {
            FireControl::Turret
        }
        _ => FireControl::Manual,
    }
}

/// The mount as the solver sees it: target and gates according to who
/// controls it.  Turrets and point defense need no trigger.
pub(crate) fn mount_view(
    hardpoint: &HardpointInstance,
    control: FireControl,
    mode: TurretMode,
) -> HardpointInstance {
    let mut view = hardpoint.clone();
    match control {
        FireControl::Manual => {}
        FireControl::Turret => {
            view.target = hardpoint.auto_target.or(match mode {
                TurretMode::MyTarget => hardpoint.target,
                _ => None,
            });
            view.triggered = true;
            view.enabled &= mode != TurretMode::Off;
        }
        FireControl::PointDefense => {
            view.target = hardpoint.auto_target;
            view.triggered = true;
        }
        FireControl::Mining => view.target = hardpoint.auto_target,
    }
    view
}

/// What a mount can be aimed at.
struct Candidate {
    entity: Entity,
    position: Vec3,
    /// Set when `entity` is a modelled station: aimed at on its hull.
    station: Option<StationFrame>,
}

/// A vessel a turret may shoot: standing, outside a dock and, for a station,
/// in this sector.
fn vessel(world: &World, entity: Entity, stations: &[StationFrame]) -> Option<Candidate> {
    let hull = world
        .get::<ShipState>(entity)
        .map(|state| state.hull)
        .or_else(|| world.get::<StationHull>(entity).map(|hull| hull.hull))?;
    if hull <= 0.0
        || world.get::<EscapePodEjected>(entity).is_some()
        || world.get::<DockedTo>(entity).is_some()
    {
        return None;
    }
    let station = stations
        .iter()
        .find(|frame| frame.entity == entity)
        .copied();
    if station.is_none() && world.get::<Installation>(entity).is_some() {
        return None;
    }
    Some(Candidate {
        entity,
        position: world.get::<Position>(entity)?.0,
        station,
    })
}

struct Mount<'a> {
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    muzzle: Vec3,
    heading: Heading,
    state: &'a ShipState,
    /// Finished ships held by a shipyard.
    held: &'a [Obstacle],
}

impl Mount<'_> {
    /// Distance to `point` if the mount can reach, aim at and see it.
    fn reach(&self, point: Vec3, target: Option<Entity>, stations: &[StationFrame]) -> Option<f32> {
        let offset = point - self.muzzle;
        let distance = offset.length();
        if distance <= 0.0 {
            return None;
        }
        let ship_local = world_to_local_direction(offset / distance, self.heading);
        let local = ship_to_hardpoint_direction(ship_local, self.definition);
        let arc = self.definition.arc_for(self.weapon);
        let blocked = direction_occluded_by_self(
            occlusion_origin_local(self.definition),
            ship_local.normalize_or_zero(),
            distance,
            self.state.class.self_occlusion_boxes,
        ) || stations
            .iter()
            .any(|station| Some(station.entity) != target && station.blocks(self.muzzle, point))
            || hulls_block(self.held, self.muzzle, point);
        (arc.contains_local_direction(local, distance) && !blocked).then_some(distance)
    }

    /// The nearest candidate within the angles of the arc, however far away.
    fn nearest_to_track<'b>(
        &self,
        candidates: impl Iterator<Item = &'b Candidate>,
    ) -> Option<Entity> {
        candidates
            .filter_map(|candidate| {
                let offset = candidate.position - self.muzzle;
                let distance = offset.length();
                let ship_local = world_to_local_direction(offset.normalize_or_zero(), self.heading);
                let local = ship_to_hardpoint_direction(ship_local, self.definition);
                self.definition
                    .arc_for(self.weapon)
                    .contains_direction(local)
                    .then_some((candidate.entity, distance))
            })
            .min_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| a.0.to_bits().cmp(&b.0.to_bits()))
            })
            .map(|(entity, _)| entity)
    }

    fn nearest<'b>(
        &self,
        candidates: impl Iterator<Item = &'b Candidate>,
        stations: &[StationFrame],
    ) -> Option<Entity> {
        candidates
            .filter_map(|candidate| {
                let point = candidate.station.map_or(candidate.position, |station| {
                    station.hit_point(self.muzzle, None)
                });
                self.reach(point, Some(candidate.entity), stations)
                    .map(|distance| (candidate.entity, distance))
            })
            .min_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| a.0.to_bits().cmp(&b.0.to_bits()))
            })
            .map(|(entity, _)| entity)
    }
}

/// Everything about the world a ship's mounts choose from.
struct Surroundings {
    stations: Vec<StationFrame>,
    held: Vec<Obstacle>,
    /// Attackers still remembered.
    attackers: Vec<Candidate>,
    /// Attackers, marked ships and stations that are after the ship.
    enemies: Vec<Candidate>,
}

fn surroundings(world: &mut World, ship: Entity, sector: u32) -> Surroundings {
    let stations = stations_in(world, sector);
    let attackers = world
        .get::<Attackers>(ship)
        .map(|attackers| attackers.0.iter().map(|a| a.entity).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut enemies = attackers.clone();
    let mut marked = world
        .query_filtered::<Entity, With<Hostile>>()
        .iter(world)
        .collect::<Vec<_>>();
    marked.extend(
        world
            .query::<(Entity, &Grievances, &StationTurrets)>()
            .iter(world)
            .filter(|(_, grievances, turrets)| {
                grievances.0.iter().any(|g| g.ship == ship)
                    || turrets.0.iter().any(|turret| turret.target == Some(ship))
            })
            .map(|(entity, ..)| entity),
    );
    marked.sort_by_key(|entity| entity.to_bits());
    enemies.extend(marked);
    enemies.dedup();
    let vessels = |world: &World, entities: &[Entity]| {
        entities
            .iter()
            .filter(|&&entity| entity != ship)
            .filter_map(|&entity| vessel(world, entity, &stations))
            .collect::<Vec<_>>()
    };
    Surroundings {
        attackers: vessels(world, &attackers),
        enemies: vessels(world, &enemies),
        stations,
        held: held_hulls(world, sector),
    }
}

/// Whether point defense of `ship` regards `projectile` as a threat.
pub fn threatens(world: &World, ship: Entity, projectile: &Projectile) -> bool {
    if projectile.owner == ship || projectile.appears_as_cargo(ship) {
        return false;
    }
    matches!(projectile.weapon.delivery, Delivery::Mine)
        || projectile.target == Some(ship)
        || world.get::<Hostile>(projectile.owner).is_some()
        || world
            .get::<Attackers>(ship)
            .is_some_and(|a| a.0.iter().any(|a| a.entity == projectile.owner))
}

/// Choose the `auto_target` of every mount of `ship` that picks for itself.
pub(crate) fn select_targets(world: &mut World, ship: Entity) {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    let Some(state) = world.get::<ShipState>(ship).cloned() else {
        return;
    };
    let Some(inventory) = world.get::<ModuleInventory>(ship) else {
        return;
    };
    let automatic = inventory
        .hardpoints
        .iter()
        .enumerate()
        .filter_map(|(index, hardpoint)| {
            let module = inventory.module(hardpoint.module_instance_id?)?;
            let weapon = module.definition.weapon?;
            let definition = state
                .class
                .hardpoint_definitions
                .get(hardpoint.definition_index)?;
            let control = fire_control(world, ship, definition, weapon);
            (control != FireControl::Manual).then_some((
                index,
                control,
                definition,
                weapon,
                module.active && hardpoint.enabled,
                hardpoint.target,
            ))
        })
        .collect::<Vec<_>>();
    if automatic.is_empty() {
        return;
    }
    let (Some(position), Some(heading)) = (
        world.get::<Position>(ship).map(|position| position.0),
        world.get::<Heading>(ship).copied(),
    ) else {
        return;
    };
    let mode = turret_mode(world, ship);
    let around = surroundings(world, ship, sector);
    let threats = {
        let mut projectiles = world.query::<(Entity, &Projectile)>();
        let mut found = projectiles
            .iter(world)
            .filter(|(_, projectile)| threatens(world, ship, projectile))
            .map(|(entity, projectile)| (projectile.id, entity, projectile.position))
            .collect::<Vec<_>>();
        found.sort_by_key(|(id, ..)| *id);
        found
            .into_iter()
            .map(|(_, entity, position)| Candidate {
                entity,
                position,
                station: None,
            })
            .collect::<Vec<_>>()
    };
    let asteroids = {
        let mut query = world.query::<(Entity, &Position, &Asteroid)>();
        let mut found = query
            .iter(world)
            .filter(|(_, _, asteroid)| asteroid.ore_remaining > 0.0)
            .map(|(entity, position, asteroid)| (entity, position.0, asteroid.radius))
            .collect::<Vec<_>>();
        found.sort_by_key(|(entity, ..)| entity.to_bits());
        found
    };
    let docked = world.get::<DockedTo>(ship).is_some();

    let mut chosen = Vec::with_capacity(automatic.len());
    for (index, control, definition, weapon, powered, selected) in automatic {
        let mount = Mount {
            definition,
            weapon,
            muzzle: muzzle_world_position(position, heading, definition),
            heading,
            state: &state,
            held: &around.held,
        };
        let stations = &around.stations;
        let target = if docked || !powered {
            None
        } else {
            match control {
                // A threat still out of reach is tracked, so the turret
                // already points at it when it arrives.
                FireControl::PointDefense => mount
                    .nearest(threats.iter(), stations)
                    .or_else(|| mount.nearest_to_track(threats.iter())),
                FireControl::Mining => {
                    let surfaces = asteroids
                        .iter()
                        .map(|&(entity, center, radius)| Candidate {
                            entity,
                            position: asteroid_surface_point(mount.muzzle, center, radius),
                            station: None,
                        })
                        .collect::<Vec<_>>();
                    mount
                        .nearest(
                            surfaces.iter().filter(|c| Some(c.entity) == selected),
                            stations,
                        )
                        .or_else(|| mount.nearest(surfaces.iter(), stations))
                }
                _ => match mode {
                    TurretMode::Off => None,
                    TurretMode::Defend => mount.nearest(around.attackers.iter(), stations),
                    TurretMode::MyTarget => {
                        let selected = selected
                            .filter(|&target| target != ship)
                            .and_then(|target| vessel(world, target, stations));
                        mount
                            .nearest(selected.iter(), stations)
                            .or_else(|| mount.nearest(around.attackers.iter(), stations))
                    }
                    TurretMode::FireAtWill => mount.nearest(around.enemies.iter(), stations),
                },
            }
        };
        chosen.push((index, target));
    }

    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(ship) {
        for (index, target) in chosen {
            // Unchanged values must not trigger change detection.
            if inventory.hardpoints[index].auto_target != target {
                inventory.hardpoints[index].auto_target = target;
            }
        }
    }
}
