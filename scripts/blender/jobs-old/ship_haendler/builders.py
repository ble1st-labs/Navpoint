"""Finished closed-hull Trader ships (SW/Halo sculpted pass): 07 Karawane, 08 Kontor, 09 Kurier."""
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


def build_karawane(ctx) -> None:
    """07 Karawane (60u, 2T 6U): Hammerhead-prow 3-section articulated bulk cargo freighter."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 11.45, 16.0)

    for lod in LODS:
        # Heavy Hammerhead-prow bulk carrier spine flush at Y=11.72 for T0/T1 (+-6.0, 11.77, -4.8)!
        sk.k_hull_hammerhead(ctx, lod, hull, 60.0, 9.6, 5.8, primary="gunmetal", trim="dark_steel",
                             accent="olive", bottom_y=-3.2, top_y=11.72)
        sk.box(ctx, lod, "HULL__KeelSpine", (0.0, -3.5, 0.0), (10.4, 1.2, 46.0), "dark_steel", hull)

        # 3 articulated bulk cargo sections along both flanks (6 sculpted ISO pods + spine gantries).
        for row, cz in enumerate((-13.5, -2.5, 8.5)):
            for side in (-1, 1):
                lbl = "L" if side < 0 else "R"
                mat = "olive" if row % 2 == 0 else "warm_grey"
                sk.k_cargo_pod(ctx, lod, hull, f"CARGO_{lbl}__Pod_{row}",
                               (side * 10.6, 4.2, cz), 3.8, 6.2, 8.8, mat=mat)
            if lod != "LOD2" and row != 1:
                sk.box(ctx, lod, f"HULL__SpineArch_{row}", (0.0, 11.65, cz), (16.8, 0.55, 1.8), "dark_steel", hull)
        sk.k_greeble_deck(ctx, lod, hull, "HULL__FwdSpineDeck", (0.0, 0.0, -16.5), 9.6, 9.2, 11.58, mat_a="warm_grey", mat_b="dark_steel")

        # Elevated aft cantilevered industrial command bridge + stern 4-engine hood!
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=9.4, tower_h=7.4, depth=9.2, accent="olive", style="hammer_command")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 27.2, 14.4, 8.2, depth=4.6)

        for side in (-1, 1):
            for tier, ey in enumerate((-2.0, 2.2)):
                lbl = "L" if side < 0 else "R"
                sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}_{tier}", (side * 4.4, ey, 28.2), 1.85, 6.8)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 9.6, 11.7,
                               sponson_mat="gunmetal", accent="olive", stern_z=26.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("07 Karawane: Hammerhead-prow 3-section bulk freighter with 6 framed ISO cargo pods, stern engine shroud, and cantilevered aft bridge.")


def build_kontor(ctx) -> None:
    """08 Kontor (44u, 1T 2U): Sculpted coastal general trader with flank trenches & UNSC aft bridge."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")
    bridge.location = (0.0, 8.15, 11.5)

    for lod in LODS:
        hull_secs = [
            {"z": -22.0, "hx": 2.8, "hy": 2.0, "cy": 1.2, "chamfer": 0.6},
            {"z": -15.5, "hx": 6.8, "hy": 5.0, "cy": 3.0, "chamfer": 0.9},
            {"z": -6.0, "hx": 7.2, "hy": 5.38, "cy": 2.98, "chamfer": 0.95},
            {"z": 15.0, "hx": 7.2, "hy": 5.38, "cy": 2.98, "chamfer": 0.95},
            {"z": 21.5, "hx": 5.6, "hy": 4.1, "cy": 2.2, "chamfer": 0.75},
        ]
        if lod == "LOD2":
            hull_secs = [hull_secs[0], hull_secs[2], hull_secs[-1]]
        sk.loft(ctx, lod, "HULL__MainBody", hull_secs, "gunmetal", hull)
        sk.box(ctx, lod, "HULL__KeelPlate", (0.0, -2.5, 0.0), (8.0, 0.9, 34.0), "dark_steel", hull)
        sk.k_side_trench(ctx, lod, hull, "HULL__FlankTrench", -13.0, 12.0, 7.22, 2.8, 1.55, ribs=4)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_cargo_pod(ctx, lod, hull, f"CARGO_{lbl}__FwdBay", (side * 3.4, 8.0, -10.5), 4.4, 2.2, 8.6, mat="olive")
        if lod != "LOD2":
            sk.box(ctx, lod, "HULL__BowBulwark", (0.0, 8.2, -16.2), (10.2, 1.4, 1.6), "warm_grey", hull)
            sk.box(ctx, lod, "HULL__BowTrim", (0.0, 8.2, -17.1), (8.0, 0.42, 0.24), "hazard", hull)

        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=7.2, tower_h=5.4, depth=7.0, accent="warm_grey", style="unsc_citadel")
        sk.k_engine_cluster_hood(ctx, lod, hull, "HULL", 20.2, 10.6, 4.8, depth=3.6)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 3.6, 0.2, 20.8), 1.65, 6.2)

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 7.2, 8.35,
                               sponson_mat="warm_grey", accent="olive", stern_z=19.5)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("08 Kontor: Sculpted coastal trader with recessed flank trenches, 2 forward deck ISO pods, UNSC aft bridge, and stern shroud.")


def build_kurier(ctx) -> None:
    """09 Kurier (28u, 1T 1U): Sleek Star Wars/Halo courier dart with winglets, cheek intakes & oversized nacelles."""
    hull, bridge, frames = _setup_ship(ctx)
    engines = ctx.empty("PROPULSION", "assembly")

    for lod in LODS:
        # Dagger-sharp split-cheek courier dart fuselage flush at Y=5.00 for T0 (0, 5.05, 0)!
        sk.k_hull_dagger_wedge(ctx, lod, hull, 28.0, 4.6, 2.7, primary="warm_grey", trim="dark_steel",
                               accent="gunmetal", trench_ribs=4, dorsal_terrace=False, bottom_y=-1.4, top_y=5.00)

        sk.k_canopy_cockpit(ctx, lod, bridge, (0.0, 4.45, -7.8), width=2.7, height=1.65, length=5.4)

        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_wing_swept(ctx, lod, hull, f"WING_{lbl}", side, 3.8, 8.8, 0.6, -2.5, 8.5, 4.5, 10.2, 0.78,
                            mat="gunmetal", dihedral_fin=True)
            sk.k_engine_cowled(ctx, lod, engines, f"ENGINE_{lbl}", (side * 3.8, 0.6, 12.0), 1.55, 7.6)

        sk.k_cargo_pod(ctx, lod, hull, "HULL__VaultPod", (0.0, -1.8, -1.0), 3.4, 1.5, 9.6, mat="olive")
        sk.k_fin(ctx, lod, hull, "TAIL__Top", (0.0, 6.2, 10.4), 0.45, 3.2, 5.4, mat="dark_steel")

        sk.k_hardpoint_cradles(ctx, lod, hull, ctx.job["hardpoints"], 4.6, 5.0,
                               sponson_mat="gunmetal", accent="olive", stern_z=11.0)
        for d in ctx.job["hardpoints"]:
            sk.k_socket_for(ctx, lod, d, frames[d["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.append("09 Kurier: Star Wars/Halo high-speed courier dart with equatorial flank trench, dihedral winglets, cheek-intake canopy, and twin oversized nacelles.")


BUILDERS = {
    "karawane": build_karawane,
    "kontor": build_kontor,
    "kurier": build_kurier,
}
