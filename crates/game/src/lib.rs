mod actions;
mod armory;
mod build_anim;
mod build_crew;
mod build_panel;
mod build_plan;
#[cfg(test)]
mod build_tests;
mod build_view;
mod cargo_containers;
mod cargo_panel;
mod combat_beams;
mod construction_view;
mod controls;
mod coupling;
mod decoys;
mod docks;
mod drones;
mod escape_capsules;
mod fleet_assets;
mod fleet_manifest_data;
mod freight_terminal;
mod hangar;
mod hardpoint_view;
mod hud;
mod landing_gear;
mod lod;
mod logging;
mod menu;
mod miner_asset;
mod mining_view;
pub mod model_catalog;
pub mod model_viewer;
mod models;
mod order_panel;
mod ordnance;
mod projectors;
mod rcs;
mod salvage_pod;
mod save_load;
mod scout_asset;
#[cfg(test)]
mod screen_tests;
mod screens;
mod settings;
mod settings_store;
mod shield_view;
mod ship_layout_data;
mod ship_layouts;
#[cfg(test)]
mod ship_presentation_tests;
mod ship_switch;
mod skybox;
mod station_turrets;
mod thrusters;
mod viewer_exhibits;
mod weapon_assets;
mod yard_view;
mod zoom;

pub use screens::AppScreen;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy::render::view::{DebandDither, Tonemapping};
use bevy::window::WindowResolution;
use models::{npc_color, station_color};
use navpoint_simulation::{
    Activity, EscapePodEjected, FIXED_DELTA_SECONDS, Heading, NpcShip, PlayerShip, Position,
    SectorBounds, SimulationEvents, Station, step,
};

/// Input capture and action processing run in one explicitly ordered PreUpdate
/// chain: after picking has dispatched its deferred pointer/Activate observers
/// (the MENU button opens the modal and queues Disarm there) and after the
/// keyboard input systems, and before `RunFixedMainLoop`.  PreUpdate always
/// runs before `RunFixedMainLoop` in `MainScheduleOrder`, so an armed charged
/// weapon or stale flight/dock input can never act on the MENU-opening frame
/// or on its accumulated catch-up steps.  `step_simulation` stays solely in
/// FixedUpdate and the result/event drains stay in Update.
pub(crate) struct InputPipelinePlugin;

impl Plugin for InputPipelinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            (
                // Apply the picking systems' command buffers so their
                // Pointer* observers run before any input reader.
                ApplyDeferred,
                // Apply the triggers those observers queued through the world
                // command queue (for example Activate -> open_settings) so the
                // modal state and Disarm request are visible below.
                flush_picking_observers,
                screens::read_screen_keyboard,
                model_viewer::process_viewer_requests,
                screens::apply_screen_request,
                actions::read_action_keyboard,
                actions::process_action_requests,
                actions::arm_automatic_mounts,
                controls::read_input,
                controls::read_thruster_keys,
                cargo_containers::read_cargo_key,
                freight_terminal::read_terminal_keys,
                (
                    salvage_pod::read_salvage_key,
                    decoys::read_decoy_key,
                    ship_switch::read_switch_key,
                )
                    .chain(),
                model_viewer::read_keyboard_input,
                model_viewer::sync_viewer_camera,
            )
                .chain()
                .after(bevy::picking::PickingSystems::Last)
                .after(bevy::input::InputSystems),
        );
    }
}

/// Flush the world command queue so deferred observer triggers queued during
/// picking (Activate on the MENU/action buttons, dock button, sliders) take
/// effect before the input chain reads modal state and control input.
fn flush_picking_observers(world: &mut World) {
    world.flush();
}

#[bevy_main]
pub fn main() {
    let default_plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: format!(
                    "Navpoint {}",
                    option_env!("NAVPOINT_BUILD_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
                ),
                resolution: WindowResolution::new(1100, 700),
                ..default()
            }),
            ..default()
        })
        // Desktop: relative to the crate manifest (crates/game), so
        // this points at the repository's released runtime assets.
        // Android ignores `file_path` and reads the same relative
        // paths from the APK assets, where the Gradle assets source
        // packs assets/runtime unchanged.
        .set(bevy::asset::AssetPlugin {
            file_path: "../../assets/runtime".to_string(),
            ..default()
        })
        .set(logging::log_plugin());
    #[cfg(target_os = "android")]
    let default_plugins = default_plugins.set(bevy::app::TaskPoolPlugin {
        task_pool_options: bevy::app::TaskPoolOptions {
            min_total_threads: 1,
            max_total_threads: 3,
            io: bevy::app::TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 1,
                percent: 0.25,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
            async_compute: bevy::app::TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 1,
                percent: 0.25,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
            // Keep compute single-threaded on Android to prevent futex/scheduler
            // thrashing and thermal throttling on big.MID.LITTLE SoCs.
            compute: bevy::app::TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 1,
                percent: 1.0,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
        },
    });
    let mut app = App::new();
    app.add_plugins(default_plugins)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(screens::ScreensPlugin)
        .add_plugins(menu::MenuPlugin)
        .add_plugins(model_viewer::ModelViewerPlugin)
        .add_plugins(controls::ControlPlugin)
        .add_plugins(settings::SettingsPlugin)
        .add_plugins(actions::ActionPlugin)
        .add_plugins(zoom::CameraZoomPlugin)
        .add_plugins(InputPipelinePlugin)
        .add_plugins(hud::HudPlugin)
        .add_plugins(cargo_panel::CargoPanelPlugin)
        .add_systems(
            Startup,
            (
                docks::spawn_guidance_panel,
                station_turrets::spawn_warning_panel,
            ),
        )
        .add_plugins(hardpoint_view::HardpointViewPlugin)
        .add_systems(
            Update,
            (
                coupling::update_coupling_hint,
                coupling::update_coupling_tubes,
            )
                .run_if(screens::in_sector)
                .before(docks::update_guidance_panel),
        )
        .init_resource::<combat_beams::PendingWeaponBeams>()
        .init_resource::<ordnance::PendingOrdnanceEvents>()
        .init_resource::<combat_beams::ActiveCombatBeams>()
        .init_resource::<shield_view::PendingShieldHits>()
        .insert_resource(Time::<Fixed>::from_seconds(f64::from(FIXED_DELTA_SECONDS)))
        .add_systems(Startup, (setup, logging::log_startup).chain())
        .add_systems(FixedUpdate, step_simulation.run_if(screens::in_sector))
        .add_systems(
            Update,
            (
                (
                    logging::log_fps,
                    models::sync_lighting_mode,
                    present_sector.run_if(screens::in_sector),
                    (zoom::read_orbit_keys, follow_player)
                        .chain()
                        .run_if(screens::in_sector),
                    skybox::sync_sector_skybox.run_if(screens::in_sector),
                    models::sync_models.run_if(screens::in_sector),
                    fleet_assets::sync_fleet_assets.run_if(screens::in_sector_or_viewer),
                    (
                        cargo_containers::attach_cargo_containers
                            .run_if(screens::in_sector_or_viewer),
                        cargo_containers::sync_sim_containers,
                        cargo_containers::remove_orphan_models.run_if(screens::in_sector_or_viewer),
                        cargo_containers::animate_viewer_containers
                            .run_if(screens::in_sector_or_viewer),
                        cargo_containers::animate_berthed_containers
                            .run_if(screens::in_sector_or_viewer),
                        cargo_containers::emit_container_puffs.run_if(screens::in_sector_or_viewer),
                        projectors::attach_projectors.run_if(screens::in_sector_or_viewer),
                        projectors::sync_station_projectors.run_if(screens::in_sector_or_viewer),
                        projectors::animate_projectors.run_if(screens::in_sector_or_viewer),
                        projectors::draw_tractor_beams.run_if(screens::in_sector_or_viewer),
                        docks::sync_docks,
                        yard_view::sync_yard_ships,
                        construction_view::sync_construction,
                        docks::draw_approach_point.run_if(screens::in_sector),
                        docks::update_guidance_panel,
                        station_turrets::sync_station_turrets,
                        station_turrets::rig_station_turrets,
                        station_turrets::update_warning_panel,
                        salvage_pod::sync_salvage_pod.run_if(screens::in_sector),
                        salvage_pod::emit_salvage_puffs.run_if(screens::in_sector),
                    ),
                    scout_asset::sync_scout_model.run_if(screens::in_sector),
                    scout_asset::sync_scout_lods.run_if(screens::in_sector),
                    miner_asset::sync_miner_model.run_if(screens::in_sector),
                    lod::update_lods.run_if(screens::in_sector),
                    mining_view::sync_mining_beams.run_if(screens::in_sector),
                    hardpoint_view::reconcile_hardpoint_views.run_if(screens::in_sector),
                    weapon_assets::sync_weapon_models.run_if(screens::in_sector),
                    hardpoint_view::sync_aim_pivots.run_if(screens::in_sector),
                    (
                        weapon_assets::sync_articulated_turrets,
                        weapon_assets::sync_muzzle_nodes,
                    )
                        .run_if(screens::in_sector),
                    models::sync_escape_pod_visuals.run_if(screens::in_sector),
                    (
                        escape_capsules::attach_escape_capsules
                            .run_if(screens::in_sector_or_viewer),
                        escape_capsules::launch_ejected_capsules.run_if(screens::in_sector),
                        escape_capsules::animate_capsules.run_if(screens::in_sector_or_viewer),
                        hangar::attach_hangars.run_if(screens::in_sector_or_viewer),
                        hangar::animate_hangars.run_if(screens::in_sector_or_viewer),
                        (
                            drones::attach_drone_bays,
                            drones::animate_drones,
                            landing_gear::attach_landing_gear,
                            landing_gear::follow_dock_gear.run_if(screens::in_sector),
                            landing_gear::animate_landing_gear,
                        )
                            .chain()
                            .run_if(screens::in_sector_or_viewer),
                        thrusters::emit_puffs.run_if(screens::in_sector_or_viewer),
                        rcs::attach_nozzles.run_if(screens::in_sector_or_viewer),
                        rcs::emit_rcs_puffs.run_if(screens::in_sector_or_viewer),
                        thrusters::animate_puffs.run_if(screens::in_sector_or_viewer),
                    )
                        .chain(),
                )
                    .chain(),
                (
                    logging::log_simulation_state.run_if(screens::in_sector),
                    draw_sector.run_if(screens::in_sector),
                    hardpoint_view::draw_hardpoint_arcs.run_if(screens::in_sector),
                    actions::reapply_target_after_mount.run_if(screens::in_sector),
                    logging::drain_m2_events.run_if(screens::in_sector),
                    (
                        combat_beams::sync_combat_beams,
                        ordnance::sync_ordnance,
                        ordnance::draw_ordnance,
                    )
                        .run_if(screens::in_sector),
                    shield_view::sync_shield_bubbles.run_if(screens::in_sector),
                    // Ejection feedback is applied after older command results so
                    // they cannot overwrite the newest EJECT outcome in the HUD.
                    log_events.run_if(screens::in_sector),
                    hud::apply_m2_ui_scale.run_if(screens::in_sector),
                    hud::update_hud.run_if(screens::in_sector),
                    hud::update_action_labels.run_if(screens::in_sector),
                    hud::update_action_button_colors.run_if(screens::in_sector),
                )
                    .chain(),
            )
                .chain(),
        );
    #[cfg(target_os = "android")]
    {
        use bevy::app::{
            First, FixedFirst, FixedLast, FixedPostUpdate, FixedPreUpdate, FixedUpdate, Last,
            PostUpdate, PreUpdate, RunFixedMainLoop, Update,
        };
        use bevy::ecs::schedule::SingleThreadedExecutor;
        macro_rules! single_threaded {
            ($($label:expr),* $(,)?) => {
                $(
                    if let Some(schedule) = app.get_schedule_mut($label) {
                        schedule.set_executor(SingleThreadedExecutor::new());
                    }
                )*
            };
        }
        single_threaded!(
            First,
            PreUpdate,
            RunFixedMainLoop,
            FixedFirst,
            FixedPreUpdate,
            FixedUpdate,
            FixedPostUpdate,
            FixedLast,
            Update,
            PostUpdate,
            Last,
        );
    }
    app.run();
}

fn setup(world: &mut World) {
    // Lighting and the camera are screen-independent.  Sector entities and
    // their models are created only by the first Start transition.
    models::spawn_lighting(world);
    #[cfg_attr(not(target_os = "android"), allow(unused_mut))]
    let mut camera = world.spawn((
        screens::AppCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            far: 12_000.0,
            ..default()
        }),
        Tonemapping::None,
        DebandDither::Disabled,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.015, 0.025, 0.055)),
            ..default()
        },
        screens::menu_camera_transform(),
    ));
    #[cfg(target_os = "android")]
    camera.insert(Msaa::Off);
    let _ = camera;
}

fn step_simulation(world: &mut World) {
    // Keep a defensive check in addition to the FixedUpdate run condition:
    // direct/headless callers must never step a menu or an uninitialized sector.
    if !world
        .get_resource::<AppScreen>()
        .is_some_and(|screen| *screen == AppScreen::Sector)
        || world
            .get_resource::<navpoint_simulation::TestSector>()
            .is_none()
    {
        return;
    }
    step(world);
}

/// Present newly loaded sector content.  The simulation bumps
/// `SectorGeneration` on every sector load (initial and after jumpgate
/// transitions); the previous sector's entities — including their visual
/// children — were already despawned by the simulation, so presentation is a
/// pure "spawn visuals for everything not yet presented" pass.  Idempotent
/// per entity, so the persistent player keeps its existing visuals.
fn present_sector(world: &mut World) {
    let generation = world
        .get_resource::<navpoint_simulation::SectorGeneration>()
        .map_or(0, |generation| generation.0);
    let presented = world
        .get_resource::<PresentedSectorGeneration>()
        .map_or(0, |presented| presented.0);
    let changed = models::strip_changed_ships(world);
    let has_unpresented_ship = {
        let mut query = world.query_filtered::<Entity, (
            With<navpoint_simulation::ShipState>,
            Without<models::Presented>,
        )>();
        query.iter(world).next().is_some()
    };
    if generation == presented && !changed && !has_unpresented_ship {
        return;
    }
    models::spawn_models(world);
    fleet_assets::present_showroom_ships(world);
    hardpoint_view::spawn_hardpoint_views(world);
    world.insert_resource(PresentedSectorGeneration(generation));
}

/// Bookkeeping of the last presented sector generation.
#[derive(Resource, Default)]
pub(crate) struct PresentedSectorGeneration(pub(crate) u64);

fn follow_player(
    sector: Option<Res<navpoint_simulation::TestSector>>,
    players: Query<
        (&Position, &Heading, Option<&navpoint_simulation::ShipState>),
        With<PlayerShip>,
    >,
    zoom: Res<zoom::SectorCameraZoom>,
    orbit: Res<zoom::CameraOrbit>,
    mut cameras: Query<&mut Transform, With<screens::AppCamera>>,
) {
    // Ships set by code carry the marker too: the sector names the flown one.
    let flown = sector.and_then(|sector| players.get(sector.player).ok());
    let Some((position, heading, state)) = flown.or_else(|| players.iter().next()) else {
        return;
    };
    let Some(mut transform) = cameras.iter_mut().next() else {
        return;
    };
    // Long ships need the camera further out.
    let size = match state.map(|state| state.class.id) {
        Some(navpoint_simulation::ShipClassId::Hauler) => 1.8,
        Some(class) => navpoint_simulation::model_of(class)
            .map_or(1.0, |model| ((model.max.z - model.min.z) / 96.0).max(1.0)),
        None => 1.0,
    };
    let chase = screens::camera_transform(position.0, *heading, zoom.factor() * size);
    *transform = orbit.apply(chase, position.0, heading.rotation());
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_sector(
    mut gizmos: Gizmos,
    bounds: Res<SectorBounds>,
    stations: Query<(&Position, &Station)>,
    asteroids: Query<(&Position, &navpoint_simulation::Asteroid)>,
    gates: Query<(&Position, &navpoint_simulation::JumpGate)>,
    players: Query<&Position, With<PlayerShip>>,
    npcs: Query<
        (
            &Position,
            &Activity,
            &NpcShip,
            Has<navpoint_simulation::NpcMiner>,
        ),
        // Freighters have no patrol route to show.
        (
            Without<EscapePodEjected>,
            Without<navpoint_simulation::Freighter>,
        ),
    >,
    mining_beams: Query<&navpoint_simulation::MiningBeams>,
) {
    let half_extents = bounds.half_extents;
    let ground_y = -half_extents.y;
    let grid_color = Color::srgb(0.07, 0.12, 0.2);
    let step = if half_extents.x > 1000.0 {
        200.0
    } else {
        100.0
    };
    let count_x = (half_extents.x / step).floor() as i32;
    let count_z = (half_extents.z / step).floor() as i32;
    for index in -count_x..=count_x {
        let x = index as f32 * step;
        gizmos.line(
            Vec3::new(x, ground_y, -half_extents.z),
            Vec3::new(x, ground_y, half_extents.z),
            grid_color,
        );
    }
    for index in -count_z..=count_z {
        let z = index as f32 * step;
        gizmos.line(
            Vec3::new(-half_extents.x, ground_y, z),
            Vec3::new(half_extents.x, ground_y, z),
            grid_color,
        );
    }
    gizmos.cube(
        Transform::from_scale(half_extents * 2.0),
        Color::srgb(0.25, 0.45, 0.65),
    );

    let gate_color = Color::srgb(0.55, 0.3, 0.95);
    for (position, gate) in &gates {
        let ground = Vec3::new(position.0.x, ground_y, position.0.z);
        gizmos.line(ground, position.0, gate_color);
        gizmos.sphere(
            Isometry3d::from_translation(position.0),
            gate.trigger_radius,
            gate_color,
        );
    }

    for (position, station) in &stations {
        let color = station_color(station.id);
        let ground = Vec3::new(position.0.x, ground_y, position.0.z);
        gizmos.line(ground, position.0, color);
        gizmos
            .sphere(
                Isometry3d::from_translation(position.0),
                station.docking_radius,
                color,
            )
            .resolution(24);
        gizmos.line(ground - Vec3::X * 24.0, ground + Vec3::X * 24.0, color);
        gizmos.line(ground - Vec3::Z * 24.0, ground + Vec3::Z * 24.0, color);
    }

    let asteroid_hitbox_color = Color::srgba(0.95, 0.58, 0.22, 0.45);
    for (position, asteroid) in &asteroids {
        let ground = Vec3::new(position.0.x, ground_y, position.0.z);
        gizmos.line(ground, position.0, asteroid_hitbox_color);
        gizmos
            .sphere(
                Isometry3d::from_translation(position.0),
                asteroid.radius,
                asteroid_hitbox_color,
            )
            .resolution(20);
    }

    let beam_core_color = Color::srgb(1.0, 0.92, 0.55);
    for active in &mining_beams {
        for beam in &active.beams {
            gizmos.line(beam.start, beam.end, beam_core_color);
        }
    }

    let player_pos = players.iter().next().map_or(Vec3::ZERO, |p| p.0);
    let route_max_dist_sq = 280.0_f32 * 280.0_f32;
    for (position, activity, npc, is_miner) in &npcs {
        if *activity == Activity::Active
            && !is_miner
            && position.0.distance_squared(player_pos) <= route_max_dist_sq
        {
            gizmos.line(
                position.0,
                npc.waypoints[npc.target_index],
                npc_color(*activity),
            );
        }
    }
}

fn log_events(world: &mut World) {
    if let Some(selected) = world
        .get_resource::<actions::TargetControlState>()
        .and_then(|t| t.selected)
        && world.get_entity(selected).is_err()
    {
        world.resource_mut::<actions::TargetControlState>().selected = None;
    }
    world.init_resource::<SimulationEvents>();
    let events = std::mem::take(&mut world.resource_mut::<SimulationEvents>().items);
    for event in events {
        match event {
            navpoint_simulation::SimulationEvent::Coupled { ship, partner } => {
                info!("Coupled {ship:?} to {partner:?}");
            }
            navpoint_simulation::SimulationEvent::Uncoupled { ship, partner } => {
                info!("Uncoupled {ship:?} from {partner:?}");
            }
            navpoint_simulation::SimulationEvent::Docked { station } => {
                info!("Docked at {station:?}");
            }
            navpoint_simulation::SimulationEvent::Undocked { station } => {
                info!("Undocked from {station:?}");
            }
            navpoint_simulation::SimulationEvent::ShipChanged { from, to } => {
                info!("Left {from:?} for {to:?}");
                if let Some(mut targets) = world.get_resource_mut::<actions::TargetControlState>() {
                    targets.selected = None;
                }
                // Throttle and stick of the ship left behind do not carry over.
                controls::neutralize_controls(world);
            }
            navpoint_simulation::SimulationEvent::EscapePodEjected { ship } => {
                info!(
                    target: "navpoint::simulation",
                    ship = ?ship,
                    "Escape pod ejected; hull commands disabled"
                );
                // The simulation already cleared every ship/station weapon
                // reference. Only the app-owned selection remains here.
                if let Some(mut targets) = world.get_resource_mut::<actions::TargetControlState>()
                    && targets.selected == Some(ship)
                {
                    targets.selected = None;
                }
                let player = world.get::<PlayerShip>(ship).is_some();
                world.init_resource::<actions::CommandFeedback>();
                let mut feedback = world.resource_mut::<actions::CommandFeedback>();
                feedback.last_error = None;
                feedback.last_result = Some(
                    if player {
                        "SCHIFF VERLOREN - in der Rettungskapsel (F9 laedt)"
                    } else {
                        "EJECT OK - NPC commands disabled"
                    }
                    .to_string(),
                );
            }
            navpoint_simulation::SimulationEvent::EscapePodEjectionFailed { ship, error } => {
                bevy::log::error!(
                    target: "navpoint::commands",
                    ship = ?ship,
                    ?error,
                    "Escape pod ejection rejected"
                );
                world.init_resource::<actions::CommandFeedback>();
                let mut feedback = world.resource_mut::<actions::CommandFeedback>();
                feedback.last_result = None;
                feedback.last_error = Some(format!("EJECT: {error:?}"));
            }
            navpoint_simulation::SimulationEvent::DockingRefusedContainers { ship } => {
                if world.get::<PlayerShip>(ship).is_some() {
                    world.init_resource::<actions::CommandFeedback>();
                    let mut feedback = world.resource_mut::<actions::CommandFeedback>();
                    feedback.last_result = None;
                    feedback.last_error =
                        Some("DOCK: erst Frachtcontainer abwerfen (C)".to_string());
                }
            }
            navpoint_simulation::SimulationEvent::DockingRefusedConstruction { ship } => {
                if world.get::<PlayerShip>(ship).is_some() {
                    world.init_resource::<actions::CommandFeedback>();
                    let mut feedback = world.resource_mut::<actions::CommandFeedback>();
                    feedback.last_result = None;
                    feedback.last_error = Some("DOCK: Bucht belegt, hier wird gebaut".to_string());
                }
            }
            navpoint_simulation::SimulationEvent::SectorTransition { from, to } => {
                info!(
                    target: "navpoint::simulation",
                    from,
                    to,
                    "Sector transition; previous sector stored, target sector loaded"
                );
                // Targets selected in the previous sector are gone with it;
                // the simulation already cleared every hardpoint target.
                if let Some(mut targets) = world.get_resource_mut::<actions::TargetControlState>() {
                    targets.selected = None;
                }
            }
            navpoint_simulation::SimulationEvent::OrderDelivered { order, good, units } => {
                let name = navpoint_simulation::good_by_id(good).map_or(good, |good| good.name);
                info!(target: "navpoint::simulation", order, good, units, "Order delivered");
                world.init_resource::<actions::CommandFeedback>();
                let mut feedback = world.resource_mut::<actions::CommandFeedback>();
                feedback.last_error = None;
                feedback.last_result = Some(format!("AUFTRAG #{order} geliefert: {units} {name}"));
            }
            navpoint_simulation::SimulationEvent::NpcTrade {
                npc,
                station,
                sector,
                cargo_id,
                quantity,
                bought,
            } => {
                let action = if bought { "bought" } else { "sold" };
                info!(
                    target: "navpoint::simulation",
                    ?npc,
                    ?station,
                    sector,
                    cargo_id,
                    quantity,
                    action,
                    "NPC trader completed cargo trade"
                );
            }
            navpoint_simulation::SimulationEvent::ConstructionFinished {
                builder,
                sector,
                slot,
                product,
            } => {
                info!(
                    target: "navpoint::simulation",
                    ?builder,
                    sector,
                    slot,
                    ?product,
                    "Construction finished"
                );
                world.init_resource::<actions::CommandFeedback>();
                let mut feedback = world.resource_mut::<actions::CommandFeedback>();
                feedback.last_error = None;
                feedback.last_result = Some(format!("BAU: {} fertig", product.name()));
            }
            navpoint_simulation::SimulationEvent::NpcSectorTransition { from, to } => {
                info!(
                    target: "navpoint::simulation",
                    from,
                    to,
                    "NPC trader jumped across jumpgate"
                );
                // Trigger an idempotent visual pass so NPCs arriving in the
                // active sector get meshes immediately.
                models::spawn_models(world);
                hardpoint_view::spawn_hardpoint_views(world);
            }
            navpoint_simulation::SimulationEvent::OreMined {
                miner,
                asteroid_id,
                sector,
                quantity,
            } => {
                info!(
                    target: "navpoint::simulation",
                    ?miner,
                    asteroid_id,
                    sector,
                    quantity,
                    "Mining ship extracted ore from asteroid"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        actions::{
            ActionPlugin, CommandFeedback, M2Action, TargetControlState, WeaponControlState,
        },
        logging::LogBuffer,
        settings::{SettingsState, open_settings},
    };
    use bevy::{
        camera::NormalizedRenderTarget,
        input::{
            ButtonState,
            keyboard::{Key, KeyboardInput},
        },
        picking::{
            backend::HitData,
            pointer::{Location, PointerId},
        },
        time::{TimePlugin, TimeUpdateStrategy},
        ui::Pressed,
        ui_widgets::{Button, ButtonPlugin, observe},
    };
    use navpoint_simulation::{
        ControlInput, DockedTo, EscapePodEjected, EscapePodRequestQueue, FIXED_PULSE_WEAPON,
        ModuleInventory, ShipState, Velocity, muzzle_world_position, position, spawn_game_sector,
    };

    #[derive(Resource, Default)]
    struct FixedStepCount(usize);

    /// The player flies into the jumpgate, the simulation unloads the old
    /// sector and loads the blue sector, and the presentation layer attaches
    /// visuals to exactly the new entities without duplicating the persistent
    /// player's visuals.
    #[test]
    fn sector_transition_is_presented_without_player_duplicates() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Assets<Gltf>>();
        world.init_resource::<PresentedSectorGeneration>();
        navpoint_simulation::spawn_game_sector(&mut world);
        present_sector(&mut world);

        let player = world
            .resource::<navpoint_simulation::TestSector>()
            .clone()
            .player;
        let count_player_children = |world: &mut World| {
            let mut query = world.query::<&bevy::ecs::hierarchy::ChildOf>();
            query
                .iter(world)
                .filter(|child| child.parent() == player)
                .count()
        };
        let player_children_before = count_player_children(&mut world);

        // Fly into the gate: one fixed step performs the transition.
        let gate = world
            .resource::<navpoint_simulation::TestSector>()
            .clone()
            .gates[0];
        let gate_position = navpoint_simulation::position(&world, gate);
        navpoint_simulation::set_motion(&mut world, player, gate_position, Vec3::ZERO);
        step(&mut world);
        let sector = world.resource::<navpoint_simulation::TestSector>().clone();
        assert_eq!(sector.id, navpoint_simulation::BLUE_SECTOR);

        present_sector(&mut world);

        // The persistent player was not presented a second time.
        assert_eq!(count_player_children(&mut world), player_children_before);
        // The blue station and the gate back received fresh visuals.
        assert_eq!(sector.stations.len(), 1);
        assert!(
            world
                .get::<crate::models::Presented>(sector.stations[0])
                .is_some()
        );
        assert_eq!(sector.gates.len(), 2);
        let gate_children = {
            let mut query = world.query::<(Entity, &bevy::ecs::hierarchy::ChildOf)>();
            query
                .iter(&world)
                .filter(|(_, child)| child.parent() == sector.gates[0])
                .map(|(entity, _)| entity)
                .collect::<Vec<_>>()
        };
        assert_eq!(gate_children.len(), 2);
        for child in gate_children {
            assert!(world.get::<crate::models::GateVisual>(child).is_some());
        }
        // Presenting again changes nothing.
        present_sector(&mut world);
        assert_eq!(count_player_children(&mut world), player_children_before);
    }

    fn count_fixed_steps(mut count: ResMut<FixedStepCount>) {
        count.0 += 1;
    }

    /// Headless app with the same schedule wiring as `main()`: the ordered
    /// PreUpdate input chain, `step_simulation` solely in FixedUpdate and the
    /// result drains in Update.  `FixedTimesteps(2)` accumulates exactly two
    /// fixed steps per frame so catch-up behavior is exercised every update.
    /// The very first update only establishes the time baseline and runs zero
    /// fixed steps; every later update runs exactly two.
    fn schedule_test_app() -> App {
        // These tests run the real log-emitting systems without a capturing
        // subscriber; install the permissive process-global subscriber first
        // so their emissions cannot poison tracing's global callsite interest
        // cache for the log-capture tests running in parallel.
        logging::ensure_global_log_subscriber();
        let mut app = App::new();
        app.add_plugins(TimePlugin)
            // Real input/picking plugins so the PreUpdate set configurations
            // (InputSystems, PickingSystems::*) match the game app.
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins(bevy::picking::PickingPlugin)
            .insert_resource(Time::<Fixed>::from_seconds(f64::from(FIXED_DELTA_SECONDS)))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(2))
            .insert_resource(AppScreen::Sector)
            .init_resource::<screens::ScreenRequests>()
            .init_resource::<model_viewer::ModelViewerState>()
            .add_message::<AppExit>()
            .init_resource::<LogBuffer>()
            .init_resource::<SettingsState>()
            .init_resource::<FixedStepCount>()
            .add_plugins(ButtonPlugin)
            .add_plugins(ActionPlugin)
            .add_plugins(InputPipelinePlugin)
            .add_systems(
                FixedUpdate,
                (step_simulation, count_fixed_steps)
                    .chain()
                    .run_if(screens::in_sector),
            )
            .add_systems(
                Update,
                (
                    actions::reapply_target_after_mount,
                    logging::drain_m2_events,
                    log_events,
                )
                    .chain(),
            );
        spawn_game_sector(app.world_mut());
        app
    }

    fn pointer(position: Vec2) -> Pointer {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1100,
                    height: 700,
                },
                position,
            },
        )
    }

    fn hit(camera: Entity) -> HitData {
        HitData {
            camera,
            depth: 0.0,
            position: None,
            normal: None,
            extra: None,
        }
    }

    fn press_pointer(app: &mut App, entity: Entity, camera: Entity) {
        app.world_mut().trigger(PointerPress {
            entity,
            pointer: pointer(Vec2::ZERO),
            button: PointerButton::Primary,
            hit: hit(camera),
            count: 1,
        });
    }

    fn click_pointer(app: &mut App, entity: Entity, camera: Entity) {
        app.world_mut().trigger(PointerClick {
            entity,
            pointer: pointer(Vec2::ZERO),
            button: PointerButton::Primary,
            hit: hit(camera),
            duration: std::time::Duration::from_millis(10),
            count: 1,
        });
        app.world_mut().trigger(PointerRelease {
            entity,
            pointer: pointer(Vec2::ZERO),
            button: PointerButton::Primary,
            hit: hit(camera),
        });
    }

    fn stationary_target(world: &mut World, target: Entity, position: Vec3) {
        world.get_mut::<Position>(target).unwrap().0 = position;
        world.get_mut::<Velocity>(target).unwrap().0 = Vec3::ZERO;
        let mut npc = *world.get::<NpcShip>(target).unwrap();
        npc.waypoints = [position, position];
        npc.target_index = 0;
        *world.get_mut::<NpcShip>(target).unwrap() = npc;
    }

    /// Arm the fixed-forward hardpoint 0 with a full charge and a valid,
    /// stationary target dead ahead, mirroring the simulation turret fixture.
    fn arm_charged_weapon_with_target(app: &mut App) -> (Entity, Entity) {
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let player = sector.player;
        let target = sector.npcs[0];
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
        stationary_target(world, target, muzzle + Vec3::NEG_Z * 100.0);
        world.get_mut::<ShipState>(target).unwrap().hull = 100.0;
        if let Some(mut shield) = world.get_mut::<navpoint_simulation::ShieldState>(target) {
            shield.current = 0.0;
            shield.delay_remaining = shield.regen_delay_seconds;
        }
        let mut inventory = world.get::<ModuleInventory>(player).unwrap().clone();
        let module_id = inventory.hardpoints[0].module_instance_id.unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
        let hardpoint = &mut inventory.hardpoints[0];
        hardpoint.target = Some(target);
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.charge = FIXED_PULSE_WEAPON.required_charge_energy();
        hardpoint.cooldown_remaining = 0.0;
        world.entity_mut(player).insert(inventory);
        (player, target)
    }

    /// Control case: the armed, charged fixture genuinely fires during the two
    /// accumulated fixed steps when no MENU activation interferes.
    #[test]
    fn armed_charged_weapon_fires_during_accumulated_fixed_steps() {
        let mut app = schedule_test_app();
        let (_player, target) = arm_charged_weapon_with_target(&mut app);

        app.update(); // time baseline frame: zero fixed steps
        assert_eq!(app.world().resource::<FixedStepCount>().0, 0);
        app.update(); // two accumulated fixed steps

        assert_eq!(app.world().resource::<FixedStepCount>().0, 2);
        // CombatEvents are drained every Update, so the persistent ammo/hull
        // state is the proof that exactly one shot fired.
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let inventory = app.world().get::<ModuleInventory>(sector.player).unwrap();
        assert!(inventory.hardpoints[0].cooldown_remaining > 0.0);
        // Energy damage does 80 % against a bare hull.
        assert_eq!(
            app.world().get::<ShipState>(target).unwrap().hull,
            100.0 - 12.0 * navpoint_simulation::DamageType::Energy.hull_factor()
        );
    }

    /// Regression: on the MENU-opening frame the Disarm request and the modal
    /// input neutralization must reach the fixed steps of the SAME frame, even
    /// with two accumulated catch-up steps, a charged weapon on a valid target
    /// and held flight keys.
    #[test]
    fn menu_activation_disarms_and_neutralizes_before_accumulated_fixed_steps() {
        let mut app = schedule_test_app();
        let camera = app.world_mut().spawn_empty().id();
        let menu_button = app.world_mut().spawn((Button, observe(open_settings))).id();

        // Frame 1 (time baseline, zero fixed steps): press and hold the MENU
        // button.  Nothing is armed yet; the press is dispatched through the
        // world command queue like picking's deferred observers.
        press_pointer(&mut app, menu_button, camera);
        app.update();
        assert!(app.world().entity(menu_button).contains::<Pressed>());
        assert_eq!(app.world().resource::<FixedStepCount>().0, 0);

        // Arm a charged weapon with a valid target and hold flight keys, so
        // without the PreUpdate ordering the catch-up steps would fire and
        // move the ship on the MENU-opening frame.
        let (player, target) = arm_charged_weapon_with_target(&mut app);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyW);
            keys.press(KeyCode::KeyA);
            keys.press(KeyCode::KeyR);
        }
        let position_before = position(app.world(), player);
        let heading_before = *app.world().get::<Heading>(player).unwrap();
        let hull_before = app.world().get::<ShipState>(target).unwrap().hull;

        // Frame 2: release clicks the MENU button open; two fixed steps
        // accumulate on exactly this frame.
        click_pointer(&mut app, menu_button, camera);
        app.update();

        assert!(app.world().resource::<SettingsState>().open);
        assert_eq!(app.world().resource::<FixedStepCount>().0, 2);
        // The disarm commands executed before the weapons solved: no shot, no
        // damage, no cooldown (CombatEvents are drained every Update, so
        // cooldown/hull are the persistent proof).
        let inventory = app.world().get::<ModuleInventory>(player).unwrap();
        assert_eq!(inventory.hardpoints[0].cooldown_remaining, 0.0);
        assert_eq!(
            app.world().get::<ShipState>(target).unwrap().hull,
            hull_before
        );
        assert!(!inventory.hardpoints[0].triggered);
        assert!(!inventory.hardpoints[0].enabled);
        assert!(!app.world().resource::<WeaponControlState>().armed);
        // The modal neutralized the held flight keys before the fixed steps.
        let control = *app.world().resource::<ControlInput>();
        assert_eq!(control.throttle, 0.0);
        assert_eq!(control.turn, 0.0);
        assert_eq!(control.pitch, 0.0);
        assert!(!control.dock_requested);
        assert_eq!(position(app.world(), player), position_before);
        assert_eq!(*app.world().get::<Heading>(player).unwrap(), heading_before);
    }

    /// Regression: a dock request latched before the MENU-opening frame must
    /// be neutralized before the fixed steps, so a station in range does not
    /// catch the ship on that frame.
    #[test]
    fn menu_activation_neutralizes_latched_dock_request_before_fixed_steps() {
        let mut app = schedule_test_app();
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let player = sector.player;
        let station = sector.stations[0];
        let camera = app.world_mut().spawn_empty().id();
        let menu_button = app.world_mut().spawn((Button, observe(open_settings))).id();

        press_pointer(&mut app, menu_button, camera);
        app.update(); // time baseline frame: zero fixed steps

        // Move the player into docking range and latch a dock request plus
        // held flight keys, as a previous frame's input would have left them.
        {
            let world = app.world_mut();
            let station_position = position(world, station);
            world.get_mut::<Position>(player).unwrap().0 =
                station_position + Vec3::new(0.0, 0.0, 40.0);
            world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
            let mut control = world.resource_mut::<ControlInput>();
            control.throttle = 1.0;
            control.dock_requested = true;
        }

        click_pointer(&mut app, menu_button, camera);
        app.update(); // MENU-opening frame with two accumulated fixed steps

        assert!(app.world().resource::<SettingsState>().open);
        assert_eq!(app.world().resource::<FixedStepCount>().0, 2);
        assert!(app.world().get::<DockedTo>(player).is_none());
        assert!(app.world().resource::<SimulationEvents>().items.is_empty());
        let control = *app.world().resource::<ControlInput>();
        assert_eq!(control.throttle, 0.0);
        assert!(!control.dock_requested);
    }

    /// Ordinary release-activated FIRE/TARGET buttons must still queue and
    /// execute their commands through the PreUpdate chain.
    #[test]
    fn fire_and_target_buttons_still_activate_through_the_input_chain() {
        let mut app = schedule_test_app();
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let player = sector.player;
        let camera = app.world_mut().spawn_empty().id();
        let fire_button = app.world_mut().spawn((Button, M2Action::Fire)).id();
        let target_button = app.world_mut().spawn((Button, M2Action::Target)).id();

        press_pointer(&mut app, fire_button, camera);
        app.update();
        click_pointer(&mut app, fire_button, camera);
        app.update();

        assert!(app.world().resource::<WeaponControlState>().armed);
        {
            let inventory = app.world().get::<ModuleInventory>(player).unwrap();
            let fixed = &inventory.hardpoints[0];
            let module = inventory.module(fixed.module_instance_id.unwrap()).unwrap();
            assert!(module.active);
            assert!(fixed.enabled);
            assert!(fixed.triggered);
            // The turret has no trigger: the chain switches it on by itself.
            let turret = &inventory.hardpoints[1];
            let turret_module = inventory
                .module(turret.module_instance_id.unwrap())
                .unwrap();
            assert!(turret_module.active);
            assert!(turret.enabled);
            assert!(!turret.triggered);
        }

        press_pointer(&mut app, target_button, camera);
        app.update();
        click_pointer(&mut app, target_button, camera);
        app.update();

        let expected = sector.npcs[0];
        assert_eq!(
            app.world().resource::<TargetControlState>().selected,
            Some(expected)
        );
        let inventory = app.world().get::<ModuleInventory>(player).unwrap();
        for hardpoint in &inventory.hardpoints {
            assert_eq!(hardpoint.target, Some(expected));
        }
    }

    #[test]
    fn eject_button_is_release_activated_and_target_cycle_uses_filtered_list() {
        let mut app = schedule_test_app();
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let camera = app.world_mut().spawn_empty().id();
        let target_button = app.world_mut().spawn((Button, M2Action::Target)).id();
        let eject_button = app.world_mut().spawn((Button, M2Action::Eject)).id();

        press_pointer(&mut app, target_button, camera);
        app.update();
        click_pointer(&mut app, target_button, camera);
        app.update();
        assert_eq!(
            app.world().resource::<TargetControlState>().selected,
            Some(sector.npcs[0])
        );

        press_pointer(&mut app, eject_button, camera);
        app.update();
        assert!(
            app.world()
                .get::<EscapePodEjected>(sector.npcs[0])
                .is_none(),
            "EJECT must activate on release, not on press"
        );
        click_pointer(&mut app, eject_button, camera);
        app.update();
        assert!(
            app.world()
                .get::<EscapePodEjected>(sector.npcs[0])
                .is_some()
        );
        assert!(
            app.world()
                .get::<EscapePodEjected>(sector.npcs[1])
                .is_none()
        );
        assert!(app.world().resource::<EscapePodRequestQueue>().is_empty());
        assert_eq!(app.world().resource::<TargetControlState>().selected, None);

        press_pointer(&mut app, target_button, camera);
        app.update();
        click_pointer(&mut app, target_button, camera);
        app.update();
        assert_eq!(
            app.world().resource::<TargetControlState>().selected,
            Some(sector.npcs[1]),
            "TARGET -> EJECT -> TARGET must select the next remaining NPC"
        );
    }

    #[test]
    fn eject_feedback_is_newer_than_rejected_target_commands() {
        let mut app = schedule_test_app();
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let npc = sector.npcs[0];
        let camera = app.world_mut().spawn_empty().id();
        let target_button = app.world_mut().spawn((Button, M2Action::Target)).id();
        let window = app.world_mut().spawn_empty().id();

        press_pointer(&mut app, target_button, camera);
        app.update(); // Time baseline, zero fixed steps.
        click_pointer(&mut app, target_button, camera);
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Character("x".into()),
            state: ButtonState::Pressed,
            text: Some("x".into()),
            repeat: false,
            window,
        });
        app.update(); // TARGET commands are older than the ejection in this tick.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Character("x".into()),
            state: ButtonState::Released,
            text: None,
            repeat: false,
            window,
        });

        assert!(app.world().get::<EscapePodEjected>(npc).is_some());
        assert!(
            app.world()
                .resource::<navpoint_simulation::CommandResults>()
                .items
                .is_empty()
        );
        let feedback = app.world().resource::<CommandFeedback>();
        assert_eq!(feedback.last_error, None);
        assert!(
            feedback
                .last_result
                .as_deref()
                .is_some_and(|result| result.starts_with("EJECT OK")),
            "older rejected TARGET commands must not overwrite EJECT feedback: {:?}",
            feedback.last_result.as_deref()
        );
    }

    #[test]
    fn x_key_ejects_selected_npc_once_and_clears_stale_targets() {
        let mut app = schedule_test_app();
        let sector = app
            .world()
            .resource::<navpoint_simulation::TestSector>()
            .clone();
        let player = sector.player;
        let npc = sector.npcs[0];
        app.world_mut()
            .resource_mut::<TargetControlState>()
            .selected = Some(npc);
        {
            let mut inventory = app.world().get::<ModuleInventory>(player).unwrap().clone();
            for hardpoint in &mut inventory.hardpoints {
                hardpoint.target = Some(npc);
            }
            app.world_mut().entity_mut(player).insert(inventory);
        }

        let window = app.world_mut().spawn_empty().id();
        app.update(); // Establish the time baseline before synthesizing input.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Character("x".into()),
            state: ButtonState::Pressed,
            text: Some("x".into()),
            repeat: false,
            window,
        });
        let entity_count = app.world().iter_entities().count();
        app.update(); // Real keyboard event, two fixed steps, then the event drain.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Character("x".into()),
            state: ButtonState::Released,
            text: None,
            repeat: false,
            window,
        });

        assert!(app.world().get::<EscapePodEjected>(npc).is_some());
        assert!(app.world().resource::<EscapePodRequestQueue>().is_empty());
        assert_eq!(app.world().iter_entities().count(), entity_count);
        assert_eq!(app.world().resource::<TargetControlState>().selected, None);
        assert!(
            app.world()
                .resource::<CommandFeedback>()
                .last_result
                .as_deref()
                .is_some_and(|result| result.starts_with("EJECT OK"))
        );
        let inventory = app.world().get::<ModuleInventory>(player).unwrap();
        assert!(
            inventory
                .hardpoints
                .iter()
                .all(|hardpoint| hardpoint.target.is_none())
        );
        assert!(
            app.world()
                .resource::<navpoint_simulation::CommandQueue>()
                .is_empty()
        );

        app.update(); // No delayed clear commands or target reappearance.
        assert!(
            app.world()
                .get::<ModuleInventory>(player)
                .unwrap()
                .hardpoints
                .iter()
                .all(|hardpoint| hardpoint.target.is_none())
        );
    }
}
