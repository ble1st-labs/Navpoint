"""Horizont (165 u, class L): long-range frigate.  Pointed bow, gun shoulder, a
waist whose container frames leave open slots, two deck bays in a broad
midship and two outboard nacelles."""
from __future__ import annotations

ASSET_ID = "ship.concept.15.dauerwache"
NAME = "Horizont"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "L"

LARGE_BOX = (11.6, 12.3, 24.0)
BERTHS = ((-12.0, -1.0, -33.0), (12.0, -1.0, -33.0))
BAY_TOP = 5.0
BAY_Z = (0.0, 42.0)

LAYOUT = {
    # The aft pair sits on sponsons outboard of the sliding bay doors.
    "turrets": [(-14.0, 5.0, -50.0), (14.0, 5.0, -50.0), (0.0, 5.0, -68.0),
                (-25.5, 4.9, 40.0), (25.5, 4.9, 40.0)],
    "fixed": [(-13.0, -0.5, -58.6), (13.0, -0.5, -58.6)],
    "projectors": [
        {"at": (0.0, 5.0, -52.0), "facing": (0, 1, 0), "radius": 1.6},
        {"at": (0.0, -8.0, -50.0), "facing": (0, -1, 0), "radius": 1.8},
        {"at": (-18.0, 0.0, -48.0), "facing": (-1, 0, 0), "radius": 1.4},
        {"at": (18.0, 0.0, -48.0), "facing": (1, 0, 0), "radius": 1.4},
        {"at": (-23.3, 0.0, -10.0), "facing": (-1, 0, 0), "radius": 1.6},
        {"at": (23.3, 0.0, -10.0), "facing": (1, 0, 0), "radius": 1.6},
        {"at": (0.0, -9.5, 4.0), "facing": (0, -1, 0), "radius": 2.0},
        {"at": (0.0, -9.5, 44.0), "facing": (0, -1, 0), "radius": 2.0},
        {"at": (0.0, 4.0, 80.0), "facing": (0, 0, 1), "radius": 1.4},
    ],
    "drones": [
        {"kind": "guard", "at": (-23.3, 0.0, 8.0), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (23.3, 0.0, 8.0), "out": (1, 0, 0)},
        {"kind": "guard", "at": (-23.3, 0.0, 30.0), "out": (-1, 0, 0)},
        {"kind": "guard", "at": (23.3, 0.0, 30.0), "out": (1, 0, 0)},
    ],
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, z)} for z in BAY_Z],
    "containers": [{"centre": centre, "size": LARGE_BOX} for centre in BERTHS],
}


def build(s):
    from ships import common

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    bow = [(-82.5, 0.5, -1.2, 0.6, 0.2), (-72.0, 6.0, -5.0, 5.0, 1.6), (-60.0, 11.0, -7.0, 4.9, 2.5),
           (-45.0, 11.0, -8.0, 4.85, 2.5)]
    s.loft("Bow", bow)
    s.loft("GunShoulder", [(-60.0, 10.0, -4.0, 4.8, 1.0), (-54.0, 18.0, -6.0, 5.0, 1.5),
                           (-45.0, 18.0, -6.0, 5.0, 1.5)])
    s.loft("Waist", [(-46.0, 5.6, -7.0, 4.6, 1.4), (-20.0, 5.6, -7.0, 4.6, 1.4)], "second")
    # Bulkheads before, between and behind the two bays.
    for z0, z1 in ((-21.0, -19.0), (19.0, 23.0), (61.0, 62.5)):
        s.loft("Bulkhead", [(z0, 23.3, -7.5, BAY_TOP, 1.6), (z1, 23.3, -7.5, BAY_TOP, 1.6)])
    for z in BAY_Z:
        common.deck_bay(s, 0.0, BAY_TOP, z)
    s.loft("Keel", [(-22.0, 6.0, -8.6, -7.0, 0.6), (-16.0, 12.0, -9.5, -7.4, 0.8), (58.0, 12.0, -9.5, -7.4, 0.8),
                    (66.0, 8.0, -8.4, -7.0, 0.6)], "second")
    stern = [(62.5, 23.3, -7.5, 5.0, 2.0), (67.0, 19.0, -8.0, 8.0, 3.0), (76.0, 15.0, -6.5, 8.0, 3.0),
             (80.0, 10.0, -4.0, 6.0, 2.0)]
    s.loft("Stern", stern)
    for side in (-1, 1):
        # Container frame: the slot between waist and rail stays open.
        for y in (4.2, -6.4):
            s.box("Rail", (side * 18.6, y, -32.5), (1.2, 1.4, 25.6), "second")
        if not far:
            for z in (-41.0, -25.0):
                s.box("ClampArm", (side * 5.8, 5.6, z), (1.0, 0.8, 2.0), "dark")
                s.box("RailStay", (side * 18.6, -1.1, z), (0.9, 10.4, 1.0), "dark")
                s.box("ClampArm", (side * 12.0, 5.7, z), (13.4, 0.7, 1.2), "dark")
        sponson = [(34.0, 1.4, 1.0, 4.5, 0.6, side * 23.9), (37.5, 2.9, 0.0, 4.9, 1.0, side * 25.3),
                   (45.0, 2.9, 0.0, 4.9, 1.0, side * 25.3), (50.0, 1.4, 1.0, 4.5, 0.6, side * 23.9)]
        s.loft("Sponson", sponson[1:3] if far else sponson, "second")
        if not far:
            s.box("GunPort", (side * 13.0, -0.5, -57.4), (1.1, 0.9, 2.4), "dark")
        s.plate("NacellePylon", [(side * 14.0, 63.0), (side * 25.0, 68.0), (side * 25.0, 75.0), (side * 13.0, 74.0)],
                0.0, 1.8, "second")
        if far:
            s.cyl("Pod", (side * 27.2, 0.0, 69.0), 3.8, 25.0, "hull")
            s.cyl("PodGlow", (side * 27.2, 0.0, 82.2), 2.3, 0.5, "engine")
        else:
            s.nacelle(side * 27.2, 0.0, 55.0, 82.5, 3.8)
        if not far:
            s.cyl("MainNozzle", (side * 4.5, 0.0, 80.8), 3.0, 1.8, "dark", radius_top=2.3)
            s.cyl("MainGlow", (side * 4.5, 0.0, 81.8), 1.9, 0.3, "engine")
            s.box("CapsuleBay", (side * 7.6, 8.02, 71.5), (6.4, 0.14, 8.6), "dark")
            s.box("ShoulderStripe", (side * 18.02, 2.4, -49.0), (0.2, 1.2, 8.0), "accent")
        s.plate("BowStripe", [(side * 2.6, -74.0), (side * 3.8, -74.0), (side * 9.6, -61.0), (side * 8.2, -61.0)],
                4.9 if far else 4.95, 0.4, "accent")
        s.plate("Fin", [(side * 22.0, -19.0), (side * 30.0, -6.0), (side * 30.0, -2.0), (side * 22.0, -4.0)],
                -4.0, 0.7, "accent")
        # Deck rows along the broad midship; gaps keep the drone hatches clear.
        for y in (-2.9, 2.3):
            for z0, z1 in ((-17.0, -13.0), (-6.0, 17.0), (21.0, 25.0), (34.0, 49.0)):
                s.window_row(side * 23.36, y, z0, z1, side, skip=4)
        for y in (-2.9, 0.3):
            s.window_row(side * 18.06, y, -53.0, -51.0, side, skip=4)
            s.window_row(side * 5.66, y, -42.0, -23.0, side, skip=5)
    s.windows_on_loft(bow, 0.4, -70.0, -61.0, skip=4)
    s.windows_on_loft(stern, -0.2, 64.0, 77.0, skip=4)
    s.windows_on_loft(stern, 2.8, 64.0, 77.0, skip=4)
    # Small bridge on the stern, behind both bays.
    s.loft("BridgeGlass", [(65.8, 1.6, 7.2, 8.4, 0.2), (68.0, 2.8, 7.9, 10.4, 1.0), (70.4, 2.8, 7.9, 10.4, 1.0)],
           "canopy")
    s.loft("BridgeHood", [(70.4, 3.0, 7.9, 10.6, 1.0), (75.5, 1.6, 7.8, 8.8, 0.3)], "second")
    s.rcs((18.2, -2.0, -47.0), (23.6, -2.0, 52.0), 1.5)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 2.4, 9.6, 71.0), (side * 3.6, 15.0, 75.0), 0.24)
            s.between("Pipe", (side * 6.2, 1.8, -45.0), (side * 6.2, 1.8, -20.0), 0.5)
            s.box("DockPort", (side * 23.34, -0.4, 20.9), (0.16, 4.0, 3.6), "dark")
            for z in (-49.0, -46.0):
                s.box("Vent", (side * 7.0, 5.04, z), (3.4, 0.12, 1.4), "dark")
            for z in (-58.0, -55.0):
                s.box("DeckPlate", (side * 5.0, 5.04, z), (5.0, 0.12, 2.2), "second")
        s.box("BowSensor", (0.0, -0.3, -81.4), (0.5, 0.5, 2.0), "dark")
        for z in (-32.0, -26.0, -38.0):
            s.box("WaistPlate", (0.0, 4.72, z), (5.0, 0.3, 4.4), "hull")
    s.collision([((0, -1.5, -71), (14, 11, 20)), ((0, -0.5, -52.5), (36, 11, 15)), ((0, -1.2, -32.5), (11.2, 11.6, 27)),
                 ((0, -7.3, 21), (38, 4.4, 82)), ((-20.9, 0, 21), (4.8, 10, 82)), ((20.9, 0, 21), (4.8, 10, 82)),
                 ((0, -1.5, 21), (37, 13, 3.8)), ((0, 0, 71), (34, 16, 18)),
                 ((-27.2, 0, 69), (7.6, 7.6, 27)), ((27.2, 0, 69), (7.6, 7.6, 27))])
