"""Landebein-Strebe: telescopic leg, 0.4 wide, from y=0 (origin) down to y=-1.
The game stretches it along y to the leg length."""
from __future__ import annotations

ASSET_ID = "part.v3.gear_strut"
NAME = "Landebein-Strebe"
GROUP = "parts"
ACCENT = "#E0B23A"
CLASS = "part"
LAYOUT = {}


def build(s):
    if s.lod == "LOD2":
        s.box("Sleeve", (0.0, -0.3, 0.0), (0.4, 0.6, 0.4), "second")
        s.box("Rod", (0.0, -0.8, 0.0), (0.26, 0.4, 0.26), "hull")
    else:
        # Twelve segments keep the width of 0.4 on LOD1 (eight segments) too.
        s.cyl("Sleeve", (0.0, -0.29, 0.0), 0.18, 0.54, "second", axis="Y")
        s.cyl("Head", (0.0, -0.05, 0.0), 0.2, 0.1, "dark", axis="Y")
        s.cyl("Gland", (0.0, -0.58, 0.0), 0.2, 0.08, "accent", axis="Y")
        s.cyl("Rod", (0.0, -0.78, 0.0), 0.12, 0.36, "hull", axis="Y")
        s.cyl("Ankle", (0.0, -0.95, 0.0), 0.18, 0.1, "dark", axis="Y")
    s.collision([((0.0, -0.5, 0.0), (0.4, 1.0, 0.4))])
