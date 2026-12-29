"""Seeadler (225 u): escort destroyer.  Split bow, broad armoured shoulders and
four flank bays that alternate between starboard and port."""
from __future__ import annotations

ASSET_ID = "ship.concept.28.sturmgeleit"
NAME = "Seeadler"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "XL"

HALF, LOW, TOP, FLOOR, CHAMFER = 25.0, -13.0, 12.0, -6.0, 1.0
BAYS = ((1, -54.0), (-1, -18.0), (1, 18.0), (-1, 54.0))  # (side, z)
# Solid flank opposite the other side's bay: armour, drone hatch and windows.
SHOULDERS = tuple((-side, z) for side, z in BAYS)

LAYOUT = {
    "turrets": [(x, TOP, z) for z in (-60.0, 0.0, 60.0) for x in (-22.0, 22.0)],
    "fixed": [(x, 0.5, -112.5) for x in (-16.5, -13.5, 13.5, 16.5)],
    "missiles": [(0.0, TOP, -46.0), (0.0, TOP, 54.0)],
    "projectors": (
        [{"at": (x, LOW, z), "facing": (0, -1, 0), "radius": 1.8} for z in (-50.0, 40.0) for x in (-17.0, 17.0)]
        + [{"at": (side * 28.3, 6.5, z), "facing": (side, 0, 0), "radius": 1.5}
           for side, z in ((1, -18.0), (-1, -54.0))]
        + [{"at": (x, -4.5, -112.5), "facing": (0, 0, -1), "radius": 1.3} for x in (-15.0, 15.0)]
        + [{"at": (0.0, 6.0, 106.0), "facing": (0, 0, 1), "radius": 1.8}]
    ),
    "drones": (
        [{"kind": "guard", "at": (side * HALF, -3.0, z), "out": (side, 0, 0)} for side, z in SHOULDERS]
        + [{"kind": "guard", "at": (x, 2.0, 106.0), "out": (0, 0, 1)} for x in (-13.0, 13.0)]
    ),
    "bays": [{"type": "flank", "side": side, "centre": (side * HALF, FLOOR, z)} for side, z in BAYS],
    "containers": [{"centre": (x, LOW + 6.15, 84.0), "size": (11.6, 12.3, 24.0)} for x in (-8.0, 8.0)],
}


def section(half, low, high, chamfer, sides=(), back=0.0, floor=0.0):
    """Hull cross-section (x, y), counter-clockwise seen from +Z.  Every side in
    ``sides`` gets a notch for a flank bay and its linings.  ``back`` is the x where
    a starboard notch ends (negative: past the centre line), mirrored to port."""
    bottom, ceiling = floor - 1.2, floor + 12.2
    points = [(-half + chamfer, low), (half - chamfer, low), (half, low + chamfer)]
    if 1 in sides:
        points += [(half, bottom), (back, bottom), (back, ceiling), (half, ceiling)]
    points += [(half, high - chamfer), (half - chamfer, high), (-half + chamfer, high), (-half, high - chamfer)]
    if -1 in sides:
        points += [(-half, ceiling), (-back, ceiling), (-back, bottom), (-half, bottom)]
    points.append((-half, low + chamfer))
    return points


def prism(s, name, outline, z0, z1, paint="hull"):
    """Extrude a cross-section from z0 to z1."""
    count = len(outline)
    vertices = [(x, y, z0) for x, y in outline] + [(x, y, z1) for x, y in outline]
    faces = [tuple(range(count - 1, -1, -1)), tuple(range(count, 2 * count))]
    faces += [(i, (i + 1) % count, (i + 1) % count + count, i + count) for i in range(count)]
    s.mesh(name, vertices, faces, paint)


def build(s):
    from ships import common

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    # Midship: one C-shaped section per bay, solid bulkheads in between.
    for side, z in BAYS:
        back = HALF - common.FLANK_BAY[0] - 1.2
        prism(s, "BaySection", section(HALF, LOW, TOP, CHAMFER, (side,), back, FLOOR),
              z - 16.5, z + 16.5)
        common.flank_bay(s, side, side * HALF, FLOOR, z)
    for z in (-36.0, 0.0, 36.0):
        prism(s, "Bulkhead", section(HALF, LOW, TOP, CHAMFER), z - 1.5, z + 1.5)
        for side in (-1, 1) if not far else ():
            s.box("Rib", (side * HALF, -0.5, z), (0.7, 22.0, 2.0), "second")
    # Split bow: two prongs and a short neck behind the open slot.
    for side in (-1, 1):
        x = side * 15.0
        s.loft("Prong", [(-112.5, 4.0, -7.0, 4.0, 1.5, x), (-98.0, 8.0, -10.0, 8.0, 2.5, x),
                         (-70.5, 10.0, LOW, TOP, CHAMFER, x)])
        if not far:
            s.loft("ProngArmour", [(-104.0, 3.0, 4.8, 7.6, 0.8, x), (-92.0, 5.6, 8.0, 10.8, 1.2, x),
                                   (-72.0, 6.6, 11.2, 13.0, 0.8, x)], "second")
            s.loft("ProngBand", [(-108.0, 5.4, -8.0, 5.5, 1.9, x), (-103.0, 6.9, -9.2, 7.0, 2.3, x)], "accent")
            for dx in (-1.5, 1.5):
                s.cyl("Muzzle", (x + dx, 0.5, -112.5), 0.9, 0.16, "dark", segments=8)
    s.loft("Neck", [(-88.0, 5.6, -6.0, 4.0, 1.5), (-80.0, 5.6, -10.0, 9.0, 2.0), (-70.5, 5.6, LOW, TOP, 1.0)],
           "second")
    # Stern with the container niches and the drone hatches on its face.
    stern = [(70.5, HALF, LOW, TOP, CHAMFER), (96.0, 22.0, LOW, TOP, 3.0), (106.0, 18.0, -11.0, 10.0, 3.0)]
    hull = s.loft("Stern", stern)
    for spec in LAYOUT["containers"]:
        s.niche([hull], spec["centre"], spec["size"], LOW)
    for side in (-1, 1):
        s.cyl("MainNozzle", (side * 6.0, -2.0, 108.6), 4.5, 5.6, "dark", radius_top=3.4)
        s.cyl("MainGlow", (side * 6.0, -2.0, 111.6), 2.9, 0.6, "engine")
        if far:
            s.cyl("NacelleBody", (side * 30.5, -4.0, 96.0), 4.5, 32.0, "hull")
            s.cyl("EngineGlow", (side * 30.5, -4.0, 112.2), 2.7, 0.6, "engine")
        else:
            s.nacelle(side * 30.5, -4.0, 80.0, 112.5, 4.5)
        s.plate("Pylon", [(side * 18.0, 82.0), (side * 27.0, 90.0), (side * 27.0, 102.0), (side * 18.0, 100.0)],
                -4.0, 1.8, "second")
        s.plate("Fin", [(side * 33.0, 92.0), (side * 40.0, 108.0), (side * 40.0, 112.0), (side * 33.0, 106.0)],
                -4.0, 0.9, "accent")
    # Armoured shoulders.
    for side, z in SHOULDERS:
        x = side * 26.5
        s.loft("Shoulder", [(z - 15.0, 0.8, 5.0, 10.5, 0.4, x), (z - 11.0, 1.8, 3.0, 12.8, 1.0, x),
                            (z + 11.0, 1.8, 3.0, 12.8, 1.0, x), (z + 15.0, 0.8, 5.0, 10.5, 0.4, x)], "second")
        s.box("ShoulderStripe", (side * 28.32, 10.2, z), (0.14, 1.0, 19.0), "accent")
        for y in (-10.0, -7.0, 0.5):
            s.window_row(side * (HALF + 0.06), y, z - 13.0, z + 13.0, side, skip=4)
    # Low citadel, small bridge at its aft end.
    s.loft("Citadel", [(-34.0, 5.0, TOP, 13.0, 0.4), (-26.0, 9.0, TOP, 15.0, 1.2), (34.0, 9.0, TOP, 15.0, 1.2),
                       (44.0, 6.0, TOP, 14.0, 0.8)], "second")
    s.loft("BridgeGlass", [(22.0, 2.0, 14.9, 15.4, 0.1), (24.5, 3.6, 14.9, 17.4, 0.7), (28.0, 3.6, 14.9, 17.4, 0.7)],
           "canopy")
    s.loft("BridgeAft", [(28.0, 3.6, 14.9, 17.6, 0.8), (31.0, 2.5, 14.9, 16.4, 0.5)])
    for side in (-1, 1):
        s.window_row(side * 9.06, 13.5, -24.0, 32.0, side, skip=5)
    # Flush launcher hatches and large escape capsules on the deck.
    for x, y, z in LAYOUT["missiles"] if not far else ():
        s.box("Launcher", (x, y + 0.07, z), (10.0, 0.14, 11.0), "dark")
        if s.lod != "LOD2":
            for dx in (-2.4, 2.4):
                for dz in (-3.4, 0.0, 3.4):
                    s.box("Cell", (x + dx, y + 0.18, z + dz), (3.4, 0.12, 2.6), "accent" if dz == 0.0 else "second")
    for x in (-14.0, 14.0):
        for z in (-30.0, 30.0) if not far else ():
            s.box("CapsuleBay", (x, TOP + 0.07, z), (5.6, 0.14, 9.0), "dark")
    if not far:
        s.rcs((24.6, -2.0, -88.0), (25.2, -7.0, 76.0), 2.2)
        for side in (-1, 1):
            # Window rows on the prongs follow their flare.
            for y in (-4.0, -1.0, 2.0):
                z = -96.0
                while z <= -73.0:
                    if abs(z + 88.0) > 3.0:
                        half = 8.0 + 2.0 * max(0.0, z + 98.0) / 27.5
                        s.window(side * (15.0 + half + 0.06), y, z, side)
                    z += 1.7
            s.box("DeckLine", (side * 17.8, TOP + 0.05, 0.0), (0.7, 0.1, 138.0), "accent")
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 3.0, 17.4, 29.0), (side * 4.0, 25.0, 34.0), 0.3)
            s.between("Conduit", (side * 8.0, 12.6, 46.0), (side * 8.0, 12.6, 100.0), 0.6)
            for z in (76.0, 82.0, 88.0, 94.0):
                s.box("Radiator", (side * 14.0, TOP + 0.3, z), (7.0, 0.6, 3.0), "dark")
            for z in (-64.0, -48.0, 48.0, 64.0):
                s.box("DeckPlate", (side * 11.0, TOP + 0.1, z), (6.0, 0.2, 10.0), "second")
    boxes = [((0, -10.1, 0), (50, 5.8, 141)), ((0, 9.1, 0), (50, 5.8, 141)),
             ((-15, -1, -91.5), (18, 19, 42)), ((15, -1, -91.5), (18, 19, 42)), ((0, -1, -78), (11, 19, 16)),
             ((0, -1, 88), (42, 24, 35)), ((-30.5, -4, 96), (9, 9, 33)), ((30.5, -4, 96), (9, 9, 33))]
    for side, z in BAYS:  # the closed flank behind each bay
        boxes.append(((-side * 19.6, -0.5, z), (10.8, 13.4, 33)))
    for z in (-36.0, 0.0, 36.0):
        boxes.append(((0, -0.5, z), (50, 13.4, 3)))
    s.collision(boxes)
