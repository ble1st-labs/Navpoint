"""Sektorhauptquartier (docs/station-design.md §11, §12): the flat, wide customs
post at the jumpgate.  One white wedge hull with the Schlund in its bow, the big
gate radar as an upright ring around it, two Fluegelkais with scanner lines on
shoulder fairings, the control tower and the sensor bowl sunk into its roof and
at the stern the customs lane: the yard for seized containers behind bars (-X),
the free comb (+X), the customs office between them and a scanner arch across
the freight fork."""
import math

from stations import common

ACCENT = "#E0B23A"
WHITE, GREY = "#D9DCD6", "#7E8994"

GATE_FACE = -96.0
STERN_Z = 46.0                        # the hull ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall
QUAY_X, QUAY_TIP_X, QUAY_Y, QUAY_Z = 57.5, 255.5, 28.0, 22.0
SHOULDER_X = 34.0                     # inner end of the quay fairings, inside the hull
BOW_UP, BOW_DOWN = 15.0, -12.0        # scan lines above and below the block of gates
YARD_Y, YARD_X = -22.0, 35.0          # centre of the field and of a cell block
BOOM_X = 78.75                        # middle of a boom head
ARCH_Z = FACE_Z + 48.0

# Gate radar: centre radius of the upright ring, half depth and position.
RING_R, RING_HALF, RING_DEPTH, RING_Z = 65.0, 3.5, 4.0, -46.0
POD_Y = RING_R + 5.0                  # deck of the gun pods at the poles
TOWER_Z, BOWL_Z, KEEL_Z, GUN_Z = -66.0, -17.0, -14.0, 14.0
# Seized goods on the -X side, free storage on the +X side.
CELLS = common.cell_grid(-YARD_X, YARD_Y, 3, 2, "armored") + common.cell_grid(YARD_X, YARD_Y, 3, 2, "comb")
# Astern of the quays the template narrows whatever lies outside the cell wall.
SLIM_FROM = max(abs(cell[0]) for cell in CELLS) + common.CELL_SIZE / 2 + 1.0
# Ring emitters fore and aft: centre radius on the diagonals.
DIAGONAL = (RING_R + 1.0) * 0.7071

# (z, half width, keel y, deck y, half deck, half keel, lower chine, upper chine)
HULL = (
    (GATE_FACE + 0.6, 53.0, -15.0, 18.0, 47.0, 47.0, -8.0, 9.0),
    (-72.0, 55.0, -27.0, 28.0, 39.0, 39.0, -9.0, 11.0),
    (-46.0, 56.0, -37.0, 35.0, 37.0, 36.0, -10.0, 12.0),
    (-28.0, 56.0, -40.0, 36.0, 36.0, 35.0, -10.0, 12.0),
    (8.0, 56.0, -40.0, 36.0, 36.0, 35.0, -10.0, 12.0),
    (QUAY_Z, 56.0, -40.0, 36.0, 37.0, 37.0, -12.0, 11.0),
    (STERN_Z, 57.4, -39.0, 22.0, 44.0, 54.0, -32.0, 6.0),
)

QUAYS = [{"x0": sx * QUAY_X, "x1": sx * QUAY_TIP_X, "y": QUAY_Y, "z": QUAY_Z} for sx in (1.0, -1.0)]
# Spokes of the ring: (end on the hull, angle on the ring, root and tip width).
SPOKES = (
    ((0.0, 34.0), 90.0, 13.0, 8.0), ((0.0, -36.0), 270.0, 13.0, 8.0),
    ((45.0, 22.0), 33.0, 8.0, 5.0), ((-45.0, 22.0), 147.0, 8.0, 5.0),
    ((-45.0, -22.0), 213.0, 8.0, 5.0), ((45.0, -22.0), 327.0, 8.0, 5.0),
)


def section(z):
    """The seven numbers of the cross-section at `z`."""
    if z <= HULL[0][0]:
        return HULL[0][1:]
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 8))
    return HULL[-1][1:]


def ring_xy(degrees, radius=RING_R):
    return (radius * math.cos(math.radians(degrees)), radius * math.sin(math.radians(degrees)))


def span_box(x, y, z):
    """A hit box from three (from, to) pairs in any order."""
    return (tuple(round(min(v), 2) for v in (x, y, z)), tuple(round(max(v), 2) for v in (x, y, z)))


def unslim(x):
    """The design x astern which the template's narrowing puts at `x`: yokes and
    scanner arch have to stay on the booms of the fork, which do not move."""
    beyond = abs(x) - SLIM_FROM
    if beyond <= 0.0:
        return x
    return math.copysign(SLIM_FROM + beyond / (1.0 - common.STERN_TAPER), x)


def cut_at(boxes, *levels):
    """Split boxes at heights `levels`.  The body leans back with the height, so
    a box bounds it loosely; an emitter needs a cut right beside it."""
    for level in levels:
        boxes = [piece for low, high in boxes
                 for piece in ([(low, (high[0], level, high[2])), ((low[0], level, low[2]), high)]
                               if low[1] + 0.05 < level < high[1] - 0.05 else [(low, high)])]
    return boxes


def hull_slices():
    """Hit boxes that follow the wedge: a flank band and three steps above and
    below it.  Around the gate block the middle stays free."""
    boxes = []
    cuts = (HULL[0][0], -84.0, -72.0, -59.0, -46.0, -28.0, 8.0, QUAY_Z, 34.0, STERN_Z)
    for z0, z1 in zip(cuts, cuts[1:]):
        w, low, high, deck, keel, clo, chi = section((z0 + z1) / 2.0)
        gated = z0 < GATE_FACE + common.DESIGN_DEPTH + common.GATE_BACK
        if gated:
            rise = common.DESIGN_RISE
            for side in (-1.0, 1.0):
                boxes.append(span_box((side * common.DESIGN_HALF, side * w), (-rise, rise), (z0, z1)))
        for edge, flat, chine, sign in ((high, deck, chi, 1.0), (low, keel, clo, -1.0)):
            base = sign * common.DESIGN_RISE if gated else 0.0
            steps = [(w - (w - flat) * (i + 0.4) / 3.0, chine + (edge - chine) * i / 3.0,
                      chine + (edge - chine) * (i + 1) / 3.0) for i in range(3)]
            for half, y0, y1 in [(w, base, chine)] + steps:
                if gated and sign * y0 < common.DESIGN_RISE:
                    y0 = base
                if sign * (y1 - y0) > 0.1:
                    boxes.append(span_box((-half, half), (y0, y1), (z0, z1)))
    return boxes


def radar_boxes():
    boxes = []
    for i in range(24):
        points = [ring_xy(angle, RING_R + reach) for angle in (i * 15.0, (i + 1) * 15.0)
                  for reach in (-RING_HALF, RING_HALF)]
        boxes.append(span_box([p[0] for p in points], [p[1] for p in points],
                              (RING_Z - RING_DEPTH, RING_Z + RING_DEPTH)))
    for start, angle, root, tip in SPOKES:
        end = ring_xy(angle, RING_R - RING_HALF)
        for step in range(3):
            a, b = step / 3.0, (step + 1) / 3.0
            half = (root + (tip - root) * a) * 0.22
            xs = [start[0] + (end[0] - start[0]) * t for t in (a, b)]
            ys = [start[1] + (end[1] - start[1]) * t for t in (a, b)]
            wide = half if abs(end[1] - start[1]) > abs(end[0] - start[0]) else 0.0
            tall = half if wide == 0.0 else 0.0
            boxes.append(span_box((min(xs) - wide, max(xs) + wide), (min(ys) - tall, max(ys) + tall),
                                  (RING_Z - root * 0.6, RING_Z + root * 0.6)))
    # Gun pods at the poles of the ring.
    boxes += [span_box((-7.0, 7.0), (sign * RING_R, sign * POD_Y), (RING_Z - 6.5, RING_Z + 6.5))
              for sign in (1.0, -1.0)]
    return boxes


HIT_BOXES = (
    # Cuts just below the upper bow emitters and just past the ring emitters.
    cut_at(hull_slices(), BOW_UP - 0.6)
    + cut_at(radar_boxes(), DIAGONAL + 0.4, -DIAGONAL - 0.4)
    # Shoulder fairings of the quays.
    + [span_box((sx * 40.0, sx * (QUAY_X - 0.1)), (QUAY_Y - 6.5, QUAY_Y + 6.5), (-33.0, QUAY_Z - 0.2))
       for sx in (1.0, -1.0)]
    + [
        # Control tower, sensor bowl, keel dome.
        span_box((-10.0, 10.0), (28.0, 41.5), (TOWER_Z - 10.0, TOWER_Z + 10.0)),
        span_box((-14.0, 14.0), (36.0, 39.2), (BOWL_Z - 14.0, BOWL_Z + 14.0)),
        span_box((-9.0, 9.0), (-47.0, -40.0), (KEEL_Z - 9.0, KEEL_Z + 9.0)),
        # Customs office, cage over the yard, hood over the free comb.
        span_box((-11.5, 11.5), (-37.0, -7.0), (STERN_Z, STERN_Z + 22.0)),
        span_box((-59.0, -13.5), (-7.0, -5.0), (STERN_Z, FACE_Z - 0.5)),
        span_box((13.5, 58.0), (-7.0, -2.5), (STERN_Z, STERN_Z + 18.0)),
    ]
    # Yokes of the fork booms.
    + [span_box((sx * 57.0, sx * unslim(76.0)), (-30.0, -14.0), (STERN_Z, STERN_Z + 7.0)) for sx in (1.0, -1.0)]
    # Scanner arch across the fork.
    + [span_box((sx * unslim(76.0), sx * unslim(81.5)), (-49.0, 1.6), (ARCH_Z - 2.8, ARCH_Z + 2.8))
       for sx in (1.0, -1.0)]
    + [span_box((-unslim(76.0), unslim(76.0)), y, (ARCH_Z - 2.8, ARCH_Z + 2.8))
       for y in ((-1.6, 1.6), (-49.0, -45.0))]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {
        "at": (0.0, YARD_Y, FACE_Z), "field": "large", "emitters": 4,
        "cells": CELLS,
    },
    # Heavy guns on the poles of the radar ring; light ones on the quay tips and
    # the roof, under the belly and under the boom heads.
    "turrets": [("M", 0.0, POD_Y + 0.3, RING_Z), ("M", 0.0, -POD_Y - 0.3, RING_Z),
                ("S", 0.0, 36.3, GUN_Z), ("S", 0.0, -40.3, GUN_Z)]
               + [common.quay_turret(quay, "S") for quay in QUAYS]
               + [("S", sx * (BOOM_X + 0.5), YARD_Y - 6.3, FACE_Z + 97.0) for sx in (1.0, -1.0)],
    "projectors": (
        # Bow, above and below the gate.
        [(sx * 43.0, y, GATE_FACE + 0.4, (0, 0, -1)) for sx in (1, -1) for y in (BOW_UP, BOW_DOWN)]
        # Radar ring: sideways, ahead and astern.
        + [(sx * (RING_R + RING_HALF + 0.2), 0.0, RING_Z, (sx, 0, 0)) for sx in (1, -1)]
        + [(sx * (RING_R + 1.0), 0.0, RING_Z - RING_DEPTH - 0.2, (0, 0, -1)) for sx in (1, -1)]
        + [(sx * DIAGONAL, sy * DIAGONAL, RING_Z + RING_DEPTH + 0.2, (0, 0, 1))
           for sx in (1, -1) for sy in (1, -1)]
        # Flanks, roof and belly.
        + [(sx * (section(-18.0)[0] + 0.2), 0.0, -18.0, (sx, 0, 0)) for sx in (1, -1)]
        + [(sx * 24.0, 36.2, 2.0, (0, 1, 0)) for sx in (1, -1)]
        + [(sx * 24.0, -40.2, 2.0, (0, -1, 0)) for sx in (1, -1)]
        # Stern face above the cells.
        + [(sx * 30.0, 10.0, STERN_Z + 0.2, (0, 0, 1)) for sx in (1, -1)]
        # The scanner arch looks straight into the cells.
        + [(sx * 35.0, y, ARCH_Z - 3.0, (0, 0, -1)) for sx in (1, -1) for y in (0.4, -47.0)]
        # Quay tips and the ends of the fork booms.
        + [(q["x1"] + common.quay_sign(q) * 0.2, q["y"], QUAY_Z - 7.0, (int(common.quay_sign(q)), 0, 0))
           for q in QUAYS]
        + [(sx * BOOM_X, YARD_Y, FACE_Z + 100.2, (0, 0, 1)) for sx in (1, -1)]
    ),
    "hull": HIT_BOXES,
}


def build(s):
    s.paint.update(hull=WHITE, second=GREY)
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def face(s, name, corners, out, paint):
    """A polygon that is visible from the side the vector `out` points to."""
    normal = [0.0, 0.0, 0.0]
    for a, b in zip(corners, corners[1:] + corners[:1]):  # Newell
        for i in range(3):
            j, k = (i + 1) % 3, (i + 2) % 3
            normal[i] += (a[j] - b[j]) * (a[k] + b[k])
    corners = corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1]
    s.mesh(name, corners, [tuple(range(len(corners)))], paint)


def solid(s, name, near, far, paint, caps=True):
    """A closed prism between two matching convex rings of corners."""
    points = list(near) + list(far)
    middle = [sum(p[i] for p in points) / len(points) for i in range(3)]
    count = len(near)
    sides = [[near[i], near[(i + 1) % count], far[(i + 1) % count], far[i]] for i in range(count)]
    for corners in sides + ([list(near), list(far)] if caps else []):
        out = [sum(p[i] for p in corners) / len(corners) - middle[i] for i in range(3)]
        face(s, name, corners, out, paint)


def outline(z, grow=0.0):
    """Cross-section of the hull, counter-clockwise seen from +Z."""
    w, low, high, deck, keel, clo, chi = section(z)
    return [(-keel - grow * 0.5, low - grow, z), (keel + grow * 0.5, low - grow, z), (w + grow, clo - grow * 0.4, z),
            (w + grow, chi + grow * 0.4, z), (deck + grow * 0.5, high + grow, z), (-deck - grow * 0.5, high + grow, z),
            (-w - grow, chi + grow * 0.4, z), (-w - grow, clo - grow * 0.4, z)]


def surface(kind, sx=1.0):
    """A side of the hull: a point at z and the share t across it, lifted off."""
    def at(z, t, lift):
        w, low, high, deck, keel, clo, chi = section(z)
        if kind == "flank":
            return (sx * (w + lift), clo + (chi - clo) * t, z)
        if kind == "roof":
            return (deck * (2.0 * t - 1.0), high + lift, z)
        if kind == "keel":
            return (keel * (2.0 * t - 1.0), low - lift, z)
        if kind == "upper":  # t from the chine to the deck
            x, y = w + (deck - w) * t, chi + (high - chi) * t
            return (sx * (x + lift * 0.7071), y + lift * 0.7071, z)
        x, y = w + (keel - w) * t, clo + (low - clo) * t
        return (sx * (x + lift * 0.7071), y - lift * 0.7071, z)

    out = {"flank": (sx, 0.0, 0.0), "roof": (0.0, 1.0, 0.0), "keel": (0.0, -1.0, 0.0),
           "upper": (sx, 1.0, 0.0), "lower": (sx, -1.0, 0.0)}[kind]
    return at, out


def patch(s, name, side, z0, z1, t0, t1, paint, lift=0.15):
    """A strip lying on a side; split where the hull bends."""
    at, out = side
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        face(s, name, [at(a, t0, lift), at(b, t0, lift), at(b, t1, lift), at(a, t1, lift)], out, paint)


def slits(s, side, z0, z1, t0, t1, length=5.0, gap=3.0, paint="window", lift=0.25):
    """A broken band of light along a side."""
    z = z0
    while z + length <= z1 + 0.01:
        patch(s, "Slit", side, z, z + length, t0, t1, paint, lift)
        z += length + gap


def drum(s, name, x, y0, y1, z, radius, paint, top=None, sides=8):
    s.cyl(name, (x, (y0 + y1) / 2.0, z), radius, y1 - y0, paint, axis="Y", segments=sides, radius_top=top)


# ------------------------------------------------------------------------- hull
def hull(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    rings = [outline(row[0]) for row in HULL]
    faces = [tuple(range(7, -1, -1))]
    for k in range(len(rings) - 1):
        a, b = k * 8, (k + 1) * 8
        faces += [(a + i, a + (i + 1) % 8, b + (i + 1) % 8, b + i) for i in range(8)]
    faces.append(tuple(range(len(rings) * 8 - 8, len(rings) * 8)))
    shell = s.mesh("Wedge", [p for ring in rings for p in ring], faces, "hull")
    common.carve_gate(s, LAYOUT, shell)

    # Accent rim round the bow face and at the stern.
    z0 = GATE_FACE + 0.3
    inner = [(x * 0.95, y * 0.87, z0) for x, y, _ in outline(HULL[0][0])]
    outer = outline(z0 + 0.1, 0.7)
    outer = [(x, y, z0) for x, y, _ in outer]
    edge = outline(GATE_FACE + 4.5, 0.6)
    for i in range(8):
        j = (i + 1) % 8
        face(s, "BowRim", [inner[i], inner[j], outer[j], outer[i]], (0.0, 0.0, -1.0), "accent")
        out = (outer[i][0] + outer[j][0], outer[i][1] + outer[j][1], 0.0)
        face(s, "BowRim", [outer[i], outer[j], edge[j], edge[i]], out, "accent")
    a, b = outline(STERN_Z - 5.0, 0.6), outline(STERN_Z - 0.2, 0.6)
    for i in range(8):
        j = (i + 1) % 8
        out = (a[i][0] + a[j][0], a[i][1] + a[j][1], 0.0)
        face(s, "SternRim", [a[i], a[j], b[j], b[i]], out, "accent")

    # Scan lines on the bow face, above and below the gate.
    for y in (BOW_UP, BOW_DOWN):
        common.decal(s, "BowScan", (0.0, y, z0 - 0.04), (68.0, 0.8, 0.0), (0, 0, -1), "engine")
        if fine:
            for k in range(-3, 4):
                common.decal(s, "BowScanHead", (k * 11.0, y, z0 - 0.08), (1.6, 2.2, 0.0), (0, 0, -1), "dark")


def bow_bosses(s):
    """Seats of the four bow emitters: the raked bow has fallen back behind their
    lenses, so each gets a block with an upright front.  Low, because the
    template rakes nothing that lies ahead of the gate face."""
    if s.lod == "LOD2":
        return
    place = common.point_map(LAYOUT)
    stretch = 1.0 + common.GATE_EXTRA / common.DESIGN_DEPTH
    lens = GATE_FACE + 0.4
    seat = lens + 0.01  # just behind the socket
    for sx in (-1.0, 1.0):
        for y in (BOW_UP, BOW_DOWN):
            x = sx * 43.0
            corners = [(x + dx, y + dy) for dx, dy in ((-2.4, -1.25), (2.4, -1.25), (2.4, 1.25), (-2.4, 1.25))]
            # Undo the rake, corner by corner.
            front = [(cx, cy, seat - (place((cx, cy, lens))[2] - place((x, y, lens))[2]) / stretch)
                     for cx, cy in corners]
            solid(s, "BowBoss", front, [(cx, cy, GATE_FACE + 3.0) for cx, cy in corners], "second")


def flanks(s):
    """Dark customs band with a few narrow light slits, yellow edges."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for sx in (-1.0, 1.0):
        side = surface("flank", sx)
        patch(s, "Band", side, -90.0, 40.0, 0.3, 0.72, "dark", 0.1)
        for t0, t1 in ((0.2, 0.27), (0.75, 0.82)):
            patch(s, "BandEdge", side, -92.0, 40.0, t0, t1, "accent", 0.1)
        if not fine:
            patch(s, "BandLight", side, -80.0, -28.0, 0.46, 0.56, "window", 0.2)
            patch(s, "BandLight", side, -8.0, 30.0, 0.46, 0.56, "window", 0.2)
            continue
        slits(s, side, -84.0, -55.0, 0.47, 0.55, lift=0.22)
        slits(s, side, -40.0, -26.0, 0.47, 0.55, lift=0.22)
        slits(s, side, -10.0, 34.0, 0.47, 0.55, lift=0.22)
        if detail:
            for z in (-86.0, -52.0, -23.0, -13.0, 37.0):
                at = side[0](z, 0.51, 0.0)
                s.box("BandFrame", (at[0], at[1], z), (1.0, 11.0, 1.4), "second")


def slopes(s):
    """Upper and lower chamfers: police chevrons at the bow, light bands and
    radiator louvres aft."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for sx in (-1.0, 1.0):
        for kind in ("upper", "lower"):
            side = surface(kind, sx)
            for k in range(3):
                z = -90.0 + k * 9.0
                patch(s, "Chevron", side, z, z + 4.5, 0.08, 0.92, "accent")
            patch(s, "SlopePanel", side, -36.0, 30.0, 0.1, 0.42, "second", 0.12)
            if not fine:
                continue
            slits(s, side, -32.0, 26.0, 0.56, 0.6, length=7.0, gap=6.0)
            if detail:
                for z in range(-33, 30, 6):
                    patch(s, "Louvre", side, z, z + 1.6, 0.15, 0.37, "dark", 0.25)


def roof(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    top, keel = surface("roof"), surface("keel")
    for side in (top, keel):
        # Two yellow lane lines the length of the hull.
        for t in (0.09, 0.88):
            patch(s, "Lane", side, -70.0, 42.0, t, t + 0.035, "accent", 0.1)
        patch(s, "DeckPlate", side, 24.0, 43.0, 0.2, 0.8, "second", 0.12)
        patch(s, "DeckPlate", side, -52.0, -34.0, 0.25, 0.75, "second", 0.12)
        if not fine:
            continue
        for t in (0.2, 0.77):
            slits(s, side, -28.0, 20.0, t, t + 0.025, length=6.0, gap=6.0)
        if detail:
            for k in range(5):
                patch(s, "Vent", side, 26.0 + k * 3.4, 27.4 + k * 3.4, 0.25, 0.75, "dark", 0.22)
    patch(s, "Spine", top, -52.0, -34.0, 0.47, 0.53, "accent", 0.2)
    # Bridge slits on the sloping brow.
    patch(s, "Brow", top, -86.0, -79.0, 0.3, 0.7, "dark", 0.15)
    patch(s, "Brow", keel, -86.0, -79.0, 0.3, 0.7, "dark", 0.15)
    if fine:
        for k in range(5):
            t = 0.32 + k * 0.075
            patch(s, "BrowSlit", top, -84.0, -81.5, t, t + 0.055, "window", 0.3)
    else:
        patch(s, "BrowSlit", top, -84.0, -81.5, 0.34, 0.66, "window", 0.3)


def tower(s):
    """Control tower of the customs lane, sunk into the brow."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    drum(s, "TowerFoot", 0.0, 24.0, 33.0, TOWER_Z, 9.5, "second", top=7.0)
    drum(s, "TowerGlass", 0.0, 33.0, 37.5, TOWER_Z, 7.0, "canopy", top=10.0)
    drum(s, "TowerRoof", 0.0, 37.5, 39.6, TOWER_Z, 10.6, "accent", top=7.0)
    if not fine:
        return
    drum(s, "TowerSill", 0.0, 32.4, 33.4, TOWER_Z, 7.8, "accent")
    s.between("TowerMast", (0.0, 39.0, TOWER_Z), (0.0, 50.0, TOWER_Z), 0.5, "dark")
    s.box("TowerLamp", (0.0, 50.6, TOWER_Z), (1.4, 1.4, 1.4), "engine")
    if detail:
        for sx in (-1.0, 1.0):
            s.between("Whip", (sx * 4.5, 39.0, TOWER_Z + 3.0), (sx * 6.0, 46.0, TOWER_Z + 3.0), 0.3, "dark")


def bowl(s):
    """The sensor dish, sunk as a bowl into the roof."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    count = {"LOD0": 16, "LOD1": 10, "LOD2": 8}[s.lod]

    def ring(radius, y):
        return [(radius * math.cos(math.tau * i / count), y, BOWL_Z - radius * math.sin(math.tau * i / count))
                for i in range(count)]

    foot, outer, lip, floor = ring(14.5, 35.6), ring(13.6, 39.0), ring(11.6, 39.0), ring(3.0, 36.4)
    for i in range(count):
        j = (i + 1) % count
        away = (foot[i][0], 0.4, foot[i][2] - BOWL_Z)
        face(s, "BowlWall", [foot[i], foot[j], outer[j], outer[i]], away, "second")
        face(s, "BowlLip", [outer[i], outer[j], lip[j], lip[i]], (0.0, 1.0, 0.0), "accent")
        face(s, "BowlDish", [lip[i], lip[j], floor[j], floor[i]], (0.0, 1.0, 0.0), "dark" if i % 2 else "second")
    face(s, "BowlEye", floor, (0.0, 1.0, 0.0), "engine")
    if not fine:
        return
    head = (0.0, 45.0, BOWL_Z)
    for i in range(3):
        angle = math.tau * i / 3.0
        s.between("BowlStrut", (12.4 * math.cos(angle), 39.0, BOWL_Z + 12.4 * math.sin(angle)), head, 0.45, "hull")
    s.box("BowlFeed", head, (3.0, 2.6, 3.0), "accent")
    if detail:
        s.box("BowlFeedLamp", (0.0, 46.7, BOWL_Z), (1.0, 0.8, 1.0), "engine")


def keel(s):
    """Sensor dome under the belly."""
    fine = s.lod != "LOD2"
    drum(s, "KeelDrum", 0.0, -43.0, -38.0, KEEL_Z, 9.5, "second")
    drum(s, "KeelBand", 0.0, -44.0, -43.0, KEEL_Z, 9.9, "accent")
    drum(s, "KeelDome", 0.0, -47.0, -44.0, KEEL_Z, 4.0, "canopy", top=8.6)
    if fine:
        drum(s, "KeelEye", 0.0, -47.3, -46.9, KEEL_Z, 2.6, "engine")


# ------------------------------------------------------------------------ radar
def radar(s):
    """The gate radar: an upright ring around the hull, yellow and white in
    turns, with its spokes, array panels and the gun pods at the poles."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    count = {"LOD0": 40, "LOD1": 32, "LOD2": 16}[s.lod]
    run = {"LOD0": 5, "LOD1": 4, "LOD2": 2}[s.lod]
    # (radial offset, depth) of the cross-section; the inner edges are bevelled.
    profile = ((-RING_HALF, -2.0), (-1.5, -RING_DEPTH), (RING_HALF, -RING_DEPTH), (RING_HALF, RING_DEPTH),
               (-1.5, RING_DEPTH), (-RING_HALF, 2.0))

    def at(i, reach, dz):
        x, y = ring_xy(360.0 * i / count, RING_R + reach)
        return (x, y, RING_Z + dz)

    for i in range(count):
        paint = "accent" if (i // run) % 2 == 0 else "hull"
        near = [at(i, r, dz) for r, dz in profile]
        far = [at(i + 1, r, dz) for r, dz in profile]
        solid(s, "Ring", near, far, paint, caps=False)
        # Glow along the inner face.
        face(s, "RingGlow", [at(i, -RING_HALF - 0.05, -0.8), at(i + 1, -RING_HALF - 0.05, -0.8),
                             at(i + 1, -RING_HALF - 0.05, 0.8), at(i, -RING_HALF - 0.05, 0.8)],
             tuple(-c for c in at(i, 0.0, 0.0)[:2]) + (0.0,), "engine")
        if fine and i % 2 == 0:
            for sign in (-1.0, 1.0):
                face(s, "RingPanel", [at(i + 0.15, -0.6, sign * 4.06), at(i + 0.85, -0.6, sign * 4.06),
                                      at(i + 0.85, 2.6, sign * 4.06), at(i + 0.15, 2.6, sign * 4.06)],
                     (0.0, 0.0, sign), "dark")
        if detail and i % 2 == 1:
            face(s, "RingDot", [at(i + 0.4, 0.6, -4.08), at(i + 0.6, 0.6, -4.08),
                                at(i + 0.6, 1.8, -4.08), at(i + 0.4, 1.8, -4.08)], (0.0, 0.0, -1.0), "window")

    for start, angle, root, tip in SPOKES:
        end = ring_xy(angle, RING_R - RING_HALF + 0.6)
        along = (end[0] - start[0], end[1] - start[1])
        length = math.hypot(*along)
        across = (-along[1] / length, along[0] / length)

        def blade(point, width, thick):
            x, y = point
            return [(x + across[0] * a * thick, y + across[1] * a * thick, RING_Z + b * width / 2.0)
                    for a, b in ((0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0))]

        solid(s, "Spoke", blade(start, root, root * 0.3), blade(end, tip, tip * 0.3), "second", caps=False)
        if fine:
            mid = tuple((a + b) / 2.0 for a, b in zip(start, end))
            s.box("SpokeNode", (mid[0], mid[1], RING_Z), (3.4, 3.4, root * 0.75), "accent")

    for sign in (1.0, -1.0):
        drum(s, "Pod", 0.0, min(sign * RING_R, sign * POD_Y), max(sign * RING_R, sign * POD_Y), RING_Z, 7.2,
             "second")
        drum(s, "PodBand", 0.0, sign * (RING_R + 1.6) - 0.6, sign * (RING_R + 1.6) + 0.6, RING_Z, 7.6, "accent")
        if detail:
            for sx in (-1.0, 1.0):
                s.between("PodWhip", (sx * 9.0, sign * (POD_Y - 2.0), RING_Z), (sx * 9.0, sign * (POD_Y + 9.0), RING_Z), 0.35, "dark")
                s.box("PodLamp", (sx * 9.0, sign * (POD_Y + 9.4), RING_Z), (1.0, 1.0, 1.0), "engine")
    if fine:
        # Antenna heads on the outer edge.
        for angle in (22.5, 45.0, 67.5, 112.5, 135.0, 157.5, 202.5, 225.0, 247.5, 292.5, 315.0, 337.5):
            x, y = ring_xy(angle, RING_R + RING_HALF + 0.8)
            s.box("RingHead", (x, y, RING_Z), (2.6, 2.6, 4.0), "dark")
            if detail:
                x, y = ring_xy(angle, RING_R + RING_HALF + 2.3)
                s.box("RingHeadLamp", (x, y, RING_Z), (0.9, 0.9, 0.9), "engine")


# ------------------------------------------------------------------------ quays
def shoulders(s):
    """Fairings that carry the two wings out of the upper chamfers."""
    for sx in (-1.0, 1.0):
        def ring(x, half, front):
            return [(sx * x, QUAY_Y - half, front), (sx * x, QUAY_Y + half, front),
                    (sx * x, QUAY_Y + half, QUAY_Z - 0.2), (sx * x, QUAY_Y - half, QUAY_Z - 0.2)]

        solid(s, "Shoulder", ring(SHOULDER_X, 7.8, -44.0), ring(QUAY_X - 0.1, 4.6, -28.0), "second")
        s.box("ShoulderBand", (sx * (QUAY_X - 1.6), QUAY_Y, (-29.0 + QUAY_Z - 0.4) / 2.0),
              (2.4, 10.4, QUAY_Z - 0.4 + 29.0), "accent")
        if s.lod != "LOD2":
            common.decal(s, "ShoulderLamp", (sx * (QUAY_X - 7.0), QUAY_Y, QUAY_Z - 0.18), (6.0, 1.0, 0.0), (0, 0, 1),
                         "engine")


def scan_lines(s):
    """Scanner lines across both quays, top and bottom."""
    shares = (0.3, 0.7) if s.lod == "LOD2" else (0.18, 0.4, 0.62, 0.82)
    for quay in QUAYS:
        sign = common.quay_sign(quay)
        for share in shares:
            x = quay["x0"] + (quay["x1"] - quay["x0"]) * share
            for up in (1.0, -1.0):
                def strip(name, width, lift, paint):
                    corners = []
                    for side, at_front in ((-1.0, True), (1.0, True), (1.0, False), (-1.0, False)):
                        px = x + side * width / 2.0
                        half, front = common.quay_section(quay, px)
                        z = front + 1.0 if at_front else quay["z"] - 2.4
                        corners.append((px, quay["y"] + up * (half + lift), z))
                    face(s, name, corners, (0.0, up, 0.0), paint)

                if s.lod != "LOD2":
                    strip("ScanBed", 7.0, 0.07, "dark")
                strip("ScanLine", 1.8, 0.12, "engine")
            if s.lod != "LOD2":
                half, front = common.quay_section(quay, x)
                s.box("ScanHead", (x - sign * 0.0, quay["y"], front + 1.8),
                      (4.0, 2.0 * max(half, 2.0) + 0.8, 3.0), "accent")


# ------------------------------------------------------------------------ stern
def office(s):
    """The customs office between the two cell blocks."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"

    def ring(z, half, low, high, bevel):
        return [(-half + bevel, low, z), (half - bevel, low, z), (half, low + bevel, z), (half, high - bevel, z),
                (half - bevel, high, z), (-half + bevel, high, z), (-half, high - bevel, z), (-half, low + bevel, z)]

    solid(s, "Office", ring(STERN_Z, 11.4, -37.0, -7.0, 3.0), ring(STERN_Z + 16.0, 11.4, -37.0, -7.0, 3.0), "second")
    solid(s, "OfficeNose", ring(STERN_Z + 16.0, 11.4, -37.0, -7.0, 3.0), ring(STERN_Z + 22.0, 8.0, -33.0, -11.0, 2.5),
          "hull")
    front = STERN_Z + 22.02
    common.decal(s, "OfficeGlass", (0.0, -18.0, front), (11.0, 7.0, 0.0), (0, 0, 1), "canopy")
    for y in (-15.6, -18.0, -20.4):
        common.decal(s, "OfficeSlit", (0.0, y, front + 0.04), (9.0, 0.7, 0.0), (0, 0, 1), "window")
    common.decal(s, "OfficeSign", (0.0, -28.0, front), (11.0, 3.0, 0.0), (0, 0, 1), "accent")
    if fine:
        for x in (-3.6, 0.0, 3.6):
            common.decal(s, "OfficeBar", (x, -28.0, front + 0.04), (1.2, 3.0, 0.0), (0, 0, 1), "dark")


def yard(s):
    """Bars over the seized block, a hood with a light over the free comb."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    front = FACE_Z - 0.5
    bars = (-57.5, -42.5, -27.5, -14.5) if not detail else (-57.5, -50.0, -42.5, -35.0, -27.5, -20.0, -14.5)
    for x in bars if fine else (-57.5, -14.5):
        s.box("CageBar", (x, -6.0, (STERN_Z + front) / 2.0), (1.2, 1.2, front - STERN_Z), "dark")
    s.box("CageEdge", (-36.0, -6.0, front - 0.9), (45.0, 1.8, 1.8), "accent")
    s.box("CagePost", (-58.4, -21.5, front - 1.0), (1.2, 31.0, 1.6), "accent")
    if fine:
        for k in range(7):
            common.decal(s, "CageStripe", (-55.6 + k * 6.6, -6.0, front + 0.02), (3.0, 1.8, 0.0), (0, 0, 1), "dark")
        s.box("CageLamp", (-58.4, -5.0, front - 1.0), (2.0, 1.6, 2.0), "warn")
    near = [(13.5, -7.0, STERN_Z), (13.5, -2.6, STERN_Z), (58.0, -2.6, STERN_Z), (58.0, -7.0, STERN_Z)]
    far = [(13.5, -7.0, STERN_Z + 18.0), (13.5, -5.8, STERN_Z + 18.0), (58.0, -5.8, STERN_Z + 18.0),
           (58.0, -7.0, STERN_Z + 18.0)]
    solid(s, "Hood", near, far, "accent")
    common.decal(s, "HoodLight", (35.8, -7.02, STERN_Z + 14.0), (40.0, 0.0, 1.4), (0, -1, 0), "engine")

    # Signs and light bands on the stern face above the cells.
    for sx, paint in ((-1.0, "warn"), (1.0, "engine")):
        common.decal(s, "YardSign", (sx * 35.0, 2.5, STERN_Z + 0.02), (34.0, 2.4, 0.0), (0, 0, 1), "dark")
        for k in range(-2, 3) if fine else (0,):
            common.decal(s, "YardMark", (sx * 35.0 + k * 6.4, 2.5, STERN_Z + 0.06),
                         (3.6 if fine else 28.0, 1.0, 0.0), (0, 0, 1), paint)
    for y in (17.0,):
        for k in range(-2, 3):
            common.decal(s, "SternSlit", (k * 13.0, y, STERN_Z + 0.02), (8.0, 0.8, 0.0), (0, 0, 1), "window")


def yokes(s):
    """Wedges that carry the fork booms off the sides of the cell wall."""
    for sx in (-1.0, 1.0):
        def ring(x, low, high, depth):
            return [(sx * x, low, STERN_Z), (sx * x, high, STERN_Z), (sx * x, high, STERN_Z + depth),
                    (sx * x, low, STERN_Z + depth)]

        solid(s, "Yoke", ring(56.7, -34.0, -9.0, 7.0), ring(76.3, -28.0, -16.0, 7.0), "second")
        if s.lod != "LOD2":
            common.decal(s, "YokeStripe", (sx * 68.0, -22.0, STERN_Z + 7.02), (14.0, 2.6, 0.0), (0, 0, 1), "accent")


def arch(s):
    """The scanner arch across the freight fork: containers fly through it."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for sx in (-1.0, 1.0):
        s.box("ArchPost", (sx * 78.75, -23.7, ARCH_Z), (5.5, 50.6, 5.6), "accent")
        common.decal(s, "ArchScan", (sx * 75.95, -23.0, ARCH_Z), (0.0, 40.0, 1.2), (-sx, 0, 0), "engine")
        if fine:
            s.box("ArchKnee", (sx * 78.75, -0.3, ARCH_Z), (5.5, 3.8, 8.0), "dark")
            s.box("ArchFoot", (sx * 78.75, -47.0, ARCH_Z), (5.5, 4.4, 8.0), "dark")
            common.decal(s, "ArchLamp", (sx * 81.55, -12.0, ARCH_Z), (0.0, 9.0, 2.0), (sx, 0, 0), "window")
    s.box("ArchTop", (0.0, 0.0, ARCH_Z), (152.0, 3.0, 5.6), "accent")
    s.box("ArchBottom", (0.0, -47.0, ARCH_Z), (152.0, 3.6, 5.6), "accent")
    common.decal(s, "ArchScan", (0.0, -1.55, ARCH_Z), (144.0, 0.0, 1.2), (0, -1, 0), "engine")
    common.decal(s, "ArchScan", (0.0, -45.15, ARCH_Z), (144.0, 0.0, 1.2), (0, 1, 0), "engine")
    for sz in (-1.0, 1.0):
        common.decal(s, "ArchEdge", (0.0, -47.0, ARCH_Z + sz * 2.82), (140.0, 0.7, 0.0), (0, 0, sz), "engine")
        if not fine:
            continue
        for k in range(-5, 6):
            common.decal(s, "ArchStripe", (k * 12.0, 0.0, ARCH_Z + sz * 2.82), (5.0, 3.0, 0.0), (0, 0, sz), "dark")
    if detail:
        for k in range(-3, 4):
            s.box("ArchHead", (k * 20.0, -44.4, ARCH_Z), (4.0, 1.4, 6.4), "dark")


def on_the_fork(s, *parts):
    """Build `parts` with their final widths: see `unslim`."""
    import bpy
    before = common._objects(s)
    for part in parts:
        part(s)
    bpy.context.view_layer.update()
    common._warp(common._objects(s) - before, lambda p: (unslim(p[0]), p[1], p[2]))


def body(s):
    hull(s)
    bow_bosses(s)
    flanks(s)
    slopes(s)
    roof(s)
    tower(s)
    bowl(s)
    keel(s)
    radar(s)
    shoulders(s)
    scan_lines(s)
    office(s)
    yard(s)
    on_the_fork(s, yokes, arch)
