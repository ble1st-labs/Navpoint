"""Elektronikwerk (electronics): a flat board of a hull that reads like a chip
with its cooler.  On top the raised die with a wafer sunk into its lid, contact
pins, conductor traces, white clean room plates and capacitor tanks; below a
comb of twelve cooling fins, stepped from the keel outwards.  The Schlund sits
in the bow, the two Fluegelkais leave the flanks and at the stern the
small fork ends in the Reinschleuse: the four armoured airlock cells under a
hood with a scan light, two comb cells on either side (docs/station-design.md
§11.3, §12.3)."""
import math

from stations import common

ACCENT = "#2FA9C4"

GATE_FACE = -72.0
STERN_Z = 40.0                        # the hull ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall
FLANK = 56.0
TOP = 15.0                            # half height of the flat hull
CHAMFER = 6.0

# (z, half width, half height, chamfer) of the hull, bow to stern.
HULL = (
    (GATE_FACE + 0.6, 55.6, 13.0, 4.0),
    (-60.0, FLANK, TOP, CHAMFER),
    (12.0, FLANK, TOP, CHAMFER),
    (26.0, 52.0, TOP, CHAMFER),
    (STERN_Z, 44.0, TOP, CHAMFER),
)

QUAYS = [
    {"x0": FLANK, "x1": FLANK + 200.0, "y": 0.0, "z": 10.0},
    {"x0": -FLANK, "x1": -FLANK - 200.0, "y": 0.0, "z": 10.0},
]

# The die in the middle of the deck and the wafer on its lid.
DIE_Z, DIE_TOP, WAFER_R = -16.0, 22.0, 15.0
# Raised clean room plates on the deck: (x0, x1, z0, z1).
PLATE_TOP = 16.2
PLATES = (
    [(-39.0, -22.0, -59.0, -47.0), (-18.0, 18.0, -59.0, -47.0), (22.0, 39.0, -59.0, -47.0),
     (-18.0, 18.0, 19.0, 33.0)]
    + [(min(sx * 38.5, sx * 48.5), max(sx * 38.5, sx * 48.5), z0, z1)
       for sx in (-1.0, 1.0) for z0, z1 in ((-41.0, -15.0), (-11.0, 9.0))]
)
# Capacitor tanks half sunk into the deck behind the die: (x, z).
CAPACITORS = [(sx * x, z) for sx in (-1.0, 1.0) for x, z in ((28.0, 30.0), (36.0, 24.0), (43.5, 17.0))]
# Cooling fins below: (|x|, lower edge, front z, back z).
FINS = (
    (8.0, -56.0, -60.0, 36.0),
    (15.2, -52.0, -60.0, 36.0),
    (22.4, -48.0, -59.0, 33.0),
    (29.6, -44.0, -58.0, 31.0),
    (36.8, -40.0, -55.0, 25.0),
    (44.0, -36.0, -51.0, 19.0),
)
# The fins are sawn into teeth at the same z, so the comb shows from the side
# as well: (z0, z1) of the teeth, and the depth of the continuous root.
TEETH = ((-60.0, -42.0), (-35.0, -19.0), (-12.0, 4.0), (11.0, 36.0))
ROOT_LOW = -21.0
# Test head under the keel: lower end of the drum below the spine.
HEAD_Z, HEAD_LOW = -16.0, -59.0
# Coolant headers across the fin roots: (z, half length).
HEADERS = ((-44.0, 49.5), (16.0, 48.0))
SPINE_LOW = -24.0
# Hood of the Reinschleuse over and under the four armoured cells.
HOOD_HALF, HOOD_IN, HOOD_OUT = 17.0, 14.6, 19.6


def section(z):
    """(half width, half height, chamfer) of the hull at `z`."""
    if z <= HULL[0][0]:
        return HULL[0][1:]
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3))
    return HULL[-1][1:]


def hull_slices():
    """Hit boxes following the octagonal plan; in the bow they leave the gate
    block free and only cover what lies above, below and beside it.  The extra
    cut at 22 keeps them tight where the body narrows towards the stern."""
    cuts = (GATE_FACE + 0.6, -60.0, -46.0, GATE_FACE + common.DESIGN_DEPTH + common.GATE_BACK, 12.0, 22.0, 26.0,
            STERN_Z)
    boxes = []
    for z0, z1 in zip(cuts, cuts[1:]):
        hx, hy, chamfer = (round(value, 1) for value in section((z0 + z1) / 2.0))
        inner, low = round(hx - 0.7 * chamfer, 1), round(hy - 0.7 * chamfer, 1)
        if z1 <= GATE_FACE + common.DESIGN_DEPTH + common.GATE_BACK:
            rise, half = common.DESIGN_RISE, common.DESIGN_HALF
            boxes += [((-inner, rise, z0), (inner, hy, z1)), ((-inner, -hy, z0), (inner, -rise, z1)),
                      ((-hx, -low, z0), (-half, low, z1)), ((half, -low, z0), (hx, low, z1))]
        else:
            boxes += [((-hx, -low, z0), (hx, low, z1)), ((-inner, -hy, z0), (inner, hy, z1))]
    return boxes


HIT_BOXES = (
    hull_slices()
    # Fairings of the quay roots.
    + [((min(sx * (FLANK - 2.0), sx * (FLANK + 4.0)), -5.0, -38.0), (max(sx * (FLANK - 2.0), sx * (FLANK + 4.0)), 5.0, 9.6)) for sx in (-1.0, 1.0)]
    # Die and wafer.
    + [((-30.0, TOP, -40.0), (30.0, 18.5, 8.0)), ((-26.0, 18.5, -37.0), (26.0, DIE_TOP, 5.0)),
       ((-14.0, DIE_TOP, DIE_Z - 14.0), (14.0, DIE_TOP + 1.4, DIE_Z + 14.0)),
       # Scanner bridge over the wafer.
       ((-21.0, DIE_TOP, DIE_Z + 3.5), (21.0, DIE_TOP + 5.4, DIE_Z + 8.5))]
    # Capacitors.
    + [((x - 4.0, TOP, z - 4.0), (x + 4.0, 23.6, z + 4.0)) for x, z in CAPACITORS]
    # Cooling fins, coolant headers, the keel spine and its test head.
    + [((sx * x - 1.1, low, front + 5.0), (sx * x + 1.1, -TOP, back - 3.0))
       for sx in (-1.0, 1.0) for x, low, front, back in FINS]
    + [((-5.0, HEAD_LOW, HEAD_Z - 5.0), (5.0, SPINE_LOW, HEAD_Z + 5.0))]
    + [((-half, -19.4, z - 2.8), (half, -TOP, z + 2.8)) for z, half in HEADERS]
    + [((-5.0, SPINE_LOW, -50.0), (5.0, -TOP, 26.0))]
    # Hood and sill of the Reinschleuse.
    + [((-HOOD_HALF, HOOD_IN, STERN_Z), (HOOD_HALF, HOOD_OUT, FACE_Z)),
       ((-HOOD_HALF, -HOOD_OUT, STERN_Z), (HOOD_HALF, -HOOD_IN, FACE_Z))]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {
        "at": (0.0, 0.0, FACE_Z), "field": "small", "emitters": 2,
        # The airlock in the middle, the combs outside.
        "cells": common.cell_grid(0.0, 0.0, 2, 2, "armored")
                 + [(sx * 22.5, sy * 7.5, "comb") for sx in (-1.0, 1.0) for sy in (-1.0, 1.0)],
    },
    "turrets": [("S", sx * 45.0, TOP + 0.3, -52.0) for sx in (1.0, -1.0)]
               + [common.quay_turret(quay, below=True) for quay in QUAYS],
    "projectors": (
        # Bow, beside the gate.
        [(sx * 53.2, 0.0, GATE_FACE + 0.4, (0, 0, -1)) for sx in (1.0, -1.0)]
        # Flanks in front of the quay roots, above the swept wings, and the quay tips.
        + [(sx * (FLANK + 0.2), 3.0, -45.0, (int(sx), 0, 0)) for sx in (1.0, -1.0)]
        + [(q["x1"] + common.quay_sign(q) * 0.2, 0.0, q["z"] - 7.0, (int(common.quay_sign(q)), 0, 0))
           for q in QUAYS]
        # On the clean room plates and on the keel spine.
        + [(sx * 43.5, PLATE_TOP + 0.2, -28.0, (0, 1, 0)) for sx in (1.0, -1.0)]
        + [(0.0, PLATE_TOP + 0.2, 26.0, (0, 1, 0))]
        # Under the board beside the fins and on the test head between them.
        + [(sx * 48.5, -TOP - 0.2, -20.0, (0, -1, 0)) for sx in (1.0, -1.0)]
        + [(0.0, HEAD_LOW - 0.2, HEAD_Z, (0, -1, 0))]
        # Stern, beside the fork, above the boom roots.
        + [(sx * 40.0, 4.0, STERN_Z + 0.2, (0, 0, 1)) for sx in (1.0, -1.0)]
    ),
    "hull": HIT_BOXES,
}


def build(s):
    s.paint["hull"] = "#858F97"
    s.paint["second"] = "#47515C"
    s.paint["clean"] = "#D4DCDF"
    s.paint["wafer"] = "#9AA7C4"
    s.paint["alu"] = "#AAB3BA"
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def face(s, name, corners, out, paint):
    """A quad that is visible from the side the vector `out` points to."""
    a, b, c = corners[0], corners[1], corners[2]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def prism(s, name, near, far, paint):
    """A closed solid between two rings of equally many points, wound outwards."""
    count = len(near)
    vertices = list(near) + list(far)
    faces = [tuple(range(count))[::-1], tuple(range(count, 2 * count))]
    faces += [(i, (i + 1) % count, (i + 1) % count + count, i + count) for i in range(count)]
    volume = 0.0
    for indices in faces:
        a = vertices[indices[0]]
        for i, j in zip(indices[1:], indices[2:]):
            b, c = vertices[i], vertices[j]
            volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                       + a[2] * (b[0] * c[1] - b[1] * c[0]))
    if volume < 0.0:
        faces = [indices[::-1] for indices in faces]
    s.mesh(name, vertices, faces, paint)


def slab(s, name, points, y0, y1, paint, top=None):
    """A prism standing on the (x, z) polygon `points`; `top` narrows it."""
    prism(s, name, [(x, y0, z) for x, z in points], [(x, y1, z) for x, z in (top or points)], paint)


def clipped(x0, x1, z0, z1, cut):
    """A rectangle in (x, z) with its corners cut."""
    return [(x0 + cut, z0), (x1 - cut, z0), (x1, z0 + cut), (x1, z1 - cut), (x1 - cut, z1), (x0 + cut, z1),
            (x0, z1 - cut), (x0, z0 + cut)]


def flat(s, name, x, y, z, width, length, paint, up=1):
    """A decal on a level surface."""
    common.decal(s, name, (x, y, z), (width, 0.0, length), (0, up, 0), paint)


# The sides of the hull: a point at z and the share t across the side, and the
# outward direction.
def flank(sx):
    def at(z, t, lift):
        hx, hy, c = section(z)
        return (sx * (hx + lift), (hy - c) * (2.0 * t - 1.0), z)
    return at, (sx, 0.0, 0.0)


def chamfer_side(sx, sy):
    """A sloping side; t runs from the flank to the top or keel."""
    def at(z, t, lift):
        hx, hy, c = section(z)
        return (sx * (hx - c * t + lift * 0.7071), sy * (hy - c + c * t + lift * 0.7071), z)
    return at, (sx, sy, 0.0)


def deck(sy):
    """Top (sy=1) or keel (sy=-1); t runs from -X to +X."""
    def at(z, t, lift):
        hx, hy, c = section(z)
        return ((hx - c) * (2.0 * t - 1.0), sy * (hy + lift), z)
    return at, (0.0, sy, 0.0)


def patch(s, name, side, z0, z1, t0, t1, lift, paint):
    """A strip lying on a side; split where the hull bends, else it sinks in."""
    at, out = side
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        face(s, name, [at(a, t0, lift), at(b, t0, lift), at(b, t1, lift), at(a, t1, lift)], out, paint)


# ----------------------------------------------------------------------- body
def board(s):
    """The flat hull and the bands on its sides."""
    hull = s.loft("Board", [(z, hx, -hy, hy, c) for z, hx, hy, c in HULL], "hull")
    common.carve_gate(s, LAYOUT, hull)
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            slope = chamfer_side(sx, sy)
            patch(s, "EdgeBand", slope, GATE_FACE + 0.6, STERN_Z, 0.3, 0.72, 0.05, "accent")
            if s.lod == "LOD0":
                patch(s, "EdgeSeam", slope, -60.0, 36.0, 0.06, 0.16, 0.05, "dark")
        side = flank(sx)
        # Bow flank: one broken band of warm light.
        patch(s, "BowBand", side, -68.0, -49.0, 0.3, 0.7, 0.04, "dark")
        # Stern flank: the card edge with its contact fingers.
        patch(s, "CardEdge", side, 13.0, 38.0, 0.14, 0.86, 0.04, "dark")
        if s.lod == "LOD2":
            patch(s, "BowLight", side, -66.0, -51.0, 0.47, 0.53, 0.09, "window")
            patch(s, "Fingers", side, 15.0, 36.0, 0.24, 0.5, 0.09, "clean")
            continue
        for z in (-66.0, -59.0, -55.0):
            patch(s, "BowSlit", side, z, z + 3.0 if z == -66.0 else z + 2.6, 0.47, 0.54, 0.09, "window")
        count = 9 if s.lod == "LOD0" else 4
        pitch = 22.0 / count
        for k in range(count):
            z = 14.6 + k * pitch
            patch(s, "Finger", side, z, z + pitch * 0.5, 0.2, 0.5, 0.09, "clean")
        for z in (15.0, 25.0):
            patch(s, "CardSlit", side, z, z + 8.0, 0.67, 0.73, 0.09, "window")


def bow(s):
    """Brow above and chin below the gate."""
    front = GATE_FACE + 0.58
    for sy in (-1.0, 1.0):
        # Above, the header of the gate block covers the face.
        if sy < 0 and s.lod != "LOD2":
            for x in (-31.0, -15.0, 15.0, 31.0):
                common.decal(s, "GateSlit", (x, sy * 11.5, front), (10.0, 0.7, 0.0), (0, 0, -1), "window")
        # Two chevrons on the sloping brow.
        side = deck(sy)
        for t0, t1 in ((0.04, 0.13), (0.87, 0.96)):
            patch(s, "Chevron", side, -71.0, -60.4, t0, t1, 0.07, "accent")
        if s.lod != "LOD2":
            patch(s, "BrowSeam", side, -64.0, -63.0, 0.18, 0.82, 0.07, "dark")


def quay_roots(s):
    """Fairings that carry the two wings out of the flanks."""
    for sx in (-1.0, 1.0):
        near = [(sx * (FLANK - 4.0), -9.0, -44.0), (sx * (FLANK - 4.0), 9.0, -44.0), (sx * (FLANK - 4.0), 9.0, 9.6), (sx * (FLANK - 4.0), -9.0, 9.6)]
        far = [(sx * (FLANK + 4.0), -4.6, -37.0), (sx * (FLANK + 4.0), 4.6, -37.0), (sx * (FLANK + 4.0), 4.6, 9.6), (sx * (FLANK + 4.0), -4.6, 9.6)]
        prism(s, "QuayRoot", near, far, "second")
        if s.lod == "LOD2":
            continue
        x0, x1 = sorted((sx * (FLANK + 1.0), sx * (FLANK + 4.8)))
        s.box("RootCollar", ((x0 + x1) / 2.0, 0.0, -13.9), (x1 - x0, 10.0, 46.8), "accent")
        common.decal(s, "RootLamp", (sx * (FLANK + 2.0), 0.0, 9.62), (3.0, 1.0, 0.0), (0, 0, 1), "engine")


def die(s):
    """The raised die in the middle of the deck with the wafer on its lid."""
    base = clipped(-31.0, 31.0, -43.0, 11.0, 10.0)
    shoulder = clipped(-30.0, 30.0, -42.0, 10.0, 10.0)
    lid = clipped(-25.0, 25.0, -37.0, 5.0, 8.0)
    slab(s, "DieSocket", base, TOP - 0.4, TOP + 1.2, "dark")
    slab(s, "Die", shoulder, TOP, DIE_TOP, "second", top=lid)
    if s.lod != "LOD2":
        slab(s, "DieLid", clipped(-22.5, 22.5, -34.5, 2.5, 7.0), DIE_TOP - 0.3, DIE_TOP + 0.3, "dark")
        # Mark of the first pin.
        flat(s, "PinOne", -19.0, DIE_TOP + 0.34, -31.0, 3.0, 3.0, "accent")

    def disc(radius, sides):
        """A wafer outline with its flat towards the bow."""
        cut = -radius * 0.9
        return [(radius * math.cos(math.tau * (k + 0.5) / sides),
                 DIE_Z + max(cut, radius * math.sin(math.tau * (k + 0.5) / sides))) for k in range(sides)]

    sides = {"LOD0": 24, "LOD1": 14, "LOD2": 10}[s.lod]
    slab(s, "WaferRing", disc(WAFER_R + 2.0, sides), DIE_TOP, DIE_TOP + 0.8, "accent")
    slab(s, "Wafer", disc(WAFER_R, sides), DIE_TOP, DIE_TOP + 1.4, "wafer")
    top = DIE_TOP + 1.42
    if s.lod == "LOD2":
        flat(s, "LitDie", 0.0, top, DIE_Z, 8.0, 8.0, "engine")
        return
    for offset in (-8.0, -2.7, 2.7, 8.0):
        length = 2.0 * math.sqrt(WAFER_R ** 2 - offset ** 2) - 3.0
        flat(s, "DieCut", offset, top, DIE_Z, 0.35, length, "second")
        flat(s, "DieCut", 0.0, top + 0.01, DIE_Z + offset, length, 0.35, "second")
    for x, z in ((0.0, 0.0), (-5.35, 5.35), (5.35, -5.35)):
        flat(s, "LitDie", x, top + 0.02, DIE_Z + z, 4.2, 4.2, "engine")
    # Scanner bridge of the lithography head across the wafer.
    for sx in (-1.0, 1.0):
        s.box("LithoPost", (sx * 19.5, DIE_TOP + 2.2, DIE_Z + 6.0), (3.0, 4.4, 5.0), "clean")
    s.box("LithoBridge", (0.0, DIE_TOP + 4.6, DIE_Z + 6.0), (42.0, 1.6, 2.4), "clean")
    s.box("LithoHead", (6.0, DIE_TOP + 3.9, DIE_Z + 6.0), (7.0, 2.8, 4.6), "second")
    flat(s, "LithoBeam", 6.0, top + 0.03, DIE_Z + 6.0, 0.8, 9.0, "engine")


def pins(s):
    """Contact pins round the die."""
    if s.lod == "LOD2":
        return
    y, low = TOP + 0.45, 0.9
    for sx in (-1.0, 1.0):
        if s.lod == "LOD1":
            s.box("PinRow", (sx * 33.0, y, -16.0), (4.4, low, 34.0), "clean")
            continue
        for k in range(8):
            s.box("Pin", (sx * 33.0, y, -31.0 + k * 4.3), (4.4, low, 2.2), "clean")
    for z in (-44.6, 12.6):
        if s.lod == "LOD1":
            s.box("PinRow", (0.0, y, z), (38.0, low, 3.4), "clean")
            continue
        for k in range(9):
            s.box("Pin", (-17.2 + k * 4.3, y, z), (2.2, low, 3.4), "clean")


def trace(s, points, width=0.8):
    """A conductor on the deck through (x, z) points."""
    y = TOP + 0.04
    for number, ((x0, z0), (x1, z1)) in enumerate(zip(points, points[1:])):
        dx, dz = x1 - x0, z1 - z0
        length = math.hypot(dx, dz)
        ox, oz = -dz / length * width / 2.0, dx / length * width / 2.0
        face(s, "Trace", [(x0 + ox, y + number * 0.002, z0 + oz), (x1 + ox, y + number * 0.002, z1 + oz),
                          (x1 - ox, y + number * 0.002, z1 - oz), (x0 - ox, y + number * 0.002, z0 - oz)],
             (0.0, 1.0, 0.0), "accent")


def traces(s):
    if s.lod == "LOD2":
        for sx in (-1.0, 1.0):
            trace(s, [(sx * 37.0, -40.0), (sx * 37.0, 8.0)], 2.0)
        return
    via = s.lod == "LOD0"
    for sx in (-1.0, 1.0):
        for z, step in ((-31.0, -5.0), (-22.4, -4.0), (-13.8, 4.0), (-5.2, 5.0)):
            points = [(sx * 35.2, z), (sx * 36.0, z), (sx * (36.0 + abs(step)), z + step), (sx * 42.0, z + step)]
            trace(s, points)
            if via:
                flat(s, "Via", sx * 36.0, TOP + 0.06, z, 1.5, 1.5, "clean")
        # From the rear pins out to the capacitors.
        trace(s, [(sx * 17.2, 14.0), (sx * 17.2, 16.0), (sx * 25.2, 24.0), (sx * 28.0, 26.5)])
        trace(s, [(sx * 12.9, 14.0), (sx * 12.9, 17.2), (sx * 4.0, 17.2), (sx * 4.0, 19.0)])
        trace(s, [(sx * 28.0, 30.0), (sx * 36.0, 24.0), (sx * 43.5, 17.0), (sx * 48.5, 11.0)])
        # Along the front plates.
        trace(s, [(sx * 45.0, -52.0), (sx * 45.0, -46.0), (sx * 40.0, -43.5), (sx * 34.0, -43.5)])


def plates(s):
    """The white clean room plates."""
    for number, (x0, x1, z0, z1) in enumerate(PLATES):
        if s.lod == "LOD2":
            flat(s, "Plate", (x0 + x1) / 2.0, PLATE_TOP - 0.6, (z0 + z1) / 2.0, x1 - x0, z1 - z0, "clean")
            continue
        slab(s, "Plate", clipped(x0, x1, z0, z1, 2.6), TOP - 0.3, PLATE_TOP, "clean")
        if s.lod != "LOD0":
            continue
        y = PLATE_TOP + 0.02
        flat(s, "PlateSeam", (x0 + x1) / 2.0, y, z0 + (z1 - z0) * (0.34 if number % 2 else 0.66), x1 - x0 - 3.0,
             0.3, "second")
        flat(s, "PlateMark", x0 + 3.0 if number % 2 else x1 - 3.0, y, z1 - 2.6, 2.6, 1.0, "accent")


def capacitors(s):
    """Tanks of the cooling circuit, half sunk, built like capacitors."""
    for x, z in CAPACITORS:
        s.cyl("Capacitor", (x, 17.6, z), 4.4, 11.0, "second", axis="Y", segments=10)
        s.cyl("CapBand", (x, 20.6, z), 4.6, 1.2, "accent", axis="Y", segments=10)
        if s.lod == "LOD2":
            continue
        s.cyl("CapTop", (x, 23.3, z), 3.6, 0.6, "clean", axis="Y", segments=10)
        if s.lod == "LOD0":
            flat(s, "CapScore", x, 23.62, z, 4.6, 0.5, "dark")
            flat(s, "CapScore", x, 23.63, z, 0.5, 4.6, "dark")


def masts(s):
    """Two sensor masts of the test field at the stern."""
    for sx in (-1.0, 1.0):
        s.between("Mast", (sx * 22.0, TOP - 0.5, 36.0), (sx * 22.0, 37.0 + sx * 3.0, 36.0), 0.55, "clean")
        s.box("MastLamp", (sx * 22.0, 37.6 + sx * 3.0, 36.0), (1.4, 1.4, 1.4), "engine")
        if s.lod == "LOD2":
            continue
        s.box("MastFoot", (sx * 22.0, TOP + 1.0, 36.0), (4.0, 2.0, 4.0), "second")
        for y in (27.0, 32.0):
            s.box("MastYard", (sx * 22.0, y, 36.0), (7.0, 0.5, 0.5), "clean")


def fin(s, sx, x, low, front, back):
    """One blade of the heat sink: a continuous root and the teeth below it."""
    x0, x1 = sorted((sx * (x - 0.9), sx * (x + 0.9)))

    def depth(z):
        share = min((z - front) / 9.0, (back - z) / 6.0, 1.0)
        return -TOP + (low + TOP) * max(share, 0.0)

    def blade(name, outline, paint):
        prism(s, name, [(x0, y, z) for y, z in outline], [(x1, y, z) for y, z in outline], paint)

    if s.lod == "LOD2":
        blade("Fin", [(-TOP + 0.6, front), (low, front + 9.0), (low, back - 6.0), (-TOP + 0.6, back)], "alu")
        return
    blade("FinRoot", [(-TOP + 0.6, front), (ROOT_LOW, front + 4.0), (ROOT_LOW, back - 2.5), (-TOP + 0.6, back)],
          "second")
    for z0, z1 in TEETH:
        a, b = max(z0, front + 4.0), min(z1, back - 2.5)
        inner = [z for z in (front + 9.0, back - 6.0) if a < z < b]
        outline = [(ROOT_LOW, a)]
        outline += [(min(depth(z), ROOT_LOW - 1.0), z) for z in [a, *inner, b]]
        blade("FinTooth", outline + [(ROOT_LOW, b)], "alu")
        a, b = max(a, front + 9.0), min(b, back - 6.0)
        if b - a > 2.0:
            # A little proud of the tooth on every side, else the faces flicker.
            s.box("FinEdge", (sx * x, low + 0.6, (a + b) / 2.0), (2.2, 1.4, b - a + 0.2), "accent")
            if s.lod == "LOD0":
                # A heat pipe pressed into both faces of a tooth.
                for side in (-1.0, 1.0):
                    common.decal(s, "HeatPipe", (sx * x + side * 0.92, (ROOT_LOW + low) / 2.0, (a + b) / 2.0),
                                 (0.0, 1.0, b - a - 2.0), (side, 0, 0), "dark")


def test_head(s):
    """The probe that hangs between the two deepest fins."""
    middle = (HEAD_LOW + SPINE_LOW) / 2.0
    s.cyl("HeadDrum", (0.0, middle + 1.0, HEAD_Z), 4.2, SPINE_LOW - HEAD_LOW - 2.0, "second", axis="Y",
          segments=8)
    s.cyl("HeadFoot", (0.0, HEAD_LOW + 1.5, HEAD_Z), 5.0, 3.0, "clean", axis="Y", segments=8)
    if s.lod != "LOD2":
        for y in (-34.0, -44.0):
            s.cyl("HeadBand", (0.0, y, HEAD_Z), 4.6, 1.4, "engine", axis="Y", segments=8)


def cooler(s):
    """The comb of fins, the coolant headers and the keel spine below."""
    for sx in (-1.0, 1.0):
        for row in FINS:
            fin(s, sx, *row)
    test_head(s)
    for z, half in HEADERS:
        s.cyl("Header", (0.0, -16.4, z), 2.9, 2.0 * half, "dark", axis="X", segments=10)
        if s.lod == "LOD2":
            continue
        for x in (-half + 1.2, -26.0, 26.0, half - 1.2):
            s.cyl("Coupling", (x, -16.4, z), 3.4, 2.0, "accent", axis="X", segments=10)
    s.loft("Spine", [(-56.0, 2.5, -19.0, -TOP + 0.5, 1.0), (-49.0, 5.0, SPINE_LOW, -TOP + 0.5, 2.2),
                     (25.0, 5.0, SPINE_LOW, -TOP + 0.5, 2.2), (32.0, 2.5, -19.0, -TOP + 0.5, 1.0)], "hull")
    if s.lod == "LOD2":
        return
    for sx in (-1.0, 1.0):
        for z0 in (-40.0, -18.0, 16.0):
            common.decal(s, "PumpGlow", (sx * 5.02, -19.4, z0), (0.0, 1.2, 8.0), (sx, 0, 0), "engine")
        # Accent lines on the keel outside the fins.
        patch(s, "KeelLine", deck(-1.0), -46.0, 12.0, 0.5 + sx * 0.475, 0.5 + sx * 0.485, 0.05, "accent")


def airlock(s):
    """The Reinschleuse: hood, sill and posts around the armoured cells."""
    for sy in (-1.0, 1.0):
        near, far = sy * HOOD_IN, sy * HOOD_OUT

        def ring(z, half, outer):
            return [(-half, near, z), (half, near, z), (half - 3.0, outer, z), (-half + 3.0, outer, z)]

        prism(s, "Hood", ring(STERN_Z - 6.0, HOOD_HALF + 3.0, far), ring(FACE_Z - 9.0, HOOD_HALF, far), "second")
        prism(s, "HoodLip", ring(FACE_Z - 9.0, HOOD_HALF, far), ring(FACE_Z, HOOD_HALF, far), "accent")
        common.decal(s, "ScanLight", (0.0, sy * 16.9, FACE_Z + 0.02), (24.0, 1.2, 0.0), (0, 0, 1), "engine")
        if s.lod == "LOD2":
            continue
        for k in range(8):
            common.decal(s, "LockStripe", (-10.5 + k * 3.0, sy * 15.3, FACE_Z + 0.02), (3.0, 0.9, 0.0), (0, 0, 1),
                         "warn" if k % 2 == 0 else "dark")
        if sy > 0:
            for k in range(-2, 3):
                flat(s, "HoodSlit", k * 5.0, HOOD_OUT + 0.02, STERN_Z + 6.0, 0.8, 8.0, "window")
    for sx in (-1.0, 1.0):
        s.box("LockPost", (sx * 15.25 / common.FAT_X, 0.0, FACE_Z - 4.0), (1.1, 2.0 * HOOD_IN, 8.0), "accent")
        if s.lod != "LOD2":
            common.decal(s, "PostLight", (sx * 15.25 / common.FAT_X, 0.0, FACE_Z + 0.02), (0.5, 24.0, 0.0), (0, 0, 1), "engine")


def stern(s):
    """The face behind the fork, beside the cells."""
    if s.lod == "LOD2":
        return
    z = STERN_Z + 0.02
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            common.decal(s, "SternSlit", (sx * 37.0, sy * 9.0, z), (9.0, 0.8, 0.0), (0, 0, 1), "window")
        common.decal(s, "SternPanel", (sx * 36.0, 0.0, z), (3.4, 9.0, 0.0), (0, 0, 1), "dark")


def body(s):
    board(s)
    bow(s)
    quay_roots(s)
    die(s)
    pins(s)
    traces(s)
    plates(s)
    capacitors(s)
    masts(s)
    cooler(s)
    airlock(s)
    stern(s)
