"""Bastion (docs/station-design.md §8): unmanned weapon platform for jumpgates
and trade routes.

An armoured core with a sensor eye carries two short booms, each ending in an
armoured pod with a medium turret; small turrets sit on top and underneath.  One
open cargo rack lies on each boom, and the tractor projector on the core's back
looks up to take containers in from above.
"""
from stations import common

ACCENT = "#3A5A8C"

POD_X = 38.5

LAYOUT = {
    "turrets": [("S", 0.0, 11.3, -7.0), ("S", 0.0, -11.3, -5.0),
                ("M", POD_X, 10.2, 0.0), ("M", -POD_X, 10.2, 0.0)],
    "containers": [(22.5, 3.8, 3.0, 0.0), (-22.5, 3.8, 3.0, 0.0)],
    "projectors": [(0.0, 12.2, 8.0, (0.0, 1.0, 0.0))],
    "hull": [((-14.0, -12.0, -24.0), (14.0, 12.0, 18.0)),
             ((14.0, -6.0, -9.0), (31.5, 10.8, 16.0)),
             ((-31.5, -6.0, -9.0), (-14.0, 10.8, 16.0)),
             ((31.5, -7.0, -14.0), (45.5, 10.0, 11.0)),
             ((-45.5, -7.0, -14.0), (-31.5, 10.0, 11.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    _core(s)
    _sensor_eye(s)
    for side in (-1.0, 1.0):
        _boom(s, side)
        _pod(s, side)
    _stern(s)


def _warn_stripes(s, x, y, z, width, height, count):
    """Alternating blocks on a face looking along Z, centred on x."""
    if s.lod == "LOD2":
        s.box("StripeBar", (x, y, z), (width, height, 0.3), "warn")
        return
    step = width / count
    for i in range(count):
        s.box("Stripe", (x - width / 2 + (i + 0.5) * step, y, z), (step, height, 0.3),
              "warn" if i % 2 == 0 else "dark")


def _core(s):
    fine = s.lod != "LOD2"
    s.loft("Core", [(-23.0, 6.5, -5.5, 5.5, 2.0), (-14.0, 14.0, -11.0, 11.0, 4.5),
                    (10.0, 14.0, -11.0, 11.0, 4.5), (18.0, 10.0, -8.0, 8.0, 3.0)], "hull")
    # Accent armour belt standing proud of both flanks, plus applique plates.
    for side in (-1, 1):
        s.box("Belt", (side * 13.9, 3.0, -2.0), (1.2, 6.0, 25.0), "accent")
        s.box("Skirt", (side * 13.6, -7.0, -2.0), (1.4, 2.4, 22.0), "dark")
        s.box("Brow", (side * 5.4, 11.3, -2.0), (2.6, 1.0, 22.0), "accent")
        if fine:
            for z in (-10.0, -2.0, 6.0):
                s.box("ArmourPlate", (side * 14.55, 3.0, z), (0.3, 4.6, 6.4), "second")
    # Projector pedestal and the gun deck under the lower turret.
    s.box("ProjectorBase", (0.0, 11.4, 8.0), (7.4, 1.6, 7.4), "second")
    s.box("Keel", (0.0, -10.8, 6.0), (9.0, 1.4, 16.0), "second")
    # Tractor emitter: a lit lens between four prongs that lean outwards.
    s.box("BeamLens", (0.0, 13.0, 8.0), (1.6, 0.5, 1.6), "engine")
    for dx in (-1, 1):
        for dz in (-1, 1):
            s.between("BeamProng", (dx * 3.0, 11.8, 8.0 + dz * 3.0), (dx * 4.4, 16.0, 8.0 + dz * 4.4), 0.55, "warn")
            if fine:
                s.box("ProngTip", (dx * 4.4, 16.2, 8.0 + dz * 4.4), (1.1, 1.1, 1.1), "engine")
    if s.lod == "LOD0":
        for side in (-1, 1):
            for z in (-12.0, -6.0, 0.0, 6.0, 12.0):
                s.box("Bolt", (side * 14.6, 5.4, z), (0.3, 0.6, 0.6), "dark")
            s.box("ServiceHatch", (side * 8.0, 10.95, 5.0), (3.2, 0.5, 4.4), "dark")
            s.box("Vent", (side * 8.0, 10.95, -9.0), (3.6, 0.5, 3.0), "dark")


def _sensor_eye(s):
    s.cyl("EyeHousing", (0.0, 0.0, -23.4), 5.0, 2.4, "second", axis="Z", segments=8)
    s.cyl("EyeRing", (0.0, 0.0, -24.5), 3.8, 0.8, "accent", axis="Z", segments=12)
    s.cyl("EyeLens", (0.0, 0.0, -25.0), 2.8, 0.6, "canopy", axis="Z", segments=12)
    s.cyl("EyePupil", (0.0, 0.0, -25.4), 1.0, 0.4, "engine", axis="Z", segments=8)
    # Armoured lids above and below the eye.
    s.box("EyeLid", (0.0, 5.6, -22.4), (11.0, 1.6, 4.4), "hull")
    s.box("EyeChin", (0.0, -5.6, -22.4), (11.0, 1.6, 4.4), "hull")
    _warn_stripes(s, 0.0, 5.6, -24.65, 10.0, 1.0, 8)
    if s.lod == "LOD0":
        for side in (-1, 1):
            s.box("RangeFinder", (side * 6.6, 0.0, -21.8), (1.8, 1.8, 2.6), "dark")
            s.box("RangeGlass", (side * 6.6, 0.0, -23.2), (1.0, 1.0, 0.3), "engine")


def _boom(s, side):
    fine = s.lod != "LOD2"
    # Flat spar carrying the cargo rack.
    s.box("Spar", (side * 22.5, -3.95, 3.0), (20.0, 3.7, 23.0), "second")
    s.box("SparFront", (side * 22.5, -3.6, -9.6), (20.0, 4.8, 2.6), "hull")
    _warn_stripes(s, side * 22.5, -3.6, -10.98, 17.0, 2.0, 8)
    s.box("SparRear", (side * 22.5, -3.95, 15.2), (20.0, 2.4, 1.8), "accent")
    s.between("Brace", (side * 11.0, -10.0, 4.0), (side * 34.0, -5.5, 4.0), 1.4, "dark")
    if fine:
        s.between("FrontBrace", (side * 9.0, -2.0, -18.0), (side * 33.0, -3.6, -10.0), 1.1, "second")
        s.between("Conduit", (side * 13.0, -6.2, 11.0), (side * 33.0, -6.2, 8.0), 0.7, "accent")
    if s.lod == "LOD0":
        for x in (17.0, 22.5, 28.0):
            s.box("SparRib", (side * x, -6.1, 3.0), (1.0, 0.8, 22.0), "dark")
        s.box("RackLamp", (side * 30.6, -1.9, -8.0), (0.8, 0.6, 0.8), "engine")


def _pod(s, side):
    fine = s.lod != "LOD2"
    x = side * POD_X
    s.loft("Pod", [(-13.0, 4.5, -3.0, 5.0, 1.5, x), (-7.0, 7.0, -7.0, 10.0, 2.5, x),
                   (7.0, 7.0, -7.0, 10.0, 2.5, x), (11.0, 5.0, -4.0, 7.0, 1.5, x)], "hull")
    # Outer shield slab, thicker than the pod is long at its middle.
    s.box("Shield", (side * 45.6, 1.5, -1.0), (1.6, 10.0, 17.0), "accent")
    s.box("ShieldCap", (side * 45.7, 1.5, -1.0), (1.8, 2.0, 13.0), "second")
    s.box("Magazine", (x, -7.6, 0.0), (8.0, 1.8, 11.0), "dark")
    s.box("PodNose", (x, 1.0, -13.2), (7.0, 4.6, 0.8), "dark")
    _warn_stripes(s, x, 1.0, -13.75, 6.4, 1.6, 4)
    s.box("PodLight", (side * 46.6, 1.5, -1.0), (0.3, 0.8, 4.0), "engine")
    if fine:
        s.box("PodBand", (x, -1.0, 7.6), (14.3, 2.0, 1.4), "accent")
        s.box("PodVent", (x, 1.5, 11.1), (6.0, 5.0, 0.4), "dark")
    if s.lod == "LOD0":
        for y in (0.0, 1.5, 3.0):
            s.box("PodSlat", (x, y, 11.4), (6.4, 0.4, 0.3), "second")
        for z in (-7.0, -1.0, 5.0):
            s.box("ShieldBolt", (side * 46.5, 5.4, z), (0.3, 0.7, 0.7), "dark")


def _stern(s):
    """Reactor radiators, exhausts and the antennas of the remote control."""
    fine = s.lod != "LOD2"
    s.box("SternPlate", (0.0, 0.0, 18.2), (15.0, 11.0, 0.8), "second")
    for y in (-3.0, 0.0, 3.0):
        s.box("ReactorSlot", (0.0, y, 18.7), (11.0, 1.2, 0.3), "engine")
    for side in (-1, 1):
        s.box("Radiator", (side * 8.6, 0.0, 19.5), (1.0, 14.0, 8.0), "dark")
        if fine:
            for z in (17.5, 20.0, 22.5):
                s.box("RadiatorFin", (side * 8.6, 0.0, z), (1.6, 13.0, 0.6), "second")
    s.between("Mast", (-5.0, 7.0, 15.0), (-5.0, 18.0, 17.0), 0.45, "dark")
    s.box("MastLight", (-5.0, 18.3, 17.05), (1.1, 1.1, 1.1), "warn")
    if fine:
        s.between("Whip", (5.0, 7.0, 15.0), (7.0, 15.5, 18.0), 0.3, "dark")
        s.cyl("Dish", (5.0, 10.4, 16.0), 2.2, 0.7, "hull", axis="Z", segments=8, radius_top=1.0)
