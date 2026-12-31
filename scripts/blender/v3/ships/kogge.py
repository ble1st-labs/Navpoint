"""Kogge (97 u, class M): bluff bow block with the bridge far forward, raised
stern castle and a deep hold that takes four large containers in wells open to
the flanks."""

ASSET_ID = "ship.concept.08.kontor"
NAME = "Kogge"
GROUP = "fleet_v3"
ACCENT = "#B4492F"
CLASS = "M"

LARGE_BOX = (11.6, 12.3, 24.0)
FACE, BERTH_X, BERTH_Z = 13.6, 7.8, (-13.0, 13.0)
RIB_Z = (-26.3, 0.0, 26.3)

LAYOUT = {
    "utility": [
        {"at": (0.0, 9.2, 3.5), "size": 2.2},
        {"at": (0.0, 9.2, 9.5), "size": 2.2},
    ],
    "decoys": [
        {"at": (12.0, -0.75, 30.0), "out": (1, 0, 0), "size": 1.2},
        {"at": (-12.0, -0.75, 30.0), "out": (-1, 0, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (12.0, 3.5, 35.5), "out": (1, 0, 0), "size": 3.6},
        {"at": (-12.0, 3.5, 35.5), "out": (-1, 0, 0), "size": 3.6},
    ],
    "turrets": [(0.0, 9.5, -30.5), (0.0, 12.0, 39.0)],
    "projectors": [
        {"at": (0.0, 9.2, -13.0), "facing": (0, 1, 0), "radius": 1.0},
        {"at": (0.0, -8.0, -36.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (0.0, -8.0, 36.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (-12.5, 5.0, -30.0), "facing": (-1, 0, 0), "radius": 0.9},
        {"at": (12.5, 5.0, -30.0), "facing": (1, 0, 0), "radius": 0.9},
        {"at": (-12.0, 1.5, 31.0), "facing": (-1, 0, 0), "radius": 0.9},
        {"at": (12.0, 1.5, 31.0), "facing": (1, 0, 0), "radius": 0.9},
        {"at": (0.0, 0.0, -48.5), "facing": (0, 0, -1), "radius": 0.9},
        {"at": (0.0, 6.4, 45.0), "facing": (0, 0, 1), "radius": 0.8},
    ],
    "drones": [
        {"kind": "grab", "at": (-12.5, 0.5, -34.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (12.5, 0.5, -34.0), "out": (1, 0, 0)},
    ],
    "containers": [{"centre": (side * BERTH_X, 0.0, z), "size": LARGE_BOX, "out": (side, 0, 0),
                    "face": side * FACE} for side in (-1, 1) for z in BERTH_Z],
    "capsules": [{"size": "medium", "centre": (side * 3.6, 10.8, 32.0), "out": (0, 1, 0), "face": 12.0}
                 for side in (-1, 1)],
}


def build(s):
    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    bow = [(-48.5, 5.0, -5.0, 5.0, 1.5), (-42.5, 12.5, -8.0, 9.5, 2.5), (-28.0, 12.5, -8.0, 9.5, 2.5),
           (-26.5, 11.0, -7.0, 8.5, 2.0)]
    s.loft("BowBlock", bow)
    stern = [(26.5, 11.0, -7.0, 9.5, 2.0), (29.0, 12.0, -8.0, 12.0, 2.5), (42.0, 12.0, -8.0, 12.0, 2.5),
             (45.0, 9.5, -6.5, 10.0, 2.0)]
    s.loft("SternCastle", stern)
    s.loft("Hold", [(-27.0, FACE, -8.0, 9.2, 1.0), (27.0, FACE, -8.0, 9.2, 1.0)], "second")
    if near:
        # Red belt standing clear of every face of the bow block.
        s.loft("BowBelt", [(z, 12.62, -8.12, 9.62, 2.55) for z in (-41.6, -39.5)], "accent")
    for z in RIB_Z if near else ():
        s.loft("Yoke", [(z + d, FACE + 0.14, -8.14, 9.34, 1.05) for d in (-0.45, 0.45)], "accent")
    for side in (-1, 1):
        # Castle details: rudder plates, engines, twin stern fins (the Kogge's
        # mark against the other traders).
        if near:
            s.plate("Rudder", [(side * 11.8, 33.0), (side * 16.4, 41.0), (side * 16.4, 45.0), (side * 9.6, 43.0)],
                    -2.0, 0.7, "accent")
        s.cyl("MainNozzle", (side * 5.4, 0.0, 46.6), 3.5, 3.2, "dark", radius_top=2.7)
        s.cyl("MainGlow", (side * 5.4, 0.0, 48.3), 2.2, 0.3, "engine")
        x = side * 9.0
        s.loft("SternFin", [(34.5, 0.3, 11.8, 12.6, 0.08, x), (41.5, 0.35, 11.8, 19.0, 0.1, x),
                            (45.0, 0.25, 15.0, 18.4, 0.07, x)], "accent")
    # Bridge on the bow block.
    if near:
        s.loft("BridgeBase", [(-44.6, 3.4, 7.4, 10.5, 0.3), (-42.2, 4.6, 9.0, 11.2, 0.4),
                              (-35.6, 4.2, 9.0, 11.2, 0.4)], "second")
    s.loft("BridgeGlass", [(-43.8, 2.8, 11.1, 11.6, 0.1), (-42.0, 3.8, 11.1, 13.6, 0.7),
                           (-39.8, 3.8, 11.1, 13.6, 0.7)], "canopy")
    if near:
        s.loft("BridgeRoof", [(-39.9, 4.0, 11.1, 13.9, 0.7), (-36.4, 3.0, 10.8, 12.8, 0.5)])
    for y in (-3.6, 4.6):
        s.windows_on_loft(bow, y, -38.0, -29.0, skip=4)
        s.windows_on_loft(stern, y, 30.5, 41.0, skip=4)
    s.windows_on_loft(stern, 7.6, 30.5, 41.0, skip=5)
    if near:
        s.rcs((12.9, -3.0, -37.0), (12.4, -2.2, 40.0), 1.0)
    if detail:
        for side in (-1, 1):
            s.between("SpinePipe", (side * 6.0, 9.5, -26.6), (side * 6.0, 9.5, 26.6), 0.45)
            s.box("BowStripe", (side * 12.56, -5.0, -34.0), (0.14, 0.7, 9.0), "accent")
        for z in (-20.0, -6.5, 6.5, 19.0):
            s.box("DeckHatch", (0.0, 9.28, z), (3.0, 0.18, 3.0), "dark")
        for x in (-3.2, 0.0, 3.2):
            s.box("Radiator", (x, 9.35, 23.5), (2.6, 0.5, 0.8), "dark")
    s.collision([((0, 0.75, -37.5), (25, 17.5, 22)), ((0, 2.0, 36), (24, 20, 19)),
                 ((0, 0.6, 0), (27.2, 17.2, 54))])
