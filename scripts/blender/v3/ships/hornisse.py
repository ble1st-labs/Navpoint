"""Hornisse (55 u): glass cannon.  Four long gun booms on a thin yoke, a wasp
waist and a banded abdomen with two missile pods standing off its flanks."""
from __future__ import annotations

ASSET_ID = "ship.concept.21.glaskanne"
NAME = "Hornisse"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "M"

INNER_X, OUTER_X, POD_X = 4.6, 10.5, 8.4

LAYOUT = {
    "turrets": [(0.0, 2.6, 10.0)],
    "fixed": [(-OUTER_X, -0.6, -22.0), (-INNER_X, -0.6, -27.5), (INNER_X, -0.6, -27.5), (OUTER_X, -0.6, -22.0)],
    "missiles": [(-POD_X, 0.1, 9.0), (POD_X, 0.1, 9.0)],
    "projectors": [
        {"at": (0.0, -1.6, -3.0), "facing": (0, -1, 0), "radius": 0.8},
        {"at": (0.0, -2.6, 14.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (-10.3, 0.1, 16.0), "facing": (-1, 0, 0), "radius": 0.7},
        {"at": (10.3, 0.1, 16.0), "facing": (1, 0, 0), "radius": 0.7},
    ],
    "gear": [(-7.4, -1.1, -0.6), (7.4, -1.1, -0.6), (-2.8, -2.6, 20.0), (2.8, -2.6, 20.0)],
    "ground": -3.2,
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    core = [(-16.0, 0.3, -0.8, 0.4, 0.1), (-10.0, 1.7, -1.6, 1.6, 0.5), (-4.0, 2.5, -1.6, 2.0, 0.7),
            (3.0, 2.0, -1.6, 1.9, 0.6), (6.0, 1.8, -1.6, 1.8, 0.6), (8.4, 4.6, -2.6, 2.6, 1.0),
            (19.0, 5.0, -2.6, 2.6, 1.0), (22.0, 4.6, -2.6, 2.6, 1.0), (25.0, 3.2, -1.8, 1.8, 0.7)]
    s.loft("Body", core)
    for side in (-1, 1):
        s.plate("Yoke", [(side * 1.6, -7.4), (side * 11.2, -3.6), (side * 11.2, 2.0), (side * 1.6, 3.2)],
                -0.6, 1.0, "second")
        # Gun booms: structural barrels with flush muzzles.
        for x, z0, z1 in ((side * INNER_X, -27.5, 5.0), (side * OUTER_X, -22.0, 4.0)):
            boom = [(z0, 0.6, -1.15, -0.05, 0.2, x), (z0 + 3.0, 1.0, -1.6, 0.4, 0.35, x),
                    (z1 - 4.0, 1.05, -1.6, 0.45, 0.35, x), (z1, 0.6, -1.25, 0.15, 0.2, x)]
            s.loft("Boom", [boom[0], boom[-1]] if far else boom)
            if s.lod != "LOD2":
                s.loft("MuzzleBand", [(z0 + 1.6, 0.86, -1.44, 0.24, 0.28, x), (z0 + 3.4, 1.07, -1.67, 0.47, 0.37, x)],
                       "accent")
                s.cyl("Muzzle", (x, -0.6, z0), 0.42, 0.1, "dark", segments=8)
                s.box("Rail", (x, 0.46, (z0 + z1) / 2 - 1.0), (0.5, 0.16, (z1 - z0) * 0.55), "dark")
        # Missile pod on a short pylon, launcher cells flush in the front face.
        x = side * POD_X
        pod = [(9.0, 1.6, -1.3, 1.5, 0.5, x), (11.0, 1.9, -1.5, 1.7, 0.6, x),
               (21.0, 1.9, -1.5, 1.7, 0.6, x), (23.0, 1.2, -1.0, 1.2, 0.4, x)]
        s.loft("Pod", [pod[0], pod[2]] if far else pod)
        if s.lod == "LOD2":
            s.box("Cell", (x, 0.1, 8.99), (2.2, 2.2, 0.08), "dark")
        else:
            s.loft("PodBand", [(9.6, 1.76, -1.46, 1.66, 0.55, x), (10.8, 1.93, -1.53, 1.73, 0.62, x)], "accent")
            for dx in (-0.65, 0.65):
                for dy in (-0.55, 0.75):
                    s.box("Cell", (x + dx, dy, 8.99), (0.9, 0.9, 0.08), "dark")
            s.cyl("PodGlow", (x, 0.1, 23.05), 0.55, 0.12, "engine", segments=8)
        s.plate("Pylon", [(side * 4.4, 11.6), (side * 7.0, 14.0), (side * 7.0, 19.0), (side * 4.4, 19.8)],
                0.0, 0.8, "dark")
        s.loft("Fin", [(17.0, 0.14, 1.4, 1.9, 0.04, x), (22.0, 0.16, 1.2, 4.0, 0.05, x),
                       (23.6, 0.1, 2.4, 3.8, 0.03, x)], "accent")
        s.cyl("MainNozzle", (side * 1.75, 0.0, 26.0), 1.45, 2.4, "dark", radius_top=1.1)
        s.cyl("MainGlow", (side * 1.75, 0.0, 27.35), 0.9, 0.3, "engine")
    # Hornet bands around the abdomen.
    for z0, z1, hx in ((12.2, 13.6, 4.84), (21.6, 23.0, 4.65)):
        s.loft("Band", [(z0, hx, -2.68, 2.68, 1.02), (z1, hx if z1 < 22.0 else 4.2, -2.68 if z1 < 22.0 else -2.4,
                                                     2.68 if z1 < 22.0 else 2.44, 0.96)], "accent")
    s.loft("Canopy", [(-8.2, 0.5, 1.4, 1.95, 0.1), (-7.0, 1.1, 1.5, 2.8, 0.5), (-5.6, 1.1, 1.7, 2.9, 0.5),
                      (-4.9, 0.9, 1.7, 2.5, 0.2)], "canopy")
    s.box("CapsuleBay", (0.0, 2.66, 17.6), (4.8, 0.14, 7.2), "dark")
    if not far:
        s.rcs((11.9, -0.6, -12.0), (10.7, 0.1, 20.0), 0.8)
    for y in (-1.0, 0.9):
        s.windows_on_loft(core, y, 9.4, 11.6, skip=5)
    s.windows_on_loft(core, -1.4, -9.0, 1.0, skip=4)
    if detail:
        for side in (-1, 1):
            s.between("Antenna", (side * 1.2, 1.7, -10.0), (side * 2.4, 3.6, -13.5), 0.1)
            s.between("Feed", (side * 1.8, 0.6, 4.0), (side * 4.2, 1.4, 9.4), 0.36, "second")
            s.between("Conduit", (side * 2.0, -0.1, -1.6), (side * 10.0, -0.1, -1.6), 0.2)
            for x in (INNER_X, OUTER_X):
                for z in (-15.0, -11.0):
                    s.box("Coil", (side * x, -0.6, z), (2.24, 1.3, 0.7), "second")
            for z in (10.4, 12.0):
                s.box("Vent", (side * 3.0, 2.63, z), (1.2, 0.08, 0.6), "dark")
    s.collision([((0, 0, -6), (5.0, 4.0, 20)), ((0, 0, 16.5), (10.0, 5.2, 19)), ((0, -0.6, -1), (22, 1.0, 9)),
                 ((-INNER_X, -0.6, -11), (2.1, 2.1, 32)), ((INNER_X, -0.6, -11), (2.1, 2.1, 32)),
                 ((-OUTER_X, -0.6, -9), (2.1, 2.1, 26)), ((OUTER_X, -0.6, -9), (2.1, 2.1, 26)),
                 ((-POD_X, 0.1, 16), (3.8, 3.2, 14)), ((POD_X, 0.1, 16), (3.8, 3.2, 14))])
