//! Traktorstrahlen (design.md §4.11).  Die bündige Fassung gehört zum Schiffs-
//! oder Stationsmodell (jedes Schiff mit Containern hat welche); hier öffnen sich die drei Klappen und die Linse fährt
//! aus, solange der Emitter etwas hält.  Jeder Griff wird mit vier Strahlen und
//! dem Rahmen zwischen den Griffpunkten gezeichnet.

use bevy::prelude::*;
use navpoint_simulation::{
    Heading, Installation, Position, Projector, TestSector, TractorHold, TractorHolds,
};

use crate::AppScreen;
use crate::cargo_containers::{BerthedContainers, CargoContainersAttached, ViewerCargo};

const OPEN_SECONDS: f32 = 0.6;
const FLAPS: u8 = 3;
/// Socket of a station emitter, as in `stations/common.py::projector`.
const STATION_RADIUS: f32 = 1.8;
const STATION_LIFT: f32 = 0.6;
/// Top of a ship's socket above the projector position
/// (`ships/common.py::projector`).
const SOCKET_TOP: f32 = 0.24;
/// Underside of a closed flap above its fixture, per unit of radius.
const FLAP_BASE: f32 = 0.17;

/// One emitter of a ship or station, at the root of its moving parts.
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

/// A fixture at a station emitter; it only exists while open.
#[derive(Component)]
pub(crate) struct StationProjector;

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

fn spawn_fixture(
    commands: &mut Commands,
    assets: &ProjectorAssets,
    owner: Entity,
    index: usize,
    radius: f32,
    place: Transform,
) -> Entity {
    let root = commands
        .spawn((
            ProjectorFixture {
                owner,
                index,
                radius,
                open: 0.0,
            },
            place,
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
    root
}

/// Where the moving parts of a ship's emitter sit: small ones would vanish in
/// their socket, so they are lifted until the closed flaps lie on it.
fn ship_place(projector: &Projector) -> Transform {
    let lift = (SOCKET_TOP - FLAP_BASE * projector.radius).max(0.0);
    Transform::from_translation(projector.position + projector.facing * lift)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, projector.facing))
}

/// Ships with containers whose emitters are still missing.
type Unfitted<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static CargoContainersAttached>,
        Option<&'static BerthedContainers>,
    ),
    (
        Or<(With<CargoContainersAttached>, With<BerthedContainers>)>,
        Without<ProjectorsAttached>,
    ),
>;

pub(crate) fn attach_projectors(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    assets: Option<Res<ProjectorAssets>>,
    ships: Unfitted,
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
    for (ship, rigged, berthed) in &ships {
        commands.entity(ship).insert(ProjectorsAttached);
        let projectors = rigged
            .map(|attached| attached.rig.projectors)
            .or_else(|| berthed.map(BerthedContainers::projectors))
            .unwrap_or_default();
        for (index, projector) in projectors.iter().enumerate() {
            let place = ship_place(projector);
            let root = spawn_fixture(&mut commands, &assets, ship, index, projector.radius, place);
            commands.entity(root).insert(ChildOf(ship));
        }
    }
}

type Flaps<'w, 's> = Query<
    'w,
    's,
    (&'static ProjectorFlap, &'static mut Transform),
    (Without<ProjectorLens>, Without<ProjectorFixture>),
>;

type Lenses<'w, 's> =
    Query<'w, 's, &'static mut Transform, (With<ProjectorLens>, Without<ProjectorFixture>)>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn animate_projectors(
    time: Res<Time>,
    screen: Option<Res<AppScreen>>,
    holds: Option<Res<TractorHolds>>,
    viewers: Query<&ViewerCargo>,
    display: Query<&BerthedContainers>,
    mut fixtures: Query<(&mut ProjectorFixture, &Children)>,
    mut flaps: Flaps,
    mut lenses: Lenses,
) {
    let holds = shown_holds(screen.as_deref(), holds.as_deref(), &viewers, &display);
    for (mut fixture, children) in &mut fixtures {
        let active = holds.iter().any(|hold| {
            hold.holder == fixture.owner
                && hold.beams.iter().any(|beam| beam.emitter == fixture.index)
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

/// The holds of what is shown: the sector's, or the cargo demos of the viewer.
fn shown_holds<'a>(
    screen: Option<&AppScreen>,
    sector: Option<&'a TractorHolds>,
    viewers: &'a Query<&ViewerCargo>,
    display: &'a Query<&BerthedContainers>,
) -> Vec<&'a TractorHold> {
    if screen.is_none_or(|screen| *screen == AppScreen::Sector) {
        sector.into_iter().flat_map(|holds| &holds.0).collect()
    } else {
        viewers
            .iter()
            .flat_map(ViewerCargo::holds)
            .chain(display.iter().flat_map(BerthedContainers::holds))
            .collect()
    }
}

type StationFixtures<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static ProjectorFixture, &'static mut Visibility),
    With<StationProjector>,
>;

/// Open a fixture at every station emitter that holds something, and remove
/// those that have closed again.
pub(crate) fn sync_station_projectors(
    mut commands: Commands,
    screen: Option<Res<AppScreen>>,
    sector: Option<Res<TestSector>>,
    holds: Option<Res<TractorHolds>>,
    assets: Option<Res<ProjectorAssets>>,
    stations: Query<(&Installation, &Position, &Heading)>,
    mut fixtures: StationFixtures,
) {
    let (Some(assets), Some(sector)) = (assets, sector) else {
        return;
    };
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    let mut wanted = holds
        .iter()
        .flat_map(|holds| &holds.0)
        .flat_map(|hold| hold.beams.map(|beam| (hold.holder, beam.emitter)))
        .collect::<Vec<_>>();
    wanted.sort_unstable();
    wanted.dedup();
    for (entity, fixture, mut visibility) in &mut fixtures {
        let held = wanted
            .iter()
            .position(|&key| key == (fixture.owner, fixture.index));
        if let Some(index) = held {
            wanted.remove(index);
        }
        let here = stations
            .get(fixture.owner)
            .is_ok_and(|(station, ..)| station.sector == sector.id);
        if !here || (held.is_none() && fixture.open <= 0.0) {
            commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(if in_sector {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if !in_sector {
        return;
    }
    for (owner, index) in wanted {
        let Ok((station, position, heading)) = stations.get(owner) else {
            continue;
        };
        let Some(emitter) = station.kind.spec().emitters.get(index) else {
            continue;
        };
        let turn = Quat::from_rotation_y(heading.yaw);
        let facing = turn * emitter.facing;
        let place = Transform::from_translation(
            position.0 + turn * emitter.position + facing * STATION_LIFT,
        )
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, facing));
        let root = spawn_fixture(&mut commands, &assets, owner, index, STATION_RADIUS, place);
        commands.entity(root).insert(StationProjector);
    }
}

/// Four beams to the four grip points and the frame between them.
pub(crate) fn draw_tractor_beams(
    mut gizmos: Gizmos,
    screen: Option<Res<AppScreen>>,
    holds: Option<Res<TractorHolds>>,
    viewers: Query<&ViewerCargo>,
    display: Query<&BerthedContainers>,
) {
    let colour = Color::srgb(0.35, 0.85, 1.0);
    for hold in shown_holds(screen.as_deref(), holds.as_deref(), &viewers, &display) {
        for (index, beam) in hold.beams.iter().enumerate() {
            gizmos.line(beam.from, beam.to, colour.with_alpha(0.55));
            gizmos.line(beam.to, hold.beams[(index + 1) % 4].to, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use navpoint_simulation::{DockKind, TractorBeam};

    use super::*;

    #[test]
    fn station_emitters_open_while_holding_and_disappear_afterwards() {
        let mut world = World::new();
        world.init_resource::<Time>();
        navpoint_simulation::spawn_test_sector(&mut world);
        let sector = world.resource::<TestSector>().id;
        world.insert_resource(ProjectorAssets {
            flap: Handle::default(),
            lens: Handle::default(),
            dark: Handle::default(),
            glow: Handle::default(),
        });
        let station = world
            .spawn((
                Installation {
                    kind: DockKind::Salvage,
                    sector,
                },
                Position(Vec3::new(100.0, 0.0, 0.0)),
                Heading {
                    yaw: 0.0,
                    pitch: 0.0,
                    roll: 0.0,
                },
            ))
            .id();
        let beams = [0, 1, 1, 0].map(|emitter| TractorBeam {
            emitter,
            from: Vec3::ZERO,
            to: Vec3::ONE,
        });
        world.insert_resource(TractorHolds(vec![TractorHold {
            holder: station,
            object: station,
            beams,
        }]));
        let frame = |world: &mut World| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(200));
            world.run_system_once(sync_station_projectors).unwrap();
            world.run_system_once(animate_projectors).unwrap();
        };
        let fixtures = |world: &mut World| {
            world
                .query_filtered::<&ProjectorFixture, With<StationProjector>>()
                .iter(world)
                .map(|fixture| (fixture.index, fixture.open))
                .collect::<Vec<_>>()
        };
        for _ in 0..4 {
            frame(&mut world);
        }
        let mut open = fixtures(&mut world);
        open.sort_by_key(|(index, _)| *index);
        assert_eq!(open, [(0, 1.0), (1, 1.0)]);
        world.resource_mut::<TractorHolds>().0.clear();
        for _ in 0..5 {
            frame(&mut world);
        }
        assert!(fixtures(&mut world).is_empty());
    }
}
