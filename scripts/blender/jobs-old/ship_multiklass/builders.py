"""Finished closed-hull Multirole ships (SW/Halo sculpted pass): 13 Wechselwerk, 14 Allrounder."""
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


def build_wechselwerk(ctx) -> None:
    """13 Wechselwerk (40u, 4E): UNSC split-prow twin-boom modular combat frame with 4 universal K-HP-E sockets."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 3.6, -4.0)

    for lod in LODS:
        # Halo UNSC split-prow combat fuselage core (40u: Z -20..+20)!
        sk.k_hull_unsc_tusk(ctx, lod, hull, 40.0, 6.6, 3.8, primary="gunmetal", trim="dark_steel", accent="warm_grey")

        sk.k_bridge_low(ctx, lod, bridge, base_y=0.0, width=6.4, height=3.4, depth=8.2, accent="hazard")
        sk.k_radiator_bank(ctx, lod, hull, "HULL__DorsalRad", (0.0, 4.15, 8.8), 6.6, 1.35, 8.6, count=5)
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 18.5, 10.0, 4.4, depth=3.6)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_box(ctx, lod, engines, f"ENGINE_{lbl}", (side * 3.2, 0.3, 19.0), 3.4, 2.8, 5.6)
            sk.k_fin(ctx, lod, hull, f"TAIL__Fin_{lbl}", (side * 5.2, 4.5, 15.8), 0.45, 3.0, 5.4, mat="dark_steel", roll=side * -0.25)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 6.6, 4.0,
                               sponson_mat="warm_grey", accent="dark_steel", stern_z=18.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("13 Wechselwerk: Halo UNSC split-prow twin-boom modular combat frame with 4 universal K-HP-E sockets and armored outriggers.")


def build_allrounder(ctx) -> None:
    """14 Allrounder (44u, 1F 1T 3U): Hammerhead-prow modular wedge with 3 color-coded quick-swap cassette pods."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 8.15, -11.0)

    for lod in LODS:
        # Heavy Hammerhead-prow modular utility cruiser flush at Y=8.36 for T0 (0, 8.41, 0)!
        sk.k_hull_hammerhead(ctx, lod, hull, 44.0, 7.8, 4.6, primary="gunmetal", trim="dark_steel",
                             accent="olive", bottom_y=-2.6, top_y=8.36)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -12.0, 12.0, 7.82, 3.0, 1.5, ribs=4)

        sk.k_cargo_pod(ctx, lod, hull, "CARGO_L__SwapModule", (-8.1, 2.8, -2.5), 2.8, 4.2, 11.5, mat="olive")
        sk.k_cargo_pod(ctx, lod, hull, "CARGO_R__SwapModule", (8.1, 2.8, -2.5), 2.8, 4.2, 11.5, mat="warm_grey")
        sk.k_cargo_pod(ctx, lod, hull, "HULL__AftSwapBay", (0.0, 8.75, 11.5), 7.6, 1.8, 9.5, mat="olive")

        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=7.0, tower_h=5.0, depth=7.0, accent="olive", style="unsc_citadel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 20.2, 11.2, 5.0, depth=3.6)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 3.8, 0.4, 21.0), 1.65, 6.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 7.8, 8.36,
                               sponson_mat="warm_grey", accent="gunmetal", stern_z=20.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("14 Allrounder: Hammerhead-prow modular cruiser with 3 quick-swap cassette pods, UNSC forward citadel, and stern engine hood.")


BUILDERS = {
    "wechselwerk": build_wechselwerk,
    "allrounder": build_allrounder,
}
