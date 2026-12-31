"""Ausstatter (station role 22): weapon and module dealer for classes S and M.

An armoured workshop: a hammerhead bow with the Schlund, narrowing to a waist
that carries open weapon racks on both flanks.  On its spine a great twin cannon
points out past the bow between two missiles standing in their silos, with a missile
pod and a beam emitter bedded into the roof behind them; ammunition drums lie
half sunk in the keel.  Compact tractor emitters on the shoulders above the
racks lift the weapons onto the ships docked at the two Fluegelkais.  At the
stern the small freight fork (six cells) has a module crane above it.
"""
from stations import common

ACCENT = "#D94B4B"

GATE_FACE = -70.0
QUAY_Z = -10.0
STERN_Z = 36.0                         # the hull ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall
TERMINAL_Y = -12.0

# (z, half width, bottom, top, chamfer) of the hull, bow to stern.
HULL = (
    (GATE_FACE + 0.6, 52.5, -15.0, 17.0, 5.5),
    (-56.0, 52.5, -24.0, 26.0, 10.0),
    (-40.0, 52.5, -30.0, 30.0, 12.0),
    (QUAY_Z, 52.5, -32.0, 30.0, 12.0),
    (-4.0, 45.0, -32.0, 30.0, 12.0),   # the waist: room for the racks
    (24.0, 45.0, -32.0, 30.0, 12.0),
    (STERN_Z, 42.0, -32.0, 24.0, 9.0),
)

# The wings keep their length of 210.
QUAYS = [{"x0": side * 52.5, "x1": side * 262.5, "y": 0.0, "z": QUAY_Z} for side in (1.0, -1.0)]

# Tractor emitters on the roofs of the racks, where the upper deck of the waist
# looks out over the berths.
TRACTOR_Z = (3.0, 20.0)
TRACTOR_Y = 21.0
TRACTOR_X = 51.85                      # face of the emitter head
ROOT_FRONT = -44.5                     # front of the quay root: where the wing begins
SILO_X = 33.0
# Here the streamlining starts to narrow the stern (common.streamline): long
# parts need a cross section, else they cut away under what sits on them.
NARROW_Z = -6.0


def section(z):
    """(half width, bottom, top, chamfer) of the hull at `z`."""
    if z <= HULL[0][0]:
        return HULL[0][1:]
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3, 4))
    return HULL[-1][1:]


def hull_slab(z0, z1, floor=None):
    """Three nested hit boxes that follow the octagon between `z0` and `z1`; with
    `floor` they leave the gate block free."""
    hx, low, high, chamfer = section((z0 + z1) / 2.0)
    boxes = []
    for inset, rise in ((0.0, 0.8), (0.5, 0.4), (0.9, 0.0)):
        half = round(hx - inset * chamfer, 1)
        y0, y1 = round(low + rise * chamfer, 1), round(high - rise * chamfer, 1)
        if floor is None:
            boxes.append(((-half, y0, z0), (half, y1, z1)))
            continue
        if y1 > floor:
            boxes.append(((-half, floor, z0), (half, y1, z1)))
        if y0 < -floor:
            boxes.append(((-half, y0, z0), (half, -floor, z1)))
    if floor is not None:
        boxes += [((-round(hx, 1), -floor, z0), (-common.DESIGN_HALF, floor, z1)),
                  ((common.DESIGN_HALF, -floor, z0), (round(hx, 1), floor, z1))]
    return boxes


def split(boxes, axis, cuts):
    """The boxes cut at the values `cuts` of `axis`: streamlined, a box is the
    bounds of its moved corners, so shorter and lower boxes stay closer to the hull."""
    for cut in cuts:
        pieces = []
        for low, high in boxes:
            if low[axis] < cut < high[axis]:
                pieces.append((low, tuple(cut if i == axis else v for i, v in enumerate(high))))
                pieces.append((tuple(cut if i == axis else v for i, v in enumerate(low)), high))
            else:
                pieces.append((low, high))
        boxes = pieces
    return boxes


def mirrored(low, high):
    """The box and its mirror image across x = 0."""
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


HIT_BOXES = (
    # Bow: cut in height under and over the emitters beside the gate.
    split(hull_slab(GATE_FACE + 0.6, -63.0, common.DESIGN_RISE), 1, (-12.0, 13.8))
    + hull_slab(-63.0, -56.0, common.DESIGN_RISE)
    + hull_slab(-56.0, -40.0, common.DESIGN_RISE)
    + hull_slab(-40.0, -26.0, common.DESIGN_RISE)
    + hull_slab(-26.0, QUAY_Z)
    + hull_slab(QUAY_Z, -4.0)
    # Short, upper and lower half apart: emitters and guns sit on roof and belly.
    + split(hull_slab(-4.0, 1.2) + hull_slab(1.2, 12.0) + hull_slab(12.0, 24.0), 1, (0.0,))
    + hull_slab(24.0, STERN_Z)
    + [
        # Ridge on the spine.
        *split([((-19.0, 30.0, -40.0), (19.0, 40.0, 20.0))], 2, (-22.0, -6.0, 8.0)),
        ((-14.0, 30.0, -50.0), (14.0, 36.0, -40.0)),
        ((-15.0, 30.0, 20.0), (15.0, 36.0, 28.0)),
        # Great cannon: breech and barrels.
        ((-11.5, 40.0, -48.0), (11.5, 49.0, -9.0)),
        ((-8.3, 39.8, -98.5), (8.3, 46.2, -48.0)),
        # Keel magazine.
        ((-12.0, -44.0, -24.0), (12.0, -32.0, 18.0)),
        # Module crane over the freight fork.
        ((-2.6, 15.5, STERN_Z), (2.6, 21.0, 84.0)),
        ((-5.0, 9.0, 68.0), (5.0, 15.5, 80.0)),
    ]
    # Display models on the roof: missile pod and beam emitter.
    + mirrored((23.5, 30.0, 5.0), (32.5, 36.0, 24.5))
    # Missile silos, ammunition drums, racks, quay roots.
    + mirrored((SILO_X - 5.5, 29.0, -47.5), (SILO_X + 5.5, 44.0, -36.5))
    + mirrored((SILO_X - 2.5, 44.0, -44.5), (SILO_X + 2.5, 54.0, -39.5))
    + mirrored((11.5, -39.5, -28.0), (26.5, -32.0, 12.0))
    + mirrored((45.0, -16.0, -3.6), (52.45, 18.0, 27.6))
    + mirrored((52.5, -5.0, ROOT_FRONT), (58.1, 5.0, QUAY_Z - 0.6))
    # Tractor emitters, cut just ahead of the lens in the head.
    + [box for z in TRACTOR_Z
       for box in split(mirrored((39.0, 18.0, z - 4.0), (TRACTOR_X - 0.3, 24.2, z + 4.0)), 2, (z - 0.5,))]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {
        "at": (0.0, TERMINAL_Y, FACE_Z), "field": "small", "emitters": 2,
        "cells": common.cell_grid(0.0, TERMINAL_Y, 3, 2, "comb"),
    },
    # Half of the guns above, half below; the heavy ones at the poles.
    "turrets": [
        ("M", 0.0, 40.3, 12.0), ("M", 0.0, -44.3, -12.0),
        common.quay_turret(QUAYS[0]), common.quay_turret(QUAYS[1]),
        ("S", 28.8, -32.3, 14.0), ("S", -28.8, -32.3, 14.0),
    ],
    "projectors": (
        # Bow, above and below the gate.
        [(sx * 40.0, y, GATE_FACE + 0.4, (0, 0, -1)) for sx in (1, -1) for y in (14.2, -12.4)]
        # Roof, belly and the flanks of the bow.
        + [(sx * 30.4, 30.2, 2.0, (0, 1, 0)) for sx in (1, -1)]
        + [(sx * 33.0, -32.2, -22.0, (0, -1, 0)) for sx in (1, -1)]
        + [(sx * 52.7, y, -24.0, (sx, 0, 0)) for sx in (1, -1) for y in (11.0, -14.0)]
        # Over the quays, in the heads of the tractor emitters.
        + [(sx * TRACTOR_X, TRACTOR_Y, z, (sx, 0, 0)) for sx in (1, -1) for z in TRACTOR_Z]
        # Quay tips.
        + [(q["x1"] + common.quay_sign(q) * 0.2, q["y"], QUAY_Z - 7.0, (int(common.quay_sign(q)), 0, 0))
           for q in QUAYS]
        # Stern face and the ends of the fork booms, looking astern.
        + [(sx * 30.0, 13.0, STERN_Z + 0.2, (0, 0, 1)) for sx in (1, -1)]
        + [(sx * 33.75, TERMINAL_Y, FACE_Z + 40.2, (0, 0, 1)) for sx in (1, -1)]
    ),
    "hull": HIT_BOXES,
}


def build(s):
    s.paint["hull"] = "#8E959B"
    s.paint["second"] = "#4A535E"
    common.assemble(s, LAYOUT, body)


def body(s):
    _hull(s)
    _bow(s)
    _flanks(s)
    _ridge(s)
    _turret_seat(s)
    _cannon(s)
    _roof_models(s)
    _keel(s)
    _stern(s)
    _crane(s)
    for side in (-1.0, 1.0):
        _silo(s, side)
        _racks(s, side)
        _quay_root(s, side)
        for z in TRACTOR_Z:
            _tractor(s, side, z)


# ---------------------------------------------------------------------- helpers
def _face(s, name, corners, out, paint):
    """A quad that is visible from the side the vector `out` points to."""
    a, b, c = corners[0], corners[1], corners[2]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def _box(s, name, low, high, paint):
    return s.box(name, tuple((a + b) / 2 for a, b in zip(low, high)), tuple(b - a for a, b in zip(low, high)), paint)


def _flank(side):
    """t runs from the bottom to the top of the upright side."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        return (side * (hx + lift), low + c + (high - low - 2.0 * c) * t, z)
    return at, (side, 0.0, 0.0)


def _deck(up):
    """Roof (up=1) or belly (up=-1); t runs from -X to +X."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        return ((hx - c) * (2.0 * t - 1.0), (high + lift) if up > 0 else (low - lift), z)
    return at, (0.0, up, 0.0)


def _slope(side, up):
    """A sloping side; t runs from the flank to the roof or belly."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        y = high - c + c * t if up > 0 else low + c - c * t
        return (side * (hx - c * t + lift * 0.7), y + up * lift * 0.7, z)
    return at, (side, up, 0.0)


def _patch(s, name, surface, z0, z1, t0, t1, paint, lift=0.05):
    """A strip lying on a surface of the hull, split where the hull bends."""
    at, out = surface
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for a, b in zip(cuts, cuts[1:]):
        _face(s, name, [at(a, t0, lift), at(b, t0, lift), at(b, t1, lift), at(a, t1, lift)], out, paint)


def _slits(s, surface, z0, z1, t0, t1, length, gap, lift=0.08):
    """A broken band of warm light."""
    z = z0
    while z + length <= z1 + 0.01:
        _patch(s, "Slit", surface, z, z + length, t0, t1, "window", lift)
        z += length + gap


# ----------------------------------------------------------------------- hull
def _hull(s):
    hull = s.loft("Hall", [(z, hx, low, high, c) for z, hx, low, high, c in HULL], "hull")
    common.carve_gate(s, LAYOUT, hull)


def _bow(s):
    """Accent brow, the sign with the crossed barrels and the light slits."""
    front, ahead = GATE_FACE + 0.56, (0, 0, -1)
    # Armoured rim along the sloping brow and chin.
    for side in (-1.0, 1.0):
        for up in (-1.0, 1.0):
            # Beside the accent edge, not under it: leaning, the quads twist and
            # two layers would cut through each other.
            for t0, t1 in ((0.08, 0.4), (0.6, 0.92)):
                _patch(s, "BowChamfer", _slope(side, up), GATE_FACE + 0.6, -40.0, t0, t1, "second")
            _patch(s, "BowEdge", _slope(side, up), GATE_FACE + 0.6, -40.0, 0.4, 0.6, "accent", 0.1)
    _patch(s, "Brow", _deck(1.0), GATE_FACE + 0.6, -56.0, 0.28, 0.72, "dark")
    _patch(s, "BrowStripe", _deck(1.0), GATE_FACE + 2.0, -56.0, 0.16, 0.24, "accent")
    _patch(s, "BrowStripe", _deck(1.0), GATE_FACE + 2.0, -56.0, 0.76, 0.84, "accent")
    _patch(s, "Chin", _deck(-1.0), GATE_FACE + 0.6, -40.0, 0.3, 0.7, "dark")
    for t in (0.14, 0.8):
        _patch(s, "ChinSide", _deck(-1.0), GATE_FACE + 2.0, -40.0, t, t + 0.06, "accent")
    if s.lod != "LOD2":
        for t in (0.25, 0.73):
            _slits(s, _deck(-1.0), -54.0, -16.0, t, t + 0.02, 7.0, 5.0)
    # The sign: two crossed gun barrels over the gate.
    common.decal(s, "Sign", (0.0, 15.0, front), (24.0, 4.0, 0.0), ahead, "dark")
    for side in (-1, 1):
        common.decal(s, "SignEdge", (side * 13.0, 15.0, front - 0.02), (1.4, 4.0, 0.0), ahead, "accent")
        if s.lod == "LOD2":
            common.decal(s, "SignMark", (side * 5.0, 15.0, front - 0.02), (6.0, 2.0, 0.0), ahead, "warn")
        else:
            s.between("SignBarrel", (-8.5, 15.0 - side * 1.2, front - 0.35), (8.5, 15.0 + side * 1.2, front - 0.35),
                      0.55, "warn")
            _box(s, "SignBreech", (-side * 8.8 - 1.7, 13.1, front - 1.0), (-side * 8.8 + 1.7, 14.9, front), "accent")
            _box(s, "SignMuzzle", (side * 8.3 - 0.7, 15.4, front - 1.0), (side * 8.3 + 0.7, 16.9, front), "second")
        for x0 in (17.0, 24.0):
            common.decal(s, "BowSlit", (side * (x0 + 2.5), 13.4, front), (5.0, 0.8, 0.0), ahead, "window")
            common.decal(s, "BowSlit", (side * (x0 + 2.5), -12.4, front), (5.0, 0.8, 0.0), ahead, "window")
        common.decal(s, "ChinStripe", (side * 8.0, -12.4, front), (11.0, 2.2, 0.0), ahead, "accent")


def _flanks(s):
    """Bands of light and accent along the hammerhead, plates and vents."""
    for side in (-1.0, 1.0):
        flank = _flank(side)
        _patch(s, "FlankBand", flank, -66.0, -13.0, 0.66, 0.82, "accent")
        if s.lod == "LOD2":
            _patch(s, "FlankLight", flank, -60.0, -16.0, 0.55, 0.59, "window")
        else:
            _slits(s, flank, -62.0, -30.0, 0.54, 0.59, 6.0, 4.0)
            _patch(s, "FlankPlate", flank, -62.0, -30.0, 0.08, 0.34, "second")
        for up in (-1.0, 1.0):
            _patch(s, "Shoulder", _slope(side, up), -38.0, -12.0, 0.15, 0.85, "second")
        _patch(s, "WaistStripe", _slope(side, 1.0), -2.0, 24.0, 0.35, 0.65, "accent")
        if s.lod != "LOD2":
            _slits(s, _slope(side, -1.0), -2.0, 24.0, 0.46, 0.54, 5.0, 4.0)
        # Roof hatches and the lift plate beside the ridge.
        x0, x1 = sorted((side * 0.64, side * 0.88))
        t0, t1 = 0.5 + x0 / 2.0, 0.5 + x1 / 2.0
        _patch(s, "RoofPlate", _deck(1.0), -30.0, -10.0, t0, t1, "second")
        _patch(s, "RoofPlate", _deck(1.0), 8.0, 22.0, t0, t1, "second")
        if s.lod == "LOD0":
            for z in (-27.0, -20.0, -13.0):
                _patch(s, "RoofBar", _deck(1.0), z, z + 1.2, t0 + 0.01, t1 - 0.01, "dark", 0.09)
            for z in (-58.0, -52.0, -46.0, -36.0):
                _patch(s, "Seam", flank, z, z + 0.4, 0.05, 0.5, "dark", 0.09)


def _ridge(s):
    """The workshop ridge on the spine, with a clerestory of light."""
    s.loft("Ridge", [(-52.0, 12.0, 24.0, 33.0, 3.0), (-40.0, 19.0, 24.0, 40.0, 3.5),
                     (NARROW_Z, 19.0, 24.0, 40.0, 3.5), (20.0, 19.0, 24.0, 40.0, 3.5),
                     (31.0, 12.0, 21.0, 32.0, 3.0)], "second")
    for side in (-1, 1):
        if s.lod == "LOD2":
            common.decal(s, "Clerestory", (side * 19.03, 33.5, -10.0), (0.0, 1.4, 54.0), (side, 0, 0), "window")
        else:
            for z in (-32.0, -20.0, -8.0, 4.0, 14.0):
                common.decal(s, "Clerestory", (side * 19.03, 33.5, z), (0.0, 1.4, 7.0), (side, 0, 0), "window")
        for z0, z1 in ((-39.0, NARROW_Z), (NARROW_Z, 19.0)):
            common.decal(s, "RidgeStripe", (side * 14.0, 40.02, (z0 + z1) / 2), (2.4, 0.0, z1 - z0), (0, 1, 0),
                         "accent")


def _turret_seat(s):
    """A level plinth under the dorsal turret: the ridge drops away aft."""
    _, x, y, z = LAYOUT["turrets"][0]
    place = common.point_map(LAYOUT)
    seat = place((x, y, z))[1] - 0.3   # underside of the socket pad, final
    sections = []
    for at in (z - 6.5, z, z + 6.5):
        low, high = 37.0, 60.0         # design height which ends up at `seat`
        for _ in range(30):
            mid = (low + high) / 2.0
            low, high = (mid, high) if place((x, mid, at))[1] < seat else (low, mid)
        sections.append((at, 6.5, 36.0, low, 1.0))
    s.loft("TurretSeat", sections, "dark")


def _cannon(s):
    """The landmark: a twin heavy cannon half sunk in the ridge."""
    s.loft("Breech", [(-52.0, 7.5, 37.0, 46.0, 2.5), (-44.0, 11.5, 36.0, 49.0, 3.5),
                      (-20.0, 11.5, 36.0, 49.0, 3.5), (-9.0, 7.5, 36.0, 44.0, 2.5)], "accent")
    for x in (-5.0, 5.0):
        if s.lod == "LOD2":
            _box(s, "Barrel", (x - 2.2, 41.0, -92.0), (x + 2.2, 45.0, -50.0), "hull")
            _box(s, "Muzzle", (x - 3.0, 40.2, -98.5), (x + 3.0, 45.8, -92.0), "dark")
            continue
        s.cyl("Barrel", (x, 43.0, -70.0), 2.2, 48.0, "hull", axis="Z", segments=10)
        s.cyl("Muzzle", (x, 43.0, -95.0), 3.2, 7.0, "dark", axis="Z", segments=10)
        s.cyl("Sleeve", (x, 43.0, -55.0), 3.0, 8.0, "second", axis="Z", segments=10)
        if s.lod == "LOD0":
            for z in (-84.0, -74.0):
                s.cyl("BarrelRing", (x, 43.0, z), 2.6, 1.6, "second", axis="Z", segments=10)
            s.cyl("Bore", (x, 43.0, -98.6), 1.6, 0.3, "engine", axis="Z", segments=8)
    if s.lod == "LOD2":
        return
    _box(s, "Brace", (-6.0, 42.0, -66.0), (6.0, 44.0, -63.0), "dark")
    _box(s, "BreechCap", (-6.0, 49.0, -40.0), (6.0, 50.0, -22.0), "second")
    _box(s, "Optic", (7.0, 46.5, -48.0), (10.5, 49.5, -40.0), "dark")
    common.decal(s, "OpticLens", (8.75, 48.0, -48.02), (2.2, 1.8, 0.0), (0, 0, -1), "engine")
    for side in (-1, 1):
        common.decal(s, "BreechStripe", (side * 11.52, 42.5, -32.0), (0.0, 1.2, 20.0), (side, 0, 0), "warn")


def _roof_models(s):
    """Display models bedded into the roof: missile pod left, beam emitter right."""
    _box(s, "MissilePod", (-32.0, 27.0, 9.0), (-24.0, 35.5, 24.0), "hull")
    _box(s, "PodBand", (-32.3, 27.0, 14.0), (-23.7, 35.8, 18.0), "accent")
    s.cyl("BeamBody", (28.0, 30.5, 17.0), 4.4, 14.0, "hull", axis="Z", segments=10)
    s.cyl("BeamBand", (28.0, 30.5, 18.0), 4.7, 3.6, "accent", axis="Z", segments=10)
    s.cyl("BeamTip", (28.0, 30.5, 8.0), 1.7, 5.0, "second", axis="Z", segments=8)
    common.decal(s, "BeamLens", (28.0, 30.5, 5.48), (2.4, 2.4, 0.0), (0, 0, -1), "engine")
    if s.lod == "LOD2":
        return
    for x in (-30.0, -26.0):
        for y in (31.5, 34.0):
            common.decal(s, "Warhead", (x, y, 8.98), (2.4, 1.6, 0.0), (0, 0, -1), "warn")


def _silo(s, side):
    """A missile standing in its silo, half of it inside the hull."""
    x, z = side * SILO_X, -42.0
    s.cyl("SiloCollar", (x, 30.2, z), 7.4, 2.8, "dark", axis="Y", segments=10)
    s.cyl("Missile", (x, 30.0, z), 4.8, 28.0, "hull", axis="Y", segments=10)
    s.cyl("MissileNose", (x, 49.0, z), 4.8, 10.0, "accent", axis="Y", segments=10, radius_top=0.4)
    s.cyl("MissileBand", (x, 40.0, z), 5.1, 3.0, "accent", axis="Y", segments=10)
    if s.lod == "LOD2":
        return
    _box(s, "Fin", (x - 7.2, 31.5, z - 0.4), (x + 7.2, 36.0, z + 0.4), "accent")
    _box(s, "Fin", (x - 0.4, 31.4, z - 7.2), (x + 0.4, 35.9, z + 7.2), "accent")
    if s.lod == "LOD0":
        s.cyl("MissileRing", (x, 43.0, z), 5.0, 0.8, "warn", axis="Y", segments=10)


def _keel(s):
    """Magazine in the keel with two ammunition drums half sunk beside it."""
    s.loft("Magazine", [(-36.0, 8.0, -37.0, -28.0, 3.0), (-24.0, 12.0, -44.0, -28.0, 5.0),
                        (NARROW_Z, 12.0, -44.0, -28.0, 5.0), (18.0, 12.0, -44.0, -28.0, 5.0),
                        (31.0, 8.0, -37.0, -28.0, 3.0)], "second")
    for side in (-1, 1):
        x = side * 19.0
        for z0, z1 in ((-28.0, NARROW_Z), (NARROW_Z, 12.0)):
            s.cyl("Drum", (x, -32.0, (z0 + z1) / 2), 7.5, z1 - z0, "hull", axis="Z", segments=12)
        if s.lod == "LOD2":
            continue
        for z in (-22.0, -8.0, 6.0):
            s.cyl("DrumBand", (x, -32.0, z), 7.8, 2.6, "accent", axis="Z", segments=12)
        for z in (-28.6, 12.6):
            s.cyl("DrumCap", (x, -32.0, z), 4.6, 1.4, "dark", axis="Z", segments=12)
        common.decal(s, "KeelSlit", (side * 12.02, -38.0, -4.0), (0.0, 0.8, 30.0), (side, 0, 0), "window")
        if s.lod == "LOD0":
            for z in (-16.0, -12.0, -4.0, 0.0):
                s.cyl("DrumRib", (x, -32.0, z), 7.65, 0.7, "dark", axis="Z", segments=12)


def _stern(s):
    """Accent rim round the stern, louvres and light slits beside the cells."""
    s.loft("SternRim", [(31.0, 44.0, -32.6, 27.2, 10.0), (STERN_Z - 0.3, 43.0, -32.6, 25.2, 9.4)], "accent")
    aft = (0, 0, 1)
    for side in (-1, 1):
        common.decal(s, "SternPlate", (side * 30.0, -3.0, STERN_Z + 0.02), (13.0, 22.0, 0.0), aft, "second")
        if s.lod == "LOD2":
            continue
        for y in (-9.0, -5.0, -1.0, 3.0):
            common.decal(s, "Louvre", (side * 30.0, y, STERN_Z + 0.04), (10.0, 1.4, 0.0), aft, "dark")
        common.decal(s, "SternSlit", (side * 29.0, -24.0, STERN_Z + 0.02), (10.0, 0.9, 0.0), aft, "window")
        common.decal(s, "SternSlit", (side * 14.0, 8.0, STERN_Z + 0.02), (11.0, 0.9, 0.0), aft, "window")
        common.decal(s, "SternGlow", (side * 14.0, -30.0, STERN_Z + 0.02), (8.0, 1.6, 0.0), aft, "engine")


def _crane(s):
    """The module crane: lifts modules out of the containers below."""
    _box(s, "Jib", (-2.2, 16.0, STERN_Z - 1.0), (2.2, 20.0, 84.0), "second")
    _box(s, "JibStripe", (-2.4, 19.6, STERN_Z), (2.4, 20.6, 84.0), "accent")
    _box(s, "Trolley", (-4.0, 14.2, 70.0), (4.0, 16.0, 78.0), "dark")
    _box(s, "Module", (-3.2, 9.0, 70.5), (3.2, 12.6, 77.5), "accent")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        s.between("JibBrace", (side * 9.0, 22.0, STERN_Z - 0.5), (side * 1.6, 19.0, 62.0), 0.8, "dark")
        for z in (71.5, 76.5):
            s.between("Cable", (side * 2.4, 14.4, z), (side * 3.6, 11.0, z), 0.25, "dark")
            _box(s, "ModuleClaw", (side * 3.2 - 0.6, 9.4, z - 0.8), (side * 3.2 + 0.6, 12.0, z + 0.8), "warn")
    common.decal(s, "ModuleLight", (0.0, 12.62, 74.0), (2.0, 0.0, 4.0), (0, 1, 0), "engine")
    common.decal(s, "JibLamp", (0.0, 18.0, 84.02), (2.4, 2.4, 0.0), (0, 0, 1), "warn")


# ------------------------------------------------------------------- the waist
def _racks(s, side):
    """Open weapon racks on the flank of the waist."""
    def span(a, b):
        return tuple(sorted((side * a, side * b)))

    x0, x1 = span(44.8, 52.4)
    _box(s, "RackRoof", (x0, 15.8, -3.6), (x1, 18.0, 27.6), "accent")
    _box(s, "RackFloor", (x0, -16.0, -3.6), (x1, -14.2, 27.6), "second")
    for z in (-3.4, 26.2):
        _box(s, "RackPost", (x0, -14.2, z), (x1, 15.8, z + 1.2), "accent")
    common.decal(s, "RackBack", (side * 45.03, 0.8, 12.0), (0.0, 30.0, 29.0), (side, 0, 0), "dark")
    if s.lod == "LOD2":
        low, high = span(45.0, 51.0)
        for y in (-8.0, 4.0):
            _box(s, "RackGun", (low, y, 1.0), (high, y + 3.0, 23.0), "hull")
        return
    common.decal(s, "RackLamp", (side * 49.0, 15.78, 12.0), (1.2, 0.0, 27.0), (0, -1, 0), "window")
    for level, y in enumerate((-14.2, -4.2, 5.8)):
        if level:
            _box(s, "Shelf", (x0, y - 0.7, -2.2), (x1, y, 26.2), "second")
        for slot, z in enumerate((5.0, 19.0)):
            _weapon(s, (level + slot) % 3, side * 48.6, y + 2.4, z)


def _weapon(s, kind, x, y, z):
    """One weapon on a shelf, lying along the flank: cannon, missile box or beam."""
    if kind == 0:
        _box(s, "GunBreech", (x - 1.8, y - 2.2, z + 0.5), (x + 1.8, y + 1.4, z + 5.5), "accent")
        for dy in (-1.1, 0.3):
            if s.lod == "LOD0":
                s.cyl("GunBarrel", (x, y + dy, z - 2.4), 0.45, 6.0, "hull", axis="Z", segments=6)
            else:
                _box(s, "GunBarrel", (x - 0.4, y + dy - 0.4, z - 5.4), (x + 0.4, y + dy + 0.4, z + 0.6), "hull")
    elif kind == 1:
        _box(s, "MissileBox", (x - 2.2, y - 2.4, z - 4.5), (x + 2.2, y + 1.2, z + 4.5), "hull")
        side = 1 if x > 0 else -1
        for dz in (-2.6, 0.0, 2.6):
            common.decal(s, "MissileTip", (x + side * 2.22, y - 0.6, z + dz), (0.0, 1.8, 1.6), (side, 0, 0),
                         "warn")
    else:
        s.cyl("BeamBody", (x, y - 0.6, z + 1.0), 1.8, 7.0, "second", axis="Z", segments=8)
        s.cyl("BeamNeck", (x, y - 0.6, z - 3.6), 0.8, 2.4, "hull", axis="Z", segments=6)
        _box(s, "BeamLens", (x - 0.8, y - 1.4, z - 5.8), (x + 0.8, y + 0.2, z - 4.8), "engine")


# ------------------------------------------------------------- quays, tractors
def _quay_root(s, side):
    """The fairing that carries the wing out of the hammerhead."""
    back, front = QUAY_Z - 0.6, ROOT_FRONT
    inner = [(side * 49.0, -9.0, front - 2.0), (side * 49.0, 9.0, front - 2.0),
             (side * 49.0, 9.0, back), (side * 49.0, -9.0, back)]
    outer = [(side * 57.5, -4.5, front), (side * 57.5, 4.5, front),
             (side * 57.5, 4.5, back), (side * 57.5, -4.5, back)]
    middle = [sum(p[i] for p in inner + outer) / 8.0 for i in range(3)]
    sides = [outer] + [[inner[i], inner[(i + 1) % 4], outer[(i + 1) % 4], outer[i]] for i in range(4)]
    for corners in sides:
        away = [sum(p[i] for p in corners) / 4.0 - middle[i] for i in range(3)]
        _face(s, "QuayRoot", corners, away, "second")
    if s.lod == "LOD2":
        return
    x0, x1 = sorted((side * 55.0, side * 58.1))
    _box(s, "RootCollar", (x0, -5.0, front - 0.6), (x1, 5.0, back - 0.4), "accent")
    common.decal(s, "RootLamp", (side * 54.0, 0.0, back + 0.02), (2.4, 1.2, 0.0), (0, 0, 1), "engine")


def _tractor(s, side, z):
    """A compact tractor emitter bedded into the shoulder of the waist, its foot
    on the roof of the racks; the lens in its head is one of the projectors."""
    def span(a, b):
        return tuple(sorted((side * a, side * b)))

    x0, x1 = span(38.0, 49.0)
    _box(s, "TractorBody", (x0, 17.6, z - 3.2), (x1, 23.4, z + 3.2), "second")
    x0, x1 = span(48.6, TRACTOR_X)
    _box(s, "TractorHead", (x0, 18.0, z - 4.0), (x1, 24.2, z + 4.0), "accent")
    if s.lod == "LOD2":
        return
    # Field coils round the neck and the glow of the feed on top of it.
    x0, x1 = span(46.2, 47.6)
    _box(s, "TractorCoil", (x0, 17.8, z - 3.7), (x1, 24.0, z + 3.7), "dark")
    common.decal(s, "TractorFeed", (side * 43.0, 23.42, z), (5.0, 0.0, 1.2), (0, 1, 0), "engine")
    if s.lod == "LOD0":
        x0, x1 = span(43.8, 45.0)
        _box(s, "TractorCoil", (x0, 17.8, z - 3.6), (x1, 23.9, z + 3.6), "dark")
        common.decal(s, "TractorMark", (side * 50.2, 24.22, z), (1.6, 0.0, 6.0), (0, 1, 0), "warn")
