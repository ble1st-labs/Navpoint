"""One leaf of the double door over a drone hatch: 2.5 x 3 x 0.25, origin at its
centre, outside +Z, the edge that meets the other leaf at -X.  The game places
two of them, mirrored, and lets them part from the middle."""
from __future__ import annotations

ASSET_ID = "part.v3.drone_hatch"
NAME = "Drohnenklappe"
GROUP = "parts"
ACCENT = "#E0B23A"
CLASS = "part"
LAYOUT = {}


def build(s):
    if s.lod == "LOD2":
        s.box("Slab", (0.0, 0.0, 0.0), (2.48, 3.0, 0.25), "second")
    else:
        s.box("Slab", (0.0, 0.0, -0.035), (2.48, 3.0, 0.18), "dark")
        s.box("Plate", (0.1, 0.0, 0.08), (1.8, 2.2, 0.06), "second")
        for y in (-1.3, 1.3):
            s.box("Seam", (0.0, y, 0.085), (2.4, 0.16, 0.07), "accent")
        s.box("Lip", (-1.14, 0.0, 0.085), (0.16, 2.3, 0.07), "accent")
        s.box("Latch", (1.08, 0.0, 0.09), (0.24, 1.1, 0.07), "hull")
    if s.lod == "LOD0":
        for x in (-0.45, 0.55):
            s.box("Rib", (x, 0.0, 0.11), (0.18, 1.8, 0.03), "dark")
    s.collision([((0.0, 0.0, 0.0), (2.48, 3.0, 0.25))])
