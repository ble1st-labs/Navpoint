//! Frachtterminals (docs/station-design.md §12): annehmen, lagern, ausgeben,
//! füllen und leeren.

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};
use navpoint_simulation::*;

const AT: Vec3 = Vec3::new(-700.0, 0.0, -700.0);
const YAW: f32 = 0.7;

/// A world with one station of `kind` far from everything and no containers;
/// the player waits away from it.
fn at_station(kind: DockKind) -> (World, Entity, StationFrame) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let sector = world.resource::<TestSector>().id;
    world.entity_mut(player).remove::<DockedTo>();
    world.get_mut::<Position>(player).unwrap().0 = Vec3::new(500.0, 200.0, 500.0);
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    // Only the player keeps its container.
    let others = world
        .query::<(Entity, &FreightContainer)>()
        .iter(&world)
        .filter(|(_, container)| container.link != FreightLink::Mounted(player))
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for container in others {
        world.despawn(container);
    }
    let entity = spawn_installation(&mut world, kind, sector, AT, YAW);
    let station = stations_in(&mut world, sector)
        .into_iter()
        .find(|station| station.entity == entity)
        .unwrap();
    (world, player, station)
}

/// Put a free container with its box centred at `centre` (station coordinates).
fn drop_at(world: &mut World, station: &StationFrame, size: FreightSize, centre: Vec3) -> u32 {
    let origin = station.world(centre) - station.rotation() * size.shape().offset;
    let entity = spawn_freight_container(world, size, origin, None).unwrap();
    world.get::<FreightContainer>(entity).unwrap().id
}

fn all(world: &mut World) -> Vec<FreightContainer> {
    let mut found = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    found.sort_by_key(|container| container.id);
    found
}

fn by_id(world: &mut World, id: u32) -> FreightContainer {
    all(world)
        .into_iter()
        .find(|container| container.id == id)
        .expect("container")
}

fn centre_of(station: &StationFrame, container: &FreightContainer) -> Vec3 {
    let offset = station.rotation() * container.size.shape().offset;
    station.local(container.unit.position + offset)
}

fn overlaps(boxes: &[LocalAabb], centre: Vec3, half: Vec3) -> bool {
    let half = half - Vec3::splat(0.01);
    boxes
        .iter()
        .any(|b| (centre - half).cmplt(b.max).all() && (centre + half).cmpgt(b.min).all())
}

/// No container ever sits in the hull of the station.
fn assert_outside(world: &mut World, station: &StationFrame) {
    for container in all(world) {
        let centre = centre_of(station, &container);
        assert!(
            !overlaps(station.hull(), centre, container.size.shape().half),
            "{:?}: {:?} {:?} in the hull at {centre}",
            station.kind,
            container.size,
            container.link
        );
    }
}

fn moving(world: &mut World) -> usize {
    all(world)
        .iter()
        .filter(|c| {
            matches!(
                c.link,
                FreightLink::Stowing(_) | FreightLink::HandingOut { .. }
            )
        })
        .count()
}

/// Step until container `id` is `done`; `false` after two minutes.
fn run_until(
    world: &mut World,
    station: &StationFrame,
    id: u32,
    done: impl Fn(FreightLink) -> bool,
) -> bool {
    for _ in 0..120 * 60 {
        step(world);
        assert_outside(world, station);
        if done(by_id(world, id).link) {
            return true;
        }
    }
    false
}

fn stored(link: FreightLink) -> bool {
    matches!(link, FreightLink::Stored(_))
}

/// In front of the middle of the field.
fn in_front(terminal: &Terminal) -> Vec3 {
    terminal.at + Vec3::new(0.0, 0.0, terminal.field.z * 0.75)
}

/// Full ticks for a comb wall and the holders of a platform; that every cell of
/// every station has a way in is checked in `terminal.rs`.
#[test]
fn a_terminal_fills_up_cell_by_cell() {
    for kind in [DockKind::Salvage, DockKind::PlatformMedium] {
        let terminal = kind.spec().terminal.unwrap();
        let (mut world, _, station) = at_station(kind);
        for filled in 0..terminal.cells.len() {
            let id = drop_at(
                &mut world,
                &station,
                FreightSize::Large,
                in_front(&terminal),
            );
            assert!(
                run_until(&mut world, &station, id, stored),
                "{kind:?} after {filled} cells: {:?}",
                by_id(&mut world, id)
            );
            let container = by_id(&mut world, id);
            let cell = terminal.cells[usize::from(container.link.slot().unwrap().cell)];
            let off = centre_of(&station, &container).distance(cell.centre);
            assert!(off < 0.01, "{kind:?}: {off}");
        }
        // Full: a further one stays where it is.
        let id = drop_at(
            &mut world,
            &station,
            FreightSize::Large,
            in_front(&terminal),
        );
        run(&mut world, 2);
        assert_eq!(by_id(&mut world, id).link, FreightLink::Free);
    }
}

#[test]
fn small_containers_share_a_cell_four_at_a_time() {
    let terminal = DockKind::Salvage.spec().terminal.unwrap();
    let (mut world, _, station) = at_station(DockKind::Salvage);
    let slots = (0..5)
        .map(|_| {
            let id = drop_at(
                &mut world,
                &station,
                FreightSize::Small,
                in_front(&terminal),
            );
            assert!(run_until(&mut world, &station, id, stored));
            by_id(&mut world, id).link.slot().unwrap()
        })
        .collect::<Vec<_>>();
    let mut quarters = slots[..4]
        .iter()
        .inspect(|slot| assert_eq!(slot.cell, slots[0].cell))
        .map(|slot| slot.quarter)
        .collect::<Vec<_>>();
    quarters.sort_unstable();
    assert_eq!(quarters, [0, 1, 2, 3]);
    assert_ne!(slots[4].cell, slots[0].cell);
}

/// Inside the field every place works.  Further out, where no beam gets a grip,
/// a container stays free and is never left hanging half way.
#[test]
fn containers_are_taken_from_all_around_the_field() {
    let mut failed = Vec::new();
    let terminal = DockKind::Salvage.spec().terminal.unwrap();
    let half = terminal.field * 0.5;
    let zone = terminal_zone(&terminal);
    let z = terminal.at.z + terminal.field.z * 0.6;
    let at = |x: f32, y: f32| Vec3::new(terminal.at.x + x, terminal.at.y + y, z);
    for (from, must) in [
        (at(8.0 - half.x, 0.0), true),
        (at(half.x - 8.0, 0.0), true),
        (at(0.0, half.y + 10.0), true),
        (at(0.0, -half.y - 10.0), true),
        (at(0.0, 0.0).with_z(zone.max.z - 1.0), true),
        (at(-half.x - 15.0, 0.0), false),
        (at(half.x + 15.0, 0.0), false),
    ] {
        let (mut world, _, station) = at_station(DockKind::Salvage);
        let id = drop_at(&mut world, &station, FreightSize::Large, from);
        run(&mut world, 1);
        if by_id(&mut world, id).link == FreightLink::Free && !must {
            continue;
        }
        if !run_until(&mut world, &station, id, stored) {
            let container = by_id(&mut world, id);
            failed.push(format!(
                "from {from}: {:?} at {}",
                container.link,
                centre_of(&station, &container)
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_terminal_works_with_as_many_beams_as_it_has_emitters() {
    for kind in [DockKind::Salvage, DockKind::PlatformLight] {
        let terminal = kind.spec().terminal.unwrap();
        let (mut world, _, station) = at_station(kind);
        let z = terminal.at.z + terminal.field.z * 0.75;
        for index in 0..terminal.emitters + 2 {
            // Side by side, two rows, all inside the zone.
            let x = (index % 3) as f32 * 13.0 - 13.0;
            let y = (index / 3) as f32 * 14.0;
            drop_at(
                &mut world,
                &station,
                FreightSize::Large,
                Vec3::new(terminal.at.x + x, terminal.at.y + y, z),
            );
        }
        let mut most = 0;
        for _ in 0..30 * 60 {
            step(&mut world);
            let busy = moving(&mut world);
            most = most.max(busy);
            assert!(busy <= terminal.emitters, "{kind:?}: {busy}");
            assert!(world.resource::<TractorHolds>().0.len() <= terminal.emitters);
        }
        assert_eq!(most, terminal.emitters, "{kind:?}");
        let held = all(&mut world).iter().filter(|c| stored(c.link)).count();
        // The player's own container is not one of them.
        assert_eq!(
            held,
            (terminal.emitters + 2).min(terminal.cells.len()),
            "{kind:?}"
        );
        assert_outside(&mut world, &station);
    }
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * 60 {
        step(world);
    }
}

fn held(world: &mut World, ship: Entity) -> Vec<FreightContainer> {
    containers_of(world, ship)
        .into_iter()
        .map(|(_, container)| container)
        .collect()
}

/// The player releases its loaded container in the field of the salvage yard,
/// which takes it in.
fn handed_in() -> (World, Entity, StationFrame, u32) {
    let (mut world, player, station) = at_station(DockKind::Salvage);
    let terminal = DockKind::Salvage.spec().terminal.unwrap();
    let mut aboard = cargo_aboard(&mut world, player).unwrap();
    aboard.stacks.clear();
    aboard.add(&FOOD_CARGO, 90.0).unwrap();
    stow_cargo(&mut world, player, &aboard);
    initialize_container(&mut world, player);
    let above = station.world(in_front(&terminal) + Vec3::Y * 25.0);
    world.get_mut::<Position>(player).unwrap().0 = above;
    run(&mut world, 1);
    let id = held(&mut world, player)[0].id;
    queue_container_toggle(&mut world, player);
    step(&mut world);
    assert!(held(&mut world, player).is_empty());
    assert!(run_until(&mut world, &station, id, stored), "not stored");
    (world, player, station, id)
}

/// Put ten food into the player's one container.
fn initialize_container(world: &mut World, player: Entity) {
    let (entity, mut container) = containers_of(world, player).remove(0);
    container.unit.cargo = vec![CargoStack::new(&FOOD_CARGO, 10.0)];
    world.entity_mut(entity).insert(container);
}

#[test]
fn a_ship_hands_its_container_in_and_fetches_it_back() {
    let (mut world, player, station, id) = handed_in();
    let food = [CargoStack::new(&FOOD_CARGO, 10.0)];
    assert_eq!(by_id(&mut world, id).unit.cargo, food);
    run(&mut world, 5);
    assert!(stored(by_id(&mut world, id).link));

    // Fetching in the field without a free container asks for the stored one.
    queue_container_toggle(&mut world, player);
    step(&mut world);
    assert!(matches!(
        by_id(&mut world, id).link,
        FreightLink::HandingOut { to: Some(to), .. } if to == player
    ));
    assert!(run_until(&mut world, &station, id, |link| link
        == FreightLink::Mounted(player)));
    assert_eq!(by_id(&mut world, id).unit.cargo, food);
}

#[test]
fn calling_off_leaves_the_container_waiting_in_front_of_its_cell() {
    let (mut world, player, station, id) = handed_in();
    queue_container_toggle(&mut world, player);
    step(&mut world);
    queue_container_toggle(&mut world, player);
    assert!(run_until(&mut world, &station, id, |link| link
        == FreightLink::Offered));
    run(&mut world, 10);
    assert_eq!(by_id(&mut world, id).link, FreightLink::Offered);
    // It can be picked up like any free container.
    queue_container_pickup(&mut world, player);
    assert!(run_until(&mut world, &station, id, |link| link
        == FreightLink::Mounted(player)));
}

/// Moor `ship` at the station, without flying the approach.
fn moor(world: &mut World, ship: Entity, station: &StationFrame) {
    let sector = world.resource::<TestSector>().id;
    let mut site = DockSite::new(station.kind, sector, station.position);
    site.phase = DockPhase::Docked;
    world.entity_mut(ship).insert(Docks { sites: vec![site] });
}

fn result(world: &mut World, command: SimulationCommand) -> Result<CommandSuccess, CommandError> {
    queue_command(world, command);
    step(world);
    let results = std::mem::take(&mut world.resource_mut::<CommandResults>().items);
    assert_eq!(results.len(), 1);
    results[0].result
}

#[test]
fn a_docked_ship_fills_and_empties_a_stored_container_by_command() {
    let (mut world, player, station, id) = handed_in();
    let transfer = |quantity, direction| SimulationCommand::ContainerTransfer {
        ship: player,
        container: id,
        class: &FOOD_CARGO,
        quantity,
        direction,
    };
    let denied = |error| Err(CommandError::Terminal(error));
    assert_eq!(
        result(&mut world, transfer(5.0, CargoTransferDirection::Unload)),
        denied(TerminalError::NotDocked)
    );
    moor(&mut world, player, &station);
    let aboard = |world: &mut World| cargo_aboard(world, player).unwrap().quantity(&FOOD_CARGO);
    let before = aboard(&mut world);
    assert!(before >= 20.0, "{before}");

    let receipt = result(&mut world, transfer(20.0, CargoTransferDirection::Unload));
    let Ok(CommandSuccess::ContainerTransferred(receipt)) = receipt else {
        panic!("{receipt:?}");
    };
    assert_eq!((receipt.quantity, receipt.station_quantity), (20.0, 30.0));
    assert_eq!(aboard(&mut world), before - 20.0);
    // More than a small container holds.
    assert_eq!(
        result(&mut world, transfer(1.0, CargoTransferDirection::Unload)),
        denied(TerminalError::Cargo(CargoError::InsufficientVolume))
    );
    assert!(result(&mut world, transfer(30.0, CargoTransferDirection::Load)).is_ok());
    assert_eq!(aboard(&mut world), before + 10.0);
    assert!(by_id(&mut world, id).unit.cargo.is_empty());
    assert_eq!(
        result(&mut world, transfer(1.0, CargoTransferDirection::Load)),
        denied(TerminalError::Cargo(CargoError::InsufficientStock))
    );

    // Handing out by command; the ship stays at the berth, so it waits.
    let hand_out = SimulationCommand::HandOutContainer {
        ship: player,
        container: id,
    };
    assert_eq!(
        result(&mut world, hand_out),
        Ok(CommandSuccess::ContainerHandOutStarted)
    );
    assert_eq!(
        result(&mut world, hand_out),
        denied(TerminalError::NotStored)
    );
    assert!(run_until(&mut world, &station, id, |link| link
        == FreightLink::Offered));
}

#[test]
fn a_stored_container_trades_with_the_station_stock() {
    let (mut world, _, station, id) = handed_in();
    let sector = world.resource::<TestSector>().id;
    let stock = |world: &World| {
        world
            .get_resource::<TerminalStocks>()
            .map_or(Vec::new(), |stocks| {
                stocks.of(sector, station.kind).to_vec()
            })
    };
    empty_into_stock(&mut world, id, &FOOD_CARGO, 10.0).unwrap();
    assert_eq!(stock(&world), [CargoStack::new(&FOOD_CARGO, 10.0)]);
    assert!(by_id(&mut world, id).unit.cargo.is_empty());
    assert_eq!(
        fill_from_stock(&mut world, id, &FOOD_CARGO, 11.0),
        Err(TerminalError::Cargo(CargoError::InsufficientStock))
    );
    fill_from_stock(&mut world, id, &FOOD_CARGO, 4.0).unwrap();
    assert_eq!(stock(&world), [CargoStack::new(&FOOD_CARGO, 6.0)]);
    assert_eq!(
        by_id(&mut world, id).unit.cargo,
        [CargoStack::new(&FOOD_CARGO, 4.0)]
    );
    assert_eq!(
        fill_from_stock(&mut world, id + 100, &FOOD_CARGO, 1.0),
        Err(TerminalError::UnknownContainer)
    );
}

#[test]
fn the_keys_hand_out_fill_and_empty_what_the_terminal_holds() {
    let (mut world, player, station, id) = handed_in();
    let perform = |world: &mut World, action| {
        let commands = terminal_commands(world, player, action)?;
        for command in commands {
            queue_command(world, command);
        }
        step(world);
        let results = std::mem::take(&mut world.resource_mut::<CommandResults>().items);
        assert!(results.iter().all(|r| r.result.is_ok()), "{results:?}");
        Ok::<_, TerminalError>(())
    };
    assert_eq!(
        perform(&mut world, TerminalAction::Fill),
        Err(TerminalError::NotDocked)
    );
    moor(&mut world, player, &station);
    let aboard = |world: &mut World| cargo_aboard(world, player).unwrap().quantity(&FOOD_CARGO);
    let before = aboard(&mut world);
    perform(&mut world, TerminalAction::Fill).unwrap();
    // The small container had ten and takes twenty more.
    assert_eq!(aboard(&mut world), before - 20.0);
    assert_eq!(
        perform(&mut world, TerminalAction::Fill),
        Err(TerminalError::NothingSuitable)
    );
    perform(&mut world, TerminalAction::Empty).unwrap();
    assert_eq!(aboard(&mut world), before + 10.0);
    assert_eq!(
        perform(&mut world, TerminalAction::Empty),
        Err(TerminalError::NothingSuitable)
    );
    perform(&mut world, TerminalAction::HandOut).unwrap();
    assert!(run_until(&mut world, &station, id, |link| link
        == FreightLink::Offered));
    assert_eq!(
        perform(&mut world, TerminalAction::HandOut),
        Err(TerminalError::NothingSuitable)
    );
}

#[test]
fn the_transfer_plan_takes_what_fits() {
    let mut hold = CargoHold::new(10.0, f32::INFINITY);
    hold.add(&FOOD_CARGO, 4.0).unwrap();
    let from = [
        CargoStack::new(&FOOD_CARGO, 3.0),
        CargoStack::new(&ORE_CARGO, 500.0),
    ];
    let plan = transfer_plan(&from, &hold);
    for stack in &plan {
        hold.add(stack.class, stack.quantity).unwrap();
    }
    assert_eq!(plan[0], from[0]);
    assert!(hold.used_volume() <= 10.0);
}

#[test]
fn containers_do_not_move_without_a_beam() {
    let (mut world, _, station) = at_station(DockKind::Salvage);
    let terminal = DockKind::Salvage.spec().terminal.unwrap();
    // Outside the zone.
    let far = terminal.at + Vec3::new(0.0, 0.0, terminal.field.z + 80.0);
    let id = drop_at(&mut world, &station, FreightSize::Large, far);
    run(&mut world, 5);
    let container = by_id(&mut world, id);
    assert_eq!(container.link, FreightLink::Free);
    assert!(centre_of(&station, &container).distance(far) < 0.01);
    assert!(world.resource::<TractorHolds>().0.is_empty());
    assert_eq!(station.rotation(), Quat::from_rotation_y(YAW));
}
