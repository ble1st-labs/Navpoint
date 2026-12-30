"""Horizont (216 u, class L): long-range frigate.  Pointed bow, gun shoulder, a
short waist, a very broad midship with two deck bays sunk into it and two
outboard nacelles."""
from __future__ import annotations

ASSET_ID = "ship.concept.15.dauerwache"
NAME = "Horizont"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "L"

HALF, LOW, CHAMFER = 30.0, -24.0, 2.5
BAY_TOP = 8.0
DECK = BAY_TOP - 0.06
BAY_Z = (-19.0, 57.0)
LARGE_BOX = (11.6, 12.3, 24.0)
SPONSON_TOP = DECK - 0.14

LAYOUT = {
    "utility": [
        {"at": (0.0, 7.2, -62.0), "size": 3.6},
        {"at": (7.2, 7.94, -69.0), "size": 3.6},
        {"at": (-7.2, 7.94, -69.0), "size": 3.6},
    ],
    "decoys": [
        {"at": (35.8, 1.25, 53.5), "out": (1, 0, 0), "size": 2.0},
        {"at": (-35.8, 1.25, 53.5), "out": (-1, 0, 0), "size": 2.0},
        {"at": (30.0, 0.0, -27.5), "out": (1, 0, 0), "size": 2.0},
        {"at": (-30.0, 0.0, -27.5), "out": (-1, 0, 0), "size": 2.0},
    ],
    # The aft pair sits on sponsons outboard of the sliding bay doors.
    "turrets": [(-19.0, DECK, -72.0), (19.0, DECK, -72.0), (0.0, DECK, -72.0),
                (-32.5, SPONSON_TOP, 57.0), (32.5, SPONSON_TOP, 57.0)],
    "fixed": [(-20.0, -1.0, -81.6), (20.0, -1.0, -81.6)],
    "projectors": [
        {"at": (0.0, -1.2, -104.0), "facing": (0, 0, -1), "radius": 0.65},
        {"at": (0.0, DECK, -56.0), "facing": (0, 1, 0), "radius": 1.6},
        {"at": (0.0, LOW, -44.0), "facing": (0, -1, 0), "radius": 1.8},
        {"at": (-18.0, -4.0, -64.0), "facing": (-1, 0, 0), "radius": 1.4},
        {"at": (18.0, -4.0, -64.0), "facing": (1, 0, 0), "radius": 1.4},
        {"at": (-HALF, -4.0, -40.0), "facing": (-1, 0, 0), "radius": 1.6},
        {"at": (HALF, -4.0, -40.0), "facing": (1, 0, 0), "radius": 1.6},
        {"at": (0.0, LOW, 8.0), "facing": (0, -1, 0), "radius": 2.0},
        {"at": (0.0, LOW, 54.0), "facing": (0, -1, 0), "radius": 2.0},
        {"at": (0.0, 1.0, 106.0), "facing": (0, 0, 1), "radius": 1.4},
    ],
    "drones": [{"kind": "guard", "at": (side * HALF, -4.0, z), "out": (side, 0, 0)}
               for z in (8.0, 32.0) for side in (-1, 1)],
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, z)} for z in BAY_Z],
    "containers": [{"centre": (x, LOW + 6.15, -19.0), "size": LARGE_BOX, "out": (0, -1, 0), "face": LOW}
                   for x in (-9.0, 9.0)],
    "capsules": [{"size": "large", "centre": (side * (HALF - 2.9), -16.0, z), "out": (side, 0, 0),
                  "face": side * HALF} for z in (44.0, 70.0) for side in (-1, 1)],
}


def build(s):
    from ships.seeadler import coarsen, deck_hull

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s)
    bow = [(-104.0, 1.0, -3.0, 0.6, 0.2), (-92.0, 11.0, -11.0, 5.5, 2.5), (-80.0, 16.0, -16.0, DECK, 3.0)]
    s.loft("Bow", bow)
    s.loft("GunShoulder", [(-80.0, 18.0, -16.0, DECK, 2.0), (-77.0, 27.0, -18.0, DECK, 2.5),
                           (-67.0, 27.0, -19.0, DECK, 2.5)])
    s.loft("Waist", [(-67.0, 18.0, -20.0, 7.2, 2.0), (-59.0, 18.0, -22.0, 7.2, 2.0)], "second")
    # Bulkheads before, between and behind the two bays.
    s.loft("Bulkhead", [(-60.0, 23.0, -23.0, DECK, CHAMFER), (-56.0, HALF, LOW, DECK, CHAMFER),
                        (-54.0, HALF, LOW, DECK, CHAMFER)])
    s.loft("Bulkhead", [(16.0, HALF, LOW, DECK, CHAMFER), (22.0, HALF, LOW, DECK, CHAMFER)])
    for z in BAY_Z:
        deck_hull(s, z, HALF, LOW, BAY_TOP, CHAMFER)
    stern = [(92.0, HALF, LOW, DECK, CHAMFER), (97.0, HALF, LOW, DECK, CHAMFER), (106.0, 22.0, -18.0, DECK, 3.0)]
    s.loft("Stern", stern)

    for side in (-1, 1):
        # Bilge keels outboard of the container berths.
        s.loft("Keel", [(-48.0, 2.0, LOW - 1.0, LOW + 0.1, 0.4, side * 21.0),
                        (-42.0, 4.0, LOW - 2.5, LOW + 0.1, 0.8, side * 21.0),
                        (80.0, 4.0, LOW - 2.5, LOW + 0.1, 0.8, side * 21.0),
                        (88.0, 2.0, LOW - 1.0, LOW + 0.1, 0.4, side * 21.0)], "second")
        sponson = [(46.0, 1.5, 1.0, SPONSON_TOP, 0.6, side * 30.4), (50.0, 3.4, -1.0, SPONSON_TOP, 1.0, side * 32.4),
                   (64.0, 3.4, -1.0, SPONSON_TOP, 1.0, side * 32.4), (68.0, 1.5, 1.0, SPONSON_TOP, 0.6, side * 30.4)]
        s.loft("Sponson", sponson, "second")
        if not far:
            s.box("GunPort", (side * 20.0, -1.0, -80.4), (1.4, 1.1, 2.4), "dark")
        s.plate("NacellePylon", [(side * 28.0, 82.0), (side * 36.0, 87.0), (side * 36.0, 98.0), (side * 27.0, 96.0)],
                -10.0, 2.5, "second")
        if far:
            s.cyl("Pod", (side * 39.0, -10.0, 85.0), 5.5, 46.0, "hull")
            s.cyl("PodGlow", (side * 39.0, -10.0, 108.2), 3.3, 0.5, "engine")
        else:
            s.nacelle(side * 39.0, -10.0, 62.0, 108.0, 5.5)
        for x in (5.0, 13.5):
            if not far:
                s.cyl("MainNozzle", (side * x, -8.0, 107.0), 3.8, 2.4, "dark", radius_top=3.0)
            s.cyl("MainGlow", (side * x, -8.0, 108.4), 2.4, 0.4, "engine")
        s.plate("BowStripe", [(side * 8.0, -78.0), (side * 9.6, -78.0), (side * 13.6, -68.0), (side * 12.0, -68.0)],
                DECK + 0.06, 0.12, "accent")
        s.plate("Fin", [(side * 29.0, -20.0), (side * 40.0, -6.0), (side * 40.0, -1.0), (side * 29.0, -3.0)],
                -12.0, 0.9, "accent")
        if not far:
            s.box("ShoulderStripe", (side * 27.05, -2.0, -72.0), (0.14, 1.4, 8.0), "accent")
        for y in (-9.0, 2.0):
            s.window_row(side * (HALF + 0.06), y, -52.0, 90.0, side, skip=5)
        for y in (-12.0, -8.0, 1.0):
            s.window_row(side * 27.06, y, -75.0, -69.0, side, skip=5)
    s.windows_on_loft(bow, -2.0, -91.0, -82.0, skip=4)
    for y in (-10.0, -5.0, 2.0):
        s.windows_on_loft(stern, y, 93.0, 104.0, skip=4)

    # Small bridge on the stern, behind both bays.
    s.loft("BridgeBase", [(93.4, 6.0, 7.8, 10.6, 0.5), (96.0, 8.0, 7.8, 10.6, 0.6), (103.0, 6.0, 7.8, 10.6, 0.6)],
           "second")
    s.loft("BridgeGlass", [(93.8, 3.0, 10.5, 11.3, 0.2), (96.0, 5.0, 10.5, 14.2, 1.2), (99.0, 5.0, 10.5, 14.2, 1.2)],
           "canopy")
    s.loft("BridgeHood", [(98.95, 5.2, 10.4, 14.4, 1.2), (103.2, 3.0, 10.4, 11.6, 0.4)])
    s.rcs((HALF, -12.0, -46.0), (HALF, -12.0, 76.0), 1.6)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 3.0, 14.0, 99.0), (side * 4.0, 21.0, 103.0), 0.24)
            s.between("Pipe", (side * 14.0, 8.3, -67.5), (side * 14.0, 8.3, -77.0), 0.5)
            for z in (-66.0, -63.0):
                s.box("Vent", (side * 7.0, DECK + 0.06, z), (3.4, 0.12, 1.4), "dark")
            for x in (10.0, 24.0):
                s.box("DeckPlate", (side * x, DECK + 0.06, 19.0), (5.0, 0.12, 2.2), "second")

    boxes = [((0.0, -4.0, -92.0), (24, 15, 24)), ((0.0, -6.0, -73.5), (54, 25, 13)), ((0.0, -7.0, -63.0), (36, 28, 8)),
             ((0.0, -16.0, 19.0), (60, 16, 150)), ((0.0, 0.0, -55.0), (36, 16, 2)), ((0.0, 0.0, 19.0), (36, 16, 6)),
             ((0.0, 0.0, 94.0), (36, 16, 4)), ((0.0, -6.0, 101.0), (50, 28, 10))]
    for side in (-1, 1):
        boxes.append(((side * 24.0, 0.0, 19.0), (12, 16, 150)))
        boxes.append(((side * 39.0, -10.0, 85.0), (11, 11, 46)))
        boxes.append(((side * 32.8, 3.4, 57.0), (5.6, 9, 20)))
    s.collision(boxes)
