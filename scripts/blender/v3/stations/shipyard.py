"""Werft (B, docs/station-design.md §11 and §12): a gate head with the drawing
office on its roof and, behind it, the open slipway.  Two dock walls frame a
ship on the stocks (plated aft, bare frames towards the launch mouth), three
yellow portal cranes straddle it.  On the right (+X) wall runs the container
line (press hall, bare frame, plating, paint booth, finished boxes), on the left
wall lie the yard master's tower and the plate store.  Under the deck sits the
magazine with the material fork at the stern."""
from stations import common

ACCENT = "#D9A521"

FACE = -100.0             # front face of the gate
HEAD_END = -50.0          # aft face of the gate head, front of the slipway
MOUTH = 112.0             # aft end of the dock walls
DECK_END = 108.0          # aft lip of the slip deck
INNER, OUTER = 39.0, 54.0  # inner and outer face of the dock walls
FLANK = 55.0              # half width of the head; the quays start here
KEEL, DECK, WALL = -26.0, -14.0, 10.0  # underside and top of the slip deck, wall top
QUAY_Z = -20.0
FIELD = (0.0, -48.0, 90.0)
STORE_END = FIELD[2] - common.CELL_DEPTH  # aft face of the magazine, behind the cells
STORE_LOW = -58.0
ARCHES = (-30.0, 22.0, 74.0)
ARCH_HALF = 3.0           # half thickness of a portal crane along z
LINE_X = 49.2             # centre of the container line
LINE_HALF = 4.6           # half width of its containers
LEG_IN, LEG_OUT = 39.4, 44.2  # inner and outer face of the crane legs
LEG_X = (LEG_IN + LEG_OUT) / 2.0
YARD_X = -49.4            # centre of the tower and plate store
# Heights below and above which the shared template leans the body back (design
# coordinates).  Faces across z need an edge there, else they warp and swallow
# or lift what lies on them.  The lower one is a hair inside, off the chamfer
# corner of the bow.
LEAN_LOW, LEAN_HIGH = -9.9, 10.0 + common.GATE_HEAD / common.FAT_Y

# (z, half width, bottom, top, chamfer) of the gate head.
HEAD = ((FACE + 0.5, 53.0, -18.0, 18.0, 8.0), (-84.0, FLANK, -28.0, 22.0, 10.0),
        (HEAD_END, FLANK, -28.0, 22.0, 10.0))
# (z, half width, bottom, top, chamfer) of one dock wall around x = +-WALL_X.
# It starts well inside the head: its front face leans back with the body.
WALLS = ((-54.0, 7.5, -28.0, WALL, 3.5), (60.0, 7.5, -28.0, WALL, 3.5), (96.0, 7.5, -26.0, WALL, 3.5),
         (MOUTH, 5.0, -22.0, 4.0, 3.0))
WALL_X = (INNER + OUTER) / 2.0
# The magazine under the deck.
STORE = ((-30.0, 26.0, -34.0, -18.0, 5.0), (0.0, 46.0, -52.0, -18.0, 8.0), (18.0, FLANK, STORE_LOW, -18.0, 9.0),
         (STORE_END, FLANK, STORE_LOW, -18.0, 9.0))

# Portal crane, seen from behind: an open octagonal arch on both wall tops.
# The feet below LEAN_HIGH are boxes of their own.
ARCH = ((-LEG_OUT, LEAN_HIGH), (-LEG_IN, LEAN_HIGH), (-LEG_IN, 39.0), (-31.0, 48.0), (31.0, 48.0), (LEG_IN, 39.0),
        (LEG_IN, LEAN_HIGH), (LEG_OUT, LEAN_HIGH), (LEG_OUT, 43.0), (34.0, 55.0), (-34.0, 55.0), (-LEG_OUT, 43.0))

# Bare frames of the ship: (z, half width, bottom, gunwale).
FRAMES = ((31.0, 19.0, -10.0, 9.0), (41.0, 18.4, -10.0, 9.0), (51.0, 17.0, -10.0, 8.6),
          (61.0, 15.0, -10.0, 8.2), (71.0, 12.6, -9.6, 7.8), (81.0, 9.4, -9.0, 7.4), (90.0, 5.8, -8.2, 7.0))

QUAYS = [{"x0": FLANK, "x1": FLANK + 200.0, "y": 0.0, "z": QUAY_Z},
         {"x0": -FLANK, "x1": -FLANK - 200.0, "y": 0.0, "z": QUAY_Z}]


def _both(low, high):
    """A hit box and its mirror image in x."""
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


def _mirrored(items):
    """Projectors and their mirror images in x."""
    return [m for x, y, z, f in items for m in ((x, y, z, f), (-x, y, z, (-f[0], f[1], f[2])))]


def _arch_boxes(z):
    z0, z1 = z - ARCH_HALF, z + ARCH_HALF
    return [*_both((LEG_IN, WALL, z0), (LEG_OUT, 43.0, z1)),
            *_both((34.0, 39.0, z0), (43.5, 47.0, z1)),
            *_both((30.0, 46.0, z0), (39.0, 52.0, z1)),
            ((-34.0, 48.0, z0), (34.0, 55.0, z1))]


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {"at": FIELD, "field": "large", "cells": common.cell_grid(0.0, FIELD[1], 8, 1, "comb"),
                 "emitters": 2},
    "turrets": [("M", 0.0, 55.3, ARCHES[1]), ("M", 0.0, STORE_LOW - 0.3, 30.0),
                common.quay_turret(QUAYS[0], "S", below=False), common.quay_turret(QUAYS[1], "S", below=False),
                common.quay_turret(QUAYS[0], "S", below=True), common.quay_turret(QUAYS[1], "S", below=True)],
    "projectors": _mirrored([
        (36.0, 14.0, FACE + 0.3, (0, 0, -1)),                # bow, above the gate
        (36.0, -14.0, FACE + 0.3, (0, 0, -1)),               # and below it
        (FLANK + 0.2, 8.0, -60.0, (1, 0, 0)),                # head flanks, over the quay roots
        (OUTER + 0.2, -9.0, 68.0, (1, 0, 0)),                # dock walls, outboard
        (LEG_OUT + 0.2, 30.0, ARCHES[1], (1, 0, 0)),         # middle crane
        (30.0, DECK + 0.2, 50.0, (0, 1, 0)),                 # slip deck, into the slipway
        (32.0, -28.2, -68.0, (0, -1, 0)),                    # belly of the head
        (40.0, STORE_LOW - 0.2, 46.0, (0, -1, 0)),           # belly of the magazine
        (WALL_X, -9.0, MOUTH + 0.2, (0, 0, 1)),              # ends of the dock walls
        (QUAYS[0]["x1"] + 0.2, 0.0, -28.0, (1, 0, 0)),       # quay tips
    ]) + [(0.0, 55.2, ARCHES[0], (0, 1, 0)), (0.0, 55.2, ARCHES[2], (0, 1, 0)),
          (0.0, -20.0, DECK_END + 0.2, (0, 0, 1))],
    "hull": [
        # Gate head around the gate block, in two steps of the wedge.  Cut at
        # +-13.5, just inside the bow emitters: the bow leans back beyond them.
        ((-52.0, 10.0, FACE + 0.5), (52.0, 13.5, -86.0)),
        ((-52.0, 13.5, FACE + 0.5), (52.0, 19.0, -86.0)),
        ((-52.0, -13.5, FACE + 0.5), (52.0, -10.0, -86.0)),
        ((-52.0, -20.0, FACE + 0.5), (52.0, -13.5, -86.0)),
        *_both((51.0, -10.0, FACE + 0.5), (54.0, 10.0, -86.0)),
        ((-FLANK, 10.0, -86.0), (FLANK, 22.0, -56.0)),
        ((-FLANK, -28.0, -86.0), (FLANK, -10.0, -56.0)),
        *_both((51.0, -10.0, -86.0), (FLANK, 10.0, -56.0)),
        ((-FLANK, -28.0, -56.0), (FLANK, 22.0, HEAD_END)),
        ((-18.0, 22.0, -80.0), (18.0, 32.0, -53.0)),         # drawing office
        ((-5.5, 32.0, -63.5), (5.5, 35.5, -53.0)),           # and its dish
        # Dock walls, quay roots and slip deck.
        *_both((INNER, -28.0, HEAD_END), (OUTER, WALL, 60.0)),
        *_both((INNER, -26.0, 60.0), (OUTER, WALL, 96.0)),
        *_both((41.0, -23.0, 96.0), (52.0, 6.0, MOUTH)),
        *_both((OUTER - 1.0, -4.0, HEAD_END), (FLANK, 4.0, QUAY_Z)),
        ((-INNER, KEEL, HEAD_END), (INNER, DECK, DECK_END)),
        # Magazine.
        ((-30.0, -36.0, -30.0), (30.0, KEEL, -12.0)),
        ((-42.0, -48.0, -12.0), (42.0, KEEL, 0.0)),
        ((-49.0, -54.0, 0.0), (49.0, KEEL, 9.0)),
        ((-53.0, -57.0, 9.0), (53.0, KEEL, 18.0)),
        ((-FLANK, STORE_LOW, 18.0), (FLANK, KEEL, 45.6)),   # cut at the belly emitters
        ((-FLANK, STORE_LOW, 45.6), (FLANK, KEEL, STORE_END)),
        # The ship on the stocks.
        ((-12.0, -7.0, -46.0), (12.0, 7.0, -38.0)),
        ((-20.0, -10.0, -38.0), (20.0, 13.0, 26.0)),
        ((-8.0, 13.0, -20.0), (8.0, 19.0, 2.0)),
        *_both((20.0, -6.0, -34.0), (26.5, 5.0, 6.0)),       # side pods
        ((-19.0, -11.0, 26.0), (19.0, 10.0, 56.0)),
        ((-16.0, -11.0, 56.0), (16.0, 9.0, 66.0)),
        ((-13.0, -11.0, 66.0), (13.0, 9.0, 78.0)),
        ((-8.0, -10.0, 78.0), (8.0, 9.0, 100.0)),
        ((-15.0, DECK, -34.0), (15.0, -10.0, 84.0)),         # cradles
        # Portal cranes, their rails and loads.
        *[box for z in ARCHES for box in _arch_boxes(z)],
        *_both((31.0, 53.0, ARCHES[0] - 4.5), (35.0, 57.0, ARCHES[2] + 4.5)),
        ((6.0, 22.0, -36.0), (22.0, 48.0, -24.0)),
        ((-20.0, 30.0, 70.0), (-4.0, 48.0, 78.0)),
        # Container line.
        ((43.8, WALL, -38.0), (54.6, WALL + 1.2, 101.0)),
        ((44.2, WALL, -37.0), (54.4, 25.0, -12.0)),
        ((44.1, WALL, -8.0), (54.3, 21.5, 14.0)),
        ((44.1, WALL, 19.0), (54.3, 21.5, 41.0)),
        ((43.3, WALL, 44.0), (55.0, 26.5, 52.0)),
        ((44.4, WALL, 55.0), (54.0, 21.0, 100.0)),
        # Yard master's tower and plate store.
        ((-54.9, WALL, -6.0), (-43.9, 33.0, 14.0)),
        ((-54.5, WALL, 34.0), (-44.4, 17.0, 66.0)),
        ((-54.5, WALL, 82.0), (-44.4, 15.0, 98.0)),
    ],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def section(sections, z):
    """(half width, bottom, top, chamfer) of a lofted part at z."""
    for a, b in zip(sections, sections[1:]):
        if z <= b[0] or b is sections[-1]:
            t = min(max((z - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))


def extrude(s, name, profile, z0, z1, paint):
    """A prism along z from an (x, y) polygon wound counter-clockwise (x right,
    y up)."""
    n = len(profile)
    vertices = [(x, y, z) for z in (z0, z1) for x, y in profile]
    faces = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
    faces += [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    s.mesh(name, vertices, faces, paint)


def bow_loft(s, name, sections, paint):
    """`s.loft` with an edge at LEAN_LOW and LEAN_HIGH across both end faces."""
    vertices = []
    for z, hx, low, high, c in sections:
        cut = hx - (LEAN_HIGH - (high - c))  # on the upper chamfer
        ring = [(-hx + c, low), (hx - c, low), (hx, low + c), (hx, LEAN_LOW), (hx, high - c), (cut, LEAN_HIGH),
                (hx - c, high), (-hx + c, high), (-cut, LEAN_HIGH), (-hx, high - c), (-hx, LEAN_LOW),
                (-hx, low + c)]
        vertices += [(x, y, z) for x, y in ring]
    n, last = 12, 12 * (len(sections) - 1)
    strips = ((10, 11, 0, 1, 2, 3), (3, 4, 5, 8, 9, 10), (5, 6, 7, 8))
    faces = [tuple(reversed(strip)) for strip in strips] + [tuple(last + i for i in strip) for strip in strips]
    faces += [(a + i, a + (i + 1) % n, a + n + (i + 1) % n, a + n + i) for a in range(0, last, n) for i in range(n)]
    s.mesh(name, vertices, faces, paint)
    return s.collections[s.lod].objects[f"{s.lod}__{name}_{s.count:03d}"]


def side_strip(s, name, x, side, y, z0, z1, height, paint):
    """A strip on a flat face with normal +x (side=1) or -x (side=-1)."""
    common.decal(s, name, (x + side * 0.03, y, (z0 + z1) / 2.0), (0.0, height, z1 - z0), (side, 0, 0), paint)


def top_patch(s, name, x0, x1, y, z0, z1, paint, up=1):
    common.decal(s, name, ((x0 + x1) / 2.0, y + up * 0.03, (z0 + z1) / 2.0), (x1 - x0, 0.0, z1 - z0),
                 (0, up, 0), paint)


def end_patch(s, name, x0, x1, y0, y1, z, facing, paint):
    common.decal(s, name, ((x0 + x1) / 2.0, (y0 + y1) / 2.0, z + facing * 0.03), (x1 - x0, y1 - y0, 0.0),
                 (0, 0, facing), paint)


def slope_panel(s, name, x0, x1, z0, z1, up, paint, lift=0.05):
    """A flat panel on the sloping bow of the head (up=1 roof, up=-1 belly)."""
    edge = 2 if up > 0 else 1
    y0, y1 = section(HEAD, z0)[edge] + up * lift, section(HEAD, z1)[edge] + up * lift
    corners = [(x0, y1, z1), (x1, y1, z1), (x1, y0, z0), (x0, y0, z0)]
    s.quad(name, corners if up > 0 else corners[::-1], paint)


def stripes(s, name, x0, x1, y, z, height, facing, count):
    """Warning stripes along x on a face across z."""
    width = (x1 - x0) / count
    for i in range(count):
        end_patch(s, name, x0 + i * width, x0 + (i + 1) * width, y - height / 2, y + height / 2, z, facing,
                  "warn" if i % 2 == 0 else "dark")


def head(s):
    """The gate head: wedge bow, sign, flanks and the aft wall of the slipway."""
    shell = bow_loft(s, "Head", HEAD, "shell")
    common.carve_gate(s, LAYOUT, shell)
    ahead, z = -1, FACE + 0.5
    for side in (-1, 1):
        # Fairings the quay wings grow out of.
        s.plate("QuayRoot", [(side * (FLANK - 6.0), -74.0), (side * FLANK, -66.0), (side * FLANK, QUAY_Z),
                             (side * (FLANK - 6.0), QUAY_Z)], 0.0, 8.0, "second")
    if s.lod == "LOD2":
        end_patch(s, "Sign", -24.0, 24.0, 11.6, 17.0, z, ahead, "accent")
        for side in (-1, 1):
            side_strip(s, "HeadBand", side * FLANK, side, -12.0, -80.0, -54.0, 3.0, "dark")
        return
    for y0, y1 in ((11.2, LEAN_HIGH), (LEAN_HIGH, 17.2)):
        end_patch(s, "Sign", -26.0, 26.0, y0, y1, z, ahead, "dark")
    end_patch(s, "SignBar", -23.0, 23.0, 15.4, 16.4, z - 0.02, ahead, "accent")
    end_patch(s, "SignSlit", -16.0, 16.0, 12.8, 13.5, z - 0.02, ahead, "window")
    stripes(s, "BowStripe", -28.0, 28.0, -14.0, z, 2.4, ahead, 16 if s.lod == "LOD0" else 8)
    for side in (-1, 1):
        end_patch(s, "BowSlit", *sorted((side * 40.5, side * 47.0)), 13.6, 14.4, z, ahead, "window")
        x0, x1 = sorted((side * 22.0, side * 38.0))
        slope_panel(s, "BowPlate", x0, x1, -97.0, -87.0, 1, "dark")
        slope_panel(s, "BowChevron", *sorted((side * 40.0, side * 44.0)), -98.0, -85.0, 1, "accent")
        slope_panel(s, "ChinStripe", *sorted((side * 14.0, side * 19.0)), -98.0, -85.0, -1, "accent")
        slope_panel(s, "BowSlot", x0 + 4.0, x1 - 4.0, -92.6, -91.6, 1, "window", 0.1)
        side_strip(s, "HeadSlit", side * FLANK, side, 10.4, -80.0, -68.0, 0.8, "window")
        side_strip(s, "HeadSlit", side * FLANK, side, -11.0, -76.0, -55.0, 0.8, "window")
        side_strip(s, "HeadBand", side * FLANK, side, -15.5, -82.0, -52.0, 3.0, "dark")
        top_patch(s, "RoofPlate", *sorted((side * 24.0, side * 44.0)), 22.0, -80.0, -56.0, "second")
        # Aft wall of the head, either side of the slipway: blast doors.
        for y0, y1 in ((-14.0, LEAN_LOW), (LEAN_LOW, 4.0)):
            end_patch(s, "AftDoor", *sorted((side * 23.0, side * 35.0)), y0, y1, HEAD_END, 1, "dark")
        end_patch(s, "AftDoorBar", *sorted((side * 23.0, side * 35.0)), -6.0, -3.6, HEAD_END + 0.02, 1, "warn")
    end_patch(s, "AftSlit", -34.0, 34.0, 17.0, 17.9, HEAD_END, 1, "window")
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        for i in range(4):
            slope_panel(s, "BowLouvre", *sorted((side * 25.0, side * 35.0)), -97.0 + i * 2.6, -96.0 + i * 2.6,
                        1, "second", 0.1)
        for i in range(5):
            top_patch(s, "RoofRib", *sorted((side * 26.0, side * 42.0)), 22.04, -77.0 + i * 4.6,
                      -75.8 + i * 4.6, "dark")


def office(s):
    """Drawing office on the roof of the head, with a dish and two masts."""
    s.loft("Office", [(-80.0, 13.0, 21.5, 27.0, 3.0), (-74.0, 18.0, 21.5, 32.0, 5.0),
                      (-58.0, 18.0, 21.5, 32.0, 5.0), (-53.0, 14.0, 21.5, 29.0, 4.0)], "second")
    for side in (-1, 1):
        side_strip(s, "OfficeGlass", side * 18.0, side, 26.4, -73.0, -59.0, 1.6, "window")
    if s.lod == "LOD2":
        return
    top_patch(s, "OfficeRoof", -11.0, 11.0, 32.0, -72.0, -60.0, "accent")
    top_patch(s, "OfficeHatch", -8.0, 8.0, 32.02, -70.0, -62.0, "dark")
    for side in (-1, 1):
        s.between("Mast", (side * 12.0, 31.0, -57.0), (side * 12.0, 40.0, -55.0), 0.4, "dark")
        s.box("MastLamp", (side * 12.0, 40.4, -54.9), (1.0, 1.0, 1.0), "engine")
    if s.lod == "LOD0":
        s.cyl("DishFoot", (0.0, 33.0, -58.0), 0.9, 2.6, "dark", axis="Y", segments=6)
        s.cyl("Dish", (0.0, 34.8, -58.0), 4.6, 1.2, "hull", axis="Y", radius_top=5.4, segments=10)


def dock_walls(s):
    """The two walls of the slipway with their light bands."""
    sections = WALLS if s.lod != "LOD2" else (WALLS[0], WALLS[2], WALLS[3])
    for side in (-1, 1):
        s.loft("DockWall", [(z, hx, low, high, chamfer, side * WALL_X) for z, hx, low, high, chamfer in sections],
               "shell")
        # Coaming along the inner edge, crane rail for the portals.
        s.box("Coaming", (side * LEG_X, WALL + 0.1, 24.0), (5.0, 1.6, 144.0), "second")
        outer, inner = side * OUTER, side * INNER
        # Pilasters carry the portal cranes down the flank.
        lip = OUTER + 0.9
        rib = [(OUTER - 5.0, -28.6), (OUTER - 2.7, -28.6), (lip, -25.0), (lip, LEAN_LOW), (lip, 7.0),
               (OUTER - 2.9, 10.8), (OUTER - 5.0, 10.8), (OUTER - 5.0, LEAN_LOW)]
        rib = [(side * x, y) for x, y in rib]
        for z in ARCHES if s.lod != "LOD2" else ():
            extrude(s, "Pilaster", rib if side > 0 else rib[::-1], z - 2.5, z + 2.5, "second")
            if s.lod != "LOD2":
                for y0, y1 in ((-20.0, LEAN_LOW), (LEAN_LOW, 2.0)):
                    side_strip(s, "PilasterLine", side * lip, side, (y0 + y1) / 2, z - 0.6, z + 0.6, y1 - y0,
                               "accent")
        side_strip(s, "WallLine", outer, side, 2.6, -18.0, 95.0, 1.4, "accent")
        if s.lod == "LOD2":
            side_strip(s, "WallSlit", outer, side, -5.0, -16.0, 92.0, 1.0, "window")
            side_strip(s, "SlipSlit", inner, -side, -4.0, -44.0, 92.0, 1.2, "window")
            continue
        for z0, z1 in ((-14.0, 8.0), (38.0, 62.0), (80.0, 92.0)):
            side_strip(s, "WallSlit", outer, side, -3.0, z0, z1, 0.8, "window")
        side_strip(s, "WallBand", outer, side, -13.0, -18.0, 95.0, 5.0, "dark")
        for z0 in (-44.0, -18.0, 8.0, 34.0, 60.0, 82.0):
            side_strip(s, "SlipSlit", inner, -side, -3.0, z0, z0 + 14.0, 0.9, "window")
        # Launch mouth: hazard collar and signal lamps.
        for i in range(3):
            end_patch(s, "MouthStripe", *sorted((side * (42.8 + i * 2.8), side * (44.4 + i * 2.8))), -18.0, -13.0,
                      MOUTH, 1, "warn")
        end_patch(s, "MouthLamp", *sorted((side * 43.0, side * 50.0)), -3.4, -1.8, MOUTH, 1, "engine")
        if s.lod != "LOD0":
            continue
        for i in range(9):
            z = -38.0 + i * 15.0
            side_strip(s, "Buttress", inner, -side, -8.0, z, z + 2.0, 11.0, "second")
        for i in range(12):
            top_patch(s, "WalkLamp", side * LEG_X - 0.7, side * LEG_X + 0.7, WALL + 0.9, -40.0 + i * 11.6,
                      -38.4 + i * 11.6, "window")


def slip_deck(s):
    """Floor of the slipway: launch rails, lane lamps, cradles under the ship."""
    s.box("SlipDeck", (0.0, (KEEL + DECK) / 2, (HEAD_END - 1.0 + DECK_END) / 2),
          (2 * INNER + 2.0, DECK - KEEL, DECK_END - HEAD_END + 1.0), "second")
    for side in (-1, 1):
        top_patch(s, "LaunchRail", side * 9.0 - 1.0, side * 9.0 + 1.0, DECK, HEAD_END, DECK_END, "dark")
        top_patch(s, "DeckLine", side * 23.0 - 0.6, side * 23.0 + 0.6, DECK, HEAD_END, DECK_END - 6.0, "accent")
    stripes(s, "LipStripe", -INNER, INNER, -17.0, DECK_END, 3.4, 1, 6 if s.lod == "LOD2" else 20)
    cradles = (-28.0, -6.0, 16.0, 41.0, 61.0, 81.0)
    for z in cradles if s.lod != "LOD2" else cradles[1::2]:
        s.box("Cradle", (0.0, DECK + 2.0, z), (26.0 if z < 70 else 16.0, 4.2, 4.0), "dark")
        if s.lod == "LOD0":
            for side in (-1, 1):
                s.box("CradleChock", (side * (11.0 if z < 70 else 6.4), DECK + 4.6, z), (3.0, 1.6, 4.4), "warn")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        for i in range(10 if s.lod == "LOD0" else 5):
            z = -42.0 + i * (15.0 if s.lod == "LOD0" else 30.0)
            top_patch(s, "DeckLamp", side * 34.0 - 0.8, side * 34.0 + 0.8, DECK, z, z + 3.0, "window")


def ship_on_stocks(s):
    """The hull under construction: plated aft, bare frames towards the mouth."""
    s.loft("NewHull", [(-38.0, 14.0, -7.0, 9.0, 4.0), (-24.0, 20.0, -10.0, 12.0, 6.0),
                       (22.0, 20.0, -10.0, 12.0, 6.0), (26.0, 19.4, -10.0, 11.0, 6.0)], "hull")
    s.loft("NewBridge", [(-20.0, 6.0, 11.5, 15.0, 1.5), (-14.0, 8.0, 11.5, 19.0, 2.5),
                         (-2.0, 8.0, 11.5, 19.0, 2.5), (2.0, 5.0, 11.5, 14.0, 1.5)], "second")
    for side in (-1, 1):
        s.cyl("NewNozzle", (side * 7.0, 0.0, -41.6), 4.4, 8.0, "dark", radius_top=3.2, segments=8)
        side_strip(s, "Primer", side * 20.0, side, 0.0, -10.0, 6.0, 9.0, "primer")
    top_patch(s, "Primer", -12.0, 1.0, 12.0, 6.0, 20.0, "primer")
    for side in (-1, 1):
        x = side * 22.5
        s.loft("NewPod", [(-34.0, 3.0, -5.0, 3.0, 1.5, x), (-26.0, 4.0, -6.0, 5.0, 2.0, x),
                          (-4.0, 4.0, -6.0, 5.0, 2.0, x), (6.0, 2.0, -4.0, 1.0, 1.0, x - side * 1.5)], "second")
    # Plating grows from the keel upwards and forwards.
    s.loft("NewBelly", [(25.0, 19.3, -10.1, -2.0, 6.0), (38.0, 18.8, -10.1, -3.4, 6.0),
                        (47.0, 17.8, -10.1, -5.0, 5.0)], "hull")
    for x, y, z, height in ((19.0, 2.0, 30.5, 8.0), (-19.0, 3.0, 31.0, 6.0), (-18.6, 1.0, 40.5, 5.0),
                            (17.4, 0.0, 50.0, 6.0)):
        s.box("PatchPlate", (x, y, z), (0.9, height, 8.0), "hull" if x > 0 else "primer")
    if s.lod != "LOD2":
        for z, hx, _, high in FRAMES[:4:2]:
            s.box("DeckBeam", (0.0, high - 0.5, z), (2 * hx - 1.0, 1.0, 1.0), "primer")
    s.box("Keel", (0.0, -9.0, 60.0), (3.4, 2.0, 68.0), "primer")
    frames = FRAMES if s.lod == "LOD0" else FRAMES[::2] if s.lod == "LOD1" else FRAMES[1::2]
    for z, hx, low, high in frames:
        rim = 1.6 if s.lod != "LOD2" else 2.2
        c = min(6.0, hx * 0.45)
        extrude(s, "Frame", [(-hx + c, low), (hx - c, low), (hx, low + c), (hx, high), (hx - rim, high),
                             (hx - rim, low + c + 0.6), (hx - c - 0.6, low + rim), (-hx + c + 0.6, low + rim),
                             (-hx + rim, low + c + 0.6), (-hx + rim, high), (-hx, high), (-hx, low + c)],
                z - 0.8, z + 0.8, "primer" if z < 56 else "hull")
    for side in (-1, 1):
        # Stringers from the plating to the stem.
        points = [(side * 19.2, 3.0, 26.0)] + [(side * (hx - 0.6), 3.0, z) for z, hx, _, _ in FRAMES[2::2]]
        points.append((0.0, 3.0, 99.0))
        if s.lod != "LOD2":
            for a, b in zip(points, points[1:]):
                s.between("Stringer", a, b, 0.55, "hull")
            upper = [(side * (hx - 0.8), high, z) for z, hx, _, high in FRAMES[::3]]
            for a, b in zip(upper, upper[1:]):
                s.between("Gunwale", a, b, 0.55, "hull")
        else:
            s.between("Stringer", points[0], points[-1], 0.7, "hull")
    s.between("Stem", (0.0, -9.0, 93.0), (0.0, 7.0, 99.0), 1.2, "primer")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        side_strip(s, "NewPorts", side * 20.0, side, 6.8, -22.0, -12.0, 0.7, "dark")
        side_strip(s, "NewPorts", side * 20.0, side, 6.8, 9.0, 20.0, 0.7, "dark")
        # Welders at the edge of the plating.
        for y in (-3.0, 5.0):
            end_patch(s, "Weld", side * 17.0 - 0.6, side * 17.0 + 0.6, y - 0.6, y + 0.6, 26.0, 1, "engine")
    top_patch(s, "BridgeGlass", -6.0, 6.0, 19.0, -13.0, -10.0, "canopy")
    if s.lod != "LOD0":
        return
    for z in (-24.0, -8.0, 8.0, 21.0):
        top_patch(s, "Seam", -13.0, 13.0, 12.0, z, z + 0.6, "dark")
    for x, y, z in ((-7.0, 12.0, 24.0), (9.0, 12.0, 25.0), (0.0, -7.2, 31.0), (12.0, -6.0, 41.0)):
        s.box("Spark", (x, y + 0.4, z), (0.8, 0.8, 0.8), "window")


def cranes(s):
    """Three portal cranes over the slipway, joined by two top rails."""
    for z in ARCHES:
        extrude(s, "Portal", list(ARCH), z - ARCH_HALF, z + ARCH_HALF, "accent")
        for side in (-1, 1):
            s.box("PortalLeg", (side * LEG_X, (WALL - 0.5 + LEAN_HIGH) / 2, z),
                  (LEG_OUT - LEG_IN, LEAN_HIGH - WALL + 0.5, 2 * ARCH_HALF), "accent")
            if s.lod == "LOD2":
                continue
            s.box("PortalFoot", (side * LEG_X, WALL + 2.0, z), (5.4, 5.0, 2 * ARCH_HALF + 3.0), "dark")
            for face in (-1, 1):
                end_patch(s, "PortalSlit", side * LEG_X - 0.45, side * LEG_X + 0.45, 18.0, 36.0,
                          z + face * ARCH_HALF, face, "window")
                if s.lod == "LOD0":
                    stripes(s, "PortalHazard", *sorted((side * (LEG_IN + 0.4), side * (LEG_OUT - 0.4))), 15.4,
                            z + face * ARCH_HALF, 2.4, face, 4)
                    end_patch(s, "PortalKnee", *sorted((side * 30.0, side * 34.0)), 48.4, 51.6,
                              z + face * ARCH_HALF, face, "dark")
        if s.lod != "LOD2":
            top_patch(s, "BeamLamp", -29.0, -12.0, 48.0, z - 0.6, z + 0.6, "window", up=-1)
            top_patch(s, "BeamLamp", 12.0, 29.0, 48.0, z - 0.6, z + 0.6, "window", up=-1)
    for side in (-1, 1):
        s.box("TopRail", (side * 33.0, 55.2, (ARCHES[0] + ARCHES[2]) / 2),
              (3.0, 3.0, ARCHES[2] - ARCHES[0] + 2 * ARCH_HALF + 3.0), "second")
    # Trolleys with their loads: a hull plate and the next frame.
    s.box("Trolley", (14.0, 46.0, ARCHES[0]), (10.0, 4.2, 7.0), "dark")
    s.box("Plate", (14.0, 23.0, ARCHES[0]), (15.0, 1.4, 11.0), "hull")
    s.box("Trolley", (-12.0, 46.0, ARCHES[2]), (10.0, 4.2, 7.0), "dark")
    s.box("Girder", (-12.0, 32.0, ARCHES[2]), (15.0, 2.4, 2.4), "primer")
    if s.lod == "LOD2":
        return
    for x in (9.0, 19.0):
        s.between("Cable", (14.0 + (x - 14.0) * 0.4, 44.0, ARCHES[0]), (x, 23.6, ARCHES[0]), 0.25, "dark")
    for x in (-17.0, -7.0):
        s.between("Cable", (-12.0 + (x + 12.0) * 0.4, 44.0, ARCHES[2]), (x, 33.0, ARCHES[2]), 0.25, "dark")
    top_patch(s, "PlateMark", 8.0, 20.0, 23.7, ARCHES[0] - 1.0, ARCHES[0] + 1.0, "warn")


def open_frame(s, x, y, z0, z1, half, paint):
    """A container frame without its skin."""
    height = 2 * half
    for z in (z0, (z0 + z1) / 2, z1):
        if z == (z0 + z1) / 2 and s.lod != "LOD0":
            continue
        for side in (-1, 1):
            s.box("FramePost", (x + side * half, y + half, z), (0.9, height, 0.9), paint)
        s.box("FrameBar", (x, y + height, z), (height + 0.9, 0.9, 0.9), paint)
    for side in (-1, 1):
        for level in (y + 0.45, y + height):
            s.box("FrameRail", (x + side * half, level, (z0 + z1) / 2), (0.9, 0.9, z1 - z0), paint)


def crate(s, x, y, z0, z1, half, paint):
    """A finished container on the line."""
    s.box("LineBox", (x, y + half, (z0 + z1) / 2), (2 * half, 2 * half, z1 - z0), paint)
    if s.lod == "LOD2":
        return
    for z in (z0 + 1.6, (z0 + z1) / 2, z1 - 1.6):
        top_patch(s, "LineRib", x - half, x + half, y + 2 * half, z - 0.5, z + 0.5, "dark")
        for side in (-1, 1):
            side_strip(s, "LineRib", x + side * half, side, y + half, z - 0.5, z + 0.5, 2 * half, "dark")


def container_line(s):
    """Press hall, bare frame, plating, paint booth and two finished boxes."""
    x, floor, half = LINE_X, WALL + 1.2, LINE_HALF
    s.box("LineDeck", (x, WALL + 0.55, 31.5), (10.8, 1.3, 139.0), "dark")
    # Press hall: the sheets become frames.
    s.loft("PressHall", [(-37.0, 4.8, WALL, 22.0, 2.5, x + 0.1), (-32.0, 5.1, WALL, 25.0, 2.5, x + 0.1),
                         (-12.0, 5.1, WALL, 25.0, 2.5, x + 0.1)], "second")
    end_patch(s, "PressMouth", x - 3.6, x + 3.6, floor, floor + 9.0, -12.0, 1, "window")
    side_strip(s, "PressSlit", x + 5.2, 1, 19.0, -31.0, -15.0, 0.9, "window")
    s.cyl("PressStack", (x + 1.5, 27.0, -28.0), 1.6, 5.0, "dark", axis="Y", segments=8)
    if s.lod == "LOD2":
        crate(s, x, floor, -6.0, 40.0, half, "hull")
        crate(s, x, floor, 56.0, 98.0, half, "accent")
        s.box("PaintBooth", (x, 24.0, 48.0), (11.4, 5.0, 7.0), "second")
        return
    open_frame(s, x, floor, -7.0, 13.0, half, "primer")
    # Plating: the frame gets its floor and its far wall.
    open_frame(s, x, floor, 20.0, 40.0, half, "hull")
    s.box("SkinFloor", (x, floor + 0.5, 30.0), (2 * half, 1.0, 20.0), "hull")
    s.box("SkinWall", (x + half, floor + half, 26.0), (0.6, 2 * half, 12.0), "hull")
    # Paint booth: a short portal with a glow inside.
    for side in (-1, 1):
        s.box("BoothLeg", (x + side * 5.25, floor + 6.0, 48.0), (1.0, 13.0, 7.0), "second")
        side_strip(s, "BoothGlow", x + side * 4.75, -side, floor + 6.0, 45.6, 50.4, 9.0, "engine")
    s.box("BoothRoof", (x, floor + 13.6, 48.0), (11.5, 2.6, 7.6), "accent")
    crate(s, x, floor, 56.0, 76.0, half, "accent")
    crate(s, x, floor, 79.0, 99.0, half, "teal")
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        top_patch(s, "Rollers", x + side * 3.4 - 0.6, x + side * 3.4 + 0.6, floor, -12.0, 101.0, "hull")
    # Welding arm reaching over the plating station from the outer edge.
    s.box("ArmFoot", (x + 4.7, floor + 1.0, 35.0), (2.0, 2.0, 3.0), "dark")
    s.between("ArmLower", (x + 4.7, floor + 1.6, 35.0), (x + 4.2, 24.6, 33.0), 0.8, "warn")
    s.between("ArmUpper", (x + 4.2, 24.6, 33.0), (x - 0.5, 23.0, 30.0), 0.7, "warn")
    s.box("ArmHead", (x - 0.5, 22.4, 30.0), (1.6, 1.8, 1.6), "dark")
    s.box("ArmSpark", (x - 0.5, 21.2, 30.0), (0.8, 0.8, 0.8), "engine")


def wall_top(s):
    """Yard master's tower and the plate store on the left (-X) wall."""
    x = YARD_X
    s.loft("TowerShaft", [(-4.0, 3.5, WALL, 23.0, 1.8, x), (12.0, 3.5, WALL, 23.0, 1.8, x)], "second")
    s.loft("TowerCab", [(-6.0, 3.8, 22.0, 29.0, 2.0, x), (-2.0, 5.5, 21.0, 31.0, 2.4, x),
                        (10.0, 5.5, 21.0, 31.0, 2.4, x), (14.0, 3.8, 22.0, 29.0, 2.0, x)], "shell")
    for side in (-1, 1):
        side_strip(s, "CabGlass", x + side * 5.5, side, 26.2, -1.0, 9.0, 2.2, "window")
    if s.lod != "LOD2":
        top_patch(s, "CabRoof", x - 3.0, x + 3.0, 31.0, -1.0, 9.0, "accent")
        s.between("CabMast", (x - 1.8, 30.5, 4.0), (x - 1.8, 38.0, 4.0), 0.35, "dark")
        s.box("CabLamp", (x - 1.8, 38.4, 4.0), (1.0, 1.0, 1.0), "warn")
    # Plate stacks and girders.
    stacks = ((37.0, 45.0, 6.0, "hull"), (47.0, 55.0, 4.2, "primer"), (57.0, 65.0, 5.4, "second"))
    for z0, z1, height, paint in stacks:
        s.box("PlateStack", (x, WALL + height / 2, (z0 + z1) / 2), (10.0, height, z1 - z0), paint)
        if s.lod == "LOD0":
            for level in range(1, int(height / 1.4)):
                side_strip(s, "PlateGap", x - 5.0, -1, WALL + level * 1.4, z0, z1, 0.25, "dark")
    if s.lod == "LOD2":
        s.box("Girders", (x, WALL + 2.0, 90.0), (10.0, 4.0, 15.0), "primer")
        return
    for dx in (-4.2, -1.4, 1.4, 4.2):
        s.box("Girder", (x + dx, WALL + 1.2, 90.0), (1.6, 2.4, 15.0), "primer")
    for dx in (-2.8, 0.0, 2.8):
        s.box("Girder", (x + dx, WALL + 3.6, 90.0), (1.6, 2.4, 15.0), "primer")


def magazine(s):
    """Material store under the deck; the freight cells sit on its aft face."""
    sections = STORE if s.lod != "LOD2" else (STORE[0], STORE[2], STORE[3])
    s.loft("Magazine", list(sections), "shell")
    for side in (-1, 1):
        side_strip(s, "StoreBand", side * FLANK, side, -41.0, 22.0, 61.0, 8.0, "dark")
        side_strip(s, "StoreSlit", side * (FLANK + 0.02), side, -41.0, 26.0, 57.0, 0.9, "window")
        top_patch(s, "StoreGlow", side * 22.0 - 0.9, side * 22.0 + 0.9, STORE_LOW, 34.0, 60.0, "engine", up=-1)
        # Hangers of the cell wall under the overhanging deck.
        for x in (15.0, 45.0):
            s.box("CellHanger", (side * x, (FIELD[1] + 7.0 + KEEL) / 2, 70.0),
                  (3.0, KEEL - FIELD[1] - 7.0, 4.0), "second")
    if s.lod == "LOD2":
        return
    end_patch(s, "StoreTop", -51.0, 51.0, -38.0, -29.0, STORE_END, 1, "dark")
    stripes(s, "StoreStripe", -46.0, 46.0, -33.5, STORE_END + 0.02, 2.0, 1, 26 if s.lod == "LOD0" else 13)
    for side in (-1, 1):
        top_patch(s, "StoreHatch", *sorted((side * 26.0, side * 44.0)), STORE_LOW, 22.0, 40.0, "dark", up=-1)
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        for i in range(5):
            s.box("BellyFin", (side * 12.0, STORE_LOW - 0.2, 40.0 + i * 5.0), (10.0, 1.2, 1.6), "dark")
        s.between("StorePipe", (side * 34.0, -27.4, -46.0), (side * 34.0, -27.4, -20.0), 1.6, "second")
        s.between("StorePipe", (side * 34.0, -27.4, -20.0), (side * 40.0, -34.0, 2.0), 1.6, "second")


def body(s):
    s.paint["shell"] = "#737C87"
    s.paint["primer"] = "#B4603C"
    s.paint["teal"] = "#3F7C86"
    head(s)
    office(s)
    dock_walls(s)
    slip_deck(s)
    ship_on_stocks(s)
    cranes(s)
    container_line(s)
    wall_top(s)
    magazine(s)
