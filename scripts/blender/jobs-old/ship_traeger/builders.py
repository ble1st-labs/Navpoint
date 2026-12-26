"""Finished closed-hull Carrier ships (SW/Halo sculpted pass): 25 Kronentraeger, 26 Landungsfalke."""
from __future__ import annotations

import ship_kit as sk

LODS = sk.LODS


def _setup_ship(ctx):
    sk.ensure_debug_materials(ctx)
    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly")
    frames = {}
    for definition in ctx.job["hardpoints"]:
        frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = frame
        sk.k_debug_hardpoint(ctx, definition, frame)
    return hull, bridge, frames


def build_kronentraeger(ctx) -> None:
    """25 Kronentraeger (84u, 4T 8U): Star Wars Venator / UNSC fleet flight-deck carrier."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (11.5, 13.85, 14.0)

    for lod in LODS:
        # Deep terraced capital carrier hull (84u: Z -42..+42) rising cleanly up to the flight deck!
        sk.k_hull_dagger_wedge(ctx, lod, hull, 84.0, 14.8, 7.0, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=8, dorsal_terrace=False, bottom_y=-3.2, top_y=12.4)

        # CONTINUOUS FULL-WIDTH VENATOR FLIGHT DECK — ZERO TURRET BARBETTES OR BOXES!
        # Forward arrow flight deck flush at Y=13.12 (for T0/T1 at +-9.0, 13.16, -6.72).
        fwd_deck = [
            (0.0, -42.0), (14.2, -28.0), (16.4, -5.6),
            (-16.4, -5.6), (-14.2, -28.0),
        ]
        sk.prism(ctx, lod, "HULL__FlightDeckFwd", fwd_deck, 12.12, 1.00, "dark_steel", hull)
        # Aft main flight deck seamlessly stepped +0.90m across the ENTIRE 32.8m beam to Y=14.02
        # (for T2/T3 at +-9.0, 14.06, -4.52) with a clean full-width Venator deck step!
        aft_deck = [
            (16.4, -5.6), (16.4, 28.0), (12.0, 40.0),
            (-12.0, 40.0), (-16.4, 28.0), (-16.4, -5.6),
        ]
        sk.prism(ctx, lod, "HULL__FlightDeckAft", aft_deck, 12.12, 1.90, "dark_steel", hull)
        # Sleek continuous runway stripes & arresting markings on both deck levels!
        sk.box(ctx, lod, "HULL__RunwayCenterFwd", (-1.5, 13.18, -22.0), (2.2, 0.12, 30.0), "warm_grey", hull)
        sk.box(ctx, lod, "HULL__RunwayCenterAft", (-1.5, 14.08, 16.0), (2.2, 0.12, 41.0), "warm_grey", hull)
        if lod != "LOD2":
            for side in (-1, 1):
                sk.box(ctx, lod, f"HULL__DeckEdgeFwd_{side}", (side * 13.6 - 0.6, 13.18, -17.5), (0.65, 0.12, 22.0), "hazard", hull)
                sk.box(ctx, lod, f"HULL__DeckEdgeAft_{side}", (side * 13.6 - 0.6, 14.08, 14.5), (0.65, 0.12, 38.0), "hazard", hull)
            for r, rz in enumerate((-30.0, -18.0)):
                sk.box(ctx, lod, f"HULL__DeckMarkFwd_{r}", (-1.5, 13.20, rz), (7.6, 0.08, 0.85), "warm_grey", hull)
            for r, rz in enumerate((4.0, 18.0, 30.0)):
                sk.box(ctx, lod, f"HULL__DeckMarkAft_{r}", (-1.5, 14.10, rz), (7.6, 0.08, 0.85), "warm_grey", hull)

        # 3 armored K-HANGAR launch/recovery bays integrated under the bow & flanks!
        sk.k_hangar_bay(ctx, lod, hull, "HANGAR__BowLaunch", (0.0, 5.2, -33.5), 11.0, 5.2, 8.0)
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_hangar_bay(ctx, lod, hull, f"HANGAR_{lbl}__MidBay", (side * 14.8, 5.4, -10.0), 4.6, 5.0, 14.0)

        # Two-tier sculpted starboard carrier island with cantilevered Air-Boss overhang!
        sk.k_bridge_island(ctx, lod, bridge, base_y=0.0, width=6.2, tower_h=9.6, depth=15.5, accent="olive")

        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 39.0, 22.0, 9.6, depth=5.6)
        for side in (-1, 1):
            for tier, ey in enumerate((-1.4, 3.6)):
                lbl = "L" if side < 0 else "R"
                sk.k_engine_box(ctx, lod, engines, f"ENGINE_{lbl}_{tier}", (side * 6.4, ey, 40.2), 4.8, 3.6, 7.6)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 14.8, 13.1,
                               sponson_mat="gunmetal", accent="dark_steel", stern_z=38.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("25 Kronentraeger: Venator/UNSC flagship flight-deck carrier with continuous flush runway, zero turret humps, 2-tier starboard island, and flank hangars.")


def build_landungsfalke(ctx) -> None:
    """26 Landungsfalke (76u, 2T 6U): Halo UNSC armored amphibious assault dock carrier."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (6.8, 13.65, 18.0)

    for lod in LODS:
        # Deep armored assault dock hull flush at Y=13.90 for T0/T1 (+-8.4, 13.95, -6.08)!
        hull_secs = [
            {"z": -20.0, "hx": 13.6, "hy": 8.4, "cy": 5.35, "chamfer": 1.3},
            {"z": -10.0, "hx": 14.2, "hy": 8.55, "cy": 5.35, "chamfer": 1.35},
            {"z": 24.0, "hx": 14.2, "hy": 8.55, "cy": 5.35, "chamfer": 1.35},
            {"z": 37.0, "hx": 10.8, "hy": 6.4, "cy": 3.80, "chamfer": 1.1},
        ]
        if lod == "LOD2":
            hull_secs = [hull_secs[0], hull_secs[2], hull_secs[-1]]
        sk.loft(ctx, lod, "HULL__MainBody", hull_secs, "gunmetal", hull)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -16.0, 18.0, 14.22, 5.2, 2.5, ribs=6)

        # Bifurcated armored bow assault prows with storm bumpers & dorsal armor ribs!
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.loft(ctx, lod, f"BOW_JAW_{lbl}__AssaultProw", [
                {"z": -38.0, "hx": 2.4, "hy": 4.2, "cx": side * 9.8, "cy": 3.4, "chamfer": 0.65},
                {"z": -28.0, "hx": 4.4, "hy": 7.0, "cx": side * 9.8, "cy": 4.6, "chamfer": 1.00},
                {"z": -18.0, "hx": 4.8, "hy": 8.2, "cx": side * 9.4, "cy": 5.2, "chamfer": 1.15},
            ], "olive", hull)
            if lod != "LOD2":
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__StormBumper", (side * 5.2, 4.4, -31.0), (0.8, 8.6, 12.0), "hazard", hull)
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__OuterPlate", (side * 14.3, 4.8, -24.0), (0.45, 7.2, 11.5), "dark_steel", hull)

        sk.k_hangar_bay(ctx, lod, hull, "HANGAR__BowStormLock", (0.0, 4.6, -22.5), 11.2, 8.8, 8.5)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__AssaultDeckArmor", (0.0, 0.0, 11.5), 21.6, 20.0, 13.78,
                          mat_a="olive", mat_b="warm_grey", accent="hazard")
        sk.k_bridge_island(ctx, lod, bridge, base_y=0.0, width=7.2, tower_h=8.4, depth=13.5, accent="hazard")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 35.0, 20.4, 9.2, depth=5.2)

        for side in (-1, 1):
            for tier, ey in enumerate((-1.4, 3.6)):
                lbl = "L" if side < 0 else "R"
                sk.k_engine_box(ctx, lod, engines, f"ENGINE_{lbl}_{tier}", (side * 5.8, ey, 36.2), 4.6, 3.6, 7.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 14.2, 13.9,
                               sponson_mat="olive", accent="gunmetal", stern_z=34.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("26 Landungsfalke: UNSC armored amphibious assault dock carrier with twin assault prows, storm-lock hangar, flank trenches, and 2-tier aft island.")


BUILDERS = {
    "kronentraeger": build_kronentraeger,
    "landungsfalke": build_landungsfalke,
}
