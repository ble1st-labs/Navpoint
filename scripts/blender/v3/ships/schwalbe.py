"""Schwalbe (31 u): shuttle with a roomy cabin, sickle wings, two slim engines
and a forked tail.  The cockpit canopy is the escape capsule for
seven; container and turret sit behind it."""
from __future__ import annotations

ASSET_ID = "ship.concept.32.zubringer"
NAME = "Schwalbe"
GROUP = "fleet_v3"
ACCENT = "#D4A93A"
CLASS = "S"

BELLY, DECK = -2.2, 3.0
BERTH = (0.0, -0.6, 5.6)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.0, -0.5), "size": 1.2},
    ],
    "decoys": [
        {"at": (12.4, -0.03, 8.5), "out": (0, 1, 0), "size": 0.7},
        {"at": (-12.4, -0.03, 8.5), "out": (0, 1, 0), "size": 0.7},
    ],
    "turrets": [(0.0, DECK, 3.6)],
    "projectors": [
        {"at": (0.0, BELLY, -4.0), "facing": (0, -1, 0), "radius": 0.55},
        {"at": (-4.0, -0.45, -6.3), "facing": (-1, 0, 0), "radius": 0.4},
        {"at": (4.0, -0.45, -6.3), "facing": (1, 0, 0), "radius": 0.4},
        {"at": (0.0, 0.4, 12.5), "facing": (0, 0, 1), "radius": 0.5},
        {"at": (0.0, DECK, 7.0), "facing": (0, 1, 0), "radius": 0.5},
        {"at": (0.0, -0.3, -14.5), "facing": (0, 0, -1), "radius": 0.3},
    ],
    "gear": [(0.0, -2.15, -9.6), (-3.0, BELLY, 4.0), (3.0, BELLY, 4.0)],
    "ground": -3.1,
    "containers": [{"centre": BERTH, "size": (4.0, 3.6, 8.0), "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 2.0, -9.6), "size": 0.55,
        "nozzles": [(-0.7, 1.0, -9.0), (0.7, 1.0, -9.0)],
        "brakes": [(-1.4, 1.9, -9.2), (1.4, 1.9, -9.2)],
    },
}


def build(s):
    detail = s.lod == "LOD0"
    hull = [(-14.5, 0.55, -0.75, 0.2, 0.12), (-11.0, 2.9, -2.1, 1.8, 0.7), (-7.8, 4.0, BELLY, DECK, 1.0),
            (9.0, 4.0, BELLY, DECK, 1.0), (12.5, 2.0, -1.2, 2.0, 0.6)]
    far = s.lod == "LOD2"
    s.loft("Cabin", [hull[0], hull[2], hull[3], hull[4]] if far else hull)
    canopy = [(-12.5, 0.7, 0.6, 1.3, 0.15), (-9.2, 1.7, 1.8, 3.3, 0.55), (-7.2, 1.55, 2.5, 3.45, 0.5)]
    s.loft("Canopy", canopy[::2] if far else canopy, "canopy")
    if s.lod != "LOD2":
        s.loft("CanopyHood", [(-7.25, 1.65, 2.6, 3.5, 0.5), (-5.6, 1.2, 2.7, 3.3, 0.35)], "second")
    for side in (-1, 1):
        # Sickle wing with a golden tip.
        s.plate("Wing", [(side * 3.6, -1.5), (side * 8.6, 1.8), (side * 12.0, 5.6), (side * 14.0, 10.4),
                         (side * 13.1, 10.8), (side * 10.2, 7.4), (side * 6.8, 5.9), (side * 3.6, 6.0)],
                -0.3, 0.4, "hull")
        if s.lod != "LOD2":
            s.plate("WingTip", [(side * 10.9, 4.4), (side * 12.0, 5.6), (side * 14.0, 10.4), (side * 13.1, 10.8),
                                (side * 10.2, 7.4)], -0.07, 0.08, "accent")
        # Forked tail: the V between the prongs is the ship's negative space.
        s.plate("TailProng", [(side * 0.6, 10.2), (side * 2.6, 10.0), (side * 6.4, 16.5), (side * 5.2, 16.5),
                              (side * 0.6, 12.4)], 0.65, 0.45, "accent")
        x = side * 6.0
        if s.lod == "LOD2":
            s.cyl("Engine", (x, 0.1, 6.5), 1.15, 9.0, "hull")
            s.quad("EngineGlow", [(x - 0.7, -0.6, 11.05), (x + 0.7, -0.6, 11.05), (x + 0.7, 0.8, 11.05),
                                  (x - 0.7, 0.8, 11.05)], "engine")
        else:
            s.nacelle(x, 0.1, 2.0, 11.0, 1.15)
            s.box("EnginePylon", (side * 4.5, 0.0, 6.4), (1.4, 0.45, 3.6), "second")
    if far:
        s.box("Fin", (0.0, 3.2, 11.4), (0.35, 3.0, 2.4), "accent")
    else:
        s.loft("Fin", [(8.8, 0.18, 2.4, 3.1, 0.04), (11.4, 0.22, 1.6, 5.0, 0.05), (12.9, 0.12, 3.4, 4.8, 0.04)],
               "accent")
    if s.lod != "LOD2":
        s.rcs((3.3, -0.45, -10.0), (7.2, 0.1, 8.4), 0.45)
        # Golden cheat line under the passenger windows: one thin strip per side
        # following the cabin taper (a solid across the cabin would share the
        # walls of the recesses).  It ends short of the stern cap.
        for side in (-1, 1):
            s.loft("CheatLine", [(z, 0.08, -0.7, -0.25, 0.0, side * (half + 0.02)) for z, half in
                                 ((-11.0, 2.9), (-7.8, 4.0), (9.0, 4.0), (12.2, 2.17))], "accent")
    s.windows_on_loft(hull, 1.4, -3.2, 7.6, skip=9)
    if s.lod != "LOD2":
        for side in (-1, 1):
            s.box("DoorFrame", (side * 4.03, 1.15, -4.8), (0.1, 1.75, 1.35), "accent")
            s.box("Door", (side * 4.08, 1.15, -4.8), (0.1, 1.55, 1.1), "dark")
    if detail:
        for side in (-1, 1):
            s.box("Sensor", (side * 0.8, 1.2, -12.4), (0.35, 0.14, 1.1), "accent")
            s.box("Vent", (side * 1.9, DECK + 0.02, 9.0 - 0.2), (0.5, 0.1, 0.8), "dark")
            s.between("Antenna", (side * 13.1, -0.1, 9.6), (side * 13.1, 0.9, 11.4), 0.07)
    s.collision([((0.0, 0.4, -1.0), (8.0, 5.4, 26.0)), ((-6.0, 0.1, 6.5), (2.3, 2.3, 9.0)),
                 ((6.0, 0.1, 6.5), (2.3, 2.3, 9.0))])
