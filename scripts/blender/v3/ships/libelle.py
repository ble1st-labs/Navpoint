"""Libelle (32 u): small gas collector, variant of the Maulwurf.  An oval intake
funnel replaces the laser head and two smooth pressure tanks lie flush on the
flanks.  The cab is the escape capsule.  Gas itself is not in the game yet."""
from __future__ import annotations

ASSET_ID = "ship.concept.38.kleingassammler"
NAME = "Libelle"
GROUP = "fleet_v3"
ACCENT = "#1F9E9A"
CLASS = "S"

BELLY, DECK = -3.0, 4.2
CONTAINER = (0.0, -1.4, -2.4)
TANK_X = 7.4

LAYOUT = {
    "utility": [
        {"at": (0.0, 4.2, 4.2), "size": 1.2},
    ],
    "decoys": [
        {"at": (6.2, 2.9, 8.6), "out": (1, 0, 0), "size": 0.7},
        {"at": (-6.2, 2.9, 8.6), "out": (-1, 0, 0), "size": 0.7},
    ],
    "turrets": [(0.0, DECK, -0.6)],
    "projectors": [
        {"at": (0.0, 2.7, -10.6), "facing": (0, 0, -1), "radius": 0.55},
        {"at": (-9.3, 0.4, 1.6), "facing": (-1, 0, 0), "radius": 0.45},
        {"at": (9.3, 0.4, 1.6), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, BELLY, -7.7), "facing": (0, -1, 0), "radius": 0.5},
        {"at": (0.0, DECK, 8.8), "facing": (0, 1, 0), "radius": 0.5},
        {"at": (0.0, -0.8, 12.4), "facing": (0, 0, 1), "radius": 0.5},
    ],
    "containers": [{"centre": CONTAINER, "size": (4.0, 3.6, 8.0), "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 3.9, -6.8), "size": 0.45,
        "nozzles": [(-1.0, 2.5, -6.2), (1.0, 2.5, -6.2)],
        "brakes": [(-1.9, 3.5, -7.0), (1.9, 3.5, -7.0)],
    },
    "gear": [(-4.3, BELLY, -4.5), (4.3, BELLY, -4.5), (-4.3, BELLY, 7.6), (4.3, BELLY, 7.6)],
    "ground": -3.8,
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-11.0, 3.2, -2.3, 2.0, 0.7), (-8.6, 5.4, BELLY, 3.4, 0.8), (-7.0, 6.2, BELLY, DECK, 0.8),
            (11.0, 6.2, BELLY, DECK, 0.8), (12.4, 5.0, -2.0, 3.0, 0.7)]
    s.loft("Hull", [hull[0], hull[2], hull[3], hull[4]] if far else hull)
    # Oval intake under the chin, wider than high.
    s.loft("Funnel", [(-14.2, 3.6, -3.0, -0.4, 1.0), (-10.6, 2.2, -2.6, -0.8, 0.7)], "second")
    if not far:
        s.loft("FunnelLip", [(-14.5, 3.8, -3.15, -0.25, 1.1), (-14.1, 3.8, -3.15, -0.25, 1.1)],
               "accent")
    s.box("FunnelMouth", (0.0, -1.7, -14.56), (5.4, 1.9, 0.08), "dark")
    for side in (-1, 1):
        # Smooth pressure tank flush on the flank.
        x = side * TANK_X
        tank = [(-4.6, 0.7, -0.5, 1.3, 0.3, x), (-2.8, 1.9, -1.6, 2.4, 0.9, x), (6.0, 1.9, -1.6, 2.4, 0.9, x),
                (7.8, 0.7, -0.5, 1.3, 0.3, x)]
        s.loft("Tank", [tank[1], tank[2]] if far else tank)
        if not far:
            for z in (-1.6, 4.8):
                s.loft("TankBand", [(z - 0.4, 1.98, -1.68, 2.48, 0.94, x), (z + 0.4, 1.98, -1.68, 2.48, 0.94, x)],
                       "accent")
        if far:
            s.box("Engine", (side * 3.0, 1.7, 12.8), (3.0, 3.0, 6.0))
            s.box("EngineGlow", (side * 3.0, 1.7, 15.9), (1.7, 1.7, 0.2), "engine")
        else:
            s.nacelle(side * 3.0, 1.7, 9.6, 16.0, 1.7)
    canopy = [(-9.8, 1.3, 2.2, 3.1, 0.15), (-7.0, 2.2, 3.4, 5.8, 0.8), (-4.6, 2.2, 3.9, 5.8, 0.8)]
    s.loft("Canopy", [canopy[0], canopy[2]] if far else canopy, "canopy")
    if not far:
        s.loft("Hood", [(-4.7, 2.4, 3.9, 6.0, 0.8), (-2.4, 1.6, 3.9, 4.5, 0.2)])
        s.box("CanopyRib", (0.0, 5.82, -5.8), (0.3, 0.14, 2.2), "hull")
        s.box("CanopyBow", (0.0, 5.82, -6.8), (3.0, 0.16, 0.3), "hull")
        for side in (-1, 1):
            s.window_row(side * 6.26, 1.6, -5.8, -3.6, side, skip=5)
    if detail:
        s.rcs((6.3, -0.9, -5.6), (6.3, -0.9, 9.4), 0.5)
        for side in (-1, 1):
            s.between("GasFeed", (side * 6.6, 2.3, 0.0), (side * 4.8, 4.0, -1.2), 0.35, "second")
            s.box("Lamp", (side * 3.6, 2.8, -8.45), (1.2, 0.35, 0.5), "window")
            s.box("Vent", (side * 4.6, DECK + 0.01, 10.0), (1.6, 0.1, 0.8), "dark")
    elif not far:
        for x, y, z in ((6.3, -0.9, -5.6), (6.3, -0.9, 9.4)):
            for side in (-1, 1):
                s.box("RcsBlock", (side * x, y, z), (0.75, 0.75, 0.75), "second")
    s.collision([((0.0, 0.6, 0.5), (12.4, 7.2, 23.0)), ((0.0, -1.7, -12.6), (7.6, 2.8, 4.0)),
                 ((-TANK_X, 0.4, 1.6), (3.8, 4.0, 12.4)), ((TANK_X, 0.4, 1.6), (3.8, 4.0, 12.4)),
                 ((0.0, 1.7, 13.5), (9.6, 3.4, 5.0))])
