//! Released models without a catalog entry (stations, capsules, containers,
//! parts). The model viewer lists them after the ships and weapons.

use bevy::{gltf::GltfAssetLabel, prelude::*, world_serialization::WorldAssetRoot};

use crate::model_viewer::VIEWER_TARGET;

/// One released GLB shown as it is.
#[derive(Debug, Clone, Copy)]
pub struct Exhibit {
    pub id: &'static str,
    pub display_name: &'static str,
    pub category: &'static str,
    /// Path relative to `assets/runtime`.
    pub path: &'static str,
    /// Centre of the model bounds; the orbit camera turns around it.
    pub centre: Vec3,
    /// Largest side of the model bounds.
    pub extent: f32,
}

impl Exhibit {
    const fn new(
        id: &'static str,
        display_name: &'static str,
        category: &'static str,
        path: &'static str,
        centre: [f32; 3],
        extent: f32,
    ) -> Self {
        Self {
            id,
            display_name,
            category,
            path,
            centre: Vec3::from_array(centre),
            extent,
        }
    }

    pub fn camera_distance(&self) -> f32 {
        // Stations are long and flat, small parts need more room around them.
        self.extent * if self.extent > 100.0 { 1.1 } else { 2.0 }
    }
}

#[rustfmt::skip]
pub const EXHIBITS: &[Exhibit] = &[
    Exhibit::new("station.trade", "Handelsstation", "Station", "stations/station.trade.lod0.glb", [14.0, 0.0, 0.8], 508.0),
    Exhibit::new("station.refinery", "Raffinerie", "Station", "stations/station.refinery.lod0.glb", [0.0, 16.4, 10.2], 576.0),
    Exhibit::new("station.exchange", "Rohstoffboerse", "Station", "stations/station.exchange.lod0.glb", [0.0, 13.9, 8.1], 456.0),
    Exhibit::new("station.industry", "Industriewerk", "Station", "stations/station.industry.lod0.glb", [0.0, 0.1, 78.7], 504.0),
    Exhibit::new("station.depot", "Depot", "Station", "stations/station.depot.lod0.glb", [0.0, 0.0, 3.0], 386.0),
    Exhibit::new("station.habitat", "Habitat", "Station", "stations/station.habitat.lod0.glb", [-30.0, 30.9, 0.0], 536.0),
    Exhibit::new("station.guard", "Wachstation", "Station", "stations/station.guard.lod0.glb", [0.0, 0.6, 18.2], 520.0),
    Exhibit::new("station.headquarters", "Fraktionshauptquartier", "Station", "stations/station.headquarters.lod0.glb", [0.0, 63.1, -9.2], 416.0),
    Exhibit::new("station.sector_hq", "Sektorhauptquartier", "Station", "stations/station.sector_hq.lod0.glb", [0.0, 46.0, -22.7], 446.0),
    Exhibit::new("station.research", "Forschungsstation", "Station", "stations/station.research.lod0.glb", [24.9, 11.1, 30.2], 330.0),
    Exhibit::new("station.farm", "Farmstation", "Station", "stations/station.farm.lod0.glb", [0.0, -1.2, -6.0], 436.0),
    Exhibit::new("station.outfitter", "Ausstatter", "Station", "stations/station.outfitter.lod0.glb", [0.0, 13.2, -0.3], 428.0),
    Exhibit::new("station.salvage", "Bergungsstation", "Station", "stations/station.salvage.lod0.glb", [51.8, 9.9, -20.3], 273.0),
    Exhibit::new("station.chemistry", "Chemiewerk", "Station", "stations/station.chemistry.lod0.glb", [0.0, 2.0, 47.3], 512.0),
    Exhibit::new("station.electronics", "Elektronikwerk", "Station", "stations/station.electronics.lod0.glb", [0.0, -2.0, 17.2], 512.0),
    Exhibit::new("station.arsenal", "Arsenal", "Station", "stations/station.arsenal.lod0.glb", [0.0, 11.0, 17.2], 512.0),
    Exhibit::new("station.manufactory", "Manufaktur", "Station", "stations/station.manufactory.lod0.glb", [0.0, -2.0, 17.2], 512.0),
    Exhibit::new("station.shipyard", "Werft", "Station", "stations/station.shipyard.lod0.glb", [0.0, -11.0, 47.3], 512.0),
    Exhibit::new("station.platform_light", "Wachboje", "Station", "stations/station.platform_light.lod0.glb", [0.0, 1.3, 12.0], 46.0),
    Exhibit::new("station.platform_medium", "Bastion", "Station", "stations/station.platform_medium.lod0.glb", [0.0, 3.3, -1.1], 94.0),
    Exhibit::new("station.platform_heavy", "Zitadelle", "Station", "stations/station.platform_heavy.lod0.glb", [0.0, 0.0, 0.0], 189.0),
    Exhibit::new("station.satellite_relay", "Relaissatellit", "Station", "stations/station.satellite_relay.lod0.glb", [0.0, 3.2, -2.9], 24.0),
    Exhibit::new("station.satellite_survey", "Vermessungssatellit", "Station", "stations/station.satellite_survey.lod0.glb", [0.0, 0.2, -0.7], 18.0),
    Exhibit::new("station.satellite_beacon", "Gate-Bake", "Station", "stations/station.satellite_beacon.lod0.glb", [0.0, 0.0, 0.0], 16.0),
    Exhibit::new("utility.escape_capsule.scout", "Rettungskapsel Scout", "Kapsel", "scout_capsule/utility.escape_capsule.scout.lod0.glb", [0.0, -0.2, 0.0], 8.2),
    Exhibit::new("utility.escape_capsule.medium", "Rettungskapsel M", "Kapsel", "escape_capsules/utility.escape_capsule.medium.lod0.glb", [0.0, -0.1, 0.0], 7.2),
    Exhibit::new("utility.escape_capsule.large", "Rettungskapsel L", "Kapsel", "escape_capsules/utility.escape_capsule.large.lod0.glb", [0.0, -0.1, 0.0], 9.8),
    Exhibit::new("cargo.container.m2.light", "Container hell", "Container", "m2_ships/cargo.container.m2.light.lod0.glb", [0.0, 1.2, 0.0], 24.0),
    Exhibit::new("cargo.container.m2.rust", "Container Rost", "Container", "m2_ships/cargo.container.m2.rust.lod0.glb", [0.0, 1.2, 0.0], 24.0),
    Exhibit::new("cargo.container.v3.small", "Container klein", "Container", "m2_ships/cargo.container.v3.small.lod0.glb", [0.0, 0.0, 0.0], 8.0),
    Exhibit::new("part.v3.blast_door", "Panzertor", "Bauteil", "construction_ships/part.v3.blast_door.lod0.glb", [0.0, 0.1, 0.0], 38.4),
];

/// Root entity of the exhibit shown in the viewer.
#[derive(Component)]
pub struct ExhibitRoot;

/// Spawn an exhibit. Without an `AssetServer` only the empty root exists.
pub(crate) fn spawn(world: &mut World, exhibit: &'static Exhibit) -> Entity {
    let root = world
        .spawn((
            ExhibitRoot,
            Name::new(exhibit.id),
            Transform::from_translation(VIEWER_TARGET),
            Visibility::Visible,
        ))
        .id();
    if let Some(server) = world.get_resource::<AssetServer>() {
        let scene = server.load(GltfAssetLabel::Scene(0).from_asset(exhibit.path));
        world.spawn((
            WorldAssetRoot(scene),
            ChildOf(root),
            Transform::from_translation(-exhibit.centre),
            Visibility::Inherited,
        ));
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhibits_list_every_released_model_without_a_catalog_entry() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for exhibit in EXHIBITS {
            assert!(runtime.join(exhibit.path).is_file(), "{}", exhibit.id);
        }
        for folder in std::fs::read_dir(&runtime).unwrap() {
            let folder = folder.unwrap().path();
            if !folder.is_dir() {
                continue;
            }
            for file in std::fs::read_dir(&folder).unwrap() {
                let name = file.unwrap().file_name().into_string().unwrap();
                let Some(stem) = name.strip_suffix(".lod0.glb") else {
                    continue;
                };
                let path = format!("{}/{name}", folder.file_name().unwrap().to_str().unwrap());
                assert!(
                    EXHIBITS.iter().any(|exhibit| exhibit.id == stem)
                        || crate::fleet_assets::is_catalog_model(&path),
                    "{path} is not shown in the model viewer"
                );
            }
        }
    }
}
