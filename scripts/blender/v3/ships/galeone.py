"""Galeone (170 u, class L): broad freight hull with ten large containers in two
rows along the lower flanks and the deck bay sunk into the middle of the hull,
its floor deep inside and its door flush with the hull deck."""

ASSET_ID = "ship.concept.07.karawane"
NAME = "Galeone"
GROUP = "fleet_v3"
ACCENT = "#B4492F"
CLASS = "L"

HALF, LOW, CHAMFER = 28.0, -19.0, 2.5
BAY_TOP, BAY_Z = 12.0, 10.0
DECK = BAY_TOP - 0.06
LARGE_BOX = (11.6, 12.3, 24.0)
BERTH_Z = (-53.0, -26.5, 0.0, 26.5, 53.0)
BERTH_X, BERTH_Y = HALF - 3.8, -12.8  # 2 u proud of the flank
UPPER_Y = 3.0  # drone hatches and capsules above the containers

LAYOUT = {
    "utility": [
        {"at": (2.4, 11.94, 63.0), "size": 3.6},
        {"at": (-2.4, 11.94, 63.0), "size": 3.6},
        {"at": (2.4, 11.94, -48.0), "size": 3.6},
        {"at": (-2.4, 11.94, -48.0), "size": 3.6},
        {"at": (6.4, 11.94, -43.0), "size": 3.6},
        {"at": (-6.4, 11.94, -43.0), "size": 3.6},
    ],
    "decoys": [
        {"at": (28.06, 0.0, 50.0), "out": (1, 0, 0), "size": 2.0},
        {"at": (-28.06, 0.0, 50.0), "out": (-1, 0, 0), "size": 2.0},
        {"at": (28.0, 2.25, -26.5), "out": (1, 0, 0), "size": 2.0},
        {"at": (-28.0, 2.25, -26.5), "out": (-1, 0, 0), "size": 2.0},
    ],
    "airlocks": [
        {"at": (28.0, 3.0, -55.0), "out": (1, 0, 0)},
        {"at": (-28.0, 3.0, -55.0), "out": (-1, 0, 0)},
        {"at": (28.0, 3.0, 20.0), "out": (1, 0, 0)},
        {"at": (-28.0, 3.0, 20.0), "out": (-1, 0, 0)},
    ],
    "turrets": [(x, DECK, z) for z in (-48.0, 58.0) for x in (-22.0, 22.0)],
    "projectors": [
        {"at": (0.0, -2.0, -92.0), "facing": (0, 0, -1), "radius": 1.5},
        {"at": (-HALF, 6.5, -60.0), "facing": (-1, 0, 0), "radius": 1.1},
        {"at": (HALF, 6.5, -60.0), "facing": (1, 0, 0), "radius": 1.1},
        {"at": (0.0, LOW, -60.0), "facing": (0, -1, 0), "radius": 1.6},
        {"at": (0.0, DECK, -56.0), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (0.0, DECK, 54.0), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (-HALF, 6.5, -3.0), "facing": (-1, 0, 0), "radius": 1.2},
        {"at": (HALF, 6.5, -3.0), "facing": (1, 0, 0), "radius": 1.2},
        {"at": (-HALF, 6.5, 46.0), "facing": (-1, 0, 0), "radius": 1.1},
        {"at": (HALF, 6.5, 46.0), "facing": (1, 0, 0), "radius": 1.1},
        {"at": (0.0, LOW, 40.0), "facing": (0, -1, 0), "radius": 1.6},
        {"at": (0.0, 4.0, 76.0), "facing": (0, 0, 1), "radius": 1.2},
    ],
    "drones": (
        [{"kind": "guard", "at": (side * HALF, UPPER_Y, -44.0), "out": (side, 0, 0)} for side in (-1, 1)]
        + [{"kind": "grab", "at": (side * HALF, UPPER_Y, 32.0), "out": (side, 0, 0)} for side in (-1, 1)]
    ),
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, BAY_Z)}],
    "containers": [{"centre": (side * BERTH_X, BERTH_Y, z), "size": LARGE_BOX, "out": (side, 0, 0),
                    "face": side * HALF} for side in (-1, 1) for z in BERTH_Z],
    "capsules": [{"size": "large", "centre": (side * (HALF - 2.9), UPPER_Y, z), "out": (side, 0, 0),
                  "face": side * HALF} for z in (-14.0, 8.0) for side in (-1, 1)],
}


def build(s):
    from ships.seeadler import coarsen, deck_hull

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s, lod1=("BayLamp", "ShaftLamp", "RibTip"))
    bow = [(-92.0, 8.0, -8.0, 3.0, 2.0), (-82.0, 21.0, -14.5, 9.0, 3.5), (-72.0, HALF, LOW, DECK, CHAMFER),
           (BAY_Z - 35.0, HALF, LOW, DECK, CHAMFER)]
    s.loft("BowBlock", bow)
    deck_hull(s, BAY_Z, HALF, LOW, BAY_TOP, CHAMFER)
    stern = [(BAY_Z + 35.0, HALF, LOW, DECK, CHAMFER), (68.0, HALF, LOW, DECK, CHAMFER), (76.0, 25.5, -15.5, 11.0, 3.0)]
    s.loft("EngineBlock", stern)

    for side in (-1, 1):
        # Frames between the containers keep the look of the long cargo ladder.
        if not far:
            for z in (-66.3, -39.75, -13.25, 13.25, 39.75, 66.3):
                s.box("Rib", (side * (HALF + 0.8), BERTH_Y, z), (2.2, 14.6, 1.0), "second")
                s.box("RibTip", (side * (HALF + 0.8), BERTH_Y + 7.6, z), (2.4, 0.6, 1.1), "accent")
        s.box("SheerStripe", (side * (HALF + 0.06), -3.2, 0.0), (0.14, 0.8, 130.0), "accent")
        # Six drives in one row across the stern.
        for x in (4.2, 12.4, 20.6):
            if far:
                s.box("MainGlow", (side * x, -5.0, 78.4), (4.14, 4.14, 0.4), "engine")
                continue
            sides = 12 if detail else 8
            s.cyl("MainNozzle", (side * x, -5.0, 77.0), 3.6, 2.4, "dark", radius_top=2.8, segments=sides)
            s.cyl("MainGlow", (side * x, -5.0, 78.4), 2.3, 0.4, "engine", segments=sides)
        for y in (-0.8, 8.5) if detail else (8.5,):
            s.window_row(side * (HALF + 0.06), y, -70.0, 66.0, side, skip=5)
    for y in (-9.0, -4.0, 2.0) if detail else ():
        s.windows_on_loft(bow, y, -81.0, -73.0, skip=4)

    # Bridge on the forward deck, looking over the bay.
    s.loft("BridgeBase", [(-41.0, 6.0, 11.8, 12.6, 0.3), (-38.0, 9.0, 11.8, 13.6, 0.6), (-29.0, 9.0, 11.8, 13.6, 0.6)],
           "second")
    s.loft("BridgeGlass", [(-41.2, 3.6, 12.4, 13.2, 0.2), (-37.5, 6.0, 13.5, 15.8, 0.9), (-32.0, 6.0, 13.5, 15.8, 0.9)],
           "canopy")
    s.loft("BridgeRoof", [(-32.05, 6.2, 13.4, 16.0, 0.9), (-28.5, 4.0, 13.4, 14.4, 0.4)])
    s.rcs((HALF, 6.5, -67.0), (HALF, 6.5, 60.0), 1.6)
    if detail:
        for side in (-1, 1):
            s.between("SpinePipe", (side * 13.0, 12.4, -70.0), (side * 13.0, 12.4, -28.0), 0.55)
            s.between("Mast", (side * 5.0, 13.4, -31.0), (side * 5.8, 17.5, -29.0), 0.25)
            for z in (50.0, 54.0, 58.0, 62.0):
                s.box("Radiator", (side * 10.0, DECK + 0.3, z), (8.0, 0.6, 1.8), "dark")
            for z in (-66.0, -56.0):
                s.box("DeckHatch", (side * 6.0, DECK + 0.09, z), (3.0, 0.18, 3.0), "dark")

    boxes = [((0.0, -11.5, 0.0), (56, 15, 136)), ((0.0, 4.0, -45.5), (56, 16, 41)), ((0.0, 4.0, 56.5), (56, 16, 23)),
             ((0.0, -3.5, -77.0), (44, 22, 18)), ((0.0, -3.0, -89.0), (22, 13, 6)), ((0.0, -2.5, 72.0), (52, 27, 8)),
             ((0.0, 14.0, -34.0), (18, 5, 13))]
    for side in (-1, 1):
        boxes.append(((side * 23.0, 4.0, BAY_Z), (10, 16, 70)))
    s.collision(boxes)
