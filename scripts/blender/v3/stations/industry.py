"""Industriewerk (F, docs/station-design.md): a row of four saw-toothed works
halls above two bay decks, the rightmost one the weapon hall with its test
stand, and the armoured ammunition bunker set off behind them on a long belt."""
from stations import common

ACCENT = "#7B5EA7"

HALLS = (-60.0, -20.0, 20.0, 60.0)
WEAPON_HALL = 60.0  # seen from behind the rightmost one

LAYOUT = {
    "decks": [(0.0, -20.0, -40.0), (0.0, -4.0, -40.0)],
    # The berths lie behind the arms (+Z), so the arms start outboard of the halls.
    "arms": [{"x0": 74.0, "x1": 244.0, "y": 0.0, "z": 0.0},
             {"x0": -74.0, "x1": -244.0, "y": 0.0, "z": 0.0}],
    "turrets": [("S", -60.0, 20.0, 0.0), ("S", -20.0, 20.0, 0.0), ("S", 20.0, 20.0, 0.0),
                ("S", 60.0, 20.0, 0.0), ("S", -10.0, 25.0, 170.0), ("S", 10.0, 25.0, 170.0),
                ("M", -24.0, 0.0, 170.0), ("M", 24.0, 0.0, 170.0)],
    # Stock yard under the belt, between the halls and the bunker.
    "containers": [(x, -2.0, z, 0) for z in (62.0, 96.0) for x in (-28.0, -14.0, 14.0, 28.0)],
    "projectors": [(-30.0, 12.0, 30.0, (0, 0, 1)), (30.0, 12.0, 30.0, (0, 0, 1)),
                   (-23.0, -4.0, 145.0, (0, 0, -1)), (23.0, -4.0, 145.0, (0, 0, -1))],
    "hull": [((-80.0, 4.0, -30.0), (80.0, 29.0, 30.0)),
             ((-50.0, -26.0, 0.0), (50.0, 4.0, 30.0)),
             ((-40.0, -16.0, 30.0), (40.0, -8.0, 145.0)),
             ((-6.0, -8.0, 30.0), (6.0, 13.0, 145.0)),
             ((-37.0, 20.0, 124.0), (37.0, 24.0, 128.0)),
             ((-79.0, 1.0, 30.0), (-44.0, 23.0, 84.0)),
             ((44.0, 1.0, 30.0), (78.0, 19.0, 84.0)),
             ((-30.0, -20.0, 145.0), (30.0, 0.0, 195.0)),
             ((-16.0, 0.0, 150.0), (16.0, 25.0, 190.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def halls(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("Plinth", (0.0, 4.1, 0.0), (159.4, 0.8, 61.6), "dark")
    for x in HALLS:
        weapons = x == WEAPON_HALL
        s.box("Hall", (x, 12.1, 0.0), (38.6, 15.4, 60.0), "hull")
        s.box("RoofSlab", (x, 19.7, 0.0), (39.2, 0.5, 60.6), "second")
        # Saw teeth: glazed upright face towards the bays, slope falling aft.
        # The strip amidships stays flat for the turret.
        for z0, z1 in ((-29.6, -19.0), (-19.0, -8.0), (8.0, 19.0), (19.0, 29.6)):
            s.loft("Tooth", [(z0, 18.5, 19.8, 28.8, 0.05, x), (z1, 18.5, 19.8, 20.3, 0.05, x)],
                   "accent" if weapons else "second")
            s.box("Glazing", (x, 24.4, z0 - 0.04), (34.6, 6.6, 0.12), "dark")
            if fine:
                for i in range(6):
                    s.box("Skylight", (x - 14.0 + i * 5.6, 23.8, z0 - 0.14), (3.8, 3.0, 0.1), "window")
            else:
                s.box("Skylight", (x, 23.8, z0 - 0.14), (31.8, 3.0, 0.1), "window")
        # Front: a roller door on the ledge above the upper deck.
        width = 24.0 if weapons else 18.0
        s.box("HallDoor", (x, 10.6, -30.1), (width, 11.6, 0.3), "dark")
        s.box("DoorHead", (x, 17.0, -30.3), (width + 2.4, 1.2, 0.8), "warn" if weapons else "accent")
        if fine:
            for side in (-1, 1):
                s.box("DoorPost", (x + side * (width / 2 + 0.6), 10.6, -30.3), (1.0, 11.8, 0.6),
                      "warn" if weapons else "accent")
        if detail:
            for i in range(5):
                s.box("DoorSlat", (x, 6.4 + i * 2.1, -30.3), (width - 0.6, 0.3, 0.2), "second")
            for side in (-1, 1):
                for i in range(3):
                    s.box("HallWindow", (x + side * (14.0 + i * 1.9), 13.0, -30.06), (1.2, 1.6, 0.16), "window")
            for i in range(9):
                if weapons and i in (2, 6):
                    continue
                s.box("RearWindow", (x - 14.0 + i * 3.5, 16.2, 30.08), (1.8, 1.4, 0.16), "window")
    # Pilasters between the halls.
    for x in (-40.0, 0.0, 40.0):
        s.box("Pilaster", (x, 13.0, 0.0), (2.4, 17.0, 61.2), "accent")
    for side in (-1, 1):
        for z in (-20.0, 0.0, 20.0):
            s.box("GableWindow", (side * 79.36, 12.0, z), (0.16, 3.0, 10.0), "window")


def works(s):
    """Service block behind the decks, deck fronts and arm roots."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("Base", (0.0, -11.1, 14.9), (100.0, 29.8, 30.2), "hull")
    s.box("Keel", (0.0, -27.0, 8.0), (60.0, 2.4, 40.0), "dark")
    s.box("KeelGlow", (0.0, -28.3, 8.0), (30.0, 0.4, 3.0), "engine")
    for side in (-1, 1):
        s.box("ArmRoot", (side * 62.0, -2.0, 0.0), (34.0, 12.6, 13.0), "second")
        s.between("ArmStrut", (side * 50.0, -22.0, 4.0), (side * 76.0, -6.0, 0.0), 1.6, "second")
        s.box("DeckStripe", (side * 52.1, -12.0, -20.0), (0.2, 1.4, 38.0), "accent")
        if fine:
            for y in (-18.0, -2.0):
                s.window_row(side * 52.08, y, -36.0, -4.0, side, skip=4)
            for y in (-18.0, -10.0):
                s.window_row(side * 50.06, y, 4.0, 26.0, side, skip=5)
    if detail:
        for x in (-36.0, -12.0, 12.0, 36.0):
            s.box("BaseHatch", (x, -18.0, 30.1), (4.0, 5.0, 0.3), "dark")
            s.box("BaseLight", (x, -14.6, 30.2), (3.0, 0.5, 0.3), "window")
        for x in (-44.0, 44.0):
            s.between("BasePipe", (x, -25.0, 30.6), (x, 3.0, 30.6), 0.7)


def yard(s):
    """Stock yard and the belt gallery to the bunker."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("YardDeck", (0.0, -9.1, 87.8), (76.0, 2.0, 115.8), "second")
    s.box("YardSpine", (0.0, -13.5, 87.8), (14.0, 7.0, 115.4), "hull")
    s.box("Belt", (0.0, 8.0, 90.5), (9.0, 6.0, 121.0), "hull")
    s.box("BeltRoof", (0.0, 11.4, 90.5), (7.0, 0.9, 121.0), "accent")
    for z in (38.0, 79.0, 113.0, 137.0):
        s.box("BeltFrame", (0.0, 8.0, z), (10.6, 7.8, 2.0), "second")
        for side in (-1, 1):
            s.between("BeltPost", (side * 6.0, -8.4, z), (side * 4.4, 6.0, z), 0.8, "second")
    if fine:
        for side in (-1, 1):
            for i in range(20 if detail else 10):
                s.box("BeltWindow", (side * 4.56, 8.4, 33.0 + i * (5.9 if detail else 11.8)),
                      (0.14, 1.6, 2.6), "window")
    for side in (-1, 1):
        s.box("YardKerb", (side * 37.4, -7.6, 87.8), (1.2, 1.2, 115.0), "warn")
        if fine:
            for z in (44.0, 79.0, 113.0, 137.0):
                s.between("YardBrace", (side * 6.0, -15.5, z), (side * 32.0, -9.8, z), 0.9, "second")
        if detail:
            for i in range(9):
                s.box("YardLamp", (side * 37.4, -6.8, 36.0 + i * 13.0), (0.8, 0.5, 0.8), "engine")


    # Gantry crane between the stock yard and the bunker.
    for side in (-1, 1):
        s.box("GantryFoot", (side * 34.0, -7.2, 126.0), (5.0, 2.0, 12.0), "dark")
        s.between("GantryLeg", (side * 34.0, -8.0, 126.0), (side * 34.0, 22.0, 126.0), 1.5, "warn")
    s.box("GantryBeam", (0.0, 22.0, 126.0), (74.0, 3.2, 4.0), "warn")
    s.box("Trolley", (-18.0, 19.4, 126.0), (7.0, 2.4, 6.0), "dark")
    if fine:
        s.between("Hoist", (-18.0, 18.4, 126.0), (-18.0, 7.0, 126.0), 0.3)
        s.box("Spreader", (-18.0, 6.4, 126.0), (11.0, 1.2, 8.0), "accent")


def tank_farm(s):
    """Intake of the refined goods, behind the outer left hall."""
    fine = s.lod != "LOD2"
    s.box("TankDeck", (-61.0, 2.2, 56.8), (34.0, 2.0, 54.0), "second")
    for z in (40.0, 56.0, 72.0):
        s.cyl("Tank", (-64.0, 11.6, z), 7.2, 17.0, "hull", axis="Y", segments=10)
        s.cyl("TankBand", (-64.0, 14.0, z), 7.5, 1.6, "accent", axis="Y", segments=10)
        s.cyl("TankCap", (-64.0, 21.2, z), 7.2, 2.4, "second", axis="Y", radius_top=3.0, segments=10)
        if fine:
            s.between("TankFeed", (-64.0, 22.0, z), (-49.0, 22.0, z), 0.8)
    s.between("Manifold", (-49.0, 22.0, 72.0), (-49.0, 22.0, 30.0), 1.4, "second")
    s.between("ManifoldDrop", (-49.0, 22.0, 31.0), (-49.0, 14.0, 29.0), 1.4, "second")
    for z in (44.0, 72.0):
        s.between("TankStrut", (-70.0, 1.8, z), (-48.0, -18.0, 27.0), 1.1, "second")
        s.between("ManifoldPost", (-49.0, 3.0, z), (-49.0, 22.0, z), 0.7, "second")


def test_stand(s):
    """Firing stand of the weapon hall: gun on a cradle, aimed at a backstop."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("StandDeck", (61.0, 2.2, 56.8), (34.0, 2.0, 54.0), "second")
    s.box("GunBase", (62.0, 4.6, 42.0), (14.0, 3.0, 16.0), "dark")
    for side in (-1, 1):
        s.box("GunCheek", (62.0 + side * 4.4, 9.0, 42.0), (2.2, 7.0, 9.0), "accent")
    s.box("GunBreech", (62.0, 10.0, 41.0), (6.4, 5.6, 14.0), "hull")
    s.cyl("GunBarrel", (62.0, 10.0, 56.0), 1.7, 18.0, "dark", segments=8)
    s.cyl("GunMuzzle", (62.0, 10.0, 65.0), 2.4, 2.6, "warn", segments=8)
    s.box("Backstop", (61.0, 11.0, 81.0), (28.0, 16.0, 3.6), "dark")
    s.box("Target", (62.0, 10.0, 79.1), (9.0, 9.0, 0.3), "warn")
    s.box("TargetEye", (62.0, 10.0, 78.9), (3.0, 3.0, 0.3), "dark")
    for side in (-1, 1):
        s.box("BackstopRib", (61.0 + side * 14.6, 10.0, 81.0), (1.4, 18.0, 5.0), "warn")
        s.between("BackstopStay", (61.0 + side * 12.0, 3.0, 66.0), (61.0 + side * 12.0, 16.0, 80.0), 0.6, "second")
    s.between("StandStrut", (70.0, 1.8, 44.0), (48.0, -18.0, 27.0), 1.1, "second")
    s.between("StandStrut", (70.0, 1.8, 76.0), (48.0, -18.0, 27.0), 1.1, "second")
    if fine:
        s.box("Booth", (48.4, 6.2, 66.0), (6.0, 6.0, 10.0), "hull")
        s.box("BoothGlass", (48.4, 7.4, 66.0), (6.3, 1.8, 9.0), "canopy")
    if detail:
        for i in range(8):
            for x in (44.6, 77.4):
                s.box("StandStripe", (x, 3.35, 33.0 + i * 6.6), (1.0, 0.3, 3.3), "warn")
        for z in (50.0, 54.0, 58.0):
            s.cyl("CoolRing", (62.0, 10.0, z), 2.2, 0.8, "second", segments=8)


def bunker(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("BunkerBody", (0.0, -10.0, 170.0), (60.0, 20.0, 50.0), "second")
    s.box("BunkerSkirt", (0.0, -21.0, 170.0), (52.0, 2.4, 42.0), "dark")
    s.loft("BunkerCrown", [(150.0, 16.0, -0.5, 24.8, 4.0), (190.0, 16.0, -0.5, 24.8, 4.0)], "hull")
    s.box("CrownBand", (0.0, 17.0, 170.0), (32.6, 2.4, 40.6), "accent")
    s.box("BeltPortal", (0.0, 8.0, 149.4), (13.0, 10.0, 1.6), "dark")
    # Warning stripes around the armour.
    count = 12
    for i in range(count):
        paint = "warn" if i % 2 == 0 else "dark"
        x = -30.0 + (i + 0.5) * 60.0 / count
        z = 145.0 + (i + 0.5) * 50.0 / count
        for end in (144.9, 195.1):
            s.box("BunkerStripe", (x, -13.0, end), (60.0 / count, 3.0, 0.3), paint)
        for side in (-1, 1):
            s.box("BunkerStripe", (side * 30.1, -13.0, z), (0.3, 3.0, 50.0 / count), paint)
    # Armour ribs: the walls read as thick.
    for side in (-1, 1):
        for z in (150.0, 160.0, 180.0, 190.0):
            s.box("Buttress", (side * 31.0, -10.5, z), (3.0, 17.0, 4.0), "hull")
        for x in (10.0, 22.0):
            s.box("RearButtress", (side * x, -10.5, 196.0), (4.0, 17.0, 3.0), "hull")
    s.box("BlastDoor", (0.0, -9.0, 195.2), (12.0, 14.0, 0.6), "dark")
    s.box("BlastDoorBar", (0.0, -9.0, 195.6), (13.0, 1.6, 0.4), "warn")
    if fine:
        for side in (-1, 1):
            s.box("CrownLamp", (side * 12.0, 8.0, 149.9), (2.0, 2.0, 0.4), "window")
            s.window_row(side * 16.08, 9.0, 158.0, 182.0, side, skip=3)
    if detail:
        for x in (-12.0, 0.0, 12.0):
            s.box("CrownVent", (x, 25.0, 184.0), (5.0, 1.0, 5.0), "dark")
        for side in (-1, 1):
            for y in (-16.0, -2.0):
                for i in range(6):
                    s.box("Bolt", (side * 30.15, y, 154.0 + i * 6.4), (0.3, 0.9, 0.9), "dark")


def body(s):
    halls(s)
    works(s)
    yard(s)
    tank_farm(s)
    test_stand(s)
    bunker(s)
