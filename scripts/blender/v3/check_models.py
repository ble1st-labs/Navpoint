"""Geometry checks on the built .blend sources.

    blender --background --factory-startup --python scripts/blender/v3/check_models.py -- <asset_id> ...
    (no ids: every ship)

ZFIGHT  visible, coplanar, overlapping faces of different paint: they flicker.
BAY     faces inside a ship bay.
DRONE   faces in the way out of a drone hatch.
"""
import importlib
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from ships import common, retrofit  # noqa: E402
from flicker import read, zfights  # noqa: E402

BUILT_IN = {"ship.m2.scout": "scout", "ship.concept.11.schuerfer": "miner", "ship.m2.hauler": "hauler",
            "ship.concept.01.werft": "werft"}


def layouts():
    result = {asset: retrofit.LAYOUTS.get(key, {}) for asset, key in BUILT_IN.items()}
    for path in (Path(__file__).parent / "ships").glob("*.py"):
        if path.stem not in ("__init__", "common", "retrofit"):
            module = importlib.import_module(f"ships.{path.stem}")
            result[module.ASSET_ID] = module.LAYOUT
    return result


def overlaps(tri, low, high):
    c = Vector([(a + b) / 2 for a, b in zip(low, high)])
    h = [(b - a) / 2 for a, b in zip(low, high)]
    v = [p - c for p in tri]
    if any(min(p[i] for p in v) >= h[i] or max(p[i] for p in v) <= -h[i] for i in range(3)):
        return False
    for edge in (v[1] - v[0], v[2] - v[1], v[0] - v[2], None):
        axes = [(v[1] - v[0]).cross(v[2] - v[1])] if edge is None else [
            edge.cross(Vector([int(k == i) for k in range(3)])) for i in range(3)]
        for axis in axes:
            if axis.length < 1e-9:
                continue
            r = sum(h[i] * abs(axis[i]) for i in range(3))
            d = [p.dot(axis) for p in v]
            if min(d) >= r - 1e-6 or max(d) <= -r + 1e-6:
                return False
    return True


def corridor(spec):
    """Box a drone crosses on its way out of the hatch."""
    at, out = Vector(spec["at"]), Vector(spec["out"])
    half = Vector((1.9, 0.9, 1.9)) if not out.x else Vector((0.9, 0.9, 1.9))
    if out.y:
        half = Vector((1.9, 0.0, 2.3))
    near, far = at + out * 0.8, at + out * 9.0
    return ([min(near[i], far[i]) - (0 if out[i] else half[i]) for i in range(3)],
            [max(near[i], far[i]) + (0 if out[i] else half[i]) for i in range(3)])


def main():
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    data = layouts()
    total = 0
    for asset in wanted or sorted(a for a in data if a.startswith("ship.")):
        source = next((ROOT / "assets/blender").glob(f"*/{asset}.blend"))
        bpy.ops.wm.open_mainfile(filepath=str(source))
        layout = data.get(asset, {})
        lines = []
        for lod in ("LOD0", "LOD1", "LOD2"):
            triangles, trees = read(bpy.data.collections[lod])
            if lod != "LOD2":
                for (a, b), (paint_a, paint_b, point, area, _) in zfights(triangles, trees).items():
                    lines.append((a.rsplit("_", 1)[0], b.rsplit("_", 1)[0], paint_a, paint_b, point, area, lod))
            for index, spec in enumerate(layout.get("bays", ())):
                low, high = common.bay_box(spec)
                low = (low[0], spec["centre"][1] + 0.6 if spec["type"] == "flank" else low[1] + 0.6, low[2])
                bad = [t for t in triangles if overlaps(t[0], low, high)]
                if bad:
                    print(f"BAY {asset} {lod} bay {index}: {sorted({t[3].rsplit('_', 1)[0] for t in bad})}")
                    total += 1
            for spec in layout.get("drones", ()):
                low, high = corridor(spec)
                bad = [t for t in triangles if overlaps(t[0], low, high)]
                if bad:
                    print(f"DRONE {asset} {lod} hatch {spec['at']}: "
                          f"{sorted({t[3].rsplit('_', 1)[0] for t in bad})}")
                    total += 1
        seen = {}
        for a, b, paint_a, paint_b, point, area, lod in lines:
            seen.setdefault((a, b, paint_a, paint_b), [point, 0, lod])[1] += 1
        total += len(seen)
        for (a, b, paint_a, paint_b), (point, count, lod) in sorted(seen.items(), key=lambda i: -i[1][1])[:8]:
            print(f"ZFIGHT {asset} {a}({paint_a}) / {b}({paint_b}) x{count} e.g. {point} {lod}")
        if len(seen) > 8:
            print(f"ZFIGHT {asset} ... {len(seen) - 8} more pairs")
    print("CHECK findings:", total)


main()
