"""Finished closed-hull Survey/Mining ships (SW/Halo sculpted pass): 10 Vermessungsstern, 11 Schuerfer, 12 Gassammler."""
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


def build_vermessungsstern(ctx) -> None:
    """10 Vermessungsstern (46u, 1T 4U): Asymmetric deep-space science cruiser with sensor crossbar & dish array."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 7.00, -10.5)

    for lod in LODS:
        # Sculpted wedge research hull flush at Y=7.22 for T0 (0, 7.27, 0)!
        sk.k_hull_dagger_wedge(ctx, lod, hull, 46.0, 7.6, 4.2, primary="warm_grey", trim="gunmetal",
                               accent="dark_steel", trench_ribs=5, dorsal_terrace=False, bottom_y=-2.2, top_y=7.22)

        # Signature asymmetric starboard science sensor boom + dorsal scanning crossbar + radar dishes!
        sk.box(ctx, lod, "HULL__SensorCrossbar", (2.2, 8.4, 9.0), (19.6, 1.05, 2.8), "gunmetal", hull)
        sk.box(ctx, lod, "HULL__CrossbarStrut_L", (-5.5, 7.5, 9.0), (1.5, 2.0, 2.6), "dark_steel", hull)
        sk.box(ctx, lod, "HULL__CrossbarStrut_R", (6.5, 7.5, 9.0), (1.5, 2.0, 2.6), "dark_steel", hull)
        sk.loft(ctx, lod, "SENSOR__ArrayPod_R", [
            {"z": 3.4, "hx": 1.0, "hy": 0.9, "cx": 12.0, "cy": 8.4, "chamfer": 0.25},
            {"z": 5.8, "hx": 1.4, "hy": 1.2, "cx": 12.0, "cy": 8.4, "chamfer": 0.35},
            {"z": 13.0, "hx": 1.3, "hy": 1.1, "cx": 12.0, "cy": 8.4, "chamfer": 0.30},
        ], "warm_grey", hull)
        if lod != "LOD2":
            sk.box(ctx, lod, "SENSOR__OpticStrip_R", (12.0, 8.4, 3.2), (1.6, 1.1, 0.35), "utility", hull)
            sk.cyl(ctx, lod, "SENSOR__DishTop", (12.0, 10.1, 8.8), 1.35, 0.35, "warm_grey", hull, axis="Y", segments=8)
            sk.box(ctx, lod, "SENSOR__BowDish", (0.0, -1.2, -19.5), (3.4, 1.2, 3.6), "utility", hull)

        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftScienceDeck", (0.0, 0.0, 15.0), 10.2, 8.4, 7.08,
                          mat_a="gunmetal", mat_b="warm_grey", accent="utility")
        sk.k_radiator_bank(ctx, lod, hull, "HULL__Rad_L", (-8.0, 3.8, -2.0), 1.5, 2.1, 10.4, count=4)
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=6.6, tower_h=4.8, depth=7.2, accent="utility", style="observation")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 21.2, 11.2, 4.8, depth=3.6)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 3.8, 0.6, 22.0), 1.65, 6.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 7.6, 7.2,
                               sponson_mat="gunmetal", accent="warm_grey", stern_z=20.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("10 Vermessungsstern: Sculpted deep-space survey cruiser with equatorial trenches, asymmetric sensor crossbar, dish pod, and aft shroud.")


def build_schuerfer(ctx) -> None:
    """11 Schuerfer (50u, 1T 3U): Armored Halo industrial ore-mining catamaran with collector jaws & silos."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 8.60, 12.5)

    for lod in LODS:
        hull_secs = [
            {"z": -10.5, "hx": 8.4, "hy": 5.5, "cy": 3.10, "chamfer": 0.95},
            {"z": 17.0, "hx": 8.8, "hy": 5.72, "cy": 3.12, "chamfer": 1.05},
            {"z": 24.5, "hx": 7.0, "hy": 4.4, "cy": 2.30, "chamfer": 0.85},
        ]
        sk.loft(ctx, lod, "HULL__MainBody", hull_secs, "gunmetal", hull)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -8.0, 14.0, 8.82, 3.0, 1.8, ribs=4)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.loft(ctx, lod, f"BOW_JAW_{lbl}__Hull", [
                {"z": -25.0, "hx": 1.8, "hy": 2.6, "cx": side * 5.6, "cy": 1.6, "chamfer": 0.45},
                {"z": -18.5, "hx": 3.2, "hy": 4.4, "cx": side * 6.0, "cy": 2.4, "chamfer": 0.70},
                {"z": -9.5, "hx": 3.6, "hy": 5.2, "cx": side * 5.6, "cy": 2.9, "chamfer": 0.80},
            ], "olive", hull)
            if lod != "LOD2":
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__DustShield", (side * 2.5, 2.4, -18.0), (0.6, 5.2, 11.0), "hazard", hull)
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__OuterRib", (side * 9.3, 2.6, -16.0), (0.38, 4.2, 9.6), "dark_steel", hull)
        sk.box(ctx, lod, "HULL__OreCollectorMouth", (0.0, 2.4, -11.2), (6.0, 7.6, 2.2), "dark_steel", hull)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_cargo_pod(ctx, lod, hull, f"CARGO_{lbl}__OreSilo", (side * 6.8, 7.6, -6.5), 4.0, 2.8, 10.0, mat="warm_grey")
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 4.4, 0.6, 23.8), 1.85, 6.8)

        sk.k_radiator_bank(ctx, lod, hull, "HULL__Rad", (0.0, 8.95, 19.5), 7.6, 1.4, 4.4, count=4)
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=7.6, tower_h=5.2, depth=7.6, accent="hazard", style="hammer_command")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 23.0, 12.6, 5.6, depth=4.0)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 8.8, 8.84,
                               sponson_mat="olive", accent="gunmetal", stern_z=22.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("11 Schuerfer: Sculpted industrial ore-mining catamaran with hazard dust-shields, flank trenches, twin ore silos, and stern engine shroud.")


def build_gassammler(ctx) -> None:
    """12 Gassammler (48u, 1T 3U): Flared ram-scoop diffuser bow + 3 manifolded pressure tanks + UNSC aft cabin."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 9.40, 15.0)

    for lod in LODS:
        sk.loft(ctx, lod, "HULL__MainBody", [
            {"z": -24.0, "hx": 10.6, "hy": 5.8, "cy": 3.40, "chamfer": 1.1},
            {"z": -16.5, "hx": 9.4, "hy": 6.12, "cy": 3.52, "chamfer": 1.1},
            {"z": -11.0, "hx": 6.6, "hy": 6.12, "cy": 3.52, "chamfer": 0.85},
            {"z": 16.5, "hx": 7.6, "hy": 6.12, "cy": 3.52, "chamfer": 0.95},
            {"z": 23.5, "hx": 6.4, "hy": 4.6, "cy": 2.40, "chamfer": 0.8},
        ], "gunmetal", hull)

        # Multi-ribbed ram-scoop diffuser intake mouth with glowing ion intake vanes!
        sk.box(ctx, lod, "HULL__ScoopIntakeRecess", (0.0, 3.4, -24.1), (16.8, 7.6, 0.6), "dark_steel", hull)
        if lod != "LOD2":
            sk.box(ctx, lod, "HULL__ScoopIonGrid", (0.0, 3.4, -24.3), (14.4, 5.4, 0.22), "utility", hull)
            for side in (-1, 1):
                sk.box(ctx, lod, f"HULL__ScoopLip_{side}", (side * 10.1, 3.4, -23.0), (0.85, 9.6, 3.6), "hazard", hull)
            for v in (-4.5, 0.0, 4.5):
                sk.box(ctx, lod, f"HULL__ScoopVane_{int(v)}", (v, 3.4, -24.35), (0.36, 6.2, 0.55), "dark_steel", hull)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__ScoopCollarDeck", (0.0, 0.0, -18.5), 14.0, 7.4, 9.50,
                          mat_a="warm_grey", mat_b="dark_steel", accent="utility")

        sk.k_pressure_tank(ctx, lod, hull, "TANK_L__Gas", (-7.6, 3.4, 1.5), 2.65, 22.0, mat="warm_grey")
        sk.k_pressure_tank(ctx, lod, hull, "TANK_R__Gas", (7.6, 3.4, 1.5), 2.65, 22.0, mat="warm_grey")
        sk.k_pressure_tank(ctx, lod, hull, "HULL__VentralTank", (0.0, -3.4, 1.5), 2.35, 22.0, mat="olive")

        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=7.4, tower_h=5.2, depth=7.2, accent="utility", style="unsc_citadel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 22.4, 11.8, 5.2, depth=3.8)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 4.2, 0.6, 23.2), 1.75, 6.4)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 7.6, 9.65,
                               sponson_mat="gunmetal", accent="warm_grey", stern_z=22.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("12 Gassammler: Flared vaned ram-scoop diffuser feeding 3 manifolded pressure tanks and UNSC aft command citadel.")


BUILDERS = {
    "vermessungsstern": build_vermessungsstern,
    "schuerfer": build_schuerfer,
    "gassammler": build_gassammler,
}
