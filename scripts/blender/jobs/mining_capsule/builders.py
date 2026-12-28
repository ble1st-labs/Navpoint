"""Sleek closed-hull 110u mining catamaran (`ship.concept.11.schuerfer`, Medium 2.2x scale).

Design principles (design.md §3.1 & docs/escape-capsules.md):
- 2.2x Medium-class scale (~110u long), flat landing-safe underside, zero turret pedestals.
- Larger fixed multi-tier command bridge integrated into the forward crest (NOT an escape pod!).
- Separate standardized Medium escape capsule (`utility.escape_capsule.medium`,
  `EscapeCapsuleMedium.Interface.V1`) recessed flush behind the bridge with `SEPARATED__Bulkhead`.
- Four simulation-owned hardpoints read verbatim from `MINER_HARDPOINTS`.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc
from job_schema import load_expectations
from simulation import load_hardpoints

LODS = ("LOD0", "LOD1", "LOD2")


def _main_hull_sections() -> list[dict]:
    """Closed hull (auto-scaled 2.2x by fleet_common) with exact mounting planes at MINER_HARDPOINTS."""
    return [
        # Bow mounting deck cut to immutable miner_utility_2 frame (Y=2.62 -> 5.764 at 2.2x).
        {"z": -15.6, "cy": 1.075, "hx": 2.40, "hy": 2.10, "chamfer": 0.55},
        # Flat bow dorsal terrace (top Y = 2.85 -> 6.27 at 2.2x) for forward 360° turret miner_turret_1!
        {"z": -12.6, "cy": 0.825, "hx": 3.65, "hy": 2.025, "chamfer": 0.85},
        {"z": -8.4, "cy": 0.825, "hx": 4.15, "hy": 2.025, "chamfer": 0.95},
        # Sweeping glacis climbing seamlessly into the fixed command bridge crest.
        {"z": -6.8, "cy": 1.75, "hx": 4.35, "hy": 2.45, "chamfer": 1.15},
        {"z": -2.4, "cy": 1.95, "hx": 4.55, "hy": 2.55, "chamfer": 1.25},
        # Smooth step into flat dorsal deck (top Y = 3.75 -> 8.25 at 2.2x) for separate capsule bay & T0!
        {"z": -0.2, "cy": 1.50, "hx": 4.50, "hy": 2.25, "chamfer": 1.12},
        {"z": 13.5, "cy": 1.50, "hx": 4.35, "hy": 2.25, "chamfer": 1.10},
        # Tapered armored engine bulkhead at the stern.
        {"z": 19.2, "cy": 1.20, "hx": 3.85, "hy": 1.85, "chamfer": 0.90},
        {"z": 22.0, "cy": 0.95, "hx": 2.85, "hy": 1.40, "chamfer": 0.65},
    ]


def _prong_sections(side: float) -> list[dict]:
    """Catamaran prongs with tapered armored nose tips & recessed mounting pockets at miner_utility_0/1."""
    return [
        {"z": -25.4, "cx": side * 4.95, "cy": 0.48, "hx": 0.35, "hy": 0.52, "chamfer": 0.16},
        {"z": -23.8, "cx": side * 4.95, "cy": 0.64, "hx": 1.12, "hy": 1.43, "chamfer": 0.35},
        {"z": -21.0, "cx": side * 5.20, "cy": 0.74, "hx": 1.65, "hy": 1.79, "chamfer": 0.52},
        {"z": -14.5, "cx": side * 5.65, "cy": 0.94, "hx": 2.15, "hy": 2.09, "chamfer": 0.65},
        {"z": -4.0, "cx": side * 6.05, "cy": 0.75, "hx": 2.35, "hy": 1.55, "chamfer": 0.72},
        {"z": 5.5, "cx": side * 5.95, "cy": 0.75, "hx": 2.25, "hy": 1.50, "chamfer": 0.70},
        {"z": 15.0, "cx": side * 5.40, "cy": 0.65, "hx": 1.85, "hy": 1.25, "chamfer": 0.55},
        {"z": 19.8, "cx": side * 4.65, "cy": 0.55, "hx": 1.25, "hy": 0.90, "chamfer": 0.38},
    ]


def _build_turret_socket(ctx, lod: str, frame):
    """Flush recessed dorsal turret socket on X=0 (zero pedestal)."""
    prefix = f"BAY__{frame.name}"
    sm = fc.socket_mult(fc.hull_scale(ctx))
    segs = 12 if lod == "LOD0" else 8 if lod == "LOD1" else 6
    if lod != "LOD2":
        fc.ring(ctx, lod, f"{prefix}__RecessLip", (0.0, -0.06 * sm, 0.0), 1.80 * sm, 1.56 * sm, 0.18 * sm, mat="hazard", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
    fc.ring(ctx, lod, f"{prefix}__SlewBearing", (0.0, -0.34 * sm, 0.0), 1.52 * sm, 1.10 * sm, 0.24 * sm, mat="dark_steel", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
    fc.cyl(ctx, lod, f"{prefix}__BayFloor", (0.0, -0.52 * sm, 0.0), 1.72 * sm, 0.22 * sm, mat="dark_steel", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)


def _build_utility_socket(ctx, lod: str, frame):
    """Recessed forward-open mining socket with its mount plane at local Y=0."""
    prefix = f"BAY__{frame.name}"
    sm = fc.socket_mult(fc.hull_scale(ctx))
    fc.box(ctx, lod, f"{prefix}__Backplate", (0.0, -0.525 * sm, 0.45 * sm), (1.35 * sm, 1.05 * sm, 1.40 * sm), mat="dark_steel", parent=frame, unscaled=True)
    fc.box(ctx, lod, f"{prefix}__QuickConnect", (0.0, -0.36 * sm, -0.15 * sm), (0.85 * sm, 0.62 * sm, 0.34 * sm), mat="hazard", parent=frame, unscaled=True)
    if lod != "LOD2":
        for side, label in ((-1.0, "L"), (1.0, "R")):
            fc.box(ctx, lod, f"{prefix}__Clamp_{label}", (side * 0.56 * sm, -0.45 * sm, -0.09 * sm), (0.18 * sm, 0.90 * sm, 0.46 * sm), mat="utility", parent=frame, unscaled=True)


def build_mining_ship(ctx):
    """Build 110u (2.2x) closed-hull mining catamaran with larger fixed bridge & shared medium capsule."""
    for lod in LODS:
        # 1. Single continuous sculpted hull (bow intake -> fixed command bridge -> flat capsule/T0 deck).
        fc.loft(ctx, lod, "HULL__MainBody", _main_hull_sections(), mat="gunmetal", bevel=0.06)

        # Compact single-tier armored industrial bridge integrated into the forward crest (NOT an escape pod!).
        fc.integrated_visor(ctx, lod, "HULL__CommandBridge", -6.8, -2.8, 3.70, 4.88, 1.95, 2.50, glass_mat="sensor", brow_mat="dark_steel", style="industrial")

        # Lower armored ventral keel spanning core hull (flat landing-safe underside).
        if lod != "LOD2":
            keel = [
                {"z": -13.5, "cy": -0.70, "hx": 2.1, "hy": 0.45, "chamfer": 0.25},
                {"z": -2.0, "cy": -0.85, "hx": 3.4, "hy": 0.65, "chamfer": 0.35},
                {"z": 12.0, "cy": -0.85, "hx": 3.2, "hy": 0.60, "chamfer": 0.35},
                {"z": 19.5, "cy": -0.60, "hx": 2.2, "hy": 0.45, "chamfer": 0.25},
            ]
            fc.loft(ctx, lod, "HULL__Keel", keel, mat="dark_steel", bevel=0.03)

        # Recessed dark ore-intake ramp throat at forward center.
        fc.box(ctx, lod, "HULL__IntakeThroat", (0.0, 0.35, -14.8), (3.6, 1.35, 2.2), mat="dark_steel")

        # 2. Twin sleek catamaran prongs + armored cross-bridges + Hazard Orange dust tips.
        for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__Sponsor{label}", _prong_sections(side), mat="sand", bevel=0.06)
            fc.box(ctx, lod, f"HULL__BridgeStrut{label}", (side * 4.45, 0.55, 1.5), (2.4, 1.85, 24.0), mat="gunmetal", bevel=0.05)

            cowl = [
                {"z": -24.8, "cx": side * 4.90, "cy": 0.24, "hx": 1.18, "hy": 0.78, "chamfer": 0.38},
                {"z": -21.8, "cx": side * 5.15, "cy": 0.32, "hx": 1.68, "hy": 1.08, "chamfer": 0.52},
                {"z": -19.8, "cx": side * 5.30, "cy": 0.38, "hx": 1.82, "hy": 1.16, "chamfer": 0.55},
            ]
            fc.loft(ctx, lod, f"HULL__DustShield{label}", cowl, mat="hazard", bevel=0.04)

            fc.cyl(ctx, lod, f"HULL__Silo{label}", (side * 5.25, 1.95, 11.8), 1.85, 11.8, mat="rust", axis="Z", segments=12)
            if lod != "LOD2":
                for z_band, b_tag in ((7.8, "Fwd"), (11.8, "Mid"), (15.8, "Aft")):
                    fc.cyl(ctx, lod, f"HULL__SiloBand{b_tag}{label}", (side * 5.25, 1.95, z_band), 1.98, 0.52, mat="dark_steel", axis="Z", segments=12)

            fc.box(ctx, lod, f"HULL__Radiator{label}", (side * 7.65, 0.85, 1.0), (0.75, 0.65, 12.5), mat="utility", bevel=0.03)
            fc.cyl(ctx, lod, f"HULL__Engine{label}", (side * 3.15, 0.85, 21.8), 1.68, 6.2, mat="dark_steel", axis="Z", segments=14, radius_top=1.32)
            fc.cyl(ctx, lod, f"HULL__EngineGlow{label}", (side * 3.15, 0.85, 24.75), 0.96, 0.48, mat="engine", axis="Z", segments=12)

            fin_pts = [(side * 5.8, 12.0), (side * 8.4, 17.5), (side * 8.2, 20.5), (side * 4.8, 19.5)]
            if side < 0:
                fin_pts = list(reversed(fin_pts))
            fc.prism(ctx, lod, f"HULL__SternFin{label}", fin_pts, 0.55, 0.55, mat="gunmetal", bevel=0.03)

    # 3. Simulation-owned hardpoint frames + flush sockets in the exact MINER_HARDPOINTS coordinates.
    definitions = load_hardpoints(ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"])
    expectations = load_expectations(ctx.job)
    expected_ids = [rule["id"] for rule in expectations["hardpoints"]]
    definition_ids = [definition["id"] for definition in definitions]
    if definition_ids != expected_ids:
        raise ValueError(f"Miner hardpoint IDs/order differ: {definition_ids} != {expected_ids}")
    rules = {rule["id"]: rule for rule in expectations["hardpoints"]}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        dbg = rules[definition["id"]]["debug"]
        fc.debug_frame(ctx, frame, dbg["label"], dbg["material"])
        for lod in LODS:
            if definition["hardpoint_type"] == "RotatingTurret":
                _build_turret_socket(ctx, lod, frame)
            elif definition["hardpoint_type"] == "Utility":
                _build_utility_socket(ctx, lod, frame)
            else:
                raise ValueError(f"Unexpected miner hardpoint {definition['id']}")

    # 4. Coarse collision hulls + shared standardized Medium escape capsule in separate dorsal bay!
    fc.col_box(ctx, "CoreHull", (0.0, 2.3, 3.5), (9.6, 8.8, 44.0))
    for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
        fc.col_box(ctx, f"Prong_{label}", (side * 5.8, 0.90, -2.0), (5.8, 5.2, 46.8))
        fc.col_box(ctx, f"Stern_{label}", (side * 5.2, 1.55, 16.5), (7.6, 5.2, 18.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "mining_ship": build_mining_ship,
}
