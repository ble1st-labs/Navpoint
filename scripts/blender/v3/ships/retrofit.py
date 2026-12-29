"""Additions to the four ships built in build_ships.py: drone hatches and the
Lotse's landing gear.  ``LAYOUTS`` uses the keys of ships/common.py."""
from __future__ import annotations

from ships import common

LAYOUTS: dict[str, dict] = {
    "scout": {
        # Nose leg under the belly, main legs under the two nacelles.  The sole
        # clears the small container, which reaches down to y=-2.95.
        "gear": [(0.0, -1.58, -7.6), (-9.4, -1.33, 9.8), (9.4, -1.33, 9.8)],
        "ground": -3.3,
    },
    "miner": {
        "drones": [
            {"kind": "mine", "at": (-3.05, 0.8, -33.2), "out": (0, 0, -1)},
            {"kind": "mine", "at": (3.05, 0.8, -33.2), "out": (0, 0, -1)},
            {"kind": "guard", "at": (0.0, 0.75, 47.0), "out": (0, 0, 1)},
        ],
    },
    "hauler": {
        "drones": [
            {"kind": "grab", "at": (-14.0, 3.2, 60.5), "out": (-1, 0, 0)},
            {"kind": "grab", "at": (14.0, 3.2, 60.5), "out": (1, 0, 0)},
            {"kind": "guard", "at": (-14.0, 3.2, 69.0), "out": (-1, 0, 0)},
            {"kind": "guard", "at": (14.0, 3.2, 69.0), "out": (1, 0, 0)},
        ],
    },
    "werft": {
        "drones": [
            {"kind": "mend", "at": (-22.0, 3.8, 40.4), "out": (-1, 0, 0)},
            {"kind": "mend", "at": (22.0, 3.8, 40.4), "out": (1, 0, 0)},
            {"kind": "grab", "at": (-20.2, 3.8, 47.2), "out": (-1, 0, 0)},
            {"kind": "grab", "at": (20.2, 3.8, 47.2), "out": (1, 0, 0)},
        ],
    },
}


def apply(s, key):
    if key in LAYOUTS:
        common.finish(s, LAYOUTS[key])
