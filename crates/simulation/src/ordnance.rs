//! Projectiles, mines and decoys as plain data: kept with their sector while
//! another one is loaded, and handed to saves.
//!
//! A sector that is not loaded only counts down their lifetime; nothing moves
//! and nothing is hit.  Ships and stations of a sector get new entities when it
//! comes back, so while stored they are named by their place in it.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::accuracy::HitRandom;
use crate::definitions::WeaponDefinition;
use crate::projectiles::{
    Decoy, Projectile, ProjectileCounter, ProjectileKind, clear_projectiles, kind_of,
};
use crate::turrets::WeaponSource;

/// Who a stored projectile or decoy refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrdnanceRef {
    /// An entity that stays in the world: the player, a station of the docks
    /// or a ship that is no content of a sector.
    Kept(Entity),
    /// Station of the sector, by its place in the stored sector.
    Station(usize),
    /// Ship of the sector, by its place in the stored sector.
    Npc(usize),
    /// No longer anywhere.
    Gone,
}

impl OrdnanceRef {
    /// The entity behind it, given the stations and ships of the sector that
    /// was just loaded.  [`Entity::PLACEHOLDER`] stands for one that is gone.
    fn entity(self, stations: &[Entity], npcs: &[Entity]) -> Entity {
        match self {
            Self::Kept(entity) => Some(entity),
            Self::Station(index) => stations.get(index).copied(),
            Self::Npc(index) => npcs.get(index).copied(),
            Self::Gone => None,
        }
        .unwrap_or(Entity::PLACEHOLDER)
    }
}

/// What a projectile flies at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aim<R> {
    Body(R),
    /// A decoy, by its id.
    Decoy(u64),
}

/// Everything of a [`Projectile`]; `R` names ships and stations.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectileState<R> {
    pub id: u64,
    pub weapon: &'static WeaponDefinition,
    pub owner: R,
    pub source: WeaponSource,
    pub hardpoint_index: usize,
    pub target: Option<Aim<R>>,
    pub position: Vec3,
    pub direction: Vec3,
    pub damage: f32,
    pub hitpoints: f32,
    pub remaining_seconds: f32,
    /// Decides which ships it goes past, see [`crate::accuracy`].
    pub luck: f32,
    /// The ship a penetrator already went through.
    pub pierced: Option<R>,
    pub last_salvo: u64,
    pub salvos_met: u32,
}

impl<R> ProjectileState<R> {
    pub fn kind(&self) -> ProjectileKind {
        kind_of(self.weapon)
    }
}

/// Everything of a [`Decoy`].
#[derive(Debug, Clone, PartialEq)]
pub struct DecoyState<R> {
    pub id: u64,
    pub owner: R,
    pub salvo: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub remaining_seconds: f32,
    pub claimed: bool,
}

/// What flies or lies in one sector, in the order of the ids.
#[derive(Debug, Clone, PartialEq)]
pub struct Ordnance<R> {
    pub projectiles: Vec<ProjectileState<R>>,
    pub decoys: Vec<DecoyState<R>>,
}

impl<R> Default for Ordnance<R> {
    fn default() -> Self {
        Self {
            projectiles: Vec::new(),
            decoys: Vec::new(),
        }
    }
}

impl<R> Ordnance<R> {
    pub fn is_empty(&self) -> bool {
        self.projectiles.is_empty() && self.decoys.is_empty()
    }

    /// The same with every ship and station renamed.
    pub fn map<S>(&self, mut name: impl FnMut(&R) -> S) -> Ordnance<S> {
        Ordnance {
            projectiles: self
                .projectiles
                .iter()
                .map(|p| ProjectileState {
                    id: p.id,
                    weapon: p.weapon,
                    owner: name(&p.owner),
                    source: p.source,
                    hardpoint_index: p.hardpoint_index,
                    target: p.target.as_ref().map(|aim| match aim {
                        Aim::Body(body) => Aim::Body(name(body)),
                        Aim::Decoy(id) => Aim::Decoy(*id),
                    }),
                    position: p.position,
                    direction: p.direction,
                    damage: p.damage,
                    hitpoints: p.hitpoints,
                    remaining_seconds: p.remaining_seconds,
                    luck: p.luck,
                    pierced: p.pierced.as_ref().map(&mut name),
                    last_salvo: p.last_salvo,
                    salvos_met: p.salvos_met,
                })
                .collect(),
            decoys: self
                .decoys
                .iter()
                .map(|d| DecoyState {
                    id: d.id,
                    owner: name(&d.owner),
                    salvo: d.salvo,
                    position: d.position,
                    velocity: d.velocity,
                    remaining_seconds: d.remaining_seconds,
                    claimed: d.claimed,
                })
                .collect(),
        }
    }
}

/// Ordnance of the sectors that are not loaded.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct OrdnanceStore {
    pub sectors: BTreeMap<u32, Ordnance<OrdnanceRef>>,
}

/// Everything in flight in the loaded sector.
pub fn resident_ordnance(world: &World) -> Ordnance<Entity> {
    let mut decoys = Vec::new();
    let mut live = Vec::new();
    for entity in world.iter_entities() {
        if let Some(decoy) = entity.get::<Decoy>() {
            decoys.push((entity.id(), *decoy));
        }
        if let Some(projectile) = entity.get::<Projectile>() {
            live.push(projectile);
        }
    }
    decoys.sort_by_key(|(_, decoy)| decoy.id);
    live.sort_by_key(|projectile| projectile.id);
    let projectiles = live
        .into_iter()
        .map(|p| ProjectileState {
            id: p.id,
            weapon: p.weapon,
            owner: p.owner,
            source: p.source,
            hardpoint_index: p.hardpoint_index,
            target: p.target.map(|target| {
                decoys
                    .iter()
                    .find(|(entity, _)| *entity == target)
                    .map_or(Aim::Body(target), |(_, decoy)| Aim::Decoy(decoy.id))
            }),
            position: p.position,
            direction: p.direction,
            damage: p.damage,
            hitpoints: p.hitpoints,
            remaining_seconds: p.remaining_seconds,
            luck: p.luck,
            pierced: p.pierced,
            last_salvo: p.last_salvo,
            salvos_met: p.salvos_met,
        })
        .collect();
    let decoys = decoys
        .into_iter()
        .map(|(_, d)| DecoyState {
            id: d.id,
            owner: d.owner,
            salvo: d.salvo,
            position: d.position,
            velocity: d.velocity,
            remaining_seconds: d.remaining_seconds,
            claimed: d.claimed,
        })
        .collect();
    Ordnance {
        projectiles,
        decoys,
    }
}

/// Put `ordnance` into the loaded sector.
pub fn spawn_ordnance(world: &mut World, ordnance: &Ordnance<Entity>) {
    let decoys = ordnance
        .decoys
        .iter()
        .map(|d| {
            let entity = world
                .spawn(Decoy {
                    id: d.id,
                    owner: d.owner,
                    salvo: d.salvo,
                    position: d.position,
                    velocity: d.velocity,
                    remaining_seconds: d.remaining_seconds,
                    claimed: d.claimed,
                })
                .id();
            (d.id, entity)
        })
        .collect::<BTreeMap<_, _>>();
    for p in &ordnance.projectiles {
        let target = p.target.and_then(|aim| match aim {
            Aim::Body(body) => Some(body),
            Aim::Decoy(id) => decoys.get(&id).copied(),
        });
        world.spawn(Projectile {
            id: p.id,
            kind: p.kind(),
            weapon: p.weapon,
            owner: p.owner,
            source: p.source,
            hardpoint_index: p.hardpoint_index,
            target,
            position: p.position,
            direction: p.direction,
            damage: p.damage,
            hitpoints: p.hitpoints,
            remaining_seconds: p.remaining_seconds,
            luck: p.luck,
            pierced: p.pierced,
            last_salvo: p.last_salvo,
            salvos_met: p.salvos_met,
        });
    }
}

/// Forget everything in flight, stored sectors included, and start counting
/// and drawing hits anew.  For a new game.
pub fn reset_ordnance(world: &mut World) {
    clear_projectiles(world);
    world.insert_resource(OrdnanceStore::default());
    world.insert_resource(ProjectileCounter::default());
    world.insert_resource(HitRandom::default());
}

/// Move what flies in the loaded sector `id` into the store.  `stations` and
/// `npcs` are the ones stored with the sector, `leaving` everything that is
/// about to be despawned.
pub(crate) fn archive_ordnance(
    world: &mut World,
    id: u32,
    stations: &[Entity],
    npcs: &[Entity],
    leaving: &[Entity],
) {
    let live = resident_ordnance(world);
    clear_projectiles(world);
    world.init_resource::<OrdnanceStore>();
    if live.is_empty() {
        world.resource_mut::<OrdnanceStore>().sectors.remove(&id);
        return;
    }
    let stored = live.map(|&entity| {
        let place = |list: &[Entity]| list.iter().position(|&other| other == entity);
        if let Some(index) = place(stations) {
            OrdnanceRef::Station(index)
        } else if let Some(index) = place(npcs) {
            OrdnanceRef::Npc(index)
        } else if leaving.contains(&entity) || world.get_entity(entity).is_err() {
            OrdnanceRef::Gone
        } else {
            OrdnanceRef::Kept(entity)
        }
    });
    world
        .resource_mut::<OrdnanceStore>()
        .sectors
        .insert(id, stored);
}

/// Bring back what was stored with sector `id`, now loaded with `stations` and
/// `npcs`.
pub(crate) fn restore_ordnance(world: &mut World, id: u32, stations: &[Entity], npcs: &[Entity]) {
    let Some(stored) = world
        .get_resource_mut::<OrdnanceStore>()
        .and_then(|mut store| store.sectors.remove(&id))
    else {
        return;
    };
    let mut live = stored.map(|reference| reference.entity(stations, npcs));
    for projectile in &mut live.projectiles {
        // A target that is gone is no target any more.
        if projectile.target == Some(Aim::Body(Entity::PLACEHOLDER)) {
            projectile.target = None;
        }
    }
    spawn_ordnance(world, &live);
}

/// Run down the lifetime of everything in the stored sectors.
pub(crate) fn advance_stored_ordnance(world: &mut World, dt: f32) {
    let Some(mut store) = world.get_resource_mut::<OrdnanceStore>() else {
        return;
    };
    for ordnance in store.sectors.values_mut() {
        ordnance.projectiles.retain_mut(|p| {
            p.remaining_seconds -= dt;
            p.remaining_seconds > 0.0
        });
        ordnance.decoys.retain_mut(|d| {
            d.remaining_seconds -= dt;
            d.remaining_seconds > 0.0
        });
    }
    store.sectors.retain(|_, ordnance| !ordnance.is_empty());
}

/// Ships left the stored sector `id`; `departed` are their places before, in
/// rising order.  The places behind them move up.
pub(crate) fn forget_stored_npcs(world: &mut World, id: u32, departed: &[usize]) {
    if departed.is_empty() {
        return;
    }
    let Some(mut store) = world.get_resource_mut::<OrdnanceStore>() else {
        return;
    };
    let Some(ordnance) = store.sectors.get_mut(&id) else {
        return;
    };
    *ordnance = ordnance.map(|&reference| match reference {
        OrdnanceRef::Npc(index) if departed.contains(&index) => OrdnanceRef::Gone,
        OrdnanceRef::Npc(index) => {
            OrdnanceRef::Npc(index - departed.iter().filter(|&&other| other < index).count())
        }
        other => other,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_move_up_behind_a_ship_that_left() {
        let decoy = |id, owner| DecoyState {
            id,
            owner,
            salvo: 1,
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            remaining_seconds: 1.0,
            claimed: false,
        };
        let mut world = World::new();
        let mut store = OrdnanceStore::default();
        store.sectors.insert(
            1,
            Ordnance {
                projectiles: Vec::new(),
                decoys: (0..4)
                    .map(|index| decoy(index as u64, OrdnanceRef::Npc(index)))
                    .collect(),
            },
        );
        world.insert_resource(store);
        forget_stored_npcs(&mut world, 1, &[0, 2]);
        let owners = world.resource::<OrdnanceStore>().sectors[&1]
            .decoys
            .iter()
            .map(|decoy| decoy.owner)
            .collect::<Vec<_>>();
        assert_eq!(
            owners,
            [
                OrdnanceRef::Gone,
                OrdnanceRef::Npc(0),
                OrdnanceRef::Gone,
                OrdnanceRef::Npc(1),
            ]
        );
    }
}
