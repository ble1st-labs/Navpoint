"""Hornisse (55 u): glass cannon.  A slim wasp body with a long glazed nose,
four short gun barrels in fairings on the hull, a banded abdomen and two missile
pods hugging its flanks.  The whole upper bow with the glazing is the escape
capsule for up to eight."""
from __future__ import annotations

ASSET_ID = "ship.concept.21.glaskanne"
NAME = "Hornisse"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "M"

INNER, OUTER, POD_X = (1.5, -1.7, -22.0), (3.4, -0.5, -14.5), 4.9
SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.4, 5.0), "size": 2.2},
    ],
    "decoys": [
        {"at": (6.25, 0.0, 13.0), "out": (1, 0, 0), "size": 1.2},
        {"at": (-6.25, 0.0, 13.0), "out": (-1, 0, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (4.4, -0.1, 4.0), "out": (1, 0, 0), "size": 2.6},
        {"at": (-4.4, -0.1, 4.0), "out": (-1, 0, 0), "size": 2.6},
    ],
    "turrets": [(0.0, 3.4, -1.5)],
    "fixed": [(side * x, y, z) for x, y, z in (OUTER, INNER) for side in (-1, 1)],
    "missiles": [(-POD_X, 0.1, 9.0), (POD_X, 0.1, 9.0)],
    "projectors": [
        {"at": (0.0, -3.4, 0.5), "facing": (0, -1, 0), "radius": 0.8},
        {"at": (0.0, -3.4, 17.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (-4.4, 0.1, 4.6), "facing": (-1, 0, 0), "radius": 0.7},
        {"at": (4.4, 0.1, 4.6), "facing": (1, 0, 0), "radius": 0.7},
        {"at": (0.0, 3.4, 10.0), "facing": (0, 1, 0), "radius": 0.9},
        {"at": (0.0, -0.25, -27.0), "facing": (0, 0, -1), "radius": 0.3},
        {"at": (0.0, 1.85, 25.0), "facing": (0, 0, 1), "radius": 0.4},
    ],
    "gear": [(-1.8, -2.85, -9.0), (1.8, -2.85, -9.0), (-2.6, -3.4, 18.0), (2.6, -3.4, 18.0)],
    "ground": -4.2,
    "containers": [{"centre": (0.0, -1.6, 9.0), "size": SMALL_BOX, "out": (0, -1, 0), "face": -3.4}],
    "cockpit": {
        "at": (0.0, 2.4, -12.0), "size": 0.6,
        "nozzles": [(-0.8, 0.95, -11.5), (0.8, 0.95, -11.5)],
        "brakes": [(-1.6, 1.7, -15.0), (1.6, 1.7, -15.0)],
    },
}

CORE = [(-27.0, 0.55, -0.9, 0.5, 0.15), (-20.0, 1.8, -2.0, 1.6, 0.5), (-10.0, 3.0, -2.8, 2.7, 0.9),
        (-3.0, 3.4, -3.4, 3.4, 1.0), (1.0, 4.4, -3.4, 3.4, 1.2), (19.0, 4.4, -3.4, 3.4, 1.2),
        (25.0, 3.0, -2.2, 2.4, 0.8)]


def section(z, grow):
    """Cross section of the body at z, ``grow`` outside its skin."""
    for a, b in zip(CORE, CORE[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            hx, low, high, chamfer = (a[i] + (b[i] - a[i]) * t for i in range(1, 5))
            return (z, hx + grow, low - grow, high + grow, chamfer)
    raise ValueError(z)


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    s.loft("Body", CORE)
    for side in (-1, 1):
        # Gun fairings on the hull with a short barrel each.
        for name, (x, y, z), end in (("Cheek", OUTER, -1.0), ("Chin", INNER, -10.0)):
            x = side * x
            s.loft(name, [(z + 2.5, 0.55, y - 0.55, y + 0.55, 0.2, x), (z + 5.0, 0.85, y - 0.8, y + 0.8, 0.3, x),
                          (end, 0.6, y - 0.6, y + 0.6, 0.2, x)], "second")
            s.cyl("Barrel", (x, y, z + 1.4), 0.3, 2.8, "dark", segments=8)
            if not far:
                s.cyl("MuzzleBand", (x, y, z + 0.8), 0.4, 0.5, "accent", segments=8)
        # Missile pod against the flank, launcher cells flush in the front face.
        x = side * POD_X
        pod = [(9.0, 1.1, -1.3, 1.5, 0.4, x), (11.0, 1.35, -1.5, 1.7, 0.5, x),
               (20.0, 1.35, -1.5, 1.7, 0.5, x), (23.0, 0.8, -1.0, 1.2, 0.3, x)]
        s.loft("Pod", [pod[0], pod[2]] if far else pod)
        if s.lod == "LOD2":
            s.box("Cell", (x, 0.1, 8.99), (1.6, 2.0, 0.08), "dark")
        else:
            s.loft("PodBand", [(9.6, 1.25, -1.46, 1.66, 0.45, x), (10.8, 1.42, -1.57, 1.77, 0.54, x)], "accent")
            for dx in (-0.45, 0.45):
                for dy in (-0.55, 0.75):
                    s.box("Cell", (x + dx, dy, 8.99), (0.65, 0.9, 0.08), "dark")
            s.cyl("PodGlow", (x, 0.1, 23.05), 0.5, 0.12, "engine", segments=8)
        s.loft("Fin", [(16.0, 0.14, 1.5, 2.0, 0.04, x), (21.5, 0.16, 1.4, 5.0, 0.05, x),
                       (23.2, 0.1, 2.8, 4.8, 0.03, x)], "accent")
        s.cyl("MainNozzle", (side * 1.45, 0.0, 25.6), 1.3, 2.4, "dark", radius_top=1.0)
        s.cyl("MainGlow", (side * 1.45, 0.0, 26.95), 0.8, 0.3, "engine")
    # Hornet bands around the abdomen.
    for z0, z1 in ((19.2, 20.6), (21.8, 23.2)):
        s.loft("Band", [section(z0, 0.08), section(z1, 0.08)], "accent")
    # The long glazed nose that names the ship.
    s.loft("Canopy", [(-19.0, 0.6, 1.2, 2.2, 0.2), (-15.0, 1.6, 1.6, 3.5, 0.6), (-8.0, 2.0, 2.2, 4.4, 0.8),
                      (-5.4, 1.8, 2.4, 4.3, 0.6)], "canopy")
    if not far:
        s.loft("CanopyHood", [(-5.45, 2.0, 2.4, 4.45, 0.6), (-3.4, 1.4, 2.6, 3.7, 0.3)], "second")
        s.rcs((2.6, -1.2, -16.0), (3.7, -0.4, 23.6), 0.8)
    for side in (-1, 1):
        s.window_row(side * 4.46, 1.0, 1.6, 2.8, side, skip=5)
        s.window_row(side * 4.46, -1.2, 1.6, 2.8, side, skip=5)
        s.window_row(side * 4.46, 1.6, 6.4, 8.0, side, skip=5)
    s.windows_on_loft(CORE, -1.2, -9.0, -2.0, skip=4)
    if detail:
        for side in (-1, 1):
            s.between("Antenna", (side * 1.2, 1.9, -18.0), (side * 2.4, 4.0, -21.0), 0.1)
            for z in (10.0, 17.0):
                s.box("Vent", (side * 2.85, 3.42, z), (0.7, 0.1, 1.8), "dark")
    s.collision([((0, 0, -15), (6.0, 5.6, 24)), ((0, 0, 11), (8.8, 6.8, 28)),
                 ((-POD_X, 0.1, 16), (2.7, 3.2, 14)), ((POD_X, 0.1, 16), (2.7, 3.2, 14))])
