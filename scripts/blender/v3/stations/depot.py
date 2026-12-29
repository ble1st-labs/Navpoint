"""Versorgungsdepot (docs/station-design.md G, §11, §12): eine schlanke Spindel
mit einem Pfeilbug (Schlund), vier Fluegelkais, einem eingebetteten Ring aus
sechs Tankkugeln, Zapfleitungen am Hals und dem Tankrechen (16 Zapfzellen) am
Fächerheck."""
import math

from stations import common

ACCENT = "#2AA6A1"

GATE_Z = -108.0
QUAY_X0, QUAY_SPAN, QUAY_Y, QUAY_Z = 42.0, 208.0, 32.0, -30.0
TERMINAL_Z = 142.0
# The hull ends where the cells begin.
STERN = TERMINAL_Z - common.CELL_DEPTH
# Tank spheres: centre distance from the axis, radius and station z.
RING_R, TANK_R, RING_Z = 30.0, 14.8, 22.0
TANK_ANGLES = (90.0, 30.0, -30.0, -90.0, -150.0, 150.0)
# Ring colour per ware: fuel, water, coolant, energy cells.
FUEL, WATER, COOLANT, CELLS = "warn", "canopy", "accent", "ore"
WARES = (FUEL, WATER, COOLANT, CELLS, FUEL, WATER)

# Recess in both flanks between the wing roots: floor x, half height, z span.
RECESS_X, RECESS_HALF, RECESS_Z = 36.5, 12.0, (-64.0, -40.0)

# Octagonal spindle: (z, half width, half height, chamfer).
SPINDLE = ((GATE_Z + 0.5, 51.6, 14.0, 4.0), (-94.0, 51.6, 22.0, 8.0), (-70.0, 46.0, 38.0, 10.0),
           (-38.0, 46.0, 38.0, 10.0), (QUAY_Z, 41.5, 34.0, 10.0), (-12.0, 20.0, 20.0, 8.0),
           (-2.0, 20.0, 20.0, 8.0), (6.0, 26.0, 26.0, 11.0), (39.0, 26.0, 26.0, 11.0),
           (52.0, 14.0, 14.0, 6.0), (84.0, 13.0, 13.0, 5.5),
           (103.0, 28.0, 12.0, 5.0), (110.0, 39.5, 16.0, 5.0))
# The cross beam of the tank rake behind the cells.
RAKE = ((110.0, 61.0, 16.2, 5.0), (STERN, 61.0, 16.2, 5.0))

QUAYS = [{"x0": sx * QUAY_X0, "x1": sx * (QUAY_X0 + QUAY_SPAN), "y": sy * QUAY_Y, "z": QUAY_Z}
         for sy in (1.0, -1.0) for sx in (1.0, -1.0)]


def tank_centre(angle):
    a = math.radians(angle)
    return (round(RING_R * math.cos(a), 2), round(RING_R * math.sin(a), 2), RING_Z)


def box(x0, x1, y0, y1, z0, z1):
    return ((x0, y0, z0), (x1, y1, z1))


def mirrored(x0, x1, y0, y1, z0, z1):
    """A hit box and its images across the x = 0 and y = 0 planes."""
    xs = [(x0, x1)] if x0 == -x1 else [(x0, x1), (-x1, -x0)]
    ys = [(y0, y1)] if y0 == -y1 else [(y0, y1), (-y1, -y0)]
    return [box(a, b, c, d, z0, z1) for a, b in xs for c, d in ys]


HULL = (
    # Bow head above and below the gate block, quay block, shoulder, waist.
    mirrored(-49.0, 49.0, 10.0, 16.0, GATE_Z + 0.5, -101.0)
    + mirrored(-49.0, 49.0, 10.0, 22.0, -101.0, -90.0)
    + mirrored(-47.0, 47.0, 10.0, 30.0, -90.0, -78.0)
    + mirrored(-44.0, 44.0, 10.0, 37.0, -78.0, -64.0)
    + [box(-45.0, 45.0, -12.0, 12.0, -68.0, RECESS_Z[0])]
    + mirrored(RECESS_X, 45.0, RECESS_HALF, 37.0, *RECESS_Z)
    + [box(-RECESS_X, RECESS_X, -37.0, 37.0, *RECESS_Z), box(-45.0, 45.0, -37.0, 37.0, RECESS_Z[1], -37.0),
       box(-40.0, 40.0, -33.0, 33.0, -37.0, -23.0), box(-29.0, 29.0, -26.0, 26.0, -23.0, -14.0),
       box(-19.0, 19.0, -19.0, 19.0, -14.0, 3.0), box(-24.0, 24.0, -24.0, 24.0, 3.0, 41.0),
       box(-18.0, 18.0, -18.0, 18.0, 41.0, 50.0), box(-14.0, 14.0, -16.5, 16.5, 50.0, 88.0),
       box(-24.0, 24.0, -12.0, 12.0, 88.0, 101.0), box(-36.0, 36.0, -14.0, 14.0, 101.0, 110.0),
       box(-60.0, 60.0, -16.0, 16.0, 110.0, STERN)]
    # Tank spheres.
    + [tuple(tuple(c + d * 12.5 for c in tank_centre(a)) for d in (-1.0, 1.0)) for a in TANK_ANGLES]
    # Dorsal and ventral blister, emitter pods on the bow, wing root fairings.
    + mirrored(-12.0, 12.0, 37.0, 42.0, -62.0, -40.0)
    + mirrored(36.0, 44.0, 14.5, 20.5, GATE_Z + 3.0, -96.0)
    + mirrored(QUAY_X0, 68.0, 30.0, 34.0, -75.0, -66.0)
    # Clamp rings of the neck and tail fins.
    + [box(-16.0, 16.0, -16.5, 16.5, z, z + 4.0) for z in (60.0, 76.0)]
    + mirrored(13.0, 30.0, -5.0, 5.0, 80.0, 110.0)
    + mirrored(30.0, 46.0, -5.0, 5.0, 96.0, 110.0)
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_Z),
    "bays": 2,
    "quays": QUAYS,
    "terminal": {"at": (0.0, 0.0, TERMINAL_Z), "field": "large",
                 "cells": common.cell_grid(0.0, 0.0, 8, 2, "tap"), "emitters": 4},
    "turrets": [common.quay_turret(quay) for quay in QUAYS],
    "projectors": [(sx * 40.0, 17.5, GATE_Z + 2.8, (0, 0, -1)) for sx in (1.0, -1.0)]
                  + [(0.0, sy * 42.2, -51.0, (0, sy, 0)) for sy in (1, -1)]
                  + [(sx * (RECESS_X + 0.2), 0.0, -52.0, (sx, 0, 0)) for sx in (1, -1)]
                  + [(sx * (QUAY_X0 + QUAY_SPAN + 0.2), sy * QUAY_Y, QUAY_Z - 8.0, (sx, 0, 0))
                     for sy in (1.0, -1.0) for sx in (1, -1)]
                  + [(sx * 61.2, 0.0, 113.0, (sx, 0, 0)) for sx in (1, -1)],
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


def tank(s, angle, ware):
    """A tank sphere sunk halfway into the spindle, its pole pointing outwards;
    the dark ring is the socket, the coloured one names the ware."""
    a = math.radians(angle)
    centre = tank_centre(angle)
    out = (math.cos(a), math.sin(a), 0.0)
    along, across = (0.0, 0.0, 1.0), (math.sin(a), -math.cos(a), 0.0)
    count = {"LOD0": 16, "LOD1": 10, "LOD2": 6}[s.lod]
    zones = {"LOD0": (("dark", (-34, -14, 4)), ("hull", (4, 17, 30)), (ware, (30, 46)), ("hull", (46, 61, 75, 90))),
             "LOD1": (("dark", (-34, 4)), ("hull", (4, 30)), (ware, (30, 50)), ("hull", (50, 70, 90))),
             "LOD2": (("hull", (-34, 22)), (ware, (22, 50)), ("hull", (50, 90)))}[s.lod]

    def point(lat, step):
        lon = 2.0 * math.pi * step / count
        flat, high = TANK_R * math.cos(math.radians(lat)), TANK_R * math.sin(math.radians(lat))
        return tuple(centre[i] + flat * (math.cos(lon) * along[i] + math.sin(lon) * across[i]) + high * out[i]
                     for i in range(3))

    for paint, lats in zones:
        rings = [lat for lat in lats if lat < 90]
        vertices = [point(lat, step) for lat in rings for step in range(count)]
        faces = []
        for row in range(len(rings) - 1):
            for step in range(count):
                low, nxt = row * count, (step + 1) % count
                faces.append((low + step, low + nxt, low + count + nxt, low + count + step))
        if lats[-1] >= 90:
            pole = len(vertices)
            vertices.append(tuple(c + TANK_R * o for c, o in zip(centre, out)))
            low = (len(rings) - 1) * count
            faces += [(low + step, low + (step + 1) % count, pole) for step in range(count)]
        s.mesh("Tank", vertices, faces, paint)
    if s.lod == "LOD2":
        return
    cap = tuple(c + o * (TANK_R + 0.2) for c, o in zip(centre, out))
    s.cyl("TankValve", cap, 3.4, 1.0, "second", axis=out, segments=8)
    if s.lod == "LOD0":
        s.cyl("TankCap", tuple(c + o * 1.0 for c, o in zip(cap, out)), 1.5, 1.1, ware, axis=out, segments=8)
        # Two inspection ribs over the pole.
        for turn in (0, count // 4, count // 2, 3 * count // 4):
            for low, high in ((46, 61), (61, 75)):
                lift = lambda p: tuple(c + (v - c) * 1.012 for c, v in zip(centre, p))
                s.between("TankRib", lift(point(low, turn)), lift(point(high, turn)), 0.35, "second")


def body(s):
    detail, fine = s.lod == "LOD0", s.lod != "LOD2"
    hull = loft(s, "Spindle", SPINDLE, "second")
    common.carve_gate(s, LAYOUT, hull)
    for side in (-1, 1):
        cutter = s.box("Cutter", (side * (RECESS_X + 10.0), 0.0, sum(RECESS_Z) / 2),
                       (20.0, RECESS_HALF * 2, RECESS_Z[1] - RECESS_Z[0]), "dark")
        common.carve(s, [hull], cutter)
    loft(s, "Rake", RAKE, "second")

    for angle, ware in zip(TANK_ANGLES, WARES):
        tank(s, angle, ware)
    # Clamp rings framing the tank ring.
    band(s, RING_Z - 17.0, RING_Z - 14.0, 0.9, "accent")
    band(s, RING_Z + 14.0, RING_Z + 17.0, 0.9, "accent")

    # Dorsal and ventral blister carrying the emitters.
    for up in (1, -1):
        s.loft("Blister", [(z, hx, min(up * 37.0, up * top), max(up * 37.0, up * top), 1.6)
                           for z, hx, top in ((-64.0, 9.0, 38.6), (-58.0, 13.0, 42.0), (-44.0, 13.0, 42.0),
                                              (-36.0, 9.0, 38.6))], "dark")

    # Emitter pods on the bow and the fairings in front of the wing roots.
    for sx in (1.0, -1.0):
        for sy in (1.0, -1.0):
            s.loft("BowPod", [(z, 4.0, min(sy * low, sy * high), max(sy * low, sy * high), 1.5, sx * 40.0)
                              for z, low, high in ((GATE_Z + 3.0, 14.5, 20.5), (-93.0, 15.0, 21.0))], "dark")
            s.plate("RootFairing", [(sx * 40.0, -80.0), (sx * 92.0, -68.2), (sx * 92.0, -66.0),
                                    (sx * 40.0, -66.0)], sy * QUAY_Y, 4.0, "accent")
        # Delta tail fins carrying the rake.
        s.plate("TailFin", [(sx * 11.0, 62.0), (sx * 60.5, 110.0), (sx * 11.0, 110.0)], 0.0, 10.0, "dark")

    # Tapping lines from the tank ring down the neck to the rake, one per ware.
    lines = ((7.0, 1, FUEL), (-7.0, 1, WATER), (7.0, -1, COOLANT), (-7.0, -1, CELLS))
    if fine:
        for x, up, ware in lines:
            route = [(x, up * 26.6, 38.0), (x, up * 27.2, 41.0), (x, up * 15.6, 54.0), (x, up * 15.0, 84.0),
                     (x, up * 14.4, 108.0)]
            for a, b in zip(route, route[1:]):
                s.between("TapLine", a, b, 1.5, ware)
        for z in (60.0, 76.0):
            band(s, z, z + 4.0, 3.4, "dark")
            band(s, z + 1.4, z + 2.6, 3.7, "accent")
    else:
        for up, ware in ((1, FUEL), (-1, CELLS)):
            s.box("TapLines", (0.0, up * 14.4, 77.0), (15.0, 2.0, 54.0), ware)

    # Accent spine along bow and quay block, a few light slits in bands.
    for up in (1, -1):
        for x in (-19.0, 19.0):
            top_patch(s, "Spine", x, 2.2, -68.0, -38.0, "accent", up)
            if fine:
                top_patch(s, "Spine", x, 2.2, -92.0, -71.0, "accent", up)
        for x in (-46.0, -30.0, 30.0, 46.0) if fine else (-38.0, 38.0):
            common.decal(s, "RakeSlit", (x, up * (RAKE[0][2] + 0.06), 111.4), (9.0, 0.0, 1.0), (0, up, 0), "window")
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
                s.cyl("Hatch", (x, up * 38.2, z), 3.6, 0.7, "dark", axis="Y", segments=8)
                s.cyl("HatchCap", (x, up * 38.7, z), 2.0, 0.6, "accent", axis="Y", segments=8)
        for x in (-6.0, 0.0, 6.0):
            top_patch(s, "Vent", x, 3.2, -34.0, -31.0, "dark", up)
        for x in (-7.0, 7.0):
            for z in (-59.0, -55.0, -47.0, -43.0):
                s.box("BlisterRib", (x, up * 42.1, z), (6.0, 0.4, 1.4), "second")
        for x, _, _ in lines:
            for z in (57.0, 68.0, 72.0, 90.0, 98.0):
                s.box("LineClamp", (x, up * 14.6, z), (4.2, 3.6, 1.2), "dark")
        for x in (-52.0, -40.0, -18.0, 0.0, 18.0, 40.0, 52.0):
            s.box("RakeRib", (x, up * 16.4, 113.0), (1.0, 0.6, 5.6), "dark")
        for x in (-22.0, -10.0, 10.0, 22.0):
            top_patch(s, "BrowSlit", x, 8.0, -100.4, -99.2, "window", up)
    for side in (-1, 1):
        for z in (-92.0, -84.0, -76.0):
            side_slit(s, side, 0.0, z, z + 4.0, 3.0, "dark")
        common.decal(s, "RakeEnd", (side * 61.02, 0.0, 113.0), (0.0, 18.0, 2.0), (side, 0, 0), "warn")
        for y in (-8.0, 8.0):
            s.between("FinRail", (side * 20.0, y * 0.66, 72.0), (side * 56.0, y * 0.66, 107.0), 0.6, "second")
        # Antenna masts at the rake ends.
        s.between("Mast", (side * 55.0, 16.0, 112.0), (side * 55.0, 29.0, 115.0), 0.45)
        s.box("MastLamp", (side * 55.0, 29.4, 115.1), (1.0, 1.0, 1.0), "engine")
