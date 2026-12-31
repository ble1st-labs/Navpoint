//! Andocken an Amboss und Stationen (design.md §4.14, §4.15, docs/station-design.md).  Der Pilot
//! fragt mit `E` an und fliegt zum Anflugpunkt des zugewiesenen Liegeplatzes;
//! ab dort übernimmt die Leitführung: ausrichten, gerade hineinfahren und
//! wieder heraus.

use bevy_ecs::prelude::*;
use bevy_math::{EulerRot, Quat, Vec3};

use crate::construction::{BuildProduct, Construction};
use crate::definitions::{LocalAabb, ShipClassId};
use crate::fleet::model_of;
use crate::freight::{FreightLink, containers_of};
use crate::installation::{segment_hits_hull, spawn_installation};
use crate::salvage::SalvagePod;
use crate::state::ShipState;
use crate::station_data as data;
use crate::station_layout::{BuildDock, BuildHatch, StationSpec};
use crate::yard::{closed_berths, held_hulls, hulls_block};
use crate::{
    DockedTo, EscapePodEjected, Heading, Position, SimulationEvent, SimulationEvents, Station,
    TestSector, ThrusterState, Velocity,
};

/// `E` asks for a berth this close to its approach point.
pub const GUIDE_REQUEST_RANGE: f32 = 300.0;
/// The guidance takes over this close to the approach point.
pub const GUIDE_CAPTURE_RANGE: f32 = 120.0;
/// A berth must be this much closer before the assignment moves to it.
const RETARGET_MARGIN: f32 = 10.0;
/// The two places along the one deck bay of the Amboss, as modelled in
/// `build_ships.py::werft` (bay 36 x 16 x 70 around `z -5`, deck top `y 9`).
pub const BAY_Z: [f32; 2] = [-22.5, 12.5];
/// Further than this from its rest position a ship may still break off.
const CLEAR_DISTANCE: f32 = 12.0;
const GUIDE_SPEED: f32 = 12.0;
const GUIDE_ACCELERATION: f32 = 6.0;
const ALIGN_RATE: f32 = 0.9;
const DOOR_SECONDS: f32 = 3.0;
/// Clamps and airlock of an outside berth close and open in this time.
const CLAMP_SECONDS: f32 = 2.0;
/// Doors a dock can have.
pub const MAX_DOORS: usize = 8;
/// So many fixed berths keep their index below those of the quays: the two
/// lanes which every gate station had before it got one gate per two bays.
const BERTHS_BEFORE_QUAYS: usize = 2;
/// Sole height of the Scout's landing gear below its origin.
const SCOUT_GEAR_SOLE: f32 = -3.3;

/// One place to dock, in the coordinates of its dock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Berth {
    pub approach: Vec3,
    pub rest: Vec3,
    /// Bow direction, relative to the dock.
    pub yaw: f32,
    /// Index into [`DockSite::doors`] for a bay.
    pub door: Option<usize>,
    pub class: ShipClassId,
    /// Ship clamps and airlock reach out to it.
    pub clamps: bool,
    pub name: &'static str,
}

const fn bay(x: f32, z: f32, door: usize, name: &'static str) -> Berth {
    Berth {
        approach: Vec3::new(x, 36.5, z),
        rest: Vec3::new(x, -3.2, z),
        yaw: 0.0,
        door: Some(door),
        class: ShipClassId::Scout,
        clamps: false,
        name,
    }
}

static AMBOSS_BERTHS: [Berth; 2] = [
    bay(0.0, BAY_Z[0], 0, "Bucht 1"),
    bay(0.0, BAY_Z[1], 0, "Bucht 2"),
];

const fn hatch(at: Vec3, out: Vec3, heavy: bool) -> BuildHatch {
    BuildHatch { at, out, heavy }
}

/// The deck bay of the Amboss and its five repair drone hatches
/// (`ships/retrofit.py`); the game tests that they are the ones of the model.
static AMBOSS_DOCKS: [BuildDock; 1] = [BuildDock {
    name: "Deckbucht",
    large: false,
    centre: Vec3::new(0.0, 1.0, -5.0),
    clear: LocalAabb::new(Vec3::new(-18.0, -7.0, -40.0), Vec3::new(18.0, 9.0, 30.0)),
    out: Vec3::Y,
    exit: Vec3::new(0.0, 40.0, -5.0),
    hatches: &[
        hatch(Vec3::new(-29.0, -6.0, -33.0), Vec3::NEG_X, false),
        hatch(Vec3::new(29.0, -6.0, -33.0), Vec3::X, false),
        hatch(Vec3::new(-29.0, -6.0, -22.0), Vec3::NEG_X, false),
        hatch(Vec3::new(29.0, -6.0, -22.0), Vec3::X, false),
        hatch(Vec3::new(-29.0, -6.0, 12.0), Vec3::NEG_X, false),
    ],
    projectors: &[],
}];

/// The open slip of the Polier: three small hatches in the boom faces and the
/// two large ones in the bulkhead (`ships/polier.py`).
static POLIER_DOCKS: [BuildDock; 1] = [BuildDock {
    name: "Werftschlitz",
    large: false,
    centre: Vec3::new(0.0, -2.0, -81.0),
    clear: LocalAabb::new(Vec3::new(-13.0, -10.0, -130.0), Vec3::new(13.0, 6.0, -32.0)),
    out: Vec3::NEG_Z,
    exit: Vec3::new(0.0, -2.0, -200.0),
    hatches: &[
        hatch(Vec3::new(-13.0, -2.0, -88.0), Vec3::X, false),
        hatch(Vec3::new(13.0, -2.0, -88.0), Vec3::NEG_X, false),
        hatch(Vec3::new(-13.0, -2.0, -77.5), Vec3::X, false),
        hatch(Vec3::new(-6.9, -2.0, -32.0), Vec3::NEG_Z, true),
        hatch(Vec3::new(6.9, -2.0, -32.0), Vec3::NEG_Z, true),
    ],
    projectors: &[],
}];

/// The Amboss is a ship, not a station module: its data is written here.
static AMBOSS: StationSpec = StationSpec {
    berths: &AMBOSS_BERTHS,
    gates: &[],
    bays: 1,
    quays: &[],
    terminal: None,
    turrets: &[],
    emitters: &[],
    hull: &[LocalAabb::new(
        Vec3::new(-33.0, -20.0, -90.0),
        Vec3::new(33.0, 14.5, 84.0),
    )],
    docks: &AMBOSS_DOCKS,
    delivery: &[],
};

/// The Polier, a ship like the Amboss; nothing docks at it.
static POLIER: StationSpec = StationSpec {
    berths: &[],
    gates: &[],
    bays: 0,
    quays: &[],
    terminal: None,
    turrets: &[],
    emitters: &[],
    hull: crate::ship_model_data::POLIER.hull,
    docks: &POLIER_DOCKS,
    delivery: &[],
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockKind {
    Amboss,
    Salvage,
    Trade,
    Refinery,
    Industry,
    Depot,
    Habitat,
    Guard,
    Headquarters,
    Farm,
    Outfitter,
    Exchange,
    SectorHq,
    Research,
    PlatformLight,
    PlatformMedium,
    PlatformHeavy,
    SatelliteRelay,
    SatelliteSurvey,
    SatelliteBeacon,
    Chemistry,
    Electronics,
    Arsenal,
    Manufactory,
    Shipyard,
    Polier,
}

impl DockKind {
    /// The order is part of the save format: append only.
    pub const ALL: [Self; 26] = [
        Self::Amboss,
        Self::Salvage,
        Self::Trade,
        Self::Refinery,
        Self::Industry,
        Self::Depot,
        Self::Habitat,
        Self::Guard,
        Self::Headquarters,
        Self::Farm,
        Self::Outfitter,
        Self::Exchange,
        Self::SectorHq,
        Self::Research,
        Self::PlatformLight,
        Self::PlatformMedium,
        Self::PlatformHeavy,
        Self::SatelliteRelay,
        Self::SatelliteSurvey,
        Self::SatelliteBeacon,
        Self::Chemistry,
        Self::Electronics,
        Self::Arsenal,
        Self::Manufactory,
        Self::Shipyard,
        Self::Polier,
    ];

    /// The Amboss and the Polier are ships: no station module, no turrets and
    /// no hull points.
    pub const fn is_ship(self) -> bool {
        matches!(self, Self::Amboss | Self::Polier)
    }

    /// Berths with doors; they come first in [`DockKind::berths`].
    pub fn bays(self) -> usize {
        self.berths()
            .iter()
            .filter(|berth| berth.door.is_some())
            .count()
    }

    /// Everything fixed about this dock (`station_data.rs`).
    pub fn spec(self) -> &'static StationSpec {
        match self {
            Self::Amboss => &AMBOSS,
            Self::Salvage => &data::SALVAGE,
            Self::Trade => &data::TRADE,
            Self::Refinery => &data::REFINERY,
            Self::Industry => &data::INDUSTRY,
            Self::Depot => &data::DEPOT,
            Self::Habitat => &data::HABITAT,
            Self::Guard => &data::GUARD,
            Self::Headquarters => &data::HEADQUARTERS,
            Self::Farm => &data::FARM,
            Self::Outfitter => &data::OUTFITTER,
            Self::Exchange => &data::EXCHANGE,
            Self::SectorHq => &data::SECTOR_HQ,
            Self::Research => &data::RESEARCH,
            Self::PlatformLight => &data::PLATFORM_LIGHT,
            Self::PlatformMedium => &data::PLATFORM_MEDIUM,
            Self::PlatformHeavy => &data::PLATFORM_HEAVY,
            Self::SatelliteRelay => &data::SATELLITE_RELAY,
            Self::SatelliteSurvey => &data::SATELLITE_SURVEY,
            Self::SatelliteBeacon => &data::SATELLITE_BEACON,
            Self::Chemistry => &data::CHEMISTRY,
            Self::Electronics => &data::ELECTRONICS,
            Self::Arsenal => &data::ARSENAL,
            Self::Manufactory => &data::MANUFACTORY,
            Self::Shipyard => &data::SHIPYARD,
            Self::Polier => &POLIER,
        }
    }

    /// Key of the station module and of the model `station.<key>`.  The Amboss
    /// and the Polier are ships and have none.
    pub fn asset_key(self) -> Option<&'static str> {
        Some(match self {
            Self::Amboss | Self::Polier => return None,
            Self::Salvage => "salvage",
            Self::Trade => "trade",
            Self::Refinery => "refinery",
            Self::Industry => "industry",
            Self::Depot => "depot",
            Self::Habitat => "habitat",
            Self::Guard => "guard",
            Self::Headquarters => "headquarters",
            Self::Farm => "farm",
            Self::Outfitter => "outfitter",
            Self::Exchange => "exchange",
            Self::SectorHq => "sector_hq",
            Self::Research => "research",
            Self::PlatformLight => "platform_light",
            Self::PlatformMedium => "platform_medium",
            Self::PlatformHeavy => "platform_heavy",
            Self::SatelliteRelay => "satellite_relay",
            Self::SatelliteSurvey => "satellite_survey",
            Self::SatelliteBeacon => "satellite_beacon",
            Self::Chemistry => "chemistry",
            Self::Electronics => "electronics",
            Self::Arsenal => "arsenal",
            Self::Manufactory => "manufactory",
            Self::Shipyard => "shipyard",
        })
    }

    /// The fixed berths, bay by bay.  Those at quays depend on the ship and are
    /// not listed.  Their position here is not their berth index, see
    /// [`DockKind::fixed_index`].
    pub fn berths(self) -> &'static [Berth] {
        self.spec().berths
    }

    /// Number of berth indices of this dock: two fixed berths, one per quay,
    /// then the other fixed berths.  The index is part of the save format.
    pub fn berth_slots(self) -> usize {
        self.spec().berths.len() + self.spec().quays.len()
    }

    /// Berth index of fixed berth `number` of [`DockKind::berths`].
    pub fn fixed_index(self, number: usize) -> usize {
        if number < BERTHS_BEFORE_QUAYS {
            number
        } else {
            number + self.spec().quays.len()
        }
    }

    /// Berth index of quay `number`.
    pub fn quay_index(self, number: usize) -> usize {
        self.spec().berths.len().min(BERTHS_BEFORE_QUAYS) + number
    }

    /// The quay behind berth index `index`, if it is one.
    pub fn quay_number(self, index: usize) -> Option<usize> {
        index
            .checked_sub(self.quay_index(0))
            .filter(|&number| number < self.spec().quays.len())
    }

    /// Berth `index` as a ship of `class` uses it; `None` if it is not for
    /// that class.  Those at quays are computed from the size of the ship.
    pub fn berth(self, index: usize, class: ShipClassId) -> Option<Berth> {
        let spec = self.spec();
        if let Some(number) = self.quay_number(index) {
            return spec.quays[number].berth(class);
        }
        let number = if index < self.quay_index(0) {
            index
        } else {
            index - spec.quays.len()
        };
        let berth = spec.berths.get(number)?;
        if berth.class == class {
            return Some(*berth);
        }
        // What is built for the Scout takes the other ships of size S too.
        let model = model_of(class).filter(|_| berth.class == ShipClassId::Scout)?;
        model.fits_a_bay().then(|| {
            // Set down on its own gear instead of the Scout's.
            let lift = Vec3::Y * (SCOUT_GEAR_SOLE - model.ground);
            Berth {
                approach: berth.approach + lift,
                rest: berth.rest + lift,
                class,
                ..*berth
            }
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Amboss => "Amboss",
            Self::Salvage => "Bergungsstation",
            Self::Trade => "Handelszentrum",
            Self::Refinery => "Raffinerie",
            Self::Industry => "Industriewerk",
            Self::Depot => "Versorgungsdepot",
            Self::Habitat => "Habitat",
            Self::Guard => "Wache",
            Self::Headquarters => "Fraktionshauptquartier",
            Self::Farm => "Farm",
            Self::Outfitter => "Ausstatter",
            Self::Exchange => "Rohstoffboerse",
            Self::SectorHq => "Sektorhauptquartier",
            Self::Research => "Forschungsstation",
            Self::PlatformLight => "Wachboje",
            Self::PlatformMedium => "Bastion",
            Self::PlatformHeavy => "Zitadelle",
            Self::SatelliteRelay => "Relaissatellit",
            Self::SatelliteSurvey => "Vermessungssatellit",
            Self::SatelliteBeacon => "Gate-Bake",
            Self::Chemistry => "Chemiewerk",
            Self::Electronics => "Elektronikwerk",
            Self::Arsenal => "Arsenal",
            Self::Manufactory => "Manufaktur",
            Self::Shipyard => "Werft",
            Self::Polier => "Polier",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DockPhase {
    #[default]
    Free,
    /// A berth is assigned; the pilot flies to its approach point.
    Assigned,
    Aligning,
    /// Moving from the approach point into the berth.
    Entering,
    Docked,
    Leaving,
}

impl DockPhase {
    /// The guidance flies the ship.
    pub fn guided(self) -> bool {
        matches!(self, Self::Aligning | Self::Entering | Self::Leaving)
    }

    /// The ship is in the berth or on its way: nothing may be released.
    pub fn in_berth(self) -> bool {
        matches!(self, Self::Entering | Self::Docked | Self::Leaving)
    }
}

/// One dock a player ship knows about.  It stands still.
#[derive(Debug, Clone, PartialEq)]
pub struct DockSite {
    pub kind: DockKind,
    pub sector: u32,
    pub position: Vec3,
    pub yaw: f32,
    pub phase: DockPhase,
    pub berth: usize,
    /// How far the doors of each bay are open, `0..=1`.
    pub doors: [f32; MAX_DOORS],
    /// How far clamps and airlock are out, `0..=1`.
    pub reach: f32,
    /// Speed along the guided path.
    pub speed: f32,
}

impl DockSite {
    pub fn new(kind: DockKind, sector: u32, position: Vec3) -> Self {
        Self {
            kind,
            sector,
            position,
            yaw: 0.0,
            phase: DockPhase::Free,
            berth: 0,
            doors: [0.0; MAX_DOORS],
            reach: 0.0,
            speed: 0.0,
        }
    }

    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    pub fn world(&self, local: Vec3) -> Vec3 {
        self.position + self.rotation() * local
    }

    pub fn local(&self, world: Vec3) -> Vec3 {
        self.rotation().inverse() * (world - self.position)
    }

    /// The assigned berth for a ship of `class`.
    fn is_amboss_at(&self, position: Vec3) -> bool {
        self.kind == DockKind::Amboss && self.position == position
    }

    pub fn assigned_berth(&self, class: ShipClassId) -> Option<Berth> {
        self.kind.berth(self.berth, class)
    }

    /// The closest `open` berth for this class and the distance to its
    /// approach point.
    fn nearest_berth(
        &self,
        class: ShipClassId,
        from: Vec3,
        open: impl Fn(usize) -> bool,
    ) -> Option<(usize, f32)> {
        (0..self.kind.berth_slots())
            .filter(|&index| open(index))
            .filter_map(|index| {
                let berth = self.kind.berth(index, class)?;
                Some((index, self.world(berth.approach).distance(from)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whether the straight line from `from` to `to` stays outside the hull.
    pub(crate) fn clear_line(&self, from: Vec3, to: Vec3) -> bool {
        !segment_hits_hull(self.kind.spec().hull, self.local(from), self.local(to))
    }

    /// Whether the guidance can take over from here.  The Amboss guides around
    /// its own hull, the station only along a free line.
    fn captures(&self, berth: &Berth, from: Vec3) -> bool {
        let approach = self.world(berth.approach);
        approach.distance(from) <= GUIDE_CAPTURE_RANGE
            && (self.kind == DockKind::Amboss || self.clear_line(from, approach))
    }

    /// Next point towards the approach point that does not lead through the hull.
    fn route(&self, berth: &Berth, from: Vec3) -> Vec3 {
        let goal = berth.approach;
        let p = self.local(from);
        if self.kind != DockKind::Amboss || p.y >= goal.y - 0.5 {
            return self.world(goal);
        }
        // Below the Amboss: first out past the flank, then up.
        if p.x.abs() < 44.0 && p.y < 12.0 && p.z.abs() < 100.0 {
            let side = if p.x < 0.0 { -45.0 } else { 45.0 };
            return self.world(Vec3::new(side, p.y, p.z));
        }
        self.world(Vec3::new(p.x, goal.y, p.z))
    }
}

/// The docks around one player ship, tracked on that ship.
#[derive(Component, Debug, Clone, PartialEq, Default)]
pub struct Docks {
    pub sites: Vec<DockSite>,
}

impl Docks {
    /// The dock a manoeuvre is running with.
    pub fn active(&self) -> Option<&DockSite> {
        self.sites.iter().find(|site| site.phase != DockPhase::Free)
    }

    pub fn in_berth(&self) -> bool {
        self.active().is_some_and(|site| site.phase.in_berth())
    }

    /// The free dock and berth whose approach point is closest.
    pub fn nearest(
        &self,
        class: ShipClassId,
        sector: u32,
        from: Vec3,
    ) -> Option<(usize, usize, f32)> {
        self.nearest_open(class, sector, from, &[])
    }

    /// [`Docks::nearest`] without the berths `closed`, as `(dock, berth)`.
    fn nearest_open(
        &self,
        class: ShipClassId,
        sector: u32,
        from: Vec3,
        closed: &[(usize, usize)],
    ) -> Option<(usize, usize, f32)> {
        self.sites
            .iter()
            .enumerate()
            .filter(|(_, site)| site.sector == sector)
            .filter_map(|(index, site)| {
                site.nearest_berth(class, from, |berth| !closed.contains(&(index, berth)))
                    .map(|(berth, distance)| (index, berth, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }
}

/// Add a dock at `position` for `ship` in the current sector, together with
/// the station in the world.
pub fn spawn_dock(world: &mut World, ship: Entity, kind: DockKind, position: Vec3) {
    let site = DockSite::new(kind, world.resource::<TestSector>().id, position);
    spawn_installation(world, kind, site.sector, position, site.yaw);
    match world.get_mut::<Docks>(ship) {
        Some(mut docks) => docks.sites.push(site),
        None => {
            world.entity_mut(ship).insert(Docks { sites: vec![site] });
        }
    }
}

/// Handle `E`.  Returns `true` if the request was meant for a dock.
pub(crate) fn request_dock(world: &mut World, ship: Entity) -> bool {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return false;
    };
    let Some(class) = world.get::<ShipState>(ship).map(|state| state.class.id) else {
        return false;
    };
    let containers = containers_of(world, ship);
    let fetching = containers
        .iter()
        .any(|(_, c)| c.link == FreightLink::Fetching(ship));
    let allowed = world.get::<DockedTo>(ship).is_none()
        && world.get::<EscapePodEjected>(ship).is_none()
        && !world.get::<SalvagePod>(ship).is_some_and(|pod| pod.recall);
    let Some(position) = world.get::<Position>(ship).map(|position| position.0) else {
        return false;
    };
    let at_station = {
        let mut stations = world.query::<(&Station, &Position)>();
        stations
            .iter(world)
            .any(|(station, place)| place.0.distance(position) <= station.docking_radius)
    };
    let filled = filled_bays(world, sector);
    let closed = world
        .get::<Docks>(ship)
        .map_or_else(Vec::new, |docks| closed_berths(world, sector, class, docks));
    let Some(mut docks) = world.get_mut::<Docks>(ship) else {
        return false;
    };
    let active = docks
        .sites
        .iter()
        .position(|site| site.sector == sector && site.phase != DockPhase::Free);
    let Some(active) = active else {
        let Some((site, berth, distance)) = docks.nearest_open(class, sector, position, &closed)
        else {
            return false;
        };
        // Right at a sector station `E` stays with that station.
        if !allowed || at_station || distance > GUIDE_REQUEST_RANGE {
            return false;
        }
        if filled.iter().any(|&at| docks.sites[site].is_amboss_at(at)) {
            world.init_resource::<SimulationEvents>();
            world
                .resource_mut::<SimulationEvents>()
                .items
                .push(SimulationEvent::DockingRefusedConstruction { ship });
            return true;
        }
        let bay = docks.sites[site]
            .kind
            .berth(berth, class)
            .is_some_and(|berth| berth.door.is_some());
        // Containers do not fit through the gate of a bay.
        if bay && !containers.is_empty() {
            refuse_containers(world, ship);
            return true;
        }
        if fetching {
            return false;
        }
        let site = &mut docks.sites[site];
        site.berth = berth;
        site.phase = DockPhase::Assigned;
        return true;
    };
    let site = &mut docks.sites[active];
    match site.phase {
        DockPhase::Assigned | DockPhase::Aligning => site.phase = DockPhase::Free,
        // Close to the berth the manoeuvre is finished.
        DockPhase::Entering
            if site.assigned_berth(class).is_some_and(|berth| {
                site.world(berth.rest).distance(position) > CLEAR_DISTANCE
            }) =>
        {
            site.phase = DockPhase::Leaving;
        }
        DockPhase::Docked => site.phase = DockPhase::Leaving,
        DockPhase::Free | DockPhase::Entering | DockPhase::Leaving => {}
    }
    true
}

/// Tell the pilot to drop the freight containers before docking.
fn refuse_containers(world: &mut World, ship: Entity) {
    world.init_resource::<SimulationEvents>();
    world
        .resource_mut::<SimulationEvents>()
        .items
        .push(SimulationEvent::DockingRefusedContainers { ship });
}

/// A ship on its way to a bay which carries or fetches containers gives the
/// berth up.
fn abort_bays_with_containers(world: &mut World, ship: Entity, sector: u32, class: ShipClassId) {
    let to_a_bay = |site: &DockSite| {
        site.sector == sector
            && matches!(site.phase, DockPhase::Assigned | DockPhase::Aligning)
            && site
                .assigned_berth(class)
                .is_some_and(|berth| berth.door.is_some())
    };
    if !world
        .get::<Docks>(ship)
        .is_some_and(|docks| docks.sites.iter().any(to_a_bay))
        || containers_of(world, ship).is_empty()
    {
        return;
    }
    if let Some(mut docks) = world.get_mut::<Docks>(ship) {
        for site in docks.sites.iter_mut().filter(|site| to_a_bay(site)) {
            site.phase = DockPhase::Free;
        }
    }
    refuse_containers(world, ship);
}

fn towards(value: &mut f32, target: f32, step: f32) {
    *value += (target - *value).clamp(-step, step);
}

/// Where the Amboss ships of `sector` stand in whose bay a ship is built.
fn filled_bays(world: &World, sector: u32) -> Vec<Vec3> {
    world
        .get_resource::<Construction>()
        .map_or_else(Vec::new, |construction| {
            construction
                .sites
                .iter()
                .filter(|site| {
                    site.builder == DockKind::Amboss
                        && site.sector == sector
                        && matches!(site.product, BuildProduct::Ship(_))
                })
                .map(|site| site.builder_position)
                .collect()
        })
}

/// While the pilot still flies, the assignment follows the nearest free berth.
/// Bays at the places `filled` and the berths `closed` are not free.
fn retarget(
    docks: &mut Docks,
    class: ShipClassId,
    sector: u32,
    position: Vec3,
    filled: &[Vec3],
    closed: &[(usize, usize)],
) {
    let Some(current) = docks
        .sites
        .iter()
        .position(|site| site.sector == sector && site.phase == DockPhase::Assigned)
    else {
        return;
    };
    let assigned = &docks.sites[current];
    let so_far = assigned
        .assigned_berth(class)
        .map_or(f32::INFINITY, |berth| {
            assigned.world(berth.approach).distance(position)
        });
    let Some((site, berth, distance)) = docks.nearest_open(class, sector, position, closed) else {
        return;
    };
    if distance + RETARGET_MARGIN < so_far
        && !filled.iter().any(|&at| docks.sites[site].is_amboss_at(at))
    {
        docks.sites[current].phase = DockPhase::Free;
        docks.sites[site].berth = berth;
        docks.sites[site].phase = DockPhase::Assigned;
    }
}

/// One tick of the docks.  Returns `true` while they, not the pilot, move the ship.
pub(crate) fn fly_dock(world: &mut World, ship: Entity, delta: f32) -> bool {
    let Some(sector) = world.get_resource::<TestSector>().map(|sector| sector.id) else {
        return false;
    };
    let ejected = world.get::<EscapePodEjected>(ship).is_some();
    let Some(class) = world.get::<ShipState>(ship).map(|state| state.class.id) else {
        return false;
    };
    abort_bays_with_containers(world, ship, sector, class);
    let filled = filled_bays(world, sector);
    let (Some(mut docks), Some(position), Some(heading)) = (
        world.get::<Docks>(ship).cloned(),
        world.get::<Position>(ship).map(|position| position.0),
        world.get::<Heading>(ship).copied(),
    ) else {
        return false;
    };
    let closed = closed_berths(world, sector, class, &docks);
    let held = held_hulls(world, sector);
    retarget(&mut docks, class, sector, position, &filled, &closed);
    let mut moves = None;
    for (index, site) in docks.sites.iter_mut().enumerate() {
        if site.sector != sector {
            continue;
        }
        if ejected {
            site.phase = DockPhase::Free;
        }
        // Platforms and satellites may have no berth at all, and a free dock
        // may still hold the berth of another class.
        let berth = site.assigned_berth(class);
        let open = matches!(
            site.phase,
            DockPhase::Assigned | DockPhase::Aligning | DockPhase::Entering | DockPhase::Leaving
        );
        // Doors no berth uses belong to the pod beam.
        let bays = site.kind.berths();
        for (door, opening) in site.doors.iter_mut().enumerate() {
            if !bays.iter().any(|bay| bay.door == Some(door)) {
                continue;
            }
            let target = if open && berth.is_some_and(|berth| berth.door == Some(door)) {
                1.0
            } else {
                0.0
            };
            towards(opening, target, delta / DOOR_SECONDS);
        }
        let clamped = site.phase == DockPhase::Docked && berth.is_some_and(|berth| berth.clamps);
        towards(
            &mut site.reach,
            if clamped { 1.0 } else { 0.0 },
            delta / CLAMP_SECONDS,
        );
        let Some(berth) = berth else {
            continue;
        };
        // The guidance flies a straight line: not through a held ship.
        if site.phase == DockPhase::Assigned
            && site.captures(&berth, position)
            && !hulls_block(&held, position, site.world(berth.approach))
        {
            site.phase = DockPhase::Aligning;
            site.speed = 0.0;
        }
        if site.phase.guided() || site.phase == DockPhase::Docked {
            moves = Some(index);
        } else {
            site.speed = 0.0;
        }
    }
    let Some(active) = moves else {
        world.entity_mut(ship).insert(docks);
        return false;
    };
    let site = &mut docks.sites[active];
    let Some(berth) = site.assigned_berth(class) else {
        return false;
    };
    // Doors open and clamps let go before the ship moves.
    let doors_open = berth.door.is_none_or(|door| site.doors[door] >= 1.0);
    let goal = match site.phase {
        DockPhase::Aligning => site.route(&berth, position),
        DockPhase::Entering | DockPhase::Docked => site.world(berth.rest),
        DockPhase::Leaving if !doors_open || site.reach > 0.0 => position,
        _ => site.world(berth.approach),
    };
    let distance = position.distance(goal);
    let previous = site.speed;
    let limit = (2.0 * GUIDE_ACCELERATION * distance)
        .sqrt()
        .clamp(0.5, GUIDE_SPEED);
    site.speed = (site.speed + GUIDE_ACCELERATION * delta).min(limit);
    let direction = (goal - position).normalize_or_zero();
    let arrived = distance <= site.speed * delta;
    let next = if arrived {
        goal
    } else {
        position + direction * site.speed * delta
    };

    let target_yaw = (site.yaw + berth.yaw).rem_euclid(core::f32::consts::TAU);
    let level = Quat::from_rotation_y(target_yaw);
    let rotation = heading.rotation();
    let angle = rotation.angle_between(level);
    let turned = if angle <= ALIGN_RATE * delta {
        level
    } else {
        rotation.slerp(level, ALIGN_RATE * delta / angle)
    };
    let aligned = turned == level;
    let next_heading = if aligned {
        Heading::new(target_yaw, 0.0)
    } else {
        let (yaw, pitch, roll) = turned.to_euler(EulerRot::YXZ);
        Heading {
            yaw: yaw.rem_euclid(core::f32::consts::TAU),
            pitch,
            roll,
        }
    };

    // Thrust for presentation, in the ship's frame; braking fires against travel.
    let local = turned.inverse() * direction;
    let sign = if site.speed < previous { -1.0 } else { 1.0 };
    let thrust = if arrived {
        Vec3::ZERO
    } else {
        Vec3::new(local.x, local.y, -local.z) * sign
    };
    let velocity = if arrived {
        Vec3::ZERO
    } else {
        direction * site.speed
    };
    if arrived {
        site.speed = 0.0;
    }
    let mut hand_over = false;
    let at_approach = next.distance(site.world(berth.approach)) < 0.05;
    match site.phase {
        DockPhase::Aligning if aligned && doors_open && at_approach => {
            site.phase = DockPhase::Entering;
        }
        DockPhase::Entering if arrived => {
            site.phase = DockPhase::Docked;
            hand_over = true;
        }
        DockPhase::Leaving if arrived && doors_open && site.reach <= 0.0 && at_approach => {
            site.phase = DockPhase::Free;
        }
        _ => {}
    }
    // A recovered pod is handed over to the dock.
    if hand_over
        && world
            .get::<SalvagePod>(ship)
            .is_some_and(|pod| pod.mounted.is_some())
    {
        world.entity_mut(ship).remove::<SalvagePod>();
    }

    world.entity_mut(ship).insert((
        docks,
        Position(next),
        Velocity(velocity),
        next_heading,
        ThrusterState {
            thrust,
            ..ThrusterState::default()
        },
    ));
    true
}
