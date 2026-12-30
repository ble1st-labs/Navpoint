"""Wache (docs/station-design.md I, §11 and §12): a wedge fortress.

One armoured hull rises from the flat gate face over a long glacis to the
citadel.  The Schlund sits between two heavy buttresses, four booms carry the
drums of the upper turrets, a deep keel bastion holds the third Fluegelkai and
the heavy gun below, and the freight fork (armoured cells) lies between the two
engine blocks, under an armoured hood."""
from stations import common

ACCENT = "#3A5A8C"

FACE = -76.0
# Half width of the hull flanks, just around the block of gates; the quays start here.
FLANK = 56.0
# Main hull: (z, half width, bottom, top, chamfer).  It ends behind the cells.
HULL = [(-75.5, 53.0, -17.0, 18.0, 7.0), (-62.0, 55.0, -24.0, 25.0, 10.0), (-34.0, FLANK, -32.0, 34.0, 12.0),
        (-4.0, FLANK, -36.0, 40.0, 13.0), (20.0, FLANK, -36.0, 40.0, 13.0), (30.0, 53.0, -32.0, 36.0, 12.0)]
QUAYS = [{"x0": FLANK, "x1": FLANK + 210.0, "y": 0.0, "z": 20.0},
         {"x0": -FLANK, "x1": -FLANK - 210.0, "y": 0.0, "z": 20.0},
         # The third quay hangs on the keel bastion.
         {"x0": -12.0, "x1": -232.0, "y": -64.0, "z": 20.0}]
# Armoured cells: two rows of four between the engine blocks.
STERN = 56.0
# The blocks reach from x = 39 (clear of the booms) to 55.
ENGINE_X, ENGINE_END = 47.0, 78.0
# Buttresses beside the gate block.
BUTTRESS_X = 54.6
# Drums at the ends of the booms: heavy guns forward, medium guns aft.
DRUM_X, DRUM_Y, DRUM_Z = 78.0, 44.0, 40.0
BOOMS = [(sx, sz) for sx in (-1, 1) for sz in (-1, 1)]


def boom_ends(sx, sz):
    return (sx * 26.0, 40.5, sz * 9.0), (sx * DRUM_X, DRUM_Y - 0.6, sz * DRUM_Z)


def _boom_boxes():
    boxes = []
    for sx, sz in BOOMS:
        a, b = boom_ends(sx, sz)
        for step in range(4):
            # The first steps lie inside the citadel.
            t0, t1 = 0.1 + step * 0.2, 0.1 + (step + 1) * 0.2
            p, q = ([a[i] + (b[i] - a[i]) * t for i in range(3)] for t in (t0, t1))
            boxes.append(((min(p[0], q[0]) - 2.0, min(p[1], q[1]) - 3.5, min(p[2], q[2]) - 4.0),
                          (max(p[0], q[0]) + 2.0, max(p[1], q[1]) + 3.5, max(p[2], q[2]) + 4.0)))
    return boxes


def _mirrored(low, high):
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 8,
    "quays": QUAYS,
    "terminal": {"at": (0.0, 0.0, STERN), "field": "small",
                 "cells": common.cell_grid(0.0, 0.0, 4, 2, "armored"), "emitters": 2},
    "turrets": (
        # Above: 2 L on the forward drums, 2 M on the aft drums, 4 S.
        [("L", sx * DRUM_X, 48.3, -DRUM_Z) for sx in (-1, 1)]
        + [("M", sx * DRUM_X, 48.3, DRUM_Z) for sx in (-1, 1)]
        + [common.quay_turret(quay, "S", below=False) for quay in QUAYS[:2]]
        + [("S", sx * ENGINE_X, 28.3, 62.0) for sx in (-1, 1)]
        # Below: 2 L (keel and bow barbette), 4 M, 4 S.
        + [("L", 0.0, -70.3, -4.0), ("L", 0.0, -34.6, -52.0)]
        + [("M", sx * 42.0, -38.3, -22.0) for sx in (-1, 1)]
        + [("M", sx * ENGINE_X, -26.3, 62.0) for sx in (-1, 1)]
        + [common.quay_turret(quay, "S", below=True) for quay in QUAYS]
        + [("S", 0.0, -28.3, 46.0)]
    ),
    "projectors": (
        # Buttresses beside the gate.
        [(sx * BUTTRESS_X, y, -77.7, (0, 0, -1)) for sx in (-1, 1) for y in (12.0, -11.0)]
        # Shoulders and lower flanks.
        + [(sx * 58.7, 19.0, -16.0, (sx, 0, 0)) for sx in (-1, 1)]
        + [(sx * (FLANK + 0.2), -16.0, 8.0, (sx, 0, 0)) for sx in (-1, 1)]
        # Citadel, tower and belly.
        + [(sx * 22.0, 45.2, -11.0, (0, 1, 0)) for sx in (-1, 1)]
        + [(0.0, 62.2, 10.0, (0, 1, 0))]
        + [(sx * 26.0, -36.2, 8.0, (0, -1, 0)) for sx in (-1, 1)]
        # Stern: engine blocks, hood and floor of the terminal.
        + [(sx * ENGINE_X, 0.0, ENGINE_END + 0.2, (0, 0, 1)) for sx in (-1, 1)]
        + [(0.0, 24.5, 66.2, (0, 0, 1)), (0.0, -24.7, 62.2, (0, 0, 1))]
        # Quay tips.
        + [(q["x1"] + (0.2 if q["x1"] > q["x0"] else -0.2), q["y"], q["z"] - 8.0,
            (1 if q["x1"] > q["x0"] else -1, 0, 0)) for q in QUAYS]
    ),
    "hull": (
        # Brow and chin over the gate, then the body behind the tunnel.
        [((-52.0, 10.0, -75.5), (52.0, 21.5, -69.0)), ((-54.0, 10.0, -69.0), (54.0, 25.0, -62.0)),
         ((-55.5, 10.0, -62.0), (55.5, 32.0, -34.0)),
         ((-52.0, -20.5, -75.5), (52.0, -10.0, -69.0)), ((-54.0, -24.0, -69.0), (54.0, -10.0, -62.0)),
         ((-55.5, -30.0, -62.0), (55.5, -10.0, -34.0)),
         ((-FLANK, -34.0, -34.0), (FLANK, 37.0, -18.0)), ((-FLANK, -36.0, -18.0), (FLANK, 40.0, 20.0)),
         ((-54.5, -34.0, 20.0), (54.5, 38.0, 30.0))]
        + _mirrored((51.0, -10.0, -75.5), (55.5, 10.0, -34.0))
        # Visor above the gates and sill below them, in front of the face.
        + [((-50.0, 13.0, -77.4), (50.0, 17.2, -75.5)), ((-50.0, -14.6, -77.4), (50.0, -10.4, -75.5))]
        # Buttresses, shoulders and quay roots.
        + _mirrored((51.6, -21.0, -77.5), (57.6, 22.0, -68.0))
        + _mirrored((51.6, -25.0, -68.0), (57.6, 26.0, -52.0))
        + _mirrored((54.0, 11.0, -38.0), (57.5, 27.0, -30.0))
        + _mirrored((55.0, 9.0, -30.0), (58.5, 29.0, 6.0))
        + _mirrored((FLANK, -6.0, -32.0), (58.4, 6.0, 20.0))
        # Citadel and tower.
        + [((-31.0, 40.0, -18.0), (31.0, 45.0, 18.0)), ((-8.0, 45.0, -11.0), (8.0, 53.0, -5.0)),
           ((-10.0, 45.0, -5.0), (10.0, 62.0, 16.0))]
        # Booms and drums.
        + _boom_boxes()
        + [((sx * DRUM_X - 10.5, 38.0, sz * DRUM_Z - 10.5), (sx * DRUM_X + 10.5, 48.0, sz * DRUM_Z + 10.5))
           for sx, sz in BOOMS]
        # Keel bastion and barbettes.
        + [((-12.0, -70.0, -22.0), (12.0, -36.0, 16.0)), ((-9.0, -56.0, -30.0), (9.0, -36.0, -22.0)),
           ((-10.0, -34.0, -61.0), (10.0, -27.0, -43.0))]
        + _mirrored((35.5, -38.0, -28.5), (48.5, -34.0, -15.5))
        # Engine blocks with their nozzles, hood and floor.
        + _mirrored((39.0, -26.0, 30.0), (55.0, 28.0, 78.0))
        + _mirrored((39.4, 4.4, 78.0), (54.6, 19.6, 85.0))
        + _mirrored((39.4, -19.6, 78.0), (54.6, -4.4, 85.0))
        + [((-39.0, 21.0, 30.0), (39.0, 28.0, 66.0)), ((-39.0, -28.0, 30.0), (39.0, -21.5, 62.0))]
    ),
}

def build(s):
    common.assemble(s, LAYOUT, body)


# ----------------------------------------------------------------------- helpers
def section(z):
    """(half width, bottom, top, chamfer) of the main hull at z."""
    for a, b in zip(HULL, HULL[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))
    return tuple((HULL[0] if z < HULL[0][0] else HULL[-1])[1:])


def solid(s, name, vertices, faces, paint):
    """A convex solid; every face is wound to look away from the middle."""
    middle = [sum(v[i] for v in vertices) / len(vertices) for i in range(3)]
    wound = []
    for face in faces:
        a, b, c = (vertices[i] for i in face[:3])
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        normal = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        out = sum(normal[i] * (a[i] - middle[i]) for i in range(3))
        wound.append(face if out > 0 else face[::-1])
    s.mesh(name, vertices, wound, paint)


HEXA = [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]


def beam(s, name, a, b, widths, heights, paint, lift=0.0):
    """A tapering bar from a to b, level across."""
    dx, dz = b[0] - a[0], b[2] - a[2]
    length = (dx * dx + dz * dz) ** 0.5
    side = (-dz / length, dx / length)
    vertices = []
    for point, width, height in ((a, widths[0], heights[0]), (b, widths[1], heights[1])):
        for across, up in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            vertices.append((point[0] + side[0] * across * width / 2, point[1] + lift + up * height / 2,
                             point[2] + side[1] * across * width / 2))
    solid(s, name, vertices, HEXA, paint)


def glacis(s, name, x0, x1, z0, z1, paint, lift=0.6, under=False):
    """A plate on the sloped top (or belly); z0..z1 within one hull segment."""
    way = -1.0 if under else 1.0
    vertices = []
    for offset in (-0.4, lift):
        for x, z in ((x0, z0), (x1, z0), (x1, z1), (x0, z1)):
            _, bottom, top, _ = section(z)
            vertices.append((x, (bottom if under else top) + way * offset, z))
    solid(s, name, vertices, HEXA, paint)


def on_roof(s, name, x0, x1, z0, z1, paint, lift=0.04):
    """A flat strip on the sloped top, visible from above."""
    corners = [(x0, section(z0)[2] + lift, z0), (x0, section(z1)[2] + lift, z1),
               (x1, section(z1)[2] + lift, z1), (x1, section(z0)[2] + lift, z0)]
    s.quad(name, corners, paint)


def band(s, name, z0, z1, paint, grow=0.45):
    """A belt around the whole hull."""
    sections = []
    for z in (z0, z1):
        half, bottom, top, chamfer = section(z)
        sections.append((z, half + grow, bottom - grow, top + grow, chamfer))
    s.loft(name, sections, paint)


# -------------------------------------------------------------------------- body
def body(s):
    fine = s.lod != "LOD2"
    detail = s.lod == "LOD0"
    s.paint["armor"] = "#8E969E"
    s.paint["plate"] = "#4C5663"

    keep = s.loft("Keep", HULL if fine else [HULL[0], HULL[1], HULL[3], HULL[4], HULL[5]], "armor")
    common.carve_gate(s, LAYOUT, keep)

    gate_frame(s, fine, detail)
    armour(s, fine, detail)
    citadel(s, fine, detail)
    booms(s, fine, detail)
    keel(s, fine, detail)
    stern(s, fine, detail)


def gate_frame(s, fine, detail):
    """The face of the fortress: two buttresses and a visor."""
    for side in (-1, 1):
        x = side * BUTTRESS_X
        s.loft("Buttress", [(-77.5, 2.6, -16.0, 17.0, 1.2, x), (-72.0, 3.0, -21.0, 22.0, 1.8, x),
                            (-58.0, 3.0, -25.0, 26.0, 1.8, x), (-44.0, 1.0, -12.0, 14.0, 0.4, x)],
               "plate")
        s.box("ButtressBar", (x, 0.5, -77.62), (2.8, 29.0, 0.24), "accent")
        if fine:
            s.box("ButtressCap", (x, 25.4, -58.0), (5.0, 2.4, 9.0), "accent")
    # Visor above the gates and sill below them, sloping into the face.  The
    # visor starts higher: it clears the header which carries the top numbers.
    for up, edge in ((1, 13.0), (-1, 10.4)) if fine else ():
        low, high = sorted((up * edge, up * (edge + 4.2)))
        vertices = [(-50.0, low, -75.4), (50.0, low, -75.4), (50.0, high, -75.4), (-50.0, high, -75.4),
                    (-46.0, up * (edge + 0.2), -77.4), (46.0, up * (edge + 0.2), -77.4),
                    (46.0, up * (edge + 2.0), -77.4), (-46.0, up * (edge + 2.0), -77.4)]
        solid(s, "Visor", vertices, HEXA, "accent")
    if not detail:
        return
    for i in range(-4, 5):
        s.box("VisorTooth", (i * 10.5, 15.2, -76.7), (2.0, 2.6, 1.6), "second")
    for side in (-1, 1):
        for y in (-14.0, -7.0, 7.0, 14.0):
            s.box("ButtressBolt", (side * (BUTTRESS_X + 3.1), y, -64.0), (0.5, 2.2, 9.0), "dark")


def armour(s, fine, detail):
    """Belts, glacis plates, quay roots and the few light slits."""
    band(s, "Belt", -32.0, -26.0, "accent")
    # Shield chevron on the glacis, seen on approach.
    glacis(s, "GlacisPlate", -20.0, 20.0, -73.0, -63.0, "plate", lift=1.2)
    for side in (-1, 1):
        if fine:
            glacis(s, "GlacisPlate", min(side * 24.0, side * 43.5), max(side * 24.0, side * 43.5), -73.0, -63.0,
                   "second", lift=1.0)
        glacis(s, "GlacisPlate", min(side * 27.0, side * 43.5), max(side * 27.0, side * 43.5), -59.0, -37.0,
               "plate", lift=1.1)
    glacis(s, "Spine", -5.0, 5.0, -60.0, -35.0, "accent", lift=1.4)
    # Shoulders above the wing roots, close to the flanks.
    for side in (-1, 1):
        s.loft("Shoulder", [(-46.0, 1.0, 14.0, 22.0, 0.4, side * 55.0), (-28.0, 2.5, 9.0, 29.0, 1.5, side * FLANK),
                            (6.0, 2.5, 9.0, 29.0, 1.5, side * FLANK), (19.0, 1.0, 12.0, 24.0, 0.4, side * 55.5)],
               "plate")
        common.decal(s, "ShoulderStripe", (side * 58.52, 13.6, -11.0), (0.0, 1.6, 34.0), (side, 0, 0), "accent")
    # Quay roots.
    for side in (-1, 1):
        x = side * FLANK
        s.loft("QuayRoot", [(-34.0, 1.0, -3.0, 3.0, 0.5, x), (-24.0, 2.4, -6.0, 6.0, 1.5, x),
                            (20.0, 2.4, -6.0, 6.0, 1.5, x)], "plate")
    if not fine:
        for side in (-1, 1):
            common.decal(s, "Slit", (side * 58.54, 24.0, -11.0), (0.0, 1.0, 30.0), (side, 0, 0), "window")
        return
    band(s, "Belt", 14.0, 17.0, "second", grow=0.6)
    for side in (-1, 1):
        normal = (side, 0, 0)
        # Recessed armour field and a narrow band of slits on each flank.
        common.decal(s, "FlankField", (side * (FLANK + 0.03), -16.0, -8.0), (0.0, 11.0, 32.0), normal, "plate")
        common.decal(s, "FlankStripe", (side * (FLANK + 0.04), -9.5, -8.0), (0.0, 1.2, 36.0), normal, "accent")
        for z in (-22.0, -11.0, 0.0):
            common.decal(s, "Slit", (side * 58.54, 24.0, z), (0.0, 0.7, 8.0), normal, "window")
        on_roof(s, "RoofSlit", min(side * 34.0, side * 35.0), max(side * 34.0, side * 35.0), -20.0, -6.0, "window")
        on_roof(s, "RoofMark", min(side * 8.0, side * 24.0), max(side * 8.0, side * 24.0), -26.5, -25.0, "warn", 0.5)
    if not detail:
        return
    for side in (-1, 1):
        # Seams and hatches of the armour.
        for z in (-12.0, 0.0, 12.0):
            on_roof(s, "Seam", min(side * 31.5, side * 42.5), max(side * 31.5, side * 42.5), z - 0.2, z + 0.2, "dark")
            common.decal(s, "Seam", (side * (FLANK + 0.04), 6.0, z), (0.0, 16.0, 0.4), (side, 0, 0), "dark")
        for z in (0.0, 8.0):
            s.box("RoofVent", (side * 39.0, 40.4, z), (7.0, 1.0, 7.0), "dark")
            s.box("RoofVentLid", (side * 39.0, 41.0, z), (5.0, 0.4, 5.0), "second")
        s.hatch(side * 38.0, 40.08, 24.0 - 10.0)
        for z in (-28.0, -14.0, 0.0, 12.0):
            s.box("FlankRib", (side * (FLANK + 0.5), -18.5, z), (1.4, 9.0, 3.0), "second")
        s.between("FlankPipe", (side * (FLANK + 0.8), -22.0, -24.0), (side * (FLANK + 0.8), -22.0, 18.0), 0.8)
        for x in (side * 12.0, side * 26.0):
            common.decal(s, "BellyField", (x, -36.04, 8.0), (10.0, 0.0, 22.0), (0, -1, 0), "plate")
    for i in range(-5, 6):
        on_roof(s, "BrowStripe", i * 8.0 - 2.0, i * 8.0 + 2.0, -61.5, -60.0, "warn" if i % 2 == 0 else "dark", 0.1)


def citadel(s, fine, detail):
    """Citadel plate, command tower, beacons."""
    s.loft("Citadel", [(-30.0, 22.0, 32.0, 39.0, 3.0), (-18.0, 31.0, 36.0, 45.0, 5.0),
                       (18.0, 31.0, 36.0, 45.0, 5.0), (30.0, 22.0, 32.0, 40.0, 4.0)], "plate")
    s.loft("Tower", [(-12.0, 6.0, 44.0, 52.0, 2.0), (-4.0, 10.0, 44.0, 62.0, 3.0),
                     (13.0, 10.0, 44.0, 62.0, 3.0), (20.0, 7.0, 40.0, 54.0, 2.0)], "armor")
    s.box("TowerGlass", (0.0, 57.0, 5.0), (20.3, 2.2, 13.0), "canopy")
    s.box("BeaconBlue", (6.0, 63.2, 2.0), (2.6, 2.0, 2.2), "engine")
    s.box("BeaconAmber", (-6.0, 63.2, 2.0), (2.6, 2.0, 2.2), "warn")
    if not fine:
        return
    s.box("Shield", (0.0, 48.0, -12.25), (7.0, 6.0, 0.5), "accent")
    s.box("ShieldBar", (0.0, 48.0, -12.6), (1.2, 4.6, 0.2), "warn")
    s.box("ShieldBar", (0.0, 49.1, -12.65), (5.0, 1.2, 0.2), "warn")
    s.cyl("Mast", (0.0, 67.0, 2.0), 0.8, 10.0, "dark", axis="Y", segments=6)
    s.box("MastYard", (0.0, 69.0, 2.0), (9.0, 0.6, 0.6), "dark")
    s.box("MastLamp", (0.0, 72.4, 2.0), (1.4, 1.2, 1.4), "engine")
    for side in (-1, 1):
        common.decal(s, "CitadelSlit", (side * 31.02, 41.5, 0.0), (0.0, 0.7, 24.0), (side, 0, 0), "window")
        common.decal(s, "CitadelStripe", (side * 24.0, 45.02, 4.0), (2.0, 0.0, 26.0), (0, 1, 0), "accent")
    if not detail:
        return
    for side in (-1, 1):
        s.between("Antenna", (side * 7.0, 61.0, 10.0), (side * 9.0, 72.0, 13.0), 0.25)
        s.cyl("Dome", (side * 17.0, 46.0, 8.0), 4.0, 2.4, "second", axis="Y", segments=8, radius_top=2.2)
        for z in (-20.0, 22.0):
            s.box("LightFoot", (side * 17.0, 44.4 if z < 0 else 43.2, z), (1.4, 2.0, 1.4), "dark")
            s.cyl("Searchlight", (side * 17.0, 46.4 if z < 0 else 45.2, z), 1.6, 2.4, "second", segments=8)
            s.cyl("SearchLens", (side * 17.0, 46.4 if z < 0 else 45.2, z + (-1.3 if z < 0 else 1.3)), 1.1, 0.3,
                  "window", segments=8)
    for z in (-8.0, 2.0, 12.0):
        common.decal(s, "TowerSeam", (0.0, 62.02, z), (14.0, 0.0, 0.4), (0, 1, 0), "dark")


def booms(s, fine, detail):
    """Four wedge booms with the drums of the upper guns."""
    for sx, sz in BOOMS:
        a, b = boom_ends(sx, sz)
        x, z = sx * DRUM_X, sz * DRUM_Z
        beam(s, "Boom", a, b, (17.0, 10.0), (8.0, 6.0), "second")
        if fine:
            beam(s, "BoomSpine", a, b, (4.0, 3.0), (0.6, 0.6), "accent", lift=3.9 if sz > 0 else 3.7)
        s.cyl("Drum", (x, DRUM_Y, z), 11.0, 8.0, "armor", axis="Y", segments=8)
        s.cyl("DrumBand", (x, DRUM_Y - 0.6, z), 11.4, 2.0, "accent", axis="Y", segments=8)
        if not fine:
            continue
        s.cyl("DrumBase", (x, DRUM_Y - 6.0, z), 5.0, 4.0, "dark", axis="Y", segments=8, radius_top=9.0)
        mid = [a[i] + (b[i] - a[i]) * 0.55 for i in range(3)]
        s.between("BoomStrut", (sx * 48.0, 30.0, sz * 14.0), (mid[0], mid[1] - 2.0, mid[2]), 2.4, "second")
        s.box("DrumLamp", (x + sx * 11.0, DRUM_Y + 1.8, z), (0.8, 1.0, 1.8), "engine")
        if detail:
            p, q = ([a[i] + (b[i] - a[i]) * t for i in range(3)] for t in (0.3, 0.8))
            s.between("BoomConduit", (p[0], p[1] - 4.4, p[2]), (q[0], q[1] - 3.9, q[2]), 0.7)
            beam(s, "BoomCollar", p, [p[i] + (b[i] - a[i]) * 0.07 for i in range(3)], (16.4, 15.6), (8.6, 8.5),
                 "plate")


def keel(s, fine, detail):
    """The keel bastion (third quay, heavy gun) and the barbettes."""
    s.loft("Keel", [(-36.0, 6.0, -44.0, -30.0, 2.0), (-22.0, 12.0, -70.0, -30.0, 4.0),
                    (14.0, 12.0, -70.0, -30.0, 4.0), (20.0, 9.0, -58.0, -30.0, 3.0)], "plate")
    s.loft("KeelBand", [(-20.0, 12.4, -55.0, -49.0, 1.0), (13.0, 12.4, -55.0, -49.0, 1.0)], "accent")
    s.cyl("BowBarbette", (0.0, -30.0, -52.0), 10.0, 8.6, "second", axis="Y", segments=8)
    for side in (-1, 1):
        s.cyl("Barbette", (side * 42.0, -34.0, -22.0), 7.0, 8.0, "second", axis="Y", segments=8)
    if not fine:
        return
    s.cyl("BowBarbetteRing", (0.0, -31.8, -52.0), 10.5, 1.4, "accent", axis="Y", segments=8)
    for side in (-1, 1):
        normal = (side, 0, 0)
        common.decal(s, "KeelSlit", (side * 12.02, -44.0, -4.0), (0.0, 0.7, 22.0), normal, "window")
        common.decal(s, "KeelLamp", (side * 12.02, -64.0, 9.0), (0.0, 1.4, 2.6), normal, "engine")
    if not detail:
        return
    for side in (-1, 1):
        for z in (-16.0, -6.0, 4.0):
            s.box("KeelRib", (side * 12.2, -61.0, z), (1.0, 8.0, 2.2), "second")
        s.between("KeelPipe", (side * 10.0, -40.0, -30.0), (side * 11.0, -56.0, -16.0), 0.9)


def stern(s, fine, detail):
    """Engine blocks, the hood over the cells and the floor below them."""
    for side in (-1, 1):
        x = side * ENGINE_X
        s.loft("Engine", [(4.0, 6.0, -20.0, 22.0, 3.0, side * 49.0), (22.0, 8.0, -26.0, 28.0, 5.0, x),
                          (66.0, 8.0, -26.0, 28.0, 5.0, x), (ENGINE_END, 7.0, -23.0, 25.0, 4.0, x)], "armor")
        if fine:
            s.loft("EngineBand", [(32.0, 8.4, -26.4, 28.4, 5.0, x), (37.0, 8.4, -26.4, 28.4, 5.0, x)], "accent")
        for y in (12.0, -12.0):
            s.cyl("Nozzle", (x, y, ENGINE_END + 3.0), 6.2, 6.0, "dark", segments=10, radius_top=7.6)
            if fine:
                s.cyl("EngineGlow", (x, y, ENGINE_END + 6.1), 5.5, 0.4, "engine", segments=10)
            else:
                common.decal(s, "EngineGlow", (x, y, ENGINE_END + 6.05), (8.0, 8.0, 0.0), (0, 0, 1), "engine")
    s.loft("Hood", [(28.0, 40.0, 21.2, 29.0, 3.0), (56.0, 40.0, 21.2, 28.0, 3.0), (66.0, 36.0, 22.0, 27.0, 2.0)],
           "plate")
    s.loft("Floor", [(28.0, 40.0, -29.0, -21.6, 3.0), (52.0, 40.0, -28.0, -21.6, 3.0),
                     (62.0, 36.0, -27.0, -22.0, 2.0)], "plate")
    if not fine:
        return
    for i in range(10):
        common.decal(s, "HoodStripe", (-31.5 + i * 7.0, 24.5, 66.02), (3.4, 1.6, 0.0), (0, 0, 1),
                     "warn" if i % 2 == 0 else "dark")
    common.decal(s, "HoodSlit", (0.0, 28.62, 44.0), (30.0, 0.0, 1.0), (0, 1, 0), "window")
    for side in (-1, 1):
        common.decal(s, "EngineSlit", (side * 55.02, 6.0, 52.0), (0.0, 0.8, 20.0), (side, 0, 0), "window")
        common.decal(s, "EngineField", (side * 55.02, -8.0, 55.0), (0.0, 12.0, 26.0), (side, 0, 0), "plate")
    if not detail:
        return
    for side in (-1, 1):
        for z in (42.0, 47.0, 52.0, 57.0):
            s.box("Radiator", (side * 55.2, -8.0, z), (1.6, 14.0, 1.6), "dark")
        s.box("HoodRail", (side * 24.0, 29.0, 46.0), (2.0, 1.0, 34.0), "second")
        s.between("FuelPipe", (side * 38.6, -20.0, 30.0), (side * 38.6, -20.0, 70.0), 1.1)
    for z in (36.0, 48.0, 58.0):
        s.box("HoodRib", (0.0, 28.6, z), (44.0, 0.8, 2.0), "second")
