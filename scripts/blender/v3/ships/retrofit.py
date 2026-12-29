"""Additions to the four ships built in build_ships.py: drone hatches, container
and capsule berths and the Lotse's landing gear.  ``LAYOUTS`` uses the keys of
ships/common.py."""
from __future__ import annotations

from ships import common

# Sizes and hull faces of the berths.  The centres match the rigs in
# assets/container_rigs.json; large containers are centred 1.15 above their
# rig position (crates/simulation/src/tractor.rs::LARGE_CONTAINER_SHAPE).
SMALL_BOX, LARGE_BOX = (4.0, 3.6, 8.0), (11.6, 12.3, 24.0)
DOWN, UP = (0, -1, 0), (0, 1, 0)


def _berth(centre, size, out, face):
    return {"centre": centre, "size": size, "out": out, "face": face}


def _capsule(size, centre, face):
    return {"size": size, "centre": centre, "out": UP, "face": face}


LAYOUTS: dict[str, dict] = {
    "scout": {
        # Nose leg under the belly, main legs under the two nacelles.  The sole
        # clears the small container, which reaches down to y=-2.95.
        "gear": [(0.0, -1.6, -7.6), (-9.4, -1.33, 9.8), (9.4, -1.33, 9.8)],
        "ground": -3.3,
        # No capsule berth: the cockpit is the escape capsule.
        "containers": [_berth((0.0, -1.15, 1.0), SMALL_BOX, DOWN, -1.75)],
    },
    "miner": {
        "drones": [
            {"kind": "mine", "at": (0.0, -0.9, -33.2), "out": (0, 0, -1)},
            {"kind": "mine", "at": (0.0, 2.7, -33.2), "out": (0, 0, -1)},
            {"kind": "guard", "at": (0.0, 0.75, 47.0), "out": (0, 0, 1)},
        ],
        "containers": [_berth((0.0, -4.0, z), SMALL_BOX, DOWN, -4.6) for z in (-9.0, 3.0)],
        "capsules": [_capsule("medium", (x, 4.3, 4.0), 5.5) for x in (-3.2, 3.2)],
    },
    "hauler": {
        "drones": [
            {"kind": "grab", "at": (-14.0, 3.2, 59.5), "out": (-1, 0, 0)},
            {"kind": "grab", "at": (14.0, 3.2, 59.5), "out": (1, 0, 0)},
            {"kind": "guard", "at": (-14.0, 3.2, 70.5), "out": (-1, 0, 0)},
            {"kind": "guard", "at": (14.0, 3.2, 70.5), "out": (1, 0, 0)},
        ],
        "containers": [_berth((side * 16.3, 1.15, z), LARGE_BOX, (side, 0, 0), side * 18.4)
                       for side in (-1, 1) for z in (-24.0, 3.0, 30.0)],
        "capsules": [_capsule("large", (x, 12.15, -51.0), 13.2) for x in (-9.6, 9.6)],
    },
    "werft": {
        "drones": [
            {"kind": "mend", "at": (-29.0, -6.0, 12.0), "out": (-1, 0, 0)},
            {"kind": "mend", "at": (29.0, -6.0, 12.0), "out": (1, 0, 0)},
            {"kind": "grab", "at": (-29.0, -6.0, 24.0), "out": (-1, 0, 0)},
            {"kind": "grab", "at": (29.0, -6.0, 24.0), "out": (1, 0, 0)},
        ],
        "containers": [_berth((x, -14.0, z), LARGE_BOX, DOWN, -18.0)
                       for z in (-17.75, 7.75) for x in (-7.5, 7.5)],
        "capsules": [_capsule("medium", (x, 7.75, 50.0), 8.95) for x in (-9.5, 9.5)],
    },
}


def apply(s, key):
    if key in LAYOUTS:
        common.finish(s, LAYOUTS[key])
