"""Relaissatellit (docs/station-design.md §9, satellite_relay, role 15): radio,
navigation and distress calls.  A small bus with a big dish looking forward and
up, a tall rod antenna and two solar wings; 24 wide, 20 high."""
import math

from stations import common

ACCENT = "#D9822B"

# No turrets, bays, arms, racks or projectors: collision only.
LAYOUT = {
    "hull": [
        ((-3.4, -4.6, -3.4), (3.4, 4.6, 3.4)),
        ((-12.0, -3.4, -3.6), (-3.4, -0.6, 3.6)),
        ((3.4, -3.4, -3.6), (12.0, -0.6, 3.6)),
        ((-5.5, 0.4, -9.0), (5.5, 9.4, -3.4)),
    ],
}

# Dish: vertex, direction it looks to (raised 35 degrees from -Z), radius, depth.
VERTEX = (0.0, 4.3, -5.0)
LOOK = (0.0, math.sin(math.radians(35.0)), -math.cos(math.radians(35.0)))
RADIUS, SAG = 5.5, 2.0
FOCUS = 4.6

WING_Y, WING_TILT = -2.0, math.radians(-12.0)


def build(s):
    common.assemble(s, LAYOUT, body)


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
    radii = (0.7, 2.4, 4.0, RADIUS) if s.lod != "LOD2" else (0.7, RADIUS)
    for i in range(segments):
        a0, a1 = (2.0 * math.pi * k / segments for k in (i, i + 1))
        for band, (r0, r1) in enumerate(zip(radii, radii[1:])):
            outer = band == len(radii) - 2
            front = [dish_point(r0, a0), dish_point(r1, a0), dish_point(r1, a1), dish_point(r0, a1)]
            back = [dish_point(r0, a0, -0.25), dish_point(r0, a1, -0.25),
                    dish_point(r1, a1, -0.25), dish_point(r1, a0, -0.25)]
            s.quad("Dish", front, "accent" if outer and i % 2 == 0 and s.lod == "LOD0" else "hull")
            s.quad("DishBack", back, "second")
        # The rim closes the gap between the two shells.
        s.quad("DishRim", [dish_point(RADIUS, a0, -0.25), dish_point(RADIUS, a1, -0.25),
                           dish_point(RADIUS, a1), dish_point(RADIUS, a0)], "accent")
    s.between("DishHub", along(-0.9), along(0.25), 1.0, "dark")
    if s.lod == "LOD2":
        s.between("Feed", along(0.0), along(FOCUS), 0.35, "dark")
        return
    for k in range(3):
        angle = math.pi / 2 + k * 2.0 * math.pi / 3
        s.between("FeedStrut", dish_point(4.6, angle), along(FOCUS), 0.13, "dark")
    s.between("FeedHorn", along(FOCUS - 0.6), along(FOCUS + 0.6), 0.7, "second")
    s.between("FeedTip", along(FOCUS - 0.95), along(FOCUS - 0.6), 0.45, "engine")


def wing(s, side):
    from mathutils import Matrix
    tilt = Matrix.Rotation(WING_TILT, 4, "X")
    cos, sin = math.cos(WING_TILT), math.sin(WING_TILT)

    def at(x, up, across):
        """Wing coordinates: `up` out of the cells, `across` along the chord."""
        return (side * x, WING_Y + up * cos - across * sin, up * sin + across * cos)

    s.between("WingBoom", (side * 2.8, WING_Y, 0.0), (side * 5.4, WING_Y, 0.0), 0.45, "second")
    s.box("WingSpar", at(8.4, 0.0, 0.0), (6.8, 0.5, 0.5), "second", rotation=tilt)
    # Two cell panels with a gap at the spar, so the wing reads from afar.
    for across in (-1.95, 1.95):
        for x in (6.85, 10.25):
            s.box("Cells", at(x, 0.0, across), (3.1, 0.22, 3.4), "glass", rotation=tilt)
            if s.lod == "LOD0":
                for line in (-0.55, 0.55):
                    s.box("CellLine", at(x, 0.0, across + line), (3.1, 0.3, 0.09), "canopy", rotation=tilt)
                s.box("CellLine", at(x, 0.0, across), (0.09, 0.32, 3.4), "canopy", rotation=tilt)
    if s.lod != "LOD2":
        for x in (5.15, 8.55):
            s.box("WingRib", at(x, 0.0, 0.0), (0.3, 0.4, 7.3), "second", rotation=tilt)
        s.box("WingTip", at(11.9, 0.0, 0.0), (0.2, 0.5, 7.3), "accent", rotation=tilt)
    s.box("NavLamp", at(11.75, 0.45, 3.45), (0.5, 0.5, 0.5),
          "warn" if side < 0 else "engine", rotation=tilt)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Bus: a chamfered box with two bands of insulating foil.
    s.loft("Bus", [(-3.2, 2.2, -4.0, 3.6, 0.8), (-2.2, 3.0, -4.6, 4.2, 1.0),
                   (2.2, 3.0, -4.6, 4.2, 1.0), (3.2, 2.2, -4.0, 3.6, 0.8)], "hull")
    for z in (-1.9, 1.1):
        s.loft("Foil", [(z, 3.08, -4.68, 4.28, 1.04), (z + 0.8, 3.08, -4.68, 4.28, 1.04)], "accent")

    dish(s)
    # Yoke that carries the dish.
    s.between("DishArm", (0.0, 2.8, -2.6), along(-0.6), 0.6, "second")
    s.between("DishBrace", (0.0, 0.2, -3.0), along(-0.5), 0.3, "dark")

    for side in (-1, 1):
        wing(s, side)

    # Rod antenna with its crossbars, the highest point.
    s.box("MastFoot", (0.0, 4.6, 1.8), (2.0, 1.0, 2.0), "second")
    s.cyl("Mast", (0.0, 8.8, 1.8), 0.28, 8.0, "second", axis="Y", segments=6)
    for y, half in ((8.4, 2.4), (10.0, 1.8), (11.6, 1.2)):
        if fine or y == 10.0:
            s.box("Crossbar", (0.0, y, 1.8), (half * 2.0, 0.18, 0.18), "dark")
    s.box("Beacon", (0.0, 13.0, 1.8), (0.7, 0.8, 0.7), "warn")

    # Short antenna below for navigation.
    s.cyl("Keel", (0.0, -5.0, 0.0), 1.5, 0.9, "dark", axis="Y", segments=8)
    s.cyl("KeelRod", (0.0, -6.0, 0.0), 0.2, 1.6, "second", axis="Y", segments=6)
    s.box("KeelLamp", (0.0, -6.8, 0.0), (0.6, 0.4, 0.6), "engine")

    if not fine:
        return
    # Grapple eye aft, where a tractor beam takes hold.
    s.cyl("Grapple", (0.0, 0.0, 3.4), 1.5, 0.45, "accent", segments=8)
    s.cyl("GrappleBore", (0.0, 0.0, 3.55), 0.9, 0.4, "dark", segments=8)
    for side in (-1, 1):
        s.box("Electronics", (side * 3.05, 1.6, 0.0), (0.3, 2.0, 2.4), "dark")
        s.box("StatusLamp", (side * 3.25, 2.0, 0.6), (0.12, 0.35, 0.35), "window")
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
    s.box("Hatch", (0.0, -2.9, 3.22), (2.2, 1.6, 0.12), "second")
