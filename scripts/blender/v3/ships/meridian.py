"""Meridian (97 u, class M): convertible all-rounder.  A wedge bow carries two
booms that end in engine pods; between them a deep hold takes two large
containers one behind the other in wells open to the belly."""
from __future__ import annotations

ASSET_ID = "ship.concept.14.allrounder"
NAME = "Meridian"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "M"

LARGE_BOX = (11.6, 12.3, 24.0)
BERTHS = ((0.0, -1.05, -9.0), (0.0, -1.05, 18.0))

LAYOUT = {
    "utility": [
        {"at": (0.0, 9.2, 3.0), "size": 2.2},
        {"at": (0.0, 9.2, 11.0), "size": 2.2},
        {"at": (0.0, 9.2, 14.5), "size": 2.2},
    ],
    "decoys": [
        {"at": (15.5, 0.0, 23.0), "out": (1, 0, 0), "size": 1.2},
        {"at": (-15.5, 0.0, 23.0), "out": (-1, 0, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (15.5, 0.5, -12.0), "out": (1, 0, 0), "size": 3.6},
        {"at": (-15.5, 0.5, -12.0), "out": (-1, 0, 0), "size": 3.6},
    ],
    "turrets": [(-12.0, 4.5, 0.0), (12.0, 4.5, 0.0)],
    "fixed": [(0.0, -0.5, -48.8)],
    "projectors": [
        {"at": (0.0, -0.5, -48.5), "facing": (0, 0, -1), "radius": 0.65, "near": True},
        {"at": (0.0, 1.5, 37.0), "facing": (0, 0, 1), "radius": 1.2, "near": True},
        {"at": (-10.0, 5.4, -25.5), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (10.0, 5.4, -25.5), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (-10.0, -5.6, -25.5), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (10.0, -5.6, -25.5), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (-15.5, 0.5, -12.0), "facing": (-1, 0, 0), "radius": 1.1},
        {"at": (15.5, 0.5, -12.0), "facing": (1, 0, 0), "radius": 1.1},
        {"at": (-12.0, -3.5, 22.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (12.0, -3.5, 22.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (0.0, 9.2, 20.0), "facing": (0, 1, 0), "radius": 1.2},
    ],
    "drones": [
        {"kind": "guard", "at": (-15.5, 0.5, 16.0), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (15.5, 0.5, 16.0), "out": (1, 0, 0)},
    ],
    "containers": [{"centre": centre, "size": LARGE_BOX, "out": (0, -1, 0), "face": -7.2} for centre in BERTHS],
    "capsules": [{"size": "medium", "centre": (side * 12.0, 3.3, 7.0), "out": (0, 1, 0), "face": 4.5}
                 for side in (-1, 1)],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    bow = [(-48.5, 1.5, -1.5, 0.5, 0.4), (-40.0, 8.0, -4.5, 3.8, 1.4), (-28.0, 15.7, -5.6, 5.4, 1.8),
           (-22.6, 15.7, -5.6, 5.4, 1.8)]
    s.loft("Bow", bow)
    # The hold: two belly wells under a deck of machinery.
    s.loft("Hold", [(-30.0, 6.0, -4.5, 6.0, 1.0), (-23.0, 8.8, -7.2, 8.0, 1.4), (31.0, 8.8, -7.2, 8.0, 1.4),
                    (37.0, 7.5, -3.0, 6.5, 1.0)], "second")
    s.loft("SpineDeck", [(-25.0, 3.0, 7.5, 9.2, 0.5), (29.0, 3.0, 7.5, 9.2, 0.5), (33.0, 2.0, 6.0, 8.4, 0.4)])
    s.loft("Stern", [(30.6, 10.0, -2.5, 3.0, 1.0), (36.5, 9.0, -2.0, 2.5, 1.0)], "second")
    for side in (-1, 1):
        x = side * 12.0
        s.loft("Boom", [(-25.0, 3.5, -3.5, 4.5, 0.9, x), (29.0, 3.5, -3.5, 4.5, 0.9, x),
                        (34.0, 2.5, -2.5, 3.5, 0.8, x)])
        if far:
            s.cyl("Pod", (x, 0.3, 39.5), 3.4, 17.0, "hull")
            s.cyl("PodGlow", (x, 0.3, 48.4), 2.0, 0.2, "engine")
        else:
            s.nacelle(x, 0.3, 30.0, 48.5, 3.4)
        # Accents: a bow chevron and a band around the front of each boom.
        s.plate("BowStripe", [(side * 4.0, -34.0), (side * 6.2, -34.0), (side * 10.6, -28.4), (side * 8.4, -28.4)],
                5.0, 0.9, "accent")
        s.box("BoomBand", (x, 0.5, -20.0), (7.14, 8.14 if far else 8.2, 2.2), "accent")
        if far:
            continue
        s.box("SpineStripe", (side * 1.7, 9.22, 2.0), (0.6, 0.08, 46.0), "accent")
        s.box("HoldStripe", (side * 6.6, 8.04, 4.0), (0.7, 0.12, 48.0), "accent")
    # Small bridge at the front of the hold.
    s.loft("BridgeGlass", [(-36.6, 1.2, 3.8, 5.2, 0.2), (-34.0, 2.6, 4.4, 7.6, 1.0), (-31.4, 2.6, 4.6, 7.6, 1.0)],
           "canopy")
    s.loft("BridgeHood", [(-31.45, 2.8, 4.6, 7.85, 1.0), (-26.0, 2.2, 5.0, 8.4, 0.5)])
    s.rcs((13.6, 0.0, -31.0), (15.7, -1.6, 27.0), 1.1)
    for y in (-1.6, 1.4):
        s.windows_on_loft(bow, y, -37.0, -24.0, skip=4)
    for side in (-1, 1):
        s.window_row(side * 15.56, 1.5, -18.0, -15.0, side, skip=6)
        s.window_row(side * 15.56, 1.5, -8.0, 9.6, side, skip=4)
        s.window_row(side * 15.56, -1.5, -8.0, 9.6, side, skip=4)
        # Crew deck above the booms.
        s.window_row(side * 8.86, 5.6, -18.0, 27.0, side, skip=3)
    if detail:
        for side in (-1, 1):
            s.between("Pipe", (side * 4.4, 8.2, -20.0), (side * 4.4, 8.2, 29.0), 0.35)
            s.between("Mast", (side * 3.0, 4.8, -27.0), (side * 4.6, 10.4, -24.0), 0.16)
            for z in (21.0, 23.5, 26.0):
                s.box("Radiator", (side * 12.0, 4.55, z), (4.4, 0.14, 1.4), "dark")
            s.box("BoomHatch", (side * 12.0, 4.54, -12.0), (3.6, 0.12, 6.0), "second")
        for z in (-12.0, -2.0, 8.0, 26.0):
            s.box("SpinePlate", (0.0, 9.26, z - 1.0), (2.2, 0.14, 5.0), "second")
    s.collision([((0, 0, -36), (20, 10, 25)), ((-12, 0.5, 4.5), (7, 8, 59)), ((12, 0.5, 4.5), (7, 8, 59)),
                 ((0, 0.8, 4.0), (18, 16, 56)), ((0, 0.5, 33.5), (19, 5.5, 6)),
                 ((-12, 0.3, 41), (7, 7, 15)), ((12, 0.3, 41), (7, 7, 15))])
