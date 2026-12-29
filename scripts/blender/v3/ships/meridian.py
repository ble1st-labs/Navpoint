"""Meridian (97 u, class M): convertible all-rounder.  A wedge bow carries two
booms that end in engine pods; between them a narrow spine holds two large
containers one behind the other, with open slots on both sides."""
from __future__ import annotations

ASSET_ID = "ship.concept.14.allrounder"
NAME = "Meridian"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "M"

LARGE_BOX = (11.6, 12.3, 24.0)
BERTHS = ((0.0, -1.0, -9.0), (0.0, -1.0, 18.0))

LAYOUT = {
    "turrets": [(-12.0, 4.5, 0.0), (12.0, 4.5, 0.0)],
    "fixed": [(0.0, -0.5, -48.8)],
    "projectors": [
        {"at": (-10.0, 5.0, -25.5), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (10.0, 5.0, -25.5), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (0.0, -5.0, -26.0), "facing": (0, -1, 0), "radius": 1.4},
        {"at": (-15.5, 0.5, -12.0), "facing": (-1, 0, 0), "radius": 1.1},
        {"at": (15.5, 0.5, -12.0), "facing": (1, 0, 0), "radius": 1.1},
        {"at": (-12.0, -3.5, 22.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (12.0, -3.5, 22.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (0.0, 8.6, 20.0), "facing": (0, 1, 0), "radius": 1.2},
    ],
    "drones": [
        {"kind": "guard", "at": (-15.5, 0.5, 16.0), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (15.5, 0.5, 16.0), "out": (1, 0, 0)},
    ],
    "containers": [{"centre": centre, "size": LARGE_BOX} for centre in BERTHS],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    bow = [(-48.5, 1.5, -1.5, 0.5, 0.4), (-40.0, 8.0, -4.0, 3.5, 1.4), (-28.0, 15.7, -5.0, 5.0, 1.8),
           (-23.0, 15.7, -5.0, 5.0, 1.8)]
    s.loft("Bow", bow)
    # Spine over the berths; its ends reach into the bow and the stern block.
    s.loft("Spine", [(-31.0, 2.0, 4.0, 5.6, 0.4), (-23.0, 3.6, 4.4, 8.6, 1.0), (-21.0, 3.6, 5.5, 8.6, 1.0),
                     (30.5, 3.6, 5.5, 8.6, 1.0), (37.0, 2.4, 1.0, 7.5, 0.8)], "second")
    s.loft("Stern", [(30.6, 10.0, -2.5, 3.0, 1.0), (36.5, 9.0, -2.0, 2.5, 1.0)], "second")
    s.box("Crossbeam", (0.0, 5.0, 4.5), (19.0, 1.4, 1.6), "dark")
    for side in (-1, 1):
        x = side * 12.0
        s.loft("Boom", [(-25.0, 3.5, -3.5, 4.5, 0.9, x), (29.0, 3.5, -3.5, 4.5, 0.9, x),
                        (34.0, 2.5, -2.5, 3.5, 0.8, x)])
        if far:
            s.cyl("Pod", (x, 0.3, 39.5), 3.4, 17.0, "hull")
            s.cyl("PodGlow", (x, 0.3, 48.4), 2.0, 0.2, "engine")
        else:
            s.nacelle(x, 0.3, 30.0, 48.5, 3.4)
        s.box("CapsuleBay", (x, 4.52, 14.0), (4.6, 0.14, 8.4), "dark")
        # Accents: a bow chevron and a band around the front of each boom.
        s.plate("BowStripe", [(side * 3.0, -38.0), (side * 4.8, -38.0), (side * 11.0, -28.4), (side * 9.0, -28.4)],
                4.3 if far else 4.45, 1.2, "accent")
        s.box("BoomBand", (x, 0.5, -20.0), (7.14, 8.14 if far else 8.2, 2.2), "accent")
        if far:
            continue
        s.box("SpineStripe", (side * 2.1, 8.62, 4.0), (0.6, 0.08, 46.0), "accent")
        # Frame clamps that grip the ends of the two containers.
        for centre in BERTHS:
            for offset in (-8.0, 8.0):
                z = centre[2] + offset
                s.box("ClampArm", (side * 4.9, 5.8, z), (3.0, 0.6, 1.4), "dark")
                s.box("ClampJaw", (side * 6.3, 4.1, z), (0.7, 3.4, 1.4), "dark")
    if not far:
        s.box("GunPort", (0.0, -0.5, -48.3), (1.0, 0.7, 1.6), "dark")
    # Small bridge at the root of the spine.
    s.loft("BridgeGlass", [(-36.6, 1.2, 3.4, 4.5, 0.2), (-34.0, 2.6, 4.0, 6.6, 1.0), (-31.4, 2.6, 4.2, 6.6, 1.0)],
           "canopy")
    s.loft("BridgeHood", [(-31.4, 2.8, 4.2, 6.8, 1.0), (-27.0, 2.0, 4.4, 5.8, 0.5)])
    s.rcs((13.6, 0.0, -31.0), (15.7, -1.6, 27.0), 1.1)
    for y in (-1.6, 1.4):
        s.windows_on_loft(bow, y, -37.0, -24.0, skip=4)
    for side in (-1, 1):
        s.window_row(side * 15.56, 1.5, -18.0, -15.0, side, skip=6)
        s.window_row(side * 15.56, 1.5, -8.0, 11.0, side, skip=4)
        s.window_row(side * 15.56, -1.5, -8.0, 11.0, side, skip=4)
        # Crew deck looking into the open slot.
        s.window_row(side * 8.44, 1.5, -18.0, 22.0, -side, skip=3)
    if detail:
        for side in (-1, 1):
            s.between("Pipe", (side * 2.9, 8.5, -20.0), (side * 2.9, 8.5, 29.0), 0.35)
            s.between("Mast", (side * 3.0, 4.8, -27.0), (side * 4.6, 9.4, -24.0), 0.16)
            for z in (21.0, 23.5, 26.0):
                s.box("Radiator", (side * 12.0, 4.55, z), (4.4, 0.14, 1.4), "dark")
            s.box("BoomHatch", (side * 12.0, 4.54, -12.0), (3.6, 0.12, 6.0), "second")
        for z in (-12.0, -2.0, 12.0, 24.0):
            s.box("SpinePlate", (0.0, 8.66, z - 1.0), (2.4, 0.14, 5.0), "hull")
    s.collision([((0, 0, -36), (20, 9, 25)), ((-12, 0.5, 4.5), (7, 8, 59)), ((12, 0.5, 4.5), (7, 8, 59)),
                 ((0, 7, 4.5), (7.2, 3, 53)), ((0, 0.5, 33.5), (19, 5.5, 6)),
                 ((-12, 0.3, 41), (7, 7, 15)), ((12, 0.3, 41), (7, 7, 15))])
