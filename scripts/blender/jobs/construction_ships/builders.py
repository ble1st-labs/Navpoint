"""High-craft sculpted builders for Bauschiff / Reparaturwerft / Bergungsschiff (01-03).

- Flat landing-safe undersides (zero protruding ventral parts).
- Bridges sculpted organically into HULL__MainBody (no stacked boxes).
- Zero turret mounds; flush +Y turret decks with real Boolean recesses.
- Clear role silhouettes: 01 station+small-ship builder, 02 mobile repair, 03 salvage-only.
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_werft_01(ctx):
    """01 Bauschiff (B): 56u heavy station & mobile small-ship builder with sculpted gantry."""
    belly = -3.4
    # Hull sweeps smoothly UP into the integrated aft command crest (Z=12..24 -> top Y=6.78)
    # where T0 sits recessed flush at (0, 6.75, 17.5)!
    hull = [
        fc.st(-27.6, -2.5, 2.6, 4.8, chamfer=1.1),
        fc.st(-24.2, belly, 4.12, 7.2, chamfer=1.35),  # elevated bow T1 foredeck for cleaner fire arc
        fc.st(-17.8, belly, 4.12, 8.2, chamfer=1.45),
        fc.st(-14.0, belly, 3.5, 8.6, chamfer=1.5),
        fc.st(4.5, belly, 3.5, 8.8, chamfer=1.5),
        fc.st(10.5, belly, 6.78, 6.4, chamfer=1.3),  # sweeping integrated bridge glacis
        fc.st(21.5, belly, 6.78, 6.2, chamfer=1.3),  # flat flush T0 turret deck (Y=6.78)
        fc.st(25.8, -2.8, 5.2, 5.6, chamfer=1.1),
        fc.st(27.8, -2.4, 3.8, 4.8, chamfer=0.9),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="steel", bevel=0.07)
        fc.bow_cap(ctx, lod, "HULL__BowProwCap", -27.6, -2.5, 2.6, 4.8, depth=1.6, mat="dark_steel", accent_mat="hazard")

        # Elevated clearly visible integrated bridge overlooking the gantry & fabrication bay!
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 7.4, 11.2, 6.45, 8.25, 3.0, 3.6, glass_mat="sensor", brow_mat="dark_steel", style="industrial")

        # Heavy armored side build-bay walls + chamfered closed portal gantry arch.
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            wall = [
                fc.st(-18.5, -1.8, 5.8, 1.55, cx=side * 7.6, chamfer=0.45),
                fc.st(-12.0, -2.4, 6.4, 1.85, cx=side * 7.8, chamfer=0.52),
                fc.st(4.5, -2.4, 6.4, 1.85, cx=side * 7.8, chamfer=0.52),
                fc.st(9.5, -1.8, 5.2, 1.45, cx=side * 7.4, chamfer=0.42),
            ]
            fc.loft(ctx, lod, f"HULL__BayWall{tag}", wall, mat="gunmetal", bevel=0.05)
            # Outer armored manipulator shoulders (hosting U2/U3).
            sh = [
                fc.st(-12.5, -2.0, 2.9, 1.45, cx=side * 9.8, chamfer=0.42),
                fc.st(-3.5, -2.2, 2.95, 1.85, cx=side * 10.0, chamfer=0.50),
                fc.st(6.0, -2.0, 2.8, 1.45, cx=side * 9.8, chamfer=0.42),
            ]
            fc.loft(ctx, lod, f"HULL__Shoulder{tag}", sh, mat="steel", bevel=0.05)
            # Tapered closed box gantry legs (no thin bars!).
            fc.loft(ctx, lod, f"HULL__GantryLegFwd{tag}", [
                fc.st(-13.8, 5.8, 9.6, 1.25, cx=side * 7.6, chamfer=0.35),
                fc.st(-10.2, 5.8, 9.6, 1.25, cx=side * 7.6, chamfer=0.35),
            ], mat="signal", bevel=0.04)
            fc.loft(ctx, lod, f"HULL__GantryLegAft{tag}", [
                fc.st(0.2, 5.8, 9.6, 1.25, cx=side * 7.6, chamfer=0.35),
                fc.st(3.8, 5.8, 9.6, 1.25, cx=side * 7.6, chamfer=0.35),
            ], mat="signal", bevel=0.04)
            fc.box(ctx, lod, f"HULL__GantryRail{tag}", (side * 7.6, 9.4, -5.0), (2.5, 1.75, 18.6), mat="dark_steel", bevel=0.04)
            # Aft hull cheek armor + radiator louvers.
            fc.box(ctx, lod, f"HULL__AftCheek{tag}", (side * 7.2, 0.8, 17.5), (2.6, 4.4, 15.0), mat="steel", bevel=0.05)

        # Overhead closed box crane crossbeams + sliding assembly trolley.
        fc.box(ctx, lod, "HULL__GantryBeamFwd", (0.0, 9.4, -12.0), (17.4, 1.75, 3.2), mat="signal", bevel=0.04)
        fc.box(ctx, lod, "HULL__GantryBeamAft", (0.0, 9.4, 2.0), (17.4, 1.75, 3.2), mat="signal", bevel=0.04)
        fc.box(ctx, lod, "HULL__CraneTrolley", (0.0, 8.6, -5.0), (13.6, 1.35, 2.8), mat="dark_steel", bevel=0.03)

        # Recessed fabrication deck cradle strips (for building small ships & station modules!).
        fc.box(ctx, lod, "HULL__BuildPad", (0.0, 3.55, -6.0), (11.2, 0.45, 22.0), mat="dark_steel", bevel=0.03)
        fc.armor_ribs(ctx, lod, "HULL__CradleRib", 3.78, [-14.5, -10.0, -5.5, -1.0, 3.0], 4.8, thickness=0.28, depth=0.95, mat="hazard")
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 8.6, 0.8, 12.0, 23.5, 1.1, 2.6, count=5, fin_mat="dark_steel", base_mat="signal")
        fc.conduit_pair(ctx, lod, "HULL__DeckPipe", 5.8, 3.85, -16.0, 8.0, 0.34, mat="dark_steel", clamp_mat="hazard", clamps=4)

        fc.shrouded_engine_pair(ctx, lod, 4.4, 1.3, 28.6, 2.05, 6.2, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="signal", glow_mat="engine", segments=12, tag="Up")
        fc.shrouded_engine_pair(ctx, lod, 4.4, -1.5, 28.6, 1.85, 5.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=10, tag="Lo")

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.15)
    fc.col_box(ctx, "CoreHull", (0.0, 2.5, 0.5), (22.0, 13.5, 58.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_reparaturwerft_02(ctx):
    """02 Reparaturwerft (U): 52u sculpted mobile repair vessel with tool bolsters & flat belly."""
    belly = -2.9
    # Smoothly integrated elevated command/defense spine (top Y=5.98 at Z=-6..+10 for flush T0/T1!).
    hull = [
        fc.st(-25.2, -2.2, 1.8, 4.2, chamfer=0.95),
        fc.st(-19.5, belly, 3.2, 6.6, chamfer=1.25),
        fc.st(-13.5, belly, 4.4, 7.4, chamfer=1.35),
        fc.st(-7.5, belly, 5.98, 6.2, chamfer=0.95),  # sweeping glacis into integrated spine (flat ±X wall for 4x side pods)
        fc.st(11.0, belly, 5.98, 6.2, chamfer=0.95),  # flush T0 dorsal defense deck
        fc.st(16.0, belly, 4.42, 6.8, chamfer=1.25),  # flush stern T2 deck
        fc.st(23.0, belly, 4.42, 6.2, chamfer=1.15),
        fc.st(25.5, -2.4, 3.0, 5.2, chamfer=0.95),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.07)

        # Integrated angled repair-bay bridge visor.
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -12.6, -8.4, 4.25, 5.85, 2.8, 3.4, glass_mat="sensor", brow_mat="dark_steel")

        # Forward armored work apron & sculpted prow cap for mobile hull repair docking.
        fc.loft(ctx, lod, "HULL__WorkApron", [
            fc.st(-26.8, -2.0, 1.38, 3.8, chamfer=0.65),
            fc.st(-22.2, -2.4, 1.48, 4.6, chamfer=0.75),
        ], mat="dark_steel", bevel=0.04)
        fc.bow_cap(ctx, lod, "HULL__ApronCap", -26.8, -2.0, 1.38, 3.8, depth=1.2, mat="dark_steel", accent_mat="hazard")

        # Sculpted rust tool bolsters (U1/U2) + cylindrical spare-parts canisters + conduits.
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            bolster = [
                fc.st(-16.5, -2.3, 2.3, 1.7, cx=side * 8.4, chamfer=0.45),
                fc.st(-8.0, -2.6, 3.08, 2.3, cx=side * 9.2, chamfer=0.60),
                fc.st(9.5, -2.6, 3.08, 2.2, cx=side * 9.1, chamfer=0.58),
                fc.st(18.5, -2.2, 2.1, 1.6, cx=side * 7.8, chamfer=0.42),
            ]
            fc.loft(ctx, lod, f"HULL__ToolBolster{tag}", bolster, mat="rust", bevel=0.05)
            fc.cyl(ctx, lod, f"HULL__PartsCanister{tag}", (side * 6.5, 2.9, 13.5), 1.55, 11.5, mat="sand", axis="Z", segments=12)
            if lod != "LOD2":
                for zb, bt in ((9.5, "F"), (13.5, "M"), (17.5, "A")):
                    fc.cyl(ctx, lod, f"HULL__CanisterBand{tag}_{bt}", (side * 6.5, 2.9, zb), 1.70, 0.55, mat="dark_steel", axis="Z", segments=12)
            # Armored welded cheek bumpers framing the 90° side turret bay at Z=1.5 cleanly!
            fc.box(ctx, lod, f"HULL__BolsterGuardFwd{tag}", (side * 11.1, 0.2, -5.8), (0.85, 1.6, 5.6), mat="hazard", bevel=0.03)
            fc.box(ctx, lod, f"HULL__BolsterGuardAft{tag}", (side * 11.1, 0.2, 8.8), (0.85, 1.6, 5.6), mat="hazard", bevel=0.03)

        fc.conduit_pair(ctx, lod, "HULL__RepairPipe", 4.6, 5.88, -5.5, 9.5, 0.34, mat="dark_steel", clamp_mat="hazard", clamps=4)
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 6.2, 0.4, 16.5, 24.0, 1.1, 2.2, count=4, fin_mat="dark_steel", base_mat="rust")
        fc.shrouded_engine_pair(ctx, lod, 3.9, 0.3, 26.2, 2.25, 6.4, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.05)
    fc.col_box(ctx, "CoreHull", (0.0, 1.5, 0.5), (23.2, 10.2, 54.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_bergungswerft_03(ctx):
    """03 Bergungsschiff (U): 54u salvage-only tug with massive sculpted pincer jaws & scrap bunkers."""
    belly = -3.1
    # Organic bow T0 foredeck ahead of bridge (Y=4.64 at Z=-14.6..-7.4) + integrated command crest (Y=6.22)!
    hull = [
        fc.st(-14.6, -2.5, 4.64, 6.2, chamfer=1.1),   # flush bow T0 deck overlooking salvage jaws
        fc.st(-7.4, belly, 4.64, 7.0, chamfer=1.25),
        fc.st(-1.0, belly, 6.22, 6.6, chamfer=1.3),   # integrated command bridge crest
        fc.st(11.5, belly, 6.22, 6.8, chamfer=1.3),
        fc.st(16.8, belly, 4.82, 7.8, chamfer=1.4),   # flush stern T1 deck
        fc.st(24.0, belly, 4.82, 7.2, chamfer=1.25),
        fc.st(26.2, -2.5, 3.4, 6.8, chamfer=1.15),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.07)

        # Integrated bridge visor sloping down toward the salvage jaw throat.
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", -6.2, -2.0, 4.55, 6.08, 3.0, 3.6, glass_mat="sensor", brow_mat="dark_steel")

        # Massive sculpted closed salvage pincer jaws with tapered armored tips!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            jaw = [
                fc.prow_tip(-29.0, -1.9, 1.2, hx=0.55, cx=side * 4.0),
                fc.st(-26.8, -2.2, 1.6, 1.75, cx=side * 4.3, chamfer=0.48),
                fc.st(-21.5, -2.6, 2.4, 2.55, cx=side * 6.6, chamfer=0.68),
                fc.st(-12.5, -2.8, 2.78, 2.95, cx=side * 7.6, chamfer=0.78),
                fc.st(-3.0, -2.8, 2.85, 2.45, cx=side * 7.4, chamfer=0.68),
            ]
            fc.loft(ctx, lod, f"HULL__SalvageJaw{tag}", jaw, mat="steel", bevel=0.05)
            # Inner armored magnetic grapple jaws + hazard bumper teeth.
            fc.box(ctx, lod, f"HULL__JawTeeth{tag}", (side * 2.95, -0.3, -24.8), (1.35, 2.5, 4.6), mat="hazard", bevel=0.04)
            fc.cyl(ctx, lod, f"HULL__WinchDrum{tag}", (side * 6.7, 2.75, -14.5), 1.25, 3.0, mat="dark_steel", axis="X", segments=10)
            # Bulky scrap-bunker stern sponsons with properly fitted dark-steel reinforcement straps (zero chamfer clipping!).
            bunker = [
                fc.st(4.5, -2.6, 3.4, 2.35, cx=side * 9.0, chamfer=0.62),
                fc.st(16.0, -2.8, 4.1, 2.85, cx=side * 9.8, chamfer=0.72),
                fc.st(24.8, -2.4, 3.1, 2.25, cx=side * 8.6, chamfer=0.58),
            ]
            fc.loft(ctx, lod, f"HULL__ScrapBunker{tag}", bunker, mat="sand", bevel=0.05)
            if lod != "LOD2":
                # Follow exact local bunker loft cross-section proudly (+0.18u) so no dark edge clips thinly along chamfer!
                for zb, bx, by_lo, by_hi, bhx, bt in (
                    (9.0, 9.31, -2.68, 3.67, 2.55, "F"),
                    (15.5, 9.76, -2.79, 4.07, 2.83, "M"),
                    (21.5, 9.05, -2.55, 3.48, 2.48, "A"),
                ):
                    fc.loft(ctx, lod, f"HULL__BunkerRib{tag}_{bt}", [
                        fc.st(zb - 0.52, by_lo - 0.14, by_hi + 0.14, bhx + 0.18, cx=side * bx, chamfer=0.76),
                        fc.st(zb + 0.52, by_lo - 0.14, by_hi + 0.14, bhx + 0.18, cx=side * bx, chamfer=0.76),
                    ], mat="dark_steel", bevel=0.02)

        # Dark armored salvage crusher throat between jaws (narrowed cleanly inside jaw span).
        fc.box(ctx, lod, "HULL__CrusherThroat", (0.0, -0.2, -13.6), (8.2, 3.4, 3.6), mat="dark_steel", bevel=0.04)
        fc.conduit_pair(ctx, lod, "HULL__HydraulicLine", 5.2, 3.45, -11.0, 11.5, 0.32, mat="dark_steel", clamp_mat="hazard", clamps=4)
        fc.shrouded_engine_pair(ctx, lod, 4.8, 0.3, 27.0, 2.45, 6.4, shroud_mat="rust", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12)

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.10)
    fc.col_box(ctx, "CoreHull", (0.0, 1.6, 0.5), (25.6, 10.0, 56.5))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "werft_01": build_werft_01,
    "reparaturwerft_02": build_reparaturwerft_02,
    "bergungswerft_03": build_bergungswerft_03,
    "escape_capsule": caps.build_standalone_capsule,
}
