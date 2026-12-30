"""Zisterne (205 u, class L): bow block, three pairs of big spherical tanks on a
thick core spine and a broad stern with the deck bay for one small ship."""

ASSET_ID = "ship.concept.24.tanker"
NAME = "Zisterne"
GROUP = "fleet_v3"
ACCENT = "#D9A521"
CLASS = "L"

TANK_X, TANK_R, TANK_Z = 17.0, 13.0, (-41.0, -14.0, 13.0)
HALF, LOW, CHAMFER = 30.0, -18.0, 2.5
BOW_HALF = 28.0
BAY_TOP, BAY_Z = 10.0, 68.0
DECK = BAY_TOP - 0.06
SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "utility": [
        {"at": (15.2, 13.0, 16.0), "size": 3.6},
        {"at": (-15.2, 13.0, 16.0), "size": 3.6},
        {"at": (12.0, 13.0, 10.0), "size": 3.6},
        {"at": (-12.0, 13.0, 10.0), "size": 3.6},
    ],
    "decoys": [
        {"at": (30.0, 1.25, 65.0), "out": (1, 0, 0), "size": 2.0},
        {"at": (-30.0, 1.25, 65.0), "out": (-1, 0, 0), "size": 2.0},
        {"at": (30.0, 0.0, -11.0), "out": (1, 0, 0), "size": 2.0},
        {"at": (-30.0, 0.0, -11.0), "out": (-1, 0, 0), "size": 2.0},
    ],
    "airlocks": [
        {"at": (30.0, -2.0, 50.0), "out": (1, 0, 0)},
        {"at": (-30.0, -2.0, 50.0), "out": (-1, 0, 0)},
        {"at": (30.0, -2.0, 86.0), "out": (1, 0, 0)},
        {"at": (-30.0, -2.0, 86.0), "out": (-1, 0, 0)},
    ],
    "turrets": [(-20.0, 12.0, -75.0), (20.0, 12.0, -75.0), (-20.0, DECK, 108.0), (20.0, DECK, 108.0)],
    "projectors": [
        {"at": (0.0, -2.0, -86.0), "facing": (0, 0, -1), "radius": 1.4},
        {"at": (-BOW_HALF, 6.0, -68.0), "facing": (-1, 0, 0), "radius": 1.2},
        {"at": (BOW_HALF, 6.0, -68.0), "facing": (1, 0, 0), "radius": 1.2},
        {"at": (0.0, 12.0, -76.0), "facing": (0, 1, 0), "radius": 1.6},
        {"at": (0.0, -16.5, -14.0), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (-HALF, 2.0, 98.0), "facing": (-1, 0, 0), "radius": 1.2},
        {"at": (HALF, 2.0, 98.0), "facing": (1, 0, 0), "radius": 1.2},
        {"at": (0.0, LOW, 68.0), "facing": (0, -1, 0), "radius": 1.6},
        {"at": (0.0, 4.0, 115.0), "facing": (0, 0, 1), "radius": 1.1},
    ],
    "drones": [{"kind": "grab", "at": (side * BOW_HALF, 2.0, -68.0), "out": (side, 0, 0)} for side in (-1, 1)],
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, BAY_Z)}],
    "containers": (
        [{"centre": (side * (BOW_HALF - 2.0), -6.0, -68.0), "size": SMALL_BOX, "out": (side, 0, 0),
          "face": side * BOW_HALF} for side in (-1, 1)]
        + [{"centre": (side * (HALF - 2.0), -13.0, 68.0), "size": SMALL_BOX, "out": (side, 0, 0),
            "face": side * HALF} for side in (-1, 1)]
    ),
    "capsules": [{"size": "large", "centre": (side * (HALF - 2.9), -13.0, z), "out": (side, 0, 0),
                  "face": side * HALF} for z in (46.0, 90.0) for side in (-1, 1)],
}


def tank(s, x, z):
    """Faceted sphere with an equator band and a top hatch."""
    profile = ((-1.0, 0.42), (-0.8, 0.72), (-0.42, 1.0), (0.42, 1.0), (0.8, 0.72), (1.0, 0.42))
    if s.lod == "LOD2":
        profile = (profile[0], profile[2], profile[3], profile[5])
    r = TANK_R
    s.loft("Tank", [(z + at * r, width * r, -width * r, width * r, 0.45 * width * r, x) for at, width in profile])
    s.loft("TankBand", [(z + at, r + 0.18, -r - 0.18, r + 0.18, 0.45 * r + 0.08, x) for at in (-1.0, 1.0)],
           "accent")
    if s.lod != "LOD2":
        s.cyl("TankHatch", (x, r + 0.15, z - 3.0), 1.8, 0.4, "dark", axis="Y", segments=8)


def build(s):
    from ships.seeadler import coarsen, deck_hull

    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    coarsen(s)
    bow = [(-86.0, 12.0, -9.0, 5.0, 3.0), (-78.0, BOW_HALF, -16.0, 12.0, 4.0), (-60.0, BOW_HALF, -16.0, 12.0, 4.0),
           (-55.0, 20.0, -12.0, 9.0, 3.0)]
    s.loft("BowBlock", bow)
    if near:
        s.loft("BowBelt", [(-61.4, 28.15, -16.15, 12.15, 4.05), (-60.4, 28.15, -16.15, 12.15, 4.05)], "accent")

    # Core spine (reactor and pumps) with the tanks and the frames between them.
    s.loft("Spine", [(-56.0, 8.0, -11.0, 8.0, 2.5), (28.0, 8.0, -11.0, 8.0, 2.5)], "second")
    s.loft("ReactorPod", [(-40.0, 4.0, -15.0, -10.5, 1.5), (-34.0, 7.0, -16.5, -10.5, 2.0),
                          (6.0, 7.0, -16.5, -10.5, 2.0), (12.0, 4.0, -15.0, -10.5, 1.5)])
    for x in (-TANK_X, TANK_X):
        for z in TANK_Z:
            tank(s, x, z)
    for z in (-54.5, -27.5, -0.5, 26.5) if near else ():
        s.box("Frame", (0.0, -0.9, z), (18.0, 20.4, 0.8), "dark")
        s.box("ManifoldPost", (0.0, 9.0, z), (1.6, 2.4, 1.0), "dark")
        s.cyl("ManifoldCollar", (0.0, 10.6, z), 2.2, 1.2, "accent", segments=8)
    s.cyl("Manifold", (0.0, 10.6, -14.0), 1.8, 84.0, "hull", segments=8)
    if near:
        for side in (-1, 1):
            s.cyl("FeedPipe", (side * 4.0, -12.0, -14.0), 0.9, 84.0, "dark", segments=6)

    # Stern: front bulkhead, the bay and the engine section.
    s.loft("SternFront", [(27.0, 20.0, -14.0, 8.0, 3.0), (31.0, HALF, LOW, DECK, CHAMFER),
                          (BAY_Z - 35.0, HALF, LOW, DECK, CHAMFER)])
    deck_hull(s, BAY_Z, HALF, LOW, BAY_TOP, CHAMFER)
    stern = [(BAY_Z + 35.0, HALF, LOW, DECK, CHAMFER), (107.0, HALF, LOW, DECK, CHAMFER),
             (115.0, 27.5, -14.0, 8.0, 3.0)]
    s.loft("EngineBlock", stern)
    for x in (-22.5, -13.5, -4.5, 4.5, 13.5, 22.5):
        if near:
            s.cyl("MainNozzle", (x, -4.0, 116.4), 3.8, 3.0, "dark", radius_top=2.9)
        s.cyl("MainGlow", (x, -4.0, 118.0), 2.3, 0.3, "engine")
    for side in (-1, 1):
        if near:
            s.box("HazardStripe", (side * (HALF + 0.06), 6.5, BAY_Z), (0.14, 0.9, 66.0), "accent")
            s.box("TransferPort", (side * (HALF + 0.06), -2.0, BAY_Z), (0.12, 4.0, 6.0), "dark")
        for y in (-6.0, 1.0, 4.0):
            s.window_row(side * (HALF + 0.06), y, 38.0, 58.0, side, skip=5)
            s.window_row(side * (HALF + 0.06), y, 78.0, 92.0, side, skip=5)
    for y in (-10.0, -2.0, 9.0):
        s.windows_on_loft(bow, y, -77.0, -62.0, skip=4)

    # Small bridge behind the bow turrets.
    s.loft("BridgeBase", [(-71.0, 4.0, 11.8, 13.2, 0.3), (-68.0, 6.0, 11.8, 14.2, 0.5), (-60.5, 5.0, 10.8, 14.2, 0.4)],
           "second")
    s.loft("BridgeGlass", [(-70.6, 3.0, 13.0, 14.0, 0.2), (-68.0, 4.4, 14.1, 17.0, 0.9), (-64.5, 4.4, 14.1, 17.0, 0.9)],
           "canopy")
    s.loft("BridgeRoof", [(-64.55, 4.6, 14.0, 17.2, 0.9), (-61.0, 3.0, 14.0, 15.4, 0.4)])
    s.rcs((BOW_HALF, -10.0, -74.0), (HALF, -8.0, 101.0), 1.6)
    if detail:
        for side in (-1, 1):
            s.box("BowStripe", (side * (BOW_HALF + 0.06), -12.0, -69.0), (0.14, 0.9, 12.0), "accent")
            s.between("Mast", (side * 4.0, 13.0, -62.0), (side * 5.0, 21.0, -59.0), 0.22)
            for z in TANK_Z:
                s.between("FeedArm", (side * 1.0, 10.6, z + 4.0), (side * (TANK_X - 4.0), TANK_R - 0.1, z + 3.0), 0.6)
        for z in (106.0, 110.0):
            for x in (-8.0, 8.0):
                s.box("Radiator", (x, DECK + 0.25, z), (6.0, 0.5, 1.8), "dark")

    boxes = [((0.0, -2.0, -70.0), (56, 28, 30)), ((0.0, -3.0, -83.0), (30, 16, 6)), ((0.0, -2.0, -14.0), (16, 26, 84)),
             ((0.0, -1.0, 29.0), (40, 22, 4)), ((0.0, -12.0, 68.0), (60, 12, 74)), ((0.0, 2.0, 32.0), (36, 16, 2)),
             ((0.0, 2.0, 105.0), (36, 16, 4)), ((0.0, -3.0, 111.0), (48, 24, 8))]
    for side in (-1, 1):
        boxes.append(((side * TANK_X, 0.0, -14.0), (25, 25, 80)))
        boxes.append(((side * 24.0, 2.0, BAY_Z), (12, 16, 74)))
    s.collision(boxes)
