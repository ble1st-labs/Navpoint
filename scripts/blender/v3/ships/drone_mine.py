"""Schuerfdrohne: fat stepped drill in front, open ore bin with its heap aft."""
from __future__ import annotations

ASSET_ID = "drone.v3.mine"
NAME = "Schuerfdrohne"
GROUP = "drones"
ACCENT = "#E5831F"
CLASS = "drone"
LAYOUT = {}


def chunk(s, centre, radius):
    """Lump of ore: a skewed octahedron, eight triangles."""
    x, y, z = centre
    r = radius
    vertices = [(x + r, y, z + r * 0.3), (x - r, y, z - r * 0.2), (x + r * 0.2, y + r * 0.9, z),
                (x, y - r, z), (x - r * 0.3, y, z + r), (x + r * 0.1, y + r * 0.1, z - r)]
    faces = [(0, 2, 4), (4, 2, 1), (1, 2, 5), (5, 2, 0), (0, 4, 3), (4, 1, 3), (1, 5, 3), (5, 0, 3)]
    s.mesh("Ore", vertices, faces, "ore")


def flat(s, x, y, z, half, facing):
    """Flat glowing square facing +Z (1) or -Z (-1), for the reduced levels."""
    a = half * facing
    s.quad("Glow", [(x - a, y - half, z), (x + a, y - half, z), (x + a, y + half, z), (x - a, y + half, z)], "engine")


def build(s):
    far = s.lod == "LOD2"
    detail = s.lod == "LOD0"
    # Drill: three cones of falling size, light and dark in turn.
    if far:
        s.cyl("Drill", (0.0, -0.05, -1.7), 0.8, 1.6, "second", axis="-Z", radius_top=0.05)
    else:
        for z, radius, tip, paint in ((-1.15, 0.8, 0.52, "hull"), (-1.65, 0.62, 0.34, "dark"),
                                      (-2.2, 0.44, 0.04, "hull")):
            s.cyl("Drill", (0.0, -0.05, z), radius, 0.6, paint, axis="-Z", radius_top=tip, segments=10)
    s.cyl("Collar", (0.0, -0.05, -0.72), 0.9, 0.34, "accent", segments=10)
    s.loft("Body", [(-0.7, 0.72, -0.62, 0.52, 0.25), (0.45, 0.82, -0.68, 0.6, 0.25)], "second")
    # Ore bin, open to the top.
    if far:
        s.box("Bin", (0.0, -0.18, 1.35), (2.7, 1.1, 1.9), "accent")
        s.box("Heap", (0.0, 0.55, 1.35), (2.0, 0.5, 1.4), "ore")
    else:
        s.box("BinFloor", (0.0, -0.66, 1.35), (2.7, 0.2, 1.9), "dark")
        for side in (-1, 1):
            s.box("BinSide", (side * 1.26, -0.08, 1.35), (0.2, 1.1, 1.9), "accent")
            s.box("BinEnd", (0.0, -0.08, 1.35 + side * 0.86), (2.4, 1.1, 0.18), "accent")
        for centre, radius in (((-0.62, 0.3, 0.95), 0.5), ((0.45, 0.34, 1.15), 0.62), ((-0.2, 0.42, 1.75), 0.56),
                               ((0.72, 0.22, 1.85), 0.44), ((-0.8, 0.2, 1.9), 0.38)):
            chunk(s, centre, radius)
    for side in (-1, 1):
        if far:
            s.box("Thruster", (side * 1.65, -0.2, 1.75), (0.55, 0.55, 1.4), "hull")
            continue
        s.cyl("Thruster", (side * 1.65, -0.2, 1.65), 0.3, 1.3, "hull", segments=8)
        s.cyl("Nozzle", (side * 1.65, -0.2, 2.38), 0.24, 0.18, "dark", radius_top=0.18, segments=8)
        if detail:
            s.cyl("Glow", (side * 1.65, -0.2, 2.47), 0.14, 0.04, "engine", segments=8)
        else:
            flat(s, side * 1.65, -0.2, 2.48, 0.14, 1)
        # Cutting lasers beside the drill.
        s.between("LaserArm", (side * 0.7, 0.1, -0.2), (side * 1.12, 0.2, -0.75), 0.13, "dark")
        s.cyl("Laser", (side * 1.14, 0.2, -1.1), 0.22, 0.85, "accent", segments=8)
        if detail:
            s.cyl("LaserTip", (side * 1.14, 0.2, -1.57), 0.13, 0.12, "engine", segments=8)
        else:
            flat(s, side * 1.14, 0.2, -1.54, 0.15, -1)
    if far:
        return
    s.box("Cab", (0.0, 0.68, -0.15), (0.9, 0.28, 0.8), "hull")
    s.box("Visor", (0.0, 0.7, -0.57), (0.6, 0.14, 0.08), "window")
    if detail:
        for dx, dy in ((0.0, 0.82), (0.0, -0.82), (0.82, 0.0), (-0.82, 0.0)):
            s.box("Tooth", (dx, dy - 0.05, -0.98), (0.2, 0.2, 0.36), "dark")
        for side in (-1, 1):
            s.box("Skid", (side * 0.75, -0.83, 0.5), (0.22, 0.18, 2.2), "dark")
            for z in (0.75, 1.35, 1.95):
                s.box("Rib", (side * 1.39, -0.08, z), (0.08, 0.9, 0.18), "dark")
    s.collision([((0.0, 0.0, 0.0), (3.9, 1.8, 4.9))])
