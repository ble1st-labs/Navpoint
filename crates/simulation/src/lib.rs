use bevy_ecs::prelude::*;
use bevy_math::Vec3;

pub const FIXED_DELTA_SECONDS: f32 = 1.0 / 60.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Position(pub Vec3);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Velocity(pub Vec3);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Heading {
    pub yaw: f32,
    pub pitch: f32,
}

impl Heading {
    pub const fn new(yaw: f32, pitch: f32) -> Self {
        Self { yaw, pitch }
    }

    pub fn forward(self) -> Vec3 {
        let cos_pitch = self.pitch.cos();
        Vec3::new(
            -self.yaw.sin() * cos_pitch,
            self.pitch.sin(),
            -self.yaw.cos() * cos_pitch,
        )
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Active,
    Inactive,
}

#[derive(Component, Debug)]
pub struct PlayerShip;

#[derive(Component, Debug, Clone, Copy)]
pub struct Station {
    pub docking_radius: f32,
    pub id: usize,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcShip {
    pub waypoints: [Vec3; 2],
    pub target_index: usize,
    pub arrival_radius: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockedTo {
    pub station: Entity,
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct SectorBounds {
    pub half_extents: Vec3,
}

impl Default for SectorBounds {
    fn default() -> Self {
        Self {
            half_extents: Vec3::new(600.0, 250.0, 600.0),
        }
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct SimulationConfig {
    pub fixed_delta_seconds: f32,
    pub activation_radius: f32,
    pub player_acceleration: f32,
    pub player_max_speed: f32,
    pub player_brake_deceleration: f32,
    pub player_brake_input_deceleration: f32,
    pub player_turn_speed: f32,
    pub player_pitch_speed: f32,
    pub player_max_pitch: f32,
    pub npc_speed: f32,
    pub inactive_motion_scale: f32,
    pub undock_offset: f32,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            fixed_delta_seconds: FIXED_DELTA_SECONDS,
            activation_radius: 240.0,
            player_acceleration: 240.0,
            player_max_speed: 160.0,
            player_brake_deceleration: 80.0,
            player_brake_input_deceleration: 240.0,
            player_turn_speed: 2.5,
            player_pitch_speed: 1.8,
            player_max_pitch: 1.2,
            npc_speed: 42.0,
            inactive_motion_scale: 0.2,
            undock_offset: 46.0,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ControlInput {
    pub throttle: f32,
    pub turn: f32,
    pub pitch: f32,
    pub dock_requested: bool,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulationEvent {
    Docked { station: Entity },
    Undocked { station: Entity },
}

#[derive(Resource, Debug, Default)]
pub struct SimulationEvents {
    pub items: Vec<SimulationEvent>,
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct TestSector {
    pub player: Entity,
    pub stations: [Entity; 3],
    pub npcs: [Entity; 2],
}

pub fn spawn_test_sector(world: &mut World) {
    world.insert_resource(SectorBounds::default());
    world.insert_resource(SimulationConfig::default());
    world.init_resource::<ControlInput>();
    world.init_resource::<SimulationEvents>();

    let stations = [
        spawn_station(world, 0, Vec3::new(-180.0, 0.0, 0.0)),
        spawn_station(world, 1, Vec3::new(220.0, 120.0, -160.0)),
        spawn_station(world, 2, Vec3::new(-260.0, -100.0, -280.0)),
    ];
    let player = world
        .spawn((
            Position(Vec3::new(-180.0, 0.0, 140.0)),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            PlayerShip,
            Activity::Active,
        ))
        .id();
    let active_npc = world
        .spawn((
            Position(Vec3::new(0.0, 40.0, 140.0)),
            Velocity(Vec3::new(-42.0, 0.0, 0.0)),
            NpcShip {
                waypoints: [Vec3::new(0.0, 40.0, 140.0), Vec3::new(-360.0, 40.0, 140.0)],
                target_index: 1,
                arrival_radius: 12.0,
            },
            Activity::Active,
        ))
        .id();
    let inactive_npc = world
        .spawn((
            Position(Vec3::new(360.0, -80.0, -220.0)),
            Velocity(Vec3::new(0.0, 0.0, 32.0)),
            NpcShip {
                waypoints: [
                    Vec3::new(360.0, -80.0, -220.0),
                    Vec3::new(360.0, -80.0, 220.0),
                ],
                target_index: 1,
                arrival_radius: 12.0,
            },
            Activity::Inactive,
        ))
        .id();

    world.insert_resource(TestSector {
        player,
        stations,
        npcs: [active_npc, inactive_npc],
    });
}

fn spawn_station(world: &mut World, id: usize, position: Vec3) -> Entity {
    world
        .spawn((
            Position(position),
            Velocity(Vec3::ZERO),
            Station {
                docking_radius: 75.0,
                id,
            },
            Activity::Active,
        ))
        .id()
}

pub fn step(world: &mut World) {
    let sector = *world.resource::<TestSector>();
    let config = *world.resource::<SimulationConfig>();
    let input = *world.resource::<ControlInput>();
    let bounds = world.resource::<SectorBounds>().half_extents;

    toggle_docking(world, sector, config, input.dock_requested);
    update_player(world, sector, config, input, bounds);
    update_activity(world, sector, config);
    update_npcs(world, sector, config, bounds);

    world.resource_mut::<ControlInput>().dock_requested = false;
}

fn toggle_docking(
    world: &mut World,
    sector: TestSector,
    config: SimulationConfig,
    requested: bool,
) {
    if !requested {
        return;
    }

    if let Some(docked) = world.get::<DockedTo>(sector.player).copied() {
        let station_position = position(world, docked.station);
        let _ = world.entity_mut(sector.player).remove::<DockedTo>();
        set_motion(
            world,
            sector.player,
            station_position + Vec3::Y * config.undock_offset,
            Vec3::ZERO,
        );
        world
            .resource_mut::<SimulationEvents>()
            .items
            .push(SimulationEvent::Undocked {
                station: docked.station,
            });
        return;
    }

    let player_position = position(world, sector.player);
    let mut nearest = None;
    for entity in sector.stations {
        let station = *world
            .get::<Station>(entity)
            .expect("station component missing");
        let distance_squared = player_position.distance_squared(position(world, entity));
        if distance_squared <= station.docking_radius * station.docking_radius
            && nearest.is_none_or(|(_, best): (Entity, f32)| distance_squared < best)
        {
            nearest = Some((entity, distance_squared));
        }
    }

    if let Some((station_entity, _)) = nearest {
        let station_position = position(world, station_entity);
        world.entity_mut(sector.player).insert(DockedTo {
            station: station_entity,
        });
        set_motion(world, sector.player, station_position, Vec3::ZERO);
        world
            .resource_mut::<SimulationEvents>()
            .items
            .push(SimulationEvent::Docked {
                station: station_entity,
            });
    }
}

fn update_player(
    world: &mut World,
    sector: TestSector,
    config: SimulationConfig,
    control: ControlInput,
    bounds: Vec3,
) {
    if let Some(docked) = world.get::<DockedTo>(sector.player).copied() {
        set_motion(
            world,
            sector.player,
            position(world, docked.station),
            Vec3::ZERO,
        );
        return;
    }

    let mut heading = *world
        .get::<Heading>(sector.player)
        .expect("player heading missing");
    heading.yaw = (heading.yaw
        + control.turn.clamp(-1.0, 1.0) * config.player_turn_speed * config.fixed_delta_seconds)
        .rem_euclid(core::f32::consts::TAU);
    heading.pitch = (heading.pitch
        + control.pitch.clamp(-1.0, 1.0) * config.player_pitch_speed * config.fixed_delta_seconds)
        .clamp(-config.player_max_pitch, config.player_max_pitch);
    *world
        .get_mut::<Heading>(sector.player)
        .expect("player heading missing") = heading;

    let throttle = control.throttle.clamp(-1.0, 1.0);
    let current_speed = velocity(world, sector.player).length();
    let speed = if throttle > 0.0 {
        (current_speed + throttle * config.player_acceleration * config.fixed_delta_seconds)
            .min(config.player_max_speed)
    } else if throttle < 0.0 {
        (current_speed
            + throttle * config.player_brake_input_deceleration * config.fixed_delta_seconds)
            .max(0.0)
    } else {
        (current_speed - config.player_brake_deceleration * config.fixed_delta_seconds).max(0.0)
    };
    let velocity = heading.forward() * speed;
    let next_position = position(world, sector.player) + velocity * config.fixed_delta_seconds;
    let (next_position, next_velocity) = clamp_motion(next_position, velocity, bounds);
    set_motion(world, sector.player, next_position, next_velocity);
}

fn update_activity(world: &mut World, sector: TestSector, config: SimulationConfig) {
    let player_position = position(world, sector.player);
    let activation_radius_squared = config.activation_radius * config.activation_radius;

    for entity in sector.npcs {
        let activity = if position(world, entity).distance_squared(player_position)
            <= activation_radius_squared
        {
            Activity::Active
        } else {
            Activity::Inactive
        };
        *world
            .get_mut::<Activity>(entity)
            .expect("activity component missing") = activity;
    }
}

fn update_npcs(world: &mut World, sector: TestSector, config: SimulationConfig, bounds: Vec3) {
    for entity in sector.npcs {
        let current_position = position(world, entity);
        let current_velocity = velocity(world, entity);
        let activity = *world
            .get::<Activity>(entity)
            .expect("activity component missing");

        if activity == Activity::Inactive {
            let next_position = current_position
                + current_velocity * config.fixed_delta_seconds * config.inactive_motion_scale;
            let (next_position, next_velocity) =
                clamp_motion(next_position, current_velocity, bounds);
            set_motion(world, entity, next_position, next_velocity);
            continue;
        }

        let mut npc = *world.get::<NpcShip>(entity).expect("NPC component missing");
        let target = npc.waypoints[npc.target_index];
        if current_position.distance_squared(target) <= npc.arrival_radius * npc.arrival_radius {
            npc.target_index = (npc.target_index + 1) % npc.waypoints.len();
            world
                .get_mut::<NpcShip>(entity)
                .expect("NPC component missing")
                .target_index = npc.target_index;
        }

        let target = npc.waypoints[npc.target_index];
        let desired_velocity = (target - current_position).normalize_or_zero() * config.npc_speed;
        let blend = (config.fixed_delta_seconds * 3.0).clamp(0.0, 1.0);
        let next_velocity = current_velocity.lerp(desired_velocity, blend);
        let next_position = current_position + next_velocity * config.fixed_delta_seconds;
        let (next_position, next_velocity) = clamp_motion(next_position, next_velocity, bounds);
        set_motion(world, entity, next_position, next_velocity);
    }
}

fn clamp_motion(position: Vec3, velocity: Vec3, bounds: Vec3) -> (Vec3, Vec3) {
    let clamped = position.clamp(-bounds, bounds);
    let mut adjusted_velocity = velocity;
    if clamped.x != position.x {
        adjusted_velocity.x = 0.0;
    }
    if clamped.y != position.y {
        adjusted_velocity.y = 0.0;
    }
    if clamped.z != position.z {
        adjusted_velocity.z = 0.0;
    }
    (clamped, adjusted_velocity)
}

fn position(world: &World, entity: Entity) -> Vec3 {
    world
        .get::<Position>(entity)
        .expect("position component missing")
        .0
}

fn velocity(world: &World, entity: Entity) -> Vec3 {
    world
        .get::<Velocity>(entity)
        .expect("velocity component missing")
        .0
}

fn set_motion(world: &mut World, entity: Entity, position: Vec3, velocity: Vec3) {
    world
        .get_mut::<Position>(entity)
        .expect("position component missing")
        .0 = position;
    world
        .get_mut::<Velocity>(entity)
        .expect("velocity component missing")
        .0 = velocity;
}
