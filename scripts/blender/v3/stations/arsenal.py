"""Arsenal (arsenal), docs/station-design.md §11 and §12: a vault for ordnance.

The armoured casemate behind the Schlund carries three giant rounds, half sunk
into its back, and three powder magazines in a row under the keel with the
third Fluegelkai.  An
octagonal blast wall closes the casemate aft.  Far behind it, at the end of a
braced boom, sits the magazine lock with its two armour doors and the freight
fork (armoured cells), so that a burning magazine cannot take the station with
it."""
import math

from stations import common

ACCENT = "#6B7340"

FACE = -68.0
# Casemate: (z, half width, bottom, top, chamfer).
HULL = [(-67.5, 52.0, -15.0, 16.5, 5.0), (-58.0, 53.0, -26.0, 28.0, 12.0), (-36.0, 54.0, -32.0, 34.0, 14.8),
        (16.0, 54.0, -32.0, 34.0, 14.8), (30.0, 46.0, -28.0, 30.0, 12.0)]
# Half width of the casemate flanks, where quays 1 and 2 start.
FLANK = HULL[2][1]
# Blast wall: front and rear face, half width, bottom, top, chamfer.
WALL, WALL_END, WALL_HALF, WALL_LOW, WALL_HIGH, WALL_CHAMFER = 30.0, 37.0, 54.0, -37.0, 56.0, 20.8
# Design y below and above which the body leans back (the block of gates): faces
# across the lean need an edge there, else what lies on them sinks into them.
KINKS = (-10.0, 12.8)
# Powder magazines under the keel, one behind the other: half width, and the
# design z of each (the first starts in the stretched gate section, so that all
# three are 20 long as built).
MAGAZINE_HALF = 14.0
MAGAZINES = [(-34.3, -20.0), (-16.0, 4.0), (8.0, 28.0)]
# Aft end of the beam of the third quay: it leans back to the quay face.
BEAM_END = -1.0
QUAYS = [{"x0": FLANK, "x1": FLANK + 204.0, "y": 0.0, "z": 14.0},
         {"x0": -FLANK, "x1": -FLANK - 204.0, "y": 0.0, "z": 14.0},
         # The third quay hangs on the magazines under the keel.
         # (its root just outside the bands of the magazines)
         {"x0": -MAGAZINE_HALF - 0.5, "x1": -MAGAZINE_HALF - 212.5, "y": -66.0, "z": 14.0}]
# Magazine lock: the cells open aft at LOCK_AT, the head ends behind them.
LOCK_Y, LOCK_AT = -20.0, 128.0
LOCK_BACK = LOCK_AT - common.CELL_DEPTH
# Rounds on the back: (x, radius, tip, shoulder, base); axes at the casemate top.
ROUND_Y = 34.0
ROUNDS = [(0.0, 14.0, -60.0, -36.0, 26.0), (-28.0, 11.0, -52.0, -32.0, 23.0),
          (28.0, 11.0, -52.0, -32.0, 23.0)]
STRUTS = [((side * 30.0, -30.0, 36.0), (side * 24.0, -30.0, 90.0)) for side in (-1, 1)]
TIES = [((side * 24.0, 44.0, 36.0), (side * 22.0, -3.0, 93.0)) for side in (-1, 1)]


def section(z):
    """(half width, bottom, top, chamfer) of the casemate at z."""
    for a, b in zip(HULL, HULL[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))
    return tuple((HULL[0] if z < HULL[0][0] else HULL[-1])[1:])


def _mirrored(low, high):
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


def _slices(low, high, cuts):
    """The stretches of low..high between the `cuts` inside it."""
    edges = [low] + [c for c in cuts if low < c < high] + [high]
    return list(zip(edges, edges[1:]))


def _casemate_boxes():
    """Two boxes per length of the casemate follow its eight sides; in front of
    the gate's back wall they leave the tunnel free."""
    boxes = []
    for z0, z1 in ((-67.5, -63.0), (-63.0, -58.0), (-58.0, -47.0), (-47.0, -36.0), (-36.0, -24.0),
                   (-24.0, 16.0), (16.0, 30.0)):
        half, bottom, top, chamfer = section((z0 + z1) / 2.0)
        cut = chamfer * 0.65
        # (half width, bottom, top) of the wide and of the tall box.
        for x, low, high in ((half, bottom + cut, top - cut), (half - cut, bottom, top)):
            x, low, high = round(x, 1), round(low, 1), round(high, 1)
            if z0 >= -24.0:
                boxes.append(((-x, low, z0), (x, high, z1)))
                continue
            # The leaning front is cut just below and above the emitters on it.
            cuts = (-12.4, 14.2) if z0 == HULL[0][0] else ()
            boxes += [((-x, a, z0), (x, b, z1))
                      for span in ((10.0, high), (low, -10.0)) for a, b in _slices(*span, cuts)]
        if z0 < -24.0:
            boxes += _mirrored((51.0, -10.0, z0), (round(half, 1), 10.0, z1))
    return boxes


def _diagonal_boxes(a, b, steps, radius):
    boxes = []
    for step in range(steps):
        p, q = ([a[i] + (b[i] - a[i]) * (step + k) / steps for i in range(3)] for k in (0, 1))
        boxes.append((tuple(round(min(p[i], q[i]) - radius, 2) for i in range(3)),
                      tuple(round(max(p[i], q[i]) + radius, 2) for i in range(3))))
    return boxes


def _round_boxes():
    boxes = []
    for x, radius, tip, shoulder, base in ROUNDS:
        wide, top, nose = radius * 0.86, ROUND_Y + radius * 0.966, shoulder - tip
        boxes.append(((x - wide, ROUND_Y, shoulder), (x + wide, round(top, 2), base + 2.0)))
        # The ogive in three steps: (from, to) along the nose, share of the radius.
        for start, stop, share in ((0.0, 0.18, 0.34), (0.18, 0.48, 0.74), (0.48, 1.0, 0.93)):
            reach = round(radius * share, 2)
            boxes.append(((x - reach, ROUND_Y - reach, round(tip + nose * start, 2)),
                          (x + reach, ROUND_Y + reach, round(tip + nose * stop, 2))))
    return boxes


def _wall_boxes():
    cut = WALL_CHAMFER
    flat = WALL_HALF - cut
    # (half width, bottom, top), each cut in height so that it follows the lean.
    steps = [(WALL_HALF, WALL_LOW + cut * 0.9, WALL_HIGH - cut * 0.9),
             (flat + cut * 0.55, WALL_LOW + cut * 0.45, WALL_HIGH - cut * 0.45),
             (flat + cut * 0.15, WALL_LOW, WALL_HIGH)]
    return [((-x, a, WALL), (x, b, WALL_END)) for x, low, high in steps
            for a, b in _slices(low, high, (-17.0, *KINKS, 32.5))]


def _turrets():
    return ([("M", 0.0, 47.8, -6.0), ("M", 0.0, -70.3, -6.0),
             ("S", 0.0, WALL_HIGH + 0.3, 33.5), ("S", 0.0, -38.3, 95.0)]
            + [common.quay_turret(quay, "S", below=below) for quay in QUAYS[:2] for below in (False, True)])


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 2,
    "quays": QUAYS,
    "terminal": {"at": (0.0, LOCK_Y, LOCK_AT), "field": "small",
                 "cells": common.cell_grid(0.0, LOCK_Y, 4, 2, "armored"), "emitters": 2},
    "turrets": _turrets(),
    "projectors": (
        # Front face, above and below the gate.
        [(sx * 40.0, y, -67.6, (0, 0, -1)) for sx in (-1, 1) for y in (14.4, -12.6)]
        # Flanks of the casemate.
        + [(sx * (FLANK + 0.2), y, z, (sx, 0, 0)) for sx in (-1, 1) for y, z in ((11.0, -18.0), (-11.0, 4.0))]
        # On the outer rounds and under the casemate.
        + [(sx * 28.0, 44.85, 6.0, (0, 1, 0)) for sx in (-1, 1)]
        + [(sx * 32.0, -32.2, -6.0, (0, -1, 0)) for sx in (-1, 1)]
        # Aft face of the blast wall.
        + [(sx * 38.0, y, WALL_END + 0.2, (0, 0, 1)) for sx in (-1, 1) for y in (32.0, -16.0)]
        # Magazine lock.
        + [(0.0, -1.8, 97.0, (0, 1, 0))]
        + [(sx * 17.0, -38.2, 97.0, (0, -1, 0)) for sx in (-1, 1)]
    ),
    "hull": (
        _casemate_boxes()
        # Quay roots and the cheek plates beside the gate.
        + _mirrored((FLANK, -6.5, -34.0), (FLANK + 2.6, 6.5, 14.0))
        + _mirrored((51.0, -20.0, -67.0), (55.1, 21.0, -58.0))
        + _mirrored((51.2, -18.0, -58.0), (55.1, 19.0, -44.0))
        + _round_boxes()
        # Blast wall, its masts, the collar of the boom and the bracing fins.
        + _wall_boxes()
        + _mirrored((35.4, 55.0, 32.0), (38.8, 67.0, 35.0))
        + [((-13.0, -33.0, WALL_END), (13.0, -7.0, 40.0))]
        + [((x - 1.2, 28.0, z0), (x + 1.2, top, z1)) for x in (-15.8, 15.8)
           for z0, z1, top in ((8.0, 19.0, 43.0), (19.0, 30.0, 51.0))]
        + [((x - 1.2, 24.0, z0), (x + 1.2, top, z1)) for x in (-40.0, 40.0)
           for z0, z1, top in ((10.0, 20.0, 41.0), (20.0, 30.0, 49.0))]
        # Magazines under the keel, their spine and the root of the third quay.
        + [((-MAGAZINE_HALF, -70.0, z0), (MAGAZINE_HALF, -32.0, z1)) for z0, z1 in MAGAZINES]
        + [((-7.0, -56.0, -28.0), (7.0, -32.0, 26.0)),
           ((-MAGAZINE_HALF - 1.4, -69.8, -31.0), (-MAGAZINE_HALF, -62.2, BEAM_END))]
        # Boom, the rounds on its rail, its blast collars and braces.
        + [((-8.0, -28.0, WALL_END), (8.0, -12.0, 86.0)), ((-1.8, -12.0, 40.0), (1.8, -8.1, 73.6))]
        + [((-12.0, -32.0, z - 1.6), (12.0, -8.0, z + 1.6)) for z in (50.0, 63.0, 76.0)]
        + [box for a, b in STRUTS for box in _diagonal_boxes(a, b, 2, 1.8)]
        + [box for a, b in TIES for box in _diagonal_boxes(a, b, 6, 1.2)]
        # Magazine lock: head, armour doors, hood and sill.
        + [((-25.0, -32.0, 86.0), (25.0, -8.0, 92.0)), ((-34.0, -34.0, 92.0), (34.0, -6.0, LOCK_BACK)),
           ((-28.0, -38.0, 92.0), (28.0, -2.0, 96.6)),
           ((-28.0, -38.0, 96.6), (28.0, -2.0, LOCK_BACK))]
        + _mirrored((34.0, -37.0, 90.0), (37.6, -3.0, 104.0))
        + [((-30.0, -5.2, LOCK_BACK), (30.0, -2.0, 113.0)), ((-30.0, -38.0, LOCK_BACK), (30.0, -34.8, 113.0))]
    ),
}


def build(s):
    common.assemble(s, LAYOUT, body)


# ----------------------------------------------------------------------- helpers
def face(s, name, corners, normal, paint):
    """A quad wound to look towards `normal`."""
    a, b, c = corners[:3]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(n[i] * normal[i] for i in range(3)) > 0 else corners[::-1], paint)


def hazard(s, origin, along, across, normal, count):
    """A warning band: slanted yellow bars on black, on a flat surface."""
    def at(u, v, lift):
        return tuple(origin[i] + along[i] * u + across[i] * v + normal[i] * lift for i in range(3))

    face(s, "HazardBase", [at(0, 0, 0.02), at(1, 0, 0.02), at(1, 1, 0.02), at(0, 1, 0.02)], normal, "dark")
    if s.lod == "LOD2":
        count = max(2, count // 4)
    elif s.lod == "LOD1":
        count = max(2, count // 2)
    for i in range(count):
        u = i / count
        face(s, "Hazard", [at(u, 0, 0.05), at(u + 0.5 / count, 0, 0.05), at(u + 1.0 / count, 1, 0.05),
                           at(u + 0.5 / count, 1, 0.05)], normal, "warn")


def revolve(s, name, x, y, rings, paint):
    """A faceted solid around an axis along Z; `rings` are (z, radius), a flat
    side on top."""
    sides = {"LOD0": 12, "LOD1": 8, "LOD2": 6}[s.lod]
    vertices = [(x + radius * math.cos(math.pi / 2 + math.pi / sides * (2 * k + 1)),
                 y + radius * math.sin(math.pi / 2 + math.pi / sides * (2 * k + 1)), z)
                for z, radius in rings for k in range(sides)]
    faces = [tuple(range(sides - 1, -1, -1)), tuple(range((len(rings) - 1) * sides, len(rings) * sides))]
    for ring in range(len(rings) - 1):
        a, b = ring * sides, (ring + 1) * sides
        faces += [(a + k, a + (k + 1) % sides, b + (k + 1) % sides, b + k) for k in range(sides)]
    s.mesh(name, vertices, faces, paint)


def fin(s, name, x, y, z0, z1, high, thick, paint):
    """A triangular brace in the YZ plane, rising aft to `high`."""
    half = thick / 2.0
    vertices = [(x - half, y, z0), (x - half, y, z1), (x - half, high, z1),
                (x + half, y, z0), (x + half, y, z1), (x + half, high, z1)]
    s.mesh(name, vertices, [(0, 1, 2), (3, 5, 4), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], paint)


def wall_outline(inset):
    """The eight corners of the blast wall, counter-clockwise seen from aft."""
    half, low, high = WALL_HALF - inset, WALL_LOW + inset, WALL_HIGH - inset
    cut = WALL_CHAMFER - inset * 0.586
    return [(-half + cut, low), (half - cut, low), (half, low + cut), (half, high - cut),
            (half - cut, high), (-half + cut, high), (-half, high - cut), (-half, low + cut)]


def wall_hull(s):
    """The blast wall: a loft of octagons with an edge at both kinks."""
    low, high = KINKS
    vertices = []
    for z, inset in ((WALL, 3.0), (WALL + 3.0, 0.0), (WALL_END, 0.0)):
        half, bottom, top = WALL_HALF - inset, WALL_LOW + inset, WALL_HIGH - inset
        cut = WALL_CHAMFER - inset * 0.6
        ring = [(-half + cut, bottom), (half - cut, bottom), (half, bottom + cut), (half, low), (half, high),
                (half, top - cut), (half - cut, top), (-half + cut, top), (-half, top - cut), (-half, high),
                (-half, low), (-half, bottom + cut)]
        vertices += [(x, y, z) for x, y in ring]
    # The ends in three strips: below, between and above the kinks.
    strips = [(0, 1, 2, 3, 10, 11), (10, 3, 4, 9), (9, 4, 5, 6, 7, 8)]
    faces = [strip[::-1] for strip in strips] + [tuple(24 + i for i in strip) for strip in strips]
    for a in (0, 12):
        faces += [(a + k, a + (k + 1) % 12, a + 12 + (k + 1) % 12, a + 12 + k) for k in range(12)]
    s.mesh("Wall", vertices, faces, "plate")


def crest(s, centre, across, up, normal, radius):
    """The mark of the arsenal: three rounds on a black octagon."""
    def at(u, v, lift):
        return tuple(centre[i] + across[i] * u * radius + up[i] * v * radius + normal[i] * lift for i in range(3))

    for paint, size, lift in (("accent", 1.0, 0.0), ("dark", 0.82, 0.04)):
        corners = [at(size * math.cos(math.pi / 8 + math.pi / 4 * k), size * math.sin(math.pi / 8 + math.pi / 4 * k),
                      lift) for k in range(8)]
        face(s, "Crest", [corners[0], corners[1], corners[2], corners[3]], normal, paint)
        face(s, "Crest", [corners[3], corners[4], corners[7], corners[0]], normal, paint)
        face(s, "Crest", [corners[4], corners[5], corners[6], corners[7]], normal, paint)
    if s.lod == "LOD2":
        return
    for x, high in ((-0.36, 0.2), (0.0, 0.36), (0.36, 0.2)):
        face(s, "CrestRound", [at(x - 0.11, -0.44, 0.08), at(x + 0.11, -0.44, 0.08), at(x + 0.11, high, 0.08),
                               at(x - 0.11, high, 0.08)], normal, "warn")
        face(s, "CrestTip", [at(x - 0.11, high + 0.06, 0.08), at(x + 0.11, high + 0.06, 0.08),
                             at(x + 0.02, high + 0.28, 0.08), at(x - 0.02, high + 0.28, 0.08)], normal, "warn")


# -------------------------------------------------------------------------- body
def body(s):
    fine = s.lod != "LOD2"
    detail = s.lod == "LOD0"
    s.paint["armor"] = "#737A7E"
    s.paint["plate"] = "#454C53"
    s.paint["brass"] = "#A8894A"

    hull = s.loft("Casemate", HULL if fine else [HULL[0], HULL[1], HULL[2], HULL[3], HULL[4]], "armor")
    common.carve_gate(s, LAYOUT, hull)

    front(s, fine, detail)
    armour(s, fine, detail)
    rounds(s, fine, detail)
    blast_wall(s, fine, detail)
    vault(s, fine, detail)
    boom(s, fine, detail)
    lock(s, fine, detail)


def front(s, fine, detail):
    """The face: warning bands above and below the gate, an armoured brow."""
    z = -67.5
    # The upper band runs above the header with the bay numbers.
    for y, high in ((13.2, 2.4), (-13.4, 3.0)):
        hazard(s, (-34.0, y, z), (68.0, 0.0, 0.0), (0.0, high, 0.0), (0, 0, -1), 17)
    # The slope above the gate runs from (y 16.5, z -67.5) to (y 28, z -58).
    run, rise = 9.5, 11.5
    length = math.hypot(run, rise)
    up, out = (0.0, rise / length, run / length), (0.0, run / length, -rise / length)

    def slope(x, t):
        return (x, 16.5 + rise * t + out[1] * 0.08, -67.5 + run * t + out[2] * 0.08)

    crest(s, slope(0.0, 0.5), (-1.0, 0.0, 0.0), up, out, 7.0)
    for side in (-1, 1):
        face(s, "BrowPlate", [slope(side * 11.0, 0.16), slope(side * 42.0, 0.16), slope(side * 38.0, 0.84),
                              slope(side * 13.0, 0.84)], out, "plate")
        hazard(s, slope(min(side * 16.0, side * 34.0), 0.28), (18.0, 0.0, 0.0),
               tuple(c * length * 0.14 for c in up), out, 6)
        common.decal(s, "BrowSlit", (side * 24.0, 24.6, -61.2), (14.0, 0.8, 0.0), (0, 0, -1), "window")
    if not fine:
        return
    for side in (-1, 1):
        x = side * 52.8
        # Cheek plates beside the gate posts.
        s.loft("Cheek", [(-67.0, 1.6, -13.0, 13.0, 0.8, x), (-58.0, 2.3, -20.0, 21.0, 1.2, x),
                         (-44.0, 1.6, -16.0, 17.0, 0.8, side * 53.5)], "plate")
        common.decal(s, "CheekMark", (x, 0.0, -67.02), (1.4, 18.0, 0.0), (0, 0, -1), "accent")
    if not detail:
        return
    for i in range(-3, 4):
        s.box("BrowTooth", (i * 9.0, 17.1, -66.6), (3.4, 2.0, 2.0), "plate")


def armour(s, fine, detail):
    """Belts, applique plates on the flanks and slopes, quay roots, light slits."""
    for z0, z1, paint in ((-27.0, -22.0, "accent"), (7.0, 12.0, "plate")):
        if not fine and paint != "accent":
            continue
        half, bottom, top, chamfer = section((z0 + z1) / 2.0)
        s.loft("Belt", [(z0, half + 0.5, bottom - 0.5, top + 0.5, chamfer),
                        (z1, half + 0.5, bottom - 0.5, top + 0.5, chamfer)], paint)
    for side in (-1, 1):
        x = side * (FLANK + 1.0)
        s.loft("QuayRoot", [(-34.0, 1.2, -3.5, 3.5, 0.8, x), (-26.0, 1.6, -6.5, 6.5, 1.4, x),
                            (14.0, 1.6, -6.5, 6.5, 1.4, x)], "plate")
        normal = (side, 0, 0)
        common.decal(s, "FlankSlit", (side * (FLANK + 0.04), 16.0, -11.0), (0.0, 0.7, 30.0), normal, "window")
        hazard(s, (side * (FLANK + 2.62), -4.0, -20.0), (0.0, 0.0, 30.0), (0.0, 2.2, 0.0), (side, 0, 0), 10)
        if not fine:
            continue
        common.decal(s, "FlankSlit", (side * (FLANK + 0.04), -15.5, -15.0), (0.0, 0.7, 20.0), normal, "window")
        # Applique armour on the upper and lower slopes (eight-sided casemate).
        half, bottom, top, chamfer = section(0.0)
        for up, edge in ((1, top), (-1, bottom)):
            def on_slope(t, z, lift):
                # t = 0 at the flank, 1 at the deck.
                return (side * (half - chamfer * t + lift * 0.7), edge - up * chamfer * (1 - t) + up * lift * 0.7, z)

            for z0, z1, shift in ((-30.0, -14.0, 0.0), (-9.0, 5.0, 0.0)):
                face(s, "SlopePlate", [on_slope(0.14, z0, 0.12), on_slope(0.86, z0 + 4.0, 0.12),
                                       on_slope(0.86, z1, 0.12), on_slope(0.14, z1, 0.12)], (side, up, 0), "plate")
    if not detail:
        return
    for side in (-1, 1):
        for z in (-28.0, -18.0, -8.0, 2.0):
            s.box("FlankBolt", (side * (FLANK + 0.3), -15.5 if z < -26.0 else 11.0 + 6.5, z), (0.8, 1.6, 2.6), "dark")
        # Belly: magazine hatches.
        for z in (-24.0, -8.0, 8.0):
            common.decal(s, "BellyHatch", (side * 33.0, -32.04, z), (8.0, 0.0, 9.0), (0, -1, 0),
                         "plate")
        s.between("Conduit", (side * 51.9, -20.0, -34.0), (side * 51.9, -20.0, 14.0), 0.9)


def rounds(s, fine, detail):
    """The three giant rounds half sunk into the back."""
    for x, radius, tip, shoulder, base in ROUNDS:
        nose = shoulder - tip
        revolve(s, "Nose", x, ROUND_Y, [(tip + 2.0, radius * 0.16), (tip + nose * 0.3, radius * 0.56),
                                        (tip + nose * 0.62, radius * 0.84), (shoulder, radius * 0.99)], "plate")
        revolve(s, "Fuse", x, ROUND_Y, [(tip, radius * 0.06), (tip + 2.5, radius * 0.19)], "brass")
        revolve(s, "Casing", x, ROUND_Y, [(shoulder, radius), (base, radius)], "accent")
        revolve(s, "DrivingBand", x, ROUND_Y, [(shoulder + 3.0, radius + 0.35), (shoulder + 6.0, radius + 0.35)],
                "warn")
        revolve(s, "BaseRing", x, ROUND_Y, [(base - 7.0, radius + 0.5), (base - 2.0, radius + 0.5)], "brass")
        revolve(s, "Base", x, ROUND_Y, [(base, radius * 0.82), (base + 2.0, radius * 0.7)], "dark")
        if not fine:
            continue
        # Saddles that clamp the round to the deck.
        for z in (shoulder + 16.0, base - 13.0):
            revolve(s, "Saddle", x, ROUND_Y, [(z, radius + 0.8), (z + 2.6, radius + 0.8)], "second")
        if not detail:
            continue
        top = ROUND_Y + radius * 0.966
        common.decal(s, "Stencil", (x, top + 0.04, shoulder + 10.0), (radius * 0.3, 0.0, 4.0), (0, 1, 0), "warn")
        for side in (-1, 1):
            s.box("SaddleFoot", (x + side * (radius + 1.0), ROUND_Y + 0.8, shoulder + 17.3), (2.6, 2.0, 4.0), "dark")
            s.box("SaddleFoot", (x + side * (radius + 1.0), ROUND_Y + 0.8, base - 11.7), (2.6, 2.0, 4.0), "dark")
    # Barbette of the upper heavy gun.
    s.cyl("Barbette", (0.0, 46.4, -6.0), 6.8, 2.6, "plate", axis="Y", segments=8)


def blast_wall(s, fine, detail):
    """The octagonal splinter wall between casemate and boom."""
    centre, high = (WALL_LOW + WALL_HIGH) / 2.0, (WALL_HIGH - WALL_LOW) / 2.0
    if fine:
        wall_hull(s)
    else:  # plain octagons (triangle budget)
        s.loft("Wall", [(WALL, WALL_HALF - 3.0, centre - high + 3.0, centre + high - 3.0, WALL_CHAMFER - 1.8),
                        (WALL + 3.0, WALL_HALF, WALL_LOW, WALL_HIGH, WALL_CHAMFER),
                        (WALL_END, WALL_HALF, WALL_LOW, WALL_HIGH, WALL_CHAMFER)], "plate")
    # Raised rim on the aft face.
    outer, inner = wall_outline(1.0), wall_outline(7.0)
    for i in range(8):
        j = (i + 1) % 8
        # The two upright sides are cut at the kinks.
        bends = sorted(KINKS, reverse=outer[j][1] < outer[i][1]) if fine and i in (2, 6) else []
        rows = [outer[i], *((outer[i][0], y) for y in bends), outer[j]]
        under = [inner[i], *((inner[i][0], y) for y in bends), inner[j]]
        for k in range(len(rows) - 1):
            face(s, "WallRim", [(*rows[k], WALL_END + 0.04), (*rows[k + 1], WALL_END + 0.04),
                                (*under[k + 1], WALL_END + 0.04), (*under[k], WALL_END + 0.04)], (0, 0, 1),
                 "accent" if i % 2 else "armor")
    flat = WALL_HALF - WALL_CHAMFER
    for y in (WALL_HIGH - 6.2, WALL_LOW + 2.2):
        hazard(s, (-flat, y, WALL_END + 0.06), (2 * flat, 0.0, 0.0), (0.0, 4.0, 0.0), (0, 0, 1), 12)
    low, top = WALL_LOW + WALL_CHAMFER, WALL_HIGH - WALL_CHAMFER
    for side in (-1, 1):
        x = side * WALL_HALF
        stretches = ((low, KINKS[0], 2), (*KINKS, 4), (KINKS[1], top, 4)) if fine else ((low, top, 9),)
        for y0, y1, bars in stretches:
            hazard(s, (x - side * 6.2, y0, WALL_END + 0.06), (0.0, y1 - y0, 0.0), (side * 4.0, 0.0, 0.0),
                   (0, 0, 1), bars)
        common.decal(s, "WallSlit", (side * (WALL_HALF + 0.03), 10.0, WALL + 5.0), (0.0, 30.0, 0.8),
                     (side, 0, 0), "window")
    # Front face: ribs that show above the casemate.
    for x in (-30.0, 30.0):
        common.decal(s, "WallRib", (x, 44.0, WALL - 0.02), (5.0, 17.0, 0.0), (0, 0, -1), "accent")
    common.decal(s, "WallFrontSlit", (0.0, 51.0, WALL - 0.02), (26.0, 0.8, 0.0), (0, 0, -1), "window")
    for side in (-1, 1):
        fin(s, "Brace", side * 15.8, 28.0, 8.0, WALL + 0.5, 51.0, 2.4, "second")
        fin(s, "Brace", side * 40.0, 24.0, 10.0, WALL + 0.5, 49.0, 2.4, "second")
        # Beacons: ordnance on board.
        s.box("Beacon", (side * 31.0, WALL_HIGH + 0.9, WALL + 4.0), (2.4, 1.8, 2.4), "warn")
        if not fine:
            continue
        common.decal(s, "DeckLamp", (side * 20.0, -16.0, WALL_END + 0.05), (1.6, 1.6, 0.0), (0, 0, 1), "engine")
        s.between("Mast", (side * 36.0, 53.0, WALL + 3.0), (side * 38.0, 66.0, WALL + 4.0), 0.4, "dark")
        s.box("MastLamp", (side * 38.0, 66.4, WALL + 4.0), (1.2, 1.0, 1.2), "engine")
    if not fine:
        return
    crest(s, (0.0, 22.0, WALL_END + 0.08), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0, 0, 1), 13.0)
    # Collar of the boom.
    s.loft("BoomCollar", [(WALL_END - 0.2, 14.0, -34.0, -6.0, 6.0), (WALL_END + 3.0, 11.0, -31.0, -9.0, 5.0)],
           "second")
    if not detail:
        return
    for x in (-36.0, -18.0, 18.0, 36.0):
        for y0, y1 in ((-7.0, KINKS[1]), (KINKS[1], 39.0)):
            s.box("WallStiffener", (x, (y0 + y1) / 2.0, WALL_END + 0.5), (2.4, y1 - y0, 1.0), "second")
    for y in (0.0, 44.0):
        common.decal(s, "WallSeam", (0.0, y, WALL_END + 0.05), (72.0, 0.6, 0.0), (0, 0, 1), "dark")
    for side in (-1, 1):
        for z, x in ((14.0, 15.8), (15.0, 40.0)):
            s.between("BraceRod", (side * x, 30.0, z), (side * x, 44.0, WALL), 0.6, "dark")


def vault(s, fine, detail):
    """Powder magazines in a row under the keel: third quay and lower heavy gun."""
    half = MAGAZINE_HALF
    s.loft("MagazineSpine", [(-31.0, 7.0, -56.0, -29.0, 2.5), (27.0, 7.0, -56.0, -29.0, 2.5)], "second")
    s.loft("QuayBeam", [(-31.0, 1.4, -69.8, -62.2, 0.6, -half), (BEAM_END, 1.4, -69.8, -62.2, 0.6, -half)], "plate")
    for z0, z1 in MAGAZINES:
        sections = [(z0, half - 3.0, -67.0, -28.0, 6.0), (z0 + 1.8, half, -70.0, -28.0, 7.0),
                    (z1 - 2.0, half, -70.0, -28.0, 7.0), (z1, half - 3.0, -67.0, -28.0, 6.0)]
        if not fine:  # plain ends (triangle budget)
            sections = [(z0, *sections[1][1:]), (z1, *sections[2][1:])]
        s.loft("Magazine", sections, "armor")
        # Accent band and warning ring around every magazine.
        for a, b, paint in ((z0 + 3.0, z0 + 6.5, "accent"), (z1 - 5.0, z1 - 3.0, "warn")):
            if not fine and paint == "warn":
                continue
            s.loft("MagazineBand", [(a, half + 0.45, -70.45, -29.0, 7.3), (b, half + 0.45, -70.45, -29.0, 7.3)],
                   paint)
        middle = (z0 + z1) / 2.0 + 0.7
        for side in (-1, 1):
            normal = (side, 0, 0)
            if fine:
                common.decal(s, "MagazineSlit", (side * (half + 0.03), -52.0, middle), (0.0, 0.7, 4.0), normal,
                             "window")
                common.decal(s, "MagazineLamp", (side * (half + 0.03), -43.0, middle), (0.0, 1.6, 2.0), normal,
                             "engine")
            if detail:
                s.box("MagazineClamp", (side * (half + 0.2), -37.0, middle), (1.6, 5.0, 3.0), "dark")
    if not detail:
        return
    for side in (-1, 1):
        s.between("MagazinePipe", (side * 12.4, -33.5, -30.0), (side * 12.4, -33.5, 27.0), 1.0)


def boom(s, fine, detail):
    """The braced boom to the magazine lock, with its ammunition rail."""
    s.loft("Boom", [(WALL_END, 8.0, -28.0, -12.0, 3.6), (86.5, 8.0, -28.0, -12.0, 3.6)], "armor")
    for z in (50.0, 63.0, 76.0):
        s.loft("BlastCollar", [(z - 1.6, 12.0, -32.0, -8.0, 5.0), (z + 1.6, 12.0, -32.0, -8.0, 5.0)], "plate")
        hazard(s, (-6.5, -11.0, z + 1.6), (13.0, 0.0, 0.0), (0.0, 2.4, 0.0), (0, 0, 1), 4)
    for a, b in STRUTS:
        s.between("Strut", a, b, 1.6, "second")
    for a, b in TIES:
        s.between("Tie", a, b, 1.1, "second")
    for side in (-1, 1):
        common.decal(s, "BoomSlit", (side * 8.03, -20.0, 56.5), (0.0, 0.8, 8.0), (side, 0, 0), "window")
        common.decal(s, "BoomSlit", (side * 8.03, -20.0, 69.5), (0.0, 0.8, 8.0), (side, 0, 0), "window")
    if not fine:
        return
    common.decal(s, "Rail", (0.0, -11.96, 61.5), (5.0, 0.0, 49.0), (0, 1, 0), "dark")
    if not detail:
        return
    for side in (-1, 1):
        s.box("RailGuide", (side * 2.8, -11.7, 61.5), (0.6, 0.6, 48.0), "second")
        s.between("BoomPipe", (side * 6.0, -28.6, WALL_END), (side * 6.0, -28.6, 86.0), 0.8)
        for z in (43.0, 56.5, 69.5, 82.0):
            common.decal(s, "BoomPlate", (side * 8.02, -20.0, z), (0.0, 7.0, 0.5), (side, 0, 0), "dark")
    # Rounds on their way to the lock.
    for z in (40.0, 54.0, 67.0):
        revolve(s, "Shot", 0.0, -9.8, [(z, 0.4), (z + 2.4, 1.6)], "plate")
        revolve(s, "ShotCase", 0.0, -9.8, [(z + 2.4, 1.7), (z + 6.6, 1.7)], "brass")


def lock(s, fine, detail):
    """Magazine lock: armoured head, two armour doors, hood and sill."""
    s.loft("LockHead", [(86.0, 25.0, -32.0, -8.0, 7.0), (92.0, 34.0, -38.0, -2.0, 8.1),
                        (LOCK_BACK, 34.0, -38.0, -2.0, 8.1)], "armor")
    for side in (-1, 1):
        x = side * 35.8
        s.loft("ArmourDoor", [(90.0, 1.8, -34.0, -6.0, 0.8, x), (94.0, 1.8, -37.0, -3.0, 0.8, x),
                              (104.0, 1.8, -37.0, -3.0, 0.8, x)], "plate")
        hazard(s, (side * 37.6, -34.0, 95.0), (0.0, 28.0, 0.0), (0.0, 0.0, 4.0), (side, 0, 0), 8)
        common.decal(s, "DoorBar", (side * 37.63, -20.0, 101.5), (0.0, 24.0, 2.0), (side, 0, 0), "accent")
        common.decal(s, "LockLamp", (side * 35.8, -6.0, 104.03), (1.8, 1.8, 0.0), (0, 0, 1), "warn")
    s.loft("Hood", [(LOCK_BACK, 30.0, -5.2, -2.0, 1.0), (110.0, 30.0, -5.2, -2.0, 1.0),
                    (113.0, 28.0, -5.0, -3.2, 0.6)], "plate")
    s.loft("Sill", [(LOCK_BACK, 30.0, -38.0, -34.8, 1.0), (110.0, 30.0, -38.0, -34.8, 1.0),
                    (113.0, 28.0, -36.8, -35.0, 0.6)], "plate")
    hazard(s, (-26.0, -1.98, 104.0), (52.0, 0.0, 0.0), (0.0, 0.0, 5.0), (0, 1, 0), 13)
    if not fine:
        return
    common.decal(s, "LockSlit", (0.0, -5.0, 91.0 - 0.6), (28.0, 0.8, 0.0), (0, 0, -1), "window")
    for side in (-1, 1):
        common.decal(s, "LockPlate", (side * 14.0, -1.97, 96.0), (10.0, 0.0, 8.0), (0, 1, 0), "accent")
        common.decal(s, "LockSlit", (side * 34.03, -20.0, 92.0), (0.0, 0.8, 3.6), (side, 0, 0), "window")
    if not detail:
        return
    for side in (-1, 1):
        for y in (-32.0, -20.0, -8.0):
            s.box("Hinge", (side * 37.0, y, 92.0), (1.4, 3.2, 3.0), "dark")
        for z in (93.0, 99.0):
            s.box("HeadRib", (side * 24.0, -1.6, z), (2.0, 0.8, 2.0), "second")
