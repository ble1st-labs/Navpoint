"""Maulwurf (30 u): entry miner.  A squat cab with one work arm and its laser
head to starboard, an ore silo to port and one small container in the belly."""
from __future__ import annotations

ASSET_ID = "ship.concept.31.kleinschuerfer"
NAME = "Maulwurf"
GROUP = "fleet_v3"
ACCENT = "#E5831F"
CLASS = "S"

CONTAINER = {"centre": (0.0, -0.6, 0.0), "size": (4.0, 3.6, 8.0)}

LAYOUT = {
    "turrets": [(0.0, 2.8, 4.0)],
    "fixed": [(8.2, -0.2, -15.0)],
    "projectors": [
        {"at": (-1.2, -0.3, -11.0), "facing": (0, 0, -1), "radius": 0.55},
        {"at": (9.34, -0.1, -5.0), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, -2.4, -5.6), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, -2.4, 7.0), "facing": (0, -1, 0), "radius": 0.55},
    ],
    "drones": [{"kind": "mine", "at": (5.0, 0.3, 5.0), "out": (1, 0, 0)}],
    "containers": [CONTAINER],
    "gear": [(-3.5, -2.4, -4.0), (3.5, -2.4, -4.0), (-3.5, -2.4, 6.6), (3.5, -2.4, 6.6)],
    "ground": -3.0,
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
    hull = [(-11.0, 2.6, -1.8, 1.2, 0.6), (-6.6, 5.0, -2.4, 2.8, 0.8), (8.6, 5.0, -2.4, 2.8, 0.8),
            (10.0, 4.0, -1.8, 2.4, 0.7)]
    body = s.loft("Hull", hull)
    s.niche([body], CONTAINER["centre"], CONTAINER["size"], -2.4)
    # Work arm: shoulder block, boom and laser head, clear of the cab.
    s.box("Shoulder", (6.2, 0.2, -1.0), (3.0, 1.8, 4.2), "dark")
    arm = [(-12.4, 1.0, -1.1, 0.7, 0.3, 8.2), (-9.0, 1.1, -0.7, 1.4, 0.35, 8.2), (1.6, 1.3, -0.9, 1.6, 0.4, 8.1)]
    s.loft("Arm", [arm[0], arm[2]] if far else arm, "second")
    s.loft("ArmHead", [(-14.2, 1.0, -1.2, 0.8, 0.3, 8.2), (-11.4, 1.35, -1.5, 1.2, 0.4, 8.2)], "accent")
    if not far:
        s.cyl("Laser", (8.2, -0.2, -14.55), 0.6, 0.9, "dark", radius_top=0.75)
    # Ore silo along the port flank.
    s.cyl("Silo", (-6.0, 0.4, 1.6), 1.9, 10.0, "ore", segments=8)
    if not far:
        s.cyl("SiloCap", (-6.0, 0.4, -4.0), 1.0, 1.2, "second", radius_top=1.9, segments=8)
        for z in (-1.6, 4.8):
            s.cyl("SiloBand", (-6.0, 0.4, z), 2.02, 0.8, "accent", segments=8)
    # Stubby engines.
    for side in (-1, 1):
        if far:
            s.box("Engine", (side * 2.6, 0.2, 11.8), (2.8, 2.8, 6.0))
            s.box("EngineGlow", (side * 2.6, 0.2, 14.9), (1.6, 1.6, 0.2), "engine")
        else:
            s.nacelle(side * 2.6, 0.2, 8.6, 15.0, 1.55)
    # Framed cockpit, set to port away from the arm.
    canopy = [(-9.6, 1.1, 1.2, 1.9, 0.15, -1.6), (-6.8, 1.8, 2.2, 4.4, 0.8, -1.6), (-4.4, 1.8, 2.7, 4.4, 0.8, -1.6)]
    s.loft("Canopy", [canopy[0], canopy[2]] if far else canopy, "canopy")
    if not far:
        s.loft("Hood", [(-4.5, 2.0, 2.7, 4.6, 0.8, -1.6), (-2.2, 1.4, 2.7, 3.2, 0.2, -1.6)])
        s.box("CanopyRib", (-1.6, 4.42, -5.6), (0.3, 0.14, 2.2), "hull")
        s.box("CanopyBow", (-1.6, 4.42, -6.6), (2.4, 0.16, 0.3), "hull")
        s.box("ArmStripe", (8.1, 1.6, -3.6), (0.9, 0.14, 8.0), "accent")
        # Dozer lip under the nose.
        s.box("Scoop", (-0.6, -1.7, -11.2), (6.4, 0.8, 1.4), "dark")
        s.box("ScoopEdge", (-0.6, -1.7, -12.0), (6.8, 0.35, 0.3), "accent")
        s.window_row(5.06, 1.2, -4.6, -2.4, 1, skip=5)
        s.window_row(-5.06, 1.4, -4.8, -3.6, -1, skip=5)
        rcs(s, (5.1, -0.6, -4.4), (5.1, -0.6, 8.6), 0.5)
    if detail:
        for y in (0.9, -0.5):
            s.between("Hydraulic", (6.8, y + 1.0, 0.0), (7.6, y, -8.0), 0.22)
        s.between("OreFeed", (-5.6, 1.9, 2.0), (-2.6, 2.8, 0.6), 0.5, "second")
        s.between("Mast", (2.4, 2.7, -3.0), (2.4, 4.8, -2.2), 0.09)
        s.box("Lamp", (2.4, 3.3, -6.6), (1.2, 0.35, 0.3), "window")
        for x in (7.2, 9.2):
            s.box("Tooth", (x, -1.2, -13.6), (0.35, 0.5, 1.4), "dark")
        for z in (-0.4, 1.2):
            s.box("Vent", (2.8, 2.82, z), (1.6, 0.08, 0.8), "dark")
    s.collision([((0.0, 0.2, -0.5), (10.0, 5.2, 21.0)), ((8.2, -0.1, -6.4), (2.8, 3.0, 16.0)),
                 ((-6.0, 0.4, 1.0), (4.0, 4.0, 11.0)), ((0.0, 0.2, 12.5), (8.6, 3.2, 5.0))])
