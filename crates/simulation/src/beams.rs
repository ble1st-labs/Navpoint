//! Beams that last longer than a shot: the cutter and the mining beams on
//! weapon mounts.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::accuracy;
use crate::definitions::WeaponDefinition;
use crate::hardpoints::{
    muzzle_world_position, ship_to_hardpoint_direction, world_to_local_direction,
};
use crate::installation::{installation_frame, stations_in};
use crate::mining::{
    Asteroid, MINING_BEAM_PULSE_SECONDS, MiningBeams, MiningLaserBeam, NpcMiner,
    asteroid_surface_point, emit_ore_mined, free_ore_units,
};
use crate::modules::ModuleInventory;
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::turrets::{Hit, PendingShot, WeaponSource, announce_miss, announce_shot, apply_hits};
use crate::weapons::WeaponEffect;
use crate::yard::{held_hulls, hulls_block};
use crate::{
    DockedTo, EscapePodEjected, Heading, ORE_CARGO, Position, TestSector, cargo_aboard, stow_cargo,
};

/// A sustained beam deals its damage in pulses this many steps apart.
pub const BEAM_PULSE_TICKS: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SustainedBeam {
    pub hardpoint_index: usize,
    pub weapon: &'static WeaponDefinition,
    pub target: Entity,
    pub elapsed_ticks: u32,
    pub total_ticks: u32,
    /// Decides whether it goes past its target, see [`crate::accuracy`].
    pub luck: f32,
    /// Muzzle and point of impact of the latest step, for drawing; a beam
    /// that misses ends beyond its target.
    pub from: Vec3,
    pub to: Vec3,
}

/// The running sustained beams of a ship.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct SustainedBeams {
    pub beams: Vec<SustainedBeam>,
}

pub(crate) fn has_running_beam(world: &World, ship: Entity, hardpoint_index: usize) -> bool {
    world
        .get::<SustainedBeams>(ship)
        .is_some_and(|b| b.beams.iter().any(|b| b.hardpoint_index == hardpoint_index))
}

pub(crate) fn start_beam(world: &mut World, shot: &PendingShot, seconds: f32, luck: f32) {
    announce_shot(world, shot);
    let size = accuracy::target_size(world, shot.target);
    if accuracy::misses(shot.weapon, luck, size) {
        announce_miss(world, shot, accuracy::miss_turn(shot.weapon, luck, size));
    }
    let dt = world
        .get_resource::<crate::SimulationConfig>()
        .map_or(crate::FIXED_DELTA_SECONDS, |c| c.fixed_delta_seconds);
    let beam = SustainedBeam {
        hardpoint_index: shot.hardpoint_index,
        weapon: shot.weapon,
        target: shot.target,
        elapsed_ticks: 0,
        total_ticks: (seconds / dt).round().max(1.0) as u32,
        luck,
        from: shot.muzzle_position,
        to: shot.muzzle_position,
    };
    let mut beams = world
        .get::<SustainedBeams>(shot.owner)
        .cloned()
        .unwrap_or_default();
    beams.beams.push(beam);
    world.entity_mut(shot.owner).insert(beams);
}

/// Where the beam hits, or `None` once it breaks off.
fn follow(world: &mut World, ship: Entity, beam: &SustainedBeam) -> Option<(Vec3, Vec3)> {
    if world.get::<EscapePodEjected>(ship).is_some()
        || world.get::<DockedTo>(ship).is_some()
        || world.get::<EscapePodEjected>(beam.target).is_some()
        || world.get::<DockedTo>(beam.target).is_some()
    {
        return None;
    }
    let hull = world
        .get::<ShipState>(beam.target)
        .map(|s| s.hull)
        .or_else(|| world.get::<StationHull>(beam.target).map(|h| h.hull))?;
    if hull <= 0.0 {
        return None;
    }
    let class = world.get::<ShipState>(ship)?.class;
    let inventory = world.get::<ModuleInventory>(ship)?;
    let hardpoint = inventory.hardpoints.get(beam.hardpoint_index)?;
    let module = inventory.module(hardpoint.module_instance_id?)?;
    if !module.active || module.definition.weapon != Some(beam.weapon) {
        return None;
    }
    let definition = class
        .hardpoint_definitions
        .get(hardpoint.definition_index)?;
    let heading = *world.get::<Heading>(ship)?;
    let muzzle = muzzle_world_position(world.get::<Position>(ship)?.0, heading, definition);
    let point = installation_frame(world, beam.target)
        .map(|station| station.hit_point(muzzle, None))
        .or_else(|| world.get::<Position>(beam.target).map(|p| p.0))?;
    let offset = point - muzzle;
    let distance = offset.length();
    let local = ship_to_hardpoint_direction(
        world_to_local_direction(offset.normalize_or_zero(), heading),
        definition,
    );
    if !definition
        .arc_for(beam.weapon)
        .contains_local_direction(local, distance)
    {
        return None;
    }
    let sector = world.get_resource::<TestSector>()?.id;
    let blocked = stations_in(world, sector)
        .iter()
        .any(|s| s.entity != beam.target && s.blocks(muzzle, point))
        || hulls_block(&held_hulls(world, sector), muzzle, point);
    (!blocked).then_some((muzzle, point))
}

pub(crate) fn advance_beams(world: &mut World) {
    let mut ships = world
        .query_filtered::<Entity, With<SustainedBeams>>()
        .iter(world)
        .collect::<Vec<_>>();
    ships.sort_by_key(|entity| entity.to_bits());
    for ship in ships {
        let Some(beams) = world.get::<SustainedBeams>(ship).cloned() else {
            continue;
        };
        let mut running = Vec::new();
        for mut beam in beams.beams {
            let Some((from, to)) = follow(world, ship, &beam) else {
                continue;
            };
            let size = accuracy::target_size(world, beam.target);
            let missed = accuracy::misses(beam.weapon, beam.luck, size);
            let past = missed
                .then(|| {
                    let turn = accuracy::miss_turn(beam.weapon, beam.luck, size);
                    accuracy::miss_end(world, from, to, beam.target, turn)
                })
                .flatten();
            (beam.from, beam.to) = (from, past.unwrap_or(to));
            beam.elapsed_ticks += 1;
            if !missed && beam.elapsed_ticks % BEAM_PULSE_TICKS == 0 {
                let share = BEAM_PULSE_TICKS as f32 / beam.total_ticks as f32;
                apply_hits(
                    world,
                    &[(
                        beam.target,
                        Hit {
                            damage: beam.weapon.damage * share,
                            weapon: beam.weapon,
                            owner: ship,
                            source: WeaponSource::Ship,
                        },
                    )],
                );
            }
            if beam.elapsed_ticks < beam.total_ticks {
                running.push(beam);
            }
        }
        if running.is_empty() {
            world.entity_mut(ship).remove::<SustainedBeams>();
        } else {
            world
                .entity_mut(ship)
                .insert(SustainedBeams { beams: running });
        }
    }
}

/// One pulse of a mining beam on a weapon mount.  It takes what the beam's
/// rate yields in one firing cycle, in whole units, from the asteroid; the
/// Sprengbohrer loses a part of it on the way into the hold.
pub(crate) fn mine(world: &mut World, shot: &PendingShot) {
    let ship = shot.owner;
    let weapon = shot.weapon;
    let Some(asteroid) = world.get::<Asteroid>(shot.target).copied() else {
        return;
    };
    let Some(center) = world.get::<Position>(shot.target).map(|p| p.0) else {
        return;
    };
    let loss = match weapon.effect {
        Some(WeaponEffect::MiningLoss { fraction }) => fraction,
        _ => 0.0,
    };
    let keep = 1.0 - loss;
    let Some(mut cargo) = cargo_aboard(world, ship) else {
        return;
    };
    let cycle = weapon.charge_time_seconds.max(weapon.cooldown_seconds);
    let Some(mut inventory) = world.get_mut::<ModuleInventory>(ship) else {
        return;
    };
    let Some(hardpoint) = inventory.hardpoints.get_mut(shot.hardpoint_index) else {
        return;
    };
    let yielded = weapon.mining_rate * cycle;
    // A full hold must not pile up work for later.
    let buffer = (hardpoint.mining_buffer + yielded).min(yielded + 1.0);
    let room = if keep > 0.0 {
        (free_ore_units(&cargo) / keep).floor()
    } else {
        0.0
    };
    let taken = (buffer + 1e-4)
        .floor()
        .min(asteroid.ore_remaining.floor())
        .min(room)
        .max(0.0);
    hardpoint.mining_buffer = (buffer - taken).max(0.0);

    let mut beams = world.get::<MiningBeams>(ship).cloned().unwrap_or_default();
    beams
        .beams
        .retain(|beam| beam.hardpoint_index != shot.hardpoint_index);
    beams.beams.push(MiningLaserBeam {
        hardpoint_index: shot.hardpoint_index,
        start: shot.muzzle_position,
        end: asteroid_surface_point(shot.muzzle_position, center, asteroid.radius),
        // Visible until the next pulse.
        remaining_seconds: cycle.max(MINING_BEAM_PULSE_SECONDS),
    });
    world.entity_mut(ship).insert(beams);

    let gained = taken * keep;
    if taken < 1.0 || cargo.add(&ORE_CARGO, gained).is_err() {
        return;
    }
    stow_cargo(world, ship, &cargo);
    if let Some(mut live) = world.get_mut::<Asteroid>(shot.target) {
        live.ore_remaining = (live.ore_remaining - taken).max(0.0);
    }
    let sector = world.get_resource::<TestSector>().map_or(0, |s| s.id);
    emit_ore_mined(world, ship, asteroid.id, sector, gained);
}

/// Let the pulses of mining beams on weapon mounts fade; NPC miners keep
/// their own beams.
pub(crate) fn fade_mining_beams(world: &mut World, dt: f32) {
    let mut query = world.query_filtered::<&mut MiningBeams, Without<NpcMiner>>();
    for mut beams in query.iter_mut(world) {
        if beams.beams.is_empty() {
            continue;
        }
        for beam in &mut beams.beams {
            beam.remaining_seconds -= dt;
        }
        beams.beams.retain(|beam| beam.remaining_seconds > 0.0);
    }
}
