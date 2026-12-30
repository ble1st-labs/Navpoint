//! Station turrets keep their damage, magazines and grudge over save and load.

mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    CombatEvents, CommandResults, DockKind, Grievances, InstallationState, PendingShot, Position,
    SimulationEvents, StationHull, TestSector, Velocity, WeaponSource, apply_volley,
    fit_sector_bounds, installation_states, spawn_dock, spawn_game_sector, stations_in, step,
};

use common::{paths, registered_world};

const AT: Vec3 = Vec3::new(3_000.0, 0.0, 3_000.0);

fn drain(world: &mut World) {
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().items.clear();
}

fn roundtrip(world: &World, ids: &StableIdRegistry) -> World {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let metadata = SaveMetadata::new(
        "save.slot.turrets",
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
    loaded
}

/// Grievances name ship handles, which a load hands out anew.
fn unlinked(world: &World) -> Vec<InstallationState> {
    let mut states = installation_states(world);
    for state in &mut states {
        for grievance in &mut state.grievances {
            grievance.ship = Entity::PLACEHOLDER;
        }
    }
    states
}

#[test]
fn a_fight_with_two_beacons_and_a_platform_is_saved() {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    spawn_dock(&mut world, player, DockKind::PlatformMedium, AT);
    // Two of a kind are told apart by their place.
    spawn_dock(&mut world, player, DockKind::SatelliteBeacon, AT * 1.5);
    spawn_dock(&mut world, player, DockKind::SatelliteBeacon, AT * 2.0);
    fit_sector_bounds(&mut world, 0);
    world.get_mut::<Position>(player).unwrap().0 = AT + Vec3::new(0.0, 80.0, 150.0);
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    let stations = stations_in(&mut world, 0);
    let of = |kind| stations.iter().find(|s| s.kind == kind).unwrap().entity;
    let shots = [
        (of(DockKind::PlatformMedium), 18.0),
        (of(DockKind::SatelliteBeacon), 40.0),
    ]
    .map(|(target, damage)| PendingShot {
        source: WeaponSource::Ship,
        owner: player,
        hardpoint_index: 0,
        target,
        weapon_id: "turret_pulse",
        weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
        damage,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    });
    apply_volley(&mut world, &shots);
    for _ in 0..3 * 60 {
        step(&mut world);
    }
    drain(&mut world);
    let states = installation_states(&world);
    assert_eq!(states.len(), 2, "{states:?}");

    let registry = registered_world(&mut world);
    let mut loaded = roundtrip(&world, &registry);
    assert_eq!(unlinked(&loaded), unlinked(&world));
    let loaded_player = loaded.resource::<TestSector>().player;
    let platform = stations_in(&mut loaded, 0)
        .into_iter()
        .find(|station| station.kind == DockKind::PlatformMedium)
        .unwrap();
    assert_eq!(
        loaded.get::<Grievances>(platform.entity).unwrap().0[0].ship,
        loaded_player
    );
    assert!(loaded.get::<StationHull>(platform.entity).unwrap().hull < 1_200.0);
}
