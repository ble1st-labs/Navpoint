//! Feste Daten einer Station (docs/station-design.md §11, §12): Liegeplätze,
//! Schlund, Flügelkais, Frachtterminal, Turmfassungen, Traktoremitter und
//! Trefferboxen.  `station_data.rs` füllt sie aus `scripts/blender/v3/stations/`;
//! [`DockKind::spec`](crate::DockKind::spec) liefert sie je Art.  Alle
//! Koordinaten sind stationslokal (+Y oben, −Z vorn).

use bevy_math::Vec3;

use crate::definitions::{LocalAabb, ModuleSize};
use crate::docking::Berth;

#[derive(Debug, PartialEq)]
pub struct StationSpec {
    /// Feste Liegeplätze, die mit Tor zuerst.  Die Plätze an den Kais hängen
    /// von den Schiffsmaßen ab und stehen nicht darin.
    pub berths: &'static [Berth],
    pub gates: &'static [DockGate],
    /// Plätze hinter den Toren (Anzeige).
    pub bays: u8,
    pub quays: &'static [Quay],
    pub terminal: Option<Terminal>,
    pub turrets: &'static [TurretMount],
    pub emitters: &'static [StationEmitter],
    /// Kollisions- und Trefferboxen, bei umgebauten Stationen samt Schlund,
    /// Kais, Gabel und Zellenwand.
    pub hull: &'static [LocalAabb],
}

/// Schlund: eine Öffnung in der Frontfläche mit zwei Bahnen und einem Torpaar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockGate {
    /// Mitte der Öffnung; `z` ist die Frontfläche.
    pub centre: Vec3,
    /// Lichte Weite, lichte Höhe und Tiefe des Tunnels.
    pub size: Vec3,
    /// Die Bahnen liegen bei `centre.x ± lane`.
    pub lane: f32,
    /// Index in [`DockSite::doors`](crate::DockSite::doors).
    pub door: usize,
}

/// Flügelkai.  Der Liegeplatz liegt hinter der geraden Hinterkante:
/// `rest = (x0 + side * (6 + Heck), y, z + 4 + halbe Breite)`,
/// `approach = rest + (0, 0, 64)`, `yaw = -side * PI / 2`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quay {
    /// Flügelwurzel an der Rumpfflanke.
    pub x0: f32,
    /// Flügelspitze.
    pub x1: f32,
    pub y: f32,
    /// Hinterkante.
    pub z: f32,
    pub name: &'static str,
}

impl Quay {
    /// `1` für einen Kai nach +X, sonst `-1`.
    pub fn side(&self) -> f32 {
        (self.x1 - self.x0).signum()
    }
}

/// Frachtgabel am Heck.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Terminal {
    /// Mitte der offenen Fläche der Zellenwand.
    pub at: Vec3,
    /// Fangfeld: Breite und Höhe um `at`, Länge ab `at` nach +Z.
    pub field: Vec3,
    pub cells: &'static [TerminalCell],
    /// So viele Container hält die Station gleichzeitig.
    pub emitters: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerminalCell {
    /// Geometrische Mitte eines eingelagerten Großcontainers.  Der Ursprung
    /// seines Modells liegt `1,15` darunter.
    pub centre: Vec3,
    /// Punkt vor der Zelle, von dem aus gerade eingeschoben wird.
    pub mouth: Vec3,
    pub style: CellStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellStyle {
    Comb,
    Tipper,
    Tap,
    Cold,
    Armored,
    Holder,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurretMount {
    pub size: ModuleSize,
    /// Fassung; die Waffe sitzt in Richtung [`TurretMount::up`] darüber.
    pub position: Vec3,
}

impl TurretMount {
    /// Fassungen ab `y = 0` zeigen nach oben, darunter nach unten.
    pub fn up(&self) -> Vec3 {
        if self.position.y >= 0.0 {
            Vec3::Y
        } else {
            Vec3::NEG_Y
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationEmitter {
    pub position: Vec3,
    /// Einheitsvektor, in den der Emitter zeigt.
    pub facing: Vec3,
}
