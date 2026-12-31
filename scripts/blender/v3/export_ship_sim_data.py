"""Write ``crates/simulation/src/ship_model_data.rs`` from the v3 ship models.

    python3 scripts/blender/v3/export_ship_sim_data.py

The geometry of every ship class the simulation builds from its model
(``crates/simulation/src/fleet.rs``): weapon sockets, hull boxes, the spheres
of ship collisions, container berths, tractor projectors, airlocks and escape
capsule.  Sources are the ``LAYOUT`` of the ship modules (as read by
``export_ship_layouts.py``) and the released collision GLBs.  The four older
classes stay hand written.  Python with numpy, no bpy.
"""
from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))

import export_ship_layouts as layouts  # noqa: E402
from export_ship_layouts import ROOT, RUNTIME, number, vec3  # noqa: E402

TARGET = ROOT / "crates/simulation/src/ship_model_data.rs"
# Asset id -> class name, in the order of ``SHIP_STATS``.
SHIPS = (
    ("ship.concept.14.allrounder", "meridian"),
    ("ship.concept.19.kuestenspeer", "passat"),
    ("ship.concept.15.dauerwache", "horizont"),
    ("ship.concept.09.kurier", "depesche"),
    ("ship.concept.08.kontor", "kogge"),
    ("ship.concept.07.karawane", "galeone"),
    ("ship.concept.31.kleinschuerfer", "maulwurf"),
    ("ship.concept.05.pfeil", "sperber"),
    ("ship.concept.21.glaskanne", "hornisse"),
    ("ship.concept.28.sturmgeleit", "seeadler"),
    ("ship.concept.25.kronentraeger", "horst"),
    ("ship.concept.01.werft", "amboss"),
    ("ship.concept.24.tanker", "zisterne"),
    ("ship.concept.32.zubringer", "schwalbe"),
    ("ship.concept.33.faehre", "kranich"),
    ("ship.concept.34.liner", "albatros"),
    ("ship.concept.35.rettung", "storch"),
    ("ship.concept.36.schlepper", "biber"),
    ("ship.concept.37.patrouille", "habicht"),
    ("ship.concept.12.gassammler", "pelikan"),
    ("ship.concept.38.kleingassammler", "libelle"),
    ("ship.concept.39.polier", "polier"),
)
# The Amboss is built in build_ships.py, which names no sockets: the turrets
# stand on its two ``TurretDeck`` discs (top faces of the released LOD0).
AMBOSS_TURRETS = ((0.0, 8.45, 66.0), (0.0, 8.95, -57.0))
# Missile pods on a flank point forward and do not turn.
FIXED_PODS = {"hornisse"}
# How far a mount or a projector keeps from the box it sits on.
CLEAR = 0.5


def collision_boxes(folder, asset_id):
    """``(min, max)`` of every box of the released collision GLB."""
    data = (RUNTIME / folder / f"{asset_id}_collision.glb").read_bytes()
    length = struct.unpack_from("<I", data, 12)[0]
    gltf = json.loads(data[20:20 + length])
    boxes = []
    for node in gltf["nodes"]:
        if "mesh" not in node:
            continue
        if any(key in node for key in ("rotation", "scale", "matrix")):
            raise ValueError(f"{asset_id}: rotated or scaled collision box {node.get('name')}")
        shift = node.get("translation", (0, 0, 0))
        for primitive in gltf["meshes"][node["mesh"]]["primitives"]:
            accessor = gltf["accessors"][primitive["attributes"]["POSITION"]]
            boxes.append(([round(a + s, 3) for a, s in zip(accessor["min"], shift)],
                          [round(a + s, 3) for a, s in zip(accessor["max"], shift)]))
    return boxes


def under_a_turret(box, at):
    """The box cut off below a turret socket, so that it cannot hold the muzzle."""
    low, high = list(box[0]), list(box[1])
    inside = all(low[i] - 0.75 < at[i] < high[i] + 0.75 for i in (0, 2))
    if inside and high[1] > at[1] - CLEAR and low[1] < at[1] + 2.0:
        high[1] = at[1] - CLEAR
    return (low, high) if high[1] > low[1] else None


def behind_a_muzzle(box, at):
    """The box cut off behind the muzzle of a forward gun."""
    low, high = list(box[0]), list(box[1])
    inside = all(low[i] - 0.3 < at[i] < high[i] + 0.3 for i in (0, 1))
    if inside and low[2] - 0.3 < at[2] < high[2] + 0.3:
        low[2] = at[2] + CLEAR
    return (low, high) if high[2] > low[2] else None


def outside_a_projector(box, spec):
    """The box cut back from the face a tractor projector sits in."""
    low, high = list(box[0]), list(box[1])
    at, facing = spec["at"], spec["facing"]
    if all(low[i] - 0.05 < at[i] < high[i] + 0.05 for i in range(3)):
        axis = max(range(3), key=lambda i: abs(facing[i]))
        if facing[axis] > 0:
            high[axis] = at[axis] - 0.06
        else:
            low[axis] = at[axis] + 0.06
    return (low, high) if all(high[i] > low[i] for i in range(3)) else None


def cut(boxes, function, places):
    for place in places:
        boxes = [found for box in boxes if (found := function(box, place))]
    return boxes


def spheres(boxes):
    """``(z, radius)`` chain along the ship, as ``collision::hull_spheres``."""
    stern = max(high[2] for _, high in boxes)
    bow = min(low[2] for low, _ in boxes)

    def radius(start, end):
        here = [(low, high) for low, high in boxes if low[2] < end and high[2] > start]
        half = max(max(-low[0], high[0]) for low, high in here)
        height = (max(high[1] for _, high in here) - min(low[1] for low, _ in here)) / 2
        return max(0.85 * half, min(height, half))

    typical = radius(bow, stern)
    count = min(10, max(1, round((stern - bow) / (1.4 * typical))))
    step = (stern - bow) / count
    result = []
    for index in range(count):
        start = bow + index * step
        size = radius(start, start + step)
        centre = start + step / 2
        if stern - bow > 2 * size:
            centre = min(max(centre, bow + size), stern - size)
        else:
            centre = (bow + stern) / 2
        result.append((round(centre, 2), round(size, 2)))
    return result


def boxes_of(boxes, indent=8):
    pad = " " * indent
    return "&[\n" + "".join(
        f"{pad}LocalAabb::new({vec3(low)}, {vec3(high)}),\n" for low, high in boxes) + " " * (indent - 4) + "]"


def list_of(items, indent=8):
    if not items:
        return "&[]"
    pad = " " * indent
    return "&[\n" + "".join(f"{pad}{item},\n" for item in items) + " " * (indent - 4) + "]"


def model(ship, name):
    layout = ship["layout"]
    folder = ship.get("folder")
    turrets = list(AMBOSS_TURRETS if name == "amboss" else layout.get("turrets", ()))
    fixed = list(layout.get("fixed", ()))
    missiles = list(layout.get("missiles", ()))
    pods = name in FIXED_PODS
    sockets = [(f"{name}_fixed_{i}", "Fixed", at) for i, at in enumerate(fixed)]
    sockets += [(f"{name}_turret_{i}", "Turret", at) for i, at in enumerate(turrets)]
    sockets += [(f"{name}_missile_{i}", "Pod" if pods else "Launcher", at) for i, at in enumerate(missiles)]
    solid = collision_boxes(folder, ship["id"])
    hull = cut(solid, under_a_turret, turrets + ([] if pods else missiles))
    hull = cut(hull, behind_a_muzzle, fixed + (missiles if pods else []))
    beam_hull = cut(solid, outside_a_projector, layout.get("projectors", ()))
    containers = layout.get("containers", ())
    large = bool(containers) and layouts.is_large(containers[0])
    side = bool(containers) and containers[0]["out"][0] != 0
    if any(layouts.is_large(c) != large or (c["out"][0] != 0) != side for c in containers):
        raise ValueError(f"{name}: containers of different kinds")
    bounds = ship["bounds"]
    # Containers stand a little proud of the hull.
    low, high = list(bounds["min"]), list(bounds["max"])
    for c in containers:
        size = layouts.BOXES[large]
        low = [min(a, c["centre"][i] - size[i] / 2) for i, a in enumerate(low)]
        high = [max(a, c["centre"][i] + size[i] / 2) for i, a in enumerate(high)]
    capsules = layout.get("capsules", ())
    if layout.get("cockpit"):
        capsule = "Cockpit"
    else:
        capsule = "Large" if capsules[0]["size"] == "large" else "Medium"
    projectors = [f"Projector {{ position: {vec3(p['at'])}, facing: {vec3(p['facing'])}, "
                  f"radius: {number(p['radius'])} }}" for p in layout.get("projectors", ())]
    return (
        f"pub(crate) const {name.upper()}: ShipModel = ShipModel {{\n"
        f"    asset_id: \"{ship['id']}\",\n"
        f"    min: {vec3(bounds['min'])},\n"
        f"    max: {vec3(bounds['max'])},\n"
        f"    reach_min: {vec3(low)},\n"
        f"    reach_max: {vec3(high)},\n"
        "    sockets: "
        + list_of([f"Socket {{ id: \"{i}\", kind: SocketKind::{kind}, at: {vec3(at)} }}"
                   for i, kind, at in sockets])
        + ",\n"
        f"    hull: {boxes_of(hull)},\n"
        f"    beam_hull: {boxes_of(beam_hull)},\n"
        f"    spheres: {list_of([f'({number(z)}, {number(r)})' for z, r in spheres(solid)])},\n"
        f"    berths: {list_of([vec3(c['centre']) for c in containers])},\n"
        f"    large_containers: {str(large).lower()},\n"
        f"    side_berths: {str(side).lower()},\n"
        f"    projectors: {list_of(projectors)},\n"
        f"    airlocks: {list_of([vec3(a['at']) for a in layout.get('airlocks', ())])},\n"
        f"    capsule: Capsule::{capsule},\n"
        f"    ground: {number(layout.get('ground', 0.0))},\n"
        "};\n"
    )


def main():
    ships = {ship["id"]: ship for ship in layouts.read_ships()}
    ships["ship.concept.01.werft"]["folder"] = "construction_ships"
    text = ("//! Generated by `scripts/blender/v3/export_ship_sim_data.py`; do not edit.\n\n"
            "use bevy_math::Vec3;\n\n"
            "use crate::containers::Projector;\n"
            "use crate::definitions::LocalAabb;\n"
            "use crate::fleet::{Capsule, ShipModel, Socket, SocketKind};\n\n"
            + "\n".join(f"/// `{asset_id}`\n#[rustfmt::skip]\n" + model(ships[asset_id], name)
                        for asset_id, name in SHIPS))
    TARGET.write_text(text, encoding="utf-8")
    print(f"{TARGET.relative_to(ROOT)}: {len(SHIPS)} ships")


if __name__ == "__main__":
    main()
