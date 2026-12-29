"""Kranich (90 u): ferry with two cabin hulls, an open well between them and a long neck."""
from __future__ import annotations

ASSET_ID = "ship.concept.33.faehre"
NAME = "Kranich"
GROUP = "fleet_v3"
ACCENT = "#D4A93A"
CLASS = "M"

LAYOUT = {
    "turrets": [(-9.0, 5.0, 0.0), (9.0, 5.0, 0.0)],
    "projectors": [
        {"at": (-9.0, -4.0, -11.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (9.0, -4.0, -11.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (0.0, -4.0, 30.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (-13.5, 0.3, 23.0), "facing": (-1, 0, 0), "radius": 0.8},
        {"at": (13.5, 0.3, 23.0), "facing": (1, 0, 0), "radius": 0.8},
    ],
    "drones": [{"kind": "grab", "at": (0.0, 0.5, 40.0), "out": (0, 0, 1)}],
    "containers": [{"centre": (0.0, -2.2, -14.0), "size": (4.0, 3.6, 8.0)}],
}


def build(s):
    detail = s.lod == "LOD0"
    # Head and neck: the cockpit sits far ahead of the passenger hulls.
    s.loft("Neck", [(-45.0, 1.0, 1.2, 2.6, 0.35), (-41.5, 3.0, 0.2, 4.2, 1.0), (-37.5, 3.0, 0.2, 4.2, 1.0),
                    (-35.0, 1.7, 0.7, 3.6, 0.5), (-23.0, 2.3, 0.0, 4.0, 0.6), (-18.0, 3.0, 1.0, 4.6, 0.8)])
    s.loft("Canopy", [(-43.8, 1.3, 2.4, 3.7, 0.4), (-40.8, 2.5, 3.0, 4.9, 0.8), (-38.8, 2.4, 3.0, 4.9, 0.8)],
           "canopy")
    if s.lod != "LOD2":
        s.loft("CanopyHood", [(-38.85, 2.6, 3.0, 5.0, 0.8), (-36.0, 1.7, 2.8, 4.3, 0.5)], "second")
        s.loft("NeckBand", [(-32.0, 2.05, 0.4, 3.85, 0.55), (-29.0, 2.18, 0.25, 3.95, 0.6)], "accent")

    fore = s.loft("ForeLink", [(-24.0, 3.0, -2.0, 3.0, 1.0), (-19.0, 5.3, -4.0, 4.4, 0.8),
                               (-9.0, 5.3, -4.0, 4.4, 0.8), (-7.0, 4.7, -3.0, 4.0, 0.8)], "second")
    s.niche([fore], LAYOUT["containers"][0]["centre"], LAYOUT["containers"][0]["size"], -4.0)
    s.loft("AftLink", [(22.0, 4.7, -3.0, 4.0, 0.8), (24.0, 5.3, -4.0, 4.6, 1.0), (36.0, 5.3, -4.0, 4.6, 1.0),
                       (40.0, 4.0, -3.0, 4.0, 0.8)], "second")

    for side in (-1, 1):
        x = side * 9.0
        s.loft("CabinHull", [(-27.0, 1.2, -1.2, 1.6, 0.5, x), (-18.0, 4.5, -4.0, 5.0, 1.4, x),
                             (36.0, 4.5, -4.0, 5.0, 1.4, x), (41.5, 3.4, -3.0, 4.0, 1.0, x)])
        s.box("RoofLine", (side * 13.53, 3.15, 9.0), (0.14, 0.7, 53.0), "accent")
        if s.lod != "LOD2":
            s.box("WellRim", (side * 4.95, 4.85, 7.5), (0.5, 0.3, 29.0), "accent")
            for z in (-11.5, 11.5):
                s.box("CapsuleBay", (x, 5.02, z), (6.2, 0.14, 10.0), "dark")
        for y in (-1.2, 1.8):
            s.window_row(side * 13.56, y, -16.0, 34.0, side, skip=6)
            s.window_row(side * 4.44, y, -5.0, 21.0, -side, skip=5)
        s.window_row(side * 3.06, 1.9, -41.2, -37.6, side, skip=9)
        s.cyl("MainNozzle", (x, 0.5, 43.0), 2.7, 3.4, "dark", radius_top=2.1)
        s.cyl("MainGlow", (x, 0.5, 44.8), 1.7, 0.4, "engine")
        s.loft("Fin", [(29.0, 0.25, 4.6, 5.4, 0.05, side * 11.5), (37.0, 0.3, 4.4, 10.5, 0.08, side * 11.5),
                       (40.5, 0.18, 8.0, 10.2, 0.05, side * 11.5)], "accent")
    s.rcs((13.6, -2.2, -16.0), (13.6, -2.2, 33.0), 1.1)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 1.4, 4.0, -36.5), (side * 1.4, 7.6, -34.5), 0.14)
            for z in (21.0, 25.0, 29.0):
                s.box("Radiator", (side * 9.0, 5.12, z), (5.4, 0.3, 2.2), "dark")
            for z in (-6.0, 5.0, 18.0):
                s.box("WellRib", (side * 4.45, 0.5, z), (0.25, 7.0, 0.7), "dark")
        for z in (26.0, 29.0, 32.0):
            s.box("LinkPlate", (0.0, 4.72, z), (6.4, 0.3, 2.2), "dark")
    s.collision([((-9.0, 0.5, 8.0), (9.0, 9.0, 64.0)), ((9.0, 0.5, 8.0), (9.0, 9.0, 64.0)),
                 ((0.0, 0.2, -15.0), (9.0, 8.4, 16.0)), ((0.0, 0.3, 31.0), (9.0, 8.6, 18.0)),
                 ((0.0, 2.2, -33.0), (5.0, 4.0, 22.0))])
