"""Bergungsstation (design.md §4.15): core tower, two horizontal bays and a
pod bay in the front face, an enclosed dock arm to +X, storage hall and
radiators to -X.  Mirrored in crates/simulation/src/pod_beam.rs and
crates/game/src/docks.rs.

Not converted yet: `legacy` means that the body below models everything,
collision boxes included, and LAYOUT only carries the data for the game.  The
rebuild drops `legacy` and `berths` (docs/station-design.md §11, §12)."""
import math

from stations import common

ACCENT = "#3F9E6B"
# Height of one deck, the pitch of the window rows.
DECK = 3.0


def _front_bay(x, door, name):
    return {"name": name, "approach": (x, -18.7, -130.0), "rest": (x, -18.7, -49.0), "yaw": math.pi,
            "door": door, "class": "Scout", "clamps": False}


def _ring(step):
    angle = step * math.pi / 4.0
    out = (math.cos(angle), 0.0, math.sin(angle))
    return (out[0] * 22.0, 24.0, out[2] * 22.0, out)


LAYOUT = {
    "legacy": True,
    "berths": [
        _front_bay(-26.0, 0, "Bucht 2"),
        _front_bay(26.0, 1, "Bucht 1"),
        # Alongside, port side to the arm, bow to +X.
        {"name": "Dockarm", "approach": (112.0, 0.0, 110.0), "rest": (112.0, 0.0, 46.0), "yaw": -math.pi / 2.0,
         "door": None, "class": "Hauler", "clamps": True},
    ],
    "turrets": [("S", 46.0, 7.0, -30.0), ("S", -46.0, 7.0, -30.0), ("S", 0.0, 46.0, 14.0), ("S", 0.0, -42.0, 0.0)],
    # The tractor ring around the core, one head above, one below, one in front.
    "projectors": [_ring(step) for step in range(8)]
                  + [(0.0, 66.0, 0.0, (0, 1, 0)), (0.0, -46.0, 0.0, (0, -1, 0)), (0.0, 3.0, -70.5, (0, 0, -1))],
    "hull": [((-18.0, -42.0, -18.0), (18.0, 48.0, 18.0)),
             ((-54.0, -27.0, -72.0), (54.0, 7.0, -16.0)),
             ((16.0, -6.0, 4.0), (182.0, 6.0, 16.0)),
             ((-86.0, -17.0, -12.0), (-16.0, 17.0, 32.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def station_door(s, x, floor, z, facing):
    """A crew door as a scale reference; `facing` is the wall it sits in."""
    if facing == "x":
        s.box("DoorFrame", (x, floor + 1.7, z), (0.14, 3.4, 2.4), "accent")
        s.box("DoorLeaf", (x, floor + 1.55, z), (0.22, 3.0, 1.8), "dark")
        s.box("DoorWindow", (x, floor + 2.4, z), (0.28, 0.6, 0.8), "window")
    else:
        s.box("DoorFrame", (x, floor + 1.7, z), (2.4, 3.4, 0.14), "accent")
        s.box("DoorLeaf", (x, floor + 1.55, z), (1.8, 3.0, 0.22), "dark")
        s.box("DoorWindow", (x, floor + 2.4, z), (0.8, 0.6, 0.28), "window")


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    # Core tower with walkways, control ring, dishes and antennas.
    s.cyl("Core", (0.0, 2.5, 0.0), 16.0, 85.0, "hull", axis="Y", segments=8)
    for y in (-30.0, 10.0, 40.0):
        s.cyl("CoreBand", (0.0, y, 0.0), 16.5, 1.6, "second", axis="Y", segments=8)
    for y in (-20.0, 15.0, 37.0):
        s.cyl("Walkway", (0.0, y, 0.0), 19.0, 0.6, "dark", axis="Y", segments=8)
        if fine:
            s.cyl("Handrail", (0.0, y + 1.4, 0.0), 19.0, 0.2, "second", axis="Y", segments=8)
    s.cyl("ControlRing", (0.0, 31.5, 0.0), 17.2, 3.4, "canopy", axis="Y", segments=8)
    s.cyl("Crown", (0.0, 46.0, 0.0), 11.0, 3.0, "second", axis="Y", segments=8)
    s.cyl("Mast", (0.0, 55.0, 0.0), 1.2, 16.0, "dark", axis="Y", segments=8)
    for x, z, top in ((-5.0, 3.0, 66.0), (4.0, -4.0, 60.0), (7.0, 5.0, 56.0)):
        s.between("Antenna", (x, 46.0, z), (x, top, z), 0.35)
    for x, z, y in ((-8.0, -4.0, 52.0), (8.0, 2.0, 50.0)):
        s.between("DishPost", (x, 47.0, z), (x, y, z), 0.5)
        s.cyl("Dish", (x, y, z - 0.8), 3.4, 0.7, "hull", radius_top=1.6, segments=8)
    for side in (-1, 1):
        s.box("WindowSpine", (side * 15.6, -8.0, 0.0), (1.0, 68.0, 8.0), "second")
        if fine:
            for level in range(-12, 11):
                if level % 6:
                    s.window_row(side * 16.16, -8.0 + level * DECK, -3.2, 3.2, side, skip=9)
    if fine:
        for x in (-6.0, 6.0):
            s.between("CorePipe", (x, -38.0, 15.4), (x, 44.0, 15.4), 0.7)
        for y in (-32.0, 3.0, 24.0):
            s.box("Hatch", (0.0, y, 14.95), (3.2, 4.2, 0.4), "dark")
    # Tractor ring: projectors all around.
    for step in range(8):
        angle = step * math.pi / 4.0
        dx, dz = math.cos(angle), math.sin(angle)
        s.between("BeamStrut", (dx * 13.0, 24.0, dz * 13.0), (dx * 21.0, 24.0, dz * 21.0), 1.1, "second")
        s.cyl("BeamHead", (dx * 22.0, 24.0, dz * 22.0), 1.9, 1.8, "accent", radius_top=1.3, axis="Y", segments=8)
        s.box("BeamLens", (dx * 23.6, 24.0, dz * 23.6), (0.9, 0.9, 0.9), "engine")
    s.box("BeamHeadTop", (0.0, 65.0, 0.0), (2.6, 2.0, 2.6), "accent")
    s.box("BeamHeadBottom", (0.0, -45.0, 0.0), (3.4, 2.4, 3.4), "accent")
    # Tanks and reactor under the core.
    for x in (-9.0, 9.0):
        for z in (-8.0, 8.0):
            s.cyl("Tank", (x, -34.0, z), 5.0, 10.0, "second", axis="Y", segments=8)
    s.cyl("Reactor", (0.0, -41.0, 0.0), 8.0, 7.0, "dark", axis="Y", segments=8)
    s.cyl("ReactorGlow", (0.0, -41.0, 0.0), 8.4, 1.2, "engine", axis="Y", segments=8)
    # Hangar block: layers around the openings.  Front bays x +-26, y -23..-12;
    # pod bay x +-8, y -10..0.
    s.box("LowerFloor", (0.0, -24.0, -43.0), (104.0, 2.0, 54.0), "second")
    s.box("LowerBack", (0.0, -17.5, -23.0), (104.0, 11.0, 14.0), "hull")
    for x, width in ((0.0, 21.0), (-46.75, 10.5), (46.75, 10.5)):
        s.box("LowerWall", (x, -17.5, -50.0), (width, 11.0, 40.0), "hull")
    s.box("MidPlate", (0.0, -11.0, -43.0), (104.0, 2.0, 54.0), "second")
    s.box("PodBack", (0.0, -5.0, -30.5), (104.0, 10.0, 29.0), "hull")
    for side in (-1, 1):
        s.box("PodSide", (side * 30.0, -5.0, -57.5), (44.0, 10.0, 25.0), "hull")
    s.box("Roof", (0.0, 2.5, -43.0), (104.0, 5.0, 54.0), "hull")
    # Mouth frames with warning stripes above and below (flush, the leaves
    # slide across them).
    for c, width, low, high in ((-26.0, 31.0, -23.0, -12.0), (26.0, 31.0, -23.0, -12.0), (0.0, 16.0, -10.0, 0.0)):
        count = int(width // 2)
        for i in range(count):
            x = c - width / 2 + (i + 0.5) * width / count
            paint = "warn" if i % 2 == 0 else "dark"
            for y in (low - 0.6, high + 0.6):
                s.box("Stripe", (x, y, -69.95), (width / count, 0.8, 0.2), paint)
        if fine:
            for side in (-1, 1):
                for y in (low + 1.5, (low + high) / 2, high - 1.5):
                    s.box("MouthLamp", (c + side * (width / 2 + 1.4), y, -70.1), (0.8, 0.8, 0.3), "engine")
    # Inside the front bays: guide lines, lamps, catwalks, hoses and doors.
    for c in (-26.0, 26.0):
        if not fine:
            continue
        for side in (-1, 1):
            wall = c + side * 15.42
            s.box("LowerStripe", (c + side * 12.6, -22.9, -50.0), (0.5, 0.12, 36.0), "accent")
            for z in (-64.0, -54.0, -44.0, -34.0):
                s.box("LowerLamp", (wall, -13.4, z), (0.2, 0.6, 3.0), "window")
                s.box("LowerFloorLamp", (c + side * 8.0, -22.88, z), (0.8, 0.12, 0.8), "window")
            s.box("Catwalk", (c + side * 14.6, -18.6, -50.0), (1.7, 0.2, 39.0), "dark")
            s.box("CatRail", (c + side * 13.8, -17.4, -50.0), (0.14, 0.14, 39.0), "accent")
            s.between("Hose", (wall - side * 0.3, -21.8, -68.0), (wall - side * 0.3, -21.8, -31.0), 0.35)
            for z in (-59.0, -38.0):
                station_door(s, wall, -23.0, z, "x")
                station_door(s, wall - side * 0.04, -18.5, z + 6.0, "x")
        for x in (c - 8.0, c + 8.0):
            station_door(s, x, -23.0, -30.05, "z")
        s.box("BayOffice", (c, -15.0, -30.1), (9.0, 2.6, 0.24), "canopy")
    # Pod bay: cradles for four capsules and a door at the back.
    for x in (-4.0, 4.0):
        for z in (-50.0, -61.0):
            s.box("PodCradle", (x, -8.9, z), (5.4, 0.5, 7.0), "dark")
            if fine:
                s.box("PodCradleLamp", (x, -8.6, z), (1.0, 0.14, 1.0), "engine")
    if fine:
        station_door(s, 0.0, -10.0, -45.1, "z")
        for side in (-1, 1):
            for z in (-64.0, -52.0):
                s.box("PodLamp", (side * 7.9, -2.0, z), (0.2, 0.6, 3.0), "window")
    s.cyl("ProjectorRim", (0.0, 3.0, -70.2), 2.4, 0.4, "accent", segments=8)
    s.cyl("ProjectorSocket", (0.0, 3.0, -70.45), 1.7, 0.3, "dark", segments=8)
    # Front face: bay numbers, salvage emblem, control room windows.
    # Seen from the front +X is on the left, so the digits are built mirrored.
    for c, number in ((26.0, 1), (-26.0, 2)):
        if number == 1:
            s.box("Digit", (c, -5.0, -70.1), (1.1, 7.0, 0.2), "warn")
            s.box("Digit", (c + 1.0, -2.3, -70.1), (1.6, 1.1, 0.2), "warn")
        else:
            for y in (-2.0, -5.0, -8.0):
                s.box("Digit", (c, y, -70.1), (4.0, 1.0, 0.2), "warn")
            s.box("Digit", (c - 1.5, -3.5, -70.1), (1.0, 2.0, 0.2), "warn")
            s.box("Digit", (c + 1.5, -6.5, -70.1), (1.0, 2.0, 0.2), "warn")
    for side in (-1, 1):
        x = side * 44.0
        for i in range(8):
            angle = i * math.pi / 4.0
            s.box("Emblem", (x + math.cos(angle) * 3.4, -4.0 + math.sin(angle) * 3.4, -70.1), (1.5, 1.5, 0.2), "accent")
        s.box("EmblemCross", (x, -4.0, -70.1), (3.8, 1.0, 0.2), "accent")
        s.box("EmblemCross", (x, -4.0, -70.1), (1.0, 3.8, 0.2), "accent")
        for y in (-18.0, -6.0, 2.0):
            s.window_row(side * 52.06, y, -66.0, -20.0, side, skip=4)
        s.box("DeckStripe", (side * 52.06, -11.0, -43.0), (0.2, 1.4, 52.0), "accent")
    for x in (-18.0, -13.0, -8.0, 8.0, 13.0, 18.0):
        s.box("ControlWindow", (x, 2.4, -70.05), (3.6, 1.8, 0.2), "canopy")
    # Deck structures: hatches, vents, containers and two cranes.
    for x in (-36.0, -12.0, 12.0, 36.0):
        s.box("DeckPlate", (x, 5.1, -58.0), (16.0, 0.3, 14.0), "second")
    for x, z, paint in ((-42.0, -30.0, "ore"), (-33.0, -30.0, "second"), (-37.5, -30.0, "accent"),
                        (34.0, -28.0, "ore"), (43.0, -28.0, "second")):
        high = 9.6 if paint == "accent" else 6.6
        s.box("CargoStack", (x, high, z), (8.0, 3.0, 12.0), paint)
    for side in (-1, 1):
        s.between("CranePost", (side * 20.0, 5.0, -30.0), (side * 20.0, 13.0, -30.0), 1.4, "second")
        s.between("CraneJib", (side * 20.0, 12.6, -30.0), (side * 24.0, 12.6, -56.0), 1.0, "warn")
        s.between("CraneLine", (side * 24.0, 12.6, -56.0), (side * 24.0, 7.0, -56.0), 0.16)
    if detail:
        for x in (-28.0, -8.0, 8.0, 28.0):
            s.box("Vent", (x, 5.7, -40.0), (5.0, 1.4, 5.0), "dark")
            s.box("DeckHatch", (x, 5.15, -22.0), (3.0, 0.3, 3.0), "dark")
    # Dock arm: a closed tube with rings, windows, pipes and a control head.
    s.cyl("ArmTube", (98.0, 0.0, 10.0), 5.4, 164.0, "hull", axis="X", segments=8)
    for i in range(7):
        x = 18.0 + i * 27.0
        s.cyl("ArmRing", (x, 0.0, 10.0), 6.1, 1.8, "second", axis="X", segments=8)
        s.box("ArmLight", (x, 6.0, 10.0), (0.9, 0.6, 0.9), "engine")
    for side in (-1, 1):
        s.box("ArmBelt", (98.0, 0.9, 10.0 + side * 5.0), (160.0, 1.7, 0.1), "dark")
        if fine:
            for i in range(48):
                x = 22.0 + i * 3.3
                if (x - 18.0) % 27.0 > 2.0:
                    s.box("ArmWindow", (x, 0.9, 10.0 + side * 5.09), (1.4, 0.9, 0.08), "window")
    s.between("ArmPipe", (18.0, 5.5, 8.4), (178.0, 5.5, 8.4), 0.8)
    s.between("ArmPipe", (18.0, 5.5, 11.6), (178.0, 5.5, 11.6), 0.5)
    s.box("ArmStripe", (98.0, -4.98, 10.0), (160.0, 0.2, 1.8), "accent")
    s.box("ArmHead", (184.0, 0.0, 10.0), (8.0, 11.0, 13.0), "hull")
    s.box("ArmHeadGlass", (184.0, 2.0, 10.0), (8.3, 2.6, 13.3), "canopy")
    s.box("ArmHeadCap", (184.0, 6.0, 10.0), (6.0, 1.0, 10.0), "accent")
    # Clamp mounts and the airlock collar on the berth side; the moving parts
    # are drawn by the game.
    for x in (46.0, 164.0):
        s.box("ClampMount", (x, 0.0, 15.0), (5.0, 7.0, 1.4), "dark")
    s.cyl("AirlockCollar", (156.0, -2.0, 15.0), 3.2, 1.2, "accent", segments=8)
    # Storage hall for salvaged parts with a roller door.
    s.box("Hall", (-30.0, -3.0, 14.0), (28.0, 22.0, 30.0), "hull")
    s.box("HallRoof", (-30.0, 8.6, 14.0), (24.0, 1.6, 26.0), "second")
    s.box("RollerDoor", (-31.0, -5.0, -1.1), (18.0, 16.0, 0.3), "second")
    for i in range(8):
        s.box("RollerSlat", (-31.0, -12.0 + i * 2.0, -1.3), (18.0, 0.3, 0.2), "dark")
    for side in (-1, 1):
        s.box("RollerPost", (-31.0 + side * 9.6, -5.0, -1.3), (1.0, 17.0, 0.4), "warn")
    station_door(s, -19.0, -14.0, -1.2, "z")
    # Three radiator panels on a boom.
    s.between("RadiatorBoom", (-44.0, 0.0, 14.0), (-84.0, 0.0, 14.0), 2.2, "second")
    for x in (-54.0, -67.0, -80.0):
        s.box("Radiator", (x, 0.0, 14.0), (9.0, 0.8, 32.0), "dark")
        if fine:
            for z in (2.0, 8.0, 14.0, 20.0, 26.0):
                s.box("RadiatorFin", (x, 0.55, z), (8.4, 0.3, 1.2), "second")
    s.collision([((0, 2.5, 0), (30, 85, 30)), ((0, -10, -43), (104, 30, 54)), ((100, 0, 10), (170, 11, 11)),
                 ((-50, -3, 14), (68, 24, 32))])
