//! Saving ships under economy orders: a loaded game goes on exactly like the
//! one which was saved.

#[allow(dead_code)]
mod common;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::*;

use common::{paths, registered_world};

const REFINERY: Vec3 = Vec3::new(811.0, 0.0, -1_262.0);
const INDUSTRY: Vec3 = Vec3::new(1_485.0, 0.0, 213.0);
const PARKED: Vec3 = Vec3::new(600.0, 120.0, -600.0);
const ROCK: Vec3 = Vec3::new(500.0, 40.0, -700.0);

fn metadata(store: &SqlitePersistence) -> SaveMetadata {
    SaveMetadata::new(
        "save.economy",
        "world.local",
        "sector.main",
        7,
        "0.1.0",
        store.content_manifest(),
    )
}

/// The test sector with refinery and industry works and an order board.
fn sector() -> World {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    for (kind, at) in [
        (DockKind::Refinery, REFINERY),
        (DockKind::Industry, INDUSTRY),
    ] {
        spawn_dock(&mut world, player, kind, at);
    }
    ensure_installations(&mut world);
    fit_sector_bounds(&mut world, HOME_SECTOR);
    world.init_resource::<TerminalStocks>();
    world.insert_resource(OrderBook::default());
    world
}

fn parked(world: &mut World, class: ShipClassId, at: Vec3) -> Entity {
    let ship = spawn_ship_with_class(world, ship_class_by_id(class), at);
    register_ship_entity(world, ship);
    world.entity_mut(ship).insert(Moored {
        sector: HOME_SECTOR,
    });
    ship
}

fn order(world: &mut World, ship: Entity, order: FleetOrder<TargetRequest>) {
    issue_order(world, ship, order, OrderMode::Replace).expect("order");
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
        world.resource_mut::<SimulationEvents>().items.clear();
        world.resource_mut::<CombatEvents>().items.clear();
        world.resource_mut::<CommandResults>().items.clear();
    }
}

/// Everything the orders work on, ships by their stable ids.
fn state(world: &mut World, ids: &StableIdRegistry) -> Vec<String> {
    let name = |ship| ids.entity_id(ship).unwrap_or("?").to_string();
    let mut found = vec![
        format!("{:?}", world.resource::<OrderBook>()),
        format!("{:?}", world.resource::<TerminalStocks>()),
        format!(
            "{:?}",
            world.get_resource::<Haulers>().map(|h| {
                h.list
                    .iter()
                    .map(|hauler| Hauler {
                        ship: None,
                        ..hauler.clone()
                    })
                    .collect::<Vec<_>>()
            })
        ),
        format!("{:?}", world.get_resource::<GasClouds>()),
    ];
    let mut ships = ids
        .entity_map()
        .into_iter()
        .filter(|&(_, entity)| world.get::<ShipState>(entity).is_some())
        .collect::<Vec<_>>();
    ships.sort_by(|a, b| a.0.cmp(&b.0));
    for (id, ship) in ships {
        if ship == world.resource::<TestSector>().player {
            continue;
        }
        let cargo = cargo_aboard(world, ship).map(|cargo| cargo.stacks);
        found.push(format!(
            "{id} {:?} {:?} {:?} {:?} {:?} {cargo:?}",
            world.get::<ShipOrders>(ship),
            world.get::<Position>(ship),
            world.get::<Velocity>(ship),
            world.get::<Heading>(ship),
            world.get::<NpcMiner>(ship),
        ));
    }
    let mut containers = world
        .query::<&FreightContainer>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    containers.sort_by_key(|container| container.id);
    for container in containers {
        let ship = container.link.ship().map(name);
        let link = match container.link {
            FreightLink::Mounted(_) => "mounted".to_string(),
            FreightLink::Fetching(_) => "fetching".to_string(),
            FreightLink::HandingOut { slot, to } => format!("out {slot:?} {:?}", to.map(name)),
            link => format!("{link:?}"),
        };
        found.push(format!(
            "container {} {} {link} {ship:?} {:?}",
            container.id, container.sector, container.unit
        ));
    }
    let mut rocks = world
        .query::<(&Position, &Asteroid)>()
        .iter(world)
        .map(|(at, rock)| format!("{:?} {rock:?}", at.0))
        .collect::<Vec<_>>();
    rocks.sort();
    found.extend(rocks);
    if let Some(store) = world.get_resource::<SectorStore>() {
        for stored in store.sectors.values() {
            found.push(format!("{} {:?}", stored.id, stored.asteroids));
            for npc in stored.npcs.iter().filter(|npc| npc.fleet.is_some()) {
                found.push(format!(
                    "stored {} {:?} {:?} {:?} {:?} {:?} {:?}",
                    stored.id,
                    npc.fleet,
                    npc.position,
                    npc.velocity,
                    npc.heading,
                    npc.cargo_aboard().stacks,
                    npc.containers,
                ));
            }
        }
    }
    found
}

/// Save `world`, load the save, run both for `steps` and compare.
fn check(world: &mut World, steps: u32, when: &str) {
    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let metadata = metadata(&store);
    let ids = registered_world(world);
    let receipt = store.save_m2(world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    let checked = store.load_m2(&mut loaded, &mut loaded_ids).expect("load");
    assert_eq!(checked.checksum, receipt.checksum);
    for block in 0..=steps / 60 {
        let (after, before) = (state(&mut loaded, &loaded_ids), state(world, &ids));
        for (a, b) in after.iter().zip(&before) {
            assert_eq!(a, b, "{block} s after loading, {when}");
        }
        assert_eq!(after.len(), before.len(), "{when}");
        if block < steps / 60 {
            run(world, 60);
            run(&mut loaded, 60);
        }
    }
}

/// Run `world` until `name` tells `wanted`, and save it there.
fn save_at(
    world: &mut World,
    wanted: &str,
    after: u32,
    mut name: impl FnMut(&mut World) -> Option<String>,
) {
    let found = (0..900 * 60).any(|_| {
        run(world, 1);
        name(world).as_deref() == Some(wanted)
    });
    assert!(found, "never {wanted}");
    check(world, after, wanted);
}

fn freight_world(order_kind: FleetOrder<TargetRequest>) -> (World, Entity) {
    let mut world = sector();
    seed_spare_containers(&mut world, HOME_SECTOR);
    // A freighter in the way at the same terminals.
    add_freighter(&mut world, HOME_SECTOR, ShipClassId::Kogge);
    let ship = parked(&mut world, ShipClassId::Hauler, PARKED);
    let at = PARKED + Vec3::Y * 90.0;
    let npc = spawn_stationary_target_npc(&mut world, &STANDARD_SHIP_CLASS, at);
    let mut book = world.resource_mut::<OrderBook>();
    for id in 1..=14 {
        book.last_id = id;
        book.orders.push(Order {
            id,
            sector: HOME_SECTOR,
            good: "alloy",
            amount: 4,
            from: DockKind::Refinery,
            to: DockKind::Industry,
            state: OrderState::Ready,
            created: u64::from(id),
            container: None,
        });
    }
    order(&mut world, ship, order_kind);
    order(&mut world, npc, order_kind);
    (world, ship)
}

/// Phase of the haul of `ship`, told apart by its leg; an exchange counts once
/// containers move.
fn phase(world: &mut World, ship: Entity) -> Option<String> {
    world
        .get::<ShipOrders>(ship)
        .and_then(|orders| orders.haul.as_deref())
        .filter(|haul| haul.phase != HaulerPhase::Swap || !haul.moves.is_empty())
        .map(|haul| format!("{:?} {:?}", haul.leg, haul.phase))
}

const PHASES: [&str; 8] = [
    "Source Cruise",
    "Source Turn",
    "Source Enter",
    "Source Swap",
    "Source Leave",
    "Dest Cruise",
    "Dest Swap",
    "Dest Leave",
];

#[test]
fn a_freight_run_goes_on_identically_after_loading() {
    for wanted in PHASES {
        let (mut world, ship) = freight_world(FleetOrder::Haul {
            sector: HOME_SECTOR,
        });
        save_at(&mut world, wanted, 600, |world| phase(world, ship));
    }
}

#[test]
fn trading_goes_on_identically_after_loading_loaded_or_not() {
    let (mut world, ship) = freight_world(FleetOrder::Trade {
        sector: HOME_SECTOR,
    });
    save_at(&mut world, "Dest Enter", 600, |world| phase(world, ship));
    // Away from the player.
    load_sector(&mut world, BLUE_SECTOR);
    for round in 0..4 {
        run(&mut world, 60 * 23);
        check(&mut world, 1800, &format!("away {round}"));
    }
    // And back, with the exchange half done.
    load_sector(&mut world, HOME_SECTOR);
    run(&mut world, 600);
    check(&mut world, 1800, "back");
}

fn work_step(world: &mut World, ship: Entity) -> Option<String> {
    let held = cargo_aboard(world, ship).map_or(0.0, |cargo| cargo.used_volume());
    let Some(task) = world
        .get::<ShipOrders>(ship)
        .and_then(|orders| orders.tasks.first())
    else {
        return Some("done".to_string());
    };
    let what = match (task.step, held > 0.0) {
        (0, false) => "out",
        (0, true) => "filling",
        _ => "delivering",
    };
    Some(what.to_string())
}

#[test]
fn mining_goes_on_identically_after_loading_loaded_or_not() {
    let mut world = sector();
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 200.0);
    let ship = parked(&mut world, ShipClassId::Miner, PARKED);
    let npc = spawn_mining_ship(&mut world, PARKED + Vec3::Y * 90.0, 0);
    world.resource_mut::<TestSector>().npcs.push(npc);
    let mine = FleetOrder::Mine {
        sector: HOME_SECTOR,
        asteroid: 0,
    };
    order(&mut world, ship, mine);
    order(&mut world, npc, mine);
    for wanted in ["out", "filling", "delivering"] {
        save_at(&mut world, wanted, 600, |world| work_step(world, ship));
    }
    load_sector(&mut world, BLUE_SECTOR);
    for round in 0..4 {
        run(&mut world, 60 * 19);
        check(&mut world, 1800, &format!("away {round}"));
    }
}

#[test]
fn gas_collecting_goes_on_identically_after_loading_loaded_or_not() {
    let mut world = sector();
    world.insert_resource(GasClouds::game());
    let ship = parked(
        &mut world,
        ShipClassId::Pelikan,
        HOME_CLOUD_POSITION + Vec3::X * 100.0,
    );
    let gas = FleetOrder::Gas {
        sector: HOME_SECTOR,
        cloud: HOME_CLOUD,
    };
    let [npc, _] = spawn_gas_collectors(&mut world);
    order(&mut world, ship, gas);
    order(&mut world, npc, gas);
    for wanted in ["out", "filling", "delivering"] {
        save_at(&mut world, wanted, 600, |world| work_step(world, ship));
    }
    load_sector(&mut world, BLUE_SECTOR);
    for round in 0..4 {
        run(&mut world, 60 * 131);
        check(&mut world, 1800, &format!("away {round}"));
    }
}

#[test]
fn queued_economy_orders_are_saved() {
    let mut world = sector();
    world.insert_resource(GasClouds::game());
    spawn_asteroid(&mut world, 0, ROCK, DEFAULT_ASTEROID_RADIUS, 200.0);
    let ships = [
        ShipClassId::Hauler,
        ShipClassId::Hauler,
        ShipClassId::Miner,
        ShipClassId::Pelikan,
    ]
    .map(|class| parked(&mut world, class, PARKED));
    let orders = [
        FleetOrder::Haul {
            sector: HOME_SECTOR,
        },
        FleetOrder::Trade {
            sector: HOME_SECTOR,
        },
        FleetOrder::Mine {
            sector: HOME_SECTOR,
            asteroid: 0,
        },
        FleetOrder::Gas {
            sector: HOME_SECTOR,
            cloud: HOME_CLOUD,
        },
    ];
    world.init_resource::<CommandQueue>();
    for (ship, order) in ships.into_iter().zip(orders) {
        let action = FleetAction::Order {
            order,
            mode: OrderMode::Replace,
        };
        world
            .resource_mut::<CommandQueue>()
            .push(SimulationCommand::Fleet { ship, action });
    }

    let temporary = tempfile::tempdir().expect("temporary directory");
    let mut store = SqlitePersistence::open(paths(temporary.path())).expect("open store");
    let mut metadata = metadata(&store);
    metadata.command_metadata = (0..orders.len())
        .map(|index| CommandMetadata::new(format!("command.{index}"), 0))
        .collect();
    let ids = registered_world(&mut world);
    store.save_m2(&world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    store.load_m2(&mut loaded, &mut loaded_ids).expect("load");
    run(&mut world, 120);
    run(&mut loaded, 120);
    assert_eq!(state(&mut loaded, &loaded_ids), state(&mut world, &ids));
    let tasks = loaded
        .query::<&ShipOrders>()
        .iter(&loaded)
        .map(|orders| orders.tasks.len())
        .sum::<usize>();
    assert_eq!(tasks, 4);
}
