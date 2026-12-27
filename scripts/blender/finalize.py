#!/usr/bin/env python3
"""Merge one disjoint asset group without reading or writing other groups."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO_ROOT = Path(__file__).resolve().parents[2]

from png_utils import normalize_png


def read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--group", required=True)
    parser.add_argument("--write-root", action="store_true", help="Serial initial root merge only; parallel agents must omit this")
    args = parser.parse_args()
    group_dir = REPO_ROOT / "assets" / "manifest.d" / args.group
    config = read_json(REPO_ROOT / "scripts" / "blender" / "jobs" / args.group / "group.json")
    expected = [read_json(REPO_ROOT / relative)["asset_id"] for relative in config["jobs"]]
    fragments = []
    for path in sorted(group_dir.glob("*.asset.json")):
        manifest = read_json(path)
        for preview in manifest.get("previews", []):
            preview.update(normalize_png(REPO_ROOT / preview["path"]))
        write_json(path, manifest)
        manifest["manifest_fragment"] = path.relative_to(REPO_ROOT).as_posix()
        fragments.append(manifest)
    ids = [item["asset_id"] for item in fragments]
    if len(ids) != len(set(ids)) or set(ids) != set(expected) or len(fragments) != len(expected):
        raise ValueError(f"Group fragments do not match jobs: expected={expected}, actual={ids}")
    fragments.sort(key=lambda item: expected.index(item["asset_id"]))
    shared_path = group_dir / "shared-previews.json"
    shared = read_json(shared_path) if shared_path.exists() else {"group": args.group, "previews": []}
    for preview in shared.get("previews", []):
        preview.update(normalize_png(REPO_ROOT / preview["path"]))
    if shared_path.exists():
        write_json(shared_path, shared)
    verification_files = {
        "persistent_sources": f"assets/manifest.d/{args.group}/source-verification.json",
        "automated": f"assets/manifest.d/{args.group}/verification.json",
        "visual_self_review": f"assets/manifest.d/{args.group}/visual-review.json",
    }
    reproducibility = group_dir / "reproducibility.json"
    if reproducibility.is_file():
        verification_files["reproducibility"] = reproducibility.relative_to(REPO_ROOT).as_posix()
    historical_reproducibility = sorted(group_dir.glob("reproducibility-review-*.json"))
    if historical_reproducibility:
        verification_files["historical_reproducibility_reviews"] = [
            path.relative_to(REPO_ROOT).as_posix() for path in historical_reproducibility
        ]
    group_manifest = {
        "schema_version": 1,
        "group": args.group,
        "asset_ids": expected,
        "assets": fragments,
        "shared_previews": shared.get("previews", []),
        "verification_files": verification_files,
        "status_note": "All entries are graybox or in_review only; no runtime integration or device verification is implied.",
    }
    group_path = group_dir / "manifest.json"
    write_json(group_path, group_manifest)
    if args.write_root:
        root = {
            "schema_version": 1,
            "groups": [args.group],
            "manifests": [group_path.relative_to(REPO_ROOT).as_posix()],
            "note": "Initial root indexes the reference group only. Later disjoint groups are merged serially by the parent, not concurrently by asset agents.",
        }
        write_json(REPO_ROOT / "assets" / "manifest.json", root)
    print(json.dumps({"status": "ok", "group": args.group, "assets": expected, "manifest": group_path.relative_to(REPO_ROOT).as_posix(), "root_written": args.write_root}, indent=2))


if __name__ == "__main__":
    main()
