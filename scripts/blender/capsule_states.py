"""Explicit graybox review states for escape-capsule assets.

Only the attached state is exported by the normal asset pipeline. Separated
geometry lives in STATE__ collections for reproducible previews and audits; it
is not a runtime state machine and implements no separation/recovery mechanic.
"""
from __future__ import annotations

import copy
from types import SimpleNamespace

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import components
from assembly_audit import audit_closed_assembly
from job_schema import load_expectations

LODS = ("LOD0", "LOD1", "LOD2")
STATES = ("attached", "separated")


def state_collection_name(asset_id: str, state: str, lod: str, prefix: str = "") -> str:
    if state not in STATES or lod not in LODS:
        raise ValueError(f"Invalid capsule review state {state}/{lod}")
    return f"{prefix}STATE__{state}__{lod}__{asset_id}"


def saved_state_collections(asset_id: str, prefix: str = "") -> dict[tuple[str, str], bpy.types.Collection]:
    result = {}
    for state in STATES:
        for lod in LODS:
            name = state_collection_name(asset_id, state, lod, prefix)
            collection = bpy.data.collections.get(name)
            if collection is not None:
                result[(state, lod)] = collection
    return result


def visible_objects(lod_collection, state_collection, state: str) -> list:
    if state not in STATES:
        raise ValueError(f"Unknown capsule review state {state}")
    objects = [
        obj for obj in lod_collection.objects
        if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
        and (state == "attached" or obj.get("capsule_state", "both") != "attached")
    ]
    if state == "separated" and state_collection is not None:
        objects.extend(
            obj for obj in state_collection.objects
            if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
        )
    return list(dict.fromkeys(objects))


def collision_objects(collision_collection, state: str) -> list:
    if state not in STATES:
        raise ValueError(f"Unknown capsule review state {state}")
    return [
        obj for obj in collision_collection.objects
        if obj.type == "MESH" and obj.get("navpoint_role") == "collision"
        and (state == "attached" or obj.get("capsule_state", "both") != "attached")
    ]


def _temporary_collection(name: str, objects: list):
    collection = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(collection)
    for obj in objects:
        collection.objects.link(obj)
    return collection


def audit_visible_state(asset_id: str, category: str, root, lod_collections: dict, state_collections: dict, state: str) -> dict:
    temporary = {}
    try:
        for lod in LODS:
            objects = visible_objects(lod_collections[lod], state_collections.get((state, lod)), state)
            temporary[lod] = _temporary_collection(f"AUDIT__{state}__{lod}__{asset_id}", objects)
        report = audit_closed_assembly(asset_id, category, root, temporary)
    finally:
        for collection in temporary.values():
            bpy.data.collections.remove(collection)
    report["review_state"] = state
    report["runtime_export"] = state == "attached"
    report["source_collections"] = {
        lod: state_collection_name(asset_id, state, lod)
        for lod in LODS if (state, lod) in state_collections
    }
    return report


def _mesh_data(root, obj, offset=(0.0, 0.0, 0.0)) -> dict:
    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = obj.evaluated_get(depsgraph)
    mesh = evaluated.to_mesh()
    try:
        mesh.calc_loop_triangles()
        transform = root.matrix_world.inverted() @ evaluated.matrix_world
        shift = Vector(offset)
        vertices = [transform @ vertex.co + shift for vertex in mesh.vertices]
        triangles = [tuple(triangle.vertices) for triangle in mesh.loop_triangles]
        edge_counts = {}
        for triangle in triangles:
            for first, second in ((triangle[0], triangle[1]), (triangle[1], triangle[2]), (triangle[2], triangle[0])):
                edge = tuple(sorted((first, second)))
                edge_counts[edge] = edge_counts.get(edge, 0) + 1
        non_manifold = sum(1 for count in edge_counts.values() if count != 2)
        bounds = None
        if vertices:
            bounds = {
                "min": [min(vertex[axis] for vertex in vertices) for axis in range(3)],
                "max": [max(vertex[axis] for vertex in vertices) for axis in range(3)],
            }
        return {
            "name": obj.name,
            "vertices": vertices,
            "triangles": triangles,
            "triangle_count": len(triangles),
            "non_manifold_edges": non_manifold,
            "bounds": bounds,
        }
    finally:
        evaluated.to_mesh_clear()


def _tree(data: dict):
    return BVHTree.FromPolygons(data["vertices"], data["triangles"], all_triangles=True)


def audit_collision(root, objects: list, visible_bounds: dict, state: str) -> dict:
    parts = [_mesh_data(root, obj) for obj in objects]
    errors = []
    open_parts = [
        {"name": part["name"], "non_manifold_edges": part["non_manifold_edges"]}
        for part in parts if not part["vertices"] or not part["triangles"] or part["non_manifold_edges"]
    ]
    errors.extend(f"open_or_empty_collision:{item['name']}" for item in open_parts)
    bounded = [part for part in parts if part["bounds"] is not None]
    bounds = None
    if bounded:
        bounds = {
            "min": [min(part["bounds"]["min"][axis] for part in bounded) for axis in range(3)],
            "max": [max(part["bounds"]["max"][axis] for part in bounded) for axis in range(3)],
        }
    else:
        errors.append("empty_collision_set")
    if bounds is not None:
        for axis in range(3):
            if bounds["min"][axis] > visible_bounds["min"][axis] + 0.05 or bounds["max"][axis] < visible_bounds["max"][axis] - 0.05:
                errors.append(f"collision_bounds_do_not_envelop_visible_{axis}")
    return {
        "review_state": state,
        "status": "passed" if not errors else "failed",
        "objects": [part["name"] for part in parts],
        "triangles": sum(part["triangle_count"] for part in parts),
        "bounds": bounds,
        "non_manifold_meshes": open_parts,
        "errors": errors,
        "check": "closed coarse collision union envelops the reviewed visible LOD0 bounds",
    }


def audit_clearance(ctx, review: dict) -> dict:
    lod = ctx.lod_collections["LOD0"]
    capsule_source = [
        obj for obj in lod.objects
        if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
        and obj.get("capsule_state") == "attached"
    ]
    obstacle_source = [
        obj for obj in lod.objects
        if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
        and obj.get("capsule_state", "both") != "attached"
    ]
    errors = []
    if not capsule_source:
        errors.append("no_attached_capsule_mesh")
    if not obstacle_source:
        errors.append("no_remaining_hull_obstacle_mesh")
    capsule = []
    default_dir = Vector(review["separation_direction"])
    for obj in capsule_source:
        raw_dir = obj.get("separation_direction")
        if raw_dir is None and obj.parent is not None:
            raw_dir = obj.parent.get("separation_direction")
        part_dir = Vector(raw_dir) if raw_dir is not None else default_dir
        if part_dir.length_squared <= 1e-12:
            part_dir = default_dir
        else:
            part_dir = part_dir.normalized()
        data = _mesh_data(ctx.root, obj)
        data["separation_direction"] = part_dir
        capsule.append(data)
    obstacles = [(obj.name, _tree(_mesh_data(ctx.root, obj))) for obj in obstacle_source]
    direction = default_dir
    samples = []
    overlaps = []
    for fraction in review["sample_fractions"]:
        offset = direction * (review["travel"] * fraction)
        sample_overlaps = []
        for part in capsule:
            part_offset = part["separation_direction"] * (review["travel"] * fraction)
            moved = dict(part)
            moved["vertices"] = [vertex + part_offset for vertex in part["vertices"]]
            tree = _tree(moved)
            for obstacle_name, obstacle_tree in obstacles:
                pairs = tree.overlap(obstacle_tree)
                if pairs:
                    item = {
                        "fraction": fraction,
                        "capsule": part["name"],
                        "obstacle": obstacle_name,
                        "overlapping_triangle_pairs": len(pairs),
                    }
                    overlaps.append(item)
                    sample_overlaps.append(item)
        samples.append({"fraction": fraction, "offset_root_local": list(offset), "overlap_count": len(sample_overlaps)})
    if overlaps:
        errors.append("sampled_separation_corridor_intersection")
    return {
        "status": "passed" if not errors else "failed",
        "direction_root_local": list(direction),
        "travel_world_units": review["travel"],
        "sample_fractions": review["sample_fractions"],
        "samples": samples,
        "overlaps": overlaps,
        "obstacle_parts": [obj.name for obj in obstacle_source],
        "hardpoint_positions_root_local": {
            item["id"]: item["local_position"] for item in ctx.hardpoints
        },
        "errors": errors,
        "proof_limit": "discrete evaluated-mesh BVH samples along the preliminary 3D direction; not a continuous clearance proof, simulation test or runtime mechanic",
    }


def _required_part_report(ctx, review: dict) -> dict:
    missing = []
    checked = {}
    for lod in LODS:
        collection = ctx.state_collections.get(("separated", lod))
        names = sorted(
            obj.name for obj in (collection.objects if collection else [])
            if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
        )
        checked[lod] = names
        for token in review["required_separated_parts"]:
            if not any(token in name for name in names):
                missing.append(f"{lod}:{token}")
    return {
        "status": "passed" if not missing else "failed",
        "required": review["required_separated_parts"],
        "parts": checked,
        "missing": missing,
    }


def audit_context(ctx) -> dict | None:
    expectations = load_expectations(ctx.job)
    if expectations["closed_assembly_review"]:
        report = audit_closed_assembly(ctx.asset_id, ctx.job["category"], ctx.root, ctx.lod_collections)
        return {
            "schema_version": 1,
            "asset_id": ctx.asset_id,
            "status": report["status"],
            "standalone": report,
            "runtime_mechanics_implemented": False,
        }
    review = expectations["capsule_review"]
    if review is None:
        return None
    attached = copy.deepcopy(ctx.assembly_audit)
    attached["review_state"] = "attached"
    attached["runtime_export"] = True
    separated = audit_visible_state(
        ctx.asset_id, ctx.job["category"], ctx.root,
        ctx.lod_collections, ctx.state_collections, "separated",
    )
    attached_collision = audit_collision(
        ctx.root, collision_objects(ctx.collision_collection, "attached"),
        attached["lods"]["LOD0"]["base_bounds"], "attached",
    )
    separated_collision = audit_collision(
        ctx.root, collision_objects(ctx.collision_collection, "separated"),
        separated["lods"]["LOD0"]["base_bounds"], "separated",
    )
    clearance = audit_clearance(ctx, review)
    required_parts = _required_part_report(ctx, review)
    reports = [attached, separated, attached_collision, separated_collision, clearance, required_parts]
    errors = [error for report in reports for error in report.get("errors", [])]
    return {
        "schema_version": 1,
        "asset_id": ctx.asset_id,
        "status": "passed" if not errors and all(report["status"] == "passed" for report in reports) else "failed",
        "attached": attached,
        "separated": separated,
        "collision": {"attached": attached_collision, "separated": separated_collision},
        "clearance": clearance,
        "required_separated_parts": required_parts,
        "errors": errors,
        "runtime_mechanics_implemented": False,
        "proof_limit": "graybox geometry review only; separated collections are not exported as a runtime state",
    }


def audit_saved_source(job: dict, root, lod_collections: dict, collision_collection, state_collections: dict, attached_report: dict, hardpoints: list) -> dict | None:
    ctx = SimpleNamespace(
        asset_id=job["asset_id"],
        job=job,
        root=root,
        lod_collections=lod_collections,
        collision_collection=collision_collection,
        state_collections=state_collections,
        assembly_audit=attached_report,
        hardpoints=hardpoints,
    )
    return audit_context(ctx)
