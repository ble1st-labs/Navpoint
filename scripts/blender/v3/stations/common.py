"""Shared parts of the stations (docs/station-design.md §11 and §12).

A station module `stations/<key>.py` holds `ACCENT`, a pure-data `LAYOUT` and
`build(s)`, which calls `assemble(s, LAYOUT, body)`.  `body(s)` models only what
makes the station special; gate, quays, freight fork, turret sockets, emitters
and the collision boxes of all these come from here, so that the game can use
them.  The module must stay importable without Blender (the layout is exported
to Rust); import `bpy`, `bmesh` or `mathutils` inside functions only.

Coordinates are +Y up, -Z forward (the gate side), +X right, all in station
space and world units.  The game draws the gate leaves, clamps, airlock,
containers and turrets; do not model them.

Design coordinates and fattening
--------------------------------
Stations with a gate are modelled in *design coordinates*: LAYOUT and body()
describe a Schlund of 74 x 14.4, 40 deep.  `fatten` turns this into the final
station: the body grows by FAT_X and FAT_Y, the gate section by GATE_EXTRA in
length (the gate face moves that far forward), the quays by QUAY_STRETCH in
length.  Gate, booms, cells,
turrets and projectors keep their own sizes and are built at the mapped
places; the exporter and the build only ever check the final layout.  Every
map is monotonic per axis, so what is clear in design coordinates stays clear.

Every bay has a gate of its own: a Schlund is one mouth with two lanes, a
post between them and one pair of doors per lane.

A station with more than two bays has one Schlund per two bays, stacked (or
side by side with "gate_grid": (columns, rows)).  Modules still describe the
body around a single Schlund: `spread` moves it apart in height, so that the
same body surrounds the whole block of gates.

Check one station without Blender (writes nothing, safe to run in parallel):

    PYTHONDONTWRITEBYTECODE=1 python3 scripts/blender/export_station_layouts.py --check <key>

Build one station (geometry keep-outs and triangle budgets are checked here):

    PYTHONDONTWRITEBYTECODE=1 blender --background --factory-startup \\
        --python scripts/blender/v3/build_ships.py -- --ship station_<key> [--no-previews]

A station is *converted* as soon as its LAYOUT has any of `gate`, `bays`,
`quays`, `terminal`, `reserve`.  Converted stations fail on exceeded triangle
budgets (LOD0 16000, LOD1 7000, LOD2 2500) and on every check; the old keys
`decks`, `arms`, `containers` are then not allowed.  A satellite opts in with
`"bays": 0`.

LAYOUT keys (all optional except `hull`)
----------------------------------------
    "gate": (cx, cy, face_z)
        Schlund (final size): opening 74 x 18 centred (cx, cy) in the front
        face, 76 deep, two lanes at cx +- 18.5.  In design coordinates it is
        74 x 14.4, 40 deep.  Built here: a solid gate block (design
        |x-cx| <= 51, |y-cy| <= 10, z face_z .. face_z+40, back wall to
        face_z+44) with an accent frame 1.5 proud of face_z, lane lines,
        numbers, stripes and lamps.  Keep your own front faces at z >= face_z
        + 0.5 (or behind the block), else they z-fight with it, and carve your
        hull where it would fill the tunnel (`carve_gate`).  Its hit boxes are
        added automatically.  With several gates this is the middle of the block.
    "bays": 4
        Berths behind the gates, two lanes per gate.
    "gate_grid": (columns, rows)
        Arrangement of the bays / 2 gates, (1, bays // 2) if absent.
    "gate_room": 0.0
        By how much (design units) the body moves apart above and below the
        middle; 10 per further row of gates if absent.  Whatever the block
        then covers is cut out of the hit boxes.
    "quays": [{"x0": 40.0, "x1": 250.0, "y": 0.0, "z": 10.0}]
        Fluegelkai: flat tapering wing from the hull flank x0 to the tip x1
        (|x1-x0| >= 150, typically 200-250), straight rear edge at z with an
        edge rail; ships park behind it (+Z).  Optional "chord" (root chord,
        default 46), "tip" (tip chord, 16), "thick" (root half thickness, 3.5).
        The wing runs from z-chord to z; your hull must not reach behind z
        outside x0.  Two quays on the same side need >= 60 height spacing.
        Hit boxes are added.  Quay order gives the names "Kai 1", "Kai 2", ...
    "terminal": {"at": (x, y, z), "field": "large"|"small"|"holder",
                 "cells": [(x, y, style)], "emitters": 1..4}
        Freight fork at the stern.  `at` is the centre of the open face of the
        cell wall; booms run along +Z.  Field (width x height, length):
        large 150 x 40, 100; small 60 x 40, 40; holder 40 x 30, 30 (no booms,
        no boom emitters).  Cells are 14 x 14 x 26 from z-26 to z, pitch 15,
        cell x/y are absolute station coordinates (`cell_grid` helps); they
        may exceed the field height (several rows), but must fit between the
        booms.  Styles "comb" (accent rim), "tipper" (ore), "tap" (cyan),
        "cold" (white), "armored" (dark), "holder" (open cradle).
        `emitters` is how many containers the station holds at once.
        Built here: cells, booms, beams from the cell block to the booms, six
        boom emitters (large/small).  Hit boxes: booms, beams and an outer
        shell around every block of adjacent cells.  Your body leaves the
        cells empty and ENDS AT z-26 behind them.
    "turrets": [("S"|"M"|"L", x, y, z)]
        Socket only (radius 3 / 4.5 / 7).  y >= 0 faces up, y < 0 faces down.
        The gun sits 2.4 / 3.6 / 5.6 beyond the socket and must be outside
        every hit box.  `quay_turret(quay)` places one on a quay tip.
    "projectors": [(x, y, z, (fx, fy, fz))]
        Tractor emitters ALL AROUND the station; facing is a unit axis.  The
        position lies on a surface (socket and lens are built from there
        outwards) and must be outside every hit box; put it 0.2 off the box.
    "hull": [((minx, miny, minz), (maxx, maxy, maxz))]
        Hit boxes of the body only; tight, several.  They must not fill the
        gate tunnel, quay berths, terminal field or cells.
    "reserve": [((minx, miny, minz), (maxx, maxy, maxz))]
        Extra volumes the body must keep free.
    "final": True
        A station with a gate whose LAYOUT and body are written in final
        coordinates: nothing is fattened or streamlined.  The body cuts its
        gate tunnels itself (`carve_gate` works on design coordinates only).
    "rake": 0.4, "taper": 0.5
        Streamlining of a station with a gate (see `streamline`): how far the
        body above and below the block of gates leans back per unit of height,
        and by how much the stern narrows outside the cell wall.  Hit boxes are
        the bounds of the moved corners, so split long or tall boxes where an
        emitter or gun ends up inside one.

Keep-outs (geometry and hit boxes are refused inside them, final coordinates)
-----------------------------------------------------------------------------
    gate corridor   x cx+-36.8, y cy+-8.8, z face-70 .. face+75.5
    gate leaves     x cx+-56.4, y cy+-9,   z face-3 .. face
    quay            x x0 .. x0+-280, y+-26, z .. z+140
    terminal field  x at+-W/2,  y at+-H/2, z at .. at+L+30
    cell            x+-6.3, y+-6.4, z at-25.5 .. at+22
    reserve         as given
Gate, quays and terminal keep-outs must not intersect each other (so a quay
whose berth reaches over a large terminal needs 46 more height than it).

Export checks on top (`--check`)
--------------------------------
Every berth (both gate lanes; every quay for Miner, Hauler, Standard) has its
approach point outside all hit boxes and a free straight line to the rest
position; every cell centre and mouth is seen by an emitter (free line, in
front of its facing); at least 95 % of 200 directions around the station are
seen by an emitter; no emitter and no gun inside a hit box.

Helpers for bodies
------------------
    s.box(name, centre, size, paint)            s.cyl(name, centre, radius, depth,
    s.loft(name, sections, paint)                     paint, axis, segments, radius_top)
    s.plate(name, xz_points, y, thickness, paint)
    s.between(name, start, end, radius, paint)  s.quad(name, corners, paint)
    s.mesh(name, vertices, faces, paint)        faces wound CCW seen from outside
    s.lod  "LOD0" | "LOD1" | "LOD2"             LOD2 <= 2500 triangles in total
    paints: "hull", "second", "dark", "glass", "canopy", "ore", "warn",
            "accent", "window" (warm light), "engine" (cyan light); add own
            colours with s.paint["name"] = "#RRGGBB"
    decal(s, name, centre, size, facing, paint)  flat 2-triangle rectangle:
            light slits, stripes; put it 0.02 off the surface
    carve(s, [parts], cutter)   boolean cut of the object `cutter` out of parts
    carve_gate(s, LAYOUT, *parts)   cut the gate tunnel out of lofted hulls
    quay_section(quay, x)   -> (half thickness, front z) of the wing at x
    quay_turret(quay, "S")  -> turret tuple on the tip, facing away from y = 0
    cell_grid(x, y, columns, rows, style)  -> cells of one block centred (x, y)

Old keys of stations not yet converted: `decks` [(cx, yc, face_z)], `arms`
[{"x0", "x1", "y", "z"}], `containers` [(x, y, z, yaw_degrees)].  `legacy`
and `berths` are only for the salvage station until it is rebuilt.
"""
import math

# Old bays and dock arms.
BAY_DX, BAY_W, BAY_H, BAY_DEPTH = 26.0, 30.0, 9.0, 34.0
DECK_W, DECK_H, DECK_D = 104.0, 16.0, 40.0
ARM_RADIUS, SHIP_OFFSET, ARM_REACH = 5.5, 36.0, 96.0
TURRET_RADIUS = {"S": 3.0, "M": 4.5, "L": 7.0}
# Height of the gun above its socket.
TURRET_LIFT = {"S": 2.4, "M": 3.6, "L": 5.6}

# The Schlund as the station modules design it: opening, depth, half width and
# half height of the solid gate block, depth of its back wall.
DESIGN_W, DESIGN_H, DESIGN_DEPTH = 74.0, 14.4, 40.0
DESIGN_HALF, DESIGN_RISE, GATE_BACK = 51.0, 10.0, 4.0
# Fattening of the stations with a gate (see `fatten`).
FAT_X, FAT_Y, GATE_EXTRA = 1.0, 1.25, 36.0
# The hull is slim, the wings keep their length.
QUAY_STRETCH = 1.3

# The built Schlund: opening, depth and lane offset; the berth positions in it.
# Every ship with landing gear (32 x 14 x 66) fits one lane.
GATE_W, GATE_H, GATE_LANE = 74.0, 18.0, 18.5
GATE_DEPTH = DESIGN_DEPTH + GATE_EXTRA
GATE_APPROACH, GATE_REST, GATE_DROP = 60.0, 38.0, 2.0
GATE_HALF, GATE_RISE = DESIGN_HALF * FAT_X, DESIGN_RISE * FAT_Y
# Inner edges of the accent frame around the mouth.  The door leaves slide in
# the plane behind the face, into the shoulders of the block.
FRAME_X, FRAME_Y = GATE_W / 2.0 + 0.15, GATE_H / 2.0 + 0.1
# Half width of the post which divides a mouth into one gate per bay, and the
# height of the header above the block which carries the top bay numbers.
GATE_POST, GATE_HEAD = 1.5, 3.5

# Fluegelkai.
QUAY_MIN_LENGTH, QUAY_SPACING = 150.0, 60.0
QUAY_CHORD, QUAY_TIP, QUAY_THICK, QUAY_TIP_THICK = 46.0, 16.0, 3.5, 1.5
# By how much the root of a wing reaches further forward than its "chord": the
# leading edge is swept, the straight rear edge and the berths stay.
QUAY_SWEEP = 34.0

# Streamlining (see `streamline`): how far the body outside the block of gates
# leans back per unit of height, and by how much the stern narrows.
RAKE, STERN_TAPER = 0.4, 0.5
# (stern, bow, half width, flank) of the ships that dock at a quay.
SHIP_SIZES = {"Miner": (58.0, 52.0, 17.0, 16.0), "Hauler": (87.0, 86.0, 30.0, 15.0),
              "Standard": (16.0, 14.0, 14.0, 5.0), "Scout": (14.0, 15.0, 13.0, 3.0)}

# Freight terminal: (width, height, length) of the field.
FIELDS = {"large": (150.0, 40.0, 100.0), "small": (60.0, 40.0, 40.0), "holder": (40.0, 30.0, 30.0)}
CELL_SIZE, CELL_DEPTH, CELL_PITCH, CELL_WALL = 14.0, 26.0, 15.0, 0.55
# A container waits this far in front of the face before it is pushed in.
CELL_MOUTH = 10.0
CELL_PAINT = {"comb": "accent", "tipper": "ore", "tap": "canopy", "cold": "hull", "armored": "dark",
              "holder": "accent"}

BUDGETS = {"LOD0": 16000, "LOD1": 7000, "LOD2": 2500}
NEW_KEYS = ("gate", "bays", "quays", "terminal", "reserve")

# Segments of a seven-segment digit: a top, b c right, d bottom, e f left, g mid.
DIGITS = {1: "bc", 2: "abged", 3: "abgcd", 4: "fgbc", 5: "afgcd", 6: "afgedc", 7: "abc", 8: "abcdefg"}


# ------------------------------------------------------------------------- data
def converted(layout):
    return any(key in layout for key in NEW_KEYS)


def arm_berth(arm):
    """(sign, x of a docked Holk's centre) of an arm."""
    sign = 1.0 if arm["x1"] > arm["x0"] else -1.0
    return sign, arm["x0"] + sign * ARM_REACH


def quay_sign(quay):
    return 1.0 if quay["x1"] > quay["x0"] else -1.0


def quay_section(quay, x):
    """(half thickness, front z) of the wing at station x."""
    along = min(max((x - quay["x0"]) / (quay["x1"] - quay["x0"]), 0.0), 1.0)
    chord, thick = quay.get("chord", QUAY_CHORD) + QUAY_SWEEP, quay.get("thick", QUAY_THICK)
    chord += (quay.get("tip", QUAY_TIP) - chord) * along
    thick += (QUAY_TIP_THICK - thick) * along
    return thick, quay["z"] - chord


def quay_turret(quay, size="S", below=None, inset=10.0):
    """A turret on the tip of a quay, above or (below the mid plane) under it."""
    below = quay["y"] < 0.0 if below is None else below
    x = quay["x1"] - quay_sign(quay) * inset
    half, front = quay_section(quay, x)
    y = quay["y"] - half - 0.3 if below else quay["y"] + half + 0.3
    if (y < 0.0) != below:
        raise ValueError(f"a turret at y={y:.1f} faces {'down' if y < 0 else 'up'}, not away from {quay}")
    return (size, x, round(y, 3), round((front + quay["z"]) / 2.0, 3))


def quay_berth(quay, ship):
    """(approach, rest) of a ship of `SHIP_SIZES` behind a quay."""
    stern, _, half_width, _ = SHIP_SIZES[ship]
    rest = (quay["x0"] + quay_sign(quay) * (6.0 + stern), quay["y"], quay["z"] + 4.0 + half_width)
    return (rest[0], rest[1], rest[2] + 64.0), rest


def cell_grid(x, y, columns, rows, style, pitch=CELL_PITCH):
    """Cells of one block centred at (x, y)."""
    return [(x + (column - (columns - 1) / 2.0) * pitch, y + (row - (rows - 1) / 2.0) * pitch, style)
            for row in range(rows) for column in range(columns)]


def _span(a, b):
    return (min(a, b), max(a, b))


def _design_z(face, z):
    """Final z: the gate section grows by GATE_EXTRA towards the front."""
    if z <= face:
        return z - GATE_EXTRA
    if z < face + DESIGN_DEPTH:
        return face - GATE_EXTRA + (z - face) * (1.0 + GATE_EXTRA / DESIGN_DEPTH)
    return z


def _round(point):
    return tuple(round(v, 4) for v in point)


def _moved_terminal(layout):
    """The final terminal.  Cells keep their size; they move away from the
    middle planes by as much as the body beside their inner edge does, so that
    they stay attached and a spine between two blocks finds room."""
    terminal = layout["terminal"]
    x, y, z = terminal["at"]
    gaps = [max(0.0, min(abs(c[i]) for c in terminal["cells"]) - CELL_SIZE / 2) for i in (0, 1)]

    def moved(value, axis):
        sign = (value > 0.0) - (value < 0.0)
        return value + sign * ((FAT_X, FAT_Y)[axis] - 1.0) * gaps[axis]

    return dict(terminal, at=_round((moved(x, 0), moved(y, 1), _design_z(layout["gate"][2], z))),
                cells=[(round(moved(cx, 0), 4), round(moved(cy, 1), 4), style)
                       for cx, cy, style in terminal["cells"]])


# ------------------------------------------------------------------------ gates
def gate_grid(layout):
    """(columns, rows) of the gates of a LAYOUT with a gate."""
    return layout.get("gate_grid", (1, max(layout.get("bays", 2) // 2, 1)))


def gate_centres(layout, half=GATE_HALF, rise=GATE_RISE):
    """Centres of the gates, top row first, in a row +X first (left as seen
    from the front).  Their order is the order of the doors and bay numbers."""
    cx, cy, face = layout["gate"]
    columns, rows = gate_grid(layout)
    return [(cx + (2 * column - columns + 1) * half, cy + (rows - 1 - 2 * row) * rise, face)
            for row in range(rows) for column in reversed(range(columns))]


def _apart(value, centre, half, extra):
    """Monotonic: the band centre +- half grows by `extra` on both sides, what
    lies outside moves out."""
    away = value - centre
    if abs(away) >= half:
        return value + math.copysign(extra, away)
    return centre + away * (half + extra) / half


def _room(layout):
    """By how much the body moves apart, above and below the middle: as much as
    the block of gates is higher than a single one, or LAYOUT["gate_room"]."""
    return layout.get("gate_room", (gate_grid(layout)[1] - 1) * DESIGN_RISE)


def _on_quay(point, quay):
    x, y, z = point
    along = (x - quay["x0"]) * quay_sign(quay)
    return (8.0 <= along <= abs(quay["x1"] - quay["x0"]) + 1.0
            and abs(y - quay["y"]) <= quay.get("thick", QUAY_THICK) + 3.0
            and quay["z"] - quay.get("chord", QUAY_CHORD) - 1.0 <= z <= quay["z"] + 1.0)


def _on_boom(point, fork):
    x, y, z = point
    (ax, ay, az), (width, _, length) = fork["at"], FIELDS[fork["field"]]
    return 0.0 <= abs(x - ax) - width / 2 <= 9.0 and abs(y - ay) <= 9.0 and az - 1.0 <= z <= az + length + 4.0


def spread(layout):
    """Design point around one Schlund -> design point around the block of
    gates of `layout` (the identity for a single gate): a monotonic map of the
    height.  Wings and booms move with their roots and are not stretched."""
    _, cy, _ = layout["gate"]
    room = _room(layout)
    fork = layout.get("terminal")
    if fork and fork["field"] == "holder":
        fork = None

    def move(y):
        return _apart(y, cy, DESIGN_RISE, room)

    def place(point, on_quays=True):
        x, y, z = point
        if not room:
            return (x, y, z)
        if on_quays and fork and _on_boom(point, fork):
            return (x, y + move(fork["at"][1]) - fork["at"][1], z)
        for quay in layout.get("quays", []) if on_quays else ():
            if _on_quay(point, quay):
                return (x, y + move(quay["y"]) - quay["y"], z)
        return (x, move(y), z)

    return place


def spread_layout(layout):
    """The design LAYOUT moved apart around its block of gates."""
    if not _room(layout):
        return layout
    place = spread(layout)

    def height(y):
        return place((0.0, y, 0.0), on_quays=False)[1]

    moved = dict(layout)
    moved["quays"] = [dict(q, y=height(q["y"])) for q in layout.get("quays", [])]
    if "terminal" in layout:
        # The cells move as one block with the middle of the fork: apart, they
        # would leave the booms and their emitters behind.
        terminal = layout["terminal"]
        x, y, z = terminal["at"]
        lift = height(y) - y
        moved["terminal"] = dict(terminal, at=(x, y + lift, z),
                                 cells=[(cx, cy + lift, style) for cx, cy, style in terminal["cells"]])
    moved["turrets"] = [(size, *place((x, y, z))) for size, x, y, z in layout.get("turrets", [])]
    moved["projectors"] = [(*place((x, y, z)), f) for x, y, z, f in layout.get("projectors", [])]
    for key in ("hull", "reserve"):
        moved[key] = [tuple(place(p, on_quays=False) for p in pair) for pair in layout.get(key, [])]
    return moved


def point_map(layout):
    """Design point -> final point of a LAYOUT with a gate."""
    apart, fat = spread(layout), _fat_map(spread_layout(layout))
    lean = streamline(_fattened(layout))
    return lambda point: lean(fat(apart(point)))


def streamline(layout):
    """Final point -> streamlined point, for the body and everything on it.
    Above and below the block of gates the body leans back, and behind the last
    quay it narrows towards the cell wall of the freight fork.  Gates, quays and
    the fork keep their places."""
    cx, cy, face = layout["gate"]
    rake, taper = layout.get("rake", RAKE), layout.get("taper", STERN_TAPER)
    rise = gate_grid(layout)[1] * GATE_RISE
    top, bottom = cy + rise + GATE_HEAD, cy - rise
    fork, quays = layout.get("terminal"), layout.get("quays", [])
    end = fork["at"][2] - CELL_DEPTH if fork else max(high[2] for _, high in layout["hull"])
    start = max([q["z"] for q in quays] + [face + GATE_DEPTH + GATE_BACK]) + 4.0
    if fork:
        keep = [max(abs(cell[axis] - (cx, cy)[axis]) for cell in fork["cells"]) + CELL_SIZE / 2 + 1.0
                for axis in (0, 1)]
    else:
        keep = [GATE_HALF * 0.35, rise * 0.5]

    def narrow(value, centre, inner, amount):
        away = value - centre
        outside = abs(away) - inner
        if outside <= 0.0:
            return value
        return centre + math.copysign(inner + outside * (1.0 - taper * amount), away)

    def on_wing(x, y, z):
        return any(_on_quay((x, y, z), dict(q, chord=q.get("chord", QUAY_CHORD) + QUAY_SWEEP)) for q in quays)

    def place(point):
        x, y, z = point
        # The booms of the fork stay, so whatever sits on them stays too.
        if on_wing(x, y, z) or (fork and fork["field"] != "holder" and _on_boom(point, fork)):
            return point
        if end - start >= 20.0 and z > start:
            amount = min((z - start) / (end - start), 1.0)
            x, y = narrow(x, cx, keep[0], amount), narrow(y, cy, keep[1], amount)
        if face < z < end:
            height = max(y - top, 0.0) + max(bottom - y, 0.0)
            # Never past `end`, so the cells stay free.
            z += min(rake * height, end - face) * (end - z) / (end - face)
        return (x, y, z)

    return place


def _fat_map(layout):
    """Spread design point -> final point.  Whatever sits on a quay wing or on a
    boom of the fork moves with it, without being stretched."""
    face = layout["gate"][2]
    quays = layout.get("quays", [])
    fork = layout.get("terminal")
    if fork and fork["field"] == "holder":
        fork = None
    moved = _moved_terminal(layout) if fork else None

    def place(point, on_quays=True):
        x, y, z = point
        if on_quays and fork and _on_boom(point, fork):
            ax, ay, _ = fork["at"]
            return (x + moved["at"][0] - ax, y + moved["at"][1] - ay, _design_z(face, z))
        across, height = FAT_X * x, FAT_Y * y
        for quay in quays if on_quays else ():
            if _on_quay(point, quay):
                across = FAT_X * quay["x0"] + QUAY_STRETCH * (x - quay["x0"])
                height = FAT_Y * quay["y"] + (y - quay["y"])
                break
        return (across, height, _design_z(face, z))

    return place


def fatten(layout):
    """The final LAYOUT of a module's design LAYOUT (unchanged without gate or
    with "final")."""
    if "gate" not in layout or layout.get("final"):
        return layout
    final = _fattened(layout)
    lean = streamline(final)

    def box(pair):
        corners = [lean((x, y, z)) for x in (pair[0][0], pair[1][0]) for y in (pair[0][1], pair[1][1])
                   for z in (pair[0][2], pair[1][2])]
        return tuple(_round(pick(c[axis] for c in corners) for axis in range(3)) for pick in (min, max))

    final["turrets"] = [(size, *_round(lean((x, y, z)))) for size, x, y, z in final["turrets"]]
    final["projectors"] = [(*_round(lean((x, y, z))), f) for x, y, z, f in final["projectors"]]
    for key in ("hull", "reserve"):
        final[key] = [box(pair) for pair in final[key]]
    return final


def _fattened(layout):
    """The final LAYOUT before it is streamlined."""
    layout = spread_layout(layout)
    place = _fat_map(layout)

    def box(pair):
        return tuple(_round(place(p, on_quays=False)) for p in pair)

    final = dict(layout)
    final["gate"] = _round(place(layout["gate"], on_quays=False))
    final["quays"] = [dict(q, x0=round(q["x0"] * FAT_X, 4),
                           x1=round(q["x0"] * FAT_X + (q["x1"] - q["x0"]) * QUAY_STRETCH, 4),
                           y=round(q["y"] * FAT_Y, 4), z=round(_design_z(layout["gate"][2], q["z"]), 4))
                      for q in layout.get("quays", [])]
    if "terminal" in layout:
        final["terminal"] = _moved_terminal(layout)
    final["turrets"] = [(size, *_round(place((x, y, z)))) for size, x, y, z in layout.get("turrets", [])]
    final["projectors"] = [(*_round(place((x, y, z))), f) for x, y, z, f in layout.get("projectors", [])]
    for key in ("hull", "reserve"):
        final[key] = [box(pair) for pair in layout.get(key, [])]
    return final


def _pairs(low, holes, high):
    """The solid stretches of low..high between the `holes` (centre, half)."""
    edges = [low] + [v for centre, half in holes for v in (centre - half, centre + half)] + [high]
    return list(zip(edges[::2], edges[1::2]))


def gate_parts(layout):
    """(name, low, high, paint) of the boxes of the block of gates."""
    cx, cy, face = layout["gate"]
    centres = gate_centres(layout)
    xs, ys = sorted({c[0] for c in centres}), sorted({c[1] for c in centres})
    x0, x1 = xs[0] - GATE_HALF, xs[-1] + GATE_HALF
    y0, y1 = ys[0] - GATE_RISE, ys[-1] + GATE_RISE + GATE_HEAD
    width, height = GATE_W / 2.0, GATE_H / 2.0
    end, front = face + GATE_DEPTH, face - 1.5
    parts = []
    for x in xs:
        parts += [("GateSlab", (x - width, low, face), (x + width, high, end), "second")
                  for low, high in _pairs(y0, [(y, height) for y in ys], y1)]
        # One back wall per column, behind the single opening or all of them.
        low, high = (ys[0] - height, ys[0] + height) if len(ys) == 1 else (y0, y1)
        parts.append(("GateBack", (x - width, low, end), (x + width, high, end + GATE_BACK), "dark"))
        # The frame stands proud of the face, clear of the sliding leaves.
        parts += [("GateSill" if i == 0 else "GateLintel", (x - FRAME_X, low, front), (x + FRAME_X, high, face),
                   "accent") for i, (low, high) in enumerate(_pairs(y0, [(y, FRAME_Y) for y in ys], y1))]
        # The post which makes two gates of one mouth, between the two lanes.
        parts += [("GateMullion", (x - GATE_POST, y - FRAME_Y, front), (x + GATE_POST, y + FRAME_Y, face + 2.0),
                   "accent") for y in ys]
    parts += [("GateShoulder", (low, y0, face), (high, y1, end), "second")
              for low, high in _pairs(x0, [(x, width) for x in xs], x1)]
    parts += [("GatePost", (low, y0, front), (high, y1, face), "accent")
              for low, high in _pairs(x0, [(x, FRAME_X) for x in xs], x1)]
    return parts


def quay_boxes(quay):
    """Three stepped hit boxes along the tapering wing."""
    x0, x1, y = quay["x0"], quay["x1"], quay["y"]
    boxes = []
    for step in range(3):
        a, b = x0 + (x1 - x0) * step / 3.0, x0 + (x1 - x0) * (step + 1) / 3.0
        half, front = quay_section(quay, a)
        half = max(half, 2.0)  # the edge rail
        low, high = _span(a, b)
        boxes.append(((low, y - half, front), (high, y + half, quay["z"])))
    return boxes


def cell_blocks(cells):
    """Groups of adjacent cells."""
    blocks = []
    for cell in cells:
        near = [block for block in blocks
                if any(abs(cell[0] - o[0]) <= 16.0 and abs(cell[1] - o[1]) <= 16.0 for o in block)]
        merged = [cell]
        for block in near:
            merged += block
            blocks.remove(block)
        blocks.append(merged)
    return blocks


def cell_boxes(terminal):
    """Hit boxes of the cell wall: an outer shell around every block, so that
    the open faces stay free; a floor under every holder."""
    face, half = terminal["at"][2], CELL_SIZE / 2.0
    back, boxes = face - CELL_DEPTH, []
    cells = [cell for cell in terminal["cells"] if cell[2] != "holder"]
    for block in cell_blocks(cells):
        x0, x1 = min(c[0] for c in block) - half, max(c[0] for c in block) + half
        y0, y1 = min(c[1] for c in block) - half, max(c[1] for c in block) + half
        boxes += [((x0, y0, back), (x1, y0 + CELL_WALL, face)), ((x0, y1 - CELL_WALL, back), (x1, y1, face)),
                  ((x0, y0, back), (x0 + CELL_WALL, y1, face)), ((x1 - CELL_WALL, y0, back), (x1, y1, face))]
    boxes += [((x - half, y - half, back), (x + half, y - half + CELL_WALL, face))
              for x, y, style in terminal["cells"] if style == "holder"]
    return boxes


def boom_parts(terminal):
    """(name, low, high, paint) of the booms and the beams that carry them."""
    if terminal["field"] == "holder":
        return []
    x, y, z = terminal["at"]
    width, _, length = FIELDS[terminal["field"]]
    cells, half, back = terminal["cells"], width / 2.0, z - CELL_DEPTH
    low = min(c[1] for c in cells) - CELL_SIZE / 2.0
    high = max(c[1] for c in cells) + CELL_SIZE / 2.0
    beam = min(max(y, low + 2.5), high - 2.5)
    parts = []
    for side in (-1.0, 1.0):
        def part(name, near, far, y0, y1, z0, z1, paint):
            x0, x1 = _span(x + side * near, x + side * far)
            parts.append((name, (x0, y0, z0), (x1, y1, z1), paint))

        part("BoomArm", half + 1.5, half + 5.5, y - 3.5, y + 3.5, back, z + length - 6.0, "second")
        part("BoomHead", half + 1.0, half + 6.5, y - 6.0, y + 6.0, z + length - 6.0, z + length, "accent")
        part("BoomRoot", half + 1.0, half + 6.5, min(y - 6.0, beam - 3.0), max(y + 6.0, beam + 3.0),
             back, back + 8.0, "hull")
        edge = max(side * (c[0] - x) for c in cells) + CELL_SIZE / 2.0
        if edge < half + 1.4:
            part("BoomBeam", edge, half + 1.5, beam - 2.5, beam + 2.5, back, back + 5.0, "second")
    return parts


def terminal_emitters(terminal):
    """(position, facing, mount depth) of the boom emitters."""
    if terminal["field"] == "holder":
        return []
    x, y, z = terminal["at"]
    width, _, length = FIELDS[terminal["field"]]
    result = []
    for side in (-1.0, 1.0):
        inward = (-side, 0.0, 0.0)
        near, outer = x + side * (width / 2.0 + 0.3), x + side * (width / 2.0 + 3.0)
        result += [((near, y, z + length - 3.0), inward, 0.7),  # inner face of the head
                   ((near, y, z + 3.0), inward, 1.2),  # on the arm at its root
                   ((outer, y + 4.8, z + length - 6.4), (0.0, 0.0, -1.0), 0.4)]  # into the cells
    return result


def emitters(layout):
    """(position, facing) of all tractor emitters."""
    result = [((x, y, z), facing) for x, y, z, facing in layout.get("projectors", [])]
    if "terminal" in layout:
        result += [(position, facing) for position, facing, _ in terminal_emitters(layout["terminal"])]
    return result


def added_hull(layout):
    """Hit boxes of the parts built here."""
    boxes = [((cx - 52.0, yc - 8.0, face), (cx + 52.0, yc + 8.0, face + DECK_D))
             for cx, yc, face in layout.get("decks", [])]
    boxes += [((min(a["x0"], a["x1"]), a["y"] - 6.0, a["z"] - 6.0), (max(a["x0"], a["x1"]), a["y"] + 6.0, a["z"] + 6.0))
              for a in layout.get("arms", [])]
    if "gate" in layout:
        boxes += [(low, high) for name, low, high, _ in gate_parts(layout)
                  if name in ("GateSlab", "GateBack", "GateShoulder")]
    for quay in layout.get("quays", []):
        boxes += quay_boxes(quay)
    if "terminal" in layout:
        boxes += [(low, high) for _, low, high, _ in boom_parts(layout["terminal"])]
        boxes += cell_boxes(layout["terminal"])
    return boxes


def hull_boxes(layout):
    """All hit boxes `(min, max)` of a station."""
    boxes = list(layout.get("hull", []))
    if layout.get("legacy"):
        return boxes
    if "gate" in layout and gate_grid(layout) != (1, 1):
        cx, cy, face = layout["gate"]
        columns, rows = gate_grid(layout)
        half, rise = columns * GATE_HALF, rows * GATE_RISE
        block = ((cx - half, cy - rise, face - 1.5),
                 (cx + half, cy + rise + GATE_HEAD, face + GATE_DEPTH + GATE_BACK))
        boxes = [piece for box in boxes for piece in _without(box, block)]
    return boxes + added_hull(layout)


def _without(box, cut):
    """The box `(min, max)` minus the box `cut`, as boxes."""
    (low, high), (c, d) = box, cut
    if not all(low[i] < d[i] and high[i] > c[i] for i in range(3)):
        return [box]
    low, high, pieces = list(low), list(high), []
    for i in range(3):
        if low[i] < c[i]:
            pieces.append((tuple(low), tuple(c[i] if k == i else v for k, v in enumerate(high))))
            low[i] = c[i]
        if high[i] > d[i]:
            pieces.append((tuple(d[i] if k == i else v for k, v in enumerate(low)), tuple(high)))
            high[i] = d[i]
    return [(a, b) for a, b in pieces if all(b[i] - a[i] > 0.1 for i in range(3))]


def keep_outs(layout):
    """Volumes that must stay empty, as `(name, low, high)`."""
    boxes = []
    for cx, yc, face in layout.get("decks", []):
        for x in (cx - BAY_DX, cx + BAY_DX):
            boxes.append(("bay", (x - 14.8, yc - 4.3, face - 70.0), (x + 14.8, yc + 4.3, face + BAY_DEPTH - 0.5)))
    for arm in layout.get("arms", []):
        _, x = arm_berth(arm)
        boxes.append(("arm berth", (x - 90.0, arm["y"] - 16.0, arm["z"] + 7.0),
                      (x + 90.0, arm["y"] + 16.0, arm["z"] + 130.0)))
    for cx, cy, face in gate_centres(layout) if "gate" in layout else ():
        width, height = GATE_W / 2.0 - 0.2, GATE_H / 2.0 - 0.2
        boxes.append(("gate corridor", (cx - width, cy - height, face - 70.0),
                      (cx + width, cy + height, face + GATE_DEPTH - 0.5)))
    for number, quay in enumerate(layout.get("quays", []), 1):
        low, high = _span(quay["x0"], quay["x0"] + quay_sign(quay) * 280.0)
        boxes.append((f"quay {number}", (low, quay["y"] - 26.0, quay["z"]),
                      (high, quay["y"] + 26.0, quay["z"] + 140.0)))
    if "terminal" in layout:
        terminal = layout["terminal"]
        x, y, z = terminal["at"]
        width, height, length = FIELDS[terminal["field"]]
        boxes.append(("terminal field", (x - width / 2, y - height / 2, z),
                      (x + width / 2, y + height / 2, z + length + 30.0)))
        for number, (cx, cy, _) in enumerate(terminal["cells"], 1):
            boxes.append((f"terminal cell {number}", (cx - 6.3, cy - 6.4, z - CELL_DEPTH + 0.5),
                          (cx + 6.3, cy + 6.4, z + 22.0)))
    for number, (low, high) in enumerate(layout.get("reserve", []), 1):
        boxes.append((f"reserve {number}", low, high))
    return boxes


def overlaps(low, high, box):
    _, a, b = box
    return all(low[i] < b[i] - 0.05 and high[i] > a[i] + 0.05 for i in range(3))


def validate(layout):
    """Problems of the LAYOUT data itself."""
    problems = []
    if converted(layout):
        problems += [f"'{key}' is an old key, remove it from a converted station"
                     for key in ("decks", "arms", "containers") if layout.get(key)]
    problems += [f"arm shorter than 165: {arm}" for arm in layout.get("arms", [])
                 if abs(arm["x1"] - arm["x0"]) < 165.0]
    quays = layout.get("quays", [])
    for number, quay in enumerate(quays, 1):
        if abs(quay["x1"] - quay["x0"]) < QUAY_MIN_LENGTH:
            problems.append(f"quay {number} is shorter than {QUAY_MIN_LENGTH:g}")
        for other_number, other in enumerate(quays[number:], number + 1):
            if quay_sign(quay) == quay_sign(other) and abs(quay["y"] - other["y"]) < QUAY_SPACING:
                problems.append(f"quays {number} and {other_number} need {QUAY_SPACING:g} height spacing")
    if "gate" in layout:
        columns, rows = gate_grid(layout)
        if layout.get("bays") != 2 * columns * rows or not 2 <= layout.get("bays", 0) <= len(DIGITS):
            problems.append(f"bays {layout.get('bays')} do not fit {columns} x {rows} gates of two lanes")
    terminal = layout.get("terminal")
    if terminal:
        cells = terminal["cells"]
        if terminal["field"] not in FIELDS:
            return problems + [f"unknown terminal field {terminal['field']!r}"]
        if not cells:
            problems.append("a terminal needs at least one cell")
        if terminal["emitters"] not in (1, 2, 3, 4):
            problems.append("terminal emitters must be 1..4")
        problems += [f"unknown cell style {c[2]!r}" for c in cells if c[2] not in CELL_PAINT]
        problems += [f"cells {a[:2]} and {b[:2]} overlap" for i, a in enumerate(cells) for b in cells[i + 1:]
                     if abs(a[0] - b[0]) < CELL_SIZE - 0.01 and abs(a[1] - b[1]) < CELL_SIZE - 0.01]
    problems += [f"unknown turret size {t[0]!r}" for t in layout.get("turrets", []) if t[0] not in TURRET_RADIUS]
    if not layout.get("legacy"):
        problems += [f"projector at {(x, y, z)}: facing {f} is not a unit axis"
                     for x, y, z, f in layout.get("projectors", []) if sorted(abs(v) for v in f) != [0, 0, 1]]

    def group(name):
        head = name.split(" ")[0]
        return name if head == "quay" else head

    if converted(layout):
        boxes = [box for box in keep_outs(layout) if not box[0].startswith("reserve")]
        clashes = {(group(a[0]), group(b[0])) for i, a in enumerate(boxes) for b in boxes[i + 1:]
                   if group(a[0]) != group(b[0]) and overlaps(a[1], a[2], b)}
        problems += [f"the keep-outs of {a} and {b} intersect" for a, b in sorted(clashes)]
    return problems


# --------------------------------------------------------------------- builders
def _box(s, name, low, high, paint):
    return s.box(name, tuple((a + b) / 2 for a, b in zip(low, high)), tuple(b - a for a, b in zip(low, high)), paint)


def decal(s, name, centre, size, facing, paint):
    """A flat rectangle (two triangles), visible from where the unit axis
    `facing` points to.  `size` is along x, y, z; the value along `facing` is
    ignored."""
    axis = next(i for i in range(3) if facing[i])
    u, v = {0: (1, 2), 1: (2, 0), 2: (0, 1)}[axis]
    if facing[axis] < 0:
        u, v = v, u
    corners = []
    for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
        point = list(centre)
        point[u] += a * size[u] / 2
        point[v] += b * size[v] / 2
        corners.append(tuple(point))
    s.quad(name, corners, paint)


def _level(s, name, corners, up, paint):
    """A quad on a top (up=1) or bottom (up=-1) surface, in either order."""
    a, b, c = corners[:3]
    normal = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])
    s.quad(name, corners if (normal > 0) == (up > 0) else corners[::-1], paint)


def carve(s, parts, cutter):
    """Cut the object `cutter` out of the `parts` (exact boolean) and remove it."""
    import bpy
    bpy.context.view_layer.update()
    for part in parts:
        modifier = part.modifiers.new("Carve", "BOOLEAN")
        modifier.operation = "DIFFERENCE"
        modifier.solver = "EXACT"
        modifier.object = cutter
        part.modifiers.move(len(part.modifiers) - 1, 0)
        bpy.context.view_layer.objects.active = part
        bpy.ops.object.modifier_apply(modifier=modifier.name)
    bpy.data.objects.remove(cutter)


def carve_gate(s, layout, *parts):
    """Cut the gate tunnels (and their front openings) out of `parts`, in design
    coordinates around one Schlund; `spread` widens the hole with the body."""
    cx, cy, face = layout["gate"]
    room, rows = _room(layout), gate_grid(layout)[1]
    # The height which `spread` moves to the roof of the topmost tunnel.
    reach = (rows - 1) * DESIGN_RISE + DESIGN_H / 2.0 + 0.15
    if reach <= DESIGN_RISE + room:
        rise = reach * DESIGN_RISE / (DESIGN_RISE + room)
    else:
        rise = reach - room
    columns = gate_grid(layout)[0]
    half = (columns - 1) * DESIGN_HALF + DESIGN_W / 2.0 + 0.15
    carve(s, parts, _box(s, "Cutter", (cx - half, cy - rise, face - 2.0),
                         (cx + half, cy + rise, face + DESIGN_DEPTH + 0.5), "dark"))


def _front_digit(s, number, x, y, z):
    """A bay number on a front face.  Seen from the front +X is on the left."""
    bars = {"a": (0.0, 1.44, 2.88, 0.36), "g": (0.0, 0.0, 2.88, 0.36), "d": (0.0, -1.44, 2.88, 0.36),
            "f": (1.2, 0.72, 0.72, 1.44), "e": (1.2, -0.72, 0.72, 1.44),
            "b": (-1.2, 0.72, 0.72, 1.44), "c": (-1.2, -0.72, 0.72, 1.44)}
    for key in DIGITS[number]:
        dx, dy, w, h = bars[key]
        decal(s, "Digit", (x + 1.4 * dx, y + 1.4 * dy, z), (1.4 * w, 1.4 * h, 0.0), (0, 0, -1), "window")


def gates(s, layout):
    """The block of gates of a final LAYOUT; `assemble` calls it."""
    flat = s.lod == "LOD2" and gate_grid(layout) != (1, 1)
    for name, low, high, paint in gate_parts(layout):
        # Far away the frame of a block of gates is flat (triangle budget).
        if flat and paint == "accent":
            decal(s, name, ((low[0] + high[0]) / 2, (low[1] + high[1]) / 2, low[2]),
                  (high[0] - low[0], high[1] - low[1], 0.0), (0, 0, -1), paint)
        else:
            _box(s, name, low, high, paint)
    centres = gate_centres(layout)
    lowest = min(c[1] for c in centres)
    for number, centre in enumerate(centres):
        _gate_marks(s, centre, 2 * number + 1, centre[1] == lowest)


def _gate_marks(s, centre, first, bottom):
    """Lamps, lane lines, numbers and stripes of one gate."""
    cx, cy, face = centre
    front, ahead = face - 1.52, (0, 0, -1)
    lamp = (FRAME_X + GATE_HALF) / 2.0
    if s.lod == "LOD2":
        for side in (-1, 1):
            decal(s, "GateLamp", (cx + side * lamp, cy, front), (2.4, 17.0, 0.0), ahead, "engine")
        return
    floor, roof, depth = cy - GATE_H / 2 + 0.02, cy + GATE_H / 2 - 0.02, face + GATE_DEPTH / 2
    for side in (-1, 1):
        lane = cx + side * GATE_LANE
        decal(s, "LaneFloor", (lane, floor, depth), (1.0, 0.0, GATE_DEPTH - 2.0), (0, 1, 0), "accent")
        decal(s, "LaneRoof", (lane, roof, depth), (1.0, 0.0, GATE_DEPTH - 2.0), (0, -1, 0), "engine")
        for dy in (-7.0, 0.0, 7.0):
            decal(s, "GateLamp", (cx + side * lamp, cy + dy, front), (2.4, 2.4, 0.0), ahead, "engine")
    decal(s, "LaneDivider", (cx, floor, depth), (0.6, 0.0, GATE_DEPTH), (0, 1, 0), "warn")
    if bottom:
        band = (FRAME_Y + GATE_RISE) / 2.0
        for i in range(20):
            decal(s, "Stripe", (cx - 47.5 + i * 5.0, cy - band, front), (5.0, 2.0, 0.0), ahead,
                  "warn" if i % 2 == 0 else "dark")
    # Lane +x has the lower number; it sits above its own gate.
    for number, side in ((first, 1), (first + 1, -1)):
        _front_digit(s, number, cx + side * GATE_LANE, cy + GATE_RISE, front)
    if s.lod != "LOD0":
        return
    for side in (-1, 1):
        for z in (10.0, 24.0, 38.0, 52.0, 68.0):
            decal(s, "TunnelLamp", (cx + side * (GATE_W / 2 - 0.02), cy + 3.0, face + z), (0.0, 0.8, 4.0),
                  (-side, 0, 0), "window")
        decal(s, "BackSlit", (cx + side * GATE_LANE, cy + 5.0, face + GATE_DEPTH - 0.02), (16.0, 0.7, 0.0),
              ahead, "window")


def quay(s, data):
    """One Fluegelkai (an entry of LAYOUT["quays"]); `assemble` calls it."""
    x0, x1, y, z = data["x0"], data["x1"], data["y"], data["z"]
    sign, length = quay_sign(data), abs(x1 - x0)
    (h0, f0), (h1, f1) = quay_section(data, x0), quay_section(data, x1)
    # The wing stops just short of the quay face and the tip, so that rail and
    # tip cap stand proud of it (shared faces flicker) without entering the berth.
    face, end = z - 0.05, x1 - sign * 0.05
    # The swept root reaches forward past the parts of the hull which carry the
    # wing, so it runs on inward to meet the flank, clear of the gate corridor.
    root = x0 - sign * min(10.0, max(abs(x0) - 40.0, 0.0))
    vertices = [(root, y - h0, f0), (root, y + h0, f0), (root, y + h0, face), (root, y - h0, face),
                (end, y - h1, f1), (end, y + h1, f1), (end, y + h1, face), (end, y - h1, face)]
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 4, 7, 3), (1, 2, 6, 5), (0, 1, 5, 4), (3, 7, 6, 2)]
    if sign < 0:  # mirrored along x: turn every face around
        faces = [face[::-1] for face in faces]
    s.mesh("QuayWing", vertices, faces, "hull")
    low, high = _span(x0, x1 - sign * 5.0)
    _box(s, "QuayRail", (low, y - 2.0, z - 1.2), (high, y + 2.0, z), "accent")
    low, high = _span(x1 - sign * 5.0, x1)
    _box(s, "QuayTip", (low, y - 2.4, f1), (high, y + 2.4, z), "second")
    pitch = {"LOD0": 12.0, "LOD1": 30.0, "LOD2": 70.0}[s.lod]
    offset = 8.0
    while offset < length - 6.0:
        decal(s, "QuayLight", (x0 + sign * offset, y, z + 0.02), (1.8, 0.7, 0.0), (0, 0, 1), "engine")
        offset += pitch
    if s.lod == "LOD2":
        return
    # A stripe near the front edge, above and below; walkway lights on LOD0.
    a, b = x0 + sign * 4.0, x1 - sign * 16.0
    for up in (1, -1):
        def at(x, share, lift):
            half, front = quay_section(data, x)
            return (x, y + up * (half + lift), front + (z - front) * share)

        _level(s, "QuayStripe", [at(a, 0.08, 0.03), at(a, 0.16, 0.03), at(b, 0.16, 0.03), at(b, 0.08, 0.03)],
               up, "accent")
        if s.lod == "LOD0":
            offset = 16.0
            while offset < length - 30.0:
                x = x0 + sign * offset
                _level(s, "QuaySlit", [at(x, 0.62, 0.04), at(x, 0.68, 0.04), at(x + sign * 4.0, 0.68, 0.04),
                                       at(x + sign * 4.0, 0.62, 0.04)], up, "window")
                offset += 14.0


def cell(s, x, y, face, style):
    """One freight cell, open towards +Z at `face`."""
    back, half, inner = face - CELL_DEPTH, CELL_SIZE / 2, CELL_SIZE / 2 - CELL_WALL
    if style == "holder":
        _box(s, "Cradle", (x - half, y - half, back), (x + half, y - inner, face), "second")
        if s.lod != "LOD2":
            for side in (-1, 1):
                for z in (back + 6.0, face - 6.0):
                    low, high = _span(x + side * inner, x + side * half)
                    _box(s, "Claw", (low, y - inner, z - 1.0), (high, y - 2.0, z + 1.0), "accent")
        return

    def ring(reach, z):
        return [(x - reach, y - reach, z), (x + reach, y - reach, z), (x + reach, y + reach, z),
                (x - reach, y + reach, z)]

    # 0..3 outer back, 4..7 outer face, 8..11 inner back, 12..15 inner face.
    vertices = ring(half, back) + ring(half, face) + ring(inner, back + 0.4) + ring(inner, face)
    faces = []
    for i in range(4):
        j = (i + 1) % 4
        faces += [(i, j, 4 + j, 4 + i), (12 + i, 12 + j, 8 + j, 8 + i)]
    faces.append((8, 9, 10, 11))
    paint = CELL_PAINT[style]
    if s.lod == "LOD2":
        s.mesh("Cell", vertices, faces, paint)
        return
    s.mesh("Cell", vertices, faces + [(0, 3, 2, 1)], "second")
    rim = [(4 + i, 4 + (i + 1) % 4, 12 + (i + 1) % 4, 12 + i) for i in range(4)]
    s.mesh("CellRim", vertices, rim, paint)

    front, out, edge = face + 0.02, (0, 0, 1), half - CELL_WALL / 2
    floor = y - inner + 0.02
    if style == "comb":
        for dx in (-1, 1):
            for dy in (-1, 1):
                decal(s, "CellMark", (x + dx * 4.0, y + dy * edge, front), (1.4, 0.45, 0.0), out, "dark")
    elif style == "tipper":
        for dx in (-4.0, 0.0, 4.0):
            decal(s, "CellMark", (x + dx, y - edge, front), (2.4, 0.45, 0.0), out, "warn")
        for dx in (-3.5, 3.5):
            decal(s, "TipRail", (x + dx, floor, face - 13.0), (0.8, 0.0, 24.0), (0, 1, 0), "dark")
    elif style == "tap":
        for dx in (-1, 1):
            decal(s, "CellMark", (x + dx * edge, y - 4.0, front), (0.45, 2.4, 0.0), out, "engine")
        decal(s, "TapPipe", (x, floor, face - 13.0), (1.0, 0.0, 24.0), (0, 1, 0), "engine")
    elif style == "cold":
        for dx in (-3.0, 3.0):
            decal(s, "CellMark", (x + dx, y + edge, front), (3.0, 0.45, 0.0), out, "canopy")
        decal(s, "ColdSlit", (x, y + inner - 0.02, face - 13.0), (0.7, 0.0, 20.0), (0, -1, 0), "engine")
    elif style == "armored":
        for dx in (-1, 1):
            for dy in (-1, 1):
                decal(s, "CellMark", (x + dx * edge, y + dy * (inner - 1.4), front), (0.45, 2.8, 0.0), out, "warn")


def emitter(s, position, facing, depth):
    """A boom emitter: a mount `depth` behind the lens at `position`."""
    axis = next(i for i in range(3) if facing[i])
    size = [2.4, 2.4, 2.4]
    if s.lod != "LOD2":
        size[axis] = depth
        s.box("EmitterMount", tuple(p - f * depth / 2 for p, f in zip(position, facing)), tuple(size), "dark")
    decal(s, "EmitterLens", tuple(p + f * 0.02 for p, f in zip(position, facing)), (1.6, 1.6, 1.6), facing,
          "engine")


def terminal(s, data):
    """The freight fork (LAYOUT["terminal"]); `assemble` calls it."""
    x, y, z = data["at"]
    for cx, cy, style in data["cells"]:
        cell(s, cx, cy, z, style)
    for name, low, high, paint in boom_parts(data):
        _box(s, name, low, high, paint)
    for item in terminal_emitters(data):
        emitter(s, *item)
    if data["field"] == "holder" or s.lod == "LOD2":
        return
    width, _, length = FIELDS[data["field"]]
    pitch = 10.0 if s.lod == "LOD0" else 30.0
    for side in (-1, 1):
        decal(s, "BoomLamp", (x + side * (width / 2 + 3.75), y, z + length + 0.02), (3.0, 3.0, 0.0),
              (0, 0, 1), "warn")
        offset = 8.0
        while offset < length - 8.0:
            decal(s, "BoomGuide", (x + side * (width / 2 + 1.48), y, z + offset), (0.0, 0.8, 2.4),
                  (-side, 0, 0), "window")
            offset += pitch
        decal(s, "BoomStripe", (x + side * (width / 2 + 3.5), y + 3.52, z + (length - 6.0) / 2),
              (1.4, 0.0, length - 8.0), (0, 1, 0), "accent")


def turret_socket(s, size, x, y, z):
    radius, up = TURRET_RADIUS[size], 1.0 if y >= 0 else -1.0
    s.cyl("TurretPad", (x, y, z), radius * 1.35, 0.6, "second", axis="Y", segments=8)
    if s.lod == "LOD2":
        return
    s.cyl("TurretRing", (x, y + up * 0.5, z), radius, 0.6, "accent", axis="Y", segments=8)
    s.cyl("TurretBore", (x, y + up * 0.85, z), radius * 0.7, 0.3, "dark", axis="Y", segments=8)


def projector(s, x, y, z, facing):
    axis = "XYZ"[[abs(v) for v in facing].index(1)]
    at = lambda lift: tuple(p + f * lift for p, f in zip((x, y, z), facing))
    if s.lod == "LOD2":
        size = tuple(0.7 if f else 3.2 for f in facing)
        s.box("Projector", at(0.35), size, "engine")
        return
    s.cyl("ProjectorRim", at(0.2), 2.4, 0.4, "accent", axis=axis, segments=8)
    s.cyl("ProjectorSocket", at(0.5), 1.7, 0.3, "dark", axis=axis, segments=8)
    decal(s, "ProjectorLens", at(0.67), (1.8, 1.8, 1.8), facing, "engine")


# ------------------------------------------------------------------- old parts
def digit(s, number, x, y, z):
    """A bay number on a front face.  Seen from the front +X is on the left."""
    bars = {"a": (0.0, 2.4, 2.4, 0.6), "g": (0.0, 0.0, 2.4, 0.6), "d": (0.0, -2.4, 2.4, 0.6),
            "f": (1.0, 1.2, 0.6, 2.4), "e": (1.0, -1.2, 0.6, 2.4),
            "b": (-1.0, 1.2, 0.6, 2.4), "c": (-1.0, -1.2, 0.6, 2.4)}
    for key in DIGITS[number]:
        dx, dy, w, h = bars[key]
        s.box("Digit", (x + dx, y + dy, z), (w, h, 0.2), "warn")


def deck(s, cx, yc, face, first_number):
    """Two level bays in a 104 x 16 x 40 block, mouths towards -Z."""
    mid = face + DECK_D / 2
    for side in (-1, 1):
        s.box("DeckSlab", (cx, yc + side * 6.25, mid), (DECK_W, 3.5, DECK_D), "second")
    s.box("DeckWall", (cx, yc, mid), (22.0, BAY_H, DECK_D), "hull")
    for side in (-1, 1):
        s.box("DeckWall", (cx + side * 46.5, yc, mid), (11.0, BAY_H, DECK_D), "hull")
        s.box("DeckBack", (cx + side * BAY_DX, yc, face + BAY_DEPTH + 3.0), (BAY_W, BAY_H, 6.0), "dark")
    # Numbers run from the left as seen from the front, that is from +X.
    for offset, x in enumerate((cx + BAY_DX, cx - BAY_DX)):
        for edge in (-1, 1):
            for i in range(10):
                s.box("Stripe", (x - 13.5 + i * 3.0, yc + edge * 5.0, face - 0.05), (3.0, 0.8, 0.2),
                      "warn" if i % 2 == 0 else "dark")
        if s.lod != "LOD2":
            for side in (-1, 1):
                for z in (8.0, 18.0, 28.0):
                    s.box("BayLamp", (x + side * 14.95, yc + 2.0, face + z), (0.1, 0.6, 3.0), "window")
            s.box("BayGuide", (x, yc - 4.45, face + 17.0), (0.5, 0.1, 32.0), "accent")
        if first_number + offset <= 8:
            digit(s, first_number + offset, cx + offset * -8.0 + 4.0, yc, face - 0.1)


def dock_arm(s, arm):
    sign, berth = arm_berth(arm)
    x0, x1, y, z = arm["x0"], arm["x1"], arm["y"], arm["z"]
    length, centre = abs(x1 - x0), (x0 + x1) / 2
    s.cyl("ArmTube", (centre, y, z), ARM_RADIUS, length, "hull", axis="X", segments=8)
    for i in range(int(length // 27) + 1):
        x = x0 + sign * (2.0 + i * 27.0)
        s.cyl("ArmRing", (x, y, z), ARM_RADIUS + 0.7, 1.8, "second", axis="X", segments=8)
        s.box("ArmLight", (x, y + 6.2, z), (0.9, 0.6, 0.9), "engine")
    if s.lod == "LOD0":
        for i in range(int((length - 8) // 3.3)):
            x = x0 + sign * (5.0 + i * 3.3)
            for side in (-1, 1):
                s.box("ArmWindow", (x, y + 0.9, z + side * (ARM_RADIUS - 0.4)), (1.4, 0.9, 0.12), "window")
    s.box("ArmHead", (x1 + sign * 4.0, y, z), (8.0, 11.0, 12.0), "hull")
    s.box("ArmHeadGlass", (x1 + sign * 4.0, y + 2.0, z), (8.3, 2.6, 12.3), "canopy")
    # Mounts of the clamps and the airlock; the moving parts are drawn by the game.
    for offset in (-66.0, 52.0):
        s.box("ClampMount", (berth + sign * offset, y, z + 5.0), (5.0, 7.0, 1.4), "dark")
    s.cyl("AirlockCollar", (berth + sign * 44.0, y - 2.0, z + 5.0), 3.2, 1.2, "accent", segments=8)


def container_slot(s, x, y, z, yaw, filled):
    turned = round(yaw / 90.0) % 2 == 1
    size = (lambda w, h, d: (d, h, w)) if turned else (lambda w, h, d: (w, h, d))
    s.box("RackPlate", (x, y - 5.6, z), size(13.0, 0.8, 25.0), "dark")
    for end in (-1, 1):
        dx, dz = (end * 10.0, 0.0) if turned else (0.0, end * 10.0)
        s.box("RackClamp", (x + dx, y - 4.4, z + dz), size(12.6, 2.0, 1.0), "accent")
    if filled:
        s.box("Container", (x, y + 1.15, z), size(11.6, 11.6, 24.0), filled)
        for end in (-1, 1):
            dx, dz = (end * 8.0, 0.0) if turned else (0.0, end * 8.0)
            s.box("ContainerRib", (x + dx, y + 1.15, z + dz), size(12.0, 12.0, 0.8), "dark")


# ------------------------------------------------------------------- assembly
def _objects(s):
    return set(s.collections[s.lod].objects)


def _cuts(triangle, low, high):
    """Whether a triangle reaches into the box (separating axis test)."""
    centre = [(a + b) / 2 for a, b in zip(low, high)]
    half = [(b - a) / 2 - 0.05 for a, b in zip(low, high)]
    if min(half) <= 0.0:
        return False
    v = [[p[i] - centre[i] for i in range(3)] for p in triangle]
    edges = [[v[(k + 1) % 3][i] - v[k][i] for i in range(3)] for k in range(3)]

    def cross(a, b):
        return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]

    axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1], cross(edges[0], edges[1])]
    axes += [cross(axis, edge) for axis in ([1, 0, 0], [0, 1, 0], [0, 0, 1]) for edge in edges]
    for axis in axes:
        if max(abs(a) for a in axis) < 1e-9:
            continue
        projected = [sum(p[i] * axis[i] for i in range(3)) for p in v]
        reach = sum(half[i] * abs(axis[i]) for i in range(3))
        if min(projected) >= reach or max(projected) <= -reach:
            return False
    return True


def _encloses(triangles, point):
    """Whether a closed mesh surrounds the point (ray parity)."""
    edges = {}
    for triangle in triangles:
        keys = [tuple(round(c, 3) for c in p) for p in triangle]
        for k in range(3):
            edge = frozenset((keys[k], keys[(k + 1) % 3]))
            edges[edge] = edges.get(edge, 0) + 1
    if any(count % 2 for count in edges.values()):
        return False
    ray, hits = (0.43231, 0.61213, 0.66229), 0
    for a, b, c in triangles:
        e1, e2 = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        p = (ray[1] * e2[2] - ray[2] * e2[1], ray[2] * e2[0] - ray[0] * e2[2], ray[0] * e2[1] - ray[1] * e2[0])
        det = sum(e1[i] * p[i] for i in range(3))
        if abs(det) < 1e-12:
            continue
        t = [point[i] - a[i] for i in range(3)]
        u = sum(t[i] * p[i] for i in range(3)) / det
        q = (t[1] * e1[2] - t[2] * e1[1], t[2] * e1[0] - t[0] * e1[2], t[0] * e1[1] - t[1] * e1[0])
        w = sum(ray[i] * q[i] for i in range(3)) / det
        if u >= 0.0 and w >= 0.0 and u + w <= 1.0 and sum(e2[i] * q[i] for i in range(3)) / det > 0.0:
            hits += 1
    return hits % 2 == 1


def _check(s, layout, exempt):
    """Fail the build if the model reaches into a keep-out."""
    import bpy
    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    boxes, problems = keep_outs(layout), []
    for obj in _objects(s) - exempt:
        if "GateMullion" in obj.name:
            continue  # between the two lanes, clear of every ship
        evaluated = obj.evaluated_get(depsgraph)
        mesh = evaluated.to_mesh()
        mesh.calc_loop_triangles()
        points = [tuple(obj.matrix_world @ vertex.co) for vertex in mesh.vertices]
        triangles = [tuple(points[i] for i in t.vertices) for t in mesh.loop_triangles]
        evaluated.to_mesh_clear()
        low = [min(p[i] for p in points) for i in range(3)]
        high = [max(p[i] for p in points) for i in range(3)]
        for box in boxes:
            if not overlaps(low, high, box):
                continue
            name, a, b = box
            if any(_cuts(t, a, b) for t in triangles) or _encloses(triangles, [(x + y) / 2 for x, y in zip(a, b)]):
                problems.append(f"{obj.name} {[round(v, 1) for v in low]}..{[round(v, 1) for v in high]} "
                                f"blocks {name} {a}..{b}")
    if problems:
        raise SystemExit("station layout check failed:\n" + "\n".join(sorted(problems)[:30]))


def _warp(objects, place):
    """Move the mesh vertices of the body from design to final coordinates."""
    seen = set()
    for obj in objects:
        if obj.data.users > 1:
            obj.data = obj.data.copy()
        if obj.data.name in seen:
            continue
        seen.add(obj.data.name)
        matrix = obj.matrix_world
        inverse = matrix.inverted()
        for vertex in obj.data.vertices:
            vertex.co = inverse @ type(vertex.co)(place(tuple(matrix @ vertex.co)))
        obj.data.update()


def assemble(s, design, body):
    """`design` is the module's LAYOUT; everything built here uses `fatten` of
    it, the body is modelled in design coordinates and then moved."""
    layout = fatten(design)
    if layout.get("legacy"):
        body(s)  # models and collision boxes are all the module's own
        return
    problems = validate(layout)
    if problems:
        raise SystemExit("station layout is invalid:\n" + "\n".join(problems))
    before = _objects(s)
    for index, (cx, yc, face) in enumerate(layout.get("decks", [])):
        deck(s, cx, yc, face, 1 + index * 2)
    exempt = _objects(s) - before  # their stripes are older than the keep-outs
    for arm in layout.get("arms", []):
        dock_arm(s, arm)
    if "gate" in layout:
        gates(s, layout)
    for data in layout.get("quays", []):
        quay(s, data)
    if "terminal" in layout:
        terminal(s, layout["terminal"])
    for turret in layout.get("turrets", []):
        turret_socket(s, *turret)
    for index, (x, y, z, yaw) in enumerate(layout.get("containers", [])):
        container_slot(s, x, y, z, yaw, (None, "accent", "ore")[index % 3])
    for item in layout.get("projectors", []):
        projector(s, *item)
    fixtures = _objects(s)
    body(s)
    if "gate" in design and not design.get("final"):
        import bpy
        bpy.context.view_layer.update()
        _warp(_objects(s) - fixtures, point_map(design))
    if s.lod == "LOD0":
        _check(s, layout, exempt)
    s.collision([(tuple((lo + hi) / 2 for lo, hi in zip(a, b)), tuple(hi - lo for lo, hi in zip(a, b)))
                 for a, b in hull_boxes(layout)])
