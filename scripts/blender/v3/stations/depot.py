"""Versorgungsdepot (docs/station-design.md G, §11, §12): eine lange schlanke
Spindel mit einem Pfeilbug (Schlund), vier Fluegelkais, sechs Tankkugeln
hintereinander auf der Achse, vier Zapfleitungen ueber die Tanks und dem
Tankrechen (16 Zapfzellen) am Fächerheck."""
import math

from stations import common

ACCENT = "#2AA6A1"

GATE_Z = -108.0
QUAY_X0, QUAY_SPAN, QUAY_Y, QUAY_Z = 39.0, 208.0, 28.0, -30.0
TERMINAL_Z = 220.0
# The hull ends where the cells begin.
STERN = TERMINAL_Z - common.CELL_DEPTH
RAKE_Z = STERN - 6.0
# Tank spheres on the axis: radius (final size) and station z of each.
TANK_R = 14.5
TANK_ZS = tuple(-3.0 + 30.0 * i for i in range(6))
# Collars between the tanks, which carry the tapping lines.
COLLAR_ZS = tuple((a + b) / 2 for a, b in zip(TANK_ZS, TANK_ZS[1:]))
# Ring colour per ware: fuel, water, coolant, energy cells.
FUEL, WATER, COOLANT, CELLS = "warn", "canopy", "accent", "ore"
WARES = (FUEL, WATER, COOLANT, CELLS, FUEL, WATER)
# Tapping lines: distance from the middle planes (final size).
LINE_OFF = 11.4

# Recess in both flanks between the wing roots: floor x, half height, z span.
RECESS_X, RECESS_HALF, RECESS_Z = 37.0, 12.0, (-64.0, -40.0)

# Octagonal spindle: (z, half width, half height, chamfer).  The shoulder ends
# 3 before the quays, so that it stays off them when it leans back.
SPINDLE = ((GATE_Z + 0.5, 51.6, 14.0, 4.0), (-94.0, 51.6, 21.0, 8.0), (-70.0, 42.0, 34.0, 7.0),
           (-38.0, 42.0, 34.0, 7.0), (QUAY_Z - 3.0, 38.0, 29.0, 10.0), (-18.0, 9.0, 7.2, 3.5),
           (165.0, 9.0, 7.2, 3.5), (178.0, 28.0, 12.0, 5.0), (RAKE_Z, 39.5, 16.0, 5.0))
# The cross beam of the tank rake behind the cells.
RAKE = ((RAKE_Z, 61.0, 16.2, 5.0), (STERN, 61.0, 16.2, 5.0))

QUAYS = [{"x0": sx * QUAY_X0, "x1": sx * (QUAY_X0 + QUAY_SPAN), "y": sy * QUAY_Y, "z": QUAY_Z}
         for sy in (1.0, -1.0) for sx in (1.0, -1.0)]


def box(x0, x1, y0, y1, z0, z1):
    return ((x0, y0, z0), (x1, y1, z1))


def mirrored(x0, x1, y0, y1, z0, z1):
    """A hit box and its images across the x = 0 and y = 0 planes."""
    xs = [(x0, x1)] if x0 == -x1 else [(x0, x1), (-x1, -x0)]
    ys = [(y0, y1)] if y0 == -y1 else [(y0, y1), (-y1, -y0)]
    return [box(a, b, c, d, z0, z1) for a, b in xs for c, d in ys]


HULL = (
    # Bow head above and below the gate block, quay block, shoulder.
    mirrored(-49.0, 49.0, 10.0, 16.0, GATE_Z + 0.5, -101.0)
    + mirrored(-48.0, 48.0, 10.0, 21.0, -101.0, -90.0)
    + mirrored(-44.0, 44.0, 10.0, 28.0, -90.0, -78.0)
    + mirrored(-41.0, 41.0, 10.0, 33.0, -78.0, -64.0)
    + [box(-41.0, 41.0, -12.0, 12.0, -68.0, RECESS_Z[0])]
    + mirrored(RECESS_X, 41.5, RECESS_HALF, 33.0, *RECESS_Z)
    + [box(-RECESS_X, RECESS_X, -33.0, 33.0, *RECESS_Z), box(-QUAY_X0, QUAY_X0, -33.0, 33.0, RECESS_Z[1], -36.0)]
    # Flanks beside the wing roots end earlier, so that they stay off the quays when leaning back.
    + mirrored(QUAY_X0, 41.5, -27.0, 27.0, RECESS_Z[1], -38.0)
    + [box(-37.0, 37.0, -30.0, 30.0, -36.0, -30.0), box(-28.0, 28.0, -21.0, 21.0, -30.0, -24.0),
       box(-16.0, 16.0, -12.0, 12.0, -24.0, -18.0)]
    # Spine, tank spheres, collars.
    + [box(-9.0, 9.0, -7.2, 7.2, -18.0, 165.0)]
    + [box(-12.5, 12.5, -10.0, 10.0, z - 12.5, z + 12.5) for z in TANK_ZS]
    + [box(-13.0, 13.0, -10.4, 10.4, z - 1.2, z + 1.2) for z in COLLAR_ZS]
    # Stern flare and rake.
    + [box(-20.0, 20.0, -10.0, 10.0, 165.0, 178.0), box(-34.0, 34.0, -14.0, 14.0, 178.0, RAKE_Z),
       box(-60.0, 60.0, -16.0, 16.0, RAKE_Z, STERN)]
    # Dorsal and ventral blister, emitter pods on the bow, wing root fairings.
    + mirrored(-12.0, 12.0, 33.0, 37.5, -62.0, -40.0)
    + mirrored(36.0, 44.0, 14.5, 17.4, GATE_Z + 3.0, -96.0)
    + mirrored(36.0, 44.0, 17.4, 20.5, GATE_Z + 3.0, -96.0)
    + mirrored(QUAY_X0, 66.0, QUAY_Y - 2.0, QUAY_Y + 2.0, -75.0, -66.0)
    # Tail fins.
    + mirrored(9.0, 30.0, -5.0, 5.0, 164.0, RAKE_Z)
    + mirrored(30.0, 46.0, -5.0, 5.0, 175.0, RAKE_Z)
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_Z),
    "bays": 2,
    "quays": QUAYS,
    "terminal": {"at": (0.0, 0.0, TERMINAL_Z), "field": "large",
                 "cells": common.cell_grid(0.0, 0.0, 8, 2, "tap"), "emitters": 4},
    "turrets": [common.quay_turret(quay) for quay in QUAYS],
    "projectors": [(sx * 40.0, 17.5, GATE_Z + 2.8, (0, 0, -1)) for sx in (1.0, -1.0)]
                  + [(0.0, sy * 37.7, -51.0, (0, sy, 0)) for sy in (1, -1)]
                  + [(sx * (RECESS_X + 0.2), 0.0, -52.0, (sx, 0, 0)) for sx in (1, -1)]
                  + [(sx * (QUAY_X0 + QUAY_SPAN + 0.2), sy * QUAY_Y, QUAY_Z - 8.0, (sx, 0, 0))
                     for sy in (1.0, -1.0) for sx in (1, -1)]
                  + [(sx * 61.2, 0.0, STERN - 3.0, (sx, 0, 0)) for sx in (1, -1)],
    "hull": HULL,
}


def build(s):
    common.assemble(s, LAYOUT, body)


def section(z):
    """(half width, half height, chamfer) of the spindle at z."""
    for a, b in zip(SPINDLE, SPINDLE[1:]):
        if z <= b[0]:
            t = max(0.0, (z - a[0]) / (b[0] - a[0]))
            return tuple(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3))
    return SPINDLE[-1][1:]


def loft(s, name, sections, paint):
    return s.loft(name, [(z, hx, -hy, hy, chamfer) for z, hx, hy, chamfer in sections], paint)


def band(s, z0, z1, proud, paint):
    """An octagonal clamp ring around the spindle."""
    ring = []
    for z in (z0, z1):
        hx, hy, chamfer = section(z)
        ring.append((z, hx + proud, hy + proud, chamfer + proud * 0.4))
    loft(s, "Band", ring, paint)


def top_patch(s, name, x, width, z0, z1, paint, up=1):
    """A flat strip lying on the top (up=1) or bottom (up=-1) face of the spindle."""
    a, b = up * (section(z0)[1] + 0.06), up * (section(z1)[1] + 0.06)
    left, right = x - width / 2, x + width / 2
    corners = [(left, a, z0), (left, b, z1), (right, b, z1), (right, a, z0)]
    s.quad(name, corners if up > 0 else corners[::-1], paint)


def side_slit(s, side, y, z0, z1, height=0.7, paint="window"):
    """A narrow light slit on a flank of the spindle."""
    a, b = side * (section(z0)[0] + 0.06), side * (section(z1)[0] + 0.06)
    low, high = y - height / 2, y + height / 2
    corners = [(a, low, z0), (a, high, z0), (b, high, z1), (b, low, z1)]
    s.quad("Slit", corners if side > 0 else corners[::-1], paint)


def tank(s, z, ware):
    """A tank sphere threaded on the spine, with a belt that names the ware.
    Modelled flatter by FAT_Y, so that it is round in the station; the poles
    are inside the spine and left out."""
    count = {"LOD0": 16, "LOD1": 10, "LOD2": 6}[s.lod]
    zones = {"LOD0": (("dark", (-54, -40)), ("hull", (-40, -27, -13)), (ware, (-13, 0, 13)),
                      ("hull", (13, 27, 40)), ("dark", (40, 54))),
             "LOD1": (("dark", (-54, -36)), ("hull", (-36, -14)), (ware, (-14, 14)), ("hull", (14, 36)),
                      ("dark", (36, 54))),
             "LOD2": (("hull", (-52, -17)), (ware, (-17, 17)), ("hull", (17, 52)))}[s.lod]

    def point(lat, step, grow=1.0):
        lon = 2.0 * math.pi * step / count
        flat, along = TANK_R * math.cos(math.radians(lat)), TANK_R * math.sin(math.radians(lat))
        return (flat * grow * math.cos(lon), flat * grow * math.sin(lon) / common.FAT_Y, z + along * grow)

    for paint, lats in zones:
        vertices = [point(lat, step) for lat in lats for step in range(count)]
        faces = []
        for row in range(len(lats) - 1):
            for step in range(count):
                low, nxt = row * count, (step + 1) % count
                faces.append((low + step, low + nxt, low + count + nxt, low + count + step))
        s.mesh("Tank", vertices, faces, paint)
    if s.lod == "LOD2":
        return
    # Valves on top and below.
    for up in (1, -1):
        high = up * (TANK_R + 0.2) / common.FAT_Y
        s.cyl("TankValve", (0.0, high, z), 3.4, 0.8, "second", axis="Y", segments=8)
        if s.lod == "LOD0":
            s.cyl("TankCap", (0.0, high + up * 0.7, z), 1.5, 0.8, ware, axis="Y", segments=8)
    if s.lod == "LOD0":
        # Inspection ribs along the flanks.
        for turn in (0, count // 2):
            for low, high in ((-40, -27), (-27, -13), (13, 27), (27, 40)):
                s.between("TankRib", point(low, turn, 1.012), point(high, turn, 1.012), 0.35, "second")


def body(s):
    detail, fine = s.lod == "LOD0", s.lod != "LOD2"
    hull = loft(s, "Spindle", SPINDLE, "second")
    common.carve_gate(s, LAYOUT, hull)
    for side in (-1, 1):
        cutter = s.box("Cutter", (side * (RECESS_X + 10.0), 0.0, sum(RECESS_Z) / 2),
                       (20.0, RECESS_HALF * 2, RECESS_Z[1] - RECESS_Z[0]), "dark")
        common.carve(s, [hull], cutter)
    loft(s, "Rake", RAKE, "second")

    for z, ware in zip(TANK_ZS, WARES):
        tank(s, z, ware)

    # Dorsal and ventral blister carrying the emitters.
    for up in (1, -1):
        s.loft("Blister", [(z, hx, min(up * 32.0, up * top), max(up * 32.0, up * top), 1.6)
                           for z, hx, top in ((-64.0, 9.0, 34.6), (-58.0, 13.0, 37.5), (-44.0, 13.0, 37.5),
                                              (-36.0, 9.0, 34.6))], "dark")

    # Emitter pods on the bow and the fairings in front of the wing roots.
    for sx in (1.0, -1.0):
        for sy in (1.0, -1.0):
            s.loft("BowPod", [(z, 4.0, min(sy * low, sy * high), max(sy * low, sy * high), 1.5, sx * 40.0)
                              for z, low, high in ((GATE_Z + 3.0, 14.5, 20.5), (-93.0, 15.0, 21.0))], "dark")
            s.plate("RootFairing", [(sx * 38.0, -80.0), (sx * 90.0, -68.2), (sx * 90.0, -66.0),
                                    (sx * 38.0, -66.0)], sy * QUAY_Y, 4.0, "accent")
        # Delta tail fins carrying the rake.
        s.plate("TailFin", [(sx * 8.0, 158.0), (sx * 60.5, RAKE_Z), (sx * 8.0, RAKE_Z)], 0.0, 10.0, "dark")

    # Tapping lines from the quay block over all tanks to the rake, one per ware.
    lines = ((1, 1, FUEL), (-1, 1, WATER), (1, -1, COOLANT), (-1, -1, CELLS))
    for side, up, ware in lines:
        x, y = side * LINE_OFF, up * LINE_OFF / common.FAT_Y
        if fine:
            s.between("TapLine", (x, y, -34.0), (x, y, 182.0), 1.4, ware)
        else:
            s.box("TapLines", (x, y, 74.0), (2.4, 2.0, 216.0), ware)
    # Collars between the tanks, which carry the lines.
    if fine:
        for z in COLLAR_ZS:
            loft(s, "Collar", ((z - 1.2, 13.0, 10.4, 4.0), (z + 1.2, 13.0, 10.4, 4.0)), "dark")
            loft(s, "CollarRim", ((z - 0.5, 13.4, 10.72, 4.1), (z + 0.5, 13.4, 10.72, 4.1)), "accent")

    # Accent spine along bow and quay block, a few light slits in bands.
    for up in (1, -1):
        for x in (-19.0, 19.0):
            top_patch(s, "Spine", x, 2.2, -68.0, -38.0, "accent", up)
            if fine:
                top_patch(s, "Spine", x, 2.2, -92.0, -71.0, "accent", up)
        for x in (-46.0, -30.0, 30.0, 46.0) if fine else (-38.0, 38.0):
            common.decal(s, "RakeSlit", (x, up * (RAKE[0][2] + 0.06), STERN - 4.6), (9.0, 0.0, 1.0), (0, up, 0), "window")
    for side in (-1, 1):
        for y in (-18.0, 18.0):
            if fine:
                for z in (-67.0, -58.0, -49.0):
                    side_slit(s, side, y, z, z + 6.0)
            else:
                side_slit(s, side, y, -68.0, -43.0, 1.2)
    # Tank lines in the flank recesses.
    z0, z1 = RECESS_Z
    for side in (-1, 1):
        common.decal(s, "RecessFloor", (side * (RECESS_X + 0.02), 0.0, (z0 + z1) / 2),
                     (0.0, RECESS_HALF * 2 - 1.0, z1 - z0 - 1.0), (side, 0, 0), "dark")
        for y, ware in ((6.5, COOLANT), (-6.5, WATER) if side > 0 else (-6.5, CELLS)):
            if fine:
                s.between("FlankLine", (side * (RECESS_X + 1.8), y, z0), (side * (RECESS_X + 1.8), y, z1), 1.5, ware)
            else:
                s.box("FlankLine", (side * (RECESS_X + 1.8), y, (z0 + z1) / 2), (2.6, 2.6, z1 - z0), ware)
        if detail:
            for z in (-61.0, -52.0, -43.0):
                for y in (-6.5, 6.5):
                    s.box("FlankClamp", (side * (RECESS_X + 1.4), y, z), (3.0, 3.8, 1.2), "second")

    # Rake: accent lines above and below the cell wall.
    for y in (-15.4, 15.4):
        common.decal(s, "RakeLine", (0.0, y, STERN + 0.02), (108.0, 0.9, 0.0), (0, 0, 1), "accent")

    if not fine:
        return
    # Ware lamps on the brow of the bow, above and below the gate.
    for up in (1, -1):
        for x, ware in zip((-10.5, -3.5, 3.5, 10.5), (FUEL, WATER, COOLANT, CELLS)):
            top_patch(s, "WareLamp", x, 4.6, -87.0, -83.0, ware, up)
    for side in (-1, 1):
        for y in (-7.0, 7.0):
            side_slit(s, side, y, -104.0, -97.0)
    band(s, -65.5, -63.5, 0.5, "dark")

    if not detail:
        return
    for z in (-60.0, -39.4):
        band(s, z, z + 1.2, 0.45, "dark")
    for up in (1, -1):
        # Pump hatches beside the blisters and vents on the shoulder.
        for x in (-29.0, 29.0):
            for z in (-60.0, -47.0):
                s.cyl("Hatch", (x, up * 34.2, z), 3.6, 0.7, "dark", axis="Y", segments=8)
                s.cyl("HatchCap", (x, up * 34.7, z), 2.0, 0.6, "accent", axis="Y", segments=8)
        for x in (-6.0, 0.0, 6.0):
            top_patch(s, "Vent", x, 3.2, -32.6, -29.6, "dark", up)
        for x in (-7.0, 7.0):
            for z in (-59.0, -55.0, -47.0, -43.0):
                s.box("BlisterRib", (x, up * 37.6, z), (6.0, 0.4, 1.4), "second")
        for x in (-52.0, -40.0, -18.0, 0.0, 18.0, 40.0, 52.0):
            s.box("RakeRib", (x, up * 16.4, STERN - 3.0), (1.0, 0.6, 5.6), "dark")
        for x in (-22.0, -10.0, 10.0, 22.0):
            top_patch(s, "BrowSlit", x, 8.0, -100.4, -99.2, "window", up)
    for side in (-1, 1):
        for z in (-92.0, -84.0, -76.0):
            side_slit(s, side, 0.0, z, z + 4.0, 3.0, "dark")
        common.decal(s, "RakeEnd", (side * 61.02, 0.0, STERN - 3.0), (0.0, 18.0, 2.0), (side, 0, 0), "warn")
        for y in (-8.0, 8.0):
            s.between("FinRail", (side * 22.0, y * 0.66, 170.0), (side * 52.0, y * 0.66, 186.0), 0.6, "second")
        # Antenna masts at the rake ends.
        s.between("Mast", (side * 55.0, 16.0, STERN - 4.0), (side * 55.0, 29.0, STERN - 1.0), 0.45)
        s.box("MastLamp", (side * 55.0, 29.4, STERN - 0.9), (1.0, 1.0, 1.0), "engine")
