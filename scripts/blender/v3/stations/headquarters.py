"""Headquarters (docs/station-design.md, station J): a three-tier tower of dark
blue and gold above three bay decks, two honour berths, a customs yard below."""
from stations import common

ACCENT = "#24407A"

LAYOUT = {
    "decks": [(0.0, y, -50.0) for y in (-16.0, 0.0, 16.0)],
    # Honour berths to both sides.
    "arms": [{"x0": 30.0, "x1": 200.0, "y": 0.0, "z": 0.0},
             {"x0": -30.0, "x1": -200.0, "y": 0.0, "z": 0.0}],
    "turrets": [("S", sx * 10.0, 150.0, sz * 10.0) for sx in (-1, 1) for sz in (-1, 1)]
    + [("S", sx * 34.0, 60.0, sz * 20.0) for sx in (-1, 1) for sz in (-1, 1)]
    + [("M", sx * 26.0, 100.0, sz * 18.0) for sx in (-1, 1) for sz in (-1, 1)]
    + [("L", sx * 70.0, -30.0, 0.0) for sx in (-1, 1)],
    # Customs yard under the decks.
    "containers": [(x, -39.0, z, 0.0) for x in (-46.0, -32.0, -18.0, 18.0, 32.0, 46.0) for z in (-14.0, 14.0)],
    "projectors": [(-20.0, -24.0, -16.0, (0.0, -1.0, 0.0)), (20.0, -24.0, -16.0, (0.0, -1.0, 0.0)),
                   (-28.0, -47.4, -30.0, (0.0, 0.0, -1.0)), (28.0, -47.4, -30.0, (0.0, 0.0, -1.0))],
    "hull": [((-34.0, -24.0, -10.0), (34.0, 24.0, 28.0)),
             ((-52.0, 24.0, -28.0), (52.0, 60.0, 28.0)),
             ((-35.0, 60.0, -24.0), (35.0, 100.0, 24.0)),
             ((-20.0, 100.0, -17.0), (20.0, 150.0, 17.0)),
             ((-54.0, -50.0, -30.0), (54.0, -44.5, 30.0)),
             ((-80.0, -30.0, -12.0), (-34.0, -24.0, 12.0)),
             ((34.0, -30.0, -12.0), (80.0, -24.0, 12.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def chamfered(s, name, hx, hz, chamfer, y0, y1, paint):
    """An upright eight-sided slab (+Z before +X gives outward faces)."""
    points = [(-hx, -hz + chamfer), (-hx, hz - chamfer), (-hx + chamfer, hz), (hx - chamfer, hz),
              (hx, hz - chamfer), (hx, -hz + chamfer), (hx - chamfer, -hz), (-hx + chamfer, -hz)]
    s.plate(name, points, (y0 + y1) / 2, y1 - y0, paint)


def tier(s, hx, hz, chamfer, y0, y1, bands):
    """One storey block with continuous window bands and gold edge."""
    chamfered(s, "Tier", hx, hz, chamfer, y0, y1, "accent")
    for y in bands:
        chamfered(s, "WindowBand", hx + 0.2, hz + 0.2, chamfer, y, y + 1.3, "window")
        if s.lod != "LOD2":
            chamfered(s, "BandSill", hx + 0.5, hz + 0.5, chamfer, y - 0.5, y, "second")
    chamfered(s, "GoldBand", hx + 0.6, hz + 0.6, chamfer, y1 - 3.2, y1 - 1.8, "warn")


def crest(s, y, z):
    """Faction crest on the front face: gold shield ring with a star."""
    s.cyl("CrestRing", (0.0, y, z - 0.3), 9.0, 0.6, "warn", axis="Z", segments=12)
    s.cyl("CrestField", (0.0, y, z - 0.7), 7.4, 0.3, "accent", axis="Z", segments=12)
    s.box("CrestStar", (0.0, y, z - 1.0), (12.0, 1.4, 0.3), "warn")
    s.box("CrestStar", (0.0, y, z - 1.05), (1.4, 12.0, 0.3), "warn")
    for side in (-1, 1):
        s.between("CrestRay", (-4.0, y - side * 4.0, z - 1.0), (4.0, y + side * 4.0, z - 1.0), 0.6, "warn")
    if s.lod != "LOD2":
        for side in (-1, 1):
            for i, width in enumerate((11.0, 9.0, 7.0)):
                s.box("CrestWing", (side * (10.0 + width / 2), y + 3.0 - i * 3.0, z - 0.3), (width, 1.6, 0.6), "warn")


def body(s):
    fine = s.lod != "LOD2"
    detail = s.lod == "LOD0"
    # Core behind the decks, narrow enough to leave the honour berths free.
    s.box("Core", (0.0, 0.0, 9.0), (68.0, 48.0, 38.0), "hull")
    for y in (-8.0, 8.0):
        s.box("CoreStripe", (0.0, y * 2.6, 9.0), (68.6, 1.2, 38.6), "warn")
        if fine:
            for side in (-1, 1):
                s.window_row(side * 34.06, y, 10.0, 26.0, side, skip=5)
            s.box("CoreBackWindows", (0.0, y, 28.1), (52.0, 1.1, 0.2), "window")

    # The three tiers: offices, ministries, council.
    tier(s, 52.0, 28.0, 8.0, 24.0, 60.0, (30.0, 38.0, 46.0))
    tier(s, 35.0, 24.0, 14.0, 60.0, 97.0, (67.0, 75.0, 83.0))
    chamfered(s, "Cornice", 35.0, 26.0, 8.0, 97.0, 99.7, "hull")
    tier(s, 20.0, 13.0, 6.0, 99.7, 147.0, (108.0, 116.0, 124.0, 132.0))
    chamfered(s, "Crown", 20.0, 17.0, 5.0, 147.0, 149.7, "hull")

    # Buttresses give the tower its stepped outline.
    for sx in (-1, 1):
        for sz in (-1, 1):
            s.between("Buttress", (sx * 19.0, 128.0, sz * 9.0), (sx * 29.0, 99.0, sz * 9.0), 1.6, "warn")
            s.between("Buttress", (sx * 34.0, 84.0, sz * 8.0), (sx * 46.0, 60.0, sz * 8.0), 2.0, "warn")
    for side in (-1, 1):
        s.box("Pilaster", (side * 20.4, 123.0, 0.0), (1.2, 47.0, 5.0), "hull")
        s.box("Pilaster", (side * 35.4, 78.5, 0.0), (1.4, 37.0, 8.0), "hull")
        s.box("Pilaster", (side * 52.4, 42.0, 0.0), (1.4, 36.0, 12.0), "hull")

    # Spire and beacon.
    s.cyl("SpireBase", (0.0, 153.0, 0.0), 4.0, 7.0, "warn", axis="Y", segments=8, radius_top=1.8)
    s.cyl("Spire", (0.0, 165.0, 0.0), 1.4, 18.0, "hull", axis="Y", segments=8, radius_top=0.4)
    s.box("Beacon", (0.0, 175.0, 0.0), (2.2, 2.2, 2.2), "engine")
    if fine:
        for y, width in ((159.0, 11.0), (165.0, 7.0)):
            s.box("Yard", (0.0, y, 0.0), (width, 0.5, 0.5), "warn")
            s.box("Yard", (0.0, y + 0.1, 0.0), (0.5, 0.5, width), "warn")

    # Jumpgate control: a dome on the front of the middle tier, over the offices.
    s.cyl("GateDrum", (0.0, 61.5, -25.0), 9.0, 3.0, "second", axis="Y", segments=12)
    s.cyl("GateGlass", (0.0, 65.0, -25.0), 8.0, 4.0, "canopy", axis="Y", segments=12, radius_top=6.5)
    s.cyl("GateDome", (0.0, 69.0, -25.0), 6.5, 4.0, "warn", axis="Y", segments=12, radius_top=1.5)
    s.between("GateMast", (0.0, 70.0, -25.0), (0.0, 79.0, -25.0), 0.4, "dark")
    s.box("GateLamp", (0.0, 79.5, -25.0), (1.4, 1.4, 1.4), "engine")

    crest(s, 46.0, -28.6)

    # Honour berths: gold arches, light rails and pennants along both arms.
    for sign in (-1.0, 1.0):
        for x in (62.0, 118.0, 174.0):
            for y in (-8.4, 8.4):
                s.box("Arch", (sign * x, y, -0.5), (2.4, 1.4, 13.0), "warn")
            s.box("Arch", (sign * x, 0.0, -6.6), (2.4, 18.2, 1.4), "warn")
            s.box("ArchLamp", (sign * x, 9.6, -0.5), (1.4, 1.0, 1.4), "engine")
        for z in (-2.6, 2.6):
            s.box("HonourRail", (sign * 120.0, 5.6, z), (160.0, 0.35, 0.5), "engine")
        # Pennant mast at the tip.
        s.box("TipMast", (sign * 205.0, 0.0, -2.0), (2.0, 36.0, 2.0), "warn")
        for y in (-18.5, 18.5):
            s.box("TipLamp", (sign * 205.0, y, -2.0), (2.6, 1.6, 2.6), "engine")
        s.box("Pennant", (sign * 205.0, 12.0, -6.0), (0.5, 9.0, 6.4), "accent")
        if detail:
            s.box("PennantStripe", (sign * 205.0, 12.0, -6.0), (0.8, 1.2, 6.6), "warn")

    # Bay block: blue flank panels and a roof terrace in front of the tower.
    for side in (-1, 1):
        s.box("FlankPanel", (side * 52.15, 0.0, -30.0), (0.3, 42.0, 34.0), "accent")
        for y in (-19.0, 19.0):
            s.box("FlankTrim", (side * 52.4, y, -30.0), (0.3, 1.4, 36.0), "warn")
        if fine:
            for y in (-13.0, -5.0, 3.0, 11.0):
                s.window_row(side * 52.36, y, -44.0, -16.0, side, skip=5)
    s.box("Terrace", (0.0, 24.3, -39.0), (100.0, 0.6, 20.0), "accent")
    s.box("Carpet", (0.0, 24.7, -39.0), (8.0, 0.3, 20.4), "warn")
    if fine:
        for x in (-44.0, -30.0, -16.0, 16.0, 30.0, 44.0):
            s.between("LampPost", (x, 24.5, -46.0), (x, 29.0, -46.0), 0.35, "warn")
            s.box("LampGlobe", (x, 29.5, -46.0), (1.2, 1.2, 1.2), "window")

    # Wings under the decks carry the heavy turrets.
    for side in (-1, 1):
        s.box("Wing", (side * 56.0, -26.4, 0.0), (52.0, 5.0, 16.0), "second")
        s.cyl("GunBase", (side * 70.0, -26.3, 0.0), 10.5, 6.6, "accent", axis="Y", segments=8)
        s.between("WingBrace", (side * 50.0, -25.0, -4.0), (side * 33.0, -15.0, -4.0), 1.6, "hull")
        if fine:
            s.box("WingStripe", (side * 56.0, -26.4, 0.0), (52.4, 1.0, 16.4), "warn")

    # Customs yard: platform on a keel column.
    s.cyl("Keel", (0.0, -34.0, 0.0), 5.5, 22.0, "hull", axis="Y", segments=8)
    for y in (-28.0, -38.0):
        s.cyl("KeelBand", (0.0, y, 0.0), 6.2, 1.6, "warn", axis="Y", segments=8)
    s.box("Yard", (0.0, -47.35, 0.0), (108.0, 5.3, 60.0), "second")
    s.box("YardTrim", (0.0, -48.0, 0.0), (108.6, 1.2, 60.6), "warn")
    if fine:
        for side in (-1, 1):
            for z in (-27.0, 0.0, 27.0):
                s.box("YardLamp", (side * 53.0, -43.9, z), (1.0, 1.8, 1.0), "window")
        # Customs office on the back edge of the yard.
        s.box("CustomsOffice", (0.0, -42.0, 29.0), (20.0, 6.0, 5.0), "accent")
        s.box("CustomsGlass", (0.0, -41.0, 29.0), (20.4, 1.6, 5.4), "window")

    if detail:
        # Honour guard lamps, roof boxes and dishes.
        for i in range(15):
            x = 48.0 + i * 10.0
            for sign in (-1, 1):
                s.box("BerthDot", (sign * x, -5.7, 4.0), (1.0, 0.5, 1.0), "warn")
        for side in (-1, 1):
            for z in (-6.0, 6.0):
                s.box("RoofBox", (side * 46.0, 61.0, z), (7.0, 2.2, 7.0), "second")
            s.between("DishPost", (side * 46.0, 60.0, 0.0), (side * 46.0, 68.0, 0.0), 0.5, "dark")
            s.cyl("Dish", (side * 46.0, 68.0, -0.8), 3.4, 0.7, "hull", radius_top=1.6, segments=8)
        for x in (-44.0, -30.0, -16.0, 16.0, 30.0, 44.0):
            s.box("Mullion", (x, 41.0, -28.55), (1.0, 33.0, 0.6), "hull")
        for x in (-12.0, -4.0, 4.0, 12.0):
            s.box("CouncilFin", (x, 123.0, -13.6), (1.0, 47.0, 1.2), "warn")
