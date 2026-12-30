//! A ship of every class set by code gets everything which belongs to it
//! (`docs/ship-verification.md`).  The GLB files themselves are not decoded
//! here; `ship_layouts` and `model_catalog` check that they exist.

use std::collections::BTreeSet;

use bevy::{asset::AssetPlugin, gltf::Gltf, prelude::*, world_serialization::WorldAsset};
use navpoint_simulation::{
    FreightContainer, HAULER_SHIP_CLASS, Position, SHIP_CLASSES, ShipClassDefinition, ShipClassId,
    ShipState, TestSector, class_fit, decoy_launchers, initialize_ship_runtime, spawn_game_sector,
    spawn_ship_with_class,
};

use crate::{
    cargo_containers::{self, SimContainerModel},
    drones::{self, DroneStation},
    escape_capsules::{self, DetachableCapsule},
    fleet_assets::{self, FleetShipLodState},
    hangar::{self, HangarDoor},
    hardpoint_view::HardpointView,
    landing_gear::{self, GearLeg, LandingGear},
    miner_asset::{self, MinerRuntimeAttached},
    projectors::{self, ProjectorFixture},
    rcs::{self, ShipNozzles},
    scout_asset::{self, ScoutRuntimeAttached},
    shield_view::{self, ShieldBubbleVisual},
    ship_layouts::layout,
};

/// The presentation systems of the sector screen.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<WorldAsset>()
        .init_asset::<Gltf>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(
            Update,
            (
                (
                    crate::present_sector,
                    fleet_assets::sync_fleet_assets,
                    cargo_containers::attach_cargo_containers,
                    cargo_containers::sync_sim_containers,
                    projectors::attach_projectors,
                    escape_capsules::attach_escape_capsules,
                    hangar::attach_hangars,
                    drones::attach_drone_bays,
                )
                    .chain(),
                (
                    landing_gear::attach_landing_gear,
                    rcs::attach_nozzles,
                    shield_view::sync_shield_bubbles,
                )
                    .chain(),
            )
                .chain(),
        );
    let world = app.world_mut();
    fleet_assets::preload_ship_scenes(world);
    scout_asset::preload_scene(world);
    miner_asset::preload_scene(world);
    spawn_game_sector(world);
    app
}

fn update(app: &mut App) {
    for _ in 0..4 {
        app.update();
    }
}

fn count<T: Component>(world: &mut World, mut own: impl FnMut(&World, Entity) -> bool) -> usize {
    let found = world
        .query_filtered::<Entity, With<T>>()
        .iter(world)
        .collect::<Vec<_>>();
    found.into_iter().filter(|&e| own(world, e)).count()
}

fn child_of(ship: Entity) -> impl FnMut(&World, Entity) -> bool {
    move |world, entity| {
        world
            .get::<ChildOf>(entity)
            .is_some_and(|parent| parent.parent() == ship)
    }
}

/// What is missing of `ship`, which has to be shown as `class`.
fn missing(app: &mut App, ship: Entity, class: &'static ShipClassDefinition) -> Vec<String> {
    let world = app.world_mut();
    let asset_id = fleet_assets::ship_asset_id_for_class(class.id);
    let shown = layout(asset_id);
    let mut wrong = Vec::new();
    let mut check = |what: &str, found: usize, wanted: usize| {
        if found != wanted {
            wrong.push(format!("{what}: {found} instead of {wanted}"));
        }
    };

    let model = match class.id {
        ShipClassId::Scout => world.get::<ScoutRuntimeAttached>(ship).is_some(),
        ShipClassId::Miner => world.get::<MinerRuntimeAttached>(ship).is_some(),
        _ => world
            .get::<FleetShipLodState>(ship)
            .is_some_and(|state| state.asset_id == asset_id),
    };
    check("model", usize::from(model), 1);

    let mounts = world
        .query::<&HardpointView>()
        .iter(world)
        .filter(|view| view.owner == ship && !view.station)
        .map(|view| view.definition.id)
        .collect::<BTreeSet<_>>();
    check("mounts", mounts.len(), class.hardpoint_definitions.len());

    check(
        "capsules",
        count::<DetachableCapsule>(world, child_of(ship)),
        escape_capsules::capsule_slots(asset_id).len(),
    );
    check(
        "drone hatches",
        count::<DroneStation>(world, child_of(ship)),
        shown.map_or(0, |layout| layout.drones.len()),
    );
    let legs = shown.map_or(0, |layout| layout.gear.len());
    check("gear legs", count::<GearLeg>(world, child_of(ship)), legs);
    check(
        "gear",
        usize::from(world.get::<LandingGear>(ship).is_some()),
        usize::from(legs > 0),
    );
    check(
        "nozzles",
        usize::from(world.get::<ShipNozzles>(ship).is_some()),
        usize::from(!rcs::nozzles(asset_id).is_empty()),
    );
    check(
        "shield bubble",
        count::<ShieldBubbleVisual>(world, child_of(ship)),
        1,
    );
    let doors: usize = hangar::hangar_bays(asset_id)
        .iter()
        .map(|bay| bay.leaf_count())
        .sum();
    check(
        "hangar doors",
        count::<HangarDoor>(world, child_of(ship)),
        doors,
    );
    // The launchers from which the salvo is drawn are as many as the rules say.
    let (size, fit) = class_fit(class.id);
    let expected = decoy_launchers(fit.asset_id, size) as usize;
    let launchers = shown.map_or(0, |layout| layout.decoys.len());
    if launchers != expected {
        wrong.push(format!(
            "decoy launchers: {launchers} instead of {expected}"
        ));
    }
    if escape_capsules::capsule_slots(asset_id).is_empty() {
        wrong.push("no escape capsule".to_string());
    }
    if count::<ProjectorFixture>(world, child_of(ship)) == 0 {
        wrong.push("no tractor projector".to_string());
    }
    wrong
}

/// Models of the simulated containers, of all ships together.
fn containers_shown(app: &mut App) -> (usize, usize) {
    let world = app.world_mut();
    let containers = world.query::<&FreightContainer>().iter(world).count();
    let models = world.query::<&SimContainerModel>().iter(world).count();
    (models, containers)
}

fn report(failed: Vec<(&str, Vec<String>)>) {
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn every_class_given_to_the_player_by_code_is_shown_complete() {
    let mut failed = Vec::new();
    for class in SHIP_CLASSES {
        let mut app = app();
        let player = app.world().resource::<TestSector>().player;
        initialize_ship_runtime(app.world_mut(), player, class);
        update(&mut app);
        let mut wrong = missing(&mut app, player, class);
        let world = app.world_mut();
        let unshown = world
            .query_filtered::<(), (With<ShipState>, Without<crate::models::Presented>)>()
            .iter(world)
            .count();
        if unshown > 0 {
            wrong.push(format!("{unshown} ships without a presentation"));
        }
        let (models, containers) = containers_shown(&mut app);
        if models != containers {
            wrong.push(format!("{models} models for {containers} containers"));
        }
        if !wrong.is_empty() {
            failed.push((class.name, wrong));
        }
    }
    report(failed);
}

#[test]
fn changing_the_class_of_a_shown_ship_rebuilds_it() {
    let mut app = app();
    update(&mut app);
    let player = app.world().resource::<TestSector>().player;
    let mut failed = Vec::new();
    for class in SHIP_CLASSES.iter().chain([&&HAULER_SHIP_CLASS]) {
        initialize_ship_runtime(app.world_mut(), player, class);
        update(&mut app);
        assert_eq!(
            app.world().get::<ShipState>(player).unwrap().class.id,
            class.id
        );
        let wrong = missing(&mut app, player, class);
        if !wrong.is_empty() {
            failed.push((class.name, wrong));
        }
    }
    report(failed);
}

#[test]
fn a_ship_spawned_with_a_class_beside_the_player_is_shown_too() {
    let mut app = app();
    update(&mut app);
    let mut failed = Vec::new();
    for (index, class) in SHIP_CLASSES.iter().enumerate() {
        let at =
            navpoint_simulation::position(app.world(), app.world().resource::<TestSector>().player)
                + Vec3::new(500.0 * (index as f32 + 1.0), 300.0, 0.0);
        let ship = spawn_ship_with_class(app.world_mut(), class, at);
        assert!(app.world().get::<Position>(ship).is_some());
        update(&mut app);
        let wrong = missing(&mut app, ship, class);
        if !wrong.is_empty() {
            failed.push((class.name, wrong));
        }
    }
    report(failed);
}

/// A finished ship in a yard gets its model and fittings but no containers,
/// and a station built during the game gets its model with its dock.
#[test]
fn what_is_built_in_the_game_is_shown() {
    use navpoint_simulation::{
        BuildPhase, BuildProduct, BuildSite, Construction, DockKind, DockSite, Docks,
    };

    let mut app = app();
    app.add_systems(
        Update,
        (crate::yard_view::sync_yard_ships, crate::docks::sync_docks),
    );
    update(&mut app);
    let player = app.world().resource::<TestSector>().player;
    let sector = app.world().resource::<TestSector>().id;
    let class = ShipClassId::Amboss;
    app.world_mut().insert_resource(Construction {
        sites: vec![BuildSite {
            builder: DockKind::Shipyard,
            sector,
            builder_position: Vec3::ZERO,
            slot: 5,
            product: BuildProduct::Ship(class),
            delivered: [0; 4],
            phase: BuildPhase::Parked { berth: 2 },
            position: Vec3::new(138.0, -70.0, 66.0),
            yaw: 0.0,
        }],
    });
    app.world_mut().entity_mut(player).insert(Docks {
        sites: vec![DockSite::new(
            DockKind::PlatformLight,
            sector,
            Vec3::X * 900.0,
        )],
    });
    update(&mut app);

    let world = app.world_mut();
    let ship = world
        .query_filtered::<Entity, With<crate::yard_view::YardShip>>()
        .single(world)
        .unwrap();
    let asset_id = fleet_assets::ship_asset_id_for_class(class);
    assert!(
        world
            .get::<FleetShipLodState>(ship)
            .is_some_and(|state| state.asset_id == asset_id)
    );
    assert_eq!(
        count::<DroneStation>(world, child_of(ship)),
        layout(asset_id).unwrap().drones.len()
    );
    assert!(
        world
            .get::<cargo_containers::CargoContainersAttached>(ship)
            .is_none()
    );
    assert!(
        world
            .get::<cargo_containers::BerthedContainers>(ship)
            .is_none()
    );
    let docks = world
        .query_filtered::<(), With<crate::docks::DockModel>>()
        .iter(world)
        .count();
    assert_eq!(docks, 1);
}
