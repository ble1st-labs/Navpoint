"""Habicht (30 u): patrol boat.  Two gun booms reach forward beside a slim
nose, broad cranked wings and a long tail with twin fins."""
from __future__ import annotations

ASSET_ID = "ship.concept.37.patrouille"
NAME = "Habicht"
GROUP = "fleet_v3"
ACCENT = "#3A5A8C"
CLASS = "S"

LAYOUT = {
    "turrets": [(0.0, 1.8, 3.0)],
    "fixed": [(-8.0, -0.4, -13.0), (8.0, -0.4, -13.0)],
    "projectors": [
        {"at": (-9.2, -0.4, -5.0), "facing": (-1, 0, 0), "radius": 0.45},
        {"at": (9.2, -0.4, -5.0), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, -1.9, -2.0), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (0.0, 0.7, 11.0), "facing": (0, 0, 1), "radius": 0.45},
    ],
    "gear": [(0.0, -1.9, -7.6), (-1.2, -1.9, 6.0), (1.2, -1.9, 6.0)],
    "ground": -2.5,
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-15.0, 0.3, -0.7, 0.0, 0.1), (-10.0, 1.5, -1.5, 1.0, 0.45), (-3.0, 2.8, -1.8, 1.8, 0.7),
            (8.0, 2.8, -1.8, 1.8, 0.7), (11.0, 2.5, -1.3, 1.5, 0.6)]
    s.loft("Hull", [hull[0], hull[2], hull[4]] if far else hull)
    if not far:
        s.loft("Belly", [(-10.0, 0.9, -1.9, -1.2, 0.2), (-4.0, 2.1, -1.9, -1.4, 0.2), (8.0, 2.1, -1.9, -1.4, 0.2),
                         (10.0, 1.2, -1.7, -1.1, 0.2)], "second")
    for side in (-1, 1):
        pod = [(-13.0, 0.55, -0.9, 0.1, 0.2, side * 8.0), (-10.0, 1.2, -1.3, 0.6, 0.35, side * 8.0),
               (-2.0, 1.2, -1.3, 0.7, 0.35, side * 8.0), (2.0, 0.6, -0.9, 0.3, 0.2, side * 8.0)]
        s.loft("GunBoom", [pod[0], pod[2]] if far else pod)
        # Cranked wing: the root sweeps forward to the gun boom, the tip back.
        s.plate("Wing", [(side * 2.6, -2.0), (side * 7.2, -5.0), (side * 9.0, -5.0), (side * 12.2, 7.0),
                         (side * 12.2, 9.4), (side * 7.0, 5.4), (side * 2.6, 7.0)], -0.2, 0.5, "second")
        s.plate("TailPlane", [(side * 1.8, 10.0), (side * 6.2, 13.4), (side * 6.2, 15.0), (side * 1.8, 13.8)],
                0.1, 0.35, "accent")
        if far:
            s.box("Fin", (side * 2.5, 2.7, 12.4), (0.3, 2.8, 2.8), "accent")
        else:
            s.loft("Fin", [(8.4, 0.16, 1.0, 1.9, 0.04, side * 2.2), (12.4, 0.16, 1.0, 4.2, 0.04, side * 2.5),
                           (14.0, 0.1, 2.6, 4.1, 0.03, side * 2.6)], "accent")
        s.cyl("MainNozzle", (side * 1.35, 0.0, 12.0), 1.15, 2.6, "dark", radius_top=0.85)
        if far:
            s.box("MainGlow", (side * 1.35, 0.0, 13.35), (1.1, 1.1, 0.12), "engine")
            continue
        s.cyl("MainGlow", (side * 1.35, 0.0, 13.35), 0.7, 0.12, "engine")
        s.box("GunPort", (side * 8.0, -0.4, -13.0), (0.55, 0.5, 0.12), "dark")
        s.plate("WingStripe", [(side * 9.0, -2.6), (side * 11.4, 6.4), (side * 11.4, 7.6), (side * 8.6, -2.6)],
                0.07, 0.08, "accent")
        s.loft("BoomCap", [(-13.05, 0.58, -0.93, 0.13, 0.2, side * 8.0), (-11.6, 0.9, -1.14, 0.38, 0.3, side * 8.0)],
               "accent")
        s.window_row(side * 2.86, 0.8, -2.2, 1.6, side, skip=4)
    s.loft("Canopy", [(-9.0, 0.3, 0.6, 1.1, 0.1), (-6.0, 1.4, 0.9, 2.9, 0.8), (-3.6, 1.4, 1.3, 2.9, 0.8)],
           "canopy")
    s.loft("Spine", [(-3.7, 1.55, 1.4, 3.05, 0.8), (0.8, 1.0, 1.4, 2.0, 0.25)])
    if not far:
        s.box("CanopyRib", (0.0, 2.92, -4.8), (0.25, 0.14, 2.2), "hull")
        s.box("CapsuleBay", (0.0, 1.82, 6.4), (3.4, 0.14, 3.4), "dark")
        s.rcs((9.3, -0.4, -8.0), (12.0, -0.2, 8.2), 0.45)
    if detail:
        for side in (-1, 1):
            s.box("Intake", (side * 2.85, -0.9, 7.6), (0.4, 0.8, 2.4), "dark")
            s.box("Sensor", (side * 8.0, 0.68, -7.0), (0.5, 0.16, 1.6), "accent")
            for z in (-1.0, 1.0):
                s.box("Seam", (side * 5.0, 0.07, z), (2.6, 0.06, 0.3), "dark")
        s.between("Antenna", (0.0, 1.7, 8.6), (0.0, 3.4, 10.2), 0.07)
    s.collision([((0.0, 0.0, -0.5), (5.6, 3.8, 29.0)), ((-8.0, -0.3, -5.5), (2.4, 2.0, 15.0)),
                 ((8.0, -0.3, -5.5), (2.4, 2.0, 15.0)), ((0.0, -0.2, 5.0), (24.4, 0.6, 9.0))])
