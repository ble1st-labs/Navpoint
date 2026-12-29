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

/// No beam of this tick leads through the station or its closed bay.
fn assert_beams_clear(world: &World, player: Entity) {
    let doors = world.get::<Docks>(player).unwrap().sites[0].doors[POD_DOOR];
    // Just inside the mouth plane, where the leaves are.
    let leaves = LocalAabb::new(
        Vec3::new(-10.3, -15.9, -106.2),
        Vec3::new(10.3, -0.1, -105.8),
    );
    for hold in &world.resource::<TractorHolds>().0 {
        for beam in hold.beams {
            let (from, to) = (beam.from - STATION, beam.to - STATION);
            let crossed =
                DockKind::Salvage.spec().hull.iter().find(|b| {
                    segment_hits_box(from, to, LocalAabb::new(b.min + 0.01, b.max - 0.01))
                });
            assert!(crossed.is_none(), "beam {from} -> {to} crosses {crossed:?}");
            assert!(
                doors >= 1.0 || !segment_hits_box(from, to, leaves),
                "beam {from} -> {to} crosses the closed bay"
            );
        }
    }
}

fn salvage_pod_at(local: Vec3) -> Vec3 {
    let (mut world, player) = world_with_station();
    spawn_salvage_pod(&mut world, player, STATION + local);
    let mut before = STATION + local;
    for _ in 0..90 * 60 {
        step(&mut world);
        assert_beams_clear(&world, player);
        // It only moves while four beams hold it.
        let now = world.get::<SalvagePod>(player).unwrap().unit.position;
        if now.distance(before) > 1e-3 && now.distance(STATION + POD_SLOTS[0]) > 0.06 {
            assert_eq!(world.resource::<TractorHolds>().0.len(), 1, "at {now}");
        }
        before = now;
        if now.distance(STATION + POD_SLOTS[0]) < 0.05 {
            break;
        }
    }
    before - STATION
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
        Vec3::new(0.0, -5.0, -200.0),
        Vec3::new(-90.0, -60.0, 100.0),
        Vec3::new(200.0, 0.0, 80.0),
        Vec3::new(-200.0, 80.0, -100.0),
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
    assert!(world.resource::<TractorHolds>().0.is_empty());
}
