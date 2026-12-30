//! Geschosse, Minen und Täuschkörper im Spielstand: die des geladenen Sektors
//! und die der gespeicherten.

mod common;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_persistence::{SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

fn drain(world: &mut World) {
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().clear();
}

fn run(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        step(world);
    }
}

fn save(store: &mut SqlitePersistence, world: &mut World, ids: &StableIdRegistry) {
    drain(world);
    let metadata = SaveMetadata::new(
        "save.ordnance",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    );
    store.save_m2(world, ids, &metadata).expect("save");
}

fn load(store: &mut SqlitePersistence) -> (World, StableIdRegistry) {
    let mut world = World::new();
    let mut ids = StableIdRegistry::new();
    store.load_m2(&mut world, &mut ids).expect("load");
    (world, ids)
}

fn shot(world: &World, owner: Entity, target: Entity, id: &str) -> PendingShot {
    let weapon = weapon_by_id(id).unwrap();
    PendingShot {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 0,
        target,
        weapon_id: weapon.id,
        weapon,
        damage: weapon.damage,
        muzzle_position: world.get::<Position>(owner).unwrap().0 + Vec3::Y * 30.0,
        direction: Vec3::NEG_Z,
    }
}

/// A penetrator, a hardened missile and a torpedo in the air, a mine astern and
/// decoys that have drawn something off.
fn fight(world: &mut World) {
    spawn_test_sector(world);
    let sector = world.resource::<TestSector>().clone();
    let (player, npc) = (sector.player, sector.npcs[0]);
    let shots = [
        shot(world, player, npc, "weapon.railgun.penetrator.s"),
        shot(world, npc, player, "weapon.missile.hardened.m"),
        shot(world, npc, player, "weapon.missile.base.s"),
        shot(world, player, npc, "weapon.torpedo.base.l"),
        shot(world, player, player, "weapon.mine.proximity.s"),
    ];
    resolve_volley(world, &shots);
    run(world, 2);
    launch_decoys(world, player).unwrap();
    run(world, 3);
}

/// In flight, stored by sector, and the counter.
type Everything = (
    Ordnance<String>,
    Vec<(u32, Ordnance<String>)>,
    ProjectileCounter,
);

/// Everything in flight and stored, ships and stations by their stable ID.
fn ordnance(world: &World, ids: &StableIdRegistry) -> Everything {
    let name = |entity: Entity| {
        ids.entity_id(entity)
            .map_or_else(|| "gone".to_string(), str::to_string)
    };
    let stored = world
        .resource::<OrdnanceStore>()
        .sectors
        .iter()
        .map(|(&sector, ordnance)| {
            let named = ordnance.map(|&reference| match reference {
                OrdnanceRef::Kept(entity) => name(entity),
                other => format!("{other:?}"),
            });
            (sector, named)
        })
        .collect();
    (
        resident_ordnance(world).map(|&entity| name(entity)),
        stored,
        *world.resource::<ProjectileCounter>(),
    )
}

fn hulls(world: &World, ids: &StableIdRegistry) -> Vec<(f32, f32)> {
    ["ship.player", "ship.npc.active"]
        .map(|id| {
            let ship = ids.entity(id).unwrap();
            (
                world.get::<ShipState>(ship).unwrap().hull,
                world.get::<ShieldState>(ship).unwrap().current,
            )
        })
        .to_vec()
}

fn count(path: &std::path::Path, sql: &str) -> i64 {
    Connection::open(path)
        .expect("connection")
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

#[test]
fn a_loaded_fight_goes_on_as_the_saved_one() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut world = World::new();
    fight(&mut world);
    let ids = registered_world(&mut world);
    let (flying, _, counter) = ordnance(&world, &ids);
    assert_eq!(flying.projectiles.len(), 5, "{flying:?}");
    assert!(!flying.decoys.is_empty());
    assert!(
        flying
            .projectiles
            .iter()
            .any(|p| matches!(p.target, Some(Aim::Decoy(_)))),
        "nothing was drawn off"
    );
    assert!(counter.next > 0 && counter.salvo > 0);

    save(&mut store, &mut world, &ids);
    assert_eq!(count(&paths.save, "SELECT COUNT(*) FROM projectiles"), 5);
    let (mut loaded, loaded_ids) = load(&mut store);
    assert_eq!(
        ordnance(&loaded, &loaded_ids),
        ordnance(&world, &ids),
        "loaded differs from saved"
    );
    for tick in 0..600 {
        step(&mut world);
        step(&mut loaded);
        assert_eq!(
            ordnance(&loaded, &loaded_ids),
            ordnance(&world, &ids),
            "tick {tick}"
        );
        assert_eq!(
            hulls(&loaded, &loaded_ids),
            hulls(&world, &ids),
            "tick {tick}"
        );
    }
}

#[test]
fn ordnance_of_a_sector_left_behind_is_saved() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut world = World::new();
    fight(&mut world);
    assert!(transition_to_sector(&mut world, BLUE_SECTOR));
    run(&mut world, 2);
    // Something in the loaded sector as well.
    let player = world.resource::<TestSector>().player;
    let mine = shot(&world, player, player, "weapon.mine.base.s");
    resolve_volley(&mut world, &[mine]);
    let ids = registered_world(&mut world);
    let (flying, stored, _) = ordnance(&world, &ids);
    assert_eq!(flying.projectiles.len(), 1);
    assert_eq!(stored.len(), 1);

    save(&mut store, &mut world, &ids);
    let (mut loaded, loaded_ids) = load(&mut store);
    assert_eq!(ordnance(&loaded, &loaded_ids), ordnance(&world, &ids));

    // Back home both find the same waiting.
    assert!(transition_to_sector(&mut world, HOME_SECTOR));
    assert!(transition_to_sector(&mut loaded, HOME_SECTOR));
    let mine = |world: &mut World| {
        world
            .query::<&Projectile>()
            .iter(world)
            .find(|p| p.kind == ProjectileKind::Mine)
            .map(|p| (p.position, p.remaining_seconds))
    };
    assert_eq!(mine(&mut loaded), mine(&mut world));
    assert!(mine(&mut loaded).is_some());
    for _ in 0..120 {
        step(&mut world);
        step(&mut loaded);
    }
    let positions = |world: &World| {
        resident_ordnance(world)
            .projectiles
            .iter()
            .map(|p| (p.id, p.position, p.remaining_seconds))
            .collect::<Vec<_>>()
    };
    assert_eq!(positions(&loaded), positions(&world));
}

#[test]
fn what_a_station_has_in_the_air_is_saved() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let at = Vec3::new(3_000.0, 0.0, 3_000.0);
    let guard = spawn_installation(&mut world, DockKind::Guard, HOME_SECTOR, at, 0.0);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    let player = world.resource::<TestSector>().player;
    let beside = at + Vec3::new(500.0, 280.0, 0.0);
    world.get_mut::<Position>(player).unwrap().0 = beside;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    // Provoke it with a shot of the player and wait for a torpedo.
    let hit = PendingShot {
        muzzle_position: beside,
        ..shot(&world, player, guard, "weapon.heavy_laser.base.s")
    };
    apply_volley(&mut world, &[hit]);
    let torpedo = |world: &mut World| {
        world
            .query::<&Projectile>()
            .iter(world)
            .any(|p| p.kind == ProjectileKind::Torpedo && p.source == WeaponSource::Station)
    };
    let mut ticks = 0;
    while !torpedo(&mut world) {
        step(&mut world);
        ticks += 1;
        assert!(ticks < 1_200, "the station fired no torpedo");
    }
    let ids = registered_world(&mut world);
    let owners = |world: &mut World| {
        world
            .query::<&Projectile>()
            .iter(world)
            .map(|p| p.owner)
            .collect::<Vec<_>>()
    };
    assert!(owners(&mut world).contains(&guard));
    // Shields are not saved and loaded ships have full ones, so both start so.
    let mut shield = world.get_mut::<ShieldState>(player).unwrap();
    shield.current = shield.max;
    shield.delay_remaining = 0.0;

    save(&mut store, &mut world, &ids);
    let (mut loaded, loaded_ids) = load(&mut store);
    let loaded_guard = loaded
        .query::<(Entity, &Installation)>()
        .iter(&loaded)
        .find(|(_, station)| station.kind == DockKind::Guard)
        .map(|(entity, _)| entity)
        .expect("the station is back");
    assert!(owners(&mut loaded).contains(&loaded_guard));
    let seen = |world: &World, ids: &StableIdRegistry| {
        let flying = resident_ordnance(world)
            .projectiles
            .iter()
            .map(|p| (p.id, p.position, p.direction, p.remaining_seconds))
            .collect::<Vec<_>>();
        (flying, hulls(world, ids))
    };
    for tick in 0..240 {
        step(&mut world);
        step(&mut loaded);
        assert_eq!(
            seen(&loaded, &loaded_ids),
            seen(&world, &ids),
            "tick {tick}"
        );
    }
}

#[test]
fn a_quiet_game_leaves_no_rows() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ids = registered_world(&mut world);
    save(&mut store, &mut world, &ids);
    for table in [
        "projectile_counter",
        "projectiles",
        "decoys",
        "projectile_luck",
        "hit_random",
        "sustained_beam_luck",
    ] {
        assert_eq!(
            count(&paths.save, &format!("SELECT COUNT(*) FROM {table}")),
            0
        );
    }
}

#[test]
fn the_hit_chance_goes_on_where_it_was_saved() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let (player, npc) = (sector.player, sector.npcs[0]);
    // Torpedoes until one of them misses the small ship.
    for _ in 0..64 {
        let torpedo = shot(&world, player, npc, "weapon.torpedo.base.l");
        resolve_volley(&mut world, &[torpedo]);
        if world
            .query::<&Projectile>()
            .iter(&world)
            .any(|p| p.target.is_none())
        {
            break;
        }
    }
    let random = *world.resource::<HitRandom>();
    assert_ne!(random, HitRandom::default());
    let ids = registered_world(&mut world);
    save(&mut store, &mut world, &ids);
    assert_eq!(count(&paths.save, "SELECT COUNT(*) FROM hit_random"), 1);

    let (loaded, loaded_ids) = load(&mut store);
    assert_eq!(*loaded.resource::<HitRandom>(), random);
    assert_eq!(ordnance(&loaded, &loaded_ids), ordnance(&world, &ids));
    let lucks = |world: &World| {
        resident_ordnance(world)
            .projectiles
            .iter()
            .map(|p| (p.id, p.luck))
            .collect::<Vec<_>>()
    };
    assert!(lucks(&world).iter().any(|&(_, luck)| luck >= 0.75));
    assert_eq!(lucks(&loaded), lucks(&world));
}
