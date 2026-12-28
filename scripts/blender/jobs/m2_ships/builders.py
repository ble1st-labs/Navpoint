"""High-craft sculpted builders for M2 Standard (B) and Hauler (U).

- Flat landing-safe undersides (nothing protruding below belly).
- Bridges sculpted seamlessly into HULL__MainBody (no stacked bridge boxes).
- Zero turret pedestals; flush dorsal turret decks with real Boolean recesses.
- Immutable Rust hardpoints: STANDARD_HARDPOINTS & HAULER_HARDPOINTS.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_standard(ctx):
    """ship.m2.standard (B - Bogenpanzer): 32u sculpted stealth patrol wedge."""
    belly = -1.15
    # Integrated bridge crest rises smoothly from Z=-11 to Z=-2.5, then drops cleanly
    # to exact Y=1.55 at Z=3..11 so standard_rotating_turret (0, 1.55, 6.0) sits flush!
    hull = [
        fc.prow_tip(-16.8, -0.78, 0.25, hx=0.26),
        fc.st(-15.0, -0.95, 0.58, 1.45, chamfer=0.35),
        fc.st(-12.5, belly, 1.10, 2.85, chamfer=0.58),
        fc.st(-8.0, belly, 1.75, 4.45, chamfer=0.82),
        fc.st(-4.2, belly, 2.48, 5.25, chamfer=0.92),  # integrated command crest
        fc.st(-0.5, belly, 2.38, 5.65, chamfer=0.96),
        fc.st(2.6, belly, 1.58, 5.75, chamfer=0.92),   # smooth step to flush turret deck
        fc.st(9.5, belly, 1.58, 5.45, chamfer=0.88),
        fc.st(13.8, belly, 1.40, 4.55, chamfer=0.72),
        fc.st(16.0, -0.95, 1.15, 3.45, chamfer=0.52),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="steel", bevel=0.06)

        # Integrated compact sloped command visor (1-crew patrol craft -> NOT oversized!).
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -7.2, -4.6, 1.80, 2.50, 1.05, 1.38, glass_mat="sensor", brow_mat="olive")

        # Stepped olive cheek armor & forward air/thermal intakes.
        fc.intake_pair(ctx, lod, "HULL__Intake", 4.95, 0.05, -6.8, 1.8, 1.95, 1.55, mat="olive", throat_mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__Rad", 5.55, 0.35, 3.5, 12.2, 0.72, 0.95, count=5, fin_mat="dark_steel", base_mat="olive")

        # Swept faceted wings reaching X=±14.25 so F1 (13.5, 0, 6.0) seats flush on stbd wingtip.
        wing_pts = [(4.4, -4.8), (13.8, 2.8), (14.3, 7.6), (12.0, 9.0), (4.2, 10.8)]
        fc.mirror_prism(ctx, lod, "HULL__Wing", wing_pts, -0.05, 0.88, mat="steel", bevel=0.04)
        # Stepped upper wing armor strake & leading-edge dark trim.
        strake_pts = [(5.0, -1.8), (11.2, 3.4), (11.4, 6.8), (5.0, 7.6)]
        fc.mirror_prism(ctx, lod, "HULL__WingArmor", strake_pts, 0.42, 0.24, mat="olive", bevel=0.02)

        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            # Sculpted wingtip stabilizer pods (starboard carries F1; port carries matching sensor pod for visual symmetry).
            fc.loft(
                ctx,
                lod,
                f"HULL__WingtipPod{tag}",
                [
                    fc.st(3.2, -0.58, 0.58, 0.78, cx=side * 13.5, chamfer=0.22),
                    fc.st(6.0, -0.64, 0.64, 0.92, cx=side * 13.5, chamfer=0.25),
                    fc.st(8.8, -0.52, 0.52, 0.76, cx=side * 13.5, chamfer=0.20),
                ],
                mat="dark_steel",
                bevel=0.025,
            )
            if side < 0.0:
                fc.cyl(ctx, lod, "HULL__PortWingSensor", (-13.5, 0.0, 2.5), 0.36, 1.8, mat="olive", axis="Z", segments=8, radius_top=0.18)
            # Swept angled twin stern fins (signature Bogenpanzer silhouette) with red tips.
            fc.loft(
                ctx,
                lod,
                f"HULL__SternFin{tag}",
                [
                    fc.st(9.5, 1.10, 1.95, 0.34, cx=side * 4.25, chamfer=0.10),
                    fc.st(13.2, 1.10, 3.55, 0.32, cx=side * 4.45, chamfer=0.10),
                    fc.st(15.2, 1.00, 3.35, 0.26, cx=side * 4.55, chamfer=0.08),
                ],
                mat="steel",
                bevel=0.025,
            )
            fc.box(ctx, lod, f"HULL__FinTip{tag}", (side * 4.50, 3.52, 14.1), (0.58, 0.36, 2.1), mat="red", bevel=0.02)
            # Twin rectangular shrouded vector thrusters.
            fc.box(ctx, lod, f"HULL__ThrustCowl{tag}", (side * 2.15, 0.05, 15.8), (2.55, 1.85, 2.8), mat="steel", bevel=0.03)
            fc.box(ctx, lod, f"HULL__ThrustNozzle{tag}", (side * 2.15, 0.05, 17.2), (2.15, 1.48, 1.2), mat="dark_steel", bevel=0.02)
            fc.box(ctx, lod, f"HULL__ThrustGlow{tag}", (side * 2.15, 0.05, 17.75), (1.68, 0.96, 0.28), mat="engine")

        # Flush nose chin fairing cradling F0 (0, -0.5, -14.5) without dropping below belly!
        fc.box(ctx, lod, "HULL__NoseChin", (0.0, -0.82, -13.6), (2.25, 0.62, 3.0), mat="dark_steel", bevel=0.02)
        fc.armor_ribs(ctx, lod, "HULL__DeckRib", 1.56, [3.2, 9.2], 2.9, thickness=0.26, depth=0.75, mat="dark_steel")

    fc.add_job_hardpoints(ctx, accent="red", scale=0.85)
    fc.col_box(ctx, "CoreHull", (0.0, 0.8, 0.8), (12.0, 4.8, 33.8))
    for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
        fc.col_box(ctx, f"Wing_{tag}", (side * 9.8, 0.1, 5.2), (10.2, 1.8, 12.8))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_hauler(ctx):
    """ship.m2.hauler (U - Used Universe): 66u sculpted industrial freighter, 8 pods, 2x 90° side casemates & side escape pods."""
    belly = -3.4
    # Sweeping industrial hull: forward flat-flank command brow at Z=-21..-15.5 (hx=6.3 for flush ±X side escape pods!),
    # flat 5.08u dorsal cargo/defense spine at Z=-11..+25.2 so hauler_external_defense (0, 5.05, 9.0) recesses flush!
    hull = [
        fc.st(-30.0, -2.4, 1.8, 1.9, chamfer=1.05),
        fc.st(-25.5, belly, 3.4, 4.6, chamfer=1.45),
        fc.st(-21.0, belly, 5.8, 6.3, chamfer=1.15),  # integrated forward command brow (flat ±X wall for side pods)
        fc.st(-15.5, belly, 5.7, 6.3, chamfer=1.15),
        fc.st(-11.0, belly, 5.08, 6.7, chamfer=1.95),  # smooth sloped chamfer transition to main spine
        fc.st(16.0, belly, 5.08, 6.7, chamfer=1.95),
        fc.st(25.2, belly, 5.08, 6.0, chamfer=1.75),
        fc.st(32.0, -2.9, 3.85, 4.5, chamfer=1.35),
        fc.st(36.0, -2.4, 2.85, 3.1, chamfer=1.05),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.08)
        fc.bow_cap(ctx, lod, "HULL__BowProwCap", -30.0, -2.4, 1.8, 1.9, depth=1.8, mat="dark_steel", accent_mat="hazard")

        # Integrated sloped cockpit visor sculpted right into the forward brow.
        fc.integrated_visor(ctx, lod, "HULL__CockpitVisor", -25.4, -21.6, 3.45, 5.65, 2.4, 3.2, glass_mat="sensor", brow_mat="steel", style="industrial")

        # Stepped rust dorsal spine armor ribs & industrial piping along deck (clear of dorsal T0 at Z=9.0!).
        fc.armor_ribs(ctx, lod, "HULL__SpineRib", 5.06, [-10.5, -2.0, 3.0, 15.0, 25.4], 5.1, thickness=0.38, depth=1.35, mat="rust")
        fc.conduit_pair(ctx, lod, "HULL__DeckPipe", 4.35, 5.15, -10.5, 26.5, 0.34, mat="dark_steel", clamp_mat="hazard", clamps=5)

        # 8 closed ribbed cargo pods (4 per flank) split cleanly around midship 90° side-turret casemate at Z=1.5!
        pod_z = (-11.8, -5.0, 8.0, 14.8)
        for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.box(ctx, lod, f"HULL__CargoRail{label}", (side * 6.55, 0.45, 1.5), (1.9, 3.6, 34.5), mat="dark_steel", bevel=0.04)
            # Heavy armored midship side-turret casemate projecting cleanly to X=±11.2 (29.12u scaled) at Y=1.0 (2.6u scaled),
            # giving the 90° port/starboard turrets 100% clear ventral (-Y) & flank fire arcs above landing belly!
            fc.loft(
                ctx,
                lod,
                f"HULL__SideCasemate{label}",
                [
                    fc.st(-1.4, -1.65, 3.65, 2.55, cx=side * 8.65, chamfer=0.52),
                    fc.st(4.4, -1.65, 3.65, 2.55, cx=side * 8.65, chamfer=0.52),
                ],
                mat="rust",
                bevel=0.05,
            )
            for idx, zc in enumerate(pod_z):
                mat = "rust" if (idx + (0 if side < 0 else 1)) % 2 == 0 else "warm_grey"
                fc.cyl(ctx, lod, f"HULL__CargoPod{label}_{idx}", (side * 8.65, 0.45, zc), 2.30, 5.8, mat=mat, axis="Z", segments=12)
                if lod != "LOD2":
                    for dz, btag in ((-1.9, "F"), (1.9, "A")):
                        fc.cyl(ctx, lod, f"HULL__PodStrap{label}_{idx}_{btag}", (side * 8.65, 0.45, zc + dz), 2.46, 0.52, mat="dark_steel", axis="Z", segments=12)
                    fc.box(ctx, lod, f"HULL__PodClamp{label}_{idx}", (side * 7.25, 0.45, zc), (2.4, 2.4, 1.3), mat="hazard")

            # Armored bumper fenders at bow (clear ahead of side escape pods at Z=-18.2).
            fc.box(ctx, lod, f"HULL__BowBumper{label}", (side * 4.8, -0.6, -24.5), (1.6, 2.2, 5.6), mat="rust", bevel=0.04)

        fc.radiator_bank(ctx, lod, "HULL__AftRad", 6.4, 0.8, 19.5, 29.5, 1.2, 2.4, count=5, fin_mat="dark_steel", base_mat="rust")
        fc.shrouded_engine_pair(ctx, lod, 5.2, 0.3, 34.0, 2.55, 8.2, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=14)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.25)
    fc.col_box(ctx, "CoreHull", (0.0, 1.2, 3.5), (14.0, 9.6, 67.0))
    for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
        fc.col_box(ctx, f"Cargo_{label}", (side * 8.65, 0.45, 1.5), (5.4, 5.4, 34.5))
        fc.col_box(ctx, f"Engine_{label}", (side * 5.2, 0.3, 34.2), (6.0, 6.0, 9.2))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "standard_ship": build_standard,
    "hauler_ship": build_hauler,
    "escape_capsule": caps.build_standalone_capsule,
}
