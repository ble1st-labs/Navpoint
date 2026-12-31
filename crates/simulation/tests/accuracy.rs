//! Hit chance of big weapons against small ships
//! (`docs/universal-loadouts.md` §4.7).

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

/// A state whose next draws all satisfy `wanted`.
fn state_drawing(count: usize, wanted: impl Fn(f32) -> bool) -> HitRandom {
    (0..)
        .map(|state| HitRandom { state })
        .find(|random| {
            let mut probe = *random;
            (0..count).all(|_| wanted(probe.draw()))
        })
        .expect("some state draws it")
}

/// Misses every ship that can be missed by this weapon size.
fn misses_next() -> HitRandom {
    state_drawing(1, |luck| luck >= 0.9)
}

fn hits_next() -> HitRandom {
    state_drawing(1, |luck| luck < 0.5)
}

fn weapon(id: &str) -> &'static WeaponDefinition {
    weapon_by_id(id).unwrap_or_else(|| panic!("unknown weapon {id}"))
}

/// The player in an emptied sector, at the origin with its nose along -Z.
fn fixture() -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    for entity in sector.npcs.iter().chain(&sector.stations) {
        world.despawn(*entity);
    }
    {
        let mut live = world.resource_mut::<TestSector>();
        live.npcs.clear();
        live.stations.clear();
    }
    world.insert_resource(SectorRegistry {
        ships: vec![sector.player],
        ..Default::default()
    });
    let player = sector.player;
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    world.resource_mut::<CombatEvents>().clear();
    (world, player)
}

/// A resting ship of `class` without a shield.
fn dummy(world: &mut World, class: &'static ShipClassDefinition, position: Vec3) -> Entity {
    let npc = spawn_stationary_target_npc(world, class, position);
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

fn missed(world: &World) -> Vec<(Entity, Vec3)> {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter_map(|event| match event {
            CombatEvent::ShotMissed { target, end, .. } => Some((*target, *end)),
            _ => None,
        })
        .collect()
}

fn projectiles(world: &mut World) -> Vec<Projectile> {
    world.query::<&Projectile>().iter(world).cloned().collect()
}

/// Distance of `point` from the line through `from` and `to`.
fn distance_to_line(point: Vec3, from: Vec3, to: Vec3) -> f32 {
    let direction = (to - from).normalize();
    (point - from).cross(direction).length()
}

/// Put the weapon `id` on mount `index` of the player, now a Holk, switched
/// on, loaded and charged.
fn arm_holk(world: &mut World, player: Entity, index: usize, id: &str) {
    initialize_ship_runtime(world, player, &HAULER_SHIP_CLASS);
    // Weapons are only swapped while docked.
    world.entity_mut(player).insert(DockedTo {
        station: Entity::PLACEHOLDER,
    });
    swap_weapon(world, player, index, weapon_module_for(id)).unwrap();
    world.entity_mut(player).remove::<DockedTo>();
    let instance = world.get::<ModuleInventory>(player).unwrap().hardpoints[index]
        .module_instance_id
        .unwrap();
    set_module_active(world, player, instance, true).unwrap();
    let definition = weapon(id);
    let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
    let hardpoint = &mut inventory.hardpoints[index];
    hardpoint.enabled = true;
    hardpoint.ammo = definition.ammo_capacity;
    hardpoint.charge = definition.required_charge_energy();
}

#[test]
fn only_big_guns_and_torpedoes_miss_small_ships() {
    use ShipSize::{ExtraLarge, Huge, Large, Medium, Small};
    for definition in WEAPON_DEFINITIONS {
        let can = matches!(
            definition.family,
            WeaponFamily::HeavyLaser
                | WeaponFamily::Autocannon
                | WeaponFamily::Railgun
                | WeaponFamily::Torpedo
        );
        let (small, medium) = match definition.size {
            _ if !can => (1.0, 1.0),
            ModuleSize::Small => (1.0, 1.0),
            ModuleSize::Medium => (0.9, 1.0),
            ModuleSize::Large => (0.75, 0.9),
        };
        let chance = |size| hit_chance(definition, size);
        assert_eq!(chance(Some(Small)), small, "{}", definition.id);
        assert_eq!(chance(Some(Medium)), medium, "{}", definition.id);
        for size in [Some(Large), Some(ExtraLarge), Some(Huge), None] {
            assert_eq!(chance(size), 1.0, "{} against {size:?}", definition.id);
        }
        assert_eq!(can_miss(definition), small < 1.0, "{}", definition.id);
    }
}

#[test]
fn the_size_comes_from_the_ship_data() {
    for stats in SHIP_STATS {
        if let Some(class) = stats.class {
            assert_eq!(class_size(class), stats.size, "{}", stats.name);
        }
    }
}

#[test]
fn the_draws_are_seeded_and_spread_over_the_range() {
    let mut first = HitRandom::default();
    let mut second = HitRandom::default();
    let mut misses = 0;
    for _ in 0..20_000 {
        let luck = first.draw();
        assert_eq!(luck, second.draw());
        assert!((0.0..1.0).contains(&luck));
        misses += u32::from(luck >= 0.75);
    }
    assert!((4_700..5_300).contains(&misses), "{misses} of 20000");
}

#[test]
fn a_miss_of_a_heavy_laser_passes_clear_of_the_hull() {
    let (mut world, player) = fixture();
    let target = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 0.0, -200.0));
    world.insert_resource(misses_next());
    let fired = shot(&world, player, target, "weapon.heavy_laser.base.l");
    resolve_volley(&mut world, &[fired]);
    assert_eq!(lost(&world, target), 0.0);
    assert!(matches!(
        world.resource::<CombatEvents>().items[..],
        [
            CombatEvent::WeaponFired { .. },
            CombatEvent::ShotMissed { .. }
        ]
    ));
    let [(at, end)] = missed(&world)[..] else {
        panic!("one miss");
    };
    assert_eq!(at, target);
    let center = world.get::<Position>(target).unwrap().0;
    let clear = distance_to_line(center, Vec3::ZERO, end);
    // Close by, but outside every sphere of the hull.
    for &(z, radius) in hull_spheres(ShipClassId::Scout) {
        let sphere = center + Vec3::Z * z;
        assert!(distance_to_line(sphere, Vec3::ZERO, end) > radius);
    }
    assert!(clear < 40.0, "passes {clear} from the middle");
    assert!(end.z < center.z, "the line goes on behind the target");

    world.resource_mut::<CombatEvents>().clear();
    world.insert_resource(hits_next());
    let fired = shot(&world, player, target, "weapon.heavy_laser.base.l");
    resolve_volley(&mut world, &[fired]);
    assert!(lost(&world, target) > 0.0);
    assert!(missed(&world).is_empty());
}

#[test]
fn a_miss_costs_charge_and_ammunition() {
    const BOW_PORT: usize = 3;
    for id in ["weapon.heavy_laser.base.l", "weapon.autocannon.base.l"] {
        let (mut world, player) = fixture();
        let index = BOW_PORT;
        arm_holk(&mut world, player, index, id);
        let definition = weapon(id);
        let target = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 7.0, -300.0));
        world.insert_resource(misses_next());
        assign_target(&mut world, player, index, Some(target)).unwrap();
        set_weapon_triggered(&mut world, player, index, true).unwrap();
        step(&mut world);
        assert_eq!(missed(&world).len(), 1, "{id}");
        assert_eq!(lost(&world, target), 0.0, "{id}");
        let hardpoint = &world.get::<ModuleInventory>(player).unwrap().hardpoints[index];
        assert!(hardpoint.cooldown_remaining > 0.0, "{id}");
        if definition.uses_ammo() {
            assert_eq!(hardpoint.ammo, definition.ammo_capacity - 1, "{id}");
        } else {
            assert!(
                hardpoint.charge < definition.required_charge_energy(),
                "{id}"
            );
        }
    }
}

#[test]
fn stations_are_always_hit_and_miss_like_ships() {
    let (mut world, player) = fixture();
    let station = spawn_station(&mut world, 7, Vec3::new(0.0, 0.0, -300.0));
    let before = hull_state(&world, station).unwrap().0;
    world.insert_resource(misses_next());
    let fired = shot(&world, player, station, "weapon.heavy_laser.base.l");
    resolve_volley(&mut world, &[fired]);
    assert!(hull_state(&world, station).unwrap().0 < before);
    assert!(missed(&world).is_empty());

    // The other way round: a station's gun misses a small ship.
    world.resource_mut::<CombatEvents>().clear();
    world.insert_resource(misses_next());
    let mut fired = shot(&world, station, player, "weapon.heavy_laser.base.l");
    fired.source = WeaponSource::Station;
    let hull = hull_state(&world, player).unwrap().0;
    let shield = world.get::<ShieldState>(player).unwrap().current;
    resolve_volley(&mut world, &[fired]);
    assert_eq!(missed(&world).len(), 1);
    assert_eq!(hull_state(&world, player).unwrap().0, hull);
    assert_eq!(world.get::<ShieldState>(player).unwrap().current, shield);
}

#[test]
fn weapons_that_cannot_miss_draw_nothing() {
    let (mut world, player) = fixture();
    let target = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 0.0, -200.0));
    let before = *world.resource::<HitRandom>();
    let shots = [
        "turret_pulse_l",
        "weapon.missile.base.l",
        "weapon.swarm.base.m",
        "weapon.mine.base.l",
        "weapon.autocannon.base.s",
    ]
    .map(|id| shot(&world, player, target, id));
    resolve_volley(&mut world, &shots);
    assert_eq!(*world.resource::<HitRandom>(), before);
    assert!(missed(&world).is_empty());
    assert!(projectiles(&mut world).iter().all(|p| p.luck == 0.0));
}

#[test]
fn a_slug_and_a_torpedo_that_miss_fly_past() {
    for id in ["weapon.railgun.base.l", "weapon.torpedo.base.l"] {
        let (mut world, player) = fixture();
        let target = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 0.0, -400.0));
        world.insert_resource(misses_next());
        let fired = shot(&world, player, target, id);
        resolve_volley(&mut world, &[fired]);
        assert_eq!(missed(&world).len(), 1, "{id}");
        let flying = projectiles(&mut world);
        assert_eq!(flying.len(), 1, "{id}");
        assert_eq!(flying[0].target, None, "{id} does not home");
        let center = world.get::<Position>(target).unwrap().0;
        let line = distance_to_line(
            center,
            flying[0].position,
            flying[0].position + flying[0].direction,
        );
        assert!(line > 10.0 && line < 40.0, "{id}: {line}");
        // Until even the torpedo has burnt out.
        run(&mut world, 13.0);
        assert_eq!(lost(&world, target), 0.0, "{id}");
        assert!(projectiles(&mut world).is_empty(), "{id}");

        world.insert_resource(hits_next());
        let fired = shot(&world, player, target, id);
        resolve_volley(&mut world, &[fired]);
        run(&mut world, 10.0);
        assert!(lost(&world, target) > 0.0, "{id}");
    }
}

#[test]
fn a_shot_that_misses_also_passes_a_small_ship_in_its_way() {
    let (mut world, player) = fixture();
    let station = spawn_station(&mut world, 7, Vec3::new(0.0, 0.0, -900.0));
    let between = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 0.0, -200.0));
    world.resource_mut::<TestSector>().stations.push(station);
    let before = hull_state(&world, station).unwrap().0;
    // Aimed at a station, the slug cannot miss it, but the draw holds for the
    // ship it meets on the way.
    world.insert_resource(misses_next());
    let fired = shot(&world, player, station, "weapon.railgun.base.l");
    resolve_volley(&mut world, &[fired]);
    run(&mut world, 3.0);
    assert_eq!(lost(&world, between), 0.0);
    assert!(hull_state(&world, station).unwrap().0 < before);
}

#[test]
fn a_cutter_that_misses_burns_past_for_its_whole_time() {
    let (mut world, player) = fixture();
    let target = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 7.0, -300.0));
    let index = 3;
    arm_holk(&mut world, player, index, "weapon.heavy_laser.cutter.l");
    world.insert_resource(misses_next());
    assign_target(&mut world, player, index, Some(target)).unwrap();
    set_weapon_triggered(&mut world, player, index, true).unwrap();
    step(&mut world);
    set_weapon_triggered(&mut world, player, index, false).unwrap();
    assert_eq!(missed(&world).len(), 1);
    run(&mut world, 0.5);
    let beam = world.get::<SustainedBeams>(player).unwrap().beams[0];
    let center = world.get::<Position>(target).unwrap().0;
    assert!(distance_to_line(center, beam.from, beam.to) > 10.0);
    assert!(beam.to.z < center.z);
    run(&mut world, 2.0);
    assert!(world.get::<SustainedBeams>(player).is_none());
    assert_eq!(lost(&world, target), 0.0);
}

#[test]
fn the_same_start_gives_the_same_fight() {
    let fight = || {
        let (mut world, player) = fixture();
        let target = dummy(&mut world, &SCOUT_SHIP_CLASS, Vec3::new(0.0, 0.0, -200.0));
        let mut hulls = Vec::new();
        for _ in 0..40 {
            let fired = shot(&world, player, target, "weapon.autocannon.base.l");
            resolve_volley(&mut world, &[fired]);
            hulls.push(lost(&world, target));
        }
        (hulls, missed(&world).len(), *world.resource::<HitRandom>())
    };
    let (hulls, misses, random) = fight();
    assert_eq!(fight(), (hulls, misses, random));
    assert!((1..30).contains(&misses), "{misses} of 40 missed");
}
