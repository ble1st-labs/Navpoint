"""Schwalbe (30 u): shuttle with sickle wings, two slim engines and a forked tail."""
from __future__ import annotations

ASSET_ID = "ship.concept.32.zubringer"
NAME = "Schwalbe"
GROUP = "fleet_v3"
ACCENT = "#D4A93A"
CLASS = "S"

LAYOUT = {
    "turrets": [(0.0, 2.2, 4.0)],
    "projectors": [
        {"at": (0.0, -1.4, -2.5), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (-2.8, -0.05, -6.3), "facing": (-1, 0, 0), "radius": 0.4},
        {"at": (2.8, -0.05, -6.3), "facing": (1, 0, 0), "radius": 0.4},
        {"at": (0.0, 0.35, 10.5), "facing": (0, 0, 1), "radius": 0.5},
    ],
    "gear": [(0.0, -1.4, -6.0), (-1.3, -1.4, 4.0), (1.3, -1.4, 4.0)],
    "ground": -2.3,
}


def build(s):
    detail = s.lod == "LOD0"
    hull = [(-14.5, 0.3, -0.5, 0.1, 0.1), (-11.0, 1.8, -1.2, 1.1, 0.5), (-7.0, 2.8, -1.4, 2.2, 0.9),
            (5.5, 2.8, -1.4, 2.2, 0.9), (10.5, 1.2, -0.7, 1.4, 0.4)]
    s.loft("Cabin", hull)
    s.loft("Canopy", [(-12.3, 0.7, 0.4, 1.05, 0.15), (-9.2, 1.6, 0.9, 2.25, 0.55),
                      (-7.4, 1.45, 1.5, 2.45, 0.5)], "canopy")
    if s.lod != "LOD2":
        s.loft("CanopyHood", [(-7.45, 1.55, 1.6, 2.5, 0.5), (-6.2, 1.2, 1.7, 2.3, 0.35)], "second")
    for side in (-1, 1):
        # Sickle wing with a golden tip.
        s.plate("Wing", [(side * 2.4, -1.5), (side * 7.4, 1.8), (side * 10.8, 5.6), (side * 12.8, 10.4),
                         (side * 11.9, 10.8), (side * 9.0, 7.4), (side * 5.6, 5.9), (side * 2.4, 6.0)],
                -0.3, 0.4, "hull")
        if s.lod != "LOD2":
            s.plate("WingTip", [(side * 9.7, 4.4), (side * 10.8, 5.6), (side * 12.8, 10.4), (side * 11.9, 10.8),
                                (side * 9.0, 7.4)], -0.07, 0.08, "accent")
        # Forked tail: the V between the prongs is the ship's negative space.
        s.plate("TailProng", [(side * 0.4, 8.2), (side * 2.0, 8.0), (side * 5.8, 15.5), (side * 4.6, 15.5),
                              (side * 0.4, 10.6)], 0.65, 0.45, "accent")
        x = side * 4.4
        if s.lod == "LOD2":
            s.cyl("Engine", (x, 0.1, 6.5), 1.05, 9.0, "hull")
            s.cyl("EngineGlow", (x, 0.1, 11.0), 0.65, 0.2, "engine")
        else:
            s.nacelle(x, 0.1, 2.0, 11.0, 1.05)
        if s.lod != "LOD2":
            s.box("EnginePylon", (side * 3.1, 0.0, 6.4), (1.0, 0.45, 3.6), "second")
    s.loft("Fin", [(7.4, 0.18, 1.5, 2.1, 0.04), (9.8, 0.22, 1.2, 3.9, 0.05), (10.9, 0.12, 2.5, 3.7, 0.04)],
           "accent")
    if s.lod != "LOD2":
        s.box("CapsuleBay", (0.0, 2.22, -3.2), (3.0, 0.14, 4.8), "dark")
        s.rcs((2.2, 0.0, -9.5), (5.45, 0.1, 8.4), 0.45)
        # Golden cheat line under the passenger windows, following the cabin taper.
        s.loft("CheatLine", [(z, half + 0.07, -0.5, -0.05, 0.0) for z, half in
                             ((-11.0, 1.8), (-7.0, 2.8), (5.5, 2.8), (10.5, 1.2))], "accent")
    s.windows_on_loft(hull, 0.6, -3.2, 5.4, skip=9)
    if s.lod != "LOD2":
        for side in (-1, 1):
            s.box("DoorFrame", (side * 2.83, 0.4, -4.8), (0.1, 1.75, 1.35), "accent")
            s.box("Door", (side * 2.86, 0.4, -4.8), (0.1, 1.55, 1.1), "dark")
    if detail:
        for side in (-1, 1):
            s.box("BayTrim", (side * 1.62, 2.22, -3.2), (0.16, 0.16, 4.8), "accent")
            s.box("Sensor", (side * 0.8, 0.75, -12.0), (0.35, 0.14, 1.1), "accent")
            s.box("Vent", (side * 1.55, 2.22, 7.0 - 1.6), (0.5, 0.08, 1.4), "dark")
            s.between("Antenna", (side * 11.9, -0.1, 9.6), (side * 11.9, 0.9, 11.4), 0.07)
    s.collision([((0.0, 0.4, -2.0), (5.6, 3.6, 25.0)), ((-4.4, 0.1, 6.5), (2.1, 2.1, 9.0)),
                 ((4.4, 0.1, 6.5), (2.1, 2.1, 9.0))])
