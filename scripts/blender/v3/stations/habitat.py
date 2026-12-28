"""Habitat (docs/station-design.md H): four bay decks, one dock arm and one liner
arm, a flat living ring above the docks, three garden domes on top, a white
medical wing below deck 1 and a cargo yard under the keel."""
import math

from stations import common

ACCENT = "#E8A06A"

# Paints of this station only (medical white and red, plants in the domes).
PAINTS = {"medic": "#F0F2F1", "red": "#C8332E", "leaf": "#5E9B55"}

FACE = -60.0
DECK_Y = (-24.0, -8.0, 8.0, 24.0)
ARM_ROOT = 22.0
RING_Y, RING_IN, RING_OUT, RING_HALF = 70.0, 82.0, 98.0, 6.0
YARD_Y, YARD_Z = -60.0, 4.0
SLOTS_X = (-52.0, -38.0, -24.0, -10.0, 10.0, 24.0, 38.0, 52.0)

LAYOUT = {
    "decks": [(0.0, y, FACE) for y in DECK_Y],
    # +X dock arm (tip 230), -X liner arm (tip -290): 520 overall.
    "arms": [{"x0": ARM_ROOT, "x1": 230.0, "y": 0.0, "z": 0.0},
             {"x0": -ARM_ROOT, "x1": -290.0, "y": 0.0, "z": 0.0}],
    # The front pair sits on the roof of deck 4: (20, 20, -20) lies inside the decks.
    "turrets": [("S", -42.0, 32.3, -42.0), ("S", 42.0, 32.3, -42.0),
                ("S", -22.0, 20.0, 22.0), ("S", 22.0, 20.0, 22.0)],
    "containers": [(x, YARD_Y, YARD_Z, 0.0) for x in SLOTS_X],
    "projectors": [(-62.0, -66.0, 4.0, (-1, 0, 0)), (62.0, -66.0, 4.0, (1, 0, 0)),
                   (0.0, -66.0, 20.0, (0, 0, 1))],
    "hull": [((-24.0, -48.0, -20.0), (24.0, 84.0, 24.0)),
             ((-44.0, -48.0, -58.0), (44.0, -32.0, -18.0)),
             ((-20.0, -46.0, 18.0), (20.0, -20.0, 40.0)),
             ((-62.0, -68.0, -10.0), (62.0, -53.0, 20.0)),
             ((-66.0, 82.0, -18.0), (66.0, 116.0, 18.0)),
             ((82.0, 64.0, -40.0), (98.0, 76.0, 40.0)), ((-98.0, 64.0, -40.0), (-82.0, 76.0, 40.0)),
             ((-40.0, 64.0, 82.0), (40.0, 76.0, 98.0)), ((-40.0, 64.0, -98.0), (40.0, 76.0, -82.0)),
             ((48.0, 64.0, 48.0), (76.0, 76.0, 76.0)), ((-76.0, 64.0, 48.0), (-48.0, 76.0, 76.0)),
             ((48.0, 64.0, -76.0), (76.0, 76.0, -48.0)), ((-76.0, 64.0, -76.0), (-48.0, 76.0, -48.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    s.paint.update(PAINTS)
    core(s)
    deck_fronts(s)
    medical_wing(s)
    ring(s)
    domes(s)
    cargo_yard(s)


def core(s):
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.cyl("Core", (0.0, 7.0, 0.0), 24.0, 110.0, "hull", axis="Y", segments=8)
    for y in (-30.0, 30.0, 56.0):
        s.cyl("CoreBand", (0.0, y, 0.0), 24.8, 2.0, "accent", axis="Y", segments=8)
    for y in (-17.5, 40.0):
        s.cyl("Walkway", (0.0, y, 0.0), 27.0, 0.7, "dark", axis="Y", segments=8)
    s.cyl("ControlRing", (0.0, 48.0, 0.0), 25.0, 4.0, "canopy", axis="Y", segments=8)
    s.cyl("Keel", (0.0, -50.0, 0.0), 14.0, 5.0, "second", axis="Y", segments=8)
    # Flat window strips on the four faces of the core between the octagon edges.
    if fine:
        for step in (1, 3, 5, 7):
            angle = step * math.pi / 8.0
            nx, nz = math.cos(angle), math.sin(angle)
            reach = 24.0 * math.cos(math.pi / 8.0) + 0.08
            for y in (-44.0, -39.0, -26.0, 24.0, 35.0, 52.0, 59.0):
                for k in range(-3, 4) if detail else (0,):
                    half = 0.55 if detail else 6.0
                    mx, mz = nx * reach - nz * k * 2.4, nz * reach + nx * k * 2.4
                    ax, az = -nz * half, nx * half
                    s.quad("CoreWindow", [(mx + ax, y - 0.5, mz + az), (mx - ax, y - 0.5, mz - az),
                                          (mx - ax, y + 0.5, mz - az), (mx + ax, y + 0.5, mz + az)], "window")
    # Platforms of the rear turrets.
    for side in (-1, 1):
        s.box("TurretDeck", (side * 20.5, 19.1, 20.5), (13.0, 1.4, 13.0), "second")
        s.between("TurretStrut", (side * 14.0, 10.0, 14.0), (side * 24.0, 18.6, 24.0), 0.9, "second")
    # Flats at the back, below the arms.
    s.box("Flats", (0.0, -33.0, 29.0), (40.0, 26.0, 18.0), "second")
    s.box("FlatsRoof", (0.0, -19.6, 29.0), (34.0, 1.2, 14.0), "accent")
    for y in (-42.0, -37.0, -32.0, -27.0):
        if detail:
            for k in range(11):
                pane(s, "FlatsWindow", -15.0 + k * 3.0, y, 38.08, 1.4, 1.1, 1)
        elif fine:
            s.box("FlatsWindow", (0.0, y, 38.05), (32.0, 1.0, 0.14), "window")
    if fine:
        for x in (-10.0, 10.0):
            s.between("CorePipe", (x, -18.0, 22.4), (x, 62.0, 22.4), 0.8)


def pane(s, name, x, y, z, width, height, facing):
    """One flat lit window on a face with normal +Z (facing=1) or -Z."""
    w, h = width / 2, height / 2
    corners = [(x - w, y - h, z), (x + w, y - h, z), (x + w, y + h, z), (x - w, y + h, z)]
    s.quad(name, corners if facing > 0 else corners[::-1], "window")


def deck_fronts(s):
    """Window bands between the gates, the sides of the stack and its roof."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    for y in (-16.0, 0.0, 16.0):
        if detail:
            for k in range(36):
                x = -49.0 + k * 2.8
                if k % 6 != 5:
                    pane(s, "FrontWindow", x, y, FACE - 0.08, 1.5, 1.0, -1)
        elif fine:
            s.box("FrontWindow", (0.0, y, FACE - 0.04), (96.0, 0.9, 0.16), "window")
    for side in (-1, 1):
        x = side * 52.06
        for y in (-16.0, 0.0, 16.0):
            s.box("SideBand", (side * 52.1, y, -40.0), (0.3, 2.6, 38.0), "accent")
        if detail:
            for y in DECK_Y:
                s.window_row(x, y + 2.0, -56.0, -24.0, side, skip=5)
                s.window_row(x, y - 2.5, -56.0, -24.0, side, skip=4)
        # Frame pylons that tie the four decks together.
        s.box("Pylon", (side * 53.0, 0.0, -57.5), (2.4, 66.0, 4.0), "accent")
        s.box("Pylon", (side * 53.0, 0.0, -22.5), (2.4, 66.0, 4.0), "second")
    s.box("RoofPlate", (0.0, 32.4, -40.0), (60.0, 1.0, 30.0), "second")
    s.box("Lounge", (0.0, 35.6, -36.0), (30.0, 6.0, 18.0), "hull")
    s.box("LoungeGlass", (0.0, 36.0, -36.0), (30.4, 2.2, 18.4), "window")
    s.box("LoungeRoof", (0.0, 39.0, -36.0), (26.0, 1.2, 15.0), "accent")
    if detail:
        for x in (-24.0, -20.0, 20.0, 24.0):
            for z in (-50.0, -30.0):
                s.box("Vent", (x, 33.6, z), (3.0, 1.6, 4.0), "dark")


def cross(s, x, y, z, size):
    """A red cross on a white field, on a face towards -Z."""
    s.box("CrossField", (x, y, z), (size * 1.35, size * 1.35, 0.3), "medic")
    s.box("CrossBar", (x, y, z - 0.25), (size, size * 0.32, 0.24), "red")
    s.box("CrossStem", (x, y, z - 0.28), (size * 0.32, size, 0.24), "red")


def medical_wing(s):
    """White wing under deck 1 with the capsule bay; deck 1 holds the two
    emergency bays."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("MedicalWing", (0.0, -39.9, -38.0), (88.0, 16.2, 40.0), "medic")
    s.box("MedicalKeel", (0.0, -48.4, -36.0), (64.0, 1.6, 30.0), "red")
    s.box("MedicalBand", (0.0, -33.4, -38.0), (88.4, 1.4, 40.4), "red")
    for side in (-1, 1):
        cross(s, side * 30.0, -41.0, -58.1, 9.0)
        cross(s, side * 46.5, DECK_Y[0], FACE - 0.1, 5.6)
        x = side * 44.1
        s.box("SideCrossBar", (x, -41.0, -38.0), (0.3, 3.0, 10.0), "red")
        s.box("SideCrossStem", (x + side * 0.03, -41.0, -38.0), (0.3, 10.0, 3.0), "red")
        if detail:
            s.window_row(side * 44.06, -38.0, -56.0, -46.0, side, skip=9)
            s.window_row(side * 44.06, -38.0, -30.0, -20.0, side, skip=9)
    # Capsule bay: a framed hatch with two cradles.
    s.box("CapsuleFrame", (0.0, -41.0, -58.1), (24.0, 11.0, 0.4), "red")
    s.box("CapsuleHatch", (0.0, -41.0, -58.3), (21.0, 8.6, 0.4), "dark")
    for x in (-5.0, 5.0):
        s.cyl("Capsule", (x, -41.0, -59.0), 3.0, 1.4, "medic", segments=8)
        s.cyl("CapsuleEye", (x, -41.0, -59.8), 1.2, 0.4, "engine", segments=8)
    if fine:
        for side in (-1, 1):
            s.box("CapsuleLamp", (side * 13.6, -41.0, -58.3), (0.8, 8.0, 0.4), "engine")


def ring_point(radius, angle, y):
    return (radius * math.cos(angle), y, radius * math.sin(angle))


def ring(s):
    """Living ring above all docks: an open octagonal section swept around Y."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    count = {"LOD0": 40, "LOD1": 24, "LOD2": 12}[s.lod]
    lo, hi, c = RING_Y - RING_HALF, RING_Y + RING_HALF, 2.5
    profile = [(RING_IN, lo + c), (RING_IN + c, lo), (RING_OUT - c, lo), (RING_OUT, lo + c),
               (RING_OUT, hi - c), (RING_OUT - c, hi), (RING_IN + c, hi), (RING_IN, hi - c)]
    paints = ["accent", "second", "accent", "hull", "accent", "hull", "accent", "hull"]
    for i in range(count):
        a, b = 2 * math.pi * i / count, 2 * math.pi * (i + 1) / count
        for k, paint in enumerate(paints):
            (r0, y0), (r1, y1) = profile[k], profile[(k + 1) % 8]
            if k == 5 and i % 5 == 0:
                paint = "second"
            s.quad("Ring", [ring_point(r0, a, y0), ring_point(r1, a, y1),
                            ring_point(r1, b, y1), ring_point(r0, b, y0)], paint)
        if not fine:
            continue
        # Windows on the chord faces, outside and inside, and skylights on top.
        for radius, turn in ((RING_OUT, 1), (RING_IN, -1)):
            p, q = ring_point(radius, a, 0.0), ring_point(radius, b, 0.0)
            mid = (a + b) / 2
            out = (math.cos(mid) * 0.12 * turn, math.sin(mid) * 0.12 * turn)
            spans = ((0.14, 0.30), (0.42, 0.58), (0.70, 0.86)) if detail else ((0.2, 0.8),)
            for y in (RING_Y - 1.6, RING_Y + 1.6):
                for t0, t1 in spans:
                    x0, z0 = (p[j] + (q[j] - p[j]) * t0 + out[n] for n, j in enumerate((0, 2)))
                    x1, z1 = (p[j] + (q[j] - p[j]) * t1 + out[n] for n, j in enumerate((0, 2)))
                    corners = [(x0, y - 0.7, z0), (x0, y + 0.7, z0), (x1, y + 0.7, z1), (x1, y - 0.7, z1)]
                    s.quad("RingWindow", corners if turn > 0 else corners[::-1], "window")
        if detail and i % 5:
            r0, r1, y = RING_IN + 6.0, RING_OUT - 6.0, hi + 0.08
            u, v = a + (b - a) * 0.3, a + (b - a) * 0.7
            s.quad("Skylight", [ring_point(r0, u, y), ring_point(r0, v, y),
                                ring_point(r1, v, y), ring_point(r1, u, y)], "glass")
    # Hub, bearing and four spokes.
    s.cyl("Hub", (0.0, 72.0, 0.0), 14.0, 22.0, "second", axis="Y", segments=8)
    s.cyl("Bearing", (0.0, 63.0, 0.0), 18.0, 2.6, "dark", axis="Y", segments=8)
    s.cyl("BearingGlow", (0.0, 65.0, 0.0), 15.0, 1.2, "engine", axis="Y", segments=8)
    s.cyl("SpokeHub", (0.0, RING_Y, 0.0), 17.0, 6.0, "hull", axis="Y", segments=8)
    for step in range(4):
        angle = math.pi / 4.0 + step * math.pi / 2.0
        s.between("Spoke", ring_point(13.0, angle, RING_Y), ring_point(RING_IN + 2.0, angle, RING_Y), 3.0, "hull")
        if fine:
            s.between("SpokeRail", ring_point(16.0, angle, RING_Y + 3.6),
                      ring_point(RING_IN + 1.0, angle, RING_Y + 3.6), 0.7, "accent")
            x, _, z = ring_point(48.0, angle, RING_Y)
            s.cyl("SpokeCar", (x, RING_Y, z), 4.4, 5.0, "accent", axis="Y", segments=8)


def domes(s):
    """Three garden domes on a beam above the hub."""
    fine, detail = s.lod != "LOD2", s.lod == "LOD0"
    s.box("GardenDeck", (0.0, 84.0, 0.0), (100.0, 4.0, 24.0), "second")
    s.box("GardenKeel", (0.0, 81.4, 0.0), (68.0, 2.0, 12.0), "dark")
    for x, radius in ((-46.0, 18.0), (0.0, 24.0), (46.0, 18.0)):
        base = 86.0
        s.cyl("DomeDrum", (x, base + 0.9, 0.0), radius, 3.0, "accent", axis="Y", segments=12)
        s.cyl("DomeGarden", (x, base + 4.0, 0.0), radius * 0.95, 3.4, "leaf", axis="Y", segments=12)
        s.cyl("DomeLight", (x, base + 6.6, 0.0), radius * 0.93, 1.8, "window", axis="Y", segments=12)
        y = base + 7.5
        for share, (bottom, top) in zip((0.36, 0.30, 0.20), ((0.95, 0.84), (0.84, 0.57), (0.57, 0.20))):
            height = radius * share
            s.cyl("DomeGlass", (x, y + height / 2, 0.0), radius * bottom, height, "glass",
                  axis="Y", segments=12, radius_top=radius * top)
            y += height
            if fine:
                s.cyl("DomeHoop", (x, y, 0.0), radius * top + 0.5, 0.7, "medic", axis="Y", segments=12)
        s.cyl("DomeCap", (x, y + 1.0, 0.0), radius * 0.2, 2.0, "accent", axis="Y", segments=8)
        if detail:
            for step in range(6):
                angle = step * math.pi / 3.0
                dx, dz = math.cos(angle), math.sin(angle)
                points, height = [(radius * 0.95, base + 7.5)], base + 7.5
                for share, top in ((0.36, 0.84), (0.30, 0.57), (0.20, 0.20)):
                    height += radius * share
                    points.append((radius * top, height))
                for (r0, y0), (r1, y1) in zip(points, points[1:]):
                    s.between("DomeRib", (x + dx * r0, y0, dz * r0), (x + dx * r1, y1, dz * r1), 0.4, "medic")
    s.between("Mast", (0.0, 108.0, 0.0), (0.0, 130.0, 0.0), 0.7, "second")
    s.box("MastLamp", (0.0, 130.5, 0.0), (1.8, 1.8, 1.8), "engine")


def cargo_yard(s):
    """Eight cargo slots on a pallet under the keel, with the tractor projectors."""
    fine = s.lod != "LOD2"
    s.cyl("YardMast", (0.0, -58.0, -2.0), 3.4, 16.0, "second", axis="Y", segments=8)
    s.box("YardDeck", (0.0, -66.8, YARD_Z), (120.0, 2.0, 30.0), "second")
    s.box("YardSpine", (0.0, -68.6, YARD_Z), (110.0, 2.0, 8.0), "dark")
    for side in (-1, 1):
        s.box("YardHead", (side * 60.6, -66.0, YARD_Z), (3.0, 6.0, 8.0), "hull")
        s.between("YardBrace", (side * 34.0, -66.0, -9.0), (side * 30.0, -47.0, -26.0), 1.2, "second")
    s.box("YardHead", (0.0, -66.0, 19.4), (8.0, 6.0, 1.6), "hull")
    if fine:
        for side in (-1, 1):
            for k in range(20):
                s.box("YardStripe", (-57.0 + k * 6.0, -66.8, YARD_Z + side * 15.05), (6.0, 1.0, 0.16),
                      "warn" if k % 2 == 0 else "dark")
