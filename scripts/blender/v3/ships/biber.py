"""Biber (60 u): salvage tug.  A broad blunt working deck with fenders, a deep
midship between two engine booms, a short open tow bay, a crossbar with winch and
a tow arch.  One rescue capsule lies flush under a hatch in the midship deck."""
from __future__ import annotations

ASSET_ID = "ship.concept.36.schlepper"
NAME = "Biber"
GROUP = "fleet_v3"
ACCENT = "#3F9E6B"
CLASS = "M"

BOOM_X = 9.0
SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 7.45, -16.85), "size": 2.2},
        {"at": (0.0, 4.21, -5.0), "size": 1.65},
    ],
    "decoys": [
        {"at": (4.8, 3.52, 14.0), "out": (0, 1, 0), "size": 1.2},
        {"at": (-4.8, 3.52, 14.0), "out": (0, 1, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (12.0, -1.1, 18.5), "out": (1, 0, 0), "size": 3.0},
        {"at": (-12.0, -1.1, 18.5), "out": (-1, 0, 0), "size": 3.0},
    ],
    "turrets": [(-8.0, 4.0, -10.0), (8.0, 4.0, -10.0)],
    "projectors": [
        {"at": (-3.6, 1.0, -29.0), "facing": (0, 0, -1), "radius": 1.0},
        {"at": (3.6, 1.0, -29.0), "facing": (0, 0, -1), "radius": 1.0},
        {"at": (-3.4, -1.0, 22.0), "facing": (0, 0, 1), "radius": 0.9},
        {"at": (3.4, -1.0, 22.0), "facing": (0, 0, 1), "radius": 0.9},
        {"at": (-11.5, -0.5, -7.0), "facing": (-1, 0, 0), "radius": 1.0},
        {"at": (11.5, -0.5, -7.0), "facing": (1, 0, 0), "radius": 1.0},
        {"at": (-12.0, -0.8, 19.6), "facing": (-1, 0, 0), "radius": 1.0},
        {"at": (12.0, -0.8, 19.6), "facing": (1, 0, 0), "radius": 1.0},
        {"at": (-6.0, -4.5, -17.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (6.0, -4.5, -17.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (-BOOM_X, -4.5, 9.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (BOOM_X, -4.5, 9.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (0.0, 3.52, 11.8), "facing": (0, 1, 0), "radius": 1.0},
    ],
    "drones": [
        {"kind": "grab", "at": (-11.5, -0.5, -16.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (11.5, -0.5, -16.0), "out": (1, 0, 0)},
        {"kind": "grab", "at": (-12.0, -0.8, 12.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (12.0, -0.8, 12.0), "out": (1, 0, 0)},
    ],
    "gear": [(-7.6, -4.5, -20.0), (7.6, -4.5, -20.0), (-BOOM_X, -4.5, 20.0), (BOOM_X, -4.5, 20.0)],
    "ground": -5.2,
    "containers": [{"centre": (side * 2.45, -2.7, 6.0), "size": SMALL_BOX, "out": (0, -1, 0), "face": -4.42}
                   for side in (-1, 1)],
    "capsules": [{"size": "medium", "centre": (0.0, 2.1, 5.4), "out": (0, 1, 0), "face": 3.52,
                  "flush": (1.85, -1.75, 2.3, 1.3)}],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    deck = [(-29.0, 7.0, -3.4, 2.4, 1.2), (-23.0, 11.5, -4.5, 4.0, 1.6), (-4.0, 11.5, -4.5, 4.0, 1.6),
            (0.0, 8.4, -4.5, 3.6, 1.4)]
    s.loft("Hull", deck)
    # Deep midship: reactor, containers and capsules.
    s.loft("Midship", [(-2.0, 6.6, -4.42, 3.52, 1.0), (15.0, 6.6, -4.42, 3.52, 1.0),
                       (16.6, 6.2, -3.5, 2.6, 0.8)])
    for side in (-1, 1):
        boom = [(-3.0, 2.4, -4.5, 1.6, 0.8, side * BOOM_X), (4.0, 3.0, -4.5, 2.2, 0.8, side * BOOM_X),
                (22.0, 3.0, -4.5, 2.2, 0.8, side * BOOM_X), (25.5, 2.3, -3.8, 1.6, 0.7, side * BOOM_X)]
        s.loft("Boom", [boom[0], boom[2]] if far else boom)
        s.cyl("MainNozzle", (side * BOOM_X, -1.1, 27.2), 2.9, 5.0, "dark", radius_top=2.4)
        if far:
            s.box("MainGlow", (side * BOOM_X, -1.1, 29.85), (3.2, 3.2, 0.2), "engine")
        else:
            s.cyl("NozzleBand", (side * BOOM_X, -1.1, 25.6), 3.02, 1.0, "accent")
            s.cyl("MainGlow", (side * BOOM_X, -1.1, 29.8), 1.9, 0.3, "engine")
        # Tow arch: a leg on each boom, joined by the beam below.
        s.between("ArchLeg", (side * 9.4, 2.0, 16.0), (side * 6.4, 7.4, 21.0), 0.6, "accent")
    s.between("ArchBeam", (-6.9, 7.4, 21.0), (6.9, 7.4, 21.0), 0.7, "accent")
    s.box("TowBeam", (0.0, -1.0, 20.0), (13.2, 3.0, 4.0), "second")
    if not far:
        s.box("Fender", (0.0, -1.9, -29.45), (13.0, 2.0, 1.1), "dark")
    # Wheelhouse, narrow enough to leave both turrets free.
    glazing = [(-23.6, 2.8, 3.9, 4.8, 0.2), (-21.4, 3.8, 4.4, 6.9, 0.8), (-19.6, 3.8, 4.4, 6.9, 0.8)]
    if not far:
        s.loft("Glazing", glazing, "canopy")
    s.loft("Wheelhouse", [(-19.7, 4.2, 3.8, 7.3, 0.9), (-12.0, 4.0, 3.8, 7.0, 0.9), (-7.0, 2.6, 3.8, 5.0, 0.4)])
    if not far:
        s.cyl("Winch", (0.0, 1.2, 20.0), 1.4, 6.4, "dark", axis="X")
        s.cyl("Cable", (0.0, 1.2, 20.0), 1.55, 3.0, "second", axis="X")
        for side in (-1, 1):
            s.box("WinchCheek", (side * 3.6, 1.2, 20.0), (0.7, 2.8, 2.8), "accent")
            s.box("TowBitt", (side * 2.0, -0.9, 17.6), (0.9, 1.6, 0.9), "dark")
            # Green working stripes along booms and flanks, below the drone doors.
            s.box("BoomStripe", (side * BOOM_X, 2.24, 7.6), (1.4, 0.12, 13.0), "accent")
            s.box("FlankStripe", (side * 11.54, -2.65, -13.0), (0.12, 0.4, 17.0), "accent")
            s.window_row(side * 11.57, 1.95, -12.0, -10.0, side, skip=5)
            s.window_row(side * 11.57, 1.95, -22.0, -19.6, side, skip=5)
            s.window_row(side * 4.26, 5.4, -18.4, -13.0, side, skip=4)
            s.box("FenderPost", (side * 6.0, -1.9, -29.7), (1.2, 3.0, 0.8), "accent")
        s.box("RoofPlate", (0.0, 7.3, -15.6), (4.2, 0.2, 5.0), "second")
        s.rcs((11.9, 1.0, -24.0), (12.3, 0.8, 5.0), 1.2)
    if detail:
        for side in (-1, 1):
            # Two utility (towing) modules on the aft working deck.
            s.box("Module", (side * 7.2, 4.3, -3.6), (4.0, 0.6, 3.6), "second")
            s.box("ModuleCap", (side * 7.2, 4.66, -3.6), (2.6, 0.14, 2.2), "dark")
            # Hydraulic lines run from the midship down onto the tow beam.
            s.between("Pipe", (side * 4.0, 3.0, 14.0), (side * 4.6, 0.5, 18.6), 0.4)
            s.between("Mast", (side * 2.4, 7.2, -13.0), (side * 2.6, 8.6, -11.4), 0.16)
            s.box("Searchlight", (side * 3.2, 7.6, -19.0), (1.0, 0.6, 0.7), "window")
            s.box("ArchLamp", (side * 4.4, 6.6, 21.0), (0.9, 0.3, 0.6), "window")
            for z in (-20.0, -16.0, -12.0):
                s.box("Bollard", (side * 9.9, 4.35, z - 3.0), (0.7, 0.8, 0.7), "dark")
            for x in (1.6, 4.4):
                s.box("HazardBlock", (side * x, -1.9, -30.02), (1.2, 1.9, 0.08), "accent")
    s.collision([((0.0, -0.2, -15.0), (23.0, 8.6, 30.0)), ((0.0, -0.4, 7.5), (13.2, 8.0, 17.0)),
                 ((-BOOM_X, -1.1, 14.0), (6.0, 6.8, 32.0)), ((BOOM_X, -1.1, 14.0), (6.0, 6.8, 32.0)),
                 ((0.0, -0.4, 20.0), (13.2, 4.6, 4.0))])
