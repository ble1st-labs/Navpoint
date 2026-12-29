"""Storch (32 u): rescue boat.  A forked bow takes escape capsules in between
its two prongs, engines sit on white wings carrying the red cross."""
from __future__ import annotations

ASSET_ID = "ship.concept.35.rettung"
NAME = "Storch"
GROUP = "fleet_v3"
ACCENT = "#C8372D"
CLASS = "S"
WHITE = "#E8EAE6"

LAYOUT = {
    "turrets": [(0.0, 2.4, 2.0)],
    "projectors": [
        # The bow projector pulls capsules into the fork.
        {"at": (0.0, 1.1, -8.0), "facing": (0, 0, -1), "radius": 0.5},
        {"at": (-6.34, -0.3, -8.6), "facing": (-1, 0, 0), "radius": 0.55},
        {"at": (6.34, -0.3, -8.6), "facing": (1, 0, 0), "radius": 0.55},
        {"at": (0.0, -2.0, -4.0), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, -2.0, 9.0), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, 0.2, 14.0), "facing": (0, 0, 1), "radius": 0.5},
    ],
    "drones": [{"kind": "grab", "at": (4.8, 0.2, -0.6), "out": (1, 0, 0)}],
    "gear": [(-3.1, -2.0, -2.5), (3.1, -2.0, -2.5), (-3.1, -2.0, 10.0), (3.1, -2.0, 10.0)],
    "ground": -2.6,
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
    hull = [(-8.0, 4.2, -2.0, 1.8, 0.7), (-6.0, 4.8, -2.0, 2.4, 0.7), (12.0, 4.8, -2.0, 2.4, 0.7),
            (14.0, 3.4, -1.4, 1.8, 0.7)]
    s.loft("Hull", [hull[0], hull[1], hull[2], hull[3]] if not far else [hull[0], hull[2], hull[3]])
    for side in (-1, 1):
        # Fork prongs: the inner faces stay parallel at x = +-3.3.
        prong = [(-16.0, 0.7, -1.2, 0.0, 0.25, side * 4.0), (-12.0, 1.3, -1.8, 0.8, 0.35, side * 4.6),
                 (-7.6, 1.6, -2.0, 1.4, 0.4, side * 4.9),
                 (-3.8, 0.45, -1.4, 0.6, 0.15, side * 4.6)]
        s.loft("Prong", [prong[0], prong[2]] if far else prong)
        wing = [(side * 4.6, 3.0), (side * 12.4, 10.5), (side * 12.4, 12.5), (side * 4.6, 10.8)]
        s.plate("Wing", wing, -0.2, 0.5)
        if far:
            s.cyl("Engine", (side * 9.6, 0.0, 10.5), 1.3, 11.0)
            s.box("EngineGlow", (side * 9.6, 0.0, 16.0), (1.4, 1.4, 0.1), "engine")
            continue
        s.nacelle(side * 9.6, 0.0, 5.0, 16.0, 1.3)
        s.plate("WingTip", [(side * 11.0, 9.2), (side * 12.45, 10.6), (side * 12.45, 12.55), (side * 11.0, 12.1)],
                -0.2, 0.55, "accent")
        # Red cross on each wing.
        s.box("CrossBar", (side * 6.6, 0.08, 8.0), (2.4, 0.12, 0.8), "accent")
        s.box("CrossPost", (side * 6.6, 0.08, 8.0), (0.8, 0.14, 2.4), "accent")
        s.loft("ProngTip", [(-16.05, 0.73, -1.23, 0.03, 0.25, side * 4.0),
                            (-14.4, 0.97, -1.47, 0.35, 0.3, side * 4.24)], "accent")
        for z in (-14.0, -11.8, -9.6):
            s.box("GuideLamp", (side * 3.29, 0.2, z), (0.1, 0.25, 0.9), "window")
        # Red flank stripe, interrupted by the drone hatch on starboard.
        z0 = -3.8 if side < 0 else 3.0
        s.box("Stripe", (side * 4.83, 1.15, (z0 + 11.8) / 2), (0.1, 0.6, 11.8 - z0), "accent")
        s.window_row(side * 4.86, 0.1, 3.6, 10.5, side, skip=4)
        s.cyl("MainNozzle", (side * 1.7, 0.2, 14.3), 0.8, 0.8, "dark", radius_top=0.6)
        s.cyl("MainGlow", (side * 1.7, 0.2, 14.75), 0.5, 0.1, "engine")
    s.window_row(-4.86, 0.1, -2.4, 1.6, -1, skip=4)
    if not far:
        s.box("AirlockFrame", (0.0, -0.6, -8.03), (3.0, 2.5, 0.08), "accent")
        s.box("Airlock", (0.0, -0.6, -8.08), (2.4, 2.1, 0.1), "dark")
    # Small glazed cockpit above the fork.
    canopy = [(-7.6, 1.2, 1.4, 1.9, 0.15), (-5.4, 2.0, 1.8, 3.6, 0.8), (-3.6, 2.0, 2.2, 3.6, 0.8)]
    s.loft("Canopy", [canopy[0], canopy[2]] if far else canopy, "canopy")
    if not far:
        s.loft("Hood", [(-3.7, 2.2, 2.2, 3.8, 0.8), (-1.4, 1.6, 2.2, 2.6, 0.2)])
        s.box("CanopyRib", (0.0, 3.62, -4.6), (0.3, 0.14, 2.0), "hull")
        s.box("CapsuleBay", (0.0, 2.42, 7.4), (4.6, 0.14, 6.0), "dark")
    if far:
        s.box("Fin", (0.0, 3.2, 12.4), (0.35, 2.8, 2.6), "accent")
    else:
        s.loft("Fin", [(10.6, 0.2, 2.0, 2.6, 0.05), (12.6, 0.2, 1.8, 4.8, 0.05), (14.0, 0.14, 3.2, 4.7, 0.04)],
               "accent")
        rcs(s, (6.45, -0.3, -10.2), (11.0, -0.2, 13.0), 0.45)
    if detail:
        s.between("Antenna", (-2.6, 2.2, 10.5), (-2.6, 4.6, 12.0), 0.07)
        for side in (-1, 1):
            s.box("Beacon", (side * 2.6, 2.55, -0.6), (0.6, 0.3, 0.6), "accent")
            for z in (5.4, 7.4, 9.4):
                s.box("Vent", (side * 3.4, 2.42, z), (0.9, 0.08, 0.6), "dark")
    s.collision([((0.0, 0.2, 3.0), (9.6, 4.4, 22.0)), ((-4.8, -0.4, -12.0), (3.0, 3.0, 8.0)),
                 ((4.8, -0.4, -12.0), (3.0, 3.0, 8.0)), ((-9.6, 0.0, 10.5), (2.8, 2.8, 11.0)),
                 ((9.6, 0.0, 10.5), (2.8, 2.8, 11.0))])
