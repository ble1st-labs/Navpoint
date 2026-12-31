"""Kompass (32 u, class S): chisel nose, a deep hull with two side-by-side
container berths in its belly, the canopy on its foredeck as escape
capsule and two close engine pods, each framing an open slot."""
from __future__ import annotations

import json
from pathlib import Path

ASSET_ID = "ship.m2.standard"
NAME = "Kompass"
GROUP = "fleet_v3"
ACCENT = "#2E86AB"
CLASS = "S"

SMALL_BOX = (4.0, 3.6, 8.0)
BELLY, DECK = -2.4, 3.0
RIG = json.loads((Path(__file__).resolve().parents[4] / "assets/container_rigs.json")
                 .read_text(encoding="utf-8"))["standard"]
BERTHS = tuple(tuple(berth) for berth in RIG["berths"])
POD_X = 10.8

LAYOUT = {
    "utility": [
        {"at": (0.0, 3.0, 6.5), "size": 1.2},
    ],
    "decoys": [
        {"at": (5.6, 3.0, 7.5), "out": (0, 1, 0), "size": 0.7},
        {"at": (-5.6, 3.0, 7.5), "out": (0, 1, 0), "size": 0.7},
    ],
    "airlocks": [
        {"at": (7.0, 0.3, -2.2), "out": (1, 0, 0), "size": 2.0},
        {"at": (-7.0, 0.3, -2.2), "out": (-1, 0, 0), "size": 2.0},
    ],
    "turrets": [(0.0, DECK, 1.4)],
    # Every second socket is left out of the far model (triangle budget).
    "projectors": [{**p, "at": tuple(p["at"]), "facing": tuple(p["facing"]), "near": i % 2 == 1}
                   for i, p in enumerate(RIG["projectors"])],
    "gear": [(0.0, BELLY, -7.4), (-5.3, BELLY, 9.0), (5.3, BELLY, 9.0)],
    "ground": -3.4,
    "containers": [{"centre": centre, "size": SMALL_BOX, "out": (0, -1, 0), "face": BELLY} for centre in BERTHS],
    "cockpit": {
        "at": (0.0, 2.4, -8.0), "size": 0.5,
        "nozzles": [(-0.9, 1.0, -6.5), (0.9, 1.0, -6.5)],
        "brakes": [(-1.75, 1.9, -8.2), (1.75, 1.9, -8.2)],
    },
}


def build(s):
    detail, far = s.lod == "LOD0", s.lod == "LOD2"
    hull = [(-16.0, 2.8, -1.0, 0.2, 0.2), (-10.0, 5.6, -2.2, 1.9, 0.6), (-8.6, 6.0, BELLY, 2.3, 0.7),
            (-4.0, 7.0, BELLY, DECK, 0.9), (13.0, 7.0, BELLY, DECK, 0.9), (14.6, 5.0, -1.6, 2.4, 0.7)]
    s.loft("Hull", [hull[0], hull[2], hull[3], hull[4], hull[5]] if far else hull)
    # Cockpit with a faired hood behind it.
    canopy = [(-11.2, 0.9, 1.3, 2.1, 0.15), (-8.2, 2.1, 1.8, 4.0, 0.8), (-5.0, 2.1, 2.4, 4.0, 0.8)]
    s.loft("Canopy", canopy[::2] if far else canopy, "canopy")
    if not far:
        s.loft("Hood", [(-5.0, 2.3, 2.4, 4.15, 0.8), (-1.6, 1.4, 2.7, 3.4, 0.3)])
        s.box("CanopyRib", (0.0, 4.02, -6.6), (0.25, 0.14, 3.2), "hull")
    for side in (-1, 1):
        # The pods hang on two bridges; the gap between them stays open.
        s.plate("FrontBridge", [(side * 6.6, 0.2), (side * 10.2, 3.2), (side * 10.2, 5.2), (side * 6.6, 4.0)],
                0.1, 0.55, "second")
        s.plate("RearBridge", [(side * 6.6, 9.4), (side * 10.2, 10.6), (side * 10.2, 13.2), (side * 6.0, 12.8)],
                0.1, 0.55, "second")
        if detail:
            s.nacelle(side * POD_X, 0.1, 1.4, 15.8, 1.5)
        else:
            s.cyl("Pod", (side * POD_X, 0.1, 8.5), 1.5, 14.2, "hull")
            s.quad("PodGlow", [(side * POD_X - 0.8, -0.7, 15.62), (side * POD_X + 0.8, -0.7, 15.62),
                                   (side * POD_X + 0.8, 0.9, 15.62), (side * POD_X - 0.8, 0.9, 15.62)], "engine")
        if far:
            s.box("Fin", (side * POD_X, 2.2, 12.8), (0.3, 2.0, 2.6), "accent")
        else:
            s.loft("Fin", [(9.0, 0.14, 1.2, 1.8, 0.03, side * POD_X), (13.0, 0.16, 1.2, 3.6, 0.04, side * POD_X),
                           (14.4, 0.1, 2.2, 3.5, 0.02, side * POD_X)], "accent")
        if not far:
            s.loft("NoseStripe", [(-14.4, 0.3, 0.38, 0.6, 0.0, side * 3.4), (-10.0, 0.35, 1.8, 2.02, 0.0, side * 4.6)],
                   "accent")
            s.box("DeckStripe", (side * 4.6, DECK + 0.03, 6.0), (0.8, 0.1, 9.0), "accent")
    if not far:
        s.box("SternGlow", (0.0, 0.4, 14.95), (3.2, 0.5, 0.12), "engine")
        s.box("SternBlock", (0.0, 0.4, 14.5), (5.6, 2.4, 0.8), "dark")
        s.box("SensorBar", (0.0, -0.45, -15.9), (3.6, 0.45, 0.4), "dark")
    front, rear = (6.55, 0.1, -6.8), (12.2, 0.1, 12.2)
    if s.lod == "LOD1":  # blocks only: the nozzles alone would break the budget
        for x, y, z in (front, rear):
            for side in (-1, 1):
                s.box("RcsBlock", (side * x, y, z), (0.75, 0.75, 0.75), "second")
    elif detail:
        s.rcs(front, rear, 0.5)
    s.windows_on_loft(hull, 0.7, -4.0, -0.4, skip=5)
    if detail:
        for side in (-1, 1):
            s.box("Intake", (side * 6.7, 2.2, 8.0), (0.9, 0.5, 2.2), "dark")
            s.between("Antenna", (side * 4.2, 2.9, 11.5), (side * 4.6, 4.5, 13.0), 0.07)
            for z in (11.2, 12.4):
                s.box("Vent", (side * 4.2, DECK + 0.01, z), (1.4, 0.1, 0.5), "dark")
    s.collision([((0, 0.3, -10.0), (10.0, 4.4, 12.0)), ((0, 0.4, 5.0), (14.0, 5.6, 18.0)),
                 ((-POD_X, 0.1, 8.6), (3.0, 3.0, 14.4)), ((POD_X, 0.1, 8.6), (3.0, 3.0, 14.4))])
