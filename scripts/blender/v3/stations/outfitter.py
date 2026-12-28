"""Ausstatter (station role 22): weapon and module dealer for classes S and M.

A workshop hall with two open gates full of weapon racks sits on two stacked
bay decks; weapon models stand on its roof.  Each mounting arm carries two
grippers that reach over the berth and hold a weapon above the docked ship.
"""
from stations import common

ACCENT = "#D94B4B"

FACE = -40.0  # front face of the bay decks
ARM_Y = 10.0
ARM_ROOT, ARM_TIP = 40.0, 206.0
GRIPPER_X = (108.0, 162.0)

LAYOUT = {
    "decks": [(0.0, -8.0, FACE), (0.0, -24.0, FACE)],
    "arms": [{"x0": side * ARM_ROOT, "x1": side * ARM_TIP, "y": ARM_Y, "z": 0.0} for side in (1.0, -1.0)],
    "turrets": [("S", 46.0, 0.0, -20.0), ("S", -46.0, 0.0, -20.0),
                ("S", 20.0, -32.2, 17.0), ("S", -20.0, -32.2, 17.0),
                ("M", 31.0, 40.2, 19.0), ("M", -31.0, 40.2, 19.0)],
    "containers": [(side * x, -20.0, 19.0, 0.0) for side in (1.0, -1.0) for x in (38.0, 51.5, 65.0)],
    "projectors": [(30.0, -10.0, 19.0, (1.0, 0.0, 0.0)), (-30.0, -10.0, 19.0, (-1.0, 0.0, 0.0)),
                   (0.0, -14.0, 28.0, (0.0, 0.0, 1.0))],
    "hull": [((-40.0, 0.0, -30.0), (40.0, 40.0, 30.0)),
             ((-30.0, -32.0, 0.0), (30.0, 0.0, 28.0)),
             ((30.0, -27.0, 6.0), (72.0, -13.0, 32.0)),
             ((-72.0, -27.0, 6.0), (-30.0, -13.0, 32.0)),
             ((-16.0, 40.0, -30.0), (16.0, 50.0, 8.0)),
             ((-37.0, 40.0, -22.0), (-29.0, 63.0, -14.0)),
             ((29.0, 40.0, -22.0), (37.0, 63.0, -14.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    _hall(s)
    _gates(s)
    _spine(s)
    _roof_display(s)
    for side in (-1.0, 1.0):
        _arm_root(s, side)
        for x in GRIPPER_X:
            _gripper(s, side * x, ARM_Y, 0.0)


def _hall(s):
    fine = s.lod != "LOD2"
    # Back of the hall; the front 9 units are the two open gates.
    s.box("Hall", (0.0, 19.75, 4.5), (80.0, 40.5, 51.0), "hull")
    for x, width in ((-36.5, 7.0), (0.0, 8.0), (36.5, 7.0)):
        s.box("GatePillar", (x, 16.0, -25.5), (width, 33.0, 9.0), "hull")
    s.box("Lintel", (0.0, 36.0, -25.5), (80.0, 8.0, 9.0), "hull")
    s.box("RoofRim", (0.0, 40.3, -28.6), (80.6, 1.4, 3.4), "accent")
    s.box("RoofPlate", (0.0, 40.3, 3.0), (44.0, 0.8, 50.0), "second")
    for side in (-1, 1):
        x = side * 40.0
        s.box("SideStripe", (x, 30.0, 0.0), (0.5, 4.0, 56.0), "accent")
        s.box("SidePanel", (x, 21.0, -2.0), (0.3, 8.0, 46.0), "second")
        if fine:
            for y in (21.0, 36.0):
                s.window_row(side * 40.24, y, -24.0, 26.0, side, skip=5)
    # Rear wall: workshop windows, a roller door and vents.
    s.box("RearDoor", (0.0, 10.0, 30.1), (26.0, 18.0, 0.4), "second")
    for y in (4.0, 8.0, 12.0, 16.0):
        s.box("RearSlat", (0.0, y, 30.35), (26.0, 0.4, 0.2), "dark")
    for side in (-1, 1):
        s.box("RearPost", (side * 13.8, 10.0, 30.25), (1.4, 19.0, 0.6), "warn")
    for x in (-28.0, -21.0, 21.0, 28.0):
        s.box("RearWindow", (x, 24.0, 30.1), (4.6, 2.2, 0.3), "window")
    s.box("RearBand", (0.0, 33.0, 30.1), (76.0, 3.0, 0.3), "accent")
    if s.lod == "LOD0":
        for x in (-30.0, -18.0, 18.0, 30.0):
            s.box("Vent", (x, 8.0, 30.4), (7.0, 5.0, 0.9), "dark")
        for x in (-36.0, 36.0):
            s.box("RearHatch", (x, 1.7, 30.2), (2.0, 3.4, 0.3), "dark")


def _gates(s):
    """The two open gates with weapon racks, sign and rolled-up doors."""
    fine = s.lod != "LOD2"
    for c in (-18.5, 18.5):
        s.box("GateBack", (c, 16.0, -21.2), (29.0, 32.0, 0.4), "dark")
        s.box("GateLampBar", (c, 30.6, -27.0), (27.0, 0.5, 1.2), "window")
        s.box("RolledDoor", (c, 32.4, -28.6), (29.0, 2.2, 2.4), "second")
        for side in (-1, 1):
            s.box("GatePost", (c + side * 14.8, 16.0, -30.15), (1.0, 33.0, 0.5), "accent")
        for level, y in enumerate((5.0, 14.0, 23.0)):
            s.box("RackShelf", (c, y - 2.2, -25.0), (29.4, 0.7, 7.6), "second")
            for slot in range(3):
                x = c - 9.3 + slot * 9.3
                _rack_weapon(s, (level + slot) % 3, x, y, -25.2)
        if fine:
            for side in (-1, 1):
                s.box("RackUpright", (c + side * 4.65, 14.0, -22.0), (0.6, 28.0, 0.8), "second")
    # Sign above the gates: two crossed barrels in a warning frame.
    s.box("Sign", (0.0, 36.2, -30.2), (30.0, 6.4, 0.5), "dark")
    for side in (-1, 1):
        s.box("SignEdge", (0.0, 36.2 + side * 3.5, -30.3), (31.0, 0.7, 0.6), "accent")
        s.between("SignBarrel", (-7.0, 36.2 - side * 2.2, -30.7), (7.0, 36.2 + side * 2.2, -30.7), 0.55, "warn")
        for i in range(3):
            s.box("SignMark", (side * (10.0 + i * 2.0), 36.2, -30.5), (1.0, 3.4, 0.2), "accent")
    # Apron in front of the gates, on the upper deck.
    for i in range(16):
        s.box("ApronStripe", (-37.5 + i * 5.0, 0.12, -32.0), (5.0, 0.3, 1.2), "warn" if i % 2 == 0 else "dark")


def _rack_weapon(s, kind, x, y, z):
    """One weapon on a shelf: cannon, missile box or beam emitter."""
    if s.lod == "LOD2":
        s.box("RackGun", (x, y, z), (7.0, 2.6, 3.0), "accent" if kind == 1 else "hull")
        return
    if kind == 0:
        s.box("GunBreech", (x - 2.0, y, z), (3.4, 2.8, 3.0), "accent")
        for dy in (-0.6, 0.6):
            s.cyl("GunBarrel", (x + 1.7, y + dy, z), 0.4, 4.4, "hull", axis="X", segments=6)
    elif kind == 1:
        s.box("MissileBox", (x, y, z), (6.4, 3.0, 3.2), "hull")
        for dx in (-1.8, 0.0, 1.8):
            s.box("MissileTip", (x + dx, y, z - 1.75), (1.1, 1.8, 0.4), "warn")
    else:
        s.cyl("BeamBody", (x - 1.2, y, z), 1.4, 4.6, "second", axis="X", segments=8)
        s.cyl("BeamNeck", (x + 2.1, y, z), 0.6, 2.2, "hull", axis="X", segments=6)
        s.box("BeamLens", (x + 3.5, y, z), (0.6, 1.6, 1.6), "engine")


def _spine(s):
    """Reactor block behind the decks, carrying the container platforms."""
    fine = s.lod != "LOD2"
    s.box("Spine", (0.0, -16.0, 14.0), (60.0, 32.0, 28.0), "hull")
    s.box("SpineBand", (0.0, -4.0, 14.2), (60.6, 2.4, 28.2), "accent")
    for side in (-1, 1):
        s.box("Platform", (side * 51.0, -26.6, 19.0), (43.0, 1.8, 26.6), "second")
        s.box("PlatformEdge", (side * 72.8, -26.6, 19.0), (1.2, 2.6, 27.0), "accent")
        for z in (9.0, 29.0):
            s.between("PlatformStrut", (side * 29.0, -31.0, z), (side * 66.0, -27.0, z), 0.9, "dark")
        if fine:
            s.window_row(side * 30.06, -22.0, 3.0, 25.0, side, skip=4)
    for x in (-18.0, 18.0):
        s.box("Exhaust", (x, -20.0, 28.4), (12.0, 8.0, 1.0), "dark")
        s.box("ExhaustGlow", (x, -20.0, 29.0), (9.0, 1.2, 0.3), "engine")
    if fine:
        for x in (-9.0, 9.0):
            s.cyl("Tank", (x, -32.0, 14.0), 5.0, 22.0, "second", axis="Z", segments=8)


def _roof_display(s):
    """Oversized weapon models on the roof: the landmark of the outfitter."""
    fine = s.lod != "LOD2"
    top = 40.5
    # A twin heavy cannon on a plinth, pointing forward and past the roof edge.
    s.box("Plinth", (0.0, top + 1.3, -6.0), (14.0, 2.6, 18.0), "dark")
    s.box("CannonBreech", (0.0, top + 5.8, -4.0), (11.0, 6.6, 14.0), "accent")
    s.box("CannonCap", (0.0, top + 9.4, -2.0), (7.0, 1.2, 8.0), "second")
    for x in (-2.8, 2.8):
        s.cyl("CannonBarrel", (x, top + 6.0, -22.0), 1.5, 23.0, "hull", axis="Z", segments=8)
        s.cyl("CannonMuzzle", (x, top + 6.0, -34.0), 2.1, 3.0, "dark", axis="Z", segments=8)
        if fine:
            s.cyl("CannonSleeve", (x, top + 6.0, -15.0), 2.0, 4.0, "second", axis="Z", segments=8)
    # Missile rack on the left, mining beam on the right of the roof.
    s.box("PodStand", (-15.0, top + 2.0, -13.0), (4.0, 4.0, 6.0), "dark")
    s.box("MissilePod", (-15.0, top + 6.0, -13.0), (9.0, 5.0, 12.0), "hull")
    s.box("MissilePodBand", (-15.0, top + 6.0, -13.0), (9.3, 5.3, 2.0), "accent")
    s.box("BeamStand", (15.0, top + 2.0, -13.0), (4.0, 4.0, 6.0), "dark")
    s.cyl("BeamModel", (15.0, top + 6.0, -12.0), 3.0, 11.0, "second", axis="Z", segments=8)
    s.cyl("BeamTip", (15.0, top + 6.0, -20.0), 1.2, 6.0, "hull", axis="Z", segments=8)
    s.box("BeamGlow", (15.0, top + 6.0, -23.4), (1.8, 1.8, 0.9), "engine")
    if fine:
        for x in (-16.8, -13.2):
            for y in (4.8, 7.2):
                s.box("Warhead", (x, top + y, -19.3), (1.8, 1.4, 0.8), "warn")
    # Two display missiles standing at the front corners.
    for x in (-33.0, 33.0):
        s.cyl("StandBase", (x, top + 1.0, -18.0), 4.2, 2.0, "dark", axis="Y", segments=8)
        s.cyl("StandMissile", (x, top + 10.0, -18.0), 2.4, 16.0, "hull", axis="Y", segments=8)
        s.cyl("StandBand", (x, top + 13.0, -18.0), 2.6, 2.4, "accent", axis="Y", segments=8)
        s.cyl("StandTip", (x, top + 20.5, -18.0), 2.4, 5.0, "accent", axis="Y", segments=8, radius_top=0.3)
        s.box("StandFins", (x, top + 4.0, -18.0), (8.0, 4.0, 0.7), "accent")
        s.box("StandFins", (x, top + 3.9, -18.0), (0.7, 3.6, 8.0), "accent")
    # Office with mast behind the models.
    s.box("Office", (0.0, top + 3.2, 20.0), (24.0, 6.4, 12.0), "hull")
    s.box("OfficeGlass", (0.0, top + 3.8, 20.0), (24.3, 1.8, 12.3), "canopy")
    s.box("OfficeRoof", (0.0, top + 6.8, 20.0), (26.0, 1.0, 14.0), "accent")
    s.between("Mast", (7.0, top + 7.0, 21.0), (7.0, top + 19.0, 21.0), 0.5, "dark")
    s.box("MastLight", (7.0, top + 19.4, 21.0), (1.2, 1.2, 1.2), "engine")


def _arm_root(s, side):
    s.box("ArmRoot", (side * 41.5, ARM_Y, 0.0), (4.0, 17.0, 13.6), "second")
    s.box("ArmRootTrim", (side * 43.6, ARM_Y, 0.0), (0.6, 14.0, 12.4), "accent")


def _gripper(s, x, y, z):
    """A jointed mounting arm: post on the dock arm, jib over the berth (above
    the 16 units a docked ship may use) and a claw holding a weapon."""
    detail = s.lod == "LOD0"
    shoulder, elbow, wrist = (x, y + 27.0, z), (x, y + 32.0, z + 18.0), (x, y + 25.0, z + 36.0)
    s.box("GripperFoot", (x, y + 6.0, z), (8.0, 2.4, 8.0), "second")
    s.box("GripperPost", (x, y + 16.5, z), (4.4, 21.0, 4.4), "hull")
    s.between("GripperBoom", shoulder, elbow, 2.3, "accent")
    s.between("GripperFore", elbow, wrist, 1.8, "hull")
    s.box("GripperHead", (x, y + 23.8, z + 36.0), (10.0, 2.4, 6.0), "accent")
    # The held weapon, with its barrel along the docked ship.
    s.box("HeldBreech", (x, y + 19.2, z + 36.0), (4.6, 3.6, 7.0), "second")
    s.cyl("HeldBarrel", (x, y + 19.2, z + 27.5), 0.9, 10.0, "dark", axis="Z", segments=6)
    for side in (-1, 1):
        s.box("Claw", (x + side * 3.6, y + 20.4, z + 36.0), (1.2, 5.6, 3.0), "warn")
        if s.lod != "LOD2":
            s.box("ClawTip", (x + side * 2.9, y + 17.6, z + 36.0), (2.2, 0.8, 3.0), "warn")
    if s.lod == "LOD2":
        return
    for name, point, radius in (("Shoulder", shoulder, 3.0), ("Elbow", elbow, 2.4), ("Wrist", wrist, 1.9)):
        s.cyl(name, point, radius, 5.0, "second", axis="X", segments=8)
    s.box("Counterweight", (x, y + 27.0, z - 5.0), (5.0, 4.0, 5.0), "dark")
    if detail:
        s.between("GripperPiston", (x, y + 20.0, z + 1.6), (x, y + 29.0, z + 8.0), 0.6, "dark")
        s.between("GripperCable", (x + 1.8, y + 29.0, z), (x + 1.8, y + 34.0, z + 18.0), 0.25, "dark")
        s.box("GripperLamp", (x, y + 25.4, z + 39.1), (1.2, 0.8, 0.4), "window")
        s.box("WorkLight", (x, y + 22.4, z + 36.0), (2.0, 0.3, 2.0), "window")
