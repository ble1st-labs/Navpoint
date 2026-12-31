//! Weapon catalog, reach, damage types, ammunition, mounts and the exchange of
//! weapons (`docs/universal-loadouts.md` §4).

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn test_sector() -> (World, TestSector) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    (world, sector)
}

fn dock(world: &mut World, sector: &TestSector) {
    let station = sector.stations[0];
    let position = world.get::<Position>(station).unwrap().0;
    world.get_mut::<Position>(sector.player).unwrap().0 = position;
    world.resource_mut::<ControlInput>().dock_requested = true;
    step(world);
    assert!(world.get::<DockedTo>(sector.player).is_some());
    *world.resource_mut::<ControlInput>() = ControlInput::default();
}

fn weapon(id: &str) -> &'static WeaponDefinition {
    weapon_by_id(id).unwrap_or_else(|| panic!("unknown weapon {id}"))
}

fn module(weapon_id: &str) -> &'static ModuleDefinition {
    weapon_module_for(weapon_id).unwrap_or_else(|| panic!("no module for {weapon_id}"))
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        step(world);
    }
}

fn mounted(world: &World, ship: Entity, index: usize) -> &HardpointInstance {
    &world.get::<ModuleInventory>(ship).unwrap().hardpoints[index]
}

fn set_ammo(world: &mut World, ship: Entity, index: usize, ammo: u32) {
    world.get_mut::<ModuleInventory>(ship).unwrap().hardpoints[index].ammo = ammo;
}

/// Every weapon of §4.2 and §4.3 with its sizes, fixed and turret apart.
#[test]
fn the_catalog_holds_every_family_variant_and_size() {
    use ModuleSize::{Large, Medium, Small};
    use WeaponFamily as F;
    use WeaponVariant as V;
    const ALL: &[ModuleSize] = &[Small, Medium, Large];
    let groups: &[(F, bool, &[V], &[ModuleSize])] = &[
        (
            F::PulseLaser,
            false,
            &[V::Base, V::RapidFire, V::Breaker, V::LongRange],
            ALL,
        ),
        (
            F::PulseLaser,
            true,
            &[V::Base, V::RapidFire, V::Breaker, V::LongRange],
            ALL,
        ),
        (
            F::HeavyLaser,
            false,
            &[V::Base, V::Lance, V::Cutter, V::Overloader],
            ALL,
        ),
        (
            F::Autocannon,
            false,
            &[V::Base, V::Storm, V::Precision, V::ArmorPiercing],
            ALL,
        ),
        (
            F::Autocannon,
            true,
            &[V::Base, V::Storm, V::Precision, V::ArmorPiercing],
            ALL,
        ),
        (
            F::Railgun,
            false,
            &[V::Base, V::HeavyShot, V::Penetrator, V::FastLoader],
            ALL,
        ),
        (
            F::SwarmMissile,
            true,
            &[V::Base, V::Hunter, V::Area, V::Dense],
            &[Small, Medium],
        ),
        (
            F::GuidedMissile,
            true,
            &[V::Base, V::Tracker, V::ShieldBreaker, V::Hardened],
            ALL,
        ),
        (
            F::Torpedo,
            true,
            &[V::Base, V::Siege, V::Emp, V::Light],
            &[Large],
        ),
        (
            F::MineLayer,
            true,
            &[V::Base, V::Proximity, V::Lure, V::Sticky],
            ALL,
        ),
        (
            F::PointDefense,
            true,
            &[V::Base, V::Laser, V::Flak, V::CloseGuard],
            ALL,
        ),
        (
            F::DefensePulse,
            true,
            &[V::Base, V::Sentry, V::Bulwark, V::Stunner],
            ALL,
        ),
        (
            F::MiningBeam,
            false,
            &[V::Base, V::BlastDrill, V::FineBeam, V::WideBeam],
            ALL,
        ),
        (
            F::MiningBeam,
            true,
            &[V::Base, V::BlastDrill, V::FineBeam, V::WideBeam],
            ALL,
        ),
    ];
    let mut expected = 0;
    for &(family, rotating, variants, sizes) in groups {
        for &variant in variants {
            for &size in sizes {
                expected += 1;
                let found = find_weapon(family, variant, rotating, size);
                assert!(
                    found.is_some(),
                    "{family:?} {variant:?} rotating={rotating} {size:?}"
                );
            }
        }
    }
    assert_eq!(expected, 156);
    assert_eq!(WEAPON_DEFINITIONS.len(), expected);
}

#[test]
fn ids_are_stable_unique_and_every_weapon_has_a_module() {
    let unique = |mut ids: Vec<&str>| {
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        ids.len() == count
    };
    assert!(unique(
        WEAPON_DEFINITIONS.iter().map(|weapon| weapon.id).collect()
    ));
    assert!(unique(
        MODULE_DEFINITIONS.iter().map(|module| module.id).collect()
    ));
    // Saves refer to the four weapons that existed before the catalog.
    for id in [
        "fixed_pulse",
        "turret_pulse",
        "turret_pulse_m",
        "turret_pulse_l",
    ] {
        assert!(weapon_by_id(id).is_some(), "{id}");
    }
    assert_eq!(
        weapon_module_for("turret_pulse").unwrap().id,
        "turret_pulse_module"
    );
    for weapon in WEAPON_DEFINITIONS {
        let module = module(weapon.id);
        assert!(
            std::ptr::eq(module.weapon.unwrap(), weapon),
            "{}",
            weapon.id
        );
        assert_eq!(module.size, weapon.size, "{}", weapon.id);
        assert!(module.mass > 0.0 && module.hull_max > 0.0, "{}", weapon.id);
        if let Some(rest) = weapon.id.strip_prefix("weapon.") {
            assert_eq!(module.id, format!("module.{rest}"));
            assert!(rest.ends_with(match weapon.size {
                ModuleSize::Small => ".s",
                ModuleSize::Medium => ".m",
                ModuleSize::Large => ".l",
            }));
        }
    }
}

#[test]
fn values_match_the_loadout_document() {
    // (id, range, damage, cooldown, ammunition)
    let expected: &[(&str, f32, f32, f32, u32)] = &[
        ("fixed_pulse", 500.0, 12.0, 0.35, 0),
        ("turret_pulse_l", 800.0, 52.0, 0.7, 0),
        ("weapon.pulse_laser.base.l", 800.0, 40.0, 0.5, 0),
        ("weapon.pulse_laser.long.l", 1120.0, 36.0, 0.5, 0),
        ("weapon.heavy_laser.lance.m", 1350.0, 60.0, 1.2, 0),
        ("weapon.heavy_laser.cutter.s", 420.0, 42.0, 0.9, 0),
        ("weapon.heavy_laser.overload.l", 1100.0, 192.0, 1.6, 0),
        ("weapon.autocannon.base.s", 350.0, 3.0, 0.15, 400),
        (
            "weapon.autocannon_turret.precision.m",
            585.0,
            7.0,
            0.36,
            300,
        ),
        ("weapon.railgun.base.l", 1600.0, 180.0, 2.6, 12),
        ("weapon.railgun.fastload.s", 700.0, 36.0, 0.98, 50),
        ("weapon.swarm.dense.m", 800.0, 80.0, 2.5, 6),
        ("weapon.missile.hardened.l", 1500.0, 90.0, 2.8, 5),
        ("weapon.torpedo.base.l", 2000.0, 260.0, 6.0, 3),
        ("weapon.torpedo.light.l", 2000.0, 156.0, 4.2, 5),
        ("weapon.mine.lure.m", 50.0, 70.0, 2.5, 4),
        ("weapon.mine.proximity.l", 160.0, 84.0, 3.0, 6),
        ("weapon.point_defense.close.s", 75.0, 7.0, 0.2, 160),
        ("weapon.point_defense.laser.l", 300.0, 14.0, 0.38, 0),
        ("weapon.defense_pulse.bulwark.l", 800.0, 48.0, 0.7, 0),
        ("weapon.mining_beam.wide.m", 352.0, 8.0, 0.5, 0),
        ("weapon.mining_beam_turret.fine.l", 300.0, 24.0, 0.85, 0),
    ];
    for &(id, range, damage, cooldown, ammo) in expected {
        let weapon = weapon(id);
        assert_eq!(
            (
                weapon.range,
                weapon.damage,
                weapon.cooldown_seconds,
                weapon.ammo_capacity
            ),
            (range, damage, cooldown, ammo),
            "{id}"
        );
    }
    // Housing values of §4: a variant weighs what its family weighs.
    assert_eq!(module("weapon.railgun.penetrator.m").mass, 180.0);
    assert_eq!(module("weapon.heavy_laser.lance.l").hull_max, 100.0);
    // A shot never reaches further than the built in scanner of its size.
    for weapon in WEAPON_DEFINITIONS {
        let size = match weapon.size {
            ModuleSize::Small => ShipSize::Small,
            ModuleSize::Medium => ShipSize::Medium,
            ModuleSize::Large => ShipSize::Large,
        };
        assert!(weapon.range <= scanner_range(size), "{}", weapon.id);
    }
}

#[test]
fn only_energy_weapons_go_without_ammunition() {
    let trade = include_str!("../../../docs/trade-concept.md");
    for weapon in WEAPON_DEFINITIONS {
        assert_eq!(weapon.uses_ammo(), weapon.ammo.is_some(), "{}", weapon.id);
        let energy = weapon.family == WeaponFamily::MiningBeam
            || weapon.damage_type == Some(DamageType::Energy);
        assert_eq!(energy, !weapon.uses_ammo(), "{}", weapon.id);
        assert_eq!(
            weapon.damage_type.is_none(),
            weapon.family == WeaponFamily::MiningBeam,
            "{}",
            weapon.id
        );
    }
    assert_eq!(AMMO_DEFINITIONS.len(), 24);
    for ammo in AMMO_DEFINITIONS {
        assert!(
            trade.contains(&format!("| `{}` |", ammo.id)),
            "{} is missing in the trade concept",
            ammo.id
        );
        assert!(ammo.pack_size > 0 && ammo.rounds_per_second > 0.0);
        assert!(ammo.alloy_per_pack > 0.0 && ammo.ore_per_pack > 0.0);
        let used = WEAPON_DEFINITIONS
            .iter()
            .any(|weapon| weapon.ammo.is_some_and(|used| used.id == ammo.id));
        assert_eq!(used, ammo.id != "decoy", "{}", ammo.id);
    }
    assert_eq!(DECOY_AMMO.alloy_per_pack, DECOY_ALLOY_COST * 10.0);
    assert_eq!(DECOY_AMMO.ore_per_pack, DECOY_ORE_COST * 10.0);
    assert_eq!(DECOY_AMMO.rounds_per_second, DECOYS_PER_SECOND);
}

/// A ship target with `shield` points and 1000 hull, and a shooter.
fn damage_fixture(shield: f32) -> (World, Entity, Entity) {
    let (mut world, sector) = test_sector();
    let target = sector.npcs[0];
    {
        let mut state = world.get_mut::<ShipState>(target).unwrap();
        state.hull = 1_000.0;
        state.hull_max = 1_000.0;
    }
    let mut state = world.get_mut::<ShieldState>(target).unwrap();
    state.max = 1_000.0;
    state.current = shield;
    state.delay_remaining = 0.0;
    (world, sector.player, target)
}

fn shot(owner: Entity, target: Entity, weapon: &'static WeaponDefinition) -> PendingShot {
    PendingShot {
        source: WeaponSource::Ship,
        owner,
        hardpoint_index: 0,
        target,
        weapon_id: weapon.id,
        weapon,
        damage: weapon.damage,
        muzzle_position: Vec3::ZERO,
        direction: Vec3::NEG_Z,
    }
}

/// Shield and hull left after one shot of `id`.
fn hit_once(id: &str, shield: f32) -> (f32, f32) {
    let (mut world, owner, target) = damage_fixture(shield);
    apply_volley(&mut world, &[shot(owner, target, weapon(id))]);
    (
        world.get::<ShieldState>(target).unwrap().current,
        world.get::<ShipState>(target).unwrap().hull,
    )
}

#[test]
fn damage_types_weigh_shield_and_hull_differently() {
    let close = |a: (f32, f32), b: (f32, f32)| {
        assert!(
            (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3,
            "{a:?} != {b:?}"
        );
    };
    // Energy, 40: shield x1.25, hull x0.8.
    let energy = "weapon.pulse_laser.base.l";
    close(hit_once(energy, 100.0), (50.0, 1_000.0));
    close(hit_once(energy, 0.0), (0.0, 968.0));
    // Kinetic, 100: shield x0.7, hull x1.25.
    let kinetic = "weapon.railgun.base.m";
    close(hit_once(kinetic, 100.0), (30.0, 1_000.0));
    close(hit_once(kinetic, 0.0), (0.0, 875.0));
    // Explosive, 90: neutral.
    let explosive = "weapon.missile.base.l";
    close(hit_once(explosive, 100.0), (10.0, 1_000.0));
    close(hit_once(explosive, 0.0), (0.0, 910.0));
    // A shot that breaks the shield: 10 points take 8 of the 40 damage, the
    // other 32 reach the hull at x0.8.
    close(hit_once(energy, 10.0), (0.0, 1_000.0 - 32.0 * 0.8));
}

#[test]
fn variant_factors_apply_on_top_of_the_damage_type() {
    // Breaker: 50 damage, x1.25 against shields on top of energy.
    let (shield, hull) = hit_once("weapon.pulse_laser.breaker.l", 100.0);
    assert!((shield - (100.0 - 50.0 * 1.25 * 1.25)).abs() < 1e-3);
    assert_eq!(hull, 1_000.0);
    // Armor piercing: x1.4 against hull on top of kinetic.
    let (_, hull) = hit_once("weapon.autocannon.ap.l", 0.0);
    assert!((hull - (1_000.0 - 11.0 * 1.25 * 1.4)).abs() < 1e-3);
    // Shield breaker: strong against shields, weak against hull.
    let (shield, _) = hit_once("weapon.missile.breaker.l", 200.0);
    assert!((shield - (200.0 - 90.0 * 1.5)).abs() < 1e-3);
    let (_, hull) = hit_once("weapon.missile.breaker.l", 0.0);
    assert!((hull - 955.0).abs() < 1e-3);
}

#[test]
fn a_siege_torpedo_favours_stations() {
    let siege = weapon("weapon.torpedo.siege.l");
    let (_, hull) = hit_once(siege.id, 0.0);
    assert!((hull - (1_000.0 - 260.0 * 0.7)).abs() < 1e-3);

    let (mut world, sector) = test_sector();
    let station = sector.stations[0];
    {
        let mut hull = world.get_mut::<StationHull>(station).unwrap();
        hull.hull = 1_000.0;
        hull.hull_max = 1_000.0;
    }
    apply_volley(&mut world, &[shot(sector.player, station, siege)]);
    let hull = world.get::<StationHull>(station).unwrap().hull;
    assert!((hull - (1_000.0 - 260.0 * 1.5)).abs() < 1e-3);
}

#[test]
fn a_hit_on_an_empty_shield_still_delays_its_recharge() {
    let (mut world, owner, target) = damage_fixture(0.0);
    apply_volley(
        &mut world,
        &[shot(owner, target, weapon("weapon.missile.base.s"))],
    );
    assert!(world.get::<ShieldState>(target).unwrap().delay_remaining > 0.0);
}

/// Solve one shot of `weapon` against a point `distance` ahead of a test
/// mount of the matching kind.
fn solve_at(
    weapon: &'static WeaponDefinition,
    source: WeaponSource,
    ammo: u32,
    distance: f32,
) -> (WeaponStep, u32) {
    let definition = &STANDARD_HARDPOINTS[if weapon.rotating { 2 } else { 0 }];
    let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), definition);
    let (world, sector) = test_sector();
    let mut state = HardpointInstance::new(0, definition);
    state.target = Some(sector.npcs[0]);
    state.enabled = true;
    state.triggered = true;
    state.charge = weapon.required_charge_energy();
    state.ammo = ammo;
    state.aim_direction = Vec3::NEG_Z;
    let context = WeaponContext {
        source,
        owner: sector.player,
        hardpoint_index: 0,
        owner_position: Vec3::ZERO,
        heading: Heading::new(0.0, 0.0),
        definition,
        weapon,
        module_active: true,
        owner_docked: false,
        target_position: Some(muzzle + Vec3::NEG_Z * distance),
        target_damageable: true,
        self_occlusion_boxes: &[],
        fixed_delta_seconds: FIXED_DELTA_SECONDS,
    };
    assert!(world.get::<ShipState>(sector.npcs[0]).is_some());
    let result = solve_weapon(&mut state, &context);
    (result, state.ammo)
}

/// The reach belongs to the weapon, not to the mount.
#[test]
fn every_weapon_reaches_exactly_its_own_range() {
    for weapon in WEAPON_DEFINITIONS {
        let full = weapon.ammo_capacity;
        let (at_range, _) = solve_at(weapon, WeaponSource::Ship, full, weapon.range);
        let (beyond, _) = solve_at(weapon, WeaponSource::Ship, full, weapon.range + 0.5);
        match weapon.family {
            // Mines are laid without a target; point defense and mining beams
            // leave ships alone.
            WeaponFamily::MineLayer => assert!(
                at_range.shot.is_some() && beyond.shot.is_some(),
                "{}: {at_range:?}",
                weapon.id
            ),
            WeaponFamily::PointDefense | WeaponFamily::MiningBeam => assert_eq!(
                at_range.blocked,
                Some(FireBlockReason::InvalidTarget),
                "{}",
                weapon.id
            ),
            _ => {
                assert!(at_range.shot.is_some(), "{}: {at_range:?}", weapon.id);
                assert_eq!(
                    beyond.blocked,
                    Some(FireBlockReason::OutOfRange),
                    "{}",
                    weapon.id
                );
            }
        }
    }
}

#[test]
fn magazines_drain_on_ships_and_never_on_stations() {
    let cannon = weapon("weapon.autocannon.base.m");
    let (fired, left) = solve_at(cannon, WeaponSource::Ship, 2, 100.0);
    assert!(fired.shot.is_some());
    assert_eq!(left, 1);
    let (empty, left) = solve_at(cannon, WeaponSource::Ship, 0, 100.0);
    assert_eq!(empty.blocked, Some(FireBlockReason::NoAmmo));
    assert_eq!(left, 0);
    let (station, left) = solve_at(cannon, WeaponSource::Station, 0, 100.0);
    assert!(station.shot.is_some());
    assert_eq!(left, 0);
    let (laser, _) = solve_at(weapon("fixed_pulse"), WeaponSource::Ship, 0, 100.0);
    assert!(laser.shot.is_some());
}

/// A docked player with an empty weapon on mount 0 and empty stores.
fn docked_with(weapon_id: &str) -> (World, TestSector) {
    let (mut world, sector) = test_sector();
    dock(&mut world, &sector);
    swap_weapon(&mut world, sector.player, 0, Some(module(weapon_id))).unwrap();
    empty(&mut world, sector.stations[0]);
    let mut hold = world.get_mut::<CargoHold>(sector.player).unwrap();
    for class in [&ALLOY_CARGO, &ORE_CARGO] {
        let quantity = hold.quantity(class);
        if quantity > 0.0 {
            hold.remove(class, quantity).unwrap();
        }
    }
    (world, sector)
}

fn empty(world: &mut World, station: Entity) {
    let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
    for class in [&ALLOY_CARGO, &ORE_CARGO] {
        let quantity = inventory.cargo.quantity(class);
        if quantity > 0.0 {
            inventory.cargo.remove(class, quantity).unwrap();
        }
    }
}

fn stock(world: &mut World, station: Entity, amount: f32) {
    let mut inventory = world.get_mut::<StationInventory>(station).unwrap();
    inventory.cargo.add(&ALLOY_CARGO, amount).unwrap();
    inventory.cargo.add(&ORE_CARGO, amount).unwrap();
}

#[test]
fn a_docked_ship_makes_ammunition_from_station_stock() {
    let (mut world, sector) = docked_with("weapon.autocannon.base.s");
    let (player, station) = (sector.player, sector.stations[0]);
    assert_eq!(
        mounted(&world, player, 0).ammo,
        0,
        "a fresh weapon is empty"
    );

    // Without material nothing is made.
    run(&mut world, 1.0);
    assert_eq!(mounted(&world, player, 0).ammo, 0);

    stock(&mut world, station, 2.0);
    // 40 rounds per second in packs of 20 at 0.25 Alloy and 0.25 Ore.
    run(&mut world, 1.0);
    let rounds = mounted(&world, player, 0).ammo;
    assert!(rounds == 20 || rounds == 40, "{rounds}");
    run(&mut world, 0.1);
    assert_eq!(mounted(&world, player, 0).ammo, 40);
    let left = world.get::<StationInventory>(station).unwrap();
    assert!((left.cargo.quantity(&ALLOY_CARGO) - 1.5).abs() < 1e-3);
    assert!((left.cargo.quantity(&ORE_CARGO) - 1.5).abs() < 1e-3);
}

#[test]
fn ammunition_comes_from_the_own_hold_when_the_station_has_none() {
    let (mut world, sector) = docked_with("weapon.railgun.base.s");
    let player = sector.player;
    {
        let mut hold = world.get_mut::<CargoHold>(player).unwrap();
        hold.add(&ALLOY_CARGO, 1.0).unwrap();
        hold.add(&ORE_CARGO, 1.0).unwrap();
    }
    // A pack of four slugs takes two seconds; there is material for one pack.
    run(&mut world, 6.0);
    assert_eq!(mounted(&world, player, 0).ammo, 4);
    let hold = world.get::<CargoHold>(player).unwrap();
    assert!(hold.quantity(&ALLOY_CARGO).abs() < 1e-3);
    assert!(hold.quantity(&ORE_CARGO).abs() < 1e-3);
}

#[test]
fn a_full_magazine_takes_no_more_material() {
    let (mut world, sector) = docked_with("weapon.autocannon.base.s");
    let (player, station) = (sector.player, sector.stations[0]);
    set_ammo(&mut world, player, 0, 390);
    stock(&mut world, station, 2.0);
    run(&mut world, 3.0);
    let hardpoint = mounted(&world, player, 0);
    assert_eq!(hardpoint.ammo, 400);
    assert_eq!(hardpoint.reload_progress, 0.0);
    // The last ten rounds are half a pack and cost half.
    let left = world.get::<StationInventory>(station).unwrap();
    assert!((left.cargo.quantity(&ALLOY_CARGO) - 1.875).abs() < 1e-3);
}

#[test]
fn nothing_is_made_in_flight() {
    let (mut world, sector) = docked_with("weapon.autocannon.base.s");
    let player = sector.player;
    world.entity_mut(player).remove::<DockedTo>();
    let mut hold = world.get_mut::<CargoHold>(player).unwrap();
    hold.add(&ALLOY_CARGO, 2.0).unwrap();
    hold.add(&ORE_CARGO, 2.0).unwrap();
    run(&mut world, 3.0);
    assert_eq!(mounted(&world, player, 0).ammo, 0);
    assert_eq!(
        world
            .get::<CargoHold>(player)
            .unwrap()
            .quantity(&ALLOY_CARGO),
        2.0
    );
}

#[test]
fn launchers_fit_every_weapon_mount_and_others_only_their_own_kind() {
    let [fixed, turret] = [&SCOUT_HARDPOINTS[0], &SCOUT_HARDPOINTS[1]];
    for (id, on_fixed, on_turret) in [
        ("weapon.autocannon.base.s", true, false),
        ("weapon.autocannon_turret.base.s", false, true),
        ("weapon.heavy_laser.base.m", true, false),
        ("weapon.railgun.base.m", true, false),
        ("weapon.swarm.base.s", true, true),
        ("weapon.missile.base.m", true, true),
        ("weapon.mine.base.s", true, true),
        ("weapon.point_defense.base.s", false, true),
        ("weapon.defense_pulse.base.m", false, true),
        ("weapon.mining_beam.base.s", true, false),
        ("weapon.mining_beam_turret.base.m", false, true),
        ("weapon.torpedo.base.l", false, false),
    ] {
        assert_eq!(fixed.accepts(module(id)), on_fixed, "{id} on fixed");
        assert_eq!(turret.accepts(module(id)), on_turret, "{id} on turret");
    }
    // Every weapon goes on a flyable ship.  Large turret weapons and launchers
    // only on the ships with large mounts, large forward guns only on the Holk.
    use ShipClassId::{Albatros, Galeone, Hauler, Horizont, Horst, Seeadler, Zisterne};
    for weapon in WEAPON_DEFINITIONS {
        let classes = SHIP_CLASSES
            .iter()
            .filter(|class| {
                class
                    .hardpoint_definitions
                    .iter()
                    .any(|mount| mount.accepts(module(weapon.id)))
            })
            .map(|class| class.id)
            .collect::<Vec<_>>();
        assert!(!classes.is_empty(), "{}", weapon.id);
        if weapon.size == ModuleSize::Large {
            let large: &[ShipClassId] = if weapon.rotating || weapon.family.is_launcher() {
                &[
                    Hauler, Horizont, Galeone, Seeadler, Horst, Zisterne, Albatros,
                ]
            } else {
                &[Hauler]
            };
            assert_eq!(classes, large, "{}", weapon.id);
        }
    }
}

#[test]
fn weapons_are_exchanged_only_while_docked() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    let cannon = module("weapon.autocannon.base.s");
    assert_eq!(
        swap_weapon(&mut world, player, 0, Some(cannon)),
        Err(ModuleError::NotDocked)
    );
}

#[test]
fn an_exchange_keeps_each_weapon_with_its_own_rounds() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, &sector);
    let pulse = mounted(&world, player, 0).module_instance_id.unwrap();
    set_module_active(&mut world, player, pulse, true).unwrap();
    let cannon = module("weapon.autocannon.base.s");

    let first = swap_weapon(&mut world, player, 0, Some(cannon))
        .unwrap()
        .unwrap();
    assert_eq!(mounted(&world, player, 0).ammo, 0);
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert!(inventory.module(first).unwrap().active, "stays switched on");
    set_ammo(&mut world, player, 0, 123);

    assert_eq!(
        swap_weapon(&mut world, player, 0, Some(cannon)),
        Ok(Some(first)),
        "the mounted weapon again changes nothing"
    );
    assert_eq!(swap_weapon(&mut world, player, 0, None), Ok(None));
    assert_eq!(mounted(&world, player, 0).module_instance_id, None);

    assert_eq!(
        swap_weapon(&mut world, player, 0, Some(cannon)),
        Ok(Some(first))
    );
    assert_eq!(mounted(&world, player, 0).ammo, 123);
}

#[test]
fn a_refused_exchange_leaves_the_ship_as_it_was() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, &sector);
    let before = world.get::<ModuleInventory>(player).unwrap().clone();
    for (index, definition, error) in [
        (
            0,
            module("weapon.autocannon_turret.base.s"),
            ModuleError::IncompatibleHardpoint,
        ),
        (
            0,
            module("weapon.heavy_laser.base.l"),
            ModuleError::IncompatibleSize,
        ),
        (0, &GENERATOR_MODULE, ModuleError::IncompatibleType),
        (
            99,
            module("weapon.autocannon.base.s"),
            ModuleError::InvalidSlot,
        ),
    ] {
        assert_eq!(
            swap_weapon(&mut world, player, index, Some(definition)),
            Err(error)
        );
        assert_eq!(world.get::<ModuleInventory>(player), Some(&before));
    }
}

#[test]
fn the_exchange_command_runs_in_the_step() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, &sector);
    queue_command(
        &mut world,
        SimulationCommand::SwapWeapon {
            ship: player,
            hardpoint_index: 0,
            definition: Some(module("weapon.missile.base.s")),
        },
    );
    step(&mut world);
    let results = &world.resource::<CommandResults>().items;
    assert!(matches!(
        results.last().unwrap().result,
        Ok(CommandSuccess::WeaponSwapped(Some(_)))
    ));
}

#[test]
fn a_bought_weapon_arrives_empty() {
    let (mut world, sector) = test_sector();
    let player = sector.player;
    dock(&mut world, &sector);
    let pulse = mounted(&world, player, 0).module_instance_id.unwrap();
    unmount_module(&mut world, player, pulse).unwrap();
    mount_module_at(&mut world, player, module("weapon.autocannon.base.m"), 0).unwrap();
    assert_eq!(mounted(&world, player, 0).ammo, 0);
}

#[test]
fn idle_demand_is_drawn_by_the_weapons_that_declare_it() {
    for (id, demand) in [
        ("weapon.point_defense.base.m", Some(4.0)),
        ("turret_pulse", None),
    ] {
        let (mut world, sector) = test_sector();
        let player = sector.player;
        dock(&mut world, &sector);
        let index = 2;
        let instance = match swap_weapon(&mut world, player, index, Some(module(id))) {
            Ok(Some(instance)) => instance,
            other => panic!("{id}: {other:?}"),
        };
        set_module_active(&mut world, player, instance, true).unwrap();
        let drawn = ship_consumer_requests(&world, player, ControlInput::default())
            .into_iter()
            .find(|request| request.id == ConsumerId::Module(instance))
            .map(|request| request.requested_rate);
        assert_eq!(drawn, demand, "{id}");
    }
}

#[test]
fn the_same_orders_give_the_same_magazines() {
    let play = || {
        let (mut world, sector) = docked_with("weapon.autocannon.precision.s");
        stock(&mut world, sector.stations[0], 3.0);
        run(&mut world, 4.0);
        (
            world.get::<ModuleInventory>(sector.player).cloned(),
            world.get::<StationInventory>(sector.stations[0]).cloned(),
        )
    };
    assert_eq!(play(), play());
}
