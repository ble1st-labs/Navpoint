"""One leaf of the flank bay door: 0.5 x 5.5 x 31, origin at its centre,
outside +X.  Same armour as the deck leaf (blast_door), symmetric in y and z so
it serves as upper and lower half."""
from __future__ import annotations

ASSET_ID = "part.v3.bay_leaf_flank"
NAME = "Flankentor"
GROUP = "parts"
ACCENT = "#D9A521"
CLASS = "part"
LAYOUT = {}


def build(s):
    if s.lod == "LOD2":
        s.box("Slab", (0.0, 0.0, 0.0), (0.5, 5.5, 31.0), "dark")
    else:
        s.box("Slab", (-0.08, 0.0, 0.0), (0.34, 5.5, 31.0), "dark")
        for z in (-10.2, 0.0, 10.2):
            s.box("Plate", (0.13, 0.0, z), (0.12, 3.7, 9.2), "second")
        for y in (-2.4, 2.4):
            s.box("Seam", (0.16, y, 0.0), (0.18, 0.4, 30.4), "accent")
    if s.lod == "LOD0":
        for z in (-14.1, -5.1, 5.1, 14.1):
            s.box("Latch", (0.16, 0.0, z), (0.18, 1.9, 0.5), "hull")
    s.collision([((0.0, 0.0, 0.0), (0.5, 5.5, 31.0))])
