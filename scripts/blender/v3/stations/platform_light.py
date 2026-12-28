"""Wachboje (docs/station-design.md §8): a small armoured core with a sensor
eye towards -Z, two solar wings, one S turret above and one below, and a tail
tray for one container, watched by the tractor projector on the aft hood."""
from stations import common

ACCENT = "#3A5A8C"

SLOT_Z = 22.0

LAYOUT = {
    "turrets": [("S", 0.0, 6.2, -1.0), ("S", 0.0, -6.2, -1.0)],
    "containers": [(0.0, -1.0, SLOT_Z, 0.0)],
    "projectors": [(0.0, 8.0, 8.0, (0, 0, 1))],
    "hull": [((-6.0, -6.0, -11.0), (6.0, 6.0, 7.0)),
             ((-16.5, -1.0, -8.0), (-6.0, 1.0, 6.0)),
             ((6.0, -1.0, -8.0), (16.5, 1.0, 6.0)),
             ((-6.5, -8.0, 7.0), (6.5, -5.8, 35.0))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Core: chamfered hull, flat on top and below for the turret sockets.
    s.loft("Core", [(-8.0, 3.8, -4.0, 4.0, 1.5), (-5.0, 6.0, -6.0, 6.0, 2.0),
                    (4.0, 6.0, -6.0, 6.0, 2.0), (7.0, 4.6, -4.8, 4.8, 1.6)])
    for side in (-1, 1):
        s.box("Armour", (side * 6.0, 0.0, -0.5), (0.8, 5.0, 8.0), "accent")
        if fine:
            s.box("ArmourSlit", (side * 6.45, 0.6, -0.5), (0.2, 0.5, 5.0), "window")

    # Sensor eye.
    s.cyl("EyeHousing", (0.0, 0.0, -8.9), 3.7, 2.2, "second", segments=10)
    s.cyl("EyeHood", (0.0, 0.0, -10.2), 3.2, 0.9, "accent", segments=10)
    s.cyl("EyeSocket", (0.0, 0.0, -10.75), 2.5, 0.3, "dark", segments=10)
    s.cyl("EyeLens", (0.0, 0.0, -11.0), 1.6, 0.4, "engine", segments=10)

    # Solar wings on a spar.
    for side in (-1, 1):
        s.cyl("WingSpar", (side * 7.6, 0.0, -1.0), 0.8, 3.8, "dark", axis="X", segments=6)
        s.box("WingFrame", (side * 12.75, 0.0, -1.0), (6.9, 0.5, 14.0), "second")
        if fine:
            for z in (-5.5, -1.0, 3.5):
                s.box("Cell", (side * 12.75, 0.0, z), (6.0, 0.8, 3.9), "canopy")
        else:
            s.box("Cell", (side * 12.75, 0.0, -1.0), (6.0, 0.8, 12.8), "canopy")
        s.box("WingTip", (side * 16.4, 0.0, -1.0), (0.8, 1.2, 14.4), "accent")
        s.box("TipLamp", (side * 16.4, 0.0, -8.4), (0.9, 0.9, 0.6), "warn")
        if detail:
            s.between("Whip", (side * 16.4, 0.3, 4.0), (side * 16.4, 4.6, 6.4), 0.16)
            s.between("WingBrace", (side * 5.8, -2.6, 2.6), (side * 10.0, -0.2, 4.4), 0.3)

    # Aft hood carrying the projector above the container.
    s.box("Hood", (0.0, 7.5, 5.6), (5.8, 5.4, 4.6), "second")
    s.box("HoodBand", (0.0, 10.3, 5.6), (6.0, 0.4, 3.0), "accent")

    # Tail tray: neck below the core, keel under the rack plate, end lip.
    s.box("Neck", (0.0, -5.6, 7.0), (5.0, 3.6, 5.0), "hull")
    s.box("TrayKeel", (0.0, -7.3, 21.5), (4.0, 1.0, 26.0), "second")
    for side in (-1, 1):
        s.box("TrayRail", (side * 6.6, -6.2, 21.9), (0.6, 1.0, 25.6), "accent")
    s.box("TrayLip", (0.0, -6.0, 34.7), (13.4, 1.8, 0.8), "dark")
    for i in range(6):
        s.box("LipStripe", (-5.5 + i * 2.2, -6.0, 35.15), (2.2, 1.0, 0.2), "warn" if i % 2 == 0 else "dark")
    if fine:
        for side in (-1, 1):
            s.between("TrayStrut", (side * 2.4, -5.2, 5.0), (side * 5.6, -7.0, 15.0), 0.55, "dark")
            s.box("TrayLamp", (side * 5.9, -5.9, 34.0), (0.8, 0.7, 0.8), "engine")
    if detail:
        for side in (-1, 1):
            for z in (-3.2, 2.2):
                s.box("Vent", (side * 3.2, 6.0, z), (0.7, 0.4, 2.0), "dark")
        s.cyl("Thruster", (0.0, -1.0, 7.3), 1.6, 0.8, "dark", segments=8)
        s.cyl("ThrusterGlow", (0.0, -1.0, 7.75), 0.9, 0.2, "engine", segments=8)
