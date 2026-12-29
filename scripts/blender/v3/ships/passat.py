"""Passat (64 u, class M): patrol spear with a forked bow (two gun booms beside
a needle nose), staggered turret sponsons and two nacelles on pylons."""
from __future__ import annotations

ASSET_ID = "ship.concept.19.kuestenspeer"
NAME = "Passat"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "M"

SMALL_BOX = (4.0, 3.6, 8.0)
BERTH = (0.0, -2.4, 8.0)

LAYOUT = {
    "turrets": [(-6.0, 3.2, -8.0), (6.0, 3.2, 16.0)],
    "fixed": [(-7.4, -0.8, -32.0), (7.4, -0.8, -32.0)],
    "projectors": [
        {"at": (0.0, -4.0, -3.0), "facing": (0, -1, 0), "radius": 0.9},
        {"at": (0.0, -4.0, 15.5), "facing": (0, -1, 0), "radius": 0.7},
        {"at": (0.0, 3.2, 12.0), "facing": (0, 1, 0), "radius": 0.9},
        {"at": (-9.0, 0.1, 1.2), "facing": (-1, 0, 0), "radius": 0.6},
        {"at": (9.0, 0.1, 19.6), "facing": (1, 0, 0), "radius": 0.6},
    ],
    "drones": [
        {"kind": "guard", "at": (-9.0, 0.1, -4.0), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (9.0, 0.1, 11.4), "out": (1, 0, 0)},
    ],
    "gear": [(0.0, -4.0, -9.0), (-2.6, -4.0, 19.0), (2.6, -4.0, 19.0)],
    "ground": -4.65,
    "containers": [{"centre": BERTH, "size": SMALL_BOX}],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    spine = [(-32.0, 0.35, -1.6, -0.4, 0.1), (-22.0, 2.4, -2.8, 1.2, 0.8), (-12.0, 4.8, -4.0, 3.2, 1.3),
             (22.0, 4.8, -4.0, 3.2, 1.3), (29.0, 3.6, -3.0, 2.6, 1.0)]
    body = s.loft("Spine", spine)
    if far:
        s.box("Berth", (0.0, -4.0, BERTH[2]), (4.6, 0.1, 8.4), "dark")
    else:
        s.niche([body], BERTH, SMALL_BOX, -4.0)
    # One sponson per turret: port reaches forward, starboard aft.
    s.loft("PortSponson", [(-17.0, 1.4, -1.6, 1.8, 0.4, -5.6), (-11.0, 3.2, -3.0, 3.2, 1.0, -5.8),
                           (3.0, 3.2, -3.0, 3.2, 1.0, -5.8), (9.0, 1.2, -2.0, 2.2, 0.4, -4.4)])
    s.loft("StarboardSponson", [(3.0, 1.2, -2.0, 2.2, 0.4, 4.4), (9.0, 3.2, -3.0, 3.2, 1.0, 5.8),
                                (22.0, 3.2, -3.0, 3.2, 1.0, 5.8), (27.0, 1.6, -2.0, 2.4, 0.5, 4.4)])
    for side in (-1, 1):
        x = side * 7.4
        s.loft("GunBoom", [(-31.0, 0.6, -1.5, -0.1, 0.2, x), (-27.0, 1.3, -2.2, 0.6, 0.5, x),
                           (-14.0, 1.3, -2.2, 0.8, 0.5, x), (-8.0, 0.8, -1.8, 0.4, 0.3, side * 6.8)], "second")
        s.plate("BoomStrut", [(side * 2.6, -18.0), (side * 6.6, -15.0), (side * 6.6, -11.0), (side * 2.6, -10.5)],
                -0.7, 0.8, "second")
        if not far:
            s.box("GunPort", (x, -0.8, -31.2), (0.6, 0.55, 1.8), "dark")
        s.box("BoomCap", (x, -0.75, -28.0), (2.3, 2.4 if far else 2.55, 1.2), "accent")
        s.plate("Pylon", [(side * 4.0, 17.0), (side * 11.5, 22.0), (side * 11.5, 28.0), (side * 4.0, 26.0)],
                0.0, 0.8, "second")
        if far:
            s.cyl("Pod", (side * 12.5, 0.0, 22.8), 2.0, 18.0, "hull")
            s.cyl("PodGlow", (side * 12.5, 0.0, 31.9), 1.2, 0.2, "engine")
        else:
            s.nacelle(side * 12.5, 0.0, 14.0, 32.0, 2.0)
            s.plate("Stripe", [(side * 5.0, 19.2), (side * 10.6, 22.9), (side * 10.6, 24.4), (side * 5.0, 21.0)],
                    0.42, 0.08, "accent")
        if not far:
            s.cyl("MainNozzle", (side * 1.8, -0.2, 29.6), 1.3, 1.4, "dark", radius_top=1.0)
            s.cyl("MainGlow", (side * 1.8, -0.2, 30.4), 0.8, 0.2, "engine")
    s.loft("Fin", [(21.0, 0.2, 2.8, 3.4, 0.05), (27.0, 0.28, 2.4, 7.2, 0.08), (29.5, 0.16, 4.6, 7.0, 0.05)],
           "accent")
    # Small bridge: a glazed deck of under 4 u between the two turrets.
    s.loft("BridgeGlass", [(-7.0, 1.0, 3.0, 3.6, 0.15), (-5.6, 1.8, 3.1, 4.6, 0.6), (-3.6, 1.8, 3.1, 4.6, 0.6)],
           "canopy")
    s.loft("BridgeHood", [(-3.6, 2.0, 3.1, 4.75, 0.6), (0.0, 1.2, 3.1, 3.7, 0.2)])
    s.box("CapsuleBay", (0.0, 3.22, 5.5), (4.6, 0.14, 7.6), "dark")
    s.rcs((8.9, -0.8, -21.0), (14.5, 0.0, 27.0), 0.8)
    # Deck rows on the sponson faces and the exposed spine flanks.
    s.window_row(-9.06, 0.2, 4.2, 6.4, -1, skip=6)
    s.window_row(-9.06, -1.8, -10.4, -7.4, -1, skip=4)
    s.window_row(-9.06, -1.8, -0.8, 2.6, -1, skip=4)
    s.window_row(9.06, -1.8, 16.5, 21.6, 1, skip=4)
    s.window_row(-4.86, 0.2, 10.0, 17.0, -1, skip=4)
    s.window_row(4.86, 0.2, -10.0, 2.0, 1, skip=4)
    if not far:
        s.box("SponsonStripe", (-8.0, 3.22, -2.5), (0.6, 0.08, 8.0), "accent")
        s.box("SponsonStripe", (8.0, 3.22, 11.0), (0.6, 0.08, 4.0), "accent")
    if detail:
        for side in (-1, 1):
            s.between("Antenna", (side * 2.4, 3.1, 23.0), (side * 3.4, 6.0, 26.0), 0.1)
            s.box("Intake", (side * 12.5, 2.0, 19.0), (1.2, 0.3, 3.4), "dark")
            for z in (20.0, 22.0, 24.0):
                s.box("Vent", (side * 1.9, 3.24, z), (1.8, 0.1, 0.7), "dark")
        s.box("Sensor", (0.0, -0.9, -31.0), (0.5, 0.5, 2.4), "dark")
        s.box("BowPlate", (0.0, 3.26, -10.0), (3.6, 0.14, 3.0), "second")
    s.collision([((0, -0.4, -2), (9.6, 7.2, 46)), ((0, -0.8, -24), (4.0, 3.6, 16)),
                 ((-7.4, -0.7, -20), (2.8, 3.0, 24)), ((7.4, -0.7, -20), (2.8, 3.0, 24)),
                 ((-7.0, 0.1, -4), (4.0, 6.2, 20)), ((7.0, 0.1, 15), (4.0, 6.2, 18)),
                 ((-12.5, 0, 23), (4.0, 4.0, 18)), ((12.5, 0, 23), (4.0, 4.0, 18))])
