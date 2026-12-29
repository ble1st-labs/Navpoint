"""Zisterne (160 u, class L): bow block, three pairs of spherical tanks on a
slim pipe spine and the stern with the tank bay, a deck bay for one small ship."""

ASSET_ID = "ship.concept.24.tanker"
NAME = "Zisterne"
GROUP = "fleet_v3"
ACCENT = "#D9A521"
CLASS = "L"

TANK_X, TANK_R, TANK_Z = 12.5, 9.5, (-39.0, -17.5, 4.0)
BAY_TOP, BAY_Z = 8.0, 40.0

LAYOUT = {
    "turrets": [(-14.0, 8.0, -64.0), (14.0, 8.0, -64.0), (-14.0, 8.0, 64.0), (14.0, 8.0, 64.0)],
    "projectors": [
        {"at": (0.0, -1.5, -80.0), "facing": (0, 0, -1), "radius": 1.4},
        {"at": (-19.0, 1.0, -69.0), "facing": (-1, 0, 0), "radius": 1.2},
        {"at": (19.0, 1.0, -69.0), "facing": (1, 0, 0), "radius": 1.2},
        {"at": (0.0, 8.0, -69.0), "facing": (0, 1, 0), "radius": 1.6},
        {"at": (0.0, -3.0, -17.5), "facing": (0, -1, 0), "radius": 1.0},
        {"at": (-23.3, 3.0, 52.0), "facing": (-1, 0, 0), "radius": 1.2},
        {"at": (23.3, 3.0, 52.0), "facing": (1, 0, 0), "radius": 1.2},
        {"at": (0.0, -10.0, 40.0), "facing": (0, -1, 0), "radius": 1.6},
        {"at": (0.0, 3.6, 76.0), "facing": (0, 0, 1), "radius": 1.1},
    ],
    "drones": [
        {"kind": "grab", "at": (-19.0, -1.0, -60.0), "out": (-1, 0, 0)},
        {"kind": "grab", "at": (19.0, -1.0, -60.0), "out": (1, 0, 0)},
    ],
    "bays": [{"type": "deck", "centre": (0.0, BAY_TOP, BAY_Z)}],
}


def tank(s, x, z):
    """Faceted sphere with an equator band, a top hatch and its cradle."""
    profile = ((-1.0, 0.42), (-0.8, 0.72), (-0.42, 1.0), (0.42, 1.0), (0.8, 0.72), (1.0, 0.42))
    if s.lod == "LOD2":
        profile = (profile[0], profile[2], profile[3], profile[5])
    r = TANK_R
    s.loft("Tank", [(z + at * r, width * r, -width * r, width * r, 0.45 * width * r, x) for at, width in profile])
    s.loft("TankBand", [(z + at, r + 0.18, -r - 0.18, r + 0.18, 0.45 * r + 0.08, x) for at in (-1.0, 1.0)],
           "accent")
    if s.lod == "LOD2":
        return
    s.cyl("TankHatch", (x, r + 0.15, z - 3.0), 1.4, 0.4, "dark", axis="Y", segments=8)
    side = 1 if x > 0 else -1
    s.box("Cradle", (side * 3.2, 0.0, z), (1.6, 4.0, 6.0), "dark")


def build(s):
    from ships import common

    detail, near = s.lod == "LOD0", s.lod != "LOD2"
    bow = [(-80.0, 7.0, -6.0, 3.0, 2.0), (-72.0, 19.0, -10.0, 8.0, 3.5), (-54.0, 19.0, -10.0, 8.0, 3.5),
           (-50.0, 13.0, -8.0, 6.0, 3.0)]
    s.loft("BowBlock", bow)
    if near:
        s.loft("BowBelt", [(-55.8, 19.15, -10.15, 8.15, 3.55), (-54.2, 19.15, -10.15, 8.15, 3.55)], "accent")

    # Pipe spine with the tanks and the cross frames between them.
    s.loft("Spine", [(-51.0, 2.8, -3.0, 3.0, 0.8), (17.0, 2.8, -3.0, 3.0, 0.8)], "second")
    for x in (-TANK_X, TANK_X):
        for z in TANK_Z:
            tank(s, x, z)
    for z in (-49.4, -28.25, -6.75, 14.9) if near else ():
        s.box("Frame", (0.0, 0.0, z), (9.0, 7.0, 1.4), "dark")
    s.cyl("Manifold", (0.0, 6.2, -17.0), 1.5, 68.0, "hull", segments=8)
    if s.lod != "LOD2":
        for z in (-49.4, -28.25, -6.75, 14.9):
            s.box("ManifoldPost", (0.0, 4.2, z), (1.2, 2.4, 1.0), "dark")
            s.cyl("ManifoldCollar", (0.0, 6.2, z), 1.9, 1.2, "accent", segments=8)
        for side in (-1, 1):
            s.cyl("FeedPipe", (side * 2.2, -3.6, -17.0), 0.7, 68.0, "dark", segments=6)

    # Stern: front bulkhead, the tank bay and the engine section.
    s.loft("SternFront", [(15.8, 14.0, -8.0, 5.0, 3.0), (19.0, 23.3, -10.0, 8.0, 3.0),
                          (21.0, 23.3, -10.0, 8.0, 3.0)])
    common.deck_bay(s, 0.0, BAY_TOP, BAY_Z)
    s.loft("Belly", [(20.8, 20.0, -10.0, -4.45, 2.0), (59.2, 20.0, -10.0, -4.45, 2.0)])
    for side in (-1, 1) if near else ():
        s.loft("Sponson", [(z, 2.3, -7.0, -1.95, 1.0, side * 21.0) for z in (20.8, 59.2)], "second")
    stern = [(59.0, 23.3, -10.0, 8.0, 3.0), (66.0, 23.3, -10.0, 8.0, 3.0), (72.5, 18.5, -10.0, 8.0, 3.5),
             (76.0, 14.0, -7.0, 6.0, 3.0)]
    s.loft("EngineBlock", stern)
    for x in (-9.0, -3.0, 3.0, 9.0):
        if near:
            s.cyl("MainNozzle", (x, -2.0, 77.4), 2.8, 3.0, "dark", radius_top=2.1)
        s.cyl("MainGlow", (x, -2.0, 79.0), 1.7, 0.3, "engine")
    for side in (-1, 1):
        if near:
            s.box("HazardStripe", (side * 23.34, 6.4, 40.0), (0.14, 0.8, 37.0), "accent")
            s.box("TransferPort", (side * 23.34, -0.2, 40.0), (0.12, 4.0, 5.0), "dark")
        for y in (1.6, 4.6):
            s.window_row(side * 23.36, y, 30.5, 36.0, side, skip=5)
            s.window_row(side * 23.36, y, 44.0, 49.5, side, skip=5)
    for y in (-4.6, 2.6, 5.6):
        s.windows_on_loft(bow, y, -66.0, -55.8, skip=4)

    # Small bridge behind the bow turrets, capsules on both deck ends.
    if near:
        s.loft("BridgeBase", [(-56.8, 4.0, 7.9, 8.8, 0.3), (-55.4, 5.4, 7.9, 9.4, 0.4),
                              (-51.0, 4.4, 5.9, 9.4, 0.4)], "second")
    s.loft("BridgeGlass", [(-57.0, 3.0, 8.7, 9.2, 0.1), (-55.2, 4.2, 9.3, 11.6, 0.8),
                           (-53.0, 4.2, 9.3, 11.6, 0.8)], "canopy")
    if near:
        s.loft("BridgeRoof", [(-53.1, 4.4, 9.3, 11.9, 0.8), (-51.0, 3.2, 8.8, 10.8, 0.5)])
    s.box("CapsuleBay", (0.0, 8.02, -62.0), (7.0, 0.14, 10.0), "dark")
    s.box("CapsuleBay", (0.0, 8.02, 67.4), (7.0, 0.14, 10.0), "dark")
    s.rcs((19.6, -5.0, -56.5), (21.6, -5.0, 66.5), 1.6)
    if detail:
        for side in (-1, 1):
            s.box("BowStripe", (side * 19.06, -5.6, -63.0), (0.14, 0.9, 14.0), "accent")
            s.between("Mast", (side * 4.0, 9.0, -51.8), (side * 5.0, 16.0, -50.0), 0.22)
            for z in TANK_Z:
                s.between("FeedArm", (side * 0.8, 6.2, z + 4.0), (side * (TANK_X - 3.0), TANK_R - 0.1, z + 3.0), 0.5)
        for z in (62.5, 66.0, 69.5):
            for x in (-8.0, 8.0):
                s.box("Radiator", (x, 8.2, z), (4.6, 0.5, 1.6), "dark")
    s.collision([((0, -1, -65), (37, 18, 30)), ((-TANK_X, 0, -17.5), (18, 18, 62)), ((TANK_X, 0, -17.5), (18, 18, 62)),
                 ((0, 0, -17), (6, 14, 66)), ((0, -6.2, 40), (43, 7.6, 40)), ((-19.9, 3, 40), (6.8, 10, 38)),
                 ((19.9, 3, 40), (6.8, 10, 38)), ((0, -1, 18.6), (46, 18, 4.8)), ((0, -1, 68), (43, 18, 18))])
