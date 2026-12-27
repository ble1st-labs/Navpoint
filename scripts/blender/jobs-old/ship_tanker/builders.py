"""Finished closed-hull Tanker ships (SW/Halo sculpted pass): 23 Aussenpostentank, 24 Tanker."""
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


def build_aussenpostentank(ctx) -> None:
    """23 Aussenpostentank (64u, 2T 6U): Hammerhead-prow depot tanker with 6-barrel manifolded pressure cluster."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 11.80, -21.5)

    for lod in LODS:
        # Heavy Hammerhead-prow depot tanker spine flush at Y=12.07 for T0/T1 (+-6.6, 12.12, -5.12)!
        sk.k_hull_hammerhead(ctx, lod, hull, 64.0, 10.4, 6.0, primary="gunmetal", trim="dark_steel",
                             accent="olive", bottom_y=-3.4, top_y=12.07)

        for row, cz in enumerate((-10.5, 7.5)):
            for side in (-1, 1):
                lbl = "L" if side < 0 else "R"
                sk.k_pressure_tank(ctx, lod, hull, f"TANK_{lbl}__Depot_{row}", (side * 10.8, 4.4, cz), 3.1, 15.5, mat="warm_grey")
            sk.k_pressure_tank(ctx, lod, hull, f"HULL__VentralTank_{row}", (0.0, -4.2, cz), 3.2, 15.5, mat="olive")
            if lod != "LOD2":
                sk.box(ctx, lod, f"HULL__TransverseRib_{row}", (0.0, 4.2, cz), (22.6, 9.2, 1.9), "dark_steel", hull)

        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftManifoldDeck", (0.0, 0.0, 16.5), 14.0, 14.5, 11.95,
                          mat_a="gunmetal", mat_b="warm_grey", accent="hazard")
        sk.k_bridge_low(ctx, lod, bridge, base_y=0.0, width=9.8, height=4.5, depth=9.0, accent="hazard")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 29.2, 16.0, 7.2, depth=4.8)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 5.2, 0.4, 30.2), 2.25, 7.6)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 10.4, 12.07,
                               sponson_mat="gunmetal", accent="olive", stern_z=28.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("23 Aussenpostentank: Hammerhead-prow depot tanker with 6 manifolded pressure tanks, transverse ribs, forward bunker, and flush dorsal turrets.")


def build_tanker(ctx) -> None:
    """24 Tanker (58u, 2T 4U): Star Wars fast fleet replenishment tanker with twin long tubes & T-bar aft bridge."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 11.00, 16.5)

    for lod in LODS:
        # Wide dagger-wedge tanker hull flush at Y=11.26 for T0/T1 (+-6.0, 11.31, -4.64)!
        sk.k_hull_dagger_wedge(ctx, lod, hull, 58.0, 9.2, 5.4, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=5, dorsal_terrace=True, bottom_y=-3.2, top_y=11.26)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_pressure_tank(ctx, lod, hull, f"TANK_{lbl}__LongTube", (side * 9.5, 3.8, -3.5), 3.15, 29.0, mat="warm_grey")
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 4.8, 0.6, 27.5), 1.95, 7.2)
        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_C", (0.0, -1.8, 28.0), 2.05, 7.4)

        # Distinctive T-bar Star Wars aft fleet command tower overlooking the twin tank tubes!
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=8.2, tower_h=6.8, depth=8.6, accent="utility", style="dagger_tower")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 26.6, 14.2, 6.6, depth=4.4)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 9.2, 11.26,
                               sponson_mat="gunmetal", accent="warm_grey", stern_z=26.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("24 Tanker: Fast fleet replenishment tanker with dagger-wedge spine, 2 long manifolded tanks, T-bar command tower, and 3-engine shroud.")


BUILDERS = {
    "aussenpostentank": build_aussenpostentank,
    "tanker": build_tanker,
}
