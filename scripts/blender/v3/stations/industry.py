"""Industriewerk (F, docs/station-design.md §11 and §12): one ribbed hall hull
with the Schlund in its bow.  Four saw-toothed works halls ride on its back, the
rightmost one seen from behind being the weapon hall with its test gun behind
it, the intake silos sunk into the other aft corner.  The old ammunition bunker
became the stern: the Portallager, a freight fork under a yellow gantry crane."""
from stations import common

ACCENT = "#7B5EA7"

FACE = -70.0              # front face of the gate
FLANK = 74.5              # half width of the hull aft
RIB = 76.0                # ribs and quay roots end here; nothing reaches further behind a quay
TOP, KEEL = 22.0, -52.0
STERN = 40.0              # aft face: the back of the freight cells
FIELD = (0.0, -34.0, STERN + common.CELL_DEPTH)
RAIL_X, RAIL_Y, RAIL_END = 66.0, -11.0, 132.0
BRIDGE = FIELD[2] + 60.0  # gantry bridge
KEEL_LOW = KEEL - 7.0     # underside of the ventral keel
# (z, half width, bottom, top, chamfer) of the hull.
SECTIONS = ((FACE + 0.5, 56.0, -17.0, 19.0, 7.0), (-46.0, 70.0, -31.0, TOP, 10.0),
            (-6.0, FLANK, KEEL, TOP, 10.0), (STERN, FLANK, KEEL, TOP, 10.0))
HALLS = (-48.0, -16.0, 16.0, 48.0)
HALL_HALF = 13.5          # half width of one hall
TOOTH = 10.5              # height of a saw tooth above the back
WEAPON_HALL = 48.0
TEETH = ((-42.0, -29.0), (-29.0, -16.0), (-16.0, -3.0))
RIBS = (-46.0, -26.0, -6.0, 15.0, 37.0)
SILOS = (4.0, 18.0, 32.0)

QUAYS = [{"x0": RIB, "x1": 284.0, "y": 0.0, "z": 0.0},
         {"x0": -RIB, "x1": -284.0, "y": 0.0, "z": 0.0}]


def _both(low, high):
    """A hit box and its mirror image in x."""
    return [(low, high), ((-high[0], low[1], low[2]), (-low[0], high[1], high[2]))]


def _mirrored(items):
    """Projectors and their mirror images in x."""
    return [m for x, y, z, f in items for m in ((x, y, z, f), (-x, y, z, (-f[0], f[1], f[2])))]


LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 4,
    "quays": QUAYS,
    "terminal": {"at": FIELD, "field": "large", "cells": common.cell_grid(0.0, FIELD[1], 8, 2, "comb"),
                 "emitters": 4},
    "turrets": [("M", 0.0, 25.3, -53.0), ("M", 0.0, KEEL_LOW - 0.3, 8.0),
                common.quay_turret(QUAYS[0], "S", below=False), common.quay_turret(QUAYS[1], "S", below=False),
                common.quay_turret(QUAYS[0], "S", below=True), common.quay_turret(QUAYS[1], "S", below=True),
                ("S", 32.0, TOP + 0.3, 30.0), ("S", -32.0, KEEL - 0.3, 30.0)],
    "projectors": _mirrored([
        (36.0, 14.4, FACE + 0.3, (0, 0, -1)),            # bow, above the gate
        (36.0, -13.6, FACE + 0.3, (0, 0, -1)),           # and below it
        (FLANK + 0.2, 6.0, 26.0, (1, 0, 0)),             # flanks, towards the quays
        (FLANK + 0.2, -30.0, 4.0, (1, 0, 0)),
        (20.0, TOP + 0.2, 26.0, (0, 1, 0)),              # back
        (44.0, KEEL - 0.2, 6.0, (0, -1, 0)),             # belly
        (40.0, 6.0, STERN + 0.2, (0, 0, 1)),             # stern, above the cells
        (QUAYS[0]["x1"] + 0.2, 0.0, -8.0, (1, 0, 0)),    # quay tips
        (9.0, RAIL_Y, BRIDGE - 2.2, (0, 0, -1)),         # gantry bridge, into the cells
        (31.0, RAIL_Y, BRIDGE - 2.2, (0, 0, -1)),
    ]),
    "hull": [
        # Bow, around the gate block, in two steps of the wedge.
        ((-59.0, 10.0, FACE + 0.5), (59.0, 20.0, -58.0)),
        ((-59.0, -21.0, FACE + 0.5), (59.0, -10.0, -58.0)),
        *_both((51.0, -10.0, FACE + 0.5), (59.0, 10.0, -58.0)),
        ((-66.0, 10.0, -58.0), (66.0, 21.5, -46.0)),
        ((-66.0, -28.0, -58.0), (66.0, -10.0, -46.0)),
        *_both((51.0, -10.0, -58.0), (66.0, 10.0, -46.0)),
        ((-70.5, 10.0, -46.0), (70.5, 22.0, -26.0)),
        ((-68.0, -39.0, -46.0), (68.0, -10.0, -26.0)),
        *_both((51.0, -10.0, -46.0), (72.5, 10.0, -26.0)),
        # Waist and stern.
        ((-73.5, -40.0, -26.0), (73.5, 13.0, -6.0)),
        ((-63.0, -47.0, -26.0), (63.0, 22.0, -6.0)),
        ((-FLANK, -42.0, -6.0), (FLANK, 12.0, STERN)),
        ((-65.0, KEEL, -6.0), (65.0, TOP, STERN)),
        # Roof: turret plinth, saw teeth, silos, test stand, belt.
        ((-8.0, 19.0, -61.0), (8.0, 25.0, -45.0)),
        *[((x - HALL_HALF, TOP, -42.0), (x + HALL_HALF, TOP + TOOTH - 1.0, -3.0)) for x in HALLS],
        ((-55.0, TOP, -3.0), (-41.0, 33.8, 39.0)),
        ((42.0, TOP, 3.0), (54.0, 33.0, 39.6)),
        ((-5.0, TOP, -3.0), (5.0, 27.6, STERN)),
        ((-5.0, 9.0, STERN), (5.0, 27.0, 48.0)),
        ((-5.0, -9.0, 46.0), (5.0, 9.0, 57.0)),
        # Ventral keel.
        ((-15.0, -54.0, -22.0), (15.0, -46.0, -8.0)),
        ((-22.0, KEEL_LOW, -8.0), (22.0, KEEL, 26.0)),
        ((-15.0, KEEL - 5.0, 26.0), (15.0, KEEL, 39.0)),
        # Gantry crane.
        *_both((RAIL_X - 1.5, RAIL_Y - 1.5, STERN), (RAIL_X + 1.5, RAIL_Y + 1.5, RAIL_END)),
        ((-RAIL_X - 3.0, RAIL_Y - 1.8, BRIDGE - 2.0), (RAIL_X + 3.0, RAIL_Y + 1.8, BRIDGE + 2.0)),
    ],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def section(z):
    """(half width, bottom, top, chamfer) of the hull at z."""
    for a, b in zip(SECTIONS, SECTIONS[1:]):
        if z <= b[0] or b is SECTIONS[-1]:
            t = min(max((z - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(1, 5))


def extrude(s, name, x0, x1, profile, paint):
    """A prism along x from a (z, y) polygon wound counter-clockwise (z right,
    y up)."""
    n = len(profile)
    vertices = [(x, y, z) for x in (x0, x1) for z, y in profile]
    faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    faces += [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)]
    s.mesh(name, vertices, faces, paint)


def flank_strip(s, name, z0, z1, y, height, paint):
    """A strip on both flanks that follows the taper of the hull."""
    for side in (-1.0, 1.0):
        a, b = side * (section(z0)[0] + 0.06), side * (section(z1)[0] + 0.06)
        corners = [(b, y - height / 2, z1), (a, y - height / 2, z0), (a, y + height / 2, z0),
                   (b, y + height / 2, z1)]
        s.quad(name, corners if side > 0 else corners[::-1], paint)


def slope_panel(s, name, x0, x1, z0, z1, up, paint):
    """A flat panel on the back (up=1) or belly (up=-1) of the hull, between two
    of its sections."""
    edge = 2 if up > 0 else 1
    y0, y1 = section(z0)[edge] + up * 0.05, section(z1)[edge] + up * 0.05
    corners = [(x0, y1, z1), (x1, y1, z1), (x1, y0, z0), (x0, y0, z0)]
    s.quad(name, corners if up > 0 else corners[::-1], paint)


def stripes(s, x0, x1, y, z, height, facing, count):
    """Warning stripes along x."""
    width = (x1 - x0) / count
    for i in range(count):
        common.decal(s, "Stripe", (x0 + (i + 0.5) * width, y, z), (width, height, 0.0), facing,
                     "warn" if i % 2 == 0 else "dark")


def hull(s):
    shell = s.loft("Hull", [(z, hx, low, high, chamfer) for z, hx, low, high, chamfer in SECTIONS], "shell")
    parts = [shell]
    ribs = RIBS if s.lod != "LOD2" else RIBS[::2]
    for z in ribs:
        sections = []
        for at in (z - 1.3, z + 1.3):
            hx, low, high, chamfer = section(at)
            sections.append((at, hx + 1.5, low - 1.5, high + 1.5, chamfer + 0.7))
        rib = s.loft("Rib", sections, "accent")
        if z < FACE + common.DESIGN_DEPTH + common.GATE_BACK:
            parts.append(rib)
    common.carve_gate(s, LAYOUT, *parts)
    # Fairings the quay wings grow out of.
    for side in (-1.0, 1.0):
        s.plate("QuayRoot", [(side * 62.0, -60.0), (side * RIB, -48.0), (side * RIB, 0.0), (side * 62.0, 0.0)],
                0.0, 9.0, "second")


def bow(s):
    """Face of the works around the gate and the forecastle turret."""
    ahead, z = (0, 0, -1), FACE + 0.46
    s.cyl("Barbette", (0.0, 22.0, -53.0), 8.6, 6.0, "second", axis="Y", radius_top=7.0, segments=8)
    for side in (-1, 1):
        x0, x1 = sorted((side * 14.0, side * 40.0))
        slope_panel(s, "DeckVent", x0, x1, -64.0, -52.0, 1, "dark")
        slope_panel(s, "ChinStripe", *sorted((side * 24.0, side * 29.0)), -68.0, -47.0, -1, "accent")
        if s.lod != "LOD2":
            slope_panel(s, "DeckSlit", x0 + 3.0, x1 - 3.0, -49.6, -48.6, 1, "window")
        if s.lod == "LOD0":
            for i in range(4):
                slope_panel(s, "DeckLouvre", x0 + 2.0, x1 - 2.0, -61.8 + i * 2.6, -60.9 + i * 2.6, 1.6, "second")
    if s.lod == "LOD2":
        common.decal(s, "Sign", (0.0, 14.6, z), (44.0, 4.4, 0.0), ahead, "accent")
        return
    common.decal(s, "Sign", (0.0, 14.4, z), (50.0, 6.4, 0.0), ahead, "dark")
    common.decal(s, "SignBar", (0.0, 16.4, z - 0.02), (46.0, 1.0, 0.0), ahead, "accent")
    common.decal(s, "SignSlit", (0.0, 13.0, z - 0.02), (30.0, 0.8, 0.0), ahead, "window")
    stripes(s, -26.0, 26.0, -13.6, z, 2.2, ahead, 16 if s.lod == "LOD0" else 8)
    for side in (-1, 1):
        common.decal(s, "BowSlit", (side * 46.0, 14.4, z), (7.0, 0.8, 0.0), ahead, "window")
        if s.lod == "LOD0":
            for i in range(3):
                common.decal(s, "Louvre", (side * 45.0, -12.0 - i * 1.6, z), (9.0, 0.7, 0.0), ahead, "dark")


def halls(s):
    """Four works halls: saw teeth, glazed towards the bow."""
    ahead, peak = (0, 0, -1), TOP + TOOTH
    for x in HALLS:
        weapons = x == WEAPON_HALL
        paint = "accent" if weapons else "hull"
        for z0, z1 in TEETH:
            extrude(s, "Tooth", x - HALL_HALF, x + HALL_HALF,
                    [(z0, TOP - 0.5), (z1, TOP - 0.5), (z1, TOP + 1.2), (z0, peak)], paint)
            if s.lod == "LOD2":
                common.decal(s, "Skylight", (x, TOP + 6.6, z0 - 0.02), (19.0, 1.8, 0.0), ahead, "window")
                continue
            common.decal(s, "Glazing", (x, TOP + 5.8, z0 - 0.02), (2 * HALL_HALF - 2.0, 7.6, 0.0), ahead, "dark")
            common.decal(s, "Skylight", (x, TOP + 6.6, z0 - 0.04), (19.0, 1.0, 0.0), ahead, "window")
            s.box("Ridge", (x, peak, z0 + 0.6), (2 * HALL_HALF + 0.4, 0.8, 1.6), "second" if weapons else "accent")


def silos(s):
    """Intake of the refined goods, sunk halfway into the back."""
    for z in SILOS:
        s.cyl("Silo", (-48.0, TOP, z), 6.8, 18.0, "hull", axis="Y", segments=12)
        s.cyl("SiloCap", (-48.0, TOP + 10.4, z), 6.8, 2.8, "second", axis="Y", radius_top=2.6, segments=12)
        if s.lod == "LOD2":
            continue
        s.cyl("SiloBand", (-48.0, TOP + 5.4, z), 7.05, 2.2, "accent", axis="Y", segments=12)
        s.between("SiloFeed", (-48.0, TOP + 11.6, z), (-36.0, TOP + 6.0, z), 0.7, "second")
    if s.lod != "LOD2":
        s.between("Manifold", (-36.0, TOP + 6.0, -3.0), (-36.0, TOP + 6.0, 34.0), 1.3, "second")
        s.between("ManifoldDrop", (-36.0, TOP + 6.0, 34.0), (-36.0, TOP - 1.0, 37.0), 1.3, "second")


def test_stand(s):
    """Firing stand of the weapon hall: gun on a cradle, aimed at a backstop."""
    x, y = WEAPON_HALL, TOP + 5.6
    s.box("GunBase", (x, TOP + 1.5, 11.0), (11.0, 3.0, 14.0), "dark")
    s.box("GunBreech", (x, y, 10.0), (5.6, 4.8, 12.0), "hull")
    s.cyl("GunBarrel", (x, y, 23.0), 1.6, 14.0, "dark", segments=8)
    s.cyl("GunMuzzle", (x, y, 31.0), 2.3, 2.4, "warn", segments=8)
    s.box("Backstop", (x, TOP + 5.2, 38.2), (12.0, 10.6, 2.4), "dark")
    common.decal(s, "Target", (x, y, 36.94), (6.0, 6.0, 0.0), (0, 0, -1), "warn")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        s.box("GunCheek", (x + side * 3.8, TOP + 4.6, 11.0), (1.8, 4.6, 7.0), "accent")
        s.box("BackstopRib", (x + side * 6.2, TOP + 6.0, 38.2), (1.2, 12.0, 3.0), "warn")
    common.decal(s, "TargetEye", (x, y, 36.9), (2.2, 2.2, 0.0), (0, 0, -1), "dark")
    if s.lod == "LOD0":
        for z in (19.0, 22.5, 26.0):
            s.cyl("CoolRing", (x, y, z), 2.1, 0.8, "second", segments=8)
        for side in (-1, 1):
            for i in range(6):
                common.decal(s, "StandStripe", (x + side * 7.4, TOP + 0.03, 6.0 + i * 5.6), (1.0, 0.0, 2.8),
                             (0, 1, 0), "warn")


def belt(s):
    """Belt from the halls down to the Portallager."""
    s.box("Belt", (0.0, TOP + 2.2, 18.5), (9.0, 5.4, 43.0), "second")
    s.box("BeltRoof", (0.0, TOP + 5.2, 18.5), (7.0, 0.9, 43.0), "accent")
    extrude(s, "Chute", -4.5, 4.5, [(56.0, -9.0), (56.0, -4.0), (STERN, TOP + 4.9), (STERN, TOP - 1.0)], "second")
    s.box("ChuteMouth", (0.0, -6.5, 55.4), (10.0, 5.4, 2.4), "accent")
    # Cover strip on the upper face of the chute, a hair proud of it.
    lift_y, lift_z = 0.03, 0.06
    top, foot = (TOP + 4.9 + lift_y, STERN + lift_z), (-4.0 + lift_y, 56.0 + lift_z)
    s.quad("ChuteCover", [(-2.6, foot[0], foot[1]), (2.6, foot[0], foot[1]), (2.6, top[0], top[1]),
                          (-2.6, top[0], top[1])], "accent")
    if s.lod == "LOD2":
        return
    for z in (6.0, 26.0):
        s.box("BeltFrame", (0.0, TOP + 2.6, z), (11.0, 6.6, 1.6), "dark")
    for side in (-1, 1):
        for i in range(4 if s.lod == "LOD0" else 2):
            common.decal(s, "BeltSlit", (side * 4.53, TOP + 3.0, 10.0 + i * (4.0 if s.lod == "LOD0" else 8.0)),
                         (0.0, 0.8, 2.4), (side, 0, 0), "window")


def crane(s):
    """Yellow gantry crane over the freight field."""
    detail = s.lod == "LOD0"
    for side in (-1.0, 1.0):
        x = side * RAIL_X
        s.box("CraneRail", (x, RAIL_Y, (STERN + RAIL_END) / 2.0), (3.0, 3.0, RAIL_END - STERN), "warn")
        s.between("CraneStay", (x, TOP - 5.0, STERN), (x, RAIL_Y + 1.0, BRIDGE - 3.0), 0.9, "warn")
        s.box("CraneTruck", (x, RAIL_Y, BRIDGE), (6.0, 3.6, 8.0), "dark")
        if s.lod == "LOD2":
            continue
        s.box("CraneFoot", (x, RAIL_Y, STERN + 2.0), (5.0, 8.0, 4.0), "second")
        s.box("CraneStayFoot", (x, TOP - 5.0, STERN + 0.8), (4.0, 4.0, 1.6), "dark")
        s.between("CraneBrace", (x, -24.0, STERN), (x, RAIL_Y - 1.0, STERN + 20.0), 0.9, "second")
        s.box("CraneStop", (x, RAIL_Y, RAIL_END - 1.0), (4.0, 4.0, 2.0), "dark")
    s.box("CraneBridge", (0.0, RAIL_Y, BRIDGE), (2 * RAIL_X - 6.0, 3.2, 4.0), "warn")
    s.box("Trolley", (-18.0, RAIL_Y + 3.0, BRIDGE), (9.0, 3.0, 6.4), "dark")
    if s.lod == "LOD2":
        return
    s.box("Spreader", (-18.0, RAIL_Y - 2.0, BRIDGE + 0.4), (10.0, 0.8, 3.0), "accent")
    s.box("TrolleyLamp", (-18.0, RAIL_Y + 4.8, BRIDGE), (2.0, 0.6, 2.0), "warn")
    if detail:
        for side in (-1, 1):
            for i in range(5):
                common.decal(s, "BridgeMark", (side * (16.0 + i * 9.0), RAIL_Y + 1.62, BRIDGE), (3.0, 0.0, 4.0),
                             (0, 1, 0), "dark")
            for i in range(7):
                common.decal(s, "RailLamp", (side * RAIL_X, RAIL_Y + 1.52, STERN + 10.0 + i * 12.0),
                             (1.0, 0.0, 1.6), (0, 1, 0), "window")


def stern(s):
    """Armoured wall behind the cells, the last of the old bunker."""
    aft, z = (0, 0, 1), STERN + 0.02
    if s.lod == "LOD2":
        common.decal(s, "Armour", (0.0, -34.0, z), (126.0, 33.0, 0.0), aft, "dark")
        common.decal(s, "ArmourBand", (0.0, -15.6, z), (126.0, 2.4, 0.0), aft, "warn")
        return
    common.decal(s, "Armour", (0.0, -33.5, z), (126.0, 34.0, 0.0), aft, "dark")
    stripes(s, -63.0, 63.0, -15.0, z + 0.02, 2.6, aft, 28 if s.lod == "LOD0" else 14)
    common.decal(s, "SternSlit", (0.0, 15.0, z), (84.0, 0.8, 0.0), aft, "window")
    for side in (-1, 1):
        common.decal(s, "SternSlit", (side * 52.0, -3.0, z), (14.0, 0.8, 0.0), aft, "window")
        common.decal(s, "DoorFrame", (side * 20.0, -5.0, z), (13.0, 15.0, 0.0), aft, "accent")
        common.decal(s, "BlastDoor", (side * 20.0, -5.6, z + 0.02), (10.0, 13.0, 0.0), aft, "dark")
        common.decal(s, "DoorBar", (side * 20.0, -5.6, z + 0.04), (10.0, 1.6, 0.0), aft, "warn")
        common.decal(s, "SternRib", (side * 66.0, -30.0, z), (2.4, 20.0, 0.0), aft, "accent")


def flanks(s):
    """A few narrow light slits in two bands."""
    if s.lod == "LOD2":
        flank_strip(s, "FlankSlit", -2.0, 36.0, 10.0, 1.2, "window")
        flank_strip(s, "FlankBand", -44.0, 36.0, -20.0, 2.4, "dark")
        return
    for z0, z1 in ((-43.0, -29.0), (-23.0, -9.0)):
        flank_strip(s, "FlankSlit", z0, z1, 10.5, 0.8, "window")
    for z0, z1 in ((-2.0, 11.0), (19.0, 33.0)):
        flank_strip(s, "FlankSlit", z0, z1, 10.5, 0.8, "window")
        flank_strip(s, "FlankSlit", z0, z0 + 7.0, -16.0, 0.8, "window")
        flank_strip(s, "FlankSlit", z1 - 7.0, z1, -34.0, 0.8, "window")
    for z0, z1 in ((-23.0, -9.0), (-3.0, 12.0), (18.0, 34.0)):
        flank_strip(s, "FlankBand", z0, z1, -22.0, 3.4, "dark")
        flank_strip(s, "FlankLine", z0, z1, -25.0, 0.6, "accent")


def keel(s):
    """Ventral spine that carries the lower turret."""
    s.loft("Keel", [(-30.0, 9.0, -44.0, -35.0, 3.0), (-8.0, 22.0, KEEL_LOW, KEEL + 2.0, 4.0),
                    (26.0, 22.0, KEEL_LOW, KEEL + 2.0, 4.0), (39.0, 15.0, KEEL - 5.0, KEEL + 2.0, 3.0)], "second")
    for side in (-1, 1):
        common.decal(s, "KeelGlow", (side * 14.0, KEEL_LOW - 0.02, 9.0), (2.0, 0.0, 30.0), (0, -1, 0), "engine")
        if s.lod != "LOD2":
            common.decal(s, "KeelSlit", (side * 22.02, KEEL - 1.5, 9.0), (0.0, 0.8, 28.0), (side, 0, 0), "window")
    if s.lod != "LOD0":
        return
    # Cooling ribs and hatches on the belly.
    for side in (-1, 1):
        for i in range(5):
            s.box("BellyFin", (side * 56.0, KEEL - 0.4, 0.0 + i * 8.0), (12.0, 0.8, 2.0), "dark")
        common.decal(s, "BellyHatch", (side * 32.0, KEEL - 0.02, 24.0), (10.0, 0.0, 14.0), (0, -1, 0), "dark")


def body(s):
    s.paint["shell"] = "#8B939C"
    hull(s)
    bow(s)
    halls(s)
    silos(s)
    test_stand(s)
    belt(s)
    crane(s)
    stern(s)
    flanks(s)
    keel(s)
