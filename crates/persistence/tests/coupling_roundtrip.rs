//! A pair of ships is saved with its coupling, mid-manoeuvre or mated, and so
//! are the commands that are still queued.

mod common;

use bevy_ecs::prelude::{Entity, World};
use bevy_math::Vec3;
use navpoint_persistence::{CommandMetadata, SaveMetadata, SqlitePersistence, StableIdRegistry};
use navpoint_simulation::{
    CombatEvents, CommandQueue, CommandResults, Coupling, CouplingPhase, CouplingPort, Position,
    SimulationCommand, SimulationEvents, TestSector, Velocity, coupled_pose, release_coupling,
    request_coupling, spawn_test_sector, step,
};

use common::{paths, registered_world};

fn drain(world: &mut World) {
    world.resource_mut::<CommandResults>().items.clear();
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().items.clear();
}

/// The player ship beside a computer ship which it is asked to couple with.
fn approaching() -> (World, Entity, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let (player, host) = (sector.player, sector.npcs[0]);
    let at = world.get::<Position>(host).unwrap().0;
    world.get_mut::<Position>(player).unwrap().0 = at + Vec3::new(50.0, 4.0, 10.0);
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    request_coupling(&mut world, player, host).unwrap();
    (world, player, host)
}

fn reload(world: &mut World) -> World {
    let ids = registered_world(world);
    drain(world);
    let temporary = tempfile::tempdir().expect("temporary directory");
    let paths = paths(temporary.path());
    let mut store = SqlitePersistence::open(paths.clone()).expect("open store");
    let mut metadata = SaveMetadata::new(
        "save.slot.coupling",
        "world.local",
        "sector.main",
        1,
        "0.1.0",
        store.content_manifest(),
    );
    metadata.command_metadata = (0..world.resource::<CommandQueue>().commands.len())
        .map(|index| CommandMetadata::new(format!("command.{index}"), index as u64))
        .collect();
    store.save_m2(world, &ids, &metadata).expect("save");
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    SqlitePersistence::open(paths)
        .expect("reopen")
        .load_m2(&mut loaded, &mut loaded_ids)
        .expect("load");
    loaded
}

/// Coupling of both ships and where they are.
fn pair(world: &World, player: Entity, host: Entity) -> [(Coupling, Vec3); 2] {
    [(player, host), (host, player)].map(|(ship, partner)| {
        let mut coupling = *world.get::<Coupling>(ship).expect("coupled");
        assert_eq!(coupling.partner, partner);
        coupling.partner = Entity::PLACEHOLDER;
        (coupling, world.get::<Position>(ship).unwrap().0)
    })
}

#[test]
fn a_manoeuvre_goes_on_after_loading_and_a_mated_pair_stays_mated() {
    let (mut world, player, host) = approaching();
    for _ in 0..90 {
        step(&mut world);
    }
    assert_eq!(
        world.get::<Coupling>(player).unwrap().phase,
        CouplingPhase::Approach
    );
    let mut loaded = reload(&mut world);
    let sector = loaded.resource::<TestSector>().clone();
    let (there, partner) = (sector.player, sector.npcs[0]);
    assert_eq!(
        pair(&loaded, there, partner),
        pair(&world, player, host),
        "saved mid-approach"
    );

    for _ in 0..30 * 60 {
        step(&mut loaded);
    }
    assert_eq!(
        loaded.get::<Coupling>(there).unwrap().phase,
        CouplingPhase::Coupled
    );

    let mated = pair(&loaded, there, partner);
    let mut again = reload(&mut loaded);
    let sector = again.resource::<TestSector>().clone();
    let (there, partner) = (sector.player, sector.npcs[0]);
    assert_eq!(pair(&again, there, partner), mated, "saved mated");
    for _ in 0..60 {
        step(&mut again);
    }
    assert_eq!(pair(&again, there, partner), mated);
}

#[test]
fn queued_coupling_commands_are_saved() {
    let (mut world, player, host) = approaching();
    let queue = [
        SimulationCommand::Uncouple { ship: player },
        SimulationCommand::Couple {
            ship: player,
            partner: host,
        },
    ];
    for command in queue {
        world.resource_mut::<CommandQueue>().push(command);
    }
    let loaded = reload(&mut world);
    let sector = loaded.resource::<TestSector>().clone();
    let (ship, partner) = (sector.player, sector.npcs[0]);
    assert_eq!(
        Vec::from_iter(loaded.resource::<CommandQueue>().commands.clone()),
        [
            SimulationCommand::Uncouple { ship },
            SimulationCommand::Couple { ship, partner },
        ]
    );
}

/// Step until the ship is in `phase` (`None`: free), then `ticks` further.
fn advance(world: &mut World, ship: Entity, phase: Option<CouplingPhase>, ticks: u32) {
    for _ in 0..60 * 60 {
        if world.get::<Coupling>(ship).map(|coupling| coupling.phase) == phase {
            for _ in 0..ticks {
                step(world);
            }
            assert_eq!(
                world.get::<Coupling>(ship).map(|coupling| coupling.phase),
                phase
            );
            return;
        }
        step(world);
    }
    panic!("never reached {phase:?}: {:?}", world.get::<Coupling>(ship));
}

fn pair_of(world: &World) -> (Entity, Entity) {
    let sector = world.resource::<TestSector>();
    (sector.player, sector.npcs[0])
}

/// Saved and loaded in the middle of every phase, the manoeuvre ends where it
/// would have without.
#[test]
fn every_phase_of_a_nose_first_coupling_survives_saving() {
    use CouplingPhase::*;
    let run = |save: bool| {
        let (mut world, mut player, mut host) = approaching();
        assert_eq!(
            world.get::<Coupling>(player).unwrap().port,
            CouplingPort::Bow
        );
        for (phase, ticks) in [
            (Some(Approach), 40),
            (Some(Entering), 20),
            (Some(Bridging), 30),
            (Some(Coupled), 30),
            (Some(Retracting), 30),
            (Some(Departing), 40),
        ] {
            if phase == Some(Retracting) {
                assert!(release_coupling(&mut world, player));
            }
            advance(&mut world, player, phase, ticks);
            if save {
                let before = pair(&world, player, host);
                world = reload(&mut world);
                (player, host) = pair_of(&world);
                assert_eq!(pair(&world, player, host), before, "{phase:?}");
            }
        }
        advance(&mut world, player, None, 0);
        assert!(world.get::<Coupling>(host).is_none());
        world.get::<Position>(player).unwrap().0
    };
    assert!(run(true).distance(run(false)) < 0.01);
}

/// A save from before the nose first rule holds an S ship flank to flank; it
/// stays that way until it is released.
#[test]
fn an_old_flank_to_flank_pair_loads_and_parts() {
    use CouplingPhase::*;
    for saved in [Entering, Coupled] {
        let (mut world, player, host) = approaching();
        for (ship, phase) in [(player, saved), (host, Holding)] {
            let mut coupling = world.get_mut::<Coupling>(ship).unwrap();
            coupling.phase = phase;
            coupling.port = CouplingPort::Airlock(usize::from(ship == player));
        }
        let mut loaded = reload(&mut world);
        let (player, host) = pair_of(&loaded);
        for ship in [player, host] {
            assert!(matches!(
                loaded.get::<Coupling>(ship).unwrap().port,
                CouplingPort::Airlock(_)
            ));
        }
        advance(&mut loaded, player, Some(Coupled), 30);
        let at = coupled_pose(&loaded, player).unwrap().0;
        assert!(loaded.get::<Position>(player).unwrap().0.distance(at) < 0.01);
        assert!(release_coupling(&mut loaded, player));
        advance(&mut loaded, player, Some(Retracting), 30);
        advance(&mut loaded, player, None, 0);
        assert!(loaded.get::<Coupling>(host).is_none());
    }
}
