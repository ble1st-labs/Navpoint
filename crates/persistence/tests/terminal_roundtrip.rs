//! What a freight terminal holds and does survives save and load, also while
//! its sector is not loaded.

mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    BLUE_SECTOR, CargoStack, CargoTransferDirection, CombatEvents, CommandQueue, CommandResults,
    DockKind, DockedTo, FOOD_CARGO, FreightContainer, FreightLink, FreightSize, HOME_SECTOR,
    ModuleInventory, ORE_CARGO, Position, SimulationCommand, SimulationEvents,
    StationModuleInventory, TerminalStocks, TestSector, Velocity, load_sector, queue_command,
    spawn_dock, spawn_freight_container, spawn_game_sector, stations_in, step,
};

use common::{paths, registered_world};

const AT: Vec3 = Vec3::new(-700.0, 0.0, -700.0);

fn all(world: &mut World) -> Vec<FreightContainer> {
    let mut found = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    found.sort_by_key(|container| container.id);
    found
}

/// Without the ship handles, which a load hands out anew.
fn unlinked(world: &mut World) -> Vec<FreightContainer> {
    all(world)
        .into_iter()
        .map(|mut container| {
            container.link = match container.link {
                FreightLink::Fetching(_) | FreightLink::Mounted(_) => FreightLink::Free,
                FreightLink::HandingOut { slot, .. } => FreightLink::HandingOut { slot, to: None },
                link => link,
            };
            container
        })
        .collect()
}

fn entity_of(world: &mut World, id: u32) -> Entity {
    world
        .query::<(Entity, &FreightContainer)>()
        .iter(world)
        .find(|(_, container)| container.id == id)
        .expect("container")
        .0
}

fn by_id(world: &mut World, id: u32) -> FreightContainer {
    all(world)
        .into_iter()
        .find(|container| container.id == id)
        .expect("container")
}

fn roundtrip(world: &World, ids: &StableIdRegistry) -> World {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut metadata = SaveMetadata::new(
        "save.slot.terminal",
        "world.local",
        "sector.main",
        1,
        "0.1.0",
        store.content_manifest(),
    );
    let queued = world
        .get_resource::<CommandQueue>()
        .map_or(0, |queue| queue.commands.len());
    metadata.command_metadata = (0..queued)
        .map(|index| CommandMetadata::new(format!("command.{index}"), index as u64))
        .collect();
    store.save_m2(world, ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    SqlitePersistence::open(paths)
        .expect("reopen")
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load");
    loaded
}

/// The player next to a salvage yard with four containers put down in front of
/// its cells: the yard has three beams.
fn at_the_yard() -> (World, Entity, Vec<u32>) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.entity_mut(player).remove::<DockedTo>();
    let terminal = DockKind::Salvage.spec().terminal.unwrap();
    spawn_dock(&mut world, player, DockKind::Salvage, AT);
    let front = AT + terminal.at + Vec3::Z * terminal.field.z * 0.75;
    world.get_mut::<Position>(player).unwrap().0 = front + Vec3::Y * 40.0;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    let ids = [-30.0, -10.0, 10.0, 30.0]
        .map(|x| {
            let cargo = Some(CargoStack::new(&FOOD_CARGO, 8.0));
            let at = front + Vec3::X * x;
            let entity =
                spawn_freight_container(&mut world, FreightSize::Small, at, cargo).unwrap();
            world.get::<FreightContainer>(entity).unwrap().id
        })
        .to_vec();
    (world, player, ids)
}

fn run_until(world: &mut World, done: impl Fn(&[FreightContainer]) -> bool) {
    for _ in 0..90 * 60 {
        if done(&all(world)) {
            return;
        }
        step(world);
    }
    panic!("never happened: {:?}", all(world));
}

fn stored(containers: &[FreightContainer], ids: &[u32]) -> bool {
    containers
        .iter()
        .filter(|c| ids.contains(&c.id))
        .all(|c| matches!(c.link, FreightLink::Stored(_)))
}

fn drain(world: &mut World) {
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().items.clear();
}

#[test]
fn running_tows_stored_containers_stock_and_commands_are_saved() {
    let (mut world, player, ids) = at_the_yard();
    for _ in 0..2 * 60 {
        step(&mut world);
    }
    // Three are on their way, the fourth waits for a beam.
    let towed = all(&mut world)
        .iter()
        .filter(|c| matches!(c.link, FreightLink::Stowing(_)))
        .count();
    assert_eq!(towed, 3);
    let registry = registered_world(&mut world);
    drain(&mut world);
    let mut loaded = roundtrip(&world, &registry);
    assert_eq!(unlinked(&mut loaded), unlinked(&mut world));
    assert_eq!(stations_in(&mut loaded, HOME_SECTOR).len(), 1);
    // The tows go on where they were.
    run_until(&mut loaded, |containers| stored(containers, &ids));

    // One stored in the world, one on its way out to the player, one offered.
    run_until(&mut world, |containers| stored(containers, &ids));
    navpoint_simulation::hand_out_container(&mut world, player, ids[0]).unwrap();
    navpoint_simulation::empty_into_stock(&mut world, ids[1], &FOOD_CARGO, 5.0).unwrap();
    let entity = entity_of(&mut world, ids[2]);
    world.get_mut::<FreightContainer>(entity).unwrap().link = FreightLink::Offered;
    let entity = entity_of(&mut world, ids[0]);
    let mut leaving = world.get_mut::<FreightContainer>(entity).unwrap();
    let FreightLink::HandingOut { slot, .. } = leaving.link else {
        panic!("{:?}", leaving.link);
    };
    leaving.link = FreightLink::HandingOut {
        slot,
        to: Some(player),
    };
    queue_command(
        &mut world,
        SimulationCommand::HandOutContainer {
            ship: player,
            container: ids[3],
        },
    );
    queue_command(
        &mut world,
        SimulationCommand::ContainerTransfer {
            ship: player,
            container: ids[1],
            class: &ORE_CARGO,
            quantity: 2.0,
            direction: CargoTransferDirection::Unload,
        },
    );
    drain(&mut world);

    let mut loaded = roundtrip(&world, &registry);
    let loaded_player = loaded.resource::<TestSector>().player;
    assert_eq!(unlinked(&mut loaded), unlinked(&mut world));
    assert!(matches!(
        by_id(&mut loaded, ids[0]).link,
        FreightLink::HandingOut { to: Some(to), .. } if to == loaded_player
    ));
    assert_eq!(
        loaded.resource::<TerminalStocks>(),
        world.resource::<TerminalStocks>()
    );
    let commands = &loaded.resource::<CommandQueue>().commands;
    assert_eq!(commands.len(), 2);
    assert_eq!(
        commands[0],
        SimulationCommand::HandOutContainer {
            ship: loaded_player,
            container: ids[3],
        }
    );
    assert!(matches!(
        commands[1],
        SimulationCommand::ContainerTransfer { quantity, .. } if quantity == 2.0
    ));
}

#[test]
fn the_terminal_of_an_inactive_sector_is_saved() {
    let (mut world, player, ids) = at_the_yard();
    run_until(&mut world, |containers| stored(containers, &ids));
    navpoint_simulation::empty_into_stock(&mut world, ids[0], &FOOD_CARGO, 8.0).unwrap();
    for _ in 0..30 {
        step(&mut world);
    }
    let before = all(&mut world)
        .into_iter()
        .filter(|c| ids.contains(&c.id))
        .collect::<Vec<_>>();
    load_sector(&mut world, BLUE_SECTOR);
    drain(&mut world);

    let mut registry = StableIdRegistry::new();
    let sector = world.resource::<TestSector>().clone();
    registry
        .register_entity(sector.player, "ship.player")
        .unwrap();
    for (index, station) in sector.stations.iter().enumerate() {
        registry
            .register_entity(*station, format!("station.{index}"))
            .unwrap();
    }
    for (index, npc) in sector.npcs.iter().enumerate() {
        registry
            .register_entity(*npc, format!("ship.npc.{index}"))
            .unwrap();
    }
    for ship in sector.npcs.iter().copied().chain([player]) {
        for module in world.get::<ModuleInventory>(ship).unwrap().modules.clone() {
            let name = format!(
                "{}:module:{}",
                registry.entity_id(ship).unwrap(),
                module.instance_id
            );
            registry
                .register_ship_module(ship, module.instance_id, name)
                .unwrap();
        }
    }
    for station in sector.stations {
        let modules = world.get::<StationModuleInventory>(station).unwrap();
        for module in modules.modules.clone() {
            let name = format!(
                "{}:module:{}",
                registry.entity_id(station).unwrap(),
                module.instance_id
            );
            registry
                .register_station_module(station, module.instance_id, name)
                .unwrap();
        }
    }

    let mut loaded = roundtrip(&world, &registry);
    let after = all(&mut loaded)
        .into_iter()
        .filter(|c| ids.contains(&c.id))
        .collect::<Vec<_>>();
    assert_eq!(after, before);
    assert_eq!(
        loaded
            .resource::<TerminalStocks>()
            .of(HOME_SECTOR, DockKind::Salvage),
        [CargoStack::new(&FOOD_CARGO, 8.0)]
    );
    assert_eq!(stations_in(&mut loaded, HOME_SECTOR).len(), 1);
}
