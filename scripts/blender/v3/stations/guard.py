"""Wache (docs/station-design.md I): an armoured fortress block with four
stacked bay decks in front, four booms that carry the heavy turrets high above
the arms, a third arm on a keel pylon below and ammunition terraces aft."""
from stations import common

ACCENT = "#3A5A8C"

FACE = -60.0
# Boom ends of the heavy turrets.
BOOMS = [(sx, sz) for sx in (-1, 1) for sz in (-1, 1)]

LAYOUT = {
    # Bottom deck first, so that the bay numbers rise 1..8.
    "decks": [(0.0, y, FACE) for y in (-24.0, -8.0, 8.0, 24.0)],
    "arms": [
        {"x0": 50.0, "x1": 252.0, "y": 0.0, "z": 0.0},
        {"x0": -50.0, "x1": -252.0, "y": 0.0, "z": 0.0},
        {"x0": 0.0, "x1": -200.0, "y": -56.0, "z": 52.0},
    ],
    "turrets": (
        [("L", sx * 110.0, 48.0, sz * 60.0) for sx, sz in BOOMS]
        + [("M", sx * 70.0, 20.0, 0.0) for sx in (-1, 1)]
        + [("M", sx * 36.0, -40.2, 0.0) for sx in (-1, 1)]
        + [("M", 0.0, -40.2, sz * 30.0) for sz in (-1, 1)]
        + [("S", sx * 20.0, 44.2, sz * 20.0) for sx, sz in BOOMS]
        + [("S", sx * 58.0, -23.2, sz * 30.0) for sx, sz in BOOMS]
    ),
    # Ammunition on two terraces aft, the delivery side.
    "containers": (
        [(x, 8.0, 74.0, 0) for x in (-33.0, -11.0, 11.0, 33.0)]
        + [(x, -22.0, 94.0, 0) for x in (-33.0, -11.0, 11.0, 33.0)]
    ),
    "projectors": [(sx * 30.0, 23.0, 60.0, (0, 0, 1)) for sx in (-1, 1)],
    "hull": (
        [((-50.0, -40.0, -21.0), (50.0, 40.0, 60.0)),
         ((-63.0, -38.0, -62.0), (-52.0, 38.0, -20.0)),
         ((52.0, -38.0, -62.0), (63.0, 38.0, -20.0)),
         ((-52.0, 32.0, -62.0), (52.0, 39.0, -20.0)),
         ((-52.0, -39.0, -62.0), (52.0, -32.0, -20.0)),
         ((-46.0, -1.0, 60.0), (46.0, 2.0, 88.0)),
         ((-46.0, -31.0, 60.0), (46.0, -28.0, 108.0)),
         ((-9.0, 44.0, -12.0), (9.0, 60.0, 12.0)),
         ((-7.0, -62.0, 45.0), (7.0, -40.0, 59.0))]
        + [((sx * 110.0 - 11.0, 40.0, sz * 60.0 - 11.0), (sx * 110.0 + 11.0, 48.0, sz * 60.0 + 11.0))
           for sx, sz in BOOMS]
    ),
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    detail = s.lod == "LOD0"
    fine = s.lod != "LOD2"

    # Armoured block with bevelled faces.
    s.loft("Keep", [(-21.0, 46.0, -34.0, 34.0, 10.0), (-10.0, 50.0, -40.0, 40.0, 10.0),
                    (48.0, 50.0, -40.0, 40.0, 10.0), (60.0, 44.0, -34.0, 34.0, 10.0)], "hull")

    # Fleet colours: two armour belts around the block.
    for z in (-6.0, 46.0):
        s.loft("Belt", [(z, 50.5, -40.5, 40.5, 10.2), (z + 6.0 if z < 0 else z + 2.0, 50.5, -40.5, 40.5, 10.2)],
               "accent")

    # Front armour around the gate stack: cheeks, brow and sill.
    for side in (-1, 1):
        s.loft("Cheek", [(-63.0, 5.0, -33.0, 33.0, 3.0, side * 57.0), (-52.0, 6.4, -38.0, 38.0, 4.0, side * 57.6),
                         (-18.0, 6.4, -38.0, 38.0, 4.0, side * 57.6)], "second")
        s.box("CheekStripe", (side * 57.6, 0.0, -63.1), (3.0, 56.0, 0.3), "accent")
    for low, high in ((31.8, 39.0), (-39.0, -31.8)):
        s.loft("Brow", [(-64.0, 50.0, low + 1.5, high - 1.5, 1.5), (-55.0, 54.0, low, high, 2.5),
                        (-19.0, 54.0, low, high, 2.5)], "second")
    s.box("BrowStripe", (0.0, 35.4, -64.1), (90.0, 1.4, 0.3), "accent")
    # Armour ribs beside the bay numbers and at the outer edges.
    for x in (-46.0, -8.5, 8.5, 46.0):
        s.box("GateRib", (x, 0.0, FACE - 0.9), (2.4, 64.4, 2.0), "dark")

    # Roof: citadel plate for the light turrets, command tower, mast.
    s.loft("Citadel", [(-32.0, 24.0, 39.0, 44.0, 2.0), (-26.0, 30.0, 39.0, 44.0, 2.0),
                       (26.0, 30.0, 39.0, 44.0, 2.0), (32.0, 24.0, 39.0, 44.0, 2.0)], "second")
    s.loft("Tower", [(-12.0, 6.0, 43.0, 54.0, 2.0), (-5.0, 10.0, 43.0, 58.0, 3.0),
                     (10.0, 10.0, 43.0, 58.0, 3.0), (13.0, 8.0, 43.0, 56.0, 3.0)], "hull")
    s.box("TowerGlass", (0.0, 52.5, 2.5), (20.3, 2.2, 14.0), "canopy")
    s.cyl("Mast", (0.0, 61.0, 4.0), 0.9, 8.0, "dark", axis="Y", segments=6)
    # Shield on the tower front.
    s.box("Shield", (0.0, 48.5, -12.3), (7.0, 6.0, 0.8), "accent")
    s.box("ShieldBar", (0.0, 48.5, -12.8), (1.2, 4.6, 0.3), "warn")
    s.box("ShieldBar", (0.0, 49.6, -12.85), (5.0, 1.2, 0.3), "warn")
    # Blue and amber beacons.
    s.box("BeaconBar", (0.0, 58.3, -2.0), (16.0, 0.8, 2.4), "dark")
    s.box("BeaconBlue", (6.5, 59.5, -2.0), (2.6, 1.8, 2.2), "engine")
    s.box("BeaconAmber", (-6.5, 59.5, -2.0), (2.6, 1.8, 2.2), "warn")
    s.box("MastLamp", (0.0, 65.4, 4.0), (1.4, 1.2, 1.4), "engine")

    # Four booms with armoured drums under the heavy turrets.
    for sx, sz in BOOMS:
        x, z = sx * 110.0, sz * 60.0
        points = [(sx * 30.0, sz * 8.0), (sx * 48.0, sz * 36.0), (x - sx * 4.0, z + sz * 8.0),
                  (x + sx * 6.0, z - sz * 6.0)]
        if sx * sz < 0:
            points.reverse()
        s.plate("Boom", points, 42.5, 7.6 + 0.1 * sz, "second")
        s.between("BoomSpine", (sx * 40.0, 46.3, sz * 22.0), (x - sx * 9.0, 46.3, z - sz * 4.0), 1.6, "accent")
        s.between("BoomStrut", (sx * 47.0, 20.0, sz * 30.0), (x - sx * 6.0, 41.0, z - sz * 3.0), 2.4, "second")
        s.cyl("Drum", (x, 43.9, z), 11.0, 7.6, "hull", axis="Y", segments=8)
        s.cyl("DrumBand", (x, 43.0, z), 11.5, 1.6, "accent", axis="Y", segments=8)
        s.cyl("DrumBase", (x, 39.0, z), 7.0, 3.0, "dark", axis="Y", segments=8)
        s.box("DrumLamp", (x + sx * 11.4, 45.5, z), (0.8, 1.0, 1.6), "engine")

    # Sponsons of the medium and light turrets on the flanks.
    for side in (-1, 1):
        s.box("MediumSponson", (side * 62.0, 16.0, -1.5), (28.0, 7.6, 15.0), "second")
        s.between("SponsonBrace", (side * 48.0, 8.0, -4.0), (side * 72.0, 13.0, -4.0), 1.6)
        for sz in (-1, 1):
            s.box("LightSponson", (side * 56.0, -19.8, sz * 30.0), (16.0, 6.4, 11.0), "second")
        s.box("FlankArmour", (side * 49.6, -8.0, 22.0), (2.4, 12.0, 40.0), "second")
        s.box("ArmRoot", (side * 51.0, 0.0, 0.0), (4.0, 15.0, 17.0), "dark")

    # Keel under the block and the pylon of the third arm.
    s.loft("Keel", [(-6.0, 8.0, -44.0, -38.0, 2.0), (6.0, 10.0, -47.0, -38.0, 3.0),
                    (44.0, 10.0, -47.0, -38.0, 3.0)], "dark")
    s.box("Pylon", (0.0, -47.0, 52.0), (13.0, 29.0, 13.0), "hull")
    s.box("PylonBand", (0.0, -45.0, 52.0), (13.6, 2.0, 13.6), "accent")
    s.box("PylonFoot", (0.0, -63.0, 52.0), (10.0, 3.6, 10.0), "second")

    # Ammunition terraces aft.
    s.box("UpperTerrace", (0.0, 0.5, 72.0), (92.0, 3.2, 32.0), "second")
    s.box("LowerTerrace", (0.0, -29.5, 82.0), (92.0, 3.2, 52.0), "second")
    for side in (-1, 1):
        s.box("TerracePost", (side * 43.0, -14.0, 85.0), (3.0, 29.0, 3.0), "dark")
        s.between("TerraceBrace", (side * 43.0, -28.0, 106.0), (side * 43.0, -1.0, 86.0), 1.0, "dark")
        s.box("TerraceEdge", (side * 45.4, 2.6, 72.0), (1.0, 1.0, 31.0), "warn")
        s.box("TerraceEdge", (side * 45.4, -27.4, 82.0), (1.0, 1.0, 51.0), "warn")
        s.box("ProjectorHood", (side * 30.0, 27.5, 60.8), (9.0, 1.6, 2.4), "second")

    if not fine:
        return
    # Few, narrow windows.
    for side in (-1, 1):
        for y in (8.0, 24.0):
            s.window_row(side * 50.06, y, 14.0, 42.0, side, skip=3)
    for x in (-6.0, -2.0, 2.0, 6.0):
        s.box("RearSlit", (x, 24.0, 60.05), (2.0, 0.8, 0.2), "window")
    # Searchlights on the brow and at the rear of the citadel.
    for x, y, z, way in ((-42.0, 40.0, -56.0, -1), (42.0, 40.0, -56.0, -1), (-18.0, 45.0, 30.0, 1),
                         (18.0, 45.0, 30.0, 1)):
        s.box("LightFoot", (x, y - 0.6, z), (1.4, 2.0, 1.4), "dark")
        s.cyl("Searchlight", (x, y + 1.4, z), 1.8, 2.6, "second", segments=8)
        s.cyl("SearchLens", (x, y + 1.4, z + way * 1.45), 1.3, 0.3, "window", segments=8)
    # Magazine doors behind the terraces.
    for x in (-22.0, 0.0, 22.0):
        s.box("MagazineDoor", (x, -13.0, 60.1), (14.0, 20.0, 0.4), "dark")
        s.box("MagazineFrame", (x, -2.4, 60.15), (15.0, 1.2, 0.6), "warn")
    if not detail:
        return
    for side in (-1, 1):
        for z in (-48.0, -36.0, -26.0):
            s.box("CheekBolt", (side * 64.1, 0.0, z), (0.4, 50.0, 2.0), "dark")
        for x in (-24.0, 24.0):
            s.box("RoofVent", (x * side, 40.4, 44.0), (7.0, 1.4, 6.0), "dark")
        s.hatch(side * 8.0, 44.1, -24.0)
        s.between("Antenna", (side * 6.0, 57.0, 9.0), (side * 8.0, 65.0, 10.0), 0.25)
        s.between("RearPipe", (side * 40.0, -28.0, 60.6), (side * 40.0, 28.0, 60.6), 0.8)
    for x in (-36.0, -18.0, 18.0, 36.0):
        s.box("BrowPlate", (x, 39.1, -40.0), (12.0, 0.6, 24.0), "hull")
