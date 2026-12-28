"""High-craft sculpted builders for Corvettes (18 Küstenschwarm, 19 Küstenspeer, 20 Tarnessel).

- Flat landing-safe undersides on ALL three (no ventral hardpoints).
- Bridges/canopies integrated into HULL__MainBody; zero turret mounds; real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_kuestenschwarm_18(ctx):
    """18 Küstenschwarm (U): 38u sculpted missile-boat wedge with integrated bridge & 2x2 racks."""
    belly = -1.75
    # Smoothly integrated command crest rising to Y=3.85 at Z=3..11 (flush T0 deck!) + flat foredeck (Y=2.28 at Z=-11.5..-4.0 for T1)!
    hull = [
        fc.prow_tip(-20.6, -0.95, 0.72, hx=0.32),
        fc.st(-18.2, -1.25, 1.15, 2.05, chamfer=0.50),
        fc.st(-12.5, belly, 2.28, 4.65, chamfer=0.88),  # flush bow T1 foredeck
        fc.st(-3.8, belly, 2.28, 6.25, chamfer=1.08),
        fc.st(2.2, belly, 3.85, 6.05, chamfer=1.15),   # integrated bridge crest + flush T0 deck
        fc.st(11.5, belly, 3.85, 5.85, chamfer=1.10),
        fc.st(16.0, belly, 2.55, 5.25, chamfer=0.95),  # flush aft U0 utility deck
        fc.st(19.0, -1.35, 2.05, 4.35, chamfer=0.82),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -2.2, 1.8, 2.55, 3.78, 2.4, 3.0, glass_mat="sensor", brow_mat="dark_steel")

        # Welded mismatched 2x2 armored missile launcher shoulders (signature U-family look!).
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__RackLo{tag}", [
                fc.st(-5.2, -1.35, 0.72, 1.25, cx=side * 7.0, chamfer=0.32),
                fc.st(8.5, -1.35, 0.72, 1.25, cx=side * 7.0, chamfer=0.32),
            ], mat="dark_steel", bevel=0.04)
            fc.loft(ctx, lod, f"HULL__RackHi{tag}", [
                fc.st(-1.5, 0.55, 2.28, 1.05, cx=side * 6.5, chamfer=0.28),
                fc.st(10.0, 0.55, 2.28, 1.05, cx=side * 6.5, chamfer=0.28),
            ], mat="utility", bevel=0.04)
            if lod != "LOD2":
                fc.box(ctx, lod, f"HULL__RackClamp{tag}", (side * 7.2, 0.65, 2.8), (1.9, 3.2, 1.15), mat="hazard", bevel=0.02)

        fc.armor_ribs(ctx, lod, "HULL__ForeArmor", 2.24, [-12.0, -4.0], 3.8, thickness=0.25, depth=0.85, mat="dark_steel")
        fc.conduit_pair(ctx, lod, "HULL__MissileFeed", 4.6, 2.55, -7.0, 12.0, 0.24, mat="dark_steel", clamp_mat="hazard", clamps=3)
        fc.shrouded_engine_pair(ctx, lod, 2.8, 0.25, 19.8, 1.62, 4.6, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=0.88)
    fc.col_box(ctx, "CoreHull", (0.0, 1.0, 0.5), (17.2, 6.2, 41.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_kuestenspeer_19(ctx):
    """19 Küstenspeer (U): 36u sculpted spear corvette with long 2-seat canopy & canards."""
    belly = -1.25
    # Sleek needle spear with flush T0 deck (Y=1.78 at Z=3..10) & aft dorsal U0 bay!
    hull = [
        fc.prow_tip(-19.8, -0.58, 0.38, hx=0.22),
        fc.st(-17.4, -0.82, 0.65, 1.05, chamfer=0.30),
        fc.st(-11.5, belly, 1.25, 2.05, chamfer=0.55),
        fc.st(-7.6, belly, 1.68, 2.85, chamfer=0.68),
        fc.st(-2.0, belly, 1.78, 3.55, chamfer=0.78),
        fc.st(10.5, belly, 1.78, 3.85, chamfer=0.82),  # flush T0 + U0 + T1 dorsal deck
        fc.st(16.2, belly, 1.78, 3.55, chamfer=0.72),
        fc.st(17.8, -0.95, 1.28, 2.75, chamfer=0.58),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.05)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -7.8, -4.6, 1.65, 2.55, 1.45, 2.05, glass_mat="sensor", brow_mat="dark_steel")

        # Forward canards + swept main wings with yellow combat stripes & wingtip strakes!
        canard_pts = [(1.6, -12.0), (5.4, -9.4), (5.2, -7.8), (2.2, -8.4)]
        fc.mirror_prism(ctx, lod, "HULL__Canard", canard_pts, -0.05, 0.42, mat="signal", bevel=0.02)
        wing_pts = [(3.1, 1.2), (9.2, 9.2), (8.8, 14.0), (3.0, 15.0)]
        fc.mirror_prism(ctx, lod, "HULL__Wing", wing_pts, -0.05, 0.66, mat="pearl", bevel=0.03)
        wing_cap = [(6.4, 5.8), (9.2, 9.2), (8.8, 14.0), (6.4, 14.2)]
        fc.mirror_prism(ctx, lod, "HULL__WingTip", wing_cap, 0.02, 0.72, mat="signal", bevel=0.02)

        fc.intake_pair(ctx, lod, "HULL__SideIntake", 3.45, -0.05, -6.5, 2.0, 1.25, 1.25, mat="dark_steel", throat_mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 3.7, 0.25, 9.5, 15.8, 0.65, 0.95, count=4, fin_mat="dark_steel", base_mat="signal")
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__TailFin{tag}", [
                fc.st(11.5, 1.3, 1.95, 0.22, cx=side * 2.8, chamfer=0.06),
                fc.st(16.0, 1.3, 3.15, 0.20, cx=side * 3.1, chamfer=0.06),
                fc.st(17.4, 1.1, 2.95, 0.16, cx=side * 3.2, chamfer=0.05),
            ], mat="pearl", bevel=0.02)

        fc.shrouded_engine_pair(ctx, lod, 1.85, 0.15, 18.6, 1.22, 4.4, shroud_mat="pearl", nozzle_mat="dark_steel", collar_mat="signal", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="signal", scale=0.80)
    fc.col_box(ctx, "CoreHull", (0.0, 0.9, 0.2), (18.8, 4.8, 38.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_tarnessel_20(ctx):
    """20 Tarnessel (G): 37u faceted chined stealth delta with layered armor creases & flat belly."""
    belly = -0.82
    # Razor-clean stealth flying-wing delta with chined facet spine rising gently to Y=1.65!
    hull = [
        fc.prow_tip(-20.2, -0.35, 0.25, hx=0.22),
        fc.st(-17.6, -0.48, 0.48, 1.25, chamfer=0.42),
        fc.st(-10.5, belly, 1.15, 4.45, chamfer=0.95),
        fc.st(-1.0, belly, 1.65, 8.85, chamfer=1.22),   # integrated low stealth crest + flush T0/T1 deck
        fc.st(10.5, belly, 1.62, 10.65, chamfer=1.18),
        fc.st(15.5, belly, 1.62, 9.25, chamfer=1.02),
        fc.st(18.0, -0.62, 0.95, 7.25, chamfer=0.82),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="dark_steel", bevel=0.04)

        # Layered angular stealth chine facets & integrated violet dorsal armor spine!
        spine = [
            fc.st(-11.5, 0.82, 1.48, 1.45, chamfer=0.45),
            fc.st(-5.5, 1.05, 1.98, 2.25, chamfer=0.62),  # sleek stealth canopy fairing
            fc.st(-0.5, 1.15, 1.75, 2.15, chamfer=0.55),
        ]
        fc.loft(ctx, lod, "HULL__StealthBrow", spine, mat="violet", bevel=0.03)
        fc.integrated_visor(ctx, lod, "HULL__StealthVisor", -10.4, -6.2, 1.38, 1.96, 1.15, 1.55, glass_mat="sensor", brow_mat="dark_steel")

        # Stepped wing-surface stealth facet plates (breaking up the wide dark triangle!).
        plate_pts = [(3.4, -4.5), (9.6, 4.5), (9.4, 13.5), (3.2, 14.5)]
        fc.mirror_prism(ctx, lod, "HULL__StealthPlate", plate_pts, 1.38, 0.42, mat="violet", bevel=0.025)
        edge_pts = [(6.5, 1.5), (10.5, 9.0), (9.8, 13.8), (6.2, 11.5)]
        fc.mirror_prism(ctx, lod, "HULL__StealthTrim", edge_pts, 1.54, 0.24, mat="steel", bevel=0.02)

        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            # Low canted stealth winglets + recessed rectangular stealth exhaust troughs!
            fc.box(ctx, lod, f"HULL__StealthExhaust{tag}", (side * 3.8, 0.22, 18.2), (3.5, 0.95, 2.2), mat="steel", bevel=0.02)
            fc.box(ctx, lod, f"HULL__ExhaustSlit{tag}", (side * 3.8, 0.22, 19.25), (2.7, 0.36, 0.32), mat="emerald")
            if lod != "LOD2":
                fc.box(ctx, lod, f"HULL__IntakeSlit{tag}", (side * 4.4, 0.35, -8.2), (1.6, 0.55, 2.8), mat="violet", bevel=0.02)

    fc.add_job_hardpoints(ctx, accent="violet", scale=0.80)
    fc.col_box(ctx, "CoreHull", (0.0, 0.6, 0.5), (21.6, 3.2, 38.8))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "kuestenschwarm_18": build_kuestenschwarm_18,
    "kuestenspeer_19": build_kuestenspeer_19,
    "tarnessel_20": build_tarnessel_20,
    "escape_capsule": caps.build_standalone_capsule,
}
