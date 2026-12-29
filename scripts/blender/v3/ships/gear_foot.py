"""Fussteller of a landing leg: 1.2 x 0.3 x 1.8, top at y=0 (origin)."""
from __future__ import annotations

ASSET_ID = "part.v3.gear_foot"
NAME = "Fussteller"
GROUP = "parts"
ACCENT = "#E0B23A"
CLASS = "part"
LAYOUT = {}


def build(s):
    pad = [(-0.9, 0.42, -0.3, -0.16, 0.05), (-0.55, 0.6, -0.3, -0.1, 0.07), (0.55, 0.6, -0.3, -0.1, 0.07),
           (0.9, 0.42, -0.3, -0.16, 0.05)]
    s.loft("Pad", pad, "second")
    s.box("Boss", (0.0, -0.06, 0.0), (0.56, 0.12, 0.8), "dark")
    if s.lod != "LOD2":
        for z in (-0.62, 0.62):
            s.box("Edge", (0.0, -0.095, z), (0.8, 0.05, 0.14), "accent")
    if s.lod == "LOD0":
        for x in (-0.38, 0.38):
            s.box("Rib", (x, -0.09, 0.0), (0.12, 0.06, 0.9), "hull")
    s.collision([((0.0, -0.15, 0.0), (1.2, 0.3, 1.8))])
