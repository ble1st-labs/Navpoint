"""Passat (64 u, class M): patrol spear with a forked bow (two gun booms beside
a needle nose), mirrored turret sponsons and two nacelles on pylons."""
from __future__ import annotations

ASSET_ID = "ship.concept.19.kuestenspeer"
NAME = "Passat"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "M"

SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.91, -10.5), "size": 2.2},
    ],
    "decoys": [
        {"at": (10.2, -0.25, 12.0), "out": (1, 0, 0), "size": 1.2},
        {"at": (-10.2, -0.25, 12.0), "out": (-1, 0, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (10.2, 0.0, -6.5), "out": (1, 0, 0), "size": 3.0},
        {"at": (-10.2, 0.0, -6.5), "out": (-1, 0, 0), "size": 3.0},
    ],
    "turrets": [(-7.4, 3.4, -9.0), (7.4, 3.4, -9.0)],
    "fixed": [(-7.4, -0.8, -32.0), (7.4, -0.8, -32.0)],
    "projectors": [
        {"at": (-12.5, 0.0, 14.0), "facing": (0, 0, -1), "radius": 0.8, "near": True},
        {"at": (12.5, 0.0, 14.0), "facing": (0, 0, -1), "radius": 0.8, "near": True},
        {"at": (0.0, 1.0, 29.0), "facing": (0, 0, 1), "radius": 0.8, "near": True},
        {"at": (0.0, -4.5, -3.0), "facing": (0, -1, 0), "radius": 0.9},
        {"at": (0.0, -4.5, 14.0), "facing": (0, -1, 0), "radius": 0.7},
        {"at": (0.0, 3.8, 15.0), "facing": (0, 1, 0), "radius": 0.9},
        {"at": (-10.2, 0.2, -9.0), "facing": (-1, 0, 0), "radius": 0.6},
        {"at": (10.2, 0.2, -9.0), "facing": (1, 0, 0), "radius": 0.6},
    ],
    "drones": [
        {"kind": "guard", "at": (-10.2, 0.6, 1.0), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (10.2, 0.6, 1.0), "out": (1, 0, 0)},
    ],
    "gear": [(0.0, -4.5, -12.0), (-3.0, -4.5, 19.0), (3.0, -4.5, 19.0)],
    "ground": -5.2,
    "containers": [{"centre": (side * 2.45, -2.7, 5.0), "size": SMALL_BOX, "out": (0, -1, 0), "face": -4.5}
                   for side in (-1, 1)],
    "capsules": [{"size": "medium", "centre": (side * 2.65, 2.6, 8.0), "out": (0, 1, 0), "face": 3.8}
                 for side in (-1, 1)],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    spine = [(-32.0, 0.35, -1.6, -0.4, 0.1), (-22.0, 2.8, -3.2, 1.6, 0.9), (-12.0, 6.4, -4.5, 3.8, 1.2),
             (22.0, 6.4, -4.5, 3.8, 1.2), (29.0, 4.4, -3.2, 3.0, 1.0)]
    s.loft("Spine", spine)
    for side in (-1, 1):
        x = side * 7.4
        s.loft("Sponson", [(-17.0, 1.2, -1.8, 2.0, 0.4, side * 6.4), (-12.0, 2.8, -3.4, 3.4, 1.0, x),
                           (13.0, 2.8, -3.4, 3.4, 1.0, x), (18.0, 1.2, -2.0, 2.4, 0.4, side * 6.0)])
        s.loft("GunBoom", [(-31.0, 0.6, -1.5, -0.1, 0.2, x), (-27.0, 1.3, -2.2, 0.6, 0.5, x),
                           (-14.0, 1.3, -2.2, 0.8, 0.5, x), (-8.0, 0.8, -1.8, 0.4, 0.3, side * 6.8)], "second")
        if not far:
            s.plate("BoomStrut", [(side * 2.6, -18.0), (side * 6.6, -15.0), (side * 6.6, -11.0),
                                  (side * 2.6, -10.5)], -0.7, 0.8, "second")
            s.box("GunPort", (x, -0.8, -31.2), (0.6, 0.55, 1.8), "dark")
            s.box("BoomCap", (x, -0.75, -28.0), (2.3, 2.55, 1.2), "accent")
        s.plate("Pylon", [(side * 5.0, 17.0), (side * 11.5, 22.0), (side * 11.5, 28.0), (side * 5.0, 26.0)],
                0.0, 0.8, "second")
        if far:
            s.cyl("Pod", (side * 12.5, 0.0, 22.8), 2.2, 18.0, "hull")
            s.cyl("PodGlow", (side * 12.5, 0.0, 31.9), 1.3, 0.2, "engine")
        else:
            s.nacelle(side * 12.5, 0.0, 14.0, 32.0, 2.2)
            s.plate("Stripe", [(side * 6.6, 19.6), (side * 10.6, 22.9), (side * 10.6, 24.4), (side * 6.6, 21.4)],
                    0.42, 0.08, "accent")
        if not far:
            s.cyl("MainNozzle", (side * 2.1, -0.3, 29.6), 1.6, 1.4, "dark", radius_top=1.25)
            s.cyl("MainGlow", (side * 2.1, -0.3, 30.4), 1.0, 0.2, "engine")
    s.loft("Fin", [(21.0, 0.2, 3.4, 4.0, 0.05), (27.0, 0.28, 2.8, 8.0, 0.08), (29.5, 0.16, 5.2, 7.8, 0.05)],
           "accent")
    # Small bridge: a glazed deck between the two turrets.
    s.loft("BridgeGlass", [(-8.0, 1.0, 3.6, 4.2, 0.15), (-6.4, 1.9, 3.6, 5.3, 0.6), (-4.0, 1.9, 3.6, 5.3, 0.6)],
           "canopy")
    if not far:
        s.loft("BridgeHood", [(-4.0, 2.1, 3.6, 5.45, 0.6), (0.8, 1.3, 3.6, 4.3, 0.2)])
    s.rcs((8.9, -0.8, -21.0), (14.5, 0.0, 27.0), 0.8)
    # Deck rows on the sponson faces, clear of the drone doors, and aft on the spine.
    for side in (-1, 1):
        s.window_row(side * 10.26, 0.6, 7.6, 12.0, side, skip=5)
        s.window_row(side * 10.26, -2.0, -11.0, -5.6, side, skip=4)
        s.window_row(side * 10.26, -2.0, 7.6, 12.0, side, skip=4)
        s.window_row(side * 6.46, 1.6, 18.4, 21.6, side, skip=5)
    if not far:
        for side in (-1, 1):
            s.box("SponsonStripe", (side * 7.4, 3.42, 5.0), (0.6, 0.08, 14.0), "accent")
    if detail:
        for side in (-1, 1):
            s.between("Antenna", (side * 2.4, 3.6, 23.0), (side * 3.4, 6.6, 26.0), 0.1)
            s.box("Intake", (side * 12.5, 2.2, 19.0), (1.2, 0.3, 3.4), "dark")
            for z in (18.0, 20.0, 22.0):
                s.box("Vent", (side * 2.2, 3.82, z), (1.8, 0.12, 0.7), "dark")
        s.box("Sensor", (0.0, -0.9, -31.0), (0.5, 0.5, 2.4), "dark")
        s.box("BowPlate", (0.0, 3.84, -10.5), (3.6, 0.14, 2.6), "second")
    s.collision([((0, -0.4, 3), (12.8, 8.2, 40)), ((0, -0.8, -23), (5.0, 4.4, 18)),
                 ((-7.4, -0.7, -22), (2.8, 3.0, 20)), ((7.4, -0.7, -22), (2.8, 3.0, 20)),
                 ((-8.4, 0, 1), (3.6, 6.8, 30)), ((8.4, 0, 1), (3.6, 6.8, 30)),
                 ((-12.5, 0, 23), (4.4, 4.4, 18)), ((12.5, 0, 23), (4.4, 4.4, 18))])
