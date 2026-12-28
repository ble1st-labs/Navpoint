"""High-craft sculpted builders for Fighters (04 Sturmpfeil, 05 Pfeil, 06 Spähpfeil).

- Flat landing-safe undersides; zero ventral protrusions.
- Streamlined fighter bubble canopies integrated into dorsal spine.
- Layered armor, intakes, radiators, shrouded thrusters, real wingtip/canard detailing.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_sturmpfeil_04(ctx):
    """04 Sturmpfeil (B): 24u sculpted fighter-bomber with forward-swept wings & quad engines."""
    belly = -0.95
    hull = [
        fc.prow_tip(-13.4, -0.55, 0.32, hx=0.22),
        fc.st(-11.4, -0.75, 0.55, 1.15, chamfer=0.30),
        fc.st(-8.8, belly, 0.92, 2.35, chamfer=0.52),
        fc.st(-5.0, belly, 1.38, 3.35, chamfer=0.68),
        fc.st(2.5, belly, 1.46, 3.65, chamfer=0.72),
        fc.st(8.8, belly, 1.32, 3.25, chamfer=0.62),
        fc.st(12.2, -0.78, 0.96, 2.35, chamfer=0.44),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.05)

        # Forward-swept sculpted fighter-bomber wings + layered upper armor strakes + swept red leading-edge strips!
        wing_pts = [(3.0, -0.8), (9.8, -4.4), (10.8, -1.6), (3.2, 5.6)]
        fc.mirror_prism(ctx, lod, "HULL__Wing", wing_pts, -0.05, 0.78, mat="olive", bevel=0.04)
        strake_pts = [(3.4, 0.2), (8.4, -2.5), (9.0, -0.8), (3.6, 4.0)]
        fc.mirror_prism(ctx, lod, "HULL__WingPlate", strake_pts, 0.36, 0.22, mat="steel", bevel=0.02)
        # Swept red leading-edge stripes following the EXACT forward-sweep wing angle (flush on top, zero underside poke!).
        lead_pts = [(3.2, -0.72), (9.65, -4.15), (9.95, -3.35), (3.45, 0.05)]
        fc.mirror_prism(ctx, lod, "HULL__RedLeading", lead_pts, 0.37, 0.16, mat="red", bevel=0.015)

        # Heavy armored forward intakes & bomb-bay cheeks.
        fc.intake_pair(ctx, lod, "HULL__BombIntake", 2.45, -0.15, -9.2, -2.6, 1.45, 1.15, mat="steel", throat_mat="dark_steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 3.55, 0.25, 3.8, 9.6, 0.58, 0.72, count=4, fin_mat="dark_steel", base_mat="steel")

        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            # Swept armored twin tail stabilizers.
            fc.loft(ctx, lod, f"HULL__TailFin{tag}", [
                fc.st(7.2, 0.95, 1.65, 0.24, cx=side * 2.75, chamfer=0.08),
                fc.st(10.5, 0.95, 2.85, 0.22, cx=side * 2.95, chamfer=0.08),
                fc.st(12.0, 0.85, 2.65, 0.18, cx=side * 3.05, chamfer=0.06),
            ], mat="steel", bevel=0.02)
            fc.box(ctx, lod, f"HULL__TailTip{tag}", (side * 3.0, 2.82, 11.2), (0.42, 0.28, 1.6), mat="red")

        fc.shrouded_engine_pair(ctx, lod, 1.48, 0.12, 12.6, 0.96, 2.9, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="red", scale=0.68)
    fc.col_box(ctx, "CoreHull", (0.0, 0.6, 0.2), (22.0, 4.0, 26.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_pfeil_05(ctx):
    """05 Pfeil (U): 22u sculpted tube interceptor with wide shrouded nacelles & twin V-tails."""
    belly = -0.82
    hull = [
        fc.prow_tip(-12.2, -0.42, 0.30, hx=0.18),
        fc.st(-10.2, -0.58, 0.52, 0.72, chamfer=0.24),
        fc.st(-7.5, belly, 0.92, 1.35, chamfer=0.45),
        fc.st(-2.0, belly, 1.18, 1.72, chamfer=0.55),
        fc.st(4.8, belly, 1.15, 1.65, chamfer=0.52),
        fc.st(10.8, -0.68, 0.82, 1.18, chamfer=0.36),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.05)

        # Swept structural pylons + upper conduit ridges carrying wide twin nacelles.
        pylon_pts = [(1.2, 0.0), (6.6, 2.0), (6.9, 5.4), (1.3, 4.8)]
        fc.mirror_prism(ctx, lod, "HULL__Pylon", pylon_pts, 0.05, 0.56, mat="utility", bevel=0.03)
        fc.conduit_pair(ctx, lod, "HULL__FuelFeed", 3.9, 0.42, 1.8, 4.8, 0.18, mat="dark_steel", clamp_mat="hazard", clamps=2)

        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            # Matched 14-segment intake cone (radius_top=1.04 inset cleanly inside 1.12 body -> zero clipping triangles!).
            fc.cyl(ctx, lod, f"HULL__NacelleBody{tag}", (side * 6.85, 0.12, 3.6), 1.12, 8.6, mat="pearl", axis="Z", segments=14)
            fc.cyl(ctx, lod, f"HULL__NacelleIntake{tag}", (side * 6.85, 0.12, -1.45), 0.58, 1.75, mat="dark_steel", axis="Z", segments=14, radius_top=1.02)
            fc.cyl(ctx, lod, f"HULL__NacelleNozzle{tag}", (side * 6.85, 0.12, 8.55), 0.94, 1.8, mat="dark_steel", axis="Z", segments=14, radius_top=0.68)
            fc.cyl(ctx, lod, f"HULL__NacelleGlow{tag}", (side * 6.85, 0.12, 9.45), 0.58, 0.34, mat="engine", axis="Z", segments=10)
            if lod != "LOD2":
                for zb, bt in ((0.8, "F"), (3.6, "M"), (6.4, "A")):
                    fc.cyl(ctx, lod, f"HULL__NacBand{tag}_{bt}", (side * 6.85, 0.12, zb), 1.20, 0.62, mat="utility", axis="Z", segments=12)
                # Sleek outboard winglet stubs on nacelles.
                fc.box(ctx, lod, f"HULL__NacFin{tag}", (side * 8.15, 0.12, 5.4), (0.85, 0.28, 3.6), mat="utility", bevel=0.02)
            # Swept V-tail fins.
            fc.loft(ctx, lod, f"HULL__VTail{tag}", [
                fc.st(6.4, 0.72, 1.45, 0.22, cx=side * 1.42, chamfer=0.06),
                fc.st(9.5, 0.72, 2.65, 0.20, cx=side * 1.85, chamfer=0.06),
                fc.st(10.9, 0.65, 2.45, 0.16, cx=side * 1.95, chamfer=0.05),
            ], mat="utility", bevel=0.02)

        fc.box(ctx, lod, "HULL__DorsalSpine", (0.0, 1.18, 5.2), (0.72, 0.34, 8.2), mat="utility", bevel=0.02)

    fc.add_job_hardpoints(ctx, accent="utility", scale=0.58)
    fc.col_box(ctx, "CoreHull", (0.0, 0.6, 0.2), (17.5, 3.6, 22.8))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_spaehpfeil_06(ctx):
    """06 Spähpfeil (G): 23u sleek Gleitform recon shell, giant single drive & sickle wings."""
    belly = -0.88
    hull = [
        fc.prow_tip(-12.8, -0.45, 0.35, hx=0.22),
        fc.st(-10.8, -0.62, 0.65, 1.15, chamfer=0.42),
        fc.st(-7.6, belly, 1.22, 2.38, chamfer=0.88),
        fc.st(-5.0, belly, 1.48, 2.95, chamfer=1.02),
        fc.st(0.5, belly, 1.56, 3.25, chamfer=1.15),
        fc.st(4.6, belly, 1.52, 3.05, chamfer=1.08),
        fc.st(9.8, -0.78, 1.38, 2.45, chamfer=0.92),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.05)

        # Giant single Gleitform emerald ring-shrouded drive!
        fc.shrouded_engine_single(ctx, lod, 0.0, 0.25, 11.2, 1.78, 5.4, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=16)

        # Curved swept sickle wings with violet tip caps (matching scout Gleitform craft!).
        wing_pts = [(2.5, -2.2), (8.2, 1.4), (9.8, 5.8), (7.8, 7.4), (5.8, 4.4), (2.3, 5.2)]
        fc.mirror_prism(ctx, lod, "HULL__SickleWing", wing_pts, -0.02, 0.56, mat="pearl", bevel=0.03)
        tip_pts = [(7.4, 3.6), (9.8, 5.8), (7.8, 7.4), (6.4, 5.2)]
        fc.mirror_prism(ctx, lod, "HULL__WingTipCap", tip_pts, 0.0, 0.62, mat="violet", bevel=0.02)

        # Signature dorsal "eye" optical sensor dome + dorsal fairing ridge.
        fc.dome(ctx, lod, "HULL__SensorEyeBase", (0.0, 1.88, 3.8), (1.15, 0.72, 1.35), mat="violet", segments=14, rings=6)
        fc.dome(ctx, lod, "HULL__SensorEyeLens", (0.0, 2.12, 3.15), (0.68, 0.44, 0.68), mat="emerald", segments=12, rings=5)

        # Sleek sculpted flank recon sensor pods (hosting U0/U1).
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            pod = [
                fc.st(-0.4, -0.45, 0.72, 0.72, cx=side * 4.6, chamfer=0.28),
                fc.st(2.8, -0.58, 0.92, 1.08, cx=side * 4.8, chamfer=0.40),
                fc.st(5.8, -0.48, 0.76, 0.85, cx=side * 4.7, chamfer=0.30),
            ]
            fc.loft(ctx, lod, f"HULL__SensorPod{tag}", pod, mat="violet", bevel=0.03)
            if lod != "LOD2":
                fc.box(ctx, lod, f"HULL__PodGlow{tag}", (side * 5.8, 0.15, 2.8), (0.25, 0.32, 3.2), mat="emerald")

    fc.add_job_hardpoints(ctx, accent="emerald", scale=0.62)
    fc.col_box(ctx, "CoreHull", (0.0, 0.6, 0.8), (20.2, 4.0, 25.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "sturmpfeil_04": build_sturmpfeil_04,
    "pfeil_05": build_pfeil_05,
    "spaehpfeil_06": build_spaehpfeil_06,
    "escape_capsule": caps.build_standalone_capsule,
}
