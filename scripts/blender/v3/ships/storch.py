"""Storch (32 u): rescue boat.  A forked bow takes escape capsules in between
its two prongs, engines sit on white wings carrying the red cross.  The bridge
canopy above the fork is the escape capsule for all six, one small container sits aft."""
from __future__ import annotations

ASSET_ID = "ship.concept.35.rettung"
NAME = "Storch"
GROUP = "fleet_v3"
ACCENT = "#C8372D"
CLASS = "S"
WHITE = "#E8EAE6"

BELLY, DECK = -2.6, 3.8
HALF = 5.6
BERTH = (0.0, -1.0, 7.4)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.8, 5.5), "size": 1.2},
    ],
    "decoys": [
        {"at": (5.6, 2.5, 7.5), "out": (1, 0, 0), "size": 0.7},
        {"at": (-5.6, 2.5, 7.5), "out": (-1, 0, 0), "size": 0.7},
    ],
    "turrets": [(0.0, DECK, 1.6)],
    "projectors": [
        # The bow projector pulls capsules into the fork.
        {"at": (0.0, 1.1, -8.0), "facing": (0, 0, -1), "radius": 0.5},
        {"at": (-6.88, -0.3, -8.6), "facing": (-1, 0, 0), "radius": 0.55},
        {"at": (6.88, -0.3, -8.6), "facing": (1, 0, 0), "radius": 0.55},
        {"at": (0.0, BELLY, -4.0), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, BELLY, 1.4), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, 0.2, 14.0), "facing": (0, 0, 1), "radius": 0.5},
        {"at": (0.0, DECK, 8.0), "facing": (0, 1, 0), "radius": 0.6},
    ],
    "drones": [{"kind": "grab", "at": (HALF, 0.4, 0.4), "out": (1, 0, 0)}],
    "containers": [{"centre": BERTH, "size": (4.0, 3.6, 8.0), "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 3.4, -5.2), "size": 0.55,
        "nozzles": [(-0.9, 2.1, -5.0), (0.9, 2.1, -5.0)],
        "brakes": [(-1.8, 3.1, -5.4), (1.8, 3.1, -5.4)],
    },
    "gear": [(-3.9, BELLY, -2.5), (3.9, BELLY, -2.5), (-3.9, BELLY, 10.0), (3.9, BELLY, 10.0)],
    "ground": -3.4,
}


def rcs(s, front, rear, size):
    """Thruster blocks; LOD1 drops the nozzles to stay inside its budget."""
    if s.lod == "LOD0":
        s.rcs(front, rear, size)
        return
    for x, y, z in (front, rear):
        for side in (-1, 1):
            s.box("RcsBlock", (side * x, y, z), (size * 1.5,) * 3, "second")


def build(s):
    s.paint["hull"] = WHITE
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-8.0, 4.8, -2.2, 2.6, 0.8), (-6.4, HALF, BELLY, DECK, 0.8), (12.6, HALF, BELLY, DECK, 0.8),
            (14.0, 4.2, -1.8, 2.8, 0.7)]
    s.loft("Hull", hull[:3] if far else hull)
    for side in (-1, 1):
        # Fork prongs: the inner faces stay parallel at x = +-3.8.
        prong = [(-16.0, 0.7, -1.2, 0.0, 0.25, side * 4.5), (-12.0, 1.3, -1.8, 0.8, 0.35, side * 5.1),
                 (-7.6, 1.6, -2.0, 1.4, 0.4, side * 5.4),
                 (-5.0, 0.45, -1.4, 0.6, 0.15, side * 4.9)]
        if far:
            s.plate("Prong", [(side * 4.0, -16.0), (side * 5.0, -16.0), (side * 6.8, -7.6), (side * 4.4, -5.0)],
                    -0.4, 2.4)
        else:
            s.loft("Prong", prong)
        # Behind the sliding drone door, whose halves reach z = 5.7.
        wing = [(side * 5.4, 5.8), (side * 13.2, 12.4), (side * 13.2, 14.4), (side * 5.4, 13.0)]
        s.plate("Wing", wing, -0.2, 0.5)
        if far:
            s.cyl("Engine", (side * 10.4, 0.0, 10.5), 1.35, 11.0)
            s.quad("EngineGlow", [(side * 10.4 - 0.7, -0.7, 16.05), (side * 10.4 + 0.7, -0.7, 16.05),
                                  (side * 10.4 + 0.7, 0.7, 16.05), (side * 10.4 - 0.7, 0.7, 16.05)], "engine")
            continue
        s.nacelle(side * 10.4, 0.0, 5.0, 16.0, 1.35)
        s.plate("WingTip", [(side * 11.8, 11.2), (side * 13.25, 12.44), (side * 13.25, 14.45), (side * 11.8, 14.15)],
                -0.2, 0.55, "accent")
        # Red cross on each wing.
        s.box("CrossBar", (side * 7.4, 0.08, 10.4), (2.4, 0.12, 0.8), "accent")
        s.box("CrossPost", (side * 7.4, 0.08, 10.4), (0.8, 0.14, 2.4), "accent")
        s.loft("ProngTip", [(-16.05, 0.73, -1.23, 0.03, 0.25, side * 4.5),
                            (-14.4, 0.97, -1.47, 0.35, 0.3, side * 4.74)], "accent")
        for z in (-14.0, -11.8, -9.6):
            s.box("GuideLamp", (side * 3.79, 0.2, z), (0.1, 0.25, 0.9), "window")
        # Red flank stripe; on starboard it starts behind the drone door.
        z0 = -4.6 if side < 0 else 6.0
        s.box("Stripe", (side * (HALF + 0.03), 1.6, (z0 + 11.8) / 2), (0.12, 0.7, 11.8 - z0), "accent")
        s.window_row(side * (HALF + 0.06), 0.3, 6.2, 11.0, side, skip=4)
        s.cyl("MainNozzle", (side * 2.0, 0.2, 14.3), 1.0, 0.8, "dark", radius_top=0.75)
        s.cyl("MainGlow", (side * 2.0, 0.2, 14.75), 0.6, 0.1, "engine")
    s.window_row(-(HALF + 0.06), 0.3, -3.6, 4.0, -1, skip=4)
    if not far:
        s.box("AirlockFrame", (0.0, -0.6, -8.03), (3.0, 2.5, 0.08), "accent")
        s.box("Airlock", (0.0, -0.6, -8.08), (2.4, 2.1, 0.1), "dark")
    # Small glazed cockpit above the fork.
    canopy = [(-7.6, 1.3, 2.0, 2.8, 0.15), (-5.4, 2.1, 3.0, 5.1, 0.8), (-3.0, 2.1, 3.5, 5.1, 0.8)]
    if far:
        s.quad("Canopy", [(-2.1, 5.1, -3.0), (2.1, 5.1, -3.0), (1.3, 2.8, -7.6), (-1.3, 2.8, -7.6)], "canopy")
    else:
        s.loft("Canopy", canopy, "canopy")
    if not far:
        s.loft("Hood", [(-3.1, 2.3, 3.5, 5.3, 0.8), (-0.8, 1.6, 3.6, 4.1, 0.2)])
        s.box("CanopyRib", (0.0, 5.12, -4.2), (0.3, 0.14, 2.0), "hull")
    for side in (-1, 1):
        if far:
            s.box("Fin", (side * 3.9, 4.6, 11.8), (0.35, 2.8, 2.6), "accent")
        else:
            s.loft("Fin", [(10.0, 0.2, 3.6, 4.2, 0.05, side * 3.9), (12.0, 0.2, 3.4, 6.2, 0.05, side * 3.9),
                           (13.4, 0.14, 4.6, 6.1, 0.04, side * 3.9)], "accent")
    if not far:
        rcs(s, (6.95, -0.3, -10.2), (11.8, -0.2, 13.0), 0.45)
    if detail:
        s.between("Antenna", (-4.3, 3.6, 3.0), (-4.3, 6.0, 4.5), 0.07)
        for side in (-1, 1):
            s.box("Beacon", (side * 3.6, DECK + 0.14, -1.6), (0.6, 0.3, 0.6), "accent")
            for z in (5.4, 7.4, 9.4):
                s.box("Vent", (side * 3.5, DECK + 0.01, z), (0.9, 0.1, 0.6), "dark")
    s.collision([((0.0, 0.6, 3.0), (11.2, 6.4, 22.0)), ((-5.3, -0.4, -12.0), (3.0, 3.0, 8.0)),
                 ((5.3, -0.4, -12.0), (3.0, 3.0, 8.0)), ((-10.4, 0.0, 10.5), (2.8, 2.8, 11.0)),
                 ((10.4, 0.0, 10.5), (2.8, 2.8, 11.0))])
