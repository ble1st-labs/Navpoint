#!/usr/bin/env python3
"""Add group-local proposal/performance/build metadata after the Blender build.

This script never touches binaries, the root manifest, other groups, or shared
pipeline files. Run it before scripts/blender/finalize.py --group ship_06_spaehpfeil.
"""
from __future__ import annotations

import argparse
import copy
import json
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[4]
GROUP = "ship_06_spaehpfeil"
JOB_RELATIVE = "scripts/blender/jobs/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.json"
BUILD_NOTE = (
    "Build-Ausführung offen dokumentiert: Initiale und Review-Builds liefen im isolierten "
    "Blender-MCP-CLI-Prozess. Nach einem MCP-Timeout und anschließendem Transportausfall "
    "wurde der finale korrigierte Stand mit demselben build.py in einem separaten "
    "blender--background-Prozess erzeugt. Ein finaler MCP-Wiederhollauf und ein echter "
    "Reproducibility-Wiederholtest bleiben offen; die interaktive Benutzerszene wurde nicht verändert."
)


def read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, data) -> None:
    path.write_text(json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--group", required=True)
    args = parser.parse_args()
    if args.group != GROUP:
        raise ValueError(f"This group-local enrichment is restricted to {GROUP}")
    config = read_json(REPO_ROOT / "scripts/blender/jobs" / GROUP / "group.json")
    if config.get("jobs") != [JOB_RELATIVE]:
        raise ValueError("Unexpected group job set")
    job = read_json(REPO_ROOT / JOB_RELATIVE)
    asset_id = job["asset_id"]
    fragment = REPO_ROOT / "assets/manifest.d" / GROUP / f"{asset_id}.asset.json"
    asset = read_json(fragment)
    if asset.get("asset_id") != asset_id:
        raise ValueError("Manifest fragment asset_id mismatch")

    for key in (
        "geometry",
        "geometry_provenance",
        "hardpoint_counts",
        "design_geometry",
        "design_transforms",
        "catalog_geometry_source",
        "style_references",
        "reference_only_inputs",
    ):
        asset[key] = copy.deepcopy(job[key])

    nodes = {output["lod"]: output["runtime_mesh_nodes"] for output in asset["outputs"]}
    triangles = {lod: asset["lod"][lod]["triangles"] for lod in ("LOD0", "LOD1", "LOD2")}
    target = copy.deepcopy(job["performance_working_target"])
    target.update({
        "actual_runtime_mesh_nodes": nodes,
        "lod0_within_working_target": nodes["LOD0"] <= target["lod0_runtime_mesh_nodes_approx_max"],
        "lod1_percent_of_lod0_triangles": 100.0 * triangles["LOD1"] / triangles["LOD0"],
        "lod2_percent_of_lod0_triangles": 100.0 * triangles["LOD2"] / triangles["LOD0"],
        "collision_runtime_mesh_nodes": nodes["COLLISION"],
        "note": "Istwerte aus dem finalen Export; das Node-Ziel bleibt eine Arbeitshypothese, kein Spielwert.",
    })
    asset["performance_working_target"] = target
    notes = asset.setdefault("design", {}).setdefault("notes", [])
    if BUILD_NOTE not in notes:
        notes.append(BUILD_NOTE)
    verification = asset.setdefault("verification", {})
    verification.update({
        "headless_build": "passed",
        "final_build_process": "isolated_blender_background_cli_after_mcp_transport_failure",
        "mcp_initial_and_review_builds": "passed",
        "mcp_final_repeat": "open_transport_unavailable",
        "reproducibility_repeat_test": "not_performed_open",
        "runtime_tested": False,
        "device_tested": False,
        "runtime_verified": False,
    })
    asset["manifest_enrichment"] = {
        "script": "scripts/blender/jobs/ship_06_spaehpfeil/enrich_manifest.py",
        "command": "python3 scripts/blender/jobs/ship_06_spaehpfeil/enrich_manifest.py --group ship_06_spaehpfeil",
        "scope": "group_local_metadata_only",
        "root_manifest_written": False,
    }
    write_json(fragment, asset)
    print(json.dumps({
        "status": "ok",
        "group": GROUP,
        "asset_id": asset_id,
        "fragment": fragment.relative_to(REPO_ROOT).as_posix(),
        "runtime_mesh_nodes": nodes,
        "triangles": triangles,
        "root_manifest_written": False,
    }, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
