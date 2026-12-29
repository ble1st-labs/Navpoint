"""Horst (266 u): carrier.  A tall hull with a forked bow and a sunken launch
slot, eight flank bays in two levels, twelve drone lifts and a starboard island
wearing the crown of masts."""
from __future__ import annotations

ASSET_ID = "ship.concept.25.kronentraeger"
NAME = "Horst"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "XXL"

HALF, LOW, TOP, CHAMFER = 43.0, -33.0, 33.0, 1.0
FLOORS = (-24.0, 8.0)  # two bay levels with 16 u of wall between them
BAY_Z = (-39.0, 39.0)
MID = 81.0  # half length of the bay midship
LIFT_X = 18.0
CAPSULE_Y = LOW + 1.15

LAYOUT = {
    "turrets": [(x, TOP, z) for z in (-90.0, -35.0, 25.0, 85.0) for x in (-39.0, 39.0)],
    "projectors": (
        [{"at": (x, LOW, z), "facing": (0, -1, 0), "radius": 2.0} for z in (-40.0, 40.0) for x in (-22.0, 22.0)]
        # Between the fore and aft bay doors.
        + [{"at": (side * HALF, y, 0.0), "facing": (side, 0, 0), "radius": 1.5}
           for y in (-16.0, 16.0) for side in (-1, 1)]
        + [{"at": (x, 25.0, -130.0), "facing": (0, 0, -1), "radius": 1.5} for x in (-26.0, 26.0)]
        + [{"at": (x, 18.0, 130.0), "facing": (0, 0, 1), "radius": 1.5} for x in (-14.0, 14.0)]
    ),
    "drones": (
        [{"kind": "guard", "at": (x, TOP, z), "out": (0, 1, 0)}
         for z in (-62.0, -38.0, -14.0, 10.0) for x in (-LIFT_X, LIFT_X)]
        + [{"kind": "mend", "at": (x, TOP, z), "out": (0, 1, 0)}
           for z in (44.0, 66.0) for x in (-LIFT_X, LIFT_X)]
    ),
    "bays": [{"type": "flank", "side": side, "centre": (side * HALF, floor, z)}
             for floor in FLOORS for z in BAY_Z for side in (-1, 1)],
    "containers": [{"centre": (x, LOW + 6.15, 96.0), "size": (11.6, 12.3, 24.0), "out": (0, -1, 0), "face": LOW}
                   for x in (-24.0, -9.0, 9.0, 24.0)],
    "capsules": [{"size": "large", "centre": (x, CAPSULE_Y, z), "out": (0, -1, 0), "face": LOW}
                 for x in (-33.0, 33.0) for z in (-58.0, -20.0, 20.0, 58.0)],
}


def build(s):
    from ships.seeadler import coarsen, flank_hull

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s, lod1=("BayLamp", "ShaftLamp", "ShaftRail"))
    bays = [(side, floor, z) for floor in FLOORS for z in BAY_Z for side in (-1, 1)]
    flank_hull(s, bays, -MID, MID, HALF, LOW, TOP, CHAMFER)

    # Forked bow around the sunken launch slot.
    for side in (-1, 1):
        prong = [(-130.0, 6.0, 17.0, TOP, 2.0, side * 26.0), (-110.0, 13.0, -6.0, TOP, 3.0, side * 28.0),
                 (-96.0, 17.0, -22.0, TOP, 2.0, side * 25.5), (-MID, 19.5, LOW, TOP, CHAMFER, side * 23.5)]
        s.loft("Prong", [prong[0], prong[2], prong[3]] if far else prong)
        if not far:
            s.loft("ProngCap", [(-126.0, 7.65, 12.15, TOP + 0.2, 2.0, side * 26.4),
                                (-119.0, 10.1, 4.1, TOP + 0.2, 2.4, side * 27.1)], "accent")
    s.loft("LaunchFloor", [(-110.0, 15.4, 10.0, 20.0, 1.0), (-96.0, 9.4, -6.0, 20.0, 1.0),
                           (-MID, 6.0, LOW + 0.3, 20.0, 1.0)], "second")
    s.box("LaunchMouth", (0.0, 26.0, -MID - 0.08), (7.4, 11.0, 0.16), "dark")

    # Stern with the four containers in the belly and the main drive.
    stern = [(MID, HALF, LOW, TOP, CHAMFER), (108.0, HALF, LOW, TOP, CHAMFER), (118.0, 36.0, -27.0, TOP, 3.0),
             (130.0, 28.0, -18.0, 28.0, 3.0)]
    s.loft("Stern", stern)
    for x in (-21.0, -7.0, 7.0, 21.0):
        if far:
            s.box("MainNozzle", (x, 2.0, 133.8), (10.0, 10.0, 8.0), "dark")
        else:
            s.cyl("MainNozzle", (x, 2.0, 133.0), 6.4, 6.4, "dark", radius_top=4.9)
            s.cyl("MainGlow", (x, 2.0, 136.9), 4.2, 1.6, "engine")

    # Flight deck: dark runway between the two rows of drone lifts.
    s.box("Runway", (0.0, TOP + 0.04, 10.0), (22.0, 0.1, 176.0), "second")
    for side in (-1, 1):
        if not far:
            s.box("DeckEdge", (side * 41.6, TOP + 0.05, 2.0), (0.5, 0.12, 200.0), "accent")
            s.box("RunwayEdge", (side * 11.0, TOP + 0.1, 10.0), (0.6, 0.1, 176.0), "accent")
    if detail:
        z = -70.0
        while z <= 96.0:
            s.box("Centreline", (0.0, TOP + 0.12, z), (0.9, 0.06, 7.0), "hull")
            z += 14.0

    # Starboard island: slim tower, one short glazed bridge, crown of masts.
    s.loft("Island", [(35.0, 2.5, TOP, TOP + 3.0, 0.5, 31.0), (41.0, 4.0, TOP, TOP + 8.0, 1.2, 31.0),
                      (58.0, 4.0, TOP, TOP + 8.0, 1.2, 31.0), (66.0, 2.5, TOP, TOP + 4.0, 0.8, 31.0)])
    s.loft("BridgeGlass", [(43.0, 2.6, TOP + 7.9, TOP + 8.6, 0.2, 31.0), (45.5, 4.6, TOP + 7.9, TOP + 11.0, 0.9, 31.0),
                           (49.0, 4.6, TOP + 7.9, TOP + 11.0, 0.9, 31.0)], "canopy")
    s.loft("BridgeAft", [(49.0, 4.6, TOP + 7.9, TOP + 11.2, 1.0, 31.0), (52.5, 3.0, TOP + 7.9, TOP + 9.6, 0.6, 31.0)],
           "second")
    if not far:
        s.loft("IslandBand", [(54.0, 4.08, TOP + 4.6, TOP + 6.0, 0.1, 31.0),
                              (57.0, 4.08, TOP + 4.6, TOP + 6.0, 0.1, 31.0)], "accent")
    for base, tip in (((31.0, TOP + 7.6, 55.0), (31.0, TOP + 22.0, 58.0)),
                      ((28.4, TOP + 7.6, 57.0), (25.6, TOP + 17.0, 60.0)),
                      ((33.6, TOP + 7.6, 57.0), (36.4, TOP + 17.0, 60.0))):
        s.between("CrownMast", base, tip, 0.4)
        if not far:
            s.box("MastTip", tip, (1.0, 1.0, 1.0), "accent")
    for side in (-1, 1):
        s.window_row(31.0 + side * 4.06, TOP + 2.0, 42.0, 57.0, side, skip=5)
        s.window_row(31.0 + side * 4.06, TOP + 5.0, 42.0, 51.0, side, skip=5)
    if not far:
        s.rcs((42.9, -6.0, -86.0), (43.0, -6.0, 100.0), 2.6)

    # Windows only where no door leaf travels: bulkheads, prongs and stern.
    for side in (-1, 1):
        x = side * (HALF + 0.06)
        for y in (-29.0, -20.0, -8.0, -4.0, 4.0, 8.0, 20.0, 29.0) if detail else ():
            s.window_row(x, y, -79.5, -76.0, side, skip=5)
            s.window_row(x, y, 76.0, 79.5, side, skip=5)
            if abs(abs(y) - 16.0) > 4.0:
                s.window_row(x, y, -2.4, 2.4, side, skip=5)
        for y in (-22.0, -10.0, -1.0, 8.0, 17.0, 26.0):
            s.window_row(x, y, 84.0, 98.0, side, skip=4)
        for y in (-12.0, -8.0, 4.0, 16.0, 24.0) if detail else ():
            z = -94.0
            while z <= -90.0:
                s.window(side * (42.5 + 0.5 * (z + 96.0) / 15.0 + 0.06), y, z, side)
                z += 1.7
        # Ribs frame the bay openings.
        for z in (-77.5, 77.5) if not far else ():
            s.box("Rib", (side * HALF, 0.0, z), (0.6, 62.0, 1.0), "second")
    if detail:
        for side in (-1, 1):
            for z in (-104.0, -88.0):
                s.box("DeckPlate", (side * 25.0, TOP + 0.1, z), (8.0, 0.2, 8.0), "second")
            for z in (-70.0, -26.0, -2.0, 55.0):
                s.box("DeckHatch", (side * 29.0, TOP + 0.08, z + 2.0), (4.0, 0.16, 4.0), "dark")
            for z in (100.0, 104.0, 108.0):
                s.box("Radiator", (side * 22.0, TOP + 0.3, z), (12.0, 0.6, 2.2), "dark")
            for z in (-104.0, -96.0, -88.0):
                s.box("SlotLamp", (side * 4.4, 20.06, z), (0.8, 0.16, 1.8), "window")

    boxes = [((0.0, -28.5, 0.0), (86, 9, 162)), ((0.0, 0.0, 0.0), (86, 16, 162)), ((0.0, 28.5, 0.0), (86, 9, 162)),
             ((0.0, 0.0, 0.0), (11.6, 48, 162)), ((0.0, 0.0, -78.0), (86, 48, 6)), ((0.0, 0.0, 0.0), (86, 48, 6)),
             ((0.0, 0.0, 78.0), (86, 48, 6)), ((0.0, -6.0, -90.0), (13, 52, 18)), ((0.0, 0.0, 95.0), (84, 64, 28)),
             ((0.0, 4.0, 119.5), (62, 50, 21)), ((31.0, TOP + 7.0, 50.0), (8, 14, 30))]
    for side in (-1, 1):
        boxes.append(((side * 27.0, 19.0, -116.0), (22, 28, 22)))
        boxes.append(((side * 23.5, 2.0, -93.0), (37, 62, 24)))
    s.collision(boxes)
