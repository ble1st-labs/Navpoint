"""Maulwurf (31 u): entry miner, mirrored about x = 0.  A broad hull with one
ore silo on each flank, the cab on the centre line and a laser head on a boom
under the chin.  The cab is the escape capsule, the container sits in the
belly, the mining drone leaves through a hatch in the aft deck."""
from __future__ import annotations

ASSET_ID = "ship.concept.31.kleinschuerfer"
NAME = "Maulwurf"
GROUP = "fleet_v3"
ACCENT = "#E5831F"
CLASS = "S"

BELLY, DECK = -3.0, 4.2
CONTAINER = (0.0, -1.4, -2.4)
SILO_X = 7.3
LASER_Y = -1.9

LAYOUT = {
    "utility": [
        {"at": (0.0, -0.86, -13.5), "size": 1.2},
    ],
    "decoys": [
        {"at": (6.2, 0.5, 8.0), "out": (1, 0, 0), "size": 0.7},
        {"at": (-6.2, 0.5, 8.0), "out": (-1, 0, 0), "size": 0.7},
    ],
    "turrets": [(0.0, DECK, -0.6)],
    "fixed": [(0.0, LASER_Y, -15.2)],
    "projectors": [
        {"at": (0.0, 0.4, -11.0), "facing": (0, 0, -1), "radius": 0.55},
        {"at": (-9.2, 0.4, 1.6), "facing": (-1, 0, 0), "radius": 0.45},
        {"at": (9.2, 0.4, 1.6), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, BELLY, -7.7), "facing": (0, -1, 0), "radius": 0.5},
        {"at": (0.0, DECK, 8.8), "facing": (0, 1, 0), "radius": 0.5},
        {"at": (0.0, -0.8, 12.4), "facing": (0, 0, 1), "radius": 0.5},
    ],
    "drones": [{"kind": "mine", "at": (0.0, DECK, 4.2), "out": (0, 1, 0)}],
    "containers": [{"centre": CONTAINER, "size": (4.0, 3.6, 8.0), "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 3.9, -6.8), "size": 0.45,
        "nozzles": [(-1.0, 2.5, -6.2), (1.0, 2.5, -6.2)],
        "brakes": [(-1.9, 3.5, -7.0), (1.9, 3.5, -7.0)],
    },
    "gear": [(-4.3, BELLY, -4.5), (4.3, BELLY, -4.5), (-4.3, BELLY, 7.6), (4.3, BELLY, 7.6)],
    "ground": -3.8,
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
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-11.0, 3.2, -2.3, 2.0, 0.7), (-8.6, 5.4, BELLY, 3.4, 0.8), (-7.0, 6.2, BELLY, DECK, 0.8),
            (11.0, 6.2, BELLY, DECK, 0.8), (12.4, 5.0, -2.0, 3.0, 0.7)]
    s.loft("Hull", [hull[0], hull[2], hull[3], hull[4]] if far else hull)
    # Chin boom with the laser head.
    boom = [(-12.6, 0.8, -2.6, -1.3, 0.3), (-7.4, 1.2, -2.7, -1.0, 0.35)]
    s.loft("Arm", boom, "second")
    s.loft("ArmHead", [(-14.5, 1.0, -2.8, -1.0, 0.3), (-12.0, 1.4, -3.0, -0.8, 0.4)], "accent")
    if not far:
        s.cyl("Laser", (0.0, LASER_Y, -14.75), 0.6, 0.9, "dark", radius_top=0.75)
    for side in (-1, 1):
        # Ore silo along the flank.
        x = side * SILO_X
        s.cyl("Silo", (x, 0.4, 1.6), 1.9, 10.0, "ore", segments=8)
        if not far:
            s.cyl("SiloCap", (x, 0.4, -4.0), 1.0, 1.2, "second", radius_top=1.9, segments=8)
            for z in (-1.6, 4.8):
                s.cyl("SiloBand", (x, 0.4, z), 2.02, 0.8, "accent", segments=8)
        # Stubby engines.
        if far:
            s.box("Engine", (side * 3.0, 1.7, 12.8), (3.0, 3.0, 6.0))
            s.box("EngineGlow", (side * 3.0, 1.7, 15.9), (1.7, 1.7, 0.2), "engine")
        else:
            s.nacelle(side * 3.0, 1.7, 9.6, 16.0, 1.7)
    # Framed cockpit on the centre line.
    canopy = [(-9.8, 1.3, 2.2, 3.1, 0.15), (-7.0, 2.2, 3.4, 5.8, 0.8), (-4.6, 2.2, 3.9, 5.8, 0.8)]
    s.loft("Canopy", [canopy[0], canopy[2]] if far else canopy, "canopy")
    if not far:
        s.loft("Hood", [(-4.7, 2.4, 3.9, 6.0, 0.8), (-2.4, 1.6, 3.9, 4.5, 0.2)])
        s.box("CanopyRib", (0.0, 5.82, -5.8), (0.3, 0.14, 2.2), "hull")
        s.box("CanopyBow", (0.0, 5.82, -6.8), (3.0, 0.16, 0.3), "hull")
        # Dozer lips beside the boom.
        for side in (-1, 1):
            s.box("Scoop", (side * 3.0, -2.0, -11.2), (3.0, 0.8, 1.4), "dark")
            s.box("ScoopEdge", (side * 3.0, -2.0, -12.0), (3.2, 0.35, 0.3), "accent")
            s.window_row(side * 6.26, 1.6, -5.8, -3.6, side, skip=5)
        rcs(s, (6.3, -0.9, -5.6), (6.3, -0.9, 9.4), 0.5)
    if detail:
        for side in (-1, 1):
            s.between("Hydraulic", (side * 2.2, -0.6, -9.6), (side * 1.0, -1.6, -12.4), 0.22)
            s.between("OreFeed", (side * 6.6, 1.9, 0.0), (side * 4.8, 4.0, -1.2), 0.45, "second")
            s.box("Tooth", (side * 1.0, -2.6, -14.2), (0.35, 0.5, 1.4), "dark")
            s.box("Lamp", (side * 3.6, 2.8, -8.45), (1.2, 0.35, 0.5), "window")
            s.box("Vent", (side * 4.6, DECK + 0.01, 10.0), (1.6, 0.1, 0.8), "dark")
    s.collision([((0.0, 0.6, 0.5), (12.4, 7.2, 23.0)), ((0.0, -1.9, -11.0), (3.0, 2.2, 8.0)),
                 ((-SILO_X, 0.4, 1.0), (4.0, 4.0, 11.0)), ((SILO_X, 0.4, 1.0), (4.0, 4.0, 11.0)),
                 ((0.0, 1.7, 13.5), (9.6, 3.4, 5.0))])
