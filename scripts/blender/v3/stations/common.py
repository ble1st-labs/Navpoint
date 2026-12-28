"""Shared parts of the stations (docs/station-design.md).

A station module `stations/<key>.py` holds `ACCENT`, a pure-data `LAYOUT` and
`build(s)`, which calls `assemble(s, LAYOUT, body)`.  `body(s)` models only what
makes the station special; bays, arms, turret sockets, container racks,
projectors and collision boxes come from here, so that the game can dock at them.
This module must stay importable without Blender (the layout is exported to Rust).

Coordinates are +Y up, -Z forward (the bay side), +X right.

LAYOUT keys:
  decks       [(cx, yc, face_z)]  two level bays at cx +- 26, opening 30 x 9,
                                  depth 34, the deck is 104 x 16 x 40
  arms        [{"x0", "x1", "y", "z"}]  dock arm along X from x0 (core) to x1
                                  (tip); |x1 - x0| >= 165, a liner arm >= 210
  turrets     [("S"|"M"|"L", x, y, z)]  y >= 0 faces up, y < 0 faces down
  containers  [(x, y, z, yaw_degrees)]  centre of a visible cargo slot,
                                  container 11.6 x 12.3 x 24 (long axis Z)
  projectors  [(x, y, z, (fx, fy, fz))]  tractor projector, facing an axis
  hull        [((minx, miny, minz), (maxx, maxy, maxz))]  collision boxes of
                                  the body; decks and arms are added here
"""
import math

BAY_DX, BAY_W, BAY_H, BAY_DEPTH = 26.0, 30.0, 9.0, 34.0
DECK_W, DECK_H, DECK_D = 104.0, 16.0, 40.0
ARM_RADIUS, SHIP_OFFSET, ARM_REACH = 5.5, 36.0, 96.0
TURRET_RADIUS = {"S": 3.0, "M": 4.5, "L": 7.0}
# Segments of a seven-segment digit: a top, b c right, d bottom, e f left, g mid.
DIGITS = {1: "bc", 2: "abged", 3: "abgcd", 4: "fgbc", 5: "afgcd", 6: "afgedc", 7: "abc", 8: "abcdefg"}


def arm_berth(arm):
    """(sign, x of a docked Holk's centre) of an arm."""
    sign = 1.0 if arm["x1"] > arm["x0"] else -1.0
    return sign, arm["x0"] + sign * ARM_REACH


def keep_outs(layout):
    """Volumes that must stay empty: bay corridors and the berths at the arms."""
    boxes = []
    for cx, yc, face in layout.get("decks", []):
        for x in (cx - BAY_DX, cx + BAY_DX):
            boxes.append(("bay", (x - 14.8, yc - 4.3, face - 70.0), (x + 14.8, yc + 4.3, face + BAY_DEPTH - 0.5)))
    for arm in layout.get("arms", []):
        _, x = arm_berth(arm)
        boxes.append(("arm berth", (x - 90.0, arm["y"] - 16.0, arm["z"] + 7.0),
                      (x + 90.0, arm["y"] + 16.0, arm["z"] + 130.0)))
    return boxes


def overlaps(low, high, box):
    _, a, b = box
    return all(low[i] < b[i] - 0.05 and high[i] > a[i] + 0.05 for i in range(3))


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


def turret_socket(s, size, x, y, z):
    radius, up = TURRET_RADIUS[size], 1.0 if y >= 0 else -1.0
    s.cyl("TurretPad", (x, y, z), radius * 1.35, 0.6, "second", axis="Y", segments=8)
    s.cyl("TurretRing", (x, y + up * 0.5, z), radius, 0.6, "accent", axis="Y", segments=8)
    s.cyl("TurretBore", (x, y + up * 0.85, z), radius * 0.7, 0.3, "dark", axis="Y", segments=8)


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


def projector(s, x, y, z, facing):
    axis = "XYZ"[[abs(v) for v in facing].index(1)]
    at = lambda lift: tuple(p + f * lift for p, f in zip((x, y, z), facing))
    s.cyl("ProjectorRim", at(0.2), 2.4, 0.4, "accent", axis=axis, segments=8)
    s.cyl("ProjectorSocket", at(0.5), 1.7, 0.3, "dark", axis=axis, segments=8)


def _objects(s):
    return set(s.collections[s.lod].objects)


def _check(s, layout, exempt):
    """Fail the build if anything blocks a bay corridor or an arm berth."""
    import bpy
    from mathutils import Vector
    bpy.context.view_layer.update()
    boxes, problems = keep_outs(layout), []
    for obj in _objects(s) - exempt:
        points = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
        low = [min(p[i] for p in points) for i in range(3)]
        high = [max(p[i] for p in points) for i in range(3)]
        for box in boxes:
            if overlaps(low, high, box):
                problems.append(f"{obj.name} {[round(v, 1) for v in low]}..{[round(v, 1) for v in high]} "
                                f"blocks {box[0]} {box[1]}..{box[2]}")
    for arm in layout.get("arms", []):
        if abs(arm["x1"] - arm["x0"]) < 165.0:
            problems.append(f"arm shorter than 165: {arm}")
    if problems:
        raise SystemExit("station layout check failed:\n" + "\n".join(sorted(problems)[:30]))


def assemble(s, layout, body):
    before = _objects(s)
    for index, (cx, yc, face) in enumerate(layout.get("decks", [])):
        deck(s, cx, yc, face, 1 + index * 2)
    exempt = _objects(s) - before
    for arm in layout.get("arms", []):
        dock_arm(s, arm)
    for turret in layout.get("turrets", []):
        turret_socket(s, *turret)
    for index, (x, y, z, yaw) in enumerate(layout.get("containers", [])):
        container_slot(s, x, y, z, yaw, (None, "accent", "ore")[index % 3])
    for item in layout.get("projectors", []):
        projector(s, *item)
    body(s)
    if s.lod == "LOD0":
        _check(s, layout, exempt)
    boxes = list(layout.get("hull", []))
    boxes += [((cx - 52.0, yc - 8.0, face), (cx + 52.0, yc + 8.0, face + DECK_D))
              for cx, yc, face in layout.get("decks", [])]
    boxes += [((min(a["x0"], a["x1"]), a["y"] - 6.0, a["z"] - 6.0), (max(a["x0"], a["x1"]), a["y"] + 6.0, a["z"] + 6.0))
              for a in layout.get("arms", [])]
    s.collision([(tuple((lo + hi) / 2 for lo, hi in zip(a, b)), tuple(hi - lo for lo, hi in zip(a, b)))
                 for a, b in boxes])
