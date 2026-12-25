mod controls;
mod logging;
mod models;
mod settings;
mod settings_store;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy::render::view::{DebandDither, Tonemapping};
use bevy::window::WindowResolution;
use models::{npc_color, station_color};
use navpoint_simulation::{
    Activity, FIXED_DELTA_SECONDS, Heading, NpcShip, PlayerShip, Position, SectorBounds,
    SimulationEvents, Station, TestSector, spawn_test_sector, step,
};

#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: format!(
                            "Navpoint {}",
                            option_env!("NAVPOINT_BUILD_VERSION")
                                .unwrap_or(env!("CARGO_PKG_VERSION"))
                        ),
                        resolution: WindowResolution::new(1100, 700),
                        ..default()
                    }),
                    ..default()
                })
                .set(logging::log_plugin()),
        )
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(controls::ControlPlugin)
        .add_plugins(settings::SettingsPlugin)
        .insert_resource(Time::<Fixed>::from_seconds(f64::from(FIXED_DELTA_SECONDS)))
        .add_systems(Startup, (setup, logging::log_startup).chain())
        .add_systems(FixedUpdate, step_simulation)
        .add_systems(
            Update,
            (
                follow_player,
                models::sync_models,
                logging::log_fps,
                logging::log_simulation_state,
                draw_sector,
                log_events,
            )
                .chain(),
        )
        .run();
}

fn setup(world: &mut World) {
    spawn_test_sector(world);
    models::spawn_models(world);
    let sector = *world.resource::<TestSector>();
    let player_position = world
        .get::<Position>(sector.player)
        .expect("player position missing")
        .0;
    let player_heading = *world
        .get::<Heading>(sector.player)
        .expect("player heading missing");
    world.spawn((
        Camera3d::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.015, 0.025, 0.055)),
            ..default()
        },
        camera_transform(player_position, player_heading),
    ));
}

fn step_simulation(world: &mut World) {
    step(world);
}

fn camera_transform(position: Vec3, heading: Heading) -> Transform {
    let forward = heading.forward();
    let eye = position - forward * 140.0 + Vec3::Y * 80.0;
    let target = position + forward * 50.0;
    Transform::from_translation(eye).looking_at(target, Vec3::Y)
}

fn follow_player(
    players: Query<(&Position, &Heading), With<PlayerShip>>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let Some((position, heading)) = players.iter().next() else {
        return;
    };
    let Some(mut transform) = cameras.iter_mut().next() else {
        return;
    };
    *transform = camera_transform(position.0, *heading);
}

fn draw_sector(
    mut gizmos: Gizmos,
    bounds: Res<SectorBounds>,
    stations: Query<(&Position, &Station)>,
    npcs: Query<(&Position, &Activity, &NpcShip)>,
) {
    let half_extents = bounds.half_extents;
    let ground_y = -half_extents.y;
    let grid_color = Color::srgb(0.07, 0.12, 0.2);
    for index in -6..=6 {
        let x = index as f32 * 100.0;
        let z = index as f32 * 100.0;
        gizmos.line(
            Vec3::new(x, ground_y, -half_extents.z),
            Vec3::new(x, ground_y, half_extents.z),
            grid_color,
        );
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

    for (position, activity, npc) in &npcs {
        if *activity == Activity::Active {
            gizmos.line(
                position.0,
                npc.waypoints[npc.target_index],
                npc_color(*activity),
            );
        }
    }
}

fn log_events(mut events: ResMut<SimulationEvents>) {
    for event in events.items.drain(..) {
        match event {
            navpoint_simulation::SimulationEvent::Docked { station } => {
                info!("Docked at {station:?}");
            }
            navpoint_simulation::SimulationEvent::Undocked { station } => {
                info!("Undocked from {station:?}");
            }
        }
    }
}
