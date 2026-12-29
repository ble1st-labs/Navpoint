"""Bastion (docs/station-design.md §8, §12): unmanned weapon platform for
jumpgates and trade routes.

An armoured core with a sensor eye carries two short, tapered wings, each ending
in an armoured pod with a medium turret.  Under the core hangs the cradle tray
with two container holders, served by the projector on the belly of the core; a
small turret sits on the back of the core and one under the tray.
"""
from stations import common

ACCENT = "#3A5A8C"

POD_X = 38.5
# Holders: centre height of the containers and the rear end of the tray.
HOLD_Y, TRAY_END = -18.0, 22.0
# Underside of the tray and the two planes of its plate.
BELLY_LOW, BELLY_TOP = -26.6, -25.0

# The core: (z, half width, y bottom, y top, chamfer).
CORE = [(-23.0, 6.5, -5.5, 5.5, 2.0), (-14.0, 14.0, -10.0, 11.0, 4.5),
        (10.0, 14.0, -10.0, 11.0, 4.5), (18.0, 10.0, -8.0, 8.5, 3.0)]
# The wings: (x, z front, z rear, y bottom, y top).
WING = [(12.5, -11.0, 14.0, -5.5, 3.5), (32.5, -8.0, 9.5, -4.5, 2.5)]
WING_NOSE = 4.0


def _both_sides(low, high):
    """A box and its mirror image in x."""
    mirrored = ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))
    return [(low, high), mirrored]


def _hull():
    # Sensor eye with its lids, the stepped core and the stern.
    boxes = [((-5.0, -5.0, -25.6), (5.0, 5.0, -23.0)),
             ((-5.5, -6.4, -24.7), (5.5, 6.4, -20.2)),
             ((-9.5, -7.4, -23.0), (9.5, 7.9, -18.5)),
             ((-12.5, -9.0, -18.5), (12.5, 10.0, -14.0)),
             ((-14.6, -5.6, -14.0), (14.6, 6.6, 10.0)),
             ((-12.2, -8.2, -14.0), (12.2, 9.3, 10.0)),
             ((-9.6, -10.0, -14.0), (9.6, 11.0, 10.0)),
             ((-12.2, -8.8, 10.0), (12.2, 9.8, 14.0)),
             ((-10.6, -8.2, 14.0), (10.6, 8.8, 18.0)),
             ((-7.5, -5.5, 18.0), (7.5, 5.5, 18.6))]
    # Brows on the back and the radiators behind the stern.
    boxes += _both_sides((4.1, 11.0, -13.0), (6.7, 11.8, 9.0))
    boxes += _both_sides((7.8, -6.0, 18.0), (9.4, 7.0, 21.6))
    # Wings, diagonal braces and the struts from the nose.
    boxes += _both_sides((14.0, -5.5, -9.0), (23.0, 3.5, 13.2))
    boxes += _both_sides((23.0, -5.0, -7.4), (31.5, 3.1, 11.0))
    boxes += _both_sides((13.0, -10.6, 2.8), (22.0, -6.6, 5.2))
    boxes += _both_sides((22.0, -8.4, 2.8), (32.0, -5.0, 5.2))
    boxes += _both_sides((11.0, -3.6, -18.4), (21.0, -1.4, -13.4))
    boxes += _both_sides((21.0, -4.4, -14.6), (31.5, -2.2, -9.4))
    # Pods, their shields and magazines.
    boxes += _both_sides((31.5, -4.6, -10.0), (45.4, 7.6, 9.0))
    boxes += _both_sides((33.0, -7.0, -7.0), (44.0, 10.0, 7.0))
    boxes += _both_sides((34.6, -3.0, -13.6), (42.4, 5.0, -10.0))
    boxes += _both_sides((34.0, -4.0, 9.0), (43.0, 7.0, 11.3))
    boxes += _both_sides((45.4, -3.5, -10.0), (46.6, 6.5, 8.0))
    boxes += _both_sides((34.5, -8.5, -5.5), (42.5, -7.0, 5.5))
    # Cradle: neck, end stop, belly plate and the hangers.
    boxes += [((-2.8, -21.0, -12.4), (2.8, -10.0, -9.0)),
              ((-4.5, BELLY_LOW, -9.0), (4.5, -10.0, -4.2)),
              ((-13.0, -26.3, -8.0), (13.0, BELLY_TOP, -4.2)),
              ((-14.5, BELLY_TOP, -5.6), (14.5, -21.0, -4.2)),
              ((-16.4, BELLY_LOW, -4.2), (16.4, BELLY_TOP, TRAY_END))]
    boxes += _both_sides((14.9, -14.8, 5.4), (16.4, -4.6, 13.2))
    boxes += _both_sides((14.9, BELLY_TOP, 7.6), (16.4, -14.8, 13.2))
    return boxes


LAYOUT = {
    "bays": 0,
    "terminal": {"at": (0.0, HOLD_Y, TRAY_END), "field": "holder",
                 "cells": common.cell_grid(0.0, HOLD_Y, 2, 1, "holder"), "emitters": 1},
    "turrets": [("S", 0.0, 11.3, -7.0), ("S", 0.0, BELLY_LOW - 0.3, 4.0),
                ("M", POD_X, 10.2, 0.0), ("M", -POD_X, 10.2, 0.0)],
    "projectors": (
        # The pronged projector on the back, one over the holders, one underneath.
        [(0.0, 11.2, 8.0, (0, 1, 0)), (0.0, -10.2, 7.0, (0, -1, 0)), (0.0, BELLY_LOW - 0.2, 17.0, (0, -1, 0)),
         (0.0, -2.6, 18.8, (0, 0, 1))]
        # Shields outwards, pod noses ahead.
        + [(side * 46.8, 1.5, -1.0, (side, 0, 0)) for side in (-1, 1)]
        + [(side * POD_X, 1.2, -13.8, (0, 0, -1)) for side in (-1, 1)]
    ),
    "hull": _hull(),
}


def build(s):
    common.assemble(s, LAYOUT, body)


# --------------------------------------------------------------------- geometry
def _solid(s, name, rings, paint):
    """A closed body through rings of equal length, faces turned outwards."""
    n = len(rings[0])
    points = [p for ring in rings for p in ring]
    faces = [tuple(range(n)), tuple(reversed(range(n * (len(rings) - 1), n * len(rings))))]
    for k in range(len(rings) - 1):
        a, b = k * n, (k + 1) * n
        faces += [(a + i, b + i, b + (i + 1) % n, a + (i + 1) % n) for i in range(n)]
    volume = 0.0
    for face in faces:
        p = points[face[0]]
        for i in range(1, len(face) - 1):
            q, r = points[face[i]], points[face[i + 1]]
            volume += (p[0] * (q[1] * r[2] - q[2] * r[1]) + p[1] * (q[2] * r[0] - q[0] * r[2])
                       + p[2] * (q[0] * r[1] - q[1] * r[0]))
    if volume < 0.0:
        faces = [face[::-1] for face in faces]
    return s.mesh(name, points, faces, paint)


def _face(s, name, corners, outward, paint):
    """A quad seen from where `outward` points to, whatever its corner order."""
    a, b, c = corners[:3]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    if sum(normal[i] * outward[i] for i in range(3)) < 0.0:
        corners = corners[::-1]
    s.quad(name, corners, paint)


def _core_at(z):
    """(half width, y bottom, y top, chamfer) of the core at z."""
    for a, b in zip(CORE, CORE[1:]):
        if z <= b[0]:
            t = min(max((z - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))
    return CORE[-1][1:]


def _wing_at(x):
    """(z front, z rear, y bottom, y top) of a wing at |x|."""
    a, b = WING
    t = (x - a[0]) / (b[0] - a[0])
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))


def _warn_stripes(s, x, y, z, width, height, count):
    """Alternating blocks on a face looking along Z, centred on x."""
    if s.lod == "LOD2":
        s.box("StripeBar", (x, y, z), (width, height, 0.3), "warn")
        return
    step = width / count
    for i in range(count):
        s.box("Stripe", (x - width / 2 + (i + 0.5) * step, y, z), (step, height, 0.3),
              "warn" if i % 2 == 0 else "dark")


# ------------------------------------------------------------------------- parts
def _core(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.loft("Core", CORE, "hull")
    # Armour collar behind the eye and a second one before the stern.
    for z0, z1, paint in ((-14.0, -11.5, "accent"), (9.0, 11.5, "second")):
        sections = []
        for z in (z0, z1):
            half, low, high, ch = _core_at(z)
            sections.append((z, half + 0.3, low - 0.3, high + 0.3, ch + 0.12))
        s.loft("Collar", sections, paint)
    for side in (-1, 1):
        s.box("Belt", (side * 13.95, 4.8, -1.0), (1.1, 2.8, 20.0), "accent")
        s.box("Brow", (side * 5.4, 11.3, -2.0), (2.6, 1.0, 22.0), "accent")
        if not fine:
            continue
        # One narrow light slit in the belt.
        _face(s, "Slit", [(side * 14.52, 4.6, -9.0), (side * 14.52, 4.6, 7.0), (side * 14.52, 5.2, 7.0),
                          (side * 14.52, 5.2, -9.0)], (side, 0, 0), "window")
    if not detail:
        return
    for side in (-1, 1):
        for z in (-9.0, -4.0, 1.0, 6.0):
            s.box("Bolt", (side * 14.6, 3.9, z), (0.3, 0.6, 0.6), "dark")
        s.box("ServiceHatch", (side * 8.0, 10.95, 5.0), (2.0, 0.3, 4.4), "dark")
        s.box("Vent", (side * 8.0, 10.95, -9.0), (2.4, 0.3, 3.0), "dark")


def _back_projector(s):
    """Four prongs leaning outwards around the projector on the back: the mark
    of the Bastion."""
    fine = s.lod != "LOD2"
    s.box("ProjectorBase", (0.0, 11.0, 8.0), (7.4, 0.3, 7.4), "second")
    for dx in (-1, 1):
        for dz in (-1, 1):
            s.between("BeamProng", (dx * 3.0, 11.0, 8.0 + dz * 3.0), (dx * 4.4, 16.0, 8.0 + dz * 4.4), 0.55, "warn")
            if fine:
                s.box("ProngTip", (dx * 4.4, 16.2, 8.0 + dz * 4.4), (1.1, 1.1, 1.1), "engine")


def _sensor_eye(s):
    s.cyl("EyeHousing", (0.0, 0.0, -23.4), 5.0, 2.4, "second", axis="Z", segments=8)
    s.cyl("EyeRing", (0.0, 0.0, -24.5), 3.8, 0.8, "accent", axis="Z", segments=12)
    s.cyl("EyeLens", (0.0, 0.0, -25.0), 2.8, 0.6, "canopy", axis="Z", segments=12)
    s.cyl("EyePupil", (0.0, 0.0, -25.4), 1.0, 0.4, "engine", axis="Z", segments=8)
    # Armoured lids above and below the eye.
    s.box("EyeLid", (0.0, 5.6, -22.4), (11.0, 1.6, 4.4), "hull")
    s.box("EyeChin", (0.0, -5.6, -22.4), (11.0, 1.6, 4.4), "hull")
    _warn_stripes(s, 0.0, 5.6, -24.65, 10.0, 1.0, 8)
    if s.lod == "LOD0":
        for side in (-1, 1):
            s.box("RangeFinder", (side * 6.6, 0.0, -21.8), (1.8, 1.8, 2.6), "dark")
            s.box("RangeGlass", (side * 6.6, 0.0, -23.2), (1.0, 1.0, 0.3), "engine")


def _wing(s, side):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    rings = []
    for x, front, rear, low, high in WING:
        mid, ch = (low + high) / 2.0, 1.2
        if fine:
            points = [(mid, front), (high, front + WING_NOSE), (high, rear - ch), (high - ch, rear),
                      (low + ch, rear), (low, rear - ch), (low, front + WING_NOSE)]
        else:
            points = [(mid, front), (high, front + WING_NOSE), (high, rear), (low, rear), (low, front + WING_NOSE)]
        rings.append([(side * x, y, z) for y, z in points])
    _solid(s, "Wing", rings, "second")

    def on_top(x, z):
        return (side * x, _wing_at(x)[3] + 0.05, z)

    # Hazard stripes behind the leading edge.
    count = 8 if fine else 1
    step = 16.0 / count
    for i in range(count):
        a, b = 15.0 + i * step, 15.0 + (i + 1) * step
        near, far = _wing_at(a)[0] + WING_NOSE, _wing_at(b)[0] + WING_NOSE
        _face(s, "WingStripe", [on_top(a, near + 0.3), on_top(b, far + 0.3), on_top(b, far + 2.3),
                                on_top(a, near + 2.3)], (0, 1, 0), "warn" if i % 2 == 0 else "dark")

    _face(s, "WingBand", [on_top(14.5, -1.0), on_top(31.5, -1.0), on_top(31.5, 3.5), on_top(14.5, 4.5)], (0, 1, 0),
          "accent")
    # Trailing edge light.
    _face(s, "WingLamp", [(side * x, y, _wing_at(x)[1] + 0.02) for x, y in ((19.0, -1.4), (27.0, -1.4),
                                                                           (27.0, -0.8), (19.0, -0.8))],
          (0, 0, 1), "engine")
    s.between("Brace", (side * 11.0, -10.0, 4.0), (side * 34.0, -5.5, 4.0), 1.2, "dark")
    s.between("FrontBrace", (side * 9.0, -2.0, -18.0), (side * 33.0, -3.4, -10.0), 1.0, "dark")
    if not fine:
        return
    s.between("Conduit", (side * 13.5, 3.4, 8.5), (side * 32.0, 2.6, 6.0), 0.7, "accent")
    if not detail:
        return
    for x in (17.0, 22.5, 28.0):
        front, rear = _wing_at(x)[:2]
        _face(s, "WingSeam", [on_top(x - 0.25, front + 6.8), on_top(x + 0.25, front + 6.8),
                              on_top(x + 0.25, -2.0), on_top(x - 0.25, -2.0)], (0, 1, 0), "dark")
        _face(s, "WingSeam", [on_top(x - 0.25, 5.0), on_top(x + 0.25, 5.0), on_top(x + 0.25, rear - 1.6),
                              on_top(x - 0.25, rear - 1.6)], (0, 1, 0), "dark")


def _pod(s, side):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    x = side * POD_X
    s.loft("Pod", [(-13.0, 4.5, -3.0, 5.0, 1.5, x), (-7.0, 7.4, -7.0, 10.0, 3.2, x),
                   (7.0, 7.4, -7.0, 10.0, 3.2, x), (11.0, 5.0, -4.0, 7.0, 1.6, x)], "hull")
    # Outer shield, a blunt wedge with the projector in its middle.
    at = side * 45.6
    s.loft("Shield", [(-10.0, 0.8, -1.5, 4.5, 0.3, at), (-7.0, 0.9, -3.5, 6.5, 0.3, at),
                      (5.0, 0.9, -3.5, 6.5, 0.3, at), (8.0, 0.8, -1.5, 4.5, 0.3, at)], "accent")
    s.box("Magazine", (x, -7.6, 0.0), (8.0, 1.8, 11.0), "dark")
    s.box("PodNose", (x, 1.2, -13.2), (7.0, 4.8, 0.8), "dark")
    _warn_stripes(s, x, -2.1, -13.05, 6.0, 1.1, 4)
    s.box("PodStern", (x, 1.5, 11.0), (6.0, 5.0, 0.6), "dark")
    if fine:
        s.loft("PodBand", [(5.0, 7.6, -7.2, 10.15, 3.3, x), (7.2, 7.6, -7.2, 10.15, 3.3, x)], "accent")
        for y in (0.0, 1.5, 3.0):
            _face(s, "PodSlat", [(x - 2.6, y - 0.3, 11.32), (x + 2.6, y - 0.3, 11.32), (x + 2.6, y + 0.3, 11.32),
                                 (x - 2.6, y + 0.3, 11.32)], (0, 0, 1), "second")
    if detail:
        for z in (-7.0, 5.0):
            for y in (-1.5, 4.5):
                s.box("ShieldBolt", (side * 46.5, y, z), (0.3, 0.7, 0.7), "dark")


def _stern(s):
    """Reactor radiators, exhaust slots and the antennas of the remote control."""
    fine = s.lod != "LOD2"
    s.box("SternPlate", (0.0, 0.0, 18.2), (15.0, 11.0, 0.8), "second")
    for y in (1.3, 3.8):
        s.box("ReactorSlot", (0.0, y, 18.7), (11.0, 1.1, 0.2), "engine")
    for side in (-1, 1):
        s.box("Radiator", (side * 8.6, 0.5, 19.5), (1.0, 12.6, 4.0), "dark")
        if fine:
            for z in (18.6, 19.8, 21.0):
                s.box("RadiatorFin", (side * 8.6, 0.5, z), (1.6, 11.6, 0.5), "second")
    s.between("Mast", (-5.0, 7.0, 15.0), (-5.0, 18.0, 17.0), 0.45, "dark")
    s.box("MastLight", (-5.0, 18.3, 17.05), (1.1, 1.1, 1.1), "warn")
    if fine:
        s.between("Whip", (5.0, 7.0, 15.0), (7.0, 15.5, 18.0), 0.3, "dark")
        s.cyl("Dish", (5.0, 10.4, 16.0), 2.2, 0.7, "hull", axis="Z", segments=8, radius_top=1.0)


def _cradle(s):
    """The tray under the core: a neck down from the nose, the belly plate under
    both holders and one hanger on each side up to the wings."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.loft("Neck", [(-12.4, 2.8, -21.0, -9.6, 1.0), (-9.0, 4.5, BELLY_LOW, -9.6, 1.5),
                    (-4.2, 4.5, BELLY_LOW, -9.6, 1.5)], "second")
    s.loft("Belly", [(-8.0, 13.0, -26.3, BELLY_TOP, 0.4), (-4.2, 16.4, BELLY_LOW, BELLY_TOP, 0.6),
                     (20.0, 16.4, BELLY_LOW, BELLY_TOP, 0.6), (TRAY_END, 15.4, -26.3, BELLY_TOP, 0.4)], "hull")
    # End stop in front of the containers.
    s.box("Stop", (0.0, -23.0, -4.9), (29.0, 4.0, 1.4), "accent")
    for side in (-1, 1):
        _warn_stripes(s, side * 9.5, -23.0, -5.6, 9.0, 1.8, 4)
        _solid(s, "Hanger", [[(side * x, y, z) for y, z in ((-4.4, 3.0), (-4.4, 13.2), (-25.2, 13.2), (-25.2, 8.4))]
                             for x in (14.9, 16.4)], "second")
        s.box("HangerShoe", (side * 15.65, -24.4, 11.8), (1.8, 1.6, 5.0), "accent")
        if not fine:
            continue
        # Lit guide lines along the edges of the tray.
        for z in (-1.0, 7.0, 15.0):
            _face(s, "TrayLamp", [(side * 16.42, -26.0, z), (side * 16.42, -26.0, z + 3.0),
                                  (side * 16.42, -25.5, z + 3.0), (side * 16.42, -25.5, z)], (side, 0, 0), "engine")
        _face(s, "HangerSlit", [(side * 16.42, -20.0, 10.6), (side * 16.42, -20.0, 11.4), (side * 16.42, -8.0, 11.4),
                                (side * 16.42, -8.0, 10.6)], (side, 0, 0), "window")
    # Hazard lip at the open end of the tray.
    count = 12 if fine else 1
    for i in range(count):
        a, b = -15.0 + i * 30.0 / count, -15.0 + (i + 1) * 30.0 / count
        _face(s, "TrayStripe", [(a, -26.1, TRAY_END + 0.02), (b, -26.1, TRAY_END + 0.02),
                                (b, -25.15, TRAY_END + 0.02), (a, -25.15, TRAY_END + 0.02)], (0, 0, 1),
              "warn" if i % 2 == 0 else "dark")
    if not fine:
        return
    s.box("NeckBand", (0.0, -12.6, -6.6), (9.4, 1.6, 4.4), "accent")
    if not detail:
        return
    for side in (-1, 1):
        _face(s, "NeckSlit", [(side * 4.52, -21.0, -7.4), (side * 4.52, -21.0, -5.4), (side * 4.52, -15.0, -5.4),
                              (side * 4.52, -15.0, -7.4)], (side, 0, 0), "dark")
        for z in (1.0, 9.0, 17.0):
            _face(s, "BellySeam", [(side * 6.0, BELLY_LOW - 0.02, z), (side * 15.6, BELLY_LOW - 0.02, z),
                                   (side * 15.6, BELLY_LOW - 0.02, z + 0.5), (side * 6.0, BELLY_LOW - 0.02, z + 0.5)],
                  (0, -1, 0), "dark")


def body(s):
    _core(s)
    _back_projector(s)
    _sensor_eye(s)
    for side in (-1, 1):
        _wing(s, side)
        _pod(s, side)
    _stern(s)
    _cradle(s)
