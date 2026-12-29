"""Waechterdrohne: small fighter drone, a trident seen from above (nose emitter
between two wing-tip blades)."""
from __future__ import annotations

ASSET_ID = "drone.v3.guard"
NAME = "Waechterdrohne"
GROUP = "drones"
ACCENT = "#8E2F3A"
CLASS = "drone"
LAYOUT = {}


def build(s):
    far = s.lod == "LOD2"
    detail = s.lod == "LOD0"
    body = [(-2.2, 0.36, -0.36, 0.34, 0.14), (-0.9, 0.66, -0.55, 0.58, 0.24), (1.0, 0.7, -0.55, 0.62, 0.24),
            (1.95, 0.46, -0.4, 0.42, 0.15)]
    s.loft("Body", [body[0], body[2], body[3]] if far else body)
    for side in (-1, 1):
        s.plate("Wing", [(side * 0.55, -0.6), (side * 1.85, 0.9), (side * 1.85, 1.9), (side * 0.55, 1.3)],
                0.0, 0.2, "accent")
        # Wing-tip blades reach forward and leave a slot beside the body.
        if far:
            s.box("Blade", (side * 1.78, 0.0, 0.55), (0.36, 0.34, 2.9), "dark")
        else:
            blade = [(-0.95, 0.04, -0.06, 0.06, 0.01, side * 1.78), (0.1, 0.18, -0.2, 0.2, 0.07, side * 1.78),
                     (1.75, 0.2, -0.22, 0.22, 0.07, side * 1.8), (2.15, 0.13, -0.14, 0.14, 0.05, side * 1.8)]
            s.loft("Blade", blade if detail else [blade[0], blade[1], blade[3]], "dark")
        if far:
            s.box("Fin", (side * 0.64, 0.62, 1.75), (0.14, 0.66, 1.0), "accent")
        else:
            fin = [(0.8, 0.07, 0.4, 0.62, 0.02, side * 0.5), (1.9, 0.07, 0.3, 0.98, 0.02, side * 0.68),
                   (2.35, 0.06, 0.45, 0.98, 0.02, side * 0.72)]
            s.loft("Fin", fin if detail else [fin[0], fin[2]], "accent")
    # Emitter mouth: flush barrel with an accent lip, no mounted gun.
    s.cyl("EmitterRim", (0.0, 0.0, -2.24), 0.44, 0.22, "accent", segments=8)
    if far:
        return
    s.cyl("EmitterMouth", (0.0, 0.0, -2.38), 0.34, 0.14, "dark", segments=8)
    if detail:
        s.cyl("EmitterLens", (0.0, 0.0, -2.47), 0.17, 0.06, "engine", segments=8)
    else:
        s.quad("EmitterLens", [(0.17, -0.17, -2.46), (-0.17, -0.17, -2.46), (-0.17, 0.17, -2.46),
                               (0.17, 0.17, -2.46)], "engine")
    s.box("Keel", (0.0, -0.68, 0.35), (0.5, 0.34, 2.0), "dark")
    s.box("Visor", (0.0, 0.56, -1.05), (0.55, 0.14, 0.45), "window")
    for side in (-1, 1):
        s.cyl("Nozzle", (side * 0.3, 0.0, 2.1), 0.26, 0.5, "dark", radius_top=0.2, segments=8)
        s.cyl("Glow", (side * 0.3, 0.0, 2.38), 0.15, 0.08, "engine", segments=8)
    s.box("Spine", (0.0, 0.64, 0.55), (0.34, 0.1, 1.9), "accent")
    if detail:
        for side in (-1, 1):
            s.box("Vent", (side * 0.66, 0.25, 0.6), (0.1, 0.2, 0.9), "dark")
            s.box("BladeLamp", (side * 1.79, 0.23, 0.6), (0.14, 0.05, 0.7), "accent")
            s.box("WingPlate", (side * 1.15, 0.13, 0.95), (0.75, 0.07, 0.55), "second")
    s.collision([((0.0, 0.0, 0.0), (3.9, 1.7, 4.9))])
