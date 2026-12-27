#!/usr/bin/env python3
"""Independent binary/manifest/source-report validator for Navpoint asset groups."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any, Iterable, Sequence

sys.dont_write_bytecode = True
SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from assembly_audit import assembly_fingerprint, evaluate_assembly_report
from job_schema import FAMILIES, SchemaError, load_expectations, role_in_family, role_matches
from simulation import REPO_ROOT

LODS = ("LOD0", "LOD1", "LOD2")
IDENTITY = ((1.0, 0.0, 0.0, 0.0), (0.0, 1.0, 0.0, 0.0), (0.0, 0.0, 1.0, 0.0), (0.0, 0.0, 0.0, 1.0))
COMPONENT = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
TYPE_COUNT = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
BINARY_SUFFIXES = {".blend", ".glb", ".gltf", ".png", ".jpg", ".jpeg", ".webp", ".pyc", ".pyo", ".apk", ".keystore", ".jks", ".wav", ".ogg", ".mp3"}


def read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, data):
    path.write_text(json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def relative(path: Path) -> str:
    return path.resolve().relative_to(REPO_ROOT).as_posix()


def close(first: float, second: float, tolerance=1e-4) -> bool:
    return math.isfinite(first) and math.isfinite(second) and abs(first - second) <= tolerance


def close_seq(first: Sequence[float], second: Sequence[float], tolerance=1e-4) -> bool:
    return len(first) == len(second) and all(close(a, b, tolerance) for a, b in zip(first, second))


def mat_mul(a, b):
    return tuple(tuple(sum(a[r][k] * b[k][c] for k in range(4)) for c in range(4)) for r in range(4))


def transform_point(matrix, point):
    return tuple(sum(matrix[r][c] * point[c] for c in range(3)) + matrix[r][3] for r in range(3))


def transform_direction(matrix, direction):
    return tuple(sum(matrix[r][c] * direction[c] for c in range(3)) for r in range(3))


def local_matrix(node: dict):
    if "matrix" in node:
        values = node["matrix"]
        if len(values) != 16 or not all(math.isfinite(v) for v in values):
            raise ValueError("Invalid node matrix")
        return tuple(tuple(values[c * 4 + r] for c in range(4)) for r in range(4))
    translation = node.get("translation", [0.0, 0.0, 0.0])
    rotation = node.get("rotation", [0.0, 0.0, 0.0, 1.0])
    scale = node.get("scale", [1.0, 1.0, 1.0])
    if len(translation) != 3 or len(rotation) != 4 or len(scale) != 3:
        raise ValueError("Invalid node TRS")
    if not all(math.isfinite(v) for v in (*translation, *rotation, *scale)):
        raise ValueError("Non-finite node TRS")
    norm = math.sqrt(sum(v * v for v in rotation))
    if norm <= 0.0:
        raise ValueError("Zero quaternion")
    x, y, z, w = (v / norm for v in rotation)
    rotation_matrix = (
        (1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)),
        (2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)),
        (2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)),
    )
    result = []
    for row in range(4):
        values = []
        for column in range(4):
            if row < 3 and column < 3:
                values.append(rotation_matrix[row][column] * scale[column])
            elif column == 3:
                values.append(translation[row] if row < 3 else 1.0)
            else:
                values.append(0.0)
        result.append(tuple(values))
    return tuple(result)


class GLB:
    def __init__(self, path: Path):
        self.path = path
        data = path.read_bytes()
        if len(data) < 20:
            raise ValueError("GLB too short")
        magic, version, total = struct.unpack_from("<4sII", data, 0)
        if magic != b"glTF" or version != 2 or total != len(data):
            raise ValueError("Invalid GLB header")
        self.doc = None
        self.binary = b""
        offset = 12
        while offset < len(data):
            length, kind = struct.unpack_from("<I4s", data, offset)
            offset += 8
            if offset + length > len(data):
                raise ValueError("GLB chunk exceeds file")
            chunk = data[offset : offset + length]
            offset += length
            if kind == b"JSON":
                self.doc = json.loads(chunk.rstrip(b" \t\r\n\0").decode("utf-8"))
            elif kind == b"BIN\0":
                self.binary = chunk
        if self.doc is None:
            raise ValueError("GLB has no JSON chunk")
        self.nodes = self.doc.get("nodes", [])
        self.parents = {}
        for parent, node in enumerate(self.nodes):
            for child in node.get("children", []):
                if child in self.parents:
                    raise ValueError("Node has multiple parents")
                self.parents[child] = parent
        self.worlds = {}
        visiting = set()

        def visit(index: int, parent_matrix):
            if index in visiting:
                raise ValueError("Node hierarchy cycle")
            if index in self.worlds:
                return
            visiting.add(index)
            world = mat_mul(parent_matrix, local_matrix(self.nodes[index]))
            self.worlds[index] = world
            visiting.remove(index)
            for child in self.nodes[index].get("children", []):
                visit(child, world)

        for index in range(len(self.nodes)):
            if index not in self.parents:
                visit(index, IDENTITY)
        if len(self.worlds) != len(self.nodes):
            raise ValueError("Not all nodes are reachable")
        self.issues = []
        self.mesh_reports = []
        self.triangles = 0
        self.bounds = None
        self._analyze_meshes()

    def accessor(self, index: int):
        accessors = self.doc.get("accessors", [])
        views = self.doc.get("bufferViews", [])
        accessor = accessors[index]
        if "sparse" in accessor or "bufferView" not in accessor:
            raise ValueError(f"Unsupported accessor {index}")
        view = views[accessor["bufferView"]]
        if view.get("buffer", 0) != 0:
            raise ValueError("Only the GLB binary buffer is supported")
        fmt, component_size = COMPONENT[accessor["componentType"]]
        count_per_element = TYPE_COUNT[accessor["type"]]
        element_size = component_size * count_per_element
        stride = view.get("byteStride", element_size)
        start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        count = accessor["count"]
        if stride < element_size or start < 0 or start + (count - 1) * stride + element_size > len(self.binary):
            raise ValueError(f"Accessor {index} exceeds binary buffer")
        if start + count * stride > view.get("byteOffset", 0) + view["byteLength"] + (stride - element_size):
            raise ValueError(f"Accessor {index} exceeds bufferView")
        values = []
        for item in range(count):
            values.append(struct.unpack_from("<" + fmt * count_per_element, self.binary, start + item * stride))
        for accessor_key in ("min", "max"):
            if accessor_key in accessor and not all(math.isfinite(v) for v in accessor[accessor_key]):
                raise ValueError(f"Non-finite accessor {accessor_key}")
        return values, accessor

    def _analyze_meshes(self):
        for node_index, node in enumerate(self.nodes):
            if "mesh" not in node:
                continue
            local = local_matrix(node)
            if any(not close(local[r][c], IDENTITY[r][c], 2e-5) for r in range(4) for c in range(4)):
                self.issues.append(f"Unapplied mesh-node transform: {node.get('name')}")
            mesh = self.doc["meshes"][node["mesh"]]
            node_triangles = 0
            node_min = [math.inf] * 3
            node_max = [-math.inf] * 3
            for primitive in mesh["primitives"]:
                if primitive.get("mode", 4) != 4:
                    self.issues.append(f"Non-triangle primitive in {node.get('name')}")
                    continue
                positions, position_accessor = self.accessor(primitive["attributes"]["POSITION"])
                if any(not math.isfinite(component) for position in positions for component in position):
                    raise ValueError(f"Non-finite POSITION in {node.get('name')}")
                if "NORMAL" in primitive["attributes"]:
                    normals, _ = self.accessor(primitive["attributes"]["NORMAL"])
                    if len(normals) != len(positions):
                        self.issues.append(f"Normal count mismatch in {node.get('name')}")
                    bad_normals = sum(1 for normal in normals if not all(math.isfinite(v) for v in normal) or not close(math.sqrt(sum(v * v for v in normal)), 1.0, 0.02))
                    if bad_normals:
                        self.issues.append(f"{bad_normals} invalid normals in {node.get('name')}")
                else:
                    self.issues.append(f"Missing normals in {node.get('name')}")
                local_min = [min(position[axis] for position in positions) for axis in range(3)]
                local_max = [max(position[axis] for position in positions) for axis in range(3)]
                if "min" in position_accessor and not close_seq(position_accessor["min"], local_min, 2e-4):
                    self.issues.append(f"POSITION min mismatch in {node.get('name')}")
                if "max" in position_accessor and not close_seq(position_accessor["max"], local_max, 2e-4):
                    self.issues.append(f"POSITION max mismatch in {node.get('name')}")
                world_positions = [transform_point(self.worlds[node_index], position) for position in positions]
                for point in world_positions:
                    for axis in range(3):
                        node_min[axis] = min(node_min[axis], point[axis])
                        node_max[axis] = max(node_max[axis], point[axis])
                if "indices" in primitive:
                    indices_raw, index_accessor = self.accessor(primitive["indices"])
                    indices = [item[0] for item in indices_raw]
                else:
                    indices = list(range(len(positions)))
                    index_accessor = {"count": len(indices)}
                if len(indices) % 3:
                    self.issues.append(f"Incomplete triangle in {node.get('name')}")
                if indices and (min(indices) < 0 or max(indices) >= len(positions)):
                    raise ValueError(f"Index out of range in {node.get('name')}")
                degenerate = 0
                for index in range(0, len(indices) - 2, 3):
                    a, b, c = (world_positions[indices[index + offset]] for offset in range(3))
                    ab = tuple(b[i] - a[i] for i in range(3))
                    ac = tuple(c[i] - a[i] for i in range(3))
                    cross = (ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2], ab[0] * ac[1] - ab[1] * ac[0])
                    if sum(value * value for value in cross) <= 1e-20:
                        degenerate += 1
                if degenerate:
                    self.issues.append(f"{degenerate} degenerate triangles in {node.get('name')}")
                node_triangles += len(indices) // 3
            report = {
                "node": node_index,
                "name": node.get("name", ""),
                "role": node.get("extras", {}).get("navpoint_role"),
                "triangles": node_triangles,
                "bounds": {"min": node_min, "max": node_max},
            }
            self.mesh_reports.append(report)
            self.triangles += node_triangles
            if self.bounds is None:
                self.bounds = {"min": node_min.copy(), "max": node_max.copy()}
            else:
                for axis in range(3):
                    self.bounds["min"][axis] = min(self.bounds["min"][axis], node_min[axis])
                    self.bounds["max"][axis] = max(self.bounds["max"][axis], node_max[axis])

    def named(self, name: str):
        return [index for index, node in enumerate(self.nodes) if node.get("name") == name]

    def roles(self, role: str):
        return [index for index, node in enumerate(self.nodes) if node.get("extras", {}).get("navpoint_role") == role]

    def ancestor_names(self, index: int):
        result = []
        while index in self.parents:
            index = self.parents[index]
            result.append(self.nodes[index].get("name", ""))
        return result


class Checks:
    def __init__(self):
        self.errors = []
        self.warnings = []
        self.passed = []

    def check(self, condition: bool, label: str):
        (self.passed if condition else self.errors).append(label)
        return condition

    def warn(self, condition: bool, label: str):
        if condition:
            self.passed.append(label)
        else:
            self.warnings.append(label)


def validate_png(path: Path, entry: dict, checks: Checks, label: str):
    if not checks.check(path.is_file(), f"{label}: PNG exists"):
        return
    data = path.read_bytes()
    checks.check(data[:8] == b"\x89PNG\r\n\x1a\n" and data[12:16] == b"IHDR", f"{label}: PNG signature/IHDR")
    if len(data) >= 33:
        width, height, depth, color = struct.unpack(">IIBB", data[16:26])
        checks.check((width, height) == (entry["width"], entry["height"]), f"{label}: PNG dimensions match manifest")
        checks.check(depth == 8 and color == 2, f"{label}: optimized 8-bit RGB PNG without alpha")
    checks.check(sha256(path) == entry["sha256"] and path.stat().st_size == entry["bytes"], f"{label}: PNG SHA-256 and byte size")
    checks.warn(path.stat().st_size < 1024 * 1024, f"{label}: PNG below 1 MiB review size")


def validate_assembly_audit(asset: dict, source_report: dict, checks: Checks, label: str) -> None:
    manifest_report = asset.get("assembly_audit")
    reopened_report = source_report.get("assembly_audit")
    if asset.get("category") != "ship":
        if manifest_report is not None:
            checks.check(manifest_report.get("status") == "not_applicable", f"{label}: non-ship assembly audit scope")
        return
    checks.check(isinstance(manifest_report, dict) and isinstance(reopened_report, dict), f"{label}: build and reopen assembly reports exist")
    if not isinstance(manifest_report, dict) or not isinstance(reopened_report, dict):
        return
    for name, report in (("manifest", manifest_report), ("reopen", reopened_report)):
        errors = evaluate_assembly_report(report)
        checks.check(not errors, f"{label}: {name} assembly report recomputation: {errors[:4]}")
    checks.check(assembly_fingerprint(manifest_report) == assembly_fingerprint(reopened_report), f"{label}: build/reopen assembly fingerprints match")
    for lod in LODS:
        checks.check(
            manifest_report.get("lods", {}).get(lod, {}).get("visible_parts")
            == source_report.get("visible_parts", {}).get(lod)
            == reopened_report.get("lods", {}).get(lod, {}).get("visible_parts"),
            f"{label}/{lod}: assembly visible-part count matches persistent source",
        )


def validate_capsule_states(asset: dict, expectations: dict, source_report: dict, checks: Checks, label: str) -> None:
    review = expectations.get("capsule_review")
    closed_review = expectations.get("closed_assembly_review", False)
    manifest = asset.get("capsule_states")
    reopened = source_report.get("capsule_states")
    if review is None and not closed_review:
        checks.check(manifest is None and reopened is None, f"{label}: no undeclared capsule-state audit")
        return
    checks.check(
        isinstance(manifest, dict) and isinstance(reopened, dict)
        and manifest.get("status") == "passed" and reopened.get("status") == "passed",
        f"{label}: build and persistent capsule-state audits passed",
    )
    if not isinstance(manifest, dict) or not isinstance(reopened, dict):
        return
    checks.check(
        manifest.get("runtime_mechanics_implemented") is False
        and reopened.get("runtime_mechanics_implemented") is False,
        f"{label}: capsule audit does not claim runtime mechanics",
    )
    if closed_review:
        for name, report in (("manifest", manifest.get("standalone")), ("reopen", reopened.get("standalone"))):
            checks.check(isinstance(report, dict) and not evaluate_assembly_report(report), f"{label}: {name} standalone closed-assembly report")
        if isinstance(manifest.get("standalone"), dict) and isinstance(reopened.get("standalone"), dict):
            checks.check(
                assembly_fingerprint(manifest["standalone"]) == assembly_fingerprint(reopened["standalone"]),
                f"{label}: standalone build/reopen assembly fingerprints match",
            )
        return

    for state in ("attached", "separated"):
        manifest_state = manifest.get(state)
        reopened_state = reopened.get(state)
        checks.check(
            isinstance(manifest_state, dict) and isinstance(reopened_state, dict)
            and not evaluate_assembly_report(manifest_state)
            and not evaluate_assembly_report(reopened_state),
            f"{label}/{state}: closed connected visible assembly in build and reopen",
        )
        if isinstance(manifest_state, dict) and isinstance(reopened_state, dict):
            checks.check(
                assembly_fingerprint(manifest_state) == assembly_fingerprint(reopened_state),
                f"{label}/{state}: build/reopen assembly fingerprints match",
            )
        checks.check(
            isinstance(manifest_state, dict)
            and manifest_state.get("runtime_export") == (state == "attached"),
            f"{label}/{state}: explicit runtime-export scope",
        )
    for state in ("attached", "separated"):
        for name, report in (("manifest", manifest.get("collision", {}).get(state)), ("reopen", reopened.get("collision", {}).get(state))):
            checks.check(
                isinstance(report, dict) and report.get("status") == "passed" and not report.get("errors"),
                f"{label}/{state}/{name}: closed collision bounds review",
            )
    for name, report in (("manifest", manifest.get("clearance")), ("reopen", reopened.get("clearance"))):
        checks.check(
            isinstance(report, dict) and report.get("status") == "passed"
            and not report.get("overlaps") and "discrete" in report.get("proof_limit", ""),
            f"{label}/{name}: explicitly limited sampled 3D clearance review",
        )
    required = review["required_separated_parts"]
    state_names = source_report.get("state_part_names", {}).get("separated", {})
    for lod in LODS:
        names = state_names.get(lod, [])
        for token in required:
            checks.check(any(token in name for name in names), f"{label}/separated/{lod}: required part {token}")


def validate_recess_audit(asset: dict, expectations: dict, source_report: dict, checks: Checks, label: str) -> None:
    specs = expectations.get("recesses", [])
    manifest_entries = asset.get("recess_audit")
    reopened = source_report.get("recess_audit", {})
    if not specs:
        checks.check(manifest_entries in (None, []) and reopened.get("status") == "not_applicable", f"{label}: no undeclared recess audit")
        return
    expected_ids = {spec["id"] for spec in specs}
    checks.check(isinstance(manifest_entries, list) and {entry.get("id") for entry in manifest_entries} == expected_ids, f"{label}: exact manifest recess IDs")
    checks.check(reopened.get("status") == "passed", f"{label}: persistent recess stack passed")
    if not isinstance(manifest_entries, list):
        return
    expected_checks = {f"{spec['id']}:{lod}" for spec in specs for lod in spec["lods"]}
    checks.check(set(reopened.get("checks", {})) == expected_checks, f"{label}: exact reopen recess/LOD checks")
    for spec in specs:
        entry = next((item for item in manifest_entries if item.get("id") == spec["id"]), None)
        if entry is None:
            continue
        checks.check(
            entry.get("hardpoint_id") == spec.get("hardpoint_id")
            and entry.get("anchor_id") == spec.get("anchor_id")
            and entry.get("mode") == "unapplied_exact_boolean_before_export_triangulate",
            f"{label}/{spec['id']}: frame and non-destructive mode",
        )
        checks.check(set(entry.get("lods", {})) == set(spec["lods"]), f"{label}/{spec['id']}: exact changed LOD set")
        for lod in spec["lods"]:
            lod_report = entry.get("lods", {}).get(lod, {})
            changed = lod_report.get("changed_targets", [])
            checks.check(bool(changed) and set(changed) <= set(lod_report.get("targets", [])), f"{label}/{spec['id']}/{lod}: cutter changed a declared target")
            reopened_check = reopened.get("checks", {}).get(f"{spec['id']}:{lod}", {})
            checks.check(bool(reopened_check.get("modifiers")) and reopened_check.get("cutter", "").startswith("CUT__"), f"{label}/{spec['id']}/{lod}: persistent hidden cutter and modifier")
    editability = asset.get("source_editability", {})
    checks.check(
        editability.get("unapplied_recess_boolean_modifiers", 0) >= len(specs)
        and editability.get("unapplied_recess_boolean_modifiers")
        == source_report.get("unapplied_recess_boolean_modifiers"),
        f"{label}: unapplied recess modifiers recorded and persistent",
    )
    checks.check(editability.get("construction_objects", []) == source_report.get("construction_objects", []), f"{label}: construction cutters match persistent source")


def validate_asset(asset: dict, job: dict, expectations: dict, source_report: dict, checks: Checks):
    asset_id = asset["asset_id"]
    label = asset_id
    required = ("asset_id", "simulation_refs", "category", "status", "validation_schema_version", "source", "generator", "output", "content_hash", "lod", "materials", "hardpoints", "mounts", "muzzles", "pivots", "anchors", "bounds", "license", "verification")
    checks.check(all(key in asset for key in required), f"{label}: design.md §5.5 and job-schema required fields")
    checks.check(asset.get("validation_schema_version") == expectations["schema_version"], f"{label}: manifest validation schema version matches job")
    checks.check(asset.get("status") in ("graybox", "in_review"), f"{label}: status is graybox/in_review only")
    checks.check(asset.get("source") == job["source_path"], f"{label}: exactly the job's editable source is referenced")
    checks.check("scripts/blender/build.py" in asset.get("generator", "") and "--job" in asset.get("generator", ""), f"{label}: reproducible generator command")
    source = REPO_ROOT / asset["source"]
    checks.check(source.is_file() and source.read_bytes()[:7] == b"BLENDER", f"{label}: editable Blender file type")
    if source.is_file():
        checks.check(sha256(source) == asset["source_sha256"], f"{label}: source SHA-256")
    checks.check(source_report.get("persistent_reopen") == "passed" and source_report.get("source_sha256") == asset.get("source_sha256"), f"{label}: persistent reopen and source hash")
    checks.check(not source_report.get("preview_objects_saved"), f"{label}: no temporal preview objects saved in source")
    checks.check(source_report.get("destructive_join_used") is False and source_report.get("destructive_modifier_apply_used") is False, f"{label}: no destructive source join/apply")
    checks.check(source_report.get("separate_mesh_parts", 0) > 1 and source_report.get("unapplied_triangulate_modifiers", 0) > 0, f"{label}: separate parts and unapplied modifiers persist")
    checks.check(all(source_report.get("visible_parts", {}).get(lod, 0) > 1 for lod in LODS), f"{label}: every source LOD retains separate editable parts")
    editability = asset.get("source_editability", {})
    checks.check(editability.get("single_editable_source_per_asset") is True and editability.get("destructive_join_used") is False and editability.get("destructive_modifier_apply_used") is False, f"{label}: manifest editability contract")
    validate_assembly_audit(asset, source_report, checks, label)
    validate_capsule_states(asset, expectations, source_report, checks, label)
    validate_recess_audit(asset, expectations, source_report, checks, label)
    outputs = asset.get("outputs", [])
    checks.check(len(outputs) == 4, f"{label}: three visible LOD GLBs plus one collision GLB")
    analyses = {}
    output_by_lod = {}
    seen_materials = set()
    for output in outputs:
        out_label = f"{label}/{output.get('lod')}"
        path = REPO_ROOT / output["path"]
        checks.check(output.get("source") == asset["source"], f"{out_label}: GLB references the editable source")
        checks.check(path.is_file() and path.suffix == ".glb" and "assets/runtime/" in output["path"], f"{out_label}: runtime GLB path/type")
        if not path.is_file():
            continue
        checks.check(sha256(path) == output["sha256"] and path.stat().st_size == output["bytes"], f"{out_label}: SHA-256 and byte size")
        try:
            analysis = GLB(path)
        except Exception as exc:
            checks.check(False, f"{out_label}: GLB structural/accessor validation: {exc}")
            continue
        analyses[output["lod"]] = analysis
        output_by_lod[output["lod"]] = output
        for issue in analysis.issues:
            checks.check(False, f"{out_label}: {issue}")
        checks.check(not analysis.issues, f"{out_label}: finite meshes, unit normals, valid indices, no degenerates and applied mesh transforms")
        roots = analysis.roles("asset_root")
        checks.check(len(roots) == 1 and analysis.nodes[roots[0]].get("extras", {}).get("asset_id") == asset_id, f"{out_label}: unique tagged asset root")
        checks.check(len(analysis.mesh_reports) == output.get("runtime_mesh_nodes"), f"{out_label}: runtime mesh-node count matches derivation report")
        if output.get("role") == "collision":
            checks.check(output["lod"] == "COLLISION" and path.name.endswith("_collision.glb"), f"{out_label}: separate collision filename")
            checks.check(all(report["role"] == "collision" for report in analysis.mesh_reports), f"{out_label}: collision-only mesh nodes")
            checks.check(all(analysis.nodes[report["node"]].get("extras", {}).get("collision_shape") in ("box", "cylinder", "convex_hull") for report in analysis.mesh_reports), f"{out_label}: collision_shape properties")
            checks.check(all(report["name"].startswith(f"COL__{asset_id}__") for report in analysis.mesh_reports), f"{out_label}: unique COL*<asset_id>* names")
            checks.check(analysis.triangles == asset["collision"]["triangles"], f"{out_label}: collision triangle count")
            checks.check(analysis.bounds and close_seq(analysis.bounds["min"], asset["bounds"]["COLLISION"]["min"], 3e-4) and close_seq(analysis.bounds["max"], asset["bounds"]["COLLISION"]["max"], 3e-4), f"{out_label}: finite collision bounds match manifest")
            checks.check(0 < len(analysis.mesh_reports) <= 16, f"{out_label}: few coarse collision hulls")
            checks.check(output["source_part_count"] == source_report.get("collision_objects"), f"{out_label}: coarse source collision part count")
            checks.check(asset["collision"]["runtime_file"] == output["path"] and asset["collision"]["sha256"] == output["sha256"], f"{out_label}: manifest collision reference/hash")
        else:
            lod = output["lod"]
            checks.check(lod in LODS and path.name.endswith(f".{lod.lower()}.glb"), f"{out_label}: visible LOD filename")
            checks.check(all(report["role"] == "visible" for report in analysis.mesh_reports), f"{out_label}: no collision/debug mesh in visible runtime")
            checks.check(analysis.triangles == asset["lod"][lod]["triangles"], f"{out_label}: triangle count matches manifest")
            checks.check(output["source_part_count"] == source_report.get("visible_parts", {}).get(lod), f"{out_label}: evaluated source-part count")
            checks.check(analysis.bounds and close_seq(analysis.bounds["min"], asset["bounds"][lod]["min"], 3e-4) and close_seq(analysis.bounds["max"], asset["bounds"][lod]["max"], 3e-4), f"{out_label}: finite world bounds match manifest")
            checks.check(not analysis.doc.get("images") and not analysis.doc.get("textures"), f"{out_label}: untextured mobile material export")
            expected_materials = {item["name"] for item in asset["materials"]["items"]}
            actual_materials = {item.get("name") for item in analysis.doc.get("materials", [])}
            checks.check(actual_materials <= expected_materials and not any("Debug" in name or "Preview" in name for name in actual_materials), f"{out_label}: shared runtime materials match manifest without debug/preview materials")
            seen_materials.update(actual_materials)
    expected_materials = {item["name"] for item in asset["materials"]["items"]}
    checks.check(seen_materials == expected_materials, f"{label}: union of LOD materials matches manifest")
    for lod in LODS:
        checks.check(lod in output_by_lod, f"{label}: {lod} exported")
    if all(lod in output_by_lod for lod in LODS):
        counts = [asset["lod"][lod]["triangles"] for lod in LODS]
        checks.check(counts[0] > counts[1] > counts[2] > 0, f"{label}: strictly decreasing positive LOD triangle counts")
        primary = output_by_lod["LOD0"]
        checks.check(asset["output"] == primary["path"] and asset["content_hash"] == primary["sha256"], f"{label}: primary output/content_hash")
        budget = expectations["budget"]
        limits = budget["lod0_triangles"]
        checks.warn(limits[0] <= counts[0] <= limits[1], f"{label}: LOD0 within job working budget {tuple(limits)} from {budget['source']}; actual {counts[0]} (graybox deviations are reported, not hidden)")
    if "LOD0" in analyses and "COLLISION" in analyses:
        visible = analyses["LOD0"].bounds
        collision = analyses["COLLISION"].bounds
        contained = all(collision["min"][axis] <= visible["min"][axis] + 0.05 and collision["max"][axis] >= visible["max"][axis] - 0.05 for axis in range(3))
        checks.check(contained, f"{label}: coarse collision AABB envelops visible LOD0 bounds")
        checks.check(analyses["COLLISION"].triangles < analyses["LOD0"].triangles, f"{label}: collision is coarser than visible LOD0")
    validate_required_assemblies(asset, job, expectations, source_report, checks)
    validate_source_socket_rules(asset, expectations, source_report, checks)
    validate_manifest_anchors(asset, expectations, checks)
    validate_glb_anchors(asset, expectations, analyses, checks)
    expected_previews = {item["path"]: item["view"] for item in job.get("previews", [])}
    actual_previews = {item["path"]: item for item in asset.get("previews", [])}
    checks.check(set(actual_previews) == set(expected_previews), f"{label}: exact per-asset preview set")
    views = {entry.get("view") for entry in actual_previews.values()}
    checks.check(set(expectations["required_views"]) <= views, f"{label}: job-required preview views {expectations['required_views']}")
    for path, entry in actual_previews.items():
        checks.check(entry.get("view") == expected_previews.get(path), f"{label}: preview view {path}")
        validate_png(REPO_ROOT / path, entry, checks, f"{label}/preview/{entry.get('view')}")
        view = entry.get("view")
        if view in ("debug_collision", "debug_collision_separated"):
            checks.check(entry.get("collision_display") == "collision_only_edge_wire" and entry.get("visible_hull_display") == "omitted" and entry.get("wire_source") == "coarse_collision_base_mesh_edges_only_no_triangulation_diagonals", f"{label}: collision-only wire proof without visible hull triangulation")
            if view == "debug_collision_separated":
                checks.check(entry.get("review_state") == "separated" and entry.get("visible_state_geometry") == "review_only_separated_collection_not_exported", f"{label}: separated collision preview uses review-only state")
        elif view in ("debug_hardpoints", "debug_anchors"):
            config_key = "debug_hardpoints" if view == "debug_hardpoints" else "debug_anchors"
            debug = expectations[config_key]
            checks.check(debug is not None and entry.get("collision_display") == "not_included" and entry.get("visible_hull_display") == "single_material_ghost" and entry.get("direction_arrows") == debug["direction"], f"{label}: separate ghost-hull debug preview with job-declared direction")
            if view == "debug_hardpoints":
                checks.check(entry.get("hardpoint_labels") == expectations["debug_hardpoint_labels"], f"{label}: job-declared hardpoint labels")
            if expectations["debug_anchor_labels"] or "anchor_labels" in entry:
                checks.check(entry.get("anchor_labels") == expectations["debug_anchor_labels"], f"{label}: job-declared anchor labels")
        else:
            checks.check(entry.get("collision_display") == "not_included", f"{label}: normal preview excludes collision")
        if view == "capsule_closeup":
            checks.check(entry.get("review_state") == "attached" and bool(entry.get("focus_contains")), f"{label}: attached capsule closeup has explicit focus")
        elif view == "capsule_separated":
            checks.check(entry.get("review_state") == "separated" and entry.get("visible_state_geometry") == "review_only_separated_collection_not_exported", f"{label}: separated preview uses review-only geometry")
    license_info = asset.get("license", {})
    checks.check(license_info.get("status") == "project_internal_original_procedural" and license_info.get("third_party_assets") == [] and license_info.get("external_license") is None, f"{label}: honest origin/license without fabricated third sources")
    checks.check(asset.get("verification", {}).get("runtime_verified") is False and asset.get("verification", {}).get("runtime_tested") is False, f"{label}: no runtime verification claimed")
    return {
        "asset_id": asset_id,
        "triangles": {lod: asset["lod"][lod]["triangles"] for lod in LODS},
        "collision_triangles": asset["collision"]["triangles"],
        "runtime_mesh_nodes": {lod: output_by_lod[lod].get("runtime_mesh_nodes") for lod in output_by_lod},
        "bounds": {lod: asset["bounds"][lod] for lod in LODS},
        "hardpoints": [item["id"] for item in asset.get("hardpoints", [])],
        "mounts": [item["id"] for item in asset.get("mounts", [])],
        "muzzles": [item["id"] for item in asset.get("muzzles", [])],
        "pivots": [item["id"] for item in asset.get("pivots", [])],
        "anchors": [item["id"] for item in asset.get("anchors", [])],
        "source": asset["source"],
        "previews": list(actual_previews),
    }


def _sequence_close(actual, expected, tolerance=1e-6) -> bool:
    return isinstance(actual, (list, tuple)) and close_seq(actual, expected, tolerance)


def _number_close(actual, expected, tolerance=1e-6) -> bool:
    return isinstance(actual, (int, float)) and not isinstance(actual, bool) and close(actual, expected, tolerance)


def _quaternion_equal(actual, expected) -> bool:
    return _sequence_close(actual, expected, 2e-4) or _sequence_close(actual, [-value for value in expected], 2e-4)


def _extra_equal(actual, expected) -> bool:
    if isinstance(expected, dict):
        return (
            isinstance(actual, dict)
            and set(actual) == set(expected)
            and all(_extra_equal(actual[key], value) for key, value in expected.items())
        )
    if isinstance(expected, (list, tuple)) and all(
        isinstance(value, (int, float)) and not isinstance(value, bool)
        for value in expected
    ):
        return _sequence_close(actual, expected, 2e-4)
    return actual == expected


def _manifest_parent_matches(expected, actual, asset_id: str) -> bool:
    if expected is None:
        return actual in (None, f"ASSET__{asset_id}")
    return actual == expected


def _job_value(job: dict, path: str):
    value = job
    for part in path.split("."):
        value = value[part]
    return value


def validate_required_assemblies(asset: dict, job: dict, expectations: dict, source_report: dict, checks: Checks):
    asset_id = asset["asset_id"]
    names_by_lod = source_report.get("visible_part_names", {})
    for lod, tokens in expectations["required_parts"].items():
        names = names_by_lod.get(lod, [])
        for token in tokens:
            checks.check(any(token in name for name in names), f"{asset_id}: job-required source assembly {lod}/{token}")
    for rule in expectations["assembly_rules"]:
        kind = rule["type"]
        if kind == "part_count":
            lod = rule["lod"]
            names = names_by_lod.get(lod, [])
            matches = []
            for name in names:
                candidate = name[len(lod) + 2 :] if name.startswith(f"{lod}__") else name
                if "include" in rule and rule["include"] not in candidate:
                    continue
                if "prefix" in rule and not candidate.startswith(rule["prefix"]):
                    continue
                if "suffix" in rule and not candidate.endswith(rule["suffix"]):
                    continue
                matches.append(name)
            checks.check(len(matches) == rule["count"], f"{asset_id}: job assembly part_count {lod}/{rule} actual={len(matches)}")
        elif kind == "unique_muzzle_positions":
            actual = [tuple(item.get("local_position", [])) for item in asset.get("muzzles", [])]
            expected = [tuple(item["local_position"]) for item in expectations["muzzles"]]
            count = rule["count"]
            checks.check(len(actual) == count and len(set(actual)) == count, f"{asset_id}: job requires {count} unique manifest muzzle positions")
            checks.check(len(expected) == count and len(set(expected)) == count, f"{asset_id}: job spec requires {count} unique expected muzzle positions")
        elif kind == "job_value":
            checks.check(_job_value(job, rule["path"]) == rule["value"], f"{asset_id}: job value {rule['path']} == {rule['value']!r}")


def validate_source_socket_rules(asset: dict, expectations: dict, source_report: dict, checks: Checks):
    asset_id = asset["asset_id"]
    names_by_lod = source_report.get("visible_part_names", {})
    for hardpoint in expectations["hardpoints"]:
        socket = hardpoint["socket"]
        names = names_by_lod.get(socket["source_lod"], [])
        scope = socket["scope"]
        for token in socket["required_parts"]:
            qualified = f"{scope}{token}"
            checks.check(any(qualified in name for name in names), f"{asset_id}/{hardpoint['id']}: job-required socket part {qualified}")
        scoped_names = [name for name in names if scope in name]
        for pattern in socket["forbidden_parts"]:
            checks.check(not any(pattern in name for name in scoped_names), f"{asset_id}/{hardpoint['id']}: forbidden socket pattern {scope}/{pattern}")


def validate_manifest_anchors(asset: dict, expectations: dict, checks: Checks):
    asset_id = asset["asset_id"]
    for family in FAMILIES:
        expected_items = expectations[family]
        actual_items = asset.get(family, [])
        checks.check(
            [item.get("id") for item in actual_items] == [item["id"] for item in expected_items],
            f"{asset_id}: exact job {family} count/order/IDs in manifest",
        )
        for index, expected in enumerate(expected_items):
            if index >= len(actual_items):
                break
            actual = actual_items[index] if isinstance(actual_items[index], dict) else {}
            prefix = f"{asset_id}/{expected['id']}/manifest"
            if family == "hardpoints":
                allowed = [expected["kind"], *expected["alternative_kinds"]]
                checks.check(actual.get("hardpoint_type") in allowed, f"{prefix}: hardpoint kind/alternative_kinds")
                if expectations["hardpoint_mode"] == "simulation":
                    checks.check(actual.get("hardpoint_type") == expected["hardpoint_type"], f"{prefix}: exact Rust hardpoint_type")
                    checks.check(actual.get("catalog_proposal") is None, f"{prefix}: no concept provenance on simulation hardpoint")
                elif expectations["hardpoint_mode"] == "catalog_proposal":
                    checks.check(actual.get("simulation_definition") is None, f"{prefix}: no simulation provenance on concept hardpoint")
                for key in ("local_position", "local_direction"):
                    checks.check(_sequence_close(actual.get(key), expected[key], 1e-6), f"{prefix}: exact {key}")
                if "firing_arc" in expected:
                    actual_arc = actual.get("firing_arc", {})
                    checks.check(
                        isinstance(actual_arc, dict)
                        and set(actual_arc) == set(expected["firing_arc"])
                        and all(
                            key in actual_arc and _number_close(actual_arc[key], value, 1e-6)
                            for key, value in expected["firing_arc"].items()
                        ),
                        f"{prefix}: exact firing_arc",
                    )
                checks.check(_quaternion_equal(actual.get("local_rotation_quaternion_xyzw"), expected["local_rotation_quaternion_xyzw"]), f"{prefix}: explicit orientation")
                for key in ("transform_source", "source_path", "source_symbol", "simulation_definition", "catalog_proposal"):
                    if key in expected:
                        checks.check(actual.get(key) == expected[key], f"{prefix}: provenance {key}")
                checks.check(actual.get("physical_socket_required") == expected["socket"]["required"], f"{prefix}: physical socket requirement")
                if "debug" in expected:
                    checks.check(actual.get("debug_label") == expected["debug"]["label"] and actual.get("debug_material") == expected["debug"]["material"], f"{prefix}: job debug label/material")
            elif family == "pivots":
                checks.check(actual.get("role") == expected["role"], f"{prefix}: generic pivot role")
                checks.check("parent" in actual and _manifest_parent_matches(expected["parent"], actual.get("parent"), asset_id), f"{prefix}: parent")
                for key in ("local_position", "axis"):
                    checks.check(_sequence_close(actual.get(key), expected[key], 1e-6), f"{prefix}: {key}")
                for key in ("min", "max", "rest"):
                    checks.check(_number_close(actual.get(key), expected[key], 1e-6), f"{prefix}: {key}")
                checks.check(_quaternion_equal(actual.get("local_rotation_quaternion_xyzw"), expected["local_rotation_quaternion_xyzw"]), f"{prefix}: rest orientation")
                for key in ("source", "convention"):
                    checks.check(actual.get(key) == expected[key], f"{prefix}: {key}")
                for key, value in expected.get("properties", {}).items():
                    checks.check(_extra_equal(actual.get(key), value), f"{prefix}: property {key}")
            elif family == "muzzles":
                checks.check("parent" in actual and _manifest_parent_matches(expected["parent"], actual.get("parent"), asset_id), f"{prefix}: parent")
                for key in ("local_position", "local_direction"):
                    checks.check(_sequence_close(actual.get(key), expected[key], 1e-6), f"{prefix}: {key}")
                checks.check(_quaternion_equal(actual.get("local_rotation_quaternion_xyzw"), expected["local_rotation_quaternion_xyzw"]), f"{prefix}: orientation")
                for key in ("role", "transform_source"):
                    checks.check(actual.get(key) == expected[key], f"{prefix}: {key}")
                for key, value in expected.get("properties", {}).items():
                    checks.check(_extra_equal(actual.get(key), value), f"{prefix}: property {key}")
            else:
                checks.check(actual.get("role") == expected["role"], f"{prefix}: role")
                checks.check("parent" in actual and _manifest_parent_matches(expected["parent"], actual.get("parent"), asset_id), f"{prefix}: parent")
                checks.check(_sequence_close(actual.get("local_position"), expected["local_position"], 1e-6), f"{prefix}: local_position")
                checks.check(_quaternion_equal(actual.get("local_rotation_quaternion_xyzw"), expected["local_rotation_quaternion_xyzw"]), f"{prefix}: orientation")
                if "local_direction" in expected:
                    checks.check(_sequence_close(actual.get("local_direction"), expected["local_direction"], 1e-6), f"{prefix}: local_direction")
                for key, value in expected.get("properties", {}).items():
                    checks.check(_extra_equal(actual.get(key), value), f"{prefix}: property {key}")


def validate_glb_anchors(asset: dict, expectations: dict, analyses: dict, checks: Checks):
    asset_id = asset["asset_id"]
    for lod, analysis in analyses.items():
        if lod == "COLLISION":
            continue
        for family in FAMILIES:
            actual_ids = sorted(
                node.get("name", "")
                for node in analysis.nodes
                if role_in_family(node.get("extras", {}).get("navpoint_role"), family)
            )
            expected_ids = sorted(item["id"] for item in expectations[family])
            checks.check(actual_ids == expected_ids, f"{asset_id}/{lod}: exact job {family} frame set")
        forbidden = [
            node.get("name", "")
            for node in analysis.nodes
            if any(role_matches(node.get("extras", {}).get("navpoint_role", ""), pattern) for pattern in expectations["forbidden_roles"])
        ]
        checks.check(not forbidden, f"{asset_id}/{lod}: job-forbidden roles absent: {forbidden}")
        for family in FAMILIES:
            for expected in expectations[family]:
                frame_id = expected["id"]
                prefix = f"{asset_id}/{lod}/{frame_id}"
                matches = analysis.named(frame_id)
                if not checks.check(len(matches) == 1, f"{prefix}: unique job frame"):
                    continue
                index = matches[0]
                node = analysis.nodes[index]
                extras = node.get("extras", {})
                expected_role = "hardpoint" if family == "hardpoints" else "muzzle" if family == "muzzles" else expected["role"]
                checks.check("mesh" not in node and "matrix" not in node and extras.get("navpoint_role") == expected_role, f"{prefix}: empty TRS frame with job role {expected_role}")
                parent_index = analysis.parents.get(index)
                if expected.get("parent") is None:
                    parent_ok = parent_index is not None and analysis.nodes[parent_index].get("extras", {}).get("navpoint_role") == "asset_root"
                else:
                    parent_ok = parent_index is not None and analysis.nodes[parent_index].get("name") == expected["parent"]
                checks.check(parent_ok, f"{prefix}: explicit parent hierarchy")
                checks.check(_sequence_close(node.get("translation", [0, 0, 0]), expected["local_position"], 2e-4), f"{prefix}: local rest translation")
                checks.check(_quaternion_equal(node.get("rotation", [0, 0, 0, 1]), expected["local_rotation_quaternion_xyzw"]), f"{prefix}: local rest orientation")
                parent_world = analysis.worlds[parent_index] if parent_index is not None else IDENTITY
                expected_position = transform_point(parent_world, expected["local_position"])
                actual_position = transform_point(analysis.worlds[index], (0, 0, 0))
                checks.check(close_seq(actual_position, expected_position, 2e-4), f"{prefix}: geometric world position")
                if "local_direction" in expected:
                    expected_direction = transform_direction(parent_world, expected["local_direction"])
                    actual_direction = transform_direction(analysis.worlds[index], (0, 0, -1))
                    checks.check(close_seq(actual_direction, expected_direction, 2e-4), f"{prefix}: geometric world direction")
                    checks.check(_sequence_close(extras.get("local_direction"), expected["local_direction"], 2e-4), f"{prefix}: exported local_direction")
                if family == "hardpoints":
                    allowed = [expected["kind"], *expected["alternative_kinds"]]
                    checks.check(extras.get("hardpoint_type") in allowed, f"{prefix}: GLB hardpoint kind/alternative_kinds")
                    if expectations["hardpoint_mode"] == "simulation":
                        checks.check(extras.get("hardpoint_type") == expected["hardpoint_type"], f"{prefix}: exact Rust GLB hardpoint_type")
                    for key in expected["required_extras"]:
                        checks.check(_extra_equal(extras.get(key), expected.get(key)), f"{prefix}: required GLB extra {key}")
                    if "debug" in expected:
                        checks.check(extras.get("debug_label") == expected["debug"]["label"], f"{prefix}: GLB debug label")
                    socket = expected["socket"]
                    if lod in socket["runtime_lods"]:
                        sockets = [
                            report for report in analysis.mesh_reports
                            if analysis.nodes[report["node"]].get("extras", {}).get("hardpoint_id") == frame_id
                            and report["role"] == "visible"
                        ]
                        checks.check(bool(sockets) == socket["required"], f"{prefix}: physical socket presence matches job")
                elif family == "pivots":
                    checks.check(_sequence_close(extras.get("axis"), expected["axis"], 1e-6), f"{prefix}: job pivot axis")
                    for extra_key, spec_key in (("limit_min", "min"), ("limit_max", "max"), ("rest", "rest")):
                        checks.check(_number_close(extras.get(extra_key), expected[spec_key], 1e-6), f"{prefix}: {extra_key}")
                    checks.check(extras.get("limit_source") == expected["source"] and extras.get("angle_convention") == expected["convention"], f"{prefix}: pivot source/convention")
                    for key, value in expected.get("properties", {}).items():
                        checks.check(_extra_equal(extras.get(key), value), f"{prefix}: property {key}")
                elif family == "muzzles":
                    checks.check(extras.get("muzzle_role") == expected["role"] and extras.get("transform_source") == expected["transform_source"], f"{prefix}: muzzle role/source")
                    for key, value in expected.get("properties", {}).items():
                        checks.check(_extra_equal(extras.get(key), value), f"{prefix}: property {key}")
                else:
                    for key, value in expected.get("properties", {}).items():
                        checks.check(_extra_equal(extras.get(key), value), f"{prefix}: property {key}")


def is_protected_simulation_path(path: str) -> bool:
    """Asset validation never authorizes changes to the shared simulation crate."""
    return path == "crates/simulation" or path.startswith("crates/simulation/")


def parse_git_status_paths(status: str) -> list[str]:
    """Parse NUL-separated porcelain paths, including rename/copy destinations."""
    entries = [entry for entry in status.split("\0") if entry]
    paths = []
    index = 0
    while index < len(entries):
        entry = entries[index]
        if len(entry) < 4:
            raise ValueError(f"Invalid git status entry: {entry!r}")
        status_code = entry[:2]
        paths.append(entry[3:])
        if "R" in status_code or "C" in status_code:
            index += 1
            if index >= len(entries):
                raise ValueError(f"Missing rename/copy destination after {entry!r}")
            paths.append(entries[index])
        index += 1
    return paths


def validate_verification_file_references(manifest: dict, checks: Checks, label: str):
    verification_files = manifest.get("verification_files", {})
    referenced_reports = [
        path
        for value in verification_files.values()
        for path in (value if isinstance(value, list) else [value])
    ]
    checks.check(
        all(isinstance(path, str) and (REPO_ROOT / path).is_file() for path in referenced_reports),
        f"{label}: verification_files reference existing reports only: {verification_files}",
    )


def validate_reproducibility_scope(report: dict, assets: list[dict], expected_runtime: set[str], expected_previews: set[str], checks: Checks):
    """Verify the exact single-asset/group claims made by a reproducibility report."""
    prefix = "reproducibility"
    if report.get("status") != "passed":
        checks.warn(False, f"{prefix}: historical/non-passed evidence is not current passed proof")
        return
    comparison = report.get("comparison", "A/C")
    if comparison not in ("A/B", "A/C"):
        checks.check(False, f"{prefix}: unsupported comparison {comparison!r}")
        return
    second = comparison[-1]
    second_key = f"sha256_{second.lower()}"
    test_asset = next((asset for asset in assets if asset.get("asset_id") == report.get("test_asset")), None)
    if not checks.check(test_asset is not None, f"{prefix}: test asset exists"):
        return
    test_outputs = {item["path"]: item["sha256"] for item in test_asset.get("outputs", [])}
    test_previews = {item["path"]: item["sha256"] for item in test_asset.get("previews", [])}
    ship_glbs = report.get("runtime_glb_sha256_a_c")
    group_glbs = report.get("group_runtime_glb_sha256_a_c")
    ship_pngs = report.get("preview_test", {}).get("ship_normalized_preview_sha256_a_c")
    group_pngs = report.get("preview_test", {}).get("group_normalized_preview_sha256_a_c")
    extended_scope = any(
        key in report for key in ("group_runtime_glb_sha256_a_c", "runtime_glb_sha256_a_c", "generator_input_sha256_a_c")
    ) or any(
        key in report.get("preview_test", {}) for key in ("group_normalized_preview_sha256_a_c", "ship_normalized_preview_sha256_a_c")
    )
    if extended_scope:
        checks.check(isinstance(group_glbs, dict), f"{prefix}: group runtime map required")
        checks.check(isinstance(group_pngs, dict), f"{prefix}: group preview map required")
        checks.check(isinstance(ship_glbs, dict), f"{prefix}: test-asset runtime map required")
        checks.check(isinstance(ship_pngs, dict), f"{prefix}: test-asset preview map required")
    if group_glbs is not None or group_pngs is not None:
        checks.check(isinstance(group_glbs, dict) and set(group_glbs) == expected_runtime, f"{prefix}: exact group runtime scope")
        checks.check(isinstance(group_pngs, dict) and set(group_pngs) == expected_previews, f"{prefix}: exact group preview scope")
        for label, mapping, current in (
            ("group runtime", group_glbs, {item["path"]: item["sha256"] for asset in assets for item in asset.get("outputs", [])}),
            ("group preview", group_pngs, {item["path"]: item["sha256"] for asset in assets for item in asset.get("previews", [])}),
        ):
            if not isinstance(mapping, dict):
                continue
            for path, expected_hash in current.items():
                entry = mapping.get(path, {})
                checks.check(
                    entry.get("bit_identical") is True
                    and entry.get("sha256_a") == expected_hash
                    and entry.get(second_key) == expected_hash,
                    f"{prefix}: {label} {comparison}/current hash {path}",
                )
    if ship_glbs is not None:
        checks.check(isinstance(ship_glbs, dict) and set(ship_glbs) == set(test_outputs), f"{prefix}: exact test-asset runtime scope")
    if ship_pngs is not None:
        checks.check(isinstance(ship_pngs, dict) and set(ship_pngs) == set(test_previews), f"{prefix}: exact test-asset preview scope")
    for label, mapping, current in (
        ("test-asset runtime", ship_glbs, test_outputs),
        ("test-asset preview", ship_pngs, test_previews),
    ):
        if not isinstance(mapping, dict):
            continue
        for path, expected_hash in current.items():
            entry = mapping.get(path, {})
            checks.check(
                entry.get("bit_identical") is True
                and entry.get("sha256_a") == expected_hash
                and entry.get(second_key) == expected_hash,
                f"{prefix}: {label} {comparison}/current hash {path}",
            )
    inputs = report.get("generator_input_sha256_a_c", {})
    checks.check(
        report.get("generator_input_count") == len(inputs)
        and report.get("generator_inputs_bit_identical_a_c") is True
        and bool(inputs),
        f"{prefix}: explicit non-empty identical build-input scope",
    )
    for path, expected_hash in inputs.items():
        candidate = REPO_ROOT / path
        checks.check(candidate.is_file() and sha256(candidate) == expected_hash, f"{prefix}: current build input {path}")
    outlier = report.get("repeat_outlier_b")
    if outlier is not None:
        checks.check(outlier.get("included_in_passed_A_C_pair") is False, f"{prefix}: outlier excluded from passed pair")
        for key, expected in (("runtime_glbs_a_b", expected_runtime), ("previews_a_b", expected_previews)):
            mapping = outlier.get(key)
            if key in outlier:
                checks.check(isinstance(mapping, dict) and set(mapping) == expected, f"{prefix}: complete outlier {key} scope")


def validate_git(checks: Checks):
    branch = subprocess.run(["git", "branch", "--show-current"], cwd=REPO_ROOT, text=True, capture_output=True, check=True).stdout.strip()
    checks.check(bool(branch), "git: branch name available")
    diff_check = subprocess.run(["git", "diff", "--check"], cwd=REPO_ROOT, text=True, capture_output=True)
    checks.check(diff_check.returncode == 0, f"git: diff --check {diff_check.stdout.strip()} {diff_check.stderr.strip()}".strip())
    changed = subprocess.run(["git", "status", "--porcelain", "-z", "--untracked-files=all"], cwd=REPO_ROOT, text=True, capture_output=True, check=True).stdout
    paths = parse_git_status_paths(changed)
    checks.check(not any(is_protected_simulation_path(path) for path in paths), "git: no simulation crate changes")
    binary_outside = [path for path in paths if Path(path).suffix.lower() in BINARY_SUFFIXES and not path.startswith("assets/")]
    checks.check(not binary_outside, f"git: no new binary files outside assets/: {binary_outside}")
    backups = []
    for root, dirs, files in os.walk(REPO_ROOT):
        if "__pycache__" in dirs:
            backups.append(str(Path(root) / "__pycache__"))
        dirs[:] = [directory for directory in dirs if directory not in (".git", "target", "dist", "__pycache__") and not directory.endswith("build")]
        for name in files:
            if name.endswith((".pyc", ".pyo", ".tmp", ".bak", ".blend@", ".blend~")) or re.search(r"\.blend[0-9]+$", name):
                backups.append(str(Path(root) / name))
    checks.check(not backups, f"repository: no Blender backups/temp/caches: {backups}")
    return branch


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--group", required=True)
    args = parser.parse_args()
    group = args.group
    checks = Checks()
    config = read_json(REPO_ROOT / "scripts" / "blender" / "jobs" / group / "group.json")
    jobs = {}
    for path in config["jobs"]:
        job = read_json(REPO_ROOT / path)
        asset_id = job["asset_id"]
        if asset_id in jobs:
            checks.check(False, f"{group}: duplicate job asset_id {asset_id}")
        jobs[asset_id] = job
    checks.check(len(jobs) == len(config["jobs"]), f"{group}: unique job asset IDs")
    expectations = {}
    for asset_id, job in jobs.items():
        try:
            expectations[asset_id] = load_expectations(job)
        except (SchemaError, ValueError, KeyError, TypeError) as exc:
            checks.check(False, f"{asset_id}: invalid/incomplete job validation schema: {exc}")
    group_path = REPO_ROOT / "assets" / "manifest.d" / group / "manifest.json"
    if not checks.check(group_path.is_file(), f"{group}: finalized group manifest exists"):
        print("Run finalize.py first", file=sys.stderr)
        return 2
    manifest = read_json(group_path)
    assets = manifest.get("assets", [])
    ids = [asset.get("asset_id") for asset in assets]
    checks.check(len(ids) == len(set(ids)) and set(ids) == set(jobs) and len(assets) == len(jobs), f"{group}: exact disjoint job/asset ID set")
    if group == "reference":
        expected = {"turret_pulse", "weapon.turret_pulse_1.m", "weapon.turret_pulse_1.l"}
        checks.check(set(ids) == expected, "reference: exactly canonical Turret Pulse S/M/L after Standard archival; no other models")
        root = read_json(REPO_ROOT / "assets" / "manifest.json")
        checks.check(
            f"assets/manifest.d/{group}/manifest.json" in root.get("manifests", [])
            and group in root.get("groups", [])
            and all((REPO_ROOT / mpath).is_file() for mpath in root.get("manifests", [])),
            "reference: root manifest indexes reference and existing group manifests",
        )
        turret_s = next((asset for asset in assets if asset.get("asset_id") == "turret_pulse"), None)
        checks.check(turret_s is not None and "weapon.turret_pulse_1.s" in turret_s.get("aliases", []), "reference: weapon.turret_pulse_1.s maps to canonical turret_pulse")
    source_verification_path = REPO_ROOT / "assets" / "manifest.d" / group / "source-verification.json"
    if checks.check(source_verification_path.is_file(), f"{group}: persistent source-verification report exists"):
        source_verification = read_json(source_verification_path)
        checks.check(source_verification.get("status") == "passed" and source_verification.get("sources_saved_during_check") is False, f"{group}: persistent source check passed without saving")
    else:
        source_verification = {"assets": []}
    source_reports = {item["asset_id"]: item for item in source_verification.get("assets", [])}
    reproducibility_path = REPO_ROOT / "assets" / "manifest.d" / group / "reproducibility.json"
    if group == "reference" or reproducibility_path.exists():
        if checks.check(reproducibility_path.is_file(), f"{group}: reproducibility evidence exists"):
            reproducibility = read_json(reproducibility_path)
            checks.check(
                reproducibility.get("status") == "passed"
                and reproducibility.get("runtime_glbs_bit_identical_on_repeated_build") is True
                and reproducibility.get("preview_test", {}).get("normalized_render_repeat_bit_identical") is True,
                f"{group}: repeated-build runtime GLB and normalized PNG evidence",
            )
    summaries = []
    expected_runtime = set()
    expected_sources = set()
    expected_previews = set()
    for asset in assets:
        asset_id = asset["asset_id"]
        if asset_id not in jobs or asset_id not in source_reports:
            checks.check(False, f"{asset_id}: job and persistent source report required")
            continue
        if asset_id not in expectations:
            continue
        summaries.append(validate_asset(asset, jobs[asset_id], expectations[asset_id], source_reports[asset_id], checks))
        expected_sources.add(asset["source"])
        expected_runtime.update(output["path"] for output in asset.get("outputs", []))
        expected_previews.update(item["path"] for item in asset.get("previews", []))
    for shared in manifest.get("shared_previews", []):
        expected_previews.add(shared["path"])
        validate_png(REPO_ROOT / shared["path"], shared, checks, f"{group}/shared-preview")
    if group == "reference":
        comparison = "assets/previews/reference/turret_pulse.size_comparison.png"
        checks.check(comparison in expected_previews, "reference: common-scale S/M/L comparison is referenced")
    runtime_dir = REPO_ROOT / "assets" / "runtime" / group
    source_dir = REPO_ROOT / "assets" / "blender" / group
    preview_dir = REPO_ROOT / "assets" / "previews" / group
    actual_runtime = {relative(path) for path in runtime_dir.glob("*") if path.is_file()} if runtime_dir.exists() else set()
    actual_sources = {relative(path) for path in source_dir.glob("*") if path.is_file()} if source_dir.exists() else set()
    actual_previews = {relative(path) for path in preview_dir.glob("*") if path.is_file()} if preview_dir.exists() else set()
    checks.check(actual_runtime == expected_runtime, f"{group}: no unreferenced/missing runtime files; extra={sorted(actual_runtime - expected_runtime)}, missing={sorted(expected_runtime - actual_runtime)}")
    checks.check(actual_sources == expected_sources, f"{group}: exactly one referenced editable .blend per asset and no extras")
    checks.check(actual_previews == expected_previews, f"{group}: no unreferenced/missing previews; extra={sorted(actual_previews - expected_previews)}, missing={sorted(expected_previews - actual_previews)}")
    validate_verification_file_references(manifest, checks, group)
    visual_path = REPO_ROOT / "assets" / "manifest.d" / group / "visual-review.json"
    if visual_path.exists():
        visual = read_json(visual_path)
        checks.check(visual.get("status") == "passed" and set(visual.get("reviewed_previews", [])) == expected_previews, f"{group}: actual visual self-review covers every preview")
        review_hashes = {
            entry["path"]: entry["sha256"]
            for asset in assets for entry in asset.get("previews", [])
        }
        review_hashes.update({entry["path"]: entry["sha256"] for entry in manifest.get("shared_previews", [])})
        checks.check(visual.get("preview_sha256") == review_hashes, f"{group}: visual review SHA-256 values match the final normalized previews")
    else:
        checks.warn(False, f"{group}: visual self-review still pending (visual-review.json missing)")
    reproducibility_path = REPO_ROOT / "assets" / "manifest.d" / group / "reproducibility.json"
    if reproducibility_path.exists():
        reproducibility = read_json(reproducibility_path)
        test_asset = next((asset for asset in assets if asset.get("asset_id") == reproducibility.get("test_asset")), None)
        checks.check(test_asset is not None, f"{group}: reproducibility test asset exists in this group")
        checks.check(
            reproducibility.get("status") == "passed"
            and reproducibility.get("runtime_glbs_bit_identical_on_repeated_build") is True
            and reproducibility.get("preview_test", {}).get("normalized_render_repeat_bit_identical") is True
            and reproducibility.get("preview_test", {}).get("raw_render_pixel_comparison", {}).get("different_pixels") == 0
            and reproducibility.get("editable_blend_container", {}).get("bit_identical_across_independent_generator_processes") is False
            and reproducibility.get("runtime_verified") is False,
            f"{group}: reproducibility claims are explicit and do not claim runtime verification or BLEND byte identity",
        )
        if test_asset is not None:
            current_runtime_hashes = {output["path"]: output["sha256"] for output in test_asset.get("outputs", [])}
            checks.check(
                reproducibility.get("runtime_glb_sha256_before_and_after") == current_runtime_hashes,
                f"{group}: reproducibility runtime hashes match the final test-asset outputs",
            )
            current_preview_hashes = {preview["path"]: preview["sha256"] for preview in test_asset.get("previews", [])}
            preview_test = reproducibility.get("preview_test", {})
            checks.check(
                preview_test.get("path") in current_preview_hashes
                and preview_test.get("normalized_sha256_before_and_after") == current_preview_hashes.get(preview_test.get("path")),
                f"{group}: reproducibility preview hash matches the final normalized preview",
            )
            checks.check(
                reproducibility.get("editable_blend_container", {}).get("source_sha256_after_repeat") == test_asset.get("source_sha256"),
                f"{group}: reproducibility source-after hash matches the current editable source manifest",
            )
        if reproducibility.get("status") == "passed":
            validate_reproducibility_scope(reproducibility, assets, expected_runtime, expected_previews, checks)
    else:
        checks.warn(False, f"{group}: reproducibility report missing")
    branch = validate_git(checks)
    triangle_summary = {item["asset_id"]: item["triangles"] for item in summaries}
    report = {
        "status": "passed" if not checks.errors else "failed",
        "group": group,
        "branch": branch,
        "validator": "scripts/blender/validate.py",
        "checks_passed": checks.passed,
        "warnings": checks.warnings,
        "errors": checks.errors,
        "triangle_summary": triangle_summary,
        "assets": summaries,
        "runtime_verified": False,
        "device_tested": False,
    }
    write_json(REPO_ROOT / "assets" / "manifest.d" / group / "verification.json", report)
    print(json.dumps({"status": report["status"], "group": group, "passed_checks": len(checks.passed), "warnings": checks.warnings, "errors": checks.errors, "triangles": triangle_summary}, indent=2, ensure_ascii=False))
    return 0 if not checks.errors else 1


if __name__ == "__main__":
    raise SystemExit(main())
