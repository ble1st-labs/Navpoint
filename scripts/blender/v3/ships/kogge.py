"""Kogge (97 u, class M): bluff bow block, raised stern castle and between them
a narrow web with a spine beam; four large containers hang under its yokes."""

ASSET_ID = "ship.concept.08.kontor"
NAME = "Kogge"
GROUP = "fleet_v3"
ACCENT = "#B4492F"
CLASS = "M"

LARGE_BOX = (11.6, 12.3, 24.0)
BERTH_X, BERTH_Z = 7.6, (-12.6, 12.6)
RIB_Z = (-25.5, 0.0, 25.5)

LAYOUT = {
    "turrets": [(0.0, 8.0, -36.0), (0.0, 10.0, 36.0)],
    "projectors": [
        {"at": (0.0, 9.2, -12.6), "facing": (0, 1, 0), "radius": 1.0},
        {"at": (0.0, -7.0, -36.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (0.0, -7.0, 36.0), "facing": (0, -1, 0), "radius": 1.2},
        {"at": (-9.5, 0.5, -29.6), "facing": (-1, 0, 0), "radius": 0.9},
        {"at": (9.5, 0.5, -29.6), "facing": (1, 0, 0), "radius": 0.9},
        {"at": (-10.0, 1.5, 31.0), "facing": (-1, 0, 0), "radius": 0.9},
        {"at": (10.0, 1.5, 31.0), "facing": (1, 0, 0), "radius": 0.9},
        {"at": (0.0, 0.0, -48.5), "facing": (0, 0, -1), "radius": 0.9},
        {"at": (0.0, 6.4, 45.0), "facing": (0, 0, 1), "radius": 0.8},
    ],
    "drones": [
        {"kind": "grab", "at": (-9.5, 0.5, -37.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (9.5, 0.5, -37.0), "out": (1, 0, 0)},
    ],
    "containers": [{"centre": (side * BERTH_X, 0.0, z), "size": LARGE_BOX}
                   for side in (-1, 1) for z in BERTH_Z],
}


def build(s):
    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    bow = [(-48.5, 4.0, -4.0, 4.0, 1.5), (-43.0, 9.5, -7.0, 8.0, 2.5), (-28.0, 9.5, -7.0, 8.0, 2.5),
           (-26.5, 8.0, -6.0, 7.0, 2.0)]
    s.loft("BowBlock", bow)
    stern = [(26.5, 8.0, -6.0, 8.0, 2.0), (29.0, 10.0, -7.0, 10.0, 2.5), (42.0, 10.0, -7.0, 10.0, 2.5),
             (45.0, 8.0, -5.5, 8.5, 2.0)]
    s.loft("SternCastle", stern)
    if near:
        s.loft("BowBelt", [(-43.6, 8.9, -6.6, 7.6, 2.3), (-42.2, 9.66, -7.0, 8.16, 2.55),
                           (-40.8, 9.66, -7.0, 8.16, 2.55)], "accent")
    # Spine: web between the berths and the load bearing beam above them.
    s.loft("Web", [(-27.0, 1.4, -5.5, 7.0, 0.3), (27.0, 1.4, -5.5, 7.0, 0.3)], "second")
    s.loft("Spine", [(-27.0, 3.4, 6.6, 9.2, 0.8), (27.0, 3.4, 6.6, 9.2, 0.8)])
    for z in RIB_Z:
        width = 1.0 if z == 0.0 else 1.4
        s.box("Yoke", (0.0, 7.0, z), (28.4, 1.2, width), "second")
        if not near:
            continue
        s.box("KeelArm", (0.0, -5.6, z), (8.0, 1.0, width), "dark")
        for side in (-1, 1):
            s.box("Claw", (side * 13.9, 4.8, z), (0.6, 3.4, width), "dark")
            s.box("YokeTip", (side * 13.9, 7.0, z), (0.9, 1.4, width + 0.1), "accent")
    for side in (-1, 1):
        for z in BERTH_Z:
            s.box("BerthBack", (side * 1.45, 0.0, z), (0.12, 10.6, 21.0), "dark")
            if s.lod != "LOD2":
                for y in (-3.6, 3.6):
                    s.box("BerthClamp", (side * 1.62, y, z), (0.45, 0.8, 16.0), "accent")
    # Castle details: rudder plates, bridge, capsules.
    for side in (-1, 1):
        s.plate("Rudder", [(side * 9.6, 33.0), (side * 14.4, 41.0), (side * 14.4, 45.0), (side * 9.6, 42.0)],
                -2.0, 0.7, "accent")
        s.box("CapsuleBay", (side * 3.2, 8.02, -30.8), (4.8, 0.14, 6.4), "dark")
        s.cyl("MainNozzle", (side * 4.4, 0.0, 46.6), 3.0, 3.2, "dark", radius_top=2.3)
        s.cyl("MainGlow", (side * 4.4, 0.0, 48.3), 1.9, 0.3, "engine")
        # Twin stern fins, the Kogge's mark against the other traders.
        x = side * 8.2
        s.loft("SternFin", [(34.5, 0.3, 9.8, 10.6, 0.08, x), (41.5, 0.35, 9.8, 18.0, 0.1, x),
                            (45.0, 0.25, 13.5, 17.4, 0.07, x)], "accent")
    if near:
        s.loft("BridgeBase", [(39.2, 3.2, 9.9, 10.7, 0.2), (40.0, 4.2, 9.9, 11.0, 0.3),
                              (44.0, 3.6, 8.9, 11.0, 0.3)], "second")
    s.loft("BridgeGlass", [(39.6, 2.4, 10.9, 11.3, 0.1), (41.0, 3.4, 10.9, 12.9, 0.7),
                           (42.8, 3.4, 10.9, 12.9, 0.7)], "canopy")
    if near:
        s.loft("BridgeRoof", [(42.7, 3.6, 10.9, 13.2, 0.7), (44.4, 2.6, 10.6, 12.4, 0.5)])
    for y in (-3.6, 4.6):
        s.windows_on_loft(bow, y, -41.0, -30.0, skip=4)
        s.windows_on_loft(stern, y, 30.5, 41.0, skip=4)
    s.windows_on_loft(bow, 2.6, -41.5, -40.0)
    s.windows_on_loft(stern, 7.0, 30.5, 41.0, skip=5)
    s.rcs((10.0, -2.2, -40.0), (10.4, -2.2, 40.0), 1.0)
    if detail:
        for side in (-1, 1):
            s.between("SpinePipe", (side * 2.4, 9.5, -26.6), (side * 2.4, 9.5, 26.6), 0.45)
            s.box("BowStripe", (side * 9.56, -1.8, -36.0), (0.14, 0.7, 11.0), "accent")
        for z in (-19.0, -6.5, 6.5, 19.0):
            s.box("DeckHatch", (0.0, 9.28, z), (3.0, 0.18, 3.0), "dark")
        for x in (-5.0, 0.0, 5.0):
            s.box("Radiator", (x, 10.1, 28.9), (2.6, 0.5, 0.8), "dark")
    s.collision([((0, 0.5, -37.5), (19, 15, 22)), ((0, 1.5, 36), (20, 17, 19)), ((0, 1.7, 0), (6.8, 15, 53))])
