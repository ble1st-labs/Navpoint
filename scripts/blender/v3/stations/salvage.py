"""Bergungsstation (station A, design.md §4.15, docs/station-design.md §11,
§12): the catching jaw.  A wedge head with two stacked Schlunde (four bays)
above the pod bay, two hinged jaws reaching forward with a large tractor emitter at each tip,
salvage cranes on the brow, the control tower on the neck, one Fluegelkai to +X,
the radiator wing to -X and at the stern the finds yard: a freight fork of eight
cells under a hood, with the scrap press between them.

The pod bay is built to its mirror image in crates/simulation/src/pod_beam.rs
(used by crates/game/src/docks.rs): final 20.8 x 16 at 0/-8/-106 with four slots;
it and the lane to it are in `reserve`.

The gates sit high enough that the block of gates ends above the pod bay.
Between design y 12 and 32 the body is stretched 2.5-fold in height (2.0 by the
second row of gates, 1.25 by common.FAT_Y), elsewhere 1.25-fold."""
import math

from stations import common

ACCENT = "#3F9E6B"

GATE = (0.0, 22.0, -70.0)
FRONT_Z = GATE[2] + 0.5               # own front faces stay behind the gate face
# The bow plate around the pod bay lies in the plane of the gate face, which
# common.streamline leaves alone: the pod doors of the game stay flush.
BOW_Z = GATE[2]
# Design size of the pod bay; fattened it is exactly pod_beam.rs's mouth.
POD_HALF, POD_LOW, POD_HIGH, POD_BACK = 10.4, -2.8, 10.0, -45.0
STRETCH = 2.5                         # height factor inside the band of the gates
ROOF = 36.0                           # top of the head, above the block of gates
QUAY = {"x0": 44.0, "x1": 264.0, "y": 22.0, "z": 6.0}
STERN_Z = 19.8                        # the hull ends here, the cells begin
FACE_Z = 20.0 + common.CELL_DEPTH     # open face of the cell wall
YARD_Y = -24.0                        # middle of the finds yard
FIELD_HALF = common.FIELDS["large"][0] / 2.0

# Lofted hulls: (z, half width, y bottom, y top, chamfer, centre x), bow first.
HEAD = ((FRONT_Z, 51.5, -14.0, ROOF, 5.0, 0.0),
        (-54.0, 53.0, -21.0, ROOF, 9.0, 0.0),
        (-42.0, 52.0, -23.0, ROOF, 11.0, 0.0),
        (-36.0, 50.5, -24.0, ROOF, 12.0, 0.0),
        (-22.0, 40.0, -26.0, 31.0, 12.0, 0.0))
# The neck starts inside the back wall of the gates, not flush with its face.
NECK = ((-29.0, 40.0, -26.0, 29.0, 12.0, 0.0),
        (-6.0, 36.0, -30.0, 27.0, 12.0, 0.0),
        (8.0, 36.0, -33.0, 22.0, 12.0, 0.0),
        (STERN_Z, 39.0, -41.0, 18.0, 9.0, 0.0))
HOOD = ((STERN_Z - 0.4, 38.0, -7.5, 18.5, 8.0, 0.0),
        (32.0, 36.0, -7.5, 15.0, 7.0, 0.0),
        (44.0, 32.0, -7.5, 9.0, 5.0, 0.0))
# The jaw on the +X side, tip first; the other one is its mirror image.  It
# stays outside the block of gates (|x| <= 51) and ends at its hinge, clear of
# the quay wing.
JAW = ((-106.0, 5.0, 17.0, 27.0, 1.5, 57.2),
       (-86.0, 5.5, 12.0, 29.0, 2.5, 60.5),
       (-60.0, 6.0, 4.0, 31.0, 4.0, 60.5),
       (-44.0, 6.0, 2.0, 31.0, 4.0, 57.5))
TIP = ((-118.0, 6.0, 17.0, 27.0, 1.5, 57.2),
       (-104.0, 6.0, 17.0, 27.0, 1.5, 57.2))
TIP_IN, TIP_X, TIP_Y, TIP_Z = 51.2, 57.2, 22.0, -111.0
HINGE = (56.0, -44.0)                 # x, z of the jaw hinges
RADIATORS = (-50.0, -61.0, -72.0)
BOOM_END = -79.0                      # tip of the radiator wing

# Sides of a lofted section, counter-clockwise seen from +Z.
BOTTOM, LOW_R, RIGHT, UP_R, TOP, UP_L, LEFT, LOW_L = range(8)


def mirrored(rows):
    return tuple(row[:5] + (-row[5],) for row in rows)


def span(a, b):
    return (min(a, b), max(a, b))


def both(low, high):
    """A hit box on the +X side and its mirror image."""
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


def octagon_boxes(rows, z0, z1):
    """Two hit boxes that follow the middle section of a lofted hull."""
    corners = ring_at(rows, (z0 + z1) / 2.0)
    low, high, left, right = corners[0][1], corners[4][1], corners[6][0], corners[2][0]
    cut_y, cut_x = corners[2][1] - low, corners[0][0] - left
    return [((round(left, 1), round(low + 0.75 * cut_y, 1), z0), (round(right, 1), round(high - 0.75 * cut_y, 1), z1)),
            ((round(left + 0.75 * cut_x, 1), round(low, 1), z0), (round(right - 0.75 * cut_x, 1), round(high, 1), z1))]


def section_corners(row):
    """The eight corners of a section, as components.loft_z builds them."""
    _, hx, low, high, chamfer, cx = row
    c = min(chamfer, hx * 0.45, (high - low) / 2.0 * 0.45)
    return [(cx - hx + c, low), (cx + hx - c, low), (cx + hx, low + c), (cx + hx, high - c),
            (cx + hx - c, high), (cx - hx + c, high), (cx - hx, high - c), (cx - hx, low + c)]


def ring_at(rows, z):
    index = next((i for i in range(len(rows) - 1) if z <= rows[i + 1][0]), len(rows) - 2)
    a, b = rows[index], rows[index + 1]
    t = min(max((z - a[0]) / (b[0] - a[0]), 0.0), 1.0)
    return [(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t)
            for p, q in zip(section_corners(a), section_corners(b))]


HIT_BOXES = (
    # Head: below, beside, above and behind the pod bay; the brow above the gates.
    [((-45.0, -14.0, BOW_Z), (45.0, POD_LOW - 0.2, POD_BACK)),
     ((-42.0, -21.0, -56.0), (42.0, -14.0, POD_BACK)),
     ((-40.0, -23.3, -45.0), (40.0, -21.0, -22.0))]
    + both((44.8, -12.0, BOW_Z), (51.5, POD_LOW - 0.2, POD_BACK))
    + both((POD_HALF + 0.2, POD_LOW - 0.2, BOW_Z), (51.5, 12.0, POD_BACK))
    # Behind the bay the middle starts later: its back wall leans.
    + both((POD_HALF + 0.2, -21.0, POD_BACK), (52.5, 12.0, -36.0))
    + [((-POD_HALF - 0.2, POD_HIGH + 0.2, BOW_Z), (POD_HALF + 0.2, 12.0, POD_BACK)),
       ((-POD_HALF - 0.2, -21.0, POD_BACK + 1.2), (POD_HALF + 0.2, 12.0, -36.0)),
       ((-45.0, -21.0, -36.0), (45.0, 12.0, -22.0)),
       ((-44.0, 32.0, -68.0), (44.0, ROOF, -36.0)),
       ((-36.0, 29.0, -36.0), (36.0, 33.0, -24.0))]
    + both((51.0, -12.0, -62.0), (53.0, 30.0, -42.0))
    # Scrap on the brow.
    + [((-26.5, ROOF, -46.5), (-9.0, 42.0, -35.0)), ((16.0, ROOF, -42.5), (26.0, 39.0, -35.5)),
       ((-16.0, ROOF, -53.0), (-8.0, 38.0, -47.0)), ((9.5, ROOF, -53.0), (16.5, 38.5, -45.0))]
    # Neck, hood over the finds yard, yard floor, its posts and the press.
    + octagon_boxes(NECK, -29.0, -18.0) + octagon_boxes(NECK, -18.0, -6.0) + octagon_boxes(NECK, -6.0, 8.0)
    + octagon_boxes(NECK, 8.0, STERN_Z) + octagon_boxes(HOOD, STERN_Z, 32.0) + octagon_boxes(HOOD, 32.0, 44.0)
    + [((-39.0, -32.0, 14.0), (39.0, 9.0, STERN_Z))]
    + [((-47.0, -42.0, STERN_Z), (47.0, -39.6, 44.0)),
       ((-13.0, -39.6, STERN_Z), (13.0, -8.0, 44.0))]
    + both((45.0, -39.6, 40.0), (47.0, -7.0, 44.0))
    # Jaws: tip heads, three steps along each arm, the teeth and the hinge drums.
    + both((TIP_IN, 17.0, -118.0), (63.2, 27.0, -104.0))
    + both((52.2, 13.5, -104.0), (65.5, 28.5, -86.0))
    + both((54.6, 7.0, -86.0), (66.5, 30.5, -60.0))
    + both((52.0, 3.0, -60.0), (66.3, 31.0, -44.0))
    + both((51.0, 19.0, -98.0), (55.0, 26.0, -62.0))
    + both((49.0, -2.0, -51.0), (63.0, 33.0, -37.0))
    + both((51.0, 33.0, -49.0), (61.0, 34.6, -39.0))
    + both((51.0, -4.0, -49.0), (61.0, -2.0, -39.0))
    # The rams above the jaws and the crane jibs with the catch.
    + both((39.0, 33.5, -64.0), (53.0, 38.0, -50.0))
    + both((50.0, 29.0, -76.0), (62.0, 36.5, -64.0))
    + both((27.0, 48.0, -63.0), (34.0, 50.0, -40.0))
    + both((22.0, 48.0, -87.0), (29.0, 50.0, -63.0))
    + [((18.0, 36.5, -90.5), (29.0, 44.5, -79.5)), ((-24.0, 41.2, -87.0), (-22.0, 42.8, -85.0))]
    # Tower, dishes and mast, keel reactor.
    + [((-16.8, 27.0, -22.5), (16.8, 57.5, 10.5)),
       ((-12.5, 57.5, -11.5), (12.5, 63.5, -3.0)),
       ((-1.5, 63.5, -7.5), (1.5, 70.0, -4.5)),
       ((-11.5, -42.0, -17.5), (11.5, -28.0, 5.5)),
       ((-5.0, -46.0, -11.0), (5.0, -42.0, -1.0))]
    # Quay root fairing, crane posts, radiator wing.
    + [((37.2, 17.0, -34.0), (49.6, 27.0, 5.8))]
    + both((31.5, ROOF, -41.5), (34.5, 50.0, -38.5))
    + [((BOOM_END, 5.8, -8.2), (-36.0, 10.2, -3.8))]
    + [((x - 4.0, 7.5, -23.0), (x + 4.0, 9.0, 11.0)) for x in RADIATORS]
)

LAYOUT = {
    "gate": GATE,
    "bays": 4,
    "quays": [QUAY],
    "terminal": {
        "at": (0.0, YARD_Y, FACE_Z), "field": "large", "emitters": 3,
        "cells": common.cell_grid(-29.5, YARD_Y, 2, 2, "comb") + common.cell_grid(29.5, YARD_Y, 2, 2, "comb"),
    },
    "turrets": [
        ("S", 0.0, ROOF + 0.1, -56.0), common.quay_turret(QUAY),
        ("S", 0.0, -21.4, -52.0), ("S", 0.0, -42.3, 32.0),
    ],
    "projectors": (
        # The catching jaw: a pair facing each other, one looking ahead and one
        # outwards on each jaw.
        [(sx * (TIP_IN - 0.2), TIP_Y, TIP_Z, (-sx, 0, 0)) for sx in (1, -1)]
        + [(sx * TIP_X, TIP_Y, -118.2, (0, 0, -1)) for sx in (1, -1)]
        # On the quay side above the swept wing, which would hide the loose pods from it.
        + [(sx * 66.7, 27.0 if sx > 0 else TIP_Y, -60.0, (sx, 0, 0)) for sx in (1, -1)]
        # Pod bay: below the mouth and at the back wall.
        + [(0.0, -6.2, BOW_Z - 0.2, (0, 0, -1)), (0.0, 6.6, POD_BACK, (0, 0, -1))]
        # Brow, mast, chin and keel.
        + [(sx * 25.0, ROOF + 0.2, -55.0, (0, 1, 0)) for sx in (1, -1)]
        + [(0.0, 70.2, -6.0, (0, 1, 0)), (0.0, -46.2, -6.0, (0, -1, 0))]
        + [(sx * 20.0, -23.6, -40.0, (0, -1, 0)) for sx in (1, -1)]
        # Stern: hood and boom ends.  Sides: quay tip and radiator wing.
        + [(0.0, 3.0, 44.2, (0, 0, 1))]
        + [(sx * (FIELD_HALF + 3.75), YARD_Y, FACE_Z + 100.2, (0, 0, 1)) for sx in (1, -1)]
        + [(QUAY["x1"] + 0.2, QUAY["y"], -2.0, (1, 0, 0)), (BOOM_END - 0.2, 8.0, -6.0, (-1, 0, 0))]
    ),
    "hull": HIT_BOXES,
    # The pods' volume in the bay and the lane towards it.
    "reserve": [((-10.1, -0.8, -100.0), (10.1, 9.8, POD_BACK - 2.2))],     # before the leaning back wall
}


def build(s):
    s.paint["hull"] = "#8F958F"
    s.paint["second"] = "#525B61"
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def face(s, name, corners, out, paint):
    """A polygon that is visible from the side the vector `out` points to."""
    a, b, c = corners[0], corners[1], corners[2]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def loft(s, name, rows, paint="hull"):
    return s.loft(name, list(rows), paint)


def patch(s, name, rows, side, z0, z1, t0, t1, paint, lift=0.12):
    """A strip lying on one side of a lofted hull; t runs across that side."""
    cuts = [z0] + [row[0] for row in rows if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        corners, outs = [], []
        for z, t in ((a, t0), (b, t0), (b, t1), (a, t1)):
            ring = ring_at(rows, z)
            p, q = ring[side], ring[(side + 1) % 8]
            dx, dy = q[0] - p[0], q[1] - p[1]
            length = math.hypot(dx, dy)
            out = (dy / length, -dx / length, 0.0)
            corners.append((p[0] + dx * t + out[0] * lift, p[1] + dy * t + out[1] * lift, z))
            outs.append(out)
        face(s, name, corners, outs[0], paint)


def slits(s, rows, side, z0, z1, t0, t1, length=4.0, gap=3.0, paint="window", lift=0.16):
    """A broken band of light along a side."""
    z = z0
    while z + length <= z1 + 0.01:
        patch(s, "Slit", rows, side, z, z + length, t0, t1, paint, lift)
        z += length + gap


def solid(s, name, near, far, paint):
    """A closed wedge between two quadrilaterals given in the same order."""
    middle = [sum(p[i] for p in near + far) / 8.0 for i in range(3)]
    sides = [near, far] + [[near[i], near[(i + 1) % 4], far[(i + 1) % 4], far[i]] for i in range(4)]
    for corners in sides:
        away = [sum(p[i] for p in corners) / 4.0 - middle[i] for i in range(3)]
        face(s, name, corners, away, paint)


def box(s, name, low, high, paint):
    return s.box(name, tuple((a + b) / 2 for a, b in zip(low, high)), tuple(b - a for a, b in zip(low, high)), paint)


def front(s, name, x, y, width, height, paint, z=BOW_Z - 0.03):
    common.decal(s, name, (x, y, z), (width, height, 0.0), (0, 0, -1), paint)


def stripes(s, x0, x1, y, height, z, facing, count):
    """Warning stripes on a face with normal -Z or +Z."""
    if s.lod == "LOD2":
        common.decal(s, "Stripe", ((x0 + x1) / 2, y, z), (x1 - x0, height, 0.0), (0, 0, facing), "warn")
        return
    step = (x1 - x0) / count
    for i in range(count):
        common.decal(s, "Stripe", (x0 + (i + 0.5) * step, y, z), (step, height, 0.0), (0, 0, facing),
                     "warn" if i % 2 == 0 else "dark")


# ------------------------------------------------------------------------- bow
def head(s):
    hull = loft(s, "Head", HEAD)
    common.carve_gate(s, LAYOUT, hull)
    plate = bow_plate(s)
    cutter = box(s, "Cutter", (-POD_HALF, POD_LOW, GATE[2] - 2.0), (POD_HALF, POD_HIGH, POD_BACK), "dark")
    common.carve(s, [hull, plate], cutter)

    # Brow: accent chevrons, the bridge slit and the roof plates.
    for t0, t1 in ((0.04, 0.13), (0.87, 0.96)):
        patch(s, "BrowStripe", HEAD, TOP, FRONT_Z + 1.0, -24.0, t0, t1, "accent")
    patch(s, "BridgeFrame", HEAD, TOP, -66.0, -61.0, 0.24, 0.76, "dark")
    for k in range(1 if s.lod == "LOD2" else 5):
        t = 0.26 + k * 0.1
        patch(s, "BridgeSlit", HEAD, TOP, -64.6, -62.6, t, t + (0.48 if s.lod == "LOD2" else 0.08), "window", 0.18)
    for side in (UP_L, UP_R):
        patch(s, "ShoulderBand", HEAD, side, FRONT_Z + 0.6, -24.0, 0.42, 0.6, "accent")
        patch(s, "ShoulderPlate", HEAD, side, -64.0, -48.0, 0.1, 0.34, "second")
        if s.lod != "LOD2":
            slits(s, HEAD, side, -66.0, -28.0, 0.76, 0.81)
    for side in (LOW_L, LOW_R):
        patch(s, "ChinPlate", HEAD, side, -66.0, -38.0, 0.18, 0.82, "second")
        if s.lod != "LOD2":
            slits(s, HEAD, side, -62.0, -30.0, 0.88, 0.93, paint="engine")
    # Belly: the intake hatch for small wreckage.
    patch(s, "IntakeFrame", HEAD, BOTTOM, -46.0, -26.0, 0.34, 0.66, "accent")
    patch(s, "Intake", HEAD, BOTTOM, -44.0, -28.0, 0.36, 0.64, "dark", 0.18)
    if s.lod != "LOD2":
        for z in (-40.0, -36.0, -32.0):
            patch(s, "IntakeSlat", HEAD, BOTTOM, z - 0.4, z + 0.4, 0.37, 0.63, "second", 0.24)
    # Patched plating: a salvage yard repairs with what it finds.
    if s.lod != "LOD2":
        for side, z0, z1, t0, t1, paint in ((TOP, -52.0, -44.0, 0.16, 0.27, "ore"), (TOP, -36.0, -27.0, 0.72, 0.85, "second"),
                                            (UP_R, -44.0, -36.0, 0.08, 0.36, "ore"), (UP_L, -36.0, -28.0, 0.64, 0.94, "second"),
                                            (LOW_R, -60.0, -52.0, 0.3, 0.6, "ore"), (BOTTOM, -64.0, -54.0, 0.1, 0.28, "second")):
            patch(s, "Patch", HEAD, side, z0, z1, t0, t1, paint, 0.2)


def bow_plate(s):
    """The upright bow below the block of gates, from the gate face back into
    the leaning head; its outline is that of the head's first section."""
    low, top = HEAD[0][2], 12.0
    half, chamfer = HEAD[0][1], HEAD[0][4]
    outline = ((-half + chamfer, low), (half - chamfer, low), (half, low + chamfer), (half, top),
               (-half, top), (-half, low + chamfer))
    near = [(x, y, BOW_Z) for x, y in outline]
    far = [(x, y, BOW_Z + 6.0) for x, y in outline]   # reaches into the leaning head
    count = len(outline)
    faces = [tuple(range(count))[::-1], tuple(range(count, 2 * count))]
    faces += [(i, (i + 1) % count, (i + 1) % count + count, i + count) for i in range(count)]
    return s.mesh("BowPlate", near + far, faces, "hull")


def mouth(s):
    """The pod bay's frame, its lining and the front face around it."""
    half, low, high = POD_HALF, POD_LOW, POD_HIGH
    stripes(s, -half - 0.6, half + 0.6, high + 0.45, 0.8, BOW_Z - 0.03, -1, 12)
    stripes(s, -half - 0.6, half + 0.6, low - 0.6, 1.0, BOW_Z - 0.03, -1, 12)
    # Recessed plate on each cheek with the salvage emblem: a gear and a cross.
    for sx in (-1.0, 1.0):
        front(s, "CheekPlate", sx * 31.0, -1.0, 26.0, 18.0, "dark")
        x = sx * 31.0
        for i in range(8):
            angle = i * math.pi / 4.0
            front(s, "Gear", x + math.cos(angle) * 5.6, -1.0 + math.sin(angle) * 5.6, 2.6, 2.6, "accent",
                  BOW_Z - 0.06)
        front(s, "Cross", x, -1.0, 6.6, 1.6, "accent", BOW_Z - 0.07)
        front(s, "Cross", x, -1.0, 1.6, 6.6, "accent", BOW_Z - 0.08)
        front(s, "CheekSlit", sx * 31.0, -11.6, 20.0, 0.7, "window", BOW_Z - 0.06)
        if s.lod != "LOD2":
            front(s, "CheekSlit", sx * 47.5, 4.0, 6.0, 0.7, "window")
            front(s, "CheekSlit", sx * 47.5, 1.0, 6.0, 0.7, "window")
    # Guide lamps beside the mouth, clear of the open leaves (|x| <= 12).
    for sx in (-1.0, 1.0):
        for y in ((3.6,) if s.lod == "LOD2" else (0.1, 3.6, 7.1)):
            front(s, "MouthLamp", sx * 14.2, y, 0.9, 0.9, "engine")

    depth = POD_BACK - BOW_Z
    middle = (POD_BACK + BOW_Z) / 2.0
    common.decal(s, "BayFloor", (0.0, low + 0.02, middle), (2 * half, 0.0, depth), (0, 1, 0), "dark")
    common.decal(s, "BayRoof", (0.0, high - 0.02, middle), (2 * half, 0.0, depth), (0, -1, 0), "dark")
    common.decal(s, "BayBack", (0.0, (low + high) / 2, POD_BACK - 0.02), (2 * half, high - low, 0.0), (0, 0, -1), "second")
    for sx in (-1.0, 1.0):
        common.decal(s, "BayWall", (sx * (half - 0.02), (low + high) / 2, middle), (0.0, high - low, depth), (-sx, 0, 0),
                     "dark")
    if s.lod == "LOD2":
        return
    for sx in (-1.0, 1.0):
        common.decal(s, "BayGuide", (sx * 1.0, low + 0.05, middle), (0.35, 0.0, depth - 2.0), (0, 1, 0), "accent")
        for z in (-64.0, -54.0):
            common.decal(s, "PodLamp", (sx * (half - 0.05), 5.0, z), (0.0, 0.6, 3.0), (-sx, 0, 0), "window")
        for z in (-52.9, -64.6):
            box(s, "Cradle", (sx * 5.2 - 3.5, low, z - 3.5), (sx * 5.2 + 3.5, low + 1.0, z + 3.5), "second")
            common.decal(s, "CradleLamp", (sx * 5.2, low + 1.02, z), (1.0, 0.0, 1.0), (0, 1, 0), "engine")
    # A crew door at the back as a scale reference.
    common.decal(s, "DoorFrame", (-6.5, low + 1.7, POD_BACK - 0.05), (2.4, 3.4, 0.0), (0, 0, -1), "accent")
    common.decal(s, "DoorLeaf", (-6.5, low + 1.55, POD_BACK - 0.08), (1.8, 3.0, 0.0), (0, 0, -1), "dark")
    common.decal(s, "DoorWindow", (-6.5, low + 2.4, POD_BACK - 0.11), (0.8, 0.6, 0.0), (0, 0, -1), "window")


def disc(s, name, centre, radius, thickness, axis, paint):
    """A disc which is round in the final station although its height is
    stretched STRETCH-fold (axis "X" or "Z")."""
    cx, cy, cz = centre
    ring = [(math.cos(i * math.pi / 6.0) * radius, math.sin(i * math.pi / 6.0) * radius / STRETCH) for i in range(12)]
    for side in (-1.0, 1.0):
        d = side * thickness / 2.0
        if axis == "X":
            corners = [(cx + d, cy + v, cz + u) for u, v in ring]
            face(s, name, corners, (side, 0.0, 0.0), paint)
        else:
            corners = [(cx + u, cy + v, cz + d) for u, v in ring]
            face(s, name, corners, (0.0, 0.0, side), paint)
    for i in range(12):
        (u, v), (p, q) = ring[i], ring[(i + 1) % 12]
        h = thickness / 2.0
        if axis == "X":
            corners = [(cx - h, cy + v, cz + u), (cx + h, cy + v, cz + u), (cx + h, cy + q, cz + p),
                       (cx - h, cy + q, cz + p)]
            face(s, name, corners, (0.0, v + q, u + p), paint)
        else:
            corners = [(cx + u, cy + v, cz - h), (cx + u, cy + v, cz + h), (cx + p, cy + q, cz + h),
                       (cx + p, cy + q, cz - h)]
            face(s, name, corners, (u + p, v + q, 0.0), paint)


def jaws(s):
    for sx in (1.0, -1.0):
        arm = JAW if sx > 0 else mirrored(JAW)
        tip = TIP if sx > 0 else mirrored(TIP)
        outer, inner = (RIGHT, LEFT) if sx > 0 else (LEFT, RIGHT)
        upper = UP_R if sx > 0 else UP_L
        lower = LOW_R if sx > 0 else LOW_L
        loft(s, "Jaw", arm)
        loft(s, "JawHead", tip, "accent")
        # The large emitters: rings around the two lenses of the tip.
        disc(s, "TipRing", (sx * (TIP_IN - 0.05), TIP_Y, TIP_Z), 5.0, 0.3, "X", "dark")
        disc(s, "TipRing", (sx * TIP_X, TIP_Y, -118.05), 5.0, 0.3, "Z", "dark")
        if s.lod != "LOD2":
            disc(s, "TipGlow", (sx * (TIP_IN - 0.12), TIP_Y, TIP_Z), 3.6, 0.3, "X", "engine")
            disc(s, "TipCore", (sx * (TIP_IN - 0.2), TIP_Y, TIP_Z), 2.9, 0.3, "X", "dark")
            disc(s, "TipGlow", (sx * TIP_X, TIP_Y, -118.12), 3.6, 0.3, "Z", "engine")
            disc(s, "TipCore", (sx * TIP_X, TIP_Y, -118.2), 2.9, 0.3, "Z", "dark")
            patch(s, "TipBand", tip, TOP, -116.0, -106.0, 0.3, 0.7, "dark")
            patch(s, "TipSlit", tip, outer, -116.0, -106.0, 0.42, 0.58, "window")
        # Accent spine along the arm, dark grip face inside, light slits outside.
        patch(s, "JawStripe", arm, TOP, -102.0, -46.0, 0.28, 0.72, "accent")
        patch(s, "JawGrip", arm, inner, -102.0, -62.0, 0.08, 0.92, "dark")
        patch(s, "JawBelly", arm, BOTTOM, -100.0, -48.0, 0.2, 0.8, "second")
        patch(s, "JawFlank", arm, outer, -96.0, -68.0, 0.12, 0.88, "second")
        if s.lod != "LOD2":
            slits(s, arm, outer, -94.0, -68.0, 0.46, 0.54, lift=0.22)
            slits(s, arm, outer, -59.0, -48.0, 0.46, 0.54, lift=0.22)
            patch(s, "JawPatch", arm, upper, -82.0, -68.0, 0.2, 0.8, "ore", 0.18)
            patch(s, "JawPatch", arm, lower, -64.0, -52.0, 0.2, 0.8, "second", 0.18)
            for z in (-100.0, -96.0, -92.0):
                patch(s, "JawHazard", arm, upper, z, z + 2.0, 0.05, 0.95, "warn", 0.18)
        # Teeth on the grip face, pointing inwards and forwards.
        for z in (-94.0, -80.0, -66.0):
            x = ring_at(JAW, z)[6][0] + 0.4
            top, bottom = 25.0, 19.0
            solid(s, "Tooth",
                  [(sx * x, bottom, z - 4.0), (sx * x, top, z - 4.0), (sx * x, top, z + 4.0), (sx * x, bottom, z + 4.0)],
                  [(sx * (x - 3.0), 21.0, z - 3.4), (sx * (x - 3.0), 23.0, z - 3.4), (sx * (x - 3.0), 23.0, z - 1.8),
                   (sx * (x - 3.0), 21.0, z - 1.8)], "second")
        hinge(s, sx)


def hinge(s, sx):
    """The drum the jaw swings on, sunk into head and arm, and its ram."""
    x, z = sx * HINGE[0], HINGE[1]

    def drum(name, low, high, radius, paint):
        s.cyl(name, (x, (low + high) / 2.0, z), radius, high - low, paint, axis="Y", segments=12)

    drum("Hinge", -2.0, 33.0, 7.0, "second")
    drum("HingeCap", 32.8, 34.0, 5.2, "accent")
    drum("HingeFoot", -3.6, -1.8, 5.2, "accent")
    if s.lod == "LOD2":
        return
    drum("HingePin", 33.9, 34.6, 2.2, "dark")
    # Hydraulic ram from the brow down to the arm, outside the block of gates.
    start, joint, end = (sx * 41.0, 36.8, -52.0), (sx * 52.0, 35.0, -62.0), (sx * 60.0, 30.0, -74.0)
    s.between("Ram", start, joint, 1.7, "second")
    s.between("RamRod", joint, end, 1.0, "hull")
    for point in (start, end):
        s.box("RamShoe", (point[0], point[1] - 0.6, point[2]), (3.4, 2.4, 3.4), "dark")


def cranes(s):
    """The yellow salvage cranes on the brow; one holds a piece of wreck."""
    for sx in (-1.0, 1.0):
        base, head_at, reach = (sx * 33.0, ROOF - 0.5, -40.0), (sx * 33.0, 49.0, -40.0), (sx * 23.0, 49.0, -86.0)
        hook = (reach[0], 45.0 if sx > 0 else 42.0, reach[2])
        if s.lod == "LOD2":
            box(s, "CranePost", (base[0] - 1.2, base[1], base[2] - 1.2), (base[0] + 1.2, head_at[1], base[2] + 1.2),
                "second")
            solid(s, "CraneJib",
                  [(head_at[0] - 0.9, 48.1, head_at[2]), (head_at[0] + 0.9, 48.1, head_at[2]),
                   (head_at[0] + 0.9, 49.9, head_at[2]), (head_at[0] - 0.9, 49.9, head_at[2])],
                  [(reach[0] - 0.6, 48.4, reach[2]), (reach[0] + 0.6, 48.4, reach[2]),
                   (reach[0] + 0.6, 49.6, reach[2]), (reach[0] - 0.6, 49.6, reach[2])], "warn")
            continue
        s.cyl("CraneBase", (base[0], ROOF + 0.3, base[2]), 3.2, 1.8, "second", axis="Y", segments=8)
        s.between("CranePost", base, head_at, 1.4, "second")
        s.box("CraneHouse", head_at, (3.6, 3.0, 4.4), "warn")
        s.between("CraneJib", head_at, reach, 1.0, "warn")
        s.between("CraneStay", (head_at[0], 53.0, head_at[2] + 2.0), (reach[0], 49.6, reach[2] + 8.0), 0.3, "dark")
        s.between("CraneStayPost", head_at, (head_at[0], 53.0, head_at[2] + 2.0), 0.5, "dark")
        s.between("CraneLine", reach, hook, 0.2, "dark")
        s.box("CraneHook", hook, (1.8, 1.4, 1.8), "dark")
    # The catch of the +X crane: a torn hull fragment.
    x, y, z = 23.0, 9.5, -86.0
    solid(s, "Wreck",
          [(x - 5.0, y + 29.0, z - 3.0), (x + 4.0, y + 28.0, z - 4.5), (x + 3.0, y + 34.5, z - 2.0),
           (x - 3.0, y + 35.0, z - 1.0)],
          [(x - 3.5, y + 30.0, z + 5.0), (x + 6.0, y + 30.5, z + 4.0), (x + 1.0, y + 34.0, z + 6.5),
           (x - 4.0, y + 33.0, z + 3.0)], "ore")
    if s.lod == "LOD0":
        s.between("WreckSpar", (x - 6.0, y + 27.5, z - 5.0), (x + 5.0, y + 33.0, z + 7.0), 0.5, "second")
        s.between("WreckSpar", (x + 6.5, y + 27.0, z - 2.0), (x - 2.0, y + 31.0, z + 2.0), 0.35, "dark")


def brow_deck(s):
    """Sorted scrap waiting on the brow."""
    if s.lod == "LOD2":
        return
    for x, z, wide, long, high, paint in ((-22.0, -41.0, 9.0, 11.0, 3.4, "ore"), (-12.5, -39.5, 7.0, 9.0, 2.4, "second"),
                                          (-21.0, -42.0, 6.0, 7.0, 6.0, "accent"), (21.0, -39.0, 10.0, 7.0, 2.6, "second"),
                                          (-12.0, -50.0, 8.0, 6.0, 1.6, "dark"), (13.0, -49.0, 7.0, 8.0, 2.2, "ore")):
        box(s, "Scrap", (x - wide / 2, ROOF - 0.6, z - long / 2), (x + wide / 2, ROOF + high, z + long / 2), paint)


# ------------------------------------------------------------------ neck, tower
def neck(s):
    loft(s, "Neck", NECK)
    for side in (UP_L, UP_R):
        patch(s, "NeckBand", NECK, side, -22.0, 18.0, 0.34, 0.66, "accent")
    for side in (LOW_L, LOW_R):
        patch(s, "NeckPlate", NECK, side, -18.0, 16.0, 0.12, 0.88, "second")
    for side in (LEFT, RIGHT):
        patch(s, "NeckBelt", NECK, side, -22.0, 18.0, 0.36, 0.64, "dark")
        if s.lod != "LOD2":
            slits(s, NECK, side, -20.0, 17.0, 0.46, 0.54)
    if s.lod != "LOD2":
        patch(s, "NeckPatch", NECK, TOP, 11.0, 17.0, 0.08, 0.34, "ore", 0.2)
        patch(s, "NeckPatch", NECK, BOTTOM, -14.0, 2.0, 0.04, 0.2, "ore", 0.2)
        for k in range(3):
            patch(s, "Louvre", NECK, TOP, 9.0 + k * 3.0, 10.4 + k * 3.0, 0.56, 0.9, "dark")


def tower(s):
    """The control tower of the old station, now rising out of the neck."""
    def drum(name, low, high, radius, paint, top=None):
        s.cyl(name, (0.0, (low + high) / 2.0, -6.0), radius, high - low, paint, axis="Y", segments=8, radius_top=top)

    drum("Core", 20.0, 50.0, 14.6, "hull")
    drum("CoreFoot", 25.0, 31.0, 17.0, "second", top=14.8)
    drum("ControlRing", 43.6, 47.4, 16.4, "canopy")
    drum("RingSill", 42.8, 43.8, 16.8, "second")
    drum("RingRoof", 47.2, 48.6, 16.8, "second")
    drum("Crown", 50.0, 54.0, 12.0, "hull", top=10.0)
    drum("CrownCap", 54.0, 57.0, 8.0, "accent", top=6.0)
    s.cyl("Mast", (0.0, 63.5, -6.0), 1.2, 13.0, "dark", axis="Y", segments=8)
    if s.lod == "LOD2":
        return
    s.cyl("MastHead", (0.0, 69.2, -6.0), 2.0, 1.6, "accent", axis="Y", segments=8)
    for x, z, top in ((-5.0, -3.0, 68.0), (4.0, -10.0, 63.0), (6.0, -1.0, 60.0)):
        s.between("Antenna", (x, 56.0, z), (x, top, z), 0.35)
    for x, z, y in ((-9.0, -10.0, 60.0), (9.0, -4.0, 58.0)):
        s.between("DishPost", (x * 0.7, 53.0, z), (x, y, z), 0.5)
        s.cyl("Dish", (x, y, z - 0.8), 3.6, 0.8, "hull", radius_top=1.6, segments=8)
    # Narrow light slits between the walkway and the control ring.
    apothem = 14.6 * math.cos(math.pi / 8.0)
    for k in range(8):
        angle = (k + 0.5) * math.pi / 4.0
        out = (math.cos(angle), 0.0, math.sin(angle))
        across = (-out[2], 0.0, out[0])
        for y in (38.0, 40.0):
            corners = [(out[0] * (apothem + 0.05) + across[0] * a, y + b,
                        -6.0 + out[2] * (apothem + 0.05) + across[2] * a) for a, b in ((-2.6, -0.3), (2.6, -0.3), (2.6, 0.3), (-2.6, 0.3))]
            face(s, "TowerSlit", corners, out, "window")


def reactor(s):
    def drum(name, low, high, radius, paint, top=None):
        s.cyl(name, (0.0, (low + high) / 2.0, -6.0), radius, high - low, paint, axis="Y", segments=8, radius_top=top)

    drum("Reactor", -42.0, -27.0, 9.0, "dark", top=14.0)
    drum("ReactorGlow", -37.6, -36.0, 12.2, "engine")
    drum("ReactorFoot", -46.0, -41.6, 5.0, "second")
    if s.lod != "LOD2":
        drum("ReactorCollar", -31.0, -29.0, 14.2, "second")
        for x in (-9.0, 9.0):
            s.between("CoolantPipe", (x, -28.0, -14.0), (x * 1.3, -24.0, -30.0), 1.2, "second")


# ----------------------------------------------------------------------- wings
def quay_root(s):
    def section(x, low, high, z0, z1):
        return [(x, low, z0), (x, high, z0), (x, high, z1), (x, low, z1)]

    # In front beside the gate tunnel, behind it closed up to the narrow neck.
    solid(s, "QuayRoot", section(37.2, 17.0, 27.0, -34.0, -28.0), section(49.0, 19.0, 25.0, -36.0, -28.0), "second")
    solid(s, "QuayRoot", section(30.0, 17.0, 27.0, -28.0, 5.8), section(49.0, 19.0, 25.0, -28.0, 5.8), "second")
    box(s, "RootCollar", (44.4, 18.2, -36.8), (47.6, 25.8, 5.6), "accent")
    if s.lod != "LOD2":
        common.decal(s, "RootLamp", (40.0, 22.0, 5.82), (8.0, 1.0, 0.0), (0, 0, 1), "engine")
        s.between("RootStrut", (33.0, 6.0, -8.0), (56.0, 19.5, -8.0), 1.4, "second")


def radiators(s):
    """The radiator wing to -X, the counterweight of the quay."""
    s.between("RadiatorBoom", (-30.0, 8.0, -6.0), (BOOM_END + 2.0, 8.0, -6.0), 2.2, "second")
    box(s, "BoomCap", (BOOM_END, 5.5, -8.5), (BOOM_END + 3.0, 10.5, -3.5), "accent")
    for x in RADIATORS:
        box(s, "Radiator", (x - 4.0, 7.6, -23.0), (x + 4.0, 8.9, 11.0), "dark")
        if s.lod == "LOD2":
            continue
        for z in (-22.4, 10.4):
            box(s, "RadiatorEdge", (x - 4.1, 7.5, z - 0.6), (x + 4.1, 9.0, z + 0.6), "accent")
        if s.lod == "LOD0":
            for z in (-17.0, -11.0, -1.0, 5.0):
                for y, up in ((8.92, 1), (7.58, -1)):
                    common.decal(s, "RadiatorFin", (x, y, z), (6.8, 0.0, 1.6), (0, up, 0), "second")
    if s.lod != "LOD2":
        for z in (-18.0, 8.0):
            s.between("RadiatorStay", (-33.0, -6.0, -6.0), (RADIATORS[0], 8.0, z), 0.7, "dark")


# ----------------------------------------------------------------------- stern
def hood(s):
    """Roof over the finds yard, with its floodlights."""
    loft(s, "Hood", HOOD)
    patch(s, "HoodStripe", HOOD, TOP, STERN_Z + 1.0, 43.0, 0.36, 0.64, "accent")
    for side in (UP_L, UP_R):
        patch(s, "HoodPlate", HOOD, side, STERN_Z + 2.0, 41.0, 0.15, 0.85, "second")
        if s.lod != "LOD2":
            slits(s, HOOD, side, STERN_Z + 3.0, 41.0, 0.44, 0.56, lift=0.22)
    stripes(s, -26.0, 26.0, -5.6, 1.2, 44.02, 1, 16)
    common.decal(s, "HoodSlit", (-16.0, -2.0, 44.02), (16.0, 0.8, 0.0), (0, 0, 1), "window")
    common.decal(s, "HoodSlit", (16.0, -2.0, 44.02), (16.0, 0.8, 0.0), (0, 0, 1), "window")
    for sx in (-1.0, 1.0):
        common.decal(s, "Floodlight", (sx * 29.5, -7.54, 40.0), (20.0, 0.0, 2.2), (0, -1, 0), "window")


def yard(s):
    """Floor and posts of the finds yard, and the braces of the fork."""
    box(s, "YardFloor", (-47.0, -42.0, STERN_Z), (47.0, -39.6, 44.0), "second")
    stripes(s, -47.0, 47.0, -40.8, 1.6, 44.02, 1, 28)
    for sx in (-1.0, 1.0):
        x0, x1 = span(sx * 45.0, sx * 47.0)
        box(s, "YardPost", (x0, -39.6, 40.0), (x1, -7.0, 44.0), "hull")
        if s.lod == "LOD2":
            continue
        box(s, "YardPostBase", (x0 - 0.3, -39.6, 39.7), (x1 + 0.3, -36.0, 44.3), "accent")
        common.decal(s, "PostLamp", (sx * 46.0, -23.0, 44.02), (0.7, 14.0, 0.0), (0, 0, 1), "window")
        s.between("ForkBrace", (sx * 36.0, -8.0, 4.0), (sx * 77.0, -20.5, 22.0), 1.6, "second")
        s.between("ForkBrace", (sx * 34.0, -33.0, 10.0), (sx * 77.0, -22.5, 22.0), 1.6, "second")


def press(s):
    """The scrap press between the two blocks of cells."""
    box(s, "PressBed", (-13.0, -39.6, STERN_Z), (13.0, -34.0, 44.0), "dark")
    box(s, "PressHead", (-13.0, -13.0, STERN_Z), (13.0, -8.0, 44.0), "second")
    for sx in (-1.0, 1.0):
        x0, x1 = span(sx * 9.5, sx * 13.0)
        box(s, "PressColumn", (x0, -34.0, 34.0), (x1, -13.0, 43.0), "hull")
    box(s, "PressRam", (-9.2, -24.0, 25.0), (9.2, -19.5, 43.0), "accent")
    box(s, "Bale", (-6.6, -34.0, 27.0), (6.6, -28.0, 40.0), "ore")
    common.decal(s, "PressBack", (0.0, -23.5, STERN_Z + 0.05), (25.0, 21.0, 0.0), (0, 0, 1), "dark")
    stripes(s, -12.4, 12.4, -10.5, 2.0, 44.02, 1, 10)
    stripes(s, -12.4, 12.4, -36.8, 2.0, 44.02, 1, 10)
    if s.lod == "LOD2":
        return
    for x in (-4.5, 4.5):
        s.cyl("PressPiston", (x, -16.2, 36.0), 1.7, 6.6, "dark", axis="Y", segments=8)
        s.cyl("PressSleeve", (x, -14.0, 36.0), 2.4, 2.2, "hull", axis="Y", segments=8)
    if s.lod == "LOD0":
        box(s, "BaleBit", (-7.2, -31.0, 30.0), (1.0, -26.8, 35.0), "second")
        box(s, "BaleBit", (0.5, -29.0, 33.0), (6.0, -26.0, 40.6), "dark")
        common.decal(s, "RamLamp", (0.0, -21.7, 43.02), (7.0, 0.8, 0.0), (0, 0, 1), "engine")


def body(s):
    head(s)
    mouth(s)
    jaws(s)
    cranes(s)
    brow_deck(s)
    neck(s)
    tower(s)
    reactor(s)
    quay_root(s)
    radiators(s)
    hood(s)
    yard(s)
    press(s)
