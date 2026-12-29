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
``drones``      [{"kind", "at", "out"}]        kind: guard, grab, mine, mend;
                                       ``at`` hatch centre on the hull face,
                                       ``out`` axis unit vector out of it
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

``cockpit``     {"profile": [(z, y)], "half", "at", "nozzles", "brakes", "size"}:
                the cockpit that is the escape capsule.  Everything inside the
                side profile (extruded across x +-half) is cut out of the
                finished hull and built as ``utility.escape_capsule.<stem>``
                with its origin at ``at``; nozzles and brakes are in ship
                coordinates.  Docked, both parts give the whole ship again.
A medium capsule with ``"flush": (half_x, z0, z1, depth)`` (relative to its
centre) lies under a shaped hatch opening of that size instead of an open berth.

``finish`` cuts the recesses for containers, capsules and drones out of the
hull and adds turret decks, projector sockets, landing gear wells and hatch
frames, so ``build`` only shapes the hull and the bays.  Containers, capsules,
gear legs, hatch covers and bay doors are drawn by the game.
"""
from __future__ import annotations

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
              "ship.concept.37.patrouille")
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
DRONE_KINDS = ("guard", "grab", "mine", "mend")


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


def gear_well(s, at):
    """Closed flush leg door on the belly."""
    x, y, z = at
    s.box("GearWell", (x, y, z), (1.4, 0.1, 2.2), "dark")
    if s.lod == "LOD0":
        s.box("GearSeam", (x, y - 0.06, z), (0.12, 0.04, 2.0), "accent")


def hatch_size(out):
    """Extent of the hatch opening for a face with normal ``out``."""
    width, height = HATCH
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


def _in_profile(z, y, profile):
    inside = False
    for (z0, y0), (z1, y1) in zip(profile, profile[1:] + profile[:1]):
        if (y0 > y) != (y1 > y) and z < z0 + (y - y0) / (y1 - y0) * (z1 - z0):
            inside = not inside
    return inside


def _on_cut(points, normal, spec):
    """Whether a face lies on the surface of the cockpit region."""
    half, profile = spec["half"], spec["profile"]
    for side in (-half, half):
        if abs(normal.x) > 0.99 and all(abs(p.x - side) < 2e-3 for p in points):
            return True
    for (z0, y0), (z1, y1) in zip(profile, profile[1:] + profile[:1]):
        dz, dy = z1 - z0, y1 - y0
        length = (dz * dz + dy * dy) ** 0.5
        if abs(normal.y * dz - normal.z * dy) / length < 0.99:
            continue
        if all(abs((p.y - y0) * dz - (p.z - z0) * dy) / length < 2e-3
               and -1e-2 <= ((p.z - z0) * dz + (p.y - y0) * dy) / length <= length + 1e-2 for p in points):
            return True
    return False


def split(s, spec, keep):
    """Cut the cockpit out of the current LOD (``keep="hull"``) or keep nothing
    else (``keep="cockpit"``).  The cut faces get a dark bulkhead skin, which
    lies inside the other part while both are docked."""
    import bpy
    from mathutils import Vector

    bpy.context.view_layer.update()
    half, profile = spec["half"], spec["profile"]
    cockpit = keep == "cockpit"
    low = (-half, min(y for _, y in profile), min(z for z, _ in profile))
    high = (half, max(y for _, y in profile), max(z for z, _ in profile))
    collection = s.collections[s.lod]
    objects = list(collection.objects)
    cutter = prism_object(s, [(-half, y, z) for z, y in profile], (2 * half, 0.0, 0.0))
    skin_vertices, skin_faces = [], []
    for obj in objects:
        if len(obj.data.polygons) == 1:  # windows and glows: all or nothing
            centre = sum((v.co for v in obj.data.vertices), Vector()) / len(obj.data.vertices)
            inside = abs(centre.x) < half and _in_profile(centre.z, centre.y, profile)
            if inside != cockpit:
                bpy.data.objects.remove(obj)
            continue
        if not _touches(obj, low, high, Vector):
            if cockpit:
                bpy.data.objects.remove(obj)
            continue
        boolean(obj, cutter, "INTERSECT" if cockpit else "DIFFERENCE")
        if not obj.data.polygons:
            bpy.data.objects.remove(obj)
            continue
        matrix = obj.matrix_world
        for polygon in obj.data.polygons:
            points = [matrix @ obj.data.vertices[i].co for i in polygon.vertices]
            normal = (matrix.to_3x3() @ polygon.normal).normalized()
            if polygon.area < 0.05 or not _on_cut(points, normal, spec):
                continue
            centre = sum(points, Vector()) / len(points)
            start = len(skin_vertices)
            skin_vertices += [tuple(centre + (p - centre) * 0.99 + normal * 0.03) for p in points]
            skin_faces.append(tuple(range(start, len(skin_vertices))))
    bpy.data.objects.remove(cutter)
    if skin_faces and s.lod != "LOD2":  # too far to tell the faces apart
        s.mesh("Bulkhead", skin_vertices, skin_faces, "dark")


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
    depth = SHAFT_TOP if out[1] else SHAFT_SIDE
    size = tuple(v if v else 1.0 for v in hatch_size(out))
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
    size = hatch_size(out)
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
    pockets = []
    for spec in layout.get("containers", ()):
        pockets.append(("container", spec["centre"], spec["size"]))
    for spec in layout.get("capsules", ()):
        pockets.append(("capsule", spec["centre"], CAPSULE_SIZES[spec["size"]]))
    for spec in layout.get("drones", ()):
        depth = SHAFT_TOP if spec["out"][1] else SHAFT_SIDE
        centre = tuple(a - o * depth / 2 for a, o in zip(spec["at"], spec["out"]))
        extent = tuple(depth if o else (v or 1.0) for o, v in zip(spec["out"], hatch_size(spec["out"])))
        pockets.append(("drone shaft", centre, extent))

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
