"""Kompass (32 u, class S): chisel nose, two side-by-side container berths under
a flat belly and two close engine pods, each framing an open slot."""
from __future__ import annotations

ASSET_ID = "ship.m2.standard"
NAME = "Kompass"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "S"

SMALL_BOX = (4.0, 3.6, 8.0)
BERTHS = ((-2.5, -0.6, 2.0), (2.5, -0.6, 2.0))

LAYOUT = {
    "turrets": [(0.0, 2.0, 6.0)],
    "projectors": [
        {"at": (0.0, -1.6, -4.3), "facing": (0, -1, 0), "radius": 0.6},
        {"at": (0.0, 2.0, 1.0), "facing": (0, 1, 0), "radius": 0.8},
        {"at": (-11.7, 0.1, 6.0), "facing": (-1, 0, 0), "radius": 0.5},
        {"at": (11.7, 0.1, 6.0), "facing": (1, 0, 0), "radius": 0.5},
    ],
    "gear": [(0.0, -1.6, -7.2), (-4.2, -1.6, 9.0), (4.2, -1.6, 9.0)],
    "ground": -2.75,
    "containers": [{"centre": centre, "size": SMALL_BOX} for centre in BERTHS],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-16.0, 2.6, -0.8, 0.1, 0.2), (-10.0, 4.8, -1.6, 1.3, 0.5), (-4.0, 6.2, -1.6, 2.0, 0.7),
            (10.0, 6.2, -1.6, 2.0, 0.7), (14.4, 4.2, -1.1, 1.6, 0.6)]
    body = s.loft("Hull", hull)
    for centre in BERTHS:
        if not far:  # the niche is invisible at a distance
            s.niche([body], centre, SMALL_BOX, -1.6)
    # Cockpit (also the escape capsule) with a faired hood behind it.
    canopy = [(-11.2, 0.9, 0.9, 1.45, 0.15), (-8.2, 2.1, 1.3, 2.9, 0.8), (-5.0, 2.1, 1.6, 2.9, 0.8)]
    s.loft("Canopy", canopy[::2] if far else canopy, "canopy")
    if not far:
        s.loft("Hood", [(-5.0, 2.3, 1.6, 3.05, 0.8), (-1.6, 1.4, 1.8, 2.4, 0.3)])
        s.box("CanopyRib", (0.0, 2.92, -6.6), (0.25, 0.14, 3.2), "hull")
    for side in (-1, 1):
        # The pods hang on two bridges; the gap between them stays open.
        s.plate("FrontBridge", [(side * 5.8, 0.2), (side * 9.6, 3.2), (side * 9.6, 5.2), (side * 5.8, 4.0)],
                0.1, 0.55, "second")
        s.plate("RearBridge", [(side * 5.8, 9.4), (side * 9.6, 10.6), (side * 9.6, 13.2), (side * 4.6, 12.8)],
                0.1, 0.55, "second")
        if detail:
            s.nacelle(side * 10.2, 0.1, 1.4, 15.8, 1.5)
        else:
            s.cyl("Pod", (side * 10.2, 0.1, 8.5), 1.5, 14.2, "hull")
            s.cyl("PodGlow", (side * 10.2, 0.1, 15.7), 0.9, 0.2, "engine")
        if far:
            s.box("Fin", (side * 10.2, 2.2, 12.8), (0.3, 2.0, 2.6), "accent")
        else:
            s.loft("Fin", [(9.0, 0.14, 1.2, 1.8, 0.03, side * 10.2), (13.0, 0.16, 1.2, 3.2, 0.04, side * 10.2),
                           (14.4, 0.1, 2.2, 3.1, 0.02, side * 10.2)], "accent")
        if not far:
            s.loft("NoseStripe", [(-14.4, 0.3, 0.3, 0.5, 0.0, side * 2.2), (-10.0, 0.35, 1.18, 1.38, 0.0, side * 3.7)],
                   "accent")
            s.box("DeckStripe", (side * 4.6, 2.02, 5.0), (0.8, 0.08, 9.0), "accent")
    if not far:
        s.box("SternGlow", (0.0, 0.2, 14.95), (3.2, 0.5, 0.12), "engine")
        s.box("SternBlock", (0.0, 0.2, 14.5), (5.0, 1.8, 0.8), "dark")
        s.box("SensorBar", (0.0, -0.35, -15.9), (3.6, 0.45, 0.4), "dark")
    front, rear = (5.8, 0.1, -6.8), (11.6, 0.1, 12.2)
    if s.lod == "LOD1":  # blocks only: the nozzles alone would break the budget
        for x, y, z in (front, rear):
            for side in (-1, 1):
                s.box("RcsBlock", (side * x, y, z), (0.75, 0.75, 0.75), "second")
    else:
        s.rcs(front, rear, 0.5)
    s.windows_on_loft(hull, 0.35, -4.0, -0.4, skip=5)
    if detail:
        for side in (-1, 1):
            s.box("Intake", (side * 5.5, 1.7, 8.0), (0.9, 0.5, 2.2), "dark")
            s.between("Antenna", (side * 3.4, 1.9, 9.5), (side * 3.8, 3.3, 11.0), 0.07)
            for z in (10.4, 11.6):
                s.box("Vent", (side * 2.0, 1.98 - (z - 10.0) * 0.07, z), (1.4, 0.1, 0.5), "dark")
    s.collision([((0, 0.2, -10.0), (8.0, 2.8, 12.0)), ((0, 0.4, 5.0), (12.4, 3.6, 18.0)),
                 ((-10.2, 0.1, 8.6), (3.0, 3.0, 14.4)), ((10.2, 0.1, 8.6), (3.0, 3.0, 14.4))])
