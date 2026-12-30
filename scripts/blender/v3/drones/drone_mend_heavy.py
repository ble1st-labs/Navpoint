"""Grosse Baudrohne: the big sister of the Flickdrohne (ships/drone_mend.py).
The same short body with two gas bottles and bent arms, but the arms end in
open carrier jaws for girders and hull plates and two drive pods sit on the
flanks.  About 10 wide, 5 high and 12 long."""
from __future__ import annotations

from ships.drone_mend import beam

ASSET_ID = "drone.v3.mend_heavy"
NAME = "Grosse Baudrohne"
GROUP = "drones"
ACCENT = "#D4A93A"
CLASS = "drone"
LAYOUT = {}


def build(s):
    far = s.lod == "LOD2"
    detail = s.lod == "LOD0"
    body = [(-1.5, 1.3, -1.3, 0.9, 0.5), (0.0, 2.1, -1.8, 1.3, 0.7), (3.4, 2.1, -1.8, 1.3, 0.7),
            (4.8, 1.4, -1.3, 0.9, 0.45)]
    s.loft("Body", [body[0], body[2]] if far else body)
    for side in (-1, 1):
        # Gas bottles on the back.
        if far:
            s.box("Bottle", (side * 0.95, 1.7, 1.9), (1.3, 1.3, 4.4), "accent")
        else:
            s.cyl("Bottle", (side * 0.95, 1.7, 1.9), 0.72, 3.8, "accent", segments=8)
            if detail:
                s.cyl("BottleCap", (side * 0.95, 1.7, -0.2), 0.66, 0.4, "dark", segments=8)
        # Drive pod on a short pylon.
        x = side * 3.05
        if not far:
            s.box("Pylon", (side * 2.15, -0.1, 3.5), (0.7, 0.5, 1.8), "second")
        if far:
            s.box("Pod", (side * 2.95, -0.1, 3.8), (1.9, 1.6, 3.6), "hull")
            end_z = 5.62
            s.quad("PodGlow", [(x - 0.55, -0.65, end_z), (x + 0.55, -0.65, end_z), (x + 0.55, 0.45, end_z),
                               (x - 0.55, 0.45, end_z)], "engine")
        else:
            s.cyl("Pod", (x, -0.1, 3.4), 0.9, 3.0, "hull", radius_top=0.9, segments=8)
            s.cyl("Nozzle", (x, -0.1, 5.35), 0.86, 0.9, "dark", radius_top=0.66, segments=8)
            if detail:
                s.cyl("PodBand", (x, -0.1, 3.0), 0.97, 0.3, "accent", segments=8)
                s.cyl("Glow", (x, -0.1, 5.87), 0.5, 0.14, "engine", segments=8)
            else:
                s.quad("Glow", [(x - 0.45, -0.55, 5.82), (x + 0.45, -0.55, 5.82), (x + 0.45, 0.35, 5.82),
                                (x - 0.45, 0.35, 5.82)], "engine")
        # Carrier arm: shoulder, elbow out to the side, wrist, then the jaws.
        shoulder = (side * 1.8, -0.3, 0.5)
        elbow = (side * 4.6, 0.2, -1.6)
        wrist = (side * 3.9, -0.6, -4.0)
        upper, lower = (side * 3.3, 0.55, -5.75), (side * 3.3, -1.85, -5.75)
        if far:
            beam(s, shoulder, elbow, 0.36, "accent")
            beam(s, elbow, wrist, 0.3, "hull")
            beam(s, wrist, upper, 0.24, "dark")
            beam(s, wrist, lower, 0.24, "dark")
            continue
        if detail:
            s.between("UpperArm", shoulder, elbow, 0.36, "accent")
            s.between("ForeArm", elbow, wrist, 0.3, "hull")
            s.box("Shoulder", shoulder, (0.7, 0.9, 1.0), "dark")
            s.between("Piston", (side * 2.0, -1.2, -0.2), (side * 4.3, -0.6, -2.4), 0.16, "second")
        else:
            beam(s, shoulder, elbow, 0.36, "accent")
            beam(s, elbow, wrist, 0.3, "hull")
        s.box("Elbow", elbow, (0.8, 0.8, 0.8), "dark")
        s.box("JawRoot", wrist, (0.7, 1.3, 0.8), "accent")
        for y, tip in ((-0.05, upper), (-1.15, lower)):
            knee = (side * 3.7, tip[1], -4.7)
            beam(s, (wrist[0], y, wrist[2]), knee, 0.24, "dark")
            beam(s, knee, tip, 0.2, "dark")
            if detail:
                s.box("JawPad", (tip[0] - side * 0.1, tip[1] + (-0.18 if tip[1] > 0 else 0.18), -5.75),
                      (0.6, 0.2, 0.5), "warn")
    if far:
        return
    s.box("Visor", (0.0, 0.2, -1.54), (1.8, 0.6, 0.12), "window")
    if detail:
        s.box("VisorHood", (0.0, 0.68, -1.42), (2.2, 0.26, 0.6), "accent")
    s.cyl("Nozzle", (0.0, -0.3, 5.05), 0.66, 0.5, "dark", radius_top=0.52, segments=8)
    s.quad("Glow", [(-0.36, -0.66, 5.32), (0.36, -0.66, 5.32), (0.36, 0.06, 5.32), (-0.36, 0.06, 5.32)], "engine")
    s.box("Pack", (0.0, -2.05, 1.7), (2.4, 0.6, 3.2), "dark")
    if detail:
        s.box("Spine", (0.0, 1.42, 1.9), (0.5, 0.3, 4.0), "second")
        for side in (-1, 1):
            s.box("SideStripe", (side * 2.13, -0.3, 1.4), (0.1, 0.7, 2.2), "accent")
            s.box("PackLamp", (side * 0.8, -2.37, 0.5), (0.4, 0.06, 0.4), "window")
            s.box("Hardpoint", (side * 1.3, -2.1, 1.7), (0.35, 0.7, 2.4), "accent")
    s.collision([((0.0, -0.05, 0.0), (9.9, 4.9, 12.0))])
