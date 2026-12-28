"""Sektorhauptquartier (docs/station-design.md §7): a flat, wide customs post for
the jumpgate. Two bay decks with a control lock between them, scanner arches
over the approaches, a customs yard for seized containers on the deck roofs
under tractor gantries, and the big gate radar ring above the core."""
import math

from stations import common

ACCENT = "#E0B23A"
WHITE, GREY = "#E6E8E3", "#8D97A1"

DECK_X, FACE = 66.0, -40.0
ARM_Z = 20.0
YARD_Z, SLOT_Y = -20.0, 14.0
GANTRY_Y = 30.5  # centre of the crane beam
RING_Y, RING_Z, RING_R = 66.0, 13.0, 36.0

LAYOUT = {
    "decks": [(side * DECK_X, 0.0, FACE) for side in (1.0, -1.0)],
    "arms": [{"x0": 40.0, "x1": 215.0, "y": 0.0, "z": ARM_Z},
             {"x0": -40.0, "x1": -215.0, "y": 0.0, "z": ARM_Z}],
    "turrets": [("S", side * 112.0, y, z) for side in (1, -1) for y, z in ((8.3, -6.0), (-8.3, -20.0))]
    + [("S", side * 219.0, 5.8, ARM_Z) for side in (1, -1)]
    + [("M", side * 31.0, 18.3, 13.0) for side in (1, -1)],
    "containers": [(side * DECK_X + dx, SLOT_Y, YARD_Z, 0.0)
                   for side in (1, -1) for dx in (-33.0, -16.0, 16.0, 33.0)],
    # The beams come from above, down onto the yard.
    "projectors": [(side * DECK_X + dx, GANTRY_Y - 1.5, YARD_Z, (0.0, -1.0, 0.0))
                   for side in (1, -1) for dx in (-33.0, 33.0)],
    "hull": [((-44.0, -14.0, 0.0), (44.0, 18.0, 26.0)),
             ((-14.0, -12.0, -58.0), (14.0, 18.0, 0.0)),
             ((26.0, 8.0, -33.0), (106.0, 21.0, -7.0)), ((-106.0, 8.0, -33.0), (-26.0, 21.0, -7.0)),
             ((-38.0, 27.0, 9.0), (38.0, 34.0, 17.0)), ((-38.0, 98.0, 9.0), (38.0, 105.0, 17.0)),
             ((31.0, 34.0, 9.0), (39.0, 98.0, 17.0)), ((-39.0, 34.0, 9.0), (-31.0, 98.0, 17.0)),
             ((-8.0, 58.0, 8.0), (8.0, 74.0, 18.0))],
}


def build(s):
    s.paint.update(hull=WHITE, second=GREY)
    common.assemble(s, LAYOUT, body)


def ring_point(angle, radius=RING_R, z=RING_Z):
    return (radius * math.cos(angle), RING_Y + radius * math.sin(angle), z)


def radar(s):
    """The gate radar: an upright ring on two pylons with a dish in its hub."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    count = {"LOD0": 32, "LOD1": 20, "LOD2": 12}[s.lod]
    for i in range(count):
        a, b = math.tau * i / count, math.tau * (i + 1) / count
        s.between("GateRing", ring_point(a), ring_point(b), 3.4, "accent" if i % 4 < 2 else "hull")
        if fine:
            s.between("GateGlow", ring_point(a, RING_R - 5.0), ring_point(b, RING_R - 5.0), 0.7, "engine")
    for k in range(8 if fine else 4):
        a = math.tau * k / (8 if fine else 4) + math.tau / 16
        s.between("GateSpoke", ring_point(a, 7.0), ring_point(a, RING_R - 2.0), 0.9, "second")
        if fine:
            s.box("GateEmitter", ring_point(a, RING_R + 3.6), (2.6, 2.6, 2.6), "engine")
    s.cyl("GateHub", (0.0, RING_Y, RING_Z), 8.0, 7.0, "second", axis="Z", segments=12)
    s.cyl("GateDish", (0.0, RING_Y, RING_Z - 6.0), 14.0, 5.0, "hull", axis="Z", segments=12, radius_top=6.0)
    s.cyl("GateDishFace", (0.0, RING_Y, RING_Z - 8.7), 12.0, 0.5, "dark", axis="Z", segments=12)
    s.between("GateFeed", (0.0, RING_Y, RING_Z - 8.0), (0.0, RING_Y, RING_Z - 20.0), 0.8, "second")
    s.box("GateFeedHead", (0.0, RING_Y, RING_Z - 20.0), (3.0, 3.0, 3.0), "accent")
    for side in (-1, 1):
        s.between("GatePylon", (side * 17.0, 17.0, RING_Z), ring_point(math.radians(270 + side * 34)), 2.8, "second")
        s.between("GateStay", (side * 41.0, 17.0, RING_Z + 9.0), ring_point(math.radians(270 + side * 70)), 1.0, "dark")
    s.between("GateNeck", (0.0, 17.0, RING_Z), (0.0, RING_Y - 7.0, RING_Z), 3.6, "hull")
    if detail:
        s.between("GateMast", (0.0, RING_Y + RING_R, RING_Z), (0.0, RING_Y + RING_R + 14.0, RING_Z), 0.6, "dark")
        s.box("GateBeacon", (0.0, RING_Y + RING_R + 14.5, RING_Z), (1.8, 1.8, 1.8), "engine")


def control_lock(s):
    """The inspection lock between the decks: a yellow portal with a barrier."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("LockHouse", (0.0, 2.0, -26.0), (28.6, 28.0, 56.0), "hull")
    s.box("LockRoof", (0.0, 16.8, -28.0), (22.0, 1.8, 48.0), "accent")
    # Portal on the front face.
    for side in (-1, 1):
        s.box("PortalPost", (side * 11.6, -1.0, -55.5), (4.0, 24.0, 4.0), "accent")
    s.box("PortalLintel", (0.0, 13.0, -55.5), (27.6, 4.6, 4.6), "accent")
    s.box("PortalSill", (0.0, -12.6, -55.5), (27.6, 2.4, 4.4), "second")
    s.box("PortalVoid", (0.0, -1.0, -54.2), (19.4, 22.0, 0.5), "dark")
    for i in range(6):
        s.box("Barrier", (-8.0 + i * 3.2, -4.0, -54.9), (3.2, 1.6, 0.6), "warn" if i % 2 == 0 else "hull")
    s.box("LockLamp", (0.0, 8.0, -54.8), (10.0, 1.2, 0.5), "engine")
    # Control tower cab above the lock.
    s.cyl("TowerStem", (0.0, 20.0, -42.0), 5.0, 6.0, "second", axis="Y", segments=8)
    s.cyl("TowerGlass", (0.0, 25.5, -42.0), 8.0, 5.0, "canopy", axis="Y", segments=8, radius_top=10.0)
    s.cyl("TowerRoof", (0.0, 29.0, -42.0), 10.6, 2.0, "accent", axis="Y", segments=8, radius_top=7.0)
    if fine:
        for side in (-1, 1):
            s.window_row(side * 7.0, 21.0, -20.0, -4.0, side, skip=5)
        s.between("TowerMast", (0.0, 30.0, -42.0), (0.0, 40.0, -42.0), 0.5, "dark")
        s.box("TowerLamp", (0.0, 40.5, -42.0), (1.5, 1.5, 1.5), "engine")
    if detail:
        for side in (-1, 1):
            for y in (-8.0, -2.0, 4.0):
                s.box("PortalLamp", (side * 11.6, y, -57.7), (1.2, 2.4, 0.4), "window")


def scanner_arches(s, side):
    """Two rectangular scanner frames in front of a deck; ships fly through them."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    inner, outer = side * 18.0, side * 114.0
    for x in (inner, outer):
        for y in (-11.0, 11.0):
            s.box("ScanBoom", (x, y, -54.0), (2.6, 2.6, 34.0), "second")
            s.box("ScanFoot", (x, y * 0.82, -38.0), (4.0, 3.4, 6.0), "hull")
    for z in (-55.0, -70.0):
        for x in (inner, outer):
            s.box("ScanPost", (x, 0.0, z), (3.4, 26.0, 3.4), "accent")
        for y in (-13.0, 13.0):
            s.box("ScanBeam", (side * DECK_X, y, z), (99.6, 2.6, 2.8), "accent")
            if fine:
                s.box("ScanLine", (side * DECK_X, y - math.copysign(1.5, y), z), (88.0, 0.4, 0.8), "engine")
        if detail:
            for x in (-30.0, -10.0, 10.0, 30.0):
                s.box("ScanHead", (side * DECK_X + x, 14.9, z), (5.0, 1.4, 3.6), "dark")


def customs_yard(s, side):
    """Seized goods on the deck roof, under a crane bridge with the projectors."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    cx = side * DECK_X
    s.box("YardFloor", (cx, 8.15, -20.0), (92.0, 0.3, 32.0), "second")
    for z in (-37.0, -3.0):
        for i in range(12 if fine else 1):
            if fine:
                s.box("YardEdge", (cx - 44.0 + i * 8.0, 8.3, z), (8.0, 0.6, 1.6), "warn" if i % 2 == 0 else "dark")
            else:
                s.box("YardEdge", (cx, 8.3, z), (96.0, 0.6, 1.6), "warn")
    for dx in (-45.0, 0.0, 45.0):
        s.box("CranePost", (cx + dx, 19.0, YARD_Z), (2.4, 22.0, 3.0), "accent")
        s.box("CraneFoot", (cx + dx, 9.0, YARD_Z), (4.0, 2.0, 7.0), "dark")
    s.box("CraneBeam", (cx, GANTRY_Y, YARD_Z), (96.0, 3.0, 6.0), "hull")
    for dx in (-33.0, 33.0):
        s.box("BeamHead", (cx + dx, GANTRY_Y + 0.4, YARD_Z), (8.0, 3.6, 8.0), "accent")
    if fine:
        for dx in (-20.0, -8.0, 8.0, 20.0):
            s.box("CraneLamp", (cx + dx, GANTRY_Y + 1.8, YARD_Z), (2.0, 0.8, 2.0), "engine")
    if detail:
        # Yellow seals across the front of the seized containers; common leaves
        # every third slot empty.
        for index, (x, y, z, _) in enumerate(LAYOUT["containers"]):
            if x * side > 0 and index % 3:
                s.box("Seal", (x, y + 1.15, z - 12.1), (11.8, 1.2, 0.4), "warn")


def body(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"

    # Flat core behind the decks and the lock.
    s.box("Core", (0.0, 2.0, 13.0), (88.0, 32.0, 26.0), "hull")
    s.box("CoreBand", (0.0, 11.0, 13.0), (88.8, 3.0, 26.8), "accent")
    s.box("CoreBase", (0.0, -12.0, 13.0), (88.8, 3.0, 26.8), "second")
    if fine:
        for side in (-1, 1):
            for y in (-7.0, 5.0):
                s.window_row(side * 44.06, y, 3.0, 24.0, side, skip=5)
        for y in (-7.0, -1.0, 5.0):
            for i in range(14):
                if i % 5 != 4:
                    s.box("BackWindow", (-32.5 + i * 5.0, y, 26.1), (2.8, 1.3, 0.2), "window")

    radar(s)
    control_lock(s)

    for side in (-1, 1):
        scanner_arches(s, side)
        customs_yard(s, side)
        # Braces from the decks and the core to the arms.
        for x in (80.0, 108.0):
            s.box("ArmBrace", (side * x, 0.0, 7.0), (6.0, 4.0, 16.0), "second")
        # Deck flanks: yellow end cheeks and window rows.
        s.box("Cheek", (side * 118.3, 0.0, -20.0), (1.0, 16.6, 30.0), "accent")
        if fine:
            for y in (-3.0, 3.0):
                s.window_row(side * 118.86, y, -33.0, -8.0, side, skip=5)
            # Police lights on the deck corners.
            s.box("BlueLight", (side * 115.0, 9.0, -37.0), (2.4, 2.0, 2.4), "engine")
            for i in range(8):
                s.box("DeckBackWindow", (side * (34.0 + i * 9.0), 1.0, 0.1), (3.6, 1.3, 0.2), "window")

    # Sensor keel under the core.
    s.cyl("KeelDrum", (0.0, -17.0, 13.0), 11.0, 7.0, "second", axis="Y", segments=8)
    s.cyl("KeelBand", (0.0, -18.0, 13.0), 11.6, 1.6, "accent", axis="Y", segments=8)
    s.cyl("KeelDome", (0.0, -23.0, 13.0), 4.0, 5.0, "canopy", axis="Y", segments=8, radius_top=9.0)
    if detail:
        for side in (-1, 1):
            s.between("Whip", (side * 40.0, 18.0, 23.0), (side * 40.0, 34.0, 23.0), 0.4, "dark")
            s.box("WhipLamp", (side * 40.0, 34.5, 23.0), (1.0, 1.0, 1.0), "engine")
            for x in (20.0, 26.0):
                s.box("RoofBox", (side * x, 19.0, 4.0), (4.0, 2.0, 5.0), "second")
            for i in range(17):
                s.box("BerthDot", (side * (50.0 + i * 10.0), -5.9, ARM_Z), (1.2, 0.5, 1.2), "warn")
