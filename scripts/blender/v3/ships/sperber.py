"""Sperber (26 u): interceptor with a deep fuselage.  Two gun pods sit well aft
beside it, swept wings behind them, canted twin fins at the tail.  One small
container in the belly; the canopy is the escape capsule."""
from __future__ import annotations

ASSET_ID = "ship.concept.05.pfeil"
NAME = "Sperber"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "S"

BELLY, DECK = -2.2, 3.0
POD_X = 5.5
BERTH = (0.0, -0.6, -1.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.0, 2.5), "size": 1.2},
    ],
    "decoys": [
        {"at": (3.8, 1.0, 7.0), "out": (1, 0, 0), "size": 0.7},
        {"at": (-3.8, 1.0, 7.0), "out": (-1, 0, 0), "size": 0.7},
    ],
    "fixed": [(-POD_X, -0.2, -4.0), (POD_X, -0.2, -4.0)],
    "projectors": [
        {"at": (0.0, BELLY, 5.6), "facing": (0, -1, 0), "radius": 0.5},
        {"at": (-6.35, -0.2, 0.2), "facing": (-1, 0, 0), "radius": 0.34},
        {"at": (6.35, -0.2, 0.2), "facing": (1, 0, 0), "radius": 0.34},
        {"at": (0.0, DECK, 7.0), "facing": (0, 1, 0), "radius": 0.5},
        {"at": (0.0, -0.25, -13.0), "facing": (0, 0, -1), "radius": 0.3},
        {"at": (0.0, -0.8, 12.4), "facing": (0, 0, 1), "radius": 0.42},
    ],
    "gear": [(0.0, BELLY, -6.8), (-POD_X, -0.8, 7.0), (POD_X, -0.8, 7.0)],
    "ground": -3.2,
    "containers": [{"centre": BERTH, "size": (4.0, 3.6, 8.0), "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 2.3, -3.8), "size": 0.4,
        "nozzles": [(-0.45, 1.3, -4.0), (0.45, 1.3, -4.0)],
        "brakes": [(-0.8, 1.8, -5.6), (0.8, 1.8, -5.6)],
    },
}


def fin(s, name, outline, half, paint):
    """Thin canted blade; ``outline`` is root front, root back, tip back, tip front."""
    vertices = [(x - half, y, z) for x, y, z in outline] + [(x + half, y, z) for x, y, z in outline]
    faces = [(0, 1, 2, 3), (5, 4, 7, 6)]
    faces += [(i, i + 4, (i + 1) % 4 + 4, (i + 1) % 4) for i in range(4)]
    s.mesh(name, vertices, faces, paint)


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-13.0, 0.55, -0.75, 0.25, 0.12), (-8.5, 2.4, -1.9, 1.4, 0.6), (-6.4, 3.3, BELLY, 2.3, 0.7),
            (-3.0, 3.8, BELLY, DECK, 0.9), (10.6, 3.8, BELLY, DECK, 0.9), (12.4, 2.6, -1.5, 2.1, 0.6)]
    s.loft("Fuselage", [hull[0], hull[2], hull[3], hull[4]] if far else hull)
    for side in (-1, 1):
        x = side * POD_X
        # Gun pod with a flush muzzle, set well aft beside the fuselage.
        pod = [(-4.0, 0.42, -0.6, 0.15, 0.12, x), (-2.0, 0.85, -0.8, 0.38, 0.15, x),
               (9.5, 0.85, -0.8, 0.42, 0.15, x), (11.5, 0.45, -0.6, 0.25, 0.15, x)]
        s.loft("Boom", [pod[0], pod[-1]] if far else pod)
        if not far:
            s.cyl("Muzzle", (x, -0.22, -4.0), 0.3, 0.1, "dark", segments=8)
            s.loft("BoomCap", [(-3.0, 0.72, -0.76, 0.34, 0.16, x), (-1.4, 0.9, -0.84, 0.46, 0.18, x)], "accent")
            s.cyl("BoomGlow", (x, -0.2, 11.55), 0.24, 0.12, "engine", segments=8)
        s.plate("WingRoot", [(side * 3.2, 1.0), (side * 5.0, 2.4), (side * 5.0, 7.6), (side * 3.2, 9.2)],
                -0.15, 0.36, "second")
        s.plate("Wing", [(side * 6.0, 1.0), (side * 11.4, 8.6), (side * 11.4, 11.0), (side * 6.0, 7.4)],
                -0.2, 0.28, "hull")
        s.plate("Wingtip", [(side * 10.8, 7.7), (side * 12.4, 10.0), (side * 12.4, 12.6), (side * 10.8, 10.8)],
                -0.2, 0.42, "accent")
        fin(s, "Fin", [(side * 3.2, 2.2, 6.6), (side * 3.2, 2.2, 11.4), (side * 4.4, 5.2, 13.0),
                       (side * 4.4, 5.2, 11.0)], 0.13, "accent")
        if far:
            s.box("MainNozzle", (side * 1.3, 0.3, 12.9), (1.6, 1.5, 1.9), "dark")
            s.box("MainGlow", (side * 1.3, 0.3, 13.94), (0.9, 0.9, 0.14), "engine")
        else:
            s.cyl("MainNozzle", (side * 1.3, 0.3, 12.9), 0.95, 1.9, "dark", radius_top=0.72, segments=10)
            s.cyl("MainGlow", (side * 1.3, 0.3, 13.94), 0.55, 0.14, "engine", segments=8)
    # Bubble canopy on the foredeck.
    canopy = [(-8.0, 0.25, 1.0, 1.55, 0.08), (-5.8, 1.0, 1.7, 3.4, 0.45), (-3.0, 1.05, 2.5, 4.2, 0.5),
              (0.6, 0.5, 2.75, 3.4, 0.15)]
    s.loft("Canopy", [canopy[0], canopy[2], canopy[3]] if far else canopy, "canopy")
    if not far:
        s.rcs((3.75, -0.2, -4.6), (3.9, 0.9, 9.6), 0.34)
        s.box("CanopyBow", (0.0, 4.12, -3.4), (1.7, 0.14, 0.22), "dark")
        for side in (-1, 1):
            s.box("Intake", (side * 2.75, DECK + 0.12, 2.6), (0.7, 0.34, 2.4), "dark")
            s.plate("WingStripe", [(side * 6.8, 3.4), (side * 7.6, 4.5), (side * 7.6, 7.6), (side * 6.8, 7.1)],
                    -0.05, 0.05, "accent")
    if detail:
        for side in (-1, 1):
            s.box("Sensor", (side * 0.45, 0.45, -10.4), (0.14, 0.14, 1.5), "dark")
            for z in (3.4, 4.6):
                s.box("Vent", (side * 3.3, 2.75, z), (0.36, 0.06, 0.6), "dark")
    s.collision([((0, 0.4, -0.5), (7.2, 5.0, 24.0)), ((-POD_X, -0.2, 3.75), (1.7, 1.2, 15.5)),
                 ((POD_X, -0.2, 3.75), (1.7, 1.2, 15.5)), ((0, -0.2, 9.5), (24.0, 0.5, 5.0))])
