//! The building sites of all sectors.
//!
//! The table lies outside the versioned migration; it is created on open and
//! only hashed into the save checksum when it holds rows, so older saves load
//! unchanged and without building sites.

use bevy_ecs::prelude::World;
use bevy_math::Vec3;
use navpoint_simulation::{
    BuildPhase, BuildProduct, BuildSite, Construction, DockKind, SHIP_STATS, TOW_LEGS, builds,
};
use rusqlite::Connection;

use crate::{PersistenceError, Result};

pub(crate) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS build_sites (
    sector INTEGER NOT NULL,
    builder INTEGER NOT NULL,
    builder_x INTEGER NOT NULL,
    builder_y INTEGER NOT NULL,
    builder_z INTEGER NOT NULL,
    slot INTEGER NOT NULL,
    product TEXT NOT NULL,
    hull_sections INTEGER NOT NULL,
    structures INTEGER NOT NULL,
    electronics INTEGER NOT NULL,
    power_cells INTEGER NOT NULL,
    phase INTEGER NOT NULL,
    phase_value INTEGER NOT NULL,
    x INTEGER NOT NULL,
    y INTEGER NOT NULL,
    z INTEGER NOT NULL,
    yaw INTEGER NOT NULL,
    PRIMARY KEY(sector, builder, builder_x, builder_y, builder_z, slot)
);";

/// One building site; positions and the yaw as bit patterns, the builder as
/// its index in [`DockKind::ALL`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BuildSiteSnapshot {
    sector: u32,
    builder: u32,
    builder_position: [u32; 3],
    slot: u8,
    product: String,
    delivered: [u32; 4],
    phase: u32,
    phase_value: u32,
    position: [u32; 3],
    yaw: u32,
}

fn invalid() -> PersistenceError {
    PersistenceError::InvalidState("invalid building site".to_string())
}

pub(crate) fn dock_index(kind: DockKind) -> u32 {
    DockKind::ALL
        .iter()
        .position(|&other| other == kind)
        .unwrap_or_default() as u32
}

pub(crate) fn dock_kind(index: u32) -> Result<DockKind> {
    DockKind::ALL
        .get(index as usize)
        .copied()
        .ok_or_else(invalid)
}

/// `ship:<class id>` or `station:<index in DockKind::ALL>`.
pub(crate) fn encode_product(product: BuildProduct) -> String {
    match product {
        BuildProduct::Ship(class) => format!("ship:{}", class.as_str()),
        BuildProduct::Station(kind) => format!("station:{}", dock_index(kind)),
    }
}

pub(crate) fn decode_product(text: &str) -> Result<BuildProduct> {
    match text.split_once(':') {
        Some(("ship", id)) => SHIP_STATS
            .iter()
            .filter_map(|stats| stats.class)
            .find(|class| class.as_str() == id)
            .map(BuildProduct::Ship)
            .ok_or_else(|| PersistenceError::UnknownContentId(text.to_string())),
        Some(("station", index)) => Ok(BuildProduct::Station(dock_kind(
            index.parse().map_err(|_| invalid())?,
        )?)),
        _ => Err(invalid()),
    }
}

fn bits(value: Vec3) -> [u32; 3] {
    value.to_array().map(f32::to_bits)
}

fn finite(bits: [u32; 3]) -> Result<Vec3> {
    let value = Vec3::from(bits.map(f32::from_bits));
    value.is_finite().then_some(value).ok_or_else(invalid)
}

impl BuildSiteSnapshot {
    fn capture(site: &BuildSite) -> Self {
        let (phase, phase_value) = match site.phase {
            BuildPhase::Collecting => (0, 0),
            BuildPhase::Building { ticks } => (1, ticks),
            BuildPhase::Holding => (2, 0),
            BuildPhase::Towing { berth, leg } => (3, u32::from(berth) | u32::from(leg) << 8),
            BuildPhase::Parked { berth } => (4, u32::from(berth)),
        };
        Self {
            sector: site.sector,
            builder: dock_index(site.builder),
            builder_position: bits(site.builder_position),
            slot: site.slot,
            product: encode_product(site.product),
            delivered: site.delivered,
            phase,
            phase_value,
            position: bits(site.position),
            yaw: site.yaw.to_bits(),
        }
    }

    pub fn capture_all(world: &World) -> Vec<Self> {
        world
            .get_resource::<Construction>()
            .map_or_else(Vec::new, |construction| {
                construction.sites.iter().map(Self::capture).collect()
            })
    }

    fn site(&self) -> Result<BuildSite> {
        let builder = dock_kind(self.builder)?;
        let product = decode_product(&self.product)?;
        let berth = |value: u32| {
            u8::try_from(value)
                .ok()
                .filter(|&berth| usize::from(berth) < builder.spec().delivery.len())
                .ok_or_else(invalid)
        };
        let phase = match self.phase {
            0 => BuildPhase::Collecting,
            1 => BuildPhase::Building {
                ticks: self.phase_value,
            },
            2 => BuildPhase::Holding,
            3 => BuildPhase::Towing {
                berth: berth(self.phase_value & 0xff)?,
                leg: u8::try_from(self.phase_value >> 8)
                    .ok()
                    .filter(|&leg| leg < TOW_LEGS)
                    .ok_or_else(invalid)?,
            },
            4 => BuildPhase::Parked {
                berth: berth(self.phase_value)?,
            },
            _ => return Err(invalid()),
        };
        let yaw = f32::from_bits(self.yaw);
        let site = BuildSite {
            builder,
            sector: self.sector,
            builder_position: finite(self.builder_position)?,
            slot: self.slot,
            product,
            delivered: self.delivered,
            phase,
            position: finite(self.position)?,
            yaw,
        };
        // Only a finished ship stays; a finished station stands on its own.
        let finished_station = matches!(product, BuildProduct::Station(_))
            && !matches!(phase, BuildPhase::Collecting | BuildPhase::Building { .. });
        let overfull = site
            .delivered
            .iter()
            .zip(site.required())
            .any(|(&delivered, required)| delivered > required);
        let started_short = phase != BuildPhase::Collecting && site.delivered != site.required();
        // A ship which has left its dock has the slot of its berth.
        let docks = builder.spec().docks.len();
        let right_slot = match phase {
            BuildPhase::Towing { berth, leg } if leg > 0 => {
                usize::from(site.slot) == docks + usize::from(berth)
            }
            BuildPhase::Parked { berth } => usize::from(site.slot) == docks + usize::from(berth),
            _ => site.dock().is_some(),
        };
        if !builds(builder, product)
            || !right_slot
            || !yaw.is_finite()
            || finished_station
            || overfull
            || started_short
            || matches!(phase, BuildPhase::Building { ticks } if ticks >= site.total_ticks())
        {
            return Err(invalid());
        }
        Ok(site)
    }

    pub fn restore_all(world: &mut World, saved: &[Self]) -> Result<()> {
        let mut construction = Construction::default();
        for entry in saved {
            let site = entry.site()?;
            // No two ships in one berth.
            let doubled = site.berth().is_some()
                && construction.sites.iter().any(|other| {
                    other.builder == site.builder
                        && other.sector == site.sector
                        && other.builder_position == site.builder_position
                        && other.berth() == site.berth()
                });
            if doubled {
                return Err(invalid());
            }
            construction.insert(site);
        }
        world.insert_resource(construction);
        Ok(())
    }

    pub fn write(&self, connection: &Connection) -> Result<()> {
        connection.execute(
            "INSERT INTO build_sites(sector, builder, builder_x, builder_y, builder_z, slot, product, hull_sections, structures, electronics, power_cells, phase, phase_value, x, y, z, yaw) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            rusqlite::params![
                self.sector,
                self.builder,
                self.builder_position[0],
                self.builder_position[1],
                self.builder_position[2],
                self.slot,
                self.product,
                self.delivered[0],
                self.delivered[1],
                self.delivered[2],
                self.delivered[3],
                self.phase,
                self.phase_value,
                self.position[0],
                self.position[1],
                self.position[2],
                self.yaw
            ],
        )?;
        Ok(())
    }

    pub fn read_all(connection: &Connection) -> Result<Vec<Self>> {
        let mut statement = connection.prepare(
            "SELECT sector, builder, builder_x, builder_y, builder_z, slot, product, hull_sections, structures, electronics, power_cells, phase, phase_value, x, y, z, yaw FROM build_sites ORDER BY sector, builder, builder_x, builder_y, builder_z, slot",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Self {
                sector: row.get(0)?,
                builder: row.get(1)?,
                builder_position: [row.get(2)?, row.get(3)?, row.get(4)?],
                slot: row.get(5)?,
                product: row.get(6)?,
                delivered: [row.get(7)?, row.get(8)?, row.get(9)?, row.get(10)?],
                phase: row.get(11)?,
                phase_value: row.get(12)?,
                position: [row.get(13)?, row.get(14)?, row.get(15)?],
                yaw: row.get(16)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }
}
