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
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from ships import common, retrofit  # noqa: E402

BUILT_IN = {"ship.m2.scout": "scout", "ship.concept.11.schuerfer": "miner", "ship.m2.hauler": "hauler",
            "ship.concept.01.werft": "werft"}


def layouts():
    result = {asset: retrofit.LAYOUTS.get(key, {}) for asset, key in BUILT_IN.items()}
    for path in (Path(__file__).parent / "ships").glob("*.py"):
        if path.stem not in ("__init__", "common", "retrofit"):
            module = importlib.import_module(f"ships.{path.stem}")
            result[module.ASSET_ID] = module.LAYOUT
    return result


def clip_area(a, b):
    """Area and centre of the intersection of two 2D triangles."""
    def side(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

    if side(*b) < 0:
        b = (b[0], b[2], b[1])
    polygon = list(a)
    for i in range(3):
        p, q = b[i], b[(i + 1) % 3]
        clipped = []
        for j, current in enumerate(polygon):
            previous = polygon[j - 1]
            d0, d1 = side(p, q, previous), side(p, q, current)
            if (d0 >= 0) != (d1 >= 0):
                t = d0 / (d0 - d1)
                clipped.append((previous[0] + (current[0] - previous[0]) * t,
                                previous[1] + (current[1] - previous[1]) * t))
            if d1 >= 0:
                clipped.append(current)
        polygon = clipped
        if not polygon:
            return 0.0, None
    area = abs(sum(polygon[i - 1][0] * p[1] - p[0] * polygon[i - 1][1] for i, p in enumerate(polygon))) / 2
    centre = (sum(p[0] for p in polygon) / len(polygon), sum(p[1] for p in polygon) / len(polygon))
    return area, centre


def read(collection):
    """[(vertices, normal, paint, part name)] and one BVH per part."""
    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    triangles, trees = [], {}
    for obj in collection.objects:
        evaluated = obj.evaluated_get(depsgraph)
        mesh = evaluated.to_mesh()
        mesh.calc_loop_triangles()
        matrix = obj.matrix_world
        vertices = [matrix @ v.co for v in mesh.vertices]
        faces = [list(t.vertices) for t in mesh.loop_triangles]
        name = obj.name.split("__", 1)[-1]
        for face in faces:
            points = [vertices[i] for i in face]
            normal = (points[1] - points[0]).cross(points[2] - points[0])
            if normal.length > 1e-6:
                triangles.append((points, normal.normalized(), obj.get("paint", "?"), name))
        if len(faces) >= 4 and faces:
            trees[name] = BVHTree.FromPolygons(vertices, faces)
        evaluated.to_mesh_clear()
    return triangles, trees


def hidden(point, normal, trees):
    """Whether the point just off a face lies inside another closed part."""
    start = point + normal * 0.03
    for tree in trees.values():
        location, hit_normal, _, _ = tree.ray_cast(start, normal)
        if location is not None and hit_normal.dot(normal) > 0.01:
            back, back_normal, _, _ = tree.ray_cast(start, -normal)
            if back is not None and back_normal.dot(-normal) > 0.01:
                return True
    return False


def zfights(triangles, trees):
    planes = {}
    for index, (points, normal, _, _) in enumerate(triangles):
        key = tuple(round(c * 200) for c in normal)
        planes.setdefault(key, []).append((normal.dot(points[0]), index))
    found = {}
    for items in planes.values():
        items.sort()
        for i, (distance, a) in enumerate(items):
            pa, na, paint_a, name_a = triangles[a]
            for other, b in items[i + 1:]:
                if other - distance > 0.015:
                    break
                pb, _, paint_b, name_b = triangles[b]
                if paint_a == paint_b or (name_a, name_b) in found or (name_b, name_a) in found:
                    continue
                axis = max(range(3), key=lambda k: abs(na[k]))
                u, v = [k for k in range(3) if k != axis]
                area, centre = clip_area(tuple((p[u], p[v]) for p in pa), tuple((p[u], p[v]) for p in pb))
                if area < 0.05:
                    continue
                point = Vector((0.0, 0.0, 0.0))
                point[u], point[v] = centre
                point[axis] = (na.dot(pa[0]) - na[u] * centre[0] - na[v] * centre[1]) / na[axis]
                if not hidden(point, na, trees):
                    found[(name_a, name_b)] = (paint_a, paint_b, tuple(round(c, 1) for c in point), area)
    return found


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
                for (a, b), (paint_a, paint_b, point, area) in zfights(triangles, trees).items():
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
