"""Write ``crates/game/src/ship_layout_data.rs`` from the v3 ship modules.

    python3 scripts/blender/v3/export_ship_layouts.py

Sources are ``LAYOUT`` of every ``ships/<stem>.py``, ``LAYOUTS`` of
``ships/retrofit.py``, the model bounds in ``assets/manifest.d/v3_ships``,
``assets/container_rigs.json`` (tractor projectors of the four older ships) and
the released LOD0 GLBs (to find the way the leaves of each drone hatch part and
which projectors see a display container).  Python with numpy, no bpy.
"""
from __future__ import annotations

import importlib
import json
import struct
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
TARGET = ROOT / "crates/game/src/ship_layout_data.rs"
RUNTIME = ROOT / "assets/runtime"
MANIFESTS = ROOT / "assets/manifest.d/v3_ships"

sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))

from ships import common  # noqa: E402

RIGS = json.loads((ROOT / "assets/container_rigs.json").read_text(encoding="utf-8"))
# Ships built in build_ships.py: retrofit key, asset id, runtime folder, rig.
BUILT = (("scout", "ship.m2.scout", "scout_capsule", "scout"),
         ("miner", "ship.concept.11.schuerfer", "mining_capsule", "miner"),
         ("hauler", "ship.m2.hauler", "m2_ships", "hauler"),
         ("werft", "ship.concept.01.werft", "construction_ships", "amboss"))
# Ships whose containers the simulation moves (crates/game/src/cargo_containers.rs);
# all others get their grips computed here.
RIGGED = {"ship.m2.standard"} | {asset_id for _, asset_id, _, _ in BUILT}
SMALL_TURRET = "weapons/weapon.pulse_turret.base.s.lod0.glb"
LARGE_TURRET = "weapons/weapon.pulse_turret.base.m.lod0.glb"


# --------------------------------------------------------------------------- recording

class Recorder:
    """Stands in for the builder's ``Ship``: keeps the thruster calls."""

    def __init__(self):
        self.lod = "LOD0"
        self.paint = {}
        self.thrusters = None
        self.mains = []

    def __getattr__(self, name):
        return lambda *args, **kwargs: Recorder()

    def rcs(self, front, rear, size):
        self.thrusters = (front, rear, size)

    def nacelle(self, x, y, z0, z1, radius):
        self.mains.append((x, y, z1))

    def cyl(self, name, centre, radius, depth, paint="second", **kwargs):
        if paint == "engine":
            self.mains.append(tuple(centre))

    def box(self, name, center, size, paint="hull", **kwargs):
        if paint == "engine":
            self.mains.append(tuple(center))


def main_engines(points):
    """Aft glows, one per place."""
    found = []
    for point in sorted(points, key=lambda p: -p[2]):
        if point[2] > 0 and all(abs(point[0] - x) > 0.5 or abs(point[1] - y) > 0.5 for x, y, _ in found):
            found.append(point)
    return sorted(found)


# --------------------------------------------------------------------------- hatches

def triangles(path):
    """World space triangles of a GLB written by the builder (no transforms
    other than translations)."""
    data = path.read_bytes()
    offset, chunks = 12, []
    while offset < len(data):
        length = struct.unpack_from("<I", data, offset)[0]
        chunks.append(data[offset + 8:offset + 8 + length])
        offset += 8 + length
    gltf, blob = json.loads(chunks[0]), chunks[1]

    def read(index):
        accessor = gltf["accessors"][index]
        view = gltf["bufferViews"][accessor["bufferView"]]
        code, size = {5126: ("f", 4), 5123: ("H", 2), 5125: ("I", 4)}[accessor["componentType"]]
        count = {"SCALAR": 1, "VEC3": 3}[accessor["type"]]
        stride = view.get("byteStride", size * count)
        base = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        return [struct.unpack_from("<" + code * count, blob, base + i * stride) for i in range(accessor["count"])]

    result = []

    def walk(index, origin):
        node = gltf["nodes"][index]
        if "rotation" in node or "scale" in node or "matrix" in node:
            raise ValueError(f"{path.name}: rotated or scaled node {node.get('name')}")
        origin = [a + b for a, b in zip(origin, node.get("translation", (0, 0, 0)))]
        if "mesh" in node:
            for primitive in gltf["meshes"][node["mesh"]]["primitives"]:
                points = [tuple(a + b for a, b in zip(p, origin)) for p in read(primitive["attributes"]["POSITION"])]
                indices = [i[0] for i in read(primitive["indices"])]
                result.extend([points[i] for i in indices[n:n + 3]] for n in range(0, len(indices), 3))
        for child in node.get("children", ()):
            walk(child, origin)

    for node in gltf["scenes"][gltf.get("scene", 0)]["nodes"]:
        walk(node, [0.0, 0.0, 0.0])
    return result


def overlaps(triangle, low, high):
    """Separating axis test of a triangle against an axis aligned box."""
    centre = [(low[i] + high[i]) / 2 for i in range(3)]
    half = [(high[i] - low[i]) / 2 for i in range(3)]
    v = [[p[i] - centre[i] for i in range(3)] for p in triangle]
    if any(min(p[i] for p in v) >= half[i] or max(p[i] for p in v) <= -half[i] for i in range(3)):
        return False
    edges = [[v[(k + 1) % 3][i] - v[k][i] for i in range(3)] for k in range(3)]

    def cross(a, b):
        return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])

    units = ((1, 0, 0), (0, 1, 0), (0, 0, 1))
    for axis in [cross(edges[0], edges[1])] + [cross(unit, edge) for unit in units for edge in edges]:
        if all(abs(x) < 1e-9 for x in axis):
            continue
        projected = [sum(a * b for a, b in zip(axis, p)) for p in v]
        reach = sum(h * abs(a) for h, a in zip(half, axis))
        if min(projected) >= reach - 1e-6 or max(projected) <= -reach + 1e-6:
            return False
    return True


def hatch_size(out, kind):
    """Extent of the closed leaves over a face with normal ``out``."""
    width, height = common.HATCH_CARRY if kind == "carry" else common.HATCH
    if out[0]:
        return [0.25, height, width]
    if out[2]:
        return [width, height, 0.25]
    return [width, 0.25, width]


def leaf_has_room(mesh, at, out, kind, axis, sign):
    """Whether the leaf on side ``sign`` of ``axis`` can slide off the opening:
    nothing in the way and hull underneath."""
    normal = next(i for i in range(3) if out[i])
    size = hatch_size(out, kind)
    half = size[axis] / 2
    size[axis] = half
    centre = [at[i] + out[i] * 0.45 for i in range(3)]
    centre[axis] += sign * (1.5 * half + 0.2)
    low = [centre[i] - size[i] / 2 for i in range(3)]
    high = [centre[i] + size[i] / 2 for i in range(3)]
    if any(overlaps(t, low, high) for t in mesh):
        return False
    first, second = [i for i in range(3) if i != normal]
    support = 0
    for u in range(5):
        for v in range(5):
            probe_low, probe_high = [0.0] * 3, [0.0] * 3
            for i, step in ((first, u), (second, v)):
                p = low[i] + (step + 0.5) / 5 * (high[i] - low[i])
                probe_low[i], probe_high[i] = p - 0.05, p + 0.05
            probe_low[normal] = at[normal] - (0.6 if out[normal] > 0 else 0.2)
            probe_high[normal] = at[normal] + (0.2 if out[normal] > 0 else 0.6)
            support += any(overlaps(t, probe_low, probe_high) for t in mesh)
    return support >= 10  # of 25 samples


def leaf_parting(mesh, at, out, kind):
    """Axis the two leaves part along and whether they have to squeeze into the
    frame.  Sideways first (deck hatches: across the ship), else the other
    axis of the face."""
    axes = {0: (2, 1), 1: (0, 2), 2: (0, 1)}[next(i for i in range(3) if out[i])]
    for axis in axes:
        if all(leaf_has_room(mesh, at, out, kind, axis, sign) for sign in (-1, 1)):
            return tuple(int(i == axis) for i in range(3)), False
    return tuple(int(i == axes[0]) for i in range(3)), True


# --------------------------------------------------------------------------- grips

# The display containers of crates/game/src/cargo_containers.rs: size of the
# box, free space they drift out to and the samples of that way.
BOXES = {False: (4.0, 3.6, 8.0), True: (11.6, 12.3, 24.0)}
DRIFT_GAP = 8.0
GRIP_STEPS = 10
# As in crates/simulation/src/tractor.rs::four_point_grip.
INSET = 0.8
CORNERS = ((-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0))
FACES = tuple((axis, side) for axis in range(3) for side in (-1.0, 1.0))


def is_large(spec):
    return spec["size"][2] > 10


def box_at(spec, progress):
    """Centre and half extents of a display container ``progress`` of the way out."""
    size, out = np.array(BOXES[is_large(spec)]), np.array(spec["out"], float)
    travel = out * (size @ np.abs(out) + DRIFT_GAP)
    return np.array(spec["centre"], float) + travel * progress, size / 2


class Hull:
    """The triangles of a ship, to test whether a beam runs through them."""

    def __init__(self, triangles_):
        points = np.array(triangles_, float)
        self.corner = points[:, 0]
        self.first = points[:, 1] - points[:, 0]
        self.second = points[:, 2] - points[:, 0]

    def blocks(self, start, end):
        """Moeller-Trumbore against every triangle at once."""
        line = end - start
        p = np.cross(line, self.second)
        det = np.einsum("ij,ij->i", self.first, p)
        usable = np.abs(det) > 1e-9
        inverse = np.divide(1.0, det, out=np.zeros_like(det), where=usable)
        s = start - self.corner
        u = np.einsum("ij,ij->i", s, p) * inverse
        q = np.cross(s, self.first)
        v = (q @ line) * inverse
        t = np.einsum("ij,ij->i", self.second, q) * inverse
        return bool(np.any(usable & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 1e-3) & (t < 0.999)))


def segment_hits_box(start, end, centre, half):
    enter, leave = 0.0, 1.0
    for i in range(3):
        step = end[i] - start[i]
        low, high = centre[i] - half[i] + 0.05 - start[i], centre[i] + half[i] - 0.05 - start[i]
        if abs(step) < 1e-9:
            if low > 0 or high < 0:
                return False
            continue
        a, b = sorted((low / step, high / step))
        enter, leave = max(enter, a), min(leave, b)
    return enter < leave


def face_points(centre, half, axis, side):
    u, v = (axis + 1) % 3, (axis + 2) % 3
    points = []
    for a, b in CORNERS:
        local = np.zeros(3)
        local[axis] = side * half[axis]
        local[u] = a * INSET * half[u]
        local[v] = b * INSET * half[v]
        points.append(centre + local)
    return points


def distinct_emitters(candidates):
    """One emitter per point, as many different ones as possible."""
    owner = {}

    def augment(point, seen):
        for emitter in candidates[point]:
            if emitter in seen:
                continue
            seen.add(emitter)
            if emitter not in owner or augment(owner[emitter], seen):
                owner[emitter] = point
                return True
        return False

    for point in range(4):
        augment(point, set())
    chosen = [None] * 4
    for emitter, point in owner.items():
        chosen[point] = emitter
    return [candidates[i][0] if e is None else e for i, e in enumerate(chosen)], len(owner)


def grip_at(hull, projectors, places_, previous):
    """``((axis, side), emitters)`` of the best four point grip, or ``None``.
    ``places_`` are the ``(centre, half, others)`` the container passes while
    the app shows this sample, the sample itself in the middle; the grip has to
    work at all of them.  ``previous`` is kept while it still works, so that the
    beams do not jump."""
    places = [np.array(p["at"], float) for p in projectors]
    facings = [np.array(p["facing"], float) for p in projectors]

    def holds(index, corner, axis, side):
        for centre, half, others in places_:
            point = face_points(centre, half, axis, side)[corner]
            if (places[index][axis] - point[axis]) * side <= 0.05 or facings[index] @ (point - places[index]) <= 0.05:
                return False
            start = places[index] + facings[index] * 0.35  # clear of its own socket
            if any(segment_hits_box(start, point, c, h) for c, h in others) or hull.blocks(start, point):
                return False
        return True

    if previous:
        (axis, side), emitters = previous
        if all(holds(e, corner, axis, side) for corner, e in enumerate(emitters)):
            return previous
    centre, half, _ = places_[len(places_) // 2]
    best = None
    for axis, side in FACES:
        points = face_points(centre, half, axis, side)
        candidates = []
        for corner, point in enumerate(points):
            near = sorted((float(np.sum((places[i] - point) ** 2)), i) for i in range(len(projectors))
                          if (places[i][axis] - point[axis]) * side > 0.05)
            found, reach = [], 0.0
            for square, index in near:
                # Rather one emitter twice than a beam along the whole ship.
                if found and square ** 0.5 > 2 * reach + 6:
                    break
                if holds(index, corner, axis, side):
                    reach = reach or square ** 0.5
                    found.append(index)
                    if len(found) == 4:
                        break
            if not found:
                break
            candidates.append(found)
        if len(candidates) < 4:
            continue
        chosen, distinct = distinct_emitters(candidates)
        normal = np.zeros(3)
        normal[axis] = side
        frontal = sum(float(normal @ (places[e] - p)) / float(np.linalg.norm(places[e] - p))
                      for e, p in zip(chosen, points))
        if best is None or (distinct, frontal) > (best[0][0], best[0][1] + 1e-3):
            best = ((distinct, frontal), ((axis, side), chosen))
    return best and best[1]


def berth_grips(ship, projectors):
    """For every container berth the grip at each sample of its way out; all
    containers of a ship move together."""
    containers = ship["layout"].get("containers", ())
    mesh = triangles(RUNTIME / ship["folder"] / f"{ship['id']}.lod0.glb")
    cockpit = ship["layout"].get("cockpit")
    if cockpit:
        path = RUNTIME / "escape_capsules" / f"utility.escape_capsule.{ship['stem']}.lod0.glb"
        mesh += [[tuple(a + b for a, b in zip(p, cockpit["at"])) for p in t] for t in triangles(path)]
    hull = Hull(mesh)
    result = []
    for number, spec in enumerate(containers):

        def passed(progress):
            others = [box_at(other, progress) for i, other in enumerate(containers) if i != number]
            return (*box_at(spec, progress), others)

        grips, previous = [], None
        for step in range(GRIP_STEPS + 1):
            # The app shows this sample half a step to either side of it.
            around = [passed(min(max((step + part / 4) / GRIP_STEPS, 0.0), 1.0)) for part in range(-2, 3)]
            previous = grip_at(hull, projectors, around, previous)
            grips.append(previous)
        if not any(grips):
            print(f"warning: {ship['id']} berth {number}: no projector can grip it", file=sys.stderr)
        result.append(grips)
    return result


# --------------------------------------------------------------------------- output

def number(value):
    text = f"{float(value):.3f}".rstrip("0")
    text += "0" if text.endswith(".") else ""
    return "0.0" if text == "-0.0" else text


def vec3(value):
    return f"Vec3::new({', '.join(number(v) for v in value)})"


def slice_of(items):
    return "&[]" if not items else "&[" + ", ".join(items) + "]"


def lines_of(items, indent):
    if not items:
        return "&[]"
    pad = " " * indent
    return "&[\n" + "".join(f"{pad}    {item},\n" for item in items) + f"{pad}]"


def read_ships():
    """Every ship with its layout, thrusters, folder and manifest bounds."""
    ships = []
    for path in sorted((HERE / "ships").glob("*.py")):
        if path.stem in ("__init__", "common", "retrofit"):
            continue
        module = importlib.import_module(f"ships.{path.stem}")
        # ``IN_GAME = False``: a model the app has no ship for yet.
        if not module.ASSET_ID.startswith("ship.") or not getattr(module, "IN_GAME", True):
            continue
        recorder = Recorder()
        module.build(recorder)
        ships.append({"id": module.ASSET_ID, "stem": path.stem, "class": module.CLASS, "folder": module.GROUP,
                      "layout": module.LAYOUT, "rcs": recorder.thrusters, "mains": main_engines(recorder.mains),
                      "built": False})
    retrofit = importlib.import_module("ships.retrofit")
    # Their turrets and thrusters are listed elsewhere.
    for key, asset_id, folder, rig in BUILT:
        ships.append({"id": asset_id, "folder": folder,
                      "layout": {**retrofit.LAYOUTS[key], "projectors": RIGS[rig]["projectors"]},
                      "rcs": None, "mains": [], "built": True})
    ships.sort(key=lambda ship: ship["id"])
    for ship in ships:
        ship["bounds"] = lod0_bounds(ship["id"])
        cockpit = ship["layout"].get("cockpit")
        if cockpit:  # the docked cockpit belongs to the ship's size
            part = lod0_bounds(f"utility.escape_capsule.{ship['stem']}")
            ship["bounds"] = {
                "min": [min(a, b + o) for a, b, o in zip(ship["bounds"]["min"], part["min"], cockpit["at"])],
                "max": [max(a, b + o) for a, b, o in zip(ship["bounds"]["max"], part["max"], cockpit["at"])],
            }
    return ships


def lod0_bounds(asset_id):
    manifest = json.loads((MANIFESTS / f"{asset_id}.asset.json").read_text(encoding="utf-8"))
    return manifest["lods"]["LOD0"]["bounds"]


def cockpit_entry(ship):
    """Model, place and jets of a cockpit that is the escape capsule; the jets
    are relative to the cockpit's own origin."""
    spec = ship["layout"].get("cockpit")
    if not spec:
        return "None"
    local = lambda points: ", ".join(vec3([p - o for p, o in zip(point, spec["at"])]) for point in points)
    return (f"Some(Cockpit {{\n"
            f"            model: \"escape_capsules/utility.escape_capsule.{ship['stem']}.lod0.glb\",\n"
            f"            anchor: {vec3(spec['at'])},\n"
            f"            nozzles: [{local(spec['nozzles'])}],\n"
            f"            brakes: [{local(spec['brakes'])}],\n"
            f"            size: {number(spec['size'])},\n"
            f"        }})")


def grip_entry(grip):
    if not grip:
        return "None"
    (axis, side), emitters = grip
    normal = f"Vec3::{'NEG_' if side < 0 else ''}{'XYZ'[axis]}"
    return f"Some(BerthGrip {{ normal: {normal}, emitters: {list(emitters)} }})"


def layout_entry(ship):
    layout, bounds = ship["layout"], ship["bounds"]
    mesh = None
    hatches = []
    for spec in layout.get("drones", ()):
        if mesh is None:
            mesh = triangles(RUNTIME / ship["folder"] / f"{ship['id']}.lod0.glb")
        split, squeeze = leaf_parting(mesh, spec["at"], spec["out"], spec["kind"])
        hatches.append(f"DroneHatch {{ kind: DroneKind::{spec['kind'].title()}, at: {vec3(spec['at'])}, "
                       f"out: {vec3(spec['out'])}, split: {vec3(split)}, squeeze: {str(squeeze).lower()} }}")
    projectors = [f"Projector {{ position: {vec3(p['at'])}, facing: {vec3(p['facing'])}, "
                  f"radius: {number(p['radius'])} }}" for p in layout.get("projectors", ())]
    grips = [] if ship["id"] in RIGGED else berth_grips(ship, layout.get("projectors", ()))
    containers = [f"ContainerBerth {{ large: {str(is_large(spec)).lower()}, "
                  f"centre: {vec3(spec['centre'])}, out: {vec3(spec['out'])}, "
                  f"grips: {slice_of([grip_entry(g) for g in grips[index]] if grips else [])} }}"
                  for index, spec in enumerate(layout.get("containers", ()))]
    capsules = [f"CapsuleBerth {{ large: {str(spec['size'] == 'large').lower()}, "
                f"centre: {vec3(spec['centre'])}, out: {vec3(spec['out'])} }}"
                for spec in layout.get("capsules", ())]
    if not layout.get("utility") or not layout.get("decoys"):
        raise SystemExit(f"{ship['id']}: needs a utility socket and decoy launchers")
    decoys = [f"DecoyLauncher {{ mouth: {vec3([a + o * 0.56 * p['size'] for a, o in zip(p['at'], p['out'])])}, "
              f"out: {vec3(p['out'])} }}" for p in layout["decoys"]]
    bays = []
    for spec in layout.get("bays", ()):
        if spec["type"] == "deck":
            bays.append(f"Bay::Deck {{ centre: {vec3(spec['centre'])} }}")
        else:
            bays.append(f"Bay::Flank {{ side: {number(spec['side'])}, centre: {vec3(spec['centre'])} }}")
    rcs = "None"
    if ship["rcs"]:
        front, rear, size = ship["rcs"]
        rcs = f"Some(Rcs {{ front: {vec3(front)}, rear: {vec3(rear)}, size: {number(size)} }})"
    return (f"    ShipLayout {{\n"
            f"        asset_id: \"{ship['id']}\",\n"
            f"        min: {vec3(bounds['min'])},\n"
            f"        max: {vec3(bounds['max'])},\n"
            f"        drones: {lines_of(hatches, 8)},\n"
            f"        gear: {slice_of([vec3(p) for p in layout.get('gear', ())])},\n"
            f"        ground: {number(layout.get('ground', 0.0))},\n"
            f"        bays: {lines_of(bays, 8)},\n"
            f"        containers: {lines_of(containers, 8)},\n"
            f"        projectors: {lines_of(projectors, 8)},\n"
            f"        capsules: {lines_of(capsules, 8)},\n"
            f"        decoys: {lines_of(decoys, 8)},\n"
            f"        cockpit: {cockpit_entry(ship)},\n"
            f"        rcs: {rcs},\n"
            f"        mains: {slice_of([vec3(p) for p in ship['mains']])},\n"
            f"        airlocks: {slice_of([vec3(p['at']) for p in layout.get('airlocks', ())])},\n"
            f"    }},\n")


def asset_entry(ship):
    """Release paths and turret sockets of a ship built from its own module."""
    bounds, asset_id = ship["bounds"], ship["id"]
    size = [high - low for low, high in zip(bounds["min"], bounds["max"])]
    turret = SMALL_TURRET if ship["class"] == "S" else LARGE_TURRET
    mounts = [f"FleetHardpointMount {{ id: \"{asset_id}.T.{index}\", local_position: {vec3(at)}, "
              f"local_rotation: Quat::IDENTITY, weapon_glb: \"{turret}\" }}"
              for index, at in enumerate(ship["layout"].get("turrets", ()))]
    paths = "".join(f"        lod{lod}_glb: \"{ship['folder']}/{asset_id}.lod{lod}.glb\",\n" for lod in range(3))
    return (f"    FleetShipAssetSpec {{\n"
            f"        asset_id: \"{asset_id}\",\n"
            f"{paths}"
            f"        length: {number(size[2])},\n"
            f"        width: {number(size[0])},\n"
            f"        height: {number(size[1])},\n"
            f"        hardpoints: {lines_of(mounts, 8)},\n"
            f"    }},\n")


def main():
    ships = read_ships()
    text = ("//! Generated by `scripts/blender/v3/export_ship_layouts.py`; do not edit.\n\n"
            "use bevy::math::{Quat, Vec3};\n"
            "use navpoint_simulation::Projector;\n\n"
            "use crate::fleet_manifest_data::{FleetHardpointMount, FleetShipAssetSpec};\n"
            "use crate::ship_layouts::{\n"
            "    Bay, BerthGrip, CapsuleBerth, Cockpit, ContainerBerth, DecoyLauncher, DroneHatch,\n"
            "    DroneKind, Rcs, ShipLayout,\n};\n\n"
            "/// Every v3 ship, sorted by asset id.\n"
            "#[rustfmt::skip]\n"
            "pub(crate) const SHIP_LAYOUTS: &[ShipLayout] = &[\n"
            + "".join(layout_entry(ship) for ship in ships)
            + "];\n\n"
            "/// Ships built from their own module; they replace older catalog data.\n"
            "#[rustfmt::skip]\n"
            "pub(crate) const V3_SHIP_ASSETS: &[FleetShipAssetSpec] = &[\n"
            + "".join(asset_entry(ship) for ship in ships if not ship["built"])
            + "];\n")
    TARGET.write_text(text, encoding="utf-8")
    print(f"{TARGET.relative_to(ROOT)}: {len(ships)} ships")


if __name__ == "__main__":
    main()
