//! A ship docked at a wing quay is saved with its berth, and the station comes
//! back as an entity of the loaded world.

mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    CombatEvents, CommandResults, ControlInput, DockKind, DockPhase, DockSite, DockedTo, Docks,
    HAULER_SHIP_CLASS, HOME_SECTOR, Installation, Position, ShipClassId, SimulationEvents,
    TestSector, Velocity, fit_sector_bounds, initialize_ship_runtime, spawn_dock,
    spawn_game_sector, stations_in, step,
};

use common::{paths, registered_world};

fn site(world: &World, ship: Entity) -> DockSite {
    world.get::<Docks>(ship).unwrap().sites[0].clone()
}

fn press_e(world: &mut World) {
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
}

fn run_until(world: &mut World, ship: Entity, phase: DockPhase) {
    for _ in 0..120 * 60 {
        if site(world, ship).phase == phase {
            return;
        }
        step(world);
    }
    panic!("never reached {phase:?}, stuck in {:?}", site(world, ship));
}

fn drain(world: &mut World) {
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().items.clear();
}

#[test]
fn a_ship_at_a_quay_keeps_its_berth_over_save_and_load() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    world.entity_mut(player).remove::<DockedTo>();
    initialize_ship_runtime(&mut world, player, &HAULER_SHIP_CLASS);
    // The last quay, whose index lies past the first fixed berths.
    let kind = DockKind::Chemistry;
    let index = kind.quay_index(kind.spec().quays.len() - 1);
    let berth = kind.berth(index, ShipClassId::Hauler).unwrap();
    let from = Vec3::new(0.0, 150.0, 400.0);
    world.get_mut::<Position>(player).unwrap().0 = from;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    let at = from - berth.approach - Vec3::Z * 5.0;
    spawn_dock(&mut world, player, kind, at);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    press_e(&mut world);
    run_until(&mut world, player, DockPhase::Docked);
    assert_eq!(site(&world, player).berth, index);
    for _ in 0..5 * 60 {
        step(&mut world);
    }

    let ids = registered_world(&mut world);
    drain(&mut world);
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.quay",
        "world.local",
        "sector.main",
        1,
        "0.1.0",
        store.content_manifest(),
    );
    store.save_m2(&world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    SqlitePersistence::open(paths)
        .expect("reopen")
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load");

    let ship = loaded.resource::<TestSector>().player;
    assert_eq!(site(&loaded, ship), site(&world, player));
    let stations = stations_in(&mut loaded, HOME_SECTOR);
    assert_eq!(stations.len(), 1);
    assert_eq!((stations[0].kind, stations[0].position), (kind, at));
    assert_eq!(
        loaded.query::<&Installation>().iter(&loaded).count(),
        world.query::<&Installation>().iter(&world).count()
    );

    // It leaves the berth as if nothing had happened.
    press_e(&mut loaded);
    run_until(&mut loaded, ship, DockPhase::Free);
    let position = loaded.get::<Position>(ship).unwrap().0;
    assert!(position.distance(at + berth.approach) < 0.5, "{position}");
}
