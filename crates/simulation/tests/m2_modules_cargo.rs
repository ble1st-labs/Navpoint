use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

static TEST_UTILITY_MODULE: ModuleDefinition = ModuleDefinition {
    id: "test_utility",
    module_type: ModuleType::Utility,
    size: ModuleSize::Small,
    mass: 25.0,
    hull_max: 10.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::Other,
    definition_order: 40,
    compatible_hardpoint_types: NO_MOUNTS,
    activation_rules: ActivationRules::PASSIVE,
    weapon: None,
};

static LARGE_FIXED_WEAPON_MODULE: ModuleDefinition = ModuleDefinition {
    id: "large_fixed_test_weapon",
    module_type: ModuleType::Weapon,
    size: ModuleSize::Large,
    mass: 55.0,
    hull_max: 25.0,
    energy_demand: 0.0,
    energy_production: 0.0,
    capacitor_capacity: 0.0,
    cargo_volume_capacity: 0.0,
    cargo_mass_capacity: 0.0,
    priority: EnergyPriority::WeaponsDefense,
    definition_order: 41,
    compatible_hardpoint_types: FIXED_WEAPON_MOUNTS,
    activation_rules: ActivationRules::DISABLED,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

static BULKY_CARGO: CargoClassDefinition = CargoClassDefinition {
    id: "bulky_test_cargo",
    name: "Bulky test cargo",
    unit_volume: 10.0,
    unit_mass: 1.0,
    mass_factor: 1.0,
};

fn test_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    (world, sector)
}

fn dock(world: &mut World, sector: TestSector) {
    let station = sector.stations[0];
    let station_position = position(world, station);
    world.get_mut::<Position>(sector.player).unwrap().0 = station_position;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
    assert_eq!(
        world.get::<DockedTo>(sector.player).unwrap().station,
        station
    );
    *world.resource_mut::<ControlInput>() = ControlInput::default();
}

fn ship_mass(world: &World, ship: Entity) -> f32 {
    world.get::<ShipState>(ship).unwrap().total_mass
}

fn module_id(world: &World, ship: Entity, definition_id: &str) -> u64 {
    world
        .get::<ModuleInventory>(ship)
        .unwrap()
        .modules
        .iter()
        .find(|module| module.definition.id == definition_id)
        .unwrap()
        .instance_id
}

#[test]
fn mount_and_unmount_are_docked_only_and_refresh_mass_immediately() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let initial_mass = ship_mass(&world, player);
    let initial_len = world.get::<ModuleInventory>(player).unwrap().modules.len();
    assert_eq!(initial_mass, 1_420.0);

    assert_eq!(
        mount_internal_module(&mut world, player, &TEST_UTILITY_MODULE, 4),
        Err(ModuleError::NotDocked)
    );
    assert_eq!(ship_mass(&world, player), initial_mass);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().modules.len(),
        initial_len
    );

    dock(&mut world, sector.clone());
    let id = mount_internal_module(&mut world, player, &TEST_UTILITY_MODULE, 4).unwrap();
    let state = world.get::<ShipState>(player).unwrap();
    assert_eq!(state.module_mass, 445.0);
    assert_eq!(state.total_mass, 1_445.0);
    assert_eq!(state.mass_factor, 1_420.0 / 1_445.0);
    assert_eq!(state.hull_max, 740.0);
    // Mounting does not silently repair existing hull damage.
    assert_eq!(state.hull, 730.0);
    assert_eq!(
        mount_internal_module(&mut world, player, &TEST_UTILITY_MODULE, 4),
        Err(ModuleError::Occupied)
    );
    assert_eq!(ship_mass(&world, player), 1_445.0);

    let removed = unmount_module(&mut world, player, id).unwrap();
    assert_eq!(removed.instance_id, id);
    assert_eq!(ship_mass(&world, player), initial_mass);
    assert_eq!(world.get::<ShipState>(player).unwrap().mass_factor, 1.0);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().modules.len(),
        initial_len
    );

    world.entity_mut(player).remove::<DockedTo>();
    assert_eq!(
        mount_internal_module(&mut world, player, &TEST_UTILITY_MODULE, 4),
        Err(ModuleError::NotDocked)
    );
    let standard_id = module_id(&world, player, "standard_generator");
    assert_eq!(
        unmount_module(&mut world, player, standard_id),
        Err(ModuleError::NotDocked)
    );
    assert!(
        world
            .get::<ModuleInventory>(player)
            .unwrap()
            .module(standard_id)
            .is_some()
    );
}

#[test]
fn hardpoint_type_size_weapon_compatibility_and_occupancy_are_checked() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone());

    assert_eq!(
        mount_module_at(&mut world, player, &GENERATOR_MODULE, 1),
        Err(ModuleError::IncompatibleType)
    );
    assert_eq!(
        mount_module_at(&mut world, player, &LARGE_FIXED_WEAPON_MODULE, 1),
        Err(ModuleError::IncompatibleSize)
    );
    assert_eq!(
        mount_module_at(&mut world, player, &FIXED_WEAPON_MODULE, 99),
        Err(ModuleError::InvalidSlot)
    );

    let id = mount_module_at(&mut world, player, &FIXED_WEAPON_MODULE, 1).unwrap();
    assert_eq!(
        mount_module_at(&mut world, player, &FIXED_WEAPON_MODULE, 1),
        Err(ModuleError::Occupied)
    );
    unmount_module(&mut world, player, id).unwrap();
    // Ship mounts take every weapon of their kind: a turret weapon fails on
    // the fixed mount because of the mount, not because of a weapon list.
    assert_eq!(
        mount_module_at(&mut world, player, &TURRET_WEAPON_MODULE, 1),
        Err(ModuleError::IncompatibleHardpoint)
    );

    let turret_id = module_id(&world, player, "turret_pulse_module");
    unmount_module(&mut world, player, turret_id).unwrap();
    assert_eq!(
        mount_module_at(&mut world, player, &FIXED_WEAPON_MODULE, 2),
        Err(ModuleError::IncompatibleHardpoint)
    );
}

#[test]
fn weapon_activation_never_acquires_a_target_in_the_core_step() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone());
    let id = module_id(&world, player, "fixed_pulse_module");
    set_module_active(&mut world, player, id, true).unwrap();
    {
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        let hardpoint = &inventory.hardpoints[0];
        assert!(hardpoint.enabled);
        assert!(!hardpoint.auto_acquire);
        assert_eq!(hardpoint.target, None);
    }
    step(&mut world);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert_eq!(inventory.hardpoints[0].target, None);
    assert_eq!(inventory.hardpoints[0].charge, 0.0);
    assert!(!inventory.hardpoints[0].auto_acquire);
}

#[test]
fn cargo_transfers_are_docked_permission_checked_and_conserve_quantity() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let station = sector.stations[0];
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 100.0)
        .unwrap();

    assert_eq!(
        load_cargo(&mut world, player, station, &ORE_CARGO, 10.0),
        Err(CargoError::NotDocked)
    );
    dock(&mut world, sector.clone());
    assert_eq!(
        load_cargo(&mut world, player, sector.stations[1], &ORE_CARGO, 10.0),
        Err(CargoError::WrongStation)
    );

    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .permissions
        .allow_load = false;
    assert_eq!(
        load_cargo(&mut world, player, station, &ORE_CARGO, 10.0),
        Err(CargoError::PermissionDenied)
    );
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .permissions
        .allow_load = true;

    let receipt = load_cargo(&mut world, player, station, &ORE_CARGO, 10.0).unwrap();
    assert_eq!(receipt.ship_quantity, 10.0);
    assert_eq!(receipt.station_quantity, 90.0);
    assert_eq!(world.get::<ShipState>(player).unwrap().cargo_mass, 40.0);
    assert_eq!(ship_mass(&world, player), 1_460.0);
    assert_eq!(
        world.get::<ShipState>(player).unwrap().mass_factor,
        1_420.0 / 1_460.0
    );

    let receipt = unload_cargo(&mut world, player, station, &ORE_CARGO, 4.0).unwrap();
    assert_eq!(receipt.ship_quantity, 6.0);
    assert_eq!(receipt.station_quantity, 94.0);
    assert_eq!(world.get::<ShipState>(player).unwrap().cargo_mass, 24.0);
    assert_eq!(ship_mass(&world, player), 1_444.0);
    let ship_quantity = world.get::<CargoHold>(player).unwrap().quantity(&ORE_CARGO);
    let station_quantity = world
        .get::<StationInventory>(station)
        .unwrap()
        .cargo
        .quantity(&ORE_CARGO);
    assert_eq!(ship_quantity + station_quantity, 100.0);
}

#[test]
fn invalid_cargo_quantities_and_insufficient_resources_never_partially_mutate() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let station = sector.stations[0];
    dock(&mut world, sector.clone());
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 500.0)
        .unwrap();
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&BULKY_CARGO, 100.0)
        .unwrap();

    for quantity in [0.0, -0.0, -1.0, f32::NAN, f32::INFINITY] {
        let old_ship = world.get::<CargoHold>(player).unwrap().clone();
        let old_station = world.get::<StationInventory>(station).unwrap().clone();
        let old_mass = ship_mass(&world, player);
        assert_eq!(
            load_cargo(&mut world, player, station, &ORE_CARGO, quantity),
            Err(CargoError::InvalidQuantity)
        );
        assert_eq!(world.get::<CargoHold>(player).unwrap(), &old_ship);
        assert_eq!(
            world.get::<StationInventory>(station).unwrap(),
            &old_station
        );
        assert_eq!(ship_mass(&world, player), old_mass);
    }

    let old_ship = world.get::<CargoHold>(player).unwrap().clone();
    let old_station = world.get::<StationInventory>(station).unwrap().clone();
    assert_eq!(
        unload_cargo(&mut world, player, station, &ORE_CARGO, 1.0),
        Err(CargoError::InsufficientStock)
    );
    assert_eq!(world.get::<CargoHold>(player).unwrap(), &old_ship);
    assert_eq!(
        world.get::<StationInventory>(station).unwrap(),
        &old_station
    );

    // Ore is mass-limited before it is volume-limited in the standard hold.
    assert_eq!(
        load_cargo(&mut world, player, station, &ORE_CARGO, 100.0),
        Err(CargoError::InsufficientMass)
    );
    assert_eq!(world.get::<CargoHold>(player).unwrap(), &old_ship);
    assert_eq!(
        world.get::<StationInventory>(station).unwrap(),
        &old_station
    );

    // This class has enough mass capacity but exceeds volume capacity.
    assert_eq!(
        load_cargo(&mut world, player, station, &BULKY_CARGO, 40.0),
        Err(CargoError::InsufficientVolume)
    );
    assert_eq!(world.get::<CargoHold>(player).unwrap(), &old_ship);
    assert_eq!(
        world.get::<StationInventory>(station).unwrap(),
        &old_station
    );
    assert_eq!(ship_mass(&world, player), 1_420.0);
}

#[test]
fn cargo_module_cannot_be_unmounted_if_it_would_overfill_the_hold() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let station = sector.stations[0];
    dock(&mut world, sector.clone());
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&FOOD_CARGO, 200.0)
        .unwrap();
    load_cargo(&mut world, player, station, &FOOD_CARGO, 200.0).unwrap();
    let cargo_module = module_id(&world, player, "standard_cargo");
    let old_inventory = world.get::<ModuleInventory>(player).unwrap().clone();
    let old_cargo = world.get::<CargoHold>(player).unwrap().clone();
    let old_mass = ship_mass(&world, player);

    assert_eq!(
        unmount_module(&mut world, player, cargo_module),
        Err(ModuleError::CargoCapacityExceeded)
    );
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap(),
        &old_inventory
    );
    assert_eq!(world.get::<CargoHold>(player).unwrap(), &old_cargo);
    assert_eq!(ship_mass(&world, player), old_mass);

    unload_cargo(&mut world, player, station, &FOOD_CARGO, 200.0).unwrap();
    unmount_module(&mut world, player, cargo_module).unwrap();
    // The two containers take 60 of the 160 left: 100 remain in the hull.
    assert_eq!(
        world.get::<CargoHold>(player).unwrap().volume_capacity,
        100.0
    );
    assert_eq!(world.get::<CargoHold>(player).unwrap().mass_capacity, 100.0);
    assert_eq!(ship_mass(&world, player), 1_380.0);
    assert_eq!(
        world.get::<ShipState>(player).unwrap().mass_factor,
        1_420.0 / 1_380.0
    );
}

#[test]
fn fifo_commands_keep_order_and_continue_after_atomic_failure() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let station = sector.stations[0];
    dock(&mut world, sector.clone());
    world
        .get_mut::<StationInventory>(station)
        .unwrap()
        .cargo
        .add(&ORE_CARGO, 100.0)
        .unwrap();
    world.resource_mut::<CommandResults>().clear();
    for quantity in [10.0, 20.0] {
        queue_cargo_transfer(
            &mut world,
            CargoTransferCommand {
                ship: player,
                station,
                class: &ORE_CARGO,
                quantity,
                direction: CargoTransferDirection::Load,
            },
        );
    }
    step(&mut world);
    let results = &world.resource::<CommandResults>().items;
    assert_eq!(results.len(), 2);
    assert!(matches!(
        results[0].result,
        Ok(CommandSuccess::CargoTransferred(_))
    ));
    assert!(matches!(
        results[1].result,
        Ok(CommandSuccess::CargoTransferred(_))
    ));
    // 25 units fill the hull by mass, the rest goes into a container.
    assert_eq!(
        cargo_aboard(&mut world, player)
            .unwrap()
            .quantity(&ORE_CARGO),
        30.0
    );
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        70.0
    );
    assert_eq!(world.get::<ShipState>(player).unwrap().cargo_mass, 120.0);

    world.resource_mut::<CommandResults>().clear();
    queue_cargo_transfer(
        &mut world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ORE_CARGO,
            quantity: f32::NAN,
            direction: CargoTransferDirection::Load,
        },
    );
    queue_cargo_transfer(
        &mut world,
        CargoTransferCommand {
            ship: player,
            station,
            class: &ORE_CARGO,
            quantity: 5.0,
            direction: CargoTransferDirection::Load,
        },
    );
    step(&mut world);
    let results = &world.resource::<CommandResults>().items;
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0].result,
        Err(CommandError::Cargo(CargoError::InvalidQuantity))
    );
    assert!(matches!(
        results[1].result,
        Ok(CommandSuccess::CargoTransferred(_))
    ));
    assert_eq!(
        cargo_aboard(&mut world, player)
            .unwrap()
            .quantity(&ORE_CARGO),
        35.0
    );
    assert_eq!(
        world
            .get::<StationInventory>(station)
            .unwrap()
            .cargo
            .quantity(&ORE_CARGO),
        65.0
    );
    assert_eq!(world.get::<ShipState>(player).unwrap().cargo_mass, 140.0);
}

#[test]
fn direct_cargo_mutation_is_refreshed_before_flight_and_undocking() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone());
    world
        .get_mut::<CargoHold>(player)
        .unwrap()
        .add(&FOOD_CARGO, 10.0)
        .unwrap();
    // The pure hold mutation is intentionally followed by the public step,
    // which recomputes derived state before flight/undocking.
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    assert!(world.get::<DockedTo>(player).is_none());
    assert_eq!(world.get::<ShipState>(player).unwrap().cargo_mass, 10.0);
    assert_eq!(ship_mass(&world, player), 1_430.0);
    assert_eq!(
        world.get::<ShipState>(player).unwrap().mass_factor,
        1_420.0 / 1_430.0
    );
}

#[test]
fn pure_hold_rejects_capacity_and_sign_errors_without_mutation() {
    let mut hold = CargoHold::new(10.0, 10.0);
    hold.add(&FOOD_CARGO, 6.0).unwrap();
    let before = hold.clone();
    assert_eq!(
        hold.add(&FOOD_CARGO, 5.0),
        Err(CargoError::InsufficientVolume)
    );
    assert_eq!(hold, before);
    assert_eq!(
        hold.remove(&FOOD_CARGO, -2.0),
        Err(CargoError::InvalidQuantity)
    );
    assert_eq!(hold, before);
    assert_eq!(
        hold.remove(&FOOD_CARGO, 7.0),
        Err(CargoError::InsufficientStock)
    );
    assert_eq!(hold, before);

    let mut unlimited = CargoHold::unlimited();
    unlimited.add(&FOOD_CARGO, f32::MAX).unwrap();
    let before_overflow = unlimited.clone();
    assert_eq!(
        unlimited.add(&FOOD_CARGO, f32::MAX),
        Err(CargoError::InvalidQuantity)
    );
    assert_eq!(unlimited, before_overflow);
}

#[test]
fn mounted_mass_changes_the_next_flight_tick_immediately() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, sector.clone());
    mount_internal_module(&mut world, player, &TEST_UTILITY_MODULE, 4).unwrap();
    world.entity_mut(player).remove::<DockedTo>();
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    *world.resource_mut::<ControlInput>() = ControlInput {
        throttle: 1.0,
        turn: 0.0,
        pitch: 0.0,
        dock_requested: false,
        roll: 0.0,
    };

    step(&mut world);

    let mass_factor = 1_420.0 / 1_445.0;
    assert_eq!(
        world.get::<ShipState>(player).unwrap().mass_factor,
        mass_factor
    );
    let dt = world.resource::<SimulationConfig>().fixed_delta_seconds;
    let expected_speed = 480.0 * mass_factor * dt;
    assert!((velocity(&world, player).length() - expected_speed).abs() < 1e-5);
}
