//! Ship and weapon catalog for the model viewer and content tools.
//!
//! This module is rendering-only. It does not create simulation entities,
//! mount modules, acquire targets, or fire weapons. It builds no meshes: a
//! spawned entry is a transform hierarchy (hardpoint frames of a ship, mount
//! and muzzle frame of a weapon), and released GLBs are attached to it by
//! [`crate::fleet_assets`].

use bevy::prelude::*;
use navpoint_simulation::HardpointDefinition;
use std::{fmt, sync::OnceLock};

mod data;

/// Number of ship rows documented in `docs/ship-concepts.md`.
pub const DOCUMENTED_CONCEPT_SHIP_COUNT: usize = 30;
/// Number of classes documented in `docs/ship-concepts.md`.
pub const DOCUMENTED_CONCEPT_CLASS_COUNT: usize = 12;
/// Number of family/size cells in the universal weapon table. Fixed Pulse S
/// additionally has a separately addressable H40 housing model.
pub const DOCUMENTED_WEAPON_FAMILY_SIZE_COUNT: usize = 27;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelCategory {
    Ship,
    Weapon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelStatus {
    Implemented,
    Concept,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HardpointKind {
    Fixed,
    Turret,
    Missile,
    Utility,
    External,
}

impl HardpointKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fixed => "F",
            Self::Turret => "T",
            Self::Missile => "M",
            Self::Utility => "U",
            Self::External => "E",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HardpointTransformSource {
    /// Position, direction, ID, and the optional simulation definition are
    /// copied/referenced directly from `navpoint_simulation`.
    SimulationDefinition,
    /// The documents specify counts but no coordinates. These deterministic
    /// transforms are explicit catalog proposals, not gameplay definitions.
    CatalogProposal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShipRole {
    M2Standard,
    M2Scout,
    M2Hauler,
    Shipyard,
    Fighter,
    Trader,
    Survey,
    Multirole,
    Frigate,
    Corvette,
    Gunboat,
    Tanker,
    Carrier,
    Destroyer,
    MineCountermeasure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponFamily {
    FixedPulse,
    TurretPulse,
    DefensePulse,
    Missile,
    HeavyFixedEnergy,
    HeavyFixedCannon,
    MiningBeamFixed,
    MiningBeamTurret,
    PointDefense,
}

impl WeaponFamily {
    pub const fn document_name(self) -> &'static str {
        match self {
            Self::FixedPulse => "Fixed Pulse 1",
            Self::TurretPulse => "Turret Pulse 1",
            Self::DefensePulse => "Defense Pulse 1",
            Self::Missile => "Missile 1",
            Self::HeavyFixedEnergy => "Heavy Fixed Energy 1",
            Self::HeavyFixedCannon => "Heavy Fixed Cannon 1",
            Self::MiningBeamFixed => "Mining Beam 1-F",
            Self::MiningBeamTurret => "Mining Beam 1-T",
            Self::PointDefense => "Point Defense 1",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WeaponSize {
    Small,
    Medium,
    Large,
}

impl WeaponSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Small => "S",
            Self::Medium => "M",
            Self::Large => "L",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponHousing {
    Standard,
    H40,
    H50,
    H70,
}

impl WeaponHousing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::H40 => "H40",
            Self::H50 => "H50",
            Self::H70 => "H70",
        }
    }
}

/// A local render frame. `rotation * Vec3::NEG_Z` is the frame's forward or
/// muzzle direction. No simulation heading or target state is stored here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CatalogTransform {
    pub translation: Vec3,
    pub rotation: Quat,
}

impl CatalogTransform {
    pub const fn new(translation: Vec3, rotation: Quat) -> Self {
        Self {
            translation,
            rotation,
        }
    }

    pub const fn identity() -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY)
    }

    pub fn to_transform(self) -> Transform {
        Transform {
            translation: self.translation,
            rotation: self.rotation,
            scale: Vec3::ONE,
        }
    }

    pub fn forward(self) -> Vec3 {
        self.rotation * Vec3::NEG_Z
    }
}

impl From<CatalogTransform> for Transform {
    fn from(value: CatalogTransform) -> Self {
        value.to_transform()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipGeometry {
    pub role: ShipRole,
    /// Selects deterministic role-detail arrangements within a class.
    pub variant: u8,
    pub length: f32,
    pub body_width: f32,
    pub body_height: f32,
    pub nose_length: f32,
    pub wing_span: f32,
    pub wing_chord: f32,
    pub wing_sweep_radians: f32,
    pub tail_height: f32,
    pub engine_count: u8,
    pub engine_radius: f32,
    pub engine_length: f32,
    pub detail_count: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponGeometry {
    pub family: WeaponFamily,
    pub size: WeaponSize,
    pub housing: WeaponHousing,
    /// Full body dimensions in X/Y/Z world units.
    pub body_dimensions: Vec3,
    pub barrel_length: f32,
    pub barrel_radius: f32,
    /// Number of family-specific low-poly details (for example launch tubes,
    /// emitter prongs, or armor fins), not a gameplay ammunition count.
    pub detail_count: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GeometryParameters {
    Ship(ShipGeometry),
    Weapon(WeaponGeometry),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HardpointCounts {
    pub fixed: usize,
    pub turret: usize,
    pub missile: usize,
    pub utility: usize,
    /// Physical universal external slots. Wechselwerk uses this instead of
    /// duplicating its four slots into separate fixed and turret markers.
    pub external: usize,
}

impl HardpointCounts {
    pub const fn new(
        fixed: usize,
        turret: usize,
        missile: usize,
        utility: usize,
        external: usize,
    ) -> Self {
        Self {
            fixed,
            turret,
            missile,
            utility,
            external,
        }
    }

    pub const fn ftmu(fixed: usize, turret: usize, missile: usize, utility: usize) -> Self {
        Self::new(fixed, turret, missile, utility, 0)
    }

    pub const fn total(self) -> usize {
        self.fixed + self.turret + self.missile + self.utility + self.external
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardpointConfiguration {
    pub id: &'static str,
    pub counts: HardpointCounts,
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipClassMetadata {
    pub id: &'static str,
    pub display_name: &'static str,
    pub physical_counts: HardpointCounts,
    /// Normally one `default` row. Wechselwerk has `fixed` and `rotating`
    /// alternatives over the same four physical external markers.
    pub configurations: Vec<HardpointConfiguration>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HardpointMetadata {
    /// Globally stable within the catalog. Catalog-proposal IDs include the ship ID.
    pub id: String,
    pub kind: HardpointKind,
    pub local_position: Vec3,
    pub local_direction: Vec3,
    pub transform_source: HardpointTransformSource,
    /// Exact simulation source definition where explicitly referenced. Catalog-proposal
    /// entries have none; the Schuerfer concept is the documented exception for its four
    /// hardpoint transforms only and remains non-installable Concept viewer content.
    pub simulation_definition: Option<&'static HardpointDefinition>,
    /// Alternative interpretations of a physical external slot. Currently
    /// `[Fixed, Turret]` for each Wechselwerk marker and empty otherwise.
    pub alternative_kinds: &'static [HardpointKind],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponModelMetadata {
    /// Existing simulation weapon identity, if one is documented. `None`
    /// means that this is only a concept model with no gameplay definition.
    pub simulation_weapon_id: Option<&'static str>,
    pub compatible_hardpoint: HardpointKind,
    pub defense: bool,
    /// Frame at which this independent weapon model attaches to a future
    /// hardpoint mount. Geometry is parented below this frame.
    pub mount: CatalogTransform,
    /// Canonical local muzzle frame below the mount. Its forward is always
    /// `-Z`; multi-barrel concept geometry uses this as its center reference.
    pub muzzle: CatalogTransform,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMetadata {
    /// Exact document/code locations covered by this entry.
    pub reference: String,
    /// Status limits, source ambiguity, or proposal boundaries.
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelCatalogEntry {
    pub id: &'static str,
    pub display_name: &'static str,
    /// Stable lookup aliases. Aliases resolve to this canonical entry and do
    /// not create duplicate catalog rows or gameplay identities.
    pub aliases: &'static [&'static str],
    pub category: ModelCategory,
    pub status: ModelStatus,
    pub source: SourceMetadata,
    pub geometry: GeometryParameters,
    pub ship_class: Option<ShipClassMetadata>,
    /// Empty for weapons. Ship base models contain metadata/markers only;
    /// mounted weapon meshes are deliberately absent.
    pub hardpoints: Vec<HardpointMetadata>,
    pub weapon: Option<WeaponModelMetadata>,
}

impl ModelCatalogEntry {
    pub fn hardpoint_counts(&self) -> HardpointCounts {
        let mut counts = HardpointCounts::default();
        for hardpoint in &self.hardpoints {
            match hardpoint.kind {
                HardpointKind::Fixed => counts.fixed += 1,
                HardpointKind::Turret => counts.turret += 1,
                HardpointKind::Missile => counts.missile += 1,
                HardpointKind::Utility => counts.utility += 1,
                HardpointKind::External => counts.external += 1,
            }
        }
        counts
    }

    pub const fn ship_geometry(&self) -> Option<&ShipGeometry> {
        match &self.geometry {
            GeometryParameters::Ship(geometry) => Some(geometry),
            GeometryParameters::Weapon(_) => None,
        }
    }

    pub const fn weapon_geometry(&self) -> Option<&WeaponGeometry> {
        match &self.geometry {
            GeometryParameters::Ship(_) => None,
            GeometryParameters::Weapon(geometry) => Some(geometry),
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct CatalogModelRoot {
    pub entry: &'static ModelCatalogEntry,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct CatalogHardpoint {
    pub definition: &'static HardpointMetadata,
}

/// Transform-only attachment frame below an independent weapon root.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CatalogWeaponMount;

/// Transform-only canonical muzzle frame below [`CatalogWeaponMount`].
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CatalogMuzzle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelCatalogError {
    UnknownModelId(String),
    NotCatalogRoot(Entity),
}

impl fmt::Display for ModelCatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownModelId(id) => write!(formatter, "unknown catalog model ID: {id}"),
            Self::NotCatalogRoot(entity) => {
                write!(formatter, "entity is not a catalog model root: {entity}")
            }
        }
    }
}

impl std::error::Error for ModelCatalogError {}

static CATALOG: OnceLock<Vec<ModelCatalogEntry>> = OnceLock::new();

/// List every canonical catalog entry in stable display order. Lookup aliases
/// are intentionally not duplicated in this slice.
pub fn catalog_entries() -> &'static [ModelCatalogEntry] {
    CATALOG.get_or_init(data::build_entries).as_slice()
}

/// Look up a canonical ID or any stable alias.
pub fn catalog_entry(id: &str) -> Option<&'static ModelCatalogEntry> {
    catalog_entries()
        .iter()
        .find(|entry| entry.id == id || entry.aliases.contains(&id))
}

/// Spawn a ship or independent weapon hierarchy and return its root entity.
///
/// The supplied transform is local to the root's future parent; no parent is
/// created automatically.
pub fn spawn_catalog_model(
    world: &mut World,
    id: &str,
    transform: Transform,
) -> Result<Entity, ModelCatalogError> {
    let entry =
        catalog_entry(id).ok_or_else(|| ModelCatalogError::UnknownModelId(id.to_owned()))?;
    Ok(spawn_entry(world, entry, transform))
}

fn spawn_entry(
    world: &mut World,
    entry: &'static ModelCatalogEntry,
    transform: Transform,
) -> Entity {
    let root = world
        .spawn((CatalogModelRoot { entry }, transform, Visibility::Visible))
        .id();
    for hardpoint in &entry.hardpoints {
        world.spawn((
            ChildOf(root),
            CatalogHardpoint {
                definition: hardpoint,
            },
            Transform::from_translation(hardpoint.local_position)
                .with_rotation(direction_rotation(hardpoint.local_direction)),
            Visibility::Visible,
        ));
    }
    if let Some(weapon) = entry.weapon {
        let mount = world
            .spawn((
                ChildOf(root),
                CatalogWeaponMount,
                weapon.mount.to_transform(),
                Visibility::Visible,
            ))
            .id();
        world.spawn((
            ChildOf(mount),
            CatalogMuzzle,
            weapon.muzzle.to_transform(),
            Visibility::Visible,
        ));
    }
    root
}

fn direction_rotation(direction: Vec3) -> Quat {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_arc(Vec3::NEG_Z, direction)
    }
}

/// Recursively despawn a catalog root and return the number of removed
/// entities, including the root. Unrelated entities are never accepted.
pub fn despawn_catalog_model(world: &mut World, root: Entity) -> Result<usize, ModelCatalogError> {
    if world.get::<CatalogModelRoot>(root).is_none() {
        return Err(ModelCatalogError::NotCatalogRoot(root));
    }
    let count = hierarchy_entities(world, root).len();
    // Bevy's `Children` relationship target uses `linked_spawn`, so this
    // recursively despawns the complete catalog hierarchy.
    world.despawn(root);
    Ok(count)
}

fn hierarchy_entities(world: &World, root: Entity) -> Vec<Entity> {
    fn visit(world: &World, entity: Entity, output: &mut Vec<Entity>) {
        output.push(entity);
        if let Some(children) = world.get::<Children>(entity) {
            for child in children.iter() {
                visit(world, child, output);
            }
        }
    }

    let mut output = Vec::new();
    visit(world, root, &mut output);
    output
}
