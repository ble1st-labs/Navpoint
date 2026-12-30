//! A save keeps the player ship of every class.

mod common;

use bevy_ecs::prelude::World;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    FreightContainer, ModuleInventory, SHIP_CLASSES, ShipEquipment, ShipState, TestSector,
    initialize_ship_runtime, spawn_test_sector, step,
};

use common::{paths, registered_world};

fn containers(world: &mut World) -> usize {
    world.query::<&FreightContainer>().iter(world).count()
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
        step(&mut world);
        world
            .resource_mut::<navpoint_simulation::CombatEvents>()
            .clear();
        world
            .resource_mut::<navpoint_simulation::SimulationEvents>()
            .items
            .clear();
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
        assert_eq!(containers(&mut loaded), containers(&mut world), "{name}");
    }
}
