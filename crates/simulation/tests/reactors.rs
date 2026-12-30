//! Exchanging reactors and the narrowed mounts of the Holk.

use bevy_ecs::prelude::*;
use navpoint_simulation::*;

fn player(world: &World) -> Entity {
    world.resource::<TestSector>().player
}

fn dock(world: &mut World) {
    let sector = world.resource::<TestSector>().clone();
    world.entity_mut(sector.player).insert(DockedTo {
        station: sector.stations[0],
    });
}

fn values(world: &World) -> (f32, f32, f32) {
    let ship = player(world);
    let state = world.get::<ShipState>(ship).unwrap();
    let energy = world.get::<EnergyState>(ship).unwrap();
    (energy.generation_rate, state.total_mass, state.hull_max)
}

fn generator_slot(world: &World) -> usize {
    let class = world.get::<ShipState>(player(world)).unwrap().class;
    class
        .internal_slots
        .iter()
        .position(|slot| slot.accepted_module_types.contains(&ModuleType::Generator))
        .expect("a generator slot")
}

#[test]
fn a_reactor_is_exchanged_while_docked_only() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ship = player(&world);
    let slot = generator_slot(&world);
    let (energy, mass, hull) = values(&world);
    let strong = reactor_module(ReactorVariant::HighOutput, 3).unwrap();

    assert_eq!(
        swap_reactor(&mut world, ship, slot, strong),
        Err(ModuleError::NotDocked)
    );
    assert_eq!(values(&world), (energy, mass, hull));

    dock(&mut world);
    swap_reactor(&mut world, ship, slot, strong).expect("swap");
    // Level 3: 60 energy per second and 70 mass as standard.
    assert_eq!(values(&world), (energy + 24.0, mass + 35.0, hull));
    let light = reactor_module(ReactorVariant::Light, 1).unwrap();
    swap_reactor(&mut world, ship, slot, light).expect("swap");
    assert_eq!(values(&world), (energy - 37.5, mass - 46.0, hull - 10.0));

    // The stowed reactor comes back instead of a new one.
    let inventory = world.get::<ModuleInventory>(ship).unwrap();
    let stowed = inventory.stowed_modules.len();
    swap_reactor(&mut world, ship, slot, strong).expect("swap");
    let inventory = world.get::<ModuleInventory>(ship).unwrap();
    assert_eq!(inventory.stowed_modules.len(), stowed);
}

#[test]
fn the_size_of_a_ship_caps_the_level() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let ship = player(&world);
    let slot = generator_slot(&world);
    dock(&mut world);
    let before = values(&world);
    let too_large = reactor_module(ReactorVariant::Standard, 4).unwrap();
    assert_eq!(
        swap_reactor(&mut world, ship, slot, too_large),
        Err(ModuleError::IncompatibleSize)
    );
    assert_eq!(values(&world), before);
    // Only reactors go into the slot, and only there.
    assert!(swap_reactor(&mut world, ship, slot, &CARGO_MODULE).is_err());
    assert!(swap_reactor(&mut world, ship, slot + 1, too_large).is_err());
}

#[test]
fn the_holk_takes_large_weapons_on_three_mounts_only() {
    let large: Vec<_> = HAULER_SHIP_CLASS
        .hardpoint_definitions
        .iter()
        .enumerate()
        .filter(|(_, mount)| mount.accepted_sizes.contains(&ModuleSize::Large))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(large, [3, 4, 5]);
    for mount in &HAULER_SHIP_CLASS.hardpoint_definitions[..3] {
        assert_eq!(mount.accepted_sizes, [ModuleSize::Medium]);
    }
}
