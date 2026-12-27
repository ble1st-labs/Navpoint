"""Blender background entry point for reproducible Navpoint asset groups.

Local:
  blender --background --factory-startup --threads 1 --python scripts/blender/build.py -- --group reference

The connected interactive scene is never used.  MCP callers open a disposable
copy in execute_blender_code_for_cli and execute this file in that background
process only.
"""
from __future__ import annotations

import argparse
import copy
import importlib.util
import json
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import bpy

from pipeline import (
    BuildContext, LODS, REPO_ROOT, build_manifest, export_glb, measure_asset,
    read_json, relative_path, reset_scene, save_source, source_visibility, write_json,
)
from previews import render_job_previews, render_preview
from assembly_audit import audit_context
from capsule_states import audit_context as audit_capsule_context
from recess import apply_recesses
import ship_proposals


def load_builder(relative_module: str, group: str):
    path = REPO_ROOT / relative_module
    spec = importlib.util.spec_from_file_location(f"navpoint_{group}_builders", path)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load builder module {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_job(path: Path) -> dict:
    job = read_json(path)
    if job.get("do_not_build"):
        raise ValueError(f"Schema example is explicitly not buildable: {path}")
    job["_repo_root"] = str(REPO_ROOT)
    job["_source_path"] = str(REPO_ROOT / job["source_path"])
    return job


def fragment_path(group: str, asset_id: str) -> Path:
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", asset_id)
    return REPO_ROOT / "assets" / "manifest.d" / group / f"{safe}.asset.json"


def build_one(job: dict, job_path: Path, group: str, module, produce=True, prefix="", offset=(0, 0, 0), reset=True):
    if reset:
        reset_scene()
    ctx = BuildContext(job, group, job_path, prefix=prefix, root_offset=offset)
    builder = module.BUILDERS[job["builder"]]
    builder(ctx)
    ship_proposals.apply(ctx)
    apply_recesses(ctx)
    ctx.assembly_audit = audit_context(ctx)
    destination = fragment_path(group, ctx.asset_id)
    audit_path = destination.with_name(destination.name.replace(".asset.json", ".assembly-audit.json"))
    if ctx.assembly_audit["status"] == "failed":
        if produce:
            write_json(audit_path, ctx.assembly_audit)
        details = "; ".join(error[:300] for error in ctx.assembly_audit["errors"][:8])
        raise ValueError(f"Assembly audit failed for {ctx.asset_id}: {details}")
    ctx.capsule_state_audit = audit_capsule_context(ctx)
    capsule_audit_path = destination.with_name(destination.name.replace(".asset.json", ".capsule-states.json"))
    if ctx.capsule_state_audit is not None and ctx.capsule_state_audit["status"] == "failed":
        if produce:
            write_json(capsule_audit_path, ctx.capsule_state_audit)
        details = "; ".join(error[:300] for error in ctx.capsule_state_audit.get("errors", [])[:8])
        raise ValueError(f"Capsule state audit failed for {ctx.asset_id}: {details}")
    if not produce:
        source_visibility(ctx, "LOD0")
        return ctx

    source_path = Path(job["_source_path"])
    save_source(ctx, source_path)
    measurements = measure_asset(ctx)
    outputs = []
    runtime_prefix = REPO_ROOT / job["runtime_prefix"]
    for lod in LODS:
        output_path = Path(f"{runtime_prefix}.{lod.lower()}.glb")
        outputs.append(export_glb(ctx, output_path, lod=lod))
    outputs.append(export_glb(ctx, Path(f"{runtime_prefix}_collision.glb"), collision=True))
    previews = render_job_previews(ctx)
    manifest = build_manifest(ctx, measurements, outputs, source_path, previews)
    write_json(destination, manifest)
    write_json(audit_path, ctx.assembly_audit)
    if ctx.capsule_state_audit is not None:
        write_json(capsule_audit_path, ctx.capsule_state_audit)
    return {
        "asset_id": ctx.asset_id,
        "source": relative_path(source_path),
        "manifest_fragment": relative_path(destination),
        "triangles": {lod: measurements["lods"][lod]["triangles"] for lod in LODS},
        "collision_triangles": measurements["collision"]["triangles"],
        "bounds": {lod: measurements["lods"][lod]["bounds"] for lod in LODS},
        "outputs": [item["path"] for item in outputs],
        "previews": [item["path"] for item in previews],
        "editable_parts": manifest["source_editability"]["separate_mesh_parts"],
        "unapplied_modifiers": manifest["source_editability"]["unapplied_triangulate_modifiers"] + manifest["source_editability"]["unapplied_bevel_modifiers"],
    }


def build_group(group: str, skip_comparison=False, skip_previews=False, comparison_only=False) -> dict:
    group_path = REPO_ROOT / "scripts" / "blender" / "jobs" / group / "group.json"
    config = read_json(group_path)
    if config["group"] != group:
        raise ValueError("Group name mismatch")
    module = load_builder(config["builder_module"], group)
    jobs = [(REPO_ROOT / relative, load_job(REPO_ROOT / relative)) for relative in config["jobs"]]
    summaries = []
    if not comparison_only:
        for job_path, original in jobs:
            job = copy.deepcopy(original)
            if skip_previews:
                job["previews"] = []
            summaries.append(build_one(job, job_path, group, module))
    comparison_result = None
    comparison = config.get("comparison")
    if comparison and not skip_comparison:
        reset_scene()
        by_id = {job["asset_id"]: (path, job) for path, job in jobs}
        contexts = []
        for asset_id, prefix, offset in zip(comparison["job_ids"], comparison["prefixes"], comparison["offsets"]):
            job_path, original = by_id[asset_id]
            job = copy.deepcopy(original)
            ctx = build_one(job, job_path, group, module, produce=False, prefix=prefix, offset=offset, reset=False)
            contexts.append(ctx)
        getattr(module, comparison["builder"])(contexts)
        comparison_result = render_preview(
            contexts,
            str(REPO_ROOT / comparison["output"]),
            "comparison",
            width=960,
            height=480,
            comparison_labels=True,
        )
        comparison_result["description"] = comparison["description"]
        write_json(
            REPO_ROOT / "assets" / "manifest.d" / group / "shared-previews.json",
            {"group": group, "previews": [comparison_result]},
        )
    return {"status": "ok", "group": group, "blender_version": bpy.app.version_string, "assets": summaries, "comparison": comparison_result}


def build_single(job_relative: str, skip_previews=False) -> dict:
    job_path = (REPO_ROOT / job_relative).resolve()
    group_path = job_path.parent / "group.json"
    config = read_json(group_path)
    group = config["group"]
    module = load_builder(config["builder_module"], group)
    job = load_job(job_path)
    if skip_previews:
        job["previews"] = []
    summary = build_one(job, job_path, group, module)
    return {"status": "ok", "group": group, "blender_version": bpy.app.version_string, "assets": [summary], "comparison": None}


def main() -> dict:
    parser = argparse.ArgumentParser()
    selection = parser.add_mutually_exclusive_group(required=True)
    selection.add_argument("--group")
    selection.add_argument("--job")
    parser.add_argument("--skip-comparison", action="store_true")
    parser.add_argument("--skip-previews", action="store_true")
    parser.add_argument("--comparison-only", action="store_true", help="Only rebuild the shared preview; do not touch asset sources/exports/manifests")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
    if args.group:
        if not re.fullmatch(r"[a-z0-9][a-z0-9_-]*", args.group):
            parser.error("Invalid group name")
        return build_group(args.group, args.skip_comparison, args.skip_previews, args.comparison_only)
    if args.comparison_only:
        parser.error("--comparison-only requires --group")
    return build_single(args.job, args.skip_previews)


if __name__ == "__main__":
    RESULT = main()
    print("NAVPOINT_BUILD_RESULT=" + json.dumps(RESULT, sort_keys=True))
    # MCP execute_blender_code_for_cli returns this variable.
    result = RESULT
