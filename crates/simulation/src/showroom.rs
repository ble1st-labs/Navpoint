//! Deterministische Aufstellung aller 33 Schiffs-Assets im vierten Sektor
//! ([`crate::SHOWROOM_SECTOR`]), von links (`-X`) nach rechts (`+X`) nach
//! realer LOD0-Schiffslänge sortiert, mit freiem Bug (`-Z`), freiem Heck (`+Z`)
//! und großzügigem Durchflugabstand für den Scout zwischen allen Modellen.

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::{Activity, Heading, Position, SHOWROOM_SECTOR, SectorBounds, Velocity};

pub use crate::showroom_data::{SHOWROOM_SHIPS, ShowroomShipSpec};

/// Freier Abstand (Kante zu Kante in X) zwischen zwei benachbarten Schiffen im
/// Flotten-Showroom.  Der Scout ist 25,6 u breit; 80 u bieten >3x Spannweite
/// zum bequemen Durchfliegen zwischen jedem Schiffspaar.
pub const SHOWROOM_GAP_X: f32 = 80.0;

/// Ausdehnung (Halbachsen) des großen Showroom-Sektors, sodass die gesamte
/// 33-Schiffe-Linie samt Bug-/Heck-Freiraum und Rücksprungtor bequem Platz hat.
pub const SHOWROOM_BOUNDS_HALF_EXTENTS: Vec3 = Vec3::new(2600.0, 450.0, 1000.0);

/// Position of the return jumpgate in [`SHOWROOM_SECTOR`], well aft (`+Z`) of
/// the `Z = 0` fleet lineup so every ship's bow (`-Z`) and stern (`+Z`) stay
/// completely unobstructed and arriving players face straight into the line.
pub const SHOWROOM_RETURN_GATE_POSITION: Vec3 = Vec3::new(0.0, 0.0, 680.0);

/// Marker component for a static display ship in [`SHOWROOM_SECTOR`].
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ShowroomShip {
    pub asset_id: &'static str,
    pub index: usize,
    pub length: f32,
    pub width: f32,
    pub height: f32,
}

/// Deterministic placement record for one ship in the showroom lineup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShowroomPlacement {
    pub index: usize,
    pub spec: ShowroomShipSpec,
    pub position: Vec3,
    pub heading: Heading,
}

/// Sector half-extents for sector `id`: the three gameplay sectors keep the
/// default `SectorBounds`, while [`SHOWROOM_SECTOR`] expands to hold all 33
/// ships with wide bow/stern and lateral fly-through clearance.
pub fn sector_bounds_half_extents(sector_id: u32) -> Vec3 {
    if sector_id == SHOWROOM_SECTOR {
        SHOWROOM_BOUNDS_HALF_EXTENTS
    } else {
        SectorBounds::default().half_extents
    }
}

/// Compute the deterministic left-to-right (`-X` to `+X`) lineup of all 33
/// ships sorted by LOD0 length ascending, centered around `X = 0`, at `Y = 0`,
/// `Z = 0`, all pointing nose `-Z` / stern `+Z`.
pub fn showroom_placements() -> Vec<ShowroomPlacement> {
    if SHOWROOM_SHIPS.is_empty() {
        return Vec::new();
    }
    let total_width: f32 = SHOWROOM_SHIPS.iter().map(|ship| ship.width).sum::<f32>()
        + SHOWROOM_GAP_X * (SHOWROOM_SHIPS.len().saturating_sub(1) as f32);

    let mut cursor_x = -0.5 * total_width;
    let mut placements = Vec::with_capacity(SHOWROOM_SHIPS.len());
    for (index, &spec) in SHOWROOM_SHIPS.iter().enumerate() {
        // Place the ship so its actual left hull edge (`center_x + spec.min_x`)
        // sits exactly at `cursor_x`.
        let center_x = cursor_x - spec.min_x;
        placements.push(ShowroomPlacement {
            index,
            spec,
            position: Vec3::new(center_x, 0.0, 0.0),
            heading: Heading::new(0.0, 0.0),
        });
        cursor_x = center_x + spec.max_x + SHOWROOM_GAP_X;
    }
    placements
}

/// Spawn all 33 static [`ShowroomShip`] display entities for [`SHOWROOM_SECTOR`].
pub fn spawn_showroom_ships(world: &mut World) -> Vec<Entity> {
    showroom_placements()
        .into_iter()
        .map(|placement| {
            world
                .spawn((
                    Position(placement.position),
                    Velocity(Vec3::ZERO),
                    placement.heading,
                    ShowroomShip {
                        asset_id: placement.spec.asset_id,
                        index: placement.index,
                        length: placement.spec.length,
                        width: placement.spec.width,
                        height: placement.spec.height,
                    },
                    Activity::Active,
                ))
                .id()
        })
        .collect()
}
