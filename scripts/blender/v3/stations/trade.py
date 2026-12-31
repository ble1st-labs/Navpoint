"""Handelszentrum (station C): a long octagonal spindle with the Schlund in its
bow and four Fluegelkais at its shoulders, containers lying flush in its flanks,
the exchange dome on top of it, the price boards on the bow flanks, the promenade as a collar round
its waist and at the stern the double freight fork: two decks of fourteen cells
each with the glazed Kontor between them."""
import math

from stations import common

ACCENT = "#B4492F"

GATE_FACE = -160.0
QUAY_Z = -86.0
STERN_Z = 54.0                        # the hull ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall

# (z, half width, half height, chamfer) of the spindle, bow to stern: just
# around the gate block in the bow, narrow in the waist.
HULL = (
    (GATE_FACE + 0.6, 52.2, 43.6, 12.0),
    (-142.0, 53.0, 44.0, 15.0),
    (-122.0, 53.0, 44.6, 17.0),
    (-92.0, 51.5, 45.0, 19.0),
    (-78.0, 46.0, 46.0, 20.0),
    (16.0, 46.0, 46.0, 20.0),
    (40.0, 49.0, 42.0, 12.0),
    (STERN_Z, 51.4, 39.0, 6.0),
)

ROOT_X = 52.0                         # where the wings leave the flanks
# Fairing and collar end less than 8 beyond ROOT_X: the wing stretch starts there.
ROOT_END = ROOT_X + 7.5

QUAYS = [
    {"x0": ROOT_X, "x1": 294.0, "y": 30.0, "z": QUAY_Z},    # liner quay
    {"x0": -ROOT_X, "x1": -272.0, "y": 30.0, "z": QUAY_Z},
    {"x0": ROOT_X, "x1": 252.0, "y": -30.0, "z": QUAY_Z},
    {"x0": -ROOT_X, "x1": -252.0, "y": -30.0, "z": QUAY_Z},
]

DOME_Z = -100.0
# Above this height the body leans back (common.streamline); upright parts which
# cross it need a ring of vertices here, else their decals sink into them.
RAKE_FOOT = (4 * common.GATE_RISE + common.GATE_HEAD) / common.FAT_Y
COLLAR_Z = (-27.0, -13.0)


# Behind the quays the body narrows above and below the cells (the values of
# common.streamline, in design coordinates).  The sloping sides get twisted by
# that, so hull and decals are cut into short pieces there, and along the height
# where the narrowing sets in.
TAPER_FROM = QUAY_Z + 4.0


def narrow_above():
    cells = common.fatten(LAYOUT)["terminal"]["cells"]
    return (max(abs(y) for _, y, _ in cells) + common.CELL_SIZE / 2.0 + 1.0) / common.FAT_Y


def cuts(lod):
    """z of the cross-sections of the spindle."""
    step = 24.0 if lod == "LOD2" else 6.0
    fixed = sorted({row[0] for row in HULL} | {TAPER_FROM, 28.0})
    rows = [fixed[0]]
    for a, b in zip(fixed, fixed[1:]):
        count = math.ceil((b - a) / step) if a >= TAPER_FROM else 1
        rows += [a + (b - a) * (k + 1) / count for k in range(count)]
    return rows


def section(z):
    """(half width, half height, chamfer) of the spindle at `z`."""
    if z <= HULL[0][0]:
        return HULL[0][1:]
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3))
    return HULL[-1][1:]


def octagon_boxes(z0, z1, floor=None):
    """Three hit boxes that follow the octagon; with `floor` they leave the gate
    block free and only cover what lies above, below and beside it."""
    hx, hy, chamfer = section((z0 + z1) / 2.0)
    steps = ((hx, hy - 0.8 * chamfer), (hx - 0.5 * chamfer, hy - 0.4 * chamfer), (hx - 0.9 * chamfer, hy))
    boxes = []
    for half, height in steps:
        half, height = round(half, 1), round(height, 1)
        if floor is None:
            boxes.append(((-half, -height, z0), (half, height, z1)))
        elif height > floor:
            boxes.append(((-half, floor, z0), (half, height, z1)))
            boxes.append(((-half, -height, z0), (half, -floor, z1)))
    if floor is not None:
        boxes += [((-round(hx, 1), -floor, z0), (-common.DESIGN_HALF, floor, z1)),
                  ((common.DESIGN_HALF, -floor, z0), (round(hx, 1), floor, z1))]
    return boxes


HIT_BOXES = (
    # Bow around the gate block, spindle, stern.
    octagon_boxes(GATE_FACE + 0.6, -148.0, common.DESIGN_RISE)
    + octagon_boxes(-148.0, -132.0, common.DESIGN_RISE)
    + octagon_boxes(-132.0, -116.0, common.DESIGN_RISE)
    + octagon_boxes(-116.0, -92.0)
    + octagon_boxes(-92.0, -78.0)
    # The waist in short pieces: it narrows towards the stern.
    + octagon_boxes(-78.0, -54.0)
    + octagon_boxes(-54.0, -30.0)
    + octagon_boxes(-30.0, -6.0)
    + octagon_boxes(-6.0, 16.0)
    + octagon_boxes(16.0, 40.0)
    + octagon_boxes(40.0, STERN_Z)
    + [
        # Promenade collar.
        ((-49.5, -28.0, COLLAR_Z[0]), (49.5, 28.0, COLLAR_Z[1])),
        ((-28.0, -49.5, COLLAR_Z[0]), (28.0, 49.5, COLLAR_Z[1])),
        # Exchange dome and keel reactor.
        ((-11.0, 45.0, DOME_Z - 11.0), (11.0, 61.0, DOME_Z + 11.0)),
        ((-11.0, -54.0, DOME_Z - 11.0), (11.0, -45.0, DOME_Z + 11.0)),
        # The Kontor between the two cell decks.
        ((-52.0, -3.8, STERN_Z), (52.0, 3.8, FACE_Z - 0.2)),
    ]
    # Yokes of the fork booms.
    + [((min(sx * a, sx * b), -y, STERN_Z), (max(sx * a, sx * b), y, STERN_Z + 7.0))
       for sx in (-1.0, 1.0) for a, b, y in ((52.0, 64.0, 12.5), (64.0, 76.4, 9.0))]
    # Roots of the four quays.
    + [((min(sx * 40.0, sx * ROOT_END), y - 5.5, -130.0), (max(sx * 40.0, sx * ROOT_END), y + 5.5, QUAY_Z - 0.4))
       for sx in (-1.0, 1.0) for y in (-30.0, 30.0)]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 8,
    # Four gates above each other fill the spindle.  It does not move apart (the
    # Kontor sits tightly between the cell decks); its bow is blunt instead.
    "gate_room": 0.0,
    "quays": QUAYS,
    "terminal": {
        "at": (0.0, 0.0, FACE_Z), "field": "large", "emitters": 4,
        # Upper and lower deck, two rows of seven each.
        "cells": common.cell_grid(0.0, 18.5, 7, 2, "comb") + common.cell_grid(0.0, -18.5, 7, 2, "comb"),
    },
    "turrets": [
        ("M", 0.0, 46.3, -46.0), ("M", 0.0, -46.3, -46.0),
        ("S", 0.0, 46.3, 6.0), ("S", 0.0, -46.3, 6.0),
    ] + [common.quay_turret(quay) for quay in QUAYS],
    "projectors": (
        # Bow, on the posts of the gate frames, between the upper and lower two.
        [(sx * 47.0, sy * 9.1, GATE_FACE - 1.7, (0, 0, -1)) for sx in (1, -1) for sy in (1, -1)]
        # Spine, keel and flanks.
        + [(sx * 22.0, sy * 46.2, -5.0, (0, sy, 0)) for sx in (1, -1) for sy in (1, -1)]
        + [(sx * 46.2, 0.0, 2.0, (sx, 0, 0)) for sx in (1, -1)]
        # Quay tips.
        + [(q["x1"] + common.quay_sign(q) * 0.2, q["y"], QUAY_Z - 7.0, (int(common.quay_sign(q)), 0, 0))
           for q in QUAYS]
        # Ends of the fork booms, looking astern.
        + [(sx * 78.75, 0.0, FACE_Z + 100.2, (0, 0, 1)) for sx in (1, -1)]
    ),
    "hull": HIT_BOXES,
}


def build(s):
    s.paint["hull"] = "#949BA1"
    s.paint["second"] = "#545E69"
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def face(s, name, corners, out, paint):
    """A polygon that is visible from the side the vector `out` points to."""
    normal = [0.0, 0.0, 0.0]
    for p, q in zip(corners, corners[1:] + corners[:1]):
        for i in range(3):
            j, k = (i + 1) % 3, (i + 2) % 3
            normal[i] += (p[j] - q[j]) * (p[k] + q[k])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def octagon(half_x, half_y, chamfer, z):
    """Counter-clockwise seen from +Z, starting at the lower left."""
    return [(-half_x + chamfer, -half_y, z), (half_x - chamfer, -half_y, z), (half_x, -half_y + chamfer, z),
            (half_x, half_y - chamfer, z), (half_x - chamfer, half_y, z), (-half_x + chamfer, half_y, z),
            (-half_x, half_y - chamfer, z), (-half_x, -half_y + chamfer, z)]


def spindle_mesh(s):
    """The spindle: an octagon per cut, with one more point in every quarter
    where the narrowing sets in (not on LOD2)."""
    kink = None if s.lod == "LOD2" else narrow_above()
    rings = []
    for z in cuts(s.lod):
        hx, hy, c = section(z)
        # Upper right quarter, from the flank to the top.
        quarter = [(hx, hy - c), (hx - c, hy)]
        if kink is not None:
            y = kink
            x = hx - max(y - (hy - c), 0.0)
            quarter = sorted(quarter + [(x, y)], key=lambda p: (p[1], -p[0]))
        ring = ([(x, -y) for x, y in reversed(quarter)] + quarter
                + [(-x, y) for x, y in reversed(quarter)] + [(-x, -y) for x, y in quarter])
        rings.append([(round(x, 4), round(y, 4), z) for x, y in ring])
    vertices, index = [], {}

    def at(point):
        if point not in index:
            index[point] = len(vertices)
            vertices.append(point)
        return index[point]

    def polygon(points):
        corners = list(dict.fromkeys(at(p) for p in points))
        return [tuple(corners)] if len(corners) > 2 else []

    faces = polygon(rings[0][::-1]) + polygon(rings[-1])
    for a, b in zip(rings, rings[1:]):
        for i in range(len(a)):
            j = (i + 1) % len(a)
            faces += polygon([a[i], a[j], b[j], b[i]])
    return s.mesh("Spindle", vertices, faces, "hull")


def band(s, name, rows, paint):
    """A loft through (z, half width, half height, chamfer) rows."""
    return s.loft(name, [(z, hx, -hy, hy, c) for z, hx, hy, c in rows], paint)


# The eight sides of the spindle: a point at z and the share t across the side,
# and the outward direction.
def flank(sx):
    def at(z, t, lift):
        hx, hy, c = section(z)
        return (sx * (hx + lift), (hy - c) * (2.0 * t - 1.0), z)
    return at, (sx, 0.0, 0.0)


def deck_side(sy):
    """Top (sy=1) or keel (sy=-1); t runs from -X to +X."""
    def at(z, t, lift):
        hx, hy, c = section(z)
        return ((hx - c) * (2.0 * t - 1.0), sy * (hy + lift), z)
    return at, (0.0, sy, 0.0)


def chamfer_side(sx, sy):
    """A sloping side; t runs from the flank to the top or keel."""
    def at(z, t, lift):
        hx, hy, c = section(z)
        return (sx * (hx - c * t + lift * 0.7071), sy * (hy - c + c * t + lift * 0.7071), z)

    def kink(z):
        """The share t at which the narrowing sets in."""
        _, hy, c = section(z)
        return (narrow_above() - (hy - c)) / c
    at.kink = kink
    return at, (sx, sy, 0.0)


def patch(s, name, side, z0, z1, t0, t1, lift, paint):
    """A strip lying on a side; cut like the hull, else it sinks into it."""
    at, out = side
    rows = [z0] + [z for z in cuts(s.lod) if z0 < z < z1] + [z1]
    kink = getattr(at, "kink", None)
    for a, b in zip(rows, rows[1:]):
        raised = lift
        lines = [(t0, t0), (t1, t1)]
        if kink and b > TAPER_FROM:
            # Room for the triangles of the twisted side.
            raised += 0.6 if s.lod == "LOD2" else 0.15
            if s.lod != "LOD2":
                lines.insert(1, tuple(min(max(kink(z), t0), t1) for z in (a, b)))
        for (near_a, near_b), (far_a, far_b) in zip(lines, lines[1:]):
            corners = [at(a, near_a, raised), at(b, near_b, raised), at(b, far_b, raised), at(a, far_a, raised)]
            corners = list(dict.fromkeys(tuple(round(v, 4) for v in p) for p in corners))
            if len(corners) > 2:
                face(s, name, corners, out, paint)


def container(s, side, z0, z1, t0, t1, paint):
    """A container lying flush in a side of the hull: dark seam, lid, ribs."""
    patch(s, "BoxSeam", side, z0 - 0.5, z1 + 0.5, t0 - 0.012, t1 + 0.012, 0.05, "dark")
    patch(s, "Box", side, z0, z1, t0, t1, 0.14, paint)
    if s.lod != "LOD0":
        return
    rib = "second" if paint == "dark" else "dark"
    for share in (0.18, 0.34, 0.5, 0.66, 0.82):
        z = z0 + (z1 - z0) * share
        patch(s, "BoxRib", side, z - 0.3, z + 0.3, t0 + 0.02, t1 - 0.02, 0.18, rib)


def slits(s, side, z0, z1, t0, t1, length=5.0, gap=3.0, paint="window", lift=0.05, skip=()):
    """A broken band of light along a side; `skip` are z values to leave out."""
    z = z0
    while z + length <= z1 + 0.01:
        if not any(z - 3.0 < other < z + length + 3.0 for other in skip):
            patch(s, "Slit", side, z, z + length, t0, t1, lift, paint)
        z += length + gap


# ----------------------------------------------------------------------- body
def spindle(s):
    hull = spindle_mesh(s)
    common.carve_gate(s, LAYOUT, hull)
    # Accent rim round the bow, a little proud of the bow face.
    z0, z1 = GATE_FACE + 0.25, GATE_FACE + 4.0
    outer_a, outer_b = octagon(53.4, 45.0, 12.6, z0), octagon(54.2, 46.0, 13.2, z1)
    inner, seat = octagon(51.5, 43.0, 11.6, z0), octagon(51.5, 43.0, 11.6, GATE_FACE + 0.6)
    for i in range(8):
        j = (i + 1) % 8
        mid = [(outer_a[i][k] + outer_a[j][k]) / 2.0 for k in (0, 1)]
        face(s, "BowRim", [inner[i], inner[j], outer_a[j], outer_a[i]], (0.0, 0.0, -1.0), "accent")
        face(s, "BowRim", [outer_a[i], outer_a[j], outer_b[j], outer_b[i]], (mid[0], mid[1], 0.0), "accent")
        face(s, "BowRim", [seat[i], seat[j], inner[j], inner[i]], (-mid[0], -mid[1], 0.0), "dark")
    # Stern rim that frames the cell wall.
    band(s, "SternRim", ((STERN_Z - 4.0, ROOT_X, 41.0, 8.0), (STERN_Z - 0.2, ROOT_X, 41.0, 8.0)), "accent")


def price_board(s, side):
    """The exchange prices on the dark band of a bow flank (the bow face is
    all gates)."""
    for row, t in enumerate((0.44, 0.5, 0.56)):
        z = -128.0
        for i in range(8):
            length = 2.6 + (i * 3 + row) % 4 * 0.9
            patch(s, "Ticker", side, z, z + length, t - 0.008, t + 0.008, 0.1,
                  "engine" if (i + row) % 3 == 0 else "window")
            z += length + 1.3


def bow_slope(s):
    """The sloping brow: two broad accent chevrons and the bridge slits."""
    top, keel = deck_side(1.0), deck_side(-1.0)
    for side in (top, keel):
        for x0, x1 in ((0.03, 0.12), (0.88, 0.97)):
            patch(s, "BowStripe", side, -156.0, -142.0, x0, x1, 0.06, "accent")
            patch(s, "BowStripe", side, -142.0, -122.0, x0, x1, 0.06, "accent")
        if s.lod == "LOD2":
            patch(s, "Bridge", side, -137.0, -134.0, 0.24, 0.76, 0.06, "window")
            continue
        patch(s, "BridgeFrame", side, -140.0, -131.0, 0.2, 0.8, 0.04, "dark")
        for k in range(5):
            t = 0.23 + k * 0.112
            patch(s, "BridgeSlit", side, -137.6, -135.8, t, t + 0.09, 0.08, "window")
        if s.lod == "LOD0":
            patch(s, "BrowSeam", side, -122.6, -121.8, 0.04, 0.96, 0.05, "dark")


def quay_roots(s):
    """Fairings that carry the four wings out of the flanks."""
    for sx in (-1.0, 1.0):
        for qy in (-30.0, 30.0):
            back = QUAY_Z - 0.4
            inner = [(sx * 37.2, qy - 7.0, -130.0), (sx * 37.2, qy + 7.0, -130.0),
                     (sx * 37.2, qy + 7.0, back), (sx * 37.2, qy - 7.0, back)]
            outer = [(sx * ROOT_END, qy - 4.0, -131.0), (sx * ROOT_END, qy + 4.0, -131.0),
                     (sx * ROOT_END, qy + 4.0, back), (sx * ROOT_END, qy - 4.0, back)]
            middle = [sum(p[i] for p in inner + outer) / 8.0 for i in range(3)]
            sides = [outer] + [[inner[i], inner[(i + 1) % 4], outer[(i + 1) % 4], outer[i]] for i in range(4)]
            for corners in sides:
                away = [sum(p[i] for p in corners) / 4.0 - middle[i] for i in range(3)]
                face(s, "QuayRoot", corners, away, "second")
            if s.lod == "LOD2":
                continue
            # Collar where the wing leaves the fairing, and its lamp.
            x0, x1 = sorted((sx * (ROOT_X + 4.5), sx * (ROOT_END + 0.4)))
            s.box("RootCollar", ((x0 + x1) / 2.0, qy, (-131.6 + back - 0.4) / 2.0),
                  (x1 - x0, 8.8, back - 0.4 + 131.6), "accent")
            common.decal(s, "RootLamp", (sx * (ROOT_X - 2.5), qy, back + 0.02), (4.0, 1.0, 0.0), (0, 0, 1), "engine")


def flanks(s):
    """Containers in the flanks and the Kontor band of lights."""
    paints = ("accent", "ore", "second", "accent", "dark", "ore", "accent", "second")
    bays = ((-76.0, -53.0), (-51.0, -28.5), (-11.5, 1.0), (3.0, 15.5))
    number = 0
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            side = chamfer_side(sx, sy)
            if s.lod == "LOD2":
                patch(s, "BoxRow", side, -76.0, -28.5, 0.1, 0.9, 0.06, "accent" if sx == sy else "ore")
                patch(s, "BoxRow", side, -11.5, 15.5, 0.1, 0.9, 0.06, "ore" if sx == sy else "accent")
                continue
            for z0, z1 in bays:
                for t0, t1 in ((0.07, 0.47), (0.53, 0.93)):
                    container(s, side, z0, z1, t0, t1, paints[(number * 3 + number // 5) % len(paints)])
                    number += 1
        side = flank(sx)
        for z0, z1 in ((-77.0, COLLAR_Z[0] - 1.0), (COLLAR_Z[1] + 1.0, 15.5)):
            patch(s, "KontorBand", side, z0, z1, 0.4, 0.6, 0.04, "dark")
        if s.lod == "LOD2":
            patch(s, "KontorLight", side, -74.0, -30.0, 0.48, 0.52, 0.07, "window")
            continue
        slits(s, side, -75.0, -29.0, 0.475, 0.525, lift=0.08)
        slits(s, side, -10.0, 14.0, 0.475, 0.525, lift=0.08, skip=(2.0,))
        for z0, z1 in bays:
            for t0, t1 in ((0.09, 0.34), (0.66, 0.91)):
                container(s, side, z0, z1, t0, t1, paints[(number * 3 + number // 5) % len(paints)])
                number += 1
    for sy in (-1.0, 1.0):
        side = deck_side(sy)
        patch(s, "Spine", side, -90.0, COLLAR_Z[0] - 1.0, 0.45, 0.55, 0.05, "accent")
        patch(s, "Spine", side, COLLAR_Z[1] + 1.0, 16.0, 0.45, 0.55, 0.05, "accent")
        if s.lod == "LOD2":
            continue
        for z0, z1 in ((-76.0, -59.0), (-33.0, -28.5), (-1.0, 15.5)):
            for t0, t1 in ((0.2, 0.38), (0.62, 0.8)):
                container(s, side, z0, z1, t0, t1, "second" if (z0 < -40.0) == (t0 < 0.5) else "ore")
        for t in (0.055, 0.93):
            slits(s, side, -74.0, -30.0, t, t + 0.015, length=7.0, gap=5.0)


def bow_cheeks(s):
    """The flanks of the bow between the quay roots."""
    for sx in (-1.0, 1.0):
        side = flank(sx)
        patch(s, "CheekBand", side, -146.0, -92.0, 0.38, 0.62, 0.05, "dark")
        for t in (0.19, 0.75):
            patch(s, "CheekStripe", side, -148.0, -92.0, t, t + 0.06, 0.06, "accent")
        if s.lod == "LOD2":
            patch(s, "CheekLight", side, -142.0, -96.0, 0.47, 0.53, 0.09, "window")
            continue
        price_board(s, side)


def yokes(s):
    """Wedges that carry the fork booms off the sides of the cell wall."""
    z0, z1 = STERN_Z, STERN_Z + 7.0
    for sx in (-1.0, 1.0):
        near, far = sx * 51.95, sx * 76.4
        ring = [(near, -14.0), (far, -6.0), (far, 6.0), (near, 14.0)]
        front = [(x, y, z1) for x, y in ring]
        back = [(x, y, z0) for x, y in ring]
        face(s, "Yoke", front, (0.0, 0.0, 1.0), "second")
        face(s, "Yoke", back, (0.0, 0.0, -1.0), "second")
        for a, b, out in ((0, 1, (0.0, -1.0, 0.0)), (2, 3, (0.0, 1.0, 0.0))):
            face(s, "Yoke", [back[a], back[b], front[b], front[a]], out, "hull")
        if s.lod != "LOD2":
            face(s, "YokeStripe", [(near + sx * 3.0, -2.0, z1 + 0.03), (far - sx * 3.0, -1.0, z1 + 0.03),
                                   (far - sx * 3.0, 1.0, z1 + 0.03), (near + sx * 3.0, 2.0, z1 + 0.03)],
                 (0.0, 0.0, 1.0), "accent")


def stern(s):
    """Tapering after body in front of the cell wall."""
    for sx in (-1.0, 1.0):
        side = flank(sx)
        patch(s, "SternPanel", side, 19.0, 38.0, 0.12, 0.88, 0.05, "second")
        if s.lod != "LOD2":
            slits(s, side, 21.0, 37.0, 0.48, 0.52, length=4.0, gap=2.0, lift=0.09)
        for sy in (-1.0, 1.0):
            slope = chamfer_side(sx, sy)
            patch(s, "SternStripe", slope, 18.0, 40.0, 0.4, 0.6, 0.06, "accent")
    if s.lod == "LOD2":
        return
    for sy in (-1.0, 1.0):
        side = deck_side(sy)
        patch(s, "Louvre", side, 20.0, 37.0, 0.2, 0.8, 0.05, "dark")
        if s.lod == "LOD0":
            for k in range(5):
                patch(s, "LouvreBar", side, 21.5 + k * 3.2, 22.5 + k * 3.2, 0.23, 0.77, 0.08, "second")
        # Light slits on the stern face above and below the cells.
        for k in range(-3, 4):
            common.decal(s, "SternSlit", (k * 10.0, sy * 35.6, STERN_Z + 0.02), (6.0, 0.8, 0.0), (0, 0, 1),
                         "window")


def kontor(s):
    """The glazed Kontor between the incoming and the outgoing deck."""
    front = FACE_Z - 0.2
    s.box("Kontor", (0.0, 0.0, (STERN_Z + front) / 2.0), (104.0, 7.6, front - STERN_Z), "second")
    common.decal(s, "KontorGlass", (0.0, 0.0, front + 0.02), (101.0, 6.0, 0.0), (0, 0, 1), "glass")
    for y in (-1.5, 1.5):
        if s.lod == "LOD2":
            common.decal(s, "KontorLight", (0.0, y, front + 0.04), (96.0, 1.0, 0.0), (0, 0, 1), "window")
            continue
        for k in range(-4, 5):
            common.decal(s, "KontorLight", (k * 11.0, y, front + 0.04), (8.6, 1.1, 0.0), (0, 0, 1), "window")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        common.decal(s, "KontorEnd", (side * 52.02, 0.0, STERN_Z + 16.0), (0.0, 2.0, 16.0), (side, 0, 0), "window")


def promenade(s):
    """The old promenade ring, now a collar round the waist of the spindle."""
    z0, z1 = COLLAR_Z
    mid = (z0 + z1) / 2.0
    # Cut where the slits end, so that the twisted sides do not swallow them.
    band(s, "Promenade", [(z, 49.5, 49.5, 21.5) for z in (z0, mid - 1.0, mid, mid + 1.0, z1)], "second")
    for z in (z0, z1):
        band(s, "PromenadeLip", ((z - 0.8, 50.0, 50.0, 21.7), (z + 0.8, 50.0, 50.0, 21.7)), "accent")
    low, high = octagon(49.65, 49.65, 21.55, mid - 1.0), octagon(49.65, 49.65, 21.55, mid + 1.0)
    for i in range(8):
        j = (i + 1) % 8
        out = (low[i][0] + low[j][0], low[i][1] + low[j][1], 0.0)
        shares = (0.5,) if s.lod == "LOD2" else (0.2, 0.5, 0.8)
        for share in shares:
            def at(ring, t):
                return tuple(ring[i][k] + (ring[j][k] - ring[i][k]) * t for k in range(3))

            face(s, "PromenadeSlit", [at(low, share - 0.11), at(low, share + 0.11), at(high, share + 0.11),
                                      at(high, share - 0.11)], out, "window")


def dome(s):
    """Exchange dome on the spine and its counterpart, the reactor in the keel."""
    def drum(name, y0, y1, radius, paint, top=None):
        s.cyl(name, (0.0, (y0 + y1) / 2.0, DOME_Z), radius, y1 - y0, paint, axis="Y", segments=12,
              radius_top=top)

    drum("DomeDrum", 40.0, RAKE_FOOT, 14.0, "second")
    drum("DomeDrum", RAKE_FOOT, 50.0, 14.0, "second")
    drum("DomeCollar", 49.6, 51.0, 14.8, "accent")
    if s.lod == "LOD2":
        drum("Dome", 51.0, 61.0, 13.0, "canopy", top=5.0)
    else:
        drum("Dome", 51.0, 55.6, 13.0, "canopy", top=11.0)
        drum("Dome", 55.6, 59.4, 11.0, "canopy", top=7.6)
        drum("Dome", 59.4, 61.2, 7.6, "canopy", top=4.6)
        drum("DomeCap", 61.0, 62.4, 5.0, "accent")
        drum("DomeRib", 55.2, 56.0, 11.4, "window")
    # Reactor.
    drum("Reactor", -52.0, -40.0, 10.0, "dark", top=15.0)
    drum("ReactorGlow", -47.6, -46.2, 13.4, "engine")
    drum("ReactorFoot", -55.0, -51.6, 6.0, "second")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        s.between("Antenna", (side * 9.0, 44.0, DOME_Z + 17.0), (side * 9.0, 68.0 + side * 3.0, DOME_Z + 17.0),
                  0.45)
        s.box("AntennaLamp", (side * 9.0, 68.6 + side * 3.0, DOME_Z + 17.0), (1.1, 1.1, 1.1), "engine")
    if s.lod == "LOD0":
        for k in range(12):
            angle = (k + 0.5) * math.tau / 12.0
            out = (math.cos(angle), 0.0, math.sin(angle))
            radius = 14.0 * math.cos(math.pi / 12.0) + 0.06
            centre = (radius * out[0], 46.6, DOME_Z + radius * out[2])
            tangent = (-out[2] * 1.9, 0.0, out[0] * 1.9)
            corners = [(centre[0] + a * tangent[0], centre[1] + b * 0.9, centre[2] + a * tangent[2])
                       for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            face(s, "DomeWindow", corners, out, "window")


def body(s):
    spindle(s)
    bow_slope(s)
    quay_roots(s)
    bow_cheeks(s)
    flanks(s)
    promenade(s)
    stern(s)
    yokes(s)
    kontor(s)
    dome(s)
