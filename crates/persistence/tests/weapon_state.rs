//! Waffen in Content-Datenbank und Spielstand: Katalog, Munitionssorten, Waffe
//! und Munition je Fassung, Turmmodus, Angreifer, Effekte und Dauerstrahlen.

mod common;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_persistence::{
    CommandMetadata, SaveMetadata, SqlitePaths, SqlitePersistence, StableIdRegistry,
};
use navpoint_simulation::*;
use rusqlite::Connection;

use common::{paths, registered_world};

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.weapons",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

fn module(id: &str) -> &'static ModuleDefinition {
    weapon_module_for(id).unwrap_or_else(|| panic!("no module for {id}"))
}

fn inventory(world: &World, ship: Entity) -> &ModuleInventory {
    world.get::<ModuleInventory>(ship).unwrap()
}

fn dock(world: &mut World, ship: Entity) {
    let station = world.resource::<TestSector>().stations[0];
    world.entity_mut(ship).insert(DockedTo { station });
}

fn drain(world: &mut World) {
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().clear();
}

fn load(store: &mut SqlitePersistence) -> (World, StableIdRegistry, SaveMetadata, String) {
    let mut world = World::new();
    let mut ids = StableIdRegistry::new();
    let loaded = store.load_m2(&mut world, &mut ids).expect("load");
    (world, ids, loaded.metadata, loaded.checksum)
}

fn count(path: &std::path::Path, sql: &str) -> i64 {
    Connection::open(path)
        .expect("connection")
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

// --- content database ----------------------------------------------------

#[test]
fn content_database_holds_every_weapon_module_and_ammunition() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    drop(SqlitePersistence::open(paths.clone()).expect("open store"));
    let content = Connection::open(&paths.content).expect("content connection");

    let mut statement = content
        .prepare("SELECT family, variant, size, rotating, ammo_capacity, ammunition_id, damage, damage_type, range, cooldown_seconds, blast_radius, mining_rate, idle_demand FROM weapon_catalog WHERE weapon_id = ?1")
        .expect("query");
    for weapon in WEAPON_DEFINITIONS {
        statement
            .query_row([weapon.id], |row| {
                assert_eq!(
                    row.get::<_, String>(0)?,
                    weapon.family.id(),
                    "{}",
                    weapon.id
                );
                assert_eq!(
                    row.get::<_, String>(1)?,
                    weapon.variant.id(),
                    "{}",
                    weapon.id
                );
                assert_eq!(
                    row.get::<_, String>(2)?,
                    match weapon.size {
                        ModuleSize::Small => "S",
                        ModuleSize::Medium => "M",
                        ModuleSize::Large => "L",
                    }
                );
                assert_eq!(row.get::<_, bool>(3)?, weapon.rotating);
                assert_eq!(row.get::<_, u32>(4)?, weapon.ammo_capacity);
                assert_eq!(
                    row.get::<_, Option<String>>(5)?.as_deref(),
                    weapon.ammo.map(|ammo| ammo.id)
                );
                assert_eq!(row.get::<_, f32>(6)?, weapon.damage);
                assert_eq!(
                    row.get::<_, Option<String>>(7)?.as_deref(),
                    weapon.damage_type.map(DamageType::id)
                );
                assert_eq!(row.get::<_, f32>(8)?, weapon.range);
                assert_eq!(row.get::<_, f32>(9)?, weapon.cooldown_seconds);
                assert_eq!(row.get::<_, f32>(10)?, weapon.blast_radius);
                assert_eq!(row.get::<_, f32>(11)?, weapon.mining_rate);
                assert_eq!(row.get::<_, f32>(12)?, weapon.idle_demand);
                Ok(())
            })
            .unwrap_or_else(|error| panic!("{}: {error}", weapon.id));
    }
    assert_eq!(
        count(&paths.content, "SELECT COUNT(*) FROM weapon_catalog"),
        WEAPON_DEFINITIONS.len() as i64
    );

    let modules = MODULE_DEFINITIONS
        .iter()
        .filter_map(|module| Some((module.id, module.weapon?.id)))
        .collect::<Vec<_>>();
    for (module, weapon) in &modules {
        let stored: String = content
            .query_row(
                "SELECT weapon_id FROM weapon_modules WHERE module_id = ?1",
                [module],
                |row| row.get(0),
            )
            .unwrap_or_else(|error| panic!("{module}: {error}"));
        assert_eq!(&stored, weapon);
    }
    assert_eq!(
        count(&paths.content, "SELECT COUNT(*) FROM weapon_modules"),
        modules.len() as i64
    );

    for ammo in AMMO_DEFINITIONS {
        let (pack, price): (u32, f32) = content
            .query_row(
                "SELECT pack_size, pack_price FROM ammunition_definitions WHERE ammunition_id = ?1",
                [ammo.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap_or_else(|error| panic!("{}: {error}", ammo.id));
        assert_eq!((pack, price), (ammo.pack_size, ammo.pack_price));
    }
    assert_eq!(
        count(
            &paths.content,
            "SELECT COUNT(*) FROM ammunition_definitions"
        ),
        AMMO_DEFINITIONS.len() as i64
    );
    assert_eq!(
        count(&paths.content, "SELECT COUNT(*) FROM damage_types"),
        3
    );
}

// --- running state -------------------------------------------------------

struct Fight {
    player: Entity,
    npc: Entity,
    sector_station: Entity,
    platform: Entity,
}

/// A player with catalog weapons, half spent magazines, a mode, attackers,
/// effects on everything that can carry them and a running cutter beam.
fn fight(world: &mut World) -> Fight {
    spawn_test_sector(world);
    let sector = world.resource::<TestSector>().clone();
    let (player, npc, sector_station) = (sector.player, sector.npcs[0], sector.stations[1]);
    dock(world, player);
    swap_weapon(
        world,
        player,
        0,
        Some(module("weapon.heavy_laser.cutter.s")),
    )
    .expect("fixed mount");
    swap_weapon(
        world,
        player,
        2,
        Some(module("weapon.autocannon_turret.ap.s")),
    )
    .expect("turret");
    world.entity_mut(player).remove::<DockedTo>();
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        let cannon = &mut inventory.hardpoints[2];
        cannon.ammo = 37;
        cannon.reload_progress = 0.625;
        cannon.enabled = true;
        cannon.target = Some(npc);
        inventory.hardpoints[0].mining_buffer = 0.375;
        // The mounts taken off keep theirs.
        let stowed = inventory
            .stowed_modules
            .iter_mut()
            .find_map(|stowed| stowed.hardpoint.as_mut())
            .expect("a stowed mount");
        stowed.reload_progress = 0.25;
    }
    let platform = spawn_installation(
        world,
        DockKind::PlatformHeavy,
        sector.id,
        Vec3::new(900.0, 40.0, -600.0),
        0.5,
    );

    assert!(set_turret_mode(world, player, TurretMode::FireAtWill));
    record_attack(world, player, npc);
    record_attack(world, player, sector_station);
    record_attack(world, player, platform);
    apply_effect(
        world,
        player,
        WeaponEffect::Slow {
            speed_factor: 0.5,
            seconds: 5.0,
        },
    );
    apply_effect(world, player, WeaponEffect::OwnShieldDown { seconds: 3.0 });
    apply_effect(world, npc, WeaponEffect::Emp { seconds: 5.0 });
    apply_effect(
        world,
        sector_station,
        WeaponEffect::DisableDrive { seconds: 3.0 },
    );
    apply_effect(world, platform, WeaponEffect::Emp { seconds: 4.0 });
    let cutter = weapon_by_id("weapon.heavy_laser.cutter.s").unwrap();
    world.entity_mut(player).insert(SustainedBeams {
        beams: vec![SustainedBeam {
            hardpoint_index: 0,
            weapon: cutter,
            target: npc,
            elapsed_ticks: 17,
            total_ticks: 90,
            luck: 0.5,
            from: Vec3::new(1.0, 2.0, 3.0),
            to: Vec3::new(4.0, 5.0, 6.0),
        }],
    });
    drain(world);
    Fight {
        player,
        npc,
        sector_station,
        platform,
    }
}

fn platform_of(world: &mut World) -> Entity {
    world
        .query::<(Entity, &Installation)>()
        .iter(world)
        .find(|(_, station)| station.kind == DockKind::PlatformHeavy)
        .map(|(entity, _)| entity)
        .expect("platform")
}

#[test]
fn a_running_fight_is_saved_and_loaded() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut world = World::new();
    let before = fight(&mut world);
    // Waiting for the next step, and a flight of decoys.
    world
        .resource_mut::<CommandQueue>()
        .commands
        .push_back(SimulationCommand::SetTurretMode {
            ship: before.player,
            mode: TurretMode::MyTarget,
        });
    assert!(launch_decoys(&mut world, before.player).expect("decoys") > 0);
    drain(&mut world);
    let ids = registered_world(&mut world);
    let mut saved = metadata(&store);
    saved
        .command_metadata
        .push(CommandMetadata::new("command.mode", 7));
    let receipt = store.save_m2(&world, &ids, &saved).expect("save");

    let (mut loaded, loaded_ids, loaded_metadata, checksum) = load(&mut store);
    assert_eq!(checksum, receipt.checksum);
    let sector = loaded.resource::<TestSector>().clone();
    let (player, npc, sector_station) = (sector.player, sector.npcs[0], sector.stations[1]);
    let platform = platform_of(&mut loaded);

    // Weapon and ammunition of every mount.
    let (original, restored) = (inventory(&world, before.player), inventory(&loaded, player));
    for (was, is) in original.hardpoints.iter().zip(&restored.hardpoints) {
        let weapon = |inventory: &ModuleInventory, id: Option<u64>| {
            id.and_then(|id| inventory.module(id))
                .map(|module| module.definition.id)
        };
        assert_eq!(
            weapon(restored, is.module_instance_id),
            weapon(original, was.module_instance_id)
        );
        assert_eq!(is.ammo, was.ammo);
        assert_eq!(is.reload_progress, was.reload_progress);
        assert_eq!(is.mining_buffer, was.mining_buffer);
    }
    assert_eq!(restored.hardpoints[2].ammo, 37);
    assert_eq!(restored.hardpoints[2].reload_progress, 0.625);
    assert_eq!(restored.hardpoints[2].target, Some(npc));
    assert!(restored.stowed_modules.iter().any(|stowed| {
        stowed
            .hardpoint
            .as_ref()
            .is_some_and(|mount| mount.reload_progress == 0.25)
    }));

    assert_eq!(turret_mode(&loaded, player), TurretMode::FireAtWill);
    assert_eq!(
        loaded.get::<Attackers>(player).unwrap().0,
        [npc, sector_station, platform].map(|entity| Attacker {
            entity,
            seconds: GRIEVANCE_SECONDS
        })
    );
    for (now, was) in [
        (player, before.player),
        (npc, before.npc),
        (sector_station, before.sector_station),
        (platform, before.platform),
    ] {
        assert_eq!(combat_effects(&loaded, now), combat_effects(&world, was));
        assert_ne!(combat_effects(&loaded, now), CombatEffects::default());
    }
    let beam = loaded.get::<SustainedBeams>(player).unwrap().beams[0];
    assert_eq!(
        beam,
        SustainedBeam {
            target: npc,
            ..world.get::<SustainedBeams>(before.player).unwrap().beams[0]
        }
    );
    assert!(matches!(
        loaded.resource::<CommandQueue>().commands.front(),
        Some(SimulationCommand::SetTurretMode { ship, mode: TurretMode::MyTarget }) if *ship == player
    ));
    let in_flight = resident_ordnance(&world);
    assert!(!in_flight.decoys.is_empty());
    let loaded_flight = resident_ordnance(&loaded);
    assert_eq!(
        (loaded_flight.projectiles.len(), loaded_flight.decoys.len()),
        (in_flight.projectiles.len(), in_flight.decoys.len())
    );

    let again = store
        .save_m2(&loaded, &loaded_ids, &loaded_metadata)
        .expect("save again");
    assert_eq!(again.checksum, receipt.checksum);

    // The effects keep running out and the waiting command is carried out.
    step(&mut loaded);
    assert_eq!(turret_mode(&loaded, player), TurretMode::MyTarget);
    assert!(combat_effects(&loaded, player).slow < 5.0);
    for _ in 0..(6 * 60) {
        step(&mut loaded);
    }
    assert_eq!(combat_effects(&loaded, player), CombatEffects::default());
    assert_eq!(combat_effects(&loaded, platform), CombatEffects::default());
}

#[test]
fn every_turret_mode_is_kept_and_a_quiet_ship_leaves_no_rows() {
    for mode in TurretMode::ALL {
        let temporary = tempfile::tempdir().expect("temporary directory");
        let paths = paths(temporary.path());
        let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        assert!(set_turret_mode(&mut world, player, mode));
        let ids = registered_world(&mut world);
        let saved = metadata(&store);
        store.save_m2(&world, &ids, &saved).expect("save");
        let (loaded, ..) = load(&mut store);
        let player = loaded.resource::<TestSector>().player;
        assert_eq!(turret_mode(&loaded, player), mode);
        assert_eq!(
            count(&paths.save, "SELECT COUNT(*) FROM ship_turret_mode"),
            i64::from(mode != TurretMode::Defend)
        );
        for table in [
            "ship_attackers",
            "combat_effects",
            "sustained_beams",
            "weapon_runtime_progress",
            "inactive_hardpoint_progress",
        ] {
            assert_eq!(
                count(&paths.save, &format!("SELECT COUNT(*) FROM {table}")),
                0
            );
        }
    }
}

#[test]
fn a_station_target_and_a_vanished_target_can_be_saved() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let platform = spawn_installation(
        &mut world,
        DockKind::PlatformHeavy,
        sector.id,
        Vec3::new(700.0, 0.0, 0.0),
        1.0,
    );
    let gone = world.spawn_empty().id();
    world.despawn(gone);
    {
        let mut inventory = world.get_mut::<ModuleInventory>(sector.player).unwrap();
        inventory.hardpoints[0].target = Some(platform);
        inventory.hardpoints[2].target = Some(gone);
    }
    let ids = registered_world(&mut world);
    let saved = metadata(&store);
    store.save_m2(&world, &ids, &saved).expect("save");

    let (mut loaded, ..) = load(&mut store);
    let player = loaded.resource::<TestSector>().player;
    let platform = platform_of(&mut loaded);
    assert_eq!(
        inventory(&loaded, player).hardpoints[0].target,
        Some(platform)
    );
    assert_eq!(inventory(&loaded, player).hardpoints[2].target, None);
}

/// The NPC of the amber sector with a mount taken off, then left behind.
fn leave_an_armed_npc_behind(world: &mut World) {
    load_sector(world, AMBER_SECTOR);
    let npc = world.resource::<TestSector>().npcs[0];
    dock(world, npc);
    swap_weapon(
        world,
        npc,
        2,
        Some(module("weapon.autocannon_turret.storm.s")),
    )
    .expect("turret");
    world.entity_mut(npc).remove::<DockedTo>();
    {
        let mut inventory = world.get_mut::<ModuleInventory>(npc).unwrap();
        let turret = &mut inventory.hardpoints[2];
        turret.ammo = 11;
        turret.reload_progress = 0.5;
        turret.mining_buffer = 0.75;
        inventory
            .stowed_modules
            .iter_mut()
            .find_map(|stowed| stowed.hardpoint.as_mut())
            .expect("a stowed mount")
            .reload_progress = 0.125;
    }
    load_sector(world, HOME_SECTOR);
    drain(world);
}

#[test]
fn mounts_of_an_inactive_sector_keep_their_progress() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut world = World::new();
    spawn_game_sector(&mut world);
    leave_an_armed_npc_behind(&mut world);
    let ids = registered_world(&mut world);
    let saved = metadata(&store);
    let receipt = store.save_m2(&world, &ids, &saved).expect("save");

    let (loaded, loaded_ids, loaded_metadata, checksum) = load(&mut store);
    assert_eq!(checksum, receipt.checksum);
    let stored = &loaded.resource::<SectorStore>().sectors[&AMBER_SECTOR].npcs[0];
    let turret = &stored.modules.hardpoints[2];
    assert_eq!(
        stored
            .modules
            .module(turret.module_instance_id.unwrap())
            .unwrap()
            .definition
            .id,
        "module.autocannon_turret.storm.s"
    );
    assert_eq!(
        (turret.ammo, turret.reload_progress, turret.mining_buffer),
        (11, 0.5, 0.75)
    );
    assert!(stored.modules.stowed_modules.iter().any(|stowed| {
        stowed
            .hardpoint
            .as_ref()
            .is_some_and(|mount| mount.reload_progress == 0.125)
    }));
    let again = store
        .save_m2(&loaded, &loaded_ids, &loaded_metadata)
        .expect("save again");
    assert_eq!(again.checksum, receipt.checksum);
}

// --- files from before the weapon catalog --------------------------------

/// Written by the build of commit be3c413, the last one before the catalog:
/// the home sector with the amber sector left behind, player magazines partly
/// spent (117 and 76), a target on the first NPC and one waiting command.
mod before_catalog {
    pub const CONTENT: &str = include_str!("fixtures/pre_weapons/content.sql");
    pub const SAVE: &str = include_str!("fixtures/pre_weapons/save.sql");
    pub const INFRASTRUCTURE: &str = include_str!("fixtures/pre_weapons/infrastructure.sql");
    pub const CONTENT_HASH: &str =
        "ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad";
    pub const CHECKSUM: &str = "112d86c83931f2b8baf3e510d3b9d63cdce4d501c0de07b3fac28c2f424b9146";
}

fn write_database(path: &std::path::Path, dump: &str) {
    Connection::open(path)
        .expect("fixture connection")
        .execute_batch(dump)
        .expect("fixture");
}

fn assert_old_game(world: &mut World) {
    let sector = world.resource::<TestSector>().clone();
    assert_eq!(sector.id, HOME_SECTOR);
    assert_eq!(sector.npcs.len(), 3);
    let inventory = inventory(world, sector.player);
    let mounts = inventory
        .hardpoints
        .iter()
        .filter_map(|mount| {
            let module = inventory.module(mount.module_instance_id?)?;
            Some((module.definition.id, mount.ammo, mount.target))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        mounts,
        [
            ("scout_fixed_pulse_module", 117, Some(sector.npcs[0])),
            ("turret_pulse_module", 76, Some(sector.npcs[0])),
        ]
    );
    assert_eq!(turret_mode(world, sector.player), TurretMode::Defend);
    assert_eq!(*world.resource::<HitRandom>(), HitRandom::default());
    assert_eq!(world.resource::<CommandQueue>().commands.len(), 1);
    let amber = &world.resource::<SectorStore>().sectors[&AMBER_SECTOR];
    assert_eq!((amber.stations.len(), amber.npcs.len()), (2, 1));
    // Old hull values and the old station reactor become the new ones, in the
    // loaded sector and in a stored one.
    for &station in &sector.stations {
        let hull = world.get::<StationHull>(station).unwrap();
        assert_eq!(hull.hull_max, STATION_HULL_MAX);
        assert!(world.get::<EnergyState>(station).unwrap().generation_rate >= 30.0);
    }
    for station in &amber.stations {
        assert_eq!(station.hull.hull_max, STATION_HULL_MAX);
        assert!(station.energy.generation_rate >= 30.0);
    }
    for npc in &amber.npcs {
        assert_eq!(npc.state.hull_max, 700.0 + npc.modules.module_hull_max());
        assert_eq!(npc.state.hull, npc.state.hull_max);
        assert_eq!(
            npc.energy.generation_rate,
            npc.state.class.energy_production + npc.modules.energy_production()
        );
    }
    let state = world.get::<ShipState>(sector.player).unwrap();
    assert_eq!(state.mass_dry, state.class.mass_dry);
    assert_eq!(
        state.hull_max,
        state.class.hull_max + inventory.module_hull_max()
    );
}

/// Load, save what was loaded and load that again.
fn load_and_save_old_game(paths: SqlitePaths) {
    let mut store = SqlitePersistence::open(paths).expect("open old databases");
    let (mut world, ids, metadata, _) = load(&mut store);
    assert_old_game(&mut world);
    assert_eq!(metadata.content, store.content_manifest().content_ref());
    store.save_m2(&world, &ids, &metadata).expect("save again");
    let (mut again, ..) = load(&mut store);
    assert_old_game(&mut again);
    step(&mut again);
}

#[test]
fn old_databases_load_and_gain_the_catalog() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    write_database(&paths.content, before_catalog::CONTENT);
    write_database(&paths.save, before_catalog::SAVE);
    write_database(&paths.infrastructure, before_catalog::INFRASTRUCTURE);
    let old_weapons = count(&paths.content, "SELECT COUNT(*) FROM weapon_definitions");
    assert_eq!(old_weapons, 2);

    let mut store = SqlitePersistence::open(paths.clone()).expect("open old databases");
    assert_eq!(
        store.content_manifest().content_hash,
        before_catalog::CONTENT_HASH
    );
    // The hashed tables stay as they were, the catalog comes beside them.
    assert_eq!(
        count(&paths.content, "SELECT COUNT(*) FROM weapon_definitions"),
        old_weapons
    );
    assert_eq!(
        count(&paths.content, "SELECT COUNT(*) FROM weapon_catalog"),
        WEAPON_DEFINITIONS.len() as i64
    );
    assert_eq!(
        count(
            &paths.content,
            "SELECT COUNT(*) FROM ammunition_definitions"
        ),
        AMMO_DEFINITIONS.len() as i64
    );
    let (mut world, _, _, checksum) = load(&mut store);
    assert_eq!(checksum, before_catalog::CHECKSUM);
    assert_old_game(&mut world);
    drop(store);
    load_and_save_old_game(paths);
}

#[test]
fn old_save_loads_beside_a_newly_written_content_file() {
    // With and without the old infrastructure file.
    for keep_infrastructure in [true, false] {
        let temporary = tempfile::tempdir().expect("temporary directory");
        let paths = paths(temporary.path());
        write_database(&paths.save, before_catalog::SAVE);
        if keep_infrastructure {
            write_database(&paths.infrastructure, before_catalog::INFRASTRUCTURE);
        }
        let store = SqlitePersistence::open(paths.clone()).expect("open store");
        assert_ne!(
            store.content_manifest().content_hash,
            before_catalog::CONTENT_HASH
        );
        drop(store);
        load_and_save_old_game(paths);
    }
}

// --- files from before the Holk's large mounts -----------------------------

/// Written by the build of commit bcfb2ca: the player flies the Holk with its
/// three mounts, a medium pulse turret, a large missile launcher with 4 rounds
/// and medium point defense with 77.
mod holk_three_mounts {
    pub const CONTENT: &str = include_str!("fixtures/holk_three_mounts/content.sql");
    pub const SAVE: &str = include_str!("fixtures/holk_three_mounts/save.sql");
    pub const INFRASTRUCTURE: &str = include_str!("fixtures/holk_three_mounts/infrastructure.sql");
    pub const CONTENT_HASH: &str =
        "8c22f1d10a876734f4b2074471193e0576406f4d88f195f12f46569b9e76722c";
}

fn assert_old_holk(world: &mut World) {
    let player = world.resource::<TestSector>().player;
    assert_eq!(
        world.get::<ShipState>(player).unwrap().class.id,
        ShipClassId::Hauler
    );
    let inventory = inventory(world, player);
    assert_eq!(inventory.hardpoints.len(), HAULER_HARDPOINTS.len());
    let mounts = inventory
        .hardpoints
        .iter()
        .map(|mount| {
            let module = mount.module_instance_id.and_then(|id| inventory.module(id));
            (
                module.map(|module| module.definition.id),
                mount.ammo,
                mount.enabled,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        mounts,
        [
            (Some(module("turret_pulse_m").id), 0, true),
            // The mount takes M now; the L launcher is in storage.
            (None, 0, false),
            (Some(module("weapon.point_defense.base.m").id), 77, true),
            (None, 0, false),
            (None, 0, false),
            (None, 0, false),
        ]
    );
    let missile = inventory
        .stowed_modules
        .iter()
        .find(|stowed| stowed.module.definition.id == module("weapon.missile.base.l").id)
        .expect("the launcher is kept");
    assert_eq!(missile.hardpoint.as_ref().unwrap().ammo, 4);
    let ModuleSlot::Hardpoint(new_mount) = missile.module.slot else {
        panic!("a weapon belongs to a mount");
    };
    assert!(
        HAULER_HARDPOINTS[new_mount]
            .accepted_sizes
            .contains(&ModuleSize::Large)
    );
}

#[test]
fn a_holk_saved_with_three_mounts_loads_with_the_new_ones_empty() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    write_database(&paths.content, holk_three_mounts::CONTENT);
    write_database(&paths.save, holk_three_mounts::SAVE);
    write_database(&paths.infrastructure, holk_three_mounts::INFRASTRUCTURE);
    let mut store = SqlitePersistence::open(paths.clone()).expect("open old databases");
    assert_eq!(
        store.content_manifest().content_hash,
        holk_three_mounts::CONTENT_HASH
    );
    let (mut world, ids, metadata, _) = load(&mut store);
    assert_old_holk(&mut world);
    store.save_m2(&world, &ids, &metadata).expect("save again");
    let (mut again, mut ids, metadata, _) = load(&mut store);
    assert_old_holk(&mut again);
    // Old hull values become the new ones; the damage keeps its share (the
    // saved Holk had 1260 of 1430 points).
    let player = again.resource::<TestSector>().player;
    let state = again.get::<ShipState>(player).unwrap();
    assert!(state.hull_max > 1_430.0);
    assert!((state.hull / state.hull_max - 1_260.0 / 1_430.0).abs() < 1.0e-6);
    step(&mut again);
    drain(&mut again);

    // Mounted where it fits now, the launcher has its rounds again.
    dock(&mut again, player);
    let launcher = module("weapon.missile.base.l");
    let new_mount = inventory(&again, player)
        .stowed_modules
        .iter()
        .find_map(|stowed| match stowed.module.slot {
            ModuleSlot::Hardpoint(index) if std::ptr::eq(stowed.module.definition, launcher) => {
                Some(index)
            }
            _ => None,
        })
        .expect("the launcher is kept");
    swap_weapon(&mut again, player, new_mount, Some(launcher)).expect("mount the launcher");
    assert_eq!(inventory(&again, player).hardpoints[new_mount].ammo, 4);
    again.entity_mut(player).remove::<DockedTo>();
    drain(&mut again);

    // The new mounts take weapons and are kept from then on.
    let player = again.resource::<TestSector>().player;
    dock(&mut again, player);
    let torpedo = module("weapon.torpedo.base.l");
    let mount = HAULER_HARDPOINTS.len() - 1;
    let instance = swap_weapon(&mut again, player, mount, Some(torpedo))
        .expect("mount a torpedo")
        .expect("a new module");
    // The game names new modules the same way before it saves.
    ids.register_ship_module(player, instance, "ship.player.module.torpedo")
        .expect("name the module");
    again.entity_mut(player).remove::<DockedTo>();
    drain(&mut again);
    store.save_m2(&again, &ids, &metadata).expect("save armed");
    let (armed, ..) = load(&mut store);
    let player = armed.resource::<TestSector>().player;
    let inventory = inventory(&armed, player);
    let module = inventory.hardpoints[mount]
        .module_instance_id
        .and_then(|id| inventory.module(id))
        .expect("the torpedo stays");
    assert!(std::ptr::eq(module.definition, torpedo));
}
