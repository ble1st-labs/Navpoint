//! Per-sector equirectangular skybox dome rendered behind the sector view.
//!
//! Uses a large camera-centered inverted sphere with an unlit `StandardMaterial`
//! so every 2:1 PNG under `assets/runtime/skyboxes/` works identically on
//! desktop and Android without custom shaders.

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use navpoint_simulation::{AMBER_SECTOR, ActiveSector, BLUE_SECTOR, HOME_SECTOR, SHOWROOM_SECTOR};

const SKYBOX_RADIUS: f32 = 5000.0;

#[derive(Component)]
pub(crate) struct SectorSkyboxDome;

#[derive(Resource, Default)]
pub(crate) struct SkyboxState {
    active_sector: Option<u32>,
    material: Option<Handle<StandardMaterial>>,
}

pub(crate) fn skybox_asset_path(sector_id: u32) -> &'static str {
    match sector_id {
        HOME_SECTOR => "skyboxes/planet_01_ring_amber.png",
        BLUE_SECTOR => "skyboxes/nebula_01_deep_blue.png",
        AMBER_SECTOR => "skyboxes/planet_02_terran_blue.png",
        SHOWROOM_SECTOR => "skyboxes/nebula_07_cold_void.png",
        _ => "skyboxes/nebula_07_cold_void.png",
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_sector_skybox(
    mut commands: Commands,
    asset_server: Option<Res<AssetServer>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    active_sector: Option<Res<ActiveSector>>,
    cameras: Query<&Transform, (With<crate::screens::AppCamera>, Without<SectorSkyboxDome>)>,
    mut domes: Query<&mut Transform, With<SectorSkyboxDome>>,
    mut state: Local<Option<SkyboxState>>,
) {
    let Some(asset_server) = asset_server else {
        return;
    };
    let Some(sector_id) = active_sector.map(|s| s.0) else {
        return;
    };
    let state = state.get_or_insert_with(SkyboxState::default);

    if state.material.is_none() {
        let path = skybox_asset_path(sector_id);
        let texture: Handle<Image> = asset_server.load(path);
        let material = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(texture),
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let mesh = meshes.add(Sphere::new(SKYBOX_RADIUS).mesh().uv(32, 16));
        let cam_pos = cameras.iter().next().map_or(Vec3::ZERO, |t| t.translation);
        commands.spawn((
            SectorSkyboxDome,
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(cam_pos).with_scale(Vec3::new(-1.0, 1.0, 1.0)),
            NotShadowCaster,
            NotShadowReceiver,
        ));
        state.material = Some(material);
        state.active_sector = Some(sector_id);
        info!(
            target: "navpoint::simulation",
            sector_id,
            skybox = path,
            "Sector skybox attached"
        );
    } else if state.active_sector != Some(sector_id)
        && let Some(mat_handle) = &state.material
        && let Some(mut material) = materials.get_mut(mat_handle)
    {
        let path = skybox_asset_path(sector_id);
        material.base_color_texture = Some(asset_server.load(path));
        state.active_sector = Some(sector_id);
        info!(
            target: "navpoint::simulation",
            sector_id,
            skybox = path,
            "Sector skybox switched"
        );
    }

    if let Some(cam_transform) = cameras.iter().next() {
        for mut dome_transform in &mut domes {
            dome_transform.translation = cam_transform.translation;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_sector_maps_to_a_distinct_existing_runtime_skybox() {
        let home = skybox_asset_path(HOME_SECTOR);
        let blue = skybox_asset_path(BLUE_SECTOR);
        let amber = skybox_asset_path(AMBER_SECTOR);
        let showroom = skybox_asset_path(SHOWROOM_SECTOR);
        assert_ne!(home, blue);
        assert_ne!(home, amber);
        assert_ne!(blue, amber);
        assert_ne!(showroom, home);
        assert_ne!(showroom, blue);
        assert_ne!(showroom, amber);
        for rel in [home, blue, amber, showroom] {
            let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/runtime")
                .join(rel);
            assert!(full.is_file(), "missing skybox asset {}", full.display());
        }
    }
}
