"""Arsenal (arsenal): PLACEHOLDER with the berths, fork and mounts of the
station (docs/station-design.md §11, §12) around a plain hull.  To be
replaced by the real model."""
from stations import common

ACCENT = "#6B7340"

# Front face of the gate, hull flank and the top and bottom of the plain hull.
FACE, FLANK, BOTTOM, TOP = -60.0, 56.0, -48.0, 70.0
STERN = 30.0
TERMINAL_Y = -28.0

LAYOUT = {
    "gate": (0.0, 0.0, FACE),
    "bays": 2,
    "quays": [{"x0": FLANK, "x1": 256.0, "y": 0.0, "z": 10.0},
              {"x0": -FLANK, "x1": -256.0, "y": 0.0, "z": 10.0},
              {"x0": FLANK, "x1": 256.0, "y": 62.0, "z": 10.0}],
    "terminal": {"at": (0.0, TERMINAL_Y, STERN + common.CELL_DEPTH), "field": "small",
                 "cells": common.cell_grid(0.0, TERMINAL_Y, 4, 2, "armored"),
                 "emitters": 2},
    "turrets": [("S", 34.0, TOP + 0.3, -30.0),
                ("S", -34.0, TOP + 0.3, -30.0),
                ("S", 34.0, BOTTOM - 0.3, -30.0),
                ("S", -34.0, BOTTOM - 0.3, -30.0),
                ("S", 34.0, TOP + 0.3, 12.0),
                ("S", -34.0, TOP + 0.3, 12.0),
                ("M", 0.0, TOP + 0.3, -8.0),
                ("M", 0.0, BOTTOM - 0.3, -8.0)],
    "projectors": [(FLANK + 0.2, 36.0, -20.0, (1, 0, 0)), (-FLANK - 0.2, 36.0, -20.0, (-1, 0, 0)),
                   (0.0, TOP + 0.2, 20.0, (0, 1, 0)), (0.0, BOTTOM - 0.2, 20.0, (0, -1, 0)),
                   (0.0, 36.0, FACE + 0.8, (0, 0, -1)), (0.0, 36.0, STERN + 0.2, (0, 0, 1))],
    # Around the gate block and behind it.
    "hull": [((-FLANK, 10.0, FACE + 1.0), (FLANK, TOP, -16.0)),
             ((-FLANK, BOTTOM, FACE + 1.0), (FLANK, -10.0, -16.0)),
             ((-FLANK, -10.0, FACE + 1.0), (-51.0, 10.0, -16.0)),
             ((51.0, -10.0, FACE + 1.0), (FLANK, 10.0, -16.0)),
             ((-FLANK, BOTTOM, -16.0), (FLANK, TOP, STERN))],
}


def build(s):
    common.assemble(s, LAYOUT, body)


def body(s):
    hull = s.loft("Hull", [(FACE + 1.0, FLANK, BOTTOM, TOP, 6.0), (STERN, FLANK, BOTTOM, TOP, 6.0)])
    common.carve_gate(s, LAYOUT, hull)
    s.box("Band", (0.0, TOP - 9.0, -20.0), (2 * FLANK + 0.6, 2.4, 56.0), "accent")
