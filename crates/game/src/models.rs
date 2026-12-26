use bevy::prelude::*;
use navpoint_simulation::{
    Activity, DockedTo, Heading, NpcShip, PlayerShip, Position, Station, TestSector,
};

#[derive(Component)]
pub(crate) struct PrimaryMaterial(Handle<StandardMaterial>);

struct SharedMeshes {
    ship_body: Handle<Mesh>,
    ship_wing: Handle<Mesh>,
    ship_tail: Handle<Mesh>,
    ship_engine: Handle<Mesh>,
    station_core: Handle<Mesh>,
    station_boom: Handle<Mesh>,
    station_panel: Handle<Mesh>,
    station_antenna: Handle<Mesh>,
}

struct SharedModels {
    meshes: SharedMeshes,
    dark: Handle<StandardMaterial>,
    panel: Handle<StandardMaterial>,
    engine: Handle<StandardMaterial>,
}

pub(crate) fn station_color(id: usize) -> Color {
    match id {
        0 => Color::srgb(1.0, 0.65, 0.2),
        1 => Color::srgb(0.9, 0.35, 0.8),
        2 => Color::srgb(0.3, 0.55, 1.0),
        _ => Color::WHITE,
    }
}

fn player_color(docked: bool) -> Color {
    if docked {
        Color::srgb(1.0, 0.85, 0.25)
    } else {
        Color::srgb(0.25, 0.8, 1.0)
    }
}

pub(crate) fn npc_color(activity: Activity) -> Color {
    match activity {
        Activity::Active => Color::srgb(0.3, 1.0, 0.55),
        Activity::Inactive => Color::srgb(0.55, 0.35, 0.75),
    }
}

fn model_material(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        metallic: 0.35,
        perceptual_roughness: 0.4,
        ..default()
    }
}

/// Shared screen-independent lighting.  It is created once at application
/// startup so the menu and catalog viewer have the same basic illumination as
/// the lazily initialized sector.
pub(crate) fn spawn_lighting(world: &mut World) {
    world.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.45, 0.55, 0.75),
        brightness: 140.0,
        ..default()
    });
    world.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::ZYX,
            0.0,
            1.0,
            -core::f32::consts::FRAC_PI_4,
        )),
    ));
}

pub(crate) fn spawn_models(world: &mut World) {
    let sector = *world.resource::<TestSector>();
    let meshes = {
        let mut assets = world.resource_mut::<Assets<Mesh>>();
        SharedMeshes {
            ship_body: assets.add(Cone::new(5.0, 28.0)),
            ship_wing: assets.add(Cuboid::new(26.0, 1.5, 9.0)),
            ship_tail: assets.add(Cuboid::new(1.5, 8.0, 7.0)),
            ship_engine: assets.add(Cuboid::new(3.0, 3.0, 5.0)),
            station_core: assets.add(Cuboid::new(24.0, 24.0, 24.0)),
            station_boom: assets.add(Cuboid::new(70.0, 5.0, 5.0)),
            station_panel: assets.add(Cuboid::new(26.0, 2.0, 16.0)),
            station_antenna: assets.add(Cylinder::new(1.5, 24.0)),
        }
    };
    let (dark, panel, engine) = {
        let mut assets = world.resource_mut::<Assets<StandardMaterial>>();
        (
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.055, 0.08, 0.12),
                metallic: 0.6,
                perceptual_roughness: 0.35,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.03, 0.12, 0.25),
                metallic: 0.4,
                perceptual_roughness: 0.45,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Color::srgb(0.4, 0.85, 1.0),
                unlit: true,
                ..default()
            }),
        )
    };
    let shared = SharedModels {
        meshes,
        dark,
        panel,
        engine,
    };

    for entity in sector.stations {
        let position = world
            .get::<Position>(entity)
            .expect("station position missing")
            .0;
        let station = *world
            .get::<Station>(entity)
            .expect("station component missing");
        spawn_station(world, entity, position, station.id, &shared);
    }

    let player_position = world
        .get::<Position>(sector.player)
        .expect("player position missing")
        .0;
    let player_heading = *world
        .get::<Heading>(sector.player)
        .expect("player heading missing");
    spawn_ship(
        world,
        sector.player,
        player_position,
        player_heading.forward(),
        player_color(false),
        &shared,
    );

    for entity in sector.npcs {
        let position = world
            .get::<Position>(entity)
            .expect("NPC position missing")
            .0;
        let heading = *world.get::<Heading>(entity).expect("NPC heading missing");
        let activity = *world.get::<Activity>(entity).expect("NPC activity missing");
        spawn_ship(
            world,
            entity,
            position,
            heading.forward(),
            npc_color(activity),
            &shared,
        );
    }
}

fn spawn_ship(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    forward: Vec3,
    color: Color,
    shared: &SharedModels,
) {
    let primary = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(model_material(color));
    world.entity_mut(entity).insert((
        model_transform(position, forward),
        PrimaryMaterial(primary.clone()),
        Visibility::default(),
    ));

    spawn_child(
        world,
        entity,
        shared.meshes.ship_body.clone(),
        &primary,
        Transform::from_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2)),
    );
    spawn_child(
        world,
        entity,
        shared.meshes.ship_wing.clone(),
        &primary,
        Transform::from_xyz(0.0, 0.0, 6.0),
    );
    spawn_child(
        world,
        entity,
        shared.meshes.ship_tail.clone(),
        &shared.dark,
        Transform::from_xyz(0.0, 4.0, 9.0),
    );
    for x in [-4.0, 4.0] {
        spawn_child(
            world,
            entity,
            shared.meshes.ship_engine.clone(),
            &shared.engine,
            Transform::from_xyz(x, 0.0, 12.0),
        );
    }
}

fn spawn_station(
    world: &mut World,
    entity: Entity,
    position: Vec3,
    id: usize,
    shared: &SharedModels,
) {
    let primary = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(model_material(station_color(id)));
    world.entity_mut(entity).insert((
        Transform::from_translation(position),
        PrimaryMaterial(primary.clone()),
        Visibility::default(),
    ));

    spawn_child(
        world,
        entity,
        shared.meshes.station_core.clone(),
        &primary,
        Transform::default(),
    );
    spawn_child(
        world,
        entity,
        shared.meshes.station_boom.clone(),
        &shared.dark,
        Transform::default(),
    );
    spawn_child(
        world,
        entity,
        shared.meshes.station_boom.clone(),
        &shared.dark,
        Transform::from_rotation(Quat::from_rotation_y(core::f32::consts::FRAC_PI_2)),
    );
    for (x, z, rotation) in [
        (-43.0, 0.0, Quat::IDENTITY),
        (43.0, 0.0, Quat::IDENTITY),
        (
            0.0,
            -43.0,
            Quat::from_rotation_y(core::f32::consts::FRAC_PI_2),
        ),
        (
            0.0,
            43.0,
            Quat::from_rotation_y(core::f32::consts::FRAC_PI_2),
        ),
    ] {
        spawn_child(
            world,
            entity,
            shared.meshes.station_panel.clone(),
            &shared.panel,
            Transform::from_xyz(x, 0.0, z).with_rotation(rotation),
        );
    }
    spawn_child(
        world,
        entity,
        shared.meshes.station_antenna.clone(),
        &shared.dark,
        Transform::from_xyz(0.0, 24.0, 0.0),
    );
}

fn spawn_child(
    world: &mut World,
    parent: Entity,
    mesh: Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) {
    world.spawn((
        ChildOf(parent),
        Mesh3d(mesh),
        MeshMaterial3d(material.clone()),
        transform,
    ));
}

fn model_transform(position: Vec3, forward: Vec3) -> Transform {
    let forward = if forward.length_squared() > 0.0001 {
        forward.normalize()
    } else {
        Vec3::NEG_Z
    };
    Transform::from_translation(position).looking_at(position + forward, Vec3::Y)
}

type PlayerModelData = (
    &'static Position,
    &'static Heading,
    Option<&'static DockedTo>,
    &'static mut Transform,
    &'static PrimaryMaterial,
);
type NpcModelData = (
    &'static Position,
    &'static Heading,
    &'static Activity,
    &'static mut Transform,
    &'static PrimaryMaterial,
);
type PlayerModelFilter = (With<PlayerShip>, Without<NpcShip>);
type NpcModelFilter = (With<NpcShip>, Without<PlayerShip>);

pub(crate) fn sync_models(
    mut players: Query<PlayerModelData, PlayerModelFilter>,
    mut npcs: Query<NpcModelData, NpcModelFilter>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (position, heading, docked, mut transform, primary) in &mut players {
        *transform = model_transform(position.0, heading.forward());
        if let Some(mut material) = materials.get_mut(&primary.0) {
            material.base_color = player_color(docked.is_some());
        }
    }
    for (position, heading, activity, mut transform, primary) in &mut npcs {
        // Heading is the simulation-owned render frame for owner-local M2
        // hardpoints; legacy NPC velocity integration is unchanged.
        *transform = model_transform(position.0, heading.forward());
        if let Some(mut material) = materials.get_mut(&primary.0) {
            material.base_color = npc_color(*activity);
        }
    }
}
