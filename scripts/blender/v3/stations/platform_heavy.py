"""Zitadelle (docs/station-design.md §8, §11, §12): unbemannte Festung.  Ein
keilförmiger Panzerkern mit dem Schlund als Gesicht, vier diagonale Ausleger
mit Turmtrommeln, je eine schwere Barbette oben und unten und am Heck der
Nachschubschacht mit vier Zellen.  Die Türme stehen oben und unten gleich
verteilt."""
import math

from stations import common

ACCENT = "#3A5A8C"

FACE = -62.0
# The keep: (z, half width, half height, chamfer), symmetric about y = 0.
KEEP = [(-61.5, 53.0, 14.0, 6.0), (-50.0, 55.5, 22.0, 9.0), (-30.0, 55.5, 28.0, 12.5),
        (8.0, 48.0, 28.0, 12.5), (24.0, 40.0, 22.0, 9.0)]

# Turret drums: |x| and the z of the front and rear pair.
DRUM_X, FRONT_Z, REAR_Z = 80.0, -76.0, 66.0
DRUMS = [(sx, z) for z in (FRONT_Z, REAR_Z) for sx in (-1, 1)]
# Roof and keel of the polar barbettes.
POLE_Z, POLE_Y = -12.0, 38.0

# Supply shaft: centre of the open face of the cell wall.
SHAFT_Y, SHAFT_Z = -20.0, 50.0


def _boxes_both_sides(low, high):
    """A box and its mirror image in x."""
    mirrored = ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))
    return [(low, high), mirrored]


def _boxes_both_halves(low, high):
    """A box and its mirror image in y."""
    mirrored = ((low[0], -high[1], low[2]), (high[0], -low[1], high[2]))
    return [(low, high), mirrored]


def _hull():
    boxes = []
    # Keep: brow and glacis over the gate, the deck behind them, the flanks.
    boxes += _boxes_both_halves((-39.0, 13.0, -66.8), (39.0, 16.2, -60.0))
    boxes += _boxes_both_halves((-46.0, 10.0, -60.0), (46.0, 20.0, -48.0))
    boxes += _boxes_both_halves((-49.0, 10.0, -48.0), (49.0, 21.0, -18.0))
    boxes += _boxes_both_halves((-44.0, 21.0, -36.0), (44.0, 27.8, -18.0))
    boxes += _boxes_both_sides((50.0, -13.0, -56.0), (54.5, 13.0, -18.0))
    boxes += [((-48.0, -16.0, -18.0), (48.0, 16.0, 8.0)),
              ((-40.0, -27.8, -18.0), (40.0, 27.8, 8.0)),
              ((-40.0, -13.0, 8.0), (40.0, 13.0, 24.0)),
              ((-32.0, -22.0, 8.0), (32.0, 22.0, 24.0))]
    # Front bastions and flank sponsons.
    boxes += _boxes_both_sides((50.5, -16.0, -65.8), (60.7, 16.0, -38.0))
    boxes += _boxes_both_sides((47.0, -9.0, -22.0), (58.3, 9.0, -2.0))
    # Armour ridges and polar barbettes.
    for low, high in _boxes_both_sides((26.0, 27.8, -32.0), (34.0, 30.8, 4.0)):
        boxes += _boxes_both_halves(low, high)
    boxes += _boxes_both_halves((-16.8, 27.8, POLE_Z - 16.8), (16.8, 32.0, POLE_Z + 16.8))
    boxes += _boxes_both_halves((-11.0, 32.0, POLE_Z - 11.0), (11.0, POLE_Y, POLE_Z + 11.0))
    # Turret drums.
    for sx, z in DRUMS:
        x = sx * DRUM_X
        boxes += [((x - 12.2, -8.0, z - 7.5), (x + 12.2, 8.0, z + 7.5)),
                  ((x - 7.5, -10.0, z - 12.2), (x + 7.5, 10.0, z + 12.2))]
    # Booms, stepped along the diagonals.
    for x, z in ((52.0, -41.0), (60.0, -51.0), (68.0, -61.0)):
        boxes += _boxes_both_sides((x - 6.5, -7.5, z - 6.5), (x + 6.5, 7.5, z + 6.5))
    for x, z in ((42.0, 25.0), (51.0, 35.0), (60.0, 45.0), (68.0, 53.0)):
        boxes += _boxes_both_sides((x - 6.5, -7.5, z - 6.5), (x + 6.5, 7.5, z + 6.5))
    # Casemate over the shaft and the frame of the shaft itself.
    boxes += [((-27.0, -3.0, 24.0), (27.0, 20.0, 34.0)),
              ((-22.0, -1.0, 34.0), (22.0, 18.0, 43.8))]
    boxes += _boxes_both_sides((15.2, -38.0, 24.0), (20.8, -3.0, 42.0))
    boxes += [((-20.8, -39.8, 24.0), (20.8, -35.2, 42.0)),
              ((-20.8, -4.8, 24.0), (20.8, -3.0, 42.0)),
              # Crane beam over the field.
              ((-22.0, 2.0, 58.0), (22.0, 5.4, 62.0))]
    return boxes


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "rake": 0.0, "taper": 0.0,  # platforms keep their shape
    "bays": 2,
    "terminal": {"at": (0.0, SHAFT_Y, SHAFT_Z), "field": "small",
                 "cells": common.cell_grid(0.0, SHAFT_Y, 2, 2, "comb"), "emitters": 2},
    "turrets": (
        [("L", 0.0, up * (POLE_Y + 0.3), POLE_Z) for up in (1, -1)]
        # Front drums carry the medium guns on top, the rear drums below.
        + [(size, sx * DRUM_X, up * 10.3, FRONT_Z) for sx in (-1, 1) for size, up in (("M", 1), ("S", -1))]
        + [(size, sx * DRUM_X, up * 10.3, REAR_Z) for sx in (-1, 1) for size, up in (("S", 1), ("M", -1))]
    ),
    "projectors": (
        # Drums: ahead, astern and outwards.
        [(sx * DRUM_X, 0.0, FRONT_Z - 12.4, (0, 0, -1)) for sx in (-1, 1)]
        + [(sx * DRUM_X, 0.0, REAR_Z + 12.4, (0, 0, 1)) for sx in (-1, 1)]
        + [(sx * (DRUM_X + 12.4), 0.0, z, (sx, 0, 0)) for sx, z in DRUMS]
        # Armour ridges: up and down.
        + [(sx * 30.0, up * 31.0, -6.0, (0, up, 0)) for sx in (-1, 1) for up in (1, -1)]
        # Bastions, sponsons and casemate.
        + [(sx * 55.5, -7.0, -66.0, (0, 0, -1)) for sx in (-1, 1)]
        + [(sx * 58.5, 0.0, -12.0, (sx, 0, 0)) for sx in (-1, 1)]
        + [(sx * 14.0, 10.0, 44.0, (0, 0, 1)) for sx in (-1, 1)]
    ),
    "hull": _hull(),
}


def build(s):
    common.assemble(s, LAYOUT, body)


# --------------------------------------------------------------------- geometry
def keep_at(z):
    """(half width, half height, chamfer) of the keep at z."""
    for a, b in zip(KEEP, KEEP[1:]):
        if z <= b[0]:
            t = min(max((z - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 4))
    return KEEP[-1][1:]


def tube(s, name, rings, paint):
    """A closed body through rings of equal length.  The points of a ring run
    so that e1 x e2 points against the direction from ring to ring."""
    n = len(rings[0])
    faces = [tuple(range(n)), tuple(reversed(range(n * (len(rings) - 1), n * len(rings))))]
    for k in range(len(rings) - 1):
        a, b = k * n, (k + 1) * n
        faces += [(a + i, b + i, b + (i + 1) % n, a + (i + 1) % n) for i in range(n)]
    return s.mesh(name, [p for ring in rings for p in ring], faces, paint)


def _section(u, v, ch):
    return [(u, v - ch), (u - ch, v), (-u + ch, v), (-u, v - ch),
            (-u, -v + ch), (-u + ch, -v), (u - ch, -v), (u, -v + ch)]


def upright(s, name, cx, cz, rings, paint):
    """Octagonal body around a vertical axis, faces square to x and z;
    `rings` are (y, half, chamfer) from bottom to top."""
    return tube(s, name, [[(cx + u, y, cz + v) for u, v in _section(half, half, ch)] for y, half, ch in rings], paint)


def beam(s, name, sections, paint):
    """A level boom; `sections` are (x, z, half width, half height, chamfer)."""
    (x0, z0), (x1, z1) = sections[0][:2], sections[-1][:2]
    length = math.hypot(x1 - x0, z1 - z0)
    ex, ez = -(z1 - z0) / length, (x1 - x0) / length
    rings = []
    for x, z, half, high, ch in sections:
        points = ([(half, high), (-half, high), (-half, -high), (half, -high)] if s.lod == "LOD2"
                  else _section(half, high, ch))
        rings.append([(x + ex * u, v, z + ez * u) for u, v in points])
    return tube(s, name, rings, paint)


def roof(s, name, up, z0, z1, x0, x1, paint):
    """A strip lying on the deck (up=1) or keel (up=-1) of the keep."""
    y0, y1 = up * (keep_at(z0)[1] + 0.06), up * (keep_at(z1)[1] + 0.06)
    corners = [(x0, y1, z1), (x1, y1, z1), (x1, y0, z0), (x0, y0, z0)]
    s.quad(name, corners if up > 0 else corners[::-1], paint)


def flank(s, name, side, z0, z1, y0, y1, paint):
    """A strip lying on the side of the keep."""
    a, b = side * (keep_at(z0)[0] + 0.06), side * (keep_at(z1)[0] + 0.06)
    corners = [(b, y0, z1), (a, y0, z0), (a, y1, z0), (b, y1, z1)]
    s.quad(name, corners if side > 0 else corners[::-1], paint)


# ------------------------------------------------------------------------- parts
def keep(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    profile = KEEP if fine else [KEEP[0], KEEP[1], KEEP[2], KEEP[4]]
    parts = [s.loft("Keep", [(z, hw, -hh, hh, ch) for z, hw, hh, ch in profile], "armor")]
    # Two belts in the fleet colour.
    for z0, z1 in ((-29.0, -24.0), (10.0, 15.0)):
        sections = []
        for z in (z0, z1):
            hw, hh, ch = keep_at(z)
            sections.append((z, hw + 0.45, -hh - 0.45, hh + 0.45, ch + 0.18))
        parts.append(s.loft("Belt", sections, "accent"))
    common.carve_gate(s, LAYOUT, *parts)

    for up in (1, -1):
        # Brow and sill: a wedge visor over and under the gate.
        def visor(z, hw, inner, outer, ch):
            low, high = sorted((up * inner, up * outer))
            return (z, hw, low, high, ch)

        # It starts above the header of the gate block, clear of the bay numbers.
        s.loft("Visor", [visor(-67.0, 38.0, 13.0, 15.4, 0.9), visor(-57.0, 45.0, 13.0, 21.5, 3.5),
                         visor(-48.0, 38.0, 14.0, 20.0, 3.0)], "second")
        if fine:
            for i in range(12):
                common.decal(s, "LipStripe", (-33.0 + i * 6.0, up * 14.2, -67.03), (6.0, 1.6, 0.0), (0, 0, -1),
                             "warn" if i % 2 == 0 else "dark")
        for side in (-1, 1):
            # Accent chevrons running up the glacis.
            for z0, z1 in ((-60.0, -50.0), (-50.0, -31.0)):
                x0, x1 = sorted((side * 40.0, side * 43.5))
                roof(s, "Chevron", up, z0, z1, x0, x1, "accent")
            # Armour ridge carrying a tractor emitter.
            s.loft("Ridge", [visor(z, hx, inner, outer, ch) + (side * 30.0,)
                             for z, hx, inner, outer, ch in ((-42.0, 2.0, 24.0, 27.6, 0.8),
                                                             (-32.0, 4.2, 26.0, 31.0, 1.6),
                                                             (2.0, 4.2, 26.0, 31.0, 1.6),
                                                             (10.0, 2.0, 26.0, 28.6, 0.8))], "plate")
    if not fine:
        return
    for side in (-1, 1):
        # Narrow light slits in two bands.
        for y in (-9.0, 9.0):
            flank(s, "Slit", side, -46.0, -33.0, y - 0.45, y + 0.45, "window")
            flank(s, "Slit", side, 9.0, 21.0, y - 0.45, y + 0.45, "window")
        flank(s, "Seam", side, -48.0, 8.0, -0.6, 0.6, "dark")
    if not detail:
        return
    for up in (1, -1):
        for side in (-1, 1):
            # Deck plates, vents and seams between barbette and ridge.
            for z0, z1, paint in ((-22.0, -13.0, "plate"), (-11.0, -2.0, "plate"), (0.0, 7.0, "dark")):
                x0, x1 = sorted((side * 18.5, side * 25.0))
                roof(s, "DeckPlate", up, z0, z1, x0, x1, paint)
            for z0 in (-46.0, -40.0, -34.0):
                x0, x1 = sorted((side * 6.0, side * 20.0))
                roof(s, "Louvre", up, z0, z0 + 2.4, x0, x1, "dark")
            x0, x1 = sorted((side * 28.0, side * 36.0))
            roof(s, "Seam", up, -50.0, -42.0, x0, x1, "dark")
            for z in (-28.0, -21.0, -14.0, -7.0, 0.0):
                common.decal(s, "RidgeSlit", (side * 34.24, up * 28.4, z), (0.0, 0.7, 4.0), (side, 0, 0), "window")


def bastions(s):
    """Gate towers at the front corners and the emitter sponsons on the flanks."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for side in (-1, 1):
        x = side * 55.5
        s.loft("Bastion", [(-66.0, 3.8, -13.0, 13.0, 1.5, x), (-58.0, 5.25, -18.0, 18.0, 2.4, x),
                           (-46.0, 5.25, -18.0, 18.0, 2.4, x), (-36.0, 3.0, -11.0, 11.0, 1.3, side * 52.0)], "armor")
        sponson = side * 52.0
        s.loft("Sponson", [(-26.0, 4.0, -6.0, 6.0, 1.6, side * 50.0), (-20.0, 6.5, -9.5, 9.5, 2.4, sponson),
                           (-4.0, 6.5, -9.5, 9.5, 2.4, sponson), (3.0, 3.0, -5.0, 5.0, 1.2, side * 47.0)],
               "second")
        if not fine:
            common.decal(s, "BastionStripe", (x, 5.0, -66.03), (2.2, 10.0, 0.0), (0, 0, -1), "accent")
            continue
        # A sensor eye instead of a window: the platform is unmanned.
        s.cyl("Eye", (x, 6.0, -66.3), 2.9, 0.6, "dark", segments=8)
        s.cyl("EyeRim", (x, 6.0, -66.2), 3.4, 0.3, "accent", segments=8)
        s.cyl("EyeGlow", (x, 6.0, -66.7), 1.4, 0.3, "engine", segments=8)
        for up in (1, -1):
            common.decal(s, "BastionBand", (side * 60.78, up * 9.0, -52.0), (0.0, 2.0, 12.0), (side, 0, 0), "accent")
            common.decal(s, "SponsonSlit", (side * 58.53, up * 5.0, -12.0), (0.0, 0.7, 12.0), (side, 0, 0), "window")
        if detail:
            for z in (-55.0, -50.0, -45.0):
                common.decal(s, "BastionVent", (side * 60.79, 0.0, z), (0.0, 9.0, 2.4), (side, 0, 0), "dark")


def booms(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for sx, z in DRUMS:
        front = z == FRONT_Z
        root = (sx * 45.0, -32.0) if front else (sx * 31.0, 13.0)
        end = (sx * (DRUM_X - 5.0), z + 5.0 if front else z - 5.0)

        def at(t, half, high, ch):
            return (root[0] + (end[0] - root[0]) * t, root[1] + (end[1] - root[1]) * t, half, high, ch)

        def size(t):
            return (9.5 - 3.0 * t, 8.0 - 2.5 * t, 3.4 - 1.0 * t)

        beam(s, "Boom", [at(0.0, *size(0.0)), at(1.0, *size(1.0))], "armor")
        for up in (1, -1):
            points = [at(t, 0.0, 0.0, 0.0)[:2] for t in (0.05, 0.92)]
            heights = [up * (size(t)[1] + 0.06) for t in (0.05, 0.92)]
            dx, dz = points[1][0] - points[0][0], points[1][1] - points[0][1]
            length = math.hypot(dx, dz)
            ex, ez = -dz / length, dx / length
            corners = [(points[0][0] + ex * 1.8, heights[0], points[0][1] + ez * 1.8),
                       (points[1][0] + ex * 1.8, heights[1], points[1][1] + ez * 1.8),
                       (points[1][0] - ex * 1.8, heights[1], points[1][1] - ez * 1.8),
                       (points[0][0] - ex * 1.8, heights[0], points[0][1] - ez * 1.8)]
            s.quad("BoomSpine", corners[::-1] if up > 0 else corners, "accent")
        if not fine:
            continue
        # Armour collars across the boom.
        for t in (0.58, 0.8) if detail else (0.7,):
            half, high, ch = size(t)
            beam(s, "BoomCollar", [at(t - 0.04, half + 0.9, high + 0.9, ch + 0.3),
                                   at(t + 0.04, half + 0.9, high + 0.9, ch + 0.3)],
                 "second")
        # Strut from the keel to the drum.
        foot = (sx * 40.0, -20.0, -40.0 if front else 14.0)
        s.between("Brace", foot, (sx * (DRUM_X - 6.0), -7.0, z + 6.0 if front else z - 6.0), 1.9, "dark")


def drums(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for sx, z in DRUMS:
        x = sx * DRUM_X
        upright(s, "Drum", x, z, [(-10.0, 8.6, 3.6), (-6.0, 12.0, 5.0), (6.0, 12.0, 5.0), (10.0, 8.6, 3.6)],
                "second")
        upright(s, "DrumBelt", x, z, [(-3.2, 12.4, 5.2), (3.2, 12.4, 5.2)], "accent")
        if not fine:
            continue
        for up in (1, -1):
            upright(s, "DrumSeam", x, z, [(up * 5.6 - 0.4, 12.15, 5.05), (up * 5.6 + 0.4, 12.15, 5.05)], "dark")
        if not detail:
            continue
        # Running lights and hazard marks on the outer faces.
        for facing in ((sx, 0, 0), (0, 0, -1 if z == FRONT_Z else 1)):
            axis = 0 if facing[0] else 2
            for shift in (-5.0, -3.6, 3.6, 5.0):
                centre = [x, 0.0, z]
                centre[axis] += facing[axis] * 12.43
                centre[2 - axis] += shift
                common.decal(s, "Hazard", tuple(centre), (1.0, 4.6, 1.0), facing,
                             "warn" if abs(shift) > 4.0 else "dark")
            for up in (1, -1):
                centre = [x, up * 4.6, z]
                centre[axis] += facing[axis] * 12.05
                common.decal(s, "DrumLamp", tuple(centre), (1.8, 0.7, 1.8), facing, "engine")


def barbettes(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for up in (1, -1):
        def ring(height, half, ch):
            return (up * height, half, ch)

        def body_of(name, rings, paint):
            upright(s, name, 0.0, POLE_Z, rings if up > 0 else rings[::-1], paint)

        body_of("Barbette", [ring(24.0, 17.0, 7.0), ring(31.0, 17.0, 7.0), ring(POLE_Y, 11.0, 4.6)], "second")
        body_of("BarbetteBelt", [ring(29.0, 17.35, 7.15), ring(31.4, 17.35, 7.15)][::1], "accent")
        if not fine:
            continue
        body_of("BarbetteCap", [ring(36.6, 12.0, 5.0), ring(37.7, 11.6, 4.8)], "dark")
        for sx in (-1, 1):
            for sz in (-1, 1):
                # Buttress fins on the diagonals.
                s.between("Buttress", (sx * 18.0, up * 27.0, POLE_Z + sz * 18.0),
                          (sx * 8.0, up * 36.0, POLE_Z + sz * 8.0), 1.9, "dark")
        if detail:
            for side in (-1, 1):
                common.decal(s, "BarbetteSlit", (side * 17.04, up * 26.4, POLE_Z), (0.0, 0.7, 14.0), (side, 0, 0),
                             "window")
                common.decal(s, "BarbetteSlit", (0.0, up * 26.4, POLE_Z + side * 17.04), (14.0, 0.7, 0.0),
                             (0, 0, side), "window")


def supply_shaft(s):
    """Casemate at the stern, the armoured frame around the four cells and the
    crane above the field."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.loft("Casemate", [(18.0, 30.0, -4.0, 24.0, 8.0), (34.0, 27.0, -3.0, 22.0, 8.0),
                        (44.0, 22.0, -1.0, 18.0, 6.0)], "armor")

    def ring(half, low, high, ch, z):
        mid, reach = (low + high) / 2.0, (high - low) / 2.0
        order = [(-half + ch, -reach), (half - ch, -reach), (half, -reach + ch), (half, reach - ch),
                 (half - ch, reach), (-half + ch, reach), (-half, reach - ch), (-half, -reach + ch)]
        return [(u, mid + v, z) for u, v in order]

    # Outer ring at both ends, then the inner ring.
    vertices = (ring(21.0, -40.0, -3.0, 5.0, 24.0) + ring(20.6, -39.6, -3.4, 5.0, 42.0)
                + ring(15.2, -35.2, -4.8, 0.4, 24.0) + ring(15.2, -35.2, -4.8, 0.4, 42.0))
    faces = []
    for i in range(8):
        j = (i + 1) % 8
        faces += [(i, j, 8 + j, 8 + i), (16 + i, 24 + i, 24 + j, 16 + j),
                  (8 + i, 8 + j, 24 + j, 24 + i), (j, i, 16 + i, 16 + j)]
    s.mesh("ShaftFrame", vertices, faces, "second")

    for side in (-1, 1):
        s.box("CraneRail", (side * 17.0, 3.6, 51.0), (2.0, 2.0, 20.0), "second")
    s.box("CraneBeam", (0.0, 3.7, 60.0), (44.0, 3.2, 3.6), "accent")
    if not fine:
        return
    s.box("CraneTrolley", (6.0, 1.7, 60.0), (6.0, 1.2, 5.0), "warn")
    for side in (-1, 1):
        s.between("CraneStrut", (side * 17.0, 14.0, 42.0), (side * 17.0, 4.0, 55.0), 0.8, "dark")
        common.decal(s, "ShaftSlit", (side * 18.1, -20.0, 42.03), (1.0, 22.0, 0.0), (0, 0, 1), "window")
    for i in range(7):
        common.decal(s, "ShaftStripe", (-15.0 + i * 5.0, -37.4, 42.03), (5.0, 2.0, 0.0), (0, 0, 1),
                     "warn" if i % 2 == 0 else "dark")
    common.decal(s, "CasemateSlit", (0.0, 14.0, 44.03), (18.0, 0.8, 0.0), (0, 0, 1), "window")
    common.decal(s, "CasemateBand", (0.0, 3.0, 44.03), (30.0, 2.0, 0.0), (0, 0, 1), "accent")
    # Station keeping nozzles and blast doors on the stern of the keep.
    for side in (-1, 1):
        for up in (1, -1):
            s.cyl("Nozzle", (side * 34.0, up * 9.0, 24.6), 3.4, 1.4, "dark", segments=8)
            s.cyl("NozzleGlow", (side * 34.0, up * 9.0, 25.4), 1.5, 0.3, "engine", segments=8)
    if not detail:
        return
    s.box("CraneGrab", (6.0, 0.6, 60.0), (3.0, 1.0, 3.0), "dark")
    for x in (-13.0, -4.3, 4.3, 13.0):
        common.decal(s, "CraneLamp", (x, 3.7, 61.83), (1.2, 1.2, 0.0), (0, 0, 1), "engine")
    for side in (-1, 1):
        for z in (26.0, 30.0, 34.0):
            common.decal(s, "CasemateVent", (side * 29.0, 11.0, z), (0.0, 9.0, 2.0), (side, 0, 0), "dark")


def masts(s):
    """Sensor mast on the casemate and a whip aerial under the keel."""
    fine = s.lod != "LOD2"
    s.box("MastFoot", (0.0, 23.5, 30.0), (12.0, 5.0, 10.0), "dark")
    s.box("Mast", (0.0, 35.0, 31.0), (2.0, 20.0, 2.0), "dark")
    s.box("Array", (0.0, 42.0, 31.0), (18.0, 2.6, 1.2), "accent")
    s.box("MastLamp", (0.0, 46.0, 31.0), (2.2, 2.0, 2.2), "engine")
    s.box("Aerial", (0.0, -35.0, 14.0), (1.2, 16.0, 1.2), "dark")
    if not fine:
        return
    s.box("AerialLamp", (0.0, -43.5, 14.0), (1.6, 1.4, 1.6), "engine")
    s.box("AerialFoot", (0.0, -26.0, 14.0), (8.0, 4.0, 8.0), "second")
    for side in (-1, 1):
        s.between("Whip", (side * 4.0, 24.0, 33.0), (side * 8.0, 43.0, 35.0), 0.25)
        s.box("ArrayTip", (side * 9.6, 42.0, 31.0), (1.2, 4.6, 1.6), "second")


def body(s):
    s.paint["armor"] = "#99A1A8"
    s.paint["plate"] = "#7D868F"
    keep(s)
    bastions(s)
    booms(s)
    drums(s)
    barbettes(s)
    supply_shaft(s)
    masts(s)
