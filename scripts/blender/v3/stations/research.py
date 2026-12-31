"""Forschungsstation (docs/station-design.md §7, §11, §12): one flat octagonal
hull with the Schlund in the bow, the big parabolic dish recessed as a bowl
into its back, two lab rings around a keel spindle, one Fluegelkai to +X, a
sensor boom to -X, a probe launch ramp under the stern and the sample lock
(freight fork) below the dish."""
import math

from stations import common

ACCENT = "#6C7BD9"

FACE = -62.0
# The root sits on the flank (half width 52), a hair inside it.
QUAY = {"x0": 51.9, "x1": 261.9, "y": 0.0, "z": 10.0}
# Sensor boom opposite the quay: instrument head, pods along the truss.
HEAD_X, BOOM_Z = -136.0, -18.0
PODS = (-76.0, -104.0)
# Keel spindle and its lab rings as (y, radius, half tube).
SPINDLE_Z, KEEL_Y = -12.0, -56.0
RINGS = ((-35.0, 49.0, 3.0), (-49.0, 34.0, 2.4))

# Dish: opening axis tilted towards the bow, its rim centred over z = DISH_Z,
# well aft of the gates.
DISH_Z = 8.0
TILT = math.radians(18.0)
RADIUS, DEPTH, LIP = 38.0, 12.0, 3.0
AXIS = (0.0, math.cos(TILT), -math.sin(TILT))
UP = (0.0, math.sin(TILT), math.cos(TILT))
VERTEX = (0.0, 19.0, DISH_Z + DEPTH * math.sin(TILT))
# Feed pod at the focus of the bowl.
FEED = (0.0, 47.5, DISH_Z - 5.5)

# Hull sections along Z:
# (z, flank x, bottom y, flank low y, flank high y, top y, bottom x, top x)
HULL = (
    (FACE + 0.5, 46.0, -13.0, -5.0, 5.0, 13.0, 36.0, 37.0),
    (-46.0, 52.0, -18.0, -5.0, 5.0, 15.0, 34.0, 40.0),
    (-18.0, 52.0, -19.0, -5.0, 5.0, 15.0, 34.0, 40.0),
    (9.0, 52.0, -18.0, -5.0, 5.0, 15.0, 32.0, 40.0),
    # A broad stern under the collar of the dish.
    (26.0, 49.0, -11.0, -3.0, 5.0, 14.0, 26.0, 37.0),
    (41.0, 39.0, -2.0, 0.0, 6.0, 13.0, 22.0, 29.0),
    (55.0, 22.0, 0.0, 2.0, 8.0, 12.0, 17.0, 16.0),
)
# Keel bulge that carries the four sample cells; it ends at their backs.
LOCK = (
    (-4.0, 22.0, -21.0, -19.0, -16.0, -13.0, 16.0, 18.0),
    (6.0, 32.0, -31.0, -27.0, -15.0, -12.0, 28.0, 28.0),
    (20.0, 32.0, -31.0, -27.0, -15.0, -12.0, 28.0, 28.0),
)


def _ring_boxes(y, radius, tube, diagonal_steps):
    """Hit boxes along a lab ring: four straight bars, the diagonals in steps."""
    spans = [(k * 90.0 - 22.5, k * 90.0 + 22.5) for k in range(4)]
    for k in range(4):
        start, width = k * 90.0 + 22.5, 45.0 / diagonal_steps
        spans += [(start + i * width, start + (i + 1) * width) for i in range(diagonal_steps)]
    boxes = []
    for a, b in spans:
        points = [(r * math.cos(math.radians(t)), SPINDLE_Z + r * math.sin(math.radians(t)))
                  for t in (a, (a + b) / 2.0, b) for r in (radius - tube, radius + tube * 0.6)]
        xs, zs = [p[0] for p in points], [p[1] for p in points]
        boxes.append(((round(min(xs), 2), y - tube, round(min(zs), 2)),
                      (round(max(xs), 2), y + tube, round(max(zs), 2))))
    return boxes


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 2,
    "quays": [QUAY],
    "terminal": {"at": (0.0, -22.0, 46.0), "field": "small",
                 "cells": common.cell_grid(0.0, -22.0, 4, 1, "comb"), "emitters": 2},
    # Above and below at both far ends, where the dish hides nothing.
    "turrets": [
        common.quay_turret(QUAY, "S"),
        common.quay_turret(QUAY, "S", below=True, inset=24.0),
        ("S", HEAD_X, 5.3, BOOM_Z),
        ("S", HEAD_X, -5.3, BOOM_Z),
    ],
    "projectors": [
        (FEED[0], FEED[1] + 2.2, FEED[2], (0, 1, 0)),           # on the feed pod
        (0.0, KEEL_Y - 2.2, SPINDLE_Z, (0, -1, 0)),             # keel cap
        (46.0, 13.5, -44.2, (0, 0, -1)), (-46.0, 13.5, -44.2, (0, 0, -1)),  # side labs
        (0.0, 6.0, 55.2, (0, 0, 1)),                            # stern
        (32.2, -21.5, 13.0, (1, 0, 0)), (-32.2, -21.5, 13.0, (-1, 0, 0)),   # sample lock
        (QUAY["x1"] + 0.2, 0.0, 2.0, (1, 0, 0)),                # quay tip
        (HEAD_X - 7.2, 0.0, BOOM_Z, (-1, 0, 0)),                # sensor head
    ],
    "hull": [
        # Brow and chin beside the gate block, then midships and stern.
        ((-44.0, 10.0, -61.5), (44.0, 15.0, -18.0)),
        ((-40.0, -18.0, -61.5), (40.0, -10.0, -18.0)),
        ((-50.0, -18.5, -18.0), (50.0, 15.0, 10.0)),
        ((-47.0, -15.0, 10.0), (47.0, 14.0, 26.0)),
        ((-37.0, -6.0, 26.0), (37.0, 13.0, 41.0)),
        ((-25.0, 0.0, 41.0), (25.0, 12.0, 55.0)),
        # Collar of the dish, rising towards the stern.
        ((-30.0, 15.0, -32.0), (30.0, 23.0, -14.0)),
        ((-41.0, 15.0, -14.0), (41.0, 31.0, 8.0)),
        ((-41.0, 15.0, 8.0), (41.0, 38.0, 28.0)),
        ((-31.0, 15.0, 28.0), (31.0, 43.0, 47.0)),
        ((-3.6, FEED[1] - 2.0, FEED[2] - 3.6), (3.6, FEED[1] + 2.0, FEED[2] + 3.6)),
        # Side labs.
        ((40.0, 10.0, -44.0), (52.0, 16.5, -20.0)),
        ((-52.0, 10.0, -44.0), (-40.0, 16.5, -20.0)),
        # Sample lock, keel spindle and probe ramp.
        ((-32.0, -31.0, 2.0), (32.0, -15.0, 20.0)),
        ((-11.0, KEEL_Y - 2.0, SPINDLE_Z - 11.0), (11.0, -19.0, SPINDLE_Z + 11.0)),
        ((-5.4, -58.5, -1.0), (5.4, -50.0, 30.0)),
        ((-5.4, -54.0, 30.0), (5.4, -43.0, 63.0)),
        # Sensor boom, its pods and the head.
        ((-129.0, -1.9, BOOM_Z - 1.0), (-52.0, 1.9, BOOM_Z + 1.0)),
        *[((x - 3.5, -3.2, BOOM_Z - 3.2), (x + 3.5, 3.2, BOOM_Z + 3.2)) for x in PODS],
        ((HEAD_X - 7.0, -6.0, BOOM_Z - 10.5), (HEAD_X + 7.0, 6.0, BOOM_Z + 7.0)),
        *_ring_boxes(*RINGS[0], diagonal_steps=2),
        *_ring_boxes(*RINGS[1], diagonal_steps=1),
    ],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    hull(s, detail, fine)
    dish(s, detail, fine)
    side_labs(s, detail, fine)
    sample_lock(s, detail, fine)
    spindle(s, detail, fine)
    for index, (y, radius, tube) in enumerate(RINGS):
        lab_ring(s, detail, fine, index, y, radius, tube)
    launch_ramp(s, detail, fine)
    sensor_boom(s, detail, fine)


# ------------------------------------------------------------------------ helpers
def octagon_loft(s, name, sections, paint):
    """A hull along Z with free chamfers, sections as in `HULL`."""
    vertices = []
    for z, hx, bottom, low, high, top, bx, tx in sections:
        vertices += [(-bx, bottom, z), (bx, bottom, z), (hx, low, z), (hx, high, z),
                     (tx, top, z), (-tx, top, z), (-hx, high, z), (-hx, low, z)]
    faces = [tuple(range(7, -1, -1))]
    for k in range(len(sections) - 1):
        a, b = 8 * k, 8 * (k + 1)
        faces += [(a + i, a + (i + 1) % 8, b + (i + 1) % 8, b + i) for i in range(8)]
    faces.append(tuple(range(8 * len(sections) - 8, 8 * len(sections))))
    return s.mesh(name, vertices, faces, paint)


def section_at(z):
    """The hull section at z, linear between the given ones."""
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = min(max((z - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(p + (q - p) * t for p, q in zip(a, b))
    return HULL[-1]


def breaks(z0, z1):
    """z0, the hull sections between, z1."""
    return [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]


def flank_strip(s, name, side, z0, z1, y0, y1, paint):
    """A strip on the vertical flank that follows its taper."""
    for a, b in zip(breaks(z0, z1), breaks(z0, z1)[1:]):
        xa, xb = side * (section_at(a)[1] + 0.06), side * (section_at(b)[1] + 0.06)
        corners = [(xb, y0, b), (xa, y0, a), (xa, y1, a), (xb, y1, b)]
        s.quad(name, corners if side > 0 else corners[::-1], paint)


def chamfer_panel(s, name, side, z0, z1, from_share, to_share, paint):
    """A panel on the upper chamfer between flank (0) and deck (1)."""
    def at(z, share):
        row = section_at(z)
        hx, high, top, tx = row[1], row[4], row[5], row[7]
        return (side * (hx + (tx - hx) * share + 0.05), high + (top - high) * share + 0.08, z)

    for a, b in zip(breaks(z0, z1), breaks(z0, z1)[1:]):
        corners = [at(b, from_share), at(a, from_share), at(a, to_share), at(b, to_share)]
        s.quad(name, corners if side > 0 else corners[::-1], paint)


# --------------------------------------------------------------------------- hull
def hull(s, detail, fine):
    main = octagon_loft(s, "Hull", HULL, "hull")
    common.carve_gate(s, LAYOUT, main)
    for side in (-1, 1):
        flank_strip(s, "FlankStripe", side, -61.0, 52.0, -4.4, -3.0, "accent")
        chamfer_panel(s, "Panel", side, -16.0, 8.0, 0.12, 0.8, "second")
        chamfer_panel(s, "Panel", side, 14.0, 40.0, 0.12, 0.8, "second")
        if not fine:
            continue
        # One narrow band of light slits; on +X the wing covers the middle.
        spans = [(-57.0, -51.0), (-47.0, -41.0)] + ([(-11.0, -5.0), (-1.0, 5.0)] if side < 0 else [])
        for z0, z1 in spans + [(14.0, 19.0), (30.0, 35.0)]:
            flank_strip(s, "Slit", side, z0, z1, 1.6, 2.7, "window")
    ahead = (0, 0, -1)
    front = FACE + 0.48
    # Sensor strip on the chin and the brow, seen around the gate frame.
    common.decal(s, "ChinPlate", (0.0, -11.6, front), (50.0, 2.2, 0.0), ahead, "dark")
    if not fine:
        return
    for x in (-18.0, -6.0, 6.0, 18.0):
        common.decal(s, "ChinSlit", (x, -11.6, front - 0.03), (6.0, 0.7, 0.0), ahead, "window")
    for x in (-24.0, 24.0):
        common.decal(s, "BrowSlit", (x, 11.4, front), (12.0, 0.8, 0.0), ahead, "window")
    # Deck plate ahead of the dish.
    deck = lambda z: section_at(z)[5] + 0.08
    for z0, z1 in ((-55.0, -46.0), (-46.0, -40.0)):
        s.quad("BrowPlate", [(16.0, deck(z1), z1), (16.0, deck(z0), z0), (-16.0, deck(z0), z0),
                             (-16.0, deck(z1), z1)], "second")
    if not detail:
        return
    for side in (-1, 1):
        for z in (-12.0, -4.0, 4.0):
            chamfer_panel(s, "Vent", side, z, z + 3.0, 0.3, 0.6, "dark")
        for x in (9.0, 17.0, 25.0):
            s.box("RoofPod", (side * x, deck(-57.0) + 0.5, -57.0), (4.0, 1.2, 3.0), "second")


# --------------------------------------------------------------------------- dish
def on_dish(radius, phi, lift=0.0):
    """Point of the paraboloid, `lift` along the opening axis."""
    across, along = radius * math.cos(phi), radius * math.sin(phi)
    height = DEPTH * (radius / RADIUS) ** 2 + lift
    return tuple(VERTEX[i] + (across if i == 0 else 0.0) + UP[i] * along + AXIS[i] * height for i in range(3))


def rim_point(radius, phi):
    """Point of the plane of the rim."""
    across, along = radius * math.cos(phi), radius * math.sin(phi)
    return tuple(VERTEX[i] + (across if i == 0 else 0.0) + UP[i] * along + AXIS[i] * DEPTH for i in range(3))


def dish(s, detail, fine):
    sectors = 24 if detail else 16 if fine else 10
    radii = (5.0, 14.0, 23.0, 31.0, RADIUS) if detail else (5.0, 19.0, 30.0, RADIUS) if fine \
        else (5.0, 24.0, RADIUS)
    step = 2.0 * math.pi / sectors
    outer = RADIUS + LIP
    flare = outer + 5.0
    base = lambda phi: (flare * math.cos(phi), 8.0, DISH_Z + flare * math.sin(phi))
    for i in range(sectors):
        a, b = i * step, (i + 1) * step
        for ring, (r0, r1) in enumerate(zip(radii, radii[1:])):
            paint = "second" if ring == 1 else "hull"
            if r1 == RADIUS and i % max(sectors // 4, 1) == 1:
                paint = "accent"
            s.quad("DishFace", [on_dish(r0, a), on_dish(r0, b), on_dish(r1, b), on_dish(r1, a)], paint)
        # The collar that sinks the bowl into the hull, and its accent lip.
        s.quad("Collar", [base(b), base(a), rim_point(outer, a), rim_point(outer, b)], "second")
        s.quad("DishLip", [rim_point(outer, a), rim_point(RADIUS, a), rim_point(RADIUS, b),
                           rim_point(outer, b)], "accent")
    s.between("DishFloor", on_dish(0.0, 0.0, -1.0), on_dish(0.0, 0.0, 1.2), 5.8, "dark")
    if fine:
        # Eight buttresses on the collar and four warm slits towards the stern.
        for k in range(8):
            phi = k * math.pi / 4.0
            low, high = base(phi), rim_point(outer, phi)
            s.between("CollarRib", low, high, 1.3, "hull")

        def wall(index, along, share):
            """Point on one flat face of the collar, a little outwards."""
            ends = []
            for phi in (index * step, (index + 1) * step):
                low, high = base(phi), rim_point(outer, phi)
                ends.append([p + (q - p) * share for p, q in zip(low, high)])
            x, y, z = [p + (q - p) * along for p, q in zip(*ends)]
            middle = (index + 0.5) * step
            return (x + 0.15 * math.cos(middle), y, z + 0.15 * math.sin(middle))

        for target in (25.0, 65.0, 115.0, 155.0):
            i = int(math.radians(target) / step)
            s.quad("CollarSlit", [wall(i, 0.8, 0.6), wall(i, 0.2, 0.6), wall(i, 0.2, 0.68), wall(i, 0.8, 0.68)],
                   "window")
    # Feed pod at the focus on four struts.
    for k in range(4):
        phi = math.pi / 4.0 + k * math.pi / 2.0
        s.between("FeedStrut", rim_point(RADIUS - 0.5, phi), FEED, 0.8 if fine else 1.0, "second")
    s.cyl("FeedPod", FEED, 3.4, 4.0, "second", axis="Y", segments=10)
    s.cyl("FeedBand", FEED, 3.7, 1.2, "accent", axis="Y", segments=10)
    s.cyl("FeedEye", (FEED[0], FEED[1] - 2.6, FEED[2]), 2.0, 1.2, "engine", axis="Y", segments=8)
    if fine:
        s.between("FeedSpike", on_dish(0.0, 0.0, 0.0), on_dish(0.0, 0.0, 9.0), 0.8, "second")
        s.cyl("FeedSpikeTip", on_dish(0.0, 0.0, 9.6), 1.4, 1.4, "engine", axis="Y", segments=8)


# ----------------------------------------------------------------------- modules
def side_labs(s, detail, fine):
    """Two lab drums, half sunk into the shoulders beside the dish."""
    for side in (-1.0, 1.0):
        x = side * 46.0
        s.cyl("Lab", (x, 10.5, -32.0), 5.8, 22.0, "hull", axis="Z", segments=10)
        for z in (-43.0, -21.0):
            s.cyl("LabCap", (x, 10.5, z), 6.0, 2.0, "accent", axis="Z", segments=10)
        if fine:
            for z in (-38.0, -32.0, -26.0):
                s.box("LabSlit", (x + side * 5.7, 11.0, z), (0.5, 0.9, 3.6), "window")
        if detail:
            s.between("LabAerial", (x, 15.5, -23.0), (x + side * 3.0, 25.0, -23.0), 0.3)


def sample_lock(s, detail, fine):
    octagon_loft(s, "Lock", LOCK, "second")
    aft = (0, 0, 1)
    common.decal(s, "LockBrow", (0.0, -13.6, 20.03), (54.0, 1.2, 0.0), aft, "accent")
    common.decal(s, "LockSill", (0.0, -30.0, 20.03), (52.0, 1.0, 0.0), aft, "accent")
    if not fine:
        return
    for side in (-1, 1):
        for z in (7.0, 18.0):
            common.decal(s, "LockSlit", (side * 32.04, -17.5, z), (0.0, 0.8, 2.6), (side, 0, 0), "window")
    if detail:
        for x in (-15.0, 0.0, 15.0):
            common.decal(s, "LockLamp", (x, -13.6, 20.06), (3.0, 0.6, 0.0), aft, "engine")


def spindle(s, detail, fine):
    z = SPINDLE_Z
    top = -16.0
    s.cyl("Spindle", (0.0, (top + KEEL_Y) / 2.0, z), 10.0, top - KEEL_Y, "second", axis="Y", segments=8)
    s.cyl("SpindleRoot", (0.0, -20.5, z), 13.0, 5.0, "hull", axis="Y", segments=8, radius_top=14.0)
    s.cyl("Observatory", (0.0, -42.0, z), 11.6, 4.0, "canopy", axis="Y", segments=8)
    for y, paint in ((-27.0, "accent"), (-55.0, "accent")):
        s.cyl("SpindleBand", (0.0, y, z), 10.9, 1.8, paint, axis="Y", segments=8)
    s.cyl("KeelCap", (0.0, KEEL_Y - 1.0, z), 7.0, 2.0, "dark", axis="Y", segments=8)
    s.cyl("KeelGlow", (0.0, KEEL_Y - 0.5, z), 8.6, 0.8, "engine", axis="Y", segments=8)
    if fine:
        for x in (-5.0, 5.0):
            s.between("KeelAntenna", (x, KEEL_Y - 1.0, z), (x * 2.4, KEEL_Y - 17.0, z), 0.4)


def lab_ring(s, detail, fine, index, y, radius, tube):
    """A ring of laboratory segments on four spokes around the spindle."""
    count = 16 if fine else 8
    step = 2.0 * math.pi / count
    half = tube * 0.55
    profile = ((-tube * 0.9, -half), (-half, -tube * 0.8), (half, -tube * 0.8), (tube * 0.9, -half),
               (tube * 0.9, half), (half, tube * 0.8), (-half, tube * 0.8), (-tube * 0.9, half))
    if not fine:
        profile = ((-tube * 0.9, -tube * 0.8), (tube * 0.9, -tube * 0.8), (tube * 0.9, tube * 0.8),
                   (-tube * 0.9, tube * 0.8))

    def point(angle, reach, dy=0.0):
        return (math.cos(angle) * reach, y + dy, SPINDLE_Z + math.sin(angle) * reach)

    for paint in ("hull", "accent"):
        vertices, faces = [], []
        for i in range(count):
            if (paint == "accent") != (i % (count // 4) == 0):
                continue
            first = len(vertices)
            for angle in (i * step, (i + 1) * step):
                vertices += [point(angle, radius + dr, dy) for dr, dy in profile]
            n = len(profile)
            faces += [(first + k, first + (k + 1) % n, first + n + (k + 1) % n, first + n + k) for k in range(n)]
        s.mesh("Ring", vertices, faces, paint)
    for i in range(count):
        middle = (i + 0.5) * step
        reach = (radius + tube * 0.9) * math.cos(step / 2.0)
        if fine and i % (count // 4):
            # A short light slit on the outside of the segment.
            turn = step * 0.22
            ends = [point(middle + d, (reach + 0.08) / math.cos(d)) for d in (turn, -turn)]
            s.quad("RingSlit", [(ends[0][0], y - 0.5, ends[0][2]), (ends[1][0], y - 0.5, ends[1][2]),
                                (ends[1][0], y + 0.5, ends[1][2]), (ends[0][0], y + 0.5, ends[0][2])], "window")
        if detail:
            angle = i * step
            s.between("RingJoint", point(angle, radius, -tube * 0.95), point(angle, radius, tube * 0.95),
                      tube * 0.55, "dark")
    for k in range(4):
        angle = math.pi / 4.0 + k * math.pi / 2.0
        s.between("Spoke", point(angle, 8.0), point(angle, radius - 0.5), 1.4 - 0.3 * index, "second")


def launch_ramp(s, detail, fine):
    """Twin rails from the keel to the stern with probes ready to go."""
    start, end = (-57.0, -2.0), (-48.0, 62.0)
    at = lambda z: start[0] + (end[0] - start[0]) * (z - start[1]) / (end[1] - start[1])
    for x in (-4.0, 4.0):
        s.between("Rail", (x, start[0], start[1]), (x, end[0], end[1]), 1.1, "second")
    for i in range(8 if fine else 3):
        z = 12.0 + i * (6.8 if fine else 22.0)
        s.box("Tie", (0.0, at(z) - 0.5, z), (10.6, 0.8, 1.8), "warn" if i % 2 == 0 else "dark")
    s.box("Catapult", (0.0, at(3.0) + 0.4, 3.0), (10.0, 5.0, 8.0), "dark")
    s.between("RampStay", (0.0, -30.0, 16.0), (0.0, at(44.0) - 0.8, 44.0), 0.8, "dark")
    for z in (34.0, 52.0):
        s.between("ProbeBody", (0.0, at(z - 6.0) + 2.4, z - 6.0), (0.0, at(z + 4.0) + 2.4, z + 4.0), 1.8, "hull")
        s.between("ProbeNose", (0.0, at(z + 4.0) + 2.4, z + 4.0), (0.0, at(z + 7.0) + 2.4, z + 7.0), 1.0, "accent")
        s.box("ProbeJet", (0.0, at(z - 7.0) + 2.4, z - 6.6), (1.8, 1.8, 1.2), "engine")
        if fine:
            s.box("ProbeFins", (0.0, at(z - 4.0) + 2.4, z - 4.0), (6.4, 0.4, 2.4), "accent")
    for x in (-4.0, 4.0):
        s.box("RampLamp", (x, end[0] + 0.4, end[1]), (1.3, 1.3, 1.3), "engine")


def sensor_boom(s, detail, fine):
    """Lattice to -X with two instrument pods and a head with a small dish."""
    x0, x1, z = -50.0, HEAD_X + 7.0, BOOM_Z
    s.cyl("BoomMount", (x0 - 1.5, 0.0, z), 4.2, 5.0, "dark", axis="X", segments=8)
    for dy in (-1.4, 1.4):
        s.between("BoomChord", (x0, dy, z), (x1, dy, z), 0.7, "second")
    bays = 14 if detail else 8 if fine else 3
    step = (x1 - x0) / bays
    for i in range(bays + 1):
        x = x0 + i * step
        s.between("BoomPost", (x, -1.4, z), (x, 1.4, z), 0.45, "dark")
        if fine and i < bays:
            sign = 1.0 if i % 2 == 0 else -1.0
            s.between("BoomBrace", (x, -sign * 1.4, z), (x + step, sign * 1.4, z), 0.35, "dark")
    for x, paint in zip(PODS, ("accent", "second")):
        s.cyl("SensorPod", (x, 0.0, z), 3.2, 7.0, paint, axis="X", segments=8)
        s.cyl("PodLens", (x, 0.0, z - 3.4), 1.6, 1.0, "canopy", segments=8)
        if fine:
            s.between("PodAerial", (x, 2.0, z), (x, 13.0, z), 0.3)
    s.loft("SensorHead", [(z - 7.0, 5.0, -3.5, 3.5, 1.5, HEAD_X), (z - 5.0, 7.0, -5.0, 5.0, 2.0, HEAD_X),
                          (z + 7.0, 7.0, -5.0, 5.0, 2.0, HEAD_X)], "hull")
    for side in (-1, 1):
        common.decal(s, "SensorBand", (HEAD_X + side * 7.04, 0.0, z + 1.0), (0.0, 1.4, 11.0), (side, 0, 0),
                     "accent")
    s.cyl("SensorDish", (HEAD_X, 0.0, z - 8.4), 6.0, 3.0, "second", segments=10, radius_top=2.6)
    s.cyl("SensorEye", (HEAD_X, 0.0, z - 10.1), 1.8, 0.6, "engine", segments=8)
    if fine:
        for dy in (-1, 1):
            s.between("Whip", (HEAD_X - 3.0, dy * 3.0, z + 6.0), (HEAD_X - 12.0, dy * 15.0, z + 14.0), 0.35)
