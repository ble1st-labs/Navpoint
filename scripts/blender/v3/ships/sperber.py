"""Sperber (24 u): interceptor with a split bow.  Two gun booms stand off the
needle fuselage, swept wings behind them, canted twin fins aft."""
from __future__ import annotations

ASSET_ID = "ship.concept.05.pfeil"
NAME = "Sperber"
GROUP = "fleet_v3"
ACCENT = "#8E2F3A"
CLASS = "S"

LAYOUT = {
    "fixed": [(-4.0, -0.2, -10.0), (4.0, -0.2, -10.0)],
    "projectors": [
        {"at": (0.0, -1.0, 1.0), "facing": (0, -1, 0), "radius": 0.5},
        {"at": (-4.85, -0.2, -3.0), "facing": (-1, 0, 0), "radius": 0.34},
        {"at": (4.85, -0.2, -3.0), "facing": (1, 0, 0), "radius": 0.34},
    ],
    "gear": [(0.0, -1.0, -2.0), (-4.0, -0.8, 2.0), (4.0, -0.8, 2.0)],
    "ground": -1.75,
}


def fin(s, name, outline, half, paint):
    """Thin canted blade; ``outline`` is root front, root back, tip back, tip front."""
    vertices = [(x - half, y, z) for x, y, z in outline] + [(x + half, y, z) for x, y, z in outline]
    faces = [(0, 1, 2, 3), (5, 4, 7, 6)]
    faces += [(i, i + 4, (i + 1) % 4 + 4, (i + 1) % 4) for i in range(4)]
    s.mesh(name, vertices, faces, paint)


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-12.0, 0.16, -0.35, -0.05, 0.05), (-7.0, 0.95, -0.8, 0.55, 0.3), (-2.0, 1.45, -1.0, 0.95, 0.45),
            (5.0, 1.55, -1.0, 1.05, 0.45), (10.0, 1.25, -0.8, 0.85, 0.35)]
    s.loft("Fuselage", hull[::2] if far else hull)
    for side in (-1, 1):
        # Gun boom with a flush muzzle, separated from the nose by an open slot.
        boom = [(-10.0, 0.42, -0.6, 0.15, 0.12, side * 4.0), (-8.0, 0.85, -0.8, 0.38, 0.15, side * 4.0),
                (3.5, 0.85, -0.8, 0.42, 0.15, side * 4.0), (5.5, 0.45, -0.6, 0.25, 0.15, side * 4.0)]
        s.loft("Boom", [boom[0], boom[-1]] if far else boom)
        if s.lod != "LOD2":
            s.cyl("Muzzle", (side * 4.0, -0.22, -10.0), 0.3, 0.1, "dark", segments=8)
            s.loft("BoomCap", [(-9.0, 0.72, -0.76, 0.34, 0.16, side * 4.0),
                               (-7.4, 0.9, -0.84, 0.46, 0.18, side * 4.0)], "accent")
            s.cyl("BoomGlow", (side * 4.0, -0.2, 5.55), 0.24, 0.12, "engine", segments=8)
        s.plate("WingRoot", [(side * 1.3, -0.2), (side * 3.5, 1.4), (side * 3.5, 4.6), (side * 1.3, 6.8)],
                -0.15, 0.36, "second")
        s.plate("Wing", [(side * 4.5, -1.0), (side * 10.0, 7.0), (side * 10.0, 9.4), (side * 4.5, 5.2)],
                -0.2, 0.28, "hull")
        s.plate("Wingtip", [(side * 9.4, 6.1), (side * 11.0, 8.4), (side * 11.0, 11.0), (side * 9.4, 9.2)],
                -0.2, 0.42, "accent")
        fin(s, "Fin", [(side * 1.05, 0.7, 5.4), (side * 1.05, 0.7, 10.2), (side * 2.7, 3.6, 11.8),
                       (side * 2.7, 3.6, 9.8)], 0.13, "accent")
        if far:
            s.box("MainNozzle", (side * 0.66, 0.0, 10.8), (1.1, 1.0, 1.9), "dark")
            s.box("MainGlow", (side * 0.66, 0.0, 11.84), (0.6, 0.6, 0.14), "engine")
        else:
            s.cyl("MainNozzle", (side * 0.66, 0.0, 10.8), 0.62, 1.9, "dark", radius_top=0.48, segments=10)
            s.cyl("MainGlow", (side * 0.66, 0.0, 11.84), 0.36, 0.14, "engine", segments=8)
    # Bubble canopy; the cockpit doubles as escape capsule.
    s.loft("Canopy", [(-6.9, 0.25, 0.3, 0.58, 0.08), (-4.9, 0.78, 0.45, 1.6, 0.45), (-2.6, 0.82, 0.7, 1.8, 0.5),
                      (0.2, 0.4, 0.8, 1.15, 0.15)], "canopy")
    if not far:
        s.rcs((4.9, -0.2, -6.0), (1.6, 0.1, 8.6), 0.34)
        s.loft("Spine", [(-0.4, 0.55, 0.6, 1.25, 0.2), (7.5, 0.55, 0.6, 1.25, 0.2), (9.6, 0.3, 0.6, 0.95, 0.1)],
               "second")
        s.box("CanopyBow", (0.0, 1.72, -3.4), (1.45, 0.14, 0.22), "dark")
        for side in (-1, 1):
            s.box("Intake", (side * 1.1, 0.98, 1.6), (0.55, 0.34, 2.4), "dark")
            s.plate("WingStripe", [(side * 5.2, 1.4), (side * 5.9, 2.4), (side * 5.9, 6.0), (side * 5.2, 5.5)],
                    -0.05, 0.05, "accent")
    if detail:
        for side in (-1, 1):
            s.box("Sensor", (side * 0.45, 0.12, -9.3), (0.14, 0.14, 1.5), "dark")
            for z in (5.6, 6.8):
                s.box("Vent", (side * 0.28, 1.27, z), (0.36, 0.06, 0.6), "dark")
    s.collision([((0, 0, -0.5), (3.0, 2.0, 23.0)), ((-4.0, -0.2, -2.25), (1.7, 1.2, 15.5)),
                 ((4.0, -0.2, -2.25), (1.7, 1.2, 15.5)), ((0, -0.2, 7.0), (21.0, 0.5, 5.0))])
