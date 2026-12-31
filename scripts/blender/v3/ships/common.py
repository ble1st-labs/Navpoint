"""Shared contract of the v3 ship, drone and part modules.

Every ``ships/<stem>.py`` defines::

    ASSET_ID = "ship.concept.05.pfeil"
    NAME = "Sperber"            # German display name, ASCII
    GROUP = "fleet_v3"          # folder under assets/runtime
    ACCENT = "#B4492F"
    CLASS = "S"                 # S, M, L, XL, XXL, drone, part
    LAYOUT = {...}              # plain data, see below
    def build(s): ...           # hull geometry with the Ship helpers

and is built with ``build_ships.py -- --ship <stem>``.  Modules must import with
plain Python (no bpy): the game tables are generated from ``LAYOUT``.

``LAYOUT`` keys (all optional, coordinates +Y up, -Z forward, +X right):

``turrets``     [(x, y, z)]            socket centre on the deck surface
``fixed``       [(x, y, z)]            muzzle of a fixed forward weapon
``missiles``    [(x, y, z)]            launcher position
``projectors``  [{"at", "facing", "radius"}]   facing is an axis unit vector;
                optional ``near``: left out of LOD2
``drones``      [{"kind", "at", "out"}]        kind: guard, grab, mine, mend,
                                       carry (large hatch for the large
                                       build drone);
                                       ``at`` hatch centre on the hull face,
                                       ``out`` axis unit vector out of it
``utility``     [{"at", "size"}]       square utility socket, ``at`` centre on a
                deck surface, ``size`` its edge length; ``built``: the
                builder already shapes it
``decoys``      [{"at", "out", "size"}]  fixed decoy launcher, ``at`` centre on
                the hull face, ``out`` axis unit vector it ejects along,
                ``size`` its short edge (long 1.6 x, proud 0.5 x)
``airlocks``    [{"at", "out", optional "size"}]  boarding hatch on a flank,
                ``at`` its outer face, ``out`` (+-1, 0, 0)
``gear``        [(x, y, z)]            top of each landing leg on the belly
``ground``      y                      sole height of the extended legs
``bays``        [{"type": "deck", "centre": (x, deck_top, z)}]  or
                [{"type": "flank", "side": +-1, "centre": (face_x, floor_y, z)}]
``containers``  [{"centre", "size": (w, h, l), "out": axis, "face": f}]  berths
``capsules``    [{"size": "medium"|"large", "centre", "out": axis, "face": f}]
                ``centre`` is where the docked container/capsule sits, ``out``
                the way it leaves, optional ``face`` the hull surface coordinate
                on that axis (draws an accent rim).  Sink them into the hull:
                at most 0.5 above the surface (containers: at most a third).

``cockpit``     {"at", "nozzles", "brakes", "size", optional "depth"}: the
                canopy is the escape capsule, on a tub hidden below it.  The
                hull stays whole.  Built as ``utility.escape_capsule.<stem>``
                with its origin at ``at``; nozzles and brakes are in ship
                coordinates.
A medium capsule with ``"flush": (half_x, z0, z1, depth)`` (relative to its
centre) lies under a shaped hatch opening of that size instead of an open berth.

``finish`` cuts the recesses for containers, capsules and drones out of the
hull and adds turret decks, projector sockets, landing gear wells and hatch
frames, so ``build`` only shapes the hull and the bays.  Containers, capsules,
gear legs, hatch covers and bay doors are drawn by the game.
"""
from __future__ import annotations

import re

# Triangle budgets (LOD0, LOD1, LOD2), design.md §7.1.
BUDGETS = {
    "S": (4500, 2200, 700),
    "M": (7500, 3600, 1300),
    "L": (11000, 5200, 2000),
    "XL": (14000, 6800, 2700),
    "XXL": (15000, 7000, 2800),
    "drone": (900, 400, 150),
    "part": (900, 400, 150),
}
# Width, height including extended gear and hanging containers, length.
S_LIMIT = (30.0, 11.0, 38.0)
# Every ship with landing gear must fit every bay.
GEAR_LIMIT = (32.0, 14.0, 66.0)
# Ships that get extendable landing gear: all of class S and the small M.
GEAR_SHIPS = ("ship.m2.scout", "ship.m2.standard", "ship.concept.05.pfeil", "ship.concept.09.kurier",
              "ship.concept.19.kuestenspeer", "ship.concept.21.glaskanne", "ship.concept.31.kleinschuerfer",
              "ship.concept.32.zubringer", "ship.concept.35.rettung", "ship.concept.36.schlepper",
              "ship.concept.37.patrouille",
              "ship.concept.38.kleingassammler")
# Clear size of every ship bay, on ships and stations: the craft lies along z.
# Deck bay: width x, depth y, length z.  Flank bay: depth x, height y, length z.
DECK_BAY = (36.0, 16.0, 70.0)
FLANK_BAY = (36.0, 16.0, 70.0)
# Half width the hull needs beside a deck bay, so the door leaves can slide out.
DECK_BAY_OUTER = 27.2
CAPSULE_SIZES = {"medium": (4.4, 3.0, 7.2), "large": (6.2, 2.7, 9.8)}
# Depth of a drone shaft behind a side hatch / a deck hatch.
SHAFT_SIDE, SHAFT_TOP = 6.5, 4.5
DRONE_SIZE = (4.0, 2.0, 5.0)  # width, height, length
HATCH = (5.0, 3.0)  # width along the face, height
# Hatch and shaft of the large build drone (drones/drone_mend_heavy.py).
HATCH_CARRY, SHAFT_CARRY = (12.0, 6.0), 14.0
DRONE_KINDS = ("guard", "grab", "mine", "mend", "carry")


def _axis(vector):
    values = [abs(v) for v in vector]
    if sorted(values) != [0, 0, 1]:
        raise ValueError(f"not an axis unit vector: {vector}")
    return "XYZ"[values.index(1)]


def turret_deck(s, at):
    """Flush slew ring socket; the turret itself is a separate asset."""
    x, y, z = at
    s.cyl("TurretDeck", (x, y + 0.08, z), 1.55, 0.2, "dark", axis="Y")


def projector(s, spec):
    position, facing, radius = spec["at"], spec["facing"], spec["radius"]
    axis = _axis(facing)
    at = lambda lift: tuple(p + f * lift for p, f in zip(position, facing))
    s.cyl("ProjectorRim", at(0.04), radius * 1.3, 0.24, "accent", axis=axis, segments=8)
    s.cyl("ProjectorSocket", at(0.1), radius, 0.28, "dark", axis=axis, segments=8)


def utility_socket(s, spec):
    """Square warning-yellow socket with two bus bars: unlike the round turret
    rings and the octagonal projectors.  The equipment is a separate asset."""
    if spec.get("built"):  # the hull builder shapes it itself
        return
    (x, y, z), size = spec["at"], spec["size"]
    if s.lod != "LOD0":  # one flat tile; the larger ships have no triangles to spare
        h, top = size / 2, y + 0.12
        s.quad("UtilityTile", [(x - h, top, z - h), (x - h, top, z + h), (x + h, top, z + h), (x + h, top, z - h)],
               "warn")
        return
    s.box("UtilityFrame", (x, y + 0.02, z), (size, 0.2, size), "warn")
    s.box("UtilityBed", (x, y + 0.1, z), (size * 0.72, 0.12, size * 0.72), "dark")
    for side in (-1, 1):
        s.box("UtilityBar", (x + side * size * 0.17, y + 0.17, z), (size * 0.12, 0.08, size * 0.56), "second")


def decoy_launcher(s, spec):
    """Low box with three tube mouths and a heat band.  The game ejects the
    decoys from the middle of its outer face."""
    at, out, size = spec["at"], spec["out"], spec["size"]
    if s.lod != "LOD0":
        return
    normal = "XYZ".index(_axis(out))
    along = 0 if normal == 2 else 2
    across = 3 - normal - along
    sign = out[normal]

    def part(name, lift, height, shift, length, width, paint):
        centre, extent = list(at), [0.0, 0.0, 0.0]
        centre[normal] += sign * lift * size
        centre[along] += shift * size
        extent[normal], extent[along], extent[across] = height * size, length * size, width * size
        s.box(name, tuple(centre), tuple(extent), paint)

    part("DecoyCase", 0.15, 0.7, 0.0, 1.6, 1.0, "second")
    for shift in (-0.45, 0.0, 0.45):
        part("DecoyMouth", 0.52, 0.08, shift, 0.34, 0.56, "dark")
    part("DecoyBand", 0.51, 0.04, 0.0, 1.5, 0.12, "flare")


def airlock(s, spec):
    """Boarding hatch on a flank: an accent collar, a dark door with its seam
    and two lamps.  ``at`` is the outer face of the hull, ``out`` the flank's
    way out; ships couple here (crates/simulation/src/coupling.rs)."""
    (x, y, z), side, size = spec["at"], spec["out"][0], spec.get("size", 4.2)
    if s.lod == "LOD2":
        return
    if s.lod == "LOD1":
        s.box("AirlockDoor", (x + side * 0.05, y, z), (0.3, size * 0.8, size * 0.8), "dark")
        return
    s.box("AirlockCollar", (x, y, z), (0.44, size, size), "accent")
    s.box("AirlockDoor", (x + side * 0.12, y, z), (0.36, size * 0.76, size * 0.76), "dark")
    s.box("AirlockSeam", (x + side * 0.32, y, z), (0.08, size * 0.7, size * 0.05), "second")
    for lift in (-1, 1):
        s.box("AirlockLamp", (x + side * 0.26, y + lift * size * 0.44, z), (0.08, size * 0.07, size * 0.4),
              "engine")


def gear_well(s, at):
    """Closed flush leg door on the belly."""
    x, y, z = at
    s.box("GearWell", (x, y, z), (1.4, 0.1, 2.2), "dark")
    if s.lod == "LOD0":
        s.box("GearSeam", (x, y - 0.06, z), (0.12, 0.04, 2.0), "accent")


def shaft_depth(spec):
    if spec["kind"] == "carry":
        return SHAFT_CARRY
    return SHAFT_TOP if spec["out"][1] else SHAFT_SIDE


def hatch_size(out, kind=None):
    """Extent of the hatch opening for a face with normal ``out``."""
    width, height = HATCH_CARRY if kind == "carry" else HATCH
    axis = _axis(out)
    if axis == "X":
        return (0.0, height, width)
    if axis == "Z":
        return (width, height, 0.0)
    return (width, 0.0, width)


def cut(s, centre, size):
    """Remove the box from every part of the current LOD (windows excepted)."""
    import bpy
    from mathutils import Vector

    bpy.context.view_layer.update()
    collection = s.collections[s.lod]
    low = [c - v / 2 for c, v in zip(centre, size)]
    high = [c + v / 2 for c, v in zip(centre, size)]
    targets = []
    for obj in collection.objects:
        if "Window" in obj.name:
            continue
        points = [obj.matrix_world @ Vector(corner) for corner in obj.bound_box]
        if all(min(p[i] for p in points) < high[i] and max(p[i] for p in points) > low[i] for i in range(3)):
            targets.append(obj)
    if not targets:
        return
    before = set(collection.objects)
    s.box("Cutter", centre, size, "dark")
    cutter = next(obj for obj in collection.objects if obj not in before)
    for target in targets:
        modifier = target.modifiers.new("Recess", "BOOLEAN")
        modifier.operation = "DIFFERENCE"
        modifier.solver = "EXACT"
        modifier.object = cutter
        target.modifiers.move(len(target.modifiers) - 1, 0)
        bpy.context.view_layer.objects.active = target
        bpy.ops.object.modifier_apply(modifier=modifier.name)
    bpy.data.objects.remove(cutter)


def recess(s, centre, size, out, inner, outer, surface=None):
    """Cut a pocket open towards ``out`` and line it.  ``centre``/``size`` give
    its cross section; along ``out`` it runs from ``inner`` to ``outer``
    (offsets from ``centre``).  The lining stops at ``surface``, the hull face,
    so that it never stands proud of a shallow pocket."""
    normal = "XYZ".index(_axis(out))
    sign = out[normal]

    def span(low, high, grow=(0.0, 0.0, 0.0)):
        middle, extent = list(centre), [v + g for v, g in zip(size, grow)]
        middle[normal] = centre[normal] + sign * (low + high) / 2
        extent[normal] = abs(high - low)
        return middle, extent

    cut(s, *[tuple(v) for v in span(inner, outer + 0.6)])
    middle, extent = span(inner + 0.03, inner + 0.2, (-0.06, -0.06, -0.06))
    s.box("RecessFloor", tuple(middle), tuple(extent), "dark")
    for axis in range(3):
        if axis == normal:
            continue
        for side in (-1, 1):
            end = outer - 0.6 if outer - inner > 1.2 else outer - 0.1
            if surface is not None:
                end = min(end, surface - 0.05)
            if end - inner <= 0.25:
                continue
            middle, extent = span(inner + 0.2, end)
            middle[axis] = centre[axis] + side * (size[axis] / 2 - 0.12)
            extent[axis] = 0.18
            s.box("RecessWall", tuple(middle), tuple(extent), "dark")


def flush_pocket(s, spec):
    """Shaped pocket in a deck whose opening just frames the capsule's back."""
    (x, _, z), face = spec["centre"], spec["face"]
    half, z0, z1, depth = spec["flush"]
    chamfer = min(0.9, half / 2)
    outline = [(x - half + chamfer, z + z0), (x + half - chamfer, z + z0), (x + half, z + z0 + chamfer),
               (x + half, z + z1 - chamfer), (x + half - chamfer, z + z1), (x - half + chamfer, z + z1),
               (x - half, z + z1 - chamfer), (x - half, z + z0 + chamfer)]
    prism_cut(s, [(px, face - depth, pz) for px, pz in outline], (0.0, depth + 0.6, 0.0))
    s.box("RecessFloor", (x, face - depth + 0.12, z + (z0 + z1) / 2),
          (half * 2 - 0.2, 0.18, z1 - z0 - 2 * chamfer), "dark")


def prism_object(s, base, along):
    """Closed mesh from the polygon ``base`` pushed by ``along``, outward normals."""
    import bmesh
    import bpy

    count = len(base)
    vertices = list(base) + [tuple(a + b for a, b in zip(p, along)) for p in base]
    faces = [tuple(range(count)), tuple(range(2 * count - 1, count - 1, -1))]
    faces += [(i, i + count, (i + 1) % count + count, (i + 1) % count) for i in range(count)]
    mesh = bpy.data.meshes.new("Cutter")
    mesh.from_pydata(vertices, [], faces)
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(s.materials["hull"])
    obj = bpy.data.objects.new("Cutter", mesh)
    s.collections[s.lod].objects.link(obj)
    obj.parent = s.root
    return obj


def boolean(target, cutter, operation):
    import bpy

    modifier = target.modifiers.new("Split", "BOOLEAN")
    modifier.operation = operation
    modifier.solver = "EXACT"
    modifier.object = cutter
    target.modifiers.move(len(target.modifiers) - 1, 0)
    bpy.context.view_layer.objects.active = target
    bpy.ops.object.modifier_apply(modifier=modifier.name)


def prism_cut(s, base, along):
    """Like ``cut`` with a prism instead of a box."""
    import bpy
    from mathutils import Vector

    bpy.context.view_layer.update()
    low = [min(p[i] + min(along[i], 0.0) for p in base) for i in range(3)]
    high = [max(p[i] + max(along[i], 0.0) for p in base) for i in range(3)]
    targets = []
    for obj in s.collections[s.lod].objects:
        if "Window" not in obj.name and _touches(obj, low, high, Vector):
            targets.append(obj)
    cutter = prism_object(s, base, along)
    for target in targets:
        boolean(target, cutter, "DIFFERENCE")
    bpy.data.objects.remove(cutter)


def _touches(obj, low, high, Vector):
    points = [obj.matrix_world @ Vector(corner) for corner in obj.bound_box]
    return all(min(p[i] for p in points) < high[i] and max(p[i] for p in points) > low[i] for i in range(3))


COCKPIT_PARTS = re.compile(r"__(Canopy|CanopyRib|CanopyBow|CanopyFrame)_\d+")


def _canopy_rings(objects):
    """(z, half width, bottom, top) of every cross-section of the canopy loft."""
    rings = {}
    for obj in objects:
        if re.search(r"__Canopy_\d+", obj.name):
            for vertex in obj.data.vertices:
                rings.setdefault(round(vertex.co.z, 2), []).append(vertex.co)
    return [(z, max(abs(p.x) for p in points), min(p.y for p in points), max(p.y for p in points))
            for z, points in sorted(rings.items())]


def _tub(s, spec, containers):
    """Pressure tub under the canopy, hidden in the hull while docked."""
    widest = max(half for _, half, _, _ in s.cockpit_rings)
    sections = []
    for index, (z, half, low, _) in enumerate(s.cockpit_rings):
        bottom = low - spec.get("depth", 1.1) * half / widest
        for berth in containers:  # stay out of the container pockets
            centre, size = berth["centre"], berth["size"]
            if abs(z - centre[2]) < size[2] / 2 + 0.5:
                bottom = max(bottom, centre[1] + size[1] / 2 + 0.3)
        bottom = min(bottom, low - 0.15)
        top = low + 0.08
        z += 0.08 if index == 0 else -0.08 if index == len(s.cockpit_rings) - 1 else 0.0
        sections.append((z, half * 0.85, bottom, top, min(0.25, (top - bottom) * 0.35, half * 0.4)))
    s.loft("Tub", sections)


def _seat(s, hull):
    """Dark floor on the deck where the canopy sat."""
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree

    vertices, polygons = [], []
    for obj in hull:
        if len(obj.data.polygons) > 1:
            start = len(vertices)
            vertices += [v.co.copy() for v in obj.data.vertices]
            polygons += [[start + i for i in polygon.vertices] for polygon in obj.data.polygons]
    tree = BVHTree.FromPolygons(vertices, polygons)
    across, along = (-0.75, -0.375, 0.0, 0.375, 0.75), 4
    rows = []
    for a, b in zip(s.cockpit_rings, s.cockpit_rings[1:]):
        for step in range(along + (b is s.cockpit_rings[-1])):
            z, half, low, high = (u + (v - u) * step / along for u, v in zip(a, b))
            row = []
            for fraction in across:
                hit = tree.ray_cast(Vector((half * fraction, high + 0.5, z)), Vector((0.0, -1.0, 0.0)))[0]
                usable = hit is not None and low - 0.05 <= hit.y <= high
                row.append((half * fraction, hit.y + 0.05, z) if usable else None)
            rows.append(row)
    points, faces = [], []
    for near, far in zip(rows, rows[1:]):
        for i in range(len(across) - 1):
            corners = (near[i], far[i], far[i + 1], near[i + 1])
            if all(corners):
                faces.append(tuple(range(len(points), len(points) + 4)))
                points += corners
    if faces:
        s.mesh("Seat", points, faces, "dark")


def split(s, spec, keep, containers):
    """The cockpit capsule is the canopy with a tub under it, like the Lotse's;
    the hull stays whole.  ``keep`` is "hull" or "cockpit".  LOD0 comes first."""
    import bpy

    bpy.context.view_layer.update()
    objects = list(s.collections[s.lod].objects)
    if s.lod == "LOD0":
        s.cockpit_rings = _canopy_rings(objects)
    cockpit = [obj for obj in objects if COCKPIT_PARTS.search(obj.name)]
    hull = [obj for obj in objects if obj not in cockpit]
    if keep == "cockpit":
        for obj in hull:
            bpy.data.objects.remove(obj)
        _tub(s, spec, containers)
        return
    if s.lod != "LOD2":  # too far to tell the seat from the deck
        _seat(s, hull)
    for obj in cockpit:
        bpy.data.objects.remove(obj)


def cockpit_jets(s, spec):
    """Separation nozzles (hidden in the hull while docked) and brake jets."""
    size = spec["size"]
    for at in spec["nozzles"]:
        s.cyl("Thruster", at, size * 0.55, 0.3, "dark", axis="Y", radius_top=size * 0.4)
    if s.lod != "LOD2":
        for at in spec["brakes"]:
            s.cyl("BrakeThruster", at, size * 0.35, 0.16, "dark", axis="Y")


def berth(s, spec, size):
    """Recess a container or capsule so it sits inside the hull."""
    if "flush" in spec:
        flush_pocket(s, spec)
        return
    centre, out = spec["centre"], spec["out"]
    normal = "XYZ".index(_axis(out))
    half = size[normal] / 2
    pocket = tuple(v + 0.4 for v in size)
    face = spec.get("face")
    surface = None if face is None else (face - centre[normal]) * out[normal]
    recess(s, centre, pocket, out, -half - 0.2, half, surface)
    if face is None or s.lod == "LOD2":
        return
    first, second = [i for i in range(3) if i != normal]
    for along, across in ((first, second), (second, first)):
        for side in (-1, 1):
            position, extent = list(centre), [0.4, 0.4, 0.4]
            position[across] += side * (pocket[across] / 2 + 0.22)
            position[normal] = face + out[normal] * 0.06
            extent[along] = pocket[along] + 0.84
            extent[normal] = 0.16
            s.box("BerthRim", tuple(position), tuple(extent), "accent")


def drone_shaft(s, spec):
    """Visible shaft behind a drone hatch, with rails and lamps."""
    at, out = spec["at"], spec["out"]
    normal = "XYZ".index(_axis(out))
    depth = shaft_depth(spec)
    size = tuple(v if v else 1.0 for v in hatch_size(out, spec["kind"]))
    recess(s, at, size, out, -depth, 0.0)
    across = 0 if normal != 0 else 2
    height = 1 if normal != 1 else 2
    for side in (-1, 1):
        position, extent = list(at), [0.2, 0.2, 0.2]
        position[normal] = at[normal] - out[normal] * (depth / 2 + 0.3)
        position[across] += side * (size[across] / 2 - 0.3)
        position[height] -= size[height] / 2 - 0.3
        extent[normal] = depth - 1.0
        s.box("ShaftRail", tuple(position), tuple(extent), "accent")
        position[normal] = at[normal] - out[normal] * (depth - 0.35)
        position[height] += size[height] - 0.6
        extent = [0.3, 0.3, 0.3]
        extent[across] = 0.9
        extent[normal] = 0.12
        s.box("ShaftLamp", tuple(position), tuple(extent), "window")


def drone_hatch(s, spec):
    """Frame of a drone shaft; the sliding cover is drawn by the game."""
    at, out = spec["at"], spec["out"]
    size = hatch_size(out, spec["kind"])
    centre = tuple(a + o * 0.04 for a, o in zip(at, out))
    if s.lod == "LOD2":
        s.box("DroneMouth", centre, tuple(v if v else 0.08 for v in size), "dark")
        return
    normal = "XYZ".index(_axis(out))
    first, second = [i for i in range(3) if i != normal]
    for along, across in ((first, second), (second, first)):
        for side in (-1, 1):
            position = list(centre)
            position[across] += side * (size[across] / 2 + 0.15)
            position[normal] += out[normal] * 0.04
            extent = [0.3, 0.3, 0.3]
            extent[along] = size[along] + 0.6
            extent[normal] = 0.14
            s.box("DroneFrame", tuple(position), tuple(extent), "accent")


def finish(s, layout):
    for spec in layout.get("containers", ()):
        if "out" in spec:
            berth(s, spec, spec["size"])
    for spec in layout.get("capsules", ()):
        berth(s, spec, CAPSULE_SIZES[spec["size"]])
    if s.lod != "LOD2":
        for spec in layout.get("drones", ()):
            drone_shaft(s, spec)
    for at in layout.get("turrets", ()):
        turret_deck(s, at)
    for spec in layout.get("projectors", ()):
        if s.lod != "LOD2" or not spec.get("near"):
            projector(s, spec)
    for spec in layout.get("utility", ()):
        utility_socket(s, spec)
    for spec in layout.get("decoys", ()):
        decoy_launcher(s, spec)
    for spec in layout.get("airlocks", ()):
        airlock(s, spec)
    for at in layout.get("gear", ()):
        gear_well(s, at)
    for spec in layout.get("drones", ()):
        drone_hatch(s, spec)


def deck_bay(s, x, top, z, outer=DECK_BAY_OUTER):
    """Ship bay opening upwards: floor, walls, shoulders out to ``outer`` and
    door tracks.  Keep all other geometry out of x +-18, y top-16..top+1,
    z +-35; put bulkheads before and behind it."""
    width, depth, length = DECK_BAY
    floor = top - depth
    half, ends = length / 2, (z - length / 2, z + length / 2)
    s.loft("BayFloor", [(end, width / 2 + 2.5, floor - 2.5, floor, 1.0, x) for end in ends], "second")
    for side in (-1, 1):
        s.box("BayWall", (x + side * (width / 2 + 1.5), top - depth / 2 - 0.05, z), (3.0, depth - 0.1, length),
              "second")
        shoulder = outer - (width / 2 + 3.0)
        if shoulder > 0.2:
            s.loft("Shoulder", [(end, shoulder / 2, floor, top, min(1.6, shoulder / 3),
                                 x + side * (width / 2 + 3.0 + shoulder / 2)) for end in ends])
    for end in (z - half - 0.9, z + half + 0.9):
        s.box("Track", (x, top - 0.1, end), (outer * 2, 0.6, 1.4), "dark")
    for end in (z - half - 0.1, z + half + 0.1):
        s.box("BayRim", (x, top - 0.5, end), (width, 1.0, 0.4), "accent")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        s.box("GuideStripe", (x + side * 16.0, floor + 0.08, z), (0.5, 0.12, length - 4.0), "accent")
        for offset in (-28.0, -14.0, 0.0, 14.0, 28.0):
            s.box("BayLamp", (x + side * (width / 2 - 0.08), top - 5.0, z + offset), (0.2, 0.6, 3.0), "window")


def flank_bay(s, side, face, floor, z):
    """Ship bay entered sideways through the face x = ``face`` (``side`` +1
    starboard, -1 port).  Keep all other geometry out of the box 36 deep from
    the face, y floor..floor+16, z +-35.  Above and below the opening the face
    needs 8 u of wall for the door halves."""
    depth, height, width = FLANK_BAY
    inner = face - side * depth
    middle = (face + inner) / 2
    s.box("BayFloor", (middle, floor - 0.6, z), (depth, 1.2, width + 2.0), "second")
    s.box("BayRoof", (middle, floor + height + 0.6, z), (depth, 1.2, width + 2.0), "second")
    s.box("BayBack", (inner - side * 0.6, floor + height / 2, z), (1.2, height, width + 2.0), "second")
    for end in (-1, 1):
        s.box("BayWall", (middle, floor + height / 2, z + end * (width / 2 + 0.5)), (depth, height, 1.0), "second")
    for lift in (-0.2, height + 0.2):
        s.box("BayLip", (face, floor + lift, z), (0.5, 0.4, width + 0.8), "accent")
    if s.lod == "LOD2":
        return
    for end in (-1, 1):
        s.box("GuideStripe", (middle, floor + 0.08, z + end * 31.0), (depth - 4.0, 0.12, 0.5), "accent")
        for offset in (8.0, 18.0, 28.0):
            s.box("BayLamp", (face - side * offset, floor + 10.0, z + end * (width / 2 - 0.08)), (3.0, 0.6, 0.2),
                  "window")


def bay_box(spec):
    """(min, max) of the free volume of a bay, shrunk by 1 u against its linings."""
    x, y, z = spec["centre"]
    if spec["type"] == "deck":
        width, depth, length = DECK_BAY
        low, high = (x - width / 2, y - depth, z - length / 2), (x + width / 2, y + 1.0, z + length / 2)
    else:
        depth, height, length = FLANK_BAY
        inner = x - spec["side"] * depth
        low, high = (min(x, inner), y, z - length / 2), (max(x, inner), y + height, z + length / 2)
    return tuple(v + 1.0 for v in low), tuple(v - 1.0 for v in high)


def check(asset_id, cls, layout, points, triangles):
    """Errors of a built model: ``points`` are the LOD0 vertices, ``triangles``
    the counts per LOD."""
    errors = []
    low = [min(p[i] for p in points) for i in range(3)]
    high = [max(p[i] for p in points) for i in range(3)]
    for lod, count, budget in zip(("LOD0", "LOD1", "LOD2"), triangles, BUDGETS[cls]):
        if count > budget:
            errors.append(f"{lod} has {count} triangles, budget {budget}")
    gear, ground = layout.get("gear", ()), layout.get("ground")
    if asset_id in GEAR_SHIPS and (len(gear) < 3 or ground is None):
        errors.append("needs at least three landing legs and a ground height")
    bottom = low[1]
    for spec in layout.get("containers", ()):
        bottom = min(bottom, spec["centre"][1] - spec["size"][1] / 2)
    if gear:
        if ground is None or ground > bottom - 0.3:
            errors.append(f"ground must be at most {bottom - 0.3:.2f} (hull and containers end at {bottom:.2f})")
        for x, y, z in gear:
            if ground is not None and y - ground < 0.6:
                errors.append(f"leg at {(x, y, z)} is shorter than 0.6")
    size = (high[0] - low[0], high[1] - min(bottom, ground if ground is not None else bottom), high[2] - low[2])
    limits = [("class S", S_LIMIT)] if cls == "S" else []
    if asset_id in GEAR_SHIPS:
        limits.append(("bay fit", GEAR_LIMIT))
    for label, limit in limits:
        for name, value, most in zip(("width", "height with gear", "length"), size, limit):
            if value > most + 0.05:
                errors.append(f"{label} {name} {value:.2f} exceeds {most}")
    if asset_id.startswith("ship."):
        if not layout.get("containers") or any("out" not in c for c in layout.get("containers", ())):
            errors.append("needs at least one container berth, each with an out direction")
        if not layout.get("capsules") and not layout.get("cockpit"):
            errors.append("needs a rescue capsule berth or a cockpit capsule")
        if not layout.get("utility") or not layout.get("decoys"):
            errors.append("needs a utility socket and decoy launchers")
    pockets = []
    for spec in layout.get("containers", ()):
        pockets.append(("container", spec["centre"], spec["size"]))
    for spec in layout.get("capsules", ()):
        pockets.append(("capsule", spec["centre"], CAPSULE_SIZES[spec["size"]]))
    for spec in layout.get("drones", ()):
        depth = shaft_depth(spec)
        centre = tuple(a - o * depth / 2 for a, o in zip(spec["at"], spec["out"]))
        extent = tuple(depth if o else (v or 1.0)
                       for o, v in zip(spec["out"], hatch_size(spec["out"], spec["kind"])))
        pockets.append(("drone shaft", centre, extent))
    for spec in layout.get("utility", ()):
        size = spec["size"]
        x, y, z = spec["at"]
        pockets.append(("utility socket", (x, y + 0.17, z), (size, 0.1, size)))
    for spec in layout.get("decoys", ()):
        normal = "XYZ".index(_axis(spec["out"]))
        along = 0 if normal == 2 else 2
        centre = tuple(a + o * 0.35 * spec["size"] for a, o in zip(spec["at"], spec["out"]))
        extent = [spec["size"]] * 3
        extent[normal], extent[along] = 0.3 * spec["size"], 1.6 * spec["size"]
        pockets.append(("decoy launcher", centre, tuple(extent)))

    for spec in layout.get("airlocks", ()):
        size = spec.get("size", 4.2)
        x, y, z = spec["at"]
        pockets.append(("airlock", (x + spec["out"][0] * 0.2, y, z), (0.4, size, size)))

    def overlap(a_low, a_high, b_low, b_high):
        return all(a_low[i] < b_high[i] - 0.05 and a_high[i] > b_low[i] + 0.05 for i in range(3))

    boxes = [(name, [c - v / 2 for c, v in zip(centre, extent)], [c + v / 2 for c, v in zip(centre, extent)])
             for name, centre, extent in pockets]
    for index, (name, a_low, a_high) in enumerate(boxes):
        for number, spec in enumerate(layout.get("bays", ())):
            if overlap(a_low, a_high, *bay_box(spec)):
                errors.append(f"{name} at {pockets[index][1]} reaches into ship bay {number}")
        for other, b_low, b_high in boxes[index + 1:]:
            if overlap(a_low, a_high, b_low, b_high):
                errors.append(f"{name} at {pockets[index][1]} overlaps a {other}")
    for spec in layout.get("drones", ()):
        _axis(spec["out"])
        if spec["kind"] not in DRONE_KINDS:
            errors.append(f"unknown drone kind {spec['kind']}")
        if any(not low[i] - 0.5 <= spec["at"][i] <= high[i] + 0.5 for i in range(3)):
            errors.append(f"drone hatch {spec['at']} is outside the hull")
    for index, spec in enumerate(layout.get("bays", ())):
        box_low, box_high = bay_box(spec)
        inside = [p for p in points if all(box_low[i] < p[i] < box_high[i] for i in range(3))
                  # floor markings may rise a little above the floor
                  and p[1] > box_low[1] - 0.5]
        if inside:
            sample = tuple(round(v, 1) for v in inside[0])
            errors.append(f"bay {index} is not free: {len(inside)} vertices inside, e.g. {sample}")
    return errors
