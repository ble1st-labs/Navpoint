"""Forschungsstation (docs/station-design.md §7): a big parabolic dish tilted
towards the bay side, two lab rings around the core, sensor booms and a probe
launch ramp under the stern."""
import math

from stations import common

ACCENT = "#6C7BD9"

LAYOUT = {
    "decks": [(0.0, 0.0, -40.0)],
    "arms": [{"x0": 12.0, "x1": 182.0, "y": 0.0, "z": 8.0}],
    "turrets": [
        ("S", -45.0, 8.2, -30.0), ("S", 45.0, 8.2, -30.0),
        ("S", -45.0, -8.2, -30.0), ("S", 45.0, -8.2, -30.0),
    ],
    # Delivery apron on -X behind the deck, served by the two projectors.
    "containers": [(x, 0.0, 24.0, 0.0) for x in (-28.0, -42.0, -56.0, -70.0)],
    "projectors": [(-30.0, 3.0, 0.0, (0, 0, 1)), (-46.0, 3.0, 0.0, (0, 0, 1))],
    "hull": [
        ((-14.0, -46.0, 1.0), (14.0, 34.0, 29.0)),        # core
        ((-43.0, -23.0, -27.0), (43.0, -17.0, 57.0)),     # upper lab ring
        ((-32.0, -36.0, -16.0), (32.0, -32.0, 46.0)),     # lower lab ring
        ((-35.0, 8.0, -36.0), (35.0, 19.0, -4.0)),        # deck labs
        ((-44.0, 38.0, -4.0), (44.0, 80.0, 40.0)),        # dish
        ((-78.0, -9.0, 9.0), (-14.0, -6.0, 39.0)),        # apron
        ((-5.0, -47.0, 29.0), (5.0, -28.0, 100.0)),       # launch ramp
    ],
}

# Dish: vertex, opening axis (up and towards the bays), in-plane vectors.
TILT = math.radians(35.0)
VERTEX = (0.0, 52.0, 22.0)
AXIS = (0.0, math.cos(TILT), -math.sin(TILT))
SIDE = (1.0, 0.0, 0.0)
UP = (0.0, math.sin(TILT), math.cos(TILT))
RADIUS, DEPTH, SHELL = 45.0, 14.0, 1.6


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"
    core(s, detail, fine)
    dish(s, detail, fine)
    lab_ring(s, detail, fine, 41.0, -20.0, 2.8)
    lab_ring(s, detail, fine, 30.0, -34.0, 2.3)
    deck_labs(s, detail, fine)
    apron(s, detail, fine)
    sensor_boom(s, detail, fine)
    probe_boom(s, detail, fine)
    launch_ramp(s, detail, fine)


def on_dish(radius, phi, lift=0.0):
    """Point of the paraboloid, `lift` along the opening axis."""
    across, along = radius * math.cos(phi), radius * math.sin(phi)
    height = DEPTH * (radius / RADIUS) ** 2 + lift
    return tuple(VERTEX[i] + SIDE[i] * across + UP[i] * along + AXIS[i] * height for i in range(3))


def on_axis(height):
    return tuple(v + a * height for v, a in zip(VERTEX, AXIS))


def dish(s, detail, fine):
    sectors = 24 if detail else 16 if fine else 10
    radii = (4.0, 15.0, 26.0, 36.0, RADIUS) if detail else (4.0, 20.0, 34.0, RADIUS) if fine else (4.0, 26.0, RADIUS)
    step = 2.0 * math.pi / sectors
    for i in range(sectors):
        a, b = i * step, (i + 1) * step
        for ring, (r0, r1) in enumerate(zip(radii, radii[1:])):
            front = [on_dish(r0, a), on_dish(r0, b), on_dish(r1, b), on_dish(r1, a)]
            # One darker panel ring and accent marks on the outer ring.
            paint = "second" if ring == 1 else "hull"
            if r1 == RADIUS and i % (sectors // 4) == 0:
                paint = "accent"
            s.quad("DishFace", front, paint)
            back = [on_dish(r0, a, -SHELL), on_dish(r1, a, -SHELL), on_dish(r1, b, -SHELL), on_dish(r0, b, -SHELL)]
            s.quad("DishBack", back, "second")
        s.quad("DishLip", [on_dish(RADIUS, a), on_dish(RADIUS, b),
                           on_dish(RADIUS, b, -SHELL), on_dish(RADIUS, a, -SHELL)], "accent")
        if fine:
            s.between("DishRim", on_dish(RADIUS, a), on_dish(RADIUS, b), 1.0, "accent")
    s.between("DishHub", on_axis(-3.5), on_axis(1.4), 6.0, "dark")
    # Feed at the focus on four struts.
    focus = RADIUS * RADIUS / (4.0 * DEPTH)
    s.between("FeedHorn", on_axis(focus - 4.0), on_axis(focus + 2.0), 3.6, "second")
    s.between("FeedCap", on_axis(focus + 2.0), on_axis(focus + 4.0), 2.0, "accent")
    s.between("FeedEye", on_axis(focus - 5.0), on_axis(focus - 4.0), 2.2, "engine")
    for k in range(4):
        phi = math.pi / 4.0 + k * math.pi / 2.0
        s.between("FeedStrut", on_dish(RADIUS - 2.0, phi), on_axis(focus), 0.8, "second")
    if fine:
        s.between("FeedSpike", on_axis(1.0), on_axis(10.0), 0.7, "dark")
        # Ribs on the back of the shell.
        for k in range(8):
            phi = k * math.pi / 4.0
            for r0, r1 in zip((4.0, 24.0), (24.0, 43.0)):
                s.between("DishRib", on_dish(r0, phi, -SHELL - 0.6), on_dish(r1, phi, -SHELL - 0.6), 0.9, "dark")
    # Mount: a fork on the core plus struts to the lower and upper dish.
    s.cyl("Turntable", (0.0, 35.0, 16.0), 11.0, 3.0, "accent", axis="Y", segments=10)
    s.between("Column", (0.0, 34.0, 19.0), on_axis(-2.5), 4.0, "second")
    for side, phi in ((-1.0, math.pi), (1.0, 0.0)):
        s.between("Fork", (side * 8.0, 35.0, 17.0), on_dish(17.0, phi, -SHELL - 0.3), 2.0, "hull")
    s.between("BackStrut", (0.0, 34.0, 23.0), on_dish(29.0, math.pi / 2.0, -SHELL - 0.4), 1.4, "dark")
    s.between("FrontStrut", (0.0, 32.0, 6.0), on_dish(29.0, -math.pi / 2.0, -SHELL - 0.4), 1.4, "dark")


def core(s, detail, fine):
    s.cyl("Core", (0.0, -6.0, 15.0), 14.0, 80.0, "hull", axis="Y", segments=10)
    s.box("Neck", (0.0, 0.0, 2.0), (23.0, 14.0, 7.0), "second")
    for y in (-42.0, -12.0, 10.0, 30.0):
        s.cyl("CoreBand", (0.0, y, 15.0), 14.6, 1.8, "accent" if y == 10.0 else "second", axis="Y", segments=10)
    s.cyl("Observatory", (0.0, 22.0, 15.0), 15.6, 3.6, "canopy", axis="Y", segments=10)
    s.cyl("Keel", (0.0, -48.0, 15.0), 9.0, 5.0, "dark", axis="Y", segments=10)
    s.cyl("KeelGlow", (0.0, -48.0, 15.0), 9.4, 1.2, "engine", axis="Y", segments=10)
    for x in (-5.0, 5.0):
        s.between("KeelAntenna", (x, -50.0, 15.0), (x * 2.2, -68.0, 15.0), 0.4)
    if fine:
        for y in (-27.0, -6.0, 3.0, 16.0):
            for side in (-1, 1):
                s.window_row(side * 13.95, y, 11.0, 19.0, side, skip=9)
        for x in (-7.0, 0.0, 7.0):
            for y in (16.0, 27.0):
                s.box("CoreWindow", (x, y, 15.0 + (13.6 if x == 0.0 else 12.0)), (2.4, 1.4, 1.0), "window")


def lab_ring(s, detail, fine, radius, y, tube):
    """Ring of laboratory segments on four spokes."""
    count = 16 if fine else 8
    step = 2.0 * math.pi / count
    point = lambda angle, r: (math.cos(angle) * r, y, 15.0 + math.sin(angle) * r)
    for i in range(count):
        a, b = i * step, (i + 1) * step
        s.between("Ring", point(a, radius), point(b, radius), tube, "hull" if i % 4 else "accent")
        mid = (a + b) / 2.0
        out = radius * math.cos(step / 2.0) + tube * 0.92
        if fine and i % 4:
            s.box("RingWindow", point(mid, out), (1.1, 1.0, 1.1), "window")
        if detail:
            s.cyl("RingJoint", (point(a, radius)[0], y, point(a, radius)[2]), tube + 0.4, 1.6, "second",
                  axis="Y", segments=8)
    for k in range(4):
        angle = math.pi / 4.0 + k * math.pi / 2.0
        s.between("Spoke", point(angle, 12.0), point(angle, radius - 0.5), 1.2, "second")


def deck_labs(s, detail, fine):
    for side in (-1.0, 1.0):
        x = side * 24.0
        s.cyl("Lab", (x, 13.0, -20.0), 6.0, 30.0, "hull", axis="Z", segments=10)
        for z in (-33.0, -7.0):
            s.cyl("LabCap", (x, 13.0, z), 6.4, 2.4, "accent", axis="Z", segments=10)
        s.box("LabFoot", (x, 8.4, -20.0), (8.0, 1.6, 26.0), "dark")
        if fine:
            for z in (-28.0, -22.0, -16.0, -10.0):
                for edge in (-1.0, 1.0):
                    s.box("LabWindow", (x + edge * 5.75, 13.5, z), (0.4, 1.4, 2.4), "window")
    s.box("LabBridge", (0.0, 11.0, -10.0), (38.0, 4.0, 6.0), "second")
    s.box("BridgeGlass", (0.0, 11.8, -13.1), (20.0, 1.4, 0.3), "canopy")
    s.box("DeckEdge", (0.0, 8.3, -38.5), (102.0, 0.8, 2.0), "accent")
    if detail:
        for x, z, top in ((-8.0, -26.0, 22.0), (0.0, -31.0, 18.0), (8.0, -24.0, 20.0)):
            s.between("Instrument", (x, 7.8, z), (x, top, z), 0.4)
            s.box("InstrumentHead", (x, top, z), (2.0, 1.2, 2.0), "accent")


def apron(s, detail, fine):
    s.box("Apron", (-45.0, -7.3, 24.0), (66.0, 2.8, 30.0), "second")
    s.box("ApronEdge", (-45.0, -7.3, 39.2), (66.0, 1.4, 0.6), "warn")
    for x in (-72.0, -50.0, -30.0):
        s.between("ApronBrace", (x, -8.0, 14.0), (-11.0, -28.0, 15.0), 1.2, "dark")
    s.box("ApronRoot", (-13.0, -6.5, 14.0), (6.0, 5.0, 22.0), "dark")
    s.box("ApronBeam", (-45.0, -8.2, 6.0), (6.0, 2.0, 14.0), "dark")
    if detail:
        for x in (-77.0, -63.0, -49.0, -35.0, -21.0):
            s.box("ApronLamp", (x, -5.6, 38.2), (0.8, 0.8, 0.8), "engine")


def truss(s, detail, fine, x0, x1, y, z):
    """Flat lattice along X."""
    for dy in (-1.3, 1.3):
        s.between("BoomChord", (x0, y + dy, z), (x1, y + dy, z), 0.7, "second")
    bays = 10 if fine else 4
    step = (x1 - x0) / bays
    for i in range(bays + 1):
        x = x0 + i * step
        s.between("BoomPost", (x, y - 1.3, z), (x, y + 1.3, z), 0.45, "dark")
        if fine and i < bays:
            sign = 1.0 if i % 2 == 0 else -1.0
            s.between("BoomBrace", (x, y - sign * 1.3, z), (x + step, y + sign * 1.3, z), 0.35, "dark")


def sensor_boom(s, detail, fine):
    truss(s, detail, fine, -12.0, -122.0, 24.0, 15.0)
    s.between("BoomStay", (-9.0, 33.0, 15.0), (-70.0, 25.0, 15.0), 0.35, "dark")
    # Head: instrument box with a small dish looking forward and whip aerials.
    s.box("SensorHead", (-126.0, 24.0, 15.0), (10.0, 9.0, 11.0), "hull")
    s.box("SensorBand", (-126.0, 24.0, 15.0), (10.4, 1.8, 11.4), "accent")
    s.cyl("SensorDish", (-126.0, 24.0, 7.6), 8.0, 3.6, "second", segments=10, radius_top=3.0)
    s.cyl("SensorEye", (-126.0, 24.0, 5.6), 2.0, 0.6, "engine", segments=8)
    for dy in (-1, 1):
        s.between("Whip", (-129.0, 24.0 + dy * 4.0, 15.0), (-140.0, 24.0 + dy * 16.0, 15.0), 0.35)
    for x, paint in ((-56.0, "accent"), (-90.0, "second")):
        s.box("SensorPod", (x, 24.0, 15.0), (7.0, 6.0, 6.0), paint)
        s.cyl("PodLens", (x, 24.0, 11.6), 2.0, 1.0, "canopy", segments=8)
        if fine:
            s.between("PodAerial", (x, 26.0, 15.0), (x, 36.0, 15.0), 0.3)


def probe_boom(s, detail, fine):
    truss(s, detail, fine, 8.0, 92.0, -41.0, 15.0)
    s.cyl("Magnetometer", (95.0, -41.0, 15.0), 4.5, 8.0, "hull", axis="X", segments=10)
    s.cyl("MagnetBand", (95.0, -41.0, 15.0), 4.9, 1.8, "accent", axis="X", segments=10)
    s.cyl("MagnetTip", (100.2, -41.0, 15.0), 2.6, 2.6, "engine", axis="X", segments=8, radius_top=1.0)
    for dz in (-1, 1):
        s.between("ProbeWhip", (95.0, -41.0, 15.0 + dz * 4.0), (103.0, -41.0, 15.0 + dz * 17.0), 0.35)
    if fine:
        s.box("BoomPod", (52.0, -41.0, 15.0), (8.0, 5.0, 5.0), "second")
        s.between("BoomDrop", (52.0, -43.0, 15.0), (52.0, -54.0, 15.0), 0.35)


def launch_ramp(s, detail, fine):
    """Twin rails rising towards the stern with probes ready to go."""
    start, end = (-44.0, 18.0), (-30.0, 100.0)
    at = lambda z: start[0] + (end[0] - start[0]) * (z - start[1]) / (end[1] - start[1])
    for x in (-4.6, 4.6):
        s.between("Rail", (x, start[0], start[1]), (x, end[0], end[1]), 1.3, "second")
    for i in range(9 if fine else 4):
        z = 30.0 + i * (8.6 if fine else 22.0)
        s.box("Tie", (0.0, at(z) - 0.6, z), (12.4, 0.9, 2.0), "warn" if i % 2 == 0 else "dark")
    s.box("Catapult", (0.0, at(28.0) + 0.6, 29.0), (13.0, 6.0, 8.0), "dark")
    s.between("RampStay", (0.0, -36.0, 22.0), (0.0, at(76.0) - 1.0, 76.0), 0.6, "dark")
    for z in (60.0, 86.0):
        s.between("ProbeBody", (0.0, at(z - 6.0) + 2.4, z - 6.0), (0.0, at(z + 5.0) + 2.4, z + 5.0), 1.9, "hull")
        s.between("ProbeNose", (0.0, at(z + 5.0) + 2.4, z + 5.0), (0.0, at(z + 8.0) + 2.4, z + 8.0), 1.0, "accent")
        s.box("ProbeFins", (0.0, at(z - 5.0) + 2.4, z - 5.0), (7.0, 0.4, 2.6), "accent")
        s.box("ProbeJet", (0.0, at(z - 7.0) + 2.4, z - 6.8), (1.8, 1.8, 1.2), "engine")
        s.box("ProbeSled", (0.0, at(z) + 0.7, z), (6.0, 1.2, 4.0), "dark")
    for x in (-4.6, 4.6):
        s.box("RampLamp", (x, end[0] + 0.6, end[1]), (1.4, 1.4, 1.4), "engine")
