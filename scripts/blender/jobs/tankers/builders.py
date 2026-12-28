"""High-craft sculpted builders for Tankers (23 Außenpostentank, 24 Tanker).

- Flat landing-safe undersides; zero ventral protrusions.
- Sweeping integrated bow/stern shields & bridges; zero turret pedestals; real Boolean recesses.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_aussenpostentank_23(ctx):
    """23 Außenpostentank (U): 64u wide depot tanker with sculpted tri-barrel tank cluster."""
    belly = -3.35
    # Integrated rising bow & stern armored bulkheads (top Y=5.68 at Z=-29..-23 and Z=23..29 for flush T0/T1!).
    hull = [
        fc.st(-31.8, -2.5, 3.2, 3.8, chamfer=1.3),
        fc.st(-28.8, belly, 5.68, 7.4, chamfer=1.15),  # integrated bow command shield (flat ±X wall for 2x side pods)
        fc.st(-19.8, belly, 5.68, 7.4, chamfer=1.15),
        fc.st(-17.5, belly, 3.85, 7.6, chamfer=1.95),
        fc.st(19.5, belly, 3.85, 7.6, chamfer=1.95),
        fc.st(22.5, belly, 5.68, 7.2, chamfer=1.75),   # integrated stern protection shield
        fc.st(29.2, belly, 5.68, 5.8, chamfer=1.55),
        fc.st(31.8, -2.5, 3.6, 4.8, chamfer=1.3),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.08)
        # Sculpted armored bow cap + central refueling docking collar breaking up the previously blank monolithic bow!
        fc.bow_cap(ctx, lod, "HULL__BowProwCap", -31.8, -2.5, 3.2, 3.8, depth=2.0, mat="dark_steel", accent_mat="hazard")
        fc.ring(ctx, lod, "HULL__BowDockRing", (0.0, 0.35, -33.85), 1.65, 1.05, 0.55, mat="hazard", axis="Z", segments=12)
        fc.integrated_visor(ctx, lod, "HULL__BowVisor", -31.2, -28.8, 3.45, 5.45, 2.8, 3.6, glass_mat="sensor", brow_mat="dark_steel", style="industrial")

        # Signature tri-barrel pressure tanks — fully encased with armored end domes & dorsal shrouds!
        for idx, (tx, ty) in enumerate(((-6.9, 0.75), (6.9, 0.75), (0.0, 4.95))):
            fc.cyl(ctx, lod, f"HULL__GiantTank_{idx}", (tx, ty, 0.5), 3.85, 36.0, mat="sand", axis="Z", segments=16)
            # Sealed hemispherical/conical pressure end domes encapsulating both cylinder ends.
            fc.dome(ctx, lod, f"HULL__TankCapFwd_{idx}", (tx, ty, -17.5), (3.72, 3.72, 1.85), mat="dark_steel", segments=12, rings=5)
            fc.dome(ctx, lod, f"HULL__TankCapAft_{idx}", (tx, ty, 18.5), (3.72, 3.72, 1.85), mat="dark_steel", segments=12, rings=5)
            if lod != "LOD2":
                for zb, bt in ((-11.0, "F"), (0.0, "M"), (11.0, "A")):
                    fc.cyl(ctx, lod, f"HULL__TankBand{bt}_{idx}", (tx, ty, zb), 4.08, 0.95, mat="dark_steel", axis="Z", segments=14)
        # Armored top spine shroud encasing upper transfer manifold along top tank (flush midship T2 deck!).
        fc.loft(ctx, lod, "HULL__TopTankShroud", [
            fc.st(-17.8, 7.6, 9.25, 2.75, chamfer=0.65),
            fc.st(18.8, 7.6, 9.25, 2.75, chamfer=0.65),
        ], mat="steel", bevel=0.05)
        for z_rib in (-16.5, -5.5, 5.5, 16.5):
            fc.loft(ctx, lod, f"HULL__TankBulkhead_{int(z_rib)}", [
                fc.st(z_rib - 1.2, -3.15, 6.2, 10.9, chamfer=2.1),
                fc.st(z_rib + 1.2, -3.15, 6.2, 10.9, chamfer=2.1),
            ], mat="steel", bevel=0.05)

        # Fully encased armored side transfer pipe housings + high-contrast recessed docking transfer bays!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.loft(ctx, lod, f"HULL__ArmoredPipeCasing{tag}", [
                fc.st(-18.2, 0.15, 4.15, 1.35, cx=side * 10.85, chamfer=0.45),
                fc.st(18.6, 0.15, 4.15, 1.35, cx=side * 10.85, chamfer=0.45),
            ], mat="dark_steel", bevel=0.04)
            if lod != "LOD2":
                for zc, ctag in ((-11.0, "F"), (11.0, "A")):
                    fc.box(ctx, lod, f"HULL__CasingHatch{tag}_{ctag}", (side * 12.10, 2.15, zc), (0.85, 2.25, 4.2), mat="hazard", bevel=0.02)
                    fc.box(ctx, lod, f"HULL__TransferBay{tag}_{ctag}", (side * 12.42, 2.15, zc), (0.38, 1.55, 2.8), mat="dark_steel", bevel=0.015)

        fc.shrouded_engine_pair(ctx, lod, 4.8, 0.55, 33.0, 2.55, 6.6, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=14)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.20)
    fc.col_box(ctx, "CoreHull", (0.0, 2.8, 0.5), (23.2, 12.8, 67.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_tanker_24(ctx):
    """24 Tanker (B): 58u fast fleet-oiler, slender sculpted arrow spine & twin long fuel tubes."""
    belly = -2.45
    # Integrated bow command crest (Y=4.42 at Z=-19..-13 for flush T0) + aft crest (Y=4.28 at Z=19..26 for flush T1)!
    hull = [
        fc.prow_tip(-31.2, -1.45, 0.95, hx=0.38),
        fc.st(-28.4, -1.85, 1.55, 2.15, chamfer=0.58),
        fc.st(-22.0, belly, 3.05, 3.95, chamfer=0.92),
        fc.st(-19.0, belly, 4.42, 4.45, chamfer=1.02),  # integrated bow command glacis + flush T0 deck
        fc.st(-12.5, belly, 4.42, 4.65, chamfer=1.05),
        fc.st(-9.0, belly, 2.65, 4.65, chamfer=1.05),
        fc.st(16.0, belly, 2.65, 4.85, chamfer=1.08),
        fc.st(19.2, belly, 4.28, 5.15, chamfer=1.10),   # integrated aft defense deck (flush T1)
        fc.st(26.5, belly, 4.28, 5.25, chamfer=1.10),
        fc.st(28.8, -2.05, 3.05, 4.65, chamfer=0.95),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="steel", bevel=0.07)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -22.2, -19.2, 2.95, 4.35, 2.1, 2.6, glass_mat="sensor", brow_mat="dark_steel", style="industrial")

        # Signature twin long parallel fuel cylinders + hazard transfer shoulders (raised above belly!).
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.cyl(ctx, lod, f"HULL__FuelTube{tag}", (side * 6.3, 0.55, 0.5), 2.85, 42.5, mat="steel", axis="Z", segments=16)
            fc.loft(ctx, lod, f"HULL__TransferShoulder{tag}", [
                fc.st(-7.5, -1.65, 1.88, 1.35, cx=side * 8.6, chamfer=0.38),
                fc.st(8.5, -1.65, 1.88, 1.35, cx=side * 8.6, chamfer=0.38),
            ], mat="hazard", bevel=0.04)
            # Flush dorsal armor deck cap over midship fuel tube carrying flanking turret T2/T3!
            fc.loft(ctx, lod, f"HULL__TurretDeck{tag}", [
                fc.st(-5.0, 1.85, 3.58, 2.45, cx=side * 6.3, chamfer=0.52),
                fc.st(6.0, 1.85, 3.58, 2.45, cx=side * 6.3, chamfer=0.52),
            ], mat="dark_steel", bevel=0.04)
            if lod != "LOD2":
                for zb, bt in ((-15.5, "F"), (-7.5, "M1"), (0.5, "M2"), (8.5, "M3"), (16.5, "A")):
                    fc.cyl(ctx, lod, f"HULL__TankCollar{tag}_{bt}", (side * 6.3, 0.55, zb), 3.08, 1.15, mat="hazard", axis="Z", segments=14)
            # Forward armored end-cones on the fuel cylinders.
            fc.cyl(ctx, lod, f"HULL__TubeNose{tag}", (side * 6.3, 0.55, -21.8), 2.85, 2.4, mat="dark_steel", axis="Z", segments=14, radius_top=1.65)

        fc.armor_ribs(ctx, lod, "HULL__SpineRib", 2.68, [0.5, 6.0, 11.5], 3.8, thickness=0.30, depth=1.1, mat="dark_steel")
        fc.conduit_pair(ctx, lod, "HULL__FuelManifold", 3.9, 2.85, -11.0, 18.0, 0.32, mat="dark_steel", clamp_mat="hazard", clamps=5)

        fc.shrouded_engine_pair(ctx, lod, 3.6, 0.25, 29.6, 1.82, 5.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="Out")
        fc.shrouded_engine_single(ctx, lod, 0.0, 0.35, 29.6, 1.92, 5.8, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=14, tag="Ctr")

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.10)
    fc.col_box(ctx, "CoreHull", (0.0, 1.1, 0.5), (20.8, 7.6, 61.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "aussenpostentank_23": build_aussenpostentank_23,
    "tanker_24": build_tanker_24,
    "escape_capsule": caps.build_standalone_capsule,
}
