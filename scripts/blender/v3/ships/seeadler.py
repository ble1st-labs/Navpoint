"""Seeadler (238 u): escort destroyer.  Split bow, a very broad armoured hull and
four flank bays, two to starboard and two to port, staggered along the ship.
Also holds the hull helpers the other big ships share."""
from __future__ import annotations

ASSET_ID = "ship.concept.28.sturmgeleit"
NAME = "Seeadler"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "XL"

HALF, LOW, TOP, FLOOR, CHAMFER = 40.0, -17.0, 17.0, -8.0, 1.0
BAYS = ((1, -45.0), (-1, -29.0), (1, 29.0), (-1, 45.0))  # (side, z)
MID = 82.0  # half length of the bay midship
CAPSULE_Y = LOW + 1.15

LAYOUT = {
    "utility": [
        {"at": (2.4, 20.0, 12.0), "size": 4.2},
        {"at": (-2.4, 20.0, 12.0), "size": 4.2},
    ],
    "decoys": [
        {"at": (37.6, 19.8, 58.5), "out": (0, 1, 0), "size": 2.4},
        {"at": (-37.6, 19.8, 58.5), "out": (0, 1, 0), "size": 2.4},
        {"at": (37.6, 19.8, -44.0), "out": (0, 1, 0), "size": 2.4},
        {"at": (-37.6, 19.8, -44.0), "out": (0, 1, 0), "size": 2.4},
    ],
    "airlocks": [
        {"at": (40.0, -13.0, -60.0), "out": (1, 0, 0)},
        {"at": (-40.0, -13.0, -60.0), "out": (-1, 0, 0)},
        {"at": (40.0, -13.0, 0.0), "out": (1, 0, 0)},
        {"at": (-40.0, -13.0, 0.0), "out": (-1, 0, 0)},
        {"at": (40.0, -13.0, 60.0), "out": (1, 0, 0)},
        {"at": (-40.0, -13.0, 60.0), "out": (-1, 0, 0)},
    ],
    "turrets": [(x, TOP, z) for z in (-60.0, 0.0, 60.0) for x in (-29.0, 29.0)],
    "fixed": [(x, 0.5, -122.0) for x in (-21.5, -18.5, 18.5, 21.5)],
    "missiles": [(0.0, TOP, -46.0), (0.0, TOP, 54.0)],
    "projectors": (
        [{"at": (x, LOW, z), "facing": (0, -1, 0), "radius": 1.8} for z in (-50.0, 40.0) for x in (-17.0, 17.0)]
        # The flank faces are free only outside their own side's bay doors.
        + [{"at": (side * HALF, y, side * z), "facing": (side, 0, 0), "radius": 1.5}
           for side in (-1, 1) for y, z in ((9.0, 73.0), (0.0, -8.0))]
        + [{"at": (x, -4.5, -122.0), "facing": (0, 0, -1), "radius": 1.3} for x in (-20.0, 20.0)]
        + [{"at": (0.0, 6.0, 116.0), "facing": (0, 0, 1), "radius": 1.8}]
        + [{"at": (0.0, TOP + 3.0, -4.0), "facing": (0, 1, 0), "radius": 1.8}]
    ),
    "drones": (
        [{"kind": "guard", "at": (side * HALF, 0.0, side * 73.0), "out": (side, 0, 0)} for side in (-1, 1)]
        + [{"kind": "guard", "at": (side * 20.0, TOP, side * 23.0), "out": (0, 1, 0)} for side in (-1, 1)]
        + [{"kind": "guard", "at": (x, 6.0, 116.0), "out": (0, 0, 1)} for x in (-15.0, 15.0)]
    ),
    "bays": [{"type": "flank", "side": side, "centre": (side * HALF, FLOOR, z)} for side, z in BAYS],
    "containers": [{"centre": (x, LOW + 6.15, 96.0), "size": (11.6, 12.3, 24.0), "out": (0, -1, 0), "face": LOW}
                   for x in (-9.0, 9.0)],
    "capsules": [{"size": "large", "centre": (x, CAPSULE_Y, z), "out": (0, -1, 0), "face": LOW}
                 for x in (-28.0, 28.0) for z in (-24.0, 0.0, 24.0)],
}


def prism(s, name, outline, z0, z1, paint="hull"):
    """Extrude a cross-section from z0 to z1."""
    count = len(outline)
    vertices = [(x, y, z0) for x, y in outline] + [(x, y, z1) for x, y in outline]
    faces = [tuple(range(count - 1, -1, -1)), tuple(range(count, 2 * count))]
    faces += [(i, (i + 1) % count, (i + 1) % count + count, i + count) for i in range(count)]
    s.mesh(name, vertices, faces, paint)


def coarsen(s, lod1=(), lod2=("RecessWall", "ProjectorRim")):
    """Keep the coarse LODs within budget: leave out the named small parts that
    the shared scaffold would add there."""
    if "box" in vars(s):
        return
    skip = {"LOD1": lod1, "LOD2": lod2}
    for method in ("box", "cyl"):
        def wrapped(name, *args, _add=getattr(s, method), **kwargs):
            if name not in skip.get(s.lod, ()):
                return _add(name, *args, **kwargs)
            return None

        setattr(s, method, wrapped)


def section(half, low, high, chamfer, starboard=(), port=(), back=0.0):
    """Hull cross-section (x, y), counter-clockwise seen from +Z, with a notch
    for a flank bay and its linings at every floor height in ``starboard`` and
    ``port``.  The starboard notches end at x = ``back``, mirrored to port."""
    from ships import common

    height = common.FLANK_BAY[1]
    notch = lambda floor: (floor - 1.2, floor + height + 1.2)
    points = [(-half + chamfer, low), (half - chamfer, low), (half, low + chamfer)]
    for bottom, ceiling in map(notch, sorted(starboard)):
        points += [(half, bottom), (back, bottom), (back, ceiling), (half, ceiling)]
    points += [(half, high - chamfer), (half - chamfer, high), (-half + chamfer, high), (-half, high - chamfer)]
    for bottom, ceiling in map(notch, sorted(port, reverse=True)):
        points += [(-half, ceiling), (-back, ceiling), (-back, bottom), (-half, bottom)]
    points.append((-half, low + chamfer))
    return points


def flank_hull(s, bays, z0, z1, half, low, high, chamfer):
    """Midship of the flank bays ``(side, floor, z)``: hull slices split wherever
    a notch starts or ends, then the bays with a sill over their lip seams."""
    from ships import common

    depth, height, width = common.FLANK_BAY
    reach = width / 2 + 1.0
    back = half - depth - 1.2
    edges = sorted({z0, z1} | {z + d for _, _, z in bays for d in (-reach, reach) if z0 < z + d < z1})
    for start, end in zip(edges, edges[1:]):
        middle = (start + end) / 2
        floors = {side: [f for at, f, z in bays if at == side and abs(middle - z) < reach] for side in (-1, 1)}
        prism(s, "BaySection", section(half, low, high, chamfer, floors[1], floors[-1], back), start, end)
    for side, floor, z in bays:
        common.flank_bay(s, side, side * half, floor, z)
        # The common lips lie flush with floor and roof; the sill hides that seam.
        for lift in (0.0, height):
            s.box("Sill", (side * (half - 0.1), floor + lift, z), (0.6, 0.12, width + 0.7), "second")


def deck_hull(s, z, half, low, top, chamfer):
    """Hull around one deck bay plus the bay itself.  The hull deck lies 0.06
    under the bay's top, so it never shares a plane with the bay rim."""
    from ships import common

    _, depth, length = common.DECK_BAY
    deck, sole, inner = top - 0.06, top - depth - 2.5, 21.0
    outline = [(-half + chamfer, low), (half - chamfer, low), (half, low + chamfer), (half, deck - chamfer),
               (half - chamfer, deck), (inner, deck), (inner, sole), (-inner, sole), (-inner, deck),
               (-half + chamfer, deck), (-half, deck - chamfer), (-half, low + chamfer)]
    prism(s, "BayHull", outline, z - length / 2, z + length / 2)
    common.deck_bay(s, 0.0, top, z, outer=inner + 0.1)
    reach = common.DECK_BAY_OUTER
    for end in (z - length / 2 - 0.9, z + length / 2 + 0.9):
        for side in (-1, 1):
            s.box("Track", (side * (inner + 0.1 + reach) / 2, top - 0.1, end), (reach - inner - 0.1, 0.6, 1.4),
                  "dark")


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s)
    flank_hull(s, [(side, FLOOR, z) for side, z in BAYS], -MID, MID, HALF, LOW, TOP, CHAMFER)

    # Split bow: two prongs and a short neck behind the open slot.
    for side in (-1, 1):
        s.loft("Prong", [(-122.0, 5.0, -9.0, 5.0, 1.5, side * 20.0), (-107.0, 10.0, -13.0, 11.0, 2.5, side * 22.0),
                         (-MID, 16.0, LOW, TOP, CHAMFER, side * 24.0)])
        if not far:
            s.loft("ProngArmour", [(-116.0, 3.6, 5.8, 9.0, 0.8, side * 21.0), (-102.0, 7.0, 10.5, 13.4, 1.2, side * 23.0),
                                   (-84.0, 8.4, 15.4, 18.6, 0.8, side * 24.0)], "second")
            s.loft("ProngBand", [(-117.0, 6.6, -10.6, 7.3, 1.9, side * 20.67), (-112.0, 8.45, -12.0, 9.3, 2.3, side * 21.33)],
                   "accent")
            for dx in (-1.5, 1.5):
                s.cyl("Muzzle", (side * 20.0 + dx, 0.5, -122.0), 0.9, 0.16, "dark", segments=8)
    s.loft("Neck", [(-100.0, 11.0, -7.0, 5.0, 1.5), (-92.0, 10.0, -12.0, 11.0, 2.0),
                    (-MID, 9.0, LOW + 0.2, TOP - 0.2, 1.0)], "second")

    # Stern: container and engine section.
    stern = [(MID, HALF, LOW, TOP, CHAMFER), (98.0, 38.0, LOW, TOP, 3.0), (110.0, 35.0, LOW, 14.0, 3.0),
             (116.0, 33.0, -13.0, 12.0, 3.0)]
    s.loft("Stern", stern)
    for side in (-1, 1):
        # Eight drives in one row across the stern.
        for x in (4.0, 12.0, 20.0, 28.0):
            if far:
                s.box("MainGlow", (side * x, -4.0, 118.8), (4.14, 4.14, 0.6), "engine")
                continue
            sides = 12 if detail else 8
            s.cyl("MainNozzle", (side * x, -4.0, 117.2), 3.6, 2.8, "dark", radius_top=2.8, segments=sides)
            s.cyl("MainGlow", (side * x, -4.0, 118.8), 2.3, 0.6, "engine", segments=sides)
        # Armoured shoulders along the deck edges.
        for z0, z1 in ((-78.0, -38.0), (-30.0, 30.0), (38.0, 78.0)):
            s.loft("Shoulder", [(z0, 1.0, TOP - 0.3, TOP + 1.0, 0.3, side * 37.6),
                                (z0 + 4.0, 2.1, TOP - 0.3, TOP + 2.8, 1.2, side * 37.6),
                                (z1 - 4.0, 2.1, TOP - 0.3, TOP + 2.8, 1.2, side * 37.6),
                                (z1, 1.0, TOP - 0.3, TOP + 1.0, 0.3, side * 37.6)], "second")
            if not far:
                s.box("ShoulderStripe", (side * 39.73, TOP + 0.9, (z0 + z1) / 2), (0.14, 0.7, z1 - z0 - 12.0),
                      "accent")

    # Keel under the belly, low citadel on deck, small bridge at its aft end.
    s.loft("Keel", [(-66.0, 6.0, LOW - 0.6, LOW + 0.1, 0.2), (-54.0, 10.0, LOW - 1.2, LOW + 0.1, 0.4),
                    (54.0, 10.0, LOW - 1.2, LOW + 0.1, 0.4), (68.0, 6.0, LOW - 0.6, LOW + 0.1, 0.2)], "second")
    s.loft("Citadel", [(-34.0, 5.0, TOP, 18.0, 0.4), (-26.0, 9.0, TOP, 20.0, 1.2), (34.0, 9.0, TOP, 20.0, 1.2),
                       (44.0, 6.0, TOP, 19.0, 0.8)], "second")
    s.loft("BridgeGlass", [(22.0, 2.0, 19.9, 20.4, 0.1), (24.5, 3.6, 19.9, 22.4, 0.7), (28.0, 3.6, 19.9, 22.4, 0.7)],
           "canopy")
    s.loft("BridgeAft", [(28.0, 3.6, 19.9, 22.6, 0.8), (31.0, 2.5, 19.9, 21.4, 0.5)])
    for side in (-1, 1):
        s.window_row(side * 9.06, 18.5, -24.0, 32.0, side, skip=5)
    # Flush launcher hatches on the deck.
    for x, y, z in LAYOUT["missiles"] if not far else ():
        s.box("Launcher", (x, y + 0.07, z), (10.0, 0.14, 11.0), "dark")
        for dx in (-2.4, 2.4):
            for dz in (-3.4, 0.0, 3.4):
                s.box("Cell", (x + dx, y + 0.18, z + dz), (3.4, 0.12, 2.6), "accent" if dz == 0.0 else "second")

    # Flank windows only beyond the bay doors of their side.
    for side in (-1, 1):
        for y in (-13.0, -10.0, -6.0, 4.0, 13.0):
            z0, z1 = sorted((side * 66.5, side * 80.5))
            s.window_row(side * (HALF + 0.06), y, z0, z1, side, skip=5)
    for y in (-8.0, 1.0, 10.0):
        s.windows_on_loft(stern, y, 84.0, 108.0, skip=4)
    if not far:
        s.rcs((35.5, -2.0, -96.0), (38.0, 8.0, 98.0), 2.2)
        for side in (-1, 1):
            # Window rows on the prongs follow their flare.
            for y in (-6.0, -2.0, 3.0, 8.0):
                z = -104.0
                while z <= -85.0:
                    t = (z + 107.0) / 25.0
                    s.window(side * (22.0 + 2.0 * t + 10.0 + 6.0 * t + 0.06), y, z, side)
                    z += 1.7
            s.box("DeckLine", (side * 12.0, TOP + 0.05, 0.0), (0.7, 0.1, 150.0), "accent")
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 3.0, 22.4, 29.0), (side * 3.6, 25.0, 32.0), 0.3)
            s.between("Conduit", (side * 8.0, TOP + 0.6, 62.0), (side * 8.0, TOP + 0.6, 108.0), 0.6)
            for z in (76.0, 82.0, 88.0, 94.0):
                s.box("Radiator", (side * 18.0, TOP + 0.3, z), (7.0, 0.6, 3.0), "dark")
            for z in (-72.0, -46.0, 46.0, 68.0):
                s.box("DeckPlate", (side * 19.0, TOP + 0.1, z), (6.0, 0.2, 9.0), "second")

    boxes = [((0.0, -12.5, 0.0), (80, 9, 164)), ((0.0, 12.5, 0.0), (80, 9, 164)), ((0.0, 0.0, 0.0), (5.6, 16, 164)),
             ((0.0, -1.0, -88.0), (18, 22, 12)), ((0.0, -1.0, 99.0), (76, 32, 34))]
    for side in (-1, 1):
        boxes.append(((side * 22.0, -1.0, -102.0), (24, 26, 40)))
        # The closed flank beside this side's two bay openings.
        for z0, z1 in ((-82.0, -80.0), (-10.0, -6.0), (64.0, 82.0)):
            boxes.append(((side * 21.4, 0.0, side * (z0 + z1) / 2), (37.2, 16, z1 - z0)))
    s.collision(boxes)
