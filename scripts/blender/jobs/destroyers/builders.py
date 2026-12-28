"""High-craft sculpted builders for Destroyers (27 Luftschild, 28 Sturmgeleit).

- Flat landing-safe undersides; zero ventral protrusions.
- Integrated sculpted command superstructures; zero turret mounds; real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_luftschild_27(ctx):
    """27 Luftschild (G): 72u area-air-defense destroyer, sculpted AESA pyramid & VLS deck."""
    belly = -2.95
    # Pointed sleek prow -> wider flat foredeck (hx=8.85, chamfer=1.40 -> flat deck to ±7.45 so T2/T3 sit 100% flat!)
    hull = [
        fc.prow_tip(-38.2, -1.75, 1.05, hx=0.45),
        fc.st(-34.8, -2.15, 1.85, 2.85, chamfer=0.80),
        fc.st(-26.0, belly, 3.05, 6.25, chamfer=1.35),
        fc.st(-16.0, belly, 3.72, 8.85, chamfer=1.40),
        fc.st(0.0, belly, 3.72, 9.25, chamfer=1.55),   # flush T0, T2/T3 & VLS foredeck
        fc.st(13.0, belly, 3.72, 9.25, chamfer=1.65),
        fc.st(17.5, belly, 3.48, 8.65, chamfer=1.60),  # flush T1 & U1 aft deck
        fc.st(29.5, belly, 3.48, 7.25, chamfer=1.45),
        fc.st(35.8, -2.35, 2.55, 5.65, chamfer=1.18),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="pearl", bevel=0.08)
        # Forward bow deck panel break & twin dark-steel gun fairings cradling F0/F1!
        fc.box(ctx, lod, "HULL__BowDeckPlate", (0.0, 3.08, -28.0), (4.2, 0.22, 6.8), mat="dark_steel", bevel=0.02)
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__BowGunFairing{tag}", [
                fc.st(-29.2, -0.60, 1.15, 0.90, cx=side * 5.2, chamfer=0.22),
                fc.st(-22.5, -0.80, 1.45, 1.25, cx=side * 5.4, chamfer=0.30),
            ], mat="dark_steel", bevel=0.03)

        # Sculpted sloping Gleitform AESA citadel (extended flat flank Z=2.5..13.5 hosting 4x ±X side pods!)
        # + realistic low-profile phased-array radar housing (replaces bright arcade crystal!).
        fc.loft(ctx, lod, "HULL__AesaCitadel", [
            fc.st(-0.5, 3.2, 5.4, 4.2, chamfer=1.10),
            fc.st(2.5, 3.2, 6.8, 5.2, chamfer=0.85),
            fc.st(13.5, 3.2, 6.8, 5.2, chamfer=0.85),
            fc.st(16.5, 3.2, 4.8, 4.0, chamfer=1.05),
        ], mat="violet", bevel=0.06)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 0.4, 3.6, 5.1, 6.65, 2.6, 3.4, glass_mat="sensor", brow_mat="pearl")
        fc.loft(ctx, lod, "HULL__AesaMast", [
            fc.st(4.6, 6.5, 8.45, 2.65, chamfer=0.65),
            fc.st(9.4, 6.5, 8.45, 2.65, chamfer=0.65),
        ], mat="dark_steel", bevel=0.03)
        fc.box(ctx, lod, "HULL__AesaCap", (0.0, 8.60, 7.0), (4.4, 0.45, 4.2), mat="steel", bevel=0.02)
        if lod != "LOD2":
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__AesaFace{tag}", (side * 2.62, 7.65, 7.0), (0.28, 0.72, 3.4), mat="emerald", bevel=0.015)
            fc.box(ctx, lod, "HULL__AesaFaceFwd", (0.0, 7.65, 4.58), (3.4, 0.72, 0.28), mat="emerald", bevel=0.015)

        # Recessed violet foredeck VLS surround (narrowed to 6.4 -> ±3.2, 100% clear of T2/T3 at X=±5.4!) + outer flank strakes.
        fc.box(ctx, lod, "HULL__ForeVlsArmor", (0.0, 3.68, -16.0), (6.4, 0.42, 13.8), mat="violet", bevel=0.03)
        fc.armor_ribs(ctx, lod, "HULL__AftDeckRib", 3.48, [19.2, 27.6], 4.8, thickness=0.28, depth=0.95, mat="dark_steel")
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__FlankStrake{tag}", [
                fc.st(-20.0, -2.25, 2.15, 1.45, cx=side * 8.4, chamfer=0.42),
                fc.st(-1.5, -2.55, 2.78, 2.35, cx=side * 8.8, chamfer=0.55),  # flush 90° ±X T4-T7 wall at X=±11.15
                fc.st(21.0, -2.55, 2.78, 2.35, cx=side * 8.8, chamfer=0.55),
                fc.st(26.5, -2.25, 2.05, 1.35, cx=side * 8.2, chamfer=0.38),
            ], mat="violet", bevel=0.04)
            if lod != "LOD2":
                fc.box(ctx, lod, f"HULL__FlankGlow{tag}", (side * 11.2, -1.75, 9.5), (0.32, 0.38, 21.0), mat="emerald")

        fc.radiator_bank(ctx, lod, "HULL__AftRad", 7.8, 0.5, 20.0, 32.0, 1.1, 2.2, count=5, fin_mat="dark_steel", base_mat="violet")
        # Stacked engine pairs spaced cleanly apart (ΔY=3.10 > 2*1.42) and raised cleanly above landing belly (-2.95)!
        fc.shrouded_engine_pair(ctx, lod, 4.2, 1.85, 36.8, 1.42, 6.0, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=14, tag="Up")
        fc.shrouded_engine_pair(ctx, lod, 4.2, -1.25, 36.8, 1.42, 6.0, shroud_mat="violet", nozzle_mat="dark_steel", collar_mat="emerald", glow_mat="emerald", segments=14, tag="Lo")

    fc.add_job_hardpoints(ctx, accent="emerald", scale=1.18)
    fc.col_box(ctx, "CoreHull", (0.0, 4.0, 0.2), (22.6, 14.2, 78.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_sturmgeleit_28(ctx):
    """28 Sturmgeleit (B): 70u sculpted broad-wedge assault destroyer, terraced bow & integrated bridge."""
    belly = -3.15
    # Pointed armored wedge prow + terraced bow batteries (flat upper deck widened to ±8.2 so T4/T5 at X=±5.5 sit 100% flat!).
    hull = [
        fc.prow_tip(-37.4, -1.95, 1.35, hx=0.65),
        fc.st(-34.2, -2.45, 2.25, 4.45, chamfer=0.95),
        fc.st(-25.0, belly, 2.25, 7.65, chamfer=1.35),
        fc.st(-21.5, belly, 3.78, 9.15, chamfer=1.35),  # stepped upper bow battery terrace (flat to ±7.80!)
        fc.st(-11.0, belly, 3.78, 9.65, chamfer=1.45),
        fc.st(-4.5, belly, 6.60, 9.15, chamfer=0.95),   # sweeping integrated hunched battle bridge (flat ±X wall for 4x side pods)
        fc.st(2.0, belly, 6.60, 9.15, chamfer=0.95),
        fc.st(9.5, belly, 6.60, 9.15, chamfer=0.95),
        fc.st(15.0, belly, 3.85, 10.2, chamfer=1.65),
        fc.st(30.5, belly, 3.45, 8.25, chamfer=1.35),
        fc.st(35.0, -2.45, 2.65, 6.45, chamfer=1.08),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="dark_steel", bevel=0.08)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -9.5, -5.0, 4.15, 6.25, 3.6, 4.6, glass_mat="sensor", brow_mat="red")

        # Stepped steel dorsal glacis armor plate narrowed to 6.4 (±3.2, cleanly clear of T4/T5 at X=±5.5!).
        fc.box(ctx, lod, "HULL__BowPlateUpper", (0.0, 3.68, -16.5), (6.4, 0.45, 10.8), mat="steel", bevel=0.04)
        # Central aft deck armored spine & cooling louver ribs breaking up the large mid-aft flat deck!
        fc.box(ctx, lod, "HULL__AftSpinePlate", (0.0, 3.72, 20.5), (5.8, 0.36, 11.5), mat="steel", bevel=0.03)
        fc.armor_ribs(ctx, lod, "HULL__AftDeckRib", 3.90, [16.5, 20.5, 24.5], 4.8, thickness=0.28, depth=0.95, mat="red")

        # Heavy sculpted shoulder missile cheeks (M0/M1) + midship flank turret decks (T2/T3) + aft turret decks (T0/T1)!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__ShoulderCheek{tag}", [
                fc.st(-15.5, -2.55, 1.88, 1.65, cx=side * 9.6, chamfer=0.45),
                fc.st(0.5, -2.75, 1.98, 1.95, cx=side * 10.0, chamfer=0.52),
                fc.st(2.5, -2.55, 1.78, 1.45, cx=side * 9.5, chamfer=0.42),
            ], mat="red", bevel=0.05)
            fc.loft(ctx, lod, f"HULL__MidDeck{tag}", [
                fc.st(2.0, -2.45, 3.28, 2.45, cx=side * 9.6, chamfer=0.55),
                fc.st(11.5, -2.45, 3.28, 2.45, cx=side * 9.6, chamfer=0.55),
            ], mat="steel", bevel=0.05)
            fc.loft(ctx, lod, f"HULL__AftDeck{tag}", [
                fc.st(15.0, 1.25, 4.38, 2.55, cx=side * 7.2, chamfer=0.58),
                fc.st(28.5, 1.25, 4.38, 2.45, cx=side * 7.2, chamfer=0.55),
            ], mat="steel", bevel=0.05)
            # Swept armored stern fins.
            fc.loft(ctx, lod, f"HULL__SternFin{tag}", [
                fc.st(26.0, 2.8, 3.8, 0.42, cx=side * 7.6, chamfer=0.12),
                fc.st(33.2, 2.8, 6.2, 0.38, cx=side * 8.0, chamfer=0.12),
                fc.st(35.0, 2.6, 5.8, 0.30, cx=side * 8.1, chamfer=0.10),
            ], mat="steel", bevel=0.03)

        fc.armor_ribs(ctx, lod, "HULL__BridgeRib", 6.38, [7.8], 5.6, thickness=0.38, depth=1.35, mat="steel")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 9.6, 0.6, 15.0, 29.0, 1.2, 2.4, count=5, fin_mat="dark_steel", base_mat="steel")
        # Stacked engine pairs spaced cleanly apart (ΔY=3.25 > 2*1.48) and raised cleanly above flat keel (-3.15)!
        fc.shrouded_engine_pair(ctx, lod, 4.6, 1.95, 36.2, 1.48, 6.2, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14, tag="Up")
        fc.shrouded_engine_pair(ctx, lod, 4.6, -1.30, 36.2, 1.48, 6.2, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14, tag="Lo")

    fc.add_job_hardpoints(ctx, accent="red", scale=1.18)
    fc.col_box(ctx, "CoreHull", (0.0, 1.8, 0.2), (24.4, 10.6, 77.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "luftschild_27": build_luftschild_27,
    "sturmgeleit_28": build_sturmgeleit_28,
    "escape_capsule": caps.build_standalone_capsule,
}
