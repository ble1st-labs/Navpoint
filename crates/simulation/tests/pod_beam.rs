use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const STATION: Vec3 = Vec3::new(-480.0, 0.0, 140.0);

fn world_with_station() -> (World, Entity) {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    spawn_dock(&mut world, player, DockKind::Salvage, STATION);
    (world, player)
}

fn salvage_pod_at(local: Vec3) -> Vec3 {
    let (mut world, player) = world_with_station();
    spawn_salvage_pod(&mut world, player, STATION + local);
    for _ in 0..90 * 60 {
        step(&mut world);
    }
    world.get::<SalvagePod>(player).unwrap().unit.position - STATION
}

#[test]
fn a_loose_pod_is_pulled_into_the_pod_bay_from_every_side() {
    for start in [
        Vec3::new(60.0, 0.0, -180.0),
        Vec3::new(0.0, 10.0, 150.0),
        Vec3::new(-150.0, 0.0, 10.0),
        Vec3::new(120.0, 40.0, -40.0),
        Vec3::new(0.0, 120.0, 0.0),
        Vec3::new(30.0, -150.0, -30.0),
    ] {
        let end = salvage_pod_at(start);
        assert!(end.distance(POD_SLOTS[0]) < 0.1, "{start} ended at {end}");
    }
}

#[test]
fn a_distant_pod_stays_where_it_is() {
    let start = Vec3::new(0.0, 0.0, -400.0);
    assert!(salvage_pod_at(start).distance(start) < 0.1);
}

#[test]
fn the_pod_of_an_ejected_ship_is_fetched_and_the_doors_close() {
    let (mut world, player) = world_with_station();
    let npc = spawn_stationary_target_npc(
        &mut world,
        &SCOUT_SHIP_CLASS,
        STATION + Vec3::new(200.0, 0.0, -90.0),
    );
    queue_escape_pod_ejection(&mut world, npc);
    let mut widest: f32 = 0.0;
    for _ in 0..90 * 60 {
        step(&mut world);
        widest = widest.max(world.get::<Docks>(player).unwrap().sites[0].doors[POD_DOOR]);
    }
    let end = world.get::<Position>(npc).unwrap().0 - STATION;
    assert!(end.distance(POD_SLOTS[0]) < 0.1, "{end}");
    assert_eq!(widest, 1.0);
    assert_eq!(
        world.get::<Docks>(player).unwrap().sites[0].doors[POD_DOOR],
        0.0
    );
    assert!(world.resource::<PodBeams>().0.is_empty());
}
