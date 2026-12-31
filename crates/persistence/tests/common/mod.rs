use bevy_ecs::prelude::World;
use navpoint_persistence::{SqlitePaths, StableIdRegistry};
use navpoint_simulation::{ModuleInventory, SectorRegistry, StationModuleInventory, TestSector};

pub fn paths(directory: &std::path::Path) -> SqlitePaths {
    SqlitePaths::new(
        directory.join("content.sqlite"),
        directory.join("save.sqlite"),
        directory.join("game.sqlite"),
    )
}

pub fn registered_world(world: &mut World) -> StableIdRegistry {
    let mut ids = StableIdRegistry::new();
    let sector = world.resource::<TestSector>().clone();
    ids.register_entity(sector.player, "ship.player").unwrap();
    for (entity, name) in
        sector
            .stations
            .into_iter()
            .zip(["station.alpha", "station.beta", "station.gamma"])
    {
        ids.register_entity(entity, name).unwrap();
    }
    for (index, entity) in sector.npcs.into_iter().enumerate() {
        let name = match index {
            0 => "ship.npc.active".to_string(),
            1 => "ship.npc.inactive".to_string(),
            _ => format!("ship.npc.{index}"),
        };
        ids.register_entity(entity, name).unwrap();
    }

    let registry = world.resource::<SectorRegistry>().clone();
    // Further ships of the player, moored ones among them.
    for (index, &ship) in registry.ships.iter().enumerate() {
        if ids.entity_id(ship).is_none() {
            ids.register_entity(ship, format!("ship.other.{index}"))
                .unwrap();
        }
    }
    // NPC ships outside the content of the sector: the freighters.
    for (index, &ship) in registry.npcs.iter().enumerate() {
        if ids.entity_id(ship).is_none() {
            ids.register_entity(ship, format!("ship.free.{index}"))
                .unwrap();
        }
    }
    for ship in registry.ships.iter().chain(registry.npcs.iter()).copied() {
        let owner_id = ids.entity_id(ship).unwrap().to_string();
        let inventory = world.get::<ModuleInventory>(ship).unwrap().clone();
        for module in inventory
            .modules
            .iter()
            .chain(inventory.stowed_modules.iter().map(|stowed| &stowed.module))
        {
            ids.register_ship_module(
                ship,
                module.instance_id,
                format!(
                    "{owner_id}:module:{}:{}",
                    module.definition.id, module.instance_id
                ),
            )
            .unwrap();
        }
    }
    for station in registry.stations {
        let owner_id = ids.entity_id(station).unwrap().to_string();
        let inventory = world
            .get::<StationModuleInventory>(station)
            .unwrap()
            .clone();
        for module in &inventory.modules {
            ids.register_station_module(
                station,
                module.instance_id,
                format!("{owner_id}:module:{}", module.definition.id),
            )
            .unwrap();
        }
    }
    ids
}
