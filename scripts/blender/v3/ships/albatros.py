"""Albatros (190 u): liner with long swept wings, two deck bays and engines carried far outboard."""
from __future__ import annotations

ASSET_ID = "ship.concept.34.liner"
NAME = "Albatros"
GROUP = "fleet_v3"
ACCENT = "#D4A93A"
CLASS = "L"

DECK_TOP = 11.0
CONTAINER = (11.6, 12.3, 24.0)

LAYOUT = {
    "turrets": [(side * 14.0, DECK_TOP, z) for z in (-55.0, 55.0) for side in (-1.0, 1.0)],
    "projectors": [
        {"at": (0.0, -8.0, -60.0), "facing": (0, -1, 0), "radius": 2.0},
        {"at": (-23.3, -3.7, -10.0), "facing": (-1, 0, 0), "radius": 1.0},
        {"at": (23.3, -3.7, -10.0), "facing": (1, 0, 0), "radius": 1.0},
        {"at": (-23.3, -3.7, 26.0), "facing": (-1, 0, 0), "radius": 1.0},
        {"at": (23.3, -3.7, 26.0), "facing": (1, 0, 0), "radius": 1.0},
        {"at": (0.0, DECK_TOP, -56.0), "facing": (0, 1, 0), "radius": 1.2},
        {"at": (0.0, -2.0, 88.0), "facing": (0, 0, 1), "radius": 1.3},
    ],
    "drones": [{"kind": kind, "at": (side * 23.3, 5.5, z), "out": (int(side), 0, 0)}
               for kind, z in (("guard", -30.0), ("mend", 30.0)) for side in (-1.0, 1.0)],
    "bays": [{"type": "deck", "centre": (0.0, DECK_TOP, z)} for z in (-20.0, 20.0)],
    "containers": [{"centre": (side * 7.0, -3.85, 54.0), "size": CONTAINER} for side in (-1.0, 1.0)],
}


def build(s):
    from ships import common

    detail = s.lod == "LOD0"
    fore = [(-95.0, 1.5, -1.0, 3.0, 0.5), (-84.0, 8.0, -5.0, 7.0, 2.0), (-68.0, 17.0, -8.0, 11.0, 3.0),
            (-52.0, 21.0, -8.0, 11.0, 3.0), (-39.0, 23.3, -8.0, 11.0, 3.0)]
    aft = [(39.0, 23.3, -8.0, 11.0, 3.0), (41.6, 22.0, -10.0, 11.0, 3.0), (66.5, 18.0, -10.0, 11.0, 3.0),
           (72.0, 17.0, -9.0, 11.0, 3.0), (80.0, 12.0, -6.0, 9.0, 2.5), (88.0, 9.0, -4.0, 7.0, 2.0)]
    s.loft("Bow", fore)
    stern = s.loft("Stern", aft)
    for spec in LAYOUT["containers"]:
        s.niche([stern], spec["centre"], spec["size"], -10.0)

    # Flight deck amidships: two bays, a bulkhead between them, the keel below.
    for bay in LAYOUT["bays"]:
        x, top, z = bay["centre"]
        common.deck_bay(s, x, top, z)
    s.box("MidBulkhead", (0.0, 5.9, 0.0), (37.0, 10.0, 1.7), "second")
    s.loft("Keel", [(-39.0, 23.3, -8.0, 0.6, 3.0), (39.0, 23.3, -8.0, 0.6, 3.0)])

    # Small bridge behind the beak.
    s.loft("BridgeBase", [(-77.0, 3.0, 8.0, 10.4, 0.5), (-73.5, 4.4, 8.6, 12.0, 0.8),
                          (-66.0, 4.4, 10.0, 12.0, 0.8)], "second")
    s.loft("BridgeGlass", [(-75.0, 2.4, 11.0, 11.9, 0.2), (-72.6, 3.5, 11.9, 13.7, 0.5),
                           (-69.5, 3.5, 11.9, 13.7, 0.5)], "canopy")
    if s.lod != "LOD2":
        s.loft("BridgeHood", [(-69.55, 3.7, 11.9, 13.9, 0.5), (-67.0, 2.8, 11.6, 13.0, 0.4)])
    s.loft("Beak", [(-95.0, 1.6, 0.2, 1.8, 0.2), (-88.0, 5.6, 0.2, 1.8, 0.2)], "accent")

    # Golden sheer line around bow and stern, rising from the beak.
    if s.lod != "LOD2":
        s.loft("SheerLine", [(-84.0, 8.12, 3.6, 4.6, 0.0)] + [(z, half + 0.12, 6.6, 7.6, 0.0)
                                                              for z, half, *_ in fore[2:]], "accent")
        s.loft("SheerLine", [(z, half + 0.12, 6.6, 7.6, 0.0) for z, half, *_ in aft[:5]], "accent")

    for side in (-1, 1):
        # Long narrow wings; engines ride outboard with an open slot to the stern.
        s.plate("Wing", [(side * 15.0, 45.0), (side * 33.0, 60.0), (side * 49.0, 84.0), (side * 49.0, 90.0),
                         (side * 33.0, 75.0), (side * 15.0, 66.0)], 1.0, 1.4, "hull")
        s.plate("WingTip", [(side * 42.0, 73.5), (side * 49.0, 84.0), (side * 49.0, 90.0),
                            (side * 42.0, 83.4)], 1.76, 0.14, "accent")
        if s.lod != "LOD2":
            s.plate("WingEdge", [(side * 20.0, 49.2), (side * 33.0, 60.0), (side * 42.0, 73.5), (side * 42.0, 75.5),
                                 (side * 33.0, 62.8), (side * 20.0, 52.2)], 1.74, 0.1, "accent")
        x = side * 31.0
        if s.lod == "LOD2":
            s.cyl("Engine", (x, 1.0, 78.5), 4.6, 33.0, "hull")
            s.cyl("EngineGlow", (x, 1.0, 95.0), 2.8, 0.4, "engine")
        else:
            s.nacelle(x, 1.0, 62.0, 95.0, 4.6)
        s.plate("TailPylon", [(side * 8.0, 82.0), (side * 27.5, 83.0), (side * 27.5, 89.0), (side * 8.0, 87.0)],
                1.0, 1.4, "second")
        s.cyl("MainNozzle", (side * 4.6, 2.0, 89.4), 3.0, 3.6, "dark", radius_top=2.3)
        s.cyl("MainGlow", (side * 4.6, 2.0, 91.3), 1.9, 0.3, "engine")

        # The sheer line continues along the flight deck.
        s.box("DeckLine", (side * 23.36, 8.8, 0.0), (0.16, 0.9, 77.6), "accent")
        s.box("KeelLine", (side * 23.2, 0.9, 0.0), (0.3, 0.5, 77.6), "accent")

        if s.lod != "LOD2":
            for z in (-45.0, -58.0):
                s.box("CapsuleBay", (side * 5.8, DECK_TOP + 0.02, z), (6.6, 0.14, 10.0), "dark")
            for z in (45.0, 56.0, 67.0):
                s.box("CapsuleBay", (side * 5.8, DECK_TOP + 0.02, z), (6.6, 0.14, 9.6), "dark")

        # The keel's row skips the two flank projectors.
        for z0, z1 in ((-37.0, -13.0), (-6.0, 23.0), (30.0, 38.0)):
            s.window_row(side * 23.36, -3.4, z0, z1, side, skip=6)
        # Flight deck windows leave the drone hatches at z = +-30 free.
        for y in (3.6, 6.4):
            for z0, z1 in ((-37.6, -34.0), (-26.0, 26.0), (34.0, 38.0)):
                s.window_row(side * 23.36, y, z0, z1, side, skip=6)
    s.windows_on_loft(fore, -3.4, -76.0, -41.0, skip=6)
    s.windows_on_loft(fore, -0.4, -80.0, -41.0, skip=6)
    s.windows_on_loft(fore, 2.6, -80.0, -41.0, skip=6)
    s.windows_on_loft(aft, -3.4, 42.0, 74.0, skip=6)
    s.windows_on_loft(aft, -0.4, 42.0, 46.0, skip=6)
    s.windows_on_loft(aft, 4.4, 42.0, 78.0, skip=6)

    # Stern lounge and the tall tail fin.
    s.loft("Lounge", [(73.5, 6.0, 9.0, 13.0, 1.0), (77.0, 7.0, 8.5, 13.6, 1.2), (83.0, 5.0, 7.5, 12.4, 1.0)],
           "second")
    s.loft("Fin", [(71.0, 0.7, 11.0, 13.0, 0.15), (86.0, 0.9, 9.0, 23.0, 0.25), (93.0, 0.5, 15.0, 23.5, 0.15)],
           "accent")
    if s.lod != "LOD2":
        s.rcs((19.0, 0.8, -60.0), (15.6, -2.5, 74.0), 2.0)
        for side in (-1, 1):
            s.window_row(side * 7.06, 11.6, 75.0, 79.0, side, skip=9)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 3.0, 13.0, -67.5), (side * 3.0, 19.0, -64.0), 0.25)
            for z in (-64.0, -49.0, 50.0, 61.0):
                s.box("Hatch", (side * 11.0, DECK_TOP + 0.08, z), (2.4, 0.18, 2.4), "dark")
            for z in (-8.0, 0.0, 8.0):
                s.box("DeckPlate", (side * 20.9, DECK_TOP + 0.06, z), (2.6, 0.14, 5.0), "dark")
    s.collision([((0.0, 1.5, -64.0), (36.0, 19.0, 50.0)), ((0.0, 0.5, 63.0), (34.0, 21.0, 48.0)),
                 ((0.0, -3.8, 0.0), (46.6, 8.4, 78.0)), ((-20.9, 5.7, 0.0), (4.8, 10.6, 78.0)),
                 ((20.9, 5.7, 0.0), (4.8, 10.6, 78.0)), ((-31.0, 1.0, 78.5), (9.2, 9.2, 33.0)),
                 ((31.0, 1.0, 78.5), (9.2, 9.2, 33.0))])
