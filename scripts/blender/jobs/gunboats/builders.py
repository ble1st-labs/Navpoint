"""High-craft sculpted builders for Gunboats (21 Glaskanne, 22 Salve).

- Flat landing-safe undersides; zero ventral protrusions.
- Integrated canopy/bridge crests; zero turret mounds; real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_glaskanne_21(ctx):
    """21 Glaskanne (B): 34u twin-prong heavy weapon frame, minimal core & huge louvered radiators."""
    belly = -1.25
    # Compact armored core; flush T0 deck at Y=1.58 over Z=2.5..10.5!
    core = [
        fc.st(-8.8, -0.95, 1.15, 2.35, chamfer=0.52),
        fc.st(-5.4, belly, 1.50, 2.95, chamfer=0.65),
        fc.st(-0.5, belly, 1.58, 3.25, chamfer=0.72),
        fc.st(11.0, belly, 1.58, 3.05, chamfer=0.68),
        fc.st(16.6, -1.05, 1.25, 2.35, chamfer=0.52),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", core, mat="steel", bevel=0.05)
        fc.bow_cap(ctx, lod, "HULL__CoreBowCap", -8.8, -0.95, 1.15, 2.35, depth=1.1, mat="dark_steel", accent_mat="hazard")
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -6.2, -3.4, 1.30, 2.10, 0.95, 1.20, glass_mat="sensor", brow_mat="dark_steel", style="cockpit")

        # Signature armored twin forward weapon prongs (F0-F3 paired inside!) with tapered armored nose tips.
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            prong = [
                fc.prow_tip(-18.4, -0.95, 0.85, hx=0.38, cx=side * 4.4),
                fc.st(-16.8, -1.15, 1.05, 1.25, cx=side * 4.4, chamfer=0.35),
                fc.st(-9.5, belly, 1.38, 1.85, cx=side * 4.8, chamfer=0.48),
                fc.st(4.5, belly, 1.55, 2.05, cx=side * 5.2, chamfer=0.52),
                fc.st(9.5, -1.10, 1.15, 1.45, cx=side * 4.5, chamfer=0.38),
            ]
            fc.loft(ctx, lod, f"HULL__WeaponProng{tag}", prong, mat="steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__CrossStrut{tag}", (side * 3.4, 0.15, -2.2), (2.6, 1.75, 9.2), mat="dark_steel", bevel=0.03)
            # Recoil/capacitor ridges along outer weapon prongs.
            if lod != "LOD2":
                for zb, xr, bt in ((-14.0, 5.75, "F"), (-8.0, 6.45, "M"), (-2.0, 6.65, "A")):
                    fc.box(ctx, lod, f"HULL__ProngRib{tag}_{bt}", (side * xr, 0.15, zb), (0.85, 1.45, 2.2), mat="hazard", bevel=0.02)

        # Signature huge open-spaced hazard radiator wings with structural ribs!
        rad_pts = [(4.2, -1.8), (11.2, 3.0), (10.8, 9.6), (2.4, 11.4)]
        fc.mirror_prism(ctx, lod, "HULL__RadiatorWing", rad_pts, 0.05, 0.56, mat="hazard", bevel=0.03)
        if lod != "LOD2":
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                for zr, rt in ((3.2, "0"), (5.6, "1"), (8.0, "2")):
                    fc.box(ctx, lod, f"HULL__RadVane{tag}_{rt}", (side * 7.6, 0.05, zr), (5.6, 0.82, 0.65), mat="dark_steel", bevel=0.015)

        fc.shrouded_engine_pair(ctx, lod, 1.85, 0.15, 17.4, 1.12, 3.8, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=0.82)
    fc.col_box(ctx, "CoreHull", (0.0, 0.6, 0.2), (22.8, 4.4, 36.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_salve_22(ctx):
    """22 Salve (B): 32u sculpted arrowhead missile battery, integrated bridge & 3x2 stepped racks."""
    belly = -1.35
    # Integrated sweeping command crest at Z=-5..+3 tapering down cleanly to flush T0 deck (Y=1.95)!
    hull = [
        fc.prow_tip(-17.6, -0.75, 0.55, hx=0.32),
        fc.st(-15.2, -0.95, 0.95, 1.95, chamfer=0.50),
        fc.st(-8.5, belly, 1.95, 4.75, chamfer=0.88),
        fc.st(-3.5, belly, 3.05, 6.25, chamfer=1.10),  # integrated minimal command crest
        fc.st(3.0, belly, 2.95, 7.65, chamfer=1.15),
        fc.st(6.8, belly, 1.95, 8.25, chamfer=1.05),   # flush aft T0 deck
        fc.st(13.2, belly, 1.95, 7.45, chamfer=0.95),
        fc.st(16.0, -1.05, 1.48, 5.25, chamfer=0.75),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -7.8, -4.0, 1.98, 2.98, 1.8, 2.4, glass_mat="sensor", brow_mat="dark_steel")

        # Stepped steel cheek ammo ribs & flush deck ammo rails anchored cleanly on the flat aft deck (zero angled-hull poking!).
        if lod != "LOD2":
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__AmmoRib{tag}", (side * 4.2, 2.98, 0.5), (1.8, 0.24, 4.6), mat="steel", bevel=0.02)
                fc.box(ctx, lod, f"HULL__AftDeckRail{tag}", (side * 4.6, 2.02, 10.0), (0.62, 0.28, 4.8), mat="dark_steel", bevel=0.02)

        # Signature 3x2 stepped red armored missile shoulder pods (M0-M5) mounted cleanly OUTBOARD on steel pylons (zero hull bevel clipping!).
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            for row, (z_r, y_r, x_r) in enumerate(((-0.5, 0.22, 7.85), (3.2, 0.85, 8.85), (6.9, 1.45, 9.35))):
                fc.box(ctx, lod, f"HULL__SalvoPylon{tag}_{row}", (side * (x_r - 1.55), y_r, z_r), (2.2, 0.95, 2.4), mat="dark_steel", bevel=0.025)
                fc.box(ctx, lod, f"HULL__SalvoPod{tag}_{row}", (side * x_r, y_r, z_r), (2.2, 1.45, 3.2), mat="red", bevel=0.035)
                if lod != "LOD2":
                    fc.box(ctx, lod, f"HULL__SalvoTrim{tag}_{row}", (side * (x_r + 1.02), y_r, z_r), (0.34, 1.02, 2.5), mat="dark_steel")

        fc.shrouded_engine_pair(ctx, lod, 2.5, 0.25, 16.8, 1.18, 3.4, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="red", scale=0.80)
    fc.col_box(ctx, "CoreHull", (0.0, 0.8, 0.5), (21.6, 4.8, 36.2))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "glaskanne_21": build_glaskanne_21,
    "salve_22": build_salve_22,
    "escape_capsule": caps.build_standalone_capsule,
}
