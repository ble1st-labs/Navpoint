"""High-craft sculpted builders for Carriers (25 Kronenträger, 26 Landungsfalke).

- Flat landing-safe undersides; zero ventral protrusions.
- Sculpted sloped carrier island / aft command superstructure (never bare bricks).
- Turrets strictly +Y on edge sponsons / hull deck with real Boolean recesses!
"""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps
import fleet_common as fc


def build_kronentraeger_25(ctx):
    """25 Kronenträger (B): 84u fleet arrow-deck carrier, sculpted starboard island & stern hangars."""
    belly = -4.2
    hull = [
        fc.st(-41.8, -3.0, 2.2, 4.8, chamfer=1.25),
        fc.st(-30.0, belly, 3.6, 10.6, chamfer=2.0),
        fc.st(-10.0, belly, 4.2, 13.6, chamfer=2.2),
        fc.st(18.0, belly, 4.3, 14.0, chamfer=2.2),
        fc.st(36.0, belly, 4.0, 12.2, chamfer=1.8),
        fc.st(41.8, -3.2, 3.4, 9.8, chamfer=1.4),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.09)

        # Flat unobstructed arrow flight deck with orange runway markings & recessed deck elevators!
        deck_pts = [(0.0, -40.8), (10.8, -28.0), (14.0, -6.0), (14.4, 34.0), (11.6, 41.2), (0.0, 41.2)]
        fc.mirror_prism(ctx, lod, "HULL__FlightDeck", deck_pts, 4.45, 0.92, mat="steel", bevel=0.04)
        if lod != "LOD2":
            fc.box(ctx, lod, "HULL__RunwayCenter", (-2.2, 4.96, 1.0), (0.80, 0.14, 68.0), mat="hazard")
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__DeckEdge{tag}", (side * 12.8, 4.96, 14.0), (0.72, 0.14, 42.0), mat="hazard")
            # Deck aircraft lift outlines on port edge.
            for zl, lt in ((-12.0, "Fwd"), (16.0, "Aft")):
                fc.box(ctx, lod, f"HULL__DeckLift_{lt}", (-10.2, 4.94, zl), (5.2, 0.14, 8.6), mat="dark_steel")

        # Sculpted sloped starboard carrier island (faceted loft, never a raw cube!).
        island = [
            fc.st(2.5, 4.4, 9.2, 1.85, cx=9.4, chamfer=0.55),
            fc.st(6.5, 4.4, 12.2, 2.35, cx=9.4, chamfer=0.68),
            fc.st(20.6, 4.4, 12.2, 2.35, cx=9.4, chamfer=0.68),
            fc.st(24.0, 4.4, 8.6, 1.95, cx=9.4, chamfer=0.55),
        ]
        fc.loft(ctx, lod, "HULL__StarboardIsland", island, mat="steel", bevel=0.06)
        fc.box(ctx, lod, "HULL__IslandVisor", (9.4, 10.6, 4.4), (3.8, 1.35, 2.4), mat="sensor", bevel=0.02)
        fc.box(ctx, lod, "HULL__IslandUpperBridge", (9.4, 12.80, 6.2), (3.6, 1.80, 4.8), mat="dark_steel", bevel=0.03)
        fc.box(ctx, lod, "HULL__IslandUpperVisor", (9.4, 12.95, 3.85), (3.3, 0.85, 0.9), mat="sensor", bevel=0.015)
        if lod != "LOD2":
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__IslandWing{tag}", (9.4 + side * 2.55, 11.4, 6.4), (1.85, 0.85, 2.8), mat="steel", bevel=0.02)
        fc.cyl(ctx, lod, "HULL__IslandMast", (9.4, 14.0, 9.8), 1.35, 3.2, mat="olive", axis="Y", segments=8, radius_top=0.65)
        if lod != "LOD2":
            fc.box(ctx, lod, "HULL__IslandStripe", (9.4, 8.2, 11.5), (5.0, 0.85, 13.5), mat="hazard")

        # 8 sculpted armored edge-sponsons hosting 8x 90° ±X side-wall PD turrets (Y=0.1..3.4, center 1.75)
        # seated cleanly BELOW the overhanging flight deck (Y>=3.99) with zero deck protrusion!
        for side, stag in ((-1.0, "Port"), (1.0, "Stbd")):
            for zpos, ztag, xpos in (
                (-20.0, "Fwd", 12.6),
                (-5.0, "MidFwd", 14.4),
                (11.5, "MidAft", 14.4),
                (27.5, "Aft", 13.6),
            ):
                fc.loft(ctx, lod, f"HULL__Sponson{ztag}{stag}", [
                    fc.st(zpos - 3.6, 0.1, 3.4, 2.15, cx=side * xpos, chamfer=0.40),
                    fc.st(zpos + 3.6, 0.1, 3.4, 2.15, cx=side * xpos, chamfer=0.40),
                ], mat="dark_steel", bevel=0.04)
            # Deep armored side gallery walls hosting 3x ±X escape pods per side between the 4 turret sponsons!
            fc.box(ctx, lod, f"HULL__GalleryWalk{stag}", (side * 13.8, 1.55, 3.75), (2.6, 3.1, 41.5), mat="steel", bevel=0.04)
            # Twin stern hangar door frames (U0/U1 open aft +Z!).
            fc.box(ctx, lod, f"HULL__HangarFrame{stag}", (side * 5.2, 0.8, 41.4), (6.6, 4.8, 2.4), mat="dark_steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__HangarDoor{stag}", (side * 5.2, 0.8, 42.35), (5.2, 3.6, 0.45), mat="hazard")

        fc.radiator_bank(ctx, lod, "HULL__AftRad", 12.6, -1.2, 18.0, 35.0, 1.3, 2.6, count=6, fin_mat="dark_steel", base_mat="olive")
        fc.shrouded_engine_pair(ctx, lod, 9.6, -1.0, 42.6, 2.05, 6.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="Out")
        fc.shrouded_engine_pair(ctx, lod, 3.8, -2.0, 42.6, 1.85, 5.8, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="In")

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.25)
    fc.col_box(ctx, "CoreHull", (0.0, 1.0, 0.5), (32.4, 11.2, 87.0))
    fc.col_box(ctx, "Island", (9.4, 9.6, 12.5), (5.6, 10.6, 21.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_landungsfalke_26(ctx):
    """26 Landungsfalke (B): 76u armored assault dock-carrier, integrated aft crest & bow storm ramp."""
    belly = -4.2
    # Sweeping assault wedge rising organically into the aft command superstructure (Z=14..32)!
    # Flat upper flank wall (hx=12.2, top=6.20, chamfer=1.10) hosts 6x ±X escape pods cleanly above DropSponsons!
    hull = [
        fc.st(-38.0, -3.2, 4.8, 8.4, chamfer=1.6),
        fc.st(-26.0, belly, 6.20, 12.2, chamfer=1.10),  # flush bow T0 deck + flat upper side wall for ±X pods
        fc.st(8.0, belly, 6.20, 12.2, chamfer=1.10),
        fc.st(14.5, belly, 9.85, 11.6, chamfer=2.2),    # sweeping integrated aft citadel glacis
        fc.st(25.5, belly, 9.85, 11.2, chamfer=2.0),
        fc.st(28.5, belly, 5.68, 10.8, chamfer=1.8),    # flush aft T1 deck
        fc.st(35.5, belly, 5.68, 9.4, chamfer=1.6),
        fc.st(37.8, -3.4, 4.4, 8.6, chamfer=1.4),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="sand", bevel=0.09)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 11.2, 15.2, 7.6, 9.65, 4.4, 5.4, glass_mat="sensor", brow_mat="red")

        # Signature closed twin-leaf armored bow storm ramp + blast bumper!
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.box(ctx, lod, f"HULL__BowDoor{tag}", (side * 3.5, 0.8, -38.2), (6.0, 6.4, 1.5), mat="dark_steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__BowStripe{tag}", (side * 3.5, 0.8, -39.0), (4.8, 0.95, 0.45), mat="red")
            # Heavy beveled assault drop-pod flank sponsons hosting 4x 90° ±X side turrets (T2-T5 at Z=-12/+10)!
            fc.loft(ctx, lod, f"HULL__DropSponson{tag}", [
                fc.st(-20.0, -3.4, 2.98, 1.65, cx=side * 12.8, chamfer=0.50),
                fc.st(18.0, -3.4, 2.98, 1.65, cx=side * 12.8, chamfer=0.50),
            ], mat="red", bevel=0.05)
            if lod != "LOD2":
                for zb, bt in ((-17.5, "0"), (-1.0, "1"), (15.5, "2")):
                    fc.box(ctx, lod, f"HULL__DropRib{tag}_{bt}", (side * 13.8, 0.0, zb), (1.2, 6.2, 1.4), mat="dark_steel", bevel=0.02)

        # Dorsal armored deck spine ribs & conduits (100% clear of bow T0 & side escape pods!).
        fc.armor_ribs(ctx, lod, "HULL__DeckRib", 6.18, [-14.0, -4.0, 6.0], 5.6, thickness=0.45, depth=1.8, mat="dark_steel")
        fc.conduit_pair(ctx, lod, "HULL__DeckLine", 5.2, 6.32, -18.0, 10.0, 0.40, mat="dark_steel", clamp_mat="red", clamps=4)
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 11.4, 0.8, 20.0, 33.5, 1.3, 2.8, count=5, fin_mat="dark_steel", base_mat="red")

        fc.shrouded_engine_pair(ctx, lod, 5.8, 0.4, 38.8, 2.35, 6.4, shroud_mat="sand", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14, tag="Out")
        fc.shrouded_engine_single(ctx, lod, 0.0, 0.4, 38.8, 2.55, 6.6, shroud_mat="sand", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14, tag="Ctr")

    fc.add_job_hardpoints(ctx, accent="red", scale=1.25)
    fc.col_box(ctx, "CoreHull", (0.0, 2.8, 0.5), (29.8, 14.8, 80.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "kronentraeger_25": build_kronentraeger_25,
    "landungsfalke_26": build_landungsfalke_26,
    "escape_capsule": caps.build_standalone_capsule,
}
