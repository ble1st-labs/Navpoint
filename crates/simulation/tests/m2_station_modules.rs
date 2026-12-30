use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

static BROWNOUT_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "brownout_test",
    inputs: ALLOY_RECIPE_INPUTS,
    outputs: ALLOY_RECIPE_OUTPUTS,
    duration_seconds: 1.0,
    energy_per_second: 1_000.0,
};

static MULTI_OUTPUT_INPUTS: &[CargoStack] = &[CargoStack::new(&ORE_CARGO, 1.0)];
static MULTI_OUTPUT_OUTPUTS: &[CargoStack] = &[
    CargoStack::new(&FOOD_CARGO, 1.0),
    CargoStack::new(&ALLOY_CARGO, 1.0),
];
static MULTI_OUTPUT_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "multi_output_test",
    inputs: MULTI_OUTPUT_INPUTS,
    outputs: MULTI_OUTPUT_OUTPUTS,
    duration_seconds: FIXED_DELTA_SECONDS,
    energy_per_second: 0.0,
};

static PENDING_OUTPUT_INPUTS: &[CargoStack] = &[CargoStack::new(&ORE_CARGO, 1.0)];
static PENDING_OUTPUT_OUTPUTS: &[CargoStack] = &[CargoStack::new(&ALLOY_CARGO, 2.0)];
/// Output footprint (3.0 volume / 6.0 mass) deliberately exceeds the reserved
/// input footprint (2.0 / 4.0), so a valid hold can fit the reservation while
/// the completed output fits only the bounded pending buffer.
static PENDING_OUTPUT_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "pending_output_test",
    inputs: PENDING_OUTPUT_INPUTS,
    outputs: PENDING_OUTPUT_OUTPUTS,
    duration_seconds: 2.0,
    energy_per_second: 16.0,
};

fn stationary_target(world: &mut World, target: Entity, position: Vec3) {
    world.get_mut::<Position>(target).unwrap().0 = position;
    world.get_mut::<Velocity>(target).unwrap().0 = Vec3::ZERO;
    let mut npc = *world.get::<NpcShip>(target).unwrap();
    npc.waypoints = [position, position];
    npc.target_index = 0;
    *world.get_mut::<NpcShip>(target).unwrap() = npc;
}

fn station_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    for &npc in &sector.npcs {
        let p = position(&world, npc);
        stationary_target(&mut world, npc, p);
    }
    world.get_mut::<Velocity>(sector.player).unwrap().0 = Vec3::ZERO;
    (world, sector)
}

fn module_id(world: &World, station: Entity, module_type: ModuleType) -> u64 {
    first_station_module(world, station, module_type).unwrap()
}

fn dock(world: &mut World, sector: TestSector, station: Entity) {
    let p = position(world, station);
    world.get_mut::<Position>(sector.player).unwrap().0 = p;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        station
    );
    *world.resource_mut::<ControlInput>() = ControlInput::default();
}

fn combat_event_count(world: &World, predicate: impl Fn(&CombatEvent) -> bool) -> usize {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| predicate(event))
        .count()
}

#[test]
fn spawned_stations_are_finite_coherent_and_completely_inert() {
    let (mut world, sector) = station_sector();
    for &station in &sector.stations {
        let inventory = world.get::<StationInventory>(station).unwrap();
        assert!(inventory.cargo.volume_capacity.is_finite());
        assert!(inventory.cargo.mass_capacity.is_finite());
        assert_eq!(inventory.cargo.used_volume(), 0.0);
        assert_eq!(inventory.cargo.used_mass(), 0.0);
        let modules = world.get::<StationModuleInventory>(station).unwrap();
        assert_eq!(modules.modules.len(), 3);
        assert!(modules.modules.iter().all(|module| !module.active));
        let defense = world.get::<StationDefense>(station).unwrap();
        assert!(!defense.enabled);
        assert!(!defense.triggered);
        assert!(!defense.auto_acquire);
        assert_eq!(defense.target, None);
        assert_eq!(defense.charge, 0.0);
        assert!(world.get::<StationHull>(station).is_some());
        assert!(world.get::<Heading>(station).is_some());
    }
    let before = world.resource::<CombatEvents>().items.len();
    step(&mut world);
    assert_eq!(world.resource::<CombatEvents>().items.len(), before);
    for &station in &sector.stations {
        assert_eq!(world.get::<StationDefense>(station).unwrap().target, None);
        assert_eq!(world.get::<StationDefense>(station).unwrap().charge, 0.0);
    }
}

#[test]
fn station_defense_reuses_charge_arc_rotation_and_damage_solver() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let target = sector.npcs[0];
    let station_position = position(&world, station);
    let muzzle = muzzle_world_position(
        station_position,
        *world.get::<Heading>(station).unwrap(),
        &STATION_DEFENSE_HARDPOINT,
    );
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    world.get_mut::<ShipState>(target).unwrap().hull = 100.0;
    {
        let mut shield = world.get_mut::<ShieldState>(target).unwrap();
        shield.current = 0.0;
        shield.delay_remaining = shield.regen_delay_seconds;
    }
    queue_station_defense(&mut world, station, true, true, Some(target));
    {
        let mut defense = world.get_mut::<StationDefense>(station).unwrap();
        defense.charge = TURRET_PULSE_WEAPON.charge_energy;
        defense.aim_direction = Vec3::NEG_Z;
    }

    step(&mut world);

    // Energy damage does 80 % against a bare hull.
    assert_eq!(
        world.get::<ShipState>(target).unwrap().hull,
        100.0 - 18.0 * DamageType::Energy.hull_factor()
    );
    let defense = world.get::<StationDefense>(station).unwrap();
    // No magazine: an energy weapon.
    assert_eq!(defense.ammo, 0);
    assert_eq!(defense.charge, 0.0);
    assert_eq!(
        defense.cooldown_remaining,
        TURRET_PULSE_WEAPON.cooldown_seconds
    );
    assert_eq!(
        combat_event_count(
            &world,
            |event| matches!(event, CombatEvent::WeaponFired { shot, .. } if shot.source == WeaponSource::Station)
        ),
        1
    );
}

#[test]
fn station_defense_does_not_auto_acquire_even_with_a_nearby_target() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let target = sector.npcs[0];
    let p = position(&world, station);
    stationary_target(&mut world, target, p + Vec3::NEG_Z * 20.0);
    step(&mut world);
    let defense = world.get::<StationDefense>(station).unwrap();
    assert_eq!(defense.target, None);
    assert!(!defense.enabled);
    assert!(!defense.triggered);
    assert_eq!(defense.ammo, TURRET_PULSE_WEAPON.ammo_capacity);
    assert_eq!(
        combat_event_count(&world, |event| matches!(
            event,
            CombatEvent::WeaponFired { .. }
        )),
        0
    );
}

#[test]
fn docked_repair_restores_ship_and_module_hull_with_capped_energy_use() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector.clone(), station);
    let repair = module_id(&world, station, ModuleType::Repair);
    {
        let mut state = world.get_mut::<ShipState>(player).unwrap();
        state.hull = state.hull_max - 0.5;
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        let engine = inventory.modules[0].instance_id;
        inventory.module_mut(engine).unwrap().hull -= 0.5;
    }
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(0.0);
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: repair,
            active: true,
        },
    );
    queue_repair_request(&mut world, RepairRequestCommand::new(station, player));
    step(&mut world);

    let state = world.get::<ShipState>(player).unwrap();
    assert_eq!(state.hull, state.hull_max);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert!(inventory.modules[0].hull > inventory.modules[0].hull_max() - 0.5);
    assert!(inventory.modules[0].hull <= inventory.modules[0].hull_max());
    // Generation is 20/s and the total need is only 1 hull, so the request
    // is capped to 0.4 energy rather than spending a full 24/second tick.
    let energy = world.get::<EnergyState>(station).unwrap();
    assert!(energy.last_allocated <= 0.4 + 1e-6);
    assert!(energy.stored >= 0.0);

    // Finish the small remaining module repair, then verify full hulls make
    // no request and cannot waste energy on subsequent ticks.
    for _ in 0..4 {
        step(&mut world);
    }
    assert_eq!(
        world.get::<ShipState>(player).unwrap().hull,
        world.get::<ShipState>(player).unwrap().hull_max
    );
    assert!(
        world.get::<ModuleInventory>(player).unwrap().modules[0].hull
            == world.get::<ModuleInventory>(player).unwrap().modules[0].hull_max()
    );
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(0.0);
    step(&mut world);
    let energy = world.get::<EnergyState>(station).unwrap();
    assert_eq!(energy.last_requested, 0.0);
    assert_eq!(energy.last_allocated, 0.0);
    assert!((energy.stored - STATION_ENERGY_PRODUCTION * FIXED_DELTA_SECONDS).abs() < 1e-5);
}

#[test]
fn repair_requires_the_correct_docked_station_and_can_target_one_module() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    let repair = module_id(&world, station, ModuleType::Repair);
    assert_eq!(
        request_repair(&mut world, RepairRequestCommand::new(station, player)),
        Err(StationModuleError::NotDocked)
    );
    dock(&mut world, sector.clone(), station);
    assert_eq!(
        request_repair(
            &mut world,
            RepairRequestCommand::new(sector.stations[1], player)
        ),
        Err(StationModuleError::WrongStation)
    );
    let engine = world.get::<ModuleInventory>(player).unwrap().modules[0].instance_id;
    world
        .get_mut::<ModuleInventory>(player)
        .unwrap()
        .module_mut(engine)
        .unwrap()
        .hull -= 5.0;
    let ship_before = world.get::<ShipState>(player).unwrap().hull;
    request_repair(
        &mut world,
        RepairRequestCommand::for_module(station, player, engine),
    )
    .unwrap();
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: repair,
            active: true,
        },
    );
    step(&mut world);
    assert_eq!(world.get::<ShipState>(player).unwrap().hull, ship_before);
    assert!(
        world
            .get::<ModuleInventory>(player)
            .unwrap()
            .module(engine)
            .unwrap()
            .hull
            > world
                .get::<ModuleInventory>(player)
                .unwrap()
                .module(engine)
                .unwrap()
                .hull_max()
                - 5.0
    );
}

#[test]
fn production_reserves_inputs_atomically_and_completes_exactly_once() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 4.0)
        .unwrap();
    let production = module_id(&world, station, ModuleType::Production);
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(0.0);
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: production,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::default_recipe(station, production),
    );

    for tick in 1..=120 {
        step(&mut world);
        let module = world
            .get::<StationModuleInventory>(station)
            .unwrap()
            .module(production)
            .unwrap();
        if tick < 120 {
            assert!(!module.production.completed, "completed early at {tick}");
        }
    }
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!(module.production.completed);
    assert!(!module.production.running);
    assert!(module.production.pending_outputs.is_empty());
    assert!(module.production.reserved_inputs.is_empty());
    assert_eq!(module.production.progress_seconds, 2.0);
    let inventory = world.get::<StationInventory>(station).unwrap();
    assert_eq!(inventory.cargo.quantity(&ORE_CARGO), 2.0);
    assert_eq!(inventory.cargo.quantity(&ALLOY_CARGO), 1.0);
    assert_eq!(
        combat_event_count(&world, |event| matches!(
            event,
            CombatEvent::ProductionCompleted { .. }
        )),
        1
    );

    for _ in 0..10 {
        step(&mut world);
    }
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        1.0
    );
    assert_eq!(
        combat_event_count(&world, |event| matches!(
            event,
            CombatEvent::ProductionCompleted { .. }
        )),
        1
    );
}

#[test]
fn production_input_failure_is_atomic() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 1.0)
        .unwrap();
    let production = module_id(&world, station, ModuleType::Production);
    let before_cargo = world
        .get::<StationInventory>(station)
        .unwrap()
        .cargo
        .clone();
    let before_modules = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .clone();
    assert_eq!(
        start_production(
            &mut world,
            ProductionStartCommand::default_recipe(station, production),
        ),
        Err(StationModuleError::Cargo(CargoError::InsufficientStock))
    );
    assert_eq!(
        world.get::<StationInventory>(station).unwrap().cargo,
        before_cargo
    );
    assert_eq!(
        world.get::<StationModuleInventory>(station).unwrap(),
        &before_modules
    );
}

#[test]
fn production_progress_uses_allocated_energy_and_pending_output_is_not_lost() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    // The hold fits the reserved input (2.0 volume / 4.0 mass) but not the
    // completed output (3.0 / 6.0).  The station state stays valid throughout
    // production, so energy allocation and progress continue; only the final
    // deposit is impossible and must fall back to the pending buffer.  (An
    // overfull physical+reserved state is rejected by the energy preflight
    // before allocation and therefore cannot be used to force this path.)
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = 2.5;
        inventory.cargo.mass_capacity = 5.0;
        inventory.cargo.add(&ORE_CARGO, 1.0).unwrap();
    }
    let production = module_id(&world, station, ModuleType::Production);
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: production,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::new(station, production, &PENDING_OUTPUT_RECIPE),
    );
    step(&mut world);
    // Full 16/s recipe demand is covered by 20/s station generation.
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!((module.production.progress_seconds - FIXED_DELTA_SECONDS).abs() < 1e-6);

    for _ in 1..120 {
        step(&mut world);
    }
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!(module.production.completed);
    assert_eq!(module.production.pending_outputs.len(), 1);
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        0.0
    );
    let pending_events = combat_event_count(&world, |event| {
        matches!(event, CombatEvent::ProductionOutputPending { .. })
    });
    assert_eq!(pending_events, 1);

    // Free capacity and verify one delivery, never a duplicate on later ticks.
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = STATION_CARGO_VOLUME_CAPACITY;
        inventory.cargo.mass_capacity = STATION_CARGO_MASS_CAPACITY;
    }
    step(&mut world);
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        2.0
    );
    assert!(
        world
            .get::<StationModuleInventory>(station)
            .unwrap()
            .module(production)
            .unwrap()
            .production
            .pending_outputs
            .is_empty()
    );
    for _ in 0..5 {
        step(&mut world);
    }
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        2.0
    );
    assert_eq!(
        combat_event_count(&world, |event| matches!(
            event,
            CombatEvent::ProductionCompleted { .. }
        )),
        1
    );
    assert_eq!(
        combat_event_count(&world, |event| matches!(
            event,
            CombatEvent::ProductionOutputDelivered { .. }
        )),
        1
    );
}

#[test]
fn trade_offers_expose_unreserved_stock_without_economics() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 5.0)
        .unwrap();
    let offers = station_trade_offers(&world, station).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].class.id, ORE_CARGO.id);
    assert_eq!(offers[0].quantity, 5.0);
    let production = module_id(&world, station, ModuleType::Production);
    start_production(
        &mut world,
        ProductionStartCommand::default_recipe(station, production),
    )
    .unwrap();
    let offers = station_trade_offers(&world, station).unwrap();
    assert_eq!(offers[0].quantity, 3.0);
    // Reserved inputs and pending outputs are not silently duplicated into
    // the public available-stock view.
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        3.0
    );
}

#[test]
fn station_weapon_priority_precedes_repair_and_production() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    let target = sector.npcs[0];
    let station_position = position(&world, station);
    let muzzle = muzzle_world_position(
        station_position,
        *world.get::<Heading>(station).unwrap(),
        &STATION_DEFENSE_HARDPOINT,
    );
    stationary_target(&mut world, target, muzzle + Vec3::NEG_Z * 50.0);
    let defense_module = module_id(&world, station, ModuleType::Defense);
    let repair = module_id(&world, station, ModuleType::Repair);
    // Activate defense and request charge, and activate a repair module with
    // a docked damaged ship.  Only a small capacitor is available.
    dock(&mut world, sector.clone(), station);
    world.get_mut::<ShipState>(sector.player).unwrap().hull -= 10.0;
    queue_station_defense(&mut world, station, true, true, Some(target));
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: repair,
            active: true,
        },
    );
    queue_repair_request(&mut world, RepairRequestCommand::new(station, player));
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(0.0);
    step(&mut world);
    let energy = world.get::<EnergyState>(station).unwrap();
    let defense_consumer = energy
        .consumer(ConsumerId::StationDefense(station))
        .unwrap();
    let repair_consumer = energy
        .consumer(ConsumerId::StationModule(station, repair))
        .unwrap();
    assert_eq!(defense_consumer.priority, EnergyPriority::WeaponsDefense);
    assert_eq!(repair_consumer.priority, EnergyPriority::RepairProduction);
    assert!(defense_consumer.allocated_energy > 0.0);
    assert_eq!(
        defense_consumer.allocated_energy,
        defense_consumer.requested_energy
    );
    // Station generation left after the higher-priority defense request may
    // supply repair, but repair cannot receive more than that remainder or
    // jump ahead of defense in the allocation order.
    assert!(repair_consumer.allocated_energy < repair_consumer.requested_energy);
    assert!(
        energy
            .consumers
            .iter()
            .position(|consumer| consumer.id == ConsumerId::StationDefense(station))
            < energy
                .consumers
                .iter()
                .position(|consumer| consumer.id == ConsumerId::StationModule(station, repair))
    );
    assert_eq!(
        defense_module,
        world
            .get::<StationDefense>(station)
            .unwrap()
            .module_instance_id
            .unwrap()
    );
}

#[test]
fn station_execution_uses_definition_order_not_insertion_order() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    let repair = module_id(&world, station, ModuleType::Repair);
    let production = module_id(&world, station, ModuleType::Production);
    {
        let mut modules = world
            .get::<StationModuleInventory>(station)
            .unwrap()
            .clone();
        let repair_index = modules
            .modules
            .iter()
            .position(|module| module.instance_id == repair)
            .unwrap();
        let production_index = modules
            .modules
            .iter()
            .position(|module| module.instance_id == production)
            .unwrap();
        modules.modules.swap(repair_index, production_index);
        world.entity_mut(station).insert(modules);
    }
    dock(&mut world, sector.clone(), station);
    world.get_mut::<ShipState>(player).unwrap().hull -= 10.0;
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 1.0)
        .unwrap();
    // Queue production first to make insertion/command order differ from the
    // definitions' repair=30, production=31 order.
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: production,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::new(station, production, &MULTI_OUTPUT_RECIPE),
    );
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: repair,
            active: true,
        },
    );
    queue_repair_request(&mut world, RepairRequestCommand::new(station, player));
    step(&mut world);
    let events = &world.resource::<CombatEvents>().items;
    let repair_position = events
        .iter()
        .position(|event| matches!(event, CombatEvent::RepairApplied { .. }))
        .unwrap();
    let production_position = events
        .iter()
        .position(|event| matches!(event, CombatEvent::ProductionCompleted { .. }))
        .unwrap();
    assert!(repair_position < production_position);
}

#[test]
fn production_enable_command_pauses_and_resumes_without_losing_reservation() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let production = module_id(&world, station, ModuleType::Production);
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: production,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::default_recipe(station, production),
    );
    queue_command(
        &mut world,
        SimulationCommand::SetProductionEnabled {
            station,
            instance_id: production,
            enabled: false,
        },
    );
    step(&mut world);
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!(module.production.running);
    assert!(!module.production.enabled);
    assert_eq!(module.production.progress_seconds, 0.0);
    assert_eq!(module.production.reserved_inputs.len(), 1);
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        0.0
    );
    queue_command(
        &mut world,
        SimulationCommand::SetProductionEnabled {
            station,
            instance_id: production,
            enabled: true,
        },
    );
    step(&mut world);
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!(module.production.enabled);
    assert!((module.production.progress_seconds - FIXED_DELTA_SECONDS).abs() < 1e-6);
    assert_eq!(module.production.reserved_inputs.len(), 1);
}

#[test]
fn production_without_allocation_does_not_progress_and_partial_allocation_slows_it() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let production = module_id(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, production, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::new(station, production, &BROWNOUT_RECIPE),
    )
    .unwrap();
    let request = {
        let modules = world.get::<StationModuleInventory>(station).unwrap();
        production_energy_request(
            modules.module(production).unwrap(),
            station,
            FIXED_DELTA_SECONDS,
        )
        .unwrap()
    };

    // Directly drive the public station phase with an empty, zero-generation
    // ledger: no allocated energy means no progress at all.
    let mut empty = EnergyState::new(100.0, 0.0, 0.0);
    empty.advance(&[request], FIXED_DELTA_SECONDS);
    world.entity_mut(station).insert(empty);
    advance_station_modules(&mut world, station, FIXED_DELTA_SECONDS);
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert_eq!(module.production.progress_seconds, 0.0);
    assert_eq!(module.production.energy_invested, 0.0);

    // Five units are available against a 16.666... unit request.  Progress is
    // exactly the allocated-energy fraction, not a free full tick.
    let mut partial = EnergyState::new(100.0, 0.0, 5.0);
    partial.advance(&[request], FIXED_DELTA_SECONDS);
    let allocated = partial
        .consumer(ConsumerId::StationModule(station, production))
        .unwrap()
        .allocated_energy;
    assert!((allocated - 5.0).abs() < 1e-6);
    world.entity_mut(station).insert(partial);
    advance_station_modules(&mut world, station, FIXED_DELTA_SECONDS);
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!((module.production.energy_invested - 5.0).abs() < 1e-6);
    assert!((module.production.progress_seconds - 0.005).abs() < 1e-6);
    assert!(module.production.progress_seconds < FIXED_DELTA_SECONDS);
}

#[test]
fn station_defense_rotation_is_finite_before_it_can_fire() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let target = sector.npcs[0];
    let station_position = position(&world, station);
    let muzzle = muzzle_world_position(
        station_position,
        *world.get::<Heading>(station).unwrap(),
        &STATION_DEFENSE_HARDPOINT,
    );
    stationary_target(&mut world, target, muzzle + Vec3::X * 50.0);
    world.get_mut::<ShipState>(target).unwrap().hull = 100.0;
    queue_station_defense(&mut world, station, true, true, Some(target));
    world.get_mut::<StationDefense>(station).unwrap().charge = TURRET_PULSE_WEAPON.charge_energy;
    step(&mut world);
    let defense = world.get::<StationDefense>(station).unwrap();
    assert_eq!(defense.ammo, TURRET_PULSE_WEAPON.ammo_capacity);
    assert!(
        (angle_between(Vec3::NEG_Z, defense.aim_direction)
            - STATION_DEFENSE_HARDPOINT.rotation_speed * FIXED_DELTA_SECONDS)
            .abs()
            < 1e-5
    );
    assert_eq!(
        combat_event_count(&world, |event| matches!(
            event,
            CombatEvent::WeaponFired { .. }
        )),
        0
    );
    // Once the simulated aim is aligned, the same retained charge fires once.
    world
        .get_mut::<StationDefense>(station)
        .unwrap()
        .aim_direction = Vec3::X;
    {
        let mut shield = world.get_mut::<ShieldState>(target).unwrap();
        shield.current = 0.0;
        shield.delay_remaining = shield.regen_delay_seconds;
    }
    step(&mut world);
    assert_eq!(
        world
            .get::<StationDefense>(station)
            .unwrap()
            .cooldown_remaining,
        TURRET_PULSE_WEAPON.cooldown_seconds
    );
    assert_eq!(
        world.get::<ShipState>(target).unwrap().hull,
        100.0 - 18.0 * DamageType::Energy.hull_factor()
    );
}

#[test]
fn multi_output_pending_policy_is_all_or_nothing_and_conserves_every_stack() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 1.0)
        .unwrap();
    let production = module_id(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, production, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::new(station, production, &MULTI_OUTPUT_RECIPE),
    )
    .unwrap();
    // Food fits alone, alloy does not.  The candidate deposit must be rolled
    // back as a whole rather than leaving food in stock and alloy pending.
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = 1.0;
        inventory.cargo.mass_capacity = 100.0;
    }
    step(&mut world);
    let module = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(production)
        .unwrap();
    assert!(module.production.completed);
    assert_eq!(module.production.pending_outputs.len(), 2);
    let inventory = world.get::<StationInventory>(station).unwrap();
    assert_eq!(inventory.cargo.quantity(&FOOD_CARGO), 0.0);
    assert_eq!(inventory.cargo.quantity(&ALLOY_CARGO), 0.0);

    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = STATION_CARGO_VOLUME_CAPACITY;
        inventory.cargo.mass_capacity = STATION_CARGO_MASS_CAPACITY;
    }
    step(&mut world);
    let inventory = world.get::<StationInventory>(station).unwrap();
    assert_eq!(inventory.cargo.quantity(&FOOD_CARGO), 1.0);
    assert_eq!(inventory.cargo.quantity(&ALLOY_CARGO), 1.0);
    assert!(
        world
            .get::<StationModuleInventory>(station)
            .unwrap()
            .module(production)
            .unwrap()
            .production
            .pending_outputs
            .is_empty()
    );
    for _ in 0..3 {
        step(&mut world);
    }
    let inventory = world.get::<StationInventory>(station).unwrap();
    assert_eq!(inventory.cargo.quantity(&FOOD_CARGO), 1.0);
    assert_eq!(inventory.cargo.quantity(&ALLOY_CARGO), 1.0);
}
