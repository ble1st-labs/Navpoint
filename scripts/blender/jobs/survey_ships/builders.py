"""High-craft sculpted builders for Survey ships (10 Vermessungsstern, 12 Gassammler).

- Flat landing-safe undersides; zero ventral hardpoints or belly protrusions.
- Integrated hull bridges; flush dorsal turret decks with real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_vermessungsstern_10(ctx):
    """10 Vermessungsstern (G): 46u sculpted symmetric cartography ship with twin lab nacelles & dorsal crossbar."""
    belly = -1.95
    # Pointed sleek prow -> flat bow foredeck (Y=2.38 at Z=-20.0..-15.0 for T1), rising bridge crest, flat T0 deck at Y=2.75!
    hull = [
        fc.prow_tip(-24.2, -1.05, 0.75, hx=0.35),
        fc.st(-22.2, -1.35, 1.35, 1.85, chamfer=0.60),
        fc.st(-20.0, belly, 2.38, 3.45, chamfer=0.95),  # flush bow T1 foredeck
        fc.st(-14.8, belly, 2.38, 4.15, chamfer=1.10),
        fc.st(-10.5, belly, 3.45, 4.95, chamfer=1.35),  # integrated sleek bridge crest
        fc.st(-4.5, belly, 3.35, 5.45, chamfer=1.45),
        fc.st(3.5, belly, 2.85, 5.35, chamfer=1.40),
        fc.st(11.0, belly, 2.75, 4.85, chamfer=1.25),   # flush T0 deck
        fc.st(18.5, belly, 2.75, 4.15, chamfer=1.10),
        fc.st(22.8, -1.65, 2.05, 2.95, chamfer=0.80),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -14.2, -10.8, 2.38, 3.48, 1.95, 2.55, glass_mat="sensor", brow_mat="violet")

        # Symmetric port & starboard laboratory outrigger nacelles (clear above landing belly!).
        arm_pts = [(4.8, -9.5), (9.4, -7.0), (9.6, 3.5), (4.8, 5.5)]
        fc.mirror_prism(ctx, lod, "HULL__LabArm", arm_pts, 0.45, 1.65, mat="steel", bevel=0.04)
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.cyl(ctx, lod, f"HULL__LabNacelle{tag}", (side * 9.4, 0.45, -1.8), 2.15, 14.5, mat="gunmetal", axis="Z", segments=14)
            if lod != "LOD2":
                for zb, bt in ((-6.5, "F"), (-1.8, "M"), (2.8, "A")):
                    fc.cyl(ctx, lod, f"HULL__LabRing{tag}_{bt}", (side * 9.4, 0.45, zb), 2.30, 0.65, mat="violet", axis="Z", segments=14)
            fc.dome(ctx, lod, f"HULL__LabCap{tag}", (side * 9.4, 0.45, -9.2), (1.85, 1.85, 1.15), mat="emerald", segments=12, rings=5)

        # Signature sculpted dorsal sensor crossbar raised +1.05u so both sensor rings clear both lab nacelles cleanly!
        fc.loft(ctx, lod, "HULL__SensorMast", [
            fc.st(2.6, 2.5, 5.75, 1.35, chamfer=0.42),
            fc.st(6.0, 2.5, 5.75, 1.35, chamfer=0.42),
        ], mat="violet", bevel=0.04)
        fc.box(ctx, lod, "HULL__SensorCrossbar", (0.0, 5.65, 4.3), (19.6, 1.20, 2.5), mat="utility", bevel=0.04)
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.ring(ctx, lod, f"HULL__SurveyRing{tag}", (side * 8.4, 5.65, 4.3), 2.28, 1.56, 1.10, mat="pearl", axis="Z", segments=16)
            fc.cyl(ctx, lod, f"HULL__SurveyHub{tag}", (side * 8.4, 5.65, 4.3), 0.76, 2.8, mat="emerald", axis="Z", segments=12)
            # Sculpted forward flank sensor cheeks (U0/U1).
            fc.loft(ctx, lod, f"HULL__FlankPod{tag}", [
                fc.st(-16.2, -1.45, 1.18, 0.95, cx=side * 5.0, chamfer=0.32),
                fc.st(-12.5, -1.65, 1.42, 1.15, cx=side * 5.3, chamfer=0.38),
                fc.st(-8.8, -1.45, 1.18, 0.95, cx=side * 5.0, chamfer=0.32),
            ], mat="utility", bevel=0.03)

        fc.radiator_bank(ctx, lod, "HULL__AftRad", 4.6, 0.5, 9.5, 18.5, 0.85, 1.5, count=4, fin_mat="dark_steel", base_mat="violet")
        fc.shrouded_engine_pair(ctx, lod, 2.6, 0.35, 23.6, 1.48, 5.4, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=14)

    fc.add_job_hardpoints(ctx, accent="utility", scale=0.95)
    fc.col_box(ctx, "CoreHull", (0.0, 2.0, 0.5), (24.0, 10.8, 50.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_gassammler_12(ctx):
    """12 Gassammler (G): 48u open ram-scoop funnel bow, 3 pressure tanks, flat belly & dorsal scoop U2."""
    belly = -2.4
    # Pull main hull front station back to Z=-20.6 behind the open ram-scoop funnel so the purple/emerald
    # collector ring frames a deep open dark intake throat (zero white wall blocking the scoop!).
    hull = [
        fc.st(-20.6, belly, 4.40, 6.2, chamfer=1.7),  # recessed bulkhead behind open funnel + flush bow T1 deck
        fc.st(-13.5, belly, 4.40, 5.4, chamfer=1.5),
        fc.st(-11.0, belly, 3.0, 4.8, chamfer=1.4),
        fc.st(-5.0, belly, 2.7, 4.3, chamfer=1.25),
        fc.st(11.0, belly, 2.7, 4.5, chamfer=1.25),
        fc.st(14.2, belly, 5.28, 5.2, chamfer=1.35),  # sweeping integrated stern bridge glacis
        fc.st(23.2, belly, 5.28, 5.0, chamfer=1.30),  # flush T0 deck
        fc.st(24.8, -2.0, 3.8, 4.4, chamfer=1.05),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.07)
        # Clearly readable armored industrial stern bridge crest overlooking the three gas tanks!
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 11.2, 14.8, 4.65, 6.25, 2.4, 3.0, glass_mat="sensor", brow_mat="dark_steel", style="industrial")

        # Open stepped ram-scoop collector funnel projecting forward ahead of the hull bulkhead (Y=1.0 -> clears belly -2.4!).
        fc.ring(ctx, lod, "HULL__ScoopRingOuter", (0.0, 1.0, -23.6), 4.6, 3.1, 2.4, mat="violet", axis="Z", segments=16)
        fc.ring(ctx, lod, "HULL__ScoopRingGlow", (0.0, 1.0, -22.3), 3.35, 2.35, 1.4, mat="emerald", axis="Z", segments=16)
        fc.cyl(ctx, lod, "HULL__ScoopThroat", (0.0, 1.0, -21.2), 2.55, 2.2, mat="dark_steel", axis="Z", segments=14)
        fc.cyl(ctx, lod, "HULL__ScoopCore", (0.0, 1.0, -22.0), 0.75, 2.0, mat="emerald", axis="Z", segments=10, radius_top=0.32)
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.box(ctx, lod, f"HULL__ScoopFin{tag}", (side * 6.0, 1.0, -21.2), (1.5, 4.2, 5.2), mat="violet", bevel=0.04)

        # Signature 3 parallel pressurized gas cylinders (raised cleanly above belly datum!).
        for idx, (tx, ty) in enumerate(((-4.9, 0.55), (4.9, 0.55), (0.0, 3.55))):
            fc.cyl(ctx, lod, f"HULL__GasTank_{idx}", (tx, ty, 0.8), 2.45, 23.0, mat="warm_grey", axis="Z", segments=16)
            if lod != "LOD2":
                for zb, bt in ((-7.5, "F"), (-2.0, "M1"), (3.5, "M2"), (9.0, "A")):
                    fc.cyl(ctx, lod, f"HULL__TankBand{bt}_{idx}", (tx, ty, zb), 2.66, 0.92, mat="violet", axis="Z", segments=14)

        fc.conduit_pair(ctx, lod, "HULL__GasManifold", 3.6, 2.75, -13.0, 12.0, 0.34, mat="dark_steel", clamp_mat="emerald", clamps=4)
        fc.shrouded_engine_pair(ctx, lod, 4.2, 0.25, 25.2, 1.95, 5.8, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=14)

    fc.add_job_hardpoints(ctx, accent="emerald", scale=1.05)
    fc.col_box(ctx, "CoreHull", (0.0, 1.8, 0.5), (16.8, 9.8, 50.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "vermessungsstern_10": build_vermessungsstern_10,
    "gassammler_12": build_gassammler_12,
    "escape_capsule": caps.build_standalone_capsule,
}
