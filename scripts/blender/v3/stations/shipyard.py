"""Werft (B, docs/station-design.md "Werft: Baudocks"): a gate head with the
drawing office and the yard master's cab on its roof and, behind it, three open
build docks: a large one on top (110 x 90 x 440 clear) and two small ones below
it (80 x 55 x 200 clear), each a row of yellow portals with tractor projectors.
No ship is part of the model; the game draws the hull under construction.  Every
dock has its drone hatches in the aft face of the head, right in front of it.
The container line and the plate store lie on the ledges beside the large dock,
the magazine with the material fork under the head.  Finished ships are pulled
aft out of their dock into one of the delivery berths beside the docks.

The whole station is written in final coordinates ("final": True)."""
from stations import common

ACCENT = "#D9A521"

FACE = -136.0              # front face of the gates
HEAD_END = -50.0           # aft face of the head, mouth of the docks
CLEAR_START = -49.0        # first free section behind the hatch frames
BIG_END, SMALL_END = 391.0, 151.0
# Free work volume of the docks: (low, high).
BIG_CLEAR = ((-55.0, -30.0, CLEAR_START), (55.0, 60.0, BIG_END))
SMALL_CLEAR = ((6.0, -97.0, CLEAR_START), (86.0, -42.0, SMALL_END))
BIG_Z = (12.0, 102.0, 196.0, 290.0, 384.0)   # portals of the large dock
SMALL_Z = (12.0, 78.0, 144.0)                # portals of the small docks
HALF = 3.0                 # half thickness of a portal along z
KEEL_LOW, KEEL_TOP = -41.0, -31.0            # slab between large and small docks
LEDGE_TOP = -38.0          # decks beside the large dock, under the quay berths
HATCH_SMALL, HATCH_LARGE = (5.0, 3.0), (12.0, 6.0)
SHAFT_SMALL, SHAFT_LARGE = 6.5, 14.0         # depth: drone length plus room

QUAYS = [{"x0": 66.0, "x1": 315.0, "y": 0.0, "z": -20.0},
         {"x0": -66.0, "x1": -315.0, "y": 0.0, "z": -20.0}]
FIELD = (0.0, -126.0, 10.0)
STORE_END = FIELD[2] - common.CELL_DEPTH     # aft face of the magazine

# (z, half width, bottom, top, chamfer) of the upper head and of the chin which
# carries the hatches of the small docks.
HEAD = ((FACE + 0.5, 53.0, -28.0, 36.0, 9.0), (-114.0, 63.0, -31.0, 54.0, 12.0),
        (-96.0, 63.0, -31.0, 61.0, 14.0), (HEAD_END, 63.0, -31.0, 61.0, 14.0))
CHIN = ((-104.0, 34.0, -62.0, -30.8, 8.0), (-84.0, 80.0, -99.0, -30.8, 14.0),
        (-68.0, 94.0, -104.0, -30.8, 12.0), (HEAD_END, 94.0, -104.0, -30.8, 12.0))
STORE = ((-76.0, 40.0, -116.0, -100.0, 6.0), (-60.0, 62.0, -134.0, -100.0, 9.0),
         (STORE_END, 62.0, -134.0, -100.0, 9.0))


def _mirror(point):
    return (-point[0], point[1], point[2])


def _hatch(kind, x, y):
    large = kind == "large"
    return {"kind": kind, "at": (x, y, HEAD_END), "out": (0, 0, 1),
            "size": HATCH_LARGE if large else HATCH_SMALL, "depth": SHAFT_LARGE if large else SHAFT_SMALL}


def _big_projectors():
    return [p for z in BIG_Z[::2] for p in ((55.8, 15.0, z, (-1, 0, 0)), (-55.8, 15.0, z, (1, 0, 0)),
                                            (0.0, 60.8, z, (0, -1, 0)), (0.0, -30.8, z, (0, 1, 0)))]


def _small_projectors(side):
    return [p for z in SMALL_Z[::2] for p in ((side * 86.8, -69.5, z, (-side, 0, 0)),
                                              (side * 4.8, -69.5, z, (side, 0, 0)),
                                              (side * 46.0, -97.8, z, (0, 1, 0)))]


def _small_dock(side, name):
    low, high = SMALL_CLEAR
    if side < 0:
        low, high = (-SMALL_CLEAR[1][0], low[1], low[2]), (-SMALL_CLEAR[0][0], high[1], high[2])
    return {"name": name, "size": "small", "centre": (side * 46.0, -69.5, (CLEAR_START + SMALL_END) / 2),
            "clear": (low, high), "out": (0, 0, 1), "exit": (side * 46.0, -69.5, 245.0),
            "hatches": [_hatch("small", side * x, -56.0) for x in (22.0, 34.0, 46.0, 58.0, 70.0)],
            "projectors": _small_projectors(side)}


# Dock 0 is the large one, 1 and 2 the small ones to +X and -X.  "exit" is where
# the centre of a finished ship is clear of the dock.
DOCKS = [
    {"name": "Grossdock", "size": "large", "centre": (0.0, 15.0, (CLEAR_START + BIG_END) / 2), "clear": BIG_CLEAR,
     "out": (0, 0, 1), "exit": (0.0, 15.0, 600.0),
     "hatches": [_hatch("small", -36.0, 44.0), _hatch("large", -18.0, 44.0), _hatch("small", 0.0, 44.0),
                 _hatch("large", 18.0, 44.0), _hatch("small", 36.0, 44.0)],
     "projectors": _big_projectors()},
    _small_dock(1, "Kleindock Steuerbord"),
    _small_dock(-1, "Kleindock Backbord"),
]


def _berth(name, size, centre, extent, stubs, at_x):
    side = 1 if centre[0] > 0 else -1
    return {"name": name, "class": size, "centre": centre, "size": extent, "heading": (0, 0, 1),
            "projectors": [(side * at_x, centre[1], z, (side, 0, 0)) for z in stubs]}


# Delivery berths of finished ships, held by the projectors on short stubs.  A
# ship lies there as it left its dock, bow to -Z, its bounding box centred on
# "centre" and inside "size".  "large" takes any ship up to the Horst, "medium"
# everything up to the Amboss.
UPPER_STUBS, LOWER_STUBS = (BIG_Z[1], BIG_Z[3]), (SMALL_Z[0], SMALL_Z[2])
DELIVERY = [_berth("Ausliefer A", "large", (115.0, 62.0, 178.0), (86.0, 64.0, 400.0), UPPER_STUBS, 71.0),
            _berth("Ausliefer B", "large", (-115.0, 62.0, 178.0), (86.0, 64.0, 400.0), UPPER_STUBS, 71.0),
            _berth("Ausliefer C", "medium", (138.0, -70.0, 66.0), (62.0, 36.0, 172.0), LOWER_STUBS, 104.4),
            _berth("Ausliefer D", "medium", (-138.0, -70.0, 66.0), (62.0, 36.0, 172.0), LOWER_STUBS, 104.4)]

# Projectors on the outside of the station.
OUTSIDE = [m for x, y, z, f in (
    (36.0, 32.0, FACE + 0.3, (0, 0, -1)),              # bow, above the gates
    (36.0, -26.0, FACE + 0.3, (0, 0, -1)),             # and below them
    (63.2, 28.0, -80.0, (1, 0, 0)),                    # head flanks
    (48.0, 61.2, -66.0, (0, 1, 0)),                    # head roof
    (40.0, -134.2, -28.0, (0, -1, 0)),                 # belly of the magazine
    (40.0, 68.2, BIG_Z[-1], (0, 1, 0)),                # end of the large dock
    (59.5, 20.0, BIG_Z[-1] + HALF + 0.2, (0, 0, 1)),
    (QUAYS[0]["x1"] + 0.2, 0.0, -28.0, (1, 0, 0)),     # quay tips
) for m in ((x, y, z, f), (-x, y, z, (-f[0], f[1], f[2])))]


def _sides(low, high):
    """A box and its mirror image in x."""
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


def _reserve():
    """Volumes the model must keep free: the docks, the delivery berths and the
    ways of a finished ship from its dock into a berth."""
    boxes = [dock["clear"] for dock in DOCKS]
    boxes += [(tuple(c - e / 2 for c, e in zip(b["centre"], b["size"])),
               tuple(c + e / 2 for c, e in zip(b["centre"], b["size"]))) for b in DELIVERY]
    boxes += [((-55.0, -30.0, BIG_END), (55.0, 60.0, 800.0))]          # out of the large dock
    boxes += _sides((6.0, -97.0, SMALL_END), (86.0, -42.0, 340.0))      # out of a small dock
    boxes += _sides((6.0, -90.0, 156.0), (169.0, -50.0, 340.0))         # across to C and D
    boxes += _sides((55.0, 30.0, BIG_END + 1.5), (158.0, 94.0, 800.0))  # across to A and B
    return boxes


def _hull():
    boxes = [
        # Head, chin and roof.
        ((-63.0, -31.0, -96.0), (63.0, 61.0, HEAD_END)),
        ((-61.0, -31.0, -114.0), (61.0, 54.0, -96.0)),
        ((-53.0, -28.0, FACE + 0.5), (53.0, 36.0, -114.0)),
        ((-94.0, -104.0, -68.0), (94.0, -31.0, HEAD_END)),
        ((-80.0, -99.0, -84.0), (80.0, -31.0, -68.0)),
        ((-45.0, -80.0, -104.0), (45.0, -31.0, -84.0)),
        ((-17.0, 61.0, -84.0), (17.0, 70.0, -56.0)),                # drawing office
        ((-44.0, 61.0, -74.0), (-32.0, 75.0, -62.0)),               # yard cab
        *_sides((56.0, -31.0, -52.0), (66.0, 10.0, -18.0)),         # quay roots
        # Keel, ledges with the container line (+X) and the plate store (-X).
        ((-64.0, KEEL_LOW, HEAD_END), (64.0, KEEL_TOP, SMALL_END)),
        *_sides((64.0, KEEL_LOW, HEAD_END), (80.0, LEDGE_TOP, SMALL_END)),
        ((68.0, LEDGE_TOP, -20.0), (79.0, -26.4, 148.0)),
        ((-79.0, LEDGE_TOP, 18.0), (-68.0, -31.0, 100.0)),
        *_sides((56.4, KEEL_LOW, SMALL_END), (63.4, KEEL_TOP, BIG_END + 1.0)),
        ((-6.0, KEEL_LOW, SMALL_END), (6.0, -33.0, BIG_END - 5.0)),
        # Longerons and top rails of the large dock.
        *_sides((57.0, 53.0, BIG_Z[0]), (62.0, 59.0, BIG_Z[-1])),
        *_sides((29.0, 68.0, BIG_Z[0]), (31.0, 71.0, BIG_Z[-1])),
        # Longerons of the small docks.
        ((-5.0, -104.0, -52.0), (5.0, -98.0, 147.0)),
        *_sides((87.0, -104.0, -52.0), (94.0, -98.0, 147.0)),
        *_sides((87.0, -48.0, -52.0), (94.0, KEEL_LOW, 147.0)),
        # Magazine.
        ((-62.0, -134.0, -60.0), (62.0, -100.0, STORE_END)),
        ((-46.0, -124.0, -76.0), (46.0, -100.0, -60.0)),
    ]
    for z in BIG_Z:
        z0, z1 = z - HALF, z + HALF
        boxes += _sides((56.0, KEEL_TOP, z0), (63.0, 61.0, z1))
        boxes.append(((-63.0, 61.0, z0), (63.0, 68.0, z1)))
        if z > SMALL_END:
            boxes.append(((-56.4, -40.0, z0), (56.4, KEEL_TOP, z1)))
    for z in SMALL_Z:
        z0, z1 = z - HALF, z + HALF
        boxes += _sides((87.0, -98.0, z0), (94.0, -48.0, z1))
        boxes.append(((-4.6, -98.0, z0), (4.6, KEEL_LOW, z1)))
        boxes += _sides((5.0, -104.0, z0), (87.0, -98.0, z1))
        boxes += _sides((80.0, KEEL_LOW, z0), (88.0, LEDGE_TOP, z1))
    for z in UPPER_STUBS:
        boxes += _sides((63.0, 57.0, z - 3.5), (70.8, 67.0, z + 3.5))
    for z in LOWER_STUBS:
        boxes += _sides((94.0, -75.0, z - 3.5), (104.2, -65.0, z + 3.5))
    return boxes


LAYOUT = {
    "final": True,
    "gate": (0.0, 0.0, FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {"at": FIELD, "field": "large", "cells": common.cell_grid(0.0, FIELD[1], 8, 1, "comb"),
                 "emitters": 2},
    "turrets": [("M", 0.0, 61.3, -92.0), ("M", 0.0, -134.3, -34.0),
                common.quay_turret(QUAYS[0], "S", below=False), common.quay_turret(QUAYS[1], "S", below=False),
                common.quay_turret(QUAYS[0], "S", below=True), common.quay_turret(QUAYS[1], "S", below=True)],
    "projectors": (OUTSIDE + [p for dock in DOCKS for p in dock["projectors"]]
                   + [p for berth in DELIVERY for p in berth["projectors"]]),
    "hull": _hull(),
    "reserve": _reserve(),
    "docks": DOCKS,
    "delivery": DELIVERY,
    # Every hatch, for the checks (check_models.py) and the later export.
    "drones": [dict(hatch, dock=number) for number, dock in enumerate(DOCKS) for hatch in dock["hatches"]],
}


def build(s):
    common.assemble(s, LAYOUT, body)


# --------------------------------------------------------------------- helpers
def block(s, name, low, high, paint):
    return s.box(name, tuple((a + b) / 2 for a, b in zip(low, high)), tuple(b - a for a, b in zip(low, high)), paint)


def extrude(s, name, profile, z0, z1, paint):
    """A prism along z from an (x, y) polygon wound counter-clockwise (x right,
    y up)."""
    n = len(profile)
    vertices = [(x, y, z) for z in (z0, z1) for x, y in profile]
    faces = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
    faces += [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    s.mesh(name, vertices, faces, paint)


def side_strip(s, name, x, side, y, z0, z1, height, paint):
    """A strip on a flat face with normal +x (side=1) or -x (side=-1)."""
    common.decal(s, name, (x + side * 0.03, y, (z0 + z1) / 2.0), (0.0, height, z1 - z0), (side, 0, 0), paint)


def top_patch(s, name, x0, x1, y, z0, z1, paint, up=1):
    common.decal(s, name, ((x0 + x1) / 2.0, y + up * 0.03, (z0 + z1) / 2.0), (x1 - x0, 0.0, z1 - z0),
                 (0, up, 0), paint)


def end_patch(s, name, x0, x1, y0, y1, z, facing, paint):
    common.decal(s, name, ((x0 + x1) / 2.0, (y0 + y1) / 2.0, z + facing * 0.03), (x1 - x0, y1 - y0, 0.0),
                 (0, 0, facing), paint)


def stripes(s, name, x0, x1, y, z, height, facing, count):
    """Warning stripes along x on a face across z."""
    width = (x1 - x0) / count
    for i in range(count):
        end_patch(s, name, x0 + i * width, x0 + (i + 1) * width, y - height / 2, y + height / 2, z, facing,
                  "warn" if i % 2 == 0 else "dark")


def top_of_head(z):
    """Height of the roof of the head at z."""
    for a, b in zip(HEAD, HEAD[1:]):
        if z <= b[0]:
            return a[3] + (b[3] - a[3]) * (z - a[0]) / (b[0] - a[0])
    return HEAD[-1][3]


def slope_panel(s, name, x0, x1, z0, z1, paint, lift=0.08):
    """A flat panel on the sloping roof of the bow."""
    y0, y1 = top_of_head(z0) + lift, top_of_head(z1) + lift
    s.quad(name, [(x0, y1, z1), (x1, y1, z1), (x1, y0, z0), (x0, y0, z0)], paint)


# ------------------------------------------------------------------------ head
def hatches(s, part, listed):
    """Drone hatches in the aft face of `part`: a lined shaft and its frame; the
    two door leaves are drawn by the game."""
    for hatch in listed:
        (x, y, z), (width, height), depth = hatch["at"], hatch["size"], hatch["depth"]
        if s.lod == "LOD2":
            end_patch(s, "Mouth", x - width / 2, x + width / 2, y - height / 2, y + height / 2, z, 1, "dark")
            continue
        cutter = block(s, "Cutter", (x - width / 2, y - height / 2, z - depth),
                       (x + width / 2, y + height / 2, z + 1.0), "dark")
        common.carve(s, [part], cutter)
        inner, middle = z - depth, z - depth / 2
        end_patch(s, "ShaftBack", x - width / 2, x + width / 2, y - height / 2, y + height / 2, inner, 1, "dark")
        for side in (-1, 1):
            side_strip(s, "ShaftWall", x + side * width / 2, -side, y, inner, z - 0.02, height, "dark")
            top_patch(s, "ShaftWall", x - width / 2, x + width / 2, y + side * height / 2, inner, z - 0.02, "dark",
                      up=-side)
        end_patch(s, "ShaftLamp", x - 0.8, x + 0.8, y + height / 2 - 0.9, y + height / 2 - 0.5, inner + 0.05, 1,
                  "window")
        if s.lod == "LOD0":
            for side in (-1, 1):
                rail = x + side * (width / 2 - 0.3)
                top_patch(s, "ShaftRail", rail - 0.15, rail + 0.15, y - height / 2 + 0.03, inner, z, "accent")
        if s.lod == "LOD1":
            end_patch(s, "HatchLintel", x - width / 2, x + width / 2, y + height / 2, y + height / 2 + 0.6, z, 1,
                      "accent")
            continue
        for side in (-1, 1):
            s.box("HatchFrame", (x, y + side * (height / 2 + 0.3), z + 0.08), (width + 1.2, 0.6, 0.24), "accent")
            s.box("HatchPost", (x + side * (width / 2 + 0.3), y, z + 0.08), (0.6, height, 0.24), "accent")


def head(s):
    """The gate head with the wedge bow and the mouth wall of the docks."""
    shell = s.loft("Head", list(HEAD), "shell")
    cutter = block(s, "Cutter", (-37.15, -21.65, FACE - 4.0), (37.15, 21.65, FACE + common.GATE_DEPTH + 0.4), "dark")
    common.carve(s, [shell], cutter)
    hatches(s, shell, DOCKS[0]["hatches"])
    chin = s.loft("Chin", list(CHIN), "shell")
    hatches(s, chin, DOCKS[1]["hatches"] + DOCKS[2]["hatches"])
    bow, aft = FACE + 0.5, HEAD_END
    if s.lod == "LOD2":
        end_patch(s, "Sign", -24.0, 24.0, 30.0, 35.0, bow, -1, "accent")
        for side in (-1, 1):
            side_strip(s, "HeadBand", side * 63.0, side, 4.0, -94.0, -54.0, 4.0, "dark")
        return
    end_patch(s, "Sign", -26.0, 26.0, 29.8, 35.4, bow, -1, "dark")
    end_patch(s, "SignBar", -23.0, 23.0, 33.4, 34.4, bow - 0.02, -1, "accent")
    end_patch(s, "SignSlit", -16.0, 16.0, 31.0, 31.7, bow - 0.02, -1, "window")
    for side in (-1, 1):
        x0, x1 = sorted((side * 20.0, side * 36.0))
        slope_panel(s, "BowPlate", x0, x1, -132.0, -117.0, "dark")
        slope_panel(s, "BowSlot", x0 + 3.0, x1 - 3.0, -125.0, -123.6, "window", 0.12)
        slope_panel(s, "BowChevron", *sorted((side * 39.0, side * 43.0)), -132.0, -116.0, "accent")
        side_strip(s, "HeadSlit", side * 63.0, side, 38.0, -94.0, -58.0, 0.9, "window")
        side_strip(s, "HeadSlit", side * 63.0, side, 16.0, -100.0, -58.0, 0.9, "window")
        side_strip(s, "HeadBand", side * 63.0, side, 4.0, -108.0, -54.0, 5.0, "dark")
        side_strip(s, "HeadLine", side * 63.04, side, 7.6, -108.0, -54.0, 0.8, "accent")
        side_strip(s, "ChinSlit", side * 94.0, side, -52.0, -66.0, -52.0, 0.9, "window")
        side_strip(s, "ChinBand", side * 94.0, side, -86.0, -66.0, -52.0, 4.0, "dark")
        # Mouth wall: the edges of the large dock and the pips of the dock numbers.
        end_patch(s, "DockEdge", *sorted((side * 45.5, side * 47.0)), -27.0, 40.0, aft, 1, "accent")
        end_patch(s, "DockSlit", *sorted((side * 24.0, side * 42.0)), 16.0, 17.0, aft, 1, "window")
        end_patch(s, "DockSlit", *sorted((side * 30.0, side * 62.0)), -46.0, -45.2, aft, 1, "window")
    stripes(s, "MouthStripe", -44.0, 44.0, 36.6, aft, 1.6, 1, 22 if s.lod == "LOD0" else 11)
    for number, (x, y) in enumerate(((0.0, 52.0), (46.0, -67.0), (-46.0, -67.0)), 1):
        for i in range(number):
            left = x + (i - (number - 1) / 2) * 3.4
            end_patch(s, "DockPip", left - 1.2, left + 1.2, y - 1.2, y + 1.2, aft, 1, "window")
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        for i in range(5):
            top_patch(s, "RoofRib", *sorted((side * 24.0, side * 44.0)), 61.0, -82.0 + i * 5.0, -80.6 + i * 5.0,
                      "dark")


def roof(s):
    """Drawing office with its dish, and the cab of the yard master which looks
    down into the large dock."""
    s.loft("Office", [(-84.0, 12.0, 60.6, 66.0, 3.0), (-78.0, 17.0, 60.6, 70.0, 5.0),
                      (-61.0, 17.0, 60.6, 70.0, 5.0), (-56.0, 13.0, 60.6, 68.0, 4.0)], "second")
    for side in (-1, 1):
        side_strip(s, "OfficeGlass", side * 17.0, side, 64.6, -77.0, -62.0, 1.6, "window")
    x = -38.0
    s.loft("CabShaft", [(-72.0, 3.0, 60.6, 68.0, 1.0, x), (-64.0, 3.0, 60.6, 68.0, 1.0, x)], "second")
    s.loft("Cab", [(-74.0, 4.0, 67.5, 73.0, 1.6, x), (-70.0, 6.0, 66.5, 75.0, 2.0, x),
                   (-62.0, 5.6, 66.5, 75.0, 2.0, x)], "accent")
    end_patch(s, "CabGlass", x - 3.8, x + 3.8, 69.5, 73.0, -62.0, 1, "window")
    if s.lod == "LOD2":
        return
    top_patch(s, "OfficeRoof", -10.0, 10.0, 70.0, -76.0, -64.0, "accent")
    top_patch(s, "OfficeHatch", -7.0, 7.0, 70.03, -74.0, -66.0, "dark")
    for side in (-1, 1):
        s.between("Mast", (side * 11.0, 69.0, -60.0), (side * 11.0, 80.0, -58.0), 0.4, "dark")
        s.box("MastLamp", (side * 11.0, 80.4, -57.9), (1.0, 1.0, 1.0), "engine")
    if s.lod == "LOD0":
        s.cyl("DishFoot", (0.0, 71.0, -61.0), 0.9, 2.4, "dark", axis="Y", segments=6)
        s.cyl("Dish", (0.0, 72.8, -61.0), 4.0, 1.2, "hull", axis="Y", radius_top=4.8, segments=10)


def quay_roots(s):
    """Sponsons the quay wings grow out of, aft of the head."""
    for side in (-1, 1):
        s.loft("QuayRoot", [(-52.0, 5.0, -31.6, 10.0, 3.0, side * 61.0), (-30.0, 5.0, -31.6, 10.0, 3.0, side * 61.0),
                            (-18.0, 4.0, -31.6, 6.0, 2.4, side * 60.5)], "second")


# ----------------------------------------------------------------------- docks
def keel(s):
    """Slab between the large dock and the small ones, ledges beside it, and aft
    of the small docks the two girders which carry the large one further."""
    block(s, "Keel", (-64.0, KEEL_LOW, HEAD_END - 1.0), (64.0, KEEL_TOP, SMALL_END), "second")
    for side in (-1, 1):
        low, high = sorted((side * 63.6, side * 80.0))
        block(s, "Ledge", (low, KEEL_LOW + 0.05, HEAD_END - 0.8), (high, LEDGE_TOP, SMALL_END - 0.1), "shell")
        low, high = sorted((side * 56.4, side * 63.4))
        block(s, "Girder", (low, KEEL_LOW + 0.1, SMALL_END - 1.0), (high, KEEL_TOP - 0.05, BIG_END + 1.0), "shell")
        # Launch rails of the large dock.
        top_patch(s, "LaunchRail", side * 24.0 - 1.2, side * 24.0 + 1.2, KEEL_TOP, HEAD_END + 2.0, SMALL_END, "dark")
        top_patch(s, "DeckLine", side * 42.0 - 0.6, side * 42.0 + 0.6, KEEL_TOP, HEAD_END + 2.0, SMALL_END,
                  "accent")
    block(s, "AftSpine", (-6.0, KEEL_LOW + 0.2, SMALL_END - 1.0), (6.0, -33.0, BIG_END - 5.0), "second")
    for z in BIG_Z:
        if z > SMALL_END:
            block(s, "CrossBeam", (-56.6, -40.0, z - HALF + 0.1), (56.6, KEEL_TOP - 0.02, z + HALF - 0.1), "second")
    stripes(s, "LipStripe", -63.0, 63.0, -36.0, SMALL_END, 5.0, 1, 6 if s.lod == "LOD2" else 18)
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        step = 16.0 if s.lod == "LOD0" else 40.0
        z = -36.0
        while z < SMALL_END - 8.0:
            top_patch(s, "FloorLamp", side * 50.0 - 0.8, side * 50.0 + 0.8, KEEL_TOP, z, z + 3.0, "window")
            z += step
        z = SMALL_END + 8.0
        while z < BIG_END - 8.0:
            top_patch(s, "GirderLamp", side * 60.0 - 0.8, side * 60.0 + 0.8, KEEL_TOP - 0.05, z, z + 3.0,
                      "window")
            z += step
        side_strip(s, "KeelLine", side * 63.4, side, -35.0, SMALL_END + 1.0, BIG_END - 2.0, 1.2, "accent")


def large_dock(s):
    """Five portals with chamfered shoulders, corner longerons, two top rails."""
    profile = [(-63.0, -40.6), (-56.0, -40.6), (-56.0, 61.0), (56.0, 61.0), (56.0, -40.6), (63.0, -40.6),
               (63.0, 54.0), (49.0, 68.0), (-49.0, 68.0), (-63.0, 54.0)]
    for z in BIG_Z:
        extrude(s, "Portal", profile, z - HALF, z + HALF, "accent")
        if s.lod == "LOD2":
            continue
        for side in (-1, 1):
            side_strip(s, "PortalSlit", side * 63.0, side, 36.0, z - 0.7, z + 0.7, 26.0, "window")
            side_strip(s, "PortalLamp", side * 56.0, -side, 40.0, z - 0.5, z + 0.5, 16.0, "window")
            for face in (-1, 1):
                end_patch(s, "PortalHazard", *sorted((side * 56.6, side * 62.4)), -20.0, -17.0, z + face * HALF,
                          face, "dark")
                if s.lod == "LOD0":
                    end_patch(s, "PortalMark", *sorted((side * 56.6, side * 62.4)), -16.4, -15.0,
                              z + face * HALF, face, "hull")
        top_patch(s, "BeamLamp", -44.0, -14.0, 61.0, z - 0.6, z + 0.6, "window", up=-1)
        top_patch(s, "BeamLamp", 14.0, 44.0, 61.0, z - 0.6, z + 0.6, "window", up=-1)
    for side in (-1, 1):
        low, high = sorted((side * 57.0, side * 62.0))
        block(s, "Longeron", (low, 53.0, BIG_Z[0]), (high, 59.0, BIG_Z[-1]), "second")
        low, high = sorted((side * 29.0, side * 31.0))
        block(s, "TopRail", (low, 68.0 - 0.3, BIG_Z[0]), (high, 71.0, BIG_Z[-1]), "second")
        if s.lod != "LOD0":
            continue
        # Braces of the upper side wall, outside the free volume.
        for a, b in zip(BIG_Z, BIG_Z[1:]):
            middle = (a + b) / 2
            s.between("Brace", (side * 59.5, 34.0, a), (side * 59.5, 54.0, middle), 0.9, "second")
            s.between("Brace", (side * 59.5, 54.0, middle), (side * 59.5, 34.0, b), 0.9, "second")
    # Two travelling welders on the top rails.
    for z, x in ((60.0, 16.0), (244.0, -16.0)):
        if s.lod == "LOD2":
            continue
        block(s, "Trolley", (-32.0, 70.8, z - 3.0), (32.0, 73.0, z + 3.0), "dark")
        block(s, "Carriage", (x - 4.0, 65.0, z - 2.5), (x + 4.0, 70.9, z + 2.5), "accent")
        s.between("WelderArm", (x, 65.2, z), (x + 3.0, 62.0, z + 3.0), 0.6, "warn")
        s.box("WelderHead", (x + 3.0, 61.8, z + 3.0), (1.4, 1.0, 1.4), "engine")


def small_docks(s):
    """Spine between the two docks, outer longerons and three portals."""
    block(s, "Spine", (-5.0, -104.0, -52.0), (5.0, -98.0, 147.0), "second")
    for side in (-1, 1):
        low, high = sorted((side * 87.0, side * 94.0))
        block(s, "LowRail", (low, -104.0, -52.0), (high, -98.0, 147.0), "shell")
        block(s, "HighRail", (low, -48.0, -52.0), (high, KEEL_LOW - 0.05, 147.0), "shell")
        side_strip(s, "RailLine", side * 94.0, side, -101.0, -40.0, 140.0, 1.2, "accent")
        if s.lod != "LOD2":
            side_strip(s, "RailSlit", side * 94.0, side, -44.0, -30.0, 136.0, 0.9, "window")
            top_patch(s, "DockRail", side * 87.0 - 1.6, side * 87.0 + 1.6, -98.0, -46.0, 141.0, "dark")
        for z in SMALL_Z:
            z0, z1 = z - HALF, z + HALF
            low, high = sorted((side * 87.2, side * 93.6))
            block(s, "Portal", (low, -103.6, z0), (high, -41.3, z1), "accent")
            low, high = sorted((side * 4.0, side * 87.6))
            block(s, "FloorBeam", (low, -103.8, z0 + 0.2), (high, -98.0, z1 - 0.2), "accent")
            if s.lod == "LOD2":
                continue
            low, high = sorted((side * 79.6, side * 88.0))
            block(s, "Hanger", (low, KEEL_LOW + 0.02, z0 + 0.2), (high, LEDGE_TOP - 0.1, z1 - 0.2), "accent")
            side_strip(s, "PortalSlit", side * 93.6, side, -70.0, z - 0.7, z + 0.7, 30.0, "window")
            top_patch(s, "FloorLamp", *sorted((side * 14.0, side * 38.0)), -98.0, z - 0.6, z + 0.6, "window")
            top_patch(s, "FloorLamp", *sorted((side * 54.0, side * 78.0)), -98.0, z - 0.6, z + 0.6, "window")
            for face in (-1, 1):
                end_patch(s, "PortalMark", *sorted((side * 87.8, side * 93.0)), -90.0, -87.0, z + face * HALF,
                          face, "dark")
    for z in SMALL_Z:
        block(s, "SpinePost", (-4.6, -99.0, z - HALF + 0.3), (4.6, KEEL_LOW + 0.3, z + HALF - 0.3), "accent")
    if s.lod != "LOD0":
        return
    previous = HEAD_END
    for z in SMALL_Z:
        s.between("SpineBrace", (0.0, -98.5, previous), (0.0, -41.5, z - HALF), 1.0, "second")
        previous = z + HALF


def berth_stubs(s):
    """Short arms with a dark pad which hold a delivered ship."""
    for side in (-1, 1):
        for z in UPPER_STUBS:
            low, high = sorted((side * 62.6, side * 69.8))
            block(s, "Stub", (low, 59.0, z - 2.5), (high, 65.0, z + 2.5), "second")
            if s.lod == "LOD2":
                continue
            low, high = sorted((side * 69.4, side * 70.8))
            block(s, "StubPad", (low, 57.0, z - 3.5), (high, 67.0, z + 3.5), "dark")
        for z in LOWER_STUBS:
            low, high = sorted((side * 93.4, side * 103.0))
            block(s, "Stub", (low, -73.0, z - 2.5), (high, -67.0, z + 2.5), "second")
            if s.lod == "LOD2":
                continue
            low, high = sorted((side * 102.6, side * 104.2))
            block(s, "StubPad", (low, -75.0, z - 3.5), (high, -65.0, z + 3.5), "dark")


# ------------------------------------------------------------- yard equipment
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
    """Press hall, bare frame, plating, paint booth and two finished boxes on
    the right ledge.  Nothing rises into the berths of the quay above."""
    x, floor, half = 73.5, LEDGE_TOP + 0.8, 4.6
    block(s, "LineDeck", (x - 5.4, LEDGE_TOP - 0.1, -20.0), (x + 5.4, floor, 148.0), "dark")
    s.loft("PressHall", [(-18.0, 4.6, floor - 0.2, -29.0, 2.0, x), (-14.0, 5.1, floor - 0.2, -27.0, 2.5, x),
                         (8.0, 5.1, floor - 0.2, -27.0, 2.5, x)], "second")
    end_patch(s, "PressMouth", x - 3.4, x + 3.4, floor, floor + 6.5, 8.0, 1, "window")
    if s.lod == "LOD2":
        crate(s, x, floor, 14.0, 56.0, half, "hull")
        crate(s, x, floor, 76.0, 120.0, half, "accent")
        return
    side_strip(s, "PressSlit", x + 5.1, 1, -31.0, -13.0, 5.0, 0.9, "window")
    open_frame(s, x, floor, 14.0, 30.0, half, "primer")
    open_frame(s, x, floor, 36.0, 56.0, half, "hull")
    s.box("SkinFloor", (x, floor + 0.5, 46.0), (2 * half, 1.0, 20.0), "hull")
    s.box("SkinWall", (x + half, floor + half, 42.0), (0.6, 2 * half, 12.0), "hull")
    for side in (-1, 1):
        s.box("BoothLeg", (x + side * 5.25, floor + 4.8, 65.0), (1.0, 9.6, 7.0), "second")
        side_strip(s, "BoothGlow", x + side * 4.75, -side, floor + 4.6, 62.6, 67.4, 7.0, "engine")
    s.box("BoothRoof", (x, floor + 9.9, 65.0), (11.5, 1.2, 7.6), "accent")
    crate(s, x, floor, 76.0, 96.0, half, "accent")
    crate(s, x, floor, 100.0, 120.0, half, "teal")
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        top_patch(s, "Rollers", x + side * 3.4 - 0.6, x + side * 3.4 + 0.6, floor, 8.0, 146.0, "hull")
    s.box("ArmFoot", (x + 4.7, floor + 1.0, 52.0), (2.0, 2.0, 3.0), "dark")
    s.between("ArmLower", (x + 4.7, floor + 1.6, 52.0), (x + 4.2, -27.4, 50.0), 0.7, "warn")
    s.between("ArmUpper", (x + 4.2, -27.4, 50.0), (x - 0.5, -27.8, 46.0), 0.6, "warn")
    s.box("ArmSpark", (x - 0.5, -28.6, 46.0), (0.8, 0.8, 0.8), "engine")


def plate_store(s):
    """Plates and girders waiting on the left ledge."""
    x, floor = -73.5, LEDGE_TOP
    stacks = ((20.0, 30.0, 6.0, "hull"), (33.0, 43.0, 4.2, "primer"), (46.0, 56.0, 5.4, "second"))
    for z0, z1, height, paint in stacks:
        block(s, "PlateStack", (x - 5.0, floor - 0.1, z0), (x + 5.0, floor + height, z1), paint)
        if s.lod == "LOD0":
            for level in range(1, int(height / 1.4)):
                side_strip(s, "PlateGap", x - 5.0, -1, floor + level * 1.4, z0, z1, 0.25, "dark")
    if s.lod == "LOD2":
        block(s, "Girders", (x - 5.0, floor - 0.1, 64.0), (x + 5.0, floor + 4.0, 98.0), "primer")
        return
    for dx in (-4.2, -1.4, 1.4, 4.2):
        s.box("Girder", (x + dx, floor + 1.1, 72.0), (1.6, 2.4, 16.0), "primer")
        s.box("Girder", (x + dx * 0.7, floor + 1.1, 90.0), (1.4, 2.4, 14.0), "primer")


def magazine(s):
    """Material store under the head; the freight cells sit on its aft face."""
    s.loft("Magazine", list(STORE), "shell")
    for side in (-1, 1):
        side_strip(s, "StoreBand", side * 62.0, side, -117.0, -58.0, -18.0, 8.0, "dark")
        side_strip(s, "StoreSlit", side * 62.03, side, -117.0, -54.0, -22.0, 0.9, "window")
        top_patch(s, "StoreGlow", side * 24.0 - 0.9, side * 24.0 + 0.9, -134.0, -56.0, -22.0, "engine", up=-1)
    if s.lod == "LOD2":
        return
    end_patch(s, "StoreTop", -52.0, 52.0, -112.0, -103.0, STORE_END, 1, "dark")
    stripes(s, "StoreStripe", -48.0, 48.0, -107.5, STORE_END + 0.02, 2.0, 1, 26 if s.lod == "LOD0" else 13)
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        for i in range(4):
            s.box("BellyFin", (side * 12.0, -134.2, -54.0 + i * 5.0), (10.0, 1.2, 1.6), "dark")
        s.between("StorePipe", (side * 68.0, -96.0, -60.0), (side * 56.0, -112.0, -30.0), 1.6, "second")


def body(s):
    s.paint["shell"] = "#737C87"
    s.paint["primer"] = "#B4603C"
    s.paint["teal"] = "#3F7C86"
    head(s)
    roof(s)
    quay_roots(s)
    keel(s)
    large_dock(s)
    small_docks(s)
    berth_stubs(s)
    container_line(s)
    plate_store(s)
    magazine(s)
