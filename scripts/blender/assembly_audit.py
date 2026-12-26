"""Deterministic geometry assembly audits for Navpoint Blender sources.

The pure helpers in this module are standard-library only so they can be tested
without Blender.  ``audit_scene`` evaluates saved/source geometry in root-local
coordinates and checks closed meshes, exact duplicate solids, physical contact,
and declared forward/rear proposal placement.  It deliberately excludes DEBUG,
FRAMES and COLLISION collections.
"""
from __future__ import annotations

import hashlib
import math
from collections import defaultdict
from typing import Iterable, Sequence

SCHEMA_VERSION = 1
CONTACT_TOLERANCE = 0.01
FORWARD_PREFIXES = ("__KX_BOW_", "__KX_GLACIS", "__KX_CLAMP_CLAW")


def bounds_center(bounds: dict) -> list[float]:
    return [(float(bounds["min"][axis]) + float(bounds["max"][axis])) * 0.5 for axis in range(3)]


def axis_gap(first: dict, second: dict) -> float:
    """Conservative AABB separation; zero means overlap or contact on every axis."""
    return max(
        max(
            float(first["min"][axis]) - float(second["max"][axis]),
            float(second["min"][axis]) - float(first["max"][axis]),
            0.0,
        )
        for axis in range(3)
    )


def duplicate_groups(parts: Iterable[dict]) -> list[list[str]]:
    """Return names sharing an exact evaluated-geometry signature."""
    by_signature: dict[str, list[str]] = defaultdict(list)
    for part in parts:
        by_signature[part["signature"]].append(part["name"])
    return sorted(sorted(names) for names in by_signature.values() if len(names) > 1)


def connected_components(count: int, contacts: Iterable[tuple[int, int]]) -> list[list[int]]:
    parent = list(range(count))

    def find(index: int) -> int:
        while parent[index] != index:
            parent[index] = parent[parent[index]]
            index = parent[index]
        return index

    for first, second in contacts:
        left, right = find(first), find(second)
        if left != right:
            parent[right] = left
    groups: dict[int, list[int]] = defaultdict(list)
    for index in range(count):
        groups[find(index)].append(index)
    return sorted((sorted(group) for group in groups.values()), key=lambda group: (-len(group), group))


def _inferred_zone(name: str) -> str | None:
    if name.startswith("LOD") and any(prefix in name for prefix in FORWARD_PREFIXES):
        return "forward"
    return None


def semantic_errors(parts: Iterable[dict], base_bounds: dict) -> list[dict]:
    """Reject proposal parts whose centres lie on the wrong side of the base hull."""
    span = float(base_bounds["max"][2]) - float(base_bounds["min"][2])
    if span <= 0.0:
        return [{"error": "invalid_base_bounds", "bounds": base_bounds}]
    forward_limit = float(base_bounds["min"][2]) + span * 0.55
    rear_limit = float(base_bounds["max"][2]) - span * 0.55
    errors = []
    for part in parts:
        zone = part.get("placement_zone") or _inferred_zone(part["name"])
        if zone is None:
            continue
        center_z = bounds_center(part)[2]
        if (zone == "forward" and center_z > forward_limit + 1e-5) or (
            zone == "rear" and center_z < rear_limit - 1e-5
        ):
            errors.append({
                "error": "wrong_longitudinal_zone",
                "name": part["name"],
                "declared_zone": zone,
                "center_z": center_z,
                "forward_limit_z": forward_limit,
                "rear_limit_z": rear_limit,
            })
    return errors


def mesh_signature(vertices: Sequence[Sequence[float]], triangles: Sequence[Sequence[int]], precision: int = 5) -> str:
    """Hash triangle geometry independent of vertex numbering and object name."""
    def point(index: int) -> tuple[float, float, float]:
        values = []
        for value in vertices[index]:
            rounded = round(float(value), precision)
            values.append(0.0 if rounded == 0.0 else rounded)
        return tuple(values)

    canonical = sorted(tuple(sorted(point(index) for index in triangle)) for triangle in triangles)
    digest = hashlib.sha256()
    for triangle in canonical:
        digest.update(repr(triangle).encode("ascii"))
    return digest.hexdigest()


def _point_inside(tree, point, direction) -> bool:
    """Parity test for a closed BVH; near-surface cases are handled as contacts."""
    origin = point.copy()
    hits = 0
    for _ in range(64):
        location, _normal, _index, distance = tree.ray_cast(origin, direction, 10000.0)
        if location is None:
            break
        hits += 1
        origin = location + direction * max(1e-6, distance * 1e-7)
    return hits % 2 == 1


def _near_surface(first: dict, second: dict, tolerance: float) -> bool:
    for source, target in ((first, second), (second, first)):
        for point in source["samples"]:
            hit = target["tree"].find_nearest(point, tolerance)
            if hit[0] is not None:
                return True
    return False


def _evaluate_visible_parts(root, collection) -> list[dict]:
    import bpy
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree

    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    root_inverse = root.matrix_world.inverted()
    parts = []
    for obj in collection.objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
            continue
        evaluated = obj.evaluated_get(depsgraph)
        mesh = evaluated.to_mesh()
        mesh.calc_loop_triangles()
        matrix = root_inverse @ evaluated.matrix_world
        vertices = [matrix @ vertex.co for vertex in mesh.vertices]
        triangles = [tuple(triangle.vertices) for triangle in mesh.loop_triangles]
        if not vertices or not triangles:
            evaluated.to_mesh_clear()
            raise ValueError(f"Empty visible mesh: {obj.name}")
        lo = [min(vertex[axis] for vertex in vertices) for axis in range(3)]
        hi = [max(vertex[axis] for vertex in vertices) for axis in range(3)]
        edge_counts: dict[tuple[int, int], int] = defaultdict(int)
        centers = []
        for triangle in triangles:
            points = [vertices[index] for index in triangle]
            centers.append(sum(points, Vector()) / 3.0)
            for first, second in ((triangle[0], triangle[1]), (triangle[1], triangle[2]), (triangle[2], triangle[0])):
                edge_counts[tuple(sorted((first, second)))] += 1
        non_manifold_edges = sum(1 for count in edge_counts.values() if count != 2)
        part = {
            "name": obj.name,
            "min": lo,
            "max": hi,
            "placement_zone": obj.get("placement_zone"),
            "proposal_element": obj.get("proposal_element"),
            "signature": mesh_signature(vertices, triangles),
            "non_manifold_edges": non_manifold_edges,
            "tree": BVHTree.FromPolygons(vertices, triangles, all_triangles=True),
            "samples": vertices + centers,
            "center": Vector(bounds_center({"min": lo, "max": hi})),
        }
        parts.append(part)
        evaluated.to_mesh_clear()
    return sorted(parts, key=lambda part: part["name"])


def _evaluate_parts(root, collection) -> list[dict]:
    """Temporarily unhide a saved LOD so its evaluated world transforms are valid."""
    import bpy

    collection_state = (collection.hide_viewport, collection.hide_render)
    object_states = [(obj, obj.hide_get(), obj.hide_render) for obj in collection.objects]
    try:
        collection.hide_viewport = False
        collection.hide_render = False
        for obj, _hidden, _hide_render in object_states:
            obj.hide_set(False)
            obj.hide_render = False
        bpy.context.view_layer.update()
        return _evaluate_visible_parts(root, collection)
    finally:
        for obj, hidden, hide_render in object_states:
            obj.hide_set(hidden)
            obj.hide_render = hide_render
        collection.hide_viewport, collection.hide_render = collection_state
        bpy.context.view_layer.update()


def _public_part(part: dict) -> dict:
    return {
        "name": part["name"],
        "min": part["min"],
        "max": part["max"],
        "placement_zone": part.get("placement_zone"),
        "proposal_element": part.get("proposal_element"),
    }


def _audit_lod(parts: list[dict], tolerance: float) -> dict:
    duplicates = duplicate_groups(parts)
    open_meshes = [
        {"name": part["name"], "non_manifold_edges": part["non_manifold_edges"]}
        for part in parts if part["non_manifold_edges"]
    ]
    base = [part for part in parts if not part.get("proposal_element") and "__KX_" not in part["name"]]
    if not base:
        base = parts
    base_bounds = {
        "min": [min(part["min"][axis] for part in base) for axis in range(3)],
        "max": [max(part["max"][axis] for part in base) for axis in range(3)],
    }
    semantics = semantic_errors((_public_part(part) for part in parts), base_bounds)

    contacts: list[tuple[int, int]] = []
    contact_kind: dict[tuple[int, int], str] = {}
    for first_index, first in enumerate(parts):
        for second_index in range(first_index + 1, len(parts)):
            second = parts[second_index]
            if axis_gap(first, second) > tolerance:
                continue
            pair = (first_index, second_index)
            if first["tree"].overlap(second["tree"]):
                contacts.append(pair)
                contact_kind[pair] = "surface_intersection"
                continue
            if _near_surface(first, second, tolerance):
                contacts.append(pair)
                contact_kind[pair] = "surface_contact"
                continue
            if (
                axis_gap(first, second) <= 1e-6
                and not first["non_manifold_edges"]
                and not second["non_manifold_edges"]
            ):
                from mathutils import Vector
                direction = Vector((0.577, 0.369, 0.731)).normalized()
                if _point_inside(first["tree"], second["center"], direction) or _point_inside(second["tree"], first["center"], direction):
                    contacts.append(pair)
                    contact_kind[pair] = "embedded_volume"

    components = connected_components(len(parts), contacts)
    disconnected = []
    if len(components) > 1:
        for component in components:
            outside = [index for index in range(len(parts)) if index not in set(component)]
            nearest = None
            for index in component:
                for other in outside:
                    gap = axis_gap(parts[index], parts[other])
                    candidate = (gap, parts[index]["name"], parts[other]["name"])
                    if nearest is None or candidate < nearest:
                        nearest = candidate
            disconnected.append({
                "parts": [parts[index]["name"] for index in component],
                "nearest_axis_gap": nearest[0] if nearest else None,
                "nearest_from": nearest[1] if nearest else None,
                "nearest_to": nearest[2] if nearest else None,
            })
    errors = []
    errors.extend(f"open_or_non_manifold:{item['name']}:{item['non_manifold_edges']}" for item in open_meshes)
    errors.extend("duplicate_geometry:" + ",".join(group) for group in duplicates)
    errors.extend(f"disconnected_component:{','.join(item['parts'])}" for item in disconnected)
    errors.extend(f"wrong_zone:{item['name']}:{item['declared_zone']}" for item in semantics)
    return {
        "status": "passed" if not errors else "failed",
        "visible_parts": len(parts),
        "non_manifold_meshes": open_meshes,
        "duplicate_groups": duplicates,
        "connected_component_count": len(components),
        "disconnected_components": disconnected,
        "semantic_errors": semantics,
        "contact_edges": len(contacts),
        "contact_kind_counts": {
            kind: sum(1 for value in contact_kind.values() if value == kind)
            for kind in sorted(set(contact_kind.values()))
        },
        "base_bounds": base_bounds,
        "errors": errors,
    }


def audit_closed_assembly(asset_id: str, category: str, root, lod_collections: dict, tolerance: float = CONTACT_TOLERANCE) -> dict:
    """Audit closed solids for any explicitly reviewed asset category."""
    if not math.isfinite(tolerance) or tolerance < 0.0:
        raise ValueError("Assembly contact tolerance must be finite and non-negative")
    lod_reports = {
        lod: _audit_lod(_evaluate_parts(root, lod_collections[lod]), tolerance)
        for lod in ("LOD0", "LOD1", "LOD2")
    }
    errors = [f"{lod}:{error}" for lod, report in lod_reports.items() for error in report["errors"]]
    return {
        "schema_version": SCHEMA_VERSION,
        "asset_id": asset_id,
        "category": category,
        "status": "passed" if not errors else "failed",
        "contact_tolerance_world_units": tolerance,
        "coordinate_system": "+Y up, -Z forward, +X right; root-local World Units",
        "checks": [
            "closed_two_manifold_triangle_meshes",
            "exact_evaluated_duplicate_geometry",
            "physical_surface_or_embedded_volume_contact_graph",
            "declared_forward_rear_proposal_zones",
        ],
        "lods": lod_reports,
        "errors": errors,
    }


def audit_scene(asset_id: str, category: str, root, lod_collections: dict, tolerance: float = CONTACT_TOLERANCE) -> dict:
    if category != "ship":
        return {
            "schema_version": SCHEMA_VERSION,
            "asset_id": asset_id,
            "category": category,
            "status": "not_applicable",
            "reason": "ship_assembly_audit_only",
        }
    return audit_closed_assembly(asset_id, category, root, lod_collections, tolerance)


def audit_context(ctx, tolerance: float = CONTACT_TOLERANCE) -> dict:
    return audit_scene(ctx.asset_id, ctx.job["category"], ctx.root, ctx.lod_collections, tolerance)


def evaluate_assembly_report(report: dict) -> list[str]:
    """Recompute report errors instead of trusting a stored ``status`` string."""
    if report.get("status") == "not_applicable":
        return [] if report.get("reason") == "ship_assembly_audit_only" else ["invalid_not_applicable_report"]
    expected = []
    for lod, lod_report in report.get("lods", {}).items():
        expected.extend(f"{lod}:open_or_non_manifold:{item['name']}:{item['non_manifold_edges']}" for item in lod_report.get("non_manifold_meshes", []))
        expected.extend(f"{lod}:duplicate_geometry:{','.join(group)}" for group in lod_report.get("duplicate_groups", []))
        disconnected = lod_report.get("disconnected_components", [])
        expected.extend(f"{lod}:disconnected_component:{','.join(item['parts'])}" for item in disconnected)
        component_count = lod_report.get("connected_component_count")
        if component_count != 1 and not disconnected:
            expected.append(f"{lod}:missing_disconnected_component_details")
        if component_count == 1 and disconnected:
            expected.append(f"{lod}:inconsistent_connected_component_count")
        expected.extend(f"{lod}:wrong_zone:{item['name']}:{item['declared_zone']}" for item in lod_report.get("semantic_errors", []))
    expected_set = set(expected)
    recorded_set = set(report.get("errors", []))
    errors = list(expected)
    if recorded_set != expected_set:
        errors.append("report_error_list_mismatch")
    computed_status = "passed" if not expected else "failed"
    if report.get("status") != computed_status:
        errors.append(f"report_status_mismatch:declared={report.get('status')}:computed={computed_status}")
    if set(report.get("lods", {})) != {"LOD0", "LOD1", "LOD2"}:
        errors.append("report_lod_set_mismatch")
    return sorted(set(errors))


def assembly_fingerprint(report: dict) -> dict:
    """Stable build/reopen comparison, excluding timing and BVH contact counts."""
    return {
        "asset_id": report.get("asset_id"),
        "category": report.get("category"),
        "status": report.get("status"),
        "errors": sorted(report.get("errors", [])),
        "lods": {
            lod: {
                "visible_parts": lod_report.get("visible_parts"),
                "non_manifold_meshes": lod_report.get("non_manifold_meshes"),
                "duplicate_groups": lod_report.get("duplicate_groups"),
                "connected_component_count": lod_report.get("connected_component_count"),
                "semantic_errors": lod_report.get("semantic_errors"),
            }
            for lod, lod_report in report.get("lods", {}).items()
        },
    }
