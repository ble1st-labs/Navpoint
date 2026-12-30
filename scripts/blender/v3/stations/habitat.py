"""Habitat (docs/station-design.md H, §11, §12): the Schlund sits in the front of
one slim hub, hardly wider than the gates, a flat white medical chin under it;
two quay wings, the non-rotating freight fork (four cold, four comb cells) close
under the hub, above it the neck with the living ring and the garden crown with
three domes half sunk into it."""
import math

from stations import common

ACCENT = "#E8A06A"

# Paints of this station only (neutral shell, medical white and red, plants).
PAINTS = {"shell": "#858F99", "medic": "#E6EAE9", "red": "#C8332E", "leaf": "#4F8A4C"}

FACE = -60.0
QUAYS = [{"x0": 52.0, "x1": 252.0, "y": 0.0, "z": -6.0},      # Kai 1, dock wing
         {"x0": -52.0, "x1": -288.0, "y": 0.0, "z": -6.0}]    # Kai 2, liner wing
CELL_Y, TERMINAL_Z = -38.0, 40.0

# Octagonal lofts along Z: (z, half width, bottom, top, chamfer).
HUB = ((-59.5, 52.5, -17.0, 18.0, 7.0), (-46.0, 55.0, -23.0, 25.0, 10.0), (-28.0, 55.0, -27.0, 30.0, 13.0),
       (-20.0, 54.0, -27.7, 31.5, 14.0), (-6.0, 51.6, -29.0, 34.0, 15.0), (14.0, 44.0, -29.0, 34.0, 14.0),
       (30.0, 28.0, -24.0, 30.0, 11.0), (44.0, 16.0, -14.0, 22.0, 6.0))
# Cargo keel: carries the cell wall, which starts at z = TERMINAL_Z - 26.
KEEL = ((-44.0, 24.0, -34.0, -22.0, 5.0), (-24.0, 40.0, -41.0, -22.0, 7.0), (-6.0, 56.0, -44.0, -27.0, 6.0),
        (14.0, 56.0, -44.0, -27.0, 6.0))
# Medical chin under the gate.
CHIN = ((-59.5, 32.0, -31.0, -15.0, 5.0), (-46.0, 32.0, -34.0, -16.0, 7.0), (-28.0, 26.0, -35.0, -22.0, 7.0))
# Octagonal lofts along Y: (y, half width x, half width z, chamfer).
NECK = ((20.0, 30.0, 34.0, 14.0), (36.0, 22.0, 24.0, 10.0), (46.0, 15.0, 15.0, 6.0), (61.0, 15.0, 15.0, 6.0))
GARDEN = ((77.0, 46.0, 14.0, 9.0), (82.0, 60.0, 28.0, 15.0), (88.0, 60.0, 28.0, 15.0), (91.0, 54.0, 22.0, 12.0))
# (x, radius, height) of the domes on the crown.
DOMES = ((0.0, 22.0, 20.0), (-42.0, 15.0, 13.0), (42.0, 15.0, 13.0))
DOME_Y = 90.5

RING_Y, RING_R, RING_W, RING_H = 70.0, 90.0, 8.0, 6.0
TANK_X, TANK_Y = 40.0, -43.0
SPOKE_CAR = 50.0


def thick(i):
    """Stations of the ring (of 48) that belong to one of its eight modules."""
    return i % 6 in (1, 2, 3)


def ring_boxes():
    """One box per LOD0 segment of the living ring: short arcs keep them tight."""
    boxes = []
    for k in range(48):
        ends = [(math.tau * i / 48, 1.3 if thick(i % 48) else 1.0) for i in (k, k + 1)]
        points = [((RING_R + side * RING_W * f) * math.cos(a), (RING_R + side * RING_W * f) * math.sin(a))
                  for a, f in ends for side in (-1.0, 1.0)]
        xs, zs = [p[0] for p in points], [p[1] for p in points]
        half = RING_H * max(f for _, f in ends)
        boxes.append(((round(min(xs), 2), round(RING_Y - half, 2), round(min(zs), 2)),
                      (round(max(xs), 2), round(RING_Y + half, 2), round(max(zs), 2))))
    return boxes


def mirrored(x0, x1, y0, y1, z0, z1):
    return [((x0, y0, z0), (x1, y1, z1)), ((-x1, y0, z0), (-x0, y1, z1))]


def hub_boxes():
    boxes = []
    # Around the gate block: roof, floor and both flanks, the tunnel stays free.
    for z0, z1, x, low, high, flank in ((-59.5, -46.0, 51.5, -21.0, 23.0, 54.0),
                                        (-46.0, -28.0, 53.0, -26.0, 28.5, 55.0),
                                        (-28.0, -20.0, 52.5, -28.0, 31.0, 54.5)):
        boxes += [((-x, 10.0, z0), (x, high, z1)), ((-x, low, z0), (x, -10.0, z1))]
        boxes += mirrored(51.0, flank, -10.0, 10.0, z0, z1)
    boxes += [((-52.0, -28.0, -20.0), (52.0, 32.0, -6.0)),
              ((-47.0, -29.0, -6.0), (47.0, 34.0, 14.0)),
              # The tapering stern: a wide and a tall box per step follow the octagon.
              ((-40.0, -16.0, 14.0), (40.0, 22.0, 22.0)), ((-28.0, -28.0, 14.0), (28.0, 33.0, 22.0)),
              ((-34.0, -22.0, 14.0), (34.0, 28.0, 22.0)),
              ((-33.0, -14.0, 22.0), (33.0, 20.0, 30.0)), ((-22.0, -26.0, 22.0), (22.0, 31.0, 30.0)),
              ((-28.0, -20.0, 22.0), (28.0, 26.0, 30.0)),
              ((-26.0, -12.0, 30.0), (26.0, 19.0, 36.0)), ((-18.0, -21.0, 30.0), (18.0, 28.0, 36.0)),
              ((-20.0, -15.0, 36.0), (20.0, 23.0, 44.0))]
    return boxes


def body_boxes():
    boxes = hub_boxes()
    # Brow and sill over and under the gate frame.
    boxes += [((-52.0, 13.0, FACE - 4.6), (52.0, 17.0, -59.5)), ((-52.0, -15.0, FACE - 3.0), (52.0, -10.4, -59.5))]
    # Water tanks half sunk into the belly.
    boxes += mirrored(TANK_X - 6.0, TANK_X + 6.0, TANK_Y - 7.0, TANK_Y, -13.0, 13.0)
    # Chin, keel and the supply trunk between the two cell blocks.
    # (Split just above the emitters of the chin, which leans back under them.)
    boxes += [((-30.0, -33.0, -59.5), (30.0, -23.9, -46.0)), ((-30.0, -23.9, -59.5), (30.0, -17.0, -46.0)),
              ((-31.0, -35.0, -46.0), (31.0, -21.0, -28.0)),
              ((-32.0, -37.0, -36.0), (32.0, -23.0, -26.0)), ((-41.0, -42.0, -26.0), (41.0, -27.0, -18.0)),
              ((-50.0, -43.0, -18.0), (50.0, -27.0, -6.0)), ((-55.0, -44.0, -6.0), (55.0, -27.0, 14.0)),
              ((-3.0, -45.0, 14.0), (3.0, -27.0, 37.0))]
    # Fairings of the quay roots (low: the gate stretch makes y five times higher).
    boxes += mirrored(54.0, 62.0, -2.0, 2.0, -44.0, -8.0)
    # Neck, bearing and hub of the ring.
    boxes += [((-24.0, 32.0, -27.0), (24.0, 42.0, 27.0)), ((-15.0, 42.0, -15.0), (15.0, 60.0, 15.0)),
              ((-18.0, 60.0, -18.0), (18.0, 66.0, 18.0)), ((-16.0, 66.0, -16.0), (16.0, 77.0, 16.0))]
    # Garden crown and domes.
    boxes += [((-52.0, 77.0, -21.0), (52.0, 82.0, 21.0)), ((-60.0, 82.0, -14.0), (60.0, 89.0, 14.0)),
              ((-46.0, 82.0, -27.0), (46.0, 89.0, 27.0)),
              ((-54.0, 82.0, -21.0), (54.0, 89.0, 21.0)),
              ((-54.0, 89.0, -22.0), (54.0, 91.0, 22.0)), ((-21.0, 91.0, -14.0), (21.0, 101.0, 14.0)),
              ((-14.0, 91.0, -21.0), (14.0, 101.0, 21.0)),
              ((-17.0, 101.0, -11.0), (17.0, 108.0, 11.0)),
              ((-11.0, 101.0, -17.0), (11.0, 108.0, 17.0)), ((-8.0, 108.0, -8.0), (8.0, 112.8, 8.0))]
    boxes += mirrored(28.0, 56.0, 91.0, 98.0, -14.0, 14.0)
    boxes += mirrored(33.0, 51.0, 98.0, 104.0, -9.0, 9.0)
    boxes.append(((-43.0, 104.0, -1.0), (-41.0, 120.5, 1.0)))  # mast
    # Spokes along the four axes, their lift cars, and the ring itself.
    boxes += mirrored(15.0, 80.0, 67.0, 73.0, -3.0, 3.0)
    boxes += [((-3.0, 67.0, 15.0), (3.0, 73.0, 80.0)), ((-3.0, 67.0, -80.0), (3.0, 73.0, -15.0))]
    for x, z in ((SPOKE_CAR, 0.0), (-SPOKE_CAR, 0.0), (0.0, SPOKE_CAR), (0.0, -SPOKE_CAR)):
        boxes.append(((x - 4.2, 66.0, z - 4.2), (x + 4.2, 74.0, z + 4.2)))
    return boxes + ring_boxes()


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 8,
    "quays": QUAYS,
    "rake": 0.0, "taper": 0.0,  # leaning would pinch the living ring and squash its domes
    "terminal": {"at": (0.0, CELL_Y, TERMINAL_Z), "field": "large", "emitters": 2,
                 "cells": common.cell_grid(-32.5, CELL_Y, 4, 1, "cold")
                 + common.cell_grid(32.5, CELL_Y, 4, 1, "comb")},
    # Poles on the crown and under the keel, one more on each quay tip.
    "turrets": [("S", 0.0, 112.9, 0.0), ("S", 0.0, -44.3, 2.0),
                common.quay_turret(QUAYS[0], "S", below=False), common.quay_turret(QUAYS[1], "S", below=True)],
    "projectors": [(26.0, -24.0, -59.7, (0, 0, -1)), (-26.0, -24.0, -59.7, (0, 0, -1)),
                   (55.2, 10.0, -37.0, (1, 0, 0)), (-55.2, 10.0, -37.0, (-1, 0, 0)),
                   (60.2, 85.0, 0.0, (1, 0, 0)), (-60.2, 85.0, 0.0, (-1, 0, 0)),
                   (42.0, 91.2, 19.0, (0, 1, 0)), (-42.0, 91.2, -19.0, (0, 1, 0)),
                   (22.0, -44.2, 4.0, (0, -1, 0)), (-22.0, -44.2, 4.0, (0, -1, 0)),
                   (0.0, 6.0, 44.2, (0, 0, 1))],
    "hull": body_boxes(),
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    s.paint.update(PAINTS)
    hub(s)
    stern(s)
    keel(s)
    tanks(s)
    medical_chin(s)
    quay_roots(s)
    neck(s)
    ring(s)
    crown(s)


# ----------------------------------------------------------------------- helpers
def section(sections, z):
    """(half width, bottom, top, chamfer) of a loft along Z at z."""
    for a, b in zip(sections, sections[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            ends = [(row[1], row[2], row[3], min(row[4], row[1] * 0.45, (row[3] - row[2]) / 2 * 0.45))
                    for row in (a, b)]
            return tuple(u + (v - u) * t for u, v in zip(*ends))
    raise ValueError(f"z={z} is outside the loft")


def spans(sections, z0, z1):
    """z0..z1 split at the sections of a loft."""
    cuts = [z0] + [row[0] for row in sections if z0 < row[0] < z1] + [z1]
    return list(zip(cuts, cuts[1:]))


def flank(s, sections, z0, z1, y, height, paint, lift=0.08):
    """A narrow strip on both flanks of a loft."""
    for a, b in spans(sections, z0, z1):
        xa, xb = section(sections, a)[0] + lift, section(sections, b)[0] + lift
        low, high = y - height / 2, y + height / 2
        for side in (-1, 1):
            corners = [(side * xa, low, a), (side * xa, high, a), (side * xb, high, b), (side * xb, low, b)]
            s.quad("Slit" if paint == "window" else "Stripe", corners if side > 0 else corners[::-1], paint)


def strake(s, sections, z0, z1, upper, share, paint, lift=0.14):
    """A strip in the middle of a chamfer face, both sides."""
    for a, b in spans(sections, z0, z1):
        ends = []
        for z in (a, b):
            hx, low, high, c = section(sections, z)
            edge, flat = (hx, high - c if upper else low + c), (hx - c, high if upper else low)
            up = 1.0 if upper else -1.0
            ends.append([(edge[0] + (flat[0] - edge[0]) * t + lift * 0.7,
                          edge[1] + (flat[1] - edge[1]) * t + up * lift * 0.7, z) for t in share])
        for side in (-1, 1):
            corners = [(side * p[0], p[1], p[2]) for p in (ends[0][0], ends[0][1], ends[1][1], ends[1][0])]
            forward = (side > 0) != upper
            s.quad("Strake", corners if forward else corners[::-1], paint)


def octagon(hx, hz, chamfer, y):
    c = min(chamfer, hx * 0.6, hz * 0.6)
    return [(hx, y, hz - c), (hx, y, -hz + c), (hx - c, y, -hz), (-hx + c, y, -hz), (-hx, y, -hz + c),
            (-hx, y, hz - c), (-hx + c, y, hz), (hx - c, y, hz)]


def loft_y(s, name, sections, paint):
    """A closed octagonal hull lofted along Y."""
    vertices = [p for y, hx, hz, c in sections for p in octagon(hx, hz, c, y)]
    faces = [tuple(range(7, -1, -1))]
    for row in range(len(sections) - 1):
        a, b = row * 8, row * 8 + 8
        faces += [(a + k, a + (k + 1) % 8, b + (k + 1) % 8, b + k) for k in range(8)]
    faces.append(tuple(range(len(vertices) - 8, len(vertices))))
    return s.mesh(name, vertices, faces, paint)


def band(s, name, y, height, hx, hz, chamfer, paint):
    """A thin octagonal collar."""
    return loft_y(s, name, ((y - height / 2, hx, hz, chamfer), (y + height / 2, hx, hz, chamfer)), paint)


# -------------------------------------------------------------------------- hull
def hub(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    shell = s.loft("Hub", HUB, "shell")
    common.carve_gate(s, LAYOUT, shell)
    strake(s, HUB, -59.0, 43.5, True, (0.2, 0.62), "accent")
    # Heavy brow and sill above and below the gate frame.
    # The brow stays above the header of the gate block and its top numbers.
    for name, y0, y1, reach in (("Brow", 13.0, 17.0, 4.6), ("Sill", -15.0, -10.4, 3.0)):
        near, far = (y0, y1 - 2.6) if y0 > 0 else (y0 + 2.6, y1)
        front, back = FACE - reach, FACE + 2.0
        vertices = [(-50.0, near, front), (50.0, near, front), (50.0, far, front), (-50.0, far, front),
                    (-52.4, y0, back), (52.4, y0, back), (52.4, y1, back), (-52.4, y1, back)]
        faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (3, 7, 6, 2), (0, 4, 7, 3), (1, 2, 6, 5)]
        s.mesh(name, vertices, faces, "accent")
    if not fine:
        for side in (-1, 1):
            common.decal(s, "Slit", (side * 55.2, 9.5, -46.0), (0.0, 1.0, 12.0), (side, 0, 0), "window")
        return
    # Two bands of light slits along the flanks.
    for z0, z1 in ((-56.0, -47.0), (-33.0, -18.0), (-15.0, -7.5), (-3.0, 12.0)):
        flank(s, HUB, z0, z1, 9.5, 0.8, "window")
    for z0, z1 in ((-52.0, -38.0), (-22.0, -8.0), (-3.0, 10.0)):
        flank(s, HUB, z0, z1, -10.0, 0.7, "window")
    flank(s, HUB, -59.0, 42.0, -7.0, 1.6, "second", lift=0.05)
    flank(s, HUB, -4.0, 40.0, 6.0, 3.0, "accent", lift=0.06)
    strake(s, HUB, -40.0, 28.0, False, (0.3, 0.7), "second")
    for z in (-52.0, -40.0):
        for side in (-1, 1):
            top = section(HUB, z)[2]
            common.decal(s, "RoofPlate", (side * 24.0, top + 0.12, z), (30.0, 0.0, 8.0), (0, 1, 0), "second")
    for side in (-1, 1):
        common.decal(s, "RoofPlate", (side * 28.0, 34.08, 4.0), (6.0, 0.0, 14.0), (0, 1, 0), "second")
        if detail:
            for k in range(5):
                common.decal(s, "Radiator", (side * 21.0, 34.1, -2.0 + k * 3.4), (4.0, 0.0, 1.6),
                             (0, 1, 0), "dark")
    if detail:
        for x in (-30.0, -10.0, 10.0, 30.0):
            common.decal(s, "BrowLamp", (x, 13.7, FACE - 4.62), (6.0, 0.7, 0.0), (0, 0, -1), "window")


def stern(s):
    """Traffic control: a glazed slit over the freight fork."""
    common.decal(s, "ControlFrame", (0.0, 14.0, 44.06), (22.0, 6.4, 0.0), (0, 0, 1), "dark")
    common.decal(s, "ControlGlass", (0.0, 14.0, 44.12), (20.0, 3.8, 0.0), (0, 0, 1), "canopy")
    common.decal(s, "ControlSlit", (0.0, 18.4, 44.1), (16.0, 0.8, 0.0), (0, 0, 1), "window")
    if s.lod == "LOD2":
        return
    common.decal(s, "SternSlit", (0.0, -3.0, 44.1), (20.0, 0.8, 0.0), (0, 0, 1), "window")
    common.decal(s, "SternBand", (0.0, -8.0, 44.1), (22.0, 2.4, 0.0), (0, 0, 1), "accent")


def tanks(s):
    """Two water tanks, sunk halfway into the belly of the keel."""
    detail = s.lod == "LOD0"
    for x in (-TANK_X, TANK_X):
        s.cyl("Tank", (x, TANK_Y, 0.0), 6.6, 18.0, "hull", axis="Z")
        s.cyl("TankNose", (x, TANK_Y, -11.0), 3.6, 4.0, "second", axis="Z", radius_top=6.6)
        s.cyl("TankTail", (x, TANK_Y, 11.0), 6.6, 4.0, "second", axis="Z", radius_top=3.6)
        if s.lod == "LOD2":
            continue
        for z in (-5.0, 5.0) if detail else (0.0,):
            s.cyl("TankBand", (x, TANK_Y, z), 6.9, 1.8, "accent", axis="Z")


def keel(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.loft("Keel", KEEL, "second")
    strake(s, KEEL, -42.0, 13.5, False, (0.15, 0.6), "accent")
    # Supply trunk between the cold and the comb block.
    s.box("Trunk", (0.0, -35.5, 25.0), (5.4, 17.0, 22.0), "shell")
    s.box("TrunkFin", (0.0, -44.6, 25.0), (3.0, 2.0, 22.0), "accent")
    common.decal(s, "TrunkLight", (0.0, -36.0, 36.06), (1.0, 11.0, 0.0), (0, 0, 1), "engine")
    if not fine:
        return
    flank(s, KEEL, -3.0, 12.0, -35.5, 0.9, "window")
    flank(s, KEEL, -24.0, -10.0, -33.0, 0.7, "window")
    for side in (-1, 1):
        common.decal(s, "KeelBay", (side * 14.0, -44.08, -0.5), (12.0, 0.0, 9.0), (0, -1, 0), "dark")
    if detail:
        # Hazard stripes along the lintel of the cell wall.
        for k in range(17):
            for side in (-1, 1):
                common.decal(s, "Hazard", (side * (6.0 + k * 2.7), -29.5, 14.06), (2.7, 1.5, 0.0), (0, 0, 1),
                             "warn" if k % 2 == 0 else "dark")


def cross(s, x, y, z, size):
    """A red cross on a face towards -Z."""
    common.decal(s, "CrossBar", (x, y, z), (size, size * 0.32, 0.0), (0, 0, -1), "red")
    common.decal(s, "CrossStem", (x, y, z - 0.02), (size * 0.32, size, 0.0), (0, 0, -1), "red")


def medical_chin(s):
    """White chin under the gate with the capsule hatch."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.loft("MedicalChin", CHIN, "medic")
    for x in (-15.5, 15.5):
        cross(s, x, -23.0, -59.56, 9.0)
    common.decal(s, "CapsuleFrame", (0.0, -23.5, -59.55), (15.0, 10.0, 0.0), (0, 0, -1), "red")
    common.decal(s, "CapsuleHatch", (0.0, -23.5, -59.6), (13.0, 8.0, 0.0), (0, 0, -1), "dark")
    strake(s, CHIN, -58.5, -29.0, False, (0.2, 0.7), "red")
    if not fine:
        return
    for x in (-3.2, 3.2):
        s.cyl("Capsule", (x, -23.5, -59.9), 2.5, 0.7, "medic", segments=8)
        s.cyl("CapsuleEye", (x, -23.5, -60.35), 1.0, 0.3, "engine", segments=8)
    for side in (-1, 1):
        x = side * (section(CHIN, -52.0)[0] + 0.1)
        common.decal(s, "SideCrossBar", (x, -25.5, -52.0), (0.0, 2.2, 6.4), (side, 0, 0), "red")
        common.decal(s, "SideCrossStem", (x + side * 0.02, -25.5, -52.0), (0.0, 6.4, 2.2), (side, 0, 0), "red")
    if detail:
        flank(s, CHIN, -56.0, -50.0, -22.0, 0.7, "window")
        flank(s, CHIN, -38.0, -30.0, -28.0, 0.7, "window")


def quay_roots(s):
    """Low wedge fairings that carry the quay wings.

    Heights: within 8 of the quay root the gate stretch makes y five times
    higher, further out (on the wing) y stays as it is."""
    for side in (-1.0, 1.0):
        # (x, z front, z back, half height)
        rows = ((50.0, -52.0, -6.5, 3.0), (66.0, -44.0, -8.0, 4.0))
        vertices = []
        for x, front, back, half in rows:
            vertices += [(side * x, -half, front), (side * x, half, front), (side * x, half, back),
                         (side * x, -half, back)]
        faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 4, 7, 3), (1, 2, 6, 5), (0, 1, 5, 4), (3, 7, 6, 2)]
        if side < 0:
            faces = [face[::-1] for face in faces]
        s.mesh("QuayRoot", vertices, faces, "second")
        if s.lod == "LOD2":
            continue
        for up in (1.0, -1.0):
            # On the sloping face, whose final ends are y = 15 and 4 at x = 50 and 70.2.
            near, far = ((15.0 - (x - 50.0) * 11.0 / 20.2 + 0.1) / 5.0 for x in (55.5, 59.5))
            corners = [(side * 55.5, up * near, -32.0), (side * 55.5, up * near, -14.0),
                       (side * 59.5, up * far, -14.0), (side * 59.5, up * far, -32.0)]
            s.quad("RootStripe", corners if (side > 0) == (up > 0) else corners[::-1], "accent")


# ------------------------------------------------------------------- neck, ring
def neck(s):
    """The mast that holds ring and crown, with the bearing of the ring."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    loft_y(s, "Neck", NECK, "shell")
    band(s, "NeckCollar", 38.0, 2.0, 22.4, 24.0, 9.5, "accent")
    band(s, "Bearing", 61.6, 2.6, 18.0, 18.0, 8.0, "dark")
    band(s, "BearingGlow", 63.6, 1.4, 14.0, 14.0, 6.0, "engine")
    band(s, "RingHub", 70.0, 11.6, 16.0, 16.0, 7.0, "second")
    band(s, "CrownNeck", 76.6, 2.0, 13.0, 13.0, 5.0, "dark")
    if not fine:
        return
    band(s, "HubCollar", 70.0, 2.4, 16.5, 16.5, 7.2, "accent")
    for facing in ((1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)):
        along_x = facing[2] != 0
        for offset in (-4.0, 0.0, 4.0) if detail else (0.0,):
            centre = (facing[0] * 15.06 + (offset if along_x else 0.0), 53.0,
                      facing[2] * 15.06 + (0.0 if along_x else offset))
            size = (1.0, 10.0, 1.0) if detail else (3.0, 10.0, 3.0)
            common.decal(s, "NeckSlit", centre, size, facing, "window")


def ring_point(radius, angle, y):
    return (radius * math.cos(angle), y, radius * math.sin(angle))


def ring(s):
    """The living ring: an octagonal section swept around Y, swollen at its
    eight modules, one narrow band of light inside and outside."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    count, c = {"LOD0": 48, "LOD1": 32, "LOD2": 16}[s.lod], 2.5
    swollen = {"LOD0": thick, "LOD1": lambda i: i % 4 in (1, 2), "LOD2": lambda i: i % 2 == 1}[s.lod]

    def profile(i):
        f = 1.3 if swollen(i % count) else 1.0
        w, h, k = RING_W * f, RING_H * f, c * f
        return [(RING_R + dr, RING_Y + dy) for dr, dy in
                ((-w, -h + k), (-w + k, -h), (w - k, -h), (w, -h + k), (w, h - k), (w - k, h), (-w + k, h),
                 (-w, h - k))]

    for i in range(count):
        a, b = math.tau * i / count, math.tau * (i + 1) / count
        first, second = profile(i), profile(i + 1)
        module = swollen(i) and swollen((i + 1) % count)
        paints = ["accent", "second", "accent", "shell", "accent", "hull", "accent", "shell"]
        if module:
            paints[3] = paints[5] = paints[7] = "second" if s.lod == "LOD2" else "shell"
            paints[5] = "second"
        for k, paint in enumerate(paints):
            (r0, y0), (r1, y1) = first[k], first[(k + 1) % 8]
            (s0, t0), (s1, t1) = second[k], second[(k + 1) % 8]
            s.quad("Ring", [ring_point(r0, a, y0), ring_point(r1, a, y1),
                            ring_point(s1, b, t1), ring_point(s0, b, t0)], paint)
        # Light slits: one narrow band on the outer and, up close, the inner face.
        for k, turn in ((3, 1), (7, -1)) if fine else ((3, 1),):
            p, q = ring_point(first[k][0] + 0.12 * turn, a, 0.0), ring_point(second[k][0] + 0.12 * turn, b, 0.0)
            (x0, z0), (x1, z1) = (((p[0] + (q[0] - p[0]) * t), (p[2] + (q[2] - p[2]) * t)) for t in (0.14, 0.86))
            corners = [(x0, RING_Y - 0.55, z0), (x0, RING_Y + 0.55, z0), (x1, RING_Y + 0.55, z1),
                       (x1, RING_Y - 0.55, z1)]
            s.quad("RingSlit", corners if turn > 0 else corners[::-1], "window")
        if not fine:
            continue
        # Skylights of the modules, a seam across the roof between them.
        lift = RING_H * (1.3 if module else 1.0) + 0.1
        if module:
            u, v = a + (b - a) * 0.16, a + (b - a) * 0.84
            s.quad("Skylight", [ring_point(RING_R - 3.0, u, RING_Y + lift), ring_point(RING_R - 3.0, v, RING_Y + lift),
                                ring_point(RING_R + 3.0, v, RING_Y + lift), ring_point(RING_R + 3.0, u, RING_Y + lift)],
                   "glass")
        elif detail and i % 6 == 5:
            u, v = a - 0.008, a + 0.008
            s.quad("Seam", [ring_point(RING_R - 5.4, u, RING_Y + lift), ring_point(RING_R - 5.4, v, RING_Y + lift),
                            ring_point(RING_R + 5.4, v, RING_Y + lift), ring_point(RING_R + 5.4, u, RING_Y + lift)],
                   "dark")
    # Four spokes with their lift cars.
    inner = RING_R - RING_W + 1.5
    for axis, side in ((0, 1), (0, -1), (2, 1), (2, -1)):
        centre, size = [0.0, RING_Y, 0.0], [5.0, 5.0, 5.0]
        centre[axis] = side * (14.0 + inner) / 2
        size[axis] = inner - 14.0
        s.box("Spoke", tuple(centre), tuple(size), "hull")
        if not fine:
            continue
        centre[1] = RING_Y + 2.9
        size = [1.4, 0.8, 1.4]
        size[axis] = inner - 16.0
        s.box("SpokeRail", tuple(centre), tuple(size), "accent")
        car = [0.0, RING_Y, 0.0]
        car[axis] = side * SPOKE_CAR
        s.cyl("SpokeCar", tuple(car), 4.2, 7.6, "second", axis="Y", segments=8)
        s.cyl("SpokeCarGlow", tuple(car), 4.35, 1.0, "window", axis="Y", segments=8)


# ------------------------------------------------------------------------- crown
def dome(s, x, y, radius, height):
    """A garden dome: a belt of green, glass above it, white ribs."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    count = {"LOD0": 16, "LOD1": 12, "LOD2": 8}[s.lod]
    levels = (0.0, 24.0, 50.0, 72.0) if fine else (0.0, 24.0, 55.0)

    def point(phi, theta, out=0.0):
        r = (radius + out) * math.cos(math.radians(phi))
        return (x + r * math.cos(theta), y + (height + out) * math.sin(math.radians(phi)), -r * math.sin(theta))

    def cap(name, bands, paint, apex):
        angles = [math.tau * k / count for k in range(count)]
        vertices = [point(phi, theta) for phi in bands for theta in angles]
        faces = []
        for row in range(len(bands) - 1):
            a, b = row * count, row * count + count
            faces += [(a + k, a + (k + 1) % count, b + (k + 1) % count, b + k) for k in range(count)]
        if apex:
            vertices.append((x, y + height, 0.0))
            a = (len(bands) - 1) * count
            faces += [(a + k, a + (k + 1) % count, len(vertices) - 1) for k in range(count)]
        s.mesh(name, vertices, faces, paint)

    cap("DomeGarden", levels[:2], "leaf", False)
    cap("DomeGlass", levels[1:], "glass", True)
    s.cyl("DomeCollar", (x, y + 0.2, 0.0), radius + 1.2, 1.6, "accent", axis="Y", segments=count)
    s.cyl("DomeGlow", (x, y + 1.4, 0.0), radius + 0.3, 0.9, "window", axis="Y", segments=count)
    if not fine:
        return
    ribs = 8 if detail else 4
    for k in range(ribs):
        theta = math.tau * (k + 0.5) / ribs
        wide = 0.45 / radius
        for low, high in zip(levels, levels[1:] + (86.0,)):
            corners = [point(low, theta - wide, 0.18), point(low, theta + wide, 0.18),
                       point(high, theta + wide, 0.18), point(high, theta - wide, 0.18)]
            s.quad("DomeRib", corners, "medic")
    if detail:
        for level in (levels[1], levels[2]):
            for k in range(count):
                a, b = math.tau * k / count, math.tau * (k + 1) / count
                s.quad("DomeHoop", [point(level - 1.2, a, 0.16), point(level - 1.2, b, 0.16),
                                    point(level + 1.2, b, 0.16), point(level + 1.2, a, 0.16)], "medic")


def crown(s):
    """The garden deck: a long hull across the neck, the domes sunk into it."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    loft_y(s, "Crown", GARDEN, "shell")
    band(s, "CrownBelt", 83.0, 1.6, 60.4, 28.4, 15.2, "accent")
    for x, radius, height in DOMES:
        dome(s, x, DOME_Y, radius, height)
    # The cap of the middle dome carries the upper pole turret.
    s.cyl("PoleCap", (0.0, 111.0, 0.0), 6.0, 3.2, "accent", axis="Y", segments=8)
    # Mast on the dock side dome.
    s.box("Mast", (-42.0, 111.0, 0.0), (1.0, 16.0, 1.0), "second")
    s.box("MastLamp", (-42.0, 119.6, 0.0), (1.8, 1.8, 1.8), "engine")
    if not fine:
        return
    for side in (-1, 1):
        for x in (-34.0, 0.0, 34.0):
            common.decal(s, "CrownSlit", (x, 86.0, side * 28.06), (22.0, 0.8, 0.0), (0, 0, side), "window")
        common.decal(s, "CrownSlit", (side * 60.06, 85.0, 8.0), (0.0, 0.8, 8.0), (side, 0, 0), "window")
        common.decal(s, "CrownSlit", (side * 60.06, 85.0, -8.0), (0.0, 0.8, 8.0), (side, 0, 0), "window")
    if detail:
        for x in (-24.5, 24.5):
            for z in (-10.0, 10.0):
                common.decal(s, "Planter", (x, 91.08, z), (3.6, 0.0, 8.0), (0, 1, 0), "leaf")
