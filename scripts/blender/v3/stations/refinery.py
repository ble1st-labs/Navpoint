"""Raffinerie (docs/station-design.md §3 D): ore works with furnace mouths and
chimneys on -X, spherical gas tanks on +X, a pipe bridge between them."""
import math

from stations import common

ACCENT = "#C9A227"

LAYOUT = {
    "decks": [(-72.0, 0.0, -40.0), (72.0, 0.0, -40.0)],
    "arms": [
        {"x0": -108.0, "x1": -280.0, "y": 0.0, "z": 8.0},
        {"x0": -108.0, "x1": -280.0, "y": -40.0, "z": 8.0},
        {"x0": 108.0, "x1": 280.0, "y": 0.0, "z": 8.0},
    ],
    "turrets": [
        ("S", -90.0, 30.0, 0.0), ("S", -50.0, 30.0, 0.0), ("S", 50.0, 30.0, 0.0), ("S", 90.0, 30.0, 0.0),
        ("M", -20.0, 8.0, 0.0), ("M", 20.0, 8.0, 0.0),
    ],
    # Delivery apron behind both works.
    "containers": [(side * x, -2.0, 46.0, 0.0) for side in (-1.0, 1.0) for x in (42.0, 56.0, 70.0, 84.0)],
    "projectors": [
        (-70.0, 10.0, 32.0, (0, 0, 1)), (-49.0, 10.0, 32.0, (0, 0, 1)),
        (49.0, 10.0, 32.0, (0, 0, 1)), (70.0, 10.0, 32.0, (0, 0, 1)),
    ],
    "hull": [
        ((-96.0, 8.0, -24.0), (-44.0, 30.0, 30.0)),     # ore works
        ((-72.0, 30.0, 6.0), (-48.0, 80.0, 24.0)),      # chimneys
        ((-100.0, -8.0, 0.0), (-44.0, 14.0, 32.0)),     # rear blocks
        ((44.0, -8.0, 0.0), (100.0, 14.0, 32.0)),
        ((38.0, 18.0, -30.0), (112.0, 42.0, 30.0)),     # gas tanks
        ((-92.0, -10.0, 32.0), (-34.0, -8.0, 60.0)),    # aprons
        ((34.0, -10.0, 32.0), (92.0, -8.0, 60.0)),
        ((-112.0, -48.0, 0.0), (-60.0, -28.0, 16.0)),   # ore bunker
        ((-44.0, -8.0, 0.0), (44.0, 8.0, 24.0)),        # pipe bridge
        ((-96.0, -20.0, -34.0), (-48.0, -8.0, -4.0)),   # furnace hearth
        ((48.0, -20.0, -34.0), (96.0, -8.0, 28.0)),     # compressors
    ],
}

TANKS = [(x, z) for x in (50.0, 75.0, 100.0) for z in (-18.0, 18.0)]
TANK_Y, TANK_R = 30.0, 12.0


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    ore_works(s, detail, fine)
    gas_works(s, detail, fine)
    pipe_bridge(s, detail, fine)
    aprons(s, detail, fine)
    deck_roofs(s, detail, fine)


def deck_roofs(s, detail, fine):
    for side in (-1.0, 1.0):
        # Accent edge above the bays and hatch plates on the outer roof ends.
        s.box("DeckEdge", (side * 72.0, 8.3, -38.0), (102.0, 0.8, 2.6), "accent")
        s.box("DeckPlate", (side * 110.0, 8.25, -18.0), (20.0, 0.6, 26.0), "hull")
        if fine:
            for z, paint in ((-29.0, "ore"), (-33.0, "second")):
                s.between("DeckPipe", (side * 28.0, 8.9, z), (side * 112.0, 8.9, z), 1.1, paint)
                s.between("DeckPipeElbow", (side * 112.0, 8.9, z), (side * 112.0, 7.8, z + 8.0), 1.1, paint)
        if detail:
            for z in (-24.0, -12.0):
                s.box("Vent", (side * 110.0, 9.1, z), (7.0, 1.4, 5.0), "dark")
            for x in (32.0, 52.0, 72.0, 92.0):
                s.box("PipeClip", (side * x, 8.8, -31.0), (1.4, 2.2, 7.0), "dark")


def ore_works(s, detail, fine):
    # Furnace house on the deck, turrets on its roof edge.
    s.box("Works", (-70.0, 18.75, 3.0), (52.0, 21.5, 54.0), "hull")
    s.box("WorksRoof", (-70.0, 29.6, 3.0), (54.0, 0.7, 56.0), "second")
    s.box("WorksBand", (-70.0, 24.6, 3.0), (52.6, 1.4, 54.6), "accent")
    # Glowing furnace mouths in the front and on the outer flank.
    for x in (-86.0, -70.0, -54.0):
        s.box("MouthFrame", (x, 15.5, -24.2), (12.0, 13.0, 0.8), "dark")
        s.box("MouthGlow", (x, 14.5, -24.7), (8.4, 9.0, 0.4), "window")
        s.box("MouthCore", (x, 12.5, -25.0), (5.0, 4.0, 0.3), "ore")
        if fine:
            for bar in (-2.6, 0.0, 2.6):
                s.box("MouthBar", (x + bar, 14.5, -25.2), (0.5, 9.4, 0.3), "dark")
            s.box("MouthHood", (x, 22.4, -25.4), (11.0, 1.0, 3.0), "second")
    for z in (-12.0, 6.0, 22.0):
        s.box("FlankFrame", (-96.2, 16.5, z), (0.6, 8.0, 9.0), "dark")
        s.box("FlankGlow", (-96.6, 16.0, z), (0.3, 5.0, 6.4), "window")
    # Three chimneys, the landmark of the refinery.
    for x, z, top in ((-70.0, 12.0, 80.0), (-55.0, 19.0, 66.0), (-84.0, 18.0, 72.0)):
        height = top - 29.0
        s.cyl("Stack", (x, 29.0 + height / 2, z), 6.0, height, "second", axis="Y", segments=10, radius_top=4.2)
        s.cyl("StackFoot", (x, 32.0, z), 7.2, 4.6, "dark", axis="Y", segments=10)
        s.cyl("StackLip", (x, top - 0.6, z), 5.2, 2.4, "dark", axis="Y", segments=10)
        s.cyl("StackGlow", (x, top + 0.75, z), 3.6, 0.5, "window", axis="Y", segments=10)
        for level in (0.45, 0.78):
            radius = 6.0 - 1.8 * level
            s.cyl("StackBand", (x, 29.0 + height * level, z), radius + 0.5, 1.8, "accent", axis="Y", segments=10)
        if detail:
            s.between("StackLadder", (x, 34.0, z - 6.4), (x, top - 2.0, z - 4.7), 0.25)
            s.box("StackLamp", (x + 5.2, top - 3.0, z), (0.9, 0.9, 0.9), "engine")
    if fine:
        s.between("FlueDuct", (-84.0, 40.0, 18.0), (-70.0, 40.0, 12.0), 1.8, "dark")
        s.between("FlueDuct", (-70.0, 46.0, 12.0), (-55.0, 46.0, 19.0), 1.8, "dark")
        for y in (11.0, 21.0):
            s.window_row(-96.08, y, -20.0, -18.0, -1, skip=9)
            s.window_row(-43.92, y, -18.0, 24.0, 1, skip=5)
    # Rear block under the works, carries the upper arm and the projectors.
    s.box("RearBlock", (-70.0, 3.0, 15.8), (55.0, 21.6, 32.4), "second")
    s.box("RearStripe", (-70.0, -4.0, 32.1), (52.0, 1.4, 0.3), "accent")
    s.box("ArmRoot", (-104.0, 0.0, 7.0), (16.0, 13.0, 16.0), "dark")
    # Hearth below the deck: slag glow seen from the front and below.
    s.box("Hearth", (-72.0, -13.75, -19.0), (48.0, 11.6, 30.0), "dark")
    s.box("HearthGlow", (-72.0, -15.0, -34.2), (36.0, 3.0, 0.4), "window")
    for x in (-84.0, -60.0):
        s.cyl("SlagSpout", (x, -21.0, -19.0), 4.0, 3.2, "second", axis="Y", segments=8, radius_top=6.0)
        s.cyl("SlagGlow", (x, -22.75, -19.0), 3.0, 0.4, "window", axis="Y", segments=8)
    # Ore bunker carrying the lower arm, fed by an inclined conveyor.
    s.box("Bunker", (-86.0, -38.0, 8.0), (52.0, 20.0, 15.6), "hull")
    s.box("BunkerRim", (-86.0, -27.8, 8.0), (53.0, 1.2, 17.0), "warn")
    for i, x in enumerate((-104.0, -92.0, -79.0, -67.0)):
        s.cyl("OreHeap", (x, -25.4 + (i % 2) * 0.6, 8.0), 6.8, 4.0 + (i % 2) * 1.2, "ore",
              axis="Y", segments=7, radius_top=1.4)
    for x in (-98.0, -64.0):
        s.between("BunkerStrut", (x, -28.0, 2.0), (x, -7.0, 2.0), 1.8, "second")
        s.between("BunkerStrut", (x, -28.0, 14.0), (x, -7.0, 14.0), 1.8, "second")
    s.between("Conveyor", (-74.0, -27.0, 15.0), (-52.0, -5.0, 15.0), 2.6, "dark")
    s.between("ConveyorTop", (-74.0, -24.4, 15.0), (-52.0, -2.4, 15.0), 0.9, "ore")
    if fine:
        for x in (-104.0, -92.0, -80.0, -68.0):
            s.box("BunkerRib", (x, -38.0, 8.0), (1.6, 20.4, 16.2), "second")


def sphere(s, x, y, z, radius, paint):
    """A ball from stacked cone slices."""
    angles = (-90, -55, -20, 20, 55, 90) if s.lod != "LOD2" else (-90, -35, 35, 90)
    for low, high in zip(angles, angles[1:]):
        r0, r1 = (max(radius * math.cos(math.radians(a)), radius * 0.2) for a in (low, high))
        y0, y1 = (y + radius * math.sin(math.radians(a)) for a in (low, high))
        s.cyl("Sphere", (x, (y0 + y1) / 2, z), r0, y1 - y0, paint, axis="Y", segments=12, radius_top=r1)


def gas_works(s, detail, fine):
    s.box("GasBase", (70.0, 3.0, 15.8), (55.0, 21.6, 32.4), "second")
    s.box("GasStripe", (70.0, -4.0, 32.1), (52.0, 1.4, 0.3), "accent")
    s.box("ArmRoot", (104.0, 0.0, 7.0), (16.0, 13.0, 16.0), "dark")
    for index, (x, z) in enumerate(TANKS):
        sphere(s, x, TANK_Y, z, TANK_R, "hull")
        s.cyl("TankBelt", (x, TANK_Y, z), TANK_R + 0.35, 2.0, ("accent", "second", "accent")[index % 3],
              axis="Y", segments=12)
        s.cyl("TankValve", (x, TANK_Y + TANK_R + 0.7, z), 2.2, 2.0, "dark", axis="Y", segments=8)
        if detail:
            s.box("TankLamp", (x, TANK_Y + TANK_R + 2.1, z), (0.9, 0.8, 0.9), "engine")
    # Saddles and legs: front row on the deck, rear row on the base block.
    for x, z in TANKS:
        foot = 7.6 if z < 0 else 13.6
        s.cyl("Saddle", (x, 19.0, z), 6.0, 3.0, "dark", axis="Y", segments=8, radius_top=7.5)
        for side in (-1, 1):
            # The outermost tanks overhang the base, so the legs lean inwards.
            top = x + side * 4.5
            s.between("TankLeg", (min(top, 96.0), foot, z), (top, 19.0, z), 1.2, "second")
    # Gantry between the rows; carries the two S turrets.
    s.box("Gantry", (70.0, 28.8, 0.0), (52.0, 1.8, 10.0), "second")
    s.box("GantryStripe", (70.0, 28.8, -5.1), (52.0, 0.8, 0.3), "warn")
    for x in (50.0, 70.0, 90.0):
        s.between("GantryPost", (x, 7.0, 0.0), (x, 28.2, 0.0), 1.6, "dark")
    if fine:
        for x, z in TANKS:
            s.between("TankPipe", (x, TANK_Y - 4.0, z), (x, TANK_Y - 4.0, 0.0), 1.1, "accent")
        s.between("Manifold", (50.0, 26.0, 0.0), (100.0, 26.0, 0.0), 1.4, "hull")
    # Compressors and coolant drums below the deck.
    s.box("CompressorRack", (72.0, -9.0, -1.5), (44.0, 2.4, 51.0), "dark")
    for z in (-20.0, 2.0, 18.0):
        s.cyl("Drum", (72.0, -14.5, z), 5.5, 44.0, "hull", axis="X", segments=10)
        for x in (58.0, 72.0, 86.0):
            s.cyl("DrumBand", (x, -14.5, z), 5.9, 1.6, "accent", axis="X", segments=10)
        s.cyl("DrumCap", (94.6, -14.5, z), 3.4, 1.4, "engine", axis="X", segments=8)


def pipe_bridge(s, detail, fine):
    # Walkway on top (with the M turrets), four fat pipes underneath.
    s.box("BridgeDeck", (0.0, 6.8, 1.0), (89.0, 1.9, 17.0), "second")
    for y, z, radius, paint in ((2.4, 3.0, 2.3, "accent"), (2.4, 10.0, 2.3, "hull"),
                                (2.4, 17.0, 2.3, "ore"), (-4.2, 10.0, 2.8, "second")):
        s.cyl("Pipe", (0.0, y, z), radius, 89.0, paint, axis="X", segments=8)
        if fine:
            for x in (-31.0, -10.5, 10.5, 31.0):
                s.cyl("Flange", (x, y, z), radius + 0.45, 1.2, "dark", axis="X", segments=8)
    for x in (-36.0, -21.0, 0.0, 21.0, 36.0):
        for z in (-0.4, 20.4):
            s.between("TrussPost", (x, -7.5, z), (x, 7.0, z), 0.9)
        s.box("TrussFloor", (x, -7.5, 10.0), (2.0, 1.4, 22.0), "dark")
        s.box("TrussHead", (x, 6.0, 12.0), (2.0, 1.0, 18.0), "dark")
    for z in (-0.4, 20.4):
        s.between("TrussChord", (-44.0, -7.3, z), (44.0, -7.3, z), 1.0, "second")
        if fine:
            points = (-36.0, -21.0, 0.0, 21.0, 36.0)
            for i, (a, b) in enumerate(zip(points, points[1:])):
                low, high = (-7.0, 6.0) if i % 2 == 0 else (6.0, -7.0)
                s.between("TrussBrace", (a, low, z), (b, high, z), 0.5, "second")
    if detail:
        for x in range(-40, 41, 8):
            s.box("RailPost", (x, 8.4, -7.0), (0.3, 1.4, 0.3), "accent")
        s.box("Rail", (0.0, 9.1, -7.0), (84.0, 0.25, 0.25), "accent")
        for x in (-6.0, 6.0):
            s.box("BridgeLamp", (x, 7.9, -6.0), (1.2, 0.5, 1.2), "window")


def aprons(s, detail, fine):
    for side in (-1.0, 1.0):
        s.box("Apron", (side * 63.0, -9.0, 45.5), (60.0, 1.9, 29.0), "second")
        s.box("ApronEdge", (side * 63.0, -9.0, 60.2), (60.0, 1.0, 0.6), "warn")
        for x in (44.0, 63.0, 86.0):
            s.between("ApronBrace", (side * x, -9.6, 54.0), (side * x, -5.0, 31.0), 1.1, "dark")
        # Brace roots reach into the rear block / hang below the bridge end.
        s.box("ApronBeam", (side * 63.0, -7.6, 31.8), (60.0, 2.6, 1.8), "dark")
        if detail:
            for x in (35.0, 49.0, 63.0, 77.0, 91.0):
                s.box("ApronLamp", (side * x, -7.8, 58.8), (0.8, 0.8, 0.8), "engine")
