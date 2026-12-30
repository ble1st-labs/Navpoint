//! Darstellungsdaten der v3-Schiffe: Drohnenklappen, Fahrwerk, Buchten,
//! Traktor-Emitter und Düsen.  Die Werte erzeugt
//! `scripts/blender/v3/export_ship_layouts.py` aus den Modellskripten.

use bevy::prelude::*;
use navpoint_simulation::Projector;

use crate::fleet_assets::FleetShipLodState;
use crate::model_catalog::CatalogModelRoot;
pub(crate) use crate::ship_layout_data::{SHIP_LAYOUTS, V3_SHIP_ASSETS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DroneKind {
    Guard,
    Grab,
    Mine,
    Mend,
    /// The large build drone with the carrier jaws.
    Carry,
}

impl DroneKind {
    pub(crate) const fn model(self) -> &'static str {
        match self {
            Self::Guard => "drones/drone.v3.guard.lod0.glb",
            Self::Grab => "drones/drone.v3.grab.lod0.glb",
            Self::Mine => "drones/drone.v3.mine.lod0.glb",
            Self::Mend => "drones/drone.v3.mend.lod0.glb",
            Self::Carry => "drones/drone.v3.mend_heavy.lod0.glb",
        }
    }

    /// Half width, height and length of the drone model.
    pub(crate) const fn half(self) -> Vec3 {
        match self {
            Self::Carry => Vec3::new(5.0, 2.4, 6.0),
            _ => Vec3::new(2.0, 1.0, 2.5),
        }
    }

    /// Width and height of its hatch (`ships/common.py`).
    pub(crate) const fn hatch(self) -> Vec2 {
        match self {
            Self::Carry => Vec2::new(12.0, 6.0),
            _ => Vec2::new(5.0, 3.0),
        }
    }

    /// Depth of its shaft behind a side hatch / a deck hatch.
    pub(crate) const fn shaft(self, deck: bool) -> f32 {
        match self {
            Self::Carry => 14.0,
            _ if deck => 4.5,
            _ => 6.5,
        }
    }
}

/// One drone hatch in ship-local coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DroneHatch {
    pub(crate) kind: DroneKind,
    /// Centre of the opening on the hull face.
    pub(crate) at: Vec3,
    /// Axis unit vector out of the face.
    pub(crate) out: Vec3,
    /// Axis in the face along which the two leaves part.
    pub(crate) split: Vec3,
    /// No room beside the opening: the leaves squeeze into the frame.
    pub(crate) squeeze: bool,
}

/// One place for an external container.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ContainerBerth {
    /// Large (11.6 x 12.3 x 24) instead of small (4 x 3.6 x 8).
    pub(crate) large: bool,
    /// Centre of the docked container.
    pub(crate) centre: Vec3,
    /// Axis unit vector it leaves along.
    pub(crate) out: Vec3,
    /// How the projectors hold the container at evenly spaced points of its
    /// way out, docked first; `None` where the hull hides it.  Empty for the
    /// ships whose containers the simulation moves.
    pub(crate) grips: &'static [Option<BerthGrip>],
}

/// Four point grip on the face of a container that looks along `normal`; the
/// emitters are indices into [`ShipLayout::projectors`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BerthGrip {
    pub(crate) normal: Vec3,
    pub(crate) emitters: [usize; 4],
}

/// One place for an escape capsule.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CapsuleBerth {
    pub(crate) large: bool,
    pub(crate) centre: Vec3,
    pub(crate) out: Vec3,
}

/// One fixed decoy launcher; `decoys.rs` ejects from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DecoyLauncher {
    /// Middle of the face with the tube mouths.
    pub(crate) mouth: Vec3,
    /// Axis unit vector the decoys leave along.
    pub(crate) out: Vec3,
}

/// A cockpit that leaves the ship as its escape capsule: a model of its own
/// which completes the hull.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Cockpit {
    /// LOD0 path of the model.
    pub(crate) model: &'static str,
    /// Where its origin sits on the ship.
    pub(crate) anchor: Vec3,
    /// Separation and brake jets relative to that origin.
    pub(crate) nozzles: [Vec3; 2],
    pub(crate) brakes: [Vec3; 2],
    /// Size of the exhaust puffs.
    pub(crate) size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Bay {
    /// Opens upwards; `centre.y` is the deck top.
    Deck { centre: Vec3 },
    /// Opens sideways towards `side` (+1 starboard); `centre` is on the face at
    /// floor height.
    Flank { side: f32, centre: Vec3 },
}

/// Four flank thruster blocks, see `Ship.rcs` in the builder.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rcs {
    pub(crate) front: Vec3,
    pub(crate) rear: Vec3,
    pub(crate) size: f32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ShipLayout {
    pub(crate) asset_id: &'static str,
    /// Bounds of the LOD0 model.
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
    pub(crate) drones: &'static [DroneHatch],
    /// Top of each landing leg on the belly.
    pub(crate) gear: &'static [Vec3],
    /// Sole height of the extended legs.
    pub(crate) ground: f32,
    pub(crate) bays: &'static [Bay],
    pub(crate) containers: &'static [ContainerBerth],
    /// Tractor projectors; the model carries their sockets.
    pub(crate) projectors: &'static [Projector],
    /// Empty where the cockpit is the capsule (and on the Lotse, whose cockpit
    /// `escape_capsules.rs` knows itself).
    pub(crate) capsules: &'static [CapsuleBerth],
    pub(crate) cockpit: Option<Cockpit>,
    pub(crate) decoys: &'static [DecoyLauncher],
    /// `None` for the four ships whose thrusters `rcs.rs` lists itself.
    pub(crate) rcs: Option<Rcs>,
    pub(crate) mains: &'static [Vec3],
    /// Outer face of every airlock, on the flanks.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) airlocks: &'static [Vec3],
}

pub(crate) fn layout(asset_id: &str) -> Option<&'static ShipLayout> {
    SHIP_LAYOUTS
        .iter()
        .find(|layout| layout.asset_id == asset_id)
}

/// A ship shown in the model viewer without a catalog entry.
#[derive(Component)]
pub(crate) struct ViewerShip(pub(crate) &'static str);

/// Which ship a presented entity shows.
pub(crate) fn shown_asset_id(
    catalog: Option<&CatalogModelRoot>,
    viewer: Option<&ViewerShip>,
    fleet: Option<&FleetShipLodState>,
) -> Option<&'static str> {
    catalog
        .map(|model| model.entry.id)
        .or_else(|| viewer.map(|ship| ship.0))
        .or_else(|| fleet.map(|state| state.asset_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_holds_all_26_ships_with_released_models() {
        assert_eq!(SHIP_LAYOUTS.len(), 26);
        assert_eq!(V3_SHIP_ASSETS.len(), 22);
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for spec in V3_SHIP_ASSETS {
            for path in [spec.lod0_glb, spec.lod1_glb, spec.lod2_glb] {
                assert!(runtime.join(path).is_file(), "missing {path}");
            }
            for mount in spec.hardpoints {
                assert!(runtime.join(mount.weapon_glb).is_file());
            }
            let ship = layout(spec.asset_id).unwrap();
            assert!(ship.rcs.is_some(), "{} without thrusters", ship.asset_id);
        }
    }

    #[test]
    fn gear_bays_and_hatches_are_consistent() {
        for ship in SHIP_LAYOUTS {
            for &top in ship.gear {
                assert!(top.y - ship.ground >= 0.59, "{} {top}", ship.asset_id);
            }
            // Everything that fits a bay lands on its gear.
            let size = ship.max - ship.min;
            if size.x <= 26.0 && size.z <= 33.0 {
                assert!(ship.gear.len() >= 3, "{} needs gear", ship.asset_id);
            }
            assert!(ship.bays.is_empty() || size.z > 100.0);
            for hatch in ship.drones {
                assert_eq!(hatch.out.length_squared(), 1.0);
                assert_eq!(hatch.split.length_squared(), 1.0);
                assert_eq!(hatch.split.dot(hatch.out), 0.0);
            }
            assert!(!ship.containers.is_empty(), "{} {}", ship.asset_id, "cargo");
            assert!(
                !ship.capsules.is_empty()
                    || ship.cockpit.is_some()
                    || ship.asset_id == "ship.m2.scout",
                "{} without capsule",
                ship.asset_id
            );
            if let Some(cockpit) = ship.cockpit {
                let runtime =
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
                assert!(runtime.join(cockpit.model).is_file(), "{}", cockpit.model);
                assert!(cockpit.anchor.cmpge(ship.min).all(), "{}", ship.asset_id);
                assert!(cockpit.anchor.cmple(ship.max).all(), "{}", ship.asset_id);
            }
            for out in ship
                .containers
                .iter()
                .map(|berth| berth.out)
                .chain(ship.capsules.iter().map(|berth| berth.out))
            {
                assert_eq!(out.length_squared(), 1.0);
            }
        }
    }
}
