use bevy_math::Vec3;
use navpoint_simulation::{
    ALLOY_PRODUCTION_RECIPE, CARGO_CLASSES, HardpointDefinition, MODULE_DEFINITIONS,
    ModuleDefinition, ModuleSlot, ProductionRecipe, SHIP_CLASSES, STATION_DEFENSE_HARDPOINT,
    ShipClassDefinition,
};
use rusqlite::{Row, types::ValueRef};

use crate::{PersistenceError, Result};

pub(crate) fn f32_blob(value: f32) -> Vec<u8> {
    value.to_bits().to_le_bytes().to_vec()
}

pub(crate) fn vec3_blobs(value: Vec3) -> [Vec<u8>; 3] {
    [f32_blob(value.x), f32_blob(value.y), f32_blob(value.z)]
}

pub(crate) fn decode_f32(bytes: &[u8]) -> Result<f32> {
    let bits: [u8; 4] = bytes.try_into().map_err(|_| {
        PersistenceError::InvalidState(format!("f32 BLOB has {} bytes instead of 4", bytes.len()))
    })?;
    Ok(f32::from_bits(u32::from_le_bytes(bits)))
}

pub(crate) fn read_f32_column(row: &Row<'_>, name: &str) -> Result<f32> {
    match row.get_ref(name)? {
        ValueRef::Blob(bytes) => decode_f32(bytes),
        ValueRef::Null => Err(PersistenceError::InvalidState(format!(
            "column {name} is unexpectedly NULL"
        ))),
        other => Err(PersistenceError::InvalidState(format!(
            "column {name} expected f32 BLOB, got {other:?}"
        ))),
    }
}

pub(crate) fn read_optional_f32_column(row: &Row<'_>, name: &str) -> Result<Option<f32>> {
    if matches!(row.get_ref(name)?, ValueRef::Null) {
        return Ok(None);
    }
    read_f32_column(row, name).map(Some)
}

pub(crate) fn read_blob_column(row: &Row<'_>, name: &str) -> Result<Vec<u8>> {
    row.get::<_, Vec<u8>>(name).map_err(PersistenceError::from)
}

pub(crate) fn read_string_array_column(row: &Row<'_>, name: &str) -> Result<Vec<String>> {
    decode_strings(&read_blob_column(row, name)?)
}

pub(crate) fn encode_strings<'a>(values: impl IntoIterator<Item = &'a str>) -> Vec<u8> {
    let mut output = Vec::new();
    for value in values {
        let bytes = value.as_bytes();
        output.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        output.extend_from_slice(bytes);
    }
    output
}

pub(crate) fn decode_strings(mut bytes: &[u8]) -> Result<Vec<String>> {
    let mut output = Vec::new();
    while !bytes.is_empty() {
        if bytes.len() < 4 {
            return Err(PersistenceError::InvalidState(
                "truncated string-array length".to_string(),
            ));
        }
        let length = u32::from_be_bytes(bytes[..4].try_into().map_err(|_| {
            PersistenceError::InvalidState("invalid string-array length".to_string())
        })?) as usize;
        bytes = &bytes[4..];
        if bytes.len() < length {
            return Err(PersistenceError::InvalidState(
                "truncated string-array value".to_string(),
            ));
        }
        let value = std::str::from_utf8(&bytes[..length])
            .map_err(|error| PersistenceError::InvalidState(error.to_string()))?;
        output.push(value.to_string());
        bytes = &bytes[length..];
    }
    Ok(output)
}

pub(crate) fn encode_u32_words(words: &[u32]) -> Vec<u8> {
    let mut output = Vec::with_capacity(words.len() * 4);
    for word in words {
        output.extend_from_slice(&word.to_le_bytes());
    }
    output
}

pub(crate) fn decode_u32_words(bytes: &[u8]) -> Result<Vec<u32>> {
    let (chunks, remainder) = bytes.as_chunks::<4>();
    if !remainder.is_empty() {
        return Err(PersistenceError::InvalidState(
            "RNG state-word BLOB is not divisible by four".to_string(),
        ));
    }
    Ok(chunks
        .iter()
        .map(|chunk| u32::from_le_bytes(*chunk))
        .collect())
}

pub(crate) fn u64_to_i64(value: u64, field: &str) -> Result<i64> {
    i64::try_from(value).map_err(|_| {
        PersistenceError::InvalidState(format!("{field} exceeds SQLite's signed integer range"))
    })
}

pub(crate) fn usize_to_i64(value: usize, field: &str) -> Result<i64> {
    i64::try_from(value).map_err(|_| {
        PersistenceError::InvalidState(format!("{field} exceeds SQLite's signed integer range"))
    })
}

pub(crate) fn i64_to_u64(value: i64, field: &str) -> Result<u64> {
    u64::try_from(value)
        .map_err(|_| PersistenceError::InvalidState(format!("{field} is negative or invalid")))
}

pub(crate) fn i64_to_usize(value: i64, field: &str) -> Result<usize> {
    usize::try_from(value)
        .map_err(|_| PersistenceError::InvalidState(format!("{field} is negative or invalid")))
}

pub(crate) fn module_definition(id: &str) -> Result<&'static ModuleDefinition> {
    MODULE_DEFINITIONS
        .iter()
        .copied()
        .find(|definition| definition.id == id)
        .ok_or_else(|| PersistenceError::UnknownContentId(id.to_string()))
}

pub(crate) fn cargo_class(id: &str) -> Result<&'static navpoint_simulation::CargoClassDefinition> {
    CARGO_CLASSES
        .iter()
        .copied()
        .find(|definition| definition.id == id)
        .ok_or_else(|| PersistenceError::UnknownContentId(id.to_string()))
}

pub(crate) fn ship_class(id: &str) -> Result<&'static ShipClassDefinition> {
    SHIP_CLASSES
        .iter()
        .copied()
        .find(|definition| definition.id.as_str() == id)
        .ok_or_else(|| PersistenceError::UnknownContentId(id.to_string()))
}

pub(crate) fn recipe(id: &str) -> Result<&'static ProductionRecipe> {
    (id == ALLOY_PRODUCTION_RECIPE.id)
        .then_some(&ALLOY_PRODUCTION_RECIPE)
        .ok_or_else(|| PersistenceError::UnknownContentId(id.to_string()))
}

pub(crate) fn hardpoint_definition(id: &str) -> Result<&'static HardpointDefinition> {
    SHIP_CLASSES
        .iter()
        .flat_map(|class| class.hardpoint_definitions.iter())
        .chain(std::iter::once(&STATION_DEFENSE_HARDPOINT))
        .find(|definition| definition.id == id)
        .ok_or_else(|| PersistenceError::UnknownContentId(id.to_string()))
}

pub(crate) fn slot_for_module(
    class: &ShipClassDefinition,
    slot: ModuleSlot,
) -> Result<(&'static str, &'static str, usize)> {
    match slot {
        ModuleSlot::Internal(index) => class
            .internal_slots
            .get(index)
            .map(|slot| (slot.id, "internal", index))
            .ok_or_else(|| PersistenceError::InvalidState("invalid internal slot".to_string())),
        ModuleSlot::Hardpoint(index) => class
            .hardpoint_definitions
            .get(index)
            .map(|slot| (slot.id, "hardpoint", index))
            .ok_or_else(|| PersistenceError::InvalidState("invalid hardpoint slot".to_string())),
    }
}

pub(crate) fn module_slot_from_ref(
    class: &ShipClassDefinition,
    slot_id: &str,
    slot_kind: &str,
    slot_ordinal: usize,
) -> Result<ModuleSlot> {
    match slot_kind {
        "internal" => {
            let slot = class.internal_slots.get(slot_ordinal).ok_or_else(|| {
                PersistenceError::InvalidState("invalid internal slot".to_string())
            })?;
            if slot.id != slot_id {
                return Err(PersistenceError::InvalidState(format!(
                    "slot ID/ordinal mismatch for {slot_id}"
                )));
            }
            Ok(ModuleSlot::Internal(slot_ordinal))
        }
        "hardpoint" => {
            let slot = class
                .hardpoint_definitions
                .get(slot_ordinal)
                .ok_or_else(|| PersistenceError::InvalidState("invalid hardpoint".to_string()))?;
            if slot.id != slot_id {
                return Err(PersistenceError::InvalidState(format!(
                    "slot ID/ordinal mismatch for {slot_id}"
                )));
            }
            Ok(ModuleSlot::Hardpoint(slot_ordinal))
        }
        other => Err(PersistenceError::InvalidState(format!(
            "unknown slot kind {other}"
        ))),
    }
}
