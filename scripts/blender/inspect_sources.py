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

from job_schema import FAMILIES, role_in_family
from pipeline import LODS, REPO_ROOT, read_json, relative_path, sha256, write_json


def inspect_source(job: dict, group: str) -> dict:
    asset_id = job["asset_id"]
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
        **{lod: bpy.data.collections.get(f"{lod}__{asset_id}") for lod in LODS},
    }
    missing = [name for name, collection in collections.items() if collection is None]
    if missing:
        raise ValueError(f"Missing collections for {asset_id}: {missing}")
    owned = [collections["collision"], collections["debug"], *(collections[lod] for lod in LODS)]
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
        "unapplied_triangulate_modifiers": sum(1 for obj in meshes for mod in obj.modifiers if mod.type == "TRIANGULATE"),
        "unapplied_bevel_modifiers": sum(1 for obj in meshes for mod in obj.modifiers if mod.type == "BEVEL"),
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
    }


def main() -> dict:
    parser = argparse.ArgumentParser()
    parser.add_argument("--group", required=True)
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
    config = read_json(REPO_ROOT / "scripts" / "blender" / "jobs" / args.group / "group.json")
    reports = []
    for relative in config["jobs"]:
        reports.append(inspect_source(read_json(REPO_ROOT / relative), args.group))
    result = {
        "status": "passed",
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
    print("NAVPOINT_SOURCE_CHECK=passed")
