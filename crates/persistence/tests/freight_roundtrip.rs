//! Every external container has its own save entry, load and handler.

mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    BLUE_SECTOR, FOOD_CARGO, FreightContainer, FreightLink, FreightSize, ORE_CARGO, SectorStore,
    ShipState, TestSector, cargo_aboard, containers_of, load_sector, queue_container_toggle,
    spawn_freight_container, spawn_game_sector, step, stow_cargo,
};

use common::{paths, registered_world};

fn all(world: &mut World) -> Vec<FreightContainer> {
    let mut found = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    found.sort_by_key(|container| container.id);
    found
}

/// Without the entity references, which a load hands out anew.
fn unlinked(containers: &[FreightContainer]) -> Vec<FreightContainer> {
    containers
        .iter()
        .cloned()
        .map(|mut container| {
            container.link = FreightLink::Free;
            container
        })
        .collect()
}

fn stored(world: &World) -> Vec<FreightContainer> {
    world
        .resource::<SectorStore>()
        .sectors
        .values()
        .flat_map(|sector| &sector.npcs)
        .flat_map(|npc| npc.containers.iter().cloned())
        .collect()
}

fn roundtrip(world: &World, ids: &StableIdRegistry) -> (World, StableIdRegistry) {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.freight",
        "world.local",
        "sector.main",
        1,
        "0.1.0",
        store.content_manifest(),
    );
    store.save_m2(world, ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    SqlitePersistence::open(paths)
        .expect("reopen")
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load");
    (loaded, loaded_ids)
}

fn ship_name(ids: &StableIdRegistry, ship: Option<Entity>) -> Option<String> {
    ship.and_then(|ship| ids.entity_id(ship))
        .map(str::to_string)
}

#[test]
fn containers_keep_their_own_entry_load_and_handler() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let mut aboard = cargo_aboard(&mut world, player).unwrap();
    aboard.stacks.clear();
    aboard.add(&FOOD_CARGO, 120.0).unwrap();
    stow_cargo(&mut world, player, &aboard);
    let npc = world.resource::<TestSector>().npcs[0];
    let mut hold = cargo_aboard(&mut world, npc).unwrap();
    hold.stacks.clear();
    hold.add(&ORE_CARGO, 45.0).unwrap();
    stow_cargo(&mut world, npc, &hold);
    spawn_freight_container(
        &mut world,
        FreightSize::Large,
        Vec3::new(9.0, 8.0, 7.0),
        None,
    )
    .unwrap();
    let ids = registered_world(&mut world);

    let before = all(&mut world);
    let mass = world.get::<ShipState>(player).unwrap().total_mass;
    let (mut loaded, loaded_ids) = roundtrip(&world, &ids);
    let after = all(&mut loaded);
    assert_eq!(unlinked(&after), unlinked(&before));
    for (saved, restored) in before.iter().zip(&after) {
        assert_eq!(
            ship_name(&loaded_ids, restored.link.ship()),
            ship_name(&ids, saved.link.ship())
        );
    }
    let player = loaded.resource::<TestSector>().player;
    assert_eq!(loaded.get::<ShipState>(player).unwrap().total_mass, mass);
    assert_eq!(
        cargo_aboard(&mut loaded, player).unwrap().used_volume(),
        120.0
    );
    assert_eq!(containers_of(&mut loaded, player).len(), 1);
}

#[test]
fn a_fetched_container_and_those_of_stored_npcs_are_saved() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world
        .entity_mut(player)
        .remove::<navpoint_simulation::DockedTo>();
    // Set the own container down and take it up again.
    queue_container_toggle(&mut world, player);
    for _ in 0..11 * 60 {
        step(&mut world);
    }
    queue_container_toggle(&mut world, player);
    step(&mut world);
    let ids = registered_world(&mut world);
    world
        .resource_mut::<navpoint_simulation::SimulationEvents>()
        .items
        .clear();
    let fetched = containers_of(&mut world, player);
    assert_eq!(fetched[0].1.link, FreightLink::Fetching(player));

    let (mut loaded, _) = roundtrip(&world, &ids);
    let loaded_player = loaded.resource::<TestSector>().player;
    let restored = containers_of(&mut loaded, loaded_player);
    assert_eq!(restored[0].1.link, FreightLink::Fetching(loaded_player));
    assert_eq!(restored[0].1.unit, fetched[0].1.unit);

    // In another sector the NPCs and their containers are packed away.
    let npc = world.resource::<TestSector>().npcs[0];
    let mut hold = cargo_aboard(&mut world, npc).unwrap();
    hold.stacks.clear();
    hold.add(&ORE_CARGO, 45.0).unwrap();
    stow_cargo(&mut world, npc, &hold);
    load_sector(&mut world, BLUE_SECTOR);
    let mut ids = StableIdRegistry::new();
    let sector = world.resource::<TestSector>().clone();
    ids.register_entity(sector.player, "ship.player").unwrap();
    for (index, station) in sector.stations.iter().enumerate() {
        ids.register_entity(*station, format!("station.{index}"))
            .unwrap();
    }
    for (index, npc) in sector.npcs.iter().enumerate() {
        ids.register_entity(*npc, format!("ship.npc.{index}"))
            .unwrap();
    }
    for ship in sector.npcs.iter().copied().chain([sector.player]) {
        for module in world
            .get::<navpoint_simulation::ModuleInventory>(ship)
            .unwrap()
            .modules
            .clone()
        {
            let name = format!(
                "{}:module:{}",
                ids.entity_id(ship).unwrap(),
                module.instance_id
            );
            ids.register_ship_module(ship, module.instance_id, name)
                .unwrap();
        }
    }
    for station in sector.stations {
        for module in world
            .get::<navpoint_simulation::StationModuleInventory>(station)
            .unwrap()
            .modules
            .clone()
        {
            let name = format!(
                "{}:module:{}",
                ids.entity_id(station).unwrap(),
                module.instance_id
            );
            ids.register_station_module(station, module.instance_id, name)
                .unwrap();
        }
    }
    let packed = stored(&world);
    assert!(!packed.is_empty());

    let (loaded, _) = roundtrip(&world, &ids);
    assert_eq!(stored(&loaded), packed);
}
