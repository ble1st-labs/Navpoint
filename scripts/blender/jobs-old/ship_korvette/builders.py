"""Finished closed-hull Corvette ships (SW/Halo sculpted pass): 18 Kuestenschwarm, 19 Kuestenspeer, 20 Tarnessel."""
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


def build_kuestenschwarm(ctx) -> None:
    """18 Kuestenschwarm (38u, 1T 4M 1U): Terraced dagger-wedge fast-attack missile corvette."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 5.65, -9.0)

    for lod in LODS:
        sk.k_hull_dagger_wedge(ctx, lod, hull, 38.0, 6.2, 3.4, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=4, dorsal_terrace=True, bottom_y=-1.8, top_y=5.91)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__AftMissileDeck", (0.0, 0.0, 10.5), 7.8, 9.2, 5.78,
                          mat_a="gunmetal", mat_b="dark_steel", accent="hazard")

        sk.k_bridge_low(ctx, lod, bridge, base_y=0.0, width=5.6, height=2.9, depth=6.4, accent="hazard")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 17.4, 9.4, 4.2, depth=3.4)
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_fin(ctx, lod, hull, f"TAIL__Fin_{lbl}", (side * 4.4, 6.2, 15.2), 0.44, 3.0, 5.2, mat="dark_steel", roll=side * -0.32)
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 3.0, 0.4, 18.2), 1.45, 5.4)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 6.2, 5.91,
                               sponson_mat="warm_grey", accent="dark_steel", stern_z=16.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("18 Kuestenschwarm: Terraced dagger-wedge fast-attack missile corvette with equatorial trench, 2x2 flank missile bays, and flush dorsal turret.")


def build_kuestenspeer(ctx) -> None:
    """19 Kuestenspeer (36u, 2F 1T 1U): Star Wars/Halo narrow spear corvette with canards, winglets & 2-seat canopy."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")

    for lod in LODS:
        sk.k_hull_dagger_wedge(ctx, lod, hull, 36.0, 5.4, 3.3, primary="gunmetal", trim="dark_steel",
                               accent="warm_grey", trench_ribs=4, dorsal_terrace=False, bottom_y=-1.8, top_y=5.91)

        sk.k_canopy_cockpit(ctx, lod, bridge, (0.0, 5.25, -9.2), width=3.0, height=1.8, length=7.4)
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}__Canard", side, 3.0, 7.6, 0.8, -11.0, -7.2, -7.5, -5.8, 0.58,
                            mat="warm_grey", accent_tip=False)
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}__Main", side, 4.8, 12.6, 0.6, 1.0, 12.0, 9.0, 14.2, 0.88,
                            mat="gunmetal", dihedral_fin=True)
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 2.8, 0.4, 17.2), 1.45, 5.8)

        sk.k_fin(ctx, lod, hull, "TAIL__Top", (0.0, 7.2, 14.5), 0.45, 3.4, 5.8, mat="dark_steel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 16.4, 8.4, 3.8, depth=3.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 5.4, 5.91,
                               sponson_mat="warm_grey", accent="dark_steel", stern_z=15.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("19 Kuestenspeer: Razor-narrow spear corvette with equatorial trenches, 2-seat canopy, forward canards, and flush dorsal turret.")


def build_tarnessel(ctx) -> None:
    """20 Tarnessel (37u, 1F 1T 2U): Halo/SW faceted stealth flying-wing delta with recessed intakes & sawtooth trim."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 4.85, -8.2)

    for lod in LODS:
        # Ultra-clean faceted stealth chine body flush at Y=5.06 for T0 (0, 5.11, 0)!
        hull_secs = [
            {"z": -18.5, "hx": 1.0, "hy": 0.75, "cy": 0.2, "chamfer": 0.20},
            {"z": -8.0, "hx": 5.8, "hy": 3.00, "cy": 1.75, "chamfer": 0.55},
            {"z": 10.5, "hx": 6.4, "hy": 3.33, "cy": 1.73, "chamfer": 0.60},
            {"z": 18.0, "hx": 5.0, "hy": 2.40, "cy": 1.20, "chamfer": 0.45},
        ]
        if lod == "LOD2":
            hull_secs = [hull_secs[0], hull_secs[2], hull_secs[-1]]
        sk.loft(ctx, lod, "HULL__MainBody", hull_secs, "dark_steel", hull)

        # Flush armored stealth upper deck spine (zero raised turret hump!).
        sk.loft(ctx, lod, "HULL__StealthSpine", [
            {"z": -14.5, "hx": 1.8, "hy": 0.55, "cy": 3.6, "chamfer": 0.2},
            {"z": -6.0, "hx": 4.4, "hy": 0.65, "cy": 4.41, "chamfer": 0.3},
            {"z": 12.5, "hx": 4.4, "hy": 0.65, "cy": 4.41, "chamfer": 0.3},
            {"z": 17.2, "hx": 3.2, "hy": 0.50, "cy": 3.60, "chamfer": 0.2},
        ], "gunmetal", hull)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}", side, 4.6, 14.2, 0.2, -8.5, 11.5, 6.5, 13.5, 0.98,
                            mat="dark_steel", accent_tip=False)
            if lod != "LOD2":
                sk.box(ctx, lod, f"HULL__StealthIntake_{lbl}", (side * 4.6, 3.0, -5.0), (1.4, 0.95, 5.2), "gunmetal", hull)
            sk.k_engine_box(ctx, lod, engines, f"ENGINE_{lbl}", (side * 2.8, 0.3, 17.5), 3.0, 1.5, 4.4)

        sk.k_bridge_low(ctx, lod, bridge, base_y=0.0, width=4.8, height=2.2, depth=6.2, accent="gunmetal")

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 6.4, 5.06,
                               sponson_mat="dark_steel", accent="gunmetal", stern_z=16.8)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("20 Tarnessel: Faceted low-observable stealth flying-wing delta with recessed dorsal intakes, chine armor, and zero vertical fins.")


BUILDERS = {
    "kuestenschwarm": build_kuestenschwarm,
    "kuestenspeer": build_kuestenspeer,
    "tarnessel": build_tarnessel,
}
