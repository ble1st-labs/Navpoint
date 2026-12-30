mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{
    CommandMetadata, RngStreamState, SaveMetadata, SqlitePersistence, StableIdRegistry,
    capture_m2_snapshot,
};
use navpoint_simulation::{
    ALLOY_CARGO, ALLOY_PRODUCTION_RECIPE, CargoHold, CargoStack, CargoTransferCommand,
    CargoTransferDirection, CommandQueue, ConsumerId, ConsumerState, ContainerPhase, ContainerUnit,
    ControlInput, DockKind, DockPhase, DockSite, DockedTo, Docks, EnergyPriority, EnergyState,
    EscapePodDrift, EscapePodEjected, FIXED_WEAPON_MODULE, FOOD_CARGO, Heading, MainDriveOff,
    ModuleInventory, ModuleSlot, ModuleType, NpcShip, ORE_CARGO, Position, ProductionStartCommand,
    RepairRequestCommand, RepairTarget, SalvagePod, ShipControlInput, ShipState, SimulationCommand,
    StationDefense, StationHull, StationInventory, StationModuleInventory, StationTrade,
    TestSector, ThrusterState, Velocity, queue_command, recompute_ship_derived, spawn_test_sector,
};

use common::{paths, registered_world};

fn consumer(
    id: ConsumerId,
    priority: EnergyPriority,
    definition_order: usize,
    requested_rate: f32,
) -> ConsumerState {
    let requested_energy = requested_rate / 60.0;
    ConsumerState {
        id,
        priority,
        definition_order,
        requested_rate,
        requested_energy,
        allocated_energy: requested_energy * 0.75,
        allocated_rate: requested_rate * 0.75,
        supply_ratio: 0.75,
    }
}

fn ship_module_at(world: &World, ship: Entity, slot: ModuleSlot) -> u64 {
    world
        .get::<ModuleInventory>(ship)
        .unwrap()
        .modules
        .iter()
        .find(|module| module.slot == slot)
        .unwrap()
        .instance_id
}

fn station_modules(world: &World, station: Entity) -> (u64, u64, u64) {
    let inventory = world.get::<StationModuleInventory>(station).unwrap();
    let id = |kind| {
        inventory
            .modules
            .iter()
            .find(|module| module.definition.module_type == kind)
            .unwrap()
            .instance_id
    };
    (
        id(ModuleType::Defense),
        id(ModuleType::Repair),
        id(ModuleType::Production),
    )
}

fn complex_world() -> (World, StableIdRegistry) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<navpoint_simulation::TestSector>().clone();
    let player = sector.player;
    let station_zero = sector.stations[0];
    let station_one = sector.stations[1];
    let active_npc = sector.npcs[0];
    let class = world.get::<ShipState>(player).unwrap().class;
    let engine = ship_module_at(&world, player, ModuleSlot::Internal(0));
    let fixed = ship_module_at(&world, player, ModuleSlot::Hardpoint(0));
    let turret = ship_module_at(&world, player, ModuleSlot::Hardpoint(2));

    world
        .get_mut::<ModuleInventory>(player)
        .unwrap()
        .unmount(class, turret, true)
        .unwrap();
    {
        let mut cargo = world.get_mut::<CargoHold>(player).unwrap();
        cargo.add(&ORE_CARGO, 3.5).unwrap();
        cargo.add(&FOOD_CARGO, 2.25).unwrap();
    }
    recompute_ship_derived(&mut world, player);
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        for (index, module) in inventory.modules.iter_mut().enumerate() {
            module.hull = module.definition.hull_max - (index as f32 + 1.0) * 0.5;
        }
        inventory.module_mut(fixed).unwrap().active = true;
        {
            let hardpoint = inventory.hardpoint_mut(0).unwrap();
            hardpoint.ammo = 73;
            hardpoint.charge = 4.25;
            hardpoint.cooldown_remaining = 0.2;
            hardpoint.aim_direction = Vec3::new(0.2, 0.1, -1.0).normalize();
            hardpoint.target = Some(active_npc);
            hardpoint.auto_acquire = true;
            hardpoint.enabled = false;
            hardpoint.triggered = true;
        }
        {
            let hardpoint = inventory.hardpoint_mut(1).unwrap();
            assert_eq!(hardpoint.module_instance_id, None);
            hardpoint.ammo = 7;
            hardpoint.charge = 1.5;
            hardpoint.cooldown_remaining = 0.1;
            hardpoint.aim_direction = Vec3::new(-0.25, 0.2, -1.0).normalize();
            hardpoint.target = Some(active_npc);
            hardpoint.auto_acquire = true;
            hardpoint.enabled = true;
            hardpoint.triggered = true;
        }
        {
            let hardpoint = inventory.hardpoint_mut(2).unwrap();
            assert_eq!(hardpoint.module_instance_id, None);
            hardpoint.charge = 0.5;
            hardpoint.cooldown_remaining = 0.05;
            hardpoint.aim_direction = Vec3::new(0.1, -0.2, -1.0).normalize();
        }
        let stowed = inventory.stowed_modules.get_mut(0).unwrap();
        stowed.module.hull = 11.25;
        stowed.module.active = true;
        let hardpoint = stowed.hardpoint.as_mut().unwrap();
        hardpoint.ammo = 61;
        hardpoint.charge = 9.5;
        hardpoint.cooldown_remaining = 0.45;
        hardpoint.aim_direction = Vec3::new(0.4, 0.2, -1.0).normalize();
        hardpoint.target = Some(active_npc);
        hardpoint.auto_acquire = true;
        hardpoint.enabled = true;
        hardpoint.triggered = true;
    }
    recompute_ship_derived(&mut world, player);
    {
        let mut state = world.get_mut::<ShipState>(player).unwrap();
        state.hull = 633.5;
        state.propulsion_supply_ratio = 0.75;
        state.last_propulsion_demand = 48.0;
        let mut energy = world.get_mut::<EnergyState>(player).unwrap();
        energy.stored = 173.25;
        energy.last_generation = 1.75;
        energy.last_requested = 9.5;
        energy.last_allocated = 8.25;
        energy.last_stored_before = 171.5;
        energy.last_curtailed = 0.125;
        energy.propulsion_supply_ratio = 0.75;
        energy.station_module_limits_enforced = true;
        energy.consumers = vec![
            consumer(ConsumerId::Propulsion, EnergyPriority::Propulsion, 0, 48.0),
            consumer(
                ConsumerId::Module(engine),
                EnergyPriority::Propulsion,
                1,
                12.0,
            ),
            consumer(
                ConsumerId::Hardpoint(player, 0),
                EnergyPriority::WeaponsDefense,
                4,
                8.0,
            ),
            consumer(
                ConsumerId::Hardpoint(player, 1),
                EnergyPriority::WeaponsDefense,
                5,
                4.0,
            ),
        ];
    }
    world.get_mut::<Position>(player).unwrap().0 = Vec3::new(12.0, 34.0, 56.0);
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::new(1.0, 2.0, 3.0);
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.3, -0.2);
    world.insert_resource(ControlInput {
        throttle: 0.5,
        turn: -0.25,
        pitch: 0.125,
        dock_requested: true,
        roll: 0.0,
    });
    world.entity_mut(player).insert(DockedTo {
        station: station_zero,
    });
    world
        .entity_mut(active_npc)
        .insert(ShipControlInput(ControlInput {
            throttle: -0.5,
            turn: 0.75,
            pitch: -0.125,
            dock_requested: true,
            roll: 0.0,
        }));
    {
        let mut npc = world.get_mut::<NpcShip>(active_npc).unwrap();
        npc.waypoints = [Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0)];
        npc.target_index = 0;
        npc.arrival_radius = 9.5;
    }

    {
        let mut inventory = world.get_mut::<StationInventory>(station_zero).unwrap();
        inventory.cargo.add(&ORE_CARGO, 10.0).unwrap();
        inventory.cargo.remove(&ORE_CARGO, 2.0).unwrap();
        inventory.cargo.add(&ALLOY_CARGO, 2.0).unwrap();
        inventory.permissions.allow_load = false;
        inventory.permissions.allow_unload = true;
        inventory.permissions.allowed_classes = vec!["ore", "alloy"];
    }
    world
        .get_mut::<StationTrade>(station_zero)
        .unwrap()
        .offered_classes = vec![&ALLOY_CARGO, &ORE_CARGO];
    let (defense_zero, repair_zero, production_zero) = station_modules(&world, station_zero);
    let (_, _, production_one) = station_modules(&world, station_one);
    {
        let mut modules = world
            .get_mut::<StationModuleInventory>(station_zero)
            .unwrap();
        {
            let production = modules.module_mut(production_zero).unwrap();
            production.hull = 61.5;
            production.active = true;
            production.production.running = true;
            production.production.enabled = true;
            production.production.progress_seconds = 0.75;
            production.production.energy_invested = 12.5;
            production.production.reserved_inputs = vec![CargoStack::new(&ORE_CARGO, 2.0)];
        }
        {
            let repair = modules.module_mut(repair_zero).unwrap();
            repair.repair.enabled = true;
            repair.repair.target = Some(RepairTarget::module(player, engine));
        }
        modules.module_mut(defense_zero).unwrap().active = true;
    }
    {
        let mut defense = world.get_mut::<StationDefense>(station_zero).unwrap();
        defense.enabled = true;
        defense.auto_acquire = true;
        defense.target = Some(active_npc);
        defense.aim_direction = Vec3::new(-0.3, 0.25, -1.0).normalize();
        defense.energy_demand = 3.25;
        defense.triggered = true;
        defense.charge = 7.5;
        defense.cooldown_remaining = 0.2;
        defense.ammo = 67;
    }
    {
        let mut hull = world.get_mut::<StationHull>(station_zero).unwrap();
        hull.hull = 875.5;
        let mut energy = world.get_mut::<EnergyState>(station_zero).unwrap();
        energy.stored = 66.25;
        energy.last_generation = 0.5;
        energy.last_requested = 2.0;
        energy.last_allocated = 1.5;
        energy.last_stored_before = 65.75;
        energy.last_curtailed = 0.25;
        energy.station_module_limits_enforced = true;
        energy.consumers = vec![
            consumer(
                ConsumerId::StationDefense(station_zero),
                EnergyPriority::WeaponsDefense,
                32,
                12.0,
            ),
            consumer(
                ConsumerId::StationModule(station_zero, production_zero),
                EnergyPriority::RepairProduction,
                31,
                16.0,
            ),
        ];
    }
    {
        let mut modules = world
            .get_mut::<StationModuleInventory>(station_one)
            .unwrap();
        let production = modules.module_mut(production_one).unwrap();
        production.production.running = false;
        production.production.enabled = false;
        production.production.progress_seconds = 2.0;
        production.production.energy_invested = 32.0;
        production.production.pending_outputs = vec![CargoStack::new(&ALLOY_CARGO, 1.0)];
        production.production.completed = true;
        production.production.pending_reported = false;
    }

    let commands = vec![
        SimulationCommand::CargoTransferBeforeStation(CargoTransferCommand {
            ship: player,
            station: station_zero,
            class: &ORE_CARGO,
            quantity: 1.25,
            direction: CargoTransferDirection::Unload,
        }),
        SimulationCommand::MountModule {
            ship: player,
            definition: &FIXED_WEAPON_MODULE,
            slot: ModuleSlot::Hardpoint(1),
        },
        SimulationCommand::UnmountModule {
            ship: player,
            instance_id: fixed,
        },
        SimulationCommand::SetModuleActive {
            ship: player,
            instance_id: fixed,
            active: true,
        },
        SimulationCommand::AssignTarget {
            owner: player,
            hardpoint_index: 1,
            target: Some(active_npc),
        },
        SimulationCommand::SetWeaponEnabled {
            ship: player,
            hardpoint_index: 0,
            enabled: true,
        },
        SimulationCommand::SetWeaponTrigger {
            ship: player,
            hardpoint_index: 2,
            triggered: true,
        },
        SimulationCommand::SetStationDefenseEnabled {
            station: station_zero,
            enabled: true,
        },
        SimulationCommand::SetStationDefenseTrigger {
            station: station_zero,
            triggered: false,
        },
        SimulationCommand::SetStationDefenseTarget {
            station: station_zero,
            target: Some(active_npc),
        },
        SimulationCommand::SetStationModuleActive {
            station: station_zero,
            instance_id: production_zero,
            active: true,
        },
        SimulationCommand::RequestRepair(RepairRequestCommand {
            station: station_zero,
            ship: player,
            repair_module: Some(repair_zero),
            target_module: Some(engine),
        }),
        SimulationCommand::CancelRepair {
            station: station_zero,
            instance_id: repair_zero,
        },
        SimulationCommand::StartProduction(ProductionStartCommand::default_recipe(
            station_one,
            production_one,
        )),
        SimulationCommand::StartProduction(ProductionStartCommand::new(
            station_zero,
            production_zero,
            &ALLOY_PRODUCTION_RECIPE,
        )),
        SimulationCommand::SetProductionEnabled {
            station: station_one,
            instance_id: production_one,
            enabled: true,
        },
        SimulationCommand::CargoTransfer(CargoTransferCommand {
            ship: player,
            station: station_zero,
            class: &FOOD_CARGO,
            quantity: 2.0,
            direction: CargoTransferDirection::Load,
        }),
        SimulationCommand::SwapWeapon {
            ship: player,
            hardpoint_index: 2,
            definition: navpoint_simulation::weapon_module_for("weapon.autocannon_turret.ap.s"),
        },
        SimulationCommand::SwapWeapon {
            ship: player,
            hardpoint_index: 0,
            definition: None,
        },
    ];
    for command in commands {
        queue_command(&mut world, command);
    }
    let ids = registered_world(&mut world);
    (world, ids)
}

#[test]
fn motion_state_survives_and_saves_without_it_still_load() {
    let (mut original, ids) = complex_world();
    let player = original.resource::<TestSector>().player;
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut metadata = SaveMetadata::new(
        "save.slot.motion",
        "world.local",
        "sector.main",
        4_242,
        "0.1.0",
        store.content_manifest(),
    );
    drop(store);
    metadata.command_metadata = (0..original.resource::<CommandQueue>().commands.len())
        .map(|index| CommandMetadata::new(format!("command.{index}"), index as u64))
        .collect();
    let load = |world: &mut World| {
        SqlitePersistence::open(paths.clone())
            .expect("reopen")
            .load_m2(world, &mut StableIdRegistry::new())
            .expect("load");
        world.resource::<TestSector>().player
    };

    // A save from before the motion table existed.
    SqlitePersistence::open(paths.clone())
        .expect("open")
        .save_m2(&original, &ids, &metadata)
        .expect("save");
    rusqlite::Connection::open(&paths.save)
        .unwrap()
        .execute_batch("DROP TABLE ship_motion_state")
        .unwrap();
    let mut loaded = World::new();
    let loaded_player = load(&mut loaded);
    assert!(loaded.get::<MainDriveOff>(loaded_player).is_none());

    let thrusters = ThrusterState {
        velocity: Vec3::new(1.5, -2.0, 0.25),
        thrust: Vec3::Y,
        turn: -1.0,
        pitch: 0.5,
        roll: 0.0,
    };
    let drift = EscapePodDrift {
        remaining_ticks: 123,
    };
    original
        .entity_mut(player)
        .insert((thrusters, MainDriveOff, EscapePodEjected, drift));
    let unit = |berth, phase| ContainerUnit {
        berth,
        position: Vec3::new(10.0, -4.0, 2.5),
        phase,
        volume: 5.0,
        mass: 5.0,
        cargo: vec![CargoStack::new(&FOOD_CARGO, 2.0)],
    };
    let pod = SalvagePod {
        sector: 3,
        own: false,
        recall: false,
        mounted: Some(true),
        unit: unit(0, ContainerPhase::Floating),
    };
    original.entity_mut(player).insert(pod.clone());
    let dock = Docks {
        sites: vec![
            DockSite::new(DockKind::Amboss, 3, Vec3::new(1.0, 2.0, 3.0)),
            DockSite {
                phase: DockPhase::Entering,
                berth: 2,
                doors: [0.0, 0.75, 0.5, 0.0, 0.0, 0.0, 0.0, 1.0],
                reach: 0.25,
                speed: 4.0,
                yaw: 0.5,
                ..DockSite::new(DockKind::Salvage, 3, Vec3::new(-4.0, 0.0, 9.0))
            },
        ],
    };
    original.entity_mut(player).insert(dock.clone());
    original.get_mut::<Heading>(player).expect("heading").roll = 2.25;
    recompute_ship_derived(&mut original, player);
    SqlitePersistence::open(paths.clone())
        .expect("open")
        .save_m2(&original, &ids, &metadata)
        .expect("save motion");
    let mut loaded = World::new();
    let loaded_player = load(&mut loaded);
    assert_eq!(loaded.get::<ThrusterState>(loaded_player), Some(&thrusters));
    assert_eq!(loaded.get::<EscapePodDrift>(loaded_player), Some(&drift));
    assert!(loaded.get::<MainDriveOff>(loaded_player).is_some());
    assert!(loaded.get::<EscapePodEjected>(loaded_player).is_some());
    assert_eq!(loaded.get::<SalvagePod>(loaded_player), Some(&pod));
    assert_eq!(loaded.get::<Docks>(loaded_player), Some(&dock));
    assert_eq!(
        loaded.get::<Heading>(loaded_player).expect("heading").roll,
        2.25
    );
}

#[test]
fn complex_m2_roundtrip_preserves_all_required_runtime_state() {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let (original, ids) = complex_world();
    let sector = original
        .resource::<navpoint_simulation::TestSector>()
        .clone();
    let queue_len = original.resource::<CommandQueue>().commands.len();
    assert_eq!(queue_len, 19);
    let mut metadata = SaveMetadata::new(
        "save.slot.complex",
        "world.local",
        "sector.main",
        4_242,
        "0.1.0",
        store.content_manifest(),
    );
    metadata.command_metadata = (0..queue_len)
        .map(|index| CommandMetadata::new(format!("command.{index:02}"), 4_200 + index as u64))
        .collect();
    metadata.command_metadata[0].issuer_id = Some("issuer.local".to_string());
    metadata.command_metadata[0].idempotency_key = Some("cargo-01".to_string());
    metadata.rng_streams = vec![
        RngStreamState {
            rng_stream_id: "rng.stream.b".to_string(),
            algorithm_version: "test-xoroshiro-1".to_string(),
            state_words: vec![2, 3, 4, 5],
            counter: 22,
            draw_count: 23,
            tick: 4_241,
        },
        RngStreamState {
            rng_stream_id: "rng.stream.a".to_string(),
            algorithm_version: "test-xoroshiro-1".to_string(),
            state_words: vec![0, 1, u32::MAX, 7],
            counter: 11,
            draw_count: 12,
            tick: 4_240,
        },
    ];
    let before = capture_m2_snapshot(&original, &ids, &metadata).expect("capture complex state");
    assert_eq!(before.command_count(), queue_len);
    let first_receipt = store
        .save_m2(&original, &ids, &metadata)
        .expect("save complex M2 state");

    let save = rusqlite::Connection::open(&paths.save).expect("inspect save database");
    for (query, expected) in [
        ("SELECT COUNT(*) FROM weapon_runtime", 13),
        (
            "SELECT COUNT(*) FROM weapon_runtime WHERE state_scope = 'stowed'",
            1,
        ),
        (
            "SELECT COUNT(*) FROM weapon_runtime WHERE state_scope = 'current' AND module_instance_id IS NULL",
            4,
        ),
        ("SELECT COUNT(*) FROM production_reservations", 1),
        ("SELECT COUNT(*) FROM pending_outputs", 1),
        ("SELECT COUNT(*) FROM command_queue", 19),
        ("SELECT COUNT(*) FROM energy_allocations", 6),
        ("SELECT COUNT(*) FROM rng_streams", 2),
        ("SELECT COUNT(*) FROM legacy_id_mappings", 30),
    ] {
        let actual = save
            .query_row(query, [], |row| row.get::<_, i64>(0))
            .expect("runtime row count");
        assert_eq!(actual, expected, "unexpected count for {query}");
    }
    let legacy_kinds = save
        .prepare("SELECT DISTINCT legacy_kind FROM legacy_id_mappings ORDER BY legacy_kind")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        legacy_kinds,
        [
            "ship_module_local_id",
            "station_local_id",
            "station_module_local_id"
        ]
    );
    let mut status = save
        .prepare("SELECT table_name FROM persistence_table_status WHERE implementation_status IN ('future_empty', 'unimplemented_empty')")
        .unwrap();
    let future = status
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    for table in future {
        let count = save
            .query_row(&format!("SELECT COUNT(*) FROM \"{table}\""), [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        assert_eq!(count, 0, "future table {table} was written");
    }
    drop(status);
    drop(save);

    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let loaded_meta = store
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load complex M2 state");
    let after = capture_m2_snapshot(&loaded, &loaded_ids, &loaded_meta.metadata)
        .expect("capture loaded complex state");
    assert_eq!(before, after);
    assert_eq!(
        loaded_meta.metadata.rng_streams[0].rng_stream_id,
        "rng.stream.a"
    );

    let loaded_player = loaded_ids.entity("ship.player").unwrap();
    let loaded_station_zero = loaded_ids.entity("station.alpha").unwrap();
    let loaded_station_one = loaded_ids.entity("station.beta").unwrap();
    assert_ne!(loaded_player, sector.player);
    assert_eq!(
        loaded
            .get::<ShipState>(loaded_player)
            .unwrap()
            .hull
            .to_bits(),
        original
            .get::<ShipState>(sector.player)
            .unwrap()
            .hull
            .to_bits()
    );
    let original_inventory = original.get::<ModuleInventory>(sector.player).unwrap();
    let loaded_inventory = loaded.get::<ModuleInventory>(loaded_player).unwrap();
    assert_eq!(
        loaded_inventory.modules.len(),
        original_inventory.modules.len()
    );
    assert_eq!(loaded_inventory.stowed_modules.len(), 1);
    assert_eq!(loaded_inventory.hardpoint(0).unwrap().ammo, 73);
    assert_eq!(
        loaded_inventory.hardpoint(0).unwrap().charge.to_bits(),
        4.25f32.to_bits()
    );
    assert_eq!(
        loaded_inventory.hardpoint(1).unwrap().module_instance_id,
        None
    );
    assert_eq!(loaded_inventory.hardpoint(1).unwrap().ammo, 7);
    assert_eq!(
        loaded_inventory.hardpoint(2).unwrap().module_instance_id,
        None
    );
    let stowed = loaded_inventory.stowed_modules.first().unwrap();
    let stowed_hardpoint = stowed.hardpoint.as_ref().unwrap();
    assert_eq!(stowed_hardpoint.ammo, 61);
    assert_eq!(stowed_hardpoint.charge.to_bits(), 9.5f32.to_bits());
    assert_eq!(
        stowed_hardpoint.cooldown_remaining.to_bits(),
        0.45f32.to_bits()
    );
    assert_eq!(
        loaded_ids.entity_id(stowed_hardpoint.target.unwrap()),
        ids.entity_id(active_npc(&original))
    );
    let loaded_cargo = loaded.get::<CargoHold>(loaded_player).unwrap();
    assert_eq!(
        loaded_cargo.quantity_by_id("ore").to_bits(),
        3.5f32.to_bits()
    );
    assert_eq!(
        loaded_cargo.quantity_by_id("food").to_bits(),
        2.25f32.to_bits()
    );
    assert_eq!(
        loaded
            .get::<EnergyState>(loaded_player)
            .unwrap()
            .consumers
            .len(),
        4
    );

    let loaded_production_zero = station_modules(&loaded, loaded_station_zero).2;
    let loaded_production_one = station_modules(&loaded, loaded_station_one).2;
    let modules_zero = loaded
        .get::<StationModuleInventory>(loaded_station_zero)
        .unwrap();
    let production_zero = modules_zero.module(loaded_production_zero).unwrap();
    assert_eq!(production_zero.production.reserved_inputs.len(), 1);
    assert_eq!(
        production_zero.production.reserved_inputs[0]
            .quantity
            .to_bits(),
        2.0f32.to_bits()
    );
    assert!(production_zero.production.pending_outputs.is_empty());
    let modules_one = loaded
        .get::<StationModuleInventory>(loaded_station_one)
        .unwrap();
    let production_one = modules_one.module(loaded_production_one).unwrap();
    assert_eq!(production_one.production.pending_outputs.len(), 1);
    assert_eq!(
        production_one.production.pending_outputs[0]
            .quantity
            .to_bits(),
        1.0f32.to_bits()
    );
    assert!(production_one.production.reserved_inputs.is_empty());
    let loaded_queue = loaded.resource::<CommandQueue>();
    assert_eq!(loaded_queue.commands.len(), queue_len);
    assert!(matches!(
        loaded_queue.commands[0],
        SimulationCommand::CargoTransferBeforeStation(_)
    ));
    assert!(matches!(
        loaded_queue.commands[16],
        SimulationCommand::CargoTransfer(_)
    ));
    assert!(matches!(
        loaded_queue.commands[17],
        SimulationCommand::SwapWeapon {
            hardpoint_index: 2,
            definition: Some(module),
            ..
        } if module.id == "module.autocannon_turret.ap.s"
    ));
    assert!(matches!(
        loaded_queue.commands[18],
        SimulationCommand::SwapWeapon {
            hardpoint_index: 0,
            definition: None,
            ..
        }
    ));

    let second_receipt = store
        .save_m2(&loaded, &loaded_ids, &loaded_meta.metadata)
        .expect("save loaded state again");
    assert_eq!(first_receipt.checksum, second_receipt.checksum);
}

fn active_npc(world: &World) -> Entity {
    world.resource::<navpoint_simulation::TestSector>().npcs[0]
}
