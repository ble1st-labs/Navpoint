"""Headquarters (docs/station-design.md, station J, §11 and §12): one armoured
octagonal keep with the Schlund in a gold framed bow and two Fluegelkais as
honour quays on its flanks.  A dark blue and gold tower grows out of its back
into the spire, with the council gallery half way up and the crown under the
needle; a shorter keel tower hangs below as its counterweight.  At the stern the
gold framed freight fork with twelve cells."""
import math

from stations import common

ACCENT = "#24407A"

GATE_FACE = -96.0
STERN_Z = 34.0                        # the keep ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall
QUAY_Z = -12.0
TOWER_Z = -16.0                       # axis of the tower and of the keel
KEEP_HALF = 52.5                      # flanks of the keep, just around the gate block

# (z, half width, half height, chamfer) of the keep, bow to stern.
HULL = (
    (GATE_FACE + 0.6, 52.0, 18.0, 7.5),
    (-86.0, KEEP_HALF, 24.0, 10.5),
    (-70.0, KEEP_HALF, 30.0, 13.0),
    (QUAY_Z, KEEP_HALF, 30.0, 13.0),
    (16.0, 47.0, 30.0, 13.0),
    (STERN_Z, 38.0, 26.0, 7.0),
)
HULL_FAR = (HULL[0], HULL[2], HULL[4], HULL[5])
# The housing around the cell wall and the half size of its inside.
HOUSING = ((30.0, 38.0, 26.0, 8.0), (42.0, 40.0, 28.0, 9.0), (FACE_Z, 39.0, 28.0, 9.0))
CELL_HALF_X, CELL_HALF_Y = 30.0, 22.25

# (y, half width, half depth, chamfer) of the two towers, bottom to top.
TOWER = (
    (18.0, 30.0, 32.0, 11.0),
    (30.0, 25.0, 27.0, 10.0),
    (46.0, 18.5, 20.0, 8.0),
    (62.0, 15.0, 15.0, 6.5),     # neck
    (69.0, 23.0, 23.0, 9.5),     # council gallery
    (80.0, 23.0, 23.0, 9.5),
    (85.0, 13.5, 13.5, 5.5),
    (97.0, 10.5, 10.5, 4.5),
    (103.0, 17.0, 17.0, 7.0),    # crown
    (108.0, 17.0, 17.0, 7.0),
)
KEEL = (
    (-62.0, 16.0, 16.0, 6.5),
    (-56.0, 16.0, 16.0, 6.5),
    (-51.0, 11.0, 11.0, 4.5),
    (-42.0, 14.0, 16.0, 6.0),
    (-30.0, 25.0, 29.0, 10.0),
    (-18.0, 30.0, 34.0, 11.0),
)
CROWN_TOP, KEEL_BOTTOM = TOWER[-1][0], KEEL[0][0]
GALLERY = TOWER[4][0]                 # lower edge of the council gallery
NEEDLE_Z = TOWER_Z + 11.5
GLOVE = 22.0                          # length of the wing root fairings
# Cuts of the hit boxes where the streamlined keep would swallow something: just
# above the lower bow emitters and just ahead of the light aft turrets.
BOW_LEDGE, AFT_BREAK = 13.0, 6.0

QUAYS = [
    {"x0": KEEP_HALF, "x1": 272.0, "y": 0.0, "z": QUAY_Z, "tip": 18.0},
    {"x0": -KEEP_HALF, "x1": -272.0, "y": 0.0, "z": QUAY_Z, "tip": 18.0},
]

# Half up, half down; the heavy guns on the two poles.
TURRETS = (
    [("L", 0.0, CROWN_TOP + 0.3, TOWER_Z - 5.0), ("L", 0.0, KEEL_BOTTOM - 0.3, TOWER_Z)]
    + [("M", x, y, -60.0) for x in (-32.0, 32.0) for y in (30.3, -30.3)]
    + [("S", x, y, 9.0) for x in (-32.0, 32.0) for y in (30.0, -30.0)]
    + [common.quay_turret(quay, "S", below) for quay in QUAYS for below in (False, True)]
)

PROJECTORS = (
    # Bow and stern.
    [(x, y, GATE_FACE + 0.4, (0.0, 0.0, -1.0)) for x in (-36.0, 36.0) for y in (-13.3, 13.3)]
    + [(x, y, FACE_Z + 0.2, (0.0, 0.0, 1.0)) for x in (-20.0, 20.0) for y in (-25.2, 25.2)]
    # Flanks ahead of the quays and the quay tips.
    + [(side * (KEEP_HALF + 0.2), y, -66.0, (side, 0.0, 0.0)) for side in (-1.0, 1.0) for y in (-12.0, 12.0)]
    + [(side * 272.2, 0.0, QUAY_Z - 9.0, (side, 0.0, 0.0)) for side in (-1.0, 1.0)]
    # Back and belly of the keep, crown and keel end.
    + [(x, side * 30.2, -30.0, (0.0, side, 0.0)) for x in (-36.0, 36.0) for side in (-1.0, 1.0)]
    + [(x, CROWN_TOP + 0.2, TOWER_Z + 3.0, (0.0, 1.0, 0.0)) for x in (-13.0, 13.0)]
    + [(x, KEEL_BOTTOM - 0.2, TOWER_Z + 6.0, (0.0, -1.0, 0.0)) for x in (-13.0, 13.0)]
)


# ---------------------------------------------------------------------- outline
def section(table, at):
    """The interpolated row of a section table at `at`."""
    if at <= table[0][0]:
        return (at, *table[0][1:])
    for a, b in zip(table, table[1:]):
        if at <= b[0]:
            t = (at - a[0]) / (b[0] - a[0])
            return (at, *(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3)))
    return (at, *table[-1][1:])


def octagon(z, hx, hy, c):
    """The eight corners of the keep at `z`; face i runs from corner i to i + 1:
    0 belly, 2 flank +X, 4 back, 6 flank -X, odd ones the chamfers."""
    return [(-hx + c, -hy, z), (hx - c, -hy, z), (hx, -hy + c, z), (hx, hy - c, z),
            (hx - c, hy, z), (-hx + c, hy, z), (-hx, hy - c, z), (-hx, -hy + c, z)]


def storey(y, hx, hz, c):
    """The eight corners of a tower at height `y`: face 0 aft, 2 +X, 4 front,
    6 -X, odd ones the diagonals."""
    z = TOWER_Z
    return [(-hx + c, y, z + hz), (hx - c, y, z + hz), (hx, y, z + hz - c), (hx, y, z - hz + c),
            (hx - c, y, z - hz), (-hx + c, y, z - hz), (-hx, y, z - hz + c), (-hx, y, z + hz - c)]


def keep_boxes(z0, z1, floor=None, ledge=None):
    """Hit boxes following the octagon; with `floor` they leave the gate block
    free and only cover what lies above, below and beside it.  The part below is
    split at `ledge`, so that the leaning bow stays tight there."""
    _, hx, hy, c = section(HULL, (z0 + z1) / 2.0)
    boxes = []
    for half, height in ((hx, hy - 0.8 * c), (hx - 0.5 * c, hy - 0.4 * c), (hx - 0.9 * c, hy)):
        half, height = round(half, 1), round(height, 1)
        if floor is None:
            boxes.append(((-half, -height, z0), (half, height, z1)))
        elif height > floor:
            boxes.append(((-half, floor, z0), (half, height, z1)))
            stops = [-height, -floor]
            if ledge is not None and height > ledge:
                stops.insert(1, -ledge)
            boxes += [((-half, y0, z0), (half, y1, z1)) for y0, y1 in zip(stops, stops[1:])]
    if floor is not None:
        side = round(hx, 1)
        boxes += [((-side, -floor, z0), (-common.DESIGN_HALF, floor, z1)),
                  ((common.DESIGN_HALF, -floor, z0), (side, floor, z1))]
    return boxes


def tower_boxes(table):
    """Two crossed boxes for every storey."""
    boxes = []
    for a, b in zip(table, table[1:]):
        _, hx, hz, c = section(table, (a[0] + b[0]) / 2.0)
        for x, z in ((hx, hz - 0.7 * c), (hx - 0.7 * c, hz)):
            x, z = round(x, 1), round(z, 1)
            boxes.append(((-x, a[0], TOWER_Z - z), (x, b[0], TOWER_Z + z)))
    return boxes


def glove_section(quay, along):
    """(x, half thickness, front z, rear z) of the fairing at a quay's root."""
    x = quay["x0"] + common.quay_sign(quay) * along
    half, front = common.quay_section(quay, x)
    share = along / GLOVE
    return x, 10.0 + (half - 0.6 - 10.0) * share, front + 1.0, quay["z"] - 2.0


def glove_boxes():
    boxes = []
    for quay in QUAYS:
        for a, b in ((0.0, GLOVE * 0.4), (GLOVE * 0.4, GLOVE * 0.75)):
            x0, half, front, rear = glove_section(quay, a)
            x1 = glove_section(quay, b)[0]
            half = round(half - 1.0, 2)
            boxes.append(((min(x0, x1), -half, round(front, 2)), (max(x0, x1), half, rear)))
    return boxes


def fin_boxes():
    boxes = []
    for side in (-1.0, 1.0):
        for near, far, y0, y1 in ((22.0, 37.0, 30.0, 40.0), (17.0, 29.0, 40.0, 50.0)):
            x0, x1 = sorted((side * near, side * far))
            boxes.append(((x0, y0, TOWER_Z - 1.6), (x1, y1, TOWER_Z + 1.6)))
        for near, far, y0, y1 in ((21.0, 32.0, -37.0, -30.0), (15.0, 24.0, -44.0, -37.0)):
            x0, x1 = sorted((side * near, side * far))
            boxes.append(((x0, y0, TOWER_Z - 1.4), (x1, y1, TOWER_Z + 1.4)))
    boxes.append(((-1.6, 30.0, TOWER_Z + 23.0), (1.6, 40.0, TOWER_Z + 37.0)))
    boxes.append(((-1.6, 40.0, TOWER_Z + 18.0), (1.6, 50.0, TOWER_Z + 29.0)))
    return boxes


HIT_BOXES = (
    # The keep around the gate block, then solid, then the stern.
    keep_boxes(GATE_FACE + 0.6, -86.0, common.DESIGN_RISE, BOW_LEDGE)
    + keep_boxes(-86.0, -70.0, common.DESIGN_RISE)
    + keep_boxes(-70.0, GATE_FACE + common.DESIGN_DEPTH + common.GATE_BACK, common.DESIGN_RISE)
    + keep_boxes(GATE_FACE + common.DESIGN_DEPTH + common.GATE_BACK, QUAY_Z)
    + keep_boxes(QUAY_Z, AFT_BREAK)
    + keep_boxes(AFT_BREAK, 16.0)
    + keep_boxes(16.0, STERN_Z)
    # Housing of the cell wall.
    + [((-36.0, CELL_HALF_Y, STERN_Z), (36.0, 28.0, FACE_Z)),
       ((-36.0, -28.0, STERN_Z), (36.0, -CELL_HALF_Y, FACE_Z)),
       ((CELL_HALF_X, -CELL_HALF_Y, STERN_Z), (39.5, CELL_HALF_Y, FACE_Z)),
       ((-39.5, -CELL_HALF_Y, STERN_Z), (-CELL_HALF_X, CELL_HALF_Y, FACE_Z))]
    + tower_boxes(TOWER[1:])
    + tower_boxes(KEEL[:-1])
    + fin_boxes()
    + glove_boxes()
    # Jumpgate dome, crest, needle and the pennant masts.
    + [((-10.0, 30.0, -70.0), (10.0, 41.5, -50.0)),
       ((-8.2, 41.8, TOWER_Z - 23.0), (8.2, 59.8, TOWER_Z - 18.0)),
       ((-4.0, CROWN_TOP, NEEDLE_Z - 4.0), (4.0, CROWN_TOP + 14.0, NEEDLE_Z + 4.0)),
       ((-1.8, CROWN_TOP + 14.0, NEEDLE_Z - 1.8), (1.8, CROWN_TOP + 40.0, NEEDLE_Z + 1.8))]
    + [((side * 270.0 - 0.9, -16.0, QUAY_Z - 5.9), (side * 270.0 + 0.9, 18.0, QUAY_Z - 4.1))
       for side in (-1.0, 1.0)]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 6,
    "quays": QUAYS,
    "terminal": {"at": (0.0, 0.0, FACE_Z), "field": "small",
                 # Luxury goods in comb cells, the treasury row armoured.
                 "cells": common.cell_grid(0.0, 15.0, 4, 1, "comb")
                 + common.cell_grid(0.0, 0.0, 4, 1, "armored")
                 + common.cell_grid(0.0, -15.0, 4, 1, "comb"),
                 "emitters": 2},
    "turrets": TURRETS,
    "projectors": PROJECTORS,
    "hull": HIT_BOXES,
}


# --------------------------------------------------------------------- geometry
def lerp(a, b, t):
    return tuple(p + (q - p) * t for p, q in zip(a, b))


def normal(points):
    """Newell normal of a flat polygon (unit length)."""
    n = [0.0, 0.0, 0.0]
    for a, b in zip(points, points[1:] + points[:1]):
        n[0] += (a[1] - b[1]) * (a[2] + b[2])
        n[1] += (a[2] - b[2]) * (a[0] + b[0])
        n[2] += (a[0] - b[0]) * (a[1] + b[1])
    length = sum(v * v for v in n) ** 0.5 or 1.0
    return tuple(v / length for v in n)


def skin(s, low, high, face, u0, u1, paint, lift=0.04):
    """A flat strip on face `face` between two rings, from share u0 to u1."""
    after = (face + 1) % 8
    corners = [lerp(low[face], low[after], u0), lerp(low[face], low[after], u1),
               lerp(high[face], high[after], u1), lerp(high[face], high[after], u0)]
    n = normal(corners)
    s.quad("Skin", [tuple(p + v * lift for p, v in zip(corner, n)) for corner in corners], paint)


def stretch(s, table, ring, a0, a1, face, u0, u1, paint, lift=0.04):
    """`skin` over every section of `table` between a0 and a1."""
    stops = [a0] + [row[0] for row in table if a0 < row[0] < a1] + [a1]
    for a, b in zip(stops, stops[1:]):
        skin(s, ring(*section(table, a)), ring(*section(table, b)), face, u0, u1, paint, lift)


def column(s, name, rows, paint, ring=storey):
    """A closed eight-sided loft along the rows of a section table."""
    vertices = [point for row in rows for point in ring(*row)]
    faces = []
    for k in range(len(rows) - 1):
        for i in range(8):
            j = (i + 1) % 8
            faces.append((8 * k + i, 8 * k + j, 8 * k + 8 + j, 8 * k + 8 + i))
    top = 8 * (len(rows) - 1)
    faces += [tuple(range(7, -1, -1)), tuple(range(top, top + 8))]
    s.mesh(name, vertices, faces, paint)


def prism(s, name, points, offset, paint):
    """A flat polygon extruded by `offset`; either winding."""
    if sum(a * b for a, b in zip(normal(points), offset)) > 0:
        points = points[::-1]
    count = len(points)
    vertices = points + [tuple(p + d for p, d in zip(point, offset)) for point in points]
    faces = [tuple(range(count)), tuple(range(2 * count - 1, count - 1, -1))]
    faces += [(i, count + i, count + (i + 1) % count, (i + 1) % count) for i in range(count)]
    s.mesh(name, vertices, faces, paint)


def loft(s, name, table, paint):
    return s.loft(name, [(z, hx, -hy, hy, c) for z, hx, hy, c in table], paint)


def gild(s):
    """Gate frame, quay rails, fork heads, cell rims and sockets in gold."""
    gold = ("GateLintel", "GateSill", "GatePost", "QuayRail", "BoomHead", "CellRim", "TurretRing", "ProjectorRim")
    for obj in s.collections[s.lod].objects:
        name = obj.name.split("__")[-1].rsplit("_", 1)[0]
        if name in gold and obj["paint"] == "accent":
            obj["paint"] = "warn"


def emblem(s, y, z, radius):
    """Faction crest facing -Z: gold ring, blue field, eight-pointed star."""
    s.cyl("CrestRing", (0.0, y, z), radius, radius * 0.5, "warn", axis="Z", segments=12)
    s.cyl("CrestField", (0.0, y, z - radius * 0.27), radius * 0.78, radius * 0.08, "accent", axis="Z",
          segments=12)
    if s.lod == "LOD2":
        return
    front = z - radius * 0.34
    reach, waist, side = radius * 0.72, radius * 0.19, radius * 0.4
    star = [(0.0, reach), (waist * 0.6, waist * 1.4), (side, side), (waist * 1.4, waist * 0.6), (reach, 0.0),
            (waist * 1.4, -waist * 0.6), (side, -side), (waist * 0.6, -waist * 1.4), (0.0, -reach),
            (-waist * 0.6, -waist * 1.4), (-side, -side), (-waist * 1.4, -waist * 0.6), (-reach, 0.0),
            (-waist * 1.4, waist * 0.6), (-side, side), (-waist * 0.6, waist * 1.4)]
    prism(s, "CrestStar", [(x, y + dy, front) for x, dy in star], (0.0, 0.0, -radius * 0.08), "warn")


# ------------------------------------------------------------------------ parts
def keep(s):
    far, fine = s.lod == "LOD2", s.lod == "LOD0"
    table = HULL_FAR if far else HULL
    hull = loft(s, "Keep", table, "hull")
    common.carve_gate(s, LAYOUT, hull)

    bow = GATE_FACE + 0.6
    # Blue flank sashes and shoulders, gold edges along the chamfers.
    for u0, u1 in ((0.06, 0.34), (0.66, 0.855), (0.905, 0.94)):
        stretch(s, table, octagon, -70.0, 16.0, 2, u0, u1, "accent")
        stretch(s, table, octagon, -70.0, 16.0, 6, 1.0 - u1, 1.0 - u0, "accent")
    for face in (3, 5):
        stretch(s, table, octagon, -70.0, 16.0, face, 0.2, 0.8, "accent")
    for face, u0, u1 in ((3, 0.0, 0.08), (5, 0.92, 1.0), (1, 0.92, 1.0), (7, 0.0, 0.08)):
        stretch(s, table, octagon, bow, STERN_Z, face, u0, u1, "warn")
    # Honour carpet over the bow, terraces beside the tower.
    stretch(s, table, octagon, bow, -70.0, 4, 0.455, 0.545, "warn")
    for face in (4, 0):
        for u0, u1 in ((0.03, 0.16), (0.84, 0.97)):
            stretch(s, table, octagon, -70.0, 16.0, face, u0, u1, "accent")
        stretch(s, table, octagon, -48.0, 10.0, face, 0.485, 0.515, "second")
    if far:
        return
    # One narrow light band along each flank, no window grid.
    for z0, z1 in ((-58.0, -36.0), (-28.0, -6.0), (2.0, 12.0)):
        # Face 6 runs from the top down, face 2 from the bottom up.
        stretch(s, table, octagon, z0, z1, 2, 0.87, 0.89, "window")
        stretch(s, table, octagon, z0, z1, 6, 0.11, 0.13, "window")
    # Cooling gratings on the stern slopes.
    for face in (3, 5, 1, 7, 4, 0):
        span = (0.3, 0.7) if face in (4, 0) else (0.3, 0.75)
        stretch(s, table, octagon, 19.0, 23.0, face, *span, "dark")
        if fine:
            stretch(s, table, octagon, 25.5, 29.5, face, *span, "dark")


def bow(s):
    """The face of the station around the gate."""
    far = s.lod == "LOD2"
    front = GATE_FACE + 0.6
    for y in (-13.3, 13.3):
        common.decal(s, "BowPanel", (0.0, y, front - 0.02), (86.0, 5.8, 0.0), (0, 0, -1), "accent")
    emblem(s, 13.6, front - 0.4, 3.8)
    if far:
        return
    edge = octagon(front, *HULL[0][1:])
    for a, b in zip(edge, edge[1:] + edge[:1]):
        s.between("BowEdge", a, b, 0.9, "warn")
    for side in (-1.0, 1.0):
        for x in (12.0, 20.0, 28.0):
            common.decal(s, "BowSlit", (side * x, -13.3, front - 0.04), (4.0, 0.7, 0.0), (0, 0, -1), "window")


def housing(s):
    """The stern: gold framed housing around the cell wall."""
    far, fine = s.lod == "LOD2", s.lod == "LOD0"
    shell = loft(s, "Housing", HOUSING, "hull")
    cutter = s.box("Cutter", (0.0, 0.0, (STERN_Z + FACE_Z) / 2 + 0.5),
                   (CELL_HALF_X * 2, CELL_HALF_Y * 2, FACE_Z - STERN_Z + 1.2), "dark")
    common.carve(s, [shell], cutter)
    aft, back = (0, 0, 1), FACE_Z + 0.02
    for y in (-23.1, 23.1):
        common.decal(s, "ForkFrame", (0.0, y, back), (CELL_HALF_X * 2 + 3.4, 1.6, 0.0), aft, "warn")
    for x in (-30.9, 30.9):
        common.decal(s, "ForkFrame", (x, 0.0, back), (1.6, CELL_HALF_Y * 2, 0.0), aft, "warn")
    for face in (2, 6):
        stretch(s, HOUSING, octagon, 38.0, 56.0, face, 0.62, 0.9, "accent")
        stretch(s, HOUSING, octagon, 38.0, 56.0, face, 0.1, 0.38, "accent")
    if far:
        return
    rim = octagon(FACE_Z - 0.8, *HOUSING[-1][1:])
    for a, b in zip(rim, rim[1:] + rim[:1]):
        s.between("ForkEdge", a, b, 0.75, "warn")
    for face in (3, 5, 1, 7):
        stretch(s, HOUSING, octagon, 40.0, 55.0, face, 0.46, 0.54, "window")
    # Signal masts on the back of the stern.
    for side in (-1.0, 1.0):
        s.between("SternMast", (side * 17.0, 27.0, 46.0), (side * 17.0, 42.0, 49.0), 0.45, "warn")
        s.box("SternLamp", (side * 17.0, 42.6, 49.1), (1.4, 1.4, 1.4), "engine")
    if fine:
        for side in (-1.0, 1.0):
            for z in (44.0, 52.0):
                common.decal(s, "DeckHatch", (side * 9.0, 28.04, z), (7.0, 0.0, 5.0), (0, 1, 0), "second")


def tower(s):
    far, fine = s.lod == "LOD2", s.lod == "LOD0"
    if far:
        column(s, "Shaft", (TOWER[0], TOWER[2], TOWER[3]), "accent")
        column(s, "Gallery", TOWER[3:7], "accent")
        column(s, "UpperShaft", TOWER[6:8], "accent")
        column(s, "Crown", TOWER[7:], "second")
    else:
        column(s, "Shaft", TOWER[:4], "accent")
        column(s, "Neck", TOWER[3:5], "second")
        column(s, "Gallery", TOWER[4:6], "accent")
        column(s, "Shoulder", TOWER[5:7], "second")
        column(s, "UpperShaft", TOWER[6:8], "accent")
        column(s, "CrownFlare", TOWER[7:9], "second")
        column(s, "Crown", TOWER[8:], "hull")

    # Council gallery: two bands of light under a gold cornice.
    for face in range(8):
        stretch(s, TOWER, storey, GALLERY + 2.4, GALLERY + 3.8, face, 0.06, 0.94, "window", 0.06)
        stretch(s, TOWER, storey, GALLERY + 8.6, GALLERY + 10.6, face, 0.0, 1.0, "warn", 0.1)
        if not far:
            stretch(s, TOWER, storey, GALLERY + 5.6, GALLERY + 6.8, face, 0.06, 0.94, "window", 0.06)
            stretch(s, TOWER, storey, CROWN_TOP - 3.6, CROWN_TOP - 1.8, face, 0.1, 0.9, "window", 0.06)
        stretch(s, TOWER, storey, CROWN_TOP - 1.2, CROWN_TOP, face, 0.0, 1.0, "warn", 0.1)

    # Gold ribs on the diagonals carry the eye up into the needle.
    if not far:
        for rows in (TOWER[1:4], TOWER[6:8]):
            for a, b in zip(rows, rows[1:]):
                low, high = storey(*a), storey(*b)
                for face in (1, 3, 5, 7):
                    s.between("Rib", lerp(low[face], low[face + 1 - 8], 0.5),
                              lerp(high[face], high[face + 1 - 8], 0.5), 0.9, "warn")
        for face, spans in ((0, ((35.0, 58.0), (86.0, 96.0))), (2, ((43.0, 58.0), (86.0, 96.0))),
                            (6, ((43.0, 58.0), (86.0, 96.0))), (4, ((31.0, 39.0), (86.0, 96.0)))):
            for y0, y1 in spans:
                for u in (0.3, 0.64):
                    stretch(s, TOWER, storey, y0, y1, face, u, u + 0.06, "window", 0.06)

    # Flying fins: two to the sides, one aft.
    for side in (-1.0, 1.0):
        outline = ((20.0, 29.5), (41.0, 29.5), (38.0, 33.0), (16.0, 58.0), (13.0, 58.0))
        prism(s, "Fin", [(side * x, y, TOWER_Z - 1.6) for x, y in outline], (0.0, 0.0, 3.2), "hull")
        if not far:
            s.between("FinEdge", (side * 38.0, 33.0, TOWER_Z), (side * 16.0, 58.0, TOWER_Z), 1.0, "warn")
            s.box("FinLamp", (side * 39.4, 31.2, TOWER_Z), (1.6, 1.6, 3.6), "engine")
    outline = ((20.0, 29.5), (41.0, 26.5), (38.0, 33.0), (16.0, 58.0), (13.0, 58.0))
    prism(s, "Fin", [(-1.6, y, TOWER_Z + z) for z, y in outline], (3.2, 0.0, 0.0), "hull")
    if not far:
        s.between("FinEdge", (0.0, 33.0, TOWER_Z + 38.0), (0.0, 58.0, TOWER_Z + 16.0), 1.0, "warn")

    # Crest over the gate and the crown's pinnacles.
    emblem(s, 50.0, TOWER_Z - 20.4, 8.0)
    if not far:
        for x, y in ((-3.7, 58.0), (0.0, 59.6), (3.7, 58.0)):
            s.cyl("CrestCrown", (x, y - 1.0, TOWER_Z - 19.6), 1.15, 3.2, "warn", axis="Y", segments=6,
                  radius_top=0.1)
    for x in (-12.8, 12.8):
        for z in (-12.8, 12.8):
            s.cyl("Pinnacle", (x, CROWN_TOP + 4.0, TOWER_Z + z), 1.4, 8.0, "warn", axis="Y", segments=6,
                  radius_top=0.1)

    # The needle stands aft of the top gun.
    s.cyl("NeedleBase", (0.0, CROWN_TOP + 4.5, NEEDLE_Z), 4.0, 9.0, "warn", axis="Y", segments=8,
          radius_top=2.2)
    s.cyl("Needle", (0.0, CROWN_TOP + 23.0, NEEDLE_Z), 2.4, 30.0, "hull", axis="Y", segments=8,
          radius_top=0.6)
    s.box("Beacon", (0.0, CROWN_TOP + 39.0, NEEDLE_Z), (3.0, 3.0, 3.0), "engine")
    if not far:
        for up, width in ((17.0, 13.0), (25.0, 8.0)):
            s.box("Yardarm", (0.0, CROWN_TOP + up, NEEDLE_Z), (width, 0.6, 0.6), "warn")
            s.box("Yardarm", (0.0, CROWN_TOP + up + 0.15, NEEDLE_Z), (0.6, 0.6, width), "warn")
        for up, radius in ((10.5, 3.4), (30.0, 2.0)):
            s.cyl("NeedleCollar", (0.0, CROWN_TOP + up, NEEDLE_Z), radius, 1.0, "warn", axis="Y", segments=8)
    if fine:
        for side in (-1.0, 1.0):
            for x, up in ((6.5, 17.0), (4.0, 25.0)):
                s.box("YardLamp", (side * x, CROWN_TOP + up, NEEDLE_Z), (0.8, 0.8, 0.8), "window")


def keel(s):
    far = s.lod == "LOD2"
    if far:
        column(s, "Keel", (KEEL[2], KEEL[3], KEEL[4], KEEL[5]), "accent")
        column(s, "KeelFoot", KEEL[:3], "second")
    else:
        column(s, "Keel", KEEL[2:], "accent")
        column(s, "KeelFlare", KEEL[1:3], "second")
        column(s, "KeelFoot", KEEL[:2], "hull")
    for face in range(8):
        stretch(s, KEEL, storey, KEEL_BOTTOM, KEEL_BOTTOM + 1.4, face, 0.0, 1.0, "warn", 0.1)
        if not far:
            stretch(s, KEEL, storey, KEEL_BOTTOM + 2.8, KEEL_BOTTOM + 4.6, face, 0.1, 0.9, "window", 0.06)
    for side in (-1.0, 1.0):
        outline = ((20.0, -29.5), (36.0, -29.5), (33.0, -32.5), (14.0, -48.0), (10.5, -48.0))
        prism(s, "KeelFin", [(side * x, y, TOWER_Z - 1.4) for x, y in outline], (0.0, 0.0, 2.8), "hull")
        if not far:
            s.between("KeelEdge", (side * 33.0, -32.5, TOWER_Z), (side * 14.0, -48.0, TOWER_Z), 0.9, "warn")
    if far:
        return
    for a, b in zip(KEEL[2:5], KEEL[3:5]):
        low, high = storey(*a), storey(*b)
        for face in (1, 3, 5, 7):
            s.between("Rib", lerp(low[face], low[face + 1 - 8], 0.5), lerp(high[face], high[face + 1 - 8], 0.5),
                      0.9, "warn")
    for face in (0, 4):
        for u in (0.3, 0.64):
            stretch(s, KEEL, storey, -50.0, -43.0, face, u, u + 0.06, "window", 0.06)


def gloves(s):
    """Fairings that let the quay wings grow out of the keep."""
    for quay in QUAYS:
        x0, h0, f0, r0 = glove_section(quay, 0.0)
        x1, h1, f1, r1 = glove_section(quay, GLOVE)
        vertices = [(x0, -h0, f0), (x0, h0, f0), (x0, h0, r0), (x0, -h0, r0),
                    (x1, -h1, f1), (x1, h1, f1), (x1, h1, r1), (x1, -h1, r1)]
        faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 4, 7, 3), (1, 2, 6, 5), (0, 1, 5, 4), (3, 7, 6, 2)]
        if x1 < x0:
            faces = [face[::-1] for face in faces]
        s.mesh("Glove", vertices, faces, "accent")
        if s.lod != "LOD2":
            for up in (-1.0, 1.0):
                s.between("GloveEdge", (x0, up * (h0 - 0.4), f0 + 0.4), (x1, up * h1, f1 + 0.4), 0.7, "warn")


def gate_control(s):
    """Jumpgate control: a glazed dome on the back of the bow."""
    far = s.lod == "LOD2"
    z = -60.0
    s.cyl("GateDrum", (0.0, 31.0, z), 10.0, 4.0, "second", axis="Y", segments=12)
    s.cyl("GateDome", (0.0, 39.0, z), 7.6, 4.6, "warn", axis="Y", segments=12, radius_top=1.6)
    s.cyl("GateGlass", (0.0, 34.9, z), 8.8, 3.8, "glass", axis="Y", segments=12, radius_top=7.6)
    if far:
        return
    s.cyl("GateRim", (0.0, 36.9, z), 8.1, 0.5, "warn", axis="Y", segments=12)
    s.between("GateMast", (0.0, 41.0, z), (0.0, 42.6, z), 0.4, "warn")
    s.box("GateLamp", (0.0, 43.0, z), (1.4, 1.4, 1.4), "engine")


def honour(s):
    """Gold bands and pennants on the two quays."""
    far = s.lod == "LOD2"
    for quay in QUAYS:
        sign, y, z = common.quay_sign(quay), quay["y"], quay["z"]
        for offset in (46.0, 108.0, 170.0):
            x = quay["x0"] + sign * offset
            for up in (1.0, -1.0):
                def at(x, share):
                    half, front = common.quay_section(quay, x)
                    return (x, y + up * (half + 0.05), front + (z - front) * share)

                corners = [at(x, 0.22), at(x + sign * 4.0, 0.22), at(x + sign * 4.0, 0.92), at(x, 0.92)]
                if normal(corners)[1] * up < 0:
                    corners = corners[::-1]
                s.quad("HonourBand", corners, "warn")
        x, mast = quay["x1"] - sign * 2.0, z - 5.0
        s.between("PennantMast", (x, -15.0, mast), (x, 17.0, mast), 0.7, "warn")
        flag = [(y0, z0) for z0, y0 in ((mast - 0.5, 16.0), (mast - 11.0, 14.5), (mast - 7.5, 11.5),
                                        (mast - 11.0, 8.5), (mast - 0.5, 7.0))]
        prism(s, "Pennant", [(x - 0.25, fy, fz) for fy, fz in flag], (0.5, 0.0, 0.0), "accent")
        if not far:
            s.box("PennantStripe", (x, 11.5, mast - 4.0), (0.8, 1.2, 6.0), "warn")
            for y_lamp in (-15.8, 17.8):
                s.box("TipLamp", (x, y_lamp, mast), (1.8, 1.6, 1.8), "window")


def upright(s, *parts):
    """Build `parts` so that the taper leaves their heights alone: it would tip
    the decks of the towers aft and leave crown gun, keel gun and their emitters
    in the air.  The towers still lean back; the fins stay on the tapering keep."""
    import bpy

    before = common._objects(s)
    for part in parts:
        part(s)
    tapered = common.point_map(LAYOUT)
    level = common.point_map(dict(LAYOUT, taper=0.0))

    def raised(point):
        x, y, z = point
        step = math.copysign(10.0, y)  # the taper is linear out here
        low, high = tapered(point)[1], tapered((x, y + step, z))[1]
        return (x, y + step * (level(point)[1] - low) / (high - low), z)

    bpy.context.view_layer.update()
    common._warp({obj for obj in common._objects(s) - before if not obj.name.split("__")[-1].startswith("Fin")},
                 raised)


def body(s):
    gild(s)
    keep(s)
    bow(s)
    housing(s)
    upright(s, tower, keel)
    gloves(s)
    gate_control(s)
    honour(s)


def build(s):
    s.paint.update(hull="#5C6069", second="#3B404B", warn="#D7A63A")
    common.assemble(s, LAYOUT, body)
