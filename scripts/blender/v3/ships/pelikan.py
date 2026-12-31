"""Pelikan (110 u): gas collector variant of the Dachs.  Two arms flare into a
wide intake scoop, four pressure tanks ride aft where the Dachs carries its ore
silos.  Gas itself is not in the game yet."""
from __future__ import annotations

ASSET_ID = "ship.concept.12.gassammler"
NAME = "Pelikan"
GROUP = "fleet_v3"
ACCENT = "#1F9E9A"
CLASS = "M"

SMALL_BOX = (4.0, 3.6, 8.0)
TANK_X = 11.8

_PROJECTORS = [
    ((0.0, -4.6, 12.0), (0, -1, 0), 0.9), ((0.0, -4.6, -18.0), (0, -1, 0), 0.9),
    ((-11.8, -2.5, -14.0), (0, -1, 0), 0.9), ((11.8, -2.5, -14.0), (0, -1, 0), 0.9),
    ((0.0, 5.5, -18.2), (0, 1, 0), 0.9), ((0.0, 7.9, 25.6), (0, 1, 0), 0.9),
    ((-16.0, 1.0, -14.0), (-1, 0, 0), 0.9), ((16.0, 1.0, -14.0), (1, 0, 0), 0.9),
    ((-15.6, 4.4, 23.0), (-1, 0, 0), 0.9), ((15.6, 4.4, 23.0), (1, 0, 0), 0.9),
    ((0.0, 4.9, -34.9), (0, 0, -1), 0.6),
    ((-11.8, 4.4, 40.5), (0, 0, 1), 0.7), ((11.8, 4.4, 40.5), (0, 0, 1), 0.7),
]

LAYOUT = {
    "utility": [
        {"at": (0.0, 6.11, -33.88), "size": 2.5},
    ],
    "decoys": [
        {"at": (5.2, 5.12, 29.5), "out": (0, 1, 0), "size": 1.2},
        {"at": (-5.2, 5.12, 29.5), "out": (0, 1, 0), "size": 1.2},
    ],
    "airlocks": [
        {"at": (15.75, 0.4, -23.0), "out": (1, 0, 0), "size": 3.0},
        {"at": (-15.75, 0.4, -23.0), "out": (-1, 0, 0), "size": 3.0},
    ],
    "turrets": [(0.0, 6.27, -23.1), (0.0, 8.25, 20.9)],
    "projectors": [{"at": at, "facing": facing, "radius": radius, "near": i % 2 == 1}
                   for i, (at, facing, radius) in enumerate(_PROJECTORS)],
    "containers": [{"centre": (0.0, -4.0, z), "size": SMALL_BOX, "out": (0, -1, 0), "face": -4.6}
                   for z in (-9.0, 3.0)],
    "capsules": [{"size": "medium", "centre": (x, 4.3, 4.0), "out": (0, 1, 0), "face": 5.5}
                 for x in (-3.2, 3.2)],
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    core = [(-31.6, 6.6, -2.9, 4.7, 1.2), (-27.0, 7.7, -3.5, 5.5, 1.4), (10.0, 7.7, -3.5, 5.5, 1.4),
            (34.0, 7.7, -3.5, 5.0, 1.4), (47.0, 6.6, -2.5, 4.0, 1.2)]
    s.loft("Core", core)
    s.loft("Keel", [(-24.0, 4.0, -4.6, -3.5, 0.5), (34.0, 4.2, -4.6, -3.5, 0.5)], "dark")
    for side in (-1, 1):
        cx = side * TANK_X
        # The arms flare towards their tips and frame a wide mouth.
        arm = [(-52.0, 1.3, -1.8, 4.2, 0.4, side * 15.4), (-40.0, 3.4, -2.2, 4.3, 0.9, side * 12.4),
               (-14.0, 4.0, -2.5, 4.2, 1.0, cx), (8.0, 4.0, -2.5, 3.0, 1.0, cx), (42.0, 3.0, -2.0, 0.8, 0.7, side * 11.0)]
        s.loft("Arm", [arm[0], arm[2], arm[4]] if far else arm, "second")
        if not far:
            s.loft("ArmCap", [(-52.6, 1.4, -2.0, 4.4, 0.4, side * 15.6), (-46.0, 2.6, -2.2, 4.5, 0.7, side * 13.8)],
                   "accent")
        s.box("ArmStripe", (cx, 4.36, -27.0), (2.2, 0.18, 24.0), "accent")
        for z in () if far else (-27.0, -8.0, 24.0):
            s.box("Strut", (side * 7.6, 0.6, z), (3.0, 1.8, 3.2), "dark")
        # Two pressure tanks in a row on either side.
        for z0 in (13.5, 26.8):
            tank = [(z0, 2.2, 2.2, 6.6, 0.9, cx), (z0 + 2.6, 3.7, 0.7, 8.1, 1.8, cx),
                    (z0 + 10.0, 3.7, 0.7, 8.1, 1.8, cx), (z0 + 12.6, 2.2, 2.2, 6.6, 0.9, cx)]
            s.loft("Tank", [tank[1], tank[2]] if far else tank)
            if not far:
                s.loft("TankBand", [(z0 + 5.8, 3.82, 0.58, 8.22, 1.86, cx), (z0 + 6.8, 3.82, 0.58, 8.22, 1.86, cx)],
                       "accent")
        if far:
            s.box("Engine", (side * 9.4, -0.8, 48.0), (4.4, 4.4, 20.0))
            s.box("EngineGlow", (side * 9.4, -0.8, 58.1), (2.6, 2.6, 0.2), "engine")
        else:
            s.nacelle(side * 9.4, -0.8, 38.0, 58.0, 2.5)
        s.box("EnginePylon", (side * 7.2, -0.6, 42.0), (3.4, 1.0, 8.0), "second")
        s.windows_on_loft(core, 3.9, -22.0, 9.0) if side > 0 else None
        for y in (0.4, -1.1):
            s.window_row(side * (TANK_X + 4.06), y, -13.0, 6.0, side, skip=5)
    if not far:
        s.rcs((15.7, 1.0, -28.0), (14.6, -0.5, 30.0), 1.1)
    # The intake: a flat funnel between the arms, mouth first.
    s.loft("Funnel", [(-42.0, 8.0, -2.9, 4.7, 1.8), (-31.6, 5.4, -2.0, 3.8, 1.4)], "second")
    s.loft("FunnelLip", [(-43.0, 8.4, -3.2, 5.0, 2.0), (-42.0, 8.4, -3.2, 5.0, 2.0)], "accent")
    s.box("FunnelMouth", (0.0, 0.9, -43.08), (13.0, 5.4, 0.12), "dark")
    if not far:
        for x in (-3.3, 0.0, 3.3):
            s.box("FunnelVane", (x, 0.9, -43.18), (0.35, 5.2, 0.12), "second")
    if not far:
        s.box("Gantry", (0.0, 5.3, -33.6), (16.0, 1.3, 2.6), "second")
        s.loft("CockpitBase", [(-16.0, 1.6, 5.3, 5.8, 0.15), (-14.0, 2.8, 5.3, 6.3, 0.3), (-8.0, 2.8, 5.3, 6.3, 0.3),
                               (-6.6, 2.0, 5.3, 6.0, 0.2)], "dark")
    s.loft("Canopy", [(-15.4, 0.9, 6.0, 6.5, 0.15), (-12.8, 2.2, 6.1, 8.3, 0.9), (-10.0, 2.2, 6.1, 8.3, 0.9),
                      (-9.4, 2.0, 6.1, 8.0, 0.8)], "canopy")
    if not far:
        s.loft("CockpitHood", [(-9.5, 2.3, 6.0, 8.45, 0.9), (-7.0, 1.7, 5.9, 7.4, 0.6)])
        s.cyl("BowTurretDeck", (0.0, 5.88, -23.1), 3.2, 0.78, "dark", axis="Y")
        s.loft("AftDeck", [(13.0, 3.4, 5.0, 7.0, 0.7), (16.0, 4.6, 5.0, 7.9, 0.8), (27.0, 4.6, 5.0, 7.9, 0.8),
                           (32.0, 3.0, 4.6, 6.2, 0.6)])
        s.cyl("AftTurretDeck", (0.0, 8.07, 20.9), 3.2, 0.36, "dark", axis="Y")
    if detail:
        for side in (-1, 1):
            s.between("GasFeed", (side * 5.0, 3.6, -30.0), (side * 9.0, 6.4, 13.0), 0.8, "second")
            s.between("Pipe", (side * 6.9, 2.4, -20.0), (side * 6.9, 2.4, 33.0), 0.45)
            s.between("Mast", (side * 3.2, 9.2, -7.5), (side * 3.2, 13.5, -5.5), 0.14)
    s.collision([((0, 1, 7), (15.4, 10, 80)), ((-TANK_X, 2, -3), (8.5, 10, 93)), ((TANK_X, 2, -3), (8.5, 10, 93)),
                 ((0, 1, -38), (17, 8, 10))])
