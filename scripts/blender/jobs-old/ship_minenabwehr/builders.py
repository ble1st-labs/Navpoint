"""Finished closed-hull Mine Countermeasure ships (SW/Halo sculpted pass): 29 Minengeleit, 30 Minenjaeger."""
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


def build_minengeleit(ctx) -> None:
    """29 Minengeleit (54u, 2T 4U): Hammerhead-prow wide route-clearing minesweeper with V-plow wings."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 6.90, 8.5)

    for lod in LODS:
        # Heavy Hammerhead-prow armored sweeper core flush at Y=7.12 for T0/T1 (+-6.0, 7.17, -4.32)!
        sk.k_hull_hammerhead(ctx, lod, hull, 54.0, 9.8, 4.2, primary="gunmetal", trim="dark_steel",
                             accent="olive", bottom_y=-2.4, top_y=7.12)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftSweepDeck", (0.0, 0.0, 18.5), 13.0, 10.5, 7.00,
                          mat_a="gunmetal", mat_b="warm_grey", accent="hazard")

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}__SweepPlow", side,
                            8.6, 20.8, 1.4, -17.5, -2.5, -23.0, -14.0, 1.95, mat="olive")
            if lod != "LOD2":
                sk.box(ctx, lod, f"WING_{lbl}__PlowHazardEdge", (side * 15.2, 1.4, -21.2), (10.8, 1.45, 0.95), "hazard", hull)
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 6.4, 0.4, 25.8), 1.85, 6.8)

        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=8.4, tower_h=5.6, depth=8.4, accent="hazard", style="hammer_command")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 24.8, 16.2, 5.2, depth=4.0)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 9.8, 7.12,
                               sponson_mat="olive", accent="gunmetal", stern_z=24.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("29 Minengeleit: Hammerhead-prow wide route-clearing minesweeper with forward-swept armored V-plow wings and flush dorsal turrets.")


def build_minenjaeger(ctx) -> None:
    """30 Minenjaeger (50u, 1T 4U): Precision Halo/SW catamaran minehunter with sonar bow hulls & ventral optics well."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 6.90, -10.0)

    for lod in LODS:
        # Flush main hull top at Y=7.12 for T0 (0, 7.17, 0)!
        sk.loft(ctx, lod, "HULL__MainBody", [
            {"z": -10.5, "hx": 8.6, "hy": 4.60, "cy": 2.36, "chamfer": 0.90},
            {"z": -4.0, "hx": 8.8, "hy": 4.76, "cy": 2.36, "chamfer": 0.95},
            {"z": 15.0, "hx": 8.8, "hy": 4.76, "cy": 2.36, "chamfer": 0.95},
            {"z": 24.5, "hx": 7.0, "hy": 3.80, "cy": 1.80, "chamfer": 0.80},
        ], "warm_grey", hull)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -8.0, 14.0, 8.82, 2.4, 1.65, ribs=4)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__RovDeck", (0.0, 0.0, 13.0), 12.6, 13.5, 7.00,
                          mat_a="gunmetal", mat_b="warm_grey", accent="utility")

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.loft(ctx, lod, f"BOW_JAW_{lbl}__SensorHull", [
                {"z": -25.0, "hx": 1.4, "hy": 2.2, "cx": side * 5.8, "cy": 1.2, "chamfer": 0.35},
                {"z": -17.0, "hx": 2.8, "hy": 3.8, "cx": side * 6.0, "cy": 2.0, "chamfer": 0.60},
                {"z": -9.5, "hx": 3.2, "hy": 4.4, "cx": side * 5.8, "cy": 2.2, "chamfer": 0.70},
            ], "gunmetal", hull)
            if lod != "LOD2":
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__SonarTip", (side * 5.8, 1.2, -25.2), (1.8, 1.6, 0.42), "utility", hull)
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__DeckRib", (side * 5.8, 6.2, -16.0), (2.8, 0.32, 9.2), "dark_steel", hull)
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 5.2, 0.4, 24.0), 1.65, 6.4)

        sk.box(ctx, lod, "HULL__VentralOpticsWell", (0.0, -2.5, -10.5), (7.6, 1.8, 12.0), "dark_steel", hull)
        if lod != "LOD2":
            sk.box(ctx, lod, "SENSOR__OpticsLens", (0.0, -3.45, -12.0), (4.6, 0.28, 6.8), "utility", hull)

        sk.k_bridge_low(ctx, lod, bridge, base_y=0.0, width=7.2, height=3.6, depth=7.6, accent="utility")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 23.0, 14.0, 4.8, depth=3.8)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 8.8, 7.12,
                               sponson_mat="gunmetal", accent="warm_grey", stern_z=22.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("30 Minenjaeger: Sculpted catamaran minehunter with twin sonar bow hulls, flank trenches, ROV aft deck greebles, and ventral optics well.")


BUILDERS = {
    "minengeleit": build_minengeleit,
    "minenjaeger": build_minenjaeger,
}
