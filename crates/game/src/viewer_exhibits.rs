//! Released models without a catalog entry (the new v3 ships, stations,
//! capsules, containers, drones, parts, weapons and ordnance). The model
//! viewer lists them after the ships and weapons of the catalog, category by
//! category.

use std::sync::LazyLock;

use bevy::{gltf::GltfAssetLabel, prelude::*, world_serialization::WorldAssetRoot};
use navpoint_simulation::{AMMO_DEFINITIONS, ModuleSize, WEAPON_DEFINITIONS, WeaponDefinition};

use crate::model_viewer::VIEWER_TARGET;
use crate::ordnance::{ORDNANCE_MODELS, projectile_model};
use crate::ship_layouts::{ViewerShip, layout};
use crate::weapon_assets::{weapon_asset_id, weapon_glb};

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

    /// A ship shown like the catalog ships, with turrets and its own buttons.
    const fn ship(id: &'static str, display_name: &'static str, path: &'static str) -> Self {
        Self::new(id, display_name, "Schiff", path, [0.0; 3], 0.0)
    }

    pub fn camera_distance(&self) -> f32 {
        if let Some(ship) = layout(self.id) {
            let size = ship.max - ship.min;
            return size.x.max(size.z) * 1.65 + size.y;
        }
        // Stations are long and flat, small parts need more room around them.
        self.extent * if self.extent > 100.0 { 1.1 } else { 2.0 }
    }
}

/// Every exhibit: the fixed list, then the weapons grouped by mount and
/// family, then what they fire.
pub static EXHIBITS: LazyLock<Vec<Exhibit>> = LazyLock::new(|| {
    let mut list = MODELS.to_vec();
    list.extend(weapon_exhibits());
    list.extend(ordnance_exhibits());
    list
});

/// How a weapon sits on its mount; with the family it makes the category.
fn weapon_kind(weapon: &WeaponDefinition) -> &'static str {
    if weapon.family.is_launcher() {
        "Werfer"
    } else if weapon.rotating {
        "Turmwaffe"
    } else {
        "Festwaffe"
    }
}

fn weapon_exhibits() -> Vec<Exhibit> {
    let mut weapons = WEAPON_DEFINITIONS.to_vec();
    weapons.sort_by_key(|weapon| {
        (
            weapon_kind(weapon),
            weapon.family as u8,
            weapon.variant as u8,
            weapon.size as u8,
        )
    });
    let mut list: Vec<Exhibit> = Vec::with_capacity(weapons.len());
    for weapon in weapons {
        let Some(path) = weapon_glb(weapon.id) else {
            continue;
        };
        if list.iter().any(|exhibit| exhibit.path == path) {
            continue;
        }
        let (letter, extent) = match weapon.size {
            ModuleSize::Small => ("S", 3.6),
            ModuleSize::Medium => ("M", 5.2),
            ModuleSize::Large => ("L", 7.0),
        };
        // Turrets and launchers stand on their base, fixed guns are centred.
        let height = if weapon.rotating { extent * 0.25 } else { 0.0 };
        let name = format!(
            "{} {} {letter}",
            weapon.family.name(),
            weapon.variant.name()
        );
        list.push(Exhibit::new(
            weapon_asset_id(weapon).leak(),
            name.leak(),
            format!("{} {}", weapon_kind(weapon), weapon.family.name()).leak(),
            path,
            [0.0, height, 0.0],
            extent,
        ));
    }
    list
}

fn ordnance_exhibits() -> impl Iterator<Item = Exhibit> {
    ORDNANCE_MODELS.iter().map(|&id| {
        let name = AMMO_DEFINITIONS
            .iter()
            .find(|ammo| ammo.id == id)
            .map_or("Taeuschkoerper", |ammo| ammo.name);
        let extent = if id == "mine_lure" { 8.0 } else { 3.0 };
        Exhibit::new(
            format!("projectile.{id}").leak(),
            name,
            "Geschoss",
            projectile_model(id).unwrap_or_default().leak(),
            [0.0; 3],
            extent,
        )
    })
}

#[rustfmt::skip]
const MODELS: &[Exhibit] = &[
    Exhibit::ship("ship.concept.31.kleinschuerfer", "Maulwurf", "fleet_v3/ship.concept.31.kleinschuerfer.lod0.glb"),
    Exhibit::ship("ship.concept.32.zubringer", "Schwalbe", "fleet_v3/ship.concept.32.zubringer.lod0.glb"),
    Exhibit::ship("ship.concept.33.faehre", "Kranich", "fleet_v3/ship.concept.33.faehre.lod0.glb"),
    Exhibit::ship("ship.concept.34.liner", "Albatros", "fleet_v3/ship.concept.34.liner.lod0.glb"),
    Exhibit::ship("ship.concept.35.rettung", "Storch", "fleet_v3/ship.concept.35.rettung.lod0.glb"),
    Exhibit::ship("ship.concept.36.schlepper", "Biber", "fleet_v3/ship.concept.36.schlepper.lod0.glb"),
    Exhibit::ship("ship.concept.37.patrouille", "Habicht", "fleet_v3/ship.concept.37.patrouille.lod0.glb"),
    Exhibit::ship("ship.concept.38.kleingassammler", "Libelle", "fleet_v3/ship.concept.38.kleingassammler.lod0.glb"),
    Exhibit::ship("ship.concept.39.polier", "Polier", "fleet_v3/ship.concept.39.polier.lod0.glb"),
    Exhibit::new("station.trade", "Handelsstation", "Station", "stations/station.trade.lod0.glb", [14.3, 10.7, -8.8], 706.5),
    Exhibit::new("station.refinery", "Raffinerie", "Station", "stations/station.refinery.lod0.glb", [3.9, 26.7, 41.3], 656.2),
    Exhibit::new("station.exchange", "Rohstoffboerse", "Station", "stations/station.exchange.lod0.glb", [0.0, 3.1, 25.3], 676.9),
    Exhibit::new("station.industry", "Industriewerk", "Station", "stations/station.industry.lod0.glb", [0.0, -15.7, 29.3], 655.7),
    Exhibit::new("station.depot", "Depot", "Station", "stations/station.depot.lod0.glb", [0.0, 0.0, 87.2], 620.7),
    Exhibit::new("station.habitat", "Habitat", "Station", "stations/station.habitat.lod0.glb", [-23.4, 44.1, 2.2], 670.8),
    Exhibit::new("station.guard", "Wachstation", "Station", "stations/station.guard.lod0.glb", [0.0, 1.2, -9.2], 659.9),
    Exhibit::new("station.headquarters", "Fraktionshauptquartier", "Station", "stations/station.headquarters.lod0.glb", [0.0, 53.4, -16.8], 677.6),
    Exhibit::new("station.sector_hq", "Sektorhauptquartier", "Station", "stations/station.sector_hq.lod0.glb", [0.0, 0.0, 19.8], 631.7),
    Exhibit::new("station.research", "Forschungsstation", "Station", "stations/station.research.lod0.glb", [88.8, -14.3, -6.8], 474.1),
    Exhibit::new("station.farm", "Farmstation", "Station", "stations/station.farm.lod0.glb", [0.0, 6.1, 14.8], 625.5),
    Exhibit::new("station.outfitter", "Ausstatter", "Station", "stations/station.outfitter.lod0.glb", [0.0, 5.6, -15.9], 652.9),
    Exhibit::new("station.salvage", "Bergungsstation", "Station", "stations/station.salvage.lod0.glb", [124.7, 15.0, -4.0], 412.4),
    Exhibit::new("station.chemistry", "Chemiewerk", "Station", "stations/station.chemistry.lod0.glb", [7.4, -5.4, -5.3], 700.7),
    Exhibit::new("station.electronics", "Elektronikwerk", "Station", "stations/station.electronics.lod0.glb", [0.0, -20.2, -1.8], 633.9),
    Exhibit::new("station.arsenal", "Arsenal", "Station", "stations/station.arsenal.lod0.glb", [0.0, -4.8, 31.3], 638.4),
    Exhibit::new("station.manufactory", "Manufaktur", "Station", "stations/station.manufactory.lod0.glb", [29.9, 6.9, -11.3], 698.1),
    Exhibit::new("station.shipyard", "Werft", "Station", "stations/station.shipyard.lod0.glb", [0.0, -27.2, 127.2], 631.7),
    Exhibit::new("station.platform_light", "Wachboje", "Station", "stations/station.platform_light.lod0.glb", [0.0, -1.0, 11.1], 45.8),
    Exhibit::new("station.platform_medium", "Bastion", "Station", "stations/station.platform_medium.lod0.glb", [0.0, -4.5, -1.8], 94.9),
    Exhibit::new("station.platform_heavy", "Zitadelle", "Station", "stations/station.platform_heavy.lod0.glb", [0.0, 1.8, -17.5], 215.1),
    Exhibit::new("station.satellite_relay", "Relaissatellit", "Station", "stations/station.satellite_relay.lod0.glb", [0.0, 3.4, -2.9], 24.0),
    Exhibit::new("station.satellite_survey", "Vermessungssatellit", "Station", "stations/station.satellite_survey.lod0.glb", [0.0, 0.2, -0.7], 18.1),
    Exhibit::new("station.satellite_beacon", "Gate-Bake", "Station", "stations/station.satellite_beacon.lod0.glb", [0.0, 0.0, 0.0], 16.0),
    Exhibit::new("utility.escape_capsule.scout", "Rettungskapsel Scout", "Kapsel", "scout_capsule/utility.escape_capsule.scout.lod0.glb", [0.0, -0.2, 0.0], 8.2),
    Exhibit::new("utility.escape_capsule.medium", "Rettungskapsel M", "Kapsel", "escape_capsules/utility.escape_capsule.medium.lod0.glb", [0.0, -0.1, 0.0], 7.2),
    Exhibit::new("utility.escape_capsule.large", "Rettungskapsel L", "Kapsel", "escape_capsules/utility.escape_capsule.large.lod0.glb", [0.0, -0.1, 0.0], 9.8),
    Exhibit::new("utility.escape_capsule.kompass", "Cockpit Kompass", "Kapsel", "escape_capsules/utility.escape_capsule.kompass.lod0.glb", [0.0, 0.0, 0.0], 10.5),
    Exhibit::new("utility.escape_capsule.sperber", "Cockpit Sperber", "Kapsel", "escape_capsules/utility.escape_capsule.sperber.lod0.glb", [0.0, 0.2, -0.2], 10.5),
    Exhibit::new("utility.escape_capsule.depesche", "Cockpit Depesche", "Kapsel", "escape_capsules/utility.escape_capsule.depesche.lod0.glb", [0.0, 0.0, -0.4], 6.5),
    Exhibit::new("utility.escape_capsule.hornisse", "Cockpit Hornisse", "Kapsel", "escape_capsules/utility.escape_capsule.hornisse.lod0.glb", [0.0, 0.1, -1.1], 20.9),
    Exhibit::new("utility.escape_capsule.maulwurf", "Cockpit Maulwurf", "Kapsel", "escape_capsules/utility.escape_capsule.maulwurf.lod0.glb", [0.0, 0.0, -0.1], 8.5),
    Exhibit::new("utility.escape_capsule.libelle", "Cockpit Libelle", "Kapsel", "escape_capsules/utility.escape_capsule.libelle.lod0.glb", [0.0, 0.0, -0.1], 8.5),
    Exhibit::new("utility.escape_capsule.schwalbe", "Cockpit Schwalbe", "Kapsel", "escape_capsules/utility.escape_capsule.schwalbe.lod0.glb", [0.0, -0.1, -0.6], 15.6),
    Exhibit::new("utility.escape_capsule.storch", "Cockpit Storch", "Kapsel", "escape_capsules/utility.escape_capsule.storch.lod0.glb", [0.1, -0.1, 0.1], 11.4),
    Exhibit::new("utility.escape_capsule.habicht", "Cockpit Habicht", "Kapsel", "escape_capsules/utility.escape_capsule.habicht.lod0.glb", [0.0, 0.1, -1.4], 13.8),
    Exhibit::new("cargo.container.m2.light", "Container hell", "Container", "m2_ships/cargo.container.m2.light.lod0.glb", [0.0, 1.2, 0.0], 24.0),
    Exhibit::new("cargo.container.m2.rust", "Container Rost", "Container", "m2_ships/cargo.container.m2.rust.lod0.glb", [0.0, 1.2, 0.0], 24.0),
    Exhibit::new("cargo.container.v3.small", "Container klein", "Container", "m2_ships/cargo.container.v3.small.lod0.glb", [0.0, 0.0, 0.0], 8.0),
    Exhibit::new("part.v3.blast_door", "Panzertor", "Bauteil", "construction_ships/part.v3.blast_door.lod0.glb", [0.0, 0.0, 0.0], 70.4),
    Exhibit::new("drone.v3.guard", "Waechterdrohne", "Drohne", "drones/drone.v3.guard.lod0.glb", [0.0, 0.1, 0.0], 5.0),
    Exhibit::new("drone.v3.grab", "Greiferdrohne", "Drohne", "drones/drone.v3.grab.lod0.glb", [0.0, 0.0, 0.1], 4.8),
    Exhibit::new("drone.v3.mine", "Bergbaudrohne", "Drohne", "drones/drone.v3.mine.lod0.glb", [0.0, 0.0, 0.0], 5.0),
    Exhibit::new("drone.v3.mend", "Reparaturdrohne", "Drohne", "drones/drone.v3.mend.lod0.glb", [0.0, 0.0, -0.1], 4.9),
    Exhibit::new("drone.v3.mend_heavy", "Grosse Baudrohne", "Drohne", "drones/drone.v3.mend_heavy.lod0.glb", [0.0, 0.0, 0.0], 11.9),
    Exhibit::new("part.v3.gear_strut", "Landebein-Strebe", "Bauteil", "parts/part.v3.gear_strut.lod0.glb", [0.0, -0.5, 0.0], 1.0),
    Exhibit::new("part.v3.gear_foot", "Fussteller", "Bauteil", "parts/part.v3.gear_foot.lod0.glb", [0.0, -0.15, 0.0], 1.8),
    Exhibit::new("part.v3.drone_hatch", "Drohnenklappe", "Bauteil", "parts/part.v3.drone_hatch.lod0.glb", [0.0, 0.0, 0.0], 3.0),
    Exhibit::new("part.v3.bay_leaf_flank", "Flankentor", "Bauteil", "parts/part.v3.bay_leaf_flank.lod0.glb", [0.0, 0.0, 0.0], 70.4),
    // Large station turrets whose weapon is a fixed one on ships.
    Exhibit::new("weapon.heavy_laser_turret.base.l", "Stationsturm Schwerer Laser L", "Stationsturm", "weapons/weapon.heavy_laser_turret.base.l.lod0.glb", [0.0, 1.75, 0.0], 7.0),
    Exhibit::new("weapon.railgun_turret.base.l", "Stationsturm Railkanone L", "Stationsturm", "weapons/weapon.railgun_turret.base.l.lod0.glb", [0.0, 1.75, 0.0], 7.0),
    // The turrets of the first pipeline; no mount uses them any more.
    Exhibit::new("turret_pulse", "Turm (alt) S", "Alt", "reference/turret_pulse.lod0.glb", [0.0, 0.6, 0.0], 4.0),
    Exhibit::new("weapon.turret_pulse_1.m", "Turm (alt) M", "Alt", "reference/weapon.turret_pulse_1.m.lod0.glb", [0.0, 0.8, 0.0], 5.0),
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
    if layout(exhibit.id).is_some() {
        world.entity_mut(root).insert(ViewerShip(exhibit.id));
        if world.get_resource::<AssetServer>().is_some()
            && let Some(spec) = crate::fleet_assets::fleet_ship_asset(exhibit.id)
        {
            crate::fleet_assets::attach_viewer_ship(world, root, spec);
        }
        return root;
    }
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
        for exhibit in EXHIBITS.iter() {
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
