"""Albatros (233 u): liner.  A very broad hull with two deck bays sunk into it,
short swept wings and six drives in one row across the stern."""
from __future__ import annotations

ASSET_ID = "ship.concept.34.liner"
NAME = "Albatros"
GROUP = "fleet_v3"
ACCENT = "#D4A93A"
CLASS = "L"

HALF, LOW, CHAMFER = 30.0, -20.0, 2.5
BAY_TOP = 12.0
DECK = BAY_TOP - 0.06
BAY_Z = (-37.0, 37.0)
CONTAINER = (11.6, 12.3, 24.0)

LAYOUT = {
    "utility": [
        {"at": (2.4, 11.94, 77.0), "size": 3.6},
        {"at": (-2.4, 11.94, 77.0), "size": 3.6},
    ],
    "decoys": [
        {"at": (30.0, 0.0, 48.5), "out": (1, 0, 0), "size": 2.0},
        {"at": (-30.0, 0.0, 48.5), "out": (-1, 0, 0), "size": 2.0},
        {"at": (30.06, -1.5, -37.0), "out": (1, 0, 0), "size": 2.0},
        {"at": (-30.06, -1.5, -37.0), "out": (-1, 0, 0), "size": 2.0},
    ],
    "airlocks": [
        {"at": (30.0, -1.0, -56.0), "out": (1, 0, 0)},
        {"at": (-30.0, -1.0, -56.0), "out": (-1, 0, 0)},
        {"at": (30.0, -1.0, 60.0), "out": (1, 0, 0)},
        {"at": (-30.0, -1.0, 60.0), "out": (-1, 0, 0)},
    ],
    "turrets": [(side * 16.0, DECK, z) for z in (-80.0, 78.0) for side in (-1.0, 1.0)],
    "projectors": [
        {"at": (0.0, 1.0, -118.15), "facing": (0, 0, -1), "radius": 0.55},
        {"at": (0.0, LOW, -60.0), "facing": (0, -1, 0), "radius": 2.0},
        {"at": (-HALF, -4.0, -10.0), "facing": (-1, 0, 0), "radius": 1.3},
        {"at": (HALF, -4.0, -10.0), "facing": (1, 0, 0), "radius": 1.3},
        {"at": (-HALF, -4.0, 24.0), "facing": (-1, 0, 0), "radius": 1.3},
        {"at": (HALF, -4.0, 24.0), "facing": (1, 0, 0), "radius": 1.3},
        {"at": (0.0, DECK, -76.0), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (0.0, -5.0, 102.0), "facing": (0, 0, 1), "radius": 1.3},
    ],
    "drones": [{"kind": kind, "at": (side * HALF, 2.0, z), "out": (side, 0, 0)}
               for kind, z in (("guard", -40.0), ("mend", 40.0)) for side in (-1, 1)],
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, z)} for z in BAY_Z],
    "containers": [{"centre": (side * 9.0, LOW + 6.15, 40.0), "size": CONTAINER, "out": (0, -1, 0), "face": LOW}
                   for side in (-1.0, 1.0)],
    "capsules": [{"size": "large", "centre": (side * (HALF - 2.9), -12.0, z), "out": (side, 0, 0),
                  "face": side * HALF} for z in (-20.0, -4.0, 12.0) for side in (-1, 1)],
}


def build(s):
    from ships.seeadler import coarsen, deck_hull

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s, lod1=("BayLamp", "ShaftLamp"))
    fore = [(-118.0, 1.5, -2.0, 3.0, 0.5), (-107.0, 10.0, -8.0, 8.0, 2.5), (-94.0, 21.0, -15.0, DECK, 3.5),
            (-82.0, 28.0, -19.0, DECK, 3.0), (-72.0, HALF, LOW, DECK, CHAMFER)]
    aft = [(72.0, HALF, LOW, DECK, CHAMFER), (80.0, 27.0, -19.0, DECK, 3.0), (92.0, 23.0, -15.0, 11.0, 3.0),
           (102.0, 20.0, -11.0, 9.0, 2.5)]
    s.loft("Bow", fore)
    s.loft("Stern", aft)
    for z in BAY_Z:
        deck_hull(s, z, HALF, LOW, BAY_TOP, CHAMFER)
    s.loft("MidBulkhead", [(-2.0, HALF, LOW, DECK, CHAMFER), (2.0, HALF, LOW, DECK, CHAMFER)])

    # Small bridge behind the beak.
    s.loft("BridgeBase", [(-95.0, 3.0, 10.0, 12.6, 0.5), (-91.5, 4.8, 10.8, 14.2, 0.8),
                          (-84.0, 4.8, 11.6, 14.2, 0.8)], "second")
    s.loft("BridgeGlass", [(-93.0, 2.4, 13.2, 14.1, 0.2), (-90.6, 3.8, 14.1, 16.2, 0.6),
                           (-87.5, 3.8, 14.1, 16.2, 0.6)], "canopy")
    s.loft("BridgeHood", [(-87.55, 4.0, 14.0, 16.4, 0.6), (-84.5, 3.0, 14.0, 15.2, 0.4)])
    s.loft("Beak", [(-118.15, 1.7, 0.2, 1.8, 0.2), (-111.0, 7.2, 0.2, 1.8, 0.2)], "accent")

    for side in (-1, 1):
        # Golden sheer line along both flanks, rising from the beak.
        for line in (fore[1:], aft[:3]):
            s.loft("SheerLine", [(z, 0.16, 4.4, 5.4, 0.0, side * half) for z, half, *_ in line], "accent")
        s.box("DeckLine", (side * (HALF + 0.02), 4.9, 0.0), (0.28, 1.0, 144.0), "accent")
        s.box("KeelLine", (side * HALF, -16.4, 0.0), (0.3, 0.5, 144.0), "accent")

        # Long narrow wings; engines ride far outboard.
        s.plate("Wing", [(side * 28.0, 40.0), (side * 33.1, 56.0), (side * 38.5, 86.0), (side * 38.5, 93.0),
                         (side * 33.1, 77.0), (side * 26.0, 66.0)], -7.0, 1.8, "hull")
        s.plate("WingTip", [(side * 36.0, 72.0), (side * 38.5, 86.0), (side * 38.5, 93.0),
                            (side * 36.0, 84.0)], -6.03, 0.14, "accent")
        x = side * 28.0
        if far:
            s.cyl("Engine", (x, -7.0, 85.0), 5.6, 38.0, "hull")
            s.cyl("EngineGlow", (x, -7.0, 104.0), 3.4, 0.4, "engine")
        else:
            s.nacelle(x, -7.0, 66.0, 104.0, 5.6)
        s.plate("TailPylon", [(side * 9.0, 86.0), (side * 26.0, 88.0), (side * 26.0, 95.0), (side * 9.0, 93.0)],
                -5.0, 1.6, "second")
        # With the two pods six drives in one row.
        for x in (4.5, 13.5):
            if far:
                s.box("MainGlow", (side * x, -7.0, 105.1), (4.14, 4.14, 0.3), "engine")
                continue
            sides = 12 if detail else 8
            s.cyl("MainNozzle", (side * x, -7.0, 103.2), 3.6, 3.6, "dark", radius_top=2.8, segments=sides)
            s.cyl("MainGlow", (side * x, -7.0, 105.1), 2.3, 0.3, "engine", segments=sides)

        # Passenger decks; the rows keep clear of hatches, lamps and capsules.
        for y in (-7.0, -1.5, 8.0) if detail else (-1.5, 8.0):
            s.window_row(side * (HALF + 0.06), y, -70.0, 36.0 if y < 0 else 70.0, side, skip=6)
        s.window_row(side * (HALF + 0.06), -1.5, 46.0, 70.0, side, skip=6)
    rows = (-6.0, -2.0, 2.0, 8.0) if detail else (-2.0, 8.0)
    for y in rows:
        s.windows_on_loft(fore, y, -104.0, -74.0, skip=6)
    for y in rows:
        s.windows_on_loft(aft, y, 74.0, 98.0, skip=6)

    # Stern lounge and the tall tail fin.
    s.loft("Lounge", [(84.0, 6.0, 9.0, 14.0, 1.0), (89.0, 7.0, 8.5, 14.6, 1.2), (97.0, 5.0, 7.5, 13.0, 1.0)],
           "second")
    s.loft("Fin", [(84.3, 0.7, 13.0, 15.0, 0.15), (99.0, 0.9, 10.0, 19.0, 0.25), (107.0, 0.5, 14.0, 19.3, 0.15)],
           "accent")
    s.rcs((29.4, -2.0, -76.0), (HALF, -12.0, 58.0), 2.0)
    for side in (-1, 1):
        s.window_row(side * 7.06, 11.6, 86.0, 93.0, side, skip=9)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 3.0, 15.6, -86.0), (side * 3.0, 18.5, -84.0), 0.25)
            for x, z in ((8.0, -84.0), (22.0, -76.0), (10.0, 76.0), (22.0, 76.0)):
                s.box("Hatch", (side * x, DECK + 0.09, z), (2.4, 0.18, 2.4), "dark")
            s.box("DeckPlate", (side * 14.0, DECK + 0.07, 0.0), (6.0, 0.14, 2.6), "dark")

    boxes = [((0.0, -2.0, -91.0), (40, 27, 36)), ((0.0, 0.0, -112.0), (12, 10, 10)), ((0.0, -12.0, 0.0), (60, 16, 148)),
             ((0.0, 4.0, -73.0), (36, 16, 2)), ((0.0, 4.0, 0.0), (36, 16, 4)), ((0.0, 4.0, 73.0), (36, 16, 2)),
             ((0.0, -3.0, 83.0), (50, 28, 20)), ((0.0, 0.0, 98.0), (24, 18, 10))]
    for side in (-1, 1):
        boxes.append(((side * 24.0, 4.0, 0.0), (12, 16, 144)))
        boxes.append(((side * 28.0, -7.0, 85.0), (11.4, 11.4, 38)))
    s.collision(boxes)
