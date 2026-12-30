//! Station turrets: who they shoot, what stops them and what they survive.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// Far from everything of the home sector.
const AT: Vec3 = Vec3::new(3_000.0, 0.0, 3_000.0);

fn game() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    world
}

fn station(world: &mut World, kind: DockKind, at: Vec3) -> Entity {
    let entity = spawn_installation(world, kind, HOME_SECTOR, at, 0.0);
    fit_sector_bounds(world, HOME_SECTOR);
    entity
}

fn player(world: &World) -> Entity {
    world.resource::<TestSector>().player
}

/// Put the player at `at`, held still, and make it sturdy.
fn hold(world: &mut World, at: Vec3) -> Entity {
    let player = player(world);
    world.get_mut::<Position>(player).unwrap().0 = at;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    player
}

/// A hit of the player on `target`, without aiming.
fn hit(world: &mut World, target: Entity, damage: f32) {
    let owner = player(world);
    apply_volley(
        world,
        &[PendingShot {
            source: WeaponSource::Ship,
            owner,
            hardpoint_index: 0,
            target,
            weapon_id: "turret_pulse",
            weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
            damage,
            muzzle_position: Vec3::ZERO,
            direction: Vec3::NEG_Z,
        }],
    );
}

/// Run `seconds` and return the shots of stations.
fn run(world: &mut World, seconds: f32) -> Vec<PendingShot> {
    let mut shots = Vec::new();
    for _ in 0..(seconds * 60.0) as usize {
        step(world);
        for event in world.resource_mut::<CombatEvents>().drain() {
            if let CombatEvent::WeaponFired { shot } = event
                && shot.source == WeaponSource::Station
            {
                shots.push(shot);
            }
        }
    }
    shots
}

/// Run `seconds` and count the shots of ships.
fn ship_shots(world: &mut World, seconds: f32) -> usize {
    let mut shots = 0;
    for _ in 0..(seconds * 60.0) as usize {
        step(world);
        shots += world
            .resource_mut::<CombatEvents>()
            .drain()
            .filter(|event| {
                matches!(event, CombatEvent::WeaponFired { shot } if shot.source == WeaponSource::Ship)
            })
            .count();
    }
    shots
}

fn turrets(world: &World, station: Entity) -> &[Turret] {
    &world.get::<StationTurrets>(station).unwrap().0
}

fn durability(world: &World, ship: Entity) -> f32 {
    world.get::<ShipState>(ship).unwrap().hull
        + world.get::<ShieldState>(ship).map_or(0.0, |s| s.current)
}

fn full_durability(world: &World, ship: Entity) -> f32 {
    world.get::<ShipState>(ship).unwrap().hull_max
        + world.get::<ShieldState>(ship).map_or(0.0, |s| s.max)
}

#[test]
fn every_mount_carries_a_turret_that_can_see_out() {
    let mut mounts = 0;
    for kind in DockKind::ALL {
        let spec = kind.spec();
        assert_eq!(StationTurrets::new(kind).0.len(), spec.turrets.len());
        for mount in spec.turrets {
            mounts += 1;
            let muzzle = turret_muzzle(mount);
            assert!(
                !spec
                    .hull
                    .iter()
                    .any(|b| muzzle.cmpgt(b.min).all() && muzzle.cmplt(b.max).all()),
                "{kind:?} {mount:?} is buried"
            );
            let definition = turret_hardpoint(mount);
            assert_eq!(definition.local_up, mount.up());
            // Somewhere above its plane is a free line to 600 away.
            let open = (0..16).any(|turn| {
                let yaw = turn as f32 * core::f32::consts::TAU / 16.0;
                [0.0, 0.5, 1.0, 1.5].iter().any(|&pitch| {
                    let to = muzzle + turret_direction(mount, yaw, pitch) * 600.0;
                    !segment_hits_hull(spec.hull, muzzle, to)
                })
            });
            assert!(open, "{kind:?} {mount:?} sees nothing");
        }
    }
    assert!(mounts > 100);
}

#[test]
fn neutrals_and_the_player_are_left_alone() {
    let mut world = game();
    let platform = station(&mut world, DockKind::PlatformMedium, AT);
    let player = hold(&mut world, AT + Vec3::new(150.0, 60.0, 0.0));
    let neutral = spawn_stationary_target_npc(
        &mut world,
        &STANDARD_SHIP_CLASS,
        AT + Vec3::new(-150.0, 60.0, 0.0),
    );
    let before = (durability(&world, player), durability(&world, neutral));
    assert!(run(&mut world, 5.0).is_empty());
    assert!(turrets(&world, platform).iter().all(|t| t.target.is_none()));
    assert_eq!(
        (durability(&world, player), durability(&world, neutral)),
        before
    );
    assert!(hostile_stations(&mut world, player).is_empty());
}

#[test]
fn a_hit_station_turns_on_the_attacker_only() {
    let mut world = game();
    let platform = station(&mut world, DockKind::PlatformMedium, AT);
    let player = hold(&mut world, AT + Vec3::new(150.0, 60.0, 0.0));
    let neutral = spawn_stationary_target_npc(
        &mut world,
        &STANDARD_SHIP_CLASS,
        AT + Vec3::new(-150.0, 60.0, 0.0),
    );
    let before = durability(&world, player);
    hit(&mut world, platform, 18.0);
    assert!(
        world
            .resource::<CombatEvents>()
            .items
            .contains(&CombatEvent::StationHostile {
                station: platform,
                ship: player
            })
    );
    let shots = run(&mut world, 4.0);
    assert!(!shots.is_empty());
    assert!(
        shots
            .iter()
            .all(|shot| shot.owner == platform && shot.target == player)
    );
    assert!(durability(&world, player) < before);
    let state = world.get::<ShipState>(neutral).unwrap();
    assert_eq!(state.hull, state.hull_max);
    let hostile = hostile_stations(&mut world, player);
    assert_eq!(hostile.len(), 1);
    assert_eq!(hostile[0].1, DockKind::PlatformMedium);
    assert!(hostile_stations(&mut world, neutral).is_empty());
    // Turrets fire energy weapons: there is no magazine to run out of.
    assert!(
        DockKind::PlatformMedium
            .spec()
            .turrets
            .iter()
            .all(|mount| !turret_weapon(mount.size).uses_ammo())
    );
}

#[test]
fn a_marked_ship_is_shot_without_a_grievance() {
    let mut world = game();
    station(&mut world, DockKind::PlatformLight, AT);
    let npc = spawn_stationary_target_npc(
        &mut world,
        &HAULER_SHIP_CLASS,
        AT + Vec3::new(0.0, 80.0, 150.0),
    );
    world.entity_mut(npc).insert(Hostile);
    let shots = run(&mut world, 4.0);
    assert!(!shots.is_empty() && shots.iter().all(|shot| shot.target == npc));
}

#[test]
fn turrets_hold_fire_while_another_station_is_in_the_way() {
    let mut world = game();
    let platform = station(&mut world, DockKind::PlatformLight, AT);
    let player = hold(&mut world, AT + Vec3::X * 400.0);
    let wall = station(&mut world, DockKind::PlatformHeavy, AT + Vec3::X * 200.0);
    hit(&mut world, platform, 18.0);
    let frames = stations_in(&mut world, HOME_SECTOR);
    let wall_frame = frames.iter().find(|f| f.entity == wall).unwrap();
    for mount in DockKind::PlatformLight.spec().turrets {
        assert!(wall_frame.blocks(AT + turret_muzzle(mount), AT + Vec3::X * 400.0));
    }
    let shots = run(&mut world, 3.0);
    assert!(shots.iter().all(|shot| shot.owner != platform));
    assert!(turrets(&world, platform).iter().all(|t| t.target.is_none()));

    world.get_mut::<Position>(wall).unwrap().0 = AT + Vec3::Z * 2_000.0;
    assert!(run(&mut world, 3.0).iter().any(|s| s.target == player));
}

#[test]
fn the_own_hull_blocks_turrets_on_the_far_side() {
    let mut world = game();
    let platform = station(&mut world, DockKind::PlatformMedium, AT);
    let player = hold(&mut world, AT - Vec3::Y * 200.0);
    hit(&mut world, platform, 18.0);
    assert!(run(&mut world, 3.0).iter().any(|s| s.target == player));
    let spec = DockKind::PlatformMedium.spec();
    for (turret, mount) in turrets(&world, platform).iter().zip(spec.turrets) {
        if turret.target.is_some() {
            assert!(mount.up().y < 0.0, "{mount:?} shot through the hull");
        }
    }
    let frames = stations_in(&mut world, HOME_SECTOR);
    assert!(frames[0].blocks(
        AT + Vec3::Y * 100.0,
        world.get::<Position>(player).unwrap().0
    ));
}

#[test]
fn ship_guns_do_not_fire_through_a_station() {
    let mut world = game();
    let ship = player(&world);
    initialize_ship_runtime(&mut world, ship, &STANDARD_SHIP_CLASS);
    hold(&mut world, AT);
    let target = spawn_stationary_target_npc(
        &mut world,
        &STANDARD_SHIP_CLASS,
        AT - Vec3::Z * 300.0 + Vec3::Y * 1.5,
    );
    let wall = station(&mut world, DockKind::PlatformHeavy, AT - Vec3::Z * 150.0);
    arm(&mut world, ship, target);
    assert_eq!(ship_shots(&mut world, 3.0), 0);
    let untouched = durability(&world, target);
    assert_eq!(untouched, full_durability(&world, target));

    world.get_mut::<Position>(wall).unwrap().0 = AT + Vec3::Z * 2_000.0;
    assert!(ship_shots(&mut world, 3.0) > 0);
    assert!(durability(&world, target) < untouched);
}

/// Switch on and aim every weapon of `ship` at `target`.
fn arm(world: &mut World, ship: Entity, target: Entity) {
    let mut inventory = world.get::<ModuleInventory>(ship).unwrap().clone();
    for hardpoint in &mut inventory.hardpoints {
        hardpoint.target = Some(target);
        hardpoint.enabled = true;
        hardpoint.triggered = true;
    }
    for module in &mut inventory.modules {
        module.active = true;
    }
    world.entity_mut(ship).insert(inventory);
}

#[test]
fn ship_guns_damage_a_station_and_its_wreck_falls_silent() {
    let mut world = game();
    let ship = player(&world);
    initialize_ship_runtime(&mut world, ship, &STANDARD_SHIP_CLASS);
    let platform = station(&mut world, DockKind::PlatformLight, AT);
    hold(&mut world, AT + Vec3::Z * 250.0);
    arm(&mut world, ship, platform);
    let shots = run(&mut world, 4.0);
    let hull = world.get::<StationHull>(platform).unwrap().hull;
    assert!(hull < installation_hull_max(DockKind::PlatformLight));
    assert!(!shots.is_empty(), "the platform answers");

    hit(&mut world, platform, 10_000.0);
    assert_eq!(world.get::<StationHull>(platform).unwrap().hull, 0.0);
    assert!(run(&mut world, 3.0).is_empty());
    assert!(world.get_entity(platform).is_ok(), "the wreck stays");
    assert!(hostile_stations(&mut world, ship).is_empty());
}

#[test]
fn a_grievance_fades_and_the_turrets_fall_silent() {
    let mut world = game();
    let platform = station(&mut world, DockKind::PlatformLight, AT);
    let player = hold(&mut world, AT + Vec3::new(0.0, 100.0, 150.0));
    hit(&mut world, platform, 18.0);
    assert!(!run(&mut world, 3.0).is_empty());
    hold(&mut world, AT + Vec3::X * 2_000.0);
    run(&mut world, GRIEVANCE_SECONDS - 4.0);
    assert!(!hostile_stations(&mut world, player).is_empty());
    run(&mut world, 2.0);
    assert!(hostile_stations(&mut world, player).is_empty());
    hold(&mut world, AT + Vec3::new(0.0, 100.0, 150.0));
    assert!(run(&mut world, 3.0).is_empty());
}

#[test]
fn an_inactive_sector_keeps_the_grudge_but_does_not_fire() {
    let mut world = game();
    let platform = station(&mut world, DockKind::PlatformLight, AT);
    let player = hold(&mut world, AT + Vec3::new(0.0, 100.0, 150.0));
    hit(&mut world, platform, 18.0);
    load_sector(&mut world, BLUE_SECTOR);
    hold(&mut world, AT + Vec3::new(0.0, 100.0, 150.0));
    assert!(run(&mut world, 5.0).is_empty());
    let left = world.get::<Grievances>(platform).unwrap().0[0].seconds;
    assert!((left - (GRIEVANCE_SECONDS - 5.0)).abs() < 0.1, "{left}");
    load_sector(&mut world, HOME_SECTOR);
    hold(&mut world, AT + Vec3::new(0.0, 100.0, 150.0));
    assert!(run(&mut world, 3.0).iter().any(|s| s.target == player));
}

#[test]
fn a_full_home_sector_stays_at_peace() {
    let mut world = game();
    for (index, kind) in DockKind::ALL.into_iter().skip(1).enumerate() {
        let angle = index as f32 * 0.26;
        station(
            &mut world,
            kind,
            Vec3::new(angle.sin(), 0.0, -angle.cos()) * (900.0 + 60.0 * index as f32),
        );
    }
    let npcs = world.resource::<TestSector>().npcs.clone();
    assert!(run(&mut world, 10.0).is_empty());
    assert!(npcs.iter().all(|&npc| {
        world.get_entity(npc).is_err() || world.get::<EscapePodEjected>(npc).is_none()
    }));
}
