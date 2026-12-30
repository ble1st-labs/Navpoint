//! Projectiles, mines, point defense, decoys, weapon effects, mining beams on
//! weapon mounts and the four turret modes (`docs/universal-loadouts.md`
//! §4.5).
//!
//! The dorsal turret does not fire below its deck, so targets of turrets sit
//! above the ship.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// The standard mounts on a hull that generates nothing.
static UNPOWERED_CLASS: ShipClassDefinition = ShipClassDefinition {
    id: ShipClassId::Standard,
    name: "unpowered",
    hull_max: 500.0,
    mass_dry: 1_000.0,
    reference_mass: 1_000.0,
    cargo_capacity: CargoCapacity {
        volume: 100.0,
        mass: 100.0,
    },
    energy_capacity: 100.0,
    energy_production: 0.0,
    flight: FlightDefinition::STANDARD,
    engine_definition: EngineDefinition {
        idle_demand: 0.0,
        thrust_demand: 0.0,
        maneuver_demand: 0.0,
    },
    shield: ShieldDefinition::NONE,
    self_occlusion_boxes: &[],
    hardpoint_definitions: STANDARD_HARDPOINTS,
    internal_slots: STANDARD_INTERNAL_SLOTS,
    standard_loadout: &[],
};

/// The player alone at the origin, nose along -Z, in an emptied test sector.
fn fixture(mounts: &[(usize, &str)]) -> (World, Entity) {
    fixture_of(None, mounts)
}

/// The same with the player in the hull of `class`, its mounts emptied.
fn fixture_of(
    class: Option<&'static ShipClassDefinition>,
    mounts: &[(usize, &str)],
) -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    let station = sector.stations[0];
    let position = world.get::<Position>(station).unwrap().0;
    world.get_mut::<Position>(player).unwrap().0 = position;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(&mut world);
    assert!(world.get::<DockedTo>(player).is_some());
    *world.resource_mut::<ControlInput>() = ControlInput::default();
    if let Some(class) = class {
        initialize_ship_runtime(&mut world, player, class);
    }
    for &(index, id) in mounts {
        swap_weapon(&mut world, player, index, Some(module(id))).unwrap();
    }
    world.entity_mut(player).remove::<DockedTo>();
    for entity in sector.npcs.iter().chain(&sector.stations) {
        world.despawn(*entity);
    }
    {
        let mut live = world.resource_mut::<TestSector>();
        live.npcs.clear();
        live.stations.clear();
    }
    world.insert_resource(SectorRegistry {
        ships: vec![player],
        ..Default::default()
    });
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    world.resource_mut::<SimulationEvents>().items.clear();
    world.resource_mut::<CombatEvents>().clear();
    for &(index, _) in mounts {
        ready(&mut world, player, index);
    }
    (world, player)
}

fn weapon(id: &str) -> &'static WeaponDefinition {
    weapon_by_id(id).unwrap_or_else(|| panic!("unknown weapon {id}"))
}

fn module(id: &str) -> &'static ModuleDefinition {
    weapon_module_for(id).unwrap_or_else(|| panic!("no module for {id}"))
}

/// Switch a mount on, fill its magazine and charge it.
fn ready(world: &mut World, ship: Entity, index: usize) {
    let instance = mounted(world, ship, index).module_instance_id.unwrap();
    set_module_active(world, ship, instance, true).unwrap();
    let definition = world
        .get::<ModuleInventory>(ship)
        .unwrap()
        .module(instance)
        .unwrap()
        .definition
        .weapon
        .unwrap();
    let mut inventory = world.get_mut::<ModuleInventory>(ship).unwrap();
    let hardpoint = &mut inventory.hardpoints[index];
    hardpoint.enabled = true;
    hardpoint.ammo = definition.ammo_capacity;
    hardpoint.charge = definition.required_charge_energy();
}

fn mounted(world: &World, ship: Entity, index: usize) -> &HardpointInstance {
    &world.get::<ModuleInventory>(ship).unwrap().hardpoints[index]
}

fn order(world: &mut World, ship: Entity, index: usize, target: Option<Entity>) {
    assign_target(world, ship, index, target).unwrap();
    set_weapon_triggered(world, ship, index, true).unwrap();
}

fn cease(world: &mut World, ship: Entity, index: usize) {
    set_weapon_triggered(world, ship, index, false).unwrap();
}

/// A resting NPC without a shield, so damage lands on the hull alone.
fn dummy(world: &mut World, position: Vec3) -> Entity {
    let npc = spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, position);
    world.entity_mut(npc).remove::<ShieldState>();
    npc
}

fn lost(world: &World, ship: Entity) -> f32 {
    let state = world.get::<ShipState>(ship).unwrap();
    state.hull_max - state.hull
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        step(world);
    }
}

fn projectiles(world: &mut World) -> Vec<Projectile> {
    let mut found = world
        .query::<&Projectile>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    found.sort_by_key(|projectile| projectile.id);
    found
}

/// A state of the hit chance whose next draws all hit any ship.
fn sure_hits() -> HitRandom {
    (0..)
        .map(|state| HitRandom { state })
        .find(|random| {
            let mut probe = *random;
            (0..16).all(|_| probe.draw() < 0.75)
        })
        .unwrap()
}

fn count(world: &World, wanted: impl Fn(&CombatEvent) -> bool) -> usize {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| wanted(event))
        .count()
}

fn fired(world: &World) -> usize {
    count(world, |e| matches!(e, CombatEvent::WeaponFired { .. }))
}

fn shot(world: &World, owner: Entity, target: Entity, id: &str) -> PendingShot {
    let weapon = weapon(id);
    PendingShot {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 0,
        target,
        weapon_id: weapon.id,
        weapon,
        damage: weapon.damage,
        muzzle_position: world.get::<Position>(owner).unwrap().0,
        direction: Vec3::NEG_Z,
    }
}

/// An NPC with a homing missile ready, aimed at the player from `distance`
/// ahead.  Returns it after its one shot has left.
fn incoming(world: &mut World, player: Entity, id: &str, distance: f32) -> Entity {
    let npc = dummy(world, Vec3::new(0.0, 0.0, -distance));
    // Nose towards the player, so the launcher can point there.
    *world.get_mut::<Heading>(npc).unwrap() = Heading::new(core::f32::consts::PI, 0.0);
    let mut shot = shot(world, npc, player, id);
    shot.direction = Vec3::Z;
    resolve_volley(world, &[shot]);
    npc
}

fn hull_of(world: &World, ship: Entity) -> (f32, f32) {
    (
        world.get::<ShipState>(ship).unwrap().hull,
        world.get::<ShieldState>(ship).unwrap().current,
    )
}

#[test]
fn a_rail_slug_takes_its_time_and_only_then_hits() {
    let (mut world, player) = fixture(&[(0, "weapon.railgun.base.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -600.0));
    order(&mut world, player, 0, Some(target));
    step(&mut world);
    cease(&mut world, player, 0);
    assert_eq!(fired(&world), 1);
    assert_eq!(lost(&world, target), 0.0);
    let slug = projectiles(&mut world)[0].clone();
    assert_eq!(slug.kind, ProjectileKind::Slug);
    assert_eq!(slug.weapon_id(), "weapon.railgun.base.s");
    // 2500 u/s cover 600 units in about a quarter second.
    run(&mut world, 0.15);
    assert_eq!(lost(&world, target), 0.0);
    run(&mut world, 0.15);
    assert!((lost(&world, target) - 55.0 * 1.25).abs() < 1e-2);
    assert!(projectiles(&mut world).is_empty());
    assert_eq!(
        count(&world, |e| matches!(
            e,
            CombatEvent::ProjectileImpact { .. }
        )),
        1
    );
}

#[test]
fn a_rail_slug_leads_a_moving_target() {
    let point = intercept_point(
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, -100.0),
        Vec3::new(50.0, 0.0, 0.0),
        100.0,
    );
    // Both arrive at the same time.
    assert!(point.x > 0.0);
    assert!((point.length() / 100.0 - point.x / 50.0).abs() < 1e-3);
    let caught = Vec3::new(0.0, 0.0, -100.0);
    assert_eq!(
        intercept_point(Vec3::ZERO, caught, Vec3::new(0.0, 0.0, -500.0), 100.0),
        caught
    );
}

#[test]
fn a_penetrator_goes_through_one_ship_at_half_strength() {
    let (mut world, player) = fixture(&[(0, "weapon.railgun.penetrator.s")]);
    let front = dummy(&mut world, Vec3::new(0.0, -0.5, -200.0));
    let back = dummy(&mut world, Vec3::new(0.0, -0.5, -300.0));
    let third = dummy(&mut world, Vec3::new(0.0, -0.5, -400.0));
    order(&mut world, player, 0, Some(front));
    step(&mut world);
    cease(&mut world, player, 0);
    run(&mut world, 0.6);
    assert!((lost(&world, front) - 47.0 * 1.25).abs() < 1e-2);
    assert!((lost(&world, back) - 47.0 * 0.5 * 1.25).abs() < 1e-2);
    assert_eq!(lost(&world, third), 0.0);
}

#[test]
fn rock_and_hull_stop_what_flies() {
    let (mut world, player) = fixture(&[(1, "weapon.missile.base.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -600.0));
    order(&mut world, player, 1, Some(target));
    step(&mut world);
    cease(&mut world, player, 1);
    spawn_asteroid(&mut world, 7, Vec3::new(0.0, 0.0, -300.0), 60.0, 10.0);
    run(&mut world, 2.0);
    assert!(projectiles(&mut world).is_empty());
    assert_eq!(lost(&world, target), 0.0);
}

#[test]
fn a_swarm_leaves_as_many_rockets_that_share_the_damage() {
    let (mut world, player) = fixture(&[(0, "weapon.swarm.base.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -300.0));
    order(&mut world, player, 0, Some(target));
    step(&mut world);
    cease(&mut world, player, 0);
    let rockets = projectiles(&mut world);
    assert_eq!(rockets.len(), 6);
    assert!(
        rockets
            .iter()
            .all(|r| r.kind == ProjectileKind::SwarmRocket)
    );
    assert_eq!(mounted(&world, player, 0).ammo, 9, "one salvo is one round");
    run(&mut world, 2.0);
    assert!(
        (lost(&world, target) - 36.0).abs() < 1e-2,
        "{}",
        lost(&world, target)
    );
}

#[test]
fn an_area_warhead_hurts_everything_around_it() {
    let (mut world, player) = fixture(&[(0, "weapon.swarm.area.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -300.0));
    let neighbour = dummy(&mut world, Vec3::new(30.0, 0.0, -300.0));
    let far = dummy(&mut world, Vec3::new(200.0, 0.0, -300.0));
    order(&mut world, player, 0, Some(target));
    step(&mut world);
    cease(&mut world, player, 0);
    run(&mut world, 2.0);
    assert!(lost(&world, target) > 0.0);
    assert!(lost(&world, neighbour) > 0.0);
    assert_eq!(lost(&world, far), 0.0);
}

#[test]
fn a_homing_missile_follows_its_target() {
    let (mut world, player) = fixture(&[(0, "weapon.missile.tracker.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -500.0));
    order(&mut world, player, 0, Some(target));
    step(&mut world);
    cease(&mut world, player, 0);
    world.get_mut::<Position>(target).unwrap().0 = Vec3::new(120.0, 40.0, -450.0);
    run(&mut world, 2.5);
    assert!((lost(&world, target) - 26.0).abs() < 1e-2);
}

#[test]
fn decoys_draw_homing_projectiles_off() {
    let (mut world, player) = fixture(&[]);
    incoming(&mut world, player, "weapon.missile.base.s", 800.0);
    let before = hull_of(&world, player);
    assert!(launch_decoys(&mut world, player).unwrap() > 0);
    run(&mut world, 3.0);
    assert_eq!(hull_of(&world, player), before);
    assert_eq!(
        count(&world, |e| matches!(
            e,
            CombatEvent::ProjectileDecoyed { .. }
        )),
        1
    );
}

#[test]
fn a_hardened_missile_ignores_every_second_salvo() {
    let (mut world, player) = fixture(&[]);
    incoming(&mut world, player, "weapon.missile.hardened.s", 450.0);
    let decoy_targets = |world: &mut World| {
        let target = projectiles(world)[0].target.unwrap();
        world.get::<Decoy>(target).is_some()
    };
    launch_decoys(&mut world, player).unwrap();
    step(&mut world);
    assert!(!decoy_targets(&mut world), "the first salvo is ignored");
    world
        .get_mut::<ShipEquipment>(player)
        .unwrap()
        .decoy_cooldown = 0.0;
    launch_decoys(&mut world, player).unwrap();
    step(&mut world);
    assert!(decoy_targets(&mut world), "the second one works");
}

#[test]
fn a_missile_without_decoys_arrives() {
    let (mut world, player) = fixture(&[]);
    let before = hull_of(&world, player);
    incoming(&mut world, player, "weapon.missile.base.s", 400.0);
    run(&mut world, 1.5);
    assert_ne!(hull_of(&world, player), before);
}

#[test]
fn point_defense_shoots_missiles_and_leaves_ships_alone() {
    let (mut world, player) = fixture(&[(2, "weapon.point_defense.base.m")]);
    // A ship within reach of point defense is no target for it.
    let near = dummy(&mut world, Vec3::new(0.0, 60.0, -100.0));
    order(&mut world, player, 2, Some(near));
    run(&mut world, 1.0);
    assert_eq!(lost(&world, near), 0.0);
    assert_eq!(fired(&world), 0);

    let before = hull_of(&world, player);
    // From the side and a little above, clear of the bridge.
    let npc = dummy(&mut world, Vec3::new(600.0, 100.0, 0.0));
    *world.get_mut::<Heading>(npc).unwrap() = Heading::new(core::f32::consts::FRAC_PI_2, 0.0);
    let shot = shot(&world, npc, player, "weapon.torpedo.base.l");
    resolve_volley(&mut world, &[shot]);
    // Switched off turrets do not switch off point defense.
    assert!(set_turret_mode(&mut world, player, TurretMode::Off));
    run(&mut world, 5.0);
    assert_eq!(hull_of(&world, player), before);
    assert!(projectiles(&mut world).is_empty());
    assert_eq!(
        count(&world, |e| matches!(
            e,
            CombatEvent::ProjectileIntercepted { .. }
        )),
        1
    );
    assert!(
        count(&world, |e| matches!(
            e,
            CombatEvent::PointDefenseFired { .. }
        )) >= 2
    );
}

#[test]
fn point_defense_of_scout_and_standard_fires_low_ahead_and_abeam() {
    for (class, mount) in [(&SCOUT_SHIP_CLASS, 1), (&STANDARD_SHIP_CLASS, 2)] {
        for from in [Vec3::NEG_Z, Vec3::NEG_X, Vec3::X] {
            let (mut world, player) =
                fixture_of(Some(class), &[(mount, "weapon.point_defense.base.s")]);
            // The geometry is under test, not the time to swing around.
            world.get_mut::<ModuleInventory>(player).unwrap().hardpoints[mount].aim_direction =
                from;
            // About four degrees above the mount while the missile closes.
            let npc = dummy(&mut world, from * 400.0 + Vec3::Y * 30.0);
            let yaw = if from == Vec3::NEG_Z {
                core::f32::consts::PI
            } else {
                core::f32::consts::FRAC_PI_2 * from.x
            };
            *world.get_mut::<Heading>(npc).unwrap() = Heading::new(yaw, 0.0);
            let mut salvo = shot(&world, npc, player, "weapon.missile.base.m");
            salvo.direction = -from;
            resolve_volley(&mut world, &[salvo]);
            let mut lowest = f32::MAX;
            for _ in 0..240 {
                step(&mut world);
                for event in &world.resource::<CombatEvents>().items {
                    if let CombatEvent::PointDefenseFired { from, to, .. } = event {
                        let ray = *to - *from;
                        lowest = lowest.min((ray.y / ray.length()).asin().to_degrees());
                    }
                }
            }
            assert!(
                lowest < 5.0,
                "{:?} towards {from}: lowest shot {lowest} degrees",
                class.id
            );
        }
    }
}

#[test]
fn a_dense_swarm_is_harder_to_shoot_down() {
    let hits = |id: &str| {
        let (mut world, player) = fixture(&[]);
        incoming(&mut world, player, id, 600.0);
        let rocket = projectiles(&mut world)[0].clone();
        rocket.hitpoints / weapon("weapon.point_defense.base.s").damage
    };
    assert!(hits("weapon.swarm.base.s") <= 1.0);
    assert!(hits("weapon.swarm.dense.s") > 1.0);
}

#[test]
fn flak_reaches_every_rocket_around_the_one_it_aims_at() {
    let (mut world, player) = fixture(&[(2, "weapon.point_defense.flak.m")]);
    let npc = dummy(&mut world, Vec3::new(0.0, 90.0, -150.0));
    *world.get_mut::<Heading>(npc).unwrap() = Heading::new(core::f32::consts::PI, 0.0);
    let salvo = shot(&world, npc, player, "weapon.swarm.base.s");
    resolve_volley(&mut world, &[salvo]);
    run(&mut world, 1.0);
    let shots = count(&world, |e| {
        matches!(e, CombatEvent::PointDefenseFired { .. })
    });
    let down = count(&world, |e| {
        matches!(e, CombatEvent::ProjectileIntercepted { .. })
    });
    assert_eq!((shots, down), (1, 6));
}

#[test]
fn a_mine_is_laid_astern_without_a_target() {
    let (mut world, player) = fixture(&[(0, "weapon.mine.base.s")]);
    set_weapon_triggered(&mut world, player, 0, true).unwrap();
    step(&mut world);
    cease(&mut world, player, 0);
    let mine = projectiles(&mut world)[0].clone();
    assert_eq!(mine.kind, ProjectileKind::Mine);
    assert!(mine.position.z > 8.0 && mine.target.is_none());
    assert_eq!(mounted(&world, player, 0).ammo, 9);
    assert_eq!(
        count(&world, |e| matches!(e, CombatEvent::MineLaid { .. })),
        1
    );
    // Its own ship does not set it off.
    run(&mut world, 2.0);
    assert_eq!(projectiles(&mut world).len(), 1);

    let victim = dummy(&mut world, mine.position + Vec3::X * 20.0);
    step(&mut world);
    assert!((lost(&world, victim) - 40.0).abs() < 1e-2);
    assert!(projectiles(&mut world).is_empty());
}

#[test]
fn an_untouched_mine_expires() {
    let (mut world, player) = fixture(&[(0, "weapon.mine.base.s")]);
    set_weapon_triggered(&mut world, player, 0, true).unwrap();
    step(&mut world);
    cease(&mut world, player, 0);
    run(&mut world, MINE_LIFETIME_SECONDS + 0.5);
    assert!(projectiles(&mut world).is_empty());
}

/// Lay one mine of `id` and return the world with it.
fn mined(id: &str) -> (World, Entity, Vec3) {
    let (mut world, player) = fixture(&[(0, id)]);
    set_weapon_triggered(&mut world, player, 0, true).unwrap();
    step(&mut world);
    cease(&mut world, player, 0);
    let position = projectiles(&mut world)[0].position;
    (world, player, position)
}

#[test]
fn a_proximity_mine_takes_everything_in_its_radius() {
    let (mut world, _, mine) = mined("weapon.mine.proximity.s");
    let near = dummy(&mut world, mine + Vec3::X * 65.0);
    let second = dummy(&mut world, mine - Vec3::X * 66.0);
    step(&mut world);
    assert!((lost(&world, near) - 28.0).abs() < 1e-2);
    assert!((lost(&world, second) - 28.0).abs() < 1e-2);
}

#[test]
fn a_sticky_mine_halves_the_speed_for_five_seconds() {
    let (mut world, player, mine) = mined("weapon.mine.sticky.s");
    let victim = dummy(&mut world, mine + Vec3::X * 10.0);
    step(&mut world);
    assert_eq!(speed_factor(&world, victim), 0.5);
    run(&mut world, 4.8);
    assert_eq!(speed_factor(&world, victim), 0.5);
    run(&mut world, 0.4);
    assert_eq!(speed_factor(&world, victim), 1.0);

    // The player at full thrust reaches half the usual speed; the victim must
    // not stand in the way.
    world.get_mut::<Position>(victim).unwrap().0 = Vec3::new(0.0, 500.0, 500.0);
    apply_effect(
        &mut world,
        player,
        WeaponEffect::Slow {
            speed_factor: 0.5,
            seconds: 5.0,
        },
    );
    world.resource_mut::<ControlInput>().throttle = 1.0;
    // Back to the middle now and then: the sector ends 600 units out.
    let speed_after = |world: &mut World, seconds: f32| {
        world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
        run(world, seconds);
        world.get::<Velocity>(player).unwrap().0.length()
    };
    let slowed = speed_after(&mut world, 1.5);
    speed_after(&mut world, 1.5);
    speed_after(&mut world, 1.5);
    let free = speed_after(&mut world, 1.5);
    assert!((slowed - free * 0.5).abs() < 1.0, "{slowed} {free}");
}

#[test]
fn a_lure_mine_looks_like_cargo_to_others() {
    let (mut world, player, _) = mined("weapon.mine.lure.s");
    let mine = projectiles(&mut world)[0].clone();
    let other = dummy(&mut world, Vec3::new(400.0, 0.0, 0.0));
    assert!(mine.appears_as_cargo(other) && !mine.appears_as_cargo(player));
    assert!(!threatens(&world, other, &mine));
}

#[test]
fn an_overloader_drops_the_own_shield_for_three_seconds() {
    let (mut world, player) = fixture(&[(0, "weapon.heavy_laser.overload.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -300.0));
    order(&mut world, player, 0, Some(target));
    step(&mut world);
    cease(&mut world, player, 0);
    assert!(shield_is_off(&world, player));
    let (hull, shield) = hull_of(&world, player);
    let hit = shot(&world, target, player, "fixed_pulse");
    apply_volley(&mut world, &[hit]);
    let (after, untouched) = hull_of(&world, player);
    assert!(after < hull, "the hit goes to the hull");
    assert_eq!(untouched, shield);
    run(&mut world, 3.0);
    assert!(!shield_is_off(&world, player));
}

#[test]
fn an_emp_torpedo_kills_turrets_and_drive() {
    let (mut world, player) = fixture(&[(2, "turret_pulse")]);
    let enemy = dummy(&mut world, Vec3::new(0.0, 60.0, -150.0));
    world.entity_mut(enemy).insert(Hostile);
    set_turret_mode(&mut world, player, TurretMode::FireAtWill);
    let torpedo = shot(&world, enemy, player, "weapon.torpedo.emp.l");
    apply_volley(&mut world, &[torpedo]);
    world.resource_mut::<CombatEvents>().clear();
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::X * 40.0;
    world.resource_mut::<ControlInput>().throttle = 1.0;
    run(&mut world, 4.5);
    assert_eq!(fired(&world), 0);
    assert_eq!(world.get::<Velocity>(player).unwrap().0, Vec3::X * 40.0);
    run(&mut world, 1.0);
    world.resource_mut::<ControlInput>().throttle = 0.0;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    run(&mut world, 2.0);
    assert!(!turrets_are_off(&world, player) && !drive_is_off(&world, player));
    assert!(fired(&world) > 0);
}

#[test]
fn a_stunner_stops_the_drive_of_an_npc() {
    let (mut world, player) = fixture(&[]);
    let npc = dummy(&mut world, Vec3::new(0.0, 0.0, -100.0));
    world.get_mut::<NpcShip>(npc).unwrap().waypoints = [Vec3::new(300.0, 0.0, -100.0); 2];
    let stun = shot(&world, player, npc, "weapon.defense_pulse.stunner.m");
    apply_volley(&mut world, &[stun]);
    let before = world.get::<Position>(npc).unwrap().0;
    run(&mut world, 2.8);
    assert_eq!(world.get::<Position>(npc).unwrap().0, before);
    run(&mut world, 1.0);
    assert_ne!(world.get::<Position>(npc).unwrap().0, before);
}

#[test]
fn a_cutter_burns_for_a_second_and_a_half() {
    let (mut world, player) = fixture(&[(0, "weapon.heavy_laser.cutter.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -200.0));
    order(&mut world, player, 0, Some(target));
    step(&mut world);
    cease(&mut world, player, 0);
    run(&mut world, 0.7);
    let halfway = lost(&world, target);
    assert!(halfway > 0.0 && halfway < 42.0 * 0.8);
    assert!(world.get::<SustainedBeams>(player).is_some());
    run(&mut world, 1.0);
    assert!((lost(&world, target) - 42.0 * 0.8).abs() < 1e-2);
    assert!(world.get::<SustainedBeams>(player).is_none());
    assert_eq!(fired(&world), 1);
}

#[test]
fn a_beam_breaks_when_its_target_leaves_reach() {
    let (mut world, player) = fixture(&[(0, "weapon.heavy_laser.cutter.s")]);
    let target = dummy(&mut world, Vec3::new(0.0, 0.0, -200.0));
    order(&mut world, player, 0, Some(target));
    run(&mut world, 0.5);
    world.get_mut::<Position>(target).unwrap().0 = Vec3::new(0.0, 0.0, -600.0);
    step(&mut world);
    assert!(world.get::<SustainedBeams>(player).is_none());
}

#[test]
fn a_scattering_gun_misses_every_other_shot_far_out() {
    let damage_at = |distance: f32| {
        let (mut world, player) = fixture(&[(0, "weapon.autocannon.storm.s")]);
        let target = dummy(&mut world, Vec3::new(0.0, 0.0, -distance));
        order(&mut world, player, 0, Some(target));
        run(&mut world, 2.0);
        (
            fired(&world),
            (lost(&world, target) / (2.0 * 1.25)).round() as usize,
        )
    };
    let (shots, hits) = damage_at(120.0);
    assert_eq!(shots, hits);
    let (shots, hits) = damage_at(300.0);
    assert!(hits.abs_diff(shots / 2) <= 1, "{shots} {hits}");
}

#[test]
fn a_mining_beam_on_a_weapon_mount_mines_and_harms_no_ship() {
    let ore = |id: &str| {
        let (mut world, player) = fixture(&[(0, id)]);
        let asteroid = spawn_asteroid(&mut world, 3, Vec3::new(0.0, 0.0, -100.0), 20.0, 100.0);
        set_weapon_triggered(&mut world, player, 0, true).unwrap();
        run(&mut world, 10.0);
        let taken = 100.0 - world.get::<Asteroid>(asteroid).unwrap().ore_remaining;
        let held = world.get::<CargoHold>(player).unwrap().quantity(&ORE_CARGO);
        assert!(!world.get::<MiningBeams>(player).unwrap().beams.is_empty());
        (taken, held)
    };
    // 2 units per second in pulses of 0.8 s.
    let (taken, held) = ore("weapon.mining_beam.base.s");
    assert!(
        (17.0..=20.0).contains(&taken) && held == taken,
        "{taken} {held}"
    );
    let (blast_taken, blast_held) = ore("weapon.mining_beam.blast.s");
    assert!(blast_taken > taken);
    assert!((blast_held - blast_taken * 0.75).abs() < 1e-3);

    let (mut world, player) = fixture(&[(0, "weapon.mining_beam.base.s")]);
    let ship = dummy(&mut world, Vec3::new(0.0, 0.0, -100.0));
    order(&mut world, player, 0, Some(ship));
    run(&mut world, 3.0);
    assert_eq!(lost(&world, ship), 0.0);
    assert_eq!(fired(&world), 0);
}

#[test]
fn a_weapon_without_its_continuous_supply_stays_quiet() {
    let mine_with = |stored: f32| {
        let (mut world, player) = fixture(&[]);
        initialize_ship_runtime(&mut world, player, &UNPOWERED_CLASS);
        let mut inventory = ModuleInventory::empty(&UNPOWERED_CLASS);
        inventory
            .mount(
                &UNPOWERED_CLASS,
                module("weapon.mining_beam.base.s"),
                ModuleSlot::Hardpoint(0),
                true,
            )
            .unwrap();
        world.entity_mut(player).insert(inventory);
        recompute_ship_derived(&mut world, player);
        ready(&mut world, player, 0);
        world
            .get_mut::<EnergyState>(player)
            .unwrap()
            .set_stored(stored);
        let asteroid = spawn_asteroid(&mut world, 3, Vec3::new(0.0, 0.0, -100.0), 20.0, 100.0);
        set_weapon_triggered(&mut world, player, 0, true).unwrap();
        run(&mut world, 3.0);
        world.get::<Asteroid>(asteroid).unwrap().ore_remaining
    };
    assert!(mine_with(100.0) < 100.0);
    assert_eq!(mine_with(0.0), 100.0);
}

// --- Turret modes -----------------------------------------------------------

/// A player with a switched on turret pulse and one NPC within its reach.
fn turret_fixture() -> (World, Entity, Entity) {
    let (mut world, player) = fixture(&[(2, "turret_pulse")]);
    let npc = dummy(&mut world, Vec3::new(0.0, 60.0, -150.0));
    (world, player, npc)
}

fn attack(world: &mut World, from: Entity, on: Entity) {
    let hit = shot(world, from, on, "fixed_pulse");
    apply_volley(world, &[hit]);
    world.resource_mut::<CombatEvents>().clear();
}

#[test]
fn defend_is_the_default_and_answers_attackers_only() {
    let (mut world, player, npc) = turret_fixture();
    assert_eq!(turret_mode(&world, player), TurretMode::Defend);
    // Not even the player's selection and trigger make it fire on a neutral.
    order(&mut world, player, 2, Some(npc));
    run(&mut world, 3.0);
    assert_eq!(fired(&world), 0);

    cease(&mut world, player, 2);
    attack(&mut world, npc, player);
    run(&mut world, 3.0);
    assert!(lost(&world, npc) > 0.0, "no trigger needed");

    // 60 s after the last hit it is forgotten.
    run(&mut world, 58.0);
    world.resource_mut::<CombatEvents>().clear();
    run(&mut world, 3.0);
    assert_eq!(fired(&world), 0);
}

#[test]
fn my_target_takes_the_selection_and_falls_back_to_defending() {
    let (mut world, player, npc) = turret_fixture();
    let other = dummy(&mut world, Vec3::new(60.0, 60.0, -150.0));
    set_turret_mode(&mut world, player, TurretMode::MyTarget);
    run(&mut world, 2.0);
    assert_eq!(fired(&world), 0, "nothing selected, nobody attacking");

    assign_target(&mut world, player, 2, Some(npc)).unwrap();
    run(&mut world, 3.0);
    assert!(lost(&world, npc) > 0.0);
    assert_eq!(lost(&world, other), 0.0);

    // Out of reach: the turret turns to whoever attacks.
    world.get_mut::<Position>(npc).unwrap().0 = Vec3::new(0.0, 60.0, -2000.0);
    attack(&mut world, other, player);
    run(&mut world, 3.0);
    assert!(lost(&world, other) > 0.0);
}

#[test]
fn fire_at_will_takes_the_nearest_enemy_and_no_neutral() {
    let (mut world, player, neutral) = turret_fixture();
    set_turret_mode(&mut world, player, TurretMode::FireAtWill);
    run(&mut world, 2.0);
    assert_eq!(fired(&world), 0);

    let far = dummy(&mut world, Vec3::new(0.0, 90.0, -350.0));
    let near = dummy(&mut world, Vec3::new(200.0, 40.0, -100.0));
    world.entity_mut(far).insert(Hostile);
    world.entity_mut(near).insert(Hostile);
    run(&mut world, 3.0);
    assert!(lost(&world, near) > 0.0);
    assert_eq!(lost(&world, far), 0.0);
    assert_eq!(lost(&world, neutral), 0.0);
}

#[test]
fn off_draws_no_energy_and_fires_nothing() {
    let (mut world, player) = fixture(&[(2, "weapon.defense_pulse.base.m")]);
    let npc = dummy(&mut world, Vec3::new(0.0, 60.0, -150.0));
    world.entity_mut(npc).insert(Hostile);
    queue_command(
        &mut world,
        SimulationCommand::SetTurretMode {
            ship: player,
            mode: TurretMode::Off,
        },
    );
    world.get_mut::<ModuleInventory>(player).unwrap().hardpoints[2].charge = 0.0;
    run(&mut world, 3.0);
    assert!(matches!(
        world.resource::<CommandResults>().items[0].result,
        Ok(CommandSuccess::TurretModeChanged)
    ));
    assert_eq!(fired(&world), 0);
    assert_eq!(mounted(&world, player, 2).charge, 0.0);
    let instance = mounted(&world, player, 2).module_instance_id.unwrap();
    assert!(
        ship_consumer_requests(&world, player, ControlInput::default())
            .iter()
            .all(|r| r.id != ConsumerId::Module(instance)
                && r.id != ConsumerId::Hardpoint(player, 2))
    );
}

#[test]
fn launchers_on_turrets_wait_for_the_order_in_every_mode() {
    let (mut world, player) = fixture(&[(2, "weapon.missile.base.s")]);
    let npc = dummy(&mut world, Vec3::new(0.0, 100.0, -300.0));
    world.entity_mut(npc).insert(Hostile);
    set_turret_mode(&mut world, player, TurretMode::FireAtWill);
    run(&mut world, 3.0);
    assert_eq!(fired(&world), 0);
    set_turret_mode(&mut world, player, TurretMode::Off);
    order(&mut world, player, 2, Some(npc));
    run(&mut world, 3.0);
    assert!(lost(&world, npc) > 0.0);
}

#[test]
fn a_turret_counts_a_station_that_is_after_the_ship_as_an_enemy() {
    let (mut world, player) = fixture(&[(2, "turret_pulse")]);
    let station = spawn_installation(
        &mut world,
        DockKind::Guard,
        HOME_SECTOR,
        Vec3::new(0.0, 0.0, -450.0),
        0.0,
    );
    set_turret_mode(&mut world, player, TurretMode::FireAtWill);
    world.get_mut::<Position>(player).unwrap().0 = Vec3::new(0.0, -60.0, -200.0);
    run(&mut world, 1.0);
    assert_eq!(
        count(
            &world,
            |e| matches!(e, CombatEvent::WeaponFired { shot } if shot.owner == player)
        ),
        0
    );
    world
        .get_mut::<Grievances>(station)
        .unwrap()
        .0
        .push(Grievance {
            ship: player,
            seconds: GRIEVANCE_SECONDS,
        });
    run(&mut world, 3.0);
    assert!(
        count(
            &world,
            |e| matches!(e, CombatEvent::WeaponFired { shot } if shot.owner == player)
        ) > 0
    );
}

#[test]
fn only_player_ships_have_a_turret_mode() {
    let (mut world, _) = fixture(&[]);
    let npc = dummy(&mut world, Vec3::new(0.0, 0.0, -300.0));
    assert!(!set_turret_mode(&mut world, npc, TurretMode::Off));
    for mode in TurretMode::ALL {
        assert_eq!(TurretMode::from_id(mode.id()), Some(mode));
    }
}

// --- ordnance left behind ------------------------------------------------

/// Out of the test sector and back again.
fn travel(world: &mut World, target: u32) {
    assert!(transition_to_sector(world, target));
    world.resource_mut::<SimulationEvents>().items.clear();
}

fn decoys(world: &mut World) -> usize {
    world.query::<&Decoy>().iter(world).count()
}

#[test]
fn a_mine_waits_in_its_sector() {
    let (mut world, player, position) = mined("weapon.mine.base.s");
    let before = projectiles(&mut world)[0].remaining_seconds;
    travel(&mut world, BLUE_SECTOR);
    assert!(projectiles(&mut world).is_empty());
    run(&mut world, 10.0);
    travel(&mut world, HOME_SECTOR);

    let mine = projectiles(&mut world)[0].clone();
    assert_eq!((mine.position, mine.owner), (position, player));
    assert!((before - mine.remaining_seconds - 10.0).abs() < 0.05);
    assert!(world.resource::<OrdnanceStore>().sectors.is_empty());
    let victim = dummy(&mut world, position + Vec3::X * 20.0);
    step(&mut world);
    assert!((lost(&world, victim) - 40.0).abs() < 1e-2);
}

#[test]
fn what_is_left_behind_only_grows_older() {
    let (mut world, player, _) = mined("weapon.mine.base.s");
    let torpedo = incoming(&mut world, player, "weapon.torpedo.base.l", 1_800.0);
    launch_decoys(&mut world, player).unwrap();
    step(&mut world);
    let flying = projectiles(&mut world)[1].clone();
    assert_eq!(flying.owner, torpedo);
    travel(&mut world, BLUE_SECTOR);
    run(&mut world, DECOY_LIFETIME_SECONDS + 0.5);

    let stored = &world.resource::<OrdnanceStore>().sectors[&HOME_SECTOR];
    assert!(stored.decoys.is_empty());
    let [_, waiting] = &stored.projectiles[..] else {
        panic!("{:?}", stored.projectiles);
    };
    // Neither moved nor gone: only older.
    assert_eq!(waiting.position, flying.position);
    assert!(waiting.remaining_seconds < flying.remaining_seconds - DECOY_LIFETIME_SECONDS);
    run(&mut world, MINE_LIFETIME_SECONDS);
    assert!(world.resource::<OrdnanceStore>().sectors.is_empty());
}

#[test]
fn decoys_left_behind_are_there_again() {
    let (mut world, player) = fixture(&[]);
    launch_decoys(&mut world, player).unwrap();
    let thrown = decoys(&mut world);
    travel(&mut world, BLUE_SECTOR);
    assert_eq!(decoys(&mut world), 0);
    travel(&mut world, HOME_SECTOR);
    assert_eq!(decoys(&mut world), thrown);
}

#[test]
fn what_flies_finds_the_ships_of_its_sector_again() {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let (player, npc) = (sector.player, sector.npcs[0]);
    let outgoing = shot(&world, player, npc, "weapon.torpedo.base.l");
    let mut returning = shot(&world, npc, player, "weapon.torpedo.base.l");
    returning.direction = Vec3::Z;
    resolve_volley(&mut world, &[outgoing, returning]);
    travel(&mut world, BLUE_SECTOR);
    travel(&mut world, HOME_SECTOR);

    let npc_now = world.resource::<TestSector>().npcs[0];
    assert_ne!(npc_now, npc);
    let found = projectiles(&mut world)
        .into_iter()
        .map(|p| (p.owner, p.target))
        .collect::<Vec<_>>();
    assert_eq!(found, [(player, Some(npc_now)), (npc_now, Some(player))]);
}

#[test]
fn a_new_game_starts_with_nothing_in_flight() {
    let (mut world, player) = fixture(&[]);
    incoming(&mut world, player, "weapon.missile.base.s", 800.0);
    travel(&mut world, BLUE_SECTOR);
    spawn_test_sector(&mut world);
    assert!(projectiles(&mut world).is_empty());
    assert!(world.resource::<OrdnanceStore>().sectors.is_empty());
    assert_eq!(
        *world.resource::<ProjectileCounter>(),
        ProjectileCounter::default()
    );
}

#[test]
fn the_same_orders_give_the_same_fight() {
    let play = || {
        let (mut world, player) = fixture(&[
            (0, "weapon.swarm.base.s"),
            (2, "weapon.point_defense.base.s"),
        ]);
        let npc = incoming(&mut world, player, "weapon.swarm.area.s", 500.0);
        order(&mut world, player, 0, Some(npc));
        run(&mut world, 6.0);
        (
            hull_of(&world, player),
            lost(&world, npc),
            world.get::<ModuleInventory>(player).cloned(),
        )
    };
    assert_eq!(play(), play());
}

// ---------------------------------------------------------- the Holk's large mounts

/// The mounts which were added to the Holk, after its three defence mounts.
const BOW_PORT: usize = 3;
const BOW_STARBOARD: usize = 4;
const DECK_HEAVY: usize = 5;

fn holk(id: &str) -> &'static HardpointDefinition {
    HAULER_HARDPOINTS
        .iter()
        .find(|mount| mount.id == id)
        .expect(id)
}

/// Whether the Holk's own hull is in the way of a shot from `mount`.
fn blocked(mount: &HardpointDefinition, direction: Vec3) -> bool {
    direction_occluded_by_self(
        occlusion_origin_local(mount),
        direction.normalize(),
        2_000.0,
        HAULER_SELF_OCCLUSION,
    )
}

#[test]
fn the_holks_large_mounts_stand_clear_of_its_hull_and_see_out() {
    assert_eq!(HAULER_HARDPOINTS[BOW_PORT].id, "hauler_bow_port");
    assert_eq!(HAULER_HARDPOINTS[BOW_STARBOARD].id, "hauler_bow_stbd");
    assert_eq!(HAULER_HARDPOINTS[DECK_HEAVY].id, "hauler_deck_heavy");
    for mount in &HAULER_HARDPOINTS[BOW_PORT..] {
        let origin = occlusion_origin_local(mount);
        for hull in HAULER_SELF_OCCLUSION {
            assert!(
                !(origin.cmpgt(hull.min).all() && origin.cmplt(hull.max).all()),
                "{} is buried in {hull:?}",
                mount.id
            );
        }
    }
    // The bow guns: clear over their whole arc.
    for id in ["hauler_bow_port", "hauler_bow_stbd"] {
        let mount = holk(id);
        let arc = mount.firing_arc;
        for yaw in [-arc.yaw_half_angle, 0.0, arc.yaw_half_angle] {
            for pitch in [-arc.pitch_half_angle, 0.0, arc.pitch_half_angle] {
                let direction = direction_from_local_yaw_pitch(yaw, pitch);
                assert!(!blocked(mount, direction), "{id} {yaw} {pitch}");
            }
        }
    }
    // The heavy turret: level abeam and astern, a little raised over the
    // bridge ahead, and everywhere higher up.
    let deck = holk("hauler_deck_heavy");
    for direction in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
        assert!(!blocked(deck, direction), "{direction}");
    }
    assert!(!blocked(deck, Vec3::new(0.0, 0.05, -1.0)));
    for turn in 0..16 {
        let yaw = turn as f32 * core::f32::consts::TAU / 16.0;
        assert!(!blocked(deck, direction_from_local_yaw_pitch(yaw, 0.3)));
    }
    // The side turrets cannot shoot through the sponsons of the bow guns.
    let side = holk("hauler_defense_stbd");
    let sponson = Vec3::new(17.0, 4.8, -60.0);
    assert!(blocked(side, sponson - occlusion_origin_local(side)));
}

#[test]
fn the_holks_large_mounts_take_the_large_weapons() {
    let accepts = |mount: &HardpointDefinition, id: &str| mount.accepts(module(id));
    let deck = holk("hauler_deck_heavy");
    for id in [
        "turret_pulse_l",
        "weapon.autocannon_turret.base.l",
        "weapon.missile.base.l",
        "weapon.torpedo.base.l",
    ] {
        assert!(accepts(deck, id), "{id} on the deck");
    }
    assert!(!accepts(deck, "weapon.heavy_laser.base.l"));
    assert!(!accepts(deck, "weapon.missile.base.m"));
    for mount in [holk("hauler_bow_port"), holk("hauler_bow_stbd")] {
        for id in [
            "weapon.heavy_laser.base.l",
            "weapon.railgun.base.l",
            "weapon.torpedo.base.l",
            "weapon.railgun.base.m",
        ] {
            assert!(accepts(mount, id), "{id} at the bow");
        }
        assert!(!accepts(mount, "weapon.railgun.base.s"));
        assert!(!accepts(mount, "weapon.autocannon_turret.base.l"));
    }
}

#[test]
fn the_holk_fires_heavy_weapons_from_its_new_mounts() {
    let (mut world, player) = fixture_of(
        Some(&HAULER_SHIP_CLASS),
        &[
            (BOW_PORT, "weapon.heavy_laser.base.l"),
            (BOW_STARBOARD, "weapon.railgun.base.l"),
            (DECK_HEAVY, "weapon.torpedo.base.l"),
        ],
    );
    let ahead = dummy(&mut world, Vec3::new(0.0, 7.0, -600.0));
    let abeam = dummy(&mut world, Vec3::new(500.0, 60.0, 0.0));
    order(&mut world, player, BOW_PORT, Some(ahead));
    order(&mut world, player, BOW_STARBOARD, Some(ahead));
    order(&mut world, player, DECK_HEAVY, Some(abeam));
    // Large weapons miss small ships now and then; this is about the mounts.
    world.insert_resource(sure_hits());
    run(&mut world, 8.0);
    let fired = |world: &World, mount: usize| {
        count(
            world,
            |event| matches!(event, CombatEvent::WeaponFired { shot } if shot.hardpoint_index == mount),
        ) > 0
    };
    for mount in [BOW_PORT, BOW_STARBOARD, DECK_HEAVY] {
        assert!(fired(&world, mount), "mount {mount} did not fire");
    }
    assert!(lost(&world, ahead) > 0.0);
    assert!(lost(&world, abeam) > 0.0);
}
