"""Wachboje (docs/station-design.md §8, §12): a small armoured core with a
sensor eye towards -Z, two swept solar wings, one S turret above and one below,
and a tail cradle for one container (a `holder` terminal).

Six tractor emitters look to all sides: the sensor eye (-Z), the aft hood
(stern +Z and top +Y), a pod on each wing tip (+-X) and the far end of the
keel (-Y).  The one under the keel sits that far aft so that nothing hides the
space below and behind the cradle from it."""
from stations import common

ACCENT = "#3A5A8C"

# Open face of the holder cell; the cradle reaches from FACE - 26 to FACE.
FACE = 34.0
BACK = FACE - common.CELL_DEPTH
# Wing: root and tip station, front and rear edge at both.
ROOT, TIP = 8.6, 13.8
ROOT_Z, TIP_Z = (-8.0, 6.0), (-6.4, 4.4)

LAYOUT = {
    "bays": 0,
    "terminal": {"at": (0.0, 0.0, FACE), "field": "holder",
                 "cells": [(0.0, 0.0, "holder")], "emitters": 1},
    "turrets": [("S", 0.0, 6.2, -1.0), ("S", 0.0, -6.2, -1.0)],
    "projectors": [(0.0, 0.0, -10.9, (0, 0, -1)),   # sensor eye
                   (0.0, 1.8, 7.2, (0, 0, 1)),      # stern, over the cradle
                   (0.0, 6.8, 5.5, (0, 1, 0)),      # aft hood
                   (16.0, 0.0, -1.0, (1, 0, 0)),    # wing pods
                   (-16.0, 0.0, -1.0, (-1, 0, 0)),
                   (0.0, -8.8, 30.0, (0, -1, 0))],  # keel
    "hull": [
        # Core: nose, belt, stern; eye; hood.
        ((-4.8, -4.9, -8.0), (4.8, 4.9, -4.8)),
        ((-6.0, -6.0, -4.8), (6.0, 6.0, 3.6)),
        ((-5.5, -5.6, 3.6), (5.5, 5.6, 7.0)),
        ((-3.6, -3.6, -10.7), (3.6, 3.6, -8.0)),
        ((-2.8, 5.0, 3.6), (2.8, 6.6, 8.0)),
        # Wings: spar, panel in two steps, pod.
        ((6.0, -0.8, -1.8), (8.6, 0.8, -0.2)),
        ((8.6, -0.5, -8.0), (11.2, 0.5, 6.0)),
        ((11.2, -0.5, -7.2), (13.8, 0.5, 5.2)),
        ((13.8, -2.5, -4.6), (15.8, 2.5, 2.6)),
        ((-8.6, -0.8, -1.8), (-6.0, 0.8, -0.2)),
        ((-11.2, -0.5, -8.0), (-8.6, 0.5, 6.0)),
        ((-13.8, -0.5, -7.2), (-11.2, 0.5, 5.2)),
        ((-15.8, -2.5, -4.6), (-13.8, 2.5, 2.6)),
        # Under the cradle: saddle, keel, emitter pad, cross beams, rails, lip.
        ((-3.4, -8.4, 3.6), (3.4, -5.6, 8.0)),
        ((-2.0, -8.4, 8.0), (2.0, -7.0, 33.0)),
        ((-2.6, -8.6, 27.2), (2.6, -7.0, 32.8)),
        ((-7.7, -7.8, 9.6), (7.7, -7.0, 11.2)),
        ((7.0, -7.6, BACK), (7.7, -6.2, FACE)),
        ((-7.7, -7.6, BACK), (-7.0, -6.2, FACE)),
        ((-7.7, -8.6, 33.0), (7.7, -7.0, FACE)),
    ],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def edges(x):
    """(front z, rear z) of a wing panel at |x|."""
    t = (x - ROOT) / (TIP - ROOT)
    return tuple(a + (b - a) * t for a, b in zip(ROOT_Z, TIP_Z))


def panel(s, name, side, x0, x1, share0, share1, thickness, paint):
    """A piece of a wing panel between two shares of its chord."""
    (f0, r0), (f1, r1) = edges(x0), edges(x1)
    points = [(x0, f0 + (r0 - f0) * share0), (x1, f1 + (r1 - f1) * share0),
              (x1, f1 + (r1 - f1) * share1), (x0, f0 + (r0 - f0) * share1)]
    points = [(side * x, z) for x, z in points]
    s.plate(name, points if side > 0 else points[::-1], 0.0, thickness, paint)


def body(s):
    core(s)
    for side in (-1, 1):
        wing(s, side)
    cradle(s)


def core(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Octagonal armoured hull, flat above and below for the turret sockets.
    s.loft("Core", [(-8.0, 3.8, -3.8, 3.8, 1.6), (-4.8, 6.0, -6.0, 6.0, 2.2),
                    (3.6, 6.0, -6.0, 6.0, 2.2), (7.0, 4.8, -5.0, 5.0, 1.8)])
    for side in (-1, 1):
        s.box("Armour", (side * 6.05, 0.0, -0.6), (0.5, 4.6, 7.6), "accent")
        if fine:
            common.decal(s, "ArmourSlit", (side * 6.32, 1.4, -0.6), (0.0, 0.35, 5.6), (side, 0, 0), "window")
            common.decal(s, "ArmourSlit", (side * 6.32, -1.4, 1.1), (0.0, 0.35, 2.2), (side, 0, 0), "window")

    # Sensor eye; its lens is the forward emitter.
    s.cyl("EyeHousing", (0.0, 0.0, -8.9), 3.6, 2.2, "second", segments=10)
    s.cyl("EyeHood", (0.0, 0.0, -10.2), 3.1, 0.9, "accent", segments=10)
    s.cyl("EyeCollar", (0.0, 0.0, -10.75), 2.0, 0.3, "dark", segments=10)
    # A round glass over the square lens of the emitter.
    s.cyl("EyeLens", (0.0, 0.0, -11.65), 1.35, 0.2, "engine", segments=10)

    # Aft hood: brow over the stern with the upward emitter.
    s.loft("Hood", [(3.2, 2.2, 4.6, 6.2, 0.6), (4.2, 2.8, 4.6, 6.6, 0.7),
                    (8.0, 2.8, 4.8, 6.6, 0.7)], "second")
    if fine:
        for side in (-1, 1):
            s.box("HoodBand", (side * 2.65, 5.7, 6.0), (0.4, 0.7, 3.8), "accent")
    if detail:
        for side in (-1, 1):
            s.cyl("Thruster", (side * 2.6, -2.6, 7.2), 0.9, 0.5, "dark", segments=8)
            s.cyl("ThrusterGlow", (side * 2.6, -2.6, 7.5), 0.5, 0.15, "engine", segments=8)


def wing(s, side):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    s.cyl("WingSpar", (side * 7.3, 0.0, -1.0), 0.8, 2.8, "dark", axis="X", segments=6)
    panel(s, "WingFrame", side, ROOT, TIP, 0.0, 1.0, 0.5, "second")
    panel(s, "WingEdge", side, ROOT, TIP, 0.0, 0.08, 0.9, "accent")
    if fine:
        for row in range(3):
            start = 0.11 + row * 0.295
            panel(s, "Cell", side, ROOT + 0.4, TIP - 0.2, start, start + 0.27, 0.8, "canopy")
    else:
        panel(s, "Cell", side, ROOT + 0.4, TIP - 0.2, 0.11, 0.97, 0.8, "canopy")

    # Pod on the tip, flat outwards for the emitter.
    x = side * 14.8
    s.loft("Pod", [(-5.4, 0.6, -1.3, 1.3, 0.3, x), (-3.6, 1.0, -2.5, 2.5, 0.8, x),
                   (1.6, 1.0, -2.5, 2.5, 0.8, x), (3.4, 0.6, -1.3, 1.3, 0.3, x)])
    if not fine:
        return
    s.box("PodLamp", (x, 0.0, -5.6), (0.9, 0.9, 0.5), "warn")
    s.box("PodBand", (x, 0.0, 2.2), (2.1, 3.6, 0.6), "accent")
    if detail:
        s.between("Whip", (x, 2.2, 1.0), (x, 6.0, 3.6), 0.16)
        s.between("WingBrace", (side * 5.6, -3.2, 2.4), (side * 10.4, -0.2, 2.8), 0.28)


def cradle(s):
    """Carries the holder cell: saddle, keel, cross beams, rails and end lip."""
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    s.loft("Saddle", [(3.0, 3.4, -6.6, -4.0, 1.0), (7.9, 3.4, -8.4, -4.8, 1.0),
                      (8.3, 3.0, -8.4, -6.6, 0.6), (10.5, 2.4, -8.4, -7.0, 0.4)], "hull")
    s.box("Keel", (0.0, -7.7, 21.5), (4.0, 1.4, 23.0), "second")
    s.box("KeelPad", (0.0, -7.8, 30.0), (5.2, 1.6, 5.6), "dark")
    s.box("CrossBeam", (0.0, -7.4, 10.4), (15.4, 0.8, 1.6), "second")
    for side in (-1, 1):
        s.box("CradleRail", (side * 7.35, -6.9, (BACK + FACE) / 2), (0.7, 1.4, FACE - BACK), "accent")
    s.box("EndLip", (0.0, -7.8, 33.45), (15.4, 1.6, 0.9), "dark")
    if not fine:
        return
    for i in range(7):
        common.decal(s, "LipStripe", (-6.6 + i * 2.2, -7.8, 33.92), (2.2, 1.0, 0.0), (0, 0, 1),
                     "warn" if i % 2 == 0 else "dark")
    for side in (-1, 1):
        s.box("CradleLamp", (side * 7.35, -5.9, 33.4), (0.7, 0.6, 0.8), "engine")
    if detail:
        for side in (-1, 1):
            s.between("CradleStrut", (side * 1.8, -5.7, 4.0), (side * 6.4, -7.7, 10.8), 0.4, "dark")
            s.between("KeelStrut", (side * 1.6, -8.0, 22.0), (side * 7.0, -7.3, 33.2), 0.35, "dark")
