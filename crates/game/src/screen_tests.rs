use crate::{
    AppScreen, InputPipelinePlugin,
    actions::{ActionPlugin, ActionRequests, M2Action},
    controls::ControlPlugin,
    hud::HudPlugin,
    logging::LogBuffer,
    menu::{FutureAreaPlaceholder, MainMenuSettingsButton, MenuPlugin},
    model_catalog::{CatalogModelRoot, catalog_entries},
    model_viewer::{
        MAX_ORBIT_DISTANCE, MAX_ORBIT_PITCH, MIN_ORBIT_DISTANCE, ModelViewerPlugin,
        ModelViewerState, OrbitCamera, VIEWER_TARGET, ascii_ui_text, next_model, previous_model,
        viewer_entries,
    },
    screens::{AppCamera, ScreenButton, ScreenRequests, ScreensPlugin},
    settings::SettingsState,
    settings_store::UserSettings,
    step_simulation,
};
use bevy::{
    prelude::*,
    time::{TimePlugin, TimeUpdateStrategy},
    ui_widgets::{Activate, ButtonPlugin},
};
use navpoint_simulation::{
    ControlInput, FIXED_DELTA_SECONDS, FIXED_PULSE_WEAPON, Heading, ModuleInventory, NpcShip,
    Position, ShipState, SimulationCommand, TestSector, Velocity, muzzle_world_position, position,
};

#[derive(Resource, Default)]
struct FixedStepCount(usize);

fn count_fixed_steps(mut count: ResMut<FixedStepCount>) {
    count.0 += 1;
}

/// Headless app with the real screen, menu, viewer, action and input plugins.
/// Settings persistence is covered by its existing store tests; this fixture
/// intentionally does not read or write a developer's real settings file.
fn screen_test_app() -> App {
    crate::logging::ensure_global_log_subscriber();
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .add_plugins(bevy::input::InputPlugin)
        .add_plugins(bevy::picking::PickingPlugin)
        .add_plugins(ButtonPlugin)
        .add_message::<AppExit>()
        .init_resource::<LogBuffer>()
        .init_resource::<UserSettings>()
        .init_resource::<SettingsState>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<FixedStepCount>()
        .insert_resource(Time::<Fixed>::from_seconds(f64::from(FIXED_DELTA_SECONDS)))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(2))
        .add_plugins(ScreensPlugin)
        .add_plugins(MenuPlugin)
        .add_plugins(ModelViewerPlugin)
        .add_plugins(ActionPlugin)
        .add_plugins(ControlPlugin)
        .add_plugins(HudPlugin)
        .add_plugins(InputPipelinePlugin)
        .add_systems(
            FixedUpdate,
            (step_simulation, count_fixed_steps)
                .chain()
                .run_if(crate::screens::in_sector),
        );
    // The real setup supplies this marker.  No renderer is needed for the
    // transform and visibility assertions in these tests.
    app.world_mut().spawn((AppCamera, Transform::default()));
    app
}

fn screen_button(app: &mut App, screen: AppScreen) -> Entity {
    let mut query = app.world_mut().query::<(Entity, &ScreenButton)>();
    query
        .iter(app.world())
        .find_map(|(entity, button)| (button.0 == screen).then_some(entity))
        .unwrap_or_else(|| panic!("missing screen button for {screen:?}"))
}

fn settings_button(app: &mut App) -> Entity {
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, With<MainMenuSettingsButton>>();
    query
        .iter(app.world())
        .next()
        .expect("main menu settings button")
}

fn activate(app: &mut App, entity: Entity) {
    app.world_mut().trigger(Activate { entity });
    app.update();
}

fn request(app: &mut App, screen: AppScreen) {
    app.world_mut()
        .resource_mut::<ScreenRequests>()
        .request(screen);
    app.update();
}

#[test]
fn initial_main_menu_is_lazy_and_has_a_disabled_future_area() {
    let mut app = screen_test_app();
    assert_eq!(*app.world().resource::<AppScreen>(), AppScreen::MainMenu);
    assert!(app.world().get_resource::<TestSector>().is_none());

    app.update();
    app.update();

    assert_eq!(app.world().resource::<FixedStepCount>().0, 0);
    assert!(app.world().get_resource::<TestSector>().is_none());
    let mut placeholders = app
        .world_mut()
        .query_filtered::<Entity, With<FutureAreaPlaceholder>>();
    let placeholder = placeholders
        .iter(app.world())
        .next()
        .expect("future area placeholder");
    assert!(
        !app.world()
            .entity(placeholder)
            .contains::<bevy::ui_widgets::Button>()
    );
}

#[test]
fn start_button_initializes_sector_once_and_preserves_it_on_return() {
    let mut app = screen_test_app();
    app.update(); // time baseline
    let start = screen_button(&mut app, AppScreen::Sector);
    activate(&mut app, start);

    assert_eq!(*app.world().resource::<AppScreen>(), AppScreen::Sector);
    let sector = app.world().resource::<TestSector>().clone();
    assert!(app.world().get::<Position>(sector.player).is_some());
    assert_eq!(app.world().resource::<FixedStepCount>().0, 2);

    request(&mut app, AppScreen::MainMenu);
    let steps_in_menu = app.world().resource::<FixedStepCount>().0;
    request(&mut app, AppScreen::Sector);
    assert_eq!(app.world().resource::<TestSector>().player, sector.player);
    assert_eq!(
        app.world().resource::<TestSector>().stations,
        sector.stations
    );
    assert_eq!(app.world().resource::<TestSector>().npcs, sector.npcs);
    assert!(app.world().resource::<FixedStepCount>().0 > steps_in_menu);
}

#[test]
fn settings_button_uses_the_existing_state_without_starting_the_sector() {
    let mut app = screen_test_app();
    app.update();
    app.world_mut().resource_mut::<UserSettings>().ui_scale = 1.15;
    app.world_mut().resource_mut::<UserSettings>().show_fps = true;
    let settings = settings_button(&mut app);
    activate(&mut app, settings);

    assert!(app.world().resource::<SettingsState>().open);
    assert_eq!(*app.world().resource::<AppScreen>(), AppScreen::MainMenu);
    assert_eq!(app.world().resource::<UserSettings>().ui_scale, 1.15);
    assert!(app.world().resource::<UserSettings>().show_fps);
    assert!(app.world().get_resource::<TestSector>().is_none());
    assert_eq!(app.world().resource::<FixedStepCount>().0, 0);
    assert!(app.world().resource::<ActionRequests>().items.is_empty());
}

#[test]
fn viewer_entry_and_back_replace_the_real_catalog_hierarchy() {
    let mut app = screen_test_app();
    app.update();
    let viewer = screen_button(&mut app, AppScreen::ModelViewer);
    activate(&mut app, viewer);

    assert_eq!(*app.world().resource::<AppScreen>(), AppScreen::ModelViewer);
    let state = app.world().resource::<ModelViewerState>();
    let root = state.root().expect("viewer catalog root");
    assert_eq!(state.selected_index(), 0);
    assert_eq!(state.selected_entry().id, viewer_entries()[0].id);
    assert_eq!(
        app.world().get::<Transform>(root).unwrap().translation,
        VIEWER_TARGET
    );
    assert!(std::ptr::eq(
        app.world().get::<CatalogModelRoot>(root).unwrap().entry,
        state.selected_entry()
    ));
    assert_eq!(app.world().resource::<FixedStepCount>().0, 0);

    let back = screen_button(&mut app, AppScreen::MainMenu);
    activate(&mut app, back);
    assert_eq!(*app.world().resource::<AppScreen>(), AppScreen::MainMenu);
    assert!(!app.world().entities().contains(root));
    assert!(app.world().resource::<ModelViewerState>().root().is_none());
}

#[test]
fn previous_next_wrap_and_despawn_the_previous_root() {
    let mut app = screen_test_app();
    app.update();
    let viewer = screen_button(&mut app, AppScreen::ModelViewer);
    activate(&mut app, viewer);
    let first = app.world().resource::<ModelViewerState>().root().unwrap();
    let yaw = app.world().resource::<ModelViewerState>().camera().yaw();
    let pitch = app.world().resource::<ModelViewerState>().camera().pitch();

    let last = previous_model(app.world_mut()).expect("previous wraps to last");
    assert_ne!(first, last);
    assert!(!app.world().entities().contains(first));
    {
        let state = app.world().resource::<ModelViewerState>();
        assert_eq!(
            state.selected_index(),
            viewer_entries().len() + crate::viewer_exhibits::EXHIBITS.len() - 1
        );
        assert_eq!(state.camera().yaw(), yaw);
        assert_eq!(state.camera().pitch(), pitch);
        assert_eq!(state.camera().target(), VIEWER_TARGET);
    }

    let first_again = next_model(app.world_mut()).expect("next wraps to first");
    assert!(!app.world().entities().contains(last));
    assert_eq!(
        app.world().resource::<ModelViewerState>().selected_index(),
        0
    );
    assert_eq!(
        app.world()
            .get::<CatalogModelRoot>(first_again)
            .unwrap()
            .entry
            .id,
        viewer_entries()[0].id
    );

    let second = next_model(app.world_mut()).expect("next selects second");
    assert_eq!(
        app.world().resource::<ModelViewerState>().selected_index(),
        1
    );
    assert!(!app.world().entities().contains(first_again));
    assert!(app.world().entities().contains(second));
}

#[test]
fn menu_and_viewer_block_fixed_steps_and_stale_m2_input() {
    let mut app = screen_test_app();
    app.update();
    let start = screen_button(&mut app, AppScreen::Sector);
    activate(&mut app, start);
    let sector = app.world().resource::<TestSector>().clone();
    let player_position = app.world().get::<Position>(sector.player).unwrap().0;
    let steps_in_sector = app.world().resource::<FixedStepCount>().0;

    {
        let world = app.world_mut();
        world.resource_mut::<ControlInput>().throttle = 1.0;
        world.resource_mut::<ControlInput>().dock_requested = true;
        world.resource_mut::<ActionRequests>().push(M2Action::Fire);
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::KeyE);
        keys.press(KeyCode::Space);

        let preserved = SimulationCommand::AssignTarget {
            owner: sector.player,
            hardpoint_index: 0,
            target: None,
        };
        world
            .resource_mut::<navpoint_simulation::CommandQueue>()
            .push(preserved);
        world
            .resource_mut::<navpoint_simulation::CommandQueue>()
            .push(SimulationCommand::SetWeaponEnabled {
                ship: sector.player,
                hardpoint_index: 0,
                enabled: true,
            });
        world
            .resource_mut::<navpoint_simulation::CommandResults>()
            .items
            .push(navpoint_simulation::CommandResult {
                command: preserved,
                result: Ok(navpoint_simulation::CommandSuccess::TargetAssigned),
            });
    }
    request(&mut app, AppScreen::MainMenu);

    assert_eq!(app.world().resource::<FixedStepCount>().0, steps_in_sector);
    assert_eq!(
        app.world().get::<Position>(sector.player).unwrap().0,
        player_position
    );
    assert_eq!(
        *app.world().resource::<ControlInput>(),
        ControlInput::default()
    );
    assert!(app.world().resource::<ActionRequests>().items.is_empty());
    assert!(
        app.world()
            .resource::<navpoint_simulation::CommandQueue>()
            .commands
            .iter()
            .any(|command| matches!(
                command,
                SimulationCommand::AssignTarget { target: None, .. }
            ))
    );
    assert!(
        !app.world()
            .resource::<navpoint_simulation::CommandQueue>()
            .commands
            .iter()
            .any(|command| matches!(
                command,
                SimulationCommand::SetWeaponEnabled { enabled: true, .. }
            ))
    );
    assert_eq!(
        app.world()
            .resource::<navpoint_simulation::CommandResults>()
            .items
            .len(),
        1
    );
    assert!(
        !app.world()
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyW)
    );
    assert!(
        app.world()
            .resource::<navpoint_simulation::CommandQueue>()
            .commands
            .iter()
            .all(|command| !matches!(
                command,
                SimulationCommand::SetModuleActive { active: true, .. }
                    | SimulationCommand::SetWeaponEnabled { enabled: true, .. }
                    | SimulationCommand::SetWeaponTrigger {
                        triggered: true,
                        ..
                    }
            ))
    );

    request(&mut app, AppScreen::ModelViewer);
    assert_eq!(app.world().resource::<FixedStepCount>().0, steps_in_sector);
    assert_eq!(
        *app.world().resource::<ControlInput>(),
        ControlInput::default()
    );
    assert!(app.world().resource::<ActionRequests>().items.is_empty());
}

#[test]
fn preserved_commands_run_before_disarm_without_firing_on_sector_return() {
    let mut app = screen_test_app();
    app.update();
    let start = screen_button(&mut app, AppScreen::Sector);
    activate(&mut app, start);
    let sector = app.world().resource::<TestSector>().clone();
    let player = sector.player;
    // The fixed gun of the Scout, whatever ship the game starts with.
    navpoint_simulation::initialize_ship_runtime(
        app.world_mut(),
        player,
        &navpoint_simulation::SCOUT_SHIP_CLASS,
    );
    let target = sector.npcs[0];
    let preserved = SimulationCommand::AssignTarget {
        owner: player,
        hardpoint_index: 0,
        target: Some(target),
    };

    let ammo_before = {
        let world = app.world_mut();
        let muzzle = muzzle_world_position(
            position(world, player),
            *world.get::<Heading>(player).unwrap(),
            &world
                .get::<ShipState>(player)
                .unwrap()
                .class
                .hardpoint_definitions[0],
        );
        let target_position = muzzle + Vec3::NEG_Z * 100.0;
        world.get_mut::<Position>(target).unwrap().0 = target_position;
        world.get_mut::<Velocity>(target).unwrap().0 = Vec3::ZERO;
        let mut npc = *world.get::<NpcShip>(target).unwrap();
        npc.waypoints = [target_position, target_position];
        npc.target_index = 0;
        *world.get_mut::<NpcShip>(target).unwrap() = npc;
        world.get_mut::<ShipState>(target).unwrap().hull = 100.0;

        let mut inventory = world.get::<ModuleInventory>(player).unwrap().clone();
        let module_id = inventory.hardpoints[0].module_instance_id.unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
        let hardpoint = &mut inventory.hardpoints[0];
        hardpoint.target = Some(target);
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.charge = FIXED_PULSE_WEAPON.required_charge_energy();
        hardpoint.cooldown_remaining = 0.0;
        let ammo = hardpoint.ammo;
        world.entity_mut(player).insert(inventory);
        world
            .resource_mut::<navpoint_simulation::CommandQueue>()
            .push(preserved);
        ammo
    };

    request(&mut app, AppScreen::MainMenu);
    {
        let queue = app.world().resource::<navpoint_simulation::CommandQueue>();
        assert_eq!(queue.commands.front(), Some(&preserved));
        assert!(queue.commands.iter().skip(1).any(|command| matches!(
            command,
            SimulationCommand::SetWeaponTrigger {
                triggered: false,
                ..
            }
        )));
        assert!(queue.commands.iter().skip(1).any(|command| matches!(
            command,
            SimulationCommand::SetWeaponEnabled { enabled: false, .. }
        )));
    }

    request(&mut app, AppScreen::Sector);
    let inventory = app.world().get::<ModuleInventory>(player).unwrap();
    let hardpoint = &inventory.hardpoints[0];
    assert_eq!(hardpoint.target, Some(target));
    assert!(!hardpoint.enabled);
    assert!(!hardpoint.triggered);
    assert_eq!(hardpoint.ammo, ammo_before);
    assert_eq!(app.world().get::<ShipState>(target).unwrap().hull, 100.0);
}

#[test]
fn viewer_catalog_text_is_ascii_without_unmapped_characters() {
    assert_eq!(
        ascii_ui_text("Spähpfeil · Träger – H70"),
        "Spaehpfeil - Traeger - H70"
    );
    for entry in catalog_entries() {
        let name = ascii_ui_text(entry.display_name);
        assert!(name.is_ascii(), "non-ASCII viewer name: {name}");
        assert!(
            !name.contains('?'),
            "unmapped character in {} / {}",
            entry.id,
            entry.display_name
        );
        assert!(entry.id.is_ascii(), "non-ASCII catalog ID: {}", entry.id);
    }
}

#[test]
fn orbit_camera_clamps_zoom_and_pitch_while_looking_at_the_fixed_target() {
    let mut camera = OrbitCamera::default();
    let initial_yaw = camera.yaw();
    camera.orbit(Vec2::new(25.0, 10.0));
    assert_ne!(camera.yaw(), initial_yaw);

    camera.orbit_radians(0.0, f32::MAX);
    assert_eq!(camera.pitch(), MAX_ORBIT_PITCH);
    camera.zoom(0.000_001);
    assert_eq!(camera.distance(), MIN_ORBIT_DISTANCE);
    camera.zoom(1_000.0);
    assert_eq!(camera.distance(), MAX_ORBIT_DISTANCE);

    let transform = camera.transform();
    let direction = (VIEWER_TARGET - transform.translation).normalize();
    let forward = transform.rotation * Vec3::NEG_Z;
    assert!(forward.dot(direction) > 0.999);
    assert_eq!(camera.target(), VIEWER_TARGET);
}
