//! U-Plätze, Scanner und Täuschkörper aller Schiffe.

use bevy_ecs::prelude::World;
use navpoint_simulation::*;

fn game() -> (World, bevy_ecs::prelude::Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    (world, player)
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        step(world);
    }
}

fn equipment(world: &World, ship: bevy_ecs::prelude::Entity) -> ShipEquipment {
    world.get::<ShipEquipment>(ship).expect("equipment").clone()
}

#[test]
fn every_ship_has_a_utility_slot_a_scanner_and_decoys() {
    assert_eq!(SHIP_FITS.len(), SHIP_STATS.len());
    for (stats, fit) in SHIP_STATS.iter().zip(SHIP_FITS) {
        assert_eq!(stats.asset_id, fit.asset_id);
        assert!(fit.slot_count() >= 1, "{}", stats.name);
        assert!(scanner_range(stats.size) > 0.0);
        assert!(
            decoy_capacity(stats.asset_id, stats.size)
                >= decoy_launchers(stats.asset_id, stats.size) * DECOYS_PER_LAUNCHER
        );
        for utility in fit.free_slots.iter().flatten().chain(fit.hardpoint_slots) {
            assert!(utility.fits(stats.size), "{} {utility:?}", stats.name);
        }
    }
    // Slots that are hardpoints exist on the class, and only there.
    for class in SHIP_CLASSES {
        let hardpoints = class
            .hardpoint_definitions
            .iter()
            .filter(|hardpoint| hardpoint.hardpoint_type == HardpointType::Utility)
            .count();
        assert_eq!(class_fit(class.id).1.hardpoint_slots.len(), hardpoints);
    }
    for utility in Utility::ALL {
        assert_eq!(Utility::from_id(utility.id()), Some(utility));
    }
}

#[test]
fn fitting_needs_a_dock_and_a_booster_raises_the_shield() {
    let (mut world, player) = game();
    let booster = Some(Utility::ShieldBooster);
    assert_eq!(
        fit_utility(&mut world, player, 0, booster),
        Err(FitError::NotDocked)
    );
    let station = world.resource::<TestSector>().stations[0];
    world.entity_mut(player).insert(DockedTo { station });
    assert_eq!(
        fit_utility(&mut world, player, 1, booster),
        Err(FitError::NoSuchSlot)
    );
    assert_eq!(
        fit_utility(&mut world, player, 0, Some(Utility::Hangar)),
        Err(FitError::WrongSize)
    );
    let npc = world.resource::<TestSector>().npcs[0];
    assert_eq!(
        fit_utility(&mut world, npc, 0, booster),
        Err(FitError::NotAPlayerShip)
    );

    let base = world.get::<ShieldState>(player).expect("shield").max;
    fit_utility(&mut world, player, 0, booster).expect("fit");
    assert_eq!(equipment(&world, player).utility, [booster]);
    let shield = *world.get::<ShieldState>(player).expect("shield");
    assert_eq!(shield.max, base * 1.25);
    fit_utility(&mut world, player, 0, None).expect("clear");
    let shield = *world.get::<ShieldState>(player).expect("shield");
    assert_eq!(shield.max, base);
    assert!(shield.current <= base);
}

#[test]
fn salvos_use_up_the_magazine_and_wait_between() {
    let (mut world, player) = game();
    let full = equipment(&world, player).decoys;
    assert_eq!(full, 24);
    assert_eq!(launch_decoys(&mut world, player), Ok(8));
    assert_eq!(
        launch_decoys(&mut world, player),
        Err(DecoyError::Reloading)
    );
    run(&mut world, DECOY_SALVO_COOLDOWN_SECONDS + 0.1);
    assert_eq!(launch_decoys(&mut world, player), Ok(8));
    run(&mut world, DECOY_SALVO_COOLDOWN_SECONDS + 0.1);
    assert_eq!(launch_decoys(&mut world, player), Ok(8));
    run(&mut world, DECOY_SALVO_COOLDOWN_SECONDS + 0.1);
    assert_eq!(launch_decoys(&mut world, player), Err(DecoyError::Empty));
    // Away from a dock nothing is made.
    run(&mut world, 5.0);
    assert_eq!(equipment(&world, player).decoys, 0);
}

#[test]
fn a_docked_ship_has_decoys_made_from_alloy_and_ore() {
    // The inert test sector: nothing else touches the station stock.
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let station = world.resource::<TestSector>().stations[0];
    {
        let mut inventory = world.get_mut::<StationInventory>(station).expect("stock");
        inventory.cargo.stacks.clear();
        inventory.cargo.add(&ALLOY_CARGO, 1.0).expect("alloy");
        inventory.cargo.add(&ORE_CARGO, 5.0).expect("ore");
    }
    world
        .get_mut::<CargoHold>(player)
        .expect("hold")
        .stacks
        .clear();
    world.get_mut::<ShipEquipment>(player).expect("kit").decoys = 0;
    world.entity_mut(player).insert(DockedTo { station });

    run(&mut world, 4.1);
    assert_eq!(equipment(&world, player).decoys, 10);
    let stock = &world.get::<StationInventory>(station).expect("stock").cargo;
    assert!(stock.quantity(&ALLOY_CARGO) < 0.01);
    assert!((stock.quantity(&ORE_CARGO) - 4.0).abs() < 0.01);
    // Without alloy the magazine stays as it is.
    run(&mut world, 4.0);
    assert_eq!(equipment(&world, player).decoys, 10);
}
