"""Biber (60 u): salvage tug.  A broad blunt working deck with fenders, two
engine booms enclosing an open tow bay, a crossbar with winch and a tow arch."""
from __future__ import annotations

ASSET_ID = "ship.concept.36.schlepper"
NAME = "Biber"
GROUP = "fleet_v3"
ACCENT = "#3F9E6B"
CLASS = "M"

BOOM_X = 9.2

LAYOUT = {
    "turrets": [(-8.0, 4.0, -10.0), (8.0, 4.0, -10.0)],
    "projectors": [
        {"at": (-3.6, 1.0, -29.0), "facing": (0, 0, -1), "radius": 1.0},
        {"at": (3.6, 1.0, -29.0), "facing": (0, 0, -1), "radius": 1.0},
        {"at": (-3.4, -1.0, 22.0), "facing": (0, 0, 1), "radius": 0.9},
        {"at": (3.4, -1.0, 22.0), "facing": (0, 0, 1), "radius": 0.9},
        {"at": (-11.5, -0.5, -7.0), "facing": (-1, 0, 0), "radius": 1.0},
        {"at": (11.5, -0.5, -7.0), "facing": (1, 0, 0), "radius": 1.0},
        {"at": (-12.0, -0.8, 19.0), "facing": (-1, 0, 0), "radius": 1.0},
        {"at": (12.0, -0.8, 19.0), "facing": (1, 0, 0), "radius": 1.0},
        {"at": (-6.0, -4.0, -17.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (6.0, -4.0, -17.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (-BOOM_X, -4.0, 9.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (BOOM_X, -4.0, 9.0), "facing": (0, -1, 0), "radius": 1.0},
    ],
    "drones": [
        {"kind": "grab", "at": (-11.5, -0.5, -16.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (11.5, -0.5, -16.0), "out": (1, 0, 0)},
        {"kind": "grab", "at": (-12.0, -0.8, 12.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (12.0, -0.8, 12.0), "out": (1, 0, 0)},
    ],
    "gear": [(-7.6, -4.0, -21.0), (7.6, -4.0, -21.0), (-BOOM_X, -4.0, 20.0), (BOOM_X, -4.0, 20.0)],
    "ground": -4.65,
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    deck = [(-29.0, 7.0, -3.2, 2.4, 1.2), (-23.0, 11.5, -4.0, 4.0, 1.6), (-4.0, 11.5, -4.0, 4.0, 1.6),
            (0.0, 8.4, -4.0, 3.4, 1.4)]
    s.loft("Hull", deck)
    s.loft("Neck", [(-1.0, 5.4, -4.0, 3.0, 1.2), (8.0, 4.4, -4.0, 3.0, 1.2)], "second")
    for side in (-1, 1):
        boom = [(-3.0, 2.4, -4.0, 1.6, 0.8, side * BOOM_X), (4.0, 2.8, -4.0, 2.2, 0.8, side * BOOM_X),
                (22.0, 2.8, -4.0, 2.2, 0.8, side * BOOM_X), (25.5, 2.2, -3.4, 1.6, 0.7, side * BOOM_X)]
        s.loft("Boom", [boom[0], boom[2]] if far else boom)
        s.cyl("MainNozzle", (side * BOOM_X, -1.0, 27.2), 2.8, 5.0, "dark", radius_top=2.3)
        if far:
            s.box("MainGlow", (side * BOOM_X, -1.0, 29.85), (3.2, 3.2, 0.2), "engine")
        else:
            s.cyl("NozzleBand", (side * BOOM_X, -1.0, 25.6), 2.92, 1.0, "accent")
            s.cyl("MainGlow", (side * BOOM_X, -1.0, 29.8), 1.8, 0.3, "engine")
        # Tow arch: a leg on each boom, joined by the beam below.
        s.between("ArchLeg", (side * 9.4, 2.0, 16.0), (side * 6.4, 8.0, 21.0), 0.6, "accent")
    s.between("ArchBeam", (-6.9, 8.0, 21.0), (6.9, 8.0, 21.0), 0.7, "accent")
    s.box("TowBeam", (0.0, -1.0, 20.0), (13.2, 3.0, 4.0), "second")
    s.box("Fender", (0.0, -1.9, -29.45), (13.0, 2.0, 1.1), "dark")
    # Wheelhouse, narrow enough to leave both turrets free.
    glazing = [(-23.6, 2.8, 3.9, 4.8, 0.2), (-21.4, 3.8, 4.4, 6.9, 0.8), (-19.6, 3.8, 4.4, 6.9, 0.8)]
    s.loft("Glazing", [glazing[0], glazing[2]] if far else glazing, "canopy")
    s.loft("Wheelhouse", [(-19.7, 4.2, 3.8, 7.3, 0.9), (-12.0, 4.0, 3.8, 7.0, 0.9), (-7.0, 2.6, 3.8, 5.0, 0.4)])
    if not far:
        s.cyl("Winch", (0.0, 1.2, 20.0), 1.4, 6.4, "dark", axis="X")
        s.cyl("Cable", (0.0, 1.2, 20.0), 1.55, 3.0, "second", axis="X")
        for side in (-1, 1):
            s.box("WinchCheek", (side * 3.6, 1.2, 20.0), (0.7, 2.8, 2.8), "accent")
            s.box("TowBitt", (side * 2.0, -0.9, 17.6), (0.9, 1.6, 0.9), "dark")
            # Green working stripes along booms and flanks.
            s.box("BoomStripe", (side * BOOM_X, 2.24, 7.6), (1.4, 0.12, 13.0), "accent")
            s.box("FlankStripe", (side * 11.54, 2.0, -12.0), (0.12, 0.6, 15.0), "accent")
            s.window_row(side * 11.57, 0.9, -12.0, -10.0, side, skip=5)
            s.window_row(side * 11.57, 0.9, -22.0, -19.6, side, skip=5)
            s.window_row(side * 4.26, 5.4, -18.4, -13.0, side, skip=4)
            s.box("FenderPost", (side * 6.0, -1.9, -29.7), (1.2, 3.0, 0.8), "accent")
        s.box("CapsuleBay", (0.0, 3.02, 3.4), (5.0, 0.14, 7.0), "dark")
        s.box("RoofPlate", (0.0, 7.3, -15.6), (4.2, 0.2, 5.0), "second")
        s.rcs((11.9, 1.0, -24.0), (12.3, 0.8, 5.0), 1.2)
    if detail:
        for side in (-1, 1):
            # Two utility (towing) modules on the aft working deck.
            s.box("Module", (side * 7.2, 4.3, -3.6), (4.0, 0.6, 3.6), "second")
            s.box("ModuleCap", (side * 7.2, 4.66, -3.6), (2.6, 0.14, 2.2), "dark")
            # Hydraulic lines run from the neck down onto the tow beam.
            s.between("Pipe", (side * 4.0, 2.9, 5.0), (side * 4.6, 0.5, 18.6), 0.4)
            s.between("Mast", (side * 2.4, 7.2, -13.0), (side * 2.6, 11.0, -11.4), 0.16)
            s.box("Searchlight", (side * 3.2, 7.6, -19.0), (1.0, 0.6, 0.7), "window")
            s.box("ArchLamp", (side * 4.4, 7.2, 21.0), (0.9, 0.3, 0.6), "window")
            for z in (-20.0, -16.0, -12.0):
                s.box("Bollard", (side * 9.9, 4.35, z - 3.0), (0.7, 0.8, 0.7), "dark")
            for x in (1.6, 4.4):
                s.box("HazardBlock", (side * x, -1.9, -30.02), (1.2, 1.9, 0.08), "accent")
    s.collision([((0.0, 0.2, -15.0), (23.0, 8.4, 30.0)), ((0.0, -0.5, 4.0), (9.6, 7.0, 9.0)),
                 ((-BOOM_X, -0.9, 14.0), (5.8, 6.4, 32.0)), ((BOOM_X, -0.9, 14.0), (5.8, 6.4, 32.0)),
                 ((0.0, -0.4, 20.0), (13.2, 4.6, 4.0))])
