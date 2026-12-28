"""Rohstoffbörse (docs/station-design.md §7): a trading house with two stacked
bay decks, the Kontor above them and a large price board on top, open ore silos
on the -X wing, upright gas tanks on the +X wing, a container yard below each
wing and the weighbridge behind the core.  It only buys, stores and resells."""
import math

from stations import common

ACCENT = "#8A6247"
ORANGE = "#E07B24"

FACE = -34.0
SILO_X = (66.0, 90.0, 114.0)
SILO_Z, SILO_R = -12.0, 10.5
ARM_Y, ARM_Z = 20.0, 10.0
YARD_Y = -46.0

LAYOUT = {
    "decks": [(0.0, -9.0, FACE), (0.0, 9.0, FACE)],
    "arms": [{"x0": sx * 50.0, "x1": sx * 220.0, "y": sy * ARM_Y, "z": ARM_Z}
             for sx in (-1.0, 1.0) for sy in (-1.0, 1.0)],
    "turrets": [("S", sx * 132.0, 0.3, -11.0) for sx in (-1.0, 1.0)]
               + [("S", sx * 83.0, -54.0, 0.0) for sx in (-1.0, 1.0)]
               + [("M", sx * 45.0, 17.3, -24.0) for sx in (-1.0, 1.0)],
    # The second slot (a filled one) lies on the weighbridge.
    "containers": [(-62.0, YARD_Y, -14.0, 0.0), (0.0, 1.0, 31.0, 0.0)]
                  + [(sx * x, YARD_Y, z, 0.0) for sx in (-1.0, 1.0) for x in (62.0, 76.0, 90.0, 104.0)
                     for z in (-14.0, 14.0) if (sx, x, z) != (-1.0, 62.0, -14.0)],
    "projectors": [(14.0, -45.0, 0.0, (1, 0, 0)), (-14.0, -45.0, 0.0, (-1, 0, 0)),
                   (122.0, -4.0, -11.0, (0, -1, 0)), (-122.0, -4.0, -11.0, (0, -1, 0)),
                   (0.0, 22.0, 31.0, (0, -1, 0))],
    "hull": [((-24.0, 17.0, -18.0), (24.0, 42.0, 12.0)),
             ((-42.0, 50.0, -9.0), (42.0, 82.0, -3.0)),
             ((-14.0, -56.0, -24.0), (14.0, -17.0, 8.0)),
             ((-138.0, -4.0, -24.0), (-52.0, 0.0, 2.0)),
             ((52.0, -4.0, -24.0), (138.0, 0.0, 2.0)),
             ((-125.0, 0.0, -23.0), (-55.0, 38.0, -1.0)),
             ((56.0, 0.0, -22.0), (124.0, 36.0, -2.0)),
             ((-112.0, -54.0, -28.0), (-54.0, -39.0, 28.0)),
             ((54.0, -54.0, -28.0), (112.0, -39.0, 28.0)),
             ((-24.0, -8.0, 12.0), (24.0, -4.8, 50.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    s.paint["orange"] = ORANGE
    detail, fine = s.lod == "LOD0", s.lod != "LOD2"
    core(s, detail, fine)
    price_board(s, detail, fine)
    wings(s, detail, fine)
    for index, x in enumerate(SILO_X):
        silo(s, -x, (27.0, 33.0, 20.0)[index])
        gas_tank(s, x, index)
    ore_loader(s, detail, fine)
    gas_pipes(s, detail, fine)
    yards(s, detail, fine)
    weighbridge(s, detail, fine)


def core(s, detail, fine):
    # Back of the decks, arm roots and the keel down to the container yards.
    s.box("Spine", (0.0, 0.0, 8.9), (60.0, 34.0, 6.2), "hull")
    for side in (-1.0, 1.0):
        s.box("ArmRoot", (side * 47.0, 0.0, 10.2), (14.0, 52.0, 11.6), "second")
        s.box("ArmRootBand", (side * 47.0, 0.0, 16.1), (12.0, 2.0, 0.4), "orange")
        s.box("DeckBand", (side * 52.15, 0.0, -14.0), (0.3, 3.0, 40.0), "orange")
    s.box("Keel", (0.0, -34.0, -8.0), (24.0, 36.0, 32.0), "second")
    s.box("KeelBand", (0.0, -28.0, -8.0), (24.6, 2.4, 32.6), "accent")
    s.cyl("KeelFoot", (0.0, -54.0, -8.0), 9.0, 4.4, "dark", axis="Y", segments=8, radius_top=12.0)
    s.cyl("KeelGlow", (0.0, -56.3, -8.0), 6.0, 0.4, "engine", axis="Y", segments=8)
    # Kontor: the trading office with its lit floors and a glazed control level.
    s.box("Kontor", (0.0, 28.0, -3.0), (48.0, 22.2, 30.0), "hull")
    s.box("KontorBase", (0.0, 18.2, -3.0), (50.0, 2.2, 32.0), "accent")
    s.box("KontorGlass", (0.0, 34.0, -3.0), (49.0, 4.0, 31.0), "canopy")
    s.box("KontorRoof", (0.0, 39.8, -3.0), (52.0, 1.8, 34.0), "second")
    s.box("RoofTrim", (0.0, 39.8, -20.2), (50.0, 0.8, 0.4), "orange")
    if fine:
        for y in (22.5, 27.0):
            for i in range(14):
                if i % 5 != 4:
                    s.box("OfficeWindow", (-19.5 + i * 3.0, y, -18.1), (1.8, 1.4, 0.2), "window")
            for side in (-1, 1):
                s.window_row(side * 24.08, y, -16.0, 10.0, side, skip=5)
                s.window_row(side * 30.08, y - 18.0, 7.0, 11.0, side, skip=9)
    if detail:
        for x in range(-20, 21, 5):
            s.box("Mullion", (x, 34.0, -18.6), (0.4, 4.2, 0.3), "dark")
        for x in (-22.0, 22.0):
            s.between("Antenna", (x, 40.0, 9.0), (x, 56.0, 9.0), 0.35)
            s.box("AntennaLamp", (x, 56.4, 9.0), (1.0, 1.0, 1.0), "engine")


def price_board(s, detail, fine):
    for x in (-18.0, 18.0):
        s.box("BoardMast", (x, 46.0, -6.0), (4.0, 12.0, 4.0), "second")
    s.box("Board", (0.0, 66.0, -6.0), (82.0, 30.0, 4.0), "dark")
    for y in (50.4, 81.6):
        s.box("BoardFrame", (0.0, y, -6.0), (85.0, 2.0, 6.0), "orange")
    for x in (-41.6, 41.6):
        s.box("BoardPost", (x, 66.0, -6.0), (2.4, 29.6, 5.2), "accent")
        s.box("BoardLamp", (x, 83.4, -6.0), (1.6, 1.8, 1.6), "engine")
    wares = ("ore", "canopy", "hull", "warn", "accent")
    lengths = ((5, 3, 4), (4, 4, 2), (6, 2, 5), (3, 5, 3), (5, 4, 4))
    # Both faces; `left` mirrors the columns so each reads from its own side.
    for z, left in ((-8.15, 1.0), (-3.85, -1.0)):
        for row, ware in enumerate(wares):
            y = 76.0 - row * 5.0
            s.box("WareIcon", (left * 34.0, y, z), (5.0, 3.2, 0.3), ware)
            up = row in (0, 2, 3)
            s.box("Trend", (left * -34.0, y, z), (4.0, 2.6, 0.3), "engine" if up else "orange")
            start = 28.0
            for group, count in enumerate(lengths[row]):
                paint = "orange" if group == 2 else "window"
                # Single glyphs on the front; the back gets plain bars.
                if fine and left > 0:
                    for i in range(count):
                        s.box("Glyph", (left * (start - i * 2.4), y, z), (1.7, 2.6, 0.3), paint)
                else:
                    s.box("Price", (left * (start - (count - 1) * 1.2), y, z), (count * 2.4, 2.6, 0.3), paint)
                start -= (24.0, 19.0, 0.0)[group]


def wings(s, detail, fine):
    for side in (-1.0, 1.0):
        s.box("Girder", (side * 93.0, -2.0, -11.0), (90.0, 4.0, 26.0), "second")
        s.box("GirderStripe", (side * 93.0, -2.0, -24.2), (88.0, 1.4, 0.4), "warn")
        s.box("GirderEnd", (side * 138.4, -2.0, -11.0), (0.8, 4.6, 26.6), "orange")
        for x in (54.5, 111.5):
            s.between("YardPost", (side * x, -52.5, -1.0), (side * x, -3.0, -1.0), 1.4, "dark")
        if fine:
            s.between("YardBrace", (side * 11.0, -22.0, -1.0), (side * 54.5, -42.0, -1.0), 1.2, "dark")
        if detail:
            for x in (60.0, 78.0, 102.0, 124.0, 136.0):
                s.box("GirderLamp", (side * x, -3.2, -24.5), (1.0, 0.8, 0.6), "engine")


def silo(s, x, fill):
    """An open silo of eight wall staves with the ore heap visible from above."""
    height, inner = 36.0, SILO_R - 1.0
    s.cyl("SiloFoot", (x, 1.0, SILO_Z), SILO_R + 0.4, 2.2, "dark", axis="Y", segments=8)
    if s.lod == "LOD2":
        s.cyl("Silo", (x, fill / 2, SILO_Z), SILO_R, fill, "accent", axis="Y", segments=8)
        s.cyl("Ore", (x, fill + 2.0, SILO_Z), inner, 4.0, "ore", axis="Y", segments=8, radius_top=2.0)
        return
    from mathutils import Matrix
    width = 2.0 * inner * math.tan(math.pi / 8.0)
    for i in range(8):
        angle = i * math.pi / 4.0
        turn = Matrix.Rotation(angle, 4, "Y")
        # Local +Z of the stave points away from the silo's axis.
        out = lambda r, y: (x + math.sin(angle) * r, y, SILO_Z + math.cos(angle) * r)
        # The front stave is cut down to the fill level, which shows the ore.
        front = i == 4
        top = fill if front else height
        s.box("Stave", out(inner + 0.5, top / 2 + 1.0), (width, top, 1.0), "accent", rotation=turn)
        s.box("StaveBand", out(inner + 1.2, 9.0), (width, 1.8, 0.5), "hull", rotation=turn)
        s.box("Sill", out(inner + 0.55, top + 1.5), (width - 0.2, 1.0, 1.5), "orange", rotation=turn)
        corner = angle + math.pi / 8.0
        r = inner / math.cos(math.pi / 8.0) + 0.6
        cx, cz = x + math.sin(corner) * r, SILO_Z + math.cos(corner) * r
        s.between("SiloRib", (cx, 1.0, cz), (cx, height + 2.0, cz), 0.8, "second")
    s.cyl("OreBody", (x, fill / 2 + 1.0, SILO_Z), inner - 0.1, fill, "ore", axis="Y", segments=8)
    s.cyl("OreHeap", (x, fill + 3.5, SILO_Z), inner - 0.6, 5.0, "ore", axis="Y", segments=7, radius_top=1.2)


def gas_tank(s, x, index):
    band = ("canopy", "orange", "accent")[index]
    s.cyl("TankFoot", (x, 2.5, SILO_Z), 7.5, 5.2, "dark", axis="Y", segments=10)
    s.cyl("TankBelly", (x, 7.0, SILO_Z), 6.0, 4.0, "hull", axis="Y", segments=12, radius_top=10.0)
    s.cyl("Tank", (x, 18.0, SILO_Z), 10.0, 18.0, "hull", axis="Y", segments=12)
    s.cyl("TankShoulder", (x, 29.5, SILO_Z), 10.0, 5.0, "hull", axis="Y", segments=12, radius_top=6.5)
    s.cyl("TankDome", (x, 33.5, SILO_Z), 6.5, 3.0, "hull", axis="Y", segments=12, radius_top=2.0)
    for y, thick in ((11.0, 1.6), (21.0, 5.0)):
        s.cyl("TankBand", (x, y, SILO_Z), 10.3, thick, band, axis="Y", segments=12)
    s.cyl("TankValve", (x, 35.8, SILO_Z), 1.8, 2.0, "dark", axis="Y", segments=8)
    if s.lod == "LOD0":
        s.box("TankLamp", (x, 37.3, SILO_Z), (0.9, 1.0, 0.9), "engine")
        s.between("TankLadder", (x, 5.0, SILO_Z - 10.7), (x, 29.0, SILO_Z - 10.7), 0.3)
        s.box("Gauge", (x, 21.0, SILO_Z - 10.35), (1.4, 4.0, 0.3), "window")


def ore_loader(s, detail, fine):
    """A bridge crane over the silos that drops the bought ore in."""
    for x in (-78.0, -102.0):
        s.between("CranePost", (x, -1.0, SILO_Z), (x, 45.0, SILO_Z), 0.9, "second")
    for x in (-53.0, -130.0):
        s.between("CranePost", (x, -1.0, SILO_Z), (x, 45.0, SILO_Z), 1.4, "second")
    s.box("CraneRail", (-91.5, 45.6, SILO_Z), (80.0, 2.0, 4.0), "warn")
    s.box("Trolley", (-90.0, 43.4, SILO_Z), (8.0, 3.0, 7.0), "orange")
    s.between("Chute", (-90.0, 42.0, SILO_Z), (-90.0, 39.0, SILO_Z), 1.8, "dark")
    if detail:
        s.box("TrolleyCab", (-90.0, 43.4, SILO_Z - 3.7), (4.0, 1.8, 0.5), "window")


def gas_pipes(s, detail, fine):
    s.between("Manifold", (50.0, 38.6, SILO_Z), (114.0, 38.6, SILO_Z), 1.2, "accent")
    for x in SILO_X:
        s.between("Riser", (x, 36.0, SILO_Z), (x, 38.6, SILO_Z), 0.9, "accent")
    s.between("Downpipe", (52.0, 38.6, SILO_Z), (52.0, -1.0, SILO_Z), 1.4, "accent")
    if fine:
        for x in (78.0, 102.0):
            s.between("LowPipe", (x, 1.4, SILO_Z - 6.0), (x, 1.4, SILO_Z + 6.0), 1.2, "orange")
        s.between("LowMain", (52.0, 1.4, SILO_Z - 11.0), (114.0, 1.4, SILO_Z - 11.0), 0.9, "second")


def yards(s, detail, fine):
    for side in (-1.0, 1.0):
        for z in (-22.0, 22.0):
            s.box("YardBeam", (side * 61.5, -52.8, z), (101.0, 1.7, 3.0), "second")
        for x in (54.5, 83.0, 111.5):
            s.box("YardCross", (side * x, -52.95, 0.0), (3.0, 1.7, 47.0), "dark")
        s.box("YardSpine", (side * 61.5, -53.1, 0.0), (101.0, 1.7, 3.0), "dark")
        s.box("YardEdge", (side * 112.3, -52.8, 0.0), (0.6, 2.2, 47.0), "warn")
        if fine:
            for z in (-27.0, 27.0):
                s.box("YardLamp", (side * 111.5, -51.4, z - math.copysign(3.6, z)), (1.0, 1.2, 1.0), "engine")


def weighbridge(s, detail, fine):
    s.box("Scale", (0.0, -6.4, 31.0), (48.0, 3.2, 38.4), "second")
    for i in range(12):
        s.box("ScaleStripe", (-22.0 + i * 4.0, -6.4, 50.3), (4.0, 1.6, 0.3), "warn" if i % 2 == 0 else "dark")
    s.box("ScaleNeck", (0.0, -10.0, 10.0), (18.0, 6.0, 6.0), "dark")
    for x in (-18.0, 18.0):
        s.between("ScaleStrut", (x * 0.6, -26.0, 7.0), (x, -7.0, 44.0), 1.4, "dark")
        s.box("GantryLeg", (x * 1.1, 9.0, 31.0), (3.0, 28.0, 5.0), "hull")
        s.box("GantryFoot", (x * 1.1, -3.6, 31.0), (4.0, 2.6, 8.0), "orange")
    s.box("GantryBeam", (0.0, 24.0, 31.0), (46.0, 4.0, 6.0), "accent")
    # The dial of the scale, readable from behind.
    s.cyl("DialRim", (0.0, 31.5, 31.0), 7.0, 2.0, "orange", segments=12)
    s.cyl("DialFace", (0.0, 31.5, 32.2), 5.6, 0.6, "window", segments=12)
    s.between("Needle", (0.0, 31.5, 32.7), (3.0, 34.8, 32.7), 0.45)
    for x in (-4.0, 4.0) if fine else ():
        for z in (24.0, 38.0):
            s.between("Sling", (x * 0.6, 22.0, 31.0), (x, 7.4, z), 0.25, "warn")
    if fine:
        s.box("WeighHut", (-16.0, -1.6, 45.0), (9.0, 6.6, 8.0), "hull")
        s.box("WeighGlass", (-16.0, -0.4, 45.0), (9.4, 2.0, 8.4), "canopy")
