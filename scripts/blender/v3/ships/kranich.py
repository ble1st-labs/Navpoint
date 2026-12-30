"""Kranich (90 u): ferry with two deep cabin hulls, a shallow well between them
over the keel deck and a long neck."""
from __future__ import annotations

ASSET_ID = "ship.concept.33.faehre"
NAME = "Kranich"
GROUP = "fleet_v3"
ACCENT = "#D4A93A"
CLASS = "M"

HULL_X = 9.6
SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 0.3, 1.5), "size": 2.2},
    ],
    "decoys": [
        {"at": (15.06, -1.75, 21.5), "out": (1, 0, 0), "size": 1.2},
        {"at": (-15.06, -1.75, 21.5), "out": (-1, 0, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (15.0, 0.3, -10.0), "out": (1, 0, 0), "size": 3.6},
        {"at": (-15.0, 0.3, -10.0), "out": (-1, 0, 0), "size": 3.6},
    ],
    "turrets": [(-HULL_X, 5.5, 0.0), (HULL_X, 5.5, 0.0)],
    "projectors": [
        {"at": (0.0, 4.8, -14.0), "facing": (0, 1, 0), "radius": 1.0, "near": True},
        {"at": (-HULL_X, 0.2, -27.0), "facing": (0, 0, -1), "radius": 0.8, "near": True},
        {"at": (HULL_X, 0.2, -27.0), "facing": (0, 0, -1), "radius": 0.8, "near": True},
        {"at": (0.0, -2.8, 40.0), "facing": (0, 0, 1), "radius": 0.8, "near": True},
        {"at": (-HULL_X, -4.5, -11.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (HULL_X, -4.5, -11.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (0.0, -4.4, 30.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (-15.0, 0.3, 23.0), "facing": (-1, 0, 0), "radius": 0.8},
        {"at": (15.0, 0.3, 23.0), "facing": (1, 0, 0), "radius": 0.8},
    ],
    "drones": [{"kind": "grab", "at": (0.0, 0.5, 40.0), "out": (0, 0, 1)}],
    "containers": [{"centre": (0.0, -2.7, -14.0), "size": SMALL_BOX, "out": (0, -1, 0), "face": -4.5},
                   {"centre": (0.0, -2.5, 8.0), "size": SMALL_BOX, "out": (0, -1, 0), "face": -4.3}],
    "capsules": [{"size": "large", "centre": (side * HULL_X, 4.45, 13.0), "out": (0, 1, 0), "face": 5.5}
                 for side in (-1, 1)],
}


def build(s):
    detail = s.lod == "LOD0"
    # Head and neck: the cockpit sits far ahead of the passenger hulls.
    s.loft("Neck", [(-45.0, 1.2, 1.0, 2.8, 0.35), (-41.5, 3.5, -0.2, 4.4, 1.0), (-37.5, 3.5, -0.2, 4.4, 1.0),
                    (-35.0, 2.2, 0.4, 3.8, 0.5), (-23.0, 2.9, -0.6, 4.2, 0.6), (-18.0, 3.6, 0.4, 4.8, 0.8)])
    s.loft("Canopy", [(-43.8, 1.5, 2.6, 3.9, 0.4), (-40.8, 2.9, 3.2, 5.1, 0.8), (-38.8, 2.8, 3.2, 5.1, 0.8)],
           "canopy")
    if s.lod != "LOD2":
        s.loft("CanopyHood", [(-38.85, 3.0, 3.2, 5.2, 0.8), (-36.0, 2.1, 2.9, 4.5, 0.5)], "second")
        s.loft("NeckBand", [(-32.0, 2.6, -0.14, 4.06, 0.55), (-29.0, 2.73, -0.34, 4.15, 0.6)], "accent")

    s.loft("ForeLink", [(-24.0, 3.4, -2.4, 3.4, 1.0), (-19.0, 6.0, -4.5, 4.8, 0.8),
                        (-9.0, 6.0, -4.5, 4.8, 0.8), (-7.0, 5.0, -3.5, 4.4, 0.8)], "second")
    s.loft("Keel", [(-9.0, 4.6, -4.3, 0.3, 0.5), (23.0, 4.6, -4.3, 0.3, 0.5)], "second")
    s.loft("AftLink", [(22.0, 5.0, -3.4, 4.2, 0.8), (24.0, 5.6, -4.4, 4.8, 1.0), (40.0, 5.6, -4.4, 4.4, 0.8)],
           "second")

    for side in (-1, 1):
        x = side * HULL_X
        s.loft("CabinHull", [(-27.0, 1.6, -1.4, 1.8, 0.5, x), (-18.0, 5.4, -4.5, 5.5, 1.4, x),
                             (36.0, 5.4, -4.5, 5.5, 1.4, x), (41.5, 3.8, -3.2, 4.4, 1.0, x)])
        s.box("RoofLine", (side * 15.03, 3.45, 9.0), (0.14, 0.7, 53.0), "accent")
        if s.lod != "LOD2":
            s.box("WellRim", (side * 5.85, 5.55, 7.5), (0.5, 0.3, 29.0), "accent")
        for y in (-1.4, 2.0):
            s.window_row(side * 15.06, y, -16.0, 34.0, side, skip=6)
        s.window_row(side * 4.14, 1.8, -5.0, 21.0, -side, skip=5)
        s.window_row(side * 3.56, 1.9, -41.2, -37.6, side, skip=9)
        s.cyl("MainNozzle", (x, 0.5, 43.0), 3.1, 3.4, "dark", radius_top=2.4)
        s.cyl("MainGlow", (x, 0.5, 44.8), 2.0, 0.4, "engine")
        s.loft("Fin", [(29.0, 0.25, 5.1, 5.9, 0.05, side * 12.5), (37.0, 0.3, 4.9, 11.0, 0.08, side * 12.5),
                       (40.5, 0.18, 8.5, 10.7, 0.05, side * 12.5)], "accent")
    s.rcs((15.1, -2.2, -16.0), (15.1, -2.2, 33.0), 1.1)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 1.6, 4.2, -36.5), (side * 1.6, 7.8, -34.5), 0.14)
            for z in (21.5, 25.0, 28.5):
                s.box("Radiator", (side * HULL_X, 5.62, z), (6.4, 0.3, 2.2), "dark")
            for z in (-4.0, 7.0, 18.0):
                s.box("WellRib", (side * 4.12, 1.7, z), (0.25, 4.5, 0.7), "dark")
        for z in (26.0, 29.0, 32.0):
            s.box("LinkPlate", (0.0, 4.82, z), (6.4, 0.3, 2.2), "dark")
    s.collision([((-HULL_X, 0.5, 8.0), (10.8, 10.0, 64.0)), ((HULL_X, 0.5, 8.0), (10.8, 10.0, 64.0)),
                 ((0.0, 0.1, -15.0), (9.0, 9.4, 16.0)), ((0.0, 0.2, 31.0), (9.0, 9.2, 18.0)),
                 ((0.0, -2.0, 7.0), (9.0, 4.6, 30.0)), ((0.0, 2.2, -33.0), (5.8, 4.4, 22.0))])
