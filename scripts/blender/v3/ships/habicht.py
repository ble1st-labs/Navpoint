"""Habicht (31 u): patrol boat.  Two gun booms reach forward beside a deep
central hull, broad cranked wings and a long tail with twin fins.  The forward
cockpit canopy is the escape capsule for four, the container sits
behind it in the belly."""
from __future__ import annotations

ASSET_ID = "ship.concept.37.patrouille"
NAME = "Habicht"
GROUP = "fleet_v3"
ACCENT = "#3A5A8C"
CLASS = "S"

BELLY, DECK = -2.4, 3.0
BERTH = (0.0, -0.8, 5.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.0, 7.5), "size": 1.2},
    ],
    "decoys": [
        {"at": (3.9, 0.75, 7.5), "out": (1, 0, 0), "size": 0.7},
        {"at": (-3.9, 0.75, 7.5), "out": (-1, 0, 0), "size": 0.7},
    ],
    "turrets": [(0.0, DECK, 0.6)],
    "fixed": [(-8.0, -0.4, -13.0), (8.0, -0.4, -13.0)],
    "projectors": [
        {"at": (-9.2, -0.4, -5.0), "facing": (-1, 0, 0), "radius": 0.45},
        {"at": (9.2, -0.4, -5.0), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, BELLY, 10.2), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, 1.6, 13.0), "facing": (0, 0, 1), "radius": 0.45},
        {"at": (0.0, DECK, 5.0), "facing": (0, 1, 0), "radius": 0.55},
        {"at": (0.0, -0.4, -15.0), "facing": (0, 0, -1), "radius": 0.3},
    ],
    "gear": [(0.0, BELLY, -7.6), (-2.4, BELLY, 10.2), (2.4, BELLY, 10.2)],
    "ground": -3.1,
    "containers": [{"centre": BERTH, "size": (4.0, 3.6, 8.0), "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 2.6, -6.4), "size": 0.5,
        "nozzles": [(-0.65, 1.0, -6.0), (0.65, 1.0, -6.0)],
        "brakes": [(-1.25, 1.9, -6.4), (1.25, 1.9, -6.4)],
    },
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-15.0, 0.55, -0.9, 0.1, 0.12), (-10.0, 2.4, -2.1, 1.6, 0.6), (-8.8, 3.1, BELLY, 2.3, 0.7),
            (-5.0, 3.9, BELLY, DECK, 0.9), (11.4, 3.9, BELLY, DECK, 0.9), (13.0, 3.0, -1.6, 2.4, 0.7)]
    s.loft("Hull", [hull[0], hull[2], hull[3], hull[4]] if far else hull)
    for side in (-1, 1):
        pod = [(-13.0, 0.55, -0.9, 0.1, 0.2, side * 8.0), (-10.0, 1.2, -1.3, 0.6, 0.35, side * 8.0),
               (-2.0, 1.2, -1.3, 0.7, 0.35, side * 8.0), (2.0, 0.6, -0.9, 0.3, 0.2, side * 8.0)]
        s.loft("GunBoom", [pod[0], pod[2]] if far else pod)
        # Cranked wing: the root sweeps forward to the gun boom, the tip back.
        s.plate("Wing", [(side * 3.5, -2.6), (side * 7.2, -5.0), (side * 9.0, -5.0), (side * 12.2, 7.0),
                         (side * 12.2, 9.4), (side * 7.0, 5.4), (side * 3.5, 7.0)], -0.2, 0.5, "second")
        s.plate("TailPlane", [(side * 3.0, 10.2), (side * 7.0, 13.4), (side * 7.0, 15.0), (side * 3.0, 13.8)],
                0.1, 0.35, "accent")
        if far:
            s.box("Fin", (side * 3.4, 4.0, 12.4), (0.3, 2.8, 2.8), "accent")
        else:
            s.loft("Fin", [(8.4, 0.16, 2.2, 3.2, 0.04, side * 3.3), (12.4, 0.16, 2.0, 5.6, 0.04, side * 3.5),
                           (14.0, 0.1, 4.0, 5.5, 0.03, side * 3.6)], "accent")
        s.cyl("MainNozzle", (side * 1.6, 0.2, 13.8), 1.3, 2.6, "dark", radius_top=0.95)
        if far:
            s.box("MainGlow", (side * 1.6, 0.2, 15.15), (1.3, 1.3, 0.12), "engine")
            continue
        s.cyl("MainGlow", (side * 1.6, 0.2, 15.15), 0.8, 0.12, "engine")
        s.box("GunPort", (side * 8.0, -0.4, -13.04), (0.55, 0.5, 0.16), "dark")
        s.plate("WingStripe", [(side * 9.0, -2.6), (side * 11.4, 6.4), (side * 11.4, 7.6), (side * 8.6, -2.6)],
                0.07, 0.08, "accent")
        s.loft("BoomCap", [(-13.05, 0.58, -0.93, 0.13, 0.2, side * 8.0), (-11.6, 0.9, -1.14, 0.38, 0.3, side * 8.0)],
               "accent")
        s.window_row(side * 3.96, 1.3, -3.4, 1.6, side, skip=4)
    canopy = [(-9.4, 0.3, 1.1, 1.8, 0.1), (-6.4, 1.5, 1.8, 4.2, 0.8), (-3.8, 1.5, 2.7, 4.2, 0.8)]
    s.loft("Canopy", canopy[::2] if far else canopy, "canopy")
    if not far:
        s.loft("Spine", [(-3.9, 1.65, 2.6, 4.35, 0.8), (-1.2, 1.0, 2.7, 3.3, 0.25)])
        s.box("CanopyRib", (0.0, 4.22, -5.0), (0.25, 0.14, 2.2), "hull")
        s.rcs((9.3, -0.4, -8.0), (12.0, -0.2, 8.2), 0.45)
    if detail:
        for side in (-1, 1):
            s.box("Intake", (side * 3.95, -0.9, 8.4), (0.4, 0.8, 2.4), "dark")
            s.box("Sensor", (side * 8.0, 0.68, -7.0), (0.5, 0.16, 1.6), "accent")
            for z in (-1.0, 1.0):
                s.box("Seam", (side * 5.6, 0.07, z), (2.6, 0.06, 0.3), "dark")
        s.between("Antenna", (-3.2, 2.7, 1.6), (-3.2, 4.4, 3.2), 0.07)
    s.collision([((0.0, 0.3, -0.5), (7.8, 5.4, 29.0)), ((-8.0, -0.3, -5.5), (2.4, 2.0, 15.0)),
                 ((8.0, -0.3, -5.5), (2.4, 2.0, 15.0)), ((0.0, -0.2, 5.0), (24.4, 0.6, 9.0))])
