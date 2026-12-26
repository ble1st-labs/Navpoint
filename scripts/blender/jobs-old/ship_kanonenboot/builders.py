"""Finished closed-hull Gunboat ships (SW/Halo sculpted pass): 21 Glaskanne, 22 Salve."""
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


def build_glaskanne(ctx) -> None:
    """21 Glaskanne (34u, 4F 1T 2M): Halo/SW twin-prong heavy MAC-fork gunboat with huge flank radiators."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")

    for lod in LODS:
        # Flush main hull top at Y=5.68 for T0 (0, 5.73, 0)!
        sk.loft(ctx, lod, "HULL__MainBody", [
            {"z": -9.5, "hx": 4.8, "hy": 3.4, "cy": 2.0, "chamfer": 0.60},
            {"z": -3.5, "hx": 6.0, "hy": 3.74, "cy": 1.94, "chamfer": 0.65},
            {"z": 10.5, "hx": 6.4, "hy": 3.74, "cy": 1.94, "chamfer": 0.70},
            {"z": 16.5, "hx": 5.0, "hy": 3.0, "cy": 1.4, "chamfer": 0.55},
        ], "gunmetal", hull)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__CapacitorDeck", (0.0, 0.0, 9.2), 7.8, 8.8, 5.56,
                          mat_a="dark_steel", mat_b="warm_grey", accent="hazard")

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.loft(ctx, lod, f"BOW_JAW_{lbl}__WeaponFork", [
                {"z": -17.0, "hx": 1.1, "hy": 1.3, "cx": side * 4.5, "cy": 0.2, "chamfer": 0.25},
                {"z": -12.0, "hx": 2.1, "hy": 2.4, "cx": side * 4.6, "cy": 0.8, "chamfer": 0.40},
                {"z": -7.5, "hx": 2.4, "hy": 3.1, "cx": side * 4.8, "cy": 1.6, "chamfer": 0.45},
            ], "warm_grey", hull)
            if lod != "LOD2":
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__FieldRail", (side * 2.55, 0.6, -12.2), (0.30, 0.92, 7.2), "utility", hull)
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__ForkSpine", (side * 4.6, 3.15, -11.5), (1.2, 0.35, 6.8), "dark_steel", hull)
            sk.k_radiator_bank(ctx, lod, hull, f"HULL__BigRad_{lbl}", (side * 6.8, 4.4, 8.0), 2.5, 2.3, 10.8, count=5)
            sk.k_engine_box(ctx, lod, engines, f"ENGINE_{lbl}", (side * 2.8, 0.4, 16.2), 2.8, 2.2, 4.4)

        sk.k_canopy_cockpit(ctx, lod, bridge, (0.0, 4.95, -6.4), width=2.8, height=1.65, length=5.4)
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 15.6, 8.8, 3.6, depth=3.0)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 6.4, 5.68,
                               sponson_mat="dark_steel", accent="hazard", stern_z=15.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("21 Glaskanne: Sculpted twin-prong heavy energy gunboat with inner field rails, oversized 5-fin radiators, and flush dorsal turret.")


def build_salve(ctx) -> None:
    """22 Salve (32u, 1T 6M): Star Wars terraced arrowhead salvo missile battery."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 4.65, -8.5)

    for lod in LODS:
        sk.k_hull_dagger_wedge(ctx, lod, hull, 32.0, 6.4, 3.0, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=4, dorsal_terrace=True, bottom_y=-1.6, top_y=4.86)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftAmmoDeck", (0.0, 0.0, 9.5), 8.2, 7.6, 4.74,
                          mat_a="dark_steel", mat_b="warm_grey", accent="hazard")

        sk.k_bridge_low(ctx, lod, bridge, base_y=0.0, width=5.0, height=2.5, depth=5.8, accent="hazard")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 15.0, 8.8, 3.4, depth=2.8)
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}", side, 5.8, 12.6, 0.2, -4.0, 11.5, 4.5, 13.5, 1.15,
                            mat="dark_steel", dihedral_fin=True)
            sk.k_engine_box(ctx, lod, engines, f"ENGINE_{lbl}", (side * 2.8, 0.3, 15.6), 2.8, 2.0, 4.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 6.4, 4.86,
                               sponson_mat="warm_grey", accent="hazard", stern_z=14.8)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("22 Salve: Terraced arrowhead salvo missile gunboat with 3x2 shoulder missile pods, dihedral blast wings, and low armored bunker.")


BUILDERS = {
    "glaskanne": build_glaskanne,
    "salve": build_salve,
}
