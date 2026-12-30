//! A save keeps the player ship of every class.

mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    CargoHold, CombatEvents, DockedTo, FreightContainer, FreightLink, ModuleInventory, ORE_CARGO,
    Position, SHIP_CLASSES, ShieldState, ShipEquipment, ShipState, SimulationEvents, TestSector,
    Utility, cargo_aboard, class_fit, containers_of, fit_utility, initialize_ship_runtime,
    launch_decoys, queue_container_toggle, spawn_test_sector, step, stow_cargo,
};

use common::{paths, registered_world};

/// Every container, with the entity of its ship (which a load renews) replaced
/// by whether it is the player's.
fn containers(world: &mut World) -> Vec<(bool, FreightContainer)> {
    let player = world.resource::<TestSector>().player;
    let mut found = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .map(|mut container| {
            let own = container.link.ship() == Some(player);
            if let FreightLink::Mounted(ship) | FreightLink::Fetching(ship) = &mut container.link {
                *ship = Entity::PLACEHOLDER;
            }
            (own, container)
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|(_, container)| container.id);
    found
}

/// Leave marks on everything a ship keeps: cargo in hull and containers, a
/// utility module, spent decoys, damage and, as last step, released containers.
fn live_in(world: &mut World, player: Entity) {
    let class = world.get::<ShipState>(player).unwrap().class;
    let dock = world.spawn(Position(Vec3::ZERO)).id();
    world.entity_mut(player).insert(DockedTo { station: dock });
    let (size, fit) = class_fit(class.id);
    if !fit.free_slots.is_empty() {
        let utility = *Utility::ALL.iter().find(|u| u.fits(size)).unwrap();
        fit_utility(world, player, 0, Some(utility)).unwrap();
    }
    world.entity_mut(player).remove::<DockedTo>();
    world.despawn(dock);

    let mut aboard = cargo_aboard(world, player).unwrap();
    let quantity = (aboard.remaining_volume() / ORE_CARGO.volume(1.0))
        .min(aboard.remaining_mass() / ORE_CARGO.mass(1.0))
        .floor();
    aboard.add(&ORE_CARGO, quantity).unwrap();
    stow_cargo(world, player, &aboard);
    launch_decoys(world, player).unwrap();
    world.get_mut::<ShipState>(player).unwrap().hull -= 7.0;
    queue_container_toggle(world, player);
}

#[test]
fn every_class_is_saved_and_loaded() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths).expect("open store");
    for class in SHIP_CLASSES {
        let name = class.name;
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        initialize_ship_runtime(&mut world, player, class);
        live_in(&mut world, player);
        step(&mut world);
        world.resource_mut::<CombatEvents>().clear();
        world.resource_mut::<SimulationEvents>().items.clear();
        let loose = containers_of(&mut world, player).len();
        assert_eq!(loose, 0, "{name}: containers released");
        let ids = registered_world(&mut world);
        let metadata = SaveMetadata::new(
            "save.fleet",
            "world.local",
            "sector.main",
            1,
            "0.1.0",
            store.content_manifest(),
        );
        let receipt = store
            .save_m2(&world, &ids, &metadata)
            .unwrap_or_else(|error| panic!("{name}: {error}"));

        let mut loaded = World::new();
        let result = store
            .load_m2(&mut loaded, &mut StableIdRegistry::new())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(result.checksum, receipt.checksum, "{name}");
        let restored = loaded.resource::<TestSector>().player;
        let state = loaded.get::<ShipState>(restored).expect("ship state");
        assert_eq!(state.class.id, class.id, "{name}");
        let inventory = loaded.get::<ModuleInventory>(restored).expect("modules");
        assert_eq!(
            inventory,
            world.get::<ModuleInventory>(player).unwrap(),
            "{name}"
        );
        assert_eq!(
            loaded.get::<ShipEquipment>(restored),
            world.get::<ShipEquipment>(player),
            "{name}"
        );
        assert_eq!(
            loaded.get::<ShipState>(restored).unwrap().hull,
            world.get::<ShipState>(player).unwrap().hull,
            "{name}"
        );
        // The shield is not saved (docs/persistence.md): it comes back full.
        let shield = loaded.get::<ShieldState>(restored).expect("shield");
        assert_eq!(shield.current, shield.max, "{name}");
        assert_eq!(shield.max, world.get::<ShieldState>(player).unwrap().max);
        assert_eq!(
            loaded.get::<CargoHold>(restored),
            world.get::<CargoHold>(player),
            "{name}"
        );
        let saved = containers(&mut world);
        assert!(
            saved.iter().any(|(_, c)| c.link == FreightLink::Free),
            "{name}: a container floats"
        );
        assert_eq!(containers(&mut loaded), saved, "{name}");
    }
}
