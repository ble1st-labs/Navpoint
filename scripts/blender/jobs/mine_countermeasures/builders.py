"""High-craft sculpted builders for Mine Countermeasures (29 Minengeleit, 30 Minenjäger).

- Flat landing-safe undersides on BOTH (no ventral optics tub protruding on 30!).
- Integrated sweeping hull bridges; zero turret mounds; real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_minengeleit_29(ctx):
    """29 Minengeleit (B): 54u sculpted route-clearing plowship with integrated bridge crest."""
    belly = -2.35
    # Sweeping hull: flush T0 foredeck (Y=3.02 at Z=-14..-6), sweeping UP to integrated bridge
    # crest (Y=4.88 at Z=1..11 for flush T1!), then tapering cleanly aft!
    # Pull front main hull station cleanly BEHIND the yellow bow plow (Z=-20.4, hx=5.0) so olive hull corners NEVER poke through the plow!
    hull = [
        fc.st(-20.4, -1.85, 2.25, 5.0, chamfer=1.15),
        fc.st(-15.5, belly, 3.02, 8.2, chamfer=1.45),  # flush T0 foredeck
        fc.st(-4.5, belly, 3.02, 8.4, chamfer=1.45),
        fc.st(0.8, belly, 4.88, 7.6, chamfer=1.35),    # integrated bridge crest + flush T1 deck
        fc.st(6.2, belly, 4.88, 7.5, chamfer=1.35),
        fc.st(11.0, belly, 4.88, 7.4, chamfer=1.35),
        fc.st(16.0, belly, 3.18, 7.2, chamfer=1.30),  # flush aft flank T2/T3 deck
        fc.st(23.5, belly, 3.18, 6.8, chamfer=1.20),
        fc.st(26.8, -1.95, 2.35, 5.6, chamfer=1.05),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.07)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -3.8, 0.6, 3.15, 4.78, 3.2, 4.0, glass_mat="sensor", brow_mat="dark_steel")

        # Signature wide forward-swept armored mine-clearing plow shield + heavy vertical wear ribs!
        plow_pts = [(0.0, -27.5), (11.6, -21.0), (12.2, -16.6), (7.0, -17.4), (0.0, -21.6)]
        fc.mirror_prism(ctx, lod, "HULL__MinePlow", plow_pts, 0.05, 3.85, mat="signal", bevel=0.05)
        if lod != "LOD2":
            for xrib, zrib, tag in ((0.0, -27.2, "C"), (-5.4, -24.2, "PL"), (5.4, -24.2, "SL"), (-9.8, -21.4, "PO"), (9.8, -21.4, "SO")):
                fc.box(ctx, lod, f"HULL__PlowTooth_{tag}", (xrib, 0.05, zrib), (0.95, 4.1, 1.35), mat="dark_steel", bevel=0.02)

        # Armored stern sweep shoulders (U2/U3) + outboard radiator banks.
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__SweepShoulder{tag}", [
                fc.st(7.5, -1.85, 1.75, 1.45, cx=side * 8.4, chamfer=0.42),
                fc.st(15.5, -1.95, 1.92, 1.75, cx=side * 8.6, chamfer=0.48),
                fc.st(21.5, -1.85, 1.75, 1.45, cx=side * 8.2, chamfer=0.42),
            ], mat="steel", bevel=0.04)

        fc.intake_pair(ctx, lod, "HULL__SideIntake", 8.2, 0.2, -11.0, -2.0, 1.6, 1.8, mat="steel", throat_mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 7.4, 0.4, 17.5, 24.5, 1.0, 1.8, count=4, fin_mat="dark_steel", base_mat="signal")
        fc.shrouded_engine_pair(ctx, lod, 5.2, 0.25, 27.6, 1.92, 5.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="signal", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="signal", scale=1.05)
    fc.col_box(ctx, "CoreHull", (0.0, 1.2, 0.2), (24.8, 7.6, 57.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_minenjaeger_30(ctx):
    """30 Minenjäger (G): 50u sculpted sensor catamaran, flat belly, integrated aft bridge & bow optics."""
    belly = -1.95
    # Clean flat landing belly (replaces protruding ventral optics tub with forward bow-channel
    # optical bay + integrated dorsal sensor bridge crest at Y=4.32 over Z=9..17 for flush T0!).
    hull = [
        fc.st(-14.6, -1.55, 2.25, 4.25, chamfer=1.05),
        fc.st(-7.5, belly, 2.98, 6.25, chamfer=1.38),
        fc.st(4.8, belly, 2.98, 6.45, chamfer=1.42),  # flush mid-bow T1 + U1 deck
        fc.st(8.5, belly, 4.32, 5.85, chamfer=1.35),   # sweeping integrated aft bridge glacis + T0 deck
        fc.st(18.2, belly, 4.32, 5.65, chamfer=1.30),
        fc.st(21.5, belly, 2.85, 5.05, chamfer=1.15),
        fc.st(24.6, -1.65, 2.25, 4.45, chamfer=0.98),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 5.2, 8.6, 3.08, 4.25, 2.6, 3.2, glass_mat="sensor", brow_mat="violet")

        # Forward bow-channel precision optical sensor dome (integrated cleanly above landing belly!).
        fc.dome(ctx, lod, "HULL__BowOpticsDome", (0.0, 0.65, -14.8), (2.25, 1.35, 1.85), mat="dark_steel", segments=14, rings=6)
        fc.dome(ctx, lod, "HULL__BowOpticsLens", (0.0, 0.65, -16.1), (1.45, 0.85, 0.95), mat="emerald", segments=12, rings=5)

        # Signature sleek twin bow sensor prongs + violet neutralization pods!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            prong = [
                fc.prow_tip(-26.4, -1.25, 1.05, hx=0.38, cx=side * 4.35),
                fc.st(-24.4, -1.45, 1.35, 1.25, cx=side * 4.35, chamfer=0.45),
                fc.st(-17.0, -1.75, 1.85, 1.95, cx=side * 4.95, chamfer=0.65),
                fc.st(-5.5, belly, 2.15, 2.25, cx=side * 5.65, chamfer=0.72),
            ]
            fc.loft(ctx, lod, f"HULL__SensorProng{tag}", prong, mat="pearl", bevel=0.05)
            fc.box(ctx, lod, f"HULL__ProngEmitter{tag}", (side * 4.35, -0.05, -24.4), (1.75, 1.05, 1.4), mat="emerald", bevel=0.02)
            if lod != "LOD2":
                fc.box(ctx, lod, f"HULL__ProngStripe{tag}", (side * 6.25, 0.15, -16.5), (0.45, 0.55, 10.5), mat="violet")
            # Sculpted flanking neutralization pods (U2/U3) with chamfered armor trim ribs.
            fc.loft(ctx, lod, f"HULL__NeutralPod{tag}", [
                fc.st(2.5, -1.55, 1.48, 1.15, cx=side * 7.2, chamfer=0.42),
                fc.st(8.5, -1.65, 1.62, 1.35, cx=side * 7.4, chamfer=0.48),
                fc.st(14.5, -1.55, 1.48, 1.15, cx=side * 7.2, chamfer=0.42),
            ], mat="violet", bevel=0.04)
            if lod != "LOD2":
                for zb, bt in ((5.5, "F"), (11.5, "A")):
                    fc.box(ctx, lod, f"HULL__NeutralRib{tag}_{bt}", (side * 8.65, 0.0, zb), (0.45, 2.4, 1.2), mat="dark_steel", bevel=0.02)

        fc.armor_ribs(ctx, lod, "HULL__ForeSensorRib", 2.92, [-9.0, -3.5], 4.2, thickness=0.35, depth=0.95, mat="violet")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 5.8, 0.4, 15.5, 22.8, 0.9, 1.6, count=4, fin_mat="dark_steel", base_mat="violet")
        fc.shrouded_engine_pair(ctx, lod, 3.0, 0.25, 25.6, 1.52, 5.0, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=14)

    fc.add_job_hardpoints(ctx, accent="emerald", scale=0.95)
    fc.col_box(ctx, "CoreHull", (0.0, 1.2, 0.5), (17.8, 6.8, 53.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "minengeleit_29": build_minengeleit_29,
    "minenjaeger_30": build_minenjaeger_30,
    "escape_capsule": caps.build_standalone_capsule,
}
