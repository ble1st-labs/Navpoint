mod read;
mod write;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bevy_ecs::prelude::{Entity, World};
use rusqlite::Connection;

use crate::build_costs::sync_build_costs;
use crate::catalog::sync_catalog;
use crate::content::{
    ContentManifest, SaveMetadata, initialize_content, validate_content_reference,
};
use crate::equipment::sync_equipment;
use crate::ids::StableIdRegistry;
use crate::reactors::sync_reactors;
use crate::schema::{SCHEMA_VERSION, migrate, runtime_checksum, validate_future_tables_empty};
use crate::ship_stats::sync_ship_stats;
use crate::snapshot::capture_m2_snapshot;
use crate::trade::sync_trade;
use crate::{DatabaseRole, PersistenceError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlitePaths {
    pub content: PathBuf,
    pub save: PathBuf,
    pub infrastructure: PathBuf,
}

impl SqlitePaths {
    pub fn new(
        content: impl Into<PathBuf>,
        save: impl Into<PathBuf>,
        infrastructure: impl Into<PathBuf>,
    ) -> Self {
        Self {
            content: content.into(),
            save: save.into(),
            infrastructure: infrastructure.into(),
        }
    }

    pub fn in_directory(directory: &Path, slot: &str) -> Result<Self> {
        crate::content::validate_identifier(slot, "slot")?;
        Ok(Self::new(
            directory.join("navpoint_content.sqlite"),
            directory.join(format!("navpoint_save_{slot}.sqlite")),
            directory.join("navpoint_game.sqlite"),
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveReceipt {
    pub save_id: String,
    pub tick: u64,
    pub schema_version: i64,
    pub content_hash: String,
    pub checksum: String,
}

#[derive(Debug)]
pub struct LoadedM2 {
    pub metadata: SaveMetadata,
    pub checksum: String,
    pub entities: BTreeMap<String, Entity>,
}

pub struct SqlitePersistence {
    paths: SqlitePaths,
    content: Connection,
    save: Connection,
    _infrastructure: Connection,
    manifest: ContentManifest,
}

impl SqlitePersistence {
    pub fn open(paths: SqlitePaths) -> Result<Self> {
        let mut content = Connection::open(&paths.content)?;
        let mut save = Connection::open(&paths.save)?;
        let mut infrastructure = Connection::open(&paths.infrastructure)?;
        migrate(&mut content, DatabaseRole::Content)?;
        migrate(&mut save, DatabaseRole::Save)?;
        migrate(&mut infrastructure, DatabaseRole::Infrastructure)?;
        let manifest = initialize_content(&mut content, &mut infrastructure)?;
        sync_ship_stats(&mut content)?;
        sync_build_costs(&mut content)?;
        sync_reactors(&mut content)?;
        sync_equipment(&mut content)?;
        sync_catalog(&mut content)?;
        sync_trade(&mut content)?;
        Ok(Self {
            paths,
            content,
            save,
            _infrastructure: infrastructure,
            manifest,
        })
    }

    pub fn paths(&self) -> &SqlitePaths {
        &self.paths
    }

    pub fn content_manifest(&self) -> &ContentManifest {
        &self.manifest
    }

    pub fn save_m2(
        &mut self,
        world: &World,
        ids: &StableIdRegistry,
        metadata: &SaveMetadata,
    ) -> Result<SaveReceipt> {
        let snapshot = capture_m2_snapshot(world, ids, metadata)?;
        validate_content_reference(&self.content, &snapshot.metadata)?;
        validate_future_tables_empty(&self.save, DatabaseRole::Save)?;
        ensure_compatible_save(&self.save, &snapshot.metadata.save_id)?;

        let manifest = self.manifest.clone();
        let transaction = self.save.transaction()?;
        write::clear_runtime(&transaction)?;
        write::write_snapshot(&transaction, &snapshot, &manifest)?;
        let (roundtrip, _) = read::read_snapshot(&self.content, &transaction)?;
        if roundtrip != snapshot {
            return Err(PersistenceError::RoundtripMismatch(
                "SQL write/read snapshot differs before commit".to_string(),
            ));
        }
        let checksum = runtime_checksum(&transaction)?;
        transaction.execute(
            "UPDATE save_meta SET checksum = ?1 WHERE save_id = ?2",
            rusqlite::params![checksum, snapshot.metadata.save_id],
        )?;
        transaction.commit()?;
        Ok(SaveReceipt {
            save_id: snapshot.metadata.save_id.clone(),
            tick: snapshot.metadata.tick,
            schema_version: SCHEMA_VERSION,
            content_hash: snapshot.metadata.content.content_hash.clone(),
            checksum,
        })
    }

    pub fn load_m2(&mut self, world: &mut World, ids: &mut StableIdRegistry) -> Result<LoadedM2> {
        if crate::has_user_entities(world) || !ids.is_empty() {
            return Err(PersistenceError::InvalidState(
                "M2 load requires a fresh target World and StableIdRegistry".to_string(),
            ));
        }
        validate_future_tables_empty(&self.save, DatabaseRole::Save)?;
        let (mut snapshot, stored_checksum) = read::read_snapshot(&self.content, &self.save)?;
        let actual_checksum = runtime_checksum(&self.save)?;
        if stored_checksum != actual_checksum {
            return Err(PersistenceError::ChecksumMismatch {
                expected: stored_checksum,
                actual: actual_checksum,
            });
        }

        // The rows were checked against what the save pins; from here on it
        // belongs to the content file that is open.
        snapshot.metadata.content = self.manifest.content_ref();
        snapshot.fill_missing_equipment()?;
        snapshot.fill_missing_hardpoints()?;
        let mut candidate = World::new();
        let mut candidate_ids = StableIdRegistry::new();
        crate::restore::restore_m2_snapshot(&mut candidate, &mut candidate_ids, &snapshot)?;
        let mut recaptured = capture_m2_snapshot(&candidate, &candidate_ids, &snapshot.metadata)?;
        if crate::revision::is_old(snapshot.rules_revision) {
            // Restoring brought the save to the current values.  That state
            // has to survive a second round, which checks it in full.
            snapshot = recaptured;
            candidate = World::new();
            candidate_ids = StableIdRegistry::new();
            crate::restore::restore_m2_snapshot(&mut candidate, &mut candidate_ids, &snapshot)?;
            recaptured = capture_m2_snapshot(&candidate, &candidate_ids, &snapshot.metadata)?;
        }
        if recaptured != snapshot {
            return Err(PersistenceError::RoundtripMismatch(
                "ECS restore/recapture snapshot differs after load".to_string(),
            ));
        }
        let entities = candidate_ids.entity_map();
        *world = candidate;
        *ids = candidate_ids;
        Ok(LoadedM2 {
            metadata: snapshot.metadata.clone(),
            checksum: actual_checksum,
            entities,
        })
    }
}

fn ensure_compatible_save(connection: &Connection, save_id: &str) -> Result<()> {
    let mut statement = connection.prepare("SELECT save_id FROM save_meta ORDER BY save_id")?;
    let existing = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if existing.len() > 1 || existing.first().is_some_and(|existing| existing != save_id) {
        return Err(PersistenceError::InvalidState(
            "one SQLite file may contain only the same single save slot".to_string(),
        ));
    }
    Ok(())
}
