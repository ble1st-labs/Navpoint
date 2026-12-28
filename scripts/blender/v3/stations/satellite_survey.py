"""Vermessungssatellit (docs/station-design.md §9): a small unmanned telescope.

An octagonal barrel with one large lens looks forward (-Z); four sensor arms in
an X carry probe heads that reach ahead beside it, and a round solar collar sits
at the rear.  No turrets, bays, arms, container slots or projectors.
"""
import math

from stations import common

ACCENT = "#3FB8A0"

# Arm tips as (x, y) signs; the span is 18 wide and about 13 high.
CORNERS = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
TIP_X, TIP_Y, TIP_Z = 7.9, 5.7, -2.6

LAYOUT = {
    "hull": [((-4.3, -4.3, -7.4), (4.3, 4.3, 5.8))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    _telescope(s)
    _bus(s)
    for index, (sx, sy) in enumerate(CORNERS):
        _sensor_arm(s, index, sx, sy)


def _telescope(s):
    s.cyl("Barrel", (0.0, 0.0, -2.9), 3.7, 6.6, "hull", segments=8)
    s.cyl("BarrelBand", (0.0, 0.0, -1.2), 3.95, 0.7, "second", segments=8)
    s.cyl("LensBezel", (0.0, 0.0, -6.15), 4.25, 0.9, "accent", segments=12)
    # Stacked discs, each a little further forward, read as a curved lens.
    s.cyl("LensSeat", (0.0, 0.0, -6.68), 3.55, 0.24, "dark", segments=12)
    s.cyl("LensOuter", (0.0, 0.0, -6.87), 3.05, 0.2, "glass", segments=12)
    s.cyl("LensInner", (0.0, 0.0, -7.03), 2.05, 0.2, "canopy", segments=12)
    s.cyl("LensCore", (0.0, 0.0, -7.18), 0.95, 0.18, "dark", segments=12)
    if s.lod == "LOD2":
        return
    s.box("LensGlint", (0.95, 1.05, -7.18), (0.75, 0.4, 0.12), "engine")
    _hood(s)


def _hood(s):
    """Short sun hood: eight petals round the lens, the upper ones longer."""
    from mathutils import Matrix
    for i in range(8):
        angle = i * math.tau / 8
        x, y = math.cos(angle) * 4.2, math.sin(angle) * 4.2
        length = 1.6 if y > 0.1 else 1.0
        s.box("HoodPetal", (x, y, -6.4 - length / 2), (0.3, 2.3, length), "second",
              rotation=Matrix.Rotation(angle, 4, "Z"))


def _bus(s):
    s.box("Bus", (0.0, 0.0, 2.05), (5.6, 5.6, 3.7), "second")
    s.cyl("Collar", (0.0, 0.0, 4.1), 5.3, 0.5, "dark", segments=8)
    s.cyl("CollarCells", (0.0, 0.0, 4.42), 4.9, 0.16, "glass", segments=8)
    s.cyl("CollarHub", (0.0, 0.0, 4.95), 2.0, 1.0, "hull", segments=8)
    s.cyl("Thruster", (0.0, 0.0, 6.0), 1.0, 1.1, "dark", segments=8, radius_top=1.35)
    s.cyl("ThrusterGlow", (0.0, 0.0, 6.59), 0.8, 0.12, "engine", segments=8)
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        s.box("BusFoil", (side * 2.88, 0.0, 1.9), (0.2, 3.4, 2.8), "warn")
        s.box("BusFoil", (0.0, side * 2.88, 1.9), (3.4, 0.2, 2.8), "warn")
    if s.lod == "LOD0":
        # Spokes between the solar cells, and the data downlink.
        for i in range(4):
            angle = math.pi / 8 + i * math.pi / 2
            c, d = math.cos(angle), math.sin(angle)
            s.between("CellSpoke", (c * 2.0, d * 2.0, 4.56), (c * 4.8, d * 4.8, 4.56), 0.09, "second")
        s.between("Whip", (0.0, 2.7, 2.6), (0.0, 6.4, 4.0), 0.1, "second")
        s.box("WhipTip", (0.0, 6.5, 4.04), (0.35, 0.35, 0.35), "window")
        for side in (-1, 1):
            s.box("StarTracker", (side * 1.7, 3.3, 0.9), (0.9, 0.7, 1.1), "dark")


def _sensor_arm(s, index, sx, sy):
    root = (sx * 2.5, sy * 2.5, 2.0)
    elbow = (sx * TIP_X, sy * TIP_Y, 1.0)
    head = (sx * TIP_X, sy * TIP_Y, TIP_Z)
    s.between("Boom", root, elbow, 0.34, "hull")
    s.between("Probe", elbow, head, 0.22, "second")
    s.box("Elbow", elbow, (0.95, 0.95, 0.95), "accent")
    x, y, z = head
    # Upper pair: round receivers; lower pair: square imaging pods.
    if sy > 0:
        s.cyl("SensorDish", (x, y, z - 0.35), 0.55, 0.8, "second", segments=8)
        s.cyl("SensorMouth", (x, y, z - 0.95), 1.15, 0.42, "accent", segments=8, radius_top=0.6)
        s.cyl("SensorEye", (x, y, z - 1.2), 0.55, 0.12, "engine", segments=8)
    else:
        s.box("SensorPod", (x, y, z - 0.6), (1.5, 1.5, 1.8), "hull")
        s.box("SensorFace", (x, y, z - 1.58), (1.15, 1.15, 0.18), "dark")
        s.box("SensorEye", (x, y, z - 1.72), (0.55, 0.55, 0.12), "engine")
    if s.lod == "LOD0":
        s.between("Brace", (sx * 2.5, sy * 2.5, 0.4),
                  tuple(a + (b - a) * 0.6 for a, b in zip(root, elbow)), 0.14, "dark")
        for t in (-0.9, -2.1):
            s.box("ProbeRing", (x, y, 1.0 + t), (0.65, 0.65, 0.22), "dark")
