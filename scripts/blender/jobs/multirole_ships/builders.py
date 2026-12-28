"""High-craft sculpted builders for Multirole ships (13 Wechselwerk, 14 Allrounder).

- Flat landing-safe undersides; zero ventral protrusions.
- Integrated hull bridges; flush +Y turret/universal bays with real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_wechselwerk_13(ctx):
    """13 Wechselwerk (B): 40u sculpted twin-sponson combat frame with 4 recessed E-bays."""
    belly = -1.45
    # Closed armored center fuselage with smoothly integrated command ridge!
    core = [
        fc.prow_tip(-21.2, -0.85, 0.72, hx=0.35),
        fc.st(-18.6, -1.10, 1.15, 2.35, chamfer=0.55),
        fc.st(-12.5, belly, 2.15, 4.1, chamfer=0.85),
        fc.st(-6.0, belly, 3.18, 4.6, chamfer=0.95),  # integrated command crest
        fc.st(3.5, belly, 3.05, 4.6, chamfer=0.95),
        fc.st(12.5, belly, 2.05, 4.2, chamfer=0.85),
        fc.st(19.0, -1.15, 1.65, 3.5, chamfer=0.70),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", core, mat="steel", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -11.4, -7.0, 2.12, 3.12, 1.9, 2.5, glass_mat="sensor", brow_mat="dark_steel")

        # Signature twin heavy sculpted weapon-sponson hulls (top Y=2.78 over Z=-10..+11 for E0-E3!).
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            sponson = [
                fc.prow_tip(-20.8, -0.95, 1.45, hx=0.48, cx=side * 8.2),
                fc.st(-18.2, -1.15, 1.95, 2.05, cx=side * 8.2, chamfer=0.55),
                fc.st(-12.0, belly, 2.78, 2.75, cx=side * 8.5, chamfer=0.68),
                fc.st(11.5, belly, 2.78, 2.75, cx=side * 8.5, chamfer=0.68),
                fc.st(18.6, -1.15, 1.95, 2.15, cx=side * 7.8, chamfer=0.55),
            ]
            fc.loft(ctx, lod, f"HULL__Sponson{tag}", sponson, mat="steel", bevel=0.05)
            # Swept armored cross-wings uniting core and sponsons (closed, never open!).
            fc.box(ctx, lod, f"HULL__CrossDeckFwd{tag}", (side * 5.2, 0.25, -7.5), (4.4, 2.2, 6.4), mat="dark_steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__CrossDeckAft{tag}", (side * 5.2, 0.25, 8.5), (4.4, 2.2, 6.4), mat="dark_steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__RedTrim{tag}", (side * 11.2, 0.75, 0.0), (0.65, 0.95, 23.0), mat="red", bevel=0.02)

        fc.radiator_bank(ctx, lod, "HULL__CoreRad", 4.5, 0.55, -2.0, 5.0, 0.85, 1.35, count=3, fin_mat="dark_steel", base_mat="steel")
        fc.armor_ribs(ctx, lod, "HULL__SpineRib", 3.08, [0.5, 3.0], 2.9, thickness=0.25, depth=0.75, mat="dark_steel")
        fc.shrouded_engine_pair(ctx, lod, 8.0, 0.35, 19.8, 1.75, 5.2, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=12, tag="Out")
        fc.shrouded_engine_single(ctx, lod, 0.0, 0.25, 19.8, 1.55, 4.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=12, tag="Ctr")

    fc.add_job_hardpoints(ctx, accent="red", scale=1.12)
    fc.col_box(ctx, "CoreHull", (0.0, 0.9, 0.5), (23.4, 5.4, 42.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_allrounder_14(ctx):
    """14 Allrounder (U): 44u modular freighter keel with integrated bridge & 3 colored cassettes."""
    belly = -2.35
    # Flat bow foredeck (Y=2.85 at Z=-20.0..-16.0 for T1), integrated bridge crest at Z=-12..-6.5, flat T0 deck at Y=3.08!
    hull = [
        fc.prow_tip(-23.6, -1.35, 0.95, hx=0.40),
        fc.st(-21.4, -1.75, 1.65, 2.85, chamfer=0.68),
        fc.st(-20.2, belly, 2.85, 4.25, chamfer=0.95),  # flush bow T1 foredeck
        fc.st(-15.8, belly, 2.85, 4.75, chamfer=1.05),
        fc.st(-12.0, belly, 4.65, 5.25, chamfer=1.15),  # integrated command crest
        fc.st(-6.5, belly, 4.45, 5.45, chamfer=1.20),
        fc.st(-4.0, belly, 3.08, 5.55, chamfer=1.20),   # cassette saddle + flush aft T0 deck
        fc.st(17.5, belly, 3.08, 5.35, chamfer=1.15),
        fc.st(21.6, -1.95, 2.35, 4.25, chamfer=0.90),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="sand", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -15.8, -12.4, 2.95, 4.55, 2.2, 2.9, glass_mat="sensor", brow_mat="dark_steel")

        # Signature 3 distinctly-painted beveled removable cargo/module cassettes!
        for side, tag, mat in ((-1.0, "Port", "rust"), (1.0, "Stbd", "utility")):
            cass = [
                fc.st(-4.8, -1.95, 2.15, 1.75, cx=side * 6.9, chamfer=0.45),
                fc.st(7.8, -1.95, 2.15, 1.75, cx=side * 6.9, chamfer=0.45),
            ]
            fc.loft(ctx, lod, f"HULL__Cassette{tag}", cass, mat=mat, bevel=0.05)
            if lod != "LOD2":
                for zb, bt in ((-2.0, "F"), (5.0, "A")):
                    fc.box(ctx, lod, f"HULL__LockClamp{tag}_{bt}", (side * 5.8, 0.1, zb), (2.4, 4.4, 1.15), mat="dark_steel", bevel=0.02)

        fc.loft(ctx, lod, "HULL__CassetteDorsal", [
            fc.st(-4.0, 2.55, 4.18, 3.15, chamfer=0.48),
            fc.st(7.0, 2.55, 4.18, 3.15, chamfer=0.48),
        ], mat="signal", bevel=0.05)
        if lod != "LOD2":
            for zb, bt in ((-1.8, "F"), (4.8, "A")):
                fc.box(ctx, lod, f"HULL__TopClamp_{bt}", (0.0, 3.45, zb), (6.8, 1.8, 1.05), mat="dark_steel", bevel=0.02)

        fc.intake_pair(ctx, lod, "HULL__BowIntake", 4.6, -0.35, -16.5, -8.0, 1.5, 1.6, mat="rust", throat_mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 5.5, 0.35, 10.0, 18.5, 0.9, 1.8, count=4, fin_mat="dark_steel", base_mat="rust")
        fc.shrouded_engine_pair(ctx, lod, 2.8, 0.15, 22.8, 1.82, 5.4, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=0.95)
    fc.col_box(ctx, "CoreHull", (0.0, 1.5, 0.5), (18.2, 8.6, 47.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "wechselwerk_13": build_wechselwerk_13,
    "allrounder_14": build_allrounder_14,
    "escape_capsule": caps.build_standalone_capsule,
}
