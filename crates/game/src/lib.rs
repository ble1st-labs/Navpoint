mod controls;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use navpoint_simulation::{
    Activity, DockedTo, FIXED_DELTA_SECONDS, Heading, NpcShip, PlayerShip, Position, SectorBounds,
    SimulationEvents, Station, TestSector, Velocity, spawn_test_sector, step,
};

#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!(
                    "Navpoint {}",
                    option_env!("NAVPOINT_BUILD_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
                ),
                resolution: WindowResolution::new(1100, 700),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(controls::ControlPlugin)
        .insert_resource(Time::<Fixed>::from_seconds(f64::from(FIXED_DELTA_SECONDS)))
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, step_simulation)
        .add_systems(Update, (follow_player, draw_sector, log_events).chain())
        .run();
}

fn setup(world: &mut World) {
    spawn_test_sector(world);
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
    players: Query<(&Position, &Heading, Option<&DockedTo>), With<PlayerShip>>,
    npcs: Query<(&Position, &Velocity, &Activity, &NpcShip)>,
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
        gizmos.cube(
            Transform::from_translation(position.0).with_scale(Vec3::splat(36.0)),
            color,
        );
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

    for (position, velocity, activity, npc) in &npcs {
        let color = match activity {
            Activity::Active => Color::srgb(0.3, 1.0, 0.55),
            Activity::Inactive => Color::srgb(0.55, 0.35, 0.75),
        };
        if *activity == Activity::Active {
            gizmos.line(position.0, npc.waypoints[npc.target_index], color);
        }
        draw_ship(&mut gizmos, position.0, velocity.0, color);
    }

    for (position, heading, docked) in &players {
        let color = if docked.is_some() {
            Color::srgb(1.0, 0.85, 0.25)
        } else {
            Color::srgb(0.25, 0.8, 1.0)
        };
        draw_ship(&mut gizmos, position.0, heading.forward(), color);
    }
}

fn station_color(id: usize) -> Color {
    match id {
        0 => Color::srgb(1.0, 0.65, 0.2),
        1 => Color::srgb(0.9, 0.35, 0.8),
        2 => Color::srgb(0.3, 0.55, 1.0),
        _ => Color::WHITE,
    }
}

fn draw_ship(gizmos: &mut Gizmos, position: Vec3, forward: Vec3, color: Color) {
    let forward = if forward.length_squared() > 0.0 {
        forward.normalize()
    } else {
        Vec3::NEG_Z
    };
    let sideways = forward.cross(Vec3::Y);
    let sideways = if sideways.length_squared() < 0.001 {
        Vec3::X
    } else {
        sideways.normalize()
    };
    let nose = position + forward * 17.0;
    let left = position - forward * 11.0 + sideways * 10.0;
    let right = position - forward * 11.0 - sideways * 10.0;
    gizmos.lineloop([nose, left, right], color);
    gizmos.line(position - forward * 4.0, position - forward * 15.0, color);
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
