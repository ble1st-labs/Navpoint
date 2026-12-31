//! Testhilfe: `Tab` wechselt zwischen Lotse und Holk (design.md §4.15).  Das
//! neue Schiff übernimmt Ort, Docks und eine lose Kapsel, sonst beginnt es neu.

use bevy::prelude::*;
use navpoint_simulation::{
    Activity, ContainerPhase, DockPhase, Docks, HAULER_SHIP_CLASS, Heading, ModuleInventory,
    PlayerShip, Position, SCOUT_SHIP_CLASS, SalvagePod, SectorRegistry, ShipClassId, ShipState,
    TestSector, Velocity, despawn_containers_of, initialize_ship_runtime, spawn_salvage_pod,
};

use crate::{AppScreen, actions::TargetControlState, screens};

/// Replace the player ship by the other class.
pub(crate) fn switch_ship(world: &mut World) -> Option<Entity> {
    let old = world.get_resource::<TestSector>()?.player;
    let position = world.get::<Position>(old)?.0;
    let yaw = world.get::<Heading>(old)?.yaw;
    let class = match world.get::<ShipState>(old)?.class.id {
        ShipClassId::Hauler => &SCOUT_SHIP_CLASS,
        _ => &HAULER_SHIP_CLASS,
    };
    let docks = world.get::<Docks>(old).cloned().map(|mut docks| {
        for site in &mut docks.sites {
            site.phase = DockPhase::Free;
            site.doors = [0.0; navpoint_simulation::MAX_DOORS];
            site.reach = 0.0;
            site.speed = 0.0;
        }
        docks
    });
    let pod = world.get::<SalvagePod>(old).cloned().map(|mut pod| {
        if pod.mounted.take().is_some() {
            pod.unit.phase = ContainerPhase::Floating;
        }
        pod.recall = false;
        pod
    });

    let new = world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            Heading::new(yaw, 0.0),
            PlayerShip,
            Activity::Active,
        ))
        .id();
    initialize_ship_runtime(world, new, class);
    if let Some(docks) = docks {
        world.entity_mut(new).insert(docks);
    }
    let has_pod = pod.is_some();
    if let Some(pod) = pod {
        world.entity_mut(new).insert(pod);
    }

    let mut inventories = world.query::<&mut ModuleInventory>();
    for mut inventory in inventories.iter_mut(world) {
        for hardpoint in &mut inventory.hardpoints {
            if hardpoint.target == Some(old) {
                hardpoint.target = None;
            }
        }
    }
    world.resource_mut::<TestSector>().player = new;
    if let Some(mut registry) = world.get_resource_mut::<SectorRegistry>() {
        for ship in &mut registry.ships {
            if *ship == old {
                *ship = new;
            }
        }
    }
    if let Some(mut targets) = world.get_resource_mut::<TargetControlState>() {
        targets.selected = None;
    }
    crate::hardpoint_view::despawn_hardpoint_views_for_owner(world, old);
    // Its clamped containers leave with it; released ones stay out there.
    despawn_containers_of(world, old);
    world.despawn(old);
    screens::load_starting_cargo(world);
    if !has_pod && class.id == ShipClassId::Scout {
        spawn_salvage_pod(world, new, position + Vec3::new(24.0, -2.0, 0.0));
    }
    Some(new)
}

pub(crate) fn read_switch_key(world: &mut World) {
    let pressed = world
        .get_resource::<ButtonInput<KeyCode>>()
        .is_some_and(|keys| keys.just_pressed(KeyCode::Tab));
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    if pressed && in_sector && switch_ship(world).is_some() {
        crate::models::spawn_models(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{spawn_game_sector, step};

    #[test]
    fn switching_swaps_the_class_and_keeps_the_simulation_running() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        let first = world.resource::<TestSector>().player;
        for wanted in [ShipClassId::Hauler, ShipClassId::Scout] {
            let ship = switch_ship(&mut world).unwrap();
            assert_eq!(world.get::<ShipState>(ship).unwrap().class.id, wanted);
            assert_eq!(world.resource::<TestSector>().player, ship);
            assert!(world.resource::<SectorRegistry>().ships.contains(&ship));
            step(&mut world);
        }
        assert!(world.get_entity(first).is_err());
    }
}
