"""Finished closed-hull industrial Fleet Shipyard (01 Werft) — Halo/SW sculpted pass.

Sleek tapered fleet shipyard cruiser with recessed side hull trenches,
layered armored forward deck greebles, UNSC-inspired aft elevated command
citadel with dorsal comms fin, stepped forward-facing U0..U3 aft sponsons,
and stern armored engine hood. Zero scaffolding or under-construction look.
"""
from __future__ import annotations

import importlib.util
from pathlib import Path

import components
import ship_kit as sk

_CATALOG_PATH = Path(__file__).resolve().with_name("catalog.py")
_CATALOG_SPEC = importlib.util.spec_from_file_location("ship_bauschiff_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = sk.LODS
ASSET_ID = "ship.concept.01.werft"


def _build_hull(ctx, lod: str, g: dict, parent) -> None:
    # 1. Sculpted multi-plane tapered fleet shipyard cruiser hull (78u: Z -39..+39),
    #    continuous dorsal deck flush at Y=9.90 so T0 at (0, 9.96, 0) needs zero hump!
    hull_sections = [
        {"z": -39.0, "hx": 2.4, "hy": 2.0, "cy": 1.2, "chamfer": 0.55},
        {"z": -31.5, "hx": 6.8, "hy": 5.0, "cy": 2.8, "chamfer": 1.00},
        {"z": -23.0, "hx": 8.6, "hy": 6.35, "cy": 3.50, "chamfer": 1.15},
        {"z": -12.0, "hx": 9.0, "hy": 6.45, "cy": 3.45, "chamfer": 1.20},
        {"z": 18.0, "hx": 9.0, "hy": 6.45, "cy": 3.45, "chamfer": 1.20},
        {"z": 33.0, "hx": 8.2, "hy": 5.80, "cy": 3.10, "chamfer": 1.10},
        {"z": 38.5, "hx": 6.4, "hy": 4.20, "cy": 2.00, "chamfer": 0.85},
    ]
    if lod == "LOD2":
        hull_sections = [hull_sections[0], hull_sections[2], hull_sections[4], hull_sections[-1]]
    sk.loft(ctx, lod, "HULL__MainBody", hull_sections, "gunmetal", parent)

    # Armored lower keel strake + ventral spine blocks.
    sk.loft(ctx, lod, "HULL__KeelArmor", [
        {"z": -31.0, "hx": 4.6, "hy": 0.9, "cy": -2.6, "chamfer": 0.40},
        {"z": 28.0, "hx": 6.2, "hy": 1.0, "cy": -3.0, "chamfer": 0.45},
        {"z": 35.5, "hx": 4.6, "hy": 0.8, "cy": -2.5, "chamfer": 0.35},
    ], "dark_steel", parent)

    # Sculpted Star Wars/Halo recessed side flank trenches + ribs along the hull!
    sk.k_side_trench(ctx, lod, parent, "HULL__FlankTrench", -22.0, 20.0, 9.02, 3.6, 1.95, ribs=6)

    # Layered armored forward working deck with conduits, hatches & cross-ribs (seated flush Z -23..-9).
    sk.k_greeble_deck(ctx, lod, parent, "HULL__ForwardDeck", (0.0, 0.0, -16.2), 12.6, 13.4, 9.78,
                      mat_a="olive", mat_b="warm_grey", accent="hazard")
    if lod != "LOD2":
        sk.k_radiator_bank(ctx, lod, parent, "HULL__AftDeckRad", (0.0, 9.95, 29.5), 7.6, 1.25, 6.4, count=4)
        for side in (-1, 1):
            sk.box(ctx, lod, f"HULL__BowCheekPlate_{side}", (side * 7.6, 3.2, -27.5), (0.65, 3.0, 7.6), "dark_steel", parent)

    # 2. Stepped aft utility sponsons cleanly exposing forward-facing U0..U3 toward -Z!
    for side in (-1, 1):
        lbl = "L" if side < 0 else "R"
        sponson_sections = [
            {"z": 23.55, "hx": 3.5, "hy": 3.1, "cx": side * 11.4, "cy": 1.8, "chamfer": 0.65},
            {"z": 31.50, "hx": 3.5, "hy": 3.1, "cx": side * 11.4, "cy": 1.8, "chamfer": 0.65},
            {"z": 36.20, "hx": 2.0, "hy": 2.3, "cx": side * 9.8, "cy": 1.5, "chamfer": 0.50},
        ]
        if lod == "LOD2":
            sponson_sections = [sponson_sections[0], sponson_sections[-1]]
        sk.loft(ctx, lod, f"SPONSON_{lbl}__Body", sponson_sections, "gunmetal", parent)
        sk.box(ctx, lod, f"SPONSON_{lbl}__UpperBayHood", (side * 11.8, 3.35, 23.10), (5.6, 2.85, 2.50), "gunmetal", parent)
        sk.loft(ctx, lod, f"SPONSON_{lbl}__LowerStrake", [
            {"z": 6.0, "hx": 1.2, "hy": 1.1, "cx": side * 9.4, "cy": -0.6, "chamfer": 0.35},
            {"z": 23.8, "hx": 2.8, "hy": 1.2, "cx": side * 11.1, "cy": -0.5, "chamfer": 0.40},
        ], "gunmetal", parent)
        if lod != "LOD2":
            sk.box(ctx, lod, f"SPONSON_{lbl}__ArmorCap", (side * 11.5, 4.95, 27.6), (4.8, 0.38, 11.4), "olive", parent)
            sk.box(ctx, lod, f"SPONSON_{lbl}__SidePlate", (side * 14.92, 1.8, 28.0), (0.28, 3.4, 8.6), "dark_steel", parent)
        if lod == "LOD0":
            sk.box(ctx, lod, f"SPONSON_{lbl}__HazardStrip", (side * 15.08, 2.6, 28.0), (0.14, 0.42, 7.2), "hazard", parent)

    # 3. Sculpted swept armored dorsal stabilizer fin + stern engine shroud hood.
    sk.loft(ctx, lod, "TAIL__ArmoredFin", [
        {"z": 26.5, "hx": 0.45, "hy": 0.65, "cy": 10.1, "chamfer": 0.14},
        {"z": 31.5, "hx": 0.52, "hy": 2.40, "cy": 11.8, "chamfer": 0.16},
        {"z": 36.2, "hx": 0.34, "hy": 2.70, "cy": 12.2, "chamfer": 0.12},
        {"z": 37.5, "hx": 0.24, "hy": 1.45, "cy": 11.2, "chamfer": 0.08},
    ], "dark_steel", parent)
    sk.k_engine_cluster_hood(ctx, lod, parent, "HULL", 37.2, 13.6, 6.2, depth=4.4)


def build_ship(ctx) -> None:
    catalog.validate_job_against_catalog(ctx.job)
    if ctx.asset_id != ASSET_ID:
        raise ValueError(f"Outside single-asset scope: {ctx.asset_id}")
    g = ctx.job["geometry"]
    sk.ensure_debug_materials(ctx)

    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0.0, 9.65, 19.5))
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
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=8.8, tower_h=7.0, depth=9.8, accent="olive", style="unsc_citadel")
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
        "01 Werft: Halo/SW sculpted closed-hull fleet shipyard cruiser with recessed flank trenches, deck greebles, and stern engine hood.",
        "UNSC-inspired aft elevated armored command citadel with dorsal comms fin, panoramic viewport, and cheek buttresses.",
        "Exposed stepped aft utility sponsons (U0..U3) and sloped central turret deck (T0).",
    ])


BUILDERS = {"shipyard_ship": build_ship}
