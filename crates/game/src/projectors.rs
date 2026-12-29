//! Traktorstrahlprojektoren (design.md §4.11).  Die bündige Fassung gehört zum
//! Rumpfmodell; hier öffnen sich die drei Klappen und die Linse fährt aus,
//! solange der Projektor einen Container hält.

use bevy::prelude::*;
use navpoint_simulation::{ContainerPhase, FreightContainer, FreightLink, SalvagePod, TestSector};

use crate::cargo_containers::{CargoContainersAttached, ViewerCargo};

const OPEN_SECONDS: f32 = 0.6;
const FLAPS: u8 = 3;

/// One projector of a ship, at the root of its moving parts.
#[derive(Component)]
pub(crate) struct ProjectorFixture {
    owner: Entity,
    index: usize,
    radius: f32,
    open: f32,
}

#[derive(Component)]
pub(crate) struct ProjectorFlap {
    angle: f32,
}

#[derive(Component)]
pub(crate) struct ProjectorLens;

#[derive(Component)]
pub(crate) struct ProjectorsAttached;

#[derive(Resource)]
pub(crate) struct ProjectorAssets {
    flap: Handle<Mesh>,
    lens: Handle<Mesh>,
    dark: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
}

/// Flap pose for an opening between 0 (closed over the lens) and 1.
fn flap_transform(angle: f32, open: f32, radius: f32) -> Transform {
    let turn = Quat::from_rotation_y(angle);
    // Hinged at the rim: closed it lies flat, open it stands away from the lens.
    let hinge = turn * Vec3::new(0.0, radius * 0.22, radius * 0.8);
    let lift = Quat::from_rotation_x(open * 1.9);
    Transform {
        translation: hinge + turn * (lift * Vec3::new(0.0, 0.0, -radius * 0.4)),
        rotation: turn * lift,
        scale: Vec3::new(radius * 0.8, radius * 0.1, radius * 0.8),
    }
}

pub(crate) fn attach_projectors(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    assets: Option<Res<ProjectorAssets>>,
    ships: Query<(Entity, &CargoContainersAttached), Without<ProjectorsAttached>>,
) {
    let Some(assets) = assets else {
        if let (Some(mut meshes), Some(mut materials)) = (meshes, materials) {
            commands.insert_resource(ProjectorAssets {
                flap: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
                lens: meshes.add(Sphere::new(1.0)),
                dark: materials.add(Color::srgb(0.1, 0.12, 0.15)),
                glow: materials.add(StandardMaterial {
                    base_color: Color::srgb(0.4, 0.9, 1.0),
                    emissive: LinearRgba::rgb(0.6, 2.4, 3.0),
                    ..default()
                }),
            });
        }
        return;
    };
    for (ship, attached) in &ships {
        commands.entity(ship).insert(ProjectorsAttached);
        for (index, projector) in attached.rig.projectors.iter().enumerate() {
            let radius = projector.radius;
            let root = commands
                .spawn((
                    ChildOf(ship),
                    ProjectorFixture {
                        owner: ship,
                        index,
                        radius,
                        open: 0.0,
                    },
                    Transform::from_translation(projector.position)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, projector.facing)),
                    Visibility::Inherited,
                ))
                .id();
            commands.spawn((
                ChildOf(root),
                ProjectorLens,
                Mesh3d(assets.lens.clone()),
                MeshMaterial3d(assets.glow.clone()),
                Transform::from_scale(Vec3::new(radius * 0.45, radius * 0.25, radius * 0.45)),
            ));
            for flap in 0..FLAPS {
                let angle = f32::from(flap) * core::f32::consts::TAU / f32::from(FLAPS);
                commands.spawn((
                    ChildOf(root),
                    ProjectorFlap { angle },
                    Mesh3d(assets.flap.clone()),
                    MeshMaterial3d(assets.dark.clone()),
                    flap_transform(angle, 0.0, radius),
                ));
            }
        }
    }
}

type Ships<'w, 's> = Query<'w, 's, (Option<&'static ViewerCargo>, Option<&'static SalvagePod>)>;

type Flaps<'w, 's> = Query<
    'w,
    's,
    (&'static ProjectorFlap, &'static mut Transform),
    (Without<ProjectorLens>, Without<ProjectorFixture>),
>;

type Lenses<'w, 's> =
    Query<'w, 's, &'static mut Transform, (With<ProjectorLens>, Without<ProjectorFixture>)>;

pub(crate) fn animate_projectors(
    time: Res<Time>,
    sector: Option<Res<TestSector>>,
    ships: Ships,
    containers: Query<&FreightContainer>,
    mut fixtures: Query<(&mut ProjectorFixture, &Children)>,
    mut flaps: Flaps,
    mut lenses: Lenses,
) {
    for (mut fixture, children) in &mut fixtures {
        let Ok((viewer, pod)) = ships.get(fixture.owner) else {
            continue;
        };
        let fetched = containers
            .iter()
            .filter(|container| {
                container.link == FreightLink::Fetching(fixture.owner)
                    && sector.as_ref().is_some_and(|s| s.id == container.sector)
            })
            .map(|container| &container.unit);
        let active = viewer
            .into_iter()
            .flat_map(ViewerCargo::units)
            .chain(pod.map(|pod| &pod.unit))
            .chain(fetched)
            .any(|unit| {
                unit.phase
                    == ContainerPhase::Towed {
                        beam: Some(fixture.index),
                    }
            });
        let target = if active { 1.0 } else { 0.0 };
        let step = time.delta_secs() / OPEN_SECONDS;
        fixture.open = fixture.open + (target - fixture.open).clamp(-step, step);
        // A slow pulse while the beam is on.
        let pulse = 1.0 + 0.15 * (time.elapsed_secs() * 7.0).sin() * fixture.open;
        for &child in children {
            if let Ok((flap, mut transform)) = flaps.get_mut(child) {
                *transform = flap_transform(flap.angle, fixture.open, fixture.radius);
            } else if let Ok(mut transform) = lenses.get_mut(child) {
                let r = fixture.radius;
                transform.translation = Vec3::Y * r * 0.5 * fixture.open;
                transform.scale = Vec3::new(r * 0.45, r * 0.25, r * 0.45) * pulse;
            }
        }
    }
}
