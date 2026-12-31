//! Sektorwechsel der befehligten NPCs: derselbe Weg, den die Händler nehmen.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::sectors::{
    SectorStore, arrival_position_for_sector, deposit_npc, pack_npc, spawn_stored_npc,
};
use crate::{
    GameStockMode, SectorRegistry, SimulationEvent, SimulationEvents, StoredNpc, TestSector,
    heading_along,
};

fn place_at_gate(npc: &mut StoredNpc, from: u32, to: u32) {
    let arrival = arrival_position_for_sector(to, from);
    npc.position = arrival;
    npc.velocity = Vec3::ZERO;
    npc.heading = heading_along(-arrival);
}

/// In `to` ankommen: im geladenen Sektor als Entität, sonst im Speicher.
fn arrive(world: &mut World, mut npc: StoredNpc, from: u32, to: u32) {
    let resident = world.get_resource::<TestSector>().map(|sector| sector.id);
    place_at_gate(&mut npc, from, to);
    if resident == Some(to) {
        for container in &mut npc.containers {
            container.sector = to;
        }
        let entity = spawn_stored_npc(world, npc);
        world.resource_mut::<TestSector>().npcs.push(entity);
    } else {
        let game_stock = world
            .get_resource::<GameStockMode>()
            .is_some_and(|mode| mode.0);
        deposit_npc(world, to, game_stock, npc);
    }
    world
        .get_resource_or_init::<SimulationEvents>()
        .items
        .push(SimulationEvent::NpcSectorTransition { from, to });
}

/// Ein NPC des geladenen Sektors fliegt durchs Tor nach `to`.
pub(super) fn send_npc(world: &mut World, npc: Entity, to: u32) {
    let Some(from) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return;
    };
    crate::combat_orders::hold_fire(world, npc);
    let Some(packed) = pack_npc(world, npc) else {
        return;
    };
    crate::freight::despawn_containers_of(world, npc);
    world.despawn(npc);
    world
        .resource_mut::<TestSector>()
        .npcs
        .retain(|&entity| entity != npc);
    if let Some(mut registry) = world.get_resource_mut::<SectorRegistry>() {
        registry.npcs.retain(|&entity| entity != npc);
    }
    arrive(world, packed, from, to);
}

/// NPCs nicht geladener Sektoren wechseln: `(Sektor, Platz, Ziel)`.
pub(super) fn move_stored_npcs(world: &mut World, jumps: &[(u32, usize, u32)]) {
    let mut sectors = jumps.iter().map(|&(from, ..)| from).collect::<Vec<_>>();
    sectors.sort_unstable();
    sectors.dedup();
    let mut arrivals = Vec::new();
    for from in sectors {
        let mut places = jumps
            .iter()
            .filter(|&&(sector, ..)| sector == from)
            .map(|&(_, place, to)| (place, to))
            .collect::<Vec<_>>();
        places.sort_unstable();
        let Some(mut store) = world.get_resource_mut::<SectorStore>() else {
            return;
        };
        let Some(sector) = store.sectors.get_mut(&from) else {
            continue;
        };
        // Von hinten, damit die vorderen Plätze gelten.
        let mut departed = Vec::new();
        for &(place, to) in places.iter().rev() {
            if place < sector.npcs.len() {
                arrivals.push((sector.npcs.remove(place), from, to));
                departed.push(place);
            }
        }
        departed.reverse();
        crate::ordnance::forget_stored_npcs(world, from, &departed);
    }
    // Ankommen in fester Reihenfolge, unabhängig von der der Entitäten.
    arrivals.sort_by_key(|(npc, ..)| npc.fleet.as_ref().map(|orders| orders.id));
    for (npc, from, to) in arrivals {
        arrive(world, npc, from, to);
    }
}
