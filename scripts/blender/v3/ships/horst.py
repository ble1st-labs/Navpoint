"""Horst (385 u): carrier.  A long, flat hull with a forked bow around the sunken
launch slot, four flank bays in one row per side, twelve drone lifts, a flight
deck with overhanging edges and a slim starboard island wearing the crown of
masts.  Stern and bow taper to a point."""
from __future__ import annotations

ASSET_ID = "ship.concept.25.kronentraeger"
NAME = "Horst"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "XXL"

# The flanks stay flat from LOW to TOP: the door halves of the bays need it.
HALF, LOW, TOP, CHAMFER = 39.0, -16.0, 16.0, 1.0
FLOOR = -8.0
BAY_Z = (-108.0, -36.0, 36.0, 108.0)
MID = 144.0  # half length of the bay midship
LIFT_X = 17.0
TURRET_X = 32.0
CAPSULE_Y = LOW + 1.15
BOW_TIP, STERN_END = -196.0, 182.0
CONTAINER_Z = 158.0

LAYOUT = {
    "utility": [
        {"at": (3.2, 16.0, 149.0), "size": 4.8},
        {"at": (-3.2, 16.0, 149.0), "size": 4.8},
        {"at": (3.2, 16.0, 155.0), "size": 4.8},
        {"at": (-3.2, 16.0, 155.0), "size": 4.8},
        {"at": (9.6, 16.0, 149.0), "size": 4.8},
        {"at": (-9.6, 16.0, 149.0), "size": 4.8},
        {"at": (3.2, 16.0, 161.0), "size": 4.8},
        {"at": (-3.2, 16.0, 161.0), "size": 4.8},
    ],
    "decoys": [
        {"at": (39.0, -3.75, 147.5), "out": (1, 0, 0), "size": 2.6},
        {"at": (-39.0, -3.75, 147.5), "out": (-1, 0, 0), "size": 2.6},
        {"at": (39.0, -3.75, -147.5), "out": (1, 0, 0), "size": 2.6},
        {"at": (-39.0, -3.75, -147.5), "out": (-1, 0, 0), "size": 2.6},
    ],
    "airlocks": [
        {"at": (39.0, -12.5, -72.0), "out": (1, 0, 0)},
        {"at": (-39.0, -12.5, -72.0), "out": (-1, 0, 0)},
        {"at": (39.0, -12.5, 0.0), "out": (1, 0, 0)},
        {"at": (-39.0, -12.5, 0.0), "out": (-1, 0, 0)},
        {"at": (39.0, -12.5, 72.0), "out": (1, 0, 0)},
        {"at": (-39.0, -12.5, 72.0), "out": (-1, 0, 0)},
    ],
    "turrets": [(x, TOP, z) for z in BAY_Z for x in (-TURRET_X, TURRET_X)],
    "projectors": (
        [{"at": (x, LOW, z), "facing": (0, -1, 0), "radius": 2.0} for z in (-72.0, 72.0) for x in (-17.0, 17.0)]
        + [{"at": (x, TOP, z), "facing": (0, 1, 0), "radius": 1.6} for z in (-134.0, 134.0) for x in (-25.0, 25.0)]
        # Just beyond the bay doors, on the flat ends of the flanks.
        + [{"at": (side * HALF, 0.0, z), "facing": (side, 0, 0), "radius": 1.5}
           for z in (-149.0, 149.0) for side in (-1, 1)]
        + [{"at": (x, 8.5, BOW_TIP), "facing": (0, 0, -1), "radius": 1.4} for x in (-8.0, 8.0)]
        + [{"at": (x, 9.0, STERN_END), "facing": (0, 0, 1), "radius": 1.2} for x in (-12.5, 12.5)]
    ),
    "drones": (
        [{"kind": "guard", "at": (x, TOP, z), "out": (0, 1, 0)}
         for z in (-96.0, -72.0, -48.0, -24.0) for x in (-LIFT_X, LIFT_X)]
        + [{"kind": "mend", "at": (x, TOP, z), "out": (0, 1, 0)}
           for z in (2.0, 26.0) for x in (-LIFT_X, LIFT_X)]
    ),
    "bays": [{"type": "flank", "side": side, "centre": (side * HALF, FLOOR, z)}
             for z in BAY_Z for side in (-1, 1)],
    "containers": [{"centre": (x, LOW + 6.15, CONTAINER_Z), "size": (11.6, 12.3, 24.0), "out": (0, -1, 0),
                    "face": LOW} for x in (-22.5, -7.5, 7.5, 22.5)],
    "capsules": [{"size": "large", "centre": (x, CAPSULE_Y, z), "out": (0, -1, 0), "face": LOW}
                 for x in (-29.0, 29.0) for z in BAY_Z],
}


def build(s):
    from ships.seeadler import coarsen, flank_hull

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s, lod1=("BayLamp", "ShaftLamp", "ShaftRail"))
    bays = [(side, FLOOR, z) for z in BAY_Z for side in (-1, 1)]
    flank_hull(s, bays, -MID, MID, HALF, LOW, TOP, CHAMFER)

    # Long forked bow around the sunken launch slot: (z, hw, low, high, chamfer, cx).
    for side in (-1, 1):
        prong = [(BOW_TIP, 2.5, 6.0, 11.0, 1.0, side * 8.0), (-180.0, 7.0, -3.0, TOP, 2.0, side * 13.0),
                 (-153.0, 16.0, LOW, TOP, CHAMFER, side * 23.0), (-MID, 16.0, LOW, TOP, CHAMFER, side * 23.0)]
        s.loft("Prong", prong)
        if not far:
            s.loft("ProngCap", [(-193.0, 3.7, 5.0, 12.2, 1.2, side * 9.0),
                                (-188.0, 5.3, 2.0, 14.4, 1.8, side * 10.5)], "accent")
    s.loft("LaunchFloor", [(-182.0, 6.6, -1.0, 2.0, 0.8), (-166.0, 8.2, -9.0, 2.0, 1.0),
                           (-MID, 7.2, LOW + 0.3, 2.0, 1.0)], "second")
    s.box("LaunchMouth", (0.0, 7.5, -MID - 0.08), (10.0, 9.0, 0.16), "dark")

    # Stern: the four containers in the belly, then the main drive.
    stern = [(MID, HALF, LOW, TOP, CHAMFER), (153.0, HALF, LOW, TOP, CHAMFER), (171.0, 31.0, LOW, TOP, 1.5),
             (STERN_END, 24.0, -11.0, 12.5, 2.0)]
    s.loft("Stern", stern)
    for x in (-18.0, -6.2, 6.2, 18.0):
        if far:
            s.box("MainNozzle", (x, -1.0, 185.0), (9.0, 9.0, 6.0), "dark")
            s.box("MainGlow", (x, -1.0, 188.1), (6.0, 6.0, 0.4), "engine")
        else:
            s.cyl("MainNozzle", (x, -1.0, 184.6), 5.4, 5.6, "dark", radius_top=4.2)
            s.cyl("MainGlow", (x, -1.0, 187.8), 3.6, 0.8, "engine")

    # Flight deck: runway between the drone lifts, edges overhanging the flanks.
    s.box("Runway", (0.0, TOP + 0.04, -4.0), (22.0, 0.1, 276.0), "second")
    for side in (-1, 1):
        s.box("DeckLip", (side * 39.4, TOP + 0.45, 0.0), (4.2, 0.85, MID * 2), "second")
        if not far:
            s.box("DeckEdge", (side * 41.0, TOP + 0.92, 0.0), (0.6, 0.12, MID * 2 - 4.0), "accent")
            s.box("RunwayEdge", (side * 11.0, TOP + 0.1, -4.0), (0.6, 0.1, 276.0), "accent")
    if detail:
        z = -132.0
        while z <= 124.0:
            s.box("Centreline", (0.0, TOP + 0.12, z), (0.9, 0.06, 7.0), "hull")
            z += 14.0

    # Starboard island: slim blade, one short glazed bridge, crown of masts.
    x = 27.0
    s.loft("Island", [(48.0, 1.6, TOP, TOP + 2.5, 0.4, x), (56.0, 3.0, TOP, TOP + 13.0, 1.0, x),
                      (76.0, 3.0, TOP, TOP + 13.0, 1.0, x), (92.0, 1.6, TOP, TOP + 3.0, 0.5, x)])
    s.loft("BridgeGlass", [(57.0, 2.0, TOP + 12.9, TOP + 13.6, 0.2, x), (60.0, 3.6, TOP + 12.9, TOP + 15.8, 0.8, x),
                           (64.0, 3.6, TOP + 12.9, TOP + 15.8, 0.8, x)], "canopy")
    s.loft("BridgeAft", [(64.0, 3.6, TOP + 12.9, TOP + 16.0, 0.9, x), (68.0, 2.2, TOP + 12.9, TOP + 14.4, 0.5, x)],
           "second")
    if not far:
        s.loft("IslandBand", [(72.0, 3.08, TOP + 4.0, TOP + 5.4, 0.1, x),
                              (76.0, 3.08, TOP + 4.0, TOP + 5.4, 0.1, x)], "accent")
    for base, tip in (((x, TOP + 12.6, 73.0), (x, TOP + 27.0, 77.0)),
                      ((x - 2.0, TOP + 12.6, 76.0), (x - 4.6, TOP + 22.0, 80.0)),
                      ((x + 2.0, TOP + 12.6, 76.0), (x + 4.6, TOP + 22.0, 80.0))):
        s.between("CrownMast", base, tip, 0.35)
        if not far:
            s.box("MastTip", tip, (0.9, 0.9, 0.9), "accent")
    for side in (-1, 1):
        s.window_row(x + side * 3.06, TOP + 2.0, 58.0, 76.0, side, skip=5)
        s.window_row(x + side * 3.06, TOP + 4.6, 58.0, 70.0, side, skip=5)
        s.window_row(x + side * 3.06, TOP + 10.0, 58.0, 72.0, side, skip=5)
    if not far:
        s.rcs((38.9, -10.0, -150.0), (38.9, -10.0, 150.0), 2.2)

    # Windows only where no door leaf travels: the flat ends of the flanks.
    for side in (-1, 1):
        for y in (-12.0, -6.0, 5.0, 11.0) if detail else ():
            s.window_row(side * (HALF + 0.06), y, -152.0, -147.0, side, skip=5)
            s.window_row(side * (HALF + 0.06), y, 146.0, 152.0, side, skip=5)
    if detail:
        for side in (-1, 1):
            for z in (-126.0, -60.0, 50.0, 124.0):
                s.box("DeckHatch", (side * 24.0, TOP + 0.08, z), (4.0, 0.16, 4.0), "dark")
            for z in (96.0, 100.0, 104.0):
                s.box("Radiator", (side * 20.0, TOP + 0.3, z), (12.0, 0.6, 2.2), "dark")
            for z in (-166.0, -160.0, -154.0):
                s.box("SlotLamp", (side * 4.4, 2.06, z), (0.8, 0.16, 1.8), "window")

    length = MID * 2
    boxes = [((0.0, -12.5, 0.0), (78, 7, length)), ((0.0, 12.5, 0.0), (78, 7, length)),
             ((0.0, 0.0, 0.0), (3.6, 18, length)), ((0.0, -6.0, -163.0), (13, 16, 36)),
             ((0.0, 0.0, 157.0), (74, 30, 26)), ((27.0, TOP + 8.0, 70.0), (6, 16, 40))]
    boxes += [((0.0, 0.0, z), (78, 18, 2)) for z in (-144.0, -72.0, 0.0, 72.0, 144.0)]
    for side in (-1, 1):
        boxes.append(((side * 22.0, 1.0, -156.0), (26, 30, 24)))
        boxes.append(((side * 11.0, 6.0, -182.0), (10, 16, 28)))
    s.collision(boxes)
