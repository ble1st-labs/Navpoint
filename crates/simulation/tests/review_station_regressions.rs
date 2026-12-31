use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

static HIGH_RATE_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "review_high_rate",
    inputs: ALLOY_RECIPE_INPUTS,
    outputs: ALLOY_RECIPE_OUTPUTS,
    duration_seconds: 1.0,
    energy_per_second: 1_000.0,
};

static ONE_TICK_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "review_one_tick",
    inputs: ALLOY_RECIPE_INPUTS,
    outputs: ALLOY_RECIPE_OUTPUTS,
    duration_seconds: FIXED_DELTA_SECONDS,
    energy_per_second: 0.0,
};

static REVIEW_MULTI_INPUTS: &[CargoStack] = &[CargoStack::new(&ORE_CARGO, 1.0)];
static REVIEW_MULTI_OUTPUTS: &[CargoStack] = &[
    CargoStack::new(&FOOD_CARGO, 1.0),
    CargoStack::new(&ALLOY_CARGO, 1.0),
];
static ONE_TICK_MULTI_RECIPE: ProductionRecipe = ProductionRecipe {
    id: "review_one_tick_multi",
    inputs: REVIEW_MULTI_INPUTS,
    outputs: REVIEW_MULTI_OUTPUTS,
    duration_seconds: FIXED_DELTA_SECONDS,
    energy_per_second: 0.0,
};

static TEST_GENERATOR: ModuleDefinition = ModuleDefinition {
    id: "review_generator",
    module_type: ModuleType::Generator,
    size: ModuleSize::Small,
    mass: 0.0,
    hull_max: 0.0,
    energy_demand: 0.0,
    energy_production: 10.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 99,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::ACTIVE,
    weapon: None,
};

fn station_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    for &npc in &sector.npcs {
        let at = position(&world, npc);
        world.get_mut::<Position>(npc).unwrap().0 = at;
        world.get_mut::<Velocity>(npc).unwrap().0 = Vec3::ZERO;
        let mut waypoints = *world.get::<NpcShip>(npc).unwrap();
        waypoints.waypoints = [at, at];
        waypoints.target_index = 0;
        *world.get_mut::<NpcShip>(npc).unwrap() = waypoints;
    }
    (world, sector)
}

fn dock(world: &mut World, sector: TestSector, station: Entity) {
    let at = position(world, station);
    world.get_mut::<Position>(sector.player).unwrap().0 = at;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        station
    );
    *world.resource_mut::<ControlInput>() = ControlInput::default();
}

fn station_module(world: &World, station: Entity, kind: ModuleType) -> u64 {
    first_station_module(world, station, kind).unwrap()
}

fn production(world: &World, station: Entity, id: u64) -> &ProductionRuntime {
    &world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .module(id)
        .unwrap()
        .production
}

fn event_count(world: &World, predicate: impl Fn(&CombatEvent) -> bool) -> usize {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| predicate(event))
        .count()
}

#[test]
fn actual_step_production_is_capped_by_module_and_uses_actual_allocation() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, id, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::new(station, id, &HIGH_RATE_RECIPE),
    )
    .unwrap();
    // Raise generation above the 32/s module ceiling so the test distinguishes
    // the module cap from the station's ordinary 20/s generation limit.
    world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .add_module(&TEST_GENERATOR, true)
        .unwrap();
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(0.0);

    step(&mut world);

    let energy = world.get::<EnergyState>(station).unwrap();
    let consumer = energy
        .consumer(ConsumerId::StationModule(station, id))
        .unwrap();
    let cap = PRODUCTION_MODULE.energy_demand * FIXED_DELTA_SECONDS;
    assert!(consumer.requested_energy <= cap + 1e-6);
    assert!(consumer.allocated_energy <= cap + 1e-6);
    assert!(consumer.allocated_energy > 0.0);
    let runtime = production(&world, station, id);
    assert!((runtime.energy_invested - consumer.allocated_energy).abs() < 1e-6);
    assert!(
        (runtime.progress_seconds - consumer.allocated_energy / HIGH_RATE_RECIPE.energy_per_second)
            .abs()
            < 1e-6
    );
    assert!(!runtime.completed);
}

#[test]
fn cargo_load_runs_after_same_tick_production_completion_and_refreshes_mass() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let id = station_module(&world, station, ModuleType::Production);
    let mass_before = world.get::<ShipState>(player).unwrap().total_mass;
    // Deliberately queue cargo first: its effect must still wait for the
    // non-cargo production commands and the station phase.
    queue_cargo_transfer(
        &mut world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ALLOY_CARGO,
            quantity: 1.0,
            direction: CargoTransferDirection::Load,
        },
    );
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: id,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::new(station, id, &ONE_TICK_RECIPE),
    );
    step(&mut world);

    assert!(production(&world, station, id).completed);
    assert_eq!(
        world
            .get::<CargoHold>(player)
            .unwrap()
            .quantity(&ALLOY_CARGO),
        1.0
    );
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        0.0
    );
    assert_eq!(world.get::<ShipState>(player).unwrap().cargo_mass, 3.0);
    assert_eq!(
        world.get::<ShipState>(player).unwrap().total_mass,
        mass_before + 3.0
    );
    let results = &world.resource::<CommandResults>().items;
    assert_eq!(results.len(), 3);
    assert!(matches!(
        results[0].result,
        Ok(CommandSuccess::CargoTransferred(_))
    ));
}

#[test]
fn pending_delivery_then_load_in_same_tick_is_not_duplicated() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, id, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::new(station, id, &ONE_TICK_RECIPE),
    )
    .unwrap();
    // Force the first completion into the explicit pending buffer.
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = 0.0;
        inventory.cargo.mass_capacity = 0.0;
    }
    step(&mut world);
    assert_eq!(production(&world, station, id).pending_outputs.len(), 1);
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        0.0
    );

    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = STATION_CARGO_VOLUME_CAPACITY;
        inventory.cargo.mass_capacity = STATION_CARGO_MASS_CAPACITY;
    }
    queue_cargo_transfer(
        &mut world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ALLOY_CARGO,
            quantity: 1.0,
            direction: CargoTransferDirection::Load,
        },
    );
    step(&mut world);
    assert!(production(&world, station, id).pending_outputs.is_empty());
    assert_eq!(
        world
            .get::<CargoHold>(player)
            .unwrap()
            .quantity(&ALLOY_CARGO),
        1.0
    );
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        0.0
    );
    assert_eq!(
        event_count(&world, |event| matches!(
            event,
            CombatEvent::ProductionOutputDelivered { .. }
        )),
        1
    );
    step(&mut world);
    assert_eq!(
        world
            .get::<CargoHold>(player)
            .unwrap()
            .quantity(&ALLOY_CARGO),
        1.0
    );
}

#[test]
fn reserved_inputs_reduce_refill_capacity_and_failed_refill_is_atomic() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = 12.0;
        inventory.cargo.mass_capacity = 24.0;
        inventory.cargo.add(&ORE_CARGO, 4.0).unwrap();
    }
    world
        .get_mut::<CargoHold>(player)
        .unwrap()
        .add(&ORE_CARGO, 3.0)
        .unwrap();
    let id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, id, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::default_recipe(station, id),
    )
    .unwrap();
    // Stock 2 + reserved 2 exactly fills the 12-volume/24-mass envelope after
    // this transfer; physical stock alone would still have room for one more.
    unload_cargo(&mut world, player, station, &ORE_CARGO, 2.0).unwrap();
    let before_ship = world.get::<CargoHold>(player).unwrap().clone();
    let before_station = world.get::<StationInventory>(station).unwrap().clone();
    assert_eq!(
        unload_cargo(&mut world, player, station, &ORE_CARGO, 1.0),
        Err(CargoError::InsufficientVolume)
    );
    assert_eq!(world.get::<CargoHold>(player).unwrap(), &before_ship);
    assert_eq!(
        world.get::<StationInventory>(station).unwrap(),
        &before_station
    );
}

#[test]
fn pending_output_buffer_is_checked_at_start_and_completion_without_loss() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        // One ore fits, but the two-output vector is larger than the hold.
        inventory.cargo.volume_capacity = 2.2;
        inventory.cargo.mass_capacity = 4.0;
        inventory.cargo.add(&ORE_CARGO, 1.0).unwrap();
    }
    let id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, id, true).unwrap();
    *world.get_mut::<StationBufferCapacity>(station).unwrap() = StationBufferCapacity {
        volume: 1.0,
        mass: 1.0,
    };
    let before_cargo = world
        .get::<StationInventory>(station)
        .unwrap()
        .cargo
        .clone();
    assert!(
        start_production(
            &mut world,
            ProductionStartCommand::new(station, id, &ONE_TICK_MULTI_RECIPE),
        )
        .is_err()
    );
    assert_eq!(
        world.get::<StationInventory>(station).unwrap().cargo,
        before_cargo
    );
    assert!(!production(&world, station, id).running);
    assert!(production(&world, station, id).reserved_inputs.is_empty());

    // Pending space permits the job to start.  Removing both direct and
    // pending destinations before completion must leave it reserved intact.
    *world.get_mut::<StationBufferCapacity>(station).unwrap() = StationBufferCapacity::default();
    start_production(
        &mut world,
        ProductionStartCommand::new(station, id, &ONE_TICK_MULTI_RECIPE),
    )
    .unwrap();
    *world.get_mut::<StationBufferCapacity>(station).unwrap() = StationBufferCapacity {
        volume: 0.0,
        mass: 0.0,
    };
    step(&mut world);
    assert!(production(&world, station, id).running);
    assert!(!production(&world, station, id).completed);
    assert_eq!(production(&world, station, id).reserved_inputs.len(), 1);
    assert!(production(&world, station, id).pending_outputs.is_empty());

    // Once physical space is available, direct deposit is preferred and needs
    // no pending buffer.  The output is delivered exactly once.
    *world.get_mut::<StationBufferCapacity>(station).unwrap() = StationBufferCapacity::default();
    {
        let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
        inventory.cargo.volume_capacity = STATION_CARGO_VOLUME_CAPACITY;
        inventory.cargo.mass_capacity = STATION_CARGO_MASS_CAPACITY;
    }
    step(&mut world);
    assert!(production(&world, station, id).completed);
    assert!(production(&world, station, id).pending_outputs.is_empty());
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        1.0
    );
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&FOOD_CARGO),
        1.0
    );
    step(&mut world);
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ALLOY_CARGO),
        1.0
    );
}

#[test]
fn direct_output_fit_does_not_require_pending_buffer_space() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 1.0)
        .unwrap();
    let id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, id, true).unwrap();
    *world.get_mut::<StationBufferCapacity>(station).unwrap() = StationBufferCapacity {
        volume: 0.0,
        mass: 0.0,
    };
    start_production(
        &mut world,
        ProductionStartCommand::new(station, id, &ONE_TICK_MULTI_RECIPE),
    )
    .unwrap();
    step(&mut world);
    assert!(production(&world, station, id).completed);
    assert!(production(&world, station, id).pending_outputs.is_empty());
    let cargo = &world.get::<StationInventory>(station).unwrap().cargo;
    assert_eq!(cargo.quantity(&FOOD_CARGO), 1.0);
    assert_eq!(cargo.quantity(&ALLOY_CARGO), 1.0);
}

#[test]
fn two_repair_bays_share_need_and_leave_production_a_balanced_brownout_share() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    let first_repair = station_module(&world, station, ModuleType::Repair);
    let second_repair = world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .add_module(&REPAIR_MODULE, true)
        .unwrap();
    set_station_module_active(&mut world, station, first_repair, true).unwrap();
    world.get_mut::<ShipState>(player).unwrap().hull -= 1.0;
    for id in [first_repair, second_repair] {
        request_repair(
            &mut world,
            RepairRequestCommand {
                station,
                ship: player,
                repair_module: Some(id),
                target_module: None,
            },
        )
        .unwrap();
    }
    let production_id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, production_id, true).unwrap();
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::new(station, production_id, &HIGH_RATE_RECIPE),
    )
    .unwrap();
    // Base 30/s + 10/s generator = 0.67 energy this tick.  The first bay needs
    // 0.4, leaving the rest for production instead of a stale second-bay refund.
    world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .add_module(&TEST_GENERATOR, true)
        .unwrap();
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(0.0);

    step(&mut world);

    assert_eq!(
        world.get::<ShipState>(player).unwrap().hull,
        world.get::<ShipState>(player).unwrap().hull_max
    );
    let energy = world.get::<EnergyState>(station).unwrap();
    let production_consumer = energy
        .consumer(ConsumerId::StationModule(station, production_id))
        .unwrap();
    assert!(production_consumer.allocated_energy > 0.0);
    let second_allocation = energy
        .consumer(ConsumerId::StationModule(station, second_repair))
        .map_or(0.0, |consumer| consumer.allocated_energy);
    assert_eq!(second_allocation, 0.0);
    let consumer_total = energy
        .consumers
        .iter()
        .map(|consumer| consumer.allocated_energy)
        .sum::<f32>();
    assert!((energy.last_allocated - consumer_total).abs() < 1e-6);
    assert!(
        (energy.last_stored_before + energy.last_generation
            - energy.last_allocated
            - energy.stored
            - energy.last_curtailed)
            .abs()
            < 1e-5
    );
}

#[test]
fn full_capacitor_repair_refund_is_curtailed_and_balanced() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    let repair = station_module(&world, station, ModuleType::Repair);
    set_station_module_active(&mut world, station, repair, true).unwrap();
    world.get_mut::<ShipState>(player).unwrap().hull -= 1.0;
    request_repair(&mut world, RepairRequestCommand::new(station, player)).unwrap();
    let requests = station_consumer_requests_with_delta(&world, station, FIXED_DELTA_SECONDS);
    let mut energy = EnergyState::new(100.0, 1_020.0, 100.0);
    energy.station_module_limits_enforced = true;
    let report = energy.advance(&requests, FIXED_DELTA_SECONDS);
    assert!(report.curtailed_energy > 0.0);
    world.entity_mut(station).insert(energy);

    // The target becomes full before the station phase, forcing a complete
    // refund while no capacitor space is available.
    let hull_max = world.get::<ShipState>(player).unwrap().hull_max;
    world.get_mut::<ShipState>(player).unwrap().hull = hull_max;
    advance_station_modules(&mut world, station, FIXED_DELTA_SECONDS);

    let energy = world.get::<EnergyState>(station).unwrap();
    let consumer = energy
        .consumer(ConsumerId::StationModule(station, repair))
        .unwrap();
    assert_eq!(consumer.allocated_energy, 0.0);
    assert_eq!(energy.last_allocated, 0.0);
    assert!(energy.last_curtailed > 0.0);
    assert_eq!(energy.stored, energy.capacity);
    assert!(
        (energy.last_stored_before + energy.last_generation
            - energy.last_allocated
            - energy.stored
            - energy.last_curtailed)
            .abs()
            < 1e-5
    );
}

#[test]
fn final_partial_production_allocation_never_snaps_to_full() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, id, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::default_recipe(station, id),
    )
    .unwrap();
    let total = ALLOY_PRODUCTION_RECIPE.total_energy();
    {
        let mut modules = world.get_mut::<StationModuleInventory>(station).unwrap();
        let runtime = &mut modules.module_mut(id).unwrap().production;
        runtime.energy_invested = total - 0.001;
        runtime.progress_seconds =
            runtime.energy_invested / ALLOY_PRODUCTION_RECIPE.energy_per_second;
    }
    let request = {
        let modules = world.get::<StationModuleInventory>(station).unwrap();
        production_energy_request_capped(modules.module(id).unwrap(), station, FIXED_DELTA_SECONDS)
            .unwrap()
    };
    let mut energy = EnergyState::new(100.0, 0.0, 0.0005);
    energy.station_module_limits_enforced = true;
    energy.advance(&[request], FIXED_DELTA_SECONDS);
    let allocated = energy
        .consumer(ConsumerId::StationModule(station, id))
        .unwrap()
        .allocated_energy;
    assert!(allocated < 0.001);
    world.entity_mut(station).insert(energy);
    let before = production(&world, station, id).energy_invested;
    advance_station_modules(&mut world, station, FIXED_DELTA_SECONDS);
    let runtime = production(&world, station, id);
    assert!(!runtime.completed);
    assert!((runtime.energy_invested - (before + allocated)).abs() < 1e-6);
    assert!(runtime.energy_invested < total);
    assert_eq!(runtime.reserved_inputs.len(), 1);
    assert_eq!(
        event_count(&world, |event| matches!(
            event,
            CombatEvent::ProductionCompleted { .. }
        )),
        0
    );
}

#[test]
fn overfull_station_buffer_never_drains_unapplied_module_energy() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);

    // Active repair with real need.
    let repair = station_module(&world, station, ModuleType::Repair);
    set_station_module_active(&mut world, station, repair, true).unwrap();
    world.get_mut::<ShipState>(player).unwrap().hull -= 50.0;
    request_repair(&mut world, RepairRequestCommand::new(station, player)).unwrap();

    // Active energy-based production with reserved inputs.
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let production_id = station_module(&world, station, ModuleType::Production);
    set_station_module_active(&mut world, station, production_id, true).unwrap();
    start_production(
        &mut world,
        ProductionStartCommand::default_recipe(station, production_id),
    )
    .unwrap();

    // Force the bounded pending-output buffer over capacity while repair and
    // production are active: a second producer holds a pending output and the
    // buffer is shrunk below its footprint (alloy 1.0 needs 1.5 volume).
    let second = world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .add_module(&PRODUCTION_MODULE, true)
        .unwrap();
    {
        let mut modules = world.get_mut::<StationModuleInventory>(station).unwrap();
        modules
            .module_mut(second)
            .unwrap()
            .production
            .pending_outputs = vec![CargoStack::new(&ALLOY_CARGO, 1.0)];
    }
    *world.get_mut::<StationBufferCapacity>(station).unwrap() = StationBufferCapacity {
        volume: 1.0,
        mass: 1.0,
    };

    let hull_before = world.get::<ShipState>(player).unwrap().hull;
    let invested_before = production(&world, station, production_id).energy_invested;
    let stored_before = world.get::<EnergyState>(station).unwrap().stored;

    // Automatic step, repeated ticks: the preflight blocks station-module
    // allocation BEFORE it happens, so nothing drains and no work is applied.
    for _ in 0..30 {
        step(&mut world);
        let energy = world.get::<EnergyState>(station).unwrap();
        assert_eq!(
            energy.last_allocated, 0.0,
            "energy allocated over full buffer"
        );
        assert!(
            (energy.last_stored_before + energy.last_generation
                - energy.last_allocated
                - energy.stored
                - energy.last_curtailed)
                .abs()
                < 1e-4,
            "unbalanced station energy ledger"
        );
        for consumer in &energy.consumers {
            if matches!(consumer.id, ConsumerId::StationModule(..)) {
                assert_eq!(
                    consumer.allocated_energy, 0.0,
                    "station-module allocation survived an overfull buffer"
                );
            }
        }
        assert_eq!(world.get::<ShipState>(player).unwrap().hull, hull_before);
        assert_eq!(
            production(&world, station, production_id).energy_invested,
            invested_before
        );
    }
    let stored_after = world.get::<EnergyState>(station).unwrap().stored;
    assert!(
        stored_after >= stored_before,
        "capacitor drained while buffers were overfull: {stored_before} -> {stored_after}"
    );

    // Direct module-phase call with a manually allocated ledger (the path
    // direct callers take): every early exit must refund all unapplied
    // station-module allocations with balanced curtailment.
    let requests = station_consumer_requests_with_delta(&world, station, FIXED_DELTA_SECONDS);
    assert!(
        requests
            .iter()
            .any(|request| matches!(request.id, ConsumerId::StationModule(..))),
        "fixture must build station-module requests"
    );
    let mut energy = world.get::<EnergyState>(station).unwrap().clone();
    energy.advance(&requests, FIXED_DELTA_SECONDS);
    assert!(energy.last_allocated > 0.0);
    world.entity_mut(station).insert(energy);

    advance_station_modules(&mut world, station, FIXED_DELTA_SECONDS);

    let energy = world.get::<EnergyState>(station).unwrap();
    for consumer in &energy.consumers {
        if matches!(consumer.id, ConsumerId::StationModule(..)) {
            assert!(consumer.allocated_energy.abs() < 1e-6);
        }
    }
    // The aggregate retains at most an f32 ulp of subtraction roundoff.
    assert!(energy.last_allocated.abs() < 1e-6);
    assert_eq!(world.get::<ShipState>(player).unwrap().hull, hull_before);
    assert_eq!(
        production(&world, station, production_id).energy_invested,
        invested_before
    );
    assert!(
        (energy.last_stored_before + energy.last_generation
            - energy.last_allocated
            - energy.stored
            - energy.last_curtailed)
            .abs()
            < 1e-4,
        "refund must keep the ledger balanced"
    );
}

#[test]
fn charged_station_capacitor_removal_is_rejected_then_atomic() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];

    // Adding capacity is always safe; the automatic step picks it up through
    // the non-clamping reconfigure (base 100 + capacitor 120 = 220).
    let capacitor = world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .add_module(&CAPACITOR_MODULE, true)
        .unwrap();
    step(&mut world);
    assert_eq!(world.get::<EnergyState>(station).unwrap().capacity, 220.0);
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(220.0);

    // Removal that would strand charged energy is rejected before commit.
    let before_modules = world
        .get::<StationModuleInventory>(station)
        .unwrap()
        .clone();
    let before_energy = world.get::<EnergyState>(station).unwrap().clone();
    assert_eq!(
        remove_station_module(&mut world, station, capacitor),
        Err(StationModuleError::Energy(EnergyError::CapacityExceeded))
    );
    assert_eq!(
        world.get::<StationModuleInventory>(station).unwrap(),
        &before_modules
    );
    assert_eq!(world.get::<EnergyState>(station).unwrap(), &before_energy);

    // Once the charge fits the reduced capacity, removal commits atomically
    // and no stored energy is clamped or deleted.
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(50.0);
    let removed = remove_station_module(&mut world, station, capacitor).unwrap();
    assert_eq!(removed.instance_id, capacitor);
    assert!(
        world
            .get::<StationModuleInventory>(station)
            .unwrap()
            .module(capacitor)
            .is_none()
    );
    let energy = world.get::<EnergyState>(station).unwrap();
    assert_eq!(energy.capacity, 100.0);
    assert_eq!(energy.stored, 50.0);

    // Defense in depth: even a direct ECS removal (documented caller
    // responsibility) must not make the automatic step delete stored energy.
    let capacitor_two = world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .add_module(&CAPACITOR_MODULE, true)
        .unwrap();
    step(&mut world);
    world
        .get_mut::<EnergyState>(station)
        .unwrap()
        .set_stored(220.0);
    world
        .get_mut::<StationModuleInventory>(station)
        .unwrap()
        .remove_module(capacitor_two)
        .unwrap();
    step(&mut world);
    assert_eq!(world.get::<EnergyState>(station).unwrap().stored, 220.0);

    // The explicit capacity-mutation API rejects the same loss before commit.
    assert_eq!(
        try_reconfigure_station_energy(&mut world, station, 100.0, 20.0),
        Err(EnergyError::CapacityExceeded)
    );
    assert_eq!(world.get::<EnergyState>(station).unwrap().stored, 220.0);
    assert_eq!(world.get::<EnergyState>(station).unwrap().capacity, 220.0);
}

#[test]
fn before_station_unload_feeds_same_tick_production_start() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    // The ship carries the ore; the station stock is empty.
    world
        .get_mut::<CargoHold>(player)
        .unwrap()
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let production_id = station_module(&world, station, ModuleType::Production);

    // Explicit before-station phase: the unload runs with the pre-station
    // batch in original FIFO order, before the production start command.
    queue_cargo_transfer_before_station(
        &mut world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ORE_CARGO,
            quantity: 2.0,
            direction: CargoTransferDirection::Unload,
        },
    );
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: production_id,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::default_recipe(station, production_id),
    );
    step(&mut world);

    assert!(production(&world, station, production_id).running);
    assert_eq!(
        production(&world, station, production_id)
            .reserved_inputs
            .len(),
        1
    );
    assert_eq!(
        world.get::<CargoHold>(player).unwrap().quantity(&ORE_CARGO),
        0.0
    );
    // The unloaded ore is reserved by the production job, not left in stock.
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        0.0
    );
    // Original result sequence metadata is preserved across the phases.
    let results = &world.resource::<CommandResults>().items;
    assert_eq!(results.len(), 3);
    assert!(matches!(
        results[0].command,
        SimulationCommand::CargoTransferBeforeStation(_)
    ));
    assert!(matches!(
        results[0].result,
        Ok(CommandSuccess::CargoTransferred(_))
    ));
    assert!(matches!(
        results[2].result,
        Ok(CommandSuccess::ProductionStarted(_))
    ));
}

#[test]
fn default_cargo_transfer_remains_post_station_and_does_not_feed_same_tick_start() {
    let (mut world, sector) = station_sector();
    let station = sector.stations[0];
    let player = sector.player;
    dock(&mut world, sector, station);
    world
        .get_mut::<CargoHold>(player)
        .unwrap()
        .add(&ORE_CARGO, 2.0)
        .unwrap();
    let production_id = station_module(&world, station, ModuleType::Production);

    // Documented default: `CargoTransfer` is the post-station phase, so the
    // production start in the pre-station batch cannot see this unload yet.
    // The phase split is explicit; no automatic reordering takes place.
    queue_cargo_transfer(
        &mut world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ORE_CARGO,
            quantity: 2.0,
            direction: CargoTransferDirection::Unload,
        },
    );
    queue_command(
        &mut world,
        SimulationCommand::SetStationModuleActive {
            station,
            instance_id: production_id,
            active: true,
        },
    );
    queue_production_start(
        &mut world,
        ProductionStartCommand::default_recipe(station, production_id),
    );
    step(&mut world);

    let results = &world.resource::<CommandResults>().items;
    assert_eq!(results.len(), 3);
    // The result stream keeps the original queue order...
    assert!(matches!(
        results[0].command,
        SimulationCommand::CargoTransfer(_)
    ));
    assert!(matches!(
        results[0].result,
        Ok(CommandSuccess::CargoTransferred(_))
    ));
    // ...but the start ran in the earlier phase and failed atomically.
    assert_eq!(
        results[2].result,
        Err(CommandError::StationModule(StationModuleError::Cargo(
            CargoError::InsufficientStock
        )))
    );
    assert!(!production(&world, station, production_id).running);
    // The unload still landed in the post-station phase.
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        2.0
    );
    assert_eq!(
        world.get::<CargoHold>(player).unwrap().quantity(&ORE_CARGO),
        0.0
    );
}
