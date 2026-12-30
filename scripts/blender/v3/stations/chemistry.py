"""Chemiewerk (chemistry): an octagonal process hull with the Schlund in its
bow.  Six reactor domes sit half sunk in one row along its back, one great
reactor under the keel; in the middle of the row the distillation column carries
the upper heavy turret.  One Fluegelkai to starboard, two to port, and at the stern
the Zapfgalerie: tap cells and cold cells with a spherical tank between them
(docs/station-design.md §11, §12)."""
import math

from stations import common

ACCENT = "#A8B83A"

FACE = -130.0
STERN = 30.0                          # the hull ends here, the cells begin
FACE_Z = STERN + common.CELL_DEPTH    # open face of the cell wall
TERMINAL_Y = -36.0
QUAY_Z = -16.0
# The wings start just outboard of the terminal field; to port they stand clear
# of the fork boom, which lies in the berth of the lower wing.
ROOT_X, PORT_ROOT_X = 76.0, 82.0

# (z, half width, bottom, top, chamfer) of the hull, bow to stern.
HULL = (
    (FACE + 0.6, 52.0, -17.0, 17.0, 7.0),
    (-118.0, 53.0, -26.0, 26.0, 11.5),
    (-104.0, 53.0, -30.0, 30.0, 16.0),
    (-14.0, 53.0, -30.0, 30.0, 16.0),
    (8.0, 53.0, -55.0, 30.0, 16.0),
    # Halfway, on the straight line: keeps the flank strips on the curved, narrowing stern.
    (19.0, 51.5, -55.0, 26.0, 15.0),
    (STERN, 50.0, -55.0, 22.0, 14.0),
)

QUAYS = [
    {"x0": ROOT_X, "x1": 292.0, "y": 0.0, "z": QUAY_Z, "chord": 52.0},    # main quay, starboard
    {"x0": -PORT_ROOT_X, "x1": -262.0, "y": 32.0, "z": QUAY_Z},
    {"x0": -PORT_ROOT_X, "x1": -282.0, "y": -30.0, "z": QUAY_Z},
]



def design_z(z):
    """The design z which `common.fatten` moves to the final `z`: the gate
    section is stretched, what is spaced evenly there is squeezed here."""
    if z >= FACE + common.DESIGN_DEPTH:
        return z
    stretch = 1.0 + common.GATE_EXTRA / common.DESIGN_DEPTH
    return FACE + (z - (FACE - common.GATE_EXTRA)) / stretch


def on_deck(point):
    """(x, y, final z) -> design point."""
    return (point[0], point[1], design_z(point[2]))


SPHERE_R, DECK_Y = 13.0, 30.0
# Final z of the domes, bow to stern; the column stands between the third and the
# fourth.  In the gate section the body is stretched, hence `design_z`.
SPHERE_Z = (-130.0, -102.8, -75.6, -38.4, -11.2, 16.0)
SPHERES = [(0.0, DECK_Y, z) for z in SPHERE_Z]
# Domes with a flat cap: guns on the outer two, emitters on the next two.
CROWNED = (0, 1, 4, 5)
# Product lines on the back, to port and starboard of the row.
LINE_X = 19.0
LINE = ((29.6, -130.0), (31.6, -116.6), (31.6, 8.0), (28.6, 16.0))     # (y, final z)
BELLY, BELLY_R = (0.0, -30.0, -48.0), 30.0
TANK, TANK_R = (0.0, TERMINAL_Y, STERN), 15.0
# Two smaller vessels in the stern face above the fork.
AFT = [(sx * 22.0, 0.0, STERN) for sx in (-1.0, 1.0)]
AFT_R = 11.0
# (x, y, z from, z to) of the lying tanks, half sunk into the flanks.
TANK_RUNS = [(sx * x, y, z0, z1) for sx in (-1.0, 1.0)
             for x, y, z0, z1 in ((45.5, -23.0, -103.0, -72.0), (45.5, -23.0, -12.0, 27.0))]
RUN_R = 8.0
COLUMN_Z, COLUMN_TOP = -57.0, 52.0
CROWN = DECK_Y + SPHERE_R
EMBLEM_Z = -92.0


def section(z):
    """(half width, bottom, top, chamfer) of the hull at `z`."""
    if z <= HULL[0][0]:
        return HULL[0][1:]
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3, 4))
    return HULL[-1][1:]


def octagon_boxes(z0, z1, floor=None, split=None):
    """Hit boxes that follow the octagon; with `floor` they leave the gate block
    free and only cover what lies above, below and beside it, cut once more at
    the heights `split` so that they follow the raked bow."""
    hx, low, high, c = section((z0 + z1) / 2.0)
    boxes = []
    for inset, lift in ((0.0, 0.75), (0.45, 0.35), (0.85, 0.0)):
        half, y0, y1 = round(hx - inset * c, 1), round(low + lift * c, 1), round(high - lift * c, 1)
        if floor is None:
            boxes.append(((-half, y0, z0), (half, y1, z1)))
        else:
            for a, b in ((floor, y1), (y0, -floor)):
                cuts = [a] + [y for y in ((-split, split) if split else ()) if a < y < b] + [b]
                boxes += [((-half, low_y, z0), (half, high_y, z1))
                          for low_y, high_y in zip(cuts, cuts[1:]) if high_y > low_y]
    if floor is not None:
        boxes += [((-round(hx, 1), -floor, z0), (-common.DESIGN_HALF, floor, z1)),
                  ((common.DESIGN_HALF, -floor, z0), (round(hx, 1), floor, z1))]
    return boxes


def ball_boxes(centre, radius, axis=1, sign=1.0):
    """Two boxes for the visible half of a sphere that bulges along `axis`."""
    boxes = []
    for half, near, far in ((0.84, 0.0, 0.54), (0.6, 0.54, 0.95)):
        low = [c - radius * half for c in centre]
        high = [c + radius * half for c in centre]
        a, b = sorted((centre[axis] + sign * radius * near, centre[axis] + sign * radius * far))
        low[axis], high[axis] = a, b
        boxes.append((tuple(round(v, 1) for v in low), tuple(round(v, 1) for v in high)))
    return boxes


def dome_boxes(centre):
    """`ball_boxes` of a dome of the back, whose z is final."""
    return [((low[0], low[1], round(design_z(low[2]), 1)), (high[0], high[1], round(design_z(high[2]), 1)))
            for low, high in ball_boxes(centre, SPHERE_R)]


def root_end(quay, x):
    """(centre y, half height, front z) of a quay root at station |x|."""
    t = (x - 38.0) / (abs(quay["x0"]) + 0.6 - 38.0)
    y = quay["y"]
    inner, half = y * 0.55, 10.0 if y == 0.0 else 8.0
    # The front runs out to meet the swept leading edge of the wing.
    return inner + (y - inner) * t, half + (4.3 - half) * t, QUAY_Z - 56.0 - 16.0 * t


def root_boxes(quay):
    sx = common.quay_sign(quay)
    boxes = []
    for a, b in ((50.0, 63.0), (63.0, abs(quay["x0"]))):
        y, half, front = root_end(quay, (a + b) / 2.0)
        x0, x1 = sorted((sx * a, sx * b))
        boxes.append(((x0, round(y - half, 1), round(front, 1)), (x1, round(y + half, 1), QUAY_Z - 0.4)))
    return boxes


HIT_BOXES = (
    # Cut just inside the height of the bow emitters.
    octagon_boxes(FACE + 0.6, -118.0, common.DESIGN_RISE, split=13.45)
    + octagon_boxes(-118.0, -106.0, common.DESIGN_RISE)
    + octagon_boxes(-106.0, -86.0, common.DESIGN_RISE)
    + octagon_boxes(-86.0, -14.0)
    + octagon_boxes(-14.0, -3.0)
    + octagon_boxes(-3.0, 8.0)
    # Short pieces at the narrowing stern, clear of the flank emitters.
    + octagon_boxes(8.0, 17.0)
    + octagon_boxes(17.0, STERN)
    + [box for centre in SPHERES for box in dome_boxes(centre)]
    # The collars the vessels sit in.
    + [((-11.0, 22.0, round(design_z(z - 11.0), 1)), (11.0, DECK_Y, round(design_z(z + 11.0), 1)))
       for z in SPHERE_Z]
    + ball_boxes(BELLY, BELLY_R, sign=-1.0)
    + ball_boxes(TANK, TANK_R, axis=2)
    + [box for centre in AFT for box in ball_boxes(centre, AFT_R, axis=2)]
    + [((x - 6.8, y - 6.8, z0), (x + 6.8, y + 6.8, z1)) for x, y, z0, z1 in TANK_RUNS]
    # Product lines under the stern.
    + [((sx * 17.0 - 2.4, -60.0, 6.0), (sx * 17.0 + 2.4, -55.0, 26.0)) for sx in (-1.0, 1.0)]
    + [
        # Distillation column.
        ((-5.5, DECK_Y, COLUMN_Z - 5.5), (5.5, COLUMN_TOP, COLUMN_Z + 5.5)),
    ]
    # Product lines on the back.
    + [((sx * LINE_X - 2.2, DECK_Y, design_z(LINE[1][1])), (sx * LINE_X + 2.2, 33.8, LINE[2][1]))
       for sx in (-1.0, 1.0)]
    # Caps under the guns of the outer domes.
    + [((-4.5, CROWN - 1.6, round(design_z(z - 4.5), 1)), (4.5, CROWN + 0.6, round(design_z(z + 4.5), 1)))
       for z in (SPHERE_Z[0], SPHERE_Z[5])]
    + [box for quay in QUAYS for box in root_boxes(quay)]
)

LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 2,
    "quays": QUAYS,
    "terminal": {
        "at": (0.0, TERMINAL_Y, FACE_Z), "field": "large", "emitters": 4,
        # Taps to port, cold chambers to starboard, the tank between them.
        "cells": common.cell_grid(-34.0, TERMINAL_Y, 2, 2, "tap")
                 + common.cell_grid(34.0, TERMINAL_Y, 2, 2, "cold"),
    },
    "turrets": [
        ("M", 0.0, COLUMN_TOP + 0.3, COLUMN_Z),
        ("M", 0.0, BELLY[1] - BELLY_R - 0.9, BELLY[2]),
        ("S", 0.0, CROWN + 0.9, design_z(SPHERE_Z[0])), ("S", 0.0, CROWN + 0.9, SPHERE_Z[5]),
        ("S", -28.0, -55.3, 19.0), ("S", 28.0, -55.3, 19.0),
    ],
    "projectors": (
        # Bow, above and below the gate, and under the chin.
        [(sx * 34.0, sy * 13.6, FACE + 0.4, (0, 0, -1)) for sx in (1, -1) for sy in (1, -1)]
        + [(sx * 24.0, -30.2, -97.0, (0, -1, 0)) for sx in (1, -1)]
        # Crowns of the second dome from either end.
        + [(0.0, CROWN + 0.8, design_z(SPHERE_Z[i]), (0, 1, 0)) for i in (1, 4)]
        # Belly reactor, to the sides.
        + [(sx * 29.6, -36.0, BELLY[2], (sx, 0, 0)) for sx in (1, -1)]
        # Flanks: in the emblem at the bow and at the stern.
        + [(sx * (section(EMBLEM_Z)[0] + 0.2), 0.0, EMBLEM_Z, (sx, 0, 0)) for sx in (1, -1)]
        + [(sx * (section(19.0)[0] + 0.2), -6.0, 19.0, (sx, 0, 0)) for sx in (1, -1)]
        # Quay tips.
        + [(q["x1"] + common.quay_sign(q) * 0.2, q["y"], QUAY_Z - 7.0, (int(common.quay_sign(q)), 0, 0))
           for q in QUAYS]
        # Stern and the ends of the fork booms, looking astern.
        + [(0.0, 14.0, STERN + 0.2, (0, 0, 1))]
        + [(sx * 78.75, TERMINAL_Y, FACE_Z + 100.2, (0, 0, 1)) for sx in (1, -1)]
    ),
    "hull": HIT_BOXES,
}


def build(s):
    s.paint["hull"] = "#7F877F"
    s.paint["second"] = "#49524D"
    s.paint["vessel"] = "#BEC3B6"
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def face(s, name, corners, out, paint):
    """A polygon that is visible from the side the vector `out` points to."""
    a, b, c = corners[0], corners[1], corners[2]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def flank(sx):
    def at(z, t, lift):
        hx, low, high, c = section(z)
        return (sx * (hx + lift), low + c + (high - low - 2.0 * c) * t, z)
    return at, (sx, 0.0, 0.0)


def deck_side(sy):
    """Back (sy=1) or keel (sy=-1); t runs from -X to +X."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        return ((hx - c) * (2.0 * t - 1.0), high + lift if sy > 0 else low - lift, z)
    return at, (0.0, sy, 0.0)


def chamfer_side(sx, sy):
    """A sloping side; t runs from the flank to the back or keel."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        y = high - c + c * t if sy > 0 else low + c - c * t
        return (sx * (hx - c * t + lift * 0.7071), y + sy * lift * 0.7071, z)
    return at, (sx, sy, 0.0)


def patch(s, name, side, z0, z1, t0, t1, paint, lift=0.06):
    """A strip lying on a side; split where the hull bends, else it sinks in."""
    at, out = side
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        face(s, name, [at(a, t0, lift), at(b, t0, lift), at(b, t1, lift), at(a, t1, lift)], out, paint)


def slits(s, side, z0, z1, t0, t1, length=5.0, gap=3.0, lift=0.1):
    """A broken band of warm light along a side."""
    z = z0
    while z + length <= z1 + 0.01:
        patch(s, "Slit", side, z, z + length, t0, t1, "window", lift)
        z += length + gap


def solid(s, name, near, far, paint):
    """A closed body between two quads with matching corner order."""
    points = near + far
    middle = [sum(p[i] for p in points) / len(points) for i in range(3)]
    sides = [near, far] + [[near[i], near[(i + 1) % 4], far[(i + 1) % 4], far[i]] for i in range(4)]
    for corners in sides:
        away = [sum(p[i] for p in corners) / 4.0 - middle[i] for i in range(3)]
        face(s, name, corners, away, paint)


def ball(s, name, centre, radius, segments, bands, axis=1, sign=1.0, warp=None):
    """The half of a faceted sphere that bulges along `axis`.  `bands` are
    (latitude from, latitude to, paint) from the hull junction to the pole; `warp`
    moves every corner."""
    u, v = [i for i in range(3) if i != axis]
    # The mapping (u, pole, v) is mirrored for some axes: turn the faces then.
    flip = (sign < 0.0) != (axis != 1)

    def point(latitude, step):
        angle, lift = math.tau * step / segments, math.radians(latitude)
        p = list(centre)
        p[u] += radius * math.cos(lift) * math.cos(angle)
        p[v] += radius * math.cos(lift) * math.sin(angle)
        p[axis] += sign * radius * math.sin(lift)
        return warp(p) if warp else tuple(p)

    for low, high, paint in bands:
        vertices = [point(low, k) for k in range(segments)]
        if high >= 89.9:
            vertices.append(point(90.0, 0))
            faces = [(k, segments, (k + 1) % segments) for k in range(segments)]
        else:
            vertices += [point(high, k) for k in range(segments)]
            faces = [(k, segments + k, segments + (k + 1) % segments, (k + 1) % segments)
                     for k in range(segments)]
        if flip:
            faces = [f[::-1] for f in faces]
        s.mesh(name, vertices, faces, paint)


def drum(s, name, z, y0, y1, r0, r1, segments, paint):
    """An upright, capped cone frustum on the back, round in final coordinates."""
    def ring(y, radius):
        return [on_deck((radius * math.cos(math.tau * k / segments), y, z + radius * math.sin(math.tau * k / segments)))
                for k in range(segments)]

    n = segments
    faces = [(k, n + k, n + (k + 1) % n, (k + 1) % n) for k in range(n)]
    faces += [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    s.mesh(name, ring(y0, r0) + ring(y1, r1), faces, paint)


def pipe(s, name, points, radius, paint="second"):
    for a, b in zip(points, points[1:]):
        s.between(name, a, b, radius, paint)


# ----------------------------------------------------------------------- body
def shell(s):
    hull = s.loft("Hull", [(z, hx, low, high, c) for z, hx, low, high, c in HULL])
    common.carve_gate(s, LAYOUT, hull)
    # Accent rim round the bow.
    z0, z1 = FACE + 0.5, FACE + 4.5
    hx, low, high, c = section(z0)
    hx1, low1, high1, c1 = section(z1)

    def ring(half, bottom, top, cut, z):
        return [(-half + cut, bottom, z), (half - cut, bottom, z), (half, bottom + cut, z), (half, top - cut, z),
                (half - cut, top, z), (-half + cut, top, z), (-half, top - cut, z), (-half, bottom + cut, z)]

    front = ring(hx + 1.2, low - 1.2, high + 1.2, c + 0.6, z0)
    back = ring(hx1 + 0.8, low1 - 0.8, high1 + 0.8, c1 + 0.4, z1)
    seat = ring(hx - 1.4, low + 1.4, high - 1.4, c - 0.6, z0)
    for i in range(8):
        j = (i + 1) % 8
        away = (front[i][0] + front[j][0], front[i][1] + front[j][1], 0.0)
        face(s, "BowRim", [seat[i], seat[j], front[j], front[i]], (0.0, 0.0, -1.0), "accent")
        face(s, "BowRim", [front[i], front[j], back[j], back[i]], away, "accent")


def brow(s):
    """Sloping brow and chin: hazard chevrons and the bridge slits."""
    for sy in (1.0, -1.0):
        side = deck_side(sy)
        patch(s, "BrowPlate", side, -126.0, -119.5, 0.22, 0.78, "dark", 0.04)
        if s.lod == "LOD2":
            patch(s, "Bridge", side, -124.5, -121.0, 0.3, 0.7, "window", 0.09)
        else:
            for k in range(5):
                t = 0.25 + k * 0.104
                patch(s, "BridgeSlit", side, -124.0, -121.5, t, t + 0.08, "window", 0.09)
        for k in range(4 if s.lod != "LOD2" else 2):
            z = -124.0 + k * 4.0
            for t0 in (0.04, 0.82):
                at, out = side
                face(s, "Chevron", [at(z, t0, 0.07), at(z + 2.0, t0, 0.07), at(z + 4.0, t0 + 0.14, 0.07),
                                    at(z + 2.0, t0 + 0.14, 0.07)], out, "accent" if k % 2 == 0 else "warn")


def emblems(s):
    """The benzene ring on both bow flanks, round the flank emitter."""
    for sx in (-1.0, 1.0):
        def point(radius, k, lift):
            angle = math.tau * k / 6.0
            return (sx * (section(EMBLEM_Z)[0] + lift), radius * math.sin(angle), EMBLEM_Z + radius * math.cos(angle))

        face(s, "EmblemBed", [point(13.5, k, 0.03) for k in range(6)], (sx, 0, 0), "dark")
        for k in range(6):
            face(s, "Benzene", [point(11.5, k, 0.08), point(11.5, k + 1, 0.08), point(8.6, k + 1, 0.08),
                                point(8.6, k, 0.08)], (sx, 0, 0), "accent")
            if s.lod != "LOD2" and k % 2 == 0:
                face(s, "Bond", [point(7.2, k + 0.12, 0.08), point(7.2, k + 0.88, 0.08), point(5.6, k + 0.84, 0.08),
                                 point(5.6, k + 0.16, 0.08)], (sx, 0, 0), "accent")


def reactors(s):
    """Six vessels on the back, the great reactor in the keel, the tank aft."""
    segments, bands, belly_bands = {
        "LOD0": (20, ((-6, 8, "vessel"), (8, 24, "vessel"), (24, 40, "accent"), (40, 58, "vessel"),
                      (58, 74, "vessel"), (74, 90, "second")),
                 ((-6, 8, "second"), (8, 20, "vessel"), (20, 25, "window"), (25, 38, "vessel"), (38, 52, "accent"),
                  (52, 66, "vessel"), (66, 78, "vessel"), (78, 90, "second"))),
        "LOD1": (12, ((-25, 24, "vessel"), (24, 40, "accent"), (40, 66, "vessel"), (66, 90, "second")),
                 ((-5, 20, "vessel"), (20, 25, "window"), (25, 38, "vessel"), (38, 52, "accent"),
                  (52, 72, "vessel"), (72, 90, "second"))),
        "LOD2": (8, ((-25, 26, "vessel"), (26, 48, "accent"), (48, 90, "vessel")),
                 ((0, 34, "vessel"), (34, 56, "accent"), (56, 90, "vessel"))),
    }[s.lod]
    for centre in SPHERES:
        ball(s, "Vessel", centre, SPHERE_R, segments, bands, warp=on_deck)
    ball(s, "Reactor", BELLY, BELLY_R, segments, belly_bands, sign=-1.0)
    ball(s, "Tank", TANK, TANK_R, max(8, segments - 4), bands, axis=2)
    for centre in AFT:
        ball(s, "AftVessel", centre, AFT_R, max(8, segments - 8), bands, axis=2)

    s.cyl("ReactorFoot", (0.0, BELLY[1] - BELLY_R + 0.3, BELLY[2]), 7.5, 1.8, "accent", axis="Y", segments=8)
    if s.lod == "LOD2":
        # The stern slopes away under the last dome.
        drum(s, "Collar", SPHERE_Z[-1], DECK_Y - 8.0, DECK_Y - 2.0, SPHERE_R * 0.9, SPHERE_R * 0.9, 8, "dark")
        return
    # Crowns: flat caps that carry the guns and the emitters.
    for i in CROWNED:
        drum(s, "Crown", SPHERE_Z[i], CROWN - 1.2, CROWN + 0.6, 4.6, 4.6, 8, "accent")
    # Collars the vessels sit in; they also close the gap over the sloping brow.
    for z in SPHERE_Z:
        drum(s, "Collar", z, DECK_Y - 8.0, DECK_Y + 1.0, SPHERE_R * 0.93, SPHERE_R * 1.04, 16, "dark")
    s.cyl("Collar", (BELLY[0], BELLY[1] - 0.7, BELLY[2]), BELLY_R + 1.2, 1.8, "dark", axis="Y", segments=16)
    # Weld ribs and inspection ports.
    for x, y, z in SPHERES:
        for k in range(4):
            angle = math.tau * (k + 0.5) / 4.0
            points = []
            for latitude in (4.0, 28.0, 50.0, 70.0):
                lift = math.radians(latitude)
                reach = (SPHERE_R + 0.2) * math.cos(lift)
                points.append(on_deck((x + reach * math.cos(angle), y + (SPHERE_R + 0.2) * math.sin(lift),
                                       z + reach * math.sin(angle))))
            pipe(s, "Rib", points, 0.3, "second")
    for k in range(6):
        angle = math.tau * (k + 0.5) / 6.0
        points = []
        for latitude in (8.0, 30.0, 52.0, 74.0):
            lift = math.radians(latitude)
            reach = (BELLY_R + 0.3) * math.cos(lift)
            points.append((reach * math.cos(angle), BELLY[1] - (BELLY_R + 0.3) * math.sin(lift),
                           BELLY[2] + reach * math.sin(angle)))
        pipe(s, "Rib", points, 0.55, "second")


def tank_runs(s):
    """Lying product tanks, half sunk into the flanks."""
    for x, y, z0, z1 in TANK_RUNS:
        if s.lod == "LOD2":
            s.cyl("Run", (x, y, (z0 + z1) / 2.0), RUN_R, z1 - z0, "vessel", axis="Z")
            s.cyl("RunBand", (x, y, (z0 + z1) / 2.0), RUN_R + 0.4, 3.0, "accent", axis="Z")
            continue
        cap = 4.0
        s.cyl("Run", (x, y, (z0 + z1) / 2.0), RUN_R, z1 - z0 - 2.0 * cap, "vessel", axis="Z", segments=10)
        s.cyl("RunCap", (x, y, z0 + cap / 2.0), RUN_R * 0.55, cap, "second", axis="Z", segments=10,
              radius_top=RUN_R)
        s.cyl("RunCap", (x, y, z1 - cap / 2.0), RUN_R, cap, "second", axis="Z", segments=10,
              radius_top=RUN_R * 0.55)
        for share in (0.27, 0.73):
            s.cyl("RunBand", (x, y, z0 + (z1 - z0) * share), RUN_R + 0.4, 2.6, "accent", axis="Z", segments=10)


def column(s):
    """Distillation column between the vessels; the heavy gun stands on top."""
    z = COLUMN_Z
    s.cyl("Column", (0.0, (DECK_Y + COLUMN_TOP) / 2.0 - 1.0, z), 4.6, COLUMN_TOP - DECK_Y - 2.0, "vessel",
          axis="Y", segments=10)
    s.cyl("ColumnHead", (0.0, COLUMN_TOP - 1.1, z), 6.4, 2.2, "second", axis="Y", segments=8)
    for y in ((37.0, 45.0) if s.lod == "LOD2" else (35.0, 39.5, 44.0, 47.5)):
        s.cyl("Tray", (0.0, y, z), 5.4, 1.1, "accent", axis="Y", segments=10)
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        pipe(s, "Riser", [(side * 8.5, 30.0, z), (side * 8.5, 45.0, z), (side * 4.0, 48.5, z)], 1.1)


def manifold(s):
    """Pipe runs: along the back into every vessel, under the keel aft."""
    for side in (-1, 1):
        x = side * LINE_X
        if s.lod == "LOD2":
            a, b = design_z(LINE[1][1]), LINE[2][1]
            s.box("Manifold", (x, 31.6, (a + b) / 2.0), (3.6, 3.6, b - a), "second")
            continue
        pipe(s, "Line", [(x, y, design_z(z)) for y, z in LINE], 1.8)
        for z in SPHERE_Z:
            # The line dips at both ends, where the back slopes away.
            y = LINE[0][0] if z <= LINE[0][1] else LINE[3][0] if z >= LINE[3][1] else LINE[1][0]
            pipe(s, "Branch", [(x, y, design_z(z)), (side * (SPHERE_R - 1.0), 33.0, design_z(z))], 1.3, "dark")
            if s.lod == "LOD0":
                s.cyl("Flange", (x, y, design_z(z)), 2.6, 2.0, "accent", axis="Z", segments=8)
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        # Product lines from the great reactor to the tap gallery.
        pipe(s, "Transfer", [(side * 17.0, -48.0, -32.0), (side * 17.0, -50.0, -14.0), (side * 17.0, -57.6, 8.0),
                             (side * 17.0, -57.6, 24.0), (side * 17.0, -52.0, 29.0)], 2.6)
        for z in (11.0, 21.0) if s.lod == "LOD0" else ():
            s.cyl("Flange", (side * 17.0, -57.6, z), 3.4, 1.8, "accent", axis="Z", segments=8)


def quay_roots(s):
    """Fairings that reach out of the flanks to the wing roots."""
    for quay in QUAYS:
        sx, end = common.quay_sign(quay), abs(quay["x0"])
        rings = []
        # Flush with the wing root: raked, anything further out fouls the berths.
        for x in (38.0, end):
            y, half, front = root_end(quay, x)
            back = QUAY_Z - 0.4
            rings.append([(sx * x, y - half, front), (sx * x, y + half, front),
                          (sx * x, y + half, back), (sx * x, y - half, back)])
        solid(s, "QuayRoot", rings[0], rings[1], "second")
        y, half, front = root_end(quay, end - 3.0)
        s.box("RootCollar", (sx * (end - 2.0), quay["y"], (front - 0.8 + QUAY_Z - 0.8) / 2.0),
              (4.0, 2.0 * half + 1.4, QUAY_Z - front), "accent")
        if s.lod == "LOD2":
            continue
        y, half, front = root_end(quay, end - 13.0)
        common.decal(s, "RootLamp", (sx * (end - 13.0), y, QUAY_Z - 0.38), (9.0, 1.0, 0.0), (0, 0, 1), "engine")


def band_y(s, name, sx, z0, z1, y0, y1, paint, lift=0.05):
    """A level strip on a flank, at fixed heights."""
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        xa, xb = sx * (section(a)[0] + lift), sx * (section(b)[0] + lift)
        face(s, name, [(xa, y0, a), (xb, y0, b), (xb, y1, b), (xa, y1, a)], (sx, 0.0, 0.0), paint)


def flanks(s):
    """A few narrow light slits and the accent lines along the sides."""
    for sx in (-1.0, 1.0):
        band_y(s, "Belt", sx, -76.0, 27.0, -2.6, 2.6, "dark")
        band_y(s, "BeltLine", sx, -76.0, 27.0, 8.0, 10.0, "accent")
        if s.lod == "LOD2":
            band_y(s, "BeltLight", sx, -72.0, 14.0, -0.8, 0.8, "window", 0.09)
        else:
            z = -74.0
            while z < 12.0:
                if not -42.0 < z < -30.0:
                    band_y(s, "Slit", sx, z, z + 5.0, -0.8, 0.8, "window", 0.1)
                z += 8.0
        for sy in (1.0, -1.0):
            slope = chamfer_side(sx, sy)
            patch(s, "Stripe", slope, -103.0, 28.0, 0.02, 0.14, "accent")
            if sy < 0.0:
                patch(s, "KeelPanel", slope, -70.0, -16.0, 0.3, 0.85, "second", 0.05)
                if s.lod != "LOD2":
                    slits(s, slope, -66.0, -22.0, 0.55, 0.65, length=4.0, gap=3.5)


def keel(s):
    side = deck_side(-1.0)
    patch(s, "KeelSpine", side, -104.0, -77.0, 0.44, 0.56, "accent", 0.05)
    patch(s, "KeelSpine", side, -18.0, 28.0, 0.44, 0.56, "accent", 0.05)
    if s.lod == "LOD2":
        return
    patch(s, "KeelPlate", side, -104.0, -80.0, 0.12, 0.4, "dark", 0.04)
    patch(s, "KeelPlate", side, -104.0, -80.0, 0.6, 0.88, "dark", 0.04)


def stern(s):
    """The Zapfgalerie: manifolds above and below the cells, couplings."""
    common.decal(s, "SternPlate", (0.0, -16.0, STERN + 0.03), (94.0, 8.0, 0.0), (0, 0, 1), "dark")
    s.cyl("Header", (0.0, -17.5, STERN + 2.4), 2.2, 96.0, "second", axis="X", segments=8)
    s.cyl("Sump", (0.0, -53.2, STERN + 1.8), 1.5, 76.0, "second", axis="X", segments=8)
    for k in range(-3, 4):
        common.decal(s, "SternSlit", (k * 10.0, 18.0, STERN + 0.03), (6.0, 0.8, 0.0), (0, 0, 1), "window")
    if s.lod == "LOD2":
        return
    for x, y, z in AFT:
        s.cyl("AftCollar", (x, y, z + 0.6), AFT_R + 0.8, 1.4, "dark", axis="Z", segments=12)
        pipe(s, "Riser", [(x, -17.5, z + 2.4), (x, y - AFT_R + 0.5, z + 2.4)], 1.8)
    for x in (-41.5, -26.5, 26.5, 41.5):
        common.decal(s, "TapLamp", (x, -12.5, STERN + 0.06), (3.0, 1.4, 0.0), (0, 0, 1), "engine")
    if s.lod != "LOD0":
        return
    for x in (-46.0, -34.0, -18.0, 18.0, 34.0, 46.0):
        s.cyl("Coupling", (x, -17.5, STERN + 2.4), 3.1, 2.2, "accent", axis="X", segments=8)
    for x in (-17.5, 17.5):
        pipe(s, "Downpipe", [(x, -17.5, STERN + 2.4), (x, -53.2, STERN + 2.0)], 1.0, "dark")


def body(s):
    shell(s)
    brow(s)
    emblems(s)
    reactors(s)
    tank_runs(s)
    column(s)
    manifold(s)
    quay_roots(s)
    flanks(s)
    keel(s)
    stern(s)
