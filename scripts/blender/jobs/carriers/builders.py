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
    """25 Kronenträger (B): 84u fleet arrow-deck carrier, sleek tapered island, multi-tone deck & prow cap."""
    belly = -4.2
    # Extended forward prow supporting the arrow flight deck cleanly all the way to the nose (no dark overhang gap!).
    hull = [
        fc.prow_tip(-43.6, -2.6, 3.2, hx=0.85),
        fc.st(-40.8, -3.2, 4.15, 5.2, chamfer=1.35),
        fc.st(-30.0, belly, 4.25, 10.6, chamfer=2.0),
        fc.st(-10.0, belly, 4.35, 13.6, chamfer=2.2),
        fc.st(18.0, belly, 4.35, 14.0, chamfer=2.2),
        fc.st(36.0, belly, 4.25, 12.2, chamfer=1.8),
        fc.st(41.8, -3.2, 3.8, 9.8, chamfer=1.4),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="olive", bevel=0.09)

        # Multi-tone structured arrow flight deck (NOT plain uniform gray!):
        # Olive-armored flight deck perimeter + steel apron + dark-steel center launch runway + blast deflectors + hazard lanes!
        deck_pts = [(0.0, -40.8), (10.8, -28.0), (14.0, -6.0), (14.4, 34.0), (11.6, 41.2), (0.0, 41.2)]
        fc.mirror_prism(ctx, lod, "HULL__FlightDeck", deck_pts, 4.45, 0.92, mat="steel", bevel=0.04)
        # Olive armored bow-to-stern perimeter coaming strips framing the steel deck.
        outer_trim = [(10.8, -28.0), (14.0, -6.0), (14.4, 34.0), (11.6, 41.2), (10.2, 41.2), (12.6, 33.5), (12.4, -5.8), (9.4, -27.2)]
        fc.mirror_prism(ctx, lod, "HULL__DeckCoaming", outer_trim, 4.90, 0.14, mat="olive", bevel=0.02)
        # Dark-steel main launch/recovery runway strip running down the unobstructed port/center lane!
        runway_pts = [(-8.6, -26.5), (4.2, -26.5), (4.2, 38.5), (-8.6, 38.5)]
        fc.prism(ctx, lod, "HULL__RunwayLane", runway_pts, 4.92, 0.12, mat="dark_steel", bevel=0.02)
        if lod != "LOD2":
            # Bow dark-steel catapult nose apron + hazard runway stripes & arrestor bars.
            cat_pts = [(0.0, -39.2), (6.4, -27.5), (0.0, -27.5)]
            fc.mirror_prism(ctx, lod, "HULL__BowCatapultPad", cat_pts, 4.93, 0.10, mat="dark_steel")
            fc.box(ctx, lod, "HULL__RunwayCenter", (-2.2, 5.01, 2.0), (0.72, 0.12, 66.0), mat="hazard")
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"HULL__DeckEdge{tag}", (side * 11.4, 5.01, 14.0), (0.62, 0.12, 42.0), mat="hazard")
            # Cross-deck jet blast deflectors & arrestor cables breaking up deck monotony.
            for zd, dt in ((-18.0, "F"), (6.0, "M"), (29.5, "A")):
                fc.box(ctx, lod, f"HULL__DeckDeflector_{dt}", (-2.2, 5.04, zd), (9.2, 0.20, 1.55), mat="olive", bevel=0.02)
                fc.box(ctx, lod, f"HULL__DeckDeflectorLip_{dt}", (-2.2, 5.10, zd), (8.6, 0.12, 0.42), mat="hazard")
            for za, at in ((19.5, "0"), (23.0, "1"), (26.2, "2")):
                fc.box(ctx, lod, f"HULL__ArrestorWire_{at}", (-2.2, 5.04, za), (10.6, 0.10, 0.34), mat="warm_grey")
            # High-contrast recessed port aircraft lifts pulled safely INBOARD inside the tapered bow deck edge!
            for zl, lt in ((-7.5, "Fwd"), (16.5, "Aft")):
                fc.box(ctx, lod, f"HULL__DeckLiftFrame_{lt}", (-9.2, 4.99, zl), (4.6, 0.16, 8.4), mat="hazard", bevel=0.02)
                fc.box(ctx, lod, f"HULL__DeckLift_{lt}", (-9.2, 5.04, zl), (3.9, 0.18, 7.6), mat="dark_steel", bevel=0.02)
                fc.box(ctx, lod, f"HULL__DeckLiftTrim_{lt}", (-9.2, 5.08, zl), (3.1, 0.12, 6.4), mat="warm_grey")

        # Sleek, tapered single-silhouette starboard carrier island (NO overhanging chunky upper block!).
        island = [
            fc.st(2.0, 4.4, 7.6, 1.65, cx=9.4, chamfer=0.50),
            fc.st(5.2, 4.4, 11.4, 2.35, cx=9.4, chamfer=0.72),
            fc.st(19.5, 4.4, 11.2, 2.30, cx=9.4, chamfer=0.70),
            fc.st(24.0, 4.4, 7.8, 1.75, cx=9.4, chamfer=0.52),
        ]
        fc.loft(ctx, lod, "HULL__StarboardIsland", island, mat="steel", bevel=0.06)
        # Tapered upper command crown narrower than the island base (integrates smoothly instead of overhanging!).
        crown = [
            fc.st(5.8, 10.6, 12.6, 1.55, cx=9.4, chamfer=0.45),
            fc.st(8.0, 10.6, 13.0, 1.75, cx=9.4, chamfer=0.52),
            fc.st(15.5, 10.6, 12.8, 1.65, cx=9.4, chamfer=0.48),
            fc.st(18.5, 10.6, 11.4, 1.35, cx=9.4, chamfer=0.38),
        ]
        fc.loft(ctx, lod, "HULL__IslandCrown", crown, mat="olive", bevel=0.04)
        # Flush integrated bridge windows on main & upper command tiers.
        fc.box(ctx, lod, "HULL__IslandVisor", (9.4, 9.6, 4.45), (3.1, 1.05, 1.8), mat="sensor", bevel=0.02)
        fc.box(ctx, lod, "HULL__IslandUpperVisor", (9.4, 12.05, 5.95), (2.35, 0.72, 1.1), mat="sensor", bevel=0.015)
        fc.cyl(ctx, lod, "HULL__IslandMast", (9.4, 14.3, 11.2), 0.95, 2.8, mat="dark_steel", axis="Y", segments=8, radius_top=0.42)
        if lod != "LOD2":
            fc.box(ctx, lod, "HULL__IslandStripe", (9.4, 7.8, 12.2), (4.85, 0.72, 13.0), mat="hazard")
            fc.box(ctx, lod, "HULL__IslandAftVent", (9.4, 8.2, 23.8), (2.4, 2.6, 0.65), mat="dark_steel", bevel=0.02)

        # 8 sculpted armored edge-sponsons hosting 8x 90° ±X side-wall PD turrets (Y=0.1..3.4, center 1.75)
        # seated cleanly BELOW the flight deck with zero deck protrusion!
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
            # High-contrast stern hangar bay frames with collared hazard door portals (U0/U1 open aft +Z!).
            fc.loft(ctx, lod, f"HULL__HangarFrame{stag}", [
                fc.st(39.8, -1.2, 3.4, 3.4, cx=side * 5.2, chamfer=0.55),
                fc.st(42.2, -1.2, 3.4, 3.2, cx=side * 5.2, chamfer=0.50),
            ], mat="steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__HangarPortal{stag}", (side * 5.2, 1.0, 42.1), (5.0, 3.4, 0.85), mat="dark_steel", bevel=0.02)
            fc.box(ctx, lod, f"HULL__HangarInterior{stag}", (side * 5.2, 1.0, 42.45), (3.8, 2.2, 0.25), mat="engine")
            fc.box(ctx, lod, f"HULL__HangarDoor{stag}", (side * 5.2, 2.45, 42.45), (4.6, 0.45, 0.32), mat="hazard")

        fc.radiator_bank(ctx, lod, "HULL__AftRad", 12.6, -1.2, 18.0, 35.0, 1.3, 2.6, count=6, fin_mat="dark_steel", base_mat="olive")
        fc.shrouded_engine_pair(ctx, lod, 9.6, -1.0, 42.6, 2.05, 6.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="Out")
        fc.shrouded_engine_pair(ctx, lod, 3.8, -2.0, 42.6, 1.85, 5.8, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=12, tag="In")

    fc.add_job_hardpoints(ctx, accent="hazard", scale=1.25)
    fc.col_box(ctx, "CoreHull", (0.0, 1.0, 0.2), (32.4, 11.2, 89.0))
    fc.col_box(ctx, "Island", (9.4, 9.6, 12.5), (5.6, 10.6, 21.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


def build_landungsfalke_26(ctx):
    """26 Landungsfalke (B): 76u armored assault dock-carrier, sleek aft citadel & faceted bow storm ramp."""
    belly = -4.2
    # More tapered prow & stern shoulders + muted gunmetal military hull (breaks blocky sand slab look!).
    hull = [
        fc.st(-38.0, -3.2, 4.8, 7.6, chamfer=2.1),
        fc.st(-26.0, belly, 6.20, 12.2, chamfer=1.10),  # flush bow T0 deck + flat upper side wall for ±X pods
        fc.st(8.0, belly, 6.20, 12.2, chamfer=1.10),
        fc.st(13.8, belly, 8.75, 10.6, chamfer=2.5),    # sleeker integrated aft citadel glacis
        fc.st(21.5, belly, 8.75, 10.2, chamfer=2.4),
        fc.st(26.2, belly, 6.35, 10.6, chamfer=2.0),    # raised flush aft T1 deck with cleaner sightline
        fc.st(35.5, belly, 6.35, 8.8, chamfer=2.0),
        fc.st(37.8, -3.4, 4.8, 7.2, chamfer=1.8),
    ]
    for lod in fc.LODS:
        fc.loft(ctx, lod, "HULL__MainBody", hull, mat="gunmetal", bevel=0.09)
        fc.integrated_visor(ctx, lod, "HULL__BridgeVisor", 10.8, 14.4, 6.9, 8.55, 4.2, 5.2, glass_mat="sensor", brow_mat="steel")
        fc.armor_ribs(ctx, lod, "HULL__CitadelRib", 8.75, [16.5, 20.0], 5.8, thickness=0.45, depth=1.5, mat="dark_steel")

        # Sculpted armored bow cap & high-contrast recessed twin-leaf assault storm ramp!
        fc.bow_cap(ctx, lod, "HULL__BowProwCap", -38.0, -3.2, 4.8, 7.6, depth=2.2, mat="dark_steel", accent_mat="hazard")
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.box(ctx, lod, f"HULL__BowDoor{tag}", (side * 3.1, 0.8, -38.8), (5.2, 5.6, 1.6), mat="steel", bevel=0.04)
            fc.box(ctx, lod, f"HULL__BowDoorFrame{tag}", (side * 3.1, 0.8, -39.55), (4.2, 4.2, 0.40), mat="dark_steel")
            fc.box(ctx, lod, f"HULL__BowStripe{tag}", (side * 3.1, 0.8, -39.72), (3.8, 0.72, 0.25), mat="hazard")
            # Heavy beveled assault drop-pod flank sponsons hosting 4x 90° ±X side turrets (T2-T5 at Z=-12/+10)!
            fc.loft(ctx, lod, f"HULL__DropSponson{tag}", [
                fc.st(-20.0, -3.4, 2.98, 1.65, cx=side * 12.8, chamfer=0.55),
                fc.st(18.0, -3.4, 2.98, 1.65, cx=side * 12.8, chamfer=0.55),
            ], mat="steel", bevel=0.05)
            fc.box(ctx, lod, f"HULL__DropAccent{tag}", (side * 14.35, -0.2, -1.0), (0.35, 1.05, 32.0), mat="red")
            if lod != "LOD2":
                for zb, bt in ((-17.5, "0"), (-1.0, "1"), (15.5, "2")):
                    fc.box(ctx, lod, f"HULL__DropRib{tag}_{bt}", (side * 13.8, 0.0, zb), (1.2, 6.2, 1.4), mat="dark_steel", bevel=0.02)

        # Dorsal armored deck spine ribs & conduits (100% clear of bow T0 & side escape pods!).
        fc.armor_ribs(ctx, lod, "HULL__DeckRib", 6.18, [-14.0, -4.0, 6.0], 5.6, thickness=0.45, depth=1.8, mat="dark_steel")
        fc.conduit_pair(ctx, lod, "HULL__DeckLine", 5.2, 6.32, -18.0, 10.0, 0.40, mat="dark_steel", clamp_mat="red", clamps=4)
        fc.radiator_bank(ctx, lod, "HULL__AftRad", 10.0, 0.8, 20.0, 33.5, 1.3, 2.8, count=5, fin_mat="dark_steel", base_mat="steel")

        fc.shrouded_engine_pair(ctx, lod, 5.8, 0.4, 38.8, 2.35, 6.4, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14, tag="Out")
        fc.shrouded_engine_single(ctx, lod, 0.0, 0.4, 38.8, 2.55, 6.6, shroud_mat="steel", nozzle_mat="dark_steel", collar_mat="red", glow_mat="engine", segments=14, tag="Ctr")

    fc.add_job_hardpoints(ctx, accent="red", scale=1.25)
    fc.col_box(ctx, "CoreHull", (0.0, 2.8, 0.5), (29.8, 14.8, 80.0))
    caps.attach_ship_capsule(ctx)
    fc.ensure_col_bounds(ctx)


BUILDERS = {
    "kronentraeger_25": build_kronentraeger_25,
    "landungsfalke_26": build_landungsfalke_26,
    "escape_capsule": caps.build_standalone_capsule,
}
