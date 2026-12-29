"""Handelszentrum (station C): a long octagonal spindle with the Schlund in its
bow and four Fluegelkais at its shoulders, containers lying flush in its flanks,
the exchange dome and price board on top of it, the promenade as a collar round
its waist and at the stern the double freight fork: two decks of fourteen cells
each with the glazed Kontor between them."""
import math

from stations import common

ACCENT = "#B4492F"

GATE_FACE = -160.0
QUAY_Z = -86.0
STERN_Z = 54.0                        # the hull ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall

# (z, half width, half height, chamfer) of the spindle, bow to stern.
HULL = (
    (GATE_FACE + 0.6, 53.0, 18.0, 8.0),
    (-142.0, 55.0, 32.0, 14.0),
    (-122.0, 55.0, 42.0, 18.0),
    (-92.0, 54.0, 45.0, 19.0),
    (-78.0, 50.0, 46.0, 20.0),
    (16.0, 50.0, 46.0, 20.0),
    (40.0, 52.0, 42.0, 12.0),
    (STERN_Z, 53.5, 39.0, 6.0),
)

QUAYS = [
    {"x0": 54.0, "x1": 296.0, "y": 30.0, "z": QUAY_Z},    # liner quay
    {"x0": -54.0, "x1": -274.0, "y": 30.0, "z": QUAY_Z},
    {"x0": 54.0, "x1": 254.0, "y": -30.0, "z": QUAY_Z},
    {"x0": -54.0, "x1": -254.0, "y": -30.0, "z": QUAY_Z},
]

DOME_Z = -100.0
COLLAR_Z = (-27.0, -13.0)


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
    + octagon_boxes(-78.0, 16.0)
    + octagon_boxes(16.0, 40.0)
    + octagon_boxes(40.0, STERN_Z)
    + [
        # Promenade collar.
        ((-53.5, -28.0, COLLAR_Z[0]), (53.5, 28.0, COLLAR_Z[1])),
        ((-32.0, -49.5, COLLAR_Z[0]), (32.0, 49.5, COLLAR_Z[1])),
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
    + [((min(sx * 40.0, sx * 64.0), y - 5.5, -130.0), (max(sx * 40.0, sx * 64.0), y + 5.5, QUAY_Z - 0.4))
       for sx in (-1.0, 1.0) for y in (-30.0, 30.0)]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 8,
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
        # Bow, above and below the gate.
        [(sx * 40.0, sy * 14.0, GATE_FACE + 0.4, (0, 0, -1)) for sx in (1, -1) for sy in (1, -1)]
        # Spine, keel and flanks.
        + [(sx * 22.0, sy * 46.2, -5.0, (0, sy, 0)) for sx in (1, -1) for sy in (1, -1)]
        + [(sx * 50.2, 0.0, 2.0, (sx, 0, 0)) for sx in (1, -1)]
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
    """A quad that is visible from the side the vector `out` points to."""
    a, b, c = corners[0], corners[1], corners[2]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def octagon(half_x, half_y, chamfer, z):
    """Counter-clockwise seen from +Z, starting at the lower left."""
    return [(-half_x + chamfer, -half_y, z), (half_x - chamfer, -half_y, z), (half_x, -half_y + chamfer, z),
            (half_x, half_y - chamfer, z), (half_x - chamfer, half_y, z), (-half_x + chamfer, half_y, z),
            (-half_x, half_y - chamfer, z), (-half_x, -half_y + chamfer, z)]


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
    return at, (sx, sy, 0.0)


def patch(s, name, side, z0, z1, t0, t1, lift, paint):
    """A strip lying on a side; split where the hull bends, else it sinks in."""
    at, out = side
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        face(s, name, [at(a, t0, lift), at(b, t0, lift), at(b, t1, lift), at(a, t1, lift)], out, paint)


def container(s, side, z0, z1, t0, t1, paint):
    """A container lying flush in a side of the hull: raised lid, ribs, seals."""
    at, out = side
    lift = 0.7
    patch(s, "Box", side, z0, z1, t0, t1, lift, paint)
    low = [at(z0, t0, -0.3), at(z1, t0, -0.3), at(z1, t1, -0.3), at(z0, t1, -0.3)]
    high = [at(z0, t0, lift), at(z1, t0, lift), at(z1, t1, lift), at(z0, t1, lift)]
    centre = [sum(p[i] for p in high) / 4.0 for i in range(3)]
    for i in range(4):
        j = (i + 1) % 4
        away = [(high[i][k] + high[j][k]) / 2.0 - centre[k] for k in range(3)]
        face(s, "BoxWall", [low[i], low[j], high[j], high[i]], away, "dark")
    if s.lod != "LOD0":
        return
    rib = "second" if paint == "dark" else "dark"
    for share in (0.18, 0.34, 0.5, 0.66, 0.82):
        z = z0 + (z1 - z0) * share
        patch(s, "BoxRib", side, z - 0.3, z + 0.3, t0 + 0.02, t1 - 0.02, lift + 0.02, rib)


def slits(s, side, z0, z1, t0, t1, length=5.0, gap=3.0, paint="window", lift=0.05, skip=()):
    """A broken band of light along a side; `skip` are z values to leave out."""
    z = z0
    while z + length <= z1 + 0.01:
        if not any(z - 3.0 < other < z + length + 3.0 for other in skip):
            patch(s, "Slit", side, z, z + length, t0, t1, lift, paint)
        z += length + gap


# ----------------------------------------------------------------------- body
def spindle(s):
    hull = band(s, "Spindle", HULL, "hull")
    common.carve_gate(s, LAYOUT, hull)
    # Accent rim round the bow, a little proud of the bow face.
    z0, z1 = GATE_FACE + 0.25, GATE_FACE + 4.0
    outer_a, outer_b = octagon(54.6, 19.6, 8.6, z0), octagon(55.6, 22.8, 10.0, z1)
    inner, seat = octagon(51.6, 16.8, 7.4, z0), octagon(51.6, 16.8, 7.4, GATE_FACE + 0.6)
    for i in range(8):
        j = (i + 1) % 8
        mid = [(outer_a[i][k] + outer_a[j][k]) / 2.0 for k in (0, 1)]
        face(s, "BowRim", [inner[i], inner[j], outer_a[j], outer_a[i]], (0.0, 0.0, -1.0), "accent")
        face(s, "BowRim", [outer_a[i], outer_a[j], outer_b[j], outer_b[i]], (mid[0], mid[1], 0.0), "accent")
        face(s, "BowRim", [seat[i], seat[j], inner[j], inner[i]], (-mid[0], -mid[1], 0.0), "dark")
    # Stern rim that frames the cell wall.
    band(s, "SternRim", ((STERN_Z - 4.0, 54.0, 41.0, 8.0), (STERN_Z - 0.2, 54.0, 41.0, 8.0)), "accent")


def price_board(s):
    front = GATE_FACE + 0.58
    common.decal(s, "Board", (0.0, 14.0, front), (46.0, 5.2, 0.0), (0, 0, -1), "dark")
    if s.lod == "LOD2":
        common.decal(s, "Ticker", (0.0, 14.0, front - 0.02), (42.0, 1.6, 0.0), (0, 0, -1), "window")
        return
    for row, y in enumerate((15.5, 14.0, 12.5)):
        x = -21.0
        for i in range(8):
            width = 2.6 + (i * 3 + row) % 4 * 0.9
            common.decal(s, "Ticker", (x + width / 2.0, y, front - 0.02), (width, 0.8, 0.0), (0, 0, -1),
                         "engine" if (i + row) % 3 == 0 else "window")
            x += width + 1.3
    for side in (-1, 1):
        common.decal(s, "BowSlit", (side * 30.0, -14.2, front), (9.0, 0.9, 0.0), (0, 0, -1), "window")
        common.decal(s, "BowSlit", (side * 17.0, -14.2, front), (9.0, 0.9, 0.0), (0, 0, -1), "window")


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
            inner = [(sx * 36.0, qy - 7.0, -130.0), (sx * 36.0, qy + 7.0, -130.0),
                     (sx * 36.0, qy + 7.0, back), (sx * 36.0, qy - 7.0, back)]
            outer = [(sx * 65.0, qy - 4.0, -131.0), (sx * 65.0, qy + 4.0, -131.0),
                     (sx * 65.0, qy + 4.0, back), (sx * 65.0, qy - 4.0, back)]
            middle = [sum(p[i] for p in inner + outer) / 8.0 for i in range(3)]
            sides = [outer] + [[inner[i], inner[(i + 1) % 4], outer[(i + 1) % 4], outer[i]] for i in range(4)]
            for corners in sides:
                away = [sum(p[i] for p in corners) / 4.0 - middle[i] for i in range(3)]
                face(s, "QuayRoot", corners, away, "second")
            if s.lod == "LOD2":
                continue
            # Collar where the wing leaves the fairing, and its lamp.
            x0, x1 = sorted((sx * 62.0, sx * 65.6))
            s.box("RootCollar", ((x0 + x1) / 2.0, qy, (-131.6 + back - 0.4) / 2.0),
                  (x1 - x0, 8.8, back - 0.4 + 131.6), "accent")
            common.decal(s, "RootLamp", (sx * 58.0, qy, back + 0.02), (6.0, 1.0, 0.0), (0, 0, 1), "engine")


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
        slits(s, side, -142.0, -124.0, 0.47, 0.53, lift=0.1)
        slits(s, side, -118.0, -96.0, 0.47, 0.53, lift=0.1)


def yokes(s):
    """Wedges that carry the fork booms off the sides of the cell wall."""
    z0, z1 = STERN_Z, STERN_Z + 7.0
    for sx in (-1.0, 1.0):
        near, far = sx * 52.3, sx * 76.4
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
    band(s, "Promenade", ((z0, 53.5, 49.5, 21.5), (z1, 53.5, 49.5, 21.5)), "second")
    for z in (z0, z1):
        band(s, "PromenadeLip", ((z - 0.8, 54.0, 50.0, 21.7), (z + 0.8, 54.0, 50.0, 21.7)), "accent")
    mid = (z0 + z1) / 2.0
    low, high = octagon(53.55, 49.55, 21.5, mid - 1.0), octagon(53.55, 49.55, 21.5, mid + 1.0)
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

    drum("DomeDrum", 40.0, 50.0, 14.0, "second")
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
    price_board(s)
    bow_slope(s)
    quay_roots(s)
    bow_cheeks(s)
    flanks(s)
    promenade(s)
    stern(s)
    yokes(s)
    kontor(s)
    dome(s)
