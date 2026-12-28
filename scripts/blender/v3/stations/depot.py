"""Versorgungsdepot (docs/station-design.md G): a pump house with one bay deck,
a row of three spherical tanks above and below it on lattice girders, four
tapping arms (two per side, y +-24) and container platforms on the spine."""
import math

from stations import common

ACCENT = "#2AA6A1"

FACE = -30.0
TANK_R, TANK_Y = 14.0, 54.0
TANK_X = (-40.0, 0.0, 40.0)
ARM_Y = 24.0
# Ring colour per ware: fuel, water, coolant, energy cells.
FUEL, WATER, COOLANT, CELLS = "warn", "canopy", "accent", "ore"
RINGS = {1: (FUEL, WATER, COOLANT), -1: (CELLS, FUEL, WATER)}

LAYOUT = {
    "decks": [(0.0, 0.0, FACE)],
    "arms": [{"x0": sx * 15.0, "x1": sx * 185.0, "y": sy * ARM_Y, "z": 0.0}
             for sx in (1.0, -1.0) for sy in (1.0, -1.0)],
    "turrets": [("S", sx * 80.0, 0.0, sz * 20.0) for sx in (1.0, -1.0) for sz in (1.0, -1.0)],
    "containers": [(x, 0.0, 23.0, 0.0) for x in (-36.0, -12.0, 12.0, 36.0)]
                  + [(sx * 66.0, 0.0, sz * 16.0, 0.0) for sx in (1.0, -1.0) for sz in (1.0, -1.0)],
    "projectors": [(84.0, 0.0, 0.0, (1, 0, 0)), (-84.0, 0.0, 0.0, (-1, 0, 0)),
                   (0.0, 0.0, 10.0, (0, 0, 1))],
    "hull": [((-54.0, 40.0, -14.0), (54.0, 68.0, 14.0)),
             ((-54.0, -68.0, -14.0), (54.0, -40.0, 14.0)),
             ((-44.0, 8.0, -7.0), (44.0, 40.0, 7.0)),
             ((-44.0, -40.0, -7.0), (44.0, -8.0, 7.0)),
             ((-84.0, -7.5, -28.0), (-52.0, 1.0, 28.0)),
             ((52.0, -7.5, -28.0), (84.0, 1.0, 28.0)),
             ((-48.0, -8.0, 10.0), (48.0, 7.0, 35.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def tank(s, x, y, ring):
    """A sphere stacked from frusta, with the ware's ring around the equator."""
    steps = {"LOD0": 6, "LOD1": 4, "LOD2": 2}[s.lod]
    lats = [math.radians(-75.0 + 150.0 * i / steps) for i in range(steps + 1)]
    for a, b in zip(lats, lats[1:]):
        low, high = TANK_R * math.sin(a), TANK_R * math.sin(b)
        s.cyl("Sphere", (x, y + (low + high) / 2, 0.0), TANK_R * math.cos(a), high - low, "hull",
              axis="Y", segments=12, radius_top=TANK_R * math.cos(b))
    s.cyl("WareRing", (x, y, 0.0), TANK_R + 0.6, 3.6, ring, axis="Y", segments=12)
    side = 1.0 if y > 0 else -1.0
    # Saddle on the girder and a valve hub at the pole.
    s.cyl("Saddle", (x, y - side * 13.6, 0.0), 6.5, 2.6, "dark", axis="Y", segments=8)
    s.cyl("Valve", (x, y + side * 14.0, 0.0), 4.0, 1.6, "second", axis="Y", segments=8)
    if s.lod == "LOD0":
        s.cyl("ValveCap", (x, y + side * 15.4, 0.0), 1.6, 1.4, ring, axis="Y", segments=8)


def girder(s, y, x0, x1, half_h, half_w, bay):
    """Lattice girder along X: four chords, frames and diagonals."""
    if s.lod == "LOD2":
        s.box("GirderCore", ((x0 + x1) / 2, y, 0.0), (x1 - x0, half_h * 2 + 0.9, half_w * 2), "dark")
        return
    for dy in (-half_h, half_h):
        for z in (-half_w, half_w):
            s.box("Chord", ((x0 + x1) / 2, y + dy, z), (x1 - x0, 0.9, 0.9), "second")
    count = max(1, round((x1 - x0) / bay))
    step = (x1 - x0) / count
    for i in range(count + 1):
        x = x0 + i * step
        for z in (-half_w, half_w):
            s.box("Post", (x, y, z), (0.8, half_h * 2, 0.8), "dark")
        if s.lod == "LOD0":
            s.box("Tie", (x, y + half_h, 0.0), (0.8, 0.6, half_w * 2), "dark")
            if i < count:
                flip = 1 if i % 2 else -1
                for z in (-half_w, half_w):
                    s.between("Brace", (x, y - flip * half_h, z), (x + step, y + flip * half_h, z), 0.35)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    for side in (1, -1):
        for x, ring in zip(TANK_X, RINGS[side]):
            tank(s, x, side * TANK_Y, ring)
        # Cradle girder carrying the tank row.
        girder(s, side * 38.0, -54.0, 54.0, 1.6, 5.0, 9.0)
        # Outer columns (lattice) from the deck to the cradle.
        for x in (-40.0, 40.0):
            for z in (-4.0, 4.0):
                s.box("Column", (x, side * 22.5, z), (2.2, 30.0, 2.2), "second")
            if fine:
                for y in (10.0, 16.0, 32.0):
                    s.box("ColumnTie", (x, side * y, 0.0), (1.4, 0.9, 8.0), "dark")
            s.cyl("ArmCollar", (x, side * ARM_Y, 0.0), 6.8, 5.0, "accent", axis="X", segments=8)
        # Central riser and the manifold the arms start from.
        s.cyl("Riser", (0.0, side * 22.5, 0.0), 5.0, 30.0, "hull", axis="Y", segments=8)
        s.box("Manifold", (0.0, side * ARM_Y, 0.0), (32.0, 13.0, 13.0), "hull")
        s.box("ManifoldBand", (0.0, side * ARM_Y, 0.0), (26.0, 2.2, 13.4), "accent")
        if fine:
            for x, ring in zip((-9.0, 0.0, 9.0), RINGS[side]):
                s.box("WareLamp", (x, side * (ARM_Y + 3.6), -6.6), (4.0, 2.0, 0.3), ring)
            for x in (-9.0, 9.0):
                s.between("FeedPipe", (x, side * 8.0, -4.0), (x, side * 37.0, -4.0), 1.2, "second")
            # Delivery pipes from the outer tanks down into the manifold.
            for x in (-40.0, 40.0):
                s.between("TankPipe", (x * 0.94, side * 39.0, -6.5), (x * 0.35, side * 28.0, -6.0), 1.0, "accent")

    # Tapping arms: fuel line, hose reel and hanging hose with nozzle at the head.
    for arm in LAYOUT["arms"]:
        sign, _ = common.arm_berth(arm)
        x0, x1, y = arm["x0"], arm["x1"], arm["y"]
        s.between("FuelLine", (x0, y + 3.5, -5.9), (x1, y + 3.5, -5.9), 0.9, "accent")
        x = x1 + sign * 4.0
        s.cyl("HoseReel", (x, y - 7.2, 0.0), 2.8, 5.0, "accent", axis="X", segments=8)
        if fine:
            for dx in (-3.0, 3.0):
                s.box("ReelCheek", (x + dx, y - 6.6, 0.0), (0.8, 4.0, 4.0), "dark")
            s.between("Hose", (x, y - 8.0, -2.4), (x, y - 13.5, -2.4), 0.6)
            s.box("Nozzle", (x, y - 14.4, -2.4), (1.6, 2.2, 1.6), "warn")

    # Outer spine with container platforms and turret cross bars.
    for sx in (-1.0, 1.0):
        girder(s, 0.0, min(sx * 51.5, sx * 82.0), max(sx * 51.5, sx * 82.0), 3.0, 3.2, 6.0)
        s.box("SpineCap", (sx * 82.75, 0.0, 0.0), (2.5, 8.0, 8.0), "hull")
        s.box("Platform", (sx * 66.0, -6.6, 0.0), (15.0, 1.6, 56.0), "second")
        s.box("TurretBar", (sx * 80.0, -1.6, 0.0), (5.0, 2.8, 50.0), "hull")
        if fine:
            for z in (-3.2, 3.2):
                s.box("PlatformPost", (sx * 66.0, -4.4, z), (1.2, 3.0, 1.2), "dark")
        for z in (-14.0, 14.0):
            s.between("PlatformStrut", (sx * 52.0, 0.0, z * 0.2), (sx * 66.0, -6.8, z), 0.8, "second")
            if fine:
                s.between("BarStrut", (sx * 72.0, 0.0, z * 0.2), (sx * 80.0, -2.6, z * 1.4), 0.7, "second")

    # Rear platform behind the deck for the delivered containers.
    s.box("RearPlatform", (0.0, -6.9, 22.5), (96.0, 2.0, 26.0), "second")
    s.box("RearLip", (0.0, -6.8, 35.8), (96.0, 2.3, 0.8), "accent")

    # Pump house on top of and under the bay deck.
    s.box("PumpHall", (0.0, 10.5, -13.0), (44.0, 5.0, 24.0), "hull")
    s.box("PumpRoof", (0.0, 13.6, -13.0), (30.0, 1.4, 18.0), "second")
    s.box("PumpGlass", (0.0, 11.0, -25.1), (30.0, 2.2, 0.3), "canopy")
    s.box("Keel", (0.0, -10.0, -12.0), (40.0, 4.2, 26.0), "dark")
    for x in (-32.0, 32.0):
        for z in (-20.0, -4.0) if fine else ():
            s.cyl("Pump", (x, 10.2, z), 4.0, 4.4, "second", axis="Y", segments=8)
            s.cyl("PumpCap", (x, 12.8, z), 2.2, 1.0, "accent", axis="Y", segments=8)
            s.cyl("Booster", (x, -10.4, z), 4.0, 5.0, "second", axis="Y", segments=8)
            s.cyl("BoosterGlow", (x, -11.0, z), 4.3, 1.0, "engine", axis="Y", segments=8)
        if fine:
            s.between("PumpPipe", (x, 11.0, -20.0), (x, 11.0, -4.0), 1.0, "dark")
            s.between("PumpPipe", (x, 11.0, -12.0), (x * 0.6, 11.0, -12.0), 1.0, "dark")
    for sx in (-1, 1):
        s.box("DeckStripe", (sx * 52.06, 0.0, -10.0), (0.2, 1.6, 38.0), "accent")
        if fine:
            for y in (4.2, -4.2):
                s.window_row(sx * 52.12, y, -26.0, 6.0, sx, skip=5)
    if detail:
        for x in (-7.5, -2.5, 2.5, 7.5):
            s.box("ControlWindow", (x, 1.6, FACE - 0.05), (3.6, 1.8, 0.2), "canopy")
        for x in (-6.0, 0.0, 6.0):
            s.box("RoofVent", (x, 14.6, -13.0), (3.6, 0.6, 12.0), "dark")
        for x in (-48.0, -24.0, 0.0, 24.0, 48.0):
            s.box("PlatformLamp", (x, -5.6, 34.6), (1.0, 0.6, 1.0), "engine")
