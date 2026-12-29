"""One leaf of the flank bay door: 0.5 x 8 x 70.4, origin at its centre,
outside +X.  Same armour as the deck leaf (blast_door), symmetric in y and z so
it serves as upper and lower half of the 16 x 70 opening."""
from __future__ import annotations

ASSET_ID = "part.v3.bay_leaf_flank"
NAME = "Flankentor"
GROUP = "parts"
ACCENT = "#D9A521"
CLASS = "part"
LAYOUT = {}


def build(s):
    size = (0.5, 8.0, 70.4)
    if s.lod == "LOD2":
        s.box("Slab", (0.0, 0.0, 0.0), size, "dark")
    else:
        s.box("Slab", (-0.08, 0.0, 0.0), (0.34, 8.0, 70.4), "dark")
        for z in (-28.0, -14.0, 0.0, 14.0, 28.0):
            s.box("Plate", (0.13, 0.0, z), (0.12, 5.4, 12.2), "second")
        for y in (-3.6, 3.6):
            s.box("Seam", (0.16, y, 0.0), (0.18, 0.5, 69.6), "accent")
    if s.lod == "LOD0":
        for z in (-21.0, -7.0, 7.0, 21.0):
            s.box("Latch", (0.16, 0.0, z), (0.18, 2.8, 0.5), "hull")
    s.collision([((0.0, 0.0, 0.0), size)])
