use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

const YARD: DockKind = DockKind::Shipyard;
const AT: Vec3 = Vec3::new(0.0, 900.0, 0.0);

/// A test sector with a shipyard, the player docked nowhere beside it.
fn yard_world() -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let player = world.resource::<TestSector>().player;
    let here = world.resource::<TestSector>().id;
    spawn_dock(&mut world, player, YARD, AT);
    fit_sector_bounds(&mut world, here);
    set_motion(&mut world, player, AT + Vec3::Y * 160.0, Vec3::ZERO);
    (world, player)
}

/// A site of a finished ship: in dock `slot` or, parked, in a berth.
fn site(world: &World, slot: u8, class: ShipClassId, phase: BuildPhase) -> BuildSite {
    let spec = YARD.spec();
    let position = match phase {
        BuildPhase::Parked { berth } => spec.delivery[usize::from(berth)].centre,
        _ => spec.docks[usize::from(slot)].centre,
    };
    let product = BuildProduct::Ship(class);
    let mut site = BuildSite {
        builder: YARD,
        sector: world.resource::<TestSector>().id,
        builder_position: AT,
        slot,
        product,
        delivered: [0; 4],
        phase,
        position: AT + position,
        yaw: 0.0,
    };
    site.delivered = site.required();
    site
}

fn add(world: &mut World, class: ShipClassId, slot: u8, phase: BuildPhase) {
    let site = site(world, slot, class, phase);
    world.resource_mut::<Construction>().insert(site);
}

fn sites(world: &World) -> Vec<BuildSite> {
    world.resource::<Construction>().sites.clone()
}

fn parked(berth: u8) -> (u8, BuildPhase) {
    (3 + berth, BuildPhase::Parked { berth })
}

/// Steps until the one site of `class` is parked.
fn park(world: &mut World, class: ShipClassId) -> BuildSite {
    for _ in 0..60 * 180 {
        step(world);
        let site = sites(world)
            .into_iter()
            .find(|site| site.product == BuildProduct::Ship(class))
            .expect("the site stays");
        if matches!(site.phase, BuildPhase::Parked { .. }) {
            return site;
        }
    }
    panic!("never parked: {:?}", sites(world));
}

#[test]
fn a_finished_ship_is_held_towed_into_a_berth_and_frees_its_dock() {
    let (mut world, player) = yard_world();
    let class = ShipClassId::Galeone;
    add(&mut world, class, 0, BuildPhase::Holding);
    let mut site = sites(&world)[0];
    site.phase = BuildPhase::Building {
        ticks: site.total_ticks() - 1,
    };
    world.resource_mut::<Construction>().sites[0] = site;

    step(&mut world);
    assert_eq!(
        sites(&world)[0].phase,
        BuildPhase::Towing { berth: 0, leg: 0 }
    );
    let holds = &world.resource::<TractorHolds>().0;
    assert_eq!(holds.len(), 1, "four beams hold the new ship");

    // While it is still in the dock, that dock is taken.
    let order = |world: &mut World| {
        order_build(
            world,
            player,
            YARD,
            BuildProduct::Ship(ShipClassId::Seeadler),
        )
    };
    assert_eq!(order(&mut world), Err(ConstructionError::SlotBusy));
    for _ in 0..60 * 60 {
        step(&mut world);
        assert_eq!(world.resource::<TractorHolds>().0.len(), 1);
        if matches!(sites(&world)[0].phase, BuildPhase::Towing { leg: 1.., .. }) {
            break;
        }
    }
    assert_eq!(sites(&world)[0].slot, 3, "it belongs to berth A now");
    assert_eq!(order(&mut world), Ok(0));

    let site = park(&mut world, class);
    assert_eq!(site.phase, BuildPhase::Parked { berth: 0 });
    assert_eq!(site.position, AT + YARD.spec().delivery[0].centre);
    step(&mut world);
    assert_eq!(world.resource::<TractorHolds>().0.len(), 1);
}

#[test]
fn the_tow_waits_for_a_ship_in_its_way() {
    let (mut world, player) = yard_world();
    // Right behind the small dock to starboard.
    let in_the_way = AT + Vec3::new(46.0, -69.5, 190.0);
    set_motion(&mut world, player, in_the_way, Vec3::ZERO);
    add(&mut world, ShipClassId::Scout, 1, BuildPhase::Holding);
    for _ in 0..60 * 30 {
        step(&mut world);
    }
    let waiting = sites(&world)[0];
    assert_eq!(waiting.phase, BuildPhase::Towing { berth: 2, leg: 0 });
    let held_at = waiting.position.z - AT.z;
    assert!(held_at > 100.0 && held_at < 190.0, "{held_at}");
    // The player is where they were: nothing was pushed into them.
    assert_eq!(world.get::<Position>(player).unwrap().0, in_the_way);

    set_motion(&mut world, player, AT + Vec3::Y * 160.0, Vec3::ZERO);
    park(&mut world, ShipClassId::Scout);
}

/// The berth of the player's Horst at quay `number`.
fn dock_at_quay(world: &mut World, player: Entity, number: usize) {
    let index = YARD.quay_index(number);
    let berth = YARD.berth(index, ShipClassId::Horst).unwrap();
    set_motion(world, player, AT + berth.rest, Vec3::ZERO);
    let mut docks = world.get_mut::<Docks>(player).unwrap();
    docks.sites[0].berth = index;
    docks.sites[0].phase = DockPhase::Docked;
}

#[test]
fn a_ship_at_a_quay_keeps_the_delivery_berth_over_it_closed() {
    let (mut world, player) = yard_world();
    initialize_ship_runtime(&mut world, player, ship_class_by_id(ShipClassId::Horst));
    dock_at_quay(&mut world, player, 0);
    add(&mut world, ShipClassId::Galeone, 0, BuildPhase::Holding);
    step(&mut world);
    // Berth A lies over the stern of a Horst at quay 1: B takes the ship.
    assert_eq!(
        sites(&world)[0].phase,
        BuildPhase::Towing { berth: 1, leg: 0 }
    );
}

#[test]
fn a_parked_ship_closes_the_quay_under_its_berth() {
    // Which quay a Horst gets that asks from between the two.
    let asked = |berth_a_taken: bool| {
        let (mut world, player) = yard_world();
        initialize_ship_runtime(&mut world, player, ship_class_by_id(ShipClassId::Horst));
        if berth_a_taken {
            let (slot, phase) = parked(0);
            add(&mut world, ShipClassId::Galeone, slot, phase);
        }
        let quay = YARD.berth(YARD.quay_index(0), ShipClassId::Horst).unwrap();
        let between = AT + Vec3::new(0.0, 0.0, quay.approach.z);
        set_motion(&mut world, player, between, Vec3::ZERO);
        world.resource_mut::<ControlInput>().dock_requested = true;
        step(&mut world);
        let dock = world.get::<Docks>(player).unwrap().sites[0].clone();
        assert_eq!(dock.phase, DockPhase::Assigned);
        dock.berth
    };
    assert_eq!(asked(false), YARD.quay_index(0));
    assert_eq!(asked(true), YARD.quay_index(1));
}

#[test]
fn a_parked_ship_stops_ships_and_shots_and_takes_no_damage() {
    let (mut world, player) = yard_world();
    let (slot, phase) = parked(0);
    add(&mut world, ShipClassId::Galeone, slot, phase);
    let berth = AT + YARD.spec().delivery[0].centre;

    // A ship inside the hull is pushed out.
    let bounds = ship_bounds(ShipClassId::Galeone);
    let origin = berth - (bounds.min + bounds.max) / 2.0;
    let part = ship_class_by_id(ShipClassId::Galeone).self_occlusion_boxes[0];
    let inside = origin + (part.min + part.max) / 2.0;
    set_motion(&mut world, player, inside, Vec3::ZERO);
    step(&mut world);
    let pushed = world.get::<Position>(player).unwrap().0;
    assert!(pushed.distance(inside) > 4.0, "{pushed} {inside}");

    // A slug from above ends on the parked hull, not on the ship below it.
    let below = berth - Vec3::Y * 90.0;
    set_motion(&mut world, player, below, Vec3::ZERO);
    let slug = weapon_by_id("weapon.railgun.base.l").unwrap();
    let here = world.resource::<TestSector>().id;
    let yard = stations_in(&mut world, here)
        .into_iter()
        .find(|station| station.kind == YARD)
        .unwrap()
        .entity;
    let from = berth + Vec3::Y * 90.0;
    resolve_volley(
        &mut world,
        &[PendingShot {
            source: WeaponSource::Station,
            owner: yard,
            hardpoint_index: 0,
            target: player,
            weapon_id: slug.id,
            weapon: slug,
            damage: slug.damage,
            muzzle_position: from,
            direction: Vec3::NEG_Y,
        }],
    );
    let before = world.get::<ShipState>(player).unwrap().clone();
    let mut hit = None;
    for _ in 0..180 {
        step(&mut world);
        for event in world.resource_mut::<CombatEvents>().items.drain(..) {
            if let CombatEvent::ProjectileImpact {
                target, position, ..
            } = event
            {
                hit = Some((target, position));
            }
        }
    }
    let (target, position) = hit.expect("the slug hits");
    assert_eq!(target, None);
    assert!(position.y > berth.y - 20.0, "{position}");
    let after = world.get::<ShipState>(player).unwrap();
    assert_eq!(after.hull, before.hull);
    assert_eq!(sites(&world).len(), 1);
}
