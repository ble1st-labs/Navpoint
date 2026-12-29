"""How much of the surroundings the station turrets can actually fire at.

    blender --background --factory-startup --python scripts/blender/turret_coverage.py -- [--propose] [key ...]

Rays are cast against the released LOD0 mesh of each station.  Bay and gate
corridors, the berths at arms and quays and the terminal field count as
blocked, because no turret may fire through them
(docs/station-design.md).  A turret fires into its own half, up or down by the
sign of its height, and ten degrees past the horizon.  Targets are spread evenly
on a sphere of 600 units.  `--propose` also searches better mounts for the same
number of turrets on the flat surfaces of the existing model.
"""
import importlib
import math
import sys

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "blender" / "v3"))
from stations import common  # noqa: E402

KEYS = ("trade", "exchange", "refinery", "industry", "depot", "habitat", "guard", "headquarters", "sector_hq",
        "research", "farm", "outfitter", "salvage", "platform_light", "platform_medium", "platform_heavy",
        "chemistry", "electronics", "arsenal", "manufactory", "shipyard")
MIN_ELEVATION = math.sin(math.radians(-10.0))
# Height of the gun above its socket.
LIFT = {"S": 2.4, "M": 3.6, "L": 5.6}


def sphere(count, radius=600.0):
    golden = math.pi * (3 - 5 ** 0.5)
    for i in range(count):
        y = 1 - 2 * (i + 0.5) / count
        ring = math.sqrt(1 - y * y)
        yield Vector((ring * math.cos(golden * i), y, ring * math.sin(golden * i))) * radius


SEARCH, TARGETS = list(sphere(600)), list(sphere(2000))


def layout(key):
    """Turrets, wing tips and the volumes no shot may cross."""
    data = importlib.import_module(f"stations.{key}").LAYOUT
    if data.get("legacy"):
        # The salvage station before its rebuild: two bays and the dock arm.
        blocked = [((x - 14.8, -23.0, -130.0), (x + 14.8, -14.4, -32.0)) for x in (-26, 26)]
        blocked.append(((22.0, -16.0, 17.0), (202.0, 16.0, 140.0)))
        return data["turrets"], [], blocked
    # (x of the tip, sign, y, half thickness, z) of arms and quays.
    tips = [(a["x1"] + (4.0 if a["x1"] > a["x0"] else -4.0), a["y"], 5.8, a["z"]) for a in data.get("arms", [])]
    for quay in data.get("quays", []):
        x = quay["x1"] - common.quay_sign(quay) * 10.0
        half, front = common.quay_section(quay, x)
        tips.append((x, quay["y"], half + 0.3, (front + quay["z"]) / 2.0))
    blocked = []
    for name, low, high in common.keep_outs(data):
        if name.startswith(("quay ", "gate leaves", "terminal cell", "reserve")):
            continue
        blocked.append((low, high))
    # Where the largest ship lies at a quay and comes in from; the keep-out is
    # far longer than that.
    for quay in data.get("quays", []):
        stern, bow, half_width, _ = common.SHIP_SIZES["Hauler"]
        approach, rest = common.quay_berth(quay, "Hauler")
        ends = sorted((quay["x0"], rest[0] + common.quay_sign(quay) * bow))
        blocked.append(((ends[0], quay["y"] - 16.0, quay["z"] + 4.0), (ends[1], quay["y"] + 16.0, approach[2] + half_width)))
    return data["turrets"], tips, blocked


def load(key):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets" / "runtime" / "stations" / f"station.{key}.lod0.glb"))
    vertices, triangles = [], []
    for obj in bpy.context.scene.objects:
        if obj.type != "MESH":
            continue
        base = len(vertices)
        obj.data.calc_loop_triangles()
        for vertex in obj.data.vertices:
            at = obj.matrix_world @ vertex.co
            vertices.append(Vector((at.x, at.z, -at.y)))  # back to game axes, +Y up
        triangles += [[base + i for i in t.vertices] for t in obj.data.loop_triangles]
    low = [min(v[i] for v in vertices) for i in range(3)]
    high = [max(v[i] for v in vertices) for i in range(3)]
    return BVHTree.FromPolygons(vertices, triangles, all_triangles=True), low, high


def crosses(origin, line, low, high):
    near, far = 0.0, 1.0
    for i in range(3):
        if abs(line[i]) < 1e-9:
            if not low[i] < origin[i] < high[i]:
                return False
            continue
        a, b = sorted(((low[i] - origin[i]) / line[i], (high[i] - origin[i]) / line[i]))
        near, far = max(near, a), min(far, b)
        if near >= far:
            return False
    return True


def seen(tree, blocked, size, mount, targets):
    """Bit mask of the targets one turret can fire at."""
    x, y, z = mount
    up = 1.0 if y >= 0 else -1.0
    origin = Vector((x, y + up * LIFT[size], z))
    mask = 0
    for n, target in enumerate(targets):
        line = target - origin
        length = line.length
        aim = line / length
        if aim.y * up < MIN_ELEVATION or tree.ray_cast(origin, aim, length)[0] is not None:
            continue
        if not any(crosses(origin, line, low, high) for low, high in blocked):
            mask |= 1 << n
    return mask


def coverage(masks, count):
    """Percent of the targets seen by at least one and by at least two turrets."""
    one = two = 0
    for mask in masks:
        two |= one & mask
        one |= mask
    return round(100 * bin(one).count("1") / count), round(100 * bin(two).count("1") / count)


def surfaces(tree, turrets, tips, blocked, low, high):
    """Flat places on top and underneath where a socket fits, +X half only."""
    def hit(x, z, up):
        at, normal, *_ = tree.ray_cast(Vector((x, up * 2000.0, z)), Vector((0.0, -up, 0.0)))
        return at if at is not None and abs(normal.y) > 0.8 else None

    def clear(point):
        return not any(all(point[i] - 4 < b[i] and point[i] + 4 > a[i] for i in range(3)) for a, b in blocked)

    step = max(3.0, (high[0] - low[0]) / 90)
    found = []
    for up in (1.0, -1.0):
        x = 0.0
        while x <= high[0]:
            z = low[2] + 2.0
            while z < high[2]:
                at = hit(x, z, up)
                if at is not None and (at.y >= 0) == (up > 0) and all(
                        (side := hit(x + dx, z + dz, up)) is not None and abs(side.y - at.y) < 1.8
                        for dx, dz in ((2.5, 0), (-2.5, 0), (0, 2.5), (0, -2.5))):
                    found.append((round(x, 1), round(at.y + up * 0.3, 1), round(z, 1)))
                z += step
            x += step
    for x, y, lift, z in tips:
        found += [(abs(x), y + side, z) for side in (lift, -lift)]
    found += [(abs(x), y, z) for _, x, y, z in turrets]
    both = [p for p in found if clear(p) and clear((-p[0], p[1], p[2]))]
    return list(dict.fromkeys(both + [(-x, y, z) for x, y, z in both]))


def propose(tree, turrets, tips, blocked, low, high):
    """Greedy mirrored mounts, large turrets first, then single-turret swaps."""
    places = surfaces(tree, turrets, tips, blocked, low, high)
    cache = {}

    def score(points):
        one = two = 0
        for point in points:
            if point not in cache:
                cache[point] = seen(tree, blocked, "S", point, SEARCH)
            two |= one & cache[point]
            one |= cache[point]
        return bin(one).count("1") * 5 + bin(two).count("1")

    def free(point, others):
        return all(math.dist(point, other) >= 14 for other in others)

    queue = sorted((turret[0] for turret in turrets), key="LMS".index)
    chosen = []
    while queue:
        points = [c[1] for c in chosen]
        base, best = score(points), None
        for place in places:
            pair = [place] if place[0] == 0 or len(queue) == 1 else [place, (-place[0], place[1], place[2])]
            if all(free(p, points) for p in pair):
                gain = (score(points + pair) - base) / len(pair)
                if best is None or gain > best[0]:
                    best = (gain, pair)
        if best is None:
            break
        chosen += [(queue.pop(0), point) for point in best[1]]
    for _ in range(3):
        for i, (size, point) in enumerate(chosen):
            others = [c[1] for j, c in enumerate(chosen) if j != i]
            better = max([point] + [p for p in places if free(p, others)], key=lambda p: score(others + [p]))
            if score(others + [better]) > score(others + [point]):
                chosen[i] = (size, better)
    return chosen


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    wanted = [a for a in arguments if a != "--propose"] or KEYS
    for key in wanted:
        tree, low, high = load(key)
        turrets, tips, blocked = layout(key)
        now = coverage([seen(tree, blocked, s, (x, y, z), TARGETS) for s, x, y, z in turrets], len(TARGETS))
        line = f"COVERAGE {key:16} {now[0]:3}% (twice {now[1]:3}%)"
        if "--propose" in arguments:
            chosen = propose(tree, turrets, tips, blocked, low, high)
            new = coverage([seen(tree, blocked, s, p, TARGETS) for s, p in chosen], len(TARGETS))
            line += f" -> {new[0]:3}% (twice {new[1]:3}%) "
            line += " ".join(f"{s}({p[0]:g},{p[1]:.0f},{p[2]:.0f})" for s, p in chosen)
        print(line, flush=True)


main()
