"""High-craft sculpted builders for Frigates (15 Dauerwache, 16 Tiefenjäger, 17 Konvoischild).

- Flat landing-safe undersides on ALL three (no ventral bay on 15, no deep ventral keel on 16!).
- Integrated sweeping hull bridges (no rectangular citadel bricks).
- Turrets strictly +Y with zero turret mounds and real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_dauerwache_15(ctx):
    """15 Dauerwache (B): 58u sculpted arrow frigate, stepped integrated crest, triple engines."""
    belly = -2.35
    # Organic rising command crest (Y=5.15 over Z=-2..+6 for flush T0) stepping down smoothly
    # to aft flush T1 deck (Y=3.05 over Z=13..22) — zero stacked citadel box!
    hull = [
        fc.prow_tip(-31.2, -1.45, 0.85, hx=0.38),
        fc.st(-28.4, -1.75, 1.25, 1.95, chamfer=0.52),
        fc.st(-21.5, belly, 2.15, 3.85, chamfer=0.88),
        fc.st(-17.0, belly, 3.05, 5.25, chamfer=1.08),  # flush bow T2 foredeck
        fc.st(-10.0, belly, 3.05, 5.85, chamfer=1.15),
        fc.st(-4.5, belly, 5.35, 6.62, chamfer=1.05),  # integrated sweeping command glacis (flat ±X wall for 2x side pods)
        fc.st(6.5, belly, 5.35, 6.62, chamfer=1.05),   # flush T0 deck
        fc.st(11.5, belly, 3.05, 6.65, chamfer=1.25),  # flush T1 & U2 aft deck
        fc.st(23.0, belly, 3.05, 5.85, chamfer=1.15),
        fc.st(27.8, -1.95, 2.45, 4.65, chamfer=0.92),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.07)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -9.5, -5.2, 3.25, 5.05, 2.6, 3.4, glass_mat="sensor", brow_mat="steel")

        # Stepped steel shoulder supply/90°-turret sponsons (T3/T4 at X=±10.05, U0/U1 aft) + forward bow casemates.
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__SupplySponson{tag}", [
                fc.st(-6.5, -2.0, 2.05, 2.25, cx=side * 7.8, chamfer=0.45),
                fc.st(4.0, -2.15, 2.05, 2.25, cx=side * 7.8, chamfer=0.45),
                fc.st(13.5, -2.0, 2.05, 1.95, cx=side * 7.6, chamfer=0.45),
            ], mat="steel", bevel=0.05)
            fc.loft(ctx, lod, f"HULL__BowCasemate{tag}", [
                fc.st(-21.2, -1.85, 0.72, 0.85, cx=side * 4.2, chamfer=0.25),
                fc.st(-13.5, -1.95, 1.05, 1.15, cx=side * 4.8, chamfer=0.32),
            ], mat="dark_steel", bevel=0.03)
            # Swept stern stabilizer fins.
            fc.loft(ctx, lod, f"HULL__SternFin{tag}", [
                fc.st(18.0, 1.8, 2.6, 0.32, cx=side * 4.8, chamfer=0.10),
                fc.st(25.2, 1.8, 4.4, 0.30, cx=side * 5.2, chamfer=0.10),
                fc.st(27.4, 1.6, 4.1, 0.24, cx=side * 5.3, chamfer=0.08),
            ], mat="steel", bevel=0.025)

        fc.intake_pair(ctx, lod, "HULL__MidIntake", 6.2, 0.25, -12.5, -4.5, 1.55, 1.85, mat="steel", throat_mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 6.2, 0.45, 13.5, 24.5, 1.0, 1.9, count=5, fin_mat="dark_steel", base_mat="steel")
        fc.armor_ribs(ctx, lod, "HULL__ForeRib", 3.02, [-16.6, -10.2], 3.4, thickness=0.45, depth=0.85, mat="dark_steel")

        # Signature triangular triple stern drives!
        fc.shrouded_engine_pair(ctx, lod, 2.9, -0.45, 28.6, 1.58, 5.4, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="Lo")
        fc.shrouded_engine_single(ctx, lod, 0.0, 1.75, 28.6, 1.68, 5.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=14, tag="Top")

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.05)
    fc.col_box(ctx, "CoreHull", (0.0, 1.5, 0.0), (19.6, 8.5, 61.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_tiefenjaeger_16(ctx):
    """16 Tiefenjäger (G): 56u sculpted hunter spindle, flat landing belly, dorsal sonar fin."""
    belly = -1.95
    # Landing-safe flat belly (deep protruding ventral keel replaced by sleek dorsal/flank
    # sonar fins so ship lands cleanly!). Flush T0 deck at Y=2.72 over Z=12..21!
    # Pointed prow + extended flat dorsal crest (Y=3.60 at Z=-10.2..-3.0) so both escape capsules at Z=-6.2 sit 100% clear behind BridgeVisor!
    hull = [
        fc.prow_tip(-30.0, -1.05, 0.65, hx=0.30),
        fc.st(-27.2, -1.25, 1.05, 1.45, chamfer=0.48),
        fc.st(-20.2, belly, 2.35, 3.45, chamfer=1.02),  # flush bow T1 foredeck
        fc.st(-14.2, belly, 2.35, 4.05, chamfer=1.15),
        fc.st(-10.8, belly, 3.60, 4.35, chamfer=1.25),  # integrated sleek command crest
        fc.st(-2.8, belly, 3.60, 4.65, chamfer=1.35),   # flat dorsal capsule bay deck
        fc.st(6.5, belly, 2.72, 4.65, chamfer=1.35),    # flush T0 deck
        fc.st(21.5, belly, 2.72, 4.05, chamfer=1.18),
        fc.st(27.8, -1.55, 1.85, 2.65, chamfer=0.80),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="utility", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -14.2, -11.2, 2.38, 3.55, 1.65, 2.20, glass_mat="sensor", brow_mat="violet")

        # Sleek low-profile dorsal sonar crest shifted aft of capsule bays (Z=-2.2..+8.5)!
        fc.loft(ctx, lod, "HULL__SonarCrest", [
            fc.st(-2.2, 2.8, 3.65, 0.58, chamfer=0.18),
            fc.st(2.5, 2.6, 3.85, 0.64, chamfer=0.20),
            fc.st(8.5, 2.4, 3.25, 0.48, chamfer=0.15),
        ], mat="violet", bevel=0.03)
        fc.box(ctx, lod, "HULL__SonarStrip", (0.0, 3.74, 2.5), (0.72, 0.34, 5.2), mat="emerald")

        # Swept midship missile shoulders (M0/M1) + outer emerald sensor blades + flank fins.
        wing_pts = [(4.2, -5.0), (8.6, 1.0), (8.4, 11.5), (4.0, 14.0)]
        fc.mirror_prism(ctx, lod, "HULL__FlankWing", wing_pts, -0.35, 0.75, mat="utility", bevel=0.03)
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__MissilePod{tag}", [
                fc.st(-5.5, -1.45, 1.25, 1.15, cx=side * 5.2, chamfer=0.35),
                fc.st(2.5, -1.65, 1.48, 1.35, cx=side * 5.4, chamfer=0.42),
                fc.st(7.5, -1.45, 1.25, 1.15, cx=side * 5.2, chamfer=0.35),
            ], mat="violet", bevel=0.04)
            # Aft flanking 90° ±X turret sponsons raised cleanly above FlankWing (top Y=0.025) so side turrets sit proud!
            fc.loft(ctx, lod, f"HULL__TurretSponson{tag}", [
                fc.st(7.2, -0.75, 2.65, 2.25, cx=side * 5.8, chamfer=0.42),
                fc.st(14.8, -0.75, 2.65, 2.25, cx=side * 5.8, chamfer=0.42),
            ], mat="steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__EmeraldEdge{tag}", (side * 6.75, 0.15, 2.5), (0.38, 0.52, 12.0), mat="emerald")

        fc.radiator_bank(ctx, lod, "HULL__AftRad", 4.3, 0.3, 14.5, 23.5, 0.85, 1.45, count=4, fin_mat="dark_steel", base_mat="violet")
        fc.shrouded_engine_pair(ctx, lod, 2.4, 0.2, 28.6, 1.48, 5.4, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=14)

    fc.add_job_hardpoints(ctx, accent="emerald", scale=1.0)
    fc.col_box(ctx, "CoreHull", (0.0, 1.6, 0.5), (17.8, 7.6, 59.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_konvoischild_17(ctx):
    """17 Konvoischild (B): 60u Aegis escort frigate, sculpted radar pyramid & shoulder sponsons."""
    belly = -2.55
    # Flat landing-safe belly; sweeping glacis up to integrated bridge/radar base!
    hull = [
        fc.prow_tip(-31.6, -1.65, 1.15, hx=0.45),
        fc.st(-28.8, -1.95, 1.65, 2.65, chamfer=0.72),
        fc.st(-24.2, belly, 2.78, 5.25, chamfer=1.12),  # flush bow T4 foredeck
        fc.st(-17.8, belly, 2.78, 6.15, chamfer=1.22),
        fc.st(-6.0, belly, 3.18, 7.45, chamfer=1.40),
        fc.st(12.0, belly, 3.35, 7.85, chamfer=1.42),
        fc.st(17.0, belly, 3.08, 7.25, chamfer=1.30),
        fc.st(27.8, belly, 3.08, 6.25, chamfer=1.18),   # flush stern T5 deck
        fc.st(29.6, -2.05, 2.35, 4.85, chamfer=0.92),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="steel", bevel=0.07)

        # Integrated sloped Aegis command-radar pyramid (flat side wall at X=±4.6 hosting 2x ±X escape pods!).
        fc.loft(ctx, lod, "HULL__AegisBase", [
            fc.st(-4.0, 2.6, 4.8, 3.8, chamfer=1.05),
            fc.st(1.5, 2.6, 6.5, 4.6, chamfer=0.85),
            fc.st(9.5, 2.6, 6.5, 4.6, chamfer=0.85),
            fc.st(14.5, 2.6, 4.2, 3.6, chamfer=1.00),
        ], mat="steel", bevel=0.05)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -2.8, 1.2, 4.2, 5.8, 2.3, 3.0, glass_mat="sensor", brow_mat="dark_steel")
        fc.cyl(ctx, lod, "HULL__RadarPyramid", (0.0, 7.6, 5.5), 3.2, 3.2, mat="dark_steel", axis="Y", segments=8, radius_top=1.25)
        if lod != "LOD2":
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__AegisArray{tag}", (side * 2.95, 6.9, 5.5), (0.65, 1.65, 2.4), mat="red", bevel=0.02)
            fc.box(ctx, lod, "HULL__AegisArrayFwd", (0.0, 7.0, 2.65), (2.4, 1.65, 0.65), mat="red", bevel=0.02)

        # Sculpted wide armored shoulder sponsons carrying 4x 90° ±X PD turrets (T0-T3 at X=±9.85, Y=0.90)!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__ShoulderSponson{tag}", [
                fc.st(-4.0, -1.65, 3.1, 1.65, cx=side * 7.2, chamfer=0.45),
                fc.st(-1.5, -1.85, 3.68, 2.45, cx=side * 7.4, chamfer=0.55),
                fc.st(15.5, -1.85, 3.68, 2.45, cx=side * 7.4, chamfer=0.55),
                fc.st(19.0, -1.65, 2.9, 1.65, cx=side * 7.0, chamfer=0.45),
            ], mat="steel", bevel=0.05)
            fc.box(ctx, lod, f"HULL__ShoulderStripe{tag}", (side * 9.85, -1.10, 7.0), (0.45, 0.55, 14.0), mat="red", bevel=0.02)

        # Foredeck flush VLS armor surround (M0/M1).
        fc.box(ctx, lod, "HULL__ForeVlsArmor", (0.0, 3.08, -12.5), (6.6, 0.72, 11.2), mat="dark_steel", bevel=0.03)
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 6.4, 0.4, 17.5, 26.5, 1.0, 1.9, count=5, fin_mat="dark_steel", base_mat="steel")
        fc.shrouded_engine_pair(ctx, lod, 3.4, 0.2, 30.6, 1.92, 5.8, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14)

    fc.add_job_hardpoints(ctx, accent="red", scale=1.10)
    fc.col_box(ctx, "CoreHull", (0.0, 3.2, 0.5), (20.2, 12.6, 63.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "dauerwache_15": build_dauerwache_15,
    "tiefenjaeger_16": build_tiefenjaeger_16,
    "konvoischild_17": build_konvoischild_17,
    "escape_capsule": caps.build_standalone_capsule,
}
