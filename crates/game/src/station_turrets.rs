//! Station turrets on their mounts, drawn from the simulation's turret state,
//! and the warning while a station is after the player.  A turret is the model
//! of its weapon scaled to the socket of the station model; without an
//! `AssetServer` it is built from code.

use bevy::{asset::AssetServer, gltf::GltfAssetLabel, prelude::*};
use navpoint_simulation::{
    Installation, ModuleSize, PlayerShip, Position, StationHull, StationTurrets, TestSector,
    TurretMount, WeaponDefinition, WeaponFamily, hardpoint_frame_basis, hostile_stations,
    turret_angles, turret_hardpoint, turret_muzzle, turret_weapon,
};

use crate::{
    AppScreen,
    settings_store::UserSettings,
    weapon_assets::{MuzzleNodes, find_muzzles, find_named_descendant},
};

/// How far barrels droop on a wreck (radians).
const DROOP: f32 = -0.25;

/// From the pivot to the muzzles.
pub(crate) fn barrel_reach(size: ModuleSize) -> f32 {
    match size {
        ModuleSize::Small => 5.0,
        ModuleSize::Medium => 7.5,
        ModuleSize::Large => 11.0,
    }
}

/// `TURRET_RADIUS` of the sockets in `stations/common.py`.
fn socket_radius(size: ModuleSize) -> f32 {
    match size {
        ModuleSize::Small => 3.0,
        ModuleSize::Medium => 4.5,
        ModuleSize::Large => 7.0,
    }
}

/// The model file of the turret carrying `weapon` and the radius of its base
/// in that file.  The fixed guns have turret forms of their own here.
fn turret_model(weapon: &WeaponDefinition) -> (&'static str, f32) {
    let path = match (weapon.size, weapon.family) {
        (ModuleSize::Small, _) => return ("weapons/weapon.pulse_turret.base.s.lod0.glb", 1.0),
        (ModuleSize::Medium, _) => return ("weapons/weapon.pulse_turret.base.m.lod0.glb", 1.3),
        (_, WeaponFamily::HeavyLaser) => "weapons/weapon.heavy_laser_turret.base.l.lod0.glb",
        (_, WeaponFamily::Railgun) => "weapons/weapon.railgun_turret.base.l.lod0.glb",
        (_, WeaponFamily::Torpedo) => "weapons/weapon.torpedo.base.l.lod0.glb",
        (_, WeaponFamily::GuidedMissile) => "weapons/weapon.missile.base.l.lod0.glb",
        _ => "weapons/weapon.pulse_turret.base.l.lod0.glb",
    };
    (path, 1.95)
}

/// The holder of one turret model; `rigged` once its pivots are joints.
#[derive(Component)]
pub(crate) struct TurretScene {
    station: Entity,
    index: usize,
    rigged: bool,
}

/// All turrets of one station.
#[derive(Component)]
pub(crate) struct TurretModel {
    station: Entity,
}

/// The turning part (`pitch == false`) or the barrels of one turret.
#[derive(Component)]
pub(crate) struct TurretJoint {
    station: Entity,
    index: usize,
    pitch: bool,
    rest: Quat,
}

#[derive(Clone)]
pub(crate) struct TurretAssets {
    cylinder: Handle<Mesh>,
    cube: Handle<Mesh>,
    armour: Handle<StandardMaterial>,
    gun: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
}

impl TurretAssets {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut metal = |colour: Color| {
            materials.add(StandardMaterial {
                base_color: colour,
                metallic: 0.6,
                perceptual_roughness: 0.55,
                ..default()
            })
        };
        Self {
            cylinder: meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(10)),
            cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
            armour: metal(Color::srgb(0.3, 0.33, 0.37)),
            gun: metal(Color::srgb(0.1, 0.11, 0.13)),
            accent: metal(Color::srgb(0.7, 0.29, 0.18)),
        }
    }
}

fn part(
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) -> impl Bundle {
    (
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        transform,
    )
}

/// One turret below `root`: pedestal, turning head and two barrels.
fn spawn_turret(
    root: &mut ChildSpawnerCommands,
    assets: &TurretAssets,
    station: Entity,
    index: usize,
    mount: &TurretMount,
) {
    let radius = socket_radius(mount.size);
    let pivot = turret_muzzle(mount);
    let frame = turret_frame(mount);
    let height = pivot.distance(mount.position);
    root.spawn(part(
        &assets.cylinder,
        &assets.gun,
        Transform::from_translation(mount.position.lerp(pivot, 0.5)).with_scale(Vec3::new(
            radius * 0.5,
            height,
            radius * 0.5,
        )),
    ));
    let joint = |pitch, rest| TurretJoint {
        station,
        index,
        pitch,
        rest,
    };
    root.spawn((
        joint(false, frame),
        Transform::from_translation(pivot).with_rotation(frame),
        Visibility::Inherited,
    ))
    .with_children(|head| {
        head.spawn(part(
            &assets.cube,
            &assets.armour,
            Transform::from_scale(Vec3::new(1.5, 0.75, 1.7) * radius),
        ));
        head.spawn(part(
            &assets.cube,
            &assets.accent,
            Transform::from_xyz(0.0, radius * 0.4, radius * 0.35)
                .with_scale(Vec3::new(0.7, 0.12, 0.7) * radius),
        ));
        head.spawn((
            joint(true, Quat::IDENTITY),
            Transform::default(),
            Visibility::Inherited,
        ))
        .with_children(|guns| {
            let length = barrel_reach(mount.size);
            for side in [-1.0, 1.0] {
                guns.spawn(part(
                    &assets.cylinder,
                    &assets.gun,
                    Transform::from_xyz(side * radius * 0.35, 0.0, -length * 0.5)
                        .with_rotation(Quat::from_rotation_x(core::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(radius * 0.13, length, radius * 0.13)),
                ));
            }
        });
    });
}

/// Where a turret stands and which way it rests, in station coordinates.
fn turret_frame(mount: &TurretMount) -> Quat {
    let (right, up, forward) = hardpoint_frame_basis(turret_hardpoint(mount));
    Quat::from_mat3(&Mat3::from_cols(right, up, -forward))
}

/// Make the pivots of freshly spawned turret models follow the simulation.
pub(crate) fn rig_station_turrets(
    mut commands: Commands,
    mut scenes: Query<(Entity, &mut TurretScene)>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (entity, mut scene) in &mut scenes {
        if scene.rigged {
            continue;
        }
        let (Some(yaw), Some(pitch)) = (
            find_named_descendant(&children, &names, entity, "PIVOT_YAW"),
            find_named_descendant(&children, &names, entity, "PIVOT_PITCH"),
        ) else {
            continue;
        };
        for (node, is_pitch) in [(yaw, false), (pitch, true)] {
            commands.entity(node).insert(TurretJoint {
                station: scene.station,
                index: scene.index,
                pitch: is_pitch,
                rest: Quat::IDENTITY,
            });
        }
        let mut muzzles = Vec::new();
        find_muzzles(&children, &names, entity, &mut muzzles);
        commands.entity(entity).insert(MuzzleNodes(muzzles));
        scene.rigged = true;
    }
}

/// Middle of the muzzles of a turret model, once it is there.
pub(crate) fn muzzle_position(world: &mut World, station: Entity, index: usize) -> Option<Vec3> {
    let points = world
        .query::<(&TurretScene, &MuzzleNodes)>()
        .iter(world)
        .find(|(scene, _)| scene.station == station && scene.index == index)?
        .1
        .0
        .clone()
        .into_iter()
        .filter_map(|node| world.get::<GlobalTransform>(node))
        .map(GlobalTransform::translation)
        .collect::<Vec<_>>();
    (!points.is_empty()).then(|| points.iter().sum::<Vec3>() / points.len() as f32)
}

/// Give every armed station its turrets, turn them and hide those of other
/// sectors.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_station_turrets(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    server: Option<Res<AssetServer>>,
    mut assets: Local<Option<TurretAssets>>,
    sector: Option<Res<TestSector>>,
    screen: Option<Res<AppScreen>>,
    stations: Query<(
        Entity,
        &Installation,
        &Position,
        &navpoint_simulation::Heading,
        &StationTurrets,
        &StationHull,
    )>,
    mut models: Query<(Entity, &TurretModel, &mut Visibility)>,
    mut joints: Query<(&TurretJoint, &mut Transform)>,
) {
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    for (entity, model, mut visibility) in &mut models {
        let Ok((_, station, ..)) = stations.get(model.station) else {
            commands.entity(entity).despawn();
            continue;
        };
        let here = sector.as_ref().is_some_and(|s| s.id == station.sector);
        visibility.set_if_neq(if in_sector && here {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (joint, mut transform) in &mut joints {
        let Ok((_, station, _, _, turrets, hull)) = stations.get(joint.station) else {
            continue;
        };
        let (Some(turret), Some(mount)) = (
            turrets.0.get(joint.index),
            station.kind.spec().turrets.get(joint.index),
        ) else {
            continue;
        };
        let (yaw, pitch) = turret_angles(mount, turret.aim_direction);
        let rotation = if joint.pitch {
            Quat::from_rotation_x(if hull.hull > 0.0 { pitch } else { DROOP })
        } else {
            joint.rest * Quat::from_rotation_y(-yaw)
        };
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    for (entity, station, position, heading, turrets, _) in &stations {
        if turrets.0.is_empty() || models.iter().any(|(_, model, _)| model.station == entity) {
            continue;
        }
        let assets = assets.get_or_insert_with(|| TurretAssets::new(&mut meshes, &mut materials));
        let here = sector.as_ref().is_some_and(|s| s.id == station.sector);
        commands
            .spawn((
                TurretModel { station: entity },
                Transform::from_translation(position.0)
                    .with_rotation(Quat::from_rotation_y(heading.yaw)),
                if here {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ))
            .with_children(|root| {
                for (index, mount) in station.kind.spec().turrets.iter().enumerate() {
                    let Some(server) = server.as_deref() else {
                        spawn_turret(root, assets, entity, index, mount);
                        continue;
                    };
                    let (path, base_radius) = turret_model(turret_weapon(station.kind, index));
                    let scene = server.load(GltfAssetLabel::Scene(0).from_asset(path));
                    root.spawn((
                        TurretScene {
                            station: entity,
                            index,
                            rigged: false,
                        },
                        WorldAssetRoot(scene),
                        Transform::from_translation(mount.position)
                            .with_rotation(turret_frame(mount))
                            .with_scale(Vec3::splat(socket_radius(mount.size) / base_radius)),
                        Visibility::Inherited,
                    ));
                }
            });
    }
}

#[derive(Component)]
pub(crate) struct WarningPanel;

#[derive(Component)]
pub(crate) struct WarningText;

pub(crate) fn spawn_warning_panel(mut commands: Commands) {
    commands.spawn((
        WarningPanel,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.0),
            bottom: px(80.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ZIndex(6),
        children![(
            WarningText,
            Text::new(""),
            TextColor(Color::srgb(1.0, 0.45, 0.35)),
            BackgroundColor(Color::srgba(0.12, 0.02, 0.02, 0.85)),
            Node {
                padding: UiRect::axes(px(14.0), px(8.0)),
                ..default()
            },
            Pickable::IGNORE,
        )],
    ));
}

/// The warning line; empty while nobody is after the player.  ASCII like the
/// other HUD text.
fn warning_text(world: &mut World, player: Entity) -> String {
    let hostile = hostile_stations(world, player);
    let Some((_, kind, seconds)) = hostile.iter().copied().max_by(|a, b| a.2.total_cmp(&b.2))
    else {
        return String::new();
    };
    let mut text = format!("WARNING: {} IS HOSTILE", kind.name().to_uppercase());
    if hostile.len() > 1 {
        text.push_str(&format!(" (+{} MORE)", hostile.len() - 1));
    }
    if seconds > 0.0 {
        text.push_str(&format!(" {:.0}s", seconds.ceil()));
    }
    text
}

pub(crate) fn update_warning_panel(world: &mut World) {
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    let player = world
        .query_filtered::<Entity, With<PlayerShip>>()
        .iter(world)
        .next();
    let label = player
        .filter(|_| in_sector)
        .map(|player| warning_text(world, player))
        .unwrap_or_default();
    let size = 20.0
        * world
            .get_resource::<UserSettings>()
            .map_or(1.0, |user| user.ui_scale);
    let mut panels = world.query_filtered::<&mut Visibility, With<WarningPanel>>();
    for mut visibility in panels.iter_mut(world) {
        visibility.set_if_neq(if label.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let mut texts = world.query_filtered::<(&mut Text, &mut TextFont), With<WarningText>>();
    for (mut text, mut font) in texts.iter_mut(world) {
        if text.as_str() != label {
            text.0.clone_from(&label);
        }
        font.set_if_neq(TextFont {
            font_size: FontSize::Px(size),
            ..font.clone()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{
        CombatEvents, DockKind, HOME_SECTOR, PendingShot, STATION_LARGE_WEAPONS, WeaponSource,
        apply_volley, spawn_installation, spawn_test_sector,
    };

    #[test]
    fn every_station_turret_has_a_released_model_with_joints() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        let mut large = std::collections::BTreeSet::new();
        for kind in DockKind::ALL {
            for index in 0..kind.spec().turrets.len() {
                let weapon = turret_weapon(kind, index);
                let (path, base_radius) = turret_model(weapon);
                let bytes =
                    std::fs::read(runtime.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
                // The node names stand as text in the JSON chunk of the GLB.
                let text = String::from_utf8_lossy(&bytes);
                for node in ["PIVOT_YAW", "PIVOT_PITCH", "MUZZLE_"] {
                    assert!(text.contains(node), "{path} has no {node}");
                }
                assert!(base_radius > 0.0);
                if weapon.size == ModuleSize::Large {
                    large.insert(path);
                }
            }
        }
        // Each of the large weapons of a station looks different.
        assert_eq!(large.len(), STATION_LARGE_WEAPONS.len());
    }

    #[test]
    fn turrets_get_models_that_follow_their_aim() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, sync_station_turrets);
        spawn_test_sector(app.world_mut());
        let station = spawn_installation(
            app.world_mut(),
            DockKind::PlatformMedium,
            HOME_SECTOR,
            Vec3::ZERO,
            0.0,
        );
        app.update();
        app.update();
        let count = DockKind::PlatformMedium.spec().turrets.len();
        let joints = |app: &mut App| {
            app.world_mut()
                .query::<(&TurretJoint, &Transform)>()
                .iter(app.world())
                .filter(|(joint, _)| !joint.pitch && joint.index == 0)
                .map(|(_, transform)| transform.rotation)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            app.world_mut()
                .query::<&TurretJoint>()
                .iter(app.world())
                .count(),
            2 * count
        );
        let before = joints(&mut app);
        app.world_mut()
            .get_mut::<StationTurrets>(station)
            .unwrap()
            .0[0]
            .aim_direction = Vec3::X;
        app.update();
        let after = joints(&mut app);
        assert_eq!((before.len(), after.len()), (1, 1));
        // The barrels, which run along local -Z, now point to starboard.
        assert!((after[0] * Vec3::NEG_Z).abs_diff_eq(Vec3::X, 1e-4));
        assert_ne!(before, after);
    }

    #[test]
    fn a_hit_station_warns_the_player() {
        let mut world = World::new();
        spawn_test_sector(&mut world);
        let player = world.resource::<TestSector>().player;
        let station = spawn_installation(
            &mut world,
            DockKind::PlatformMedium,
            HOME_SECTOR,
            Vec3::X * 500.0,
            0.0,
        );
        assert_eq!(warning_text(&mut world, player), "");
        apply_volley(
            &mut world,
            &[PendingShot {
                source: WeaponSource::Ship,
                owner: player,
                hardpoint_index: 0,
                target: station,
                weapon_id: "turret_pulse",
                weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
                damage: 18.0,
                muzzle_position: Vec3::ZERO,
                direction: Vec3::X,
            }],
        );
        world.resource_mut::<CombatEvents>().clear();
        assert_eq!(
            warning_text(&mut world, player),
            "WARNING: BASTION IS HOSTILE 60s"
        );
    }
}
