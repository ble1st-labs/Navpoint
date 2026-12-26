"""Finished closed-hull Frigate ships (SW/Halo sculpted pass): 15 Dauerwache, 16 Tiefenjaeger, 17 Konvoischild."""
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


def build_dauerwache(ctx) -> None:
    """15 Dauerwache (58u, 2F 2T 3U): Halo UNSC Paris-style split-prow escort frigate."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 8.65, 9.0)

    for lod in LODS:
        # Signature Halo UNSC split upper/lower armored bow channel hull flush at Y=8.91 for T0/T1!
        sk.k_hull_unsc_tusk(ctx, lod, hull, 58.0, 8.8, 5.0, primary="gunmetal", trim="dark_steel",
                            accent="olive", bottom_y=-2.6, top_y=8.91)
        sk.k_side_trench(ctx, lod, hull, "HULL__AftTrench", -4.0, 16.0, 8.82, 3.2, 1.75, ribs=4)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}", side, 7.6, 16.0, 0.8, -4.0, 11.0, 5.5, 13.5, 1.4,
                            mat="dark_steel", dihedral_fin=True)
            sk.k_radiator_bank(ctx, lod, hull, f"HULL__Rad_{lbl}", (side * 8.6, 5.8, 4.0), 1.5, 1.8, 11.2, count=4)

        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftDeck", (0.0, 0.0, 20.5), 11.2, 10.5, 8.80,
                          mat_a="gunmetal", mat_b="warm_grey", accent="olive")
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=7.8, tower_h=6.4, depth=9.0, accent="olive", style="unsc_citadel")
        sk.k_fin(ctx, lod, hull, "TAIL__Dorsal", (0.0, 11.0, 23.0), 0.72, 4.4, 8.0, mat="dark_steel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 26.8, 13.8, 6.4, depth=4.4)

        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_L", (-4.8, 0.8, 27.5), 1.65, 6.8)
        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_R", (4.8, 0.8, 27.5), 1.65, 6.8)
        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_C", (0.0, -1.6, 28.0), 1.85, 7.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 8.8, 8.91,
                               sponson_mat="gunmetal", accent="warm_grey", stern_z=25.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("15 Dauerwache: Halo UNSC split-prow endurance frigate with dihedral escort wings, UNSC citadel, 3-engine stern shroud, and flush dorsal turrets.")


def build_tiefenjaeger(ctx) -> None:
    """16 Tiefenjaeger (56u, 2F 1T 2M 2U): Halo UNSC hunter-killer frigate with deep armored ventral sonar keel."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 8.65, -11.0)

    for lod in LODS:
        sk.k_hull_unsc_tusk(ctx, lod, hull, 56.0, 8.0, 4.8, primary="gunmetal", trim="dark_steel",
                            accent="warm_grey", bottom_y=-2.6, top_y=8.91)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -8.0, 15.0, 8.02, 3.2, 1.75, ribs=4)

        # SIGNATURE DEEP ARMORED VENTRAL KEEL FIN with glowing sonar array & armor ribs!
        sk.loft(ctx, lod, "HULL__VentralKeelFin", [
            {"z": -18.0, "hx": 0.55, "hy": 1.2, "cy": -3.0, "chamfer": 0.15},
            {"z": -8.0, "hx": 1.05, "hy": 3.2, "cy": -5.4, "chamfer": 0.24},
            {"z": 12.0, "hx": 0.98, "hy": 3.0, "cy": -5.2, "chamfer": 0.22},
            {"z": 22.0, "hx": 0.52, "hy": 1.4, "cy": -3.2, "chamfer": 0.15},
        ], "dark_steel", hull)
        if lod != "LOD2":
            sk.box(ctx, lod, "SENSOR__KeelSonarBar", (0.0, -8.3, 1.0), (1.15, 0.58, 16.5), "utility", hull)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftHuntDeck", (0.0, 0.0, 14.5), 11.4, 14.5, 8.80,
                          mat_a="gunmetal", mat_b="dark_steel", accent="utility")

        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=6.8, tower_h=5.2, depth=7.8, accent="dark_steel", style="observation")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 25.8, 12.2, 6.0, depth=4.2)

        sk.k_engine_box(ctx, lod, engines, "ENGINE_L", (-4.2, 0.8, 26.5), 3.0, 2.6, 5.8)
        sk.k_engine_box(ctx, lod, engines, "ENGINE_R", (4.2, 0.8, 26.5), 3.0, 2.6, 5.8)
        sk.k_engine_box(ctx, lod, engines, "ENGINE_C", (0.0, -1.8, 26.8), 3.4, 2.4, 6.0)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 8.0, 8.91,
                               sponson_mat="dark_steel", accent="gunmetal", stern_z=24.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("16 Tiefenjaeger: UNSC split-prow hunter-killer frigate with deep armored ventral sonar keel, flank trenches, and flush dorsal turret.")


def build_konvoischild(ctx) -> None:
    """17 Konvoischild (60u, 2T 2M 2U): Star Wars terraced dagger-wedge Aegis escort frigate."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 9.55, 10.5)

    for lod in LODS:
        # Star Wars terraced dagger-wedge hull flush at Y=9.81 for T0/T1 (+-5.7, 9.86, -4.8)!
        sk.k_hull_dagger_wedge(ctx, lod, hull, 60.0, 9.4, 5.4, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=6, dorsal_terrace=True, bottom_y=-2.8, top_y=9.81)

        sk.k_greeble_deck(ctx, lod, hull, "HULL__ForeDeckArmor", (0.0, 0.0, -16.5), 8.8, 10.5, 9.65,
                          mat_a="warm_grey", mat_b="dark_steel", accent="utility")
        sk.k_radiator_bank(ctx, lod, hull, "HULL__AftRad", (0.0, 9.85, 22.5), 8.4, 1.45, 6.4, count=4)
        sk.k_bridge_aegis(ctx, lod, bridge, base_y=0.0, width=8.6, tower_h=8.2, depth=9.6, accent="dark_steel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 27.6, 14.4, 6.8, depth=4.6)

        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_L", (-5.0, 0.8, 28.5), 1.75, 6.8)
        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_R", (5.0, 0.8, 28.5), 1.75, 6.8)
        sk.k_engine_cowled(ctx, lod, engines, "ENGINE_C", (0.0, -1.8, 29.0), 1.95, 7.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 9.4, 9.81,
                               sponson_mat="warm_grey", accent="gunmetal", stern_z=26.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("17 Konvoischild: Star Wars terraced dagger-wedge Aegis escort frigate with equatorial trench, octagonal radar pyramid, and 3-engine shroud.")


BUILDERS = {
    "dauerwache": build_dauerwache,
    "tiefenjaeger": build_tiefenjaeger,
    "konvoischild": build_konvoischild,
}
