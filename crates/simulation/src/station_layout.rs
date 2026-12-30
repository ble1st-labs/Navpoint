//! Feste Daten einer Station (docs/station-design.md §11, §12): Liegeplätze,
//! Schlund, Flügelkais, Frachtterminal, Turmfassungen, Traktoremitter und
//! Trefferboxen.  `station_data.rs` füllt sie aus `scripts/blender/v3/stations/`;
//! [`DockKind::spec`](crate::DockKind::spec) liefert sie je Art.  Alle
//! Koordinaten sind stationslokal (+Y oben, −Z vorn).

use bevy_math::Vec3;

use crate::definitions::{LocalAabb, ModuleSize, ShipClassId};
use crate::docking::Berth;
use crate::fleet::model_of;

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
    /// Baustellen (docs/station-design.md §11.6); der Index ist der Bauplatz in
    /// [`BuildSite::slot`](crate::BuildSite::slot) und steht im Spielstand.
    /// Leer, wo nichts gebaut wird.
    pub docks: &'static [BuildDock],
    /// Liegeplätze fertiger Schiffe, ebenfalls gespeichert über den Index.
    pub delivery: &'static [DeliveryBerth],
}

/// Eine Klappe, aus der Baudrohnen kommen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildHatch {
    /// Mitte der Öffnung auf der Fläche.
    pub at: Vec3,
    /// Achsen-Einheitsvektor aus der Fläche.
    pub out: Vec3,
    /// Große Klappe für die große Baudrohne (`drone.v3.mend_heavy`).
    pub heavy: bool,
}

/// Eine Baustelle: ein Baudock der Werft, die Bucht und Baudrohnen des Amboss
/// oder der Schlitz des Polier.
#[derive(Debug, PartialEq)]
pub struct BuildDock {
    pub name: &'static str,
    /// Das große Baudock der Werft: nur für Schiffe ab Klasse L.
    pub large: bool,
    /// Mitte eines Schiffs im Bau (Mitte seines Modellquaders).
    pub centre: Vec3,
    /// Freier Arbeitsraum.
    pub clear: LocalAabb,
    /// Richtung, in die ein fertiges Schiff hinausgeht.
    pub out: Vec3,
    /// Mitte eines Schiffs, das frei vom Dock ist.
    pub exit: Vec3,
    pub hatches: &'static [BuildHatch],
    pub projectors: &'static [StationEmitter],
}

/// Ein Platz, an dem die Station ein fertiges Schiff hält, bis es abgeholt wird.
#[derive(Debug, PartialEq)]
pub struct DeliveryBerth {
    pub name: &'static str,
    /// Nimmt jedes Schiff bis zum Horst, sonst nur bis Klasse M.
    pub large: bool,
    /// Mitte des Modellquaders des Schiffs.
    pub centre: Vec3,
    /// Freier Raum um `centre`.
    pub size: Vec3,
    /// Richtung vom Kopfbau weg; der Bug zeigt entgegengesetzt.
    pub heading: Vec3,
    pub projectors: &'static [StationEmitter],
}

/// Schlund: eine Öffnung in der Frontfläche mit zwei Bahnen, durch einen
/// Pfosten geteilt.  Jede Bahn ist eine Bucht mit eigenem Tor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockGate {
    /// Mitte der Öffnung; `z` ist die Frontfläche.
    pub centre: Vec3,
    /// Lichte Weite, lichte Höhe und Tiefe des Tunnels.
    pub size: Vec3,
    /// Die Bahnen liegen bei `centre.x ± lane`.
    pub lane: f32,
    /// Index des Tors der ersten Bahn (`+x`) in
    /// [`DockSite::doors`](crate::DockSite::doors); die zweite Bahn hat den
    /// nächsten.
    pub door: usize,
}

/// Flügelkai.  Der Liegeplatz liegt hinter der geraden Hinterkante und hängt
/// von den Schiffsmaßen ab, siehe [`Quay::berth`].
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

    /// Der Liegeplatz eines Schiffs der Klasse `class`, parallel zur
    /// Hinterkante mit dem Heck zum Rumpf; keiner für den Scout.
    pub fn berth(&self, class: ShipClassId) -> Option<Berth> {
        let ship = QuayShip::of(class)?;
        let side = self.side();
        let rest = Vec3::new(
            self.x0 + side * (QUAY_ROOT_GAP + ship.stern),
            self.y,
            self.z + QUAY_EDGE_GAP + ship.half_width,
        );
        Some(Berth {
            approach: rest + Vec3::Z * QUAY_APPROACH,
            rest,
            yaw: -side * core::f32::consts::FRAC_PI_2,
            door: None,
            class,
            clamps: true,
            name: self.name,
        })
    }
}

/// Abstand zwischen Flügelwurzel und Heck eines Schiffs am Kai.
pub const QUAY_ROOT_GAP: f32 = 6.0;
/// Abstand zwischen Hinterkante und Bordwand an der breitesten Stelle.
pub const QUAY_EDGE_GAP: f32 = 4.0;
/// Vom Liegeplatz zum Anflugpunkt, nach +Z.
pub const QUAY_APPROACH: f32 = 64.0;

/// Maße eines Schiffs am Flügelkai, wie `SHIP_SIZES` in
/// `scripts/blender/v3/stations/common.py`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuayShip {
    /// Von der Schiffsmitte zum Heck und zum Bug.
    pub stern: f32,
    pub bow: f32,
    /// Halbe Breite an der breitesten Stelle.
    pub half_width: f32,
    /// Halbe Breite dort, wo Klammern und Schleuse anliegen.
    pub flank: f32,
}

impl QuayShip {
    /// Schiffe der Klasse S sind zu klein für die Kais und nutzen Buchten.
    pub const fn of(class: ShipClassId) -> Option<Self> {
        let (stern, bow, half_width, flank) = match class {
            ShipClassId::Scout => return None,
            ShipClassId::Miner => (58.0, 52.0, 17.0, 16.0),
            ShipClassId::Hauler => (87.0, 86.0, 30.0, 15.0),
            ShipClassId::Standard => (16.0, 14.0, 14.0, 5.0),
            // Ships of size S use the bays, larger ones the quays.
            _ => match model_of(class) {
                Some(model) if !model.fits_a_bay() => (
                    model.reach_max.z,
                    -model.reach_min.z,
                    model.half_beam(),
                    match model.airlocks.first() {
                        Some(airlock) if airlock.x < 0.0 => -airlock.x,
                        Some(airlock) => airlock.x,
                        None => model.half_beam(),
                    },
                ),
                _ => return None,
            },
        };
        Some(Self {
            stern,
            bow,
            half_width,
            flank,
        })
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
