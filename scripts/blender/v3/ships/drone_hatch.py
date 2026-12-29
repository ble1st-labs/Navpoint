"""Klappe over a drone hatch: 5 x 3 x 0.25, origin at its centre, outside +Z."""
from __future__ import annotations

ASSET_ID = "part.v3.drone_hatch"
NAME = "Drohnenklappe"
GROUP = "parts"
ACCENT = "#E0B23A"
CLASS = "part"
LAYOUT = {}


def build(s):
    if s.lod == "LOD2":
        s.box("Slab", (0.0, 0.0, 0.0), (5.0, 3.0, 0.25), "second")
    else:
        s.box("Slab", (0.0, 0.0, -0.035), (5.0, 3.0, 0.18), "dark")
        s.box("Plate", (0.0, 0.0, 0.08), (4.2, 2.2, 0.06), "second")
        for y in (-1.3, 1.3):
            s.box("Seam", (0.0, y, 0.085), (4.8, 0.16, 0.07), "accent")
        for x in (-2.3, 2.3):
            s.box("Latch", (x, 0.0, 0.09), (0.24, 1.1, 0.07), "hull")
    if s.lod == "LOD0":
        for x in (-1.4, 0.0, 1.4):
            s.box("Rib", (x, 0.0, 0.11), (0.18, 1.8, 0.03), "dark")
    s.collision([((0.0, 0.0, 0.0), (5.0, 3.0, 0.25))])
