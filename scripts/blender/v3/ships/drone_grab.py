"""Greiferdrohne: four jointed arms reach forward with emitter heads, the
four-point tractor grip; the space between them stays open."""
from __future__ import annotations

ASSET_ID = "drone.v3.grab"
NAME = "Greiferdrohne"
GROUP = "drones"
ACCENT = "#3F9E6B"
CLASS = "drone"
LAYOUT = {}


def beam(s, start, end, radius, paint):
    """Open square tube, eight triangles: arms of the far level."""
    corners = ((-radius, -radius), (radius, -radius), (radius, radius), (-radius, radius))
    # Wound outwards for a beam running towards -Z.
    if end[2] > start[2]:
        start, end = end, start
    vertices = [(p[0] + x, p[1] + y, p[2]) for p in (start, end) for x, y in corners]
    faces = [(i, i + 4, (i + 1) % 4 + 4, (i + 1) % 4) for i in range(4)]
    s.mesh("Beam", vertices, faces, paint)


def lens(s, x, y, z, half):
    """Flat glowing square facing forward, for the reduced levels."""
    s.quad("Lens", [(x + half, y - half, z), (x - half, y - half, z), (x - half, y + half, z),
                    (x + half, y + half, z)], "engine")


def build(s):
    far = s.lod == "LOD2"
    detail = s.lod == "LOD0"
    hub = [(-0.3, 0.5, -0.4, 0.4, 0.18), (0.4, 0.85, -0.66, 0.66, 0.28), (1.6, 0.85, -0.66, 0.66, 0.28),
           (2.2, 0.52, -0.42, 0.42, 0.15)]
    # The far level keeps the length of the hub with just two sections.
    s.loft("Hub", [(-0.3, *hub[2][1:]), (2.2, *hub[2][1:])] if far else hub)
    for sx in (-1, 1):
        for sy in (-1, 1):
            shoulder = (sx * 0.62, sy * 0.42, 0.55)
            elbow = (sx * 1.6, sy * 0.68, -0.35)
            wrist = (sx * 1.52, sy * 0.62, -1.6)
            head = (sx * 1.52, sy * 0.62)
            if far:
                beam(s, shoulder, elbow, 0.17, "second")
                beam(s, elbow, wrist, 0.14, "second")
                s.box("Head", (*head, -1.95), (0.64, 0.64, 0.7), "accent")
                continue
            s.between("UpperArm", shoulder, elbow, 0.17, "second")
            s.between("ForeArm", elbow, wrist, 0.13, "hull")
            s.cyl("Head", (*head, -1.83), 0.34, 0.6, "accent", segments=8)
            if detail:
                s.box("Elbow", elbow, (0.38, 0.38, 0.42), "dark")
                s.box("Shoulder", shoulder, (0.36, 0.32, 0.5), "dark")
                s.cyl("HeadRim", (*head, -2.18), 0.27, 0.12, "dark", segments=8)
                s.cyl("HeadLens", (*head, -2.27), 0.17, 0.06, "engine", segments=8)
            else:
                lens(s, *head, -2.14, 0.22)
    if far:
        return
    s.loft("Band", [(0.75, 0.88, -0.69, 0.69, 0.29), (1.2, 0.88, -0.69, 0.69, 0.29)], "accent")
    s.cyl("Eye", (0.0, 0.0, -0.38), 0.34, 0.18, "dark", segments=8)
    if detail:
        s.cyl("EyeLens", (0.0, 0.0, -0.49), 0.18, 0.06, "window", segments=8)
    for side in (-1, 1):
        s.cyl("Nozzle", (side * 0.3, 0.0, 2.25), 0.22, 0.36, "dark", radius_top=0.17, segments=8)
        if detail:
            s.cyl("Glow", (side * 0.3, 0.0, 2.44), 0.13, 0.06, "engine", segments=8)
        else:
            x = side * 0.3
            s.quad("Glow", [(x - 0.13, -0.13, 2.44), (x + 0.13, -0.13, 2.44), (x + 0.13, 0.13, 2.44),
                            (x - 0.13, 0.13, 2.44)], "engine")
    if detail:
        s.box("TopPlate", (0.0, 0.72, 1.45), (0.8, 0.14, 0.55), "second")
        for side in (-1, 1):
            s.box("Vent", (side * 0.86, 0.0, 1.55), (0.1, 0.6, 0.45), "dark")
        s.box("Keel", (0.0, -0.73, 0.9), (0.6, 0.14, 1.3), "dark")
    s.collision([((0.0, 0.0, 0.0), (3.7, 1.9, 4.7))])
