"""Job-driven validation expectations shared by Blender builders and the validator.

This module deliberately has no bpy dependency. Asset IDs and categories are metadata;
all anchor, assembly, preview and budget expectations come from the job specification.
"""
from __future__ import annotations

import copy
import math
from pathlib import PurePosixPath
from typing import Any

from simulation import load_hardpoints

SCHEMA_VERSION = 1
LODS = ("LOD0", "LOD1", "LOD2")
FAMILIES = ("hardpoints", "mounts", "pivots", "muzzles", "anchors")
PROVENANCE_FIELDS = (
    "transform_source",
    "source_path",
    "source_symbol",
    "simulation_definition",
    "catalog_proposal",
)
EXTRA_FIELDS = frozenset((
    *PROVENANCE_FIELDS,
    "hardpoint_type",
    "local_direction",
    "local_rotation_quaternion_xyzw",
))
SCHEMA_ONLY_HARDPOINT_FIELDS = {
    "kind", "alternative_kinds", "socket", "required_extras", "debug",
}


class SchemaError(ValueError):
    """Raised when a job does not state complete, unambiguous expectations."""


def _mapping(value: Any, path: str) -> dict:
    if not isinstance(value, dict):
        raise SchemaError(f"{path} must be an object")
    return value


def _list(value: Any, path: str) -> list:
    if not isinstance(value, list):
        raise SchemaError(f"{path} must be an array")
    return value


def _string(value: Any, path: str) -> str:
    if not isinstance(value, str) or not value.strip():
        raise SchemaError(f"{path} must be a non-empty string")
    return value


def _number(value: Any, path: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        raise SchemaError(f"{path} must be a finite number")
    return float(value)


def _integer(value: Any, path: str, minimum: int = 0) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < minimum:
        raise SchemaError(f"{path} must be an integer >= {minimum}")
    return value


def _boolean(value: Any, path: str) -> bool:
    if not isinstance(value, bool):
        raise SchemaError(f"{path} must be boolean")
    return value


def _vector(value: Any, path: str, length: int = 3, unit: bool = False) -> list[float]:
    values = _list(value, path)
    if len(values) != length:
        raise SchemaError(f"{path} must contain {length} numbers")
    result = [_number(item, f"{path}[{index}]") for index, item in enumerate(values)]
    norm = math.sqrt(sum(item * item for item in result))
    if unit and not math.isclose(norm, 1.0, rel_tol=0.0, abs_tol=1e-6):
        raise SchemaError(f"{path} must be a unit vector, got norm {norm}")
    if length == 4 and norm <= 0.0:
        raise SchemaError(f"{path} must not be a zero quaternion")
    return result


def _quaternion(value: Any, path: str) -> list[float]:
    result = _vector(value, path, 4, unit=True)
    return result


def _relative_path(value: Any, path: str) -> str:
    result = _string(value, path)
    pure = PurePosixPath(result)
    if pure.is_absolute() or ".." in pure.parts:
        raise SchemaError(f"{path} must be a repository-relative path without '..'")
    return result


def _parent(value: Any, path: str) -> str | None:
    if value is None:
        return None
    return _string(value, path)


def _unknown(spec: dict, allowed: set[str], path: str) -> None:
    unknown = sorted(set(spec) - allowed)
    if unknown:
        raise SchemaError(f"{path} has unknown fields: {unknown}")


def _required(spec: dict, key: str, path: str) -> Any:
    if key not in spec:
        raise SchemaError(f"{path}.{key} is required; refusing to guess")
    return spec[key]


def _unique_strings(values: Any, path: str, nonempty: bool = False) -> list[str]:
    items = _list(values, path)
    result = [_string(item, f"{path}[{index}]") for index, item in enumerate(items)]
    if nonempty and not result:
        raise SchemaError(f"{path} must not be empty")
    if len(result) != len(set(result)):
        raise SchemaError(f"{path} contains duplicates")
    return result


def quaternion_rotate(quaternion: list[float], vector: list[float]) -> list[float]:
    x, y, z, w = quaternion
    vx, vy, vz = vector
    # q * (v, 0) * conjugate(q), expanded to avoid a mathutils dependency.
    tx = 2.0 * (y * vz - z * vy)
    ty = 2.0 * (z * vx - x * vz)
    tz = 2.0 * (x * vy - y * vx)
    return [
        vx + w * tx + y * tz - z * ty,
        vy + w * ty + z * tx - x * tz,
        vz + w * tz + x * ty - y * tx,
    ]


def _direction_quaternion(direction: list[float], quaternion: list[float], path: str) -> None:
    rotated = quaternion_rotate(quaternion, [0.0, 0.0, -1.0])
    if any(not math.isclose(a, b, rel_tol=0.0, abs_tol=1e-5) for a, b in zip(rotated, direction)):
        raise SchemaError(f"{path} quaternion does not rotate canonical -Z to local_direction")


def role_matches(role: str, pattern: str) -> bool:
    if not isinstance(role, str):
        return False
    if pattern.endswith("*"):
        return role.startswith(pattern[:-1])
    return role == pattern


def role_in_family(role: Any, family: str) -> bool:
    if not isinstance(role, str):
        return False
    if family == "pivots":
        return role == "pivot" or role.startswith("pivot_")
    singular = {
        "hardpoints": "hardpoint",
        "mounts": "mount",
        "muzzles": "muzzle",
        "anchors": "anchor",
    }.get(family)
    return singular is not None and role == singular


def _properties(value: Any, path: str, required_keys: tuple[str, ...] = ()) -> dict:
    result = copy.deepcopy(_mapping(value, path))
    for key in required_keys:
        _string(_required(result, key, path), f"{path}.{key}")
    return result


def _frame_common(spec: dict, path: str) -> dict:
    return {
        "id": _string(_required(spec, "id", path), f"{path}.id"),
        "parent": _parent(_required(spec, "parent", path), f"{path}.parent"),
        "local_position": _vector(_required(spec, "local_position", path), f"{path}.local_position"),
        "local_rotation_quaternion_xyzw": _quaternion(
            _required(spec, "local_rotation_quaternion_xyzw", path),
            f"{path}.local_rotation_quaternion_xyzw",
        ),
    }


def _parse_mount(spec: dict, path: str) -> dict:
    _unknown(spec, {"id", "role", "parent", "local_position", "local_rotation_quaternion_xyzw", "local_direction", "properties"}, path)
    result = _frame_common(spec, path)
    role = _string(_required(spec, "role", path), f"{path}.role")
    if role != "mount":
        raise SchemaError(f"{path}.role must be 'mount'; use mount_type for the specific kind")
    result["role"] = role
    if "local_direction" in spec:
        result["local_direction"] = _vector(spec["local_direction"], f"{path}.local_direction", unit=True)
        _direction_quaternion(result["local_direction"], result["local_rotation_quaternion_xyzw"], path)
    result["properties"] = _properties(
        _required(spec, "properties", path), f"{path}.properties", ("mount_type", "transform_source")
    )
    return result


def _parse_anchor(spec: dict, path: str) -> dict:
    _unknown(spec, {"id", "role", "parent", "local_position", "local_rotation_quaternion_xyzw", "local_direction", "properties"}, path)
    result = _frame_common(spec, path)
    role = _string(_required(spec, "role", path), f"{path}.role")
    if role != "anchor":
        raise SchemaError(f"{path}.role must be 'anchor'; use anchor_type for the specific kind")
    result["role"] = role
    result["local_direction"] = _vector(_required(spec, "local_direction", path), f"{path}.local_direction", unit=True)
    _direction_quaternion(result["local_direction"], result["local_rotation_quaternion_xyzw"], path)
    result["properties"] = _properties(
        _required(spec, "properties", path), f"{path}.properties", ("anchor_type", "transform_source")
    )
    return result


def _parse_pivot(spec: dict, path: str) -> dict:
    allowed = {
        "id", "role", "parent", "local_position", "local_rotation_quaternion_xyzw",
        "axis", "min", "max", "rest", "source", "convention", "properties",
    }
    _unknown(spec, allowed, path)
    result = _frame_common(spec, path)
    role = _string(_required(spec, "role", path), f"{path}.role")
    if not role_in_family(role, "pivots"):
        raise SchemaError(f"{path}.role must be 'pivot' or start with 'pivot_'")
    result["role"] = role
    result["axis"] = _vector(_required(spec, "axis", path), f"{path}.axis", unit=True)
    result["min"] = _number(_required(spec, "min", path), f"{path}.min")
    result["max"] = _number(_required(spec, "max", path), f"{path}.max")
    result["rest"] = _number(_required(spec, "rest", path), f"{path}.rest")
    if not result["min"] <= result["rest"] <= result["max"]:
        raise SchemaError(f"{path} rest must lie within min/max")
    result["source"] = _string(_required(spec, "source", path), f"{path}.source")
    result["convention"] = _string(_required(spec, "convention", path), f"{path}.convention")
    if "properties" in spec:
        result["properties"] = _properties(spec["properties"], f"{path}.properties")
    return result


def _parse_muzzle(spec: dict, path: str) -> dict:
    allowed = {
        "id", "parent", "local_position", "local_rotation_quaternion_xyzw",
        "local_direction", "role", "transform_source", "properties",
    }
    _unknown(spec, allowed, path)
    result = _frame_common(spec, path)
    result["local_direction"] = _vector(_required(spec, "local_direction", path), f"{path}.local_direction", unit=True)
    _direction_quaternion(result["local_direction"], result["local_rotation_quaternion_xyzw"], path)
    result["role"] = _string(_required(spec, "role", path), f"{path}.role")
    result["transform_source"] = _string(_required(spec, "transform_source", path), f"{path}.transform_source")
    if "properties" in spec:
        result["properties"] = _properties(spec["properties"], f"{path}.properties")
    return result


def _parse_socket(value: Any, path: str) -> dict:
    spec = _mapping(value, path)
    allowed = {"required", "scope", "source_lod", "runtime_lods", "required_parts", "forbidden_parts"}
    _unknown(spec, allowed, path)
    required = _boolean(_required(spec, "required", path), f"{path}.required")
    result = {
        "required": required,
        "scope": _string(_required(spec, "scope", path), f"{path}.scope"),
        "source_lod": _string(_required(spec, "source_lod", path), f"{path}.source_lod"),
        "runtime_lods": _unique_strings(_required(spec, "runtime_lods", path), f"{path}.runtime_lods", nonempty=True),
        "required_parts": _unique_strings(_required(spec, "required_parts", path), f"{path}.required_parts", nonempty=required),
        "forbidden_parts": _unique_strings(_required(spec, "forbidden_parts", path), f"{path}.forbidden_parts"),
    }
    if result["source_lod"] not in LODS or any(lod not in LODS for lod in result["runtime_lods"]):
        raise SchemaError(f"{path} contains an invalid LOD")
    return result


def _check_required_extras(result: dict, path: str) -> None:
    required = result["required_extras"]
    unknown = sorted(set(required) - EXTRA_FIELDS)
    if unknown:
        raise SchemaError(f"{path}.required_extras has unknown fields: {unknown}")
    missing = [key for key in required if key not in result or result[key] is None]
    if missing:
        raise SchemaError(f"{path}.required_extras lacks declared values: {missing}")


def _parse_hardpoint_rule(spec: dict, path: str, mode: str) -> dict:
    common = {"id", "kind", "alternative_kinds", "local_rotation_quaternion_xyzw", "socket", "required_extras", "debug"}
    concept = {
        "local_position", "local_direction", "transform_source", "source_path",
        "source_symbol", "catalog_proposal", "hardpoint_type",
    }
    _unknown(spec, common | (concept if mode == "catalog_proposal" else set()), path)
    result = {
        "id": _string(_required(spec, "id", path), f"{path}.id"),
        "kind": _string(_required(spec, "kind", path), f"{path}.kind"),
        "alternative_kinds": _unique_strings(_required(spec, "alternative_kinds", path), f"{path}.alternative_kinds"),
        "local_rotation_quaternion_xyzw": _quaternion(
            _required(spec, "local_rotation_quaternion_xyzw", path),
            f"{path}.local_rotation_quaternion_xyzw",
        ),
        "socket": _parse_socket(_required(spec, "socket", path), f"{path}.socket"),
        "required_extras": _unique_strings(_required(spec, "required_extras", path), f"{path}.required_extras", nonempty=True),
    }
    allowed_kinds = [result["kind"], *result["alternative_kinds"]]
    if len(allowed_kinds) != len(set(allowed_kinds)):
        raise SchemaError(f"{path} kind/alternative_kinds contains duplicates")
    if "debug" in spec:
        debug = _mapping(spec["debug"], f"{path}.debug")
        _unknown(debug, {"label", "material"}, f"{path}.debug")
        result["debug"] = {
            "label": _string(_required(debug, "label", f"{path}.debug"), f"{path}.debug.label"),
            "material": _string(_required(debug, "material", f"{path}.debug"), f"{path}.debug.material"),
        }
    if mode == "simulation":
        if "transform_source" not in result["required_extras"] or "simulation_definition" not in result["required_extras"] or "source_path" not in result["required_extras"]:
            raise SchemaError(f"{path}.required_extras must prove transform_source, simulation_definition and source_path")
        return result
    result["local_position"] = _vector(_required(spec, "local_position", path), f"{path}.local_position")
    result["local_direction"] = _vector(_required(spec, "local_direction", path), f"{path}.local_direction", unit=True)
    _direction_quaternion(result["local_direction"], result["local_rotation_quaternion_xyzw"], path)
    transform_source = _string(_required(spec, "transform_source", path), f"{path}.transform_source")
    if transform_source != "catalog_proposal":
        raise SchemaError(f"{path}.transform_source must be 'catalog_proposal' for explicit concept hardpoints")
    result["transform_source"] = transform_source
    result["source_path"] = _relative_path(_required(spec, "source_path", path), f"{path}.source_path")
    result["catalog_proposal"] = _string(_required(spec, "catalog_proposal", path), f"{path}.catalog_proposal")
    if "source_symbol" in spec:
        result["source_symbol"] = _string(spec["source_symbol"], f"{path}.source_symbol")
    result["hardpoint_type"] = _string(spec.get("hardpoint_type", result["kind"]), f"{path}.hardpoint_type")
    if result["hardpoint_type"] not in allowed_kinds:
        raise SchemaError(f"{path}.hardpoint_type is outside kind/alternative_kinds")
    if "transform_source" not in result["required_extras"] or "catalog_proposal" not in result["required_extras"] or "source_path" not in result["required_extras"]:
        raise SchemaError(f"{path}.required_extras must prove transform_source, catalog_proposal and source_path")
    _check_required_extras(result, path)
    return result


def _resolve_hardpoints(job: dict, validation: dict, mode: str) -> list[dict]:
    rules = validation["hardpoint_rules"]
    if mode == "none":
        if rules or job.get("hardpoints"):
            raise SchemaError("validation.hardpoint_mode='none' requires empty hardpoint_rules and no job hardpoints")
        return []
    if mode == "simulation":
        simulation = _mapping(_required(job, "simulation", "job"), "job.simulation")
        _unknown(simulation, {"path", "hardpoints_symbol"}, "job.simulation")
        path = _relative_path(_required(simulation, "path", "job.simulation"), "job.simulation.path")
        symbol = _string(_required(simulation, "hardpoints_symbol", "job.simulation"), "job.simulation.hardpoints_symbol")
        definitions = load_hardpoints(path, symbol)
        parsed = [_parse_hardpoint_rule(rule, f"validation.hardpoint_rules[{index}]", mode) for index, rule in enumerate(rules)]
        if [rule["id"] for rule in parsed] != [definition["id"] for definition in definitions]:
            raise SchemaError("simulation hardpoint_rules must exactly match Rust count/order/IDs")
        result = []
        for index, (definition, rule) in enumerate(zip(definitions, parsed)):
            allowed = [rule["kind"], *rule["alternative_kinds"]]
            if definition["hardpoint_type"] not in allowed:
                raise SchemaError(f"{rule['id']}: job kind/alternative_kinds excludes Rust hardpoint_type")
            merged = copy.deepcopy(definition)
            merged.update(copy.deepcopy(rule))
            _check_required_extras(merged, f"validation.hardpoint_rules[{index}]")
            result.append(merged)
        return result
    if "hardpoints" not in job:
        raise SchemaError("catalog_proposal mode requires an explicit top-level job hardpoints array")
    definitions = _list(job["hardpoints"], "job.hardpoints")
    if rules:
        raise SchemaError("catalog_proposal mode uses job.hardpoints, not validation.hardpoint_rules")
    return [
        _parse_hardpoint_rule(definition, f"job.hardpoints[{index}]", mode)
        for index, definition in enumerate(definitions)
    ]


def _job_path(job: dict, path: str) -> Any:
    value: Any = job
    for part in path.split("."):
        if not isinstance(value, dict) or part not in value:
            raise SchemaError(f"assembly rule job path does not exist: {path}")
        value = value[part]
    return value


def _parse_assembly_rule(spec: dict, path: str, job: dict) -> dict:
    kind = _string(_required(spec, "type", path), f"{path}.type")
    if kind == "part_count":
        allowed = {"type", "lod", "include", "prefix", "suffix", "count"}
        _unknown(spec, allowed, path)
        lod = _string(_required(spec, "lod", path), f"{path}.lod")
        if lod not in LODS:
            raise SchemaError(f"{path}.lod is invalid")
        if not any(key in spec for key in ("include", "prefix", "suffix")):
            raise SchemaError(f"{path} needs include, prefix or suffix")
        result = {"type": kind, "lod": lod, "count": _integer(_required(spec, "count", path), f"{path}.count")}
        for key in ("include", "prefix", "suffix"):
            if key in spec:
                result[key] = _string(spec[key], f"{path}.{key}")
        return result
    if kind == "unique_muzzle_positions":
        _unknown(spec, {"type", "count"}, path)
        return {"type": kind, "count": _integer(_required(spec, "count", path), f"{path}.count", minimum=1)}
    if kind == "job_value":
        _unknown(spec, {"type", "path", "value"}, path)
        rule_path = _string(_required(spec, "path", path), f"{path}.path")
        _job_path(job, rule_path)
        return {"type": kind, "path": rule_path, "value": copy.deepcopy(_required(spec, "value", path))}
    raise SchemaError(f"{path}.type is unsupported: {kind}")


def load_expectations(job: dict) -> dict:
    """Parse and normalize all validation expectations; never infer them from asset ID/category."""
    job = _mapping(job, "job")
    _string(_required(job, "asset_id", "job"), "job.asset_id")
    _string(_required(job, "category", "job"), "job.category")
    validation = _mapping(_required(job, "validation", "job"), "job.validation")
    allowed = {
        "schema_version", "hardpoint_mode", "hardpoint_rules", "mounts", "pivots",
        "muzzles", "anchors", "forbidden_roles", "required_parts", "assembly_rules",
        "budget", "required_views", "debug_hardpoints",
    }
    _unknown(validation, allowed, "job.validation")
    version = _integer(_required(validation, "schema_version", "job.validation"), "job.validation.schema_version", minimum=1)
    if version != SCHEMA_VERSION:
        raise SchemaError(f"unsupported validation schema_version {version}")
    mode = _string(_required(validation, "hardpoint_mode", "job.validation"), "job.validation.hardpoint_mode")
    if mode not in ("simulation", "catalog_proposal", "none"):
        raise SchemaError("job.validation.hardpoint_mode must be simulation, catalog_proposal or none")
    for key in ("hardpoint_rules", "mounts", "pivots", "muzzles", "anchors", "forbidden_roles", "assembly_rules", "required_views"):
        _list(_required(validation, key, f"job.validation"), f"job.validation.{key}")
    hardpoints = _resolve_hardpoints(job, validation, mode)
    mounts = [_parse_mount(spec, f"job.validation.mounts[{index}]") for index, spec in enumerate(validation["mounts"])]
    pivots = [_parse_pivot(spec, f"job.validation.pivots[{index}]") for index, spec in enumerate(validation["pivots"])]
    muzzles = [_parse_muzzle(spec, f"job.validation.muzzles[{index}]") for index, spec in enumerate(validation["muzzles"])]
    anchors = [_parse_anchor(spec, f"job.validation.anchors[{index}]") for index, spec in enumerate(validation["anchors"])]
    ids = [item["id"] for item in (*hardpoints, *mounts, *pivots, *muzzles, *anchors)]
    if len(ids) != len(set(ids)):
        raise SchemaError("all hardpoint/mount/pivot/muzzle/anchor IDs must be globally unique within a job")
    forbidden_roles = _unique_strings(validation["forbidden_roles"], "job.validation.forbidden_roles")
    for pattern in forbidden_roles:
        if "*" in pattern[:-1]:
            raise SchemaError(f"unsupported role wildcard: {pattern}")
    required_parts = _mapping(_required(validation, "required_parts", "job.validation"), "job.validation.required_parts")
    if set(required_parts) - set(LODS):
        raise SchemaError("job.validation.required_parts contains an invalid LOD")
    normalized_parts = {
        lod: _unique_strings(required_parts[lod], f"job.validation.required_parts.{lod}")
        for lod in required_parts
    }
    if not any(normalized_parts.values()):
        raise SchemaError("job.validation.required_parts must declare at least one family-specific part")
    assembly_rules = [
        _parse_assembly_rule(spec, f"job.validation.assembly_rules[{index}]", job)
        for index, spec in enumerate(validation["assembly_rules"])
    ]
    budget = _mapping(_required(validation, "budget", "job.validation"), "job.validation.budget")
    _unknown(budget, {"lod0_triangles", "source"}, "job.validation.budget")
    limits = _list(_required(budget, "lod0_triangles", "job.validation.budget"), "job.validation.budget.lod0_triangles")
    if len(limits) != 2:
        raise SchemaError("job.validation.budget.lod0_triangles must contain [min,max]")
    minimum = _integer(limits[0], "job.validation.budget.lod0_triangles[0]", minimum=1)
    maximum = _integer(limits[1], "job.validation.budget.lod0_triangles[1]", minimum=1)
    if minimum > maximum:
        raise SchemaError("job.validation.budget.lod0_triangles min exceeds max")
    budget_source = _string(_required(budget, "source", "job.validation.budget"), "job.validation.budget.source")
    required_views = _unique_strings(validation["required_views"], "job.validation.required_views", nonempty=True)
    debug_hardpoints = None
    debug_labels: list[str] = []
    if "debug_hardpoints" in validation:
        debug = _mapping(validation["debug_hardpoints"], "job.validation.debug_hardpoints")
        _unknown(debug, {"direction"}, "job.validation.debug_hardpoints")
        debug_hardpoints = {"direction": _string(_required(debug, "direction", "job.validation.debug_hardpoints"), "job.validation.debug_hardpoints.direction")}
        if "debug_hardpoints" not in required_views:
            raise SchemaError("debug_hardpoints rules require the corresponding required_views entry")
    if "debug_hardpoints" in required_views:
        if debug_hardpoints is None or not hardpoints:
            raise SchemaError("debug_hardpoints view requires explicit rules and at least one hardpoint")
        for hardpoint in hardpoints:
            if "debug" not in hardpoint:
                raise SchemaError(f"{hardpoint['id']}: debug label/material required by debug_hardpoints view")
            debug_labels.append(hardpoint["debug"]["label"])
        if len(debug_labels) != len(set(debug_labels)):
            raise SchemaError("debug hardpoint labels must be unique")
    job_preview_views = {
        preview.get("view") for preview in job.get("previews", [])
        if isinstance(preview, dict)
    }
    if "debug_hardpoints" in job_preview_views and debug_hardpoints is None:
        raise SchemaError("a job debug_hardpoints preview requires validation.debug_hardpoints")
    return {
        "schema_version": version,
        "hardpoint_mode": mode,
        "hardpoints": hardpoints,
        "mounts": mounts,
        "pivots": pivots,
        "muzzles": muzzles,
        "anchors": anchors,
        "forbidden_roles": forbidden_roles,
        "required_parts": normalized_parts,
        "assembly_rules": assembly_rules,
        "budget": {"lod0_triangles": [minimum, maximum], "source": budget_source},
        "required_views": required_views,
        "debug_hardpoints": debug_hardpoints,
        "debug_hardpoint_labels": debug_labels,
    }


def merge_hardpoint_definition(job: dict, definition: dict) -> tuple[dict, dict]:
    """Merge a builder/Rust definition with its explicit job rule without false provenance."""
    expectations = load_expectations(job)
    hardpoint_id = _string(_required(definition, "id", "hardpoint"), "hardpoint.id")
    expected = next((item for item in expectations["hardpoints"] if item["id"] == hardpoint_id), None)
    if expected is None:
        raise SchemaError(f"hardpoint {hardpoint_id} is not declared by the job schema")
    merged = {
        key: copy.deepcopy(value)
        for key, value in definition.items()
        if key not in SCHEMA_ONLY_HARDPOINT_FIELDS
    }
    for key in ("local_position", "local_direction", "local_rotation_quaternion_xyzw", *PROVENANCE_FIELDS):
        if key not in expected:
            continue
        if key in merged and merged[key] != expected[key]:
            raise SchemaError(f"{hardpoint_id}: builder definition disagrees with job field {key}")
        merged[key] = copy.deepcopy(expected[key])
    actual_type = merged.get("hardpoint_type", expected["kind"])
    allowed = [expected["kind"], *expected["alternative_kinds"]]
    if actual_type not in allowed:
        raise SchemaError(f"{hardpoint_id}: hardpoint_type {actual_type} is outside job kind/alternative_kinds")
    if expectations["hardpoint_mode"] == "simulation" and actual_type != expected["hardpoint_type"]:
        raise SchemaError(f"{hardpoint_id}: simulation hardpoint_type differs from Rust")
    merged["hardpoint_type"] = actual_type
    merged["physical_socket_required"] = expected["socket"]["required"]
    if "debug" in expected:
        merged["debug_label"] = expected["debug"]["label"]
        merged["debug_material"] = expected["debug"]["material"]
    return merged, expected
