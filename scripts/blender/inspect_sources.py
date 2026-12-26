"""Reopen saved Blender sources and verify persistent editability without saving."""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.dont_write_bytecode = True
SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import bpy

from assembly_audit import audit_scene
from capsule_states import audit_saved_source, saved_state_collections
from job_schema import FAMILIES, load_expectations, role_in_family
from pipeline import LODS, REPO_ROOT, read_json, relative_path, sha256, write_json


def inspect_source(job: dict, group: str) -> dict:
    asset_id = job["asset_id"]
    expectations = load_expectations(job)
    source = REPO_ROOT / job["source_path"]
    bpy.ops.wm.open_mainfile(filepath=str(source))
    safe = asset_id.replace(".", "_")
    fragment_candidates = list((REPO_ROOT / "assets" / "manifest.d" / group).glob("*.asset.json"))
    manifest = None
    for candidate in fragment_candidates:
        data = read_json(candidate)
        if data.get("asset_id") == asset_id:
            manifest = data
            break
    if manifest is None:
        raise ValueError(f"Manifest fragment not found for {asset_id}")
    if sha256(source) != manifest["source_sha256"]:
        raise ValueError(f"Saved source hash differs from manifest for {asset_id}")
    roots = [obj for obj in bpy.data.objects if obj.get("navpoint_role") == "asset_root" and obj.get("asset_id") == asset_id]
    if len(roots) != 1:
        raise ValueError(f"Expected one asset root for {asset_id}, got {len(roots)}")
    collections = {
        "frames": bpy.data.collections.get(f"FRAMES__{asset_id}"),
        "collision": bpy.data.collections.get(f"COLLISION__{asset_id}"),
        "debug": bpy.data.collections.get(f"DEBUG__{asset_id}"),
        "construction": bpy.data.collections.get(f"CONSTRUCTION__{asset_id}"),
        **{lod: bpy.data.collections.get(f"{lod}__{asset_id}") for lod in LODS},
    }
    missing = [name for name, collection in collections.items() if collection is None and name != "construction"]
    if missing:
        raise ValueError(f"Missing collections for {asset_id}: {missing}")
    state_collections = saved_state_collections(asset_id)
    owned = [
        collections["collision"], collections["debug"],
        *(collections[lod] for lod in LODS), *state_collections.values(),
    ]
    if collections["construction"] is not None:
        owned.append(collections["construction"])
    meshes = list(dict.fromkeys(obj for collection in owned for obj in collection.objects if obj.type == "MESH"))
    if len(meshes) < 2:
        raise ValueError(f"Source {asset_id} is an impermissible single joined mesh")
    shared = [obj.name for obj in meshes if obj.data.users != 1]
    missing_triangulate = [obj.name for obj in meshes if not any(mod.type == "TRIANGULATE" for mod in obj.modifiers)]
    bad_editability = [obj.name for obj in meshes if obj.get("source_editability") != "separate_part_unapplied_modifiers"]
    bad_transforms = [
        obj.name for obj in meshes
        if any(abs(value - 1.0) > 1e-6 for value in obj.scale)
        or any(abs(value) > 1e-6 for value in obj.rotation_euler)
        or any(abs(value) > 1e-6 for value in obj.location)
    ]
    preview_objects = [obj.name for obj in bpy.data.objects if obj.name.startswith("PREVIEW__")]
    if shared or missing_triangulate or bad_editability or bad_transforms or preview_objects:
        raise ValueError(
            f"Persistent source audit failed for {asset_id}: shared={shared}, "
            f"missing_triangulate={missing_triangulate}, bad_editability={bad_editability}, "
            f"bad_transforms={bad_transforms}, preview_objects={preview_objects}"
        )
    collision = [obj for obj in collections["collision"].objects if obj.type == "MESH"]
    if not collision or any(obj.get("navpoint_role") != "collision" or not obj.get("collision_shape") for obj in collision):
        raise ValueError(f"Invalid collision objects in {asset_id}")
    if any(not obj.name.startswith(f"COL__{asset_id}__") for obj in collision):
        raise ValueError(f"Collision naming contract failed in {asset_id}")
    frames = [obj for obj in collections["frames"].objects if obj.type == "EMPTY"]
    expected_frames = {
        family: {item["id"] for item in manifest.get(family, [])}
        for family in FAMILIES
    }
    actual_frames = {
        family: {
            obj.name for obj in frames
            if role_in_family(obj.get("navpoint_role"), family)
        }
        for family in FAMILIES
    }
    for family in FAMILIES:
        if actual_frames[family] != expected_frames[family]:
            raise ValueError(
                f"{family} frames differ in saved source {asset_id}: "
                f"expected={sorted(expected_frames[family])}, actual={sorted(actual_frames[family])}"
            )
    recess_specs = expectations["recesses"]
    construction = collections["construction"]
    construction_objects = list(construction.objects) if construction is not None else []
    if recess_specs and construction is None:
        raise ValueError(f"{asset_id}: declared recesses have no CONSTRUCTION collection")
    cutters = {obj.get("recess_id"): obj for obj in construction_objects if obj.type == "MESH"}
    expected_cutter_ids = {spec["id"] for spec in recess_specs}
    if set(cutters) != expected_cutter_ids or any(obj.get("navpoint_role") != "construction" for obj in construction_objects):
        raise ValueError(f"{asset_id}: construction cutter set differs from job: {sorted(cutters)} vs {sorted(expected_cutter_ids)}")
    recess_report_lods = {}
    for spec in recess_specs:
        cutter = cutters[spec["id"]]
        if not cutter.hide_render or not cutter.name.startswith("CUT__"):
            raise ValueError(f"{asset_id}/{spec['id']}: cutter must be hidden and named CUT__")
        for lod in spec["lods"]:
            marker = f"{lod}__"
            targets = []
            for obj in collections[lod].objects:
                if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
                    continue
                base = obj.name.split(marker, 1)[1] if marker in obj.name else obj.name
                if any(base.startswith(prefix) for prefix in spec["targets"]):
                    targets.append(obj)
            modifiers = [
                (obj, modifier) for obj in targets for modifier in obj.modifiers
                if modifier.type == "BOOLEAN" and modifier.name == f"EDIT_Recess__{spec['id']}"
            ]
            if not targets or not modifiers:
                raise ValueError(f"{asset_id}/{spec['id']} {lod}: persistent recess target/modifier missing")
            for obj, modifier in modifiers:
                triangulate = next((index for index, item in enumerate(obj.modifiers) if item.type == "TRIANGULATE"), None)
                index = next(index for index, item in enumerate(obj.modifiers) if item == modifier)
                if modifier.object != cutter or modifier.operation != "DIFFERENCE" or modifier.solver != "EXACT" or triangulate is None or index > triangulate:
                    raise ValueError(f"{asset_id}/{spec['id']} {lod}: invalid non-destructive modifier stack on {obj.name}")
            recess_report_lods[f"{spec['id']}:{lod}"] = {
                "cutter": cutter.name,
                "targets": sorted(obj.name for obj in targets),
                "modifiers": sorted(modifier.name for _obj, modifier in modifiers),
            }
    lod_collections = {lod: collections[lod] for lod in LODS}
    assembly_report = audit_scene(asset_id, job["category"], roots[0], lod_collections)
    capsule_report = audit_saved_source(
        job, roots[0], lod_collections, collections["collision"], state_collections,
        assembly_report, manifest.get("hardpoints", []),
    )
    for lod in LODS:
        visible = [obj for obj in collections[lod].objects if obj.type == "MESH" and obj.get("navpoint_role") == "visible"]
        if len(visible) < 2:
            raise ValueError(f"{asset_id} {lod} lacks separate editable visible parts")
    return {
        "asset_id": asset_id,
        "source": relative_path(source),
        "source_sha256": sha256(source),
        "persistent_reopen": "passed",
        "separate_mesh_parts": len(meshes),
        "visible_parts": {
            lod: len([obj for obj in collections[lod].objects if obj.type == "MESH" and obj.get("navpoint_role") == "visible"])
            for lod in LODS
        },
        "visible_part_names": {
            lod: sorted(obj.name for obj in collections[lod].objects if obj.type == "MESH" and obj.get("navpoint_role") == "visible")
            for lod in LODS
        },
        "state_part_names": {
            state: {
                lod: sorted(
                    obj.name for obj in state_collections[(state, lod)].objects
                    if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
                ) if (state, lod) in state_collections else []
                for lod in LODS
            }
            for state in ("attached", "separated")
        },
        "unapplied_triangulate_modifiers": sum(1 for obj in meshes for mod in obj.modifiers if mod.type == "TRIANGULATE"),
        "unapplied_bevel_modifiers": sum(1 for obj in meshes for mod in obj.modifiers if mod.type == "BEVEL"),
        "unapplied_recess_boolean_modifiers": sum(
            1 for obj in meshes for mod in obj.modifiers
            if mod.type == "BOOLEAN" and mod.name.startswith("EDIT_Recess__")
        ),
        "hardpoint_frames": sorted(actual_frames["hardpoints"]),
        "mount_frames": sorted(actual_frames["mounts"]),
        "pivot_frames": sorted(actual_frames["pivots"]),
        "pivot_roles": {
            obj.name: obj.get("navpoint_role")
            for obj in sorted(frames, key=lambda item: item.name)
            if role_in_family(obj.get("navpoint_role"), "pivots")
        },
        "muzzle_frames": sorted(actual_frames["muzzles"]),
        "anchor_frames": sorted(actual_frames["anchors"]),
        "collision_objects": len(collision),
        "debug_collection_separate": True,
        "preview_objects_saved": preview_objects,
        "destructive_join_used": False,
        "destructive_modifier_apply_used": False,
        "construction_objects": sorted(obj.name for obj in construction_objects),
        "recess_audit": {
            "status": "passed" if recess_specs else "not_applicable",
            "mode": "persistent_unapplied_exact_boolean_before_triangulate",
            "checks": recess_report_lods,
        },
        "assembly_audit": assembly_report,
        "capsule_states": capsule_report,
    }


def main() -> dict:
    parser = argparse.ArgumentParser()
    parser.add_argument("--group", required=True)
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
    config = read_json(REPO_ROOT / "scripts" / "blender" / "jobs" / args.group / "group.json")
    reports = []
    for relative in config["jobs"]:
        reports.append(inspect_source(read_json(REPO_ROOT / relative), args.group))
    status = "passed" if all(
        report["assembly_audit"]["status"] in ("passed", "not_applicable")
        and report["recess_audit"]["status"] in ("passed", "not_applicable")
        and (report["capsule_states"] is None or report["capsule_states"]["status"] == "passed")
        for report in reports
    ) else "failed"
    result = {
        "status": status,
        "group": args.group,
        "blender_version": bpy.app.version_string,
        "sources_saved_during_check": False,
        "assets": reports,
    }
    write_json(REPO_ROOT / "assets" / "manifest.d" / args.group / "source-verification.json", result)
    return result


if __name__ == "__main__":
    RESULT = main()
    result = RESULT
    print(f"NAVPOINT_SOURCE_CHECK={RESULT['status']}")
    if RESULT["status"] != "passed":
        raise SystemExit(1)
