"""Gate-Bake (docs/station-design.md §9): a slim 8 x 16 buoy with a lantern at
the top and at the bottom, four marker vanes around its core.  It marks the
approach lane of a jumpgate: no turrets, no docking, no cargo.  Two compact
tractor emitters sit on the lamp bases, upper right and lower left."""
import math

from stations import common

ACCENT = "#E0662B"

EMITTERS = [(2.3, 4.9, 0.0, (1.0, 0.0, 0.0)), (-2.3, -4.9, 0.0, (-1.0, 0.0, 0.0))]

LAYOUT = {
    "bays": 0,
    "projectors": EMITTERS,
    "hull": [
        ((-2.2, -2.25, -2.2), (2.2, 2.25, 2.2)),  # core and collars
        ((-1.35, 2.25, -1.35), (1.35, 4.6, 1.35)),  # masts and struts
        ((-1.35, -4.6, -1.35), (1.35, -2.25, 1.35)),
        ((-2.1, 4.6, -2.1), (2.1, 7.6, 2.1)),  # lanterns
        ((-2.1, -7.6, -2.1), (2.1, -4.6, 2.1)),
        ((-0.2, 7.6, -0.2), (0.2, 8.0, 0.2)),  # spikes
        ((-0.2, -8.0, -0.2), (0.2, -7.6, 0.2)),
        ((-4.0, -1.75, -0.2), (4.0, 1.75, 0.2)),  # vanes
        ((-0.2, -1.75, -4.0), (0.2, 1.75, 4.0)),
    ],
}

# Outline (radius, height) of a vane, its outer corners cut off.
VANE = [(2.35, -1.5), (3.35, -1.5), (3.75, -1.1), (3.75, 1.1), (3.35, 1.5), (2.35, 1.5)]


def build(s):
    # The shared projector socket (radius 2.4) would be wider than a lantern,
    # so the body models its own small ones at the same places.
    common.assemble(s, dict(LAYOUT, projectors=[]), body)


def body(s):
    if s.lod == "LOD2":
        far(s)
    else:
        near(s)
    # Four marker vanes, striped so that the lane reads from any side.
    for axis in ("X", "Z"):
        for side in (-1, 1):
            vane(s, axis, side)
    for item in EMITTERS:
        emitter(s, *item)


def near(s):
    detail = s.lod == "LOD0"

    # Core drum with the radio electronics, shoulders running into the masts.
    s.cyl("Core", (0.0, 0.0, 0.0), 1.9, 4.0, "hull", axis="Y", segments=8)
    s.cyl("CoreBand", (0.0, 0.0, 0.0), 2.05, 1.2, "accent", axis="Y", segments=8)
    for up in (-1, 1):
        s.cyl("Collar", (0.0, up * 2.0, 0.0), 2.2, 0.5, "second", axis="Y", segments=8)
        s.cyl("Mast", (0.0, up * 3.55, 0.0), 0.6, 2.9, "second", axis="Y", segments=8)
        lantern(s, up)
        for x in (-1, 1):
            for z in (-1, 1):
                s.between("Strut", (x * 1.2, up * 2.1, z * 1.2), (x * 1.05, up * 4.75, z * 1.05), 0.14, "second")

    if not detail:
        return
    for up in (-1, 1):
        wide, narrow = (1.35, 0.65) if up > 0 else (0.65, 1.35)
        s.cyl("Shoulder", (0.0, up * 2.5, 0.0), wide, 0.5, "dark", axis="Y", segments=8, radius_top=narrow)
        s.cyl("Neck", (0.0, up * 4.35, 0.0), narrow, 0.5, "dark", axis="Y", segments=8, radius_top=wide)
    # Service packs between the vanes.
    for x in (-1, 1):
        for z in (-1, 1):
            s.box("Pack", (x * 1.35, -1.15, z * 1.35), (0.7, 1.1, 0.7), "dark")
            s.box("PackLamp", (x * 1.35, 1.2, z * 1.35), (0.3, 0.3, 0.3), "engine")
    # One narrow band of light slits above the accent belt.
    for face in range(8):
        slit(s, math.radians(22.5 + 45.0 * face), 1.9, 1.15)


def slit(s, angle, radius, y):
    """A light slit on the face of an eight-sided drum whose normal is `angle`."""
    out = radius * math.cos(math.radians(22.5)) + 0.02
    nx, nz = math.cos(angle), math.sin(angle)

    def at(along, height):
        return (nx * out - nz * along, y + height, nz * out + nx * along)

    s.quad("Slit", [at(-0.45, -0.09), at(-0.45, 0.09), at(0.45, 0.09), at(0.45, -0.09)], "window")


def lantern(s, up):
    """Glowing drum between two plates, reaching from |y| 4.6 to 8."""
    s.cyl("LampBase", (0.0, up * 4.9, 0.0), 2.1, 0.6, "dark", axis="Y", segments=8)
    s.cyl("Lamp", (0.0, up * 6.05, 0.0), 1.65, 1.9, "window", axis="Y", segments=8)
    # The cap narrows away from the lamp.
    low, high = (2.1, 0.8) if up > 0 else (0.8, 2.1)
    s.cyl("LampCap", (0.0, up * 7.25, 0.0), low, 0.7, "accent", axis="Y", segments=8, radius_top=high)
    s.box("Spike", (0.0, up * 7.76, 0.0), (0.26, 0.48, 0.26), "second")
    if s.lod != "LOD0":
        return
    for x in (-1, 1):
        for z in (-1, 1):
            s.box("Cage", (x * 1.25, up * 6.05, z * 1.25), (0.26, 1.9, 0.26), "dark")
    s.cyl("LampRib", (0.0, up * 6.05, 0.0), 1.82, 0.18, "dark", axis="Y", segments=8)


def far(s):
    """Silhouette and colours only: core, mast, two lanterns."""
    s.cyl("Core", (0.0, 0.0, 0.0), 2.05, 4.5, "hull", axis="Y", segments=8)
    s.cyl("CoreBand", (0.0, 0.0, 0.0), 2.15, 1.2, "accent", axis="Y", segments=8)
    s.box("Mast", (0.0, 0.0, 0.0), (1.6, 9.2, 1.6), "second")
    for up in (-1, 1):
        s.cyl("LampBase", (0.0, up * 4.9, 0.0), 2.1, 0.6, "dark", axis="Y", segments=8)  # holds an emitter lens
        s.cyl("Lamp", (0.0, up * 6.05, 0.0), 1.65, 1.9, "window", axis="Y", segments=8)
        low, high = (2.1, 0.8) if up > 0 else (0.8, 2.1)
        s.cyl("LampCap", (0.0, up * 7.3, 0.0), low, 0.8, "accent", axis="Y", segments=8, radius_top=high)


def vane(s, axis, side):
    """A panel from radius 2.3 to 3.75 with a position light at its tip."""
    def at(r, y, t=0.0):
        return (side * r, y, t) if axis == "X" else (t, y, side * r)

    def size(radial, height, thick):
        return (radial, height, thick) if axis == "X" else (thick, height, radial)

    count = len(VANE)
    vertices = [at(r, y, t) for t in (0.11, -0.11) for r, y in VANE]
    faces = [tuple(range(count)), tuple(range(2 * count - 1, count - 1, -1))]
    for i in range(count):
        j = (i + 1) % count
        faces.append((count + i, count + j, j, i))
    # Mapping (radius, height, thickness) to the axis mirrors half of the vanes.
    if (side < 0) == (axis == "X"):
        faces = [face[::-1] for face in faces]
    s.mesh("Vane", vertices, faces, "warn")
    if s.lod == "LOD2":
        common.decal(s, "TipLight", at(3.77, 0.0), size(0.0, 0.9, 0.3),
                     (side, 0, 0) if axis == "X" else (0, 0, side), "engine")
        return
    s.box("VaneArm", at(2.2, 0.0), size(0.9, 0.45, 0.45), "second")
    s.box("TipLight", at(3.86, 0.0), size(0.28, 0.6, 0.38), "engine")
    for y in (-0.8, 0.8):
        s.box("VaneStripe", at(3.05, y), size(1.44, 0.55, 0.28), "dark")
    if s.lod != "LOD0":
        return
    for y in (-1.6, 1.6):
        s.box("VaneEdge", at(2.85, y), size(1.1, 0.24, 0.34), "second")


def emitter(s, x, y, z, facing):
    """A compact tractor emitter on a lamp base, facing +X or -X."""
    side = facing[0]
    if s.lod != "LOD2":
        s.box("EmitterMount", (x - side * 0.35, y, z), (0.5, 0.9, 1.2), "dark")
        s.box("EmitterRim", (x - side * 0.08, y, z), (0.12, 1.1, 1.4), "accent")
    common.decal(s, "EmitterLens", (x + side * 0.02, y, z), (0.0, 0.7, 0.9), facing, "engine")
