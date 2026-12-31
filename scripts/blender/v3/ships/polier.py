"""Polier (260 u, class XL): construction ship for stations, platforms and
satellites.  A forked bow of two pointed booms frames the open work slip, two
raked portal cranes span it, and the long flat hull behind carries girders on
deck, eight large containers in its flanks and the build drones: sixteen small
ones (``drone.v3.mend``) and two large ones (``drone.v3.mend_heavy``) whose
hatches open in the bulkhead at the end of the slip."""
from __future__ import annotations

ASSET_ID = "ship.concept.39.polier"
NAME = "Polier"
GROUP = "fleet_v3"
ACCENT = "#D9A521"
CLASS = "XL"

HALF, LOW, TOP, CHAMFER = 29.0, -14.0, 9.0, 2.5
SLIP = 13.0  # half width of the work slip between the booms
BOOM_LOW, BOOM_TOP = -10.0, 6.0
LARGE_BOX = (11.6, 12.3, 24.0)
BERTH_Z = (-4.0, 22.5, 49.0, 75.5)
BERTH_X, BERTH_Y = HALF - 3.8, -5.2  # 2 u proud of the flank
# Four drone bays of four hatches: in the two inner boom faces, open to the
# slip, and above the containers in the two hull flanks.
SLIP_BAY_Z, SLIP_BAY_Y = (-88.0, -77.5, -67.0, -56.5), -2.0
# The two large hatches in the bulkhead, facing into the slip.
BULKHEAD, HEAVY_X, HEAVY_Y = -32.0, 6.9, -2.0
FLANK_BAY_Z, FLANK_BAY_Y = (30.0, 40.5, 51.0, 61.5), 4.6
GANTRY_Z = (-84.0, -50.0)

LAYOUT = {
    "utility": [{"at": (side * 22.0, TOP, z), "size": 3.6} for z in (-6.0, 8.0, 22.0) for side in (1, -1)],
    "decoys": [
        {"at": (side * HALF, -1.0, z), "out": (side, 0, 0), "size": 2.0} for z in (-66.0, 100.5) for side in (1, -1)
    ],
    # Three per flank; the foremost takes the hose of a quay.
    "airlocks": [{"at": (side * HALF, -2.0, z), "out": (side, 0, 0)}
                 for z in (-26.0, 94.0, 107.0) for side in (1, -1)],
    # Point defence, fore and aft on the centre line.
    "turrets": [(0.0, TOP, -11.0), (0.0, TOP, 106.0)],
    "projectors": (
        # Into the work slip: inner boom faces and the bulkhead behind it.
        [{"at": (side * SLIP, -2.0, -100.0), "facing": (-side, 0, 0), "radius": 1.6} for side in (-1, 1)]
        # Above the way of the large drones.
        + [{"at": (side * SLIP, 2.8, -42.0), "facing": (-side, 0, 0), "radius": 1.4} for side in (-1, 1)]
        + [{"at": (0.0, 4.6, BULKHEAD), "facing": (0, 0, -1), "radius": 0.8}]
        + [{"at": (side * 18.0, BOOM_TOP, -68.0), "facing": (0, 1, 0), "radius": 1.4} for side in (-1, 1)]
        + [{"at": (side * 21.0, BOOM_LOW, -70.0), "facing": (0, -1, 0), "radius": 1.6} for side in (-1, 1)]
        + [{"at": (side * HALF, -3.0, -86.0), "facing": (side, 0, 0), "radius": 1.4} for side in (-1, 1)]
        + [{"at": (side * HALF, 4.5, -24.0), "facing": (side, 0, 0), "radius": 1.2} for side in (-1, 1)]
        + [{"at": (0.0, LOW, z), "facing": (0, -1, 0), "radius": 1.8} for z in (10.0, 74.0)]
        + [{"at": (0.0, TOP, 66.0), "facing": (0, 1, 0), "radius": 1.6},
           {"at": (0.0, 4.6, 125.0), "facing": (0, 0, 1), "radius": 1.2}]
    ),
    "drones": (
        [{"kind": "mend", "at": (side * SLIP, SLIP_BAY_Y, z), "out": (-side, 0, 0)}
         for side in (-1, 1) for z in SLIP_BAY_Z]
        + [{"kind": "mend", "at": (side * HALF, FLANK_BAY_Y, z), "out": (side, 0, 0)}
           for side in (-1, 1) for z in FLANK_BAY_Z]
        + [{"kind": "carry", "at": (side * HEAVY_X, HEAVY_Y, BULKHEAD), "out": (0, 0, -1)} for side in (-1, 1)]
    ),
    "containers": [{"centre": (side * BERTH_X, BERTH_Y, z), "size": LARGE_BOX, "out": (side, 0, 0),
                    "face": side * HALF} for side in (-1, 1) for z in BERTH_Z],
    "capsules": [{"size": "large", "centre": (side * 22.0, TOP - 1.35, z), "out": (0, 1, 0), "face": TOP}
                 for z in (72.0, 85.0, 98.0) for side in (-1, 1)],
}


def boom(s, side):
    """One half of the forked bow; its inner face stays flat for the drone bay."""
    sections = [(-130.0, 0.8, -3.0, -1.0, 0.3), (-120.0, 4.0, -6.0, 2.0, 1.2),
                (-104.0, 8.0, BOOM_LOW, BOOM_TOP, 2.0), (-32.0, 8.0, BOOM_LOW, BOOM_TOP, 2.0)]
    s.loft("Boom", [(z, half, low, high, chamfer, side * (SLIP + half)) for z, half, low, high, chamfer in sections])
    s.loft("BoomBand", [(z, half + 0.14, low - 0.14, high + 0.14, 1.7, side * (SLIP + half))
                        for z, half, low, high in ((-113.0, 5.75, -7.75, 3.75), (-108.0, 7.0, -9.0, 5.0))], "accent")


def arch(s, z0):
    """Portal crane over the slip: a closed, raked arch.  Its front and back
    faces are planes, leaning aft with height and getting thinner."""
    try:
        import bmesh
    except ImportError:  # export_ship_layouts.py records without Blender
        return

    outer = ((-27.0, 5.8), (-24.0, 17.0), (-18.0, 22.0), (18.0, 22.0), (24.0, 17.0), (27.0, 5.8))
    inner = ((-21.0, 5.8), (-19.5, 15.0), (-15.0, 18.4), (15.0, 18.4), (19.5, 15.0), (21.0, 5.8))

    def at(point, end):
        x, y = point
        return (x, y, z0 + 0.4 * (y - 6.0) + end * (4.5 - 0.13 * (y - 6.0)))

    vertices, faces = [], []
    for o, i in zip(outer, inner):
        vertices += [at(o, -1), at(o, 1), at(i, -1), at(i, 1)]
    for k in range(len(outer) - 1):
        a, b = 4 * k, 4 * k + 4
        faces += [(a, b, b + 2, a + 2), (a + 1, a + 3, b + 3, b + 1), (a, a + 1, b + 1, b), (a + 2, b + 2, b + 3, a + 3)]
    last = 4 * (len(outer) - 1)
    faces += [(0, 2, 3, 1), (last, last + 1, last + 3, last + 2)]
    mesh = s.mesh("Gantry", vertices, faces, "second").data
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()


def gantry(s, z0):
    """Arch, trolley and the two grab arms hanging into the slip."""
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    arch(s, z0)
    top = z0 + 6.4  # centre of the beam
    s.box("GantryCrown", (0.0, 22.14, top), (30.0, 0.3, 2.4), "accent")
    s.box("Trolley", (0.0, 17.7, z0 + 5.3), (8.0, 1.8, 4.6), "accent")
    for side in (-1, 1):
        s.box("GantryFoot", (side * 24.0, BOOM_TOP + 0.55, z0), (7.6, 0.9, 10.4), "dark")
        if far:
            continue
        shoulder, elbow, wrist = (side * 2.4, 17.2, z0 + 5.3), (side * 5.4, 11.5, z0 + 3.4), (side * 3.0, 7.4, z0 + 2.0)
        s.between("GrabArm", shoulder, elbow, 0.75, "dark")
        s.between("GrabFore", elbow, wrist, 0.6, "second")
        s.box("GrabHead", wrist, (1.8, 1.4, 2.4), "accent")
        if detail:
            s.box("GrabElbow", elbow, (1.7, 1.7, 1.7), "accent")
            for z in (-0.8, 0.8):
                s.box("GrabClaw", (side * 2.3, 6.3, z0 + 2.0 + z), (0.5, 1.3, 0.5), "dark")
            s.box("GantryLamp", (side * 12.0, 18.33, top - 0.4), (3.0, 0.2, 1.0), "window")


def girders(s, side):
    """Steel stock strapped down on the deck: what makes this a carrier."""
    far, detail = s.lod == "LOD2", s.lod == "LOD0"
    if far:
        s.box("Girder", (side * 12.5, 11.2, 25.0), (8.4, 4.0, 54.0), "second")
        return
    for x, y in ((9.5, 10.25), (12.5, 10.25), (15.5, 10.25), (11.0, 12.45), (14.0, 12.45)):
        s.box("Girder", (side * x, y, 25.0), (2.4, 1.9, 54.0), "second")
        for z in (-2.2, 52.2):
            s.box("Flange", (side * x, y, z), (2.6, 2.1, 0.5), "accent")
    for z in (4.0, 18.0, 32.0, 46.0):
        s.box("Cradle", (side * 12.5, 9.15, z), (9.6, 0.34, 1.8), "dark")
        s.box("Strap", (side * 12.5, 13.5, z), (6.0, 0.24, 0.8), "accent")
        if detail:
            for x in (7.95, 17.05):
                s.box("Stake", (side * x, 10.3, z), (0.4, 2.2, 0.8), "dark")


def build(s):
    from ships.seeadler import coarsen

    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    coarsen(s, lod1=("ShaftLamp", "ShaftRail", "RecessWall", "BayClamp", "ProjectorRim", "Flange", "BayPost", "RibTip"))
    stern = [(112.0, HALF, LOW, TOP, CHAMFER), (125.0, 24.0, -11.0, 8.0, 3.0)]
    hull = [(-32.0, HALF, BOOM_LOW, BOOM_TOP, 2.0), (-16.0, HALF, LOW, TOP, CHAMFER), (112.0, HALF, LOW, TOP, CHAMFER)]
    s.loft("Hull", hull)
    s.loft("EngineBlock", stern)
    for side in (-1, 1):
        boom(s, side)
    for z in GANTRY_Z:
        gantry(s, z)

    for side in (-1, 1):
        girders(s, side)
        # Hazard edge of the slip and the crane rails beside it.
        s.box("SlipEdge", (side * 15.6, BOOM_TOP + 0.06, -68.0), (0.8, 0.12, 70.0), "accent")
        if not far:
            for x in (21.6, 26.4):
                s.box("CraneRail", (side * x, BOOM_TOP + 0.18, -69.0), (0.7, 0.36, 68.0), "dark")
            # Frames between the containers.
            for z in (-17.25, 9.25, 35.75, 62.25, 88.75):
                s.box("Rib", (side * (HALF + 0.3), -5.3, z), (1.2, 13.4, 1.0), "second")
                s.box("RibTip", (side * (HALF + 0.3), 1.55, z), (1.3, 0.4, 1.1), "accent")
            # Outline of the two drone bays of this side.
            for x, y, zs in ((side * HALF, FLANK_BAY_Y, FLANK_BAY_Z), (side * SLIP, SLIP_BAY_Y, SLIP_BAY_Z)):
                out = side * 0.06 if abs(x) == HALF else -side * 0.06
                start, end = zs[0] - 5.6, zs[-1] + 5.6
                middle = (start + end) / 2
                for lift in (-2.05, 2.05) if x == side * SLIP else (1.9,):
                    s.box("BayLine", (x + out, y + lift, middle), (0.14, 0.24, end - start), "accent")
                for z in (start, end):
                    s.box("BayPost", (x + out, y, z), (0.14, 3.6, 0.5), "accent")
        s.box("SheerStripe", (side * (HALF + 0.06), 2.1, 42.0), (0.14, 0.5, 132.0), "accent")
        # Swept tail fins.
        s.loft("Fin", [(104.0, 0.6, 8.0, 9.4, 0.2, side * 25.0), (117.0, 0.9, 7.0, 16.0, 0.4, side * 25.0),
                       (123.0, 0.5, 7.0, 15.4, 0.2, side * 25.0)], "accent")
        # Six drives in one row across the stern.
        for x in (4.2, 12.4, 20.6):
            if far:
                s.box("MainGlow", (side * x, -2.0, 129.8), (4.1, 4.1, 0.4), "engine")
                continue
            sides = 12 if detail else 8
            s.cyl("MainNozzle", (side * x, -2.0, 127.2), 3.6, 4.8, "dark", radius_top=2.8, segments=sides)
            s.cyl("MainGlow", (side * x, -2.0, 129.8), 2.3, 0.4, "engine", segments=sides)
        for z0, z1 in ((-12.0, 20.0), (70.0, 108.0)):
            s.window_row(side * (HALF + 0.06), 4.6, z0, z1, side, skip=5)
        s.window_row(side * (HALF + 0.06), -7.0, 97.0, 103.0, side, skip=6)
        s.window_row(side * (HALF + 0.06), 2.0, -100.0, -40.0, side, skip=5)

    # Deck hatches of the cargo hold.
    for z in (6.0, 21.0, 36.0, 51.0):
        s.box("HoldHatch", (0.0, TOP + 0.08, z), (12.0, 0.24, 13.0), "second")
        if not far:
            s.box("HoldSeam", (0.0, TOP + 0.22, z), (0.4, 0.1, 12.4), "dark")

    # Small bridge behind the hold, looking over cranes and slip.
    s.loft("BridgeBase", [(78.0, 4.5, 8.8, 10.4, 0.4), (81.0, 6.5, 8.8, 11.2, 0.6), (91.6, 4.5, 8.8, 11.2, 0.5)],
           "second")
    s.loft("BridgeGlass", [(78.4, 3.0, 10.2, 11.0, 0.2), (81.5, 4.8, 11.1, 13.8, 1.0), (86.0, 4.8, 11.1, 13.8, 1.0)],
           "canopy")
    s.loft("BridgeRoof", [(85.95, 5.0, 11.0, 14.0, 1.0), (92.0, 3.0, 11.0, 12.0, 0.4)])
    s.rcs((HALF, -6.5, -50.0), (HALF - 1.0, -9.0, 112.0), 1.8)
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 3.0, 13.6, 87.0), (side * 3.8, 19.0, 90.0), 0.24)
            s.between("SlipPipe", (side * 13.1, -7.0, -102.0), (side * 13.1, -7.0, -34.0), 0.4)
            for z in (60.0, 64.0):
                s.box("Vent", (side * 9.0, TOP + 0.06, z), (6.0, 0.12, 1.6), "dark")

    boxes = [((0.0, -2.0, -24.0), (58, 16, 16)), ((0.0, -2.5, 48.0), (58, 23, 128)), ((0.0, -1.5, 118.5), (52, 21, 13)),
             ((0.0, 11.5, 85.0), (12, 5, 14))]
    for side in (-1, 1):
        boxes += [((side * 21.0, -2.0, -68.0), (16, 16, 72)), ((side * 17.5, -3.0, -117.0), (9, 9, 26))]
        boxes += [((side * 23.5, 12.0, z + 2.0), (7, 13, 10)) for z in GANTRY_Z]
    boxes += [((0.0, 20.0, z + 5.8), (38, 4, 6)) for z in GANTRY_Z]
    s.collision(boxes)
