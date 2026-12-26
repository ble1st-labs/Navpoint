use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy_ecs::prelude::Entity;

use crate::content::validate_identifier;
use crate::{PersistenceError, Result};

/// Runtime-only correspondence between Bevy/local indices and durable text
/// IDs.  Entity bits and per-inventory `u64` values are never used as SQL FKs.
#[derive(Debug, Default)]
pub struct StableIdRegistry {
    entity_ids: HashMap<Entity, String>,
    entities: BTreeMap<String, Entity>,
    ship_module_ids: HashMap<(Entity, u64), String>,
    ship_module_locals: HashMap<(Entity, String), u64>,
    station_module_ids: HashMap<(Entity, u64), String>,
    station_module_locals: HashMap<(Entity, String), u64>,
    module_ids: BTreeSet<String>,
}

impl StableIdRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_entity(&mut self, entity: Entity, stable_id: impl Into<String>) -> Result<()> {
        let stable_id = stable_id.into();
        validate_identifier(&stable_id, "entity_id")?;
        if let Some(existing) = self.entity_ids.get(&entity) {
            if existing == &stable_id {
                return Ok(());
            }
            return Err(PersistenceError::DuplicateStableId(format!(
                "entity already has ID {existing}"
            )));
        }
        if self.entities.contains_key(&stable_id) {
            return Err(PersistenceError::DuplicateStableId(stable_id));
        }
        self.entity_ids.insert(entity, stable_id.clone());
        self.entities.insert(stable_id, entity);
        Ok(())
    }

    pub fn register_ship_module(
        &mut self,
        ship: Entity,
        local_id: u64,
        stable_id: impl Into<String>,
    ) -> Result<()> {
        self.register_module(ModuleOwner::Ship, ship, local_id, stable_id.into())
    }

    pub fn register_station_module(
        &mut self,
        station: Entity,
        local_id: u64,
        stable_id: impl Into<String>,
    ) -> Result<()> {
        self.register_module(ModuleOwner::Station, station, local_id, stable_id.into())
    }

    fn register_module(
        &mut self,
        kind: ModuleOwner,
        owner: Entity,
        local_id: u64,
        stable_id: String,
    ) -> Result<()> {
        validate_identifier(&stable_id, "module_instance_id")?;
        if local_id == 0 {
            return Err(PersistenceError::InvalidIdentifier(
                "local module ID must be nonzero".to_string(),
            ));
        }
        if self.module_ids.contains(&stable_id) {
            return Err(PersistenceError::DuplicateStableId(stable_id));
        }
        match kind {
            ModuleOwner::Ship => {
                ensure_local_mapping_is_free(
                    &self.ship_module_ids,
                    &self.ship_module_locals,
                    owner,
                    local_id,
                    &stable_id,
                )?;
                self.ship_module_ids
                    .insert((owner, local_id), stable_id.clone());
                self.ship_module_locals
                    .insert((owner, stable_id.clone()), local_id);
            }
            ModuleOwner::Station => {
                ensure_local_mapping_is_free(
                    &self.station_module_ids,
                    &self.station_module_locals,
                    owner,
                    local_id,
                    &stable_id,
                )?;
                self.station_module_ids
                    .insert((owner, local_id), stable_id.clone());
                self.station_module_locals
                    .insert((owner, stable_id.clone()), local_id);
            }
        }
        self.module_ids.insert(stable_id);
        Ok(())
    }

    pub fn entity_id(&self, entity: Entity) -> Option<&str> {
        self.entity_ids.get(&entity).map(String::as_str)
    }

    pub fn entity(&self, stable_id: &str) -> Option<Entity> {
        self.entities.get(stable_id).copied()
    }

    pub fn ship_module_id(&self, ship: Entity, local_id: u64) -> Option<&str> {
        self.ship_module_ids
            .get(&(ship, local_id))
            .map(String::as_str)
    }

    pub fn ship_module_local(&self, ship: Entity, stable_id: &str) -> Option<u64> {
        self.ship_module_locals
            .get(&(ship, stable_id.to_string()))
            .copied()
    }

    pub fn station_module_id(&self, station: Entity, local_id: u64) -> Option<&str> {
        self.station_module_ids
            .get(&(station, local_id))
            .map(String::as_str)
    }

    pub fn station_module_local(&self, station: Entity, stable_id: &str) -> Option<u64> {
        self.station_module_locals
            .get(&(station, stable_id.to_string()))
            .copied()
    }

    pub fn entity_map(&self) -> BTreeMap<String, Entity> {
        self.entities.clone()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
            && self.ship_module_ids.is_empty()
            && self.station_module_ids.is_empty()
    }

    pub(crate) fn require_entity(&self, entity: Entity) -> Result<String> {
        self.entity_id(entity)
            .map(str::to_string)
            .ok_or_else(|| PersistenceError::MissingStableId(format!("entity {entity:?}")))
    }

    pub(crate) fn require_ship_module(&self, ship: Entity, local_id: u64) -> Result<String> {
        self.ship_module_id(ship, local_id)
            .map(str::to_string)
            .ok_or_else(|| {
                PersistenceError::MissingStableId(format!("module {local_id} on ship {ship:?}"))
            })
    }

    pub(crate) fn require_station_module(&self, station: Entity, local_id: u64) -> Result<String> {
        self.station_module_id(station, local_id)
            .map(str::to_string)
            .ok_or_else(|| {
                PersistenceError::MissingStableId(format!(
                    "module {local_id} on station {station:?}"
                ))
            })
    }
}

#[derive(Clone, Copy)]
enum ModuleOwner {
    Ship,
    Station,
}

fn ensure_local_mapping_is_free(
    ids: &HashMap<(Entity, u64), String>,
    locals: &HashMap<(Entity, String), u64>,
    owner: Entity,
    local_id: u64,
    stable_id: &str,
) -> Result<()> {
    if let Some(existing) = ids.get(&(owner, local_id)) {
        return Err(PersistenceError::DuplicateStableId(format!(
            "local module {local_id} already has ID {existing}"
        )));
    }
    if locals.contains_key(&(owner, stable_id.to_string())) {
        return Err(PersistenceError::DuplicateStableId(stable_id.to_string()));
    }
    Ok(())
}
