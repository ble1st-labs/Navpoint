"""Handelszentrum (station C): an exchange tower with a dome behind four bay
decks, a ring promenade around it, four container spokes between the arms and
a liner arm to +X."""
import math

from stations import common

ACCENT = "#B4492F"

RING_Z, RING_R = 8.0, 50.0
CORE_Z = 2.0
SPOKE_ROWS = (-18.0, 22.0)
SLOTS = tuple(62.0 + 15.0 * i for i in range(7))

LAYOUT = {
    "decks": [(0.0, y, -60.0) for y in (-24.0, -8.0, 8.0, 24.0)],
    "arms": [
        {"x0": 22.0, "x1": 260.0, "y": 30.0, "z": 0.0},  # liner arm
        {"x0": -22.0, "x1": -232.0, "y": 30.0, "z": 0.0},
        {"x0": 22.0, "x1": 210.0, "y": -30.0, "z": 0.0},
        {"x0": -22.0, "x1": -210.0, "y": -30.0, "z": 0.0},
    ],
    "turrets": [("S", 50.0, 50.0, 0.0), ("S", -50.0, 50.0, 0.0),
                ("S", 50.0, -50.0, 0.0), ("S", -50.0, -50.0, 0.0),
                ("S", 0.0, 60.0, 0.0), ("S", 0.0, -60.0, 0.0),
                ("M", 16.0, 38.0, 0.0), ("M", -16.0, 38.0, 0.0)],
    # Four spokes of seven slots each.
    "containers": [(side * x, 0.0, z, 0) for z in SPOKE_ROWS for side in (1.0, -1.0) for x in SLOTS],
    "projectors": [(side * 165.0, -4.0, z, (side, 0, 0)) for z in SPOKE_ROWS for side in (1, -1)],
    "hull": [((-22.0, -60.0, -20.0), (22.0, 60.0, 24.0)),
             ((-54.0, -4.0, 24.0), (54.0, 4.0, 62.0)),
             ((52.0, -9.0, -30.0), (165.0, 8.0, -6.0)), ((-165.0, -9.0, -30.0), (-52.0, 8.0, -6.0)),
             ((52.0, -9.0, 10.0), (165.0, 8.0, 34.0)), ((-165.0, -9.0, 10.0), (-52.0, 8.0, 34.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def drum(s, name, y0, y1, radius, paint, segments=12, top=None, z=CORE_Z):
    s.cyl(name, (0.0, (y0 + y1) / 2, z), radius, y1 - y0, paint, axis="Y", segments=segments, radius_top=top)


def pane(s, name, centre, out, width, height, paint="window"):
    """A flat two-triangle light on a wall with the horizontal normal `out` (x, z)."""
    (x, y, z), (nx, nz) = centre, out
    ux, uz, w, h = -nz * width / 2, nx * width / 2, width, height / 2
    s.quad(name, [(x + ux, y - h, z + uz), (x + ux, y + h, z + uz),
                  (x - ux, y + h, z - uz), (x - ux, y - h, z - uz)], paint)


def radial_windows(s, radius, y, count, width, height=1.1, z=CORE_Z, skip=5, keep=None):
    """A band of windows around a drum of `count` flat sides."""
    for i in range(count):
        a = (i + 0.5) * math.tau / count
        if i % skip == skip - 1 or (keep and not keep(a)):
            continue
        r = radius * math.cos(math.pi / count) + 0.08
        pane(s, "Window", (r * math.cos(a), y, z + r * math.sin(a)), (math.cos(a), math.sin(a)), width, height)


def ring(s):
    count = {"LOD0": 24, "LOD1": 16, "LOD2": 12}[s.lod]

    def band(name, inner, outer, y, thick, paint, clear=False):
        for i in range(count):
            a, b = math.tau * i / count, math.tau * (i + 1) / count
            # The trim stops at the decks so that it stays out of the bays.
            if clear and RING_Z + outer * min(math.sin(a), math.sin(b)) < -19.0:
                continue
            s.plate(name, [(inner * math.cos(a), RING_Z + inner * math.sin(a)),
                           (outer * math.cos(a), RING_Z + outer * math.sin(a)),
                           (outer * math.cos(b), RING_Z + outer * math.sin(b)),
                           (inner * math.cos(b), RING_Z + inner * math.sin(b))], y, thick, paint)

    band("Promenade", RING_R - 4.5, RING_R + 4.0, 0.0, 6.8, "hull")
    band("RingRoof", RING_R - 3.0, RING_R + 2.5, 3.8, 0.8, "accent", True)
    if s.lod == "LOD2":
        return
    # Two rows of windows; the front of the ring is buried in the decks.
    behind = lambda a: RING_Z + (RING_R + 4.0) * math.sin(a) > -19.0
    for y in (-1.6, 1.6):
        radial_windows(s, RING_R + 4.0, y, count, 8.0 if count == 24 else 12.0, z=RING_Z, skip=7, keep=behind)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    ring(s)
    # Footbridges from the core to the ring.
    for a in (math.radians(20.0), math.radians(90.0), math.radians(160.0)):
        s.between("RingBridge", (18.0 * math.cos(a), 0.0, CORE_Z + 18.0 * math.sin(a)),
                  (47.0 * math.cos(a), 0.0, RING_Z + 47.0 * math.sin(a)), 2.4, "second")

    # Core tower.
    drum(s, "Core", -36.0, 35.8, 22.0, "hull")
    for y in (-35.0, -17.0, 17.0, 34.0):
        drum(s, "CoreBand", y - 0.9, y + 0.9, 22.5, "accent" if abs(y) > 20 else "second")
    if fine:
        front = lambda a: math.sin(a) > -0.5
        for y in (-27.0, -23.0, -12.0, -8.0, 8.0, 12.0, 23.0, 27.0):
            radial_windows(s, 22.0, y, 12, 6.0, keep=front, skip=7 if y % 2 else 5)
    # Shoulder deck that carries the two medium turrets.
    drum(s, "Shoulder", 35.6, 37.8, 24.0, "second")
    # Exchange dome.
    drum(s, "DomeDrum", 37.6, 45.0, 10.0, "hull")
    radial_windows(s, 10.0, 41.4, 12, 3.8, height=3.6, skip=12)
    drum(s, "DomeCollar", 44.8, 46.2, 11.0, "accent")
    drum(s, "Dome", 46.0, 52.0, 10.0, "canopy", top=8.4)
    drum(s, "Dome", 52.0, 56.4, 8.4, "canopy", top=5.6)
    drum(s, "Dome", 56.4, 58.8, 5.6, "canopy", top=4.2)
    drum(s, "DomeCap", 58.6, 59.8, 4.6, "accent")
    if fine:
        drum(s, "DomeRib", 51.6, 52.4, 8.9, "window")
        for x in (-6.0, 6.0):
            s.between("Antenna", (x, 37.0, 20.0), (x, 56.0 + x / 3.0, 20.0), 0.4)
            s.box("AntennaLamp", (x, 56.4 + x / 3.0, 20.0), (0.9, 0.9, 0.9), "engine")
    # Lower core: reactor, tanks and the stem of the ventral turret.
    drum(s, "Reactor", -47.0, -35.8, 16.0, "dark", top=20.0)
    drum(s, "ReactorGlow", -43.0, -41.6, 19.0, "engine")
    drum(s, "ReactorFoot", -51.0, -46.8, 10.0, "second")
    drum(s, "Stem", -59.8, -50.8, 4.6, "hull", z=0.0)
    # Pylons of the four outer turrets.
    for side in (-1, 1):
        for up, root in ((1, (20.0, 36.5)), (-1, (14.0, -41.0))):
            s.between("Pylon", (side * root[0], root[1], 0.0), (side * 50.0, up * 47.0, 0.0), 2.0, "second")
            s.box("PylonHead", (side * 50.0, up * 47.5, 0.0), (11.0, 4.4, 10.0), "hull")
            s.box("PylonBand", (side * 50.0, up * 46.4, 0.0), (11.3, 1.0, 10.3), "accent")

    # Container spokes: a girder under each row, a projector head at its tip.
    for side in (-1, 1):
        for z in SPOKE_ROWS:
            s.box("SpokeGirder", (side * 101.0, -7.4, z), (118.0, 3.2, 7.0), "second")
            s.box("SpokeHead", (side * 162.0, -4.6, z), (6.0, 9.0, 9.0), "hull")
            s.box("SpokeBand", (side * 160.5, -4.6, z), (1.2, 9.4, 9.4), "accent")
            s.box("SpokeLight", (side * 162.0, 0.4, z), (1.2, 1.0, 1.2), "engine")
        # Cross ties and the posts that brace both arms against the spokes.
        for x in (54.5, 159.5):
            s.box("SpokeTie", (side * x, -7.6, 2.0), (3.0, 2.4, 40.0), "hull")
        s.box("ArmPost", (side * 159.5, 0.0, 0.0), (2.6, 52.0, 2.6), "second")

    # Faces of the deck stack.
    for side in (-1, 1):
        for y in (-32.0, 0.0, 32.0):
            s.box("DeckSeam", (side * 52.1, y, -40.0), (0.3, 1.1, 40.4), "accent")
        s.box("Pilaster", (side * 50.0, 0.0, -60.2), (3.0, 64.4, 0.5), "accent")
        for y in (-24.0, -8.0, 8.0, 24.0):
            s.window_row(side * 52.06, y + 2.0, -56.0, -24.0, side, skip=5)
            if fine:
                for x in (43.6, 46.4):
                    pane(s, "FrontWindow", (side * x, y, -60.08), (0, -1), 1.6, 2.4)
                for x in (-12.0, -7.0, 7.0, 12.0, 30.0, 36.0, 44.0):
                    pane(s, "BackWindow", (side * x, y + 1.0, -19.92), (0, 1), 2.8, 1.3)
    # Roof of the top deck with the price board, floor of the lowest deck.
    s.box("RoofPlate", (0.0, 32.4, -45.0), (88.0, 0.9, 24.0), "second")
    s.box("BoardFrame", (0.0, 36.0, -56.0), (46.0, 7.0, 1.6), "accent")
    s.box("Board", (0.0, 36.0, -56.9), (43.0, 5.2, 0.3), "dark")
    s.box("Keel", (0.0, -32.6, -40.0), (60.0, 1.4, 34.0), "second")
    if fine:
        # Ticker lines on the board.
        for row, y in enumerate((37.4, 35.8, 34.2)):
            x = -19.5
            for i in range(9):
                width = 2.0 + (i * 3 + row) % 4 * 0.8
                pane(s, "Ticker", (x + width / 2, y, -57.14), (0, -1), width, 0.7,
                     "engine" if (i + row) % 3 == 0 else "window")
                x += width + 1.0
    if detail:
        for x in (-36.0, -20.0, 20.0, 36.0):
            s.box("RoofVent", (x, 33.4, -40.0), (7.0, 1.4, 6.0), "dark")
            s.box("RoofHatch", (x, 33.0, -50.0), (3.0, 0.5, 3.0), "accent")
