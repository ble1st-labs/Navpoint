"""Horst (260 u): carrier.  A wide flight deck with a forked bow and a sunken
launch slot, eight flank bays below, twelve drone lifts and a starboard island
wearing the crown of masts."""
from __future__ import annotations

ASSET_ID = "ship.concept.25.kronentraeger"
NAME = "Horst"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "XXL"

HALF, LOW, TOP, FLOOR, CHAMFER = 43.0, -13.0, 12.0, -6.0, 1.0
BAY_Z = (-60.0, -21.0, 18.0, 57.0)
GAP_Z = (-40.5, -1.5, 37.5)  # bulkheads between neighbouring bays, 6 u long
LIFT_X = 18.0

LAYOUT = {
    "turrets": [(x, TOP, z) for z in (-90.0, -35.0, 25.0, 85.0) for x in (-40.0, 40.0)],
    "projectors": (
        [{"at": (x, LOW, z), "facing": (0, -1, 0), "radius": 2.0} for z in (-40.0, 30.0) for x in (-30.0, 30.0)]
        + [{"at": (side * HALF, 0.0, z), "facing": (side, 0, 0), "radius": 1.5}
           for z in (GAP_Z[0], GAP_Z[2]) for side in (-1, 1)]
        + [{"at": (x, 7.0, -130.0), "facing": (0, 0, -1), "radius": 1.5} for x in (-26.0, 26.0)]
        + [{"at": (x, 5.0, 122.0), "facing": (0, 0, 1), "radius": 1.5} for x in (-14.0, 14.0)]
    ),
    "drones": (
        [{"kind": "guard", "at": (x, TOP, z), "out": (0, 1, 0)}
         for z in (-62.0, -38.0, -14.0, 10.0) for x in (-LIFT_X, LIFT_X)]
        + [{"kind": "mend", "at": (x, TOP, z), "out": (0, 1, 0)}
           for z in (44.0, 66.0) for x in (-LIFT_X, LIFT_X)]
    ),
    "bays": [{"type": "flank", "side": side, "centre": (side * HALF, FLOOR, z)}
             for z in BAY_Z for side in (-1, 1)],
    "containers": [{"centre": (x, LOW + 6.15, 85.8), "size": (11.6, 12.3, 24.0)}
                   for x in (-24.0, -9.0, 9.0, 24.0)],
}


def build(s):
    from ships import common
    from ships.seeadler import prism, section

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    # Midship: two bays back to back, a central web between them.
    back = HALF - common.FLANK_BAY[0] - 1.2
    for z in BAY_Z:
        prism(s, "BaySection", section(HALF, LOW, TOP, CHAMFER, (-1, 1), back, FLOOR), z - 16.5, z + 16.5)
        for side in (-1, 1):
            common.flank_bay(s, side, side * HALF, FLOOR, z)
    for z in GAP_Z:
        if far:
            s.box("Bulkhead", (0.0, (LOW + TOP) / 2, z), (2 * HALF, TOP - LOW, 6.0))
        else:
            prism(s, "Bulkhead", section(HALF, LOW, TOP, CHAMFER), z - 3.0, z + 3.0)
    # Forked bow around the sunken launch slot.
    for side in (-1, 1):
        prong = [(-130.0, 6.0, 2.0, TOP, 2.0, side * 26.0), (-110.0, 13.0, -5.0, TOP, 3.0, side * 28.0),
                 (-96.0, 16.5, -10.0, TOP, 2.0, side * 26.5), (-76.5, 19.5, LOW, TOP, CHAMFER, side * 23.5)]
        s.loft("Prong", [prong[0], prong[2], prong[3]] if far else prong)
        if not far:
            s.loft("ProngCap", [(-126.0, 7.9, 2.6, 12.2, 2.0, side * 26.4),
                                (-119.0, 10.3, 0.2, 12.2, 2.4, side * 27.1)], "accent")
    if far:
        s.box("LaunchFloor", (0.0, -5.0, -86.0), (16.0, 6.0, 19.0), "second")
    else:
        s.loft("LaunchFloor", [(-96.0, 10.6, -8.0, -2.0, 1.0), (-76.5, 6.0, LOW, -2.0, 1.0)], "second")
        s.box("LaunchMouth", (0.0, 2.0, -76.6), (7.4, 6.0, 0.16), "dark")
    # Stern with four container niches and the main drive.
    stern = [(73.5, HALF, LOW, TOP, CHAMFER), (96.0, HALF, LOW, TOP, CHAMFER), (112.0, 34.0, -11.0, TOP, 3.0),
             (122.0, 28.0, -9.0, 10.0, 3.0)]
    hull = s.loft("Stern", stern)
    for spec in LAYOUT["containers"]:
        if far:  # the niche itself is invisible at this distance
            x, _, z = spec["centre"]
            s.box("BayCeiling", (x, LOW - 0.05, z), (12.2, 0.1, 24.4), "dark")
        else:
            s.niche([hull], spec["centre"], spec["size"], LOW)
    for x in (-20.0, -8.0, 8.0, 20.0):
        if far:
            s.box("MainNozzle", (x, -1.0, 125.8), (7.4, 7.4, 8.0), "dark")
        else:
            s.cyl("MainNozzle", (x, -1.0, 125.0), 4.5, 6.4, "dark", radius_top=3.4)
            s.cyl("MainGlow", (x, -1.0, 128.9), 2.9, 1.6, "engine")
    # Flight deck: dark runway between the two rows of drone lifts.
    s.box("Runway", (0.0, TOP + 0.04, 14.0), (22.0, 0.1, 180.0), "second")
    for side in (-1, 1):
        if not far:
            s.box("DeckEdge", (side * 42.4, TOP + 0.05, -1.0), (0.5, 0.12, 190.0), "accent")
        if s.lod != "LOD2":
            s.box("RunwayEdge", (side * 11.0, TOP + 0.1, 14.0), (0.6, 0.1, 180.0), "accent")
    if detail:
        z = -70.0
        while z <= 100.0:
            s.box("Centreline", (0.0, TOP + 0.12, z), (0.9, 0.06, 7.0), "hull")
            z += 14.0
    # Six large escape capsules in the deck.
    for x, z in ((-30.0, -66.0), (30.0, -66.0), (-30.0, -12.0), (30.0, -12.0), (-30.0, 45.0), (-30.0, 66.0)) if not far else ():
        s.box("CapsuleBay", (x, TOP + 0.07, z), (5.6, 0.14, 9.0), "dark")
    # Starboard island: slim tower, one short glazed bridge, crown of masts.
    s.loft("Island", [(35.0, 2.5, TOP, 15.0, 0.5, 33.0), (41.0, 4.0, TOP, 20.0, 1.2, 33.0),
                      (58.0, 4.0, TOP, 20.0, 1.2, 33.0), (66.0, 2.5, TOP, 16.0, 0.8, 33.0)])
    s.loft("BridgeGlass", [(43.0, 2.6, 19.9, 20.6, 0.2, 33.0), (45.5, 4.6, 19.9, 23.0, 0.9, 33.0),
                           (49.0, 4.6, 19.9, 23.0, 0.9, 33.0)], "canopy")
    s.loft("BridgeAft", [(49.0, 4.6, 19.9, 23.2, 1.0, 33.0), (52.5, 3.0, 19.9, 21.6, 0.6, 33.0)], "second")
    if not far:
        s.loft("IslandBand", [(54.0, 4.08, 16.6, 18.0, 0.1, 33.0), (57.0, 4.08, 16.6, 18.0, 0.1, 33.0)], "accent")
    for base, tip in (((33.0, 19.6, 55.0), (33.0, 33.0, 58.0)), ((30.4, 19.6, 57.0), (27.6, 28.0, 60.0)),
                      ((35.6, 19.6, 57.0), (38.4, 28.0, 60.0))):
        s.between("CrownMast", base, tip, 0.4)
        if s.lod != "LOD2":
            s.box("MastTip", tip, (1.0, 1.0, 1.0), "accent")
    for side in (-1, 1):
        s.window_row(33.0 + side * 4.06, 14.0, 42.0, 57.0, side, skip=5)
        s.window_row(33.0 + side * 4.06, 17.0, 42.0, 51.0, side, skip=5)
    if not far:
        s.rcs((43.8, -2.0, -86.0), (43.8, -6.0, 92.0), 2.6)
    # Windows only where no door leaf travels: bulkheads, prongs and stern.
    for side in (-1, 1):
        x = side * (HALF + 0.06)
        for z in GAP_Z if detail else ():
            for y in (-10.0, -7.0, 4.0, 7.0):
                s.window_row(x, y, z - 2.5, z + 2.5, side, skip=5)
        for y in (-4.0, -1.0, 2.0, 5.0, 8.0) if detail else ():
            s.window_row(x, y, -95.0, -90.0, side, skip=5)
            s.window_row(x, y, -82.0, -78.0, side, skip=5)
        for y in (-1.0, 2.0, 5.0, 8.0):
            s.window_row(x, y, 75.0, 95.0, side, skip=4)
        # Ribs frame the bay openings.
        for z in GAP_Z if detail else ():
            s.box("Rib", (side * HALF, -0.5 if z == GAP_Z[1] else 8.0, z),
                  (0.6, 22.0 if z == GAP_Z[1] else 5.0, 1.6), "second")
    if detail:
        for side in (-1, 1):
            for z in (-116.0, -104.0, -88.0):
                s.box("DeckPlate", (side * 25.0, TOP + 0.1, z), (8.0, 0.2, 8.0), "second")
            for z in (-70.0, -26.0, -2.0, 55.0):
                s.box("DeckHatch", (side * 30.0, TOP + 0.08, z + 2.0), (4.0, 0.16, 4.0), "dark")
            for z in (100.0, 104.0, 108.0):
                s.box("Radiator", (side * 22.0, TOP + 0.3, z), (12.0, 0.6, 2.2), "dark")
            for z in (-92.0, -86.0, -80.0):
                s.box("SlotLamp", (side * 4.4, -1.9, z), (0.8, 0.16, 1.8), "window")
    boxes = [((0, -10.1, -1.5), (86, 5.8, 150)), ((0, 9.1, -1.5), (86, 5.8, 150)),
             ((0, -0.5, -1.5), (7.6, 13.4, 150)), ((-24, 0, -103), (34, 22, 53)), ((24, 0, -103), (34, 22, 53)),
             ((0, -7, -86), (13, 10, 20)), ((0, -0.5, 98), (76, 23, 49)), ((33, 16, 50), (8, 8, 30))]
    for z in GAP_Z:
        boxes.append(((0, -0.5, z), (86, 13.4, 6)))
    s.collision(boxes)
