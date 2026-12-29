"""Galeone (162 u, class L): long ladder of ten large containers between a bow
block and the engine block, with a raised stern castle above the aft berths
that carries the deck bay."""

ASSET_ID = "ship.concept.07.karawane"
NAME = "Galeone"
GROUP = "fleet_v3"
ACCENT = "#B4492F"
CLASS = "L"

LARGE_BOX = (11.6, 12.3, 24.0)
BERTH_X, BERTH_Z = 7.8, (-47.5, -22.5, 2.5, 27.5, 52.5)
RIB_Z = (-60.0, -35.0, -10.0, 15.0, 40.0, 65.0)
BAY_TOP, BAY_Z = 20.0, 42.0

LAYOUT = {
    "turrets": [(-9.0, 10.0, -68.0), (9.0, 10.0, -68.0), (-9.0, 12.0, 69.0), (9.0, 12.0, 69.0)],
    "projectors": [
        {"at": (0.0, -0.5, -81.0), "facing": (0, 0, -1), "radius": 1.5},
        {"at": (-14.0, 5.0, -70.4), "facing": (-1, 0, 0), "radius": 1.1},
        {"at": (14.0, 5.0, -70.4), "facing": (1, 0, 0), "radius": 1.1},
        {"at": (0.0, -8.0, -67.0), "facing": (0, -1, 0), "radius": 1.6},
        {"at": (0.0, 8.0, -47.5), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (0.0, 8.0, 2.5), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (-23.3, 14.0, 27.0), "facing": (-1, 0, 0), "radius": 1.2},
        {"at": (23.3, 14.0, 27.0), "facing": (1, 0, 0), "radius": 1.2},
        {"at": (-15.0, 7.2, 70.0), "facing": (-1, 0, 0), "radius": 1.1},
        {"at": (15.0, 7.2, 70.0), "facing": (1, 0, 0), "radius": 1.1},
        {"at": (0.0, -7.0, 71.0), "facing": (0, -1, 0), "radius": 1.6},
        {"at": (0.0, 7.0, 78.0), "facing": (0, 0, 1), "radius": 1.2},
    ],
    "drones": [
        {"kind": "guard", "at": (-14.0, 0.0, -66.5), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (14.0, 0.0, -66.5), "out": (1, 0, 0)},
        {"kind": "grab", "at": (-23.3, 14.0, 42.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (23.3, 14.0, 42.0), "out": (1, 0, 0)},
    ],
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, BAY_Z)}],
    "containers": [{"centre": (side * BERTH_X, 0.0, z), "size": LARGE_BOX}
                   for side in (-1, 1) for z in BERTH_Z],
}


def build(s):
    from ships import common

    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    bow = [(-81.0, 5.0, -5.0, 4.0, 2.0), (-72.0, 14.0, -8.0, 10.0, 3.0), (-62.5, 14.0, -8.0, 10.0, 3.0),
           (-60.5, 11.0, -6.5, 8.5, 2.5)]
    s.loft("BowBlock", bow)
    stern = [(64.6, 15.0, -7.0, 12.0, 3.0), (75.0, 15.0, -7.0, 12.0, 3.0), (78.0, 11.0, -5.5, 10.0, 2.5)]
    s.loft("EngineBlock", stern)
    if near:
        s.loft("BowBelt", [(-62.9, 14.14, -8.14, 10.14, 3.05), (-61.9, 14.14, -8.14, 10.14, 3.05)], "accent")
    # Spine: web between the two container rows with the beam on top.
    s.loft("Web", [(-61.0, 1.6, -6.0, 7.0, 0.3), (65.0, 1.6, -6.0, 7.0, 0.3)], "second")
    s.loft("Spine", [(-61.0, 3.5, 6.5, 8.0, 0.6), (65.0, 3.5, 6.5, 8.0, 0.6)])
    for z in RIB_Z:
        if not near:
            continue
        s.box("Yoke", (0.0, 7.1, z), (28.6, 1.2, 0.9), "second")
        s.box("KeelArm", (0.0, -5.7, z), (9.0, 1.0, 0.9), "dark")
        for side in (-1, 1):
            s.box("Claw", (side * 14.0, 4.8, z), (0.6, 3.6, 0.9), "dark")
            s.box("YokeTip", (side * 14.0, 7.1, z), (1.0, 1.4, 1.0), "accent")
    for side in (-1, 1):
        for z in BERTH_Z:
            if near:
                s.box("BerthBack", (side * 1.65, 0.0, z), (0.12, 10.6, 21.0), "dark")
                for y in (-3.6, 3.6):
                    s.box("BerthClamp", (side * 1.82, y, z), (0.45, 0.8, 16.0), "accent")

    # Stern castle with the bay; bulkheads before and behind it.
    common.deck_bay(s, 0.0, BAY_TOP, BAY_Z)
    s.loft("CastleFront", [(15.6, 15.0, 7.6, 17.0, 3.0), (19.0, 23.3, 7.5, 20.0, 1.6),
                           (22.6, 23.3, 7.5, 20.0, 1.6)])
    s.loft("CastleBack", [(61.4, 23.3, 7.5, 20.0, 1.6), (64.0, 23.3, 7.5, 20.0, 1.6),
                          (65.8, 18.0, 8.5, 18.0, 2.5)])
    for side in (-1, 1):
        if near:
            s.box("CastleStripe", (side * 23.34, 18.6, 42.0), (0.14, 0.9, 41.0), "accent")
        for y in (12.6, 16.6):
            for z0, z1 in ((24.5, 37.0), (47.0, 59.5)):
                s.window_row(side * 23.36, y, z0, z1, side, skip=4)
        # Struts carry the overhanging castle from the yokes.
        for z in (20.0, 63.0) if near else ():
            s.between("CastleStrut", (side * 19.0, 8.4, z), (side * 13.8, 6.8, z), 0.8, "second")

    # Small bridge on the front bulkhead, looking over the cargo.
    if near:
        s.loft("BridgeBase", [(16.2, 4.0, 16.4, 18.4, 0.4), (18.0, 6.0, 17.8, 20.8, 0.5),
                              (22.0, 6.0, 19.8, 20.8, 0.3)], "second")
    s.loft("BridgeGlass", [(16.8, 3.6, 18.3, 18.8, 0.1), (18.4, 4.8, 20.7, 22.6, 0.6),
                           (20.4, 4.8, 20.7, 22.6, 0.6)], "canopy")
    if near:
        s.loft("BridgeRoof", [(20.3, 5.0, 20.7, 22.9, 0.6), (22.4, 3.6, 19.9, 21.8, 0.5)])

    # Turret decks, capsules, engines.
    s.box("CapsuleBay", (0.0, 10.02, -67.0), (7.0, 0.14, 10.0), "dark")
    s.box("CapsuleBay", (0.0, 12.02, 70.5), (7.0, 0.14, 10.0), "dark")
    for side in (-1, 1):
        s.nacelle(side * 19.5, -0.5, 58.0, 81.0, 4.0)
        s.plate("Pylon", [(side * 13.0, 66.0), (side * 17.0, 68.0), (side * 17.0, 75.0), (side * 13.0, 76.0)],
                -0.5, 2.0, "second")
        for x in (3.6, 10.0):
            s.cyl("MainNozzle", (side * x, 0.5, 78.8), 2.8, 2.4, "dark", radius_top=2.2)
            s.cyl("MainGlow", (side * x, 0.5, 80.2), 1.8, 0.4, "engine")
    for y in (-4.0, -1.0, 5.0):
        s.windows_on_loft(stern, y, 66.0, 74.0, skip=4)
    for y in (-4.0, 2.8, 6.4):
        s.windows_on_loft(bow, y, -71.5, -63.5, skip=4)
    s.rcs((14.6, -3.5, -63.8), (15.6, -5.0, 66.5), 1.6)
    if detail:
        for side in (-1, 1):
            s.between("SpinePipe", (side * 2.5, 8.4, -60.6), (side * 2.5, 8.4, 15.6), 0.55)
            s.between("Mast", (side * 5.0, 21.0, 61.8), (side * 6.5, 28.0, 64.0), 0.25)
            s.box("BowStripe", (side * 14.06, -2.8, -67.0), (0.14, 1.0, 8.0), "accent")
            s.box("Radiator", (side * 4.5, 12.2, 66.0), (2.4, 0.5, 1.4), "dark")
        for z in (-54.0, -35.0, -16.0, 8.0):
            s.box("DeckHatch", (0.0, 8.08, z), (3.0, 0.18, 3.0), "dark")
        for x in (-12.0, -6.0, 6.0, 12.0):
            s.box("CastlePlate", (x, 20.08, 63.0), (3.0, 0.16, 1.6), "second")
    s.collision([((0, 1, -71), (27, 18, 21)), ((0, 1, 2), (7, 14, 126)), ((0, 2.5, 71.5), (30, 19, 14)),
                 ((0, 1, 69.5), (47, 8, 22)), ((0, 8.7, 42), (36, 2.6, 38)), ((-19.9, 15, 42), (6.8, 10, 38)),
                 ((19.9, 15, 42), (6.8, 10, 38)), ((0, 14, 19.3), (46, 12, 6.6)), ((0, 14, 63.5), (46, 12, 4))])
