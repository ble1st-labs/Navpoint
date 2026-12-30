"""Raffinerie (docs/station-design.md §3 D und §11): ein Werk für Erz und Gas.

Ein einziger kantiger Rumpf mit dem Schlund im Bug, drei Schmelzöfen als
Rückgrat mit den Schornsteinen daneben, Gaskugeln eng unter dem Kiel, zwei
Erzkais übereinander auf -X, der Gaskai auf +X und die Frachtgabel unter dem
Heck (Erz links in Kippzellen, Gas rechts in Zapfzellen)."""
import math

from stations import common

ACCENT = "#C9A227"

FACE = -80.0
QUAY_Z = 14.0
STERN = 74.0  # back of the freight cells
TERMINAL_Y = -46.0

ORE_LOW = {"x0": -46.0, "x1": -260.0, "y": 0.0, "z": QUAY_Z, "chord": 52.0, "tip": 18.0, "thick": 4.5}
ORE_HIGH = {"x0": -22.0, "x1": -222.0, "y": 62.0, "z": QUAY_Z, "chord": 52.0, "tip": 18.0, "thick": 4.5}
GAS = {"x0": 46.0, "x1": 266.0, "y": 0.0, "z": QUAY_Z, "chord": 52.0, "tip": 18.0, "thick": 4.5}

# (z, half width, bottom, top, chamfer) of the one-piece core and of the block
# that carries the freight cells under its stern.
CORE = ((FACE + 1.0, 52.5, -18.0, 20.0, 8.0), (-64.0, 54.0, -26.0, 29.0, 12.0), (-36.0, 53.0, -28.0, 31.0, 12.0),
        (-2.0, 47.0, -28.0, 31.0, 12.0), (32.0, 42.0, -28.0, 27.0, 11.0), (56.0, 37.0, -28.0, 22.0, 10.0),
        (STERN, 33.0, -28.0, 15.0, 9.0))
TRANSOM = ((16.0, 28.0, -34.0, -25.0, 3.0), (44.0, 50.0, -64.0, -27.0, 11.0), (STERN, 50.0, -64.0, -27.0, 11.0))
# (z, half width, bottom, top, chamfer, centre x) of the ore tower that carries
# the upper quay. Its back stops short of the quay edge: it leans aft with its
# height and must not reach into the berth behind the upper quay.
TOWER_BACK = 3.0
TOWER = ((-52.0, 5.0, 24.0, 36.0, 2.0, -20.0), (-34.0, 10.0, 24.0, 69.0, 4.5, -20.0),
         (-1.0, 10.0, 24.0, 69.0, 4.5, -20.0), (TOWER_BACK, 8.0, 26.0, 66.0, 3.5, -20.0))

FURNACE_X, FURNACES = 4.0, (-44.0, -10.0, 24.0)
CHIMNEY_X, CHIMNEYS = 27.0, ((-27.0, 104.0), (7.0, 92.0), (41.0, 80.0))
# Two tight rows of spheres under the keel, one on each side of its fin.
TANK_X, TANK_Y, TANK_R, TANKS = 16.3, -33.0, 15.5, (-39.0, -7.0, 25.0)

# (position, facing, depth of the sponson under it; 0 = flat surface)
MOUNTS = (
    ((34.0, 15.0, FACE + 0.8), (0, 0, -1), 0.0), ((-34.0, 15.0, FACE + 0.8), (0, 0, -1), 0.0),
    ((35.0, 30.8, -56.0), (0, 1, 0), 4.0), ((-35.0, 30.8, -56.0), (0, 1, 0), 4.0),
    ((-20.0, 69.2, -4.0), (0, 1, 0), 0.0), ((0.0, 22.2, 62.0), (0, 1, 0), 6.0),
    ((57.2, 13.0, -54.0), (1, 0, 0), 4.0), ((-57.2, 13.0, -54.0), (-1, 0, 0), 4.0),
    ((43.2, 6.0, 46.0), (1, 0, 0), 4.5), ((-43.2, 6.0, 46.0), (-1, 0, 0), 4.5),
    ((0.0, -29.4, -58.0), (0, -1, 0), 4.0),
    ((32.0, -64.2, 52.0), (0, -1, 0), 0.0), ((-32.0, -64.2, 52.0), (0, -1, 0), 0.0),
    ((20.0, 2.0, STERN + 0.2), (0, 0, 1), 0.0), ((-20.0, 2.0, STERN + 0.2), (0, 0, 1), 0.0),
)
PAD = 3.2  # half width of a sponson's hit box


def pad_box(position, facing, depth):
    axis = next(i for i in range(3) if facing[i])
    low, high = [p - PAD for p in position], [p + PAD for p in position]
    ends = sorted((position[axis] - facing[axis] * 0.2, position[axis] - facing[axis] * (0.2 + depth)))
    low[axis], high[axis] = ends
    return tuple(round(v, 3) for v in low), tuple(round(v, 3) for v in high)


def stacked(low, high, axis, cuts):
    """A hit box cut into pieces at `cuts` along an axis: the streamlining moves
    each piece on its own, so short pieces stay close to the hull."""
    edges = [low[axis], *cuts, high[axis]]
    return [(tuple(a if i == axis else v for i, v in enumerate(low)),
             tuple(b if i == axis else v for i, v in enumerate(high)))
            for a, b in zip(edges, edges[1:])]


def mirrored(low, high):
    """A hit box and its twin on the other side."""
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


HULL = [
    # Bow above, below and beside the gate block.
    *stacked((-44.0, 10.0, -79.0), (44.0, 22.0, -64.0), 1, (14.5,)),
    ((-44.0, -21.0, -79.0), (44.0, -10.0, -64.0)),
    *mirrored((51.0, -12.0, -79.0), (53.0, 14.0, -64.0)),
    ((-43.0, 10.0, -64.0), (43.0, 29.5, -36.0)), ((-43.0, -27.0, -64.0), (43.0, -10.0, -36.0)),
    *mirrored((43.0, 10.0, -64.0), (49.0, 22.0, -36.0)),
    *mirrored((43.0, -20.0, -64.0), (49.0, -10.0, -36.0)),
    *mirrored((51.0, -14.0, -64.0), (53.5, 17.0, -36.0)),
    ((-28.0, 22.0, -73.0), (28.0, 31.0, -56.0)),  # brow
    # Body, stepped with the taper and the chamfers.
    ((-50.0, -16.0, -36.0), (50.0, 19.0, -2.0)), ((-39.0, -28.0, -36.0), (39.0, 31.0, -2.0)),
    ((-45.0, -16.0, -2.0), (45.0, 19.0, 32.0)), ((-34.0, -28.0, -2.0), (34.0, 30.0, 32.0)),
    ((-40.0, -17.0, 32.0), (40.0, 15.0, 56.0)), ((-30.0, -28.0, 32.0), (30.0, 25.0, 56.0)),
    ((-35.0, -19.0, 56.0), (35.0, 8.0, STERN)), ((-26.0, -28.0, 56.0), (26.0, 18.0, STERN)),
    # Block under the stern.
    ((-37.0, -48.0, 30.0), (37.0, -28.0, 44.0)),
    ((-50.0, -53.0, 44.0), (50.0, -38.0, STERN)), *stacked((-40.0, -64.0, 44.0), (40.0, -27.0, STERN), 2, (51.5,)),
    # Roots of the lower quays.
    *mirrored((46.0, -8.0, -40.0), (52.0, 8.0, QUAY_Z)),
    # Ore tower, furnaces, chimneys.
    *stacked((-30.0, 30.0, -36.0), (-10.0, 69.0, TOWER_BACK), 1, (50.0,)),
    ((-27.0, 29.0, -48.0), (-13.0, 46.0, -36.0)),
    *[((FURNACE_X - 13.0, 30.0, z - 13.0), (FURNACE_X + 13.0, 50.0, z + 13.0)) for z in FURNACES],
    *[box for z, top in CHIMNEYS
      for box in stacked((CHIMNEY_X - 5.4, 28.0, z - 5.4), (CHIMNEY_X + 5.4, top, z + 5.4), 1, (51.0, 73.0))],
    # Gas tanks, ore hopper, compressors.
    *[box for z in TANKS for box in mirrored((TANK_X - 12.5, TANK_Y - 13.0, z - 12.5),
                                             (TANK_X + 12.5, -28.0, z + 12.5))],
    ((-31.0, 19.0, 43.0), (-7.0, 28.0, 67.0)), ((10.0, 19.0, 44.0), (35.0, 26.0, 70.0)),
    *[pad_box(at, facing, depth) for at, facing, depth in MOUNTS if depth],
]

LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 4,
    "quays": [ORE_LOW, ORE_HIGH, GAS],
    "terminal": {"at": (0.0, TERMINAL_Y, STERN + common.CELL_DEPTH), "field": "large",
                 "cells": common.cell_grid(-24.0, TERMINAL_Y, 3, 2, "tipper")
                          + common.cell_grid(24.0, TERMINAL_Y, 3, 2, "tap"),
                 "emitters": 4},
    "turrets": [
        common.quay_turret(ORE_HIGH, "S"),
        common.quay_turret(ORE_LOW, "S", below=True),
        common.quay_turret(GAS, "S"),
        common.quay_turret(GAS, "S", below=True),
        ("M", -20.0, 69.3, -23.0),
        ("M", 0.0, -64.3, 59.0),
    ],
    "projectors": [(*at, facing) for at, facing, _ in MOUNTS],
    "hull": HULL,
}


def build(s):
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def at_z(sections, z):
    """(half width, bottom, top, chamfer) of a loft at z."""
    for a, b in zip(sections, sections[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))
    return sections[0][1:5] if z < sections[0][0] else sections[-1][1:5]


def spans(sections, z0, z1):
    """z0..z1 split at the sections, so that a decal lies flat on each piece."""
    cuts = [z0] + [c[0] for c in sections if z0 < c[0] < z1] + [z1]
    return list(zip(cuts, cuts[1:]))


def flank(s, sections, z0, z1, y0, y1, paint, name="Stripe"):
    """A band on both vertical flanks of a loft, following its taper."""
    for a, b in spans(sections, z0, z1):
        xa, xb = at_z(sections, a)[0] + 0.05, at_z(sections, b)[0] + 0.05
        s.quad(name, [(xb, y0, b), (xa, y0, a), (xa, y1, a), (xb, y1, b)], paint)
        s.quad(name, [(-xa, y0, a), (-xb, y0, b), (-xb, y1, b), (-xa, y1, a)], paint)


def deck(s, sections, x0, x1, z0, z1, paint, up=1, name="Plate", lift=0.06):
    """A strip on the top (up=1) or bottom (up=-1) of a loft."""
    for a, b in spans(sections, z0, z1):
        ya, yb = (at_z(sections, z)[2 if up > 0 else 1] + up * lift for z in (a, b))
        corners = [(x0, ya, a), (x0, yb, b), (x1, yb, b), (x1, ya, a)]
        s.quad(name, corners if up > 0 else corners[::-1], paint)


def sphere(s, x, y, z, radius, paint):
    """A ball from stacked cone slices."""
    angles = {"LOD0": (-90, -58, -28, 0, 35, 90), "LOD1": (-90, -40, 0, 45, 90), "LOD2": (-90, -35, 20, 90)}[s.lod]
    for low, high in zip(angles, angles[1:]):
        r0, r1 = (max(radius * math.cos(math.radians(a)), radius * 0.22) for a in (low, high))
        y0, y1 = (y + radius * math.sin(math.radians(a)) for a in (low, high))
        s.cyl("Tank", (x, (y0 + y1) / 2, z), r0, y1 - y0, paint, axis="Y", segments=12, radius_top=r1)


def pipe(s, points, radius, paint):
    for a, b in zip(points, points[1:]):
        s.between("Pipe", a, b, radius, paint)
    if s.lod == "LOD0":
        for point in points[1:-1]:
            s.box("Elbow", point, (radius * 2.3,) * 3, "dark")


# ------------------------------------------------------------------------- body
def body(s):
    s.paint["steel"] = "#868F98"
    s.paint["soot"] = "#39414A"
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    hulls(s, fine)
    skin(s, detail, fine)
    bow(s, detail, fine)
    furnaces(s, detail, fine)
    chimneys(s, detail, fine)
    tanks(s, detail, fine)
    keel(s, detail, fine)
    ore_side(s, detail, fine)
    gas_side(s, detail, fine)
    stern(s, detail, fine)
    sponsons(s, fine)


def hulls(s, fine):
    core = CORE if fine else tuple(CORE[i] for i in (0, 1, 3, 4, 6))
    hull = s.loft("Core", core, "second")
    common.carve_gate(s, LAYOUT, hull)
    s.loft("SternBlock", TRANSOM, "second")
    tower = TOWER if fine else (TOWER[0], TOWER[1], TOWER[3])
    s.loft("OreTower", tower, "steel")
    for side in (-1.0, 1.0):
        x = side * 46.0
        s.loft("QuayRoot", ((-48.0, 3.5, -5.0, 5.0, 1.5, x), (-30.0, 6.0, -9.0, 9.0, 3.0, x),
                            (8.0, 6.0, -8.0, 8.0, 3.0, x), (QUAY_Z, 4.5, -6.0, 6.0, 2.0, x)), "soot")
    # Collar of the upper quay on the tower.
    s.loft("UpperRoot", ((-42.0, 3.0, 58.0, 66.0, 1.5, -28.0), (-28.0, 5.0, 55.0, 69.0, 2.5, -28.0),
                         (-1.0, 5.0, 55.0, 69.0, 2.5, -28.0), (TOWER_BACK, 4.0, 57.0, 67.0, 2.0, -28.0)), "soot")


def skin(s, detail, fine):
    # Two narrow light bands and one accent line along the flanks.
    flank(s, CORE, -64.0, STERN - 2.0, 11.0, 12.6, "accent")
    if not fine:
        flank(s, CORE, -58.0, -40.0, -13.0, -11.6, "window", "Slit")
        flank(s, CORE, 34.0, 68.0, -13.0, -11.6, "window", "Slit")
        return
    z = -60.0
    while z < 66.0:
        flank(s, CORE, z, z + 5.0, -12.6, -11.8, "window", "Slit")
        z += 11.0 if detail else 22.0
    flank(s, CORE, -48.0, -26.0, 15.4, 16.1, "window", "Slit")
    flank(s, CORE, 38.0, 52.0, 9.0, 9.7, "window", "Slit")
    # Armour plates on the back and the belly, outboard of the works.
    for z0, z1 in ((-62.0, -39.0), (-33.0, -5.0), (1.0, 29.0)):
        half, _, _, chamfer = at_z(CORE, z1)  # the narrow end of the plate
        edge = min(half - chamfer, 40.0)
        for side in (-1.0, 1.0):
            x0, x1 = sorted((side * (edge - 5.0), side * edge))
            deck(s, CORE, x0, x1, z0, z1, "soot")
            deck(s, CORE, x0, x1, z0, z1, "dark", up=-1)
    if detail:
        for z in range(-56, 68, 12):
            for side in (-1.0, 1.0):
                hx = at_z(CORE, z)[0]
                s.box("Rib", (side * (hx - 0.4), -1.0, float(z)), (1.6, 17.0, 1.4), "soot")


def bow(s, detail, fine):
    # Brow over the gate, flush with its face.
    s.loft("Brow", ((FACE + 0.6, 26.0, 16.0, 22.0, 2.0), (-68.0, 34.0, 20.0, 31.0, 4.0),
                    (-58.0, 24.0, 25.0, 33.5, 3.0)), "soot")
    front = FACE + 0.96
    common.decal(s, "BowLine", (0.0, -15.5, front), (84.0, 1.2, 0.0), (0, 0, -1), "accent")
    if not fine:
        common.decal(s, "BowSlit", (0.0, 13.2, front), (40.0, 1.0, 0.0), (0, 0, -1), "window")
        return
    for side in (-1.0, 1.0):
        common.decal(s, "BowSlit", (side * 15.0, 13.2, front), (18.0, 0.8, 0.0), (0, 0, -1), "window")
        common.decal(s, "BowSlit", (side * 24.0, -12.6, front), (14.0, 0.8, 0.0), (0, 0, -1), "window")
        common.decal(s, "BowMark", (side * 44.0, 14.5, front), (5.0, 1.8, 0.0), (0, 0, -1), "warn")
        deck(s, CORE, *sorted((side * 37.0, side * 44.0)), -77.0, -66.0, "accent", lift=0.08)
    if detail:
        for side in (-1.0, 1.0):
            for x in (35.0, 41.0):
                common.decal(s, "BowVent", (side * x, -13.0, front), (3.6, 1.0, 0.0), (0, 0, -1), "dark")
            s.box("BrowLamp", (side * 24.0, 19.0, FACE + 0.9), (2.2, 1.2, 0.8), "engine")


def furnaces(s, detail, fine):
    x = FURNACE_X
    for z in FURNACES:
        if not fine:
            s.cyl("Furnace", (x, 38.0, z), 15.5, 20.0, "soot", axis="Y", segments=6, radius_top=10.5)
            s.cyl("Throat", (x, 48.7, z), 8.0, 1.4, "window", axis="Y", segments=6)
            continue
        s.cyl("FurnaceFoot", (x, 30.5, z), 16.4, 7.0, "soot", axis="Y", segments=12, radius_top=15.0)
        s.cyl("FurnaceGlow", (x, 34.7, z), 14.7, 1.4, "window", axis="Y", segments=12)
        s.cyl("FurnaceShell", (x, 41.4, z), 14.4, 12.0, "steel", axis="Y", segments=12, radius_top=11.0)
        s.cyl("FurnaceCrown", (x, 48.3, z), 11.9, 1.8, "accent", axis="Y", segments=12)
        s.cyl("FurnaceRim", (x, 49.9, z), 10.0, 1.4, "dark", axis="Y", segments=12)
        s.cyl("Throat", (x, 50.75, z), 7.4, 0.3, "window", axis="Y", segments=12)
        # Tap mouth on the gas side.
        s.box("TapFrame", (x + 15.4, 31.8, z), (1.8, 5.4, 8.0), "dark")
        common.decal(s, "TapGlow", (x + 16.33, 31.6, z), (0.0, 3.0, 5.6), (1, 0, 0), "window")
        if detail:
            for k in range(6):
                angle = math.pi / 6 + k * math.pi / 3
                c, n = math.cos(angle), math.sin(angle)
                s.between("FurnaceRib", (x + 14.9 * c, 34.0, z + 14.9 * n), (x + 11.5 * c, 48.0, z + 11.5 * n),
                          0.8, "dark")
            s.box("ThroatBar", (x, 51.0, z), (14.6, 0.5, 1.0), "dark")
            s.box("ThroatBar", (x, 51.0, z), (1.0, 0.5, 14.6), "dark")
            s.box("TapLip", (x + 16.2, 28.9, z), (2.4, 0.8, 6.4), "ore")


def chimneys(s, detail, fine):
    x, base = CHIMNEY_X, 22.0
    for (z, top), furnace in zip(CHIMNEYS, FURNACES):
        height = top - base
        s.cyl("Stack", (x, base + height / 2, z), 6.4, height, "steel", axis="Y", segments=10, radius_top=4.4)
        s.cyl("StackGlow", (x, top + 0.55, z), 3.9, 0.5, "window", axis="Y", segments=10)
        if not fine:
            s.cyl("StackBand", (x, base + height * 0.82, z), 5.3, 3.0, "accent", axis="Y", segments=6)
            continue
        s.cyl("StackFoot", (x, 30.0, z), 8.0, 8.0, "soot", axis="Y", segments=10, radius_top=6.8)
        s.cyl("StackLip", (x, top - 0.7, z), 5.6, 2.0, "dark", axis="Y", segments=10)
        for level in (0.6, 0.86):
            s.cyl("StackBand", (x, base + height * level, z), 6.9 - 2.0 * level, 2.4, "accent",
                  axis="Y", segments=10)
        pipe(s, [(FURNACE_X + 10.0, 43.0, furnace), (x, 43.0, z)], 2.6, "soot")
        if detail:
            s.between("Ladder", (x + 6.8, 34.0, z), (x + 4.9, top - 2.0, z), 0.3, "dark")
            s.box("StackLamp", (x, top - 3.4, z - 4.9), (0.9, 0.9, 0.9), "engine")
            s.cyl("StackRing", (x, base + height * 0.35, z), 6.3, 0.8, "dark", axis="Y", segments=10)


def tanks(s, detail, fine):
    for side in (-1.0, 1.0):
        x = side * TANK_X
        for z in TANKS:
            sphere(s, x, TANK_Y, z, TANK_R, "hull")
            if not fine:
                continue
            # Collar where the ball sits in the keel, a belt below it, the valve.
            s.cyl("TankSeat", (x, -28.6, z), TANK_R + 0.4, 2.4, "soot", axis="Y", segments=12)
            s.cyl("TankBelt", (x, TANK_Y - 5.0, z), 15.0, 2.4, "accent", axis="Y", segments=12)
            s.cyl("TankValve", (x, TANK_Y - 16.0, z), 3.0, 2.2, "dark", axis="Y", segments=8)
            if detail:
                s.box("TankLamp", (x, TANK_Y - 17.4, z), (1.2, 0.8, 1.2), "engine")


def keel(s, detail, fine):
    s.loft("Keel", ((-52.0, 1.5, -30.0, -25.0, 0.5), (-38.0, 2.5, -45.0, -25.0, 1.0),
                    (25.0, 2.5, -45.0, -25.0, 1.0), (34.0, 2.0, -45.0, -27.0, 0.8)), "soot")
    if not fine:
        return
    for side in (-1.0, 1.0):
        pipe(s, [(side * 3.0, -45.0, -39.0), (side * 3.0, -45.0, 25.0), (side * 10.0, -45.0, 36.0),
                 (side * 10.0, -45.0, 46.0)], 1.7, "accent" if side > 0 else "ore")
        for z in TANKS:
            s.between("TankFeed", (side * 3.0, -45.0, z), (side * 9.0, -41.0, z), 1.6, "steel")
    if detail:
        for z in (-23.0, -15.0, 1.0, 9.0):
            s.box("KeelClamp", (0.0, -45.0, z), (10.2, 3.8, 2.0), "dark")


def ore_side(s, detail, fine):
    # Open hopper on the stern, its conveyor climbs into the tower.
    x, z = -19.0, 55.0
    if not fine:
        s.box("Hopper", (x, 22.0, z), (24.0, 9.0, 24.0), "soot")
        s.cyl("OreHeap", (x, 28.0, z), 9.0, 3.0, "ore", axis="Y", segments=6, radius_top=3.0)
        s.between("Conveyor", (-16.0, 25.0, 50.0), (-16.0, 60.0, 1.0), 3.0, "dark")
    else:
        for side in (-1.0, 1.0):
            s.box("HopperWall", (x + side * 11.2, 21.5, z), (1.6, 11.0, 24.0), "soot")
            s.box("HopperWall", (x, 21.5, z + side * 11.2), (20.8, 11.0, 1.6), "soot")
            s.box("HopperRim", (x + side * 11.2, 27.4, z), (2.2, 0.8, 24.6), "accent")
            s.box("HopperRim", (x, 27.4, z + side * 11.2), (20.2, 0.8, 2.2), "accent")
        s.box("HopperBed", (x, 23.0, z), (21.0, 1.0, 21.0), "dark")
        for dx, dz, radius, rise in ((-4.5, -4.0, 6.0, 5.0), (4.0, -2.0, 5.0, 3.6), (-1.0, 5.0, 6.4, 4.2)):
            s.cyl("OreHeap", (x + dx, 23.4 + rise / 2, z + dz), radius, rise, "ore", axis="Y", segments=7,
                  radius_top=1.2)
        s.between("Conveyor", (-16.0, 26.0, 50.0), (-16.0, 61.0, 1.0), 3.0, "dark")
        s.between("ConveyorBelt", (-16.0, 29.0, 50.0), (-16.0, 64.0, 1.0), 1.1, "ore")
        s.between("ConveyorLeg", (-16.0, 24.0, 30.0), (-16.0, 41.0, 30.0), 1.2, "steel")
    # Tower: accent band and narrow light slits towards the ore quays.
    for y, paint, height in ((36.0, "accent", 2.0), (44.0, "window", 0.8), (50.0, "window", 0.8)):
        common.decal(s, "TowerBand", (-30.06, y, -16.0), (0.0, height, 30.0), (-1, 0, 0), paint)
    if detail:
        for z in (-28.0, -14.0, 0.0):
            s.box("TowerFin", (-30.4, 42.0, z), (1.4, 20.0, 1.6), "soot")
        for z in (-14.5, -9.0):
            s.box("TowerVent", (-15.0, 69.4, z), (4.0, 0.8, 4.0), "dark")


def gas_side(s, detail, fine):
    # Compressor drums half sunk into the stern.
    for x in (16.5, 29.0):
        s.cyl("Compressor", (x, 20.0, 57.0), 5.6, 26.0, "hull", axis="Z", segments=10)
        if fine:
            for z in (48.0, 57.0, 66.0):
                s.cyl("CompressorBand", (x, 20.0, z), 6.0, 1.6, "accent", axis="Z", segments=10)
            s.cyl("CompressorCap", (x, 20.0, 70.6), 3.4, 1.4, "dark", axis="Z", segments=8)
    if not fine:
        return
    # Risers from the tanks up the flank into the works.
    for z, paint in ((21.0, "accent"), (28.0, "hull")):
        outer = min(at_z(CORE, z)[0] + 0.5, 46.0)  # clear of the gas quay
        pipe(s, [(24.0, -32.0, z), (outer, -22.0, z), (outer, 13.0, z), (36.0, 13.0, z)], 1.7, paint)
    pipe(s, [(22.0, 26.0, 46.0), (22.0, 34.0, 33.0), (14.0, 40.0, 28.0)], 1.8, "steel")
    if detail:
        for z in (-32.0, -20.0, -8.0):
            s.cyl("Scrubber", (40.0, 27.0, z), 3.0, 8.0, "steel", axis="Y", segments=8)
            s.cyl("ScrubberCap", (40.0, 31.6, z), 2.2, 1.2, "accent", axis="Y", segments=8)
        s.between("ScrubberPipe", (40.0, 29.0, -32.0), (40.0, 29.0, -2.0), 0.9, "dark")


def stern(s, detail, fine):
    flank(s, TRANSOM, 46.0, STERN - 2.0, -40.5, -38.8, "accent")
    flank(s, TRANSOM, 50.0, STERN - 6.0, -49.2, -48.4, "window", "Slit")
    back = STERN + 0.03
    common.decal(s, "SternLine", (0.0, -29.2, back), (84.0, 1.2, 0.0), (0, 0, 1), "accent")
    for side in (-1.0, 1.0):
        common.decal(s, "SternSlit", (side * 14.0, 10.0, back), (14.0, 0.8, 0.0), (0, 0, 1), "window")
        common.decal(s, "SternSlit", (side * 26.0, -10.0, back), (8.0, 0.8, 0.0), (0, 0, 1), "window")
        if fine:
            common.decal(s, "SternMark", (side * 48.0, -46.0, back), (3.0, 10.0, 0.0), (0, 0, 1), "warn")
    # Heat exchanger above the cells: a framed grille with the glow of the works.
    common.decal(s, "Grille", (0.0, -10.0, back), (30.0, 26.0, 0.0), (0, 0, 1), "dark")
    for y in (-18.0, -12.0, -6.0, 0.0):
        common.decal(s, "GrilleGlow", (0.0, y, back + 0.03), (26.0, 0.8, 0.0), (0, 0, 1), "window")
    if fine:
        for side in (-1.0, 1.0):
            s.box("GrillePost", (side * 16.0, -10.0, STERN + 0.6), (2.0, 28.0, 1.4), "accent")
        for y in (-23.6, 3.6):
            s.box("GrilleBeam", (0.0, y, STERN + 0.6), (34.0, 1.4, 1.4), "soot")
        for y in (-21.0, -15.0, -9.0, -3.0):
            s.box("GrilleLouvre", (0.0, y, STERN + 0.9), (30.0, 1.0, 2.0), "steel")
    if detail:
        for side in (-1.0, 1.0):
            for x in (8.0, 20.0, 32.0):
                s.box("SternLamp", (side * x, -28.4, STERN + 0.5), (1.6, 0.8, 1.0), "engine")


def sponsons(s, fine):
    names = {(1, 0, 0): "X", (-1, 0, 0): "-X", (0, 1, 0): "Y", (0, -1, 0): "-Y", (0, 0, 1): "Z",
             (0, 0, -1): "-Z"}
    for at, facing, depth in MOUNTS:
        if not depth:
            continue
        centre = tuple(p - f * (0.2 + depth / 2) for p, f in zip(at, facing))
        s.cyl("Sponson", centre, 4.4, depth, "soot", axis=names[facing], segments=8 if fine else 6, radius_top=3.0)
