#!/usr/bin/env python3
"""Independent group-local JSON/Python/whitespace/hash/Git integrity checks."""
from __future__ import annotations

import argparse
import ast
import hashlib
import importlib.util
import json
import struct
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO_ROOT = Path(__file__).resolve().parents[4]
GROUP = "ship_06_spaehpfeil"
ASSET_ID = "ship.concept.06.spaehpfeil"
JOB_RELATIVE = f"scripts/blender/jobs/{GROUP}/{ASSET_ID}.json"
OWN_PREFIXES = (
    f"scripts/blender/jobs/{GROUP}/",
    f"assets/blender/{GROUP}/",
    f"assets/runtime/{GROUP}/",
    f"assets/previews/{GROUP}/",
    f"assets/manifest.d/{GROUP}/",
)
TEXT_SUFFIXES = {".py", ".json", ".md"}
FORBIDDEN_SUFFIXES = {".blend1", ".blend2", ".pyc", ".pyo", ".tmp", ".bak"}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def load_inventory(path: Path):
    lines = path.read_text(encoding="utf-8").splitlines()
    entries = {}
    for line in lines[1:]:
        digest, name = line.split("  ", 1)
        entries[name] = digest
    return lines[0], entries


def glb_document(path: Path):
    data = path.read_bytes()
    magic, version, total = struct.unpack_from("<4sII", data, 0)
    if magic != b"glTF" or version != 2 or total != len(data):
        raise ValueError(f"Invalid GLB header: {path}")
    length, kind = struct.unpack_from("<I4s", data, 12)
    if kind != b"JSON" or 20 + length > len(data):
        raise ValueError(f"Invalid GLB JSON chunk: {path}")
    return json.loads(data[20:20 + length].rstrip(b" \t\r\n\0").decode("utf-8"))


def glb_mesh_metrics(document: dict):
    nodes = document.get("nodes", [])
    mesh_nodes = [node for node in nodes if "mesh" in node]
    triangles = 0
    for node in mesh_nodes:
        mesh = document["meshes"][node["mesh"]]
        for primitive in mesh["primitives"]:
            if primitive.get("mode", 4) != 4:
                raise ValueError("Non-triangle primitive")
            if "indices" in primitive:
                count = document["accessors"][primitive["indices"]]["count"]
            else:
                count = document["accessors"][primitive["attributes"]["POSITION"]]["count"]
            if count % 3:
                raise ValueError("Incomplete triangle list")
            triangles += count // 3
    return mesh_nodes, triangles


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--foreign-before", type=Path, required=True)
    parser.add_argument("--foreign-after", type=Path, required=True)
    args = parser.parse_args()
    passed, errors, notes = [], [], []

    def check(condition: bool, label: str) -> None:
        (passed if condition else errors).append(label)

    job_dir = REPO_ROOT / "scripts/blender/jobs" / GROUP
    manifest_dir = REPO_ROOT / "assets/manifest.d" / GROUP
    job = read_json(REPO_ROOT / JOB_RELATIVE)
    config = read_json(job_dir / "group.json")
    fragment = read_json(manifest_dir / f"{ASSET_ID}.asset.json")
    group_manifest = read_json(manifest_dir / "manifest.json")
    source_report_document = read_json(manifest_dir / "source-verification.json")
    source_report = source_report_document["assets"][0]
    visual = read_json(manifest_dir / "visual-review.json")
    verification = read_json(manifest_dir / "verification.json")

    check(config.get("group") == GROUP and config.get("jobs") == [JOB_RELATIVE], "group.json contains exactly the one own job")
    check(config.get("builder_module") == f"scripts/blender/jobs/{GROUP}/builders.py", "builder module is group-local")
    check(job.get("asset_id") == ASSET_ID and job.get("aliases") == [], "canonical single asset ID without aliases")
    check(group_manifest.get("asset_ids") == [ASSET_ID] and len(group_manifest.get("assets", [])) == 1, "group manifest contains exactly one asset")
    check(job.get("status") in ("graybox", "in_review") and fragment.get("status") == job.get("status"), "graybox/in_review status only")
    check(fragment.get("verification", {}).get("runtime_verified") is False and fragment.get("verification", {}).get("runtime_tested") is False, "no runtime verification claimed")

    for path in sorted(job_dir.glob("*.py")):
        try:
            ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
            passed.append(f"Python AST: {path.name}")
        except SyntaxError as exc:
            errors.append(f"Python AST {path.name}: {exc}")
    for path in sorted((*job_dir.glob("*.json"), *manifest_dir.glob("*.json"))):
        try:
            read_json(path)
            passed.append(f"JSON parse: {path.relative_to(REPO_ROOT)}")
        except Exception as exc:
            errors.append(f"JSON parse {path}: {exc}")
    whitespace_issues = []
    artifact_issues = []
    for prefix in OWN_PREFIXES:
        for path in (REPO_ROOT / prefix).rglob("*"):
            if path.is_dir() and path.name in ("__pycache__", ".cache"):
                artifact_issues.append(str(path.relative_to(REPO_ROOT)))
            if not path.is_file():
                continue
            relative = path.relative_to(REPO_ROOT).as_posix()
            if path.suffix in FORBIDDEN_SUFFIXES or path.name.endswith("~"):
                artifact_issues.append(relative)
            if path.suffix in TEXT_SUFFIXES:
                data = path.read_bytes()
                text = data.decode("utf-8")
                if b"\r" in data or not data.endswith(b"\n"):
                    whitespace_issues.append(f"{relative}: line ending/final newline")
                for number, line in enumerate(text.splitlines(), 1):
                    if line != line.rstrip() or "\t" in line:
                        whitespace_issues.append(f"{relative}:{number}: whitespace")
    check(not whitespace_issues, f"own text whitespace/final newlines clean: {whitespace_issues}")
    check(not artifact_issues, f"no own caches/backups/temp artifacts: {artifact_issues}")

    sys.path.insert(0, str(REPO_ROOT / "scripts/blender"))
    from job_schema import load_expectations
    expectations = load_expectations(job)
    check(expectations["hardpoint_mode"] == "catalog_proposal", "job schema mode is catalog_proposal")
    check(expectations["debug_hardpoint_labels"] == ["F0", "S0", "S1"], "job-derived debug labels F0/S0/S1")
    spec = importlib.util.spec_from_file_location("ship06_integrity_catalog", job_dir / "catalog.py")
    catalog = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(catalog)
    expected_hardpoints = catalog.concept_hardpoints()
    check(job.get("geometry") == catalog.concept_geometry(), "job geometry matches binary32 proposal formula")
    check(job.get("geometry_provenance") == catalog.geometry_provenance(), "job provenance matches catalog arithmetic")
    check(len(fragment.get("hardpoints", [])) == 3, "exactly three manifest hardpoints")
    for expected, actual in zip(expected_hardpoints, fragment.get("hardpoints", [])):
        hp_id = expected["id"]
        check(actual.get("id") == hp_id, f"hardpoint ID/order {hp_id}")
        check(actual.get("local_position") == expected["local_position"], f"hardpoint formula position {hp_id}")
        check(actual.get("local_direction") == [0.0, 0.0, -1.0], f"hardpoint -Z direction {hp_id}")
        check(actual.get("transform_source") == "catalog_proposal" and actual.get("simulation_definition") is None, f"concept provenance {hp_id}")
        check(actual.get("physical_socket_required") is True, f"physical socket required {hp_id}")
    kinds = [item["hardpoint_type"] for item in fragment.get("hardpoints", [])]
    check((kinds.count("Fixed"), kinds.count("Turret"), kinds.count("Missile"), kinds.count("Utility")) == (1, 0, 0, 2), "exact 1F/0T/0M/2U")
    check(all(not fragment.get(family) for family in ("mounts", "pivots", "muzzles", "anchors")), "no mounts/pivots/muzzles/anchors")
    provenance = fragment.get("geometry_provenance", {})
    check(provenance.get("baseline_length") == 23.0 and provenance.get("proposed_length") == 36.0 and provenance.get("length_delta") == 13.0, "manifest length deviation 23->36/+13")
    check(fragment.get("style_references", {}).get("revision") == "18c7e717c8bccf218556fd0eb0454be7ee34676b", "Space Adventure source revision documented")
    check(fragment.get("style_references", {}).get("functions") == ["falcon()", "swift()", "warden()"], "requested style functions documented")

    source = REPO_ROOT / fragment["source"]
    source_files = list((REPO_ROOT / f"assets/blender/{GROUP}").glob("*"))
    check(len(source_files) == 1 and source_files[0] == source and source.read_bytes()[:7] == b"BLENDER", "exactly one editable BLEND source")
    check(sha256(source) == fragment["source_sha256"] == source_report["source_sha256"] == visual["source_sha256"], "source SHA-256 coherent everywhere")
    check(source_report.get("persistent_reopen") == "passed" and source_report_document.get("sources_saved_during_check") is False, "persistent source reopen passed without saving")
    check(source_report.get("separate_mesh_parts") == source_report.get("unapplied_triangulate_modifiers"), "every persistent mesh part retains unapplied triangulate")
    check(source_report.get("unapplied_bevel_modifiers", 0) > 0, "unapplied EDIT_Bevel modifiers persist")
    check(not source_report.get("preview_objects_saved") and source_report.get("debug_collection_separate") is True, "no preview objects saved; debug collection separate")
    check(source_report.get("destructive_join_used") is False and source_report.get("destructive_modifier_apply_used") is False, "no destructive join/apply reported")
    check(fragment.get("source_editability", {}).get("shared_mesh_datablocks") == [], "no shared mesh datablocks in editable source")

    output_by_lod = {output["lod"]: output for output in fragment["outputs"]}
    check(set(output_by_lod) == {"LOD0", "LOD1", "LOD2", "COLLISION"} and len(fragment["outputs"]) == 4, "three LOD GLBs plus one collision GLB")
    runtime_nodes = {}
    triangles = {}
    for lod, output in output_by_lod.items():
        path = REPO_ROOT / output["path"]
        check(path.is_file() and sha256(path) == output["sha256"] and path.stat().st_size == output["bytes"], f"{lod} output hash/bytes")
        check(output.get("source") == fragment["source"], f"{lod} output references editable source")
        document = glb_document(path)
        mesh_nodes, triangle_count = glb_mesh_metrics(document)
        runtime_nodes[lod] = len(mesh_nodes)
        triangles[lod] = triangle_count
        check(len(mesh_nodes) == output["runtime_mesh_nodes"], f"{lod} independent runtime mesh-node count")
        expected_triangles = fragment["collision"]["triangles"] if lod == "COLLISION" else fragment["lod"][lod]["triangles"]
        check(triangle_count == expected_triangles, f"{lod} independent triangle count")
        roles = [node.get("extras", {}).get("navpoint_role") for node in mesh_nodes]
        if lod == "COLLISION":
            check(all(role == "collision" for role in roles), "collision GLB contains collision-only meshes")
            check(all(node.get("extras", {}).get("collision_shape") in ("box", "cylinder", "convex_hull") for node in mesh_nodes), "collision shapes declared")
        else:
            check(all(role == "visible" for role in roles), f"{lod} visible-only mesh roles")
            check(not document.get("images") and not document.get("textures"), f"{lod} untextured export")
            hardpoint_ids = {node.get("name") for node in document.get("nodes", []) if node.get("extras", {}).get("navpoint_role") == "hardpoint"}
            check(hardpoint_ids == {item["id"] for item in expected_hardpoints}, f"{lod} exact hardpoint frame set")
            forbidden = [node.get("name") for node in document.get("nodes", []) if node.get("extras", {}).get("navpoint_role") in ("mount", "muzzle", "anchor", "pivot", "debug") or node.get("extras", {}).get("navpoint_role", "").startswith("pivot_")]
            check(not forbidden, f"{lod} forbidden roles absent: {forbidden}")
    check(runtime_nodes["LOD0"] <= 40, f"LOD0 runtime mesh nodes within working target: {runtime_nodes['LOD0']} <= 40")
    check(triangles["LOD0"] > triangles["LOD1"] > triangles["LOD2"] > 0, "strictly decreasing positive LOD triangles")
    check(runtime_nodes["LOD0"] > runtime_nodes["LOD1"] > runtime_nodes["LOD2"] > 0, "strictly decreasing positive LOD runtime mesh nodes")
    lod1_ratio = 100.0 * triangles["LOD1"] / triangles["LOD0"]
    lod2_ratio = 100.0 * triangles["LOD2"] / triangles["LOD0"]
    check(40.0 <= lod1_ratio <= 60.0, f"LOD1 working ratio 40-60%: {lod1_ratio:.6f}")
    check(10.0 <= lod2_ratio <= 25.0, f"LOD2 working ratio 10-25%: {lod2_ratio:.6f}")
    check(3000 <= triangles["LOD0"] <= 8000, "LOD0 within job triangle working budget")
    check(0 < runtime_nodes["COLLISION"] <= 16, "at most 16 collision bodies")
    check(triangles["COLLISION"] < triangles["LOD0"], "collision coarser than LOD0")
    for lod in ("LOD0", "LOD1", "LOD2"):
        bounds = fragment["bounds"][lod]
        check(abs(bounds["min"][2] + 18.0) < 1e-4 and abs(bounds["max"][2] - 18.0) < 1e-4, f"{lod} exact 36-unit Z bounds")
        check(output_by_lod[lod]["source_part_count"] == source_report["visible_parts"][lod], f"{lod} source part count matches reopen report")
    visible_bounds = fragment["bounds"]["LOD0"]
    collision_bounds = fragment["bounds"]["COLLISION"]
    contained = all(collision_bounds["min"][axis] <= visible_bounds["min"][axis] + 0.05 and collision_bounds["max"][axis] >= visible_bounds["max"][axis] - 0.05 for axis in range(3))
    check(contained, "collision AABB envelops visible LOD0 bounds")

    expected_views = {"three_quarter", "side", "debug_collision", "debug_hardpoints"}
    previews = fragment.get("previews", [])
    check({item["view"] for item in previews} == expected_views and len(previews) == 4, "exact four required preview views")
    preview_hashes = {}
    for item in previews:
        path = REPO_ROOT / item["path"]
        data = path.read_bytes()
        width, height, depth, color = struct.unpack(">IIBB", data[16:26])
        check(data[:8] == b"\x89PNG\r\n\x1a\n" and (width, height, depth, color) == (640, 480, 8, 2), f"PNG format {item['view']}")
        check(sha256(path) == item["sha256"] and len(data) == item["bytes"] and len(data) < 1024 * 1024, f"PNG hash/bytes/size {item['view']}")
        preview_hashes[item["path"]] = item["sha256"]
    check(visual.get("status") == "passed" and set(visual.get("reviewed_previews", [])) == set(preview_hashes), "visual review covers every final preview")
    check(visual.get("preview_sha256") == preview_hashes, "visual review hashes match final normalized PNGs")
    collision_preview = next(item for item in previews if item["view"] == "debug_collision")
    check(collision_preview.get("visible_hull_display") == "omitted" and collision_preview.get("wire_source") == "coarse_collision_base_mesh_edges_only_no_triangulation_diagonals", "collision preview metadata is base-edge-only")
    hardpoint_preview = next(item for item in previews if item["view"] == "debug_hardpoints")
    check(hardpoint_preview.get("hardpoint_labels") == ["F0", "S0", "S1"] and hardpoint_preview.get("direction_arrows") == "-Z", "hardpoint preview labels/direction metadata")

    group_asset = dict(group_manifest["assets"][0])
    group_asset.pop("manifest_fragment", None)
    check(group_asset == fragment, "finalized group asset matches enriched asset fragment")
    check(verification.get("status") == "passed" and verification.get("errors") == [], "independent validator passed without errors")
    check(len(verification.get("checks_passed", [])) >= 478, "independent validator check count recorded")
    check(verification.get("warnings") == [f"{GROUP}: reproducibility report missing"], "only open validator warning is missing real reproducibility repeat")
    check(not (manifest_dir / "reproducibility.json").exists(), "no invented reproducibility report")
    check(fragment.get("license", {}).get("status") == "project_internal_original_procedural" and fragment.get("license", {}).get("third_party_assets") == [], "original procedural license/origin metadata")

    before_head, before = load_inventory(args.foreign_before)
    after_head, after = load_inventory(args.foreign_after)
    changed = sorted(path for path in before.keys() & after.keys() if before[path] != after[path])
    deleted = sorted(before.keys() - after.keys())
    added = sorted(after.keys() - before.keys())
    check(before_head == after_head == subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO_ROOT, text=True).strip(), "Git HEAD unchanged during work")
    check(not changed, f"no pre-existing foreign file changed: {changed}")
    check(not deleted, f"no pre-existing foreign file deleted: {deleted}")
    check(before.get("assets/manifest.json") == after.get("assets/manifest.json"), "root manifest hash unchanged")
    check(subprocess.check_output(["git", "branch", "--show-current"], cwd=REPO_ROOT, text=True).strip() == "docs/game-asset-design", "required branch")
    diff_check = subprocess.run(["git", "diff", "--check"], cwd=REPO_ROOT, text=True, capture_output=True)
    check(diff_check.returncode == 0, f"git diff --check: {diff_check.stdout} {diff_check.stderr}")
    status = subprocess.check_output(["git", "status", "--porcelain", "-z", "--untracked-files=all"], cwd=REPO_ROOT, text=True)
    binary_outside = []
    for entry in status.split("\0"):
        if entry and Path(entry[3:]).suffix.lower() in (".blend", ".glb", ".gltf", ".png", ".pyc", ".apk") and not entry[3:].startswith("assets/"):
            binary_outside.append(entry[3:])
    check(not binary_outside, f"no binary files outside assets: {binary_outside}")
    notes.append(f"Parallel foreign additions left untouched: {len(added)} files; they are not claimed as own work.")

    report = {
        "schema_version": 1,
        "group": GROUP,
        "asset_id": ASSET_ID,
        "status": "passed" if not errors else "failed",
        "checks_passed": len(passed),
        "errors": errors,
        "notes": notes,
        "metrics": {
            "triangles": triangles,
            "runtime_mesh_nodes": runtime_nodes,
            "lod1_percent_of_lod0": lod1_ratio,
            "lod2_percent_of_lod0": lod2_ratio,
            "source_sha256": sha256(source),
            "preview_sha256": preview_hashes,
        },
        "foreign_git_comparison": {
            "before_inventory": str(args.foreign_before),
            "after_inventory": str(args.foreign_after),
            "before_inventory_sha256": sha256(args.foreign_before),
            "after_inventory_sha256": sha256(args.foreign_after),
            "head": after_head,
            "changed_pre-existing": changed,
            "deleted_pre-existing": deleted,
            "parallel_added_foreign": added,
            "root_manifest_unchanged": before.get("assets/manifest.json") == after.get("assets/manifest.json"),
            "note": "Parallel additions are external work, not reverted and not claimed by this asset.",
        },
        "open_points": [
            "No real repeated-build reproducibility test was performed; no reproducibility.json is claimed.",
            "Final corrected build used isolated blender--background CLI after MCP transport failure; final MCP repeat remains open.",
            "No viewer/Bevy integration, runtime test, Galaxy A15 test, parent review, or external license decision is claimed.",
        ],
    }
    destination = manifest_dir / "integrity-checks.json"
    destination.write_text(json.dumps(report, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"status": report["status"], "checks_passed": len(passed), "errors": errors, "metrics": report["metrics"], "parallel_added_foreign": len(added), "report": destination.relative_to(REPO_ROOT).as_posix()}, indent=2, ensure_ascii=False))
    return 0 if not errors else 1


if __name__ == "__main__":
    raise SystemExit(main())
