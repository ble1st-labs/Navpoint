//! Darstellung der bergbaren Kapsel (design.md §4.13).

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    ContainerPhase, PlayerShip, RELEASE_SECONDS, SalvagePod, TestSector, queue_salvage_toggle,
};

use crate::AppScreen;
use crate::thrusters::{PuffAssets, spawn_puff};

const MODEL: &str = "escape_capsules/utility.escape_capsule.medium.lod0.glb";

#[derive(Component)]
pub(crate) struct SalvagePodModel;

type Players<'w, 's> =
    Query<'w, 's, (&'static Transform, Option<&'static SalvagePod>), With<PlayerShip>>;

type Models<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut Transform, &'static mut Visibility),
    (With<SalvagePodModel>, Without<PlayerShip>),
>;

pub(crate) fn sync_salvage_pod(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    sector: Option<Res<TestSector>>,
    players: Players,
    mut models: Models,
) {
    let found = players
        .iter()
        .find_map(|(ship, pod)| pod.map(|pod| (ship, pod)));
    let Some((ship, pod)) = found else {
        for (model, ..) in &models {
            commands.entity(model).despawn();
        }
        return;
    };
    let visibility = if sector.is_some_and(|sector| sector.id == pod.sector) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if models.is_empty() {
        if let Some(server) = server {
            commands.spawn((
                SalvagePodModel,
                Transform::from_translation(pod.unit.position),
                visibility,
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
            ));
        }
        return;
    }
    for (_, mut transform, mut shown) in &mut models {
        transform.translation = pod.unit.position;
        // A clamped pod turns with the ship; adrift it keeps its attitude.
        if pod.mounted.is_some()
            || matches!(
                pod.unit.phase,
                ContainerPhase::Towed { .. } | ContainerPhase::Docking
            )
        {
            transform.rotation = ship.rotation;
        }
        *shown = visibility;
    }
}

const PUFF_INTERVAL: f32 = 0.05;

/// The pod flies with its own thrusters, like a container.
pub(crate) fn emit_salvage_puffs(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<PuffAssets>>,
    players: Players,
    models: Query<Entity, With<SalvagePodModel>>,
    mut since: Local<(f32, u32)>,
) {
    let (Some(assets), Some((_, Some(pod))), Some(model)) =
        (assets, players.iter().next(), models.iter().next())
    else {
        return;
    };
    since.0 += time.delta_secs();
    if since.0 < PUFF_INTERVAL {
        return;
    }
    *since = (0.0, since.1 + 1);
    // Gas leaves against the wanted acceleration.
    let exhaust = match pod.unit.phase {
        ContainerPhase::Drifting { elapsed, .. } if elapsed < 2.0 => Vec3::Y,
        ContainerPhase::Drifting { elapsed, .. } if elapsed > RELEASE_SECONDS - 3.0 => Vec3::NEG_Y,
        // Coming in: pushing towards the ship above it.
        ContainerPhase::Towed { .. } | ContainerPhase::Docking => Vec3::NEG_Y,
        _ => return,
    };
    for z in [-1.8, 1.8] {
        spawn_puff(
            &mut commands,
            &assets,
            model,
            exhaust * 1.8 + Vec3::Z * z,
            exhaust,
            0.4,
            since.1,
        );
    }
}

pub(crate) fn draw_salvage_beam(mut gizmos: Gizmos, players: Players) {
    for (ship, pod) in &players {
        let Some(pod) = pod else {
            continue;
        };
        let ContainerPhase::Towed { beam: Some(beam) } = pod.unit.phase else {
            continue;
        };
        let projector = &pod.rig(false).projectors[beam];
        let emitter =
            ship.transform_point(projector.position + projector.facing * projector.radius * 0.6);
        gizmos.line(emitter, pod.unit.position, Color::srgb(0.35, 0.85, 1.0));
    }
}

/// Caption of the next pod action.
pub(crate) fn action_label(pod: Option<&SalvagePod>) -> &'static str {
    match pod {
        Some(pod) if pod.mounted.is_some() => "Kapsel lösen",
        Some(pod) if pod.recall => "Bergung abbrechen",
        _ => "Kapsel bergen",
    }
}

/// `B` fetches the pod, stops fetching or lets a clamped one go.
pub(crate) fn read_salvage_key(world: &mut World) {
    let pressed = world
        .get_resource::<ButtonInput<KeyCode>>()
        .is_some_and(|keys| keys.just_pressed(KeyCode::KeyB));
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    if pressed && in_sector {
        toggle_player_salvage(world);
    }
}

pub(crate) fn toggle_player_salvage(world: &mut World) {
    let players = world
        .query_filtered::<Entity, With<PlayerShip>>()
        .iter(world)
        .collect::<Vec<_>>();
    for player in players {
        queue_salvage_toggle(world, player);
    }
}
