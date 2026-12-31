#!/usr/bin/env python3
"""Generate crates/simulation/src/station_data.rs from the station modules.

    PYTHONDONTWRITEBYTECODE=1 python3 scripts/blender/export_station_layouts.py
    PYTHONDONTWRITEBYTECODE=1 python3 scripts/blender/export_station_layouts.py --check <key> [key ...]

`--check` runs the checks of one station and writes nothing, so several can run
side by side.  The export runs the same checks for every station and needs
`rustfmt`.
"""
import importlib
import math
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "blender" / "v3"))
from stations import common  # noqa: E402

KEYS = ("salvage", "trade", "refinery", "industry", "depot", "habitat", "guard", "headquarters", "farm",
        "outfitter", "exchange", "sector_hq", "research", "platform_light", "platform_medium", "platform_heavy",
        "satellite_relay", "satellite_survey", "satellite_beacon", "chemistry", "electronics", "arsenal",
        "manufactory", "shipyard")
MIN_COVERAGE = 95.0
DIRECTIONS = 200


def load(key):
    """The final LAYOUT, as the build uses it."""
    return common.fatten(importlib.import_module(f"stations.{key}").LAYOUT)


# ----------------------------------------------------------------------- berths
def fixed_berths(layout):
    """Berths the game does not have to compute; bays first."""
    if "berths" in layout:
        return layout["berths"]
    berths = []

    def berth(approach, rest, yaw, door, ship, name):
        berths.append({"approach": approach, "rest": rest, "yaw": yaw, "door": door, "class": ship,
                       "clamps": ship == "Hauler", "name": name})

    for index, (cx, yc, face) in enumerate(layout.get("decks", [])):
        for offset, x in enumerate((cx + common.BAY_DX, cx - common.BAY_DX)):
            number = index * 2 + offset
            berth((x, yc - 0.8, face - 60.0), (x, yc - 0.8, face + 18.0), math.pi, number, "Scout",
                  f"Bucht {number + 1}")
    for gate, (cx, cy, face) in enumerate(gates(layout)):
        for lane, side in enumerate((1.0, -1.0)):
            door = 2 * gate + lane
            x, y = cx + side * common.GATE_LANE, cy - common.GATE_DROP
            berth((x, y, face - common.GATE_APPROACH), (x, y, face + common.GATE_REST), math.pi, door, "Scout",
                  f"Bucht {door + 1}")
    for number, arm in enumerate(layout.get("arms", []), 1):
        sign, x = common.arm_berth(arm)
        y, z = arm["y"], arm["z"] + common.SHIP_OFFSET
        berth((x, y, z + 64.0), (x, y, z), -sign * math.pi / 2.0, None, "Hauler", f"Dockarm {number}")
    return berths


def gates(layout):
    return common.gate_centres(layout) if "gate" in layout else []


def bays(layout):
    return layout.get("bays", sum(1 for b in fixed_berths(layout) if b["door"] is not None))


# ----------------------------------------------------------------------- checks
def blocked(a, b, boxes):
    """The first box whose inside the segment a..b crosses."""
    for low, high in boxes:
        near, far = 0.0, 1.0
        for i in range(3):
            line = b[i] - a[i]
            if abs(line) < 1e-9:
                if not low[i] < a[i] < high[i]:
                    break
                continue
            u, v = sorted(((low[i] - a[i]) / line, (high[i] - a[i]) / line))
            near, far = max(near, u), min(far, v)
        else:
            if far - near > 1e-6:
                return low, high
    return None


def inside(point, boxes):
    return next((box for box in boxes if all(box[0][i] < point[i] < box[1][i] for i in range(3))), None)


def sees(emitters, point, hull):
    return any(sum((point[i] - at[i]) * facing[i] for i in range(3)) > 1e-6 and not blocked(at, point, hull)
               for at, facing in emitters)


def coverage(emitters, hull):
    """Percent of the directions around the station that an emitter sees."""
    if not hull:
        return 0.0
    low = [min(box[0][i] for box in hull) for i in range(3)]
    high = [max(box[1][i] for box in hull) for i in range(3)]
    centre = [(a + b) / 2 for a, b in zip(low, high)]
    radius = max(60.0, 0.75 * math.dist(low, high))
    golden, seen = math.pi * (3 - 5 ** 0.5), 0
    for i in range(DIRECTIONS):
        y = 1 - 2 * (i + 0.5) / DIRECTIONS
        ring = math.sqrt(1 - y * y)
        point = (centre[0] + ring * math.cos(golden * i) * radius, centre[1] + y * radius,
                 centre[2] + ring * math.sin(golden * i) * radius)
        seen += sees(emitters, point, hull)
    return 100.0 * seen / DIRECTIONS


def check(layout):
    """(errors, warnings, summary) of one station."""
    strict = common.converted(layout)
    errors, warnings = [], []
    note = errors if strict else warnings
    errors += common.validate(layout)
    if errors:
        return errors, warnings, "invalid layout"
    hull = common.hull_boxes(layout)
    emitters = common.emitters(layout)

    if strict:
        for low, high in hull:
            for box in common.keep_outs(layout):
                if common.overlaps(low, high, box):
                    errors.append(f"hit box {low}..{high} fills {box[0]}")

    berths = [(b["name"], b["approach"], b["rest"]) for b in fixed_berths(layout)]
    for number, quay in enumerate(layout.get("quays", []), 1):
        for ship in common.SHIP_SIZES:
            if ship != "Scout":
                approach, rest = common.quay_berth(quay, ship)
                berths.append((f"Kai {number} ({ship})", approach, rest))
    for name, approach, rest in berths:
        box = inside(approach, hull)
        if box:
            errors.append(f"the approach point of {name} {approach} is inside the hit box {box[0]}..{box[1]}")
            continue
        # The boxes of old bay decks and hangar blocks cover the bays themselves.
        box = blocked(approach, rest, hull) if strict else None
        if box:
            errors.append(f"{name}: the way in {approach} -> {rest} crosses the hit box {box[0]}..{box[1]}")

    terminal = layout.get("terminal")
    if terminal:
        z = terminal["at"][2]
        for x, y, _ in terminal["cells"]:
            for what, depth in (("centre", -common.CELL_DEPTH / 2), ("mouth", common.CELL_MOUTH)):
                if not sees(emitters, (x, y, z + depth), hull):
                    errors.append(f"cell ({x}, {y}): its {what} is seen by no emitter")

    if strict:
        for at, _ in emitters:
            box = inside(at, hull)
            if box:
                errors.append(f"emitter {at} is inside the hit box {box[0]}..{box[1]}")
        for size, x, y, z in layout.get("turrets", []):
            muzzle = (x, y + math.copysign(common.TURRET_LIFT[size], 1.0 if y >= 0 else -1.0), z)
            box = inside(muzzle, hull)
            if box:
                errors.append(f"the gun of turret {(size, x, y, z)} at {muzzle} is inside the hit box "
                              f"{box[0]}..{box[1]}")

    covered = coverage(emitters, hull)
    if covered < MIN_COVERAGE:
        note.append(f"the emitters see only {covered:.1f} % of the surroundings (needed: {MIN_COVERAGE:g} %)")
    cells = len(terminal["cells"]) if terminal else 0
    summary = (f"{'converted' if strict else 'old'} layout: {len(fixed_berths(layout))} fixed berths, "
               f"{bays(layout)} bays, {len(layout.get('quays', []))} quays, {cells} cells, "
               f"{len(layout.get('turrets', []))} turrets, {len(emitters)} emitters, {len(hull)} hit boxes, "
               f"coverage {covered:.1f} %")
    return errors, warnings, summary


# ------------------------------------------------------------------------- Rust
def num(value, digits=4):
    rounded = round(float(value), digits)
    return repr(rounded if rounded else 0.0)


def vec(p, digits=4):
    return "Vec3::new(%s)" % ", ".join(num(v, digits) for v in p)


def angle(value):
    for name, known in (("core::f32::consts::PI", math.pi), ("core::f32::consts::FRAC_PI_2", math.pi / 2)):
        if abs(abs(value) - known) < 1e-6:
            return ("-" if value < 0 else "") + name
    return num(value, 6)


def array(items):
    return "&[\n" + "".join(f"{item},\n" for item in items) + "]" if items else "&[]"


def berth(b):
    door = "None" if b["door"] is None else f"Some({b['door']})"
    return (f"Berth {{ approach: {vec(b['approach'])}, rest: {vec(b['rest'])}, yaw: {angle(b['yaw'])}, "
            f"door: {door}, class: ShipClassId::{b['class']}, clamps: {'true' if b['clamps'] else 'false'}, "
            f"name: \"{b['name']}\" }}")


def rust_terminal(terminal):
    if not terminal:
        return "None"
    x, y, z = terminal["at"]
    cells = [f"TerminalCell {{ centre: {vec((cx, cy, z - common.CELL_DEPTH / 2))}, "
             f"mouth: {vec((cx, cy, z + common.CELL_MOUTH))}, style: CellStyle::{style.capitalize()} }}"
             for cx, cy, style in terminal["cells"]]
    return (f"Some(Terminal {{ at: {vec((x, y, z))}, field: {vec(common.FIELDS[terminal['field']])}, "
            f"cells: {array(cells)}, emitters: {terminal['emitters']} }})")


def emitter_list(entries):
    return array([f"StationEmitter {{ position: {vec((x, y, z), 6)}, facing: {vec(facing, 6)} }}"
                  for x, y, z, facing in entries])


def rust_dock(dock):
    low, high = dock["clear"]
    hatches = [f"BuildHatch {{ at: {vec(h['at'])}, out: {vec(h['out'])}, "
               f"heavy: {'true' if h['kind'] == 'large' else 'false'} }}" for h in dock["hatches"]]
    return (f"BuildDock {{ name: \"{dock['name']}\", large: {'true' if dock['size'] == 'large' else 'false'}, "
            f"centre: {vec(dock['centre'])}, clear: LocalAabb::new({vec(low)}, {vec(high)}), "
            f"out: {vec(dock['out'])}, exit: {vec(dock['exit'])}, hatches: {array(hatches)}, "
            f"projectors: {emitter_list(dock['projectors'])} }}")


def rust_delivery(berth):
    return (f"DeliveryBerth {{ name: \"{berth['name']}\", "
            f"large: {'true' if berth['class'] == 'large' else 'false'}, centre: {vec(berth['centre'])}, "
            f"size: {vec(berth['size'])}, heading: {vec(berth['heading'])}, "
            f"projectors: {emitter_list(berth['projectors'])} }}")


def station(key, layout):
    gate_size = (common.GATE_W, common.GATE_H, common.GATE_DEPTH)
    fields = {
        "berths": array([berth(b) for b in fixed_berths(layout)]),
        "gates": array([f"DockGate {{ centre: {vec(g)}, size: {vec(gate_size)}, "
                        f"lane: {num(common.GATE_LANE)}, door: {2 * n} }}" for n, g in enumerate(gates(layout))]),
        "bays": str(bays(layout)),
        "quays": array([f"Quay {{ x0: {num(q['x0'])}, x1: {num(q['x1'])}, y: {num(q['y'])}, z: {num(q['z'])}, "
                        f"name: \"Kai {n}\" }}" for n, q in enumerate(layout.get("quays", []), 1)]),
        "terminal": rust_terminal(layout.get("terminal")),
        "turrets": array([f"TurretMount {{ size: ModuleSize::{dict(S='Small', M='Medium', L='Large')[s]}, "
                          f"position: {vec((x, y, z))} }}" for s, x, y, z in layout.get("turrets", [])]),
        "emitters": array([f"StationEmitter {{ position: {vec(at, 6)}, facing: {vec(facing, 6)} }}"
                           for at, facing in common.emitters(layout)]),
        "hull": array([f"LocalAabb::new({vec(a)}, {vec(b)})" for a, b in common.hull_boxes(layout)]),
        "docks": array([rust_dock(d) for d in layout.get("docks", [])]),
        "delivery": array([rust_delivery(b) for b in layout.get("delivery", [])]),
    }
    body = "".join(f"{name}: {value},\n" for name, value in fields.items())
    return f"\npub(crate) static {key.upper()}: StationSpec = StationSpec {{\n{body}}};\n"


HEADER = """// Generated by scripts/blender/export_station_layouts.py.  Do not edit by hand.
#![allow(unused_imports, clippy::approx_constant)]

use bevy_math::Vec3;

use crate::definitions::{LocalAabb, ModuleSize, ShipClassId};
use crate::docking::Berth;
use crate::station_layout::{
    BuildDock, BuildHatch, CellStyle, DeliveryBerth, DockGate, Quay, StationEmitter, StationSpec,
    Terminal, TerminalCell, TurretMount,
};
"""


def report(key):
    errors, warnings, summary = check(load(key))
    print(f"{key}: {summary}")
    for text in warnings:
        print(f"  warning: {text}")
    for text in errors[:30]:
        print(f"  ERROR: {text}")
    if len(errors) > 30:
        print(f"  ... and {len(errors) - 30} more")
    return not errors


def main():
    arguments = sys.argv[1:]
    if arguments[:1] == ["--check"]:
        if len(arguments) < 2:
            raise SystemExit("usage: export_station_layouts.py --check <key> [key ...]")
        results = [report(key) for key in arguments[1:]]
        raise SystemExit(0 if all(results) else 1)
    if arguments:
        raise SystemExit(f"unknown arguments: {arguments}")
    results = [report(key) for key in KEYS]
    if not all(results):
        raise SystemExit("export aborted, station_data.rs is unchanged")
    target = ROOT / "crates/simulation/src/station_data.rs"
    target.write_text(HEADER + "".join(station(key, load(key)) for key in KEYS), encoding="utf-8")
    subprocess.run(["rustfmt", "--edition", "2024", str(target)], check=True)


main()
