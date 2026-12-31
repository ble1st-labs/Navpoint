//! Was ein Takt über die befehligten Schiffe und ihre Umgebung weiß.

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use super::flight::Body;
use super::{ShipOrders, Target};
use crate::Heading;
use crate::combat_orders::Foe;
use crate::definitions::ShipClassDefinition;
use crate::haulers::Other;
use crate::installation::StationFrame;
use crate::traffic_control::{Reservation, Site, StationRef};

/// Wo ein befehligtes Schiff liegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// Entität im geladenen Sektor.
    Resident,
    /// Eigenes Schiff eines anderen Sektors (deaktivierte Entität).
    Away,
    /// NPC im Speicher eines nicht geladenen Sektors, mit seinem Platz dort.
    Stored(usize),
}

/// Ein befehligtes Schiff für die Dauer eines Takts.
#[derive(Debug, Clone)]
pub(crate) struct Actor {
    pub place: Place,
    pub entity: Option<Entity>,
    pub sector: u32,
    pub orders: ShipOrders,
    pub body: Body,
    pub class: &'static ShipClassDefinition,
    pub hull_fraction: f32,
    /// Schiff des Spielers.
    pub own: bool,
    pub miner: bool,
    /// Mit Außencontainern.
    pub containers: bool,
}

/// Ein Schiff, das Ziel eines Befehls sein kann.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Contact {
    pub sector: u32,
    pub position: Vec3,
    pub heading: Heading,
    pub entity: Option<Entity>,
    /// Mit Hülle und Besatzung.
    pub alive: bool,
    /// Hat einen Befehl.
    pub busy: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Context {
    pub dt: f32,
    pub contacts: BTreeMap<u32, Contact>,
    pub sites: BTreeMap<u32, Vec<Site>>,
    pub bounds: BTreeMap<u32, Vec3>,
    pub reservations: Vec<Reservation>,
    /// Belegte Halteplätze: Station, Platz, Schiff.
    pub holding: Vec<(StationRef, u8, u32)>,
    /// Stationen der Wirtschaft, wie [`crate::TerminalStocks::key`].
    pub economy: BTreeSet<(u32, usize)>,
    /// Frachter und Frachtfahrten: wer welches Terminal anfliegt.
    pub terminals: Vec<Other>,
}

impl Context {
    pub fn sites(&self, sector: u32) -> &[Site] {
        self.sites.get(&sector).map_or(&[], Vec::as_slice)
    }

    pub fn site(&self, station: StationRef) -> Option<Site> {
        self.sites(station.sector)
            .iter()
            .find(|site| site.station.position == station.position)
            .copied()
    }

    pub fn frames(&self, sector: u32) -> Vec<StationFrame> {
        self.sites(sector)
            .iter()
            .filter_map(|site| site.frame)
            .collect()
    }

    /// Die Entität hinter `target`, falls es in `sector` eine gibt.
    pub fn entity_of(&self, sector: u32, target: Target) -> Option<Entity> {
        match target {
            Target::Ship(id) => {
                self.contacts
                    .get(&id)
                    .filter(|contact| contact.sector == sector)?
                    .entity
            }
            Target::Station(station) => {
                self.site(station)
                    .filter(|_| station.sector == sector)?
                    .entity
            }
        }
    }

    /// Wo `target` in `sector` ist.
    pub fn position_of(&self, sector: u32, target: Target) -> Option<Vec3> {
        match target {
            Target::Ship(id) => self
                .contacts
                .get(&id)
                .filter(|contact| contact.sector == sector)
                .map(|contact| contact.position),
            Target::Station(station) => self
                .site(station)
                .filter(|_| station.sector == sector)
                .map(|site| site.station.position),
        }
    }

    /// Der Anflugpunkt der nächsten Station, die nicht selbst angreift.
    pub fn refuge(&self, sector: u32, from: Vec3, foes: &[Foe]) -> Option<Vec3> {
        self.sites(sector)
            .iter()
            .filter(|site| site.standing && !foes.iter().any(|foe| Some(foe.entity) == site.entity))
            .map(Site::control_point)
            .min_by(|a, b| {
                a.distance_squared(from)
                    .total_cmp(&b.distance_squared(from))
            })
    }
}
