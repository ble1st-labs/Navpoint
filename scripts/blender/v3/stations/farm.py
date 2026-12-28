"""Farm (docs/station-design.md K): three glowing greenhouse domes in a row on
a garden slab, four bays below, a freight arm to each side, water tanks under
the core."""
import math

from stations import common

ACCENT = "#8BC34A"
# Violet grow light; not emissive, it tints the glazing next to the green.
VIOLET = "#9C6ADE"

DOMES = (-48.0, 0.0, 48.0)
DOME_R, DOME_BASE, DOME_H, SLAB_TOP = 22.0, 18.0, 22.0, 10.0

LAYOUT = {
    "decks": [(0.0, -20.0, -40.0), (0.0, -4.0, -40.0)],
    "arms": [{"x0": 30.0, "x1": 210.0, "y": -24.0, "z": 8.0},
             {"x0": -30.0, "x1": -210.0, "y": -24.0, "z": 8.0}],
    "turrets": [("S", x, SLAB_TOP, z) for x in (-70.0, 70.0) for z in (-20.0, 20.0)],
    # Four on the cargo wings beside the domes, four slung under the lower deck.
    "containers": [(x, 15.9, 0.0, 0.0) for x in (-102.0, -88.0, 88.0, 102.0)]
    + [(x, -35.0, -18.0, 0.0) for x in (-46.0, -32.0, 32.0, 46.0)],
    "projectors": [(70.2, 14.0, 0.0, (1, 0, 0)), (-70.2, 14.0, 0.0, (-1, 0, 0)),
                   (62.0, 7.0, -28.0, (0, 0, -1)), (-62.0, 7.0, -28.0, (0, 0, -1))],
    "hull": [((-30.0, -30.0, 0.0), (30.0, 4.0, 22.0)),
             ((-80.0, 4.0, -28.0), (80.0, 10.0, 28.0)),
             ((-70.0, 10.0, -22.0), (70.0, 40.0, 22.0)),
             ((80.0, 7.0, -13.0), (110.0, 22.0, 13.0)),
             ((-110.0, 7.0, -13.0), (-80.0, 22.0, 13.0)),
             ((-27.0, -48.0, -1.0), (27.0, -30.0, 17.0)),
             ((25.5, -42.0, -31.0), (52.5, -28.0, -5.0)),
             ((-52.5, -42.0, -31.0), (-25.5, -28.0, -5.0))],
}


def build(s):
    s.paint["violet"] = VIOLET
    common.assemble(s, LAYOUT, body)


def dome(s, cx, height):
    """Drum with a lit plant deck, a faceted glazed cupola and a lantern."""
    lod = s.lod
    sides = {"LOD0": 12, "LOD1": 12, "LOD2": 8}[lod]
    levels = (0.0, 30.0, 54.0, 72.0) if lod != "LOD2" else (0.0, 42.0, 72.0)

    def point(i, level, lift=0.0):
        a, e = i * 2.0 * math.pi / sides, math.radians(level)
        r = (DOME_R + lift) * math.cos(e)
        return (cx + r * math.cos(a), DOME_BASE + (height + lift) * math.sin(e), r * math.sin(a))

    s.cyl("Drum", (cx, (SLAB_TOP + DOME_BASE) / 2, 0.0), DOME_R, DOME_BASE - SLAB_TOP, "hull",
          axis="Y", segments=12)
    s.cyl("DrumFoot", (cx, SLAB_TOP + 0.7, 0.0), DOME_R + 0.8, 1.6, "second", axis="Y", segments=12)
    s.cyl("DrumLip", (cx, DOME_BASE, 0.0), DOME_R + 0.9, 1.2, "accent", axis="Y", segments=12)
    s.cyl("GrowLight", (cx, 15.2, 0.0), DOME_R + 0.15, 2.0, "window", axis="Y", segments=12)
    if lod != "LOD2":
        for i in range(12):
            a = i * math.pi / 6.0
            s.between("Mullion", (cx + (DOME_R + 0.2) * math.cos(a), 13.8, (DOME_R + 0.2) * math.sin(a)),
                      (cx + (DOME_R + 0.2) * math.cos(a), 16.6, (DOME_R + 0.2) * math.sin(a)), 0.45, "second")
    # Glazing: plant light shines green and violet, a few panes are lit warm.
    paints = (("accent", "window", "violet", "accent", "window", "accent"),
              ("glass", "accent", "glass", "violet", "accent", "window"),
              ("glass", "glass", "window", "glass", "accent", "glass"))
    for ring, (low, high) in enumerate(zip(levels, levels[1:])):
        for i in range(sides):
            row = paints[ring]
            s.quad("Pane", [point(i, low), point(i, high), point(i + 1, high), point(i + 1, low)],
                   row[(i + ring + int(cx // 48)) % len(row)])
    if lod != "LOD2":
        for i in range(sides):
            for low, high in zip(levels, levels[1:]):
                s.between("Rib", point(i, low, 0.15), point(i, high, 0.15), 0.55, "hull")
            for level in levels[1:-1]:
                s.between("Hoop", point(i, level, 0.15), point(i + 1, level, 0.15), 0.4, "hull")
    top = DOME_BASE + height * math.sin(math.radians(72.0))
    cap = DOME_R * math.cos(math.radians(72.0))
    s.cyl("Crown", (cx, top + 0.3, 0.0), cap + 0.6, 1.2, "second", axis="Y", segments=12)
    s.cyl("Lantern", (cx, top + 1.7, 0.0), cap * 0.6, 1.8, "window", axis="Y", segments=8)
    s.cyl("LanternCap", (cx, top + 3.2, 0.0), cap * 0.8, 1.2, "accent", radius_top=1.2, axis="Y", segments=8)


def body(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    # Garden slab on the upper deck, carrying the domes and the turrets.
    s.box("Slab", (0.0, 7.0, 0.0), (160.0, 6.0, 56.0), "second")
    for z in (-28.0, 28.0):
        s.box("SlabStripe", (0.0, 8.6, z), (158.0, 1.2, 0.3), "accent")
    for x in DOMES:
        dome(s, x, DOME_H + (3.0 if x == 0.0 else 0.0))
    # Glazed walkways between the domes.
    for x in (-24.0, 24.0):
        s.box("Link", (x, 13.5, 0.0), (8.0, 6.0, 8.0), "hull")
        s.box("LinkGlass", (x, 14.2, 0.0), (7.0, 2.0, 8.3), "window")
    # Core behind the decks: holds the arms, the slab and the water plant.
    s.box("Core", (0.0, -13.0, 11.0), (60.0, 34.0, 22.0), "hull")
    s.box("CoreBand", (0.0, -12.0, 11.0), (61.0, 2.0, 22.6), "accent")
    for side in (-1, 1):
        s.box("ProjectorMount", (side * 69.4, 14.0, 0.0), (1.6, 5.4, 5.4), "second")
        s.box("ArmRoot", (side * 30.0, -24.0, 8.0), (6.0, 14.0, 14.0), "second")
        # Struts carry the slab ends and the cargo wings.
        s.between("SlabStrut", (side * 76.0, 5.0, 8.0), (side * 29.0, -8.0, 8.0), 1.6, "second")
        s.between("SlabStrut", (side * 74.0, 5.0, -20.0), (side * 51.0, -8.0, -20.0), 1.3, "second")
        s.box("Wing", (side * 95.0, 8.6, 0.0), (32.0, 2.4, 26.0), "second")
        s.box("WingSpar", (side * 92.0, 6.4, 0.0), (28.0, 2.4, 4.0), "dark")
        s.between("WingStrut", (side * 106.0, 7.0, 0.0), (side * 78.0, 4.6, 0.0), 1.0, "dark")
        s.between("WingBrace", (side * 104.0, 7.0, 4.0), (side * 30.0, -18.0, 12.0), 1.0, "second")
        # Cradles of the containers slung under the lower deck.
        for x in (side * 32.0, side * 46.0):
            for z in (-28.0, -8.0):
                for dx in (-6.4, 6.4):
                    s.between("Sling", (x + dx, -28.0, z), (x + dx, -40.4, z), 0.35, "dark")
        # Window bands beside the bays.
        if fine:
            for y in (-20.0, -4.0):
                for dz in (-1.8, 1.8):
                    s.box("BayBand", (side * 46.5, y + dz, -40.05), (8.0, 0.7, 0.2), "window")
                s.window_row(side * 52.06, y + 1.0, -36.0, -6.0, side, skip=5)
    # Water tanks under the core with their risers to the domes.
    for side in (-1, 1):
        x = side * 17.0
        s.cyl("Tank", (x, -39.0, 8.0), 9.0, 10.0, "hull", axis="Y", segments=10)
        s.cyl("TankTop", (x, -32.0, 8.0), 9.0, 4.0, "second", radius_top=4.0, axis="Y", segments=10)
        s.cyl("TankFoot", (x, -46.0, 8.0), 4.0, 4.0, "second", radius_top=9.0, axis="Y", segments=10)
        s.cyl("WaterBand", (x, -39.0, 8.0), 9.3, 2.4, "engine", axis="Y", segments=10)
        s.between("Riser", (side * 12.0, -32.0, 14.0), (side * 12.0, -28.0, 23.0), 1.1, "accent")
        s.between("Riser", (side * 12.0, -28.0, 23.0), (side * 12.0, 5.0, 23.0), 1.1, "accent")
    s.between("TankPipe", (-10.0, -41.0, 8.0), (10.0, -41.0, 8.0), 1.4, "dark")
    # Rear face of the core: control room and crew windows.
    s.box("Control", (0.0, -2.0, 22.2), (18.0, 4.0, 0.5), "canopy")
    if fine:
        for y in (-22.0, -18.0):
            for x in range(-8, 9, 4):
                s.box("RearWindow", (float(x), y, 22.05), (1.8, 1.0, 0.2), "window")
        # Farm sign on the slab front: a sprout.
        s.box("Sprout", (0.0, 6.6, -28.1), (0.8, 4.0, 0.2), "accent")
        for side in (-1, 1):
            s.between("Leaf", (side * 0.2, 6.8, -28.2), (side * 3.4, 8.8, -28.2), 0.7, "accent")
        for side in (-1, 1):
            for i in range(12):
                s.box("SlabWindow", (side * (10.0 + i * 3.6), 6.4, -28.05), (1.8, 1.0, 0.2), "window")
                s.box("SlabWindow", (side * (10.0 + i * 3.6), 6.4, 28.05), (1.8, 1.0, 0.2), "window")
    if detail:
        # Open planter trays with lamps on the free corners of the slab.
        for side in (-1, 1):
            for z in (-9.0, -3.0, 3.0, 9.0):
                s.box("Planter", (side * 75.0, 10.4, z), (7.0, 1.2, 4.0), "dark")
                s.box("Crop", (side * 75.0, 11.3, z), (6.2, 0.8, 3.2), "accent")
            for x in (25.0, 55.0, 62.0):
                s.box("Vent", (side * x, 10.6, -24.0), (4.0, 1.4, 4.0), "dark")
                s.box("Hatch", (side * x, 10.15, 24.0), (3.0, 0.4, 3.0), "dark")
