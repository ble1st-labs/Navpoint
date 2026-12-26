"""Finished closed-hull Destroyer ships (SW/Halo sculpted pass): 27 Luftschild, 28 Sturmgeleit."""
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


def build_luftschild(ctx) -> None:
    """27 Luftschild (72u, 2F 2T 4M 2U): Star Wars terraced dagger-wedge Aegis air-defense destroyer."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 10.55, 12.5)

    for lod in LODS:
        # Iconic Star Wars terraced dagger-wedge hull flush at Y=10.83 for T0/T1 (+-6.6, 10.88, -5.76)!
        sk.k_hull_dagger_wedge(ctx, lod, hull, 72.0, 10.8, 6.0, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=8, dorsal_terrace=True, bottom_y=-3.0, top_y=10.83)

        sk.k_greeble_deck(ctx, lod, hull, "HULL__ForeVlsDeck", (0.0, 0.0, -18.5), 9.6, 13.0, 10.68,
                          mat_a="warm_grey", mat_b="dark_steel", accent="utility")
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_radiator_bank(ctx, lod, hull, f"HULL__Rad_{lbl}", (side * 10.4, 6.4, 12.0), 1.7, 2.0, 12.6, count=5)

        sk.k_bridge_aegis(ctx, lod, bridge, base_y=0.0, width=10.2, tower_h=9.6, depth=11.5, accent="dark_steel")
        sk.k_fin(ctx, lod, hull, "TAIL__AftFin", (0.0, 12.2, 29.0), 0.78, 4.8, 8.8, mat="dark_steel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 33.4, 16.4, 7.6, depth=5.0)

        sk.k_engine_box(ctx, lod, engines, "ENGINE_L", (-5.6, 0.8, 34.5), 4.2, 3.4, 7.2)
        sk.k_engine_box(ctx, lod, engines, "ENGINE_R", (5.6, 0.8, 34.5), 4.2, 3.4, 7.2)
        sk.k_engine_box(ctx, lod, engines, "ENGINE_C", (0.0, -2.0, 35.0), 4.8, 3.0, 7.6)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 10.8, 10.83,
                               sponson_mat="warm_grey", accent="dark_steel", stern_z=31.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("27 Luftschild: Star Wars terraced dagger-wedge Aegis destroyer with equatorial trench, VLS foredeck, AESA radar pyramid, and flush dorsal turrets.")


def build_sturmgeleit(ctx) -> None:
    """28 Sturmgeleit (70u, 4F 2T 2M 2U): Halo UNSC split-prow + Imperial T-tower heavy assault destroyer."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 10.55, 14.0)

    for lod in LODS:
        # Aggressive Halo UNSC split-prow assault hull flush at Y=10.83 for T0/T1 (+-6.3, 10.88, -5.6)!
        sk.k_hull_unsc_tusk(ctx, lod, hull, 70.0, 10.5, 6.0, primary="gunmetal", trim="dark_steel",
                            accent="olive", bottom_y=-3.0, top_y=10.83)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -10.0, 20.0, 10.52, 4.0, 2.0, ribs=6)

        # Heavy sloped forward assault glacis armor plate integrated cleanly into upper prow!
        sk.loft(ctx, lod, "HULL__AssaultGlacis", [
            {"z": -31.0, "hx": 4.6, "hy": 0.9, "cy": 7.6, "chamfer": 0.4},
            {"z": -19.0, "hx": 8.2, "hy": 1.2, "cy": 9.5, "chamfer": 0.6},
            {"z": -10.5, "hx": 8.6, "hy": 1.1, "cy": 9.7, "chamfer": 0.6},
        ], "dark_steel", hull)
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}", side, 9.5, 17.2, 0.8, -10.0, 12.0, 4.0, 15.0, 1.85,
                            mat="dark_steel", dihedral_fin=True)
            sk.k_radiator_bank(ctx, lod, hull, f"HULL__Rad_{lbl}", (side * 9.8, 7.4, 22.0), 1.65, 1.8, 9.8, count=4)

        # ICONIC STAR WARS T-BAR COMMAND TOWER WITH TWIN GEODESIC SENSOR DOMES!
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=10.2, tower_h=8.0, depth=10.2, accent="hazard", style="dagger_tower")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 32.4, 16.0, 7.4, depth=4.8)

        sk.k_engine_box(ctx, lod, engines, "ENGINE_L", (-5.4, 0.8, 33.5), 4.2, 3.4, 7.2)
        sk.k_engine_box(ctx, lod, engines, "ENGINE_R", (5.4, 0.8, 33.5), 4.2, 3.4, 7.2)
        sk.k_engine_box(ctx, lod, engines, "ENGINE_C", (0.0, -2.0, 34.0), 4.8, 3.0, 7.6)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 10.5, 10.83,
                               sponson_mat="dark_steel", accent="gunmetal", stern_z=30.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("28 Sturmgeleit: Halo UNSC split-prow heavy assault destroyer crowned by an Imperial-style T-bar command tower with twin sensor domes.")


BUILDERS = {
    "luftschild": build_luftschild,
    "sturmgeleit": build_sturmgeleit,
}
