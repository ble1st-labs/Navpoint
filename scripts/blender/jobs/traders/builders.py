"""High-craft sculpted builders for Traders (07 Karawane, 08 Kontor, 09 Kurier).

- Flat landing-safe undersides on ALL three (Kurier vault moved flush dorsal/flank,
  zero ventral hardpoints or belly protrusions!).
- Bridges seamlessly sculpted into HULL__MainBody; real Boolean turret recesses!
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_karawane_07(ctx):
    """07 Karawane (U): 60u 3-section articulated heavy freight train, integrated bow/aft crests."""
    belly = -2.8
    # Hull sweeps smoothly up at bow (T0 Y=4.98 at Z=-22.5) and aft (T1 Y=5.58 at Z=24.5)!
    hull = [
        fc.st(-29.6, -2.2, 2.8, 3.0, chamfer=1.2),
        fc.st(-25.2, belly, 4.98, 6.0, chamfer=1.00),  # integrated bow cab + T0 deck + flat ±X wall for 2x side pods
        fc.st(-19.2, belly, 4.98, 6.0, chamfer=1.00),
        fc.st(-17.0, belly, 3.65, 6.4, chamfer=1.85),
        fc.st(18.0, belly, 3.65, 6.4, chamfer=1.85),
        fc.st(21.2, belly, 5.58, 6.0, chamfer=1.45),   # integrated aft command crest + T1 deck
        fc.st(27.5, belly, 5.58, 5.4, chamfer=1.35),
        fc.st(29.8, -2.3, 4.0, 4.2, chamfer=1.15),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.07)
        fc.bow_cap(ctx, lod, "HULL__BowProwCap", -29.6, -2.2, 2.8, 3.0, depth=1.8, mat="dark_steel", accent_mat="hazard")
        fc.integrated_visor(ctx, lod, "HULL__BowVisor", -28.8, -25.6, 2.75, 4.75, 2.2, 3.0, glass_mat="sensor", brow_mat="steel", style="industrial")

        # Three distinct angled-shoulder armored cargo cars + ribbed coupler rings!
        for idx, zc in enumerate((-13.0, 0.5, 14.0)):
            car = [
                fc.st(zc - 5.0, -2.5, 3.92, 6.5, chamfer=1.85),
                fc.st(zc - 3.6, -2.5, 3.92, 7.1, chamfer=1.85),
                fc.st(zc + 3.6, -2.5, 3.92, 7.1, chamfer=1.85),
                fc.st(zc + 5.0, -2.5, 3.92, 6.5, chamfer=1.85),
            ]
            fc.loft(ctx, lod, f"HULL__CargoCar_{idx}", car, mat="sand", bevel=0.05)
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__CargoPod{tag}_{idx}", (side * 7.9, 0.45, zc), (2.2, 4.2, 7.8), mat="rust", bevel=0.04)
                if lod != "LOD2" and idx != 1:
                    fc.box(ctx, lod, f"HULL__PodStrap{tag}_{idx}", (side * 8.1, 0.45, zc), (2.4, 4.5, 1.2), mat="dark_steel")
            if idx < 2:
                fc.box(ctx, lod, f"HULL__CouplerRing_{idx}", (0.0, 0.45, zc + 6.75), (12.8, 5.4, 2.1), mat="red", bevel=0.04)
                if lod != "LOD2":
                    fc.box(ctx, lod, f"HULL__CouplerCollar_{idx}", (0.0, 0.45, zc + 6.75), (13.3, 4.2, 0.85), mat="dark_steel")

        fc.conduit_pair(ctx, lod, "HULL__TrainConduit", 1.7, 3.85, -18.0, 20.0, 0.32, mat="dark_steel", clamp_mat="hazard", clamps=5)
        # Spaced stacked 2x2 engine pairs (ΔY=3.20 > 2*1.45, bottom -2.40 > belly -2.80 -> zero vertical clipping!).
        fc.shrouded_engine_pair(ctx, lod, 3.4, 2.25, 30.6, 1.45, 5.6, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="Up")
        fc.shrouded_engine_pair(ctx, lod, 3.4, -0.95, 30.6, 1.45, 5.6, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="Lo")

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.15)
    fc.col_box(ctx, "CoreHull", (0.0, 1.5, 0.5), (18.8, 9.2, 62.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_kontor_08(ctx):
    """08 Kontor (U): 44u coastal freighter-tug with low work deck, crane arch & sculpted aft bridge."""
    belly = -2.4
    # Integrated rising aft bridge (sweeps from Z=5.5 up to flush T0 deck at Y=6.88, Z=10..19!).
    hull = [
        fc.st(-21.8, -1.8, 1.8, 2.4, chamfer=0.95),
        fc.st(-16.5, belly, 3.28, 5.8, chamfer=1.35),  # elevated bow T1 defense deck
        fc.st(-10.5, belly, 3.28, 6.2, chamfer=1.35),
        fc.st(-7.5, belly, 2.65, 6.5, chamfer=1.55),
        fc.st(4.5, belly, 2.65, 6.6, chamfer=1.55),
        fc.st(9.5, belly, 6.88, 5.8, chamfer=1.45),   # sweeping integrated aft bridge glacis
        fc.st(19.2, belly, 6.88, 5.4, chamfer=1.35),  # flush T0 roof deck
        fc.st(22.0, -2.0, 4.2, 4.2, chamfer=1.15),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.07)
        fc.bow_cap(ctx, lod, "HULL__TugBowFender", -21.8, -1.8, 1.8, 2.4, depth=1.6, mat="dark_steel", accent_mat="signal")
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 6.2, 9.2, 4.55, 6.45, 2.4, 3.0, glass_mat="sensor", brow_mat="steel")

        # Forward working deck container holds + slimmer aft-shifted crane arch for cleaner T1 firing arc!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__CargoHold{tag}", [
                fc.st(-14.5, 0.8, 3.05, 1.35, cx=side * 5.0, chamfer=0.32),
                fc.st(-0.5, 0.8, 3.05, 1.45, cx=side * 5.0, chamfer=0.35),
            ], mat="signal", bevel=0.04)
            fc.loft(ctx, lod, f"HULL__CranePillar{tag}", [
                fc.st(0.2, 2.6, 5.1, 0.58, cx=side * 5.8, chamfer=0.18),
                fc.st(2.2, 2.6, 5.1, 0.58, cx=side * 5.8, chamfer=0.18),
            ], mat="signal", bevel=0.03)
            # Outer rub-rail fender along coastal tug hull.
            fc.box(ctx, lod, f"HULL__Fender{tag}", (side * 6.85, 0.2, -2.0), (0.95, 1.35, 24.0), mat="dark_steel", bevel=0.03)
        fc.box(ctx, lod, "HULL__CraneBridge", (0.0, 4.95, 1.2), (12.6, 0.85, 1.75), mat="dark_steel", bevel=0.03)
        fc.armor_ribs(ctx, lod, "HULL__DeckRib", 2.68, [-6.5, -2.5, 3.5], 3.4, thickness=0.25, depth=0.85, mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 6.2, 1.2, 11.0, 19.5, 1.0, 2.2, count=4, fin_mat="dark_steel", base_mat="signal")

        fc.shrouded_engine_pair(ctx, lod, 3.1, 0.4, 23.0, 1.85, 5.4, shroud_mat="utility", nozzle_mat="dark_steel", collar_mat="signal", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="signal", scale=1.0)
    fc.col_box(ctx, "CoreHull", (0.0, 2.2, 0.5), (15.0, 10.2, 46.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_kurier_09(ctx):
    """09 Kurier (G): 28u high-speed courier dart, giant nacelles, flat belly & flush dorsal vault."""
    belly = -0.82
    # Clean flat landing belly! Dorsal deck sits at Y=1.42 over Z=2..8 for flush T0!
    hull = [
        fc.prow_tip(-15.4, -0.38, 0.30, hx=0.20),
        fc.st(-13.4, -0.52, 0.55, 0.92, chamfer=0.32),
        fc.st(-8.8, belly, 1.15, 2.25, chamfer=0.80),
        fc.st(-6.2, belly, 1.38, 2.65, chamfer=0.90),
        fc.st(-1.0, belly, 1.46, 3.15, chamfer=1.05),
        fc.st(4.5, belly, 1.42, 3.05, chamfer=1.02),  # flush T0 deck
        fc.st(10.5, belly, 1.25, 2.45, chamfer=0.82),
        fc.st(13.2, -0.68, 0.92, 1.75, chamfer=0.58),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.05)

        # Flush armored dorsal-aft courier vault bay (replaces ventral pod for clean landing!).
        vault = [
            fc.st(6.8, 0.85, 1.78, 1.42, chamfer=0.40),
            fc.st(11.4, 0.85, 1.68, 1.28, chamfer=0.36),
        ]
        fc.loft(ctx, lod, "HULL__VaultBay", vault, mat="violet", bevel=0.03)

        # Forward swept canards + main swept wings carrying oversized emerald-ringed nacelles!
        canard_pts = [(1.6, -9.2), (4.6, -7.2), (4.4, -5.8), (2.2, -6.4)]
        fc.mirror_prism(ctx, lod, "HULL__Canard", canard_pts, -0.05, 0.36, mat="violet", bevel=0.02)
        wing_pts = [(2.4, -1.8), (6.4, 2.2), (6.3, 8.0), (2.2, 9.6)]
        fc.mirror_prism(ctx, lod, "HULL__Wing", wing_pts, 0.05, 0.66, mat="pearl", bevel=0.03)

        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            # Matched 16-segment violet intake cap (radius_top=1.60 inset cleanly inside 1.72 body -> zero clipping triangles!).
            fc.cyl(ctx, lod, f"HULL__BigNacelle{tag}", (side * 6.0, 0.38, 6.0), 1.72, 11.4, mat="pearl", axis="Z", segments=16)
            fc.cyl(ctx, lod, f"HULL__NacIntake{tag}", (side * 6.0, 0.38, -0.05), 1.18, 1.25, mat="violet", axis="Z", segments=16, radius_top=1.60)
            fc.cyl(ctx, lod, f"HULL__NacGlowRing{tag}", (side * 6.0, 0.38, 11.6), 1.50, 0.78, mat="emerald", axis="Z", segments=16)
            fc.cyl(ctx, lod, f"HULL__NacNozzle{tag}", (side * 6.0, 0.38, 12.15), 1.15, 0.65, mat="dark_steel", axis="Z", segments=14)
            if lod != "LOD2":
                fc.box(ctx, lod, f"HULL__NacStrake{tag}", (side * 7.65, 0.38, 6.2), (0.45, 0.42, 8.6), mat="violet", bevel=0.02)
                fc.cyl(ctx, lod, f"HULL__NacBand{tag}", (side * 6.0, 0.38, 5.2), 1.82, 0.75, mat="violet", axis="Z", segments=14)

    fc.add_job_hardpoints(ctx, accent="emerald", scale=0.72)
    fc.col_box(ctx, "CoreHull", (0.0, 0.5, 0.2), (16.5, 4.2, 28.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "karawane_07": build_karawane_07,
    "kontor_08": build_kontor_08,
    "kurier_09": build_kurier_09,
    "escape_capsule": caps.build_standalone_capsule,
}
