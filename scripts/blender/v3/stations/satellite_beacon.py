"""Gate-Bake (docs/station-design.md §9): a slim 8 x 16 buoy with a lantern at
the top and at the bottom, four marker vanes around its core.  It marks the
approach lane of a jumpgate: no turrets, no docking, no cargo."""
from stations import common

ACCENT = "#E0662B"

LAYOUT = {
    "decks": [],
    "arms": [],
    "turrets": [],
    "containers": [],
    "projectors": [],
    "hull": [
        ((-2.2, -8.0, -2.2), (2.2, 8.0, 2.2)),
        ((-4.0, -1.7, -0.4), (4.0, 1.7, 0.4)),
        ((-0.4, -1.7, -4.0), (0.4, 1.7, 4.0)),
    ],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Core drum with the radio electronics.
    s.cyl("Core", (0.0, 0.0, 0.0), 1.9, 4.0, "hull", axis="Y", segments=8)
    s.cyl("CoreBand", (0.0, 0.0, 0.0), 2.05, 1.2, "accent", axis="Y", segments=8)
    for up in (-1, 1):
        s.cyl("Collar", (0.0, up * 2.0, 0.0), 2.2, 0.5, "second", axis="Y", segments=8)
        s.cyl("Mast", (0.0, up * 3.55, 0.0), 0.6, 2.9, "second", axis="Y", segments=8)
        lantern(s, up)

    # Four marker vanes, striped so that the lane reads from any side.
    for axis in ("X", "Z"):
        for side in (-1, 1):
            vane(s, axis, side)

    if detail:
        # Service boxes between the vanes.
        for x in (-1, 1):
            for z in (-1, 1):
                s.box("Pack", (x * 1.35, -1.15, z * 1.35), (0.7, 1.1, 0.7), "dark")
                s.box("PackLamp", (x * 1.35, 1.2, z * 1.35), (0.3, 0.3, 0.3), "engine")


def lantern(s, up):
    """Glowing drum between two plates, reaching from |y| 4.6 to 8."""
    fine = s.lod != "LOD2"
    s.cyl("LampBase", (0.0, up * 4.9, 0.0), 2.1, 0.6, "dark", axis="Y", segments=8)
    s.cyl("Lamp", (0.0, up * 6.05, 0.0), 1.65, 1.9, "window", axis="Y", segments=8)
    # The cap narrows away from the lamp.
    low, high = (2.1, 0.8) if up > 0 else (0.8, 2.1)
    s.cyl("LampCap", (0.0, up * 7.25, 0.0), low, 0.7, "accent", axis="Y", segments=8, radius_top=high)
    s.cyl("Spike", (0.0, up * 7.76, 0.0), 0.18, 0.48, "second", axis="Y", segments=6)
    if not fine:
        return
    for x in (-1, 1):
        for z in (-1, 1):
            s.box("Cage", (x * 1.25, up * 6.05, z * 1.25), (0.26, 1.9, 0.26), "dark")
            s.between("Strut", (x * 1.2, up * 2.1, z * 1.2), (x * 1.05, up * 4.75, z * 1.05), 0.14, "second")
    s.cyl("LampRib", (0.0, up * 6.05, 0.0), 1.82, 0.18, "dark", axis="Y", segments=8)


def vane(s, axis, side):
    """A panel from radius 2.3 to 3.75 with a position light at its tip."""
    def at(r, y):
        return (side * r, y, 0.0) if axis == "X" else (0.0, y, side * r)

    def size(radial, height, thick):
        return (radial, height, thick) if axis == "X" else (thick, height, radial)

    s.box("VaneArm", at(2.2, 0.0), size(0.9, 0.45, 0.45), "second")
    s.box("Vane", at(3.05, 0.0), size(1.4, 3.0, 0.22), "warn")
    s.box("TipLight", at(3.86, 0.0), size(0.28, 0.6, 0.38), "engine")
    if s.lod == "LOD2":
        return
    for y in (-0.8, 0.8):
        s.box("VaneStripe", at(3.05, y), size(1.44, 0.55, 0.28), "dark")
    for y in (-1.6, 1.6):
        s.box("VaneEdge", at(3.05, y), size(1.5, 0.24, 0.34), "second")
