"""Depesche (27 u, class S): needle fuselage, twin engine booms closed by a
tailplane, one small container in the belly.  The slot between the booms is the
negative space."""

ASSET_ID = "ship.concept.09.kurier"
NAME = "Depesche"
GROUP = "fleet_v3"
ACCENT = "#B4492F"
CLASS = "S"

BOOM_X = 5.2
BERTH = (0.0, -1.0, -0.5)
SMALL_BOX = (4.0, 3.6, 8.0)

LAYOUT = {
    "turrets": [(0.0, 1.4, -2.0)],
    "projectors": [
        {"at": (0.0, -1.39, 4.6), "facing": (0, -1, 0), "radius": 0.5},
        {"at": (0.0, 1.4, 1.7), "facing": (0, 1, 0), "radius": 0.6},
        {"at": (-6.75, -0.2, 4.0), "facing": (-1, 0, 0), "radius": 0.45},
        {"at": (6.75, -0.2, 4.0), "facing": (1, 0, 0), "radius": 0.45},
        {"at": (0.0, -0.25, -13.5), "facing": (0, 0, -1), "radius": 0.2},
    ],
    "gear": [(0.0, -1.42, -6.8), (-BOOM_X, -1.6, 7.0), (BOOM_X, -1.6, 7.0)],
    "ground": -3.2,
    "containers": [{"centre": BERTH, "size": SMALL_BOX}],
}


def build(s):
    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    hull = [(-13.5, 0.25, -0.5, 0.0, 0.1), (-9.0, 1.3, -1.2, 0.7, 0.4), (-5.0, 2.6, -1.6, 1.4, 0.6),
            (3.0, 2.8, -1.6, 1.4, 0.6), (6.0, 1.9, -1.2, 1.2, 0.4)]
    body = s.loft("Hull", hull if near else [hull[0], hull[2], hull[4]])
    if near:
        s.niche([body], BERTH, SMALL_BOX, -1.6)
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
        s.plate("Wing", [(side * 2.4, -3.4), (side * 4.2, 0.4), (side * 4.2, 4.2), (side * 2.4, 3.4)],
                -0.25, 0.4, "second")
        if near:
            s.plate("Canard", [(side * 1.4, -8.4), (side * 4.8, -5.4), (side * 4.8, -4.4), (side * 2.0, -5.4)],
                    -0.4, 0.3, "accent")
        if detail:
            s.plate("Tip", [(side * 6.6, 4.4), (side * 9.0, 8.6), (side * 9.0, 10.0), (side * 6.6, 9.0)],
                    -0.2, 0.3, "accent")
        fin = [(7.4, 0.16, 1.0, 1.6, 0.04, x), (10.4, 0.18, 0.8, 3.5, 0.05, x), (11.8, 0.12, 2.2, 3.3, 0.03, x)]
        if near:
            s.loft("Fin", fin, "accent")
        else:
            s.box("Fin", (x, 2.0, 10.6), (0.3, 2.2, 2.2), "accent")
        s.window_row(side * 2.84, 0.3, -2.4, 2.4, side, skip=4)
    s.box("Tailplane", (0.0, 0.75, 10.9), (BOOM_X * 2, 0.35, 1.7), "hull")
    if detail:
        s.box("TailStripe", (0.0, 0.95, 10.9), (7.0, 0.08, 0.6), "accent")
    # Cockpit with the pilot and one passenger.
    canopy = [(-9.2, 0.3, 0.45, 0.75, 0.08), (-7.2, 1.0, 0.7, 1.9, 0.45), (-5.6, 1.15, 1.0, 2.15, 0.5),
              (-4.4, 0.95, 1.1, 1.8, 0.35)]
    s.loft("Canopy", canopy if near else [canopy[0], canopy[2]], "canopy")
    if detail:
        s.box("CanopyFrame", (0.0, 1.95, -6.3), (2.1, 0.14, 0.22), "hull")
        s.loft("Dorsal", [(3.0, 1.2, 1.2, 1.9, 0.3), (5.8, 0.6, 1.0, 1.5, 0.15)], "second")
        for side in (-1, 1):
            s.box("MainJet", (side * 0.8, 0.0, 6.0), (1.0, 0.8, 0.3), "dark")
    s.rcs((2.3, -0.1, -6.3), (6.85, -0.2, 8.0), 0.45)
    if detail:
        s.between("Antenna", (0.0, -0.3, -12.6), (0.0, 0.05, -13.5), 0.1)
        for side in (-1, 1):
            s.box("Intake", (side * BOOM_X, 1.22, 2.2), (1.6, 0.1, 1.4), "dark")
            s.box("BowStripe", (side * 0.75, 0.55, -10.2), (0.35, 0.12, 1.8), "accent")
            s.between("Mast", (side * 1.5, 1.35, 1.4), (side * 2.0, 3.0, 3.4), 0.07)
    s.collision([((0, -0.3, -3.5), (5.4, 3.2, 19.0)), ((-BOOM_X, -0.2, 5.5), (3.2, 2.9, 15.0)),
                 ((BOOM_X, -0.2, 5.5), (3.2, 2.9, 15.0)), ((0, 0.75, 10.9), (7.2, 0.4, 1.8))])
