"""Farm (docs/station-design.md §11 und §12): ein gefasster Rückenrumpf mit
drei halb versenkten Gewächskuppeln hintereinander, Schlund im Bug, zwei Flügelkais, darunter
die Wassertanks und am Heck das Kühllager mit acht Zellen. Ein sichtbares
Förderband trägt die Ernte von den Kuppeln hinunter zu den Zellen."""
import math

from stations import common

ACCENT = "#8BC34A"
# Violet grow light; not emissive, it tints the glazing next to the green.
VIOLET = "#9C6ADE"

# The hull: (z, half width, bottom, top, chamfer).  The bow is just wide
# enough to hold the gate block, corners included.
HULL = [(-89.5, 52.5, -15.0, 16.5, 4.5), (-80.0, 52.5, -16.5, 18.0, 6.0), (-48.0, 52.5, -18.0, 18.0, 7.0),
        (-32.0, 44.5, -20.0, 18.0, 9.0), (8.0, 43.0, -21.0, 18.0, 10.0), (28.0, 39.0, -22.0, 18.0, 9.0),
        (32.0, 34.0, -24.0, 14.0, 8.0)]
# Cold store under the stern, no wider than the eight cells on its transom.
STORE = [(-4.0, 30.0, -27.0, -18.0, 3.0), (13.0, 60.2, -39.0, -20.0, 6.0), (32.0, 60.2, -39.0, -20.0, 6.0)]
# (z, radius) of the domes; their equator lies just above the roof.
DOMES = ((-68.0, 19.0), (-26.0, 23.0), (13.0, 16.0))
ROOF, EQUATOR = 18.0, 19.4
# The cupolas stand a little higher than a sphere.
RISE = 1.15
# Roof conveyors beside the domes, ramp down the stern, cross belt on the cells.
BELT_X, BELT_END = 27.5, 28.0
RAMP = ((0.0, 19.0, 31.0), (0.0, -20.4, 53.0))
CROSS_Y, CROSS_Z = -20.6, 52.5

QUAYS = [{"x0": 44.0, "x1": 250.0, "y": 16.0, "z": 8.0},
         {"x0": -44.0, "x1": -250.0, "y": 16.0, "z": 8.0}]
# Aft end of the sponsons: their raked top must not reach behind the quays.
SPONSON_END = 7.4


def _dome_boxes():
    boxes = []
    for z, r in DOMES:
        a, b, middle = 0.88 * r, 0.62 * r, EQUATOR + 0.6 * r
        boxes += [((-a, ROOF, z - a), (a, middle, z + a)), ((-b, middle, z - b), (b, EQUATOR + RISE * r + 3.0, z + b))]
    return boxes


LAYOUT = {
    "gate": (0.0, 0.0, -90.0),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {"at": (0.0, -30.0, 58.0), "field": "large",
                 "cells": common.cell_grid(0.0, -30.0, 8, 1, "cold"), "emitters": 2},
    # Up on the quay tips, down under the bow and under the cold store.
    "turrets": [common.quay_turret(QUAYS[0]), common.quay_turret(QUAYS[1]),
                ("S", 0.0, -17.2, -70.0), ("S", 0.0, -39.3, 22.0)],
    "projectors": [
        # bow, on the upper corners of the block of gates
        (44.0, 10.8, -91.7, (0, 0, -1)), (-44.0, 10.8, -91.7, (0, 0, -1)),
        # roof
        (38.0, 18.2, -77.0, (0, 1, 0)), (-38.0, 18.2, -77.0, (0, 1, 0)),
        (21.0, 18.2, -4.0, (0, 1, 0)), (-21.0, 18.2, -4.0, (0, 1, 0)),
        # keel and cold store floor
        (36.0, -16.9, -76.0, (0, -1, 0)), (-36.0, -16.9, -76.0, (0, -1, 0)),
        (40.0, -39.2, 22.0, (0, -1, 0)), (-40.0, -39.2, 22.0, (0, -1, 0)),
        # flanks
        (52.7, -1.0, -64.0, (1, 0, 0)), (-52.7, -1.0, -64.0, (-1, 0, 0)),
        (44.1, -4.0, -14.0, (1, 0, 0)), (-44.1, -4.0, -14.0, (-1, 0, 0)),
        # quay tips
        (250.2, 16.0, 0.0, (1, 0, 0)), (-250.2, 16.0, 0.0, (-1, 0, 0)),
        # stern
        (22.0, 3.0, 32.2, (0, 0, 1)), (-22.0, 3.0, 32.2, (0, 0, 1)),
    ],
    # Gate, quays, booms and cell wall come with their own boxes.
    "hull": [
        # bow around the gate block
        ((-48.0, 10.0, -89.5), (48.0, 18.0, -46.0)),
        ((-48.0, -16.6, -89.5), (48.0, -10.0, -64.0)),
        ((-48.0, -18.0, -64.0), (48.0, -10.0, -46.0)),
        ((48.0, -10.0, -89.5), (52.5, 10.0, -46.0)),
        ((-52.5, -10.0, -89.5), (-48.0, 10.0, -46.0)),
        # spine
        ((-44.0, -13.0, -46.0), (44.0, 12.0, 8.0)),
        ((-36.0, 12.0, -46.0), (36.0, 18.0, 8.0)),
        ((-36.0, -20.0, -46.0), (36.0, -13.0, 8.0)),
        ((-39.0, -18.0, 8.0), (39.0, 14.0, 28.0)),
        ((-30.0, 14.0, 8.0), (30.0, 18.0, 28.0)),
        ((-33.0, -22.0, 8.0), (33.0, -18.0, 32.0)),
        ((-33.0, -18.0, 28.0), (33.0, 13.0, 32.0)),
        # quay sponsons
        ((36.0, 10.0, -40.0), (45.0, 20.0, SPONSON_END)),
        ((-45.0, 10.0, -40.0), (-36.0, 20.0, SPONSON_END)),
        # cold store
        ((-40.0, -35.0, 4.0), (40.0, -22.0, 13.0)),
        # in pieces: the floor rises towards the narrowed stern
        ((-60.2, -39.0, 13.0), (60.2, -22.0, 17.0)),
        ((-60.2, -39.0, 17.0), (60.2, -22.0, 21.0)),
        ((-60.2, -39.0, 21.0), (60.2, -22.0, 32.0)),
        # water tanks
        ((11.0, -32.5, -43.0), (31.0, -20.0, -3.0)),
        ((-31.0, -32.5, -43.0), (-11.0, -20.0, -3.0)),
        # conveyor
        ((-6.0, -1.0, 31.0), (6.0, 19.5, 43.0)),
        ((-6.0, -21.0, 41.0), (6.0, -1.0, 53.0)),
        ((-58.0, -22.4, 49.5), (58.0, -19.0, 55.5)),
    ] + _dome_boxes(),
}


def build(s):
    s.paint["violet"] = VIOLET
    s.paint["shell"] = "#8E988F"
    common.assemble(s, LAYOUT, body)


def at_z(sections, z):
    """(half width, bottom, top, chamfer) of a loft at z."""
    for a, b in zip(sections, sections[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))
    raise ValueError(f"z={z} is outside the loft")


def flank_strip(s, name, sections, z0, z1, y0, y1, paint):
    """A stripe on both side faces of a loft, following its taper."""
    stops = [z0] + [a[0] for a in sections if z0 < a[0] < z1] + [z1]
    for a, b in zip(stops, stops[1:]):
        xa, xb = at_z(sections, a)[0] + 0.06, at_z(sections, b)[0] + 0.06
        s.quad(name, [(xa, y0, a), (xa, y1, a), (xb, y1, b), (xb, y0, b)][::-1], paint)
        s.quad(name, [(-xa, y0, a), (-xa, y1, a), (-xb, y1, b), (-xb, y0, b)], paint)


def dome(s, z, r):
    """A greenhouse cupola sunk into the roof: collar, lit plant deck, glazing."""
    lod = s.lod
    sides = {"LOD0": 16, "LOD1": 12, "LOD2": 8}[lod]
    levels = (0.0, 27.0, 51.0, 70.0) if lod != "LOD2" else (0.0, 40.0, 70.0)
    base = EQUATOR + 1.6

    def point(i, level, lift=0.0):
        a, e = i * 2.0 * math.pi / sides, math.radians(level)
        flat = (r + lift) * math.cos(e)
        return (flat * math.cos(a), base + (r + lift) * RISE * math.sin(e), z + flat * math.sin(a))

    s.cyl("DomeCollar", (0.0, ROOF, z), r + 1.8, 3.2, "second", axis="Y", segments=16,
          radius_top=r + 0.8)
    s.cyl("GrowLight", (0.0, base - 0.8, z), r + 0.15, 1.6, "window", axis="Y", segments=16)
    if lod != "LOD2":
        s.cyl("DomeLip", (0.0, base + 0.1, z), r + 0.7, 0.6, "accent", axis="Y", segments=16)
        for i in range(8):
            a = (i + 0.5) * math.pi / 4.0
            x, dz = (r + 0.3) * math.cos(a), (r + 0.3) * math.sin(a)
            s.between("Mullion", (x, ROOF + 1.4, z + dz), (x, base, z + dz), 0.45, "second")
    # Plant light shines green and violet, a few panes are lit warm.
    paints = (("accent", "window", "accent", "violet"),
              ("accent", "violet", "accent", "glass"),
              ("glass", "accent", "glass", "glass"))
    for ring, (low, high) in enumerate(zip(levels, levels[1:])):
        row = paints[ring]
        for i in range(sides):
            s.quad("Pane", [point(i, low), point(i, high), point(i + 1, high), point(i + 1, low)],
                   row[(i + ring + int(r)) % len(row)])
    if lod != "LOD2":
        for i in range(0, sides, 1 if lod == "LOD0" else 3):
            for low, high in zip(levels, levels[1:]):
                s.between("Rib", point(i, low, 0.1), point(i, high, 0.1), 0.45, "hull")
        if lod == "LOD0":
            for level in levels[1:-1]:
                for i in range(sides):
                    s.between("Hoop", point(i, level, 0.1), point(i + 1, level, 0.1), 0.3, "hull")
    top = base + r * RISE * math.sin(math.radians(70.0))
    cap = r * math.cos(math.radians(70.0))
    s.cyl("Crown", (0.0, top + 0.2, z), cap + 0.7, 1.0, "second", axis="Y", segments=12)
    if lod != "LOD2":
        s.cyl("Lantern", (0.0, top + 1.3, z), cap * 0.55, 1.2, "window", axis="Y", segments=8)
    s.cyl("LanternCap", (0.0, top + 2.4, z), cap * 0.75, 1.0, "accent", radius_top=0.8, axis="Y", segments=8)


def crates(s, start, end, pitch, size=2.6):
    """Harvest riding on a belt; `start` and `end` are points on its surface."""
    if s.lod == "LOD2":
        return
    length = math.dist(start, end)
    count = int(length // (pitch if s.lod == "LOD0" else pitch * 2.0))
    for i in range(count):
        t = (i + 0.5) / count
        centre = [a + (b - a) * t for a, b in zip(start, end)]
        centre[1] += size * 0.36
        s.box("Crate", tuple(centre), (size, size * 0.72, size), ("accent", "warn", "ore")[i % 3])


def conveyor(s):
    """Belts from the domes down to the cold cells (§12.3)."""
    fine = s.lod != "LOD2"
    top = ROOF + 0.9
    for side in (-1, 1):
        x = side * BELT_X
        s.box("RoofBelt", (x, ROOF + 0.45, (-70.0 + BELT_END) / 2), (4.0, 0.9, BELT_END + 70.0), "dark")
        crates(s, (x, top, -70.0), (x, top, BELT_END - 3.0), 7.0)
        if fine:
            for dx in (-2.3, 2.3):
                s.box("BeltRail", (x + dx, ROOF + 0.9, (-70.0 + BELT_END) / 2), (0.5, 0.7, BELT_END + 70.0),
                      "accent")
            s.box("BeltHead", (x, ROOF + 1.9, -71.5), (5.6, 3.8, 4.0), "second")
            # Feeders from the dome collars onto the belt.
            for z, r in DOMES:
                if r + 0.8 < BELT_X - 2.0:
                    s.box("Feeder", (side * (r + 0.6 + BELT_X - 2.0) / 2, ROOF + 0.5, z),
                          (BELT_X - 2.0 - r - 0.6 + 0.6, 1.0, 3.0), "second")
    # Collector across the stern roof.
    s.box("Collector", (0.0, ROOF + 0.45, BELT_END + 1.0), (BELT_X * 2 + 4.0, 0.9, 4.0), "dark")
    crates(s, (-BELT_X, top, BELT_END + 1.0), (BELT_X, top, BELT_END + 1.0), 9.0)
    # The ramp down to the cold store.
    (_, y0, z0), (_, y1, z1) = RAMP
    half, thick = 3.6, 0.9
    s.mesh("RampBelt", [(-half, y0, z0), (half, y0, z0), (half, y1, z1), (-half, y1, z1),
                        (-half, y0 - thick, z0), (half, y0 - thick, z0), (half, y1 - thick, z1),
                        (-half, y1 - thick, z1)],
           [(0, 3, 2, 1), (4, 5, 6, 7), (0, 4, 7, 3), (1, 2, 6, 5), (0, 1, 5, 4), (3, 7, 6, 2)], "dark")
    crates(s, (0.0, y0, z0), (0.0, y1, z1), 6.0, 3.0)
    if fine:
        for x in (-half - 0.3, half + 0.3):
            s.between("RampRail", (x, y0 + 0.3, z0), (x, y1 + 0.3, z1), 0.55, "accent")
        for t in (0.3, 0.65):
            y, z = y0 + (y1 - y0) * t - thick, z0 + (z1 - z0) * t
            for x in (-2.8, 2.8):
                s.between("RampStrut", (x, y, z), (x, y - 3.0, 31.5), 0.55, "second")
    # Cross belt on top of the cell wall, one chute head per cell.
    s.box("CrossBelt", (0.0, CROSS_Y, CROSS_Z), (114.0, 0.9, 4.6), "dark")
    crates(s, (6.0, CROSS_Y + 0.45, CROSS_Z), (56.0, CROSS_Y + 0.45, CROSS_Z), 8.0, 2.4)
    crates(s, (-56.0, CROSS_Y + 0.45, CROSS_Z), (-6.0, CROSS_Y + 0.45, CROSS_Z), 8.0, 2.4)
    for side in (-1, 1):
        s.box("CrossDrive", (side * 56.6, CROSS_Y - 0.1, CROSS_Z), (2.6, 2.6, 5.6), "accent")
    if not fine:
        return
    for dz in (-2.6, 2.6):
        s.box("CrossRail", (0.0, CROSS_Y + 0.4, CROSS_Z + dz), (112.0, 0.6, 0.45), "accent")
    for i in range(9):
        s.box("CrossLeg", (-60.0 + i * 15.0 + (1.2 if i == 0 else -1.2 if i == 8 else 0.0), -22.0, CROSS_Z),
              (1.0, 2.0, 3.4), "second")


def water_tanks(s):
    """Two tanks half sunk into the keel, the water glowing in their bands."""
    fine = s.lod != "LOD2"
    for side in (-1, 1):
        x = side * 21.0
        s.cyl("Tank", (x, -22.0, -23.0), 11.0, 32.0, "hull", segments=12)
        s.cyl("TankNose", (x, -22.0, -41.5), 5.0, 5.0, "second", radius_top=11.0, segments=12)
        s.cyl("TankTail", (x, -22.0, -4.5), 11.0, 5.0, "second", radius_top=5.0, segments=12)
        for z in (-32.0, -14.0):
            s.cyl("WaterBand", (x, -22.0, z), 11.25, 3.0, "engine", segments=12)
        if not fine:
            continue
        for z in (-23.0,):
            s.cyl("TankStrap", (x, -22.0, z), 11.5, 3.0, "accent", segments=12)
        # Riser up the flank to the roof belts.
        path = [(side * 27.0, -19.0, -42.0), (side * 43.0, -19.0, -44.0), (side * 51.0, -10.6, -44.0),
                (side * 51.0, 10.6, -44.0), (side * 43.0, 18.6, -44.0), (side * 26.0, 18.6, -46.0)]
        for a, b in zip(path, path[1:]):
            s.between("Riser", a, b, 1.1, "accent")
    if fine:
        s.between("TankPipe", (-11.0, -27.0, -23.0), (11.0, -27.0, -23.0), 1.4, "dark")


def body(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    hull = s.loft("Hull", HULL, "shell")
    common.carve_gate(s, LAYOUT, hull)
    store = s.loft("ColdStore", STORE, "second")
    # The sponsons the quays grow out of.
    for side in (-1, 1):
        s.loft("Sponson", [(-47.0, 2.0, 9.0, 15.0, 1.0, side * 45.0), (-36.0, 6.0, 9.0, 20.0, 2.5, side * 39.0),
                           (SPONSON_END, 6.0, 9.0, 20.0, 2.5, side * 39.0)], "second")
    for z, r in DOMES:
        dome(s, z, r)
    conveyor(s)
    water_tanks(s)

    # One accent line runs around the hull, over the cold store a second one.
    flank_strip(s, "Band", HULL, -89.3, 31.8, -10.2, -8.8, "accent")
    flank_strip(s, "StoreBand", STORE, 13.0, 31.8, -28.0, -26.4, "accent")
    if not fine:
        for side in (-1, 1):
            common.decal(s, "Slit", (side * 52.6, 4.6, -68.0), (0.0, 0.9, 30.0), (side, 0, 0), "window")
        return
    # A few narrow light slits in bands.
    for z0, z1, y in ((-85.0, -74.0, 4.4), (-70.0, -59.0, 4.4), (-55.0, -48.5, 4.4), (-28.0, -18.0, 2.4),
                      (-10.0, 4.0, 2.4), (12.0, 24.0, 2.4)):
        flank_strip(s, "Slit", HULL, z0, z1, y, y + 0.8, "window")
    flank_strip(s, "FrostLine", STORE, 15.0, 30.0, -32.8, -32.2, "engine")
    for side in (-1, 1):
        # Armour plates on the roof corners of the bow, hatches on the stern.
        s.box("RoofPlate", (side * 38.0, ROOF + 0.2, -58.0), (12.0, 0.6, 16.0), "second")
        s.box("RoofPlate", (side * 22.5, ROOF + 0.2, 22.0), (5.0, 0.6, 9.0), "second")
        # Slits of the control room beside the ramp.
        common.decal(s, "SternSlit", (side * 14.0, 9.0, 32.05), (10.0, 0.9, 0.0), (0, 0, 1), "window")
        common.decal(s, "SternSlit", (side * 14.0, -6.0, 32.05), (10.0, 0.9, 0.0), (0, 0, 1), "window")
    # The farm's sign above the gate: a sprout.
    common.decal(s, "SproutStem", (0.0, 14.4, -89.55), (0.9, 2.6, 0.0), (0, 0, -1), "accent")
    for side in (-1, 1):
        s.quad("SproutLeaf", [(side * 0.3, 14.2, -89.56), (side * 3.2, 14.4, -89.56), (side * 4.8, 16.2, -89.56),
                              (side * 1.6, 15.9, -89.56)][::side], "accent")
    if not detail:
        return
    for side in (-1, 1):
        # Cold radiators on the store's flanks and vents on the roof.
        for z in (17.0, 22.0, 27.0):
            s.box("Radiator", (side * 60.5, -29.5, z), (1.0, 7.0, 2.6), "hull")
        for x, z in ((16.0, -48.0), (19.0, -10.0)):
            s.box("Vent", (side * x, ROOF + 0.3, z), (4.0, 0.9, 4.0), "dark")
    s.between("Mast", (17.0, ROOF, 25.0), (17.0, ROOF + 12.0, 25.0), 0.4, "second")
    s.between("Mast", (-17.0, ROOF, 25.0), (-17.0, ROOF + 9.0, 25.0), 0.4, "second")
