"""Zitadelle (docs/station-design.md §8): unmanned fortress platform with an
armoured core, two bays in front, four diagonal booms carrying the medium
turrets, heavy turrets above and below and a maintenance deck aft."""
import math

from stations import common

ACCENT = "#3A5A8C"

FACE = -62.0
# Centre of the four boom drums, the same in |x| and |z|.
DRUM = 82.0
CORNERS = [(sx, sz) for sx in (-1, 1) for sz in (-1, 1)]

LAYOUT = {
    "decks": [(0.0, 0.0, FACE)],
    "turrets": (
        [("M", sx * DRUM, 23.8, sz * DRUM) for sx, sz in CORNERS]
        + [("L", 0.0, up * 36.0, 6.0) for up in (1, -1)]
        + [("S", sx * 58.0, up * 12.0, 0.0) for sx in (-1, 1) for up in (1, -1)]
    ),
    "containers": [(x, -6.0, 62.0, 0) for x in (-21.0, -7.0, 7.0, 21.0)],
    "projectors": [(sx * 22.0, 10.0, 39.9, (0, 0, 1)) for sx in (-1, 1)],
    "hull": (
        [((-44.0, -26.0, -22.0), (44.0, 26.0, 40.0)),
         ((-60.0, 8.0, -64.0), (60.0, 19.0, -22.0)),
         ((-60.0, -19.0, -64.0), (60.0, -8.0, -22.0)),
         ((-60.0, -8.0, -62.0), (-52.0, 8.0, -22.0)),
         ((52.0, -8.0, -62.0), (60.0, 8.0, -22.0)),
         ((-66.0, -12.0, -9.0), (-44.0, 12.0, 9.0)),
         ((44.0, -12.0, -9.0), (66.0, 12.0, 9.0)),
         ((-12.0, 26.0, -6.0), (12.0, 36.0, 18.0)),
         ((-12.0, -36.0, -6.0), (12.0, -26.0, 18.0)),
         ((-32.0, -16.0, 40.0), (32.0, -11.0, 84.0))]
        + [((sx * DRUM - 12.0, 1.0, sz * DRUM - 12.0), (sx * DRUM + 12.0, 24.0, sz * DRUM + 12.0))
           for sx, sz in CORNERS]
    ),
}


def build(s):
    common.assemble(s, LAYOUT, body)


def booms(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    half = math.sqrt(0.5)
    for sx, sz in CORNERS:
        x, z = sx * DRUM, sz * DRUM
        inner, outer = 26.0, DRUM - 4.0
        # Planform of the tapering boom: half width 9 at the core, 6 at the drum.
        points = [(sx * (r + side * half * w), sz * (r - side * half * w))
                  for r, w, side in ((inner, 9.0, 1), (inner, 9.0, -1), (outer, 6.5, -1), (outer, 6.5, 1))]
        if sx * sz < 0:
            points.reverse()
        s.plate("Boom", points, 15.0, 9.0 + 0.1 * sz, "hull")
        s.between("BoomSpine", (sx * 34.0, 19.6, sz * 34.0), (sx * (DRUM - 9.0), 19.6, sz * (DRUM - 9.0)),
                  2.0, "accent")
        s.between("BoomBrace", (sx * 45.0, -15.0, sz * 26.0), (sx * (DRUM - 5.0), 7.0, sz * (DRUM - 5.0)),
                  2.4, "second")
        s.cyl("Drum", (x, 14.75, z), 12.0, 17.5, "second", axis="Y", segments=8)
        s.cyl("DrumBelt", (x, 18.0, z), 12.5, 3.0, "accent", axis="Y", segments=8)
        s.cyl("DrumKeel", (x, 4.0, z), 7.0, 4.6, "dark", axis="Y", segments=8)
        s.cyl("DrumThruster", (x, 1.5, z), 4.0, 1.0, "engine", axis="Y", segments=8)
        if fine:
            # Hazard blocks around the foot of the drum.
            for i in range(8):
                angle = (i + 0.5) * math.pi / 4.0
                s.box("Hazard", (x + math.cos(angle) * 11.4, 8.0, z + math.sin(angle) * 11.4),
                      (2.6, 2.6, 2.6), "warn" if i % 2 == 0 else "dark")
        if detail:
            # Armour clamps across the boom.
            for r in (50.0, 58.0, 66.0):
                s.between("BoomRib", (sx * (r - 5.6), 14.9, sz * (r + 5.6)), (sx * (r + 5.6), 14.9, sz * (r - 5.6)),
                          1.4, "dark")
            s.box("DrumLamp", (x + sx * 9.2, 21.4, z + sz * 9.2), (1.4, 1.4, 1.4), "engine")


def heavy_towers(s):
    fine = s.lod != "LOD2"
    for up in (1, -1):
        low, high = (25.0, 36.0) if up > 0 else (-36.0, -25.0)
        bottom, top = (15.0, 11.0) if up > 0 else (11.0, 15.0)
        s.cyl("Barbette", (0.0, (low + high) / 2, 6.0), bottom, high - low, "second", axis="Y", segments=8,
              radius_top=top)
        s.cyl("BarbetteBelt", (0.0, up * 29.0, 6.0), 14.6, 2.4, "accent", axis="Y", segments=8)
        s.cyl("BarbetteLip", (0.0, up * 34.8, 6.0), 11.8, 1.2, "dark", axis="Y", segments=8)
        if fine:
            for side in (-1, 1):
                for z in (-10.0, 22.0):
                    s.between("Buttress", (side * 17.0, up * 25.0, z), (side * 8.0, up * 33.0, 6.0 + (z - 6.0) * 0.4),
                              1.8, "dark")


def maintenance_deck(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    s.box("WorkDeck", (0.0, -13.7, 60.0), (64.0, 4.0, 46.0), "second")
    s.box("WorkKeel", (0.0, -19.0, 46.0), (30.0, 7.0, 16.0), "dark")
    for side in (-1, 1):
        s.between("DeckBrace", (side * 24.0, -20.0, 38.0), (side * 28.0, -14.5, 78.0), 1.8, "dark")
        # Gantry crane over the four container slots.
        s.box("GantryPost", (side * 30.0, -1.5, 76.0), (3.0, 21.0, 3.0), "hull")
        for i in range(7):
            s.box("DeckEdge", (side * 32.05, -13.0, 40.5 + i * 6.4), (0.4, 1.6, 6.4),
                  "warn" if i % 2 == 0 else "dark")
    s.box("GantryBeam", (0.0, 10.0, 76.0), (66.0, 3.0, 4.0), "accent")
    s.box("GantryTrolley", (7.0, 7.9, 76.0), (6.0, 2.0, 5.4), "warn")
    if fine:
        s.between("GantryCable", (7.0, 7.5, 76.0), (7.0, 3.0, 72.0), 0.3)
        s.box("GantryGrab", (7.0, 2.6, 72.0), (4.0, 1.0, 4.0), "dark")
        for i in range(10):
            s.box("SternStripe", (-28.8 + i * 6.4, -13.0, 83.05), (6.4, 1.6, 0.4), "warn" if i % 2 == 0 else "dark")
    if detail:
        for x in (-30.0, -14.0, 0.0, 14.0, 30.0):
            s.box("DeckLamp", (x, -11.3, 81.0), (1.2, 1.0, 1.2), "engine")


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Armoured core with two belts in fleet colours.
    s.loft("Keep", [(-23.0, 38.0, -22.0, 22.0, 10.0), (-13.0, 44.0, -26.0, 26.0, 13.0),
                    (30.0, 44.0, -26.0, 26.0, 13.0), (40.0, 36.0, -21.0, 21.0, 9.0)], "hull")
    for z in (-8.0, 22.0):
        s.loft("Belt", [(z, 44.5, -26.5, 26.5, 13.2), (z + 6.0, 44.5, -26.5, 26.5, 13.2)], "accent")

    # Gate armour: brow, sill and cheeks around the two bays.
    for up in (1, -1):
        low, high = (7.7, 19.0) if up > 0 else (-19.0, -7.7)
        s.loft("Brow", [(-65.0, 52.0, low + 1.6, high - 1.6, 1.6), (-55.0, 59.0, low, high, 4.0),
                        (-21.0, 53.0, low, high, 4.0)], "second")
        # Warning stripes along the lip.
        for i in range(16):
            s.box("LipStripe", (-45.0 + i * 6.0, up * 13.35, -65.05), (6.0, 2.0, 0.3),
                  "warn" if i % 2 == 0 else "dark")
    for side in (-1, 1):
        s.loft("Cheek", [(-64.0, 3.4, -13.0, 13.0, 2.0, side * 55.0), (-54.0, 4.6, -16.0, 16.0, 2.4, side * 55.8),
                         (-22.0, 4.6, -16.0, 16.0, 2.4, side * 55.8)], "hull")
        s.box("CheekStripe", (side * 55.0, 0.0, -64.1), (2.0, 18.0, 0.3), "accent")
        # Flank sponsons of the light turrets.
        s.box("Sponson", (side * 54.0, 0.0, 0.0), (24.0, 23.4, 16.0), "second")
        s.box("SponsonBelt", (side * 62.0, 0.0, 0.0), (3.0, 24.0, 16.6), "accent")
        if fine:
            for dz in (-13.0, 13.0):
                s.between("SponsonBrace", (side * 43.0, 0.0, dz * 1.3), (side * 60.0, 0.0, dz * 0.4), 2.0, "dark")

    booms(s)
    heavy_towers(s)
    maintenance_deck(s)

    # Emitter hoods over the tractor projectors.
    for side in (-1, 1):
        s.box("ProjectorHood", (side * 22.0, 13.8, 41.0), (8.0, 1.4, 4.0), "accent")

    # Armour slabs and the sensor mast aft of the heavy barbette.
    for up in (1, -1):
        for side in (-1, 1):
            s.box("Slab", (side * 24.0, up * 26.6, 7.0), (12.0, 2.0, 26.0), "second")
        s.box("MastFoot", (0.0, up * 27.5, 30.0), (12.0, 4.0, 10.0), "dark")
        s.cyl("Mast", (0.0, up * 35.0, 31.0), 1.3, 13.0, "dark", axis="Y", segments=6)
        s.box("MastLamp", (0.0, up * 42.0, 31.0), (2.0, 1.6, 2.0), "engine")
        if fine:
            s.box("Array", (0.0, up * 38.0, 31.0), (14.0, 2.4, 1.0), "accent")

    if not fine:
        return
    # Sensor eyes instead of windows: the platform is unmanned.
    for side in (-1, 1):
        for y in (13.4, -13.4):
            s.cyl("Eye", (side * 52.5, y, -64.2), 3.0, 2.4, "dark", segments=8)
            s.cyl("EyeGlow", (side * 52.5, y, -65.6), 1.5, 0.5, "engine", segments=8)
        for z in (-6.0, 6.0, 18.0):
            s.box("FlankVent", (side * 44.2, -7.0, z + 2.0), (0.6, 8.0, 6.0), "dark")
    for x in (-10.0, 0.0, 10.0):
        s.box("SternDoor", (x, 4.0, 40.1), (8.0, 14.0, 0.5), "dark")
        s.box("SternFrame", (x, 11.8, 40.2), (8.6, 1.0, 0.7), "warn")
    if not detail:
        return
    for up in (1, -1):
        for side in (-1, 1):
            for z in (-1.0, 7.0, 15.0):
                s.box("SlabVent", (side * 24.0, up * 27.8, z), (8.0, 0.6, 4.0), "dark")
            for x in (16.0, 34.0):
                s.box("BrowPlate", (side * x, up * 19.2, -40.0), (13.0, 1.2, 26.0), "hull")
            s.between("Antenna", (side * 4.0, up * 29.0, 33.0), (side * 7.0, up * 41.0, 35.0), 0.25)
            s.between("Conduit", (side * 36.0, up * 24.0, -12.0), (side * 36.0, up * 24.0, 21.0), 1.0, "dark")
    s.hatch(-12.0, 26.1, -12.0, 2.4)
    s.hatch(12.0, 26.1, -12.0, 2.4)
