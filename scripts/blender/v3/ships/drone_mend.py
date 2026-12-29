"""Flickdrohne: two long welding arms close like pincers in front of a short
body that carries two gas bottles."""
from __future__ import annotations

ASSET_ID = "drone.v3.mend"
NAME = "Flickdrohne"
GROUP = "drones"
ACCENT = "#D4A93A"
CLASS = "drone"
LAYOUT = {}


def beam(s, start, end, radius, paint):
    """Open square tube, eight triangles: arms of the far level."""
    corners = ((-radius, -radius), (radius, -radius), (radius, radius), (-radius, radius))
    if end[2] > start[2]:
        start, end = end, start
    vertices = [(p[0] + x, p[1] + y, p[2]) for p in (start, end) for x, y in corners]
    faces = [(i, i + 4, (i + 1) % 4 + 4, (i + 1) % 4) for i in range(4)]
    s.mesh("Beam", vertices, faces, paint)


def build(s):
    far = s.lod == "LOD2"
    detail = s.lod == "LOD0"
    body = [(-0.45, 0.5, -0.52, 0.4, 0.2), (0.15, 0.82, -0.74, 0.55, 0.3), (1.45, 0.82, -0.74, 0.55, 0.3),
            (2.0, 0.55, -0.52, 0.32, 0.15)]
    s.loft("Body", [body[0], body[2]] if far else body)
    for side in (-1, 1):
        # Gas bottles.
        if far:
            s.box("Bottle", (side * 0.42, 0.66, 1.05), (0.6, 0.6, 2.1), "accent")
        else:
            s.cyl("Bottle", (side * 0.42, 0.66, 1.05), 0.33, 1.7, "accent", segments=8)
            for end in (-1, 1) if detail else (-1,):
                s.cyl("BottleCap", (side * 0.42, 0.66, 1.05 + end * 0.97), 0.3 if end < 0 else 0.22, 0.24, "dark",
                      segments=8)
        shoulder = (side * 0.72, -0.05, 0.35)
        elbow = (side * 1.74, 0.5, -0.75)
        wrist = (side * 1.05, -0.05, -1.85)
        tip = (side * 0.32, -0.3, -2.4)
        if far:
            beam(s, shoulder, elbow, 0.18, "accent")
            beam(s, elbow, wrist, 0.15, "hull")
            beam(s, wrist, tip, 0.15, "dark")
            s.box("Arc", tip, (0.28, 0.28, 0.2), "engine")
            continue
        s.between("UpperArm", shoulder, elbow, 0.18, "accent")
        s.between("ForeArm", elbow, wrist, 0.14, "hull")
        s.box("Elbow", elbow, (0.42, 0.42, 0.42), "dark")
        if detail:
            s.box("Wrist", wrist, (0.36, 0.36, 0.36), "accent")
        s.between("Torch", wrist, (side * 0.45, -0.25, -2.3), 0.17, "dark")
        s.between("TorchTip", (side * 0.45, -0.25, -2.3), tip, 0.08, "accent")
        s.box("Arc", tip, (0.22, 0.22, 0.2), "engine")
        if detail:
            s.box("Shoulder", shoulder, (0.34, 0.44, 0.5), "dark")
            s.between("Hose", (side * 0.5, 0.55, 0.15), (side * 1.55, 0.62, -0.7), 0.07, "dark")
    if far:
        return
    s.box("Visor", (0.0, 0.14, -0.47), (0.66, 0.26, 0.1), "window")
    if detail:
        s.box("VisorHood", (0.0, 0.36, -0.42), (0.86, 0.14, 0.3), "accent")
    s.cyl("Nozzle", (0.0, -0.1, 2.14), 0.32, 0.34, "dark", radius_top=0.25, segments=8)
    if detail:
        s.cyl("Glow", (0.0, -0.1, 2.33), 0.19, 0.06, "engine", segments=8)
    else:
        s.quad("Glow", [(-0.19, -0.29, 2.32), (0.19, -0.29, 2.32), (0.19, 0.09, 2.32), (-0.19, 0.09, 2.32)], "engine")
    s.box("Pack", (0.0, -0.82, 0.8), (0.9, 0.22, 1.3), "dark")
    if detail:
        for side in (-1, 1):
            s.box("SideStripe", (side * 0.84, -0.1, 0.8), (0.08, 0.34, 1.2), "accent")
            s.box("Vent", (side * 0.83, -0.4, 1.0), (0.08, 0.14, 0.8), "dark")
    s.collision([((0.0, 0.05, 0.0), (3.9, 1.9, 4.8))])
