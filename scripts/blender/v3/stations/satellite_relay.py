"""Relaissatellit (docs/station-design.md §9, satellite_relay, role 15): radio,
navigation and distress calls.  A small bus with a big dish looking forward and
up, a tall rod antenna and two solar wings; 24 wide, 20 high.  Unarmed and not
dockable."""
import math

from stations import common

ACCENT = "#D9822B"

# Collision and three small tractor emitters: aft, ahead of the right wing and
# on top of the mast.  No gate, quays, terminal or turrets.
LAYOUT = {
    "bays": 0,
    "projectors": [
        (0.0, 0.0, 3.4, (0.0, 0.0, 1.0)),
        (8.5, -2.75, -3.9, (0.0, 0.0, -1.0)),
        (0.0, 13.6, 1.8, (0.0, 1.0, 0.0)),
    ],
    "hull": [
        # Bus.
        ((-3.1, -4.7, -3.2), (3.1, 4.3, 3.2)),
        # Wing booms and solar wings.
        ((-5.0, -2.5, -0.5), (-3.1, -1.5, 0.5)),
        ((3.1, -2.5, -0.5), (5.0, -1.5, 0.5)),
        ((-12.0, -3.0, -3.7), (-5.0, -0.8, 3.7)),
        ((5.0, -3.0, -3.7), (12.0, -0.8, 3.7)),
        # Dish in four slices along its tilt, feed horn and yoke.
        ((-4.8, 0.8, -9.8), (4.8, 3.2, -6.8)),
        ((-5.5, 2.2, -8.2), (5.5, 5.4, -4.8)),
        ((-5.5, 4.2, -6.6), (5.5, 7.7, -3.6)),
        ((-4.8, 6.7, -5.1), (4.8, 10.0, -3.3)),
        ((-0.8, 6.2, -9.7), (0.8, 7.9, -8.0)),
        ((-0.7, 2.2, -4.2), (0.7, 4.2, -3.2)),
        # Mast foot, mast, keel and keel rod.
        ((-1.0, 4.3, 0.8), (1.0, 5.1, 2.8)),
        ((-0.35, 5.1, 1.45), (0.35, 13.4, 2.15)),
        ((-1.5, -5.45, -1.5), (1.5, -4.7, 1.5)),
        ((-0.3, -7.0, -0.3), (0.3, -5.45, 0.3)),
    ],
}

# Lens radius of each emitter, in the order of LAYOUT["projectors"].  The common
# projector (radius 2.4) is far too big for a satellite, so they are modelled here.
EMITTER_RADIUS = (1.5, 0.7, 0.6)

# Dish: vertex, direction it looks to (raised 35 degrees from -Z), radius, depth.
VERTEX = (0.0, 4.3, -5.0)
LOOK = (0.0, math.sin(math.radians(35.0)), -math.cos(math.radians(35.0)))
RADIUS, SAG = 5.5, 2.0
FOCUS = 4.6

WING_Y, WING_TILT = -2.0, math.radians(-12.0)


def build(s):
    common.assemble(s, {**LAYOUT, "projectors": []}, body)


def dish_point(radius, angle, shift=0.0):
    """A point of the bowl; `shift` moves it along the viewing direction."""
    up = (0.0, -LOOK[2], LOOK[1])
    a, b = radius * math.cos(angle), radius * math.sin(angle)
    lift = SAG * (radius / RADIUS) ** 2 + shift
    return (VERTEX[0] + a, VERTEX[1] + up[1] * b + LOOK[1] * lift, VERTEX[2] + up[2] * b + LOOK[2] * lift)


def along(distance):
    return tuple(v + d * distance for v, d in zip(VERTEX, LOOK))


def dish(s):
    segments = {"LOD0": 16, "LOD1": 12, "LOD2": 8}[s.lod]
    radii = {"LOD0": (0.7, 2.4, 4.0, RADIUS), "LOD1": (0.7, 3.4, RADIUS), "LOD2": (0.7, 3.9, RADIUS)}[s.lod]
    for i in range(segments):
        a0, a1 = (2.0 * math.pi * k / segments for k in (i, i + 1))
        for band, (r0, r1) in enumerate(zip(radii, radii[1:])):
            outer = band == len(radii) - 2
            front = [dish_point(r0, a0), dish_point(r1, a0), dish_point(r1, a1), dish_point(r0, a1)]
            back = [dish_point(r0, a0, -0.25), dish_point(r0, a1, -0.25),
                    dish_point(r1, a1, -0.25), dish_point(r1, a0, -0.25)]
            # The chequered rim stays on every level, it marks the satellite from afar.
            s.quad("Dish", front, "accent" if outer and i % 2 == 0 else "hull")
            s.quad("DishBack", back, "second")
        # The rim closes the gap between the two shells.
        s.quad("DishRim", [dish_point(RADIUS, a0, -0.25), dish_point(RADIUS, a1, -0.25),
                           dish_point(RADIUS, a1), dish_point(RADIUS, a0)], "accent")
    if s.lod == "LOD2":
        s.between("Feed", along(0.0), along(FOCUS), 0.35, "dark")
        s.box("FeedHorn", along(FOCUS), (1.2, 1.2, 1.2), "second")
        return
    s.between("DishHub", along(-0.9), along(0.25), 1.0, "dark")
    for k in range(3):
        angle = math.pi / 2 + k * 2.0 * math.pi / 3
        s.between("FeedStrut", dish_point(4.6, angle), along(FOCUS), 0.13, "dark")
    s.between("FeedHorn", along(FOCUS - 0.6), along(FOCUS + 0.6), 0.7, "second")
    s.between("FeedTip", along(FOCUS - 0.95), along(FOCUS - 0.6), 0.45, "engine")
    if s.lod != "LOD0":
        return
    # Stiffening ribs on the back, two chords each so they follow the bowl.
    for k in range(8):
        angle = math.pi / 8 + k * math.pi / 4
        for r0, r1 in ((0.9, 3.2), (3.2, 5.3)):
            s.between("DishRib", dish_point(r0, angle, -0.38), dish_point(r1, angle, -0.38), 0.11, "dark")


def wing(s, side):
    from mathutils import Matrix
    tilt = Matrix.Rotation(WING_TILT, 4, "X")
    cos, sin = math.cos(WING_TILT), math.sin(WING_TILT)

    def at(x, up, across):
        """Wing coordinates: `up` out of the cells, `across` along the chord."""
        return (side * x, WING_Y + up * cos - across * sin, up * sin + across * cos)

    s.between("WingBoom", (side * 2.8, WING_Y, 0.0), (side * 5.4, WING_Y, 0.0), 0.45, "second")
    s.box("NavLamp", at(11.75, 0.45, 3.45), (0.5, 0.5, 0.5),
          "warn" if side < 0 else "engine", rotation=tilt)
    s.box("WingTip", at(11.9, 0.0, 0.0), (0.2, 0.5, 7.3), "accent", rotation=tilt)
    if s.lod == "LOD2":
        s.box("Cells", at(8.55, 0.0, 0.0), (6.5, 0.3, 7.3), "glass", rotation=tilt)
        return
    s.box("WingSpar", at(8.4, 0.0, 0.0), (6.8, 0.5, 0.5), "second", rotation=tilt)
    for x in (5.15, 8.55):
        s.box("WingRib", at(x, 0.0, 0.0), (0.3, 0.4, 7.3), "second", rotation=tilt)
    # Cell panels with a gap at the spar, so the wing reads from afar.
    for across in (-1.95, 1.95):
        if s.lod == "LOD1":
            s.box("Cells", at(8.55, 0.0, across), (6.5, 0.22, 3.4), "glass", rotation=tilt)
            continue
        for x in (6.85, 10.25):
            s.box("Cells", at(x, 0.0, across), (3.1, 0.22, 3.4), "glass", rotation=tilt)
            for line in (-0.55, 0.55):
                s.box("CellLine", at(x, 0.0, across + line), (3.1, 0.3, 0.09), "canopy", rotation=tilt)
            s.box("CellLine", at(x, 0.0, across), (0.09, 0.32, 3.4), "canopy", rotation=tilt)


def mast(s):
    """Rod antenna with its crossbars, the highest point."""
    s.box("MastFoot", (0.0, 4.6, 1.8), (2.0, 1.0, 2.0), "second")
    s.box("Beacon", (0.0, 13.0, 1.8), (0.7, 0.8, 0.7), "warn")
    if s.lod == "LOD2":
        s.box("Mast", (0.0, 8.8, 1.8), (0.5, 8.0, 0.5), "second")
        s.box("Crossbar", (0.0, 10.0, 1.8), (4.2, 0.25, 0.25), "dark")
        return
    s.cyl("Mast", (0.0, 8.8, 1.8), 0.28, 8.0, "second", axis="Y", segments=6)
    for y, half in ((8.4, 2.4), (10.0, 1.8), (11.6, 1.2)):
        s.box("Crossbar", (0.0, y, 1.8), (half * 2.0, 0.18, 0.18), "dark")


def emitter(s, position, facing, radius):
    """A tractor emitter: ring, socket and lens around the point of the LAYOUT,
    which lies 0.2 in front of the surface it is mounted on."""
    axis = "XYZ"[[abs(v) for v in facing].index(1)]
    at = lambda lift: tuple(p + f * lift for p, f in zip(position, facing))
    if s.lod == "LOD2":
        s.box("Emitter", at(0.0), tuple(0.4 if f else radius * 1.1 for f in facing), "engine")
        return
    s.cyl("EmitterRim", at(-0.05), radius, 0.4, "accent", axis=axis, segments=8)
    s.cyl("EmitterSocket", at(0.14), radius * 0.72, 0.14, "dark", axis=axis, segments=8)
    common.decal(s, "EmitterLens", at(0.23), (radius * 0.75,) * 3, facing, "engine")


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Bus: a chamfered box with two bands of insulating foil.
    sections = [(-3.2, 2.2, -4.0, 3.6, 0.8), (-2.2, 3.0, -4.6, 4.2, 1.0),
                (2.2, 3.0, -4.6, 4.2, 1.0), (3.2, 2.2, -4.0, 3.6, 0.8)]
    s.loft("Bus", sections, "hull")
    for z in (-1.9, 1.1):
        s.loft("Foil", [(z, 3.08, -4.68, 4.28, 1.04), (z + 0.8, 3.08, -4.68, 4.28, 1.04)], "accent")

    dish(s)
    # Yoke that carries the dish.
    s.between("DishArm", (0.0, 2.8, -2.6), along(-0.6), 0.6, "second")

    for side in (-1, 1):
        wing(s, side)
    mast(s)

    # Tractor emitters; the one on the wing has a small housing on the leading edge.
    s.box("EmitterHousing", (8.5, -2.75, -3.55), (1.3, 0.9, 0.5), "dark")
    for (x, y, z, facing), radius in zip(LAYOUT["projectors"], EMITTER_RADIUS):
        emitter(s, (x, y, z), facing, radius)

    # Short antenna below for navigation.
    if not fine:
        s.box("Keel", (0.0, -5.2, 0.0), (2.4, 1.0, 2.4), "dark")
        s.box("KeelRod", (0.0, -6.1, 0.0), (0.4, 1.0, 0.4), "second")
        s.box("KeelLamp", (0.0, -6.8, 0.0), (0.6, 0.4, 0.6), "engine")
        return
    s.cyl("Keel", (0.0, -5.0, 0.0), 1.5, 0.9, "dark", axis="Y", segments=8)
    s.cyl("KeelRod", (0.0, -6.0, 0.0), 0.2, 1.6, "second", axis="Y", segments=6)
    s.box("KeelLamp", (0.0, -6.8, 0.0), (0.6, 0.4, 0.6), "engine")

    s.between("DishBrace", (0.0, 0.2, -3.0), along(-0.5), 0.3, "dark")
    for side in (-1, 1):
        s.box("Electronics", (side * 3.05, 1.6, 0.0), (0.3, 2.0, 2.4), "dark")
        common.decal(s, "StatusLamp", (side * 3.22, 2.0, 0.6), (0.0, 0.35, 0.35), (side, 0, 0), "window")
    if not detail:
        return
    for x in (-1, 1):
        for y in (-3.4, 2.9):
            s.box("Thruster", (x * 2.0, y, 3.35), (0.6, 0.6, 0.5), "second")
            s.cyl("Nozzle", (x * 2.0, y, 3.75), 0.22, 0.35, "dark", segments=6)
    for side in (-1, 1):
        for y in (-3.0, -2.4, -1.8):
            s.box("Louvre", (side * 3.02, y, 0.0), (0.12, 0.3, 2.0), "second")
        s.between("Whip", (side * 1.8, 4.0, 2.4), (side * 3.4, 7.4, 3.6), 0.09, "dark")
        # Narrow light slit between the foil bands.
        common.decal(s, "Slit", (side * 3.02, 0.2, 0.0), (0.0, 0.18, 1.6), (side, 0, 0), "window")
    s.box("Hatch", (0.0, -2.9, 3.22), (2.2, 1.6, 0.12), "second")
