"""Write ``crates/game/src/ship_layout_data.rs`` from the v3 ship modules.

    python3 scripts/blender/v3/export_ship_layouts.py

Sources are ``LAYOUT`` of every ``ships/<stem>.py``, ``LAYOUTS`` of
``ships/retrofit.py``, the model bounds in ``assets/manifest.d/v3_ships`` and
the released LOD0 GLBs (to find the way the leaves of each drone hatch part).
Plain Python, no bpy.
"""
from __future__ import annotations

import importlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
TARGET = ROOT / "crates/game/src/ship_layout_data.rs"
RUNTIME = ROOT / "assets/runtime"
MANIFESTS = ROOT / "assets/manifest.d/v3_ships"

sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))

from ships import common  # noqa: E402

# Ships built in build_ships.py: retrofit key, asset id, runtime folder.
BUILT = (("scout", "ship.m2.scout", "scout_capsule"),
         ("miner", "ship.concept.11.schuerfer", "mining_capsule"),
         ("hauler", "ship.m2.hauler", "m2_ships"),
         ("werft", "ship.concept.01.werft", "construction_ships"))
SMALL_TURRET = "reference/turret_pulse.lod0.glb"
LARGE_TURRET = "reference/weapon.turret_pulse_1.m.lod0.glb"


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


def hatch_size(out):
    """Extent of the closed leaves over a face with normal ``out``."""
    width, height = common.HATCH
    if out[0]:
        return [0.25, height, width]
    if out[2]:
        return [width, height, 0.25]
    return [width, 0.25, width]


def leaf_has_room(mesh, at, out, axis, sign):
    """Whether the leaf on side ``sign`` of ``axis`` can slide off the opening:
    nothing in the way and hull underneath."""
    normal = next(i for i in range(3) if out[i])
    size = hatch_size(out)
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


def leaf_parting(mesh, at, out):
    """Axis the two leaves part along and whether they have to squeeze into the
    frame.  Sideways first (deck hatches: across the ship), else the other
    axis of the face."""
    axes = {0: (2, 1), 1: (0, 2), 2: (0, 1)}[next(i for i in range(3) if out[i])]
    for axis in axes:
        if all(leaf_has_room(mesh, at, out, axis, sign) for sign in (-1, 1)):
            return tuple(int(i == axis) for i in range(3)), False
    return tuple(int(i == axes[0]) for i in range(3)), True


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
        if not module.ASSET_ID.startswith("ship."):
            continue
        recorder = Recorder()
        module.build(recorder)
        ships.append({"id": module.ASSET_ID, "stem": path.stem, "class": module.CLASS, "folder": module.GROUP,
                      "layout": module.LAYOUT, "rcs": recorder.thrusters, "mains": main_engines(recorder.mains),
                      "built": False})
    retrofit = importlib.import_module("ships.retrofit")
    # Their turrets and thrusters are listed elsewhere.
    for key, asset_id, folder in BUILT:
        ships.append({"id": asset_id, "folder": folder,
                      "layout": retrofit.LAYOUTS[key], "rcs": None, "mains": [], "built": True})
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


def layout_entry(ship):
    layout, bounds = ship["layout"], ship["bounds"]
    mesh = None
    hatches = []
    for spec in layout.get("drones", ()):
        if mesh is None:
            mesh = triangles(RUNTIME / ship["folder"] / f"{ship['id']}.lod0.glb")
        split, squeeze = leaf_parting(mesh, spec["at"], spec["out"])
        hatches.append(f"DroneHatch {{ kind: DroneKind::{spec['kind'].title()}, at: {vec3(spec['at'])}, "
                       f"out: {vec3(spec['out'])}, split: {vec3(split)}, squeeze: {str(squeeze).lower()} }}")
    containers = [f"ContainerBerth {{ large: {str(spec['size'][2] > 10).lower()}, "
                  f"centre: {vec3(spec['centre'])}, out: {vec3(spec['out'])} }}"
                  for spec in layout.get("containers", ())]
    capsules = [f"CapsuleBerth {{ large: {str(spec['size'] == 'large').lower()}, "
                f"centre: {vec3(spec['centre'])}, out: {vec3(spec['out'])} }}"
                for spec in layout.get("capsules", ())]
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
            f"        capsules: {lines_of(capsules, 8)},\n"
            f"        cockpit: {cockpit_entry(ship)},\n"
            f"        rcs: {rcs},\n"
            f"        mains: {slice_of([vec3(p) for p in ship['mains']])},\n"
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
            "use bevy::math::{Quat, Vec3};\n\n"
            "use crate::fleet_manifest_data::{FleetHardpointMount, FleetShipAssetSpec};\n"
            "use crate::ship_layouts::{\n"
            "    Bay, CapsuleBerth, Cockpit, ContainerBerth, DroneHatch, DroneKind, Rcs, ShipLayout,\n};\n\n"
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
