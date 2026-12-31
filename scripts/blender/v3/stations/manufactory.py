"""Manufaktur (manufactory): a glass palace over a faceted hull.  A long glass
gallery with pointed arches and a transept runs along the spine, a lantern
cupola crowns the crossing and a cut jewel hangs under the keel.  Schlund in the
bow under the great arched window, the liner quay to +X and a shorter quay to
-X, and astern the small freight fork (cold, armoured and comb cells) under a
wine red canopy with a warm light strip (docs/station-design.md §11, §12)."""
import math

from stations import common

ACCENT = "#9E3D6E"

GATE_FACE = -96.0
BOW_Z = GATE_FACE + 0.6
STERN_Z = 44.0                        # the hull ends here, the cells begin
FACE_Z = STERN_Z + common.CELL_DEPTH  # open face of the cell wall
TERMINAL_Y = -20.0
QUAY_Z = 6.0
FLANK = 53.0                          # just around the gate block (51)
ROOT_END = FLANK + 10.0               # outer face of the quay root fairings

# (z, half width, y bottom, y top, chamfer) of the hull, bow to stern.  The
# loft cuts a chamfer to 0.45 of the half height; larger values here would sink
# the strips that lie on the sloping sides.
HULL = (
    (BOW_Z, 52.0, -17.0, 17.0, 7.0),
    (-80.0, FLANK, -30.0, 22.0, 10.0),
    (-48.0, FLANK, -38.0, 22.0, 11.0),
    (QUAY_Z, FLANK, -38.0, 22.0, 11.0),
    (26.0, 47.0, -39.0, 22.0, 11.0),
    (STERN_Z, 40.0, -37.0, 22.0, 10.0),
)

DECK = 22.0                           # top of the hull, floor of the gallery
NAVE = (-79.0, 36.0)                  # z range of the glass vault
NAVE_HALF = 21.0
APSE_Z = 43.8
CROSS_Z = -20.0                       # transept, cupola and jewel
TRANSEPT_END = 31.0

# Heights at which the streamlined body starts to lean back: the edges of the
# gate block and the top of its header.  The bow needs vertices there, else its
# face cuts the corner and the bow emitters hang in front of it.
CREASES = (-common.DESIGN_RISE, common.DESIGN_RISE, common.DESIGN_RISE + common.GATE_HEAD / common.FAT_Y)

# Pointed arches (x, height above the deck), from +X over the ridge to -X.
ARCH = ((NAVE_HALF, 0.0), (20.1, 9.0), (16.2, 16.5), (9.2, 21.5), (0.0, 23.5),
        (-9.2, 21.5), (-16.2, 16.5), (-20.1, 9.0), (-NAVE_HALF, 0.0))
ARCH_FAR = ((NAVE_HALF, 0.0), (17.0, 15.5), (0.0, 23.5), (-17.0, 15.5), (-NAVE_HALF, 0.0))
# (z offset from CROSS_Z, height) of the transept.
CROSS_ARCH = ((-14.0, 0.0), (-13.0, 6.5), (-8.5, 12.0), (0.0, 15.5), (8.5, 12.0), (13.0, 6.5), (14.0, 0.0))
CROSS_FAR = ((-14.0, 0.0), (-10.0, 11.0), (0.0, 15.5), (10.0, 11.0), (14.0, 0.0))

# The liner quay (+X) is the longer one.
QUAYS = [
    {"x0": FLANK, "x1": FLANK + 250.0, "y": 0.0, "z": QUAY_Z},
    {"x0": -FLANK, "x1": -FLANK - 204.0, "y": 0.0, "z": QUAY_Z},
]


def section(z):
    """(half width, y bottom, y top, chamfer) of the hull at `z`."""
    if z <= HULL[0][0]:
        return HULL[0][1:]
    for a, b in zip(HULL, HULL[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in (1, 2, 3, 4))
    return HULL[-1][1:]


def octagon_boxes(z0, z1, open_gate=False):
    """Three hit boxes that follow the octagon; with `open_gate` they leave the
    gate block free and only cover what lies above, below and beside it."""
    hx, low, high, chamfer = section((z0 + z1) / 2.0)
    mid, half = (low + high) / 2.0, (high - low) / 2.0
    boxes = []
    for x, y in ((hx, half - 0.8 * chamfer), (hx - 0.5 * chamfer, half - 0.4 * chamfer),
                 (hx - 0.9 * chamfer, half)):
        x, y0, y1 = round(x, 1), round(mid - y, 1), round(mid + y, 1)
        if not open_gate:
            boxes.append(((-x, y0, z0), (x, y1, z1)))
            continue
        if y1 > common.DESIGN_RISE:
            boxes.append(((-x, common.DESIGN_RISE, z0), (x, y1, z1)))
        if y0 < -common.DESIGN_RISE:
            boxes.append(((-x, y0, z0), (x, -common.DESIGN_RISE, z1)))
    if open_gate:
        rise, outer = common.DESIGN_RISE, round(hx, 1)
        boxes += [((-outer, -rise, z0), (-common.DESIGN_HALF, rise, z1)),
                  ((common.DESIGN_HALF, -rise, z0), (outer, rise, z1))]
    return boxes


def split_at(boxes, y):
    """The boxes cut at the height `y`.  The streamlined body leans back, so a
    tall box would reach ahead of its lower part and swallow the bow emitters."""
    out = []
    for low, high in boxes:
        if low[1] < y < high[1]:
            out += [(low, (high[0], y, high[2])), ((low[0], y, low[2]), high)]
        else:
            out.append((low, high))
    return out


def around(x, y0, y1, z0, z1):
    """A hit box mirrored about x = 0."""
    return ((-x, y0, z0), (x, y1, z1))


HIT_BOXES = (
    split_at(octagon_boxes(BOW_Z, -80.0, True), -13.2)
    + [box for z0, z1 in ((-80.0, -68.0), (-68.0, -56.0)) for box in octagon_boxes(z0, z1, True)]
    + [box for z0, z1 in ((-56.0, -48.0), (-48.0, QUAY_Z), (QUAY_Z, 16.0), (16.0, 26.0), (26.0, 35.0), (35.0, STERN_Z))
       for box in octagon_boxes(z0, z1)]
    + [
        # Glass gallery and its apse.
        around(NAVE_HALF + 2.0, DECK, 31.5, NAVE[0] - 1.6, NAVE[1]),
        around(19.0, 31.5, 39.0, NAVE[0] - 1.6, NAVE[1]),
        around(11.0, 39.0, 47.2, NAVE[0] - 1.6, NAVE[1]),
        around(16.0, DECK, 39.0, NAVE[1], 40.0),
        around(12.5, DECK, 36.0, 40.0, APSE_Z + 0.2),
        # Transept.
        around(TRANSEPT_END + 0.6, DECK, 31.0, CROSS_Z - 14.6, CROSS_Z + 14.6),
        around(TRANSEPT_END + 0.6, 31.0, 38.0, CROSS_Z - 9.0, CROSS_Z + 9.0),
        # Cupola.
        around(18.0, 36.0, 48.0, CROSS_Z - 18.0, CROSS_Z + 18.0),
        around(15.0, 48.0, 56.0, CROSS_Z - 15.0, CROSS_Z + 15.0),
        around(9.0, 56.0, 63.0, CROSS_Z - 9.0, CROSS_Z + 9.0),
        around(5.0, 63.0, 71.0, CROSS_Z - 5.0, CROSS_Z + 5.0),
        around(1.4, 71.0, 80.0, CROSS_Z - 1.4, CROSS_Z + 1.4),
        # Jewel under the keel.
        around(20.5, -48.0, -38.0, CROSS_Z - 20.5, CROSS_Z + 20.5),
        around(15.0, -56.0, -48.0, CROSS_Z - 15.0, CROSS_Z + 15.0),
        around(9.0, -62.0, -56.0, CROSS_Z - 9.0, CROSS_Z + 9.0),
        around(3.5, -69.0, -62.0, CROSS_Z - 3.5, CROSS_Z + 3.5),
        # Canopy over the cells.
        around(24.0, -5.4, -2.4, STERN_Z, FACE_Z - 0.2),
    ]
    # Fairings at the quay roots.
    + [((min(sx * 50.0, sx * (ROOT_END + 0.6)), -6.5, -41.0),
        (max(sx * 50.0, sx * (ROOT_END + 0.6)), 6.5, QUAY_Z - 0.4))
       for sx in (-1.0, 1.0)]
)

LAYOUT = {
    "gate": (0.0, 0.0, GATE_FACE),
    "bays": 6,
    "quays": QUAYS,
    "terminal": {"at": (0.0, TERMINAL_Y, FACE_Z), "field": "small",
                 "cells": common.cell_grid(-15.0, TERMINAL_Y, 1, 2, "cold")
                          + common.cell_grid(0.0, TERMINAL_Y, 1, 2, "armored")
                          + common.cell_grid(15.0, TERMINAL_Y, 1, 2, "comb"),
                 "emitters": 2},
    # Two on the deck and two on the keel, set crosswise.
    "turrets": [("S", 33.0, DECK + 0.3, -53.0),
                ("S", -33.0, DECK + 0.3, 12.0),
                ("S", -34.0, -38.3, -43.0),
                ("S", 34.0, -38.3, 1.0)],
    "projectors": (
        # Bow, above and below the gate.
        [(sx * 38.0, sy * 13.5, BOW_Z - 0.2, (0, 0, -1)) for sx in (1, -1) for sy in (1, -1)]
        # Deck and keel.
        + [(sx * 33.0, DECK + 0.2, z, (0, 1, 0)) for sx in (1, -1) for z in (-70.0, 22.0)]
        + [(sx * 37.0, -38.2, -28.0, (0, -1, 0)) for sx in (1, -1)]
        + [(sx * 22.0, -39.1, 27.0, (0, -1, 0)) for sx in (1, -1)]
        # Flanks.
        + [(sx * (FLANK + 0.2), -21.5, -48.0, (sx, 0, 0)) for sx in (1, -1)]
        # Quay tips.
        + [(q["x1"] + common.quay_sign(q) * 0.2, q["y"], QUAY_Z - 7.0, (int(common.quay_sign(q)), 0, 0))
           for q in QUAYS]
        # Stern face and the ends of the fork booms.
        + [(sx * 30.0, 9.0, STERN_Z + 0.2, (0, 0, 1)) for sx in (1, -1)]
        + [(sx * 33.75, TERMINAL_Y, FACE_Z + 40.2, (0, 0, 1)) for sx in (1, -1)]
    ),
    "hull": HIT_BOXES,
}


def build(s):
    s.paint["hull"] = "#736E7C"
    s.paint["second"] = "#4B4554"
    s.paint["dark"] = "#2B2630"
    s.paint["amber"] = "#A9764F"
    s.paint["champagne"] = "#E6CDA2"
    s.paint["rose"] = "#C98E86"
    common.assemble(s, LAYOUT, body)


# ---------------------------------------------------------------------- helpers
def face(s, name, corners, out, paint):
    """A polygon that is visible from the side the vector `out` points to."""
    a, b, c = corners[0], corners[1], corners[2]
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    s.quad(name, corners if sum(normal[i] * out[i] for i in range(3)) > 0 else corners[::-1], paint)


def flank(sx):
    """A point of a flank at z and the height y."""
    def at(z, y, lift):
        return (sx * (section(z)[0] + lift), y, z)
    return at, (sx, 0.0, 0.0)


def deck_side(sy):
    """Deck (sy=1) or keel (sy=-1) at z; t runs from -X to +X."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        return ((hx - c) * (2.0 * t - 1.0), high + lift if sy > 0 else low - lift, z)
    return at, (0.0, sy, 0.0)


def chamfer_side(sx, sy):
    """A sloping side; t runs from the flank to the deck or keel."""
    def at(z, t, lift):
        hx, low, high, c = section(z)
        y = high - c + c * t if sy > 0 else low + c - c * t
        return (sx * (hx - c * t + lift * 0.7071), y + sy * lift * 0.7071, z)
    return at, (sx, sy, 0.0)


def patch(s, name, side, z0, z1, a, b, lift, paint):
    """A strip lying on a side between the shares (or heights) `a` and `b`;
    split where the hull bends, else it sinks in."""
    at, out = side
    cuts = [z0] + [row[0] for row in HULL if z0 < row[0] < z1] + [z1]
    for near, far in zip(cuts, cuts[1:]):
        face(s, name, [at(near, a, lift), at(far, a, lift), at(far, b, lift), at(near, b, lift)], out, paint)


def slits(s, side, z0, z1, a, b, length=5.0, gap=3.0, lift=0.1, paint="window"):
    """A broken band of light along a side."""
    z = z0
    while z + length <= z1 + 0.01:
        patch(s, "Slit", side, z, z + length, a, b, lift, paint)
        z += length + gap


def diamond(s, name, centre, size, facing, paint):
    """A flat rhombus (the maker's mark) on a bow or stern face."""
    x, y, z = centre
    half_w, half_h = size
    face(s, name, [(x - half_w, y, z), (x, y - half_h, z), (x + half_w, y, z), (x, y + half_h, z)], facing, paint)


def emblem(s, centre, size, facing):
    lift = lambda by: tuple(c + f * by for c, f in zip(centre, facing))
    diamond(s, "Emblem", lift(0.05), size, facing, "accent")
    if s.lod == "LOD2":
        return
    diamond(s, "EmblemInner", lift(0.08), (size[0] * 0.55, size[1] * 0.55), facing, "champagne")
    diamond(s, "EmblemCore", lift(0.11), (size[0] * 0.25, size[1] * 0.25), facing, "window")


# ------------------------------------------------------------------------- hull
def hull(s):
    shell = s.loft("Hull", [(z, hx, low, high, c) for z, hx, low, high, c in HULL], "hull")
    common.carve_gate(s, LAYOUT, shell)
    crease(shell)


def crease(*parts):
    """Cut the faces of `parts` at the CREASES."""
    import bmesh
    import bpy
    from mathutils import Vector
    bpy.context.view_layer.update()
    for part in parts:
        inverse = part.matrix_world.inverted()
        normal = part.matrix_world.to_3x3().transposed() @ Vector((0.0, 1.0, 0.0))
        mesh = bmesh.new()
        mesh.from_mesh(part.data)
        for y in CREASES:
            bmesh.ops.bisect_plane(mesh, geom=mesh.verts[:] + mesh.edges[:] + mesh.faces[:],
                                   plane_co=inverse @ Vector((0.0, y, 0.0)), plane_no=normal)
        mesh.to_mesh(part.data)
        mesh.free()


def wine_bands(s):
    """The warm light strip in its wine red bed along the lower chamfers, and a
    pinstripe above."""
    for sx in (-1.0, 1.0):
        low, high = chamfer_side(sx, -1.0), chamfer_side(sx, 1.0)
        patch(s, "WineBand", low, -80.0, 42.0, 0.28, 0.72, 0.05, "accent")
        patch(s, "Shoulder", high, -80.0, 42.0, 0.18, 0.82, 0.04, "second")
        patch(s, "Pinstripe", high, -80.0, 42.0, 0.86, 0.96, 0.05, "accent")
        if s.lod == "LOD2":
            patch(s, "WineLight", low, -74.0, 36.0, 0.45, 0.55, 0.09, "window")
            continue
        slits(s, low, -76.0, 40.0, 0.45, 0.55, length=7.0, gap=3.0)
        patch(s, "ShoulderLight", high, -58.0, -36.0, 0.46, 0.53, 0.08, "window")
        patch(s, "ShoulderLight", high, -4.0, 20.0, 0.46, 0.53, 0.08, "window")


def flank_mark(s, side, z, y):
    """The maker's mark, folded over the break of the flank at `z`."""
    at, out = side
    shares = (1.0,) if s.lod == "LOD2" else (1.0, 0.55, 0.25)
    for step, (share, paint) in enumerate(zip(shares, ("accent", "champagne", "window"))):
        lift = 0.12 + step * 0.05
        rim = [at(z - 7.0 * share, y, lift), at(z, y - 10.0 * share, lift), at(z + 7.0 * share, y, lift),
               at(z, y + 10.0 * share, lift)]
        centre = at(z, y, lift)
        for i in range(4):
            face(s, "FlankMark", [centre, rim[i], rim[(i + 1) % 4]], out, paint)


def arcade(s):
    """Three slim pointed arches on each flank of the bow, a broken light band
    below the quays and a mark on the after flanks."""
    for sx in (-1.0, 1.0):
        side = flank(sx)
        at, out = side
        if s.lod == "LOD2":
            patch(s, "ArcadeGlow", side, -78.0, -50.0, -10.0, -5.0, 0.08, "window")
        else:
            patch(s, "ArcadeBed", side, -82.0, -46.0, -18.0, 5.0, 0.04, "dark")
            for z in (-75.0, -64.0, -53.0):
                if s.lod == "LOD1":
                    face(s, "ArchLight", [at(z - 2.0, -14.0, 0.1), at(z + 2.0, -14.0, 0.1), at(z + 2.0, -3.0, 0.1),
                                          at(z, 1.0, 0.1), at(z - 2.0, -3.0, 0.1)], out, "window")
                    continue
                outer = ((-4.0, -15.0), (-4.0, -5.0), (-2.4, -0.6), (0.0, 2.6), (2.4, -0.6), (4.0, -5.0),
                         (4.0, -15.0))
                inner = ((-2.7, -15.0), (-2.7, -5.3), (-1.5, -2.0), (0.0, 0.2), (1.5, -2.0), (2.7, -5.3),
                         (2.7, -15.0))
                for i in range(len(outer) - 1):
                    face(s, "Arch", [at(z + outer[i][0], outer[i][1], 0.12), at(z + outer[i + 1][0], outer[i + 1][1], 0.12),
                                     at(z + inner[i + 1][0], inner[i + 1][1], 0.12),
                                     at(z + inner[i][0], inner[i][1], 0.12)], out, "accent")
                face(s, "ArchLight", [at(z - 0.55, -13.0, 0.1), at(z + 0.55, -13.0, 0.1), at(z + 0.55, -3.0, 0.1),
                                      at(z, -1.6, 0.1), at(z - 0.55, -3.0, 0.1)], out, "window")
        # Below the quays.
        patch(s, "QuayBand", side, -42.0, 4.0, -21.0, -15.0, 0.04, "dark")
        if s.lod == "LOD2":
            patch(s, "QuayBandLight", side, -38.0, 0.0, -18.8, -17.2, 0.08, "window")
        else:
            slits(s, side, -40.0, 4.0, -18.6, -17.4, length=6.0, gap=3.5, lift=0.08)
        # After flanks.
        patch(s, "AftPanel", side, 10.0, 40.0, -22.0, 4.0, 0.05, "second")
        flank_mark(s, side, 26.0, -9.0)


def quay_roots(s):
    """Fairings that carry the two wings out of the flanks."""
    for sx in (-1.0, 1.0):
        back = QUAY_Z - 0.4
        inner = [(sx * 50.0, -6.5, -41.0), (sx * 50.0, 6.5, -41.0), (sx * 50.0, 6.5, back), (sx * 50.0, -6.5, back)]
        outer = [(sx * ROOT_END, -4.2, -40.4), (sx * ROOT_END, 4.2, -40.4), (sx * ROOT_END, 4.2, back),
                 (sx * ROOT_END, -4.2, back)]
        middle = [sum(p[i] for p in inner + outer) / 8.0 for i in range(3)]
        sides = [outer] + [[inner[i], inner[(i + 1) % 4], outer[(i + 1) % 4], outer[i]] for i in range(4)]
        for corners in sides:
            away = [sum(p[i] for p in corners) / 4.0 - middle[i] for i in range(3)]
            face(s, "QuayRoot", corners, away, "second")
        if s.lod == "LOD2":
            continue
        x0, x1 = sorted((sx * (ROOT_END - 1.8), sx * (ROOT_END + 0.6)))
        s.box("RootCollar", ((x0 + x1) / 2.0, 0.0, (-40.8 + back - 0.4) / 2.0), (x1 - x0, 9.2, back - 0.4 + 40.8),
              "accent")
        common.decal(s, "RootLamp", (sx * (FLANK + 3.8), 0.0, back + 0.02), (5.0, 1.2, 0.0), (0, 0, 1), "window")
    # The liner quay has a runner of wine red plates.  It stays behind the
    # root chord: further forward the template lifts it off the wing as body.
    quay = QUAYS[0]
    if s.lod == "LOD2":
        return
    for x0, x1 in ((71.0, 101.0), (107.0, 137.0), (143.0, 173.0)):
        def at(x, share):
            half, front = common.quay_section(quay, x)
            return (x, half + 0.05, front + (QUAY_Z - front) * share)

        face(s, "Runner", [at(x0, 0.4), at(x1, 0.4), at(x1, 0.58), at(x0, 0.58)], (0.0, 1.0, 0.0), "accent")


def bow(s):
    front = BOW_Z - 0.02
    before = common._objects(s)
    emblem(s, (0.0, 13.4, BOW_Z), (6.5, 3.2), (0.0, 0.0, -1.0))
    crease(*(common._objects(s) - before))
    for side in (-1, 1):
        common.decal(s, "BowSlit", (side * 19.0, 13.4, front), (16.0, 0.8, 0.0), (0, 0, -1), "window")
        common.decal(s, "BowSlit", (side * 19.0, -13.4, front), (16.0, 0.8, 0.0), (0, 0, -1), "window")
    common.decal(s, "BowRim", (0.0, 16.2, front), (80.0, 0.9, 0.0), (0, 0, -1), "accent")
    common.decal(s, "BowRim", (0.0, -16.2, front), (80.0, 0.9, 0.0), (0, 0, -1), "accent")


def deck(s):
    """A wine red frame round the deck and dark inlays beside the gallery."""
    side = deck_side(1.0)
    for t0, t1 in ((0.025, 0.055), (0.945, 0.975)):
        patch(s, "DeckFrame", side, -79.0, 42.0, t0, t1, 0.05, "accent")
    if s.lod != "LOD0":
        return
    for t0, t1 in ((0.09, 0.2), (0.8, 0.91)):
        patch(s, "DeckInlay", side, -46.0, -38.0, t0, t1, 0.04, "dark")
        patch(s, "DeckInlay", side, -2.0, 6.0, t0, t1, 0.04, "dark")
        patch(s, "DeckLight", side, -43.0, -41.0, t0 + 0.02, t1 - 0.02, 0.07, "window")
        patch(s, "DeckLight", side, 1.0, 3.0, t0 + 0.02, t1 - 0.02, 0.07, "window")


def keel(s):
    side = deck_side(-1.0)
    for t0, t1 in ((0.3, 0.34), (0.66, 0.7)):
        patch(s, "KeelStripe", side, -78.0, 42.0, t0, t1, 0.05, "accent")
    if s.lod == "LOD2":
        return
    patch(s, "KeelPanel", side, 6.0, 26.0, 0.37, 0.63, 0.04, "dark")
    patch(s, "KeelPanel", side, -72.0, -44.0, 0.37, 0.63, 0.04, "dark")
    for z in (-68.0, -58.0, -50.0, 10.0, 18.0):
        patch(s, "KeelLight", side, z, z + 3.0, 0.48, 0.52, 0.08, "window")


def stern(s):
    """The canopy over the cells with its warm strip, and the stern face."""
    back = FACE_Z - 0.2
    s.box("Canopy", (0.0, -3.9, (STERN_Z + back) / 2.0), (48.0, 3.0, back - STERN_Z), "accent")
    common.decal(s, "CanopyStrip", (0.0, -3.9, back + 0.02), (44.0, 1.4, 0.0), (0, 0, 1), "window")
    emblem(s, (0.0, 9.0, STERN_Z), (8.0, 7.5), (0.0, 0.0, 1.0))
    for side in (-1, 1):
        common.decal(s, "SternSlit", (side * 19.0, 13.0, STERN_Z + 0.02), (12.0, 0.8, 0.0), (0, 0, 1), "window")
        common.decal(s, "SternSlit", (side * 19.0, 5.0, STERN_Z + 0.02), (12.0, 0.8, 0.0), (0, 0, 1), "window")
        common.decal(s, "SternPillar", (side * 26.0, -21.0, STERN_Z + 0.02), (3.0, 30.0, 0.0), (0, 0, 1), "accent")
    if s.lod != "LOD2":
        common.decal(s, "CanopyLight", (0.0, -5.42, STERN_Z + 14.0), (40.0, 0.0, 1.2), (0, -1, 0), "window")


# ---------------------------------------------------------------------- gallery
def arch_point(point, z, lift=0.0, scale=1.0):
    x, rise = point
    return (x * scale * (NAVE_HALF + lift) / NAVE_HALF, DECK + rise * scale * (23.5 + lift) / 23.5, z)


def outward(a, b):
    """Outward direction of an arch segment in the x-y plane."""
    return ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 - 6.0 - DECK, 0.0)


def glass(level, segments):
    """Panes: warm amber low down, champagne towards the ridge."""
    share = min(level, segments - 1 - level) / max(segments / 2.0 - 1.0, 1.0)
    return "amber" if share < 0.3 else "rose" if share < 0.6 else "champagne"


def fan(s, name, centre, rim, out, lift):
    """An arched window: panes around a lit core, with accent spokes.  `lift`
    maps (point, amount) to the point raised towards `out`."""
    for i in range(len(rim) - 1):
        face(s, name, [centre, rim[i], rim[i + 1]], out, "amber" if i % 2 == 0 else "champagne")
    core = [tuple(c + (p - c) * 0.34 for c, p in zip(centre, point)) for point in rim]
    face(s, name + "Core", [lift(p, 0.12) for p in core], out, "window")
    if s.lod == "LOD2":
        return
    for point in rim[1:-1] if s.lod == "LOD0" else rim[2:-2:2]:
        start = tuple(c + (p - c) * 0.34 for c, p in zip(centre, point))
        d = [p - c for c, p in zip(centre, point)]
        # Across the spoke, inside the plane of the window.
        cross = (out[1] * d[2] - out[2] * d[1], out[2] * d[0] - out[0] * d[2], out[0] * d[1] - out[1] * d[0])
        size = math.sqrt(sum(v * v for v in cross))
        half = tuple(v / size * 0.55 for v in cross)
        face(s, name + "Spoke", [lift(tuple(a - b for a, b in zip(start, half)), 0.2),
                                 lift(tuple(a + b for a, b in zip(start, half)), 0.2),
                                 lift(tuple(a + b for a, b in zip(point, half)), 0.2),
                                 lift(tuple(a - b for a, b in zip(point, half)), 0.2)], out, "accent")


def nave_rib(s, z, arch, width=1.8, lift=0.8):
    for a, b in zip(arch, arch[1:]):
        inner = [arch_point(a, z), arch_point(b, z)]
        outer = [arch_point(a, z, lift), arch_point(b, z, lift)]
        away = outward(*inner)
        near = lambda p: (p[0], p[1], z - width / 2.0)
        far = lambda p: (p[0], p[1], z + width / 2.0)
        face(s, "Rib", [near(outer[0]), near(outer[1]), far(outer[1]), far(outer[0])], away, "accent")
        if s.lod != "LOD0":
            continue
        face(s, "RibSide", [near(inner[0]), near(inner[1]), near(outer[1]), near(outer[0])], (0, 0, -1), "accent")
        face(s, "RibSide", [far(inner[0]), far(inner[1]), far(outer[1]), far(outer[0])], (0, 0, 1), "accent")


def gallery(s):
    arch = ARCH_FAR if s.lod == "LOD2" else ARCH
    z0, z1 = NAVE
    for i, (a, b) in enumerate(zip(arch, arch[1:])):
        corners = [arch_point(a, z0), arch_point(b, z0), arch_point(b, z1), arch_point(a, z1)]
        face(s, "Vault", corners, outward(arch_point(a, z0), arch_point(b, z0)), glass(i, len(arch) - 1))
        # The apse closes the gallery astern.
        end = [arch_point(a, z1), arch_point(b, z1), arch_point(b, APSE_Z, scale=0.55),
               arch_point(a, APSE_Z, scale=0.55)]
        away = outward(arch_point(a, z1), arch_point(b, z1))
        face(s, "Apse", end, (away[0], away[1], 8.0), glass(i, len(arch) - 1))
    face(s, "ApseEnd", [arch_point(p, APSE_Z, scale=0.55) for p in arch], (0, 0, 1), "second")
    common.decal(s, "ApseSlit", (0.0, DECK + 7.0, APSE_Z + 0.04), (14.0, 1.0, 0.0), (0, 0, 1), "window")

    # The great window over the gate.
    rim = [arch_point(p, z0) for p in arch]
    fan(s, "BowWindow", (0.0, DECK, z0), rim, (0.0, 0.0, -1.0), lambda p, up: (p[0], p[1], p[2] - up))
    nave_rib(s, z0, arch, width=3.2, lift=1.8)
    nave_rib(s, z1, arch, width=2.4, lift=1.2)
    for z in {"LOD0": (-62.0, -48.0, -36.0, -4.0, 8.0, 20.0), "LOD1": (-55.0, -36.0, -4.0, 14.0),
              "LOD2": (-48.0, 10.0)}[s.lod]:
        nave_rib(s, z, arch)

    for sx in (-1.0, 1.0):
        # Plinth and the warm strip at the foot of the glass.
        s.box("Plinth", (sx * (NAVE_HALF + 0.6), DECK + 0.7, (z0 + z1) / 2.0), (2.6, 1.8, z1 - z0), "accent")
        low, high = arch_point(ARCH[0], 0.0, 0.15), arch_point(ARCH[1], 0.0, 0.15)

        def at(share, z):
            return (sx * (low[0] + (high[0] - low[0]) * share), low[1] + (high[1] - low[1]) * share, z)

        face(s, "FootLight", [at(0.24, z0 + 3.0), at(0.24, z1 - 3.0), at(0.4, z1 - 3.0), at(0.4, z0 + 3.0)],
             (sx, 0.2, 0.0), "window")
    # The ridge: a wine red comb with a light on it.
    s.box("Ridge", (0.0, DECK + 23.6, (z0 + z1) / 2.0), (2.4, 1.2, z1 - z0), "accent")
    for a, b in ((z0 + 4.0, CROSS_Z - 20.0), (CROSS_Z + 20.0, z1 - 4.0)):
        common.decal(s, "RidgeLight", (0.0, DECK + 24.22, (a + b) / 2.0), (0.9, 0.0, b - a), (0, 1, 0), "window")


def transept(s):
    arch = CROSS_FAR if s.lod == "LOD2" else CROSS_ARCH

    def point(x, p, lift=0.0):
        return (x, DECK + p[1] * (15.5 + lift) / 15.5, CROSS_Z + p[0] * (14.0 + lift) / 14.0)

    for sx in (-1.0, 1.0):
        near, far = sx * 15.0, sx * TRANSEPT_END
        for i, (a, b) in enumerate(zip(arch, arch[1:])):
            away = (0.0, (a[1] + b[1]) / 2.0 - 4.0, (a[0] + b[0]) / 2.0)
            face(s, "Transept", [point(near, a), point(near, b), point(far, b), point(far, a)], away,
                 glass(i, len(arch) - 1))
            # Frame of the gable and one rib halfway.
            ribs = ((far, 2.6, 1.3),) if s.lod == "LOD2" else ((far, 2.6, 1.3), (sx * (TRANSEPT_END - 5.0), 1.6, 0.8))
            for x, width, lift in ribs:
                x0, x1 = x - width / 2.0, x + width / 2.0
                face(s, "CrossRib", [point(x0, a, lift), point(x0, b, lift), point(x1, b, lift), point(x1, a, lift)],
                     away, "accent")
                if s.lod != "LOD0":
                    continue
                for edge, out in ((x0, -1.0), (x1, 1.0)):
                    face(s, "CrossRibSide", [point(edge, a), point(edge, b), point(edge, b, lift),
                                             point(edge, a, lift)], (out, 0.0, 0.0), "accent")
        rim = [point(far, p) for p in arch]
        fan(s, "Gable", (far, DECK, CROSS_Z), rim, (sx, 0.0, 0.0), lambda p, up: (p[0] + sx * up, p[1], p[2]))
        s.box("CrossPlinth", (sx * (TRANSEPT_END - 8.0), DECK + 0.6, CROSS_Z), (16.4, 1.6, 29.0), "accent")


def cupola(s):
    """The lantern over the crossing."""
    def drum(name, y0, y1, radius, paint, top=None, segments=12):
        s.cyl(name, (0.0, (y0 + y1) / 2.0, CROSS_Z), radius, y1 - y0, paint, axis="Y", segments=segments,
              radius_top=top)

    drum("Drum", 34.0, 47.0, 17.0, "second")
    drum("DrumLight", 43.0, 44.4, 17.25, "window")
    drum("Cornice", 46.6, 49.2, 18.4, "accent")
    if s.lod == "LOD2":
        drum("Dome", 49.0, 62.0, 16.0, "champagne", top=6.0)
    else:
        drum("Dome", 49.2, 55.0, 16.0, "rose", top=14.0)
        drum("Dome", 55.0, 59.6, 14.0, "champagne", top=10.0)
        drum("Dome", 59.6, 62.4, 10.0, "champagne", top=5.4)
    drum("Lantern", 62.0, 67.0, 4.4, "window", segments=8)
    drum("LanternFoot", 62.0, 63.2, 5.6, "accent", segments=8)
    drum("LanternCap", 67.0, 72.0, 5.6, "accent", top=1.0, segments=8)
    s.between("Finial", (0.0, 71.5, CROSS_Z), (0.0, 77.0, CROSS_Z), 0.5, "champagne")
    for low, high, a, b in ((76.2, 78.0, 0.2, 1.3), (78.0, 79.8, 1.3, 0.2)):
        drum("FinialGem", low, high, a, "window", top=b, segments=6)
    if s.lod != "LOD0":
        return
    # Ribs of the dome, the same wine red as the arches.
    profile = ((16.0, 49.2), (14.0, 55.0), (10.0, 59.6), (5.4, 62.4))
    for k in range(12):
        angle = k * math.tau / 12
        out = (math.cos(angle), 0.0, math.sin(angle))
        side = (-out[2] * 0.55, 0.0, out[0] * 0.55)

        def at(step, sign):
            radius, y = profile[step]
            return (out[0] * (radius + 0.45) + sign * side[0], y + 0.25,
                    CROSS_Z + out[2] * (radius + 0.45) + sign * side[2])

        for step in range(len(profile) - 1):
            face(s, "DomeRib", [at(step, -1), at(step, 1), at(step + 1, 1), at(step + 1, -1)],
                 (out[0], 0.6, out[2]), "accent")


def jewel(s):
    """The cut stone under the keel."""
    def drum(name, y0, y1, radius, paint, top=None):
        s.cyl(name, (0.0, (y0 + y1) / 2.0, CROSS_Z), radius, y1 - y0, paint, axis="Y", segments=8,
              radius_top=top)

    drum("JewelSeat", -43.0, -37.0, 15.0, "dark", top=19.0)
    drum("JewelGirdle", -47.0, -42.6, 21.5, "accent")
    if s.lod == "LOD2":
        drum("Jewel", -68.0, -47.0, 1.0, "rose", top=20.5)
        return
    drum("JewelLight", -45.4, -44.2, 21.7, "window")

    def ring(radius, y, turn):
        return [(radius * math.cos((k + turn) * math.tau / 8.0), y,
                 CROSS_Z + radius * math.sin((k + turn) * math.tau / 8.0)) for k in range(8)]

    top, waist, tip = ring(20.5, -47.0, 0.0), ring(12.5, -57.0, 0.5), (0.0, -68.0, CROSS_Z)
    for k in range(8):
        j = (k + 1) % 8
        outward_of = lambda corners: (sum(p[0] for p in corners), -12.0, sum(p[2] - CROSS_Z for p in corners))
        for corners, paint in (((top[k], top[j], waist[k]), "champagne"),
                               ((waist[k], top[j], waist[j]), "rose"),
                               ((waist[k], waist[j], tip), "amber" if k % 2 == 0 else "rose")):
            face(s, "Facet", list(corners), outward_of(corners), paint)
    drum("JewelTip", -68.8, -66.4, 0.3, "window", top=1.4)
    # Light caught in the lower edges of the stone.
    for k in range(0, 8, 1 if s.lod == "LOD0" else 2):
        a, b = waist[k], tip
        radial = (a[0], a[2] - CROSS_Z)
        size = math.hypot(*radial)
        out, across = (radial[0] / size, radial[1] / size), (-radial[1] / size, radial[0] / size)

        def at(share, sign, a=a, out=out, across=across):
            x, y, z = (a[i] + (b[i] - a[i]) * share for i in range(3))
            return (x + out[0] * 0.25 + sign * across[0] * 0.5, y - 0.1, z + out[1] * 0.25 + sign * across[1] * 0.5)

        face(s, "JewelEdge", [at(0.0, -1), at(0.0, 1), at(0.85, 1), at(0.85, -1)], (out[0], -1.0, out[1]), "window")


def body(s):
    hull(s)
    wine_bands(s)
    deck(s)
    arcade(s)
    quay_roots(s)
    bow(s)
    keel(s)
    stern(s)
    gallery(s)
    transept(s)
    cupola(s)
    jewel(s)
