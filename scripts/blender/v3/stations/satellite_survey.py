"""Vermessungssatellit (docs/station-design.md §9): a small unmanned telescope.

An octagonal barrel with one large lens looks forward (-Z); four sensor arms in
an X carry probe heads that reach ahead beside it, and a round solar collar sits
at the rear.  No gate, quays, terminal or turrets; four tractor emitters in
opposite pairs round the barrel (no three tried reached 95 % coverage).
"""
import math

from stations import common

ACCENT = "#3FB8A0"

# Arm tips as (x, y) signs; the span is 18 wide and about 13 high.
CORNERS = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
TIP_X, TIP_Y, TIP_Z = 7.9, 5.7, -2.6

# Emitters as facings; EMITTER_REACH off the axis, on a socket through the barrel.
EMITTERS = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0)]
EMITTER_REACH, EMITTER_Z = 4.0, -3.5


def _arm_boxes(sx, sy):
    """Hit boxes of one arm: two steps along the boom, the probe, its head."""
    def box(low, high):
        (x0, y0, z0), (x1, y1, z1) = low, high
        return ((min(sx * x0, sx * x1), min(sy * y0, sy * y1), z0),
                (max(sx * x0, sx * x1), max(sy * y0, sy * y1), z1))

    head = (box((6.75, 4.55, -3.9), (9.05, 6.85, -2.55)) if sy > 0
            else box((7.15, 4.95, -4.4), (8.65, 6.45, -2.3)))
    return [box((3.0, 2.6, 0.5), (5.3, 4.5, 2.3)), box((5.3, 3.8, 0.75), (7.4, 5.75, 1.9)),
            box((7.4, 5.2, -2.55), (8.4, 6.2, 1.5)), head]


LAYOUT = {
    "bays": 0,
    "projectors": [(f[0] * EMITTER_REACH, f[1] * EMITTER_REACH, EMITTER_Z, f) for f in EMITTERS],
    "hull": [
        # Bezel and hood, the longer upper petals, the barrel, the bus.
        ((-4.35, -4.35, -7.45), (4.35, 4.35, -5.7)),
        ((-3.9, 0.9, -8.0), (3.9, 4.35, -7.45)),
        ((-3.8, -3.8, -5.7), (3.8, 3.8, 0.3)),
        ((-3.0, -3.0, 0.3), (3.0, 3.0, 3.85)),
        # The octagonal collar, hub and thruster.
        ((-5.1, -1.9, 3.85), (5.1, 1.9, 4.5)),
        ((-1.9, -5.1, 3.85), (1.9, 5.1, 4.5)),
        ((-3.75, -3.75, 3.85), (3.75, 3.75, 4.5)),
        ((-1.7, -1.7, 4.5), (1.7, 1.7, 6.65)),
    ] + [box for sx, sy in CORNERS for box in _arm_boxes(sx, sy)],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    _telescope(s)
    _bus(s)
    for sx, sy in CORNERS:
        _sensor_arm(s, sx, sy)
    for facing in EMITTERS:
        _emitter_socket(s, facing)


def _emitter_socket(s, facing):
    """A short stub that carries an emitter clear of the barrel."""
    inner = 2.5
    centre = [f * (inner + EMITTER_REACH) / 2 for f in facing]
    centre[2] = EMITTER_Z
    s.cyl("EmitterSocket", tuple(centre), 1.9, EMITTER_REACH - inner, "second",
          axis="X" if facing[0] else "Y", segments=8)


def _telescope(s):
    s.cyl("Barrel", (0.0, 0.0, -2.9), 3.7, 6.6, "hull", segments=8)
    s.cyl("LensBezel", (0.0, 0.0, -6.15), 4.25, 0.9, "accent", segments=12)
    if s.lod == "LOD2":
        s.cyl("LensOuter", (0.0, 0.0, -6.85), 3.1, 0.5, "glass", segments=12)
        return
    s.cyl("BarrelBand", (0.0, 0.0, -1.2), 3.95, 0.7, "second", segments=8)
    if s.lod == "LOD1":
        s.cyl("LensOuter", (0.0, 0.0, -6.78), 3.3, 0.38, "glass", segments=12)
        s.cyl("LensInner", (0.0, 0.0, -7.06), 2.05, 0.18, "canopy", segments=12)
        _hood(s, 4, 3.0)
        return
    # Stacked discs, each a little further forward, read as a curved lens.
    s.cyl("LensSeat", (0.0, 0.0, -6.68), 3.55, 0.24, "dark", segments=12)
    s.cyl("LensOuter", (0.0, 0.0, -6.87), 3.05, 0.2, "glass", segments=12)
    s.cyl("LensInner", (0.0, 0.0, -7.03), 2.05, 0.2, "canopy", segments=12)
    s.cyl("LensCore", (0.0, 0.0, -7.18), 0.95, 0.18, "dark", segments=12)
    s.box("LensGlint", (0.95, 1.05, -7.18), (0.75, 0.4, 0.12), "engine")
    _hood(s, 8, 2.3)


def _hood(s, petals, width):
    """Short sun hood: petals round the lens, the upper ones longer."""
    from mathutils import Matrix
    for i in range(petals):
        # Four petals sit on the diagonals, so that the upper pair stays long.
        angle = (i + (0.5 if petals == 4 else 0.0)) * math.tau / petals
        x, y = math.cos(angle) * 4.2, math.sin(angle) * 4.2
        length = 1.6 if y > 0.1 else 1.0
        s.box("HoodPetal", (x, y, -6.4 - length / 2), (0.3, width, length), "second",
              rotation=Matrix.Rotation(angle, 4, "Z"))


def _bus(s):
    far = s.lod == "LOD2"
    # From afar the foil is the colour of the whole bus.
    s.box("Bus", (0.0, 0.0, 2.05), (5.8, 5.8, 3.7) if far else (5.6, 5.6, 3.7), "warn" if far else "second")
    s.cyl("Collar", (0.0, 0.0, 4.1), 5.3, 0.5, "dark", segments=8)
    s.cyl("CollarCells", (0.0, 0.0, 4.42), 4.9, 0.16, "glass", segments=8)
    if far:
        s.cyl("Thruster", (0.0, 0.0, 5.55), 1.9, 2.2, "hull", segments=8, radius_top=1.2)
        common.decal(s, "ThrusterGlow", (0.0, 0.0, 6.67), (1.6, 1.6, 0.0), (0, 0, 1), "engine")
        return
    s.cyl("CollarHub", (0.0, 0.0, 4.95), 2.0, 1.0, "hull", segments=8)
    s.cyl("Thruster", (0.0, 0.0, 6.0), 1.0, 1.1, "dark", segments=8, radius_top=1.35)
    s.cyl("ThrusterGlow", (0.0, 0.0, 6.59), 0.8, 0.12, "engine", segments=8)
    for side in (-1, 1):
        s.box("BusFoil", (side * 2.88, 0.0, 1.9), (0.2, 3.4, 2.8), "warn")
        s.box("BusFoil", (0.0, side * 2.88, 1.9), (3.4, 0.2, 2.8), "warn")
    # The data downlink.
    s.between("Whip", (0.0, 2.7, 2.6), (0.0, 6.4, 4.0), 0.1, "second")
    s.box("WhipTip", (0.0, 6.5, 4.04), (0.35, 0.35, 0.35), "window")
    if s.lod != "LOD0":
        return
    # Spokes between the solar cells.
    for i in range(4):
        angle = math.pi / 8 + i * math.pi / 2
        c, d = math.cos(angle), math.sin(angle)
        s.between("CellSpoke", (c * 2.0, d * 2.0, 4.56), (c * 4.8, d * 4.8, 4.56), 0.09, "second")
    for side in (-1, 1):
        s.box("StarTracker", (side * 1.7, 3.3, 0.9), (0.9, 0.7, 1.1), "dark")


def _sensor_arm(s, sx, sy):
    root = (sx * 2.5, sy * 2.5, 2.0)
    elbow = (sx * TIP_X, sy * TIP_Y, 1.0)
    head = (sx * TIP_X, sy * TIP_Y, TIP_Z)
    s.between("Boom", root, elbow, 0.34, "hull")
    s.between("Probe", elbow, head, 0.22, "second")
    s.box("Elbow", elbow, (0.95, 0.95, 0.95), "accent")
    x, y, z = head
    far = s.lod == "LOD2"
    # Upper pair: round receivers; lower pair: square imaging pods.
    if sy > 0:
        if far:
            s.cyl("SensorMouth", (x, y, z - 0.6), 1.15, 1.1, "accent", segments=8, radius_top=0.6)
            common.decal(s, "SensorEye", (x, y, z - 1.17), (1.0, 1.0, 0.0), (0, 0, -1), "engine")
            return
        s.cyl("SensorDish", (x, y, z - 0.35), 0.55, 0.8, "second", segments=8)
        s.cyl("SensorMouth", (x, y, z - 0.95), 1.15, 0.42, "accent", segments=8, radius_top=0.6)
        s.cyl("SensorEye", (x, y, z - 1.2), 0.55, 0.12, "engine", segments=8)
    else:
        s.box("SensorPod", (x, y, z - 0.6), (1.5, 1.5, 1.8), "hull")
        if far:
            common.decal(s, "SensorEye", (x, y, z - 1.52), (0.8, 0.8, 0.0), (0, 0, -1), "engine")
            return
        s.box("SensorFace", (x, y, z - 1.58), (1.15, 1.15, 0.18), "dark")
        s.box("SensorEye", (x, y, z - 1.72), (0.55, 0.55, 0.12), "engine")
    if s.lod == "LOD0":
        s.between("Brace", (sx * 2.5, sy * 2.5, 0.4),
                  tuple(a + (b - a) * 0.6 for a, b in zip(root, elbow)), 0.14, "dark")
        for t in (-0.9, -2.1):
            s.box("ProbeRing", (x, y, 1.0 + t), (0.65, 0.65, 0.22), "dark")
