//! SQLite-first persistence outside the Navpoint simulation boundary.
//!
//! The crate deliberately exposes repositories and checked snapshots, not SQL
//! connections.  It has no per-tick writer and no multiplayer runtime.

mod build_costs;
mod catalog;
mod codec;
mod combat;
mod command;
mod construction;
mod content;
mod equipment;
mod fleet_orders;
mod flights;
mod gas;
mod ids;
mod inactive;
mod industry;
mod installations;
mod moorings;
mod motion;
mod ordnance;
#[cfg(feature = "postgresql")]
mod postgres;
mod reactors;
mod restore;
mod revision;
mod schema;
mod shields;
mod ship_stats;
mod snapshot;
mod sqlite;
mod trade;

pub use content::{
    CommandMetadata, ContentManifest, ContentRef, M2_CONTENT_ID, M2_CONTENT_PACKAGE_ID,
    M2_CONTENT_VERSION, RngStreamState, SaveMetadata,
};
pub use ids::StableIdRegistry;
#[cfg(feature = "postgresql")]
pub use postgres::{PostgresAdapter, PostgresConfig, PostgresDatabaseRole};
pub use schema::{
    CONTENT_TABLES, IMPLEMENTED_CONTENT_TABLES, IMPLEMENTED_RUNTIME_TABLES, INFRASTRUCTURE_TABLES,
    MIGRATION_ID, SAVE_TABLES, SCHEMA_VERSION,
};
pub use snapshot::{M2Snapshot, capture_m2_snapshot};
pub use sqlite::{LoadedM2, SaveReceipt, SqlitePaths, SqlitePersistence};

pub type Result<T> = std::result::Result<T, PersistenceError>;

pub(crate) fn has_user_entities(world: &bevy_ecs::prelude::World) -> bool {
    world
        .iter_entities()
        .any(|entity| !entity.contains::<bevy_ecs::resource::IsResource>())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseRole {
    Content,
    Save,
    Infrastructure,
}

impl DatabaseRole {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Content => "content",
            Self::Save => "save",
            Self::Infrastructure => "infrastructure",
        }
    }
}

#[derive(Debug)]
pub enum PersistenceError {
    Sqlite(rusqlite::Error),
    #[cfg(feature = "postgresql")]
    Postgres(::postgres::Error),
    Io(std::io::Error),
    InvalidIdentifier(String),
    InvalidState(String),
    InvalidContentPackage(String),
    Migration(String),
    UnsupportedSchemaVersion(i64),
    MissingComponent(String),
    MissingStableId(String),
    DuplicateStableId(String),
    UnknownContentId(String),
    UnsupportedCommand(String),
    FutureTableNotEmpty(String),
    TransientStateNotDrained(&'static str),
    DerivedStateMismatch(String),
    RoundtripMismatch(String),
    ContentIdMismatch {
        expected: String,
        actual: String,
    },
    ContentVersionMismatch {
        expected: i64,
        actual: i64,
    },
    ContentHashMismatch {
        expected: String,
        actual: String,
    },
    ChecksumMismatch {
        expected: String,
        actual: String,
    },
}

impl core::fmt::Display for PersistenceError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Sqlite(error) => write!(formatter, "SQLite error: {error}"),
            #[cfg(feature = "postgresql")]
            Self::Postgres(error) => write!(formatter, "PostgreSQL error: {error}"),
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
            Self::InvalidIdentifier(message) => write!(formatter, "invalid identifier: {message}"),
            Self::InvalidState(message) => {
                write!(formatter, "invalid persistence state: {message}")
            }
            Self::InvalidContentPackage(message) => {
                write!(formatter, "invalid content package: {message}")
            }
            Self::Migration(message) => write!(formatter, "migration error: {message}"),
            Self::UnsupportedSchemaVersion(version) => {
                write!(formatter, "unsupported schema version {version}")
            }
            Self::MissingComponent(component) => {
                write!(
                    formatter,
                    "required ECS component/resource missing: {component}"
                )
            }
            Self::MissingStableId(id) => write!(formatter, "stable ID mapping missing: {id}"),
            Self::DuplicateStableId(id) => write!(formatter, "duplicate stable ID: {id}"),
            Self::UnknownContentId(id) => write!(formatter, "unknown pinned content ID: {id}"),
            Self::UnsupportedCommand(command) => {
                write!(formatter, "unsupported command or runtime value: {command}")
            }
            Self::FutureTableNotEmpty(table) => {
                write!(
                    formatter,
                    "future/unimplemented table is not empty: {table}"
                )
            }
            Self::TransientStateNotDrained(stream) => {
                write!(
                    formatter,
                    "transient stream must be drained before saving: {stream}"
                )
            }
            Self::DerivedStateMismatch(state) => {
                write!(formatter, "derived state validation failed: {state}")
            }
            Self::RoundtripMismatch(message) => write!(formatter, "roundtrip mismatch: {message}"),
            Self::ContentIdMismatch { expected, actual } => write!(
                formatter,
                "content ID mismatch: expected {expected}, found {actual}"
            ),
            Self::ContentVersionMismatch { expected, actual } => write!(
                formatter,
                "content version mismatch: expected {expected}, found {actual}"
            ),
            Self::ContentHashMismatch { expected, actual } => write!(
                formatter,
                "content hash mismatch: expected {expected}, found {actual}"
            ),
            Self::ChecksumMismatch { expected, actual } => write!(
                formatter,
                "checksum mismatch: expected {expected}, found {actual}"
            ),
        }
    }
}

impl std::error::Error for PersistenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            #[cfg(feature = "postgresql")]
            Self::Postgres(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for PersistenceError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

#[cfg(feature = "postgresql")]
impl From<::postgres::Error> for PersistenceError {
    fn from(error: ::postgres::Error) -> Self {
        Self::Postgres(error)
    }
}

impl From<std::io::Error> for PersistenceError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
