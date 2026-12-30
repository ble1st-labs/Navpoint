"""Rohstoffbörse (docs/station-design.md §11, §12): one wedge hull with the two
Schlunde in its bow and the trading office above them.  Three open ore silos (-X) and
three gas tanks (+X) are sunk halfway into the flanks at the stern; they are the roots
of the four Fluegelkais.  The stern carries the freight fork (ore tippers left, gas taps
right) and the weighbridge below.  It only buys, stores and resells."""
import math

from stations import common

ACCENT = "#8A6247"

FACE = -78.0
STERN = 40.0  # transom: the cells end here
FORK = STERN + common.CELL_DEPTH
SILO_X, SILO_R, SILO_Z = 57.0, 8.0, (-2.5, 14.5, 31.5)  # packed against the transom
QUAY_X, QUAY_Y = 64.5, 34.0  # the wings start at the outer side of silos and tanks
QUAY_TIP_X = QUAY_X + 210.0

# (z, half width of the flank, chine height, half width of deck and of keel).
# All chamfers rise 3:4, which keeps every face of the hull flat.
PROFILE = ((FACE + 0.5, 53.0, 11.0, 49.0, 49.0), (-62.0, 54.5, 13.0, 46.5, 46.5),
           (-36.0, 56.0, 15.0, 40.0, 38.0), (-10.0, 56.5, 17.0, 28.5, 30.5), (STERN, 58.0, 17.0, 30.0, 32.0))

# Ore on the -X flank, gas on the +X flank; upper pair first.
QUAYS = [{"x0": sx * QUAY_X, "x1": sx * QUAY_TIP_X, "y": sy * QUAY_Y, "z": STERN}
         for sy in (1.0, -1.0) for sx in (-1.0, 1.0)]

LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {"at": (0.0, 0.0, FORK), "field": "large",
                 "cells": common.cell_grid(-15.0, 0.0, 8, 2, "tipper") + common.cell_grid(60.0, 0.0, 2, 2, "tap"),
                 "emitters": 4},
    # Heavy guns at the poles, light ones on the quay tips (two up, two down).
    "turrets": [("M", 0.0, 38.3, 8.0), ("M", 0.0, -36.8, 8.0)]
               + [common.quay_turret(quay, "S") for quay in QUAYS],
    "projectors": [(sx * 26.0, 38.2, 28.0, (0, 1, 0)) for sx in (-1.0, 1.0)]
                  + [(sx * 26.0, -36.7, 28.0, (0, -1, 0)) for sx in (-1.0, 1.0)]
                  # On the front of the trading office.
                  + [(sx * 7.0, 25.0, -46.2, (0, 0, -1)) for sx in (-1.0, 1.0)]
                  + [(sx * 38.0, 27.0, STERN + 0.2, (0, 0, 1)) for sx in (-1.0, 1.0)]
                  + [(sx * 42.0, -27.0, STERN + 0.2, (0, 0, 1)) for sx in (-1.0, 1.0)]
                  + [(sx * 58.2, 0.0, -35.0, (int(sx), 0, 0)) for sx in (-1.0, 1.0)]
                  + [(quay["x1"] + common.quay_sign(quay) * 0.2, quay["y"], STERN - 7.0,
                      (int(common.quay_sign(quay)), 0, 0)) for quay in QUAYS],
    "hull": [
        # Bow, around the gate block: flanks, forehead, chin.
        ((-54.5, -13.0, -77.5), (-51.0, 13.0, -62.0)), ((51.0, -13.0, -77.5), (54.5, 13.0, -62.0)),
        ((-51.0, 10.0, -77.5), (51.0, 16.5, -62.0)), ((-51.0, -16.5, -77.5), (51.0, -10.0, -62.0)),
        ((-55.5, -17.0, -62.0), (-51.0, 17.0, -36.0)), ((51.0, -17.0, -62.0), (55.5, 17.0, -36.0)),
        ((-45.0, 10.0, -62.0), (45.0, 23.0, -36.0)), ((-45.0, -23.5, -62.0), (45.0, -10.0, -36.0)),
        # Middle and stern: flank band, deck, keel.
        ((-56.5, -18.0, -36.0), (56.5, 18.0, -10.0)),
        ((-49.0, 18.0, -36.0), (49.0, 23.0, -10.0)), ((-49.0, -23.0, -36.0), (49.0, -18.0, -10.0)),
        ((-38.0, 22.0, -36.0), (38.0, 32.5, -10.0)), ((-38.0, -32.0, -36.0), (38.0, -22.0, -10.0)),
        ((-57.5, -19.0, -10.0), (57.5, 19.0, STERN)),
        ((-50.0, 19.0, -10.0), (50.0, 27.0, STERN)), ((-37.0, 27.0, -10.0), (37.0, 38.0, STERN)),
        ((-50.0, -27.0, -10.0), (50.0, -19.0, STERN)), ((-39.0, -36.5, -10.0), (39.0, -27.0, STERN)),
        # Kontor and weighbridge.
        # Split just below the front emitters: the office face leans back.
        ((-15.0, 23.0, -46.0), (15.0, 24.6, -36.0)), ((-15.0, 24.6, -46.0), (15.0, 35.0, -36.0)),
        ((-18.2, 30.0, -36.0), (18.2, 42.0, -10.0)),
        ((-30.0, -29.0, STERN), (30.0, -24.6, 88.0)),
        # Silos (with their hoppers) and tanks, conveyor and manifold on top.
        ((-65.5, -40.0, -11.0), (-48.5, 45.0, STERN)), ((48.5, -43.0, -11.0), (65.5, 43.0, STERN)),
        ((-63.0, -49.0, -9.0), (-51.0, -40.0, 38.0)),
        ((-60.0, 49.5, -5.0), (-54.0, 54.5, 34.0)), ((55.5, 43.0, -4.5), (58.5, 49.0, 33.5)),
    ]
    # Flank emitter pads and the fairings of the quay roots.
    + [((min(sx * 50.0, sx * 58.0), -4.0, -39.0), (max(sx * 50.0, sx * 58.0), 4.0, -31.0)) for sx in (-1.0, 1.0)]
    + [((min(sx * SILO_X, sx * QUAY_X), sy * QUAY_Y - 4.0, -8.0), (max(sx * SILO_X, sx * QUAY_X), sy * QUAY_Y + 4.0, STERN))
       for sx in (-1.0, 1.0) for sy in (-1.0, 1.0)],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    s.paint["shell"] = "#6C757E"
    s.paint["plate"] = "#8B9298"
    s.paint["rock"] = "#6B4A33"
    detail, fine = s.lod == "LOD0", s.lod != "LOD2"
    hull(s, fine)
    plating(s, detail, fine)
    kontor(s, detail, fine)
    quay_roots(s, fine)
    for z in SILO_Z:
        silo(s, -SILO_X, z, detail, fine)
        tank(s, SILO_X, z, detail, fine)
    conveyor(s, detail, fine)
    manifold(s, detail, fine)
    for side in (-1.0, 1.0):
        s.box("EmitterPad", (side * 54.0, 0.0, -35.0), (8.0, 8.0, 8.0), "shell")
    stern_slits(s, fine)
    weighbridge(s, detail, fine)


# ------------------------------------------------------------------------- hull
def section(z):
    """Outline of the hull at z, counter-clockwise seen from behind."""
    for a, b in zip(PROFILE, PROFILE[1:]):
        if z <= b[0]:
            break
    t = (z - a[0]) / (b[0] - a[0])
    flank, chine, deck, keel = (a[i] + (b[i] - a[i]) * t for i in range(1, 5))
    top, bottom = chine + 0.75 * (flank - deck), -chine - 0.75 * (flank - keel)
    return [(keel, bottom), (flank, -chine), (flank, chine), (deck, top), (-deck, top), (-flank, chine),
            (-flank, -chine), (-keel, bottom)]


# Faces of the outline: 0 lower right, 1 right flank, 2 upper right, 3 deck,
# 4 upper left, 5 left flank, 6 lower left, 7 keel.
def on_hull(face, t, z, lift=0.07):
    points = section(z)
    (ax, ay), (bx, by) = points[face], points[(face + 1) % 8]
    length = ((bx - ax) ** 2 + (by - ay) ** 2) ** 0.5
    return (ax + (bx - ax) * t + (by - ay) / length * lift, ay + (by - ay) * t - (bx - ax) / length * lift, z)


def band(s, face, t0, t1, z0, z1, paint, lift=0.07):
    """A strip lying on one face of the hull, from z0 to z1."""
    cuts = [z0] + [row[0] for row in PROFILE if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        s.quad("Band", [on_hull(face, t0, a, lift), on_hull(face, t1, a, lift), on_hull(face, t1, b, lift),
                        on_hull(face, t0, b, lift)], paint)


def hull(s, fine):
    stations = [row[0] for row in PROFILE if fine or row[0] != -62.0]
    vertices = [(x, y, z) for z in stations for x, y in section(z)]
    faces = [tuple(range(7, -1, -1))]
    for ring in range(len(stations) - 1):
        a, b = ring * 8, ring * 8 + 8
        faces += [(a + i, a + (i + 1) % 8, b + (i + 1) % 8, b + i) for i in range(8)]
    faces.append(tuple(range(len(vertices) - 8, len(vertices))))
    part = s.mesh("Hull", vertices, faces, "shell")
    common.carve_gate(s, LAYOUT, part)


def plating(s, detail, fine):
    """Chine stripes, plates, seams and a few narrow light slits."""
    front = FACE + 1.0
    # Accent lines along the upper chines: they draw the wedge from afar.
    for face, t0, t1 in ((1, 0.86, 0.99), (5, 0.01, 0.14)):
        band(s, face, t0, t1, front, STERN - 0.2, "accent")
    # Dark recess along the flanks in front of the silos.
    for face in (1, 5):
        band(s, face, 0.3, 0.7, front + 3.0, -41.0, "dark")
        band(s, face, 0.47, 0.53, front + 6.0, -45.0, "window", 0.12)
    for face in (2, 4):
        inner = (0.62, 0.68) if face == 2 else (0.32, 0.38)
        for z0, z1 in ((-72.0, -63.0), (-58.0, -48.0), (-6.0, 6.0), (11.0, 23.0)):
            band(s, face, *inner, z0, z1, "window")
    if not fine:
        return
    # Armour plates on the deck and the keel.
    band(s, 3, 0.08, 0.3, -34.0, STERN - 3.0, "plate")
    band(s, 3, 0.7, 0.92, -34.0, STERN - 3.0, "plate")
    band(s, 7, 0.1, 0.34, -58.0, STERN - 3.0, "dark")
    band(s, 7, 0.66, 0.9, -58.0, STERN - 3.0, "dark")
    band(s, 7, 0.48, 0.52, -70.0, STERN - 4.0, "accent")
    for face in (2, 4):
        span = (0.04, 0.5) if face == 2 else (0.5, 0.96)
        band(s, face, *span, -44.0, -30.0, "plate")
    for face in (0, 6):
        span = (0.2, 0.8)
        band(s, face, *span, -54.0, -30.0, "plate")
        band(s, face, 0.47, 0.53, -22.0, -8.0, "window")
        band(s, face, 0.47, 0.53, 0.0, 14.0, "window")
    # Slits beside the gate numbers, above and below the frame.
    for side in (-1.0, 1.0):
        for y in (-12.0, 12.0):
            common.decal(s, "BowSlit", (side * 35.0, y, FACE + 0.46), (18.0, 0.7, 0.0), (0, 0, -1), "window")
    if not detail:
        return
    for z in (-54.0, -24.0, 2.0, 20.0, 34.0):
        for face in range(8):
            if z < FACE + common.DESIGN_DEPTH + 1.0 and face in (1, 5):
                continue
            band(s, face, 0.0, 1.0, z, z + 0.45, "dark", 0.1)
    for side in (-1.0, 1.0):
        for z in (15.0, 34.0):
            s.box("DeckVent", (side * 16.0, 38.3, z), (9.0, 0.6, 3.2), "dark")
        s.box("KeelTank", (side * 16.0, -36.9, -6.0), (10.0, 0.8, 14.0), "dark")
        s.between("Mast", (side * 24.0, 37.8, 36.0), (side * 24.0, 50.0, 39.0), 0.3)
        s.box("MastLamp", (side * 24.0, 50.4, 39.0), (0.9, 0.9, 0.9), "warn")


def kontor(s, detail, fine):
    """The trading office: a low blister sunk into the forehead."""
    s.loft("Kontor", [(-46.0, 12.0, 20.0, 29.0, 2.5), (-34.0, 18.0, 24.0, 39.0, 5.0),
                      (-18.0, 18.0, 30.0, 42.0, 5.0), (-9.0, 12.0, 32.0, 40.0, 3.0)], "plate")
    s.loft("KontorGlass", [(-34.2, 18.15, 33.0, 35.4, 0.3), (-18.0, 18.15, 34.6, 37.0, 0.3)], "canopy")
    if detail:
        for side in (-1.0, 1.0):
            common.decal(s, "Skylight", (side * 5.0, 42.03, -23.0), (1.0, 0.0, 8.0), (0, 1, 0), "window")
            for z in (-31.0, -27.0, -23.0):
                y = 34.2 + (z + 34.2) * 0.099
                s.box("Mullion", (side * 18.2, y, z), (0.3, 2.6, 0.35), "dark")


# ------------------------------------------------------------------------- flanks
def quay_roots(s, fine):
    """Fairings that carry the wings out of the silos and tanks."""
    for side in (-1.0, 1.0):
        for up in (-1.0, 1.0):
            y = up * QUAY_Y
            edge = side * (QUAY_X + 0.2)
            s.plate("QuayRoot", [(side * 52.0, -8.0), (edge, -6.0), (edge, STERN - 0.1), (side * 52.0, STERN - 0.1)],
                    y, 8.0, "shell")
            if fine:
                s.box("RootBand", (edge, y, 17.0), (0.5, 2.0, 45.0), "accent")


def ring(s, name, x, y0, y1, z, outer, inner, segments, paint):
    """An open octagonal collar (the mouth of a silo)."""
    loops = []
    for radius, y in ((outer, y0), (outer, y1), (inner, y1), (inner, y0)):
        loops += [(x + radius * math.cos(2 * math.pi * (i + 0.5) / segments), y,
                   z + radius * math.sin(2 * math.pi * (i + 0.5) / segments)) for i in range(segments)]
    faces = []
    for loop in range(3):
        for i in range(segments):
            a, b = loop * segments, (loop + 1) * segments
            j = (i + 1) % segments
            faces.append((a + i, b + i, b + j, a + j))
    s.mesh(name, loops, faces, paint)


def silo(s, x, z, detail, fine):
    """An open ore silo: hopper below, the heap visible from above."""
    if not fine:
        s.cyl("Silo", (x, 0.0, z), SILO_R, 82.0, "accent", axis="Y")
        s.cyl("Heap", (x, 43.5, z), SILO_R - 1.0, 5.0, "rock", axis="Y", radius_top=1.5)
        return
    s.cyl("Silo", (x, 0.0, z), SILO_R, 80.0, "accent", axis="Y", segments=10)
    s.cyl("Hopper", (x, -43.0, z), 5.0, 6.0, "second", axis="Y", segments=10, radius_top=SILO_R)
    s.cyl("Outlet", (x, -47.5, z), 3.4, 3.0, "dark", axis="Y", segments=8)
    ring(s, "Mouth", x, 39.6, 44.6, z, SILO_R + 0.4, SILO_R - 1.2, 10 if detail else 8, "dark")
    s.cyl("Heap", (x, 43.5, z), SILO_R - 1.3, 7.0, "rock", axis="Y", segments=7, radius_top=1.2)
    for y in (-27.0, 27.0):
        s.cyl("SiloBand", (x, y, z), SILO_R + 0.35, 2.0, "dark", axis="Y", segments=10)
    if detail:
        for y in (-12.0, 12.0):
            s.cyl("SiloHoop", (x, y, z), SILO_R + 0.2, 0.6, "plate", axis="Y", segments=10)
        s.box("SiloGauge", (x - SILO_R + 0.1, 16.0, z), (0.4, 6.0, 1.0), "window")
        s.box("OutletLamp", (x, -49.3, z), (1.2, 0.6, 1.2), "warn")


def tank(s, x, z, detail, fine):
    """A gas tank with domed ends."""
    if not fine:
        s.cyl("Tank", (x, 0.0, z), SILO_R, 74.0, "hull", axis="Y")
        for up in (-1.0, 1.0):
            s.cyl("Dome", (x, up * 40.0, z), SILO_R if up > 0 else 3.0, 6.0, "hull", axis="Y",
                  radius_top=3.0 if up > 0 else SILO_R)
        s.cyl("TankBand", (x, 20.0, z), SILO_R + 0.3, 5.0, "accent", axis="Y")
        return
    s.cyl("Tank", (x, 0.0, z), SILO_R, 74.0, "hull", axis="Y")
    s.cyl("Shoulder", (x, 39.0, z), SILO_R, 4.0, "hull", axis="Y", radius_top=0.7 * SILO_R)
    s.cyl("Dome", (x, 42.0, z), 0.7 * SILO_R, 2.0, "hull", axis="Y", radius_top=0.3 * SILO_R)
    s.cyl("Shoulder", (x, -39.0, z), 0.7 * SILO_R, 4.0, "hull", axis="Y", radius_top=SILO_R)
    s.cyl("Dome", (x, -42.0, z), 0.3 * SILO_R, 2.0, "hull", axis="Y", radius_top=0.7 * SILO_R)
    s.cyl("Valve", (x, 44.0, z), 1.8, 2.4, "dark", axis="Y", segments=8)
    s.cyl("Drain", (x, -44.0, z), 1.8, 2.4, "dark", axis="Y", segments=8)
    for y, thick in ((-22.0, 6.0), (-12.0, 1.4), (20.0, 6.0)):
        s.cyl("TankBand", (x, y, z), SILO_R + 0.3, thick, "accent", axis="Y")
    if detail:
        s.box("TankGauge", (x + SILO_R, 6.0, z), (0.4, 8.0, 1.0), "window")
        s.box("TankLamp", (x, 45.6, z), (0.9, 0.9, 0.9), "engine")


def conveyor(s, detail, fine):
    """Drops the bought ore into the silos, fed from the deck."""
    x, first, last = -SILO_X, SILO_Z[0], SILO_Z[-1]
    s.box("Conveyor", (x, 51.5, (first + last) / 2), (5.0, 3.4, last - first + 5.0), "shell")
    if not fine:
        return
    s.box("ConveyorCover", (x, 53.5, (first + last) / 2), (3.6, 0.8, last - first + 3.0), "warn")
    s.between("Feeder", (-24.0, 37.0, first), (x, 51.0, first), 1.7, "shell")
    for z in SILO_Z:
        s.between("Chute", (x, 50.0, z), (x, 46.0, z), 1.4, "dark")
    if detail:
        for z in SILO_Z:
            for side in (-1.0, 1.0):
                s.between("Brace", (x + side * (SILO_R - 0.6), 44.0, z), (x, 50.0, z), 0.5, "plate")
        for z in (first + last) / 2 + 8.5, (first + last) / 2 - 8.5:
            s.box("ConveyorLamp", (x, 54.2, z), (0.9, 0.7, 0.9), "warn")


def manifold(s, detail, fine):
    """Connects the valves of the gas tanks and runs down into the deck."""
    if not fine:
        return
    x, first, last = SILO_X, SILO_Z[0], SILO_Z[-1]
    s.between("Manifold", (x, 46.6, first), (x, 46.6, last), 1.1, "accent")
    s.between("Downpipe", (x, 46.6, first), (24.0, 36.5, first), 1.5, "accent")
    if detail:
        s.between("Return", (x - 6.0, 38.0, last), (26.0, 37.0, last), 0.9, "plate")
        for z in SILO_Z:
            s.cyl("Wheel", (x, 48.2, z), 2.0, 0.5, "warn", axis="Y", segments=8)


# -------------------------------------------------------------------------- stern
def stern_slits(s, fine):
    """Light slits above and below the freight cells."""
    if not fine:
        return
    for side in (-1.0, 1.0):
        for y in (31.0, 23.0, -19.0):
            common.decal(s, "SternSlit", (side * 24.0, y, STERN + 0.03), (20.0, 0.7, 0.0), (0, 0, 1), "window")


def weighbridge(s, detail, fine):
    """The scale under the fork: a deck with a load plate and hazard stripes."""
    s.box("Weighbridge", (0.0, -26.9, (STERN - 0.3 + 88.0) / 2), (60.0, 4.0, 88.0 - STERN + 0.3), "shell")
    common.decal(s, "LoadPlate", (0.0, -24.88, 66.0), (38.0, 0.0, 30.0), (0, 1, 0), "plate")
    for side in (-1.0, 1.0):
        s.between("ScaleStrut", (side * 22.0, -35.5, STERN - 2.0), (side * 24.0, -28.6, 74.0), 1.5, "dark")
    if not fine:
        return
    for i in range(12):
        common.decal(s, "ScaleStripe", (-27.5 + i * 5.0, -26.9, 88.02), (5.0, 2.6, 0.0), (0, 0, 1),
                     "warn" if i % 2 == 0 else "dark")
    for i in range(10):
        common.decal(s, "ScaleStripe", (-22.5 + i * 5.0, -24.86, 85.5), (5.0, 0.0, 3.0), (0, 1, 0),
                     "warn" if i % 2 == 0 else "dark")
    for side in (-1.0, 1.0):
        common.decal(s, "ScaleEdge", (side * 20.0, -24.86, 66.0), (1.4, 0.0, 32.0), (0, 1, 0), "warn")
        common.decal(s, "ScaleRail", (side * 28.0, -24.86, 64.0), (1.2, 0.0, 44.0), (0, 1, 0), "accent")
        for z in (44.0, 64.0, 84.0):
            s.box("ScaleLamp", (side * 29.2, -24.5, z), (1.0, 0.9, 1.0), "engine")
    if detail:
        # The weigh hut with its glazing, clear of the load plate.
        s.loft("WeighHut", [(42.0, 4.0, -25.0, -19.0, 1.0), (48.0, 4.0, -25.0, -19.0, 1.0)], "plate")
        common.decal(s, "HutGlass", (0.0, -21.0, 48.02), (6.0, 1.6, 0.0), (0, 0, 1), "canopy")
        for x in (-12.0, 12.0):
            for z in (54.0, 78.0):
                s.cyl("LoadCell", (x, -24.6, z), 1.8, 0.6, "dark", axis="Y", segments=8)
