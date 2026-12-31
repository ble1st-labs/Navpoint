"""Depesche (29 u, class S): courier with a pointed nose, a deep fuselage
holding one small container, the canopy as escape capsule, and twin
engine booms closed by a tailplane.  The slots beside the fuselage are the negative space."""

ASSET_ID = "ship.concept.09.kurier"
NAME = "Depesche"
GROUP = "fleet_v3"
ACCENT = "#B4492F"
CLASS = "S"

BOOM_X = 6.6
BELLY, DECK = -2.4, 3.0
BERTH = (0.0, -0.8, -3.4)
SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.0, 3.0), "size": 1.2},
    ],
    "decoys": [
        {"at": (8.15, -0.75, 6.0), "out": (1, 0, 0), "size": 0.7},
        {"at": (-8.15, -0.75, 6.0), "out": (-1, 0, 0), "size": 0.7},
    ],
    "turrets": [(0.0, DECK, -1.0)],
    "projectors": [
        {"at": (0.0, BELLY, 3.6), "facing": (0, -1, 0), "radius": 0.5},
        {"at": (0.0, DECK, -3.5), "facing": (0, 1, 0), "radius": 0.5},
        {"at": (-8.15, -0.2, 4.0), "facing": (-1, 0, 0), "radius": 0.45},
        {"at": (8.15, -0.2, 4.0), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, -0.25, -14.5), "facing": (0, 0, -1), "radius": 0.2},
        {"at": (0.0, -0.75, 11.2), "facing": (0, 0, 1), "radius": 0.45},
    ],
    "gear": [(0.0, -2.28, -9.0), (-BOOM_X, -1.6, 6.3), (BOOM_X, -1.6, 6.3)],
    "ground": -3.4,
    "containers": [{"centre": BERTH, "size": SMALL_BOX, "out": (0, -1, 0), "face": BELLY}],
    "cockpit": {
        "at": (0.0, 2.4, -7.2), "size": 0.4,
        "nozzles": [(-0.55, 1.1, -7.2), (0.55, 1.1, -7.2)],
        "brakes": [(-0.95, 1.9, -8.0), (0.95, 1.9, -8.0)],
    },
}


def build(s):
    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    hull = [(-14.5, 0.3, -0.55, 0.05, 0.1), (-10.0, 2.2, -2.2, 1.4, 0.6), (-8.0, 3.6, BELLY, 2.4, 0.8),
            (-5.0, 3.9, BELLY, DECK, 0.95), (9.6, 3.9, BELLY, DECK, 0.95), (11.2, 2.8, -1.6, 2.2, 0.7)]
    s.loft("Hull", hull if near else [hull[0], hull[2], hull[3], hull[4], hull[5]])
    for side in (-1, 1):
        x = side * BOOM_X
        boom = [(-2.0, 0.45, -0.7, 0.3, 0.15, x), (1.0, 1.55, -1.6, 1.2, 0.5, x),
                (9.0, 1.55, -1.6, 1.2, 0.5, x), (11.6, 1.25, -1.25, 0.95, 0.4, x)]
        s.loft("Boom", boom if near else [boom[0], boom[1], boom[3]])
        if detail:
            s.loft("BoomBand", [(7.6, 1.62, -1.66, 1.26, 0.52, x), (8.6, 1.62, -1.66, 1.26, 0.52, x)], "accent")
        if near:
            s.cyl("Nozzle", (x, -0.15, 12.3), 1.1, 1.4, "dark", segments=8, radius_top=0.85)
            s.cyl("EngineGlow", (x, -0.15, 13.1), 0.65, 0.2, "engine", segments=8)
        else:
            s.quad("EngineGlow", [(x - 0.7, -0.85, 11.65), (x + 0.7, -0.85, 11.65), (x + 0.7, 0.55, 11.65),
                                  (x - 0.7, 0.55, 11.65)], "engine")
        # Wing bridging fuselage and boom; aft of it the slot stays open.
        s.plate("Wing", [(side * 3.5, -3.4), (side * 5.5, 0.4), (side * 5.5, 4.2), (side * 3.5, 3.4)],
                -0.25, 0.4, "second")
        if near:
            s.plate("Canard", [(side * 2.2, -9.4), (side * 6.0, -6.2), (side * 6.0, -5.2), (side * 3.4, -6.4)],
                    -0.4, 0.3, "accent")
        if detail:
            s.plate("Tip", [(side * 8.0, 4.4), (side * 10.4, 8.6), (side * 10.4, 10.0), (side * 8.0, 9.0)],
                    -0.2, 0.3, "accent")
        fin = [(7.4, 0.16, 1.0, 1.6, 0.04, x), (10.4, 0.18, 0.8, 3.5, 0.05, x), (11.8, 0.12, 2.2, 3.3, 0.03, x)]
        if near:
            s.loft("Fin", fin, "accent")
        else:
            s.box("Fin", (x, 2.0, 10.6), (0.3, 2.2, 2.2), "accent")
        s.window_row(side * 3.96, 0.5, -3.6, 2.4, side, skip=4)
    s.box("Tailplane", (0.0, 0.75, 11.6), (BOOM_X * 2, 0.35, 1.7), "hull")
    if detail:
        s.box("TailStripe", (0.0, 0.95, 11.6), (8.0, 0.1, 0.6), "accent")
    # Cockpit with the pilot and one passenger.
    canopy = [(-10.0, 0.3, 1.0, 1.5, 0.08), (-8.0, 1.1, 1.8, 3.4, 0.45), (-6.4, 1.3, 2.3, 4.0, 0.5),
              (-4.6, 1.0, 2.6, 3.6, 0.35)]
    s.loft("Canopy", canopy if near else [canopy[0], canopy[2]], "canopy")
    if detail:
        s.box("CanopyFrame", (0.0, 3.8, -7.1), (2.3, 0.14, 0.22), "hull")
        for side in (-1, 1):
            s.box("MainJet", (side * 1.3, 0.2, 11.25), (1.2, 1.0, 0.3), "dark")
    if near:
        s.rcs((3.7, -0.1, -7.0), (8.25, -0.2, 8.0), 0.45)
    if detail:
        s.between("Antenna", (0.0, -0.3, -13.6), (0.0, 0.05, -14.5), 0.1)
        for side in (-1, 1):
            s.box("Intake", (side * BOOM_X, 1.22, 2.2), (1.6, 0.1, 1.4), "dark")
            s.box("BowStripe", (side * 1.1, 1.3, -10.2), (0.35, 0.12, 1.8), "accent")
            s.between("Mast", (side * 2.8, 2.9, 9.0), (side * 3.3, 4.4, 10.6), 0.07)
    s.collision([((0, 0.2, -3.0), (7.8, 5.4, 22.0)), ((-BOOM_X, -0.2, 5.5), (3.2, 2.9, 15.0)),
                 ((BOOM_X, -0.2, 5.5), (3.2, 2.9, 15.0)), ((0, 0.75, 11.6), (10.0, 0.4, 1.8))])
