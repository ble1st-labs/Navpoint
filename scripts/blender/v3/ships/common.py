"""Shared contract of the v3 ship, drone and part modules.

Every ``ships/<stem>.py`` defines::

    ASSET_ID = "ship.concept.05.pfeil"
    NAME = "Sperber"            # German display name, ASCII
    GROUP = "fleet_v3"          # folder under assets/runtime
    ACCENT = "#B4492F"
    CLASS = "S"                 # S, M, L, XL, XXL, drone, part
    LAYOUT = {...}              # plain data, see below
    def build(s): ...           # hull geometry with the Ship helpers

and is built with ``build_ships.py -- --ship <stem>``.  Modules must import with
plain Python (no bpy): the game tables are generated from ``LAYOUT``.

``LAYOUT`` keys (all optional, coordinates +Y up, -Z forward, +X right):

``turrets``     [(x, y, z)]            socket centre on the deck surface
``fixed``       [(x, y, z)]            muzzle of a fixed forward weapon
``missiles``    [(x, y, z)]            launcher position
``projectors``  [{"at", "facing", "radius"}]   facing is an axis unit vector
``drones``      [{"kind", "at", "out"}]        kind: guard, grab, mine, mend;
                                       ``at`` hatch centre on the hull face,
                                       ``out`` axis unit vector out of it
``gear``        [(x, y, z)]            top of each landing leg on the belly
``ground``      y                      sole height of the extended legs
``bays``        [{"type": "deck", "centre": (x, deck_top, z)}]  or
                [{"type": "flank", "side": +-1, "centre": (face_x, floor_y, z)}]
``containers``  [{"centre": (x, y, z), "size": (w, h, l)}]  empty niches

``finish`` adds turret decks, projector sockets, landing gear wells and drone
hatches from that data, so ``build`` only shapes the hull and the bays.  Gear
legs, hatch covers and bay doors are drawn by the game.
"""
from __future__ import annotations

# Triangle budgets (LOD0, LOD1, LOD2), design.md §7.1.
BUDGETS = {
    "S": (3500, 1500, 550),
    "M": (6000, 2800, 1000),
    "L": (9000, 4200, 1600),
    "XL": (12000, 5500, 2200),
    "XXL": (12000, 5500, 2200),
    "drone": (900, 400, 150),
    "part": (900, 400, 150),
}
# Class S must fit a bay: width, height including extended gear, length.
S_LIMIT = (26.0, 8.0, 33.0)
# Ships that get extendable landing gear: all of class S and the small M.
GEAR_SHIPS = ("ship.m2.scout", "ship.m2.standard", "ship.concept.05.pfeil", "ship.concept.09.kurier",
              "ship.concept.19.kuestenspeer", "ship.concept.21.glaskanne", "ship.concept.31.kleinschuerfer",
              "ship.concept.32.zubringer", "ship.concept.35.rettung", "ship.concept.36.schlepper",
              "ship.concept.37.patrouille")
# Deck bay: width x, depth y, length z.  Flank bay: depth x, height y, width z.
DECK_BAY = (31.0, 10.0, 38.0)
FLANK_BAY = (38.0, 11.0, 31.0)
# Half width the hull needs beside a deck bay, so the door leaves can slide out.
DECK_BAY_OUTER = 23.3
DRONE_SIZE = (4.0, 2.0, 5.0)  # width, height, length
HATCH = (5.0, 3.0)  # width along the face, height
DRONE_KINDS = ("guard", "grab", "mine", "mend")


def _axis(vector):
    values = [abs(v) for v in vector]
    if sorted(values) != [0, 0, 1]:
        raise ValueError(f"not an axis unit vector: {vector}")
    return "XYZ"[values.index(1)]


def turret_deck(s, at):
    """Flush slew ring socket; the turret itself is a separate asset."""
    x, y, z = at
    s.cyl("TurretDeck", (x, y + 0.08, z), 1.55, 0.2, "dark", axis="Y")


def projector(s, spec):
    position, facing, radius = spec["at"], spec["facing"], spec["radius"]
    axis = _axis(facing)
    at = lambda lift: tuple(p + f * lift for p, f in zip(position, facing))
    s.cyl("ProjectorRim", at(0.04), radius * 1.3, 0.24, "accent", axis=axis, segments=8)
    s.cyl("ProjectorSocket", at(0.1), radius, 0.28, "dark", axis=axis, segments=8)


def gear_well(s, at):
    """Closed flush leg door on the belly."""
    x, y, z = at
    s.box("GearWell", (x, y, z), (1.4, 0.1, 2.2), "dark")
    if s.lod == "LOD0":
        s.box("GearSeam", (x, y - 0.06, z), (0.12, 0.04, 2.0), "accent")


def hatch_size(out):
    """Extent of the hatch opening for a face with normal ``out``."""
    width, height = HATCH
    axis = _axis(out)
    if axis == "X":
        return (0.0, height, width)
    if axis == "Z":
        return (width, height, 0.0)
    return (width, 0.0, width)


def drone_hatch(s, spec):
    """Dark opening with an accent frame; the sliding cover is drawn by the game."""
    at, out = spec["at"], spec["out"]
    size = hatch_size(out)
    centre = tuple(a + o * 0.04 for a, o in zip(at, out))
    s.box("DroneMouth", centre, tuple(v if v else 0.08 for v in size), "dark")
    if s.lod == "LOD2":
        return
    normal = "XYZ".index(_axis(out))
    first, second = [i for i in range(3) if i != normal]
    for along, across in ((first, second), (second, first)):
        for side in (-1, 1):
            position = list(centre)
            position[across] += side * (size[across] / 2 + 0.15)
            position[normal] += out[normal] * 0.04
            extent = [0.3, 0.3, 0.3]
            extent[along] = size[along] + 0.6
            extent[normal] = 0.14
            s.box("DroneFrame", tuple(position), tuple(extent), "accent")


def finish(s, layout):
    for at in layout.get("turrets", ()):
        turret_deck(s, at)
    for spec in layout.get("projectors", ()):
        projector(s, spec)
    for at in layout.get("gear", ()):
        gear_well(s, at)
    for spec in layout.get("drones", ()):
        drone_hatch(s, spec)


def deck_bay(s, x, top, z, outer=DECK_BAY_OUTER):
    """Bay for one class S ship, opening upwards: floor, walls, shoulders out to
    ``outer`` and door tracks.  Keep all other geometry out of
    x +-15.5, y top-10..top+1, z +-19; put bulkheads before and behind it."""
    width, depth, length = DECK_BAY
    floor = top - depth
    half, ends = length / 2, (z - length / 2, z + length / 2)
    s.loft("BayFloor", [(end, width / 2 + 2.5, floor - 2.5, floor, 1.0, x) for end in ends], "second")
    for side in (-1, 1):
        s.box("BayWall", (x + side * (width / 2 + 1.5), top - depth / 2 - 0.05, z), (3.0, depth - 0.1, length),
              "second")
        shoulder = outer - (width / 2 + 3.0)
        if shoulder > 0.2:
            s.loft("Shoulder", [(end, shoulder / 2, floor, top, min(1.6, shoulder / 3),
                                 x + side * (width / 2 + 3.0 + shoulder / 2)) for end in ends])
    for end in (z - half - 0.9, z + half + 0.9):
        s.box("Track", (x, top - 0.1, end), (outer * 2, 0.6, 1.4), "dark")
    for end in (z - half - 0.1, z + half + 0.1):
        s.box("BayRim", (x, top - 0.5, end), (width, 1.0, 0.4), "accent")
    if s.lod == "LOD2":
        return
    for side in (-1, 1):
        s.box("GuideStripe", (x + side * 13.6, floor + 0.08, z), (0.5, 0.12, length - 4.0), "accent")
        for offset in (-15.0, -5.0, 5.0, 15.0):
            s.box("BayLamp", (x + side * (width / 2 - 0.08), top - 4.0, z + offset), (0.2, 0.6, 3.0), "window")


def flank_bay(s, side, face, floor, z):
    """Bay for one class S ship, entered sideways through the face x = ``face``
    (``side`` +1 starboard, -1 port).  Keep all other geometry out of the box
    38 deep from the face, y floor..floor+11, z +-15.5."""
    depth, height, width = FLANK_BAY
    inner = face - side * depth
    middle = (face + inner) / 2
    s.box("BayFloor", (middle, floor - 0.6, z), (depth, 1.2, width + 2.0), "second")
    s.box("BayRoof", (middle, floor + height + 0.6, z), (depth, 1.2, width + 2.0), "second")
    s.box("BayBack", (inner - side * 0.6, floor + height / 2, z), (1.2, height, width + 2.0), "second")
    for end in (-1, 1):
        s.box("BayWall", (middle, floor + height / 2, z + end * (width / 2 + 0.5)), (depth, height, 1.0), "second")
    for lift in (-0.2, height + 0.2):
        s.box("BayLip", (face, floor + lift, z), (0.5, 0.4, width + 0.8), "accent")
    if s.lod == "LOD2":
        return
    for end in (-1, 1):
        s.box("GuideStripe", (middle, floor + 0.08, z + end * 13.6), (depth - 4.0, 0.12, 0.5), "accent")
        for offset in (8.0, 19.0, 30.0):
            s.box("BayLamp", (face - side * offset, floor + 7.0, z + end * (width / 2 - 0.08)), (3.0, 0.6, 0.2),
                  "window")


def bay_box(spec):
    """(min, max) of the free volume of a bay, shrunk by 1 u against its linings."""
    x, y, z = spec["centre"]
    if spec["type"] == "deck":
        low, high = (x - 15.5, y - 10.0, z - 19.0), (x + 15.5, y + 1.0, z + 19.0)
    else:
        inner = x - spec["side"] * FLANK_BAY[0]
        low, high = (min(x, inner), y, z - 15.5), (max(x, inner), y + FLANK_BAY[1], z + 15.5)
    return tuple(v + 1.0 for v in low), tuple(v - 1.0 for v in high)


def check(asset_id, cls, layout, points, triangles):
    """Errors of a built model: ``points`` are the LOD0 vertices, ``triangles``
    the counts per LOD."""
    errors = []
    low = [min(p[i] for p in points) for i in range(3)]
    high = [max(p[i] for p in points) for i in range(3)]
    for lod, count, budget in zip(("LOD0", "LOD1", "LOD2"), triangles, BUDGETS[cls]):
        if count > budget:
            errors.append(f"{lod} has {count} triangles, budget {budget}")
    gear, ground = layout.get("gear", ()), layout.get("ground")
    if asset_id in GEAR_SHIPS and (len(gear) < 3 or ground is None):
        errors.append("needs at least three landing legs and a ground height")
    bottom = low[1]
    for spec in layout.get("containers", ()):
        bottom = min(bottom, spec["centre"][1] - spec["size"][1] / 2)
    if gear:
        if ground is None or ground > bottom - 0.3:
            errors.append(f"ground must be at most {bottom - 0.3:.2f} (hull and containers end at {bottom:.2f})")
        for x, y, z in gear:
            if ground is not None and y - ground < 0.6:
                errors.append(f"leg at {(x, y, z)} is shorter than 0.6")
    if cls == "S":
        width = high[0] - low[0]
        height = high[1] - min(bottom, ground if ground is not None else bottom)
        length = high[2] - low[2]
        for name, value, limit in zip(("width", "height with gear", "length"), (width, height, length), S_LIMIT):
            if value > limit + 0.05:
                errors.append(f"class S {name} {value:.2f} exceeds {limit}")
    for spec in layout.get("drones", ()):
        _axis(spec["out"])
        if spec["kind"] not in DRONE_KINDS:
            errors.append(f"unknown drone kind {spec['kind']}")
        if any(not low[i] - 0.5 <= spec["at"][i] <= high[i] + 0.5 for i in range(3)):
            errors.append(f"drone hatch {spec['at']} is outside the hull")
    for index, spec in enumerate(layout.get("bays", ())):
        box_low, box_high = bay_box(spec)
        inside = [p for p in points if all(box_low[i] < p[i] < box_high[i] for i in range(3))
                  # floor markings may rise a little above the floor
                  and p[1] > box_low[1] - 0.5]
        if inside:
            sample = tuple(round(v, 1) for v in inside[0])
            errors.append(f"bay {index} is not free: {len(inside)} vertices inside, e.g. {sample}")
    return errors
