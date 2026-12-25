use bevy::prelude::*;
use bevy::window::WindowResolution;
use navpoint_simulation::{
    Activity, ControlInput, DockedTo, FIXED_DELTA_SECONDS, NpcShip, PlayerShip, Position,
    SectorBounds, SimulationEvents, Station, TestSector, Velocity, spawn_test_sector, step,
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
        .insert_resource(Time::<Fixed>::from_seconds(f64::from(FIXED_DELTA_SECONDS)))
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, step_simulation)
        .add_systems(
            Update,
            (read_input, follow_player, draw_sector, log_events).chain(),
        )
        .run();
}

fn setup(world: &mut World) {
    spawn_test_sector(world);
    let sector = *world.resource::<TestSector>();
    let player_position = world
        .get::<Position>(sector.player)
        .expect("player position missing")
        .0;
    world.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.015, 0.025, 0.055)),
            ..default()
        },
        Transform::from_xyz(player_position.x, player_position.y, 0.0),
    ));
}

fn step_simulation(world: &mut World) {
    step(world);
}

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut control: ResMut<ControlInput>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut thrust = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        thrust.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        thrust.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        thrust.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        thrust.y -= 1.0;
    }

    control.thrust = thrust;
    control.dock_requested |= keys.just_pressed(KeyCode::KeyE);
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn follow_player(
    players: Query<&Position, With<PlayerShip>>,
    mut cameras: Query<&mut Transform, With<Camera2d>>,
) {
    let Some(position) = players.iter().next() else {
        return;
    };
    let Some(mut transform) = cameras.iter_mut().next() else {
        return;
    };
    transform.translation.x = position.0.x;
    transform.translation.y = position.0.y;
}

fn draw_sector(
    mut gizmos: Gizmos,
    bounds: Res<SectorBounds>,
    stations: Query<(&Position, &Station)>,
    players: Query<(&Position, &Velocity, Option<&DockedTo>), With<PlayerShip>>,
    npcs: Query<(&Position, &Activity, &NpcShip)>,
) {
    let grid_color = Color::srgb(0.07, 0.12, 0.2);
    for index in -6..=6 {
        let x = index as f32 * 100.0;
        gizmos.line_2d(
            Vec2::new(x, -bounds.half_extents.y),
            Vec2::new(x, bounds.half_extents.y),
            grid_color,
        );
    }
    for index in -4..=4 {
        let y = index as f32 * 100.0;
        gizmos.line_2d(
            Vec2::new(-bounds.half_extents.x, y),
            Vec2::new(bounds.half_extents.x, y),
            grid_color,
        );
    }
    gizmos.rect_2d(
        Isometry2d::IDENTITY,
        bounds.half_extents * 2.0,
        Color::srgb(0.25, 0.45, 0.65),
    );

    for (position, station) in &stations {
        gizmos
            .circle_2d(
                position.0,
                station.docking_radius,
                Color::srgb(0.2, 0.45, 0.55),
            )
            .resolution(64);
        gizmos
            .circle_2d(position.0, 24.0, Color::srgb(1.0, 0.65, 0.2))
            .resolution(48);
        gizmos.line_2d(
            position.0 - Vec2::X * 34.0,
            position.0 + Vec2::X * 34.0,
            Color::WHITE,
        );
        gizmos.line_2d(
            position.0 - Vec2::Y * 34.0,
            position.0 + Vec2::Y * 34.0,
            Color::WHITE,
        );
    }

    for (position, activity, npc) in &npcs {
        let color = match activity {
            Activity::Active => Color::srgb(0.3, 1.0, 0.55),
            Activity::Inactive => Color::srgb(0.55, 0.35, 0.75),
        };
        if *activity == Activity::Active {
            gizmos.line_2d(position.0, npc.waypoints[npc.target_index], color);
        }
        gizmos.lineloop_2d(
            [
                position.0 + Vec2::Y * 11.0,
                position.0 + Vec2::X * 11.0,
                position.0 - Vec2::Y * 11.0,
                position.0 - Vec2::X * 11.0,
            ],
            color,
        );
    }

    for (position, velocity, docked) in &players {
        let color = if docked.is_some() {
            Color::srgb(1.0, 0.85, 0.25)
        } else {
            Color::srgb(0.25, 0.8, 1.0)
        };
        draw_ship(&mut gizmos, position.0, velocity.0, color);
    }
}

fn draw_ship(gizmos: &mut Gizmos, position: Vec2, velocity: Vec2, color: Color) {
    let forward = if velocity.length_squared() > 1.0 {
        velocity.normalize()
    } else {
        Vec2::Y
    };
    let sideways = Vec2::new(forward.y, -forward.x);
    let nose = position + forward * 17.0;
    let left = position - forward * 11.0 + sideways * 10.0;
    let right = position - forward * 11.0 - sideways * 10.0;
    gizmos.lineloop_2d([nose, left, right], color);
    gizmos.line_2d(position - forward * 4.0, position - forward * 15.0, color);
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
