"""Finished closed-hull Fleet Repair Tender (02 Reparaturwerft) — Halo/SW sculpted pass.

Broad-shouldered Hammerhead-prow repair cruiser with recessed side trenches,
proud cantilevered forward command bridge, sloped twin-turret deck (T0/T1),
layered aft service deck greebles, stepped warm-grey workshop sponsons (U0..U2),
canted twin stabilizers, and stern engine shroud.
"""
from __future__ import annotations

import importlib.util
from pathlib import Path

from mathutils import Matrix

import ship_kit as sk

_CATALOG_PATH = Path(__file__).resolve().with_name("catalog.py")
_CATALOG_SPEC = importlib.util.spec_from_file_location("ship_02_reparaturwerft_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = sk.LODS
ASSET_ID = "ship.concept.02.reparaturwerft"


def _build_hull(ctx, lod: str, g: dict, parent) -> None:
    # 1. Broad, sculpted Hammerhead-inspired repair tender hull (72u: Z -36..+36),
    #    continuous dorsal deck flush at Y=9.08 so T0/T1 at (+-5.1, 9.13, -5.76) sit directly in the hull!
    sk.k_hull_hammerhead(ctx, lod, parent, 72.0, 9.5, 5.0, primary="gunmetal", trim="dark_steel",
                         accent="warm_grey", bottom_y=-2.8, top_y=9.08)

    # Recessed flank trenches + structural ribs along both midship hull walls!
    sk.k_side_trench(ctx, lod, parent, "HULL__FlankTrench", -18.0, 18.0, 9.45, 3.2, 1.85, ribs=5)

    # Sculpted aft armored service deck plating with hatches, conduits & ribs.
    sk.k_greeble_deck(ctx, lod, parent, "HULL__AftDeck", (0.0, 0.0, 17.5), 14.2, 22.0, 8.95,
                      mat_a="olive", mat_b="warm_grey", accent="hazard")
    if lod != "LOD2":
        sk.k_radiator_bank(ctx, lod, parent, "HULL__MidRad", (0.0, 9.15, 4.5), 10.4, 1.2, 5.0, count=3)

    # 2. Muscular stepped aft workshop sponsons exposing U0..U2 cleanly forward!
    for side in (-1, 1):
        lbl = "L" if side < 0 else "R"
        sponson_sections = [
            {"z": 21.75, "hx": 3.2, "hy": 3.1, "cx": side * 11.1, "cy": 1.7, "chamfer": 0.65},
            {"z": 29.00, "hx": 3.2, "hy": 3.1, "cx": side * 11.1, "cy": 1.7, "chamfer": 0.65},
            {"z": 34.00, "hx": 1.8, "hy": 2.3, "cx": side * 9.8, "cy": 1.4, "chamfer": 0.50},
        ]
        if lod == "LOD2":
            sponson_sections = [sponson_sections[0], sponson_sections[-1]]
        sk.loft(ctx, lod, f"SPONSON_{lbl}__WorkshopBody", sponson_sections, "warm_grey", parent)
        sk.box(ctx, lod, f"SPONSON_{lbl}__UpperBayHood", (side * 11.3, 3.28, 21.20), (5.2, 2.90, 2.30), "warm_grey", parent)
        sk.loft(ctx, lod, f"SPONSON_{lbl}__ForwardLowerFlank", [
            {"z": -8.0, "hx": 1.3, "hy": 1.1, "cx": side * 9.7, "cy": -0.65, "chamfer": 0.35},
            {"z": 22.0, "hx": 2.8, "hy": 1.2, "cx": side * 10.9, "cy": -0.55, "chamfer": 0.40},
        ], "warm_grey", parent)
        if lod != "LOD2":
            sk.box(ctx, lod, f"SPONSON_{lbl}__SideArmor", (side * 14.32, 1.7, 26.2), (0.35, 3.6, 8.8), "gunmetal", parent)
        if lod == "LOD0":
            sk.box(ctx, lod, f"SPONSON_{lbl}__HazardAccent", (side * 14.52, 3.1, 26.2), (0.14, 0.42, 6.4), "hazard", parent)

        # Twin canted low stern stabilizer fins with cap trim.
        sk.k_fin(ctx, lod, parent, f"TAIL__CantedFin_{lbl}", (side * 6.8, 10.1, 30.0), 0.55, 3.8, 7.2,
                 mat="dark_steel", roll=side * -0.32)

    sk.k_engine_cluster_hood(ctx, lod, parent, "HULL", 34.4, 13.0, 5.8, depth=4.2)


def build_ship(ctx) -> None:
    catalog.validate_job_against_catalog(ctx.job)
    if ctx.asset_id != ASSET_ID:
        raise ValueError(f"Outside single-asset scope: {ctx.asset_id}")
    g = ctx.job["geometry"]
    sk.ensure_debug_materials(ctx)

    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0.0, 8.85, -19.2))
    engines = {
        side: ctx.empty(f"ENGINE_{'L' if side < 0 else 'R'}", "assembly")
        for side in (-1, 1)
    }

    definitions = ctx.job["hardpoints"]
    frames = {}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = frame
        sk.k_debug_hardpoint(ctx, definition, frame)

    for lod in LODS:
        _build_hull(ctx, lod, g, hull)
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=8.2, tower_h=6.2, depth=8.8, accent="gunmetal", style="hammer_command")
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sk.k_engine_cowled(
                ctx, lod, engines[side], f"ENGINE_{lbl}",
                (side * g["body_width"] * 0.30, -0.4, g["length"] * 0.5 - g["engine_length"] * 0.28),
                g["engine_radius"] * 1.18, g["engine_length"] * 0.85,
            )
        for definition in definitions:
            sk.k_socket_for(ctx, lod, definition, frames[definition["id"]])

    sk.k_coarse_collision(ctx)
    ctx.design_features.extend([
        "02 Reparaturwerft: Hammerhead-prow armored fleet repair tender with flank trenches, deck greebles, and stern engine hood.",
        "Cantilevered forward command bridge, sloped twin-turret deck (T0/T1), stepped aft workshop sponsons (U0..U2), and canted twin fins.",
    ])


BUILDERS = {"repair_shipyard_ship": build_ship}
