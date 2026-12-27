"""Finished closed-hull Heavy Salvage Cruiser (03 Bergungswerft) — Halo/SW sculpted pass.

Massive bifurcated armored catamaran-jaw salvage bow with stepped armor ribs
and inner guide rails, proud mid-forward observation citadel, recessed flank
trenches, sculpted aft salvage hold greebles, stepped olive/gunmetal aft
salvage-bunker sponsons exposing U0..U3, and armored stern engine shroud.
"""
from __future__ import annotations

import importlib.util
from pathlib import Path

import ship_kit as sk

_CATALOG_PATH = Path(__file__).resolve().with_name("catalog.py")
_CATALOG_SPEC = importlib.util.spec_from_file_location("ship_03_bergungswerft_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = sk.LODS
ASSET_ID = "ship.concept.03.bergungswerft"


def _build_hull(ctx, lod: str, g: dict, parent) -> None:
    # 1. Heavy closed mid-aft armored core hull (Z -18.5..+35.8),
    #    continuous dorsal deck flush at Y=9.90 so T0 at (0, 9.96, 0) needs zero hump!
    hull_sections = [
        {"z": -18.5, "hx": 9.2, "hy": 6.1, "cy": 3.50, "chamfer": 1.15},
        {"z": -6.0, "hx": 9.6, "hy": 6.45, "cy": 3.45, "chamfer": 1.20},
        {"z": 27.5, "hx": 9.5, "hy": 6.45, "cy": 3.45, "chamfer": 1.20},
        {"z": 32.5, "hx": 8.2, "hy": 5.5, "cy": 3.00, "chamfer": 1.05},
        {"z": 35.8, "hx": 6.6, "hy": 4.2, "cy": 2.10, "chamfer": 0.85},
    ]
    if lod == "LOD2":
        hull_sections = [hull_sections[0], hull_sections[2], hull_sections[-1]]
    sk.loft(ctx, lod, "HULL__MainBody", hull_sections, "gunmetal", parent)

    sk.loft(ctx, lod, "HULL__KeelArmor", [
        {"z": -28.0, "hx": 5.4, "hy": 0.9, "cy": -2.5, "chamfer": 0.40},
        {"z": 26.0, "hx": 6.8, "hy": 1.0, "cy": -3.0, "chamfer": 0.45},
        {"z": 33.5, "hx": 4.8, "hy": 0.8, "cy": -2.5, "chamfer": 0.35},
    ], "dark_steel", parent)

    # Recessed side flank trenches along the armored core!
    sk.k_side_trench(ctx, lod, parent, "HULL__FlankTrench", -14.0, 18.0, 9.62, 3.6, 1.95, ribs=5)

    # 2. SCULPTED BIFURCATED ARMORED SALVAGE BOW (K-BOW-C: Z -36.5..-14.0).
    for side in (-1, 1):
        lbl = "L" if side < 0 else "R"
        jaw_sections = [
            {"z": -36.5, "hx": 1.8, "hy": 2.8, "cx": side * 5.6, "cy": 2.0, "chamfer": 0.45},
            {"z": -31.5, "hx": 2.9, "hy": 4.4, "cx": side * 5.9, "cy": 2.6, "chamfer": 0.70},
            {"z": -27.5, "hx": 3.4, "hy": 5.2, "cx": side * 6.0, "cy": 3.0, "chamfer": 0.80},
            {"z": -14.0, "hx": 3.8, "hy": 5.8, "cx": side * 5.8, "cy": 3.2, "chamfer": 0.85},
        ]
        if lod == "LOD2":
            jaw_sections = [jaw_sections[0], jaw_sections[2], jaw_sections[-1]]
        sk.loft(ctx, lod, f"BOW_JAW_{lbl}__Hull", jaw_sections, "gunmetal", parent)
        sk.box(ctx, lod, f"BOW_JAW_{lbl}__InnerBumper",
               (side * 2.55, 2.8, -26.5), (0.65, 6.2, 15.0), "dark_steel", parent)
        if lod != "LOD2":
            sk.box(ctx, lod, f"BOW_JAW_{lbl}__HazardGuard",
                   (side * 2.20, 2.6, -32.0), (0.28, 4.2, 5.2), "hazard", parent)
            sk.box(ctx, lod, f"BOW_JAW_{lbl}__DeckCap",
                   (side * 5.9, 8.65, -22.2), (4.4, 0.42, 10.2), "olive", parent)
            sk.box(ctx, lod, f"BOW_JAW_{lbl}__OuterCheek",
                   (side * 9.55, 2.8, -21.5), (0.35, 4.8, 11.5), "dark_steel", parent)
        if lod == "LOD0":
            for r in range(3):
                rz = -26.5 + r * 4.0
                sk.box(ctx, lod, f"BOW_JAW_{lbl}__DeckRib_{r}", (side * 5.9, 8.92, rz), (4.2, 0.16, 0.55), "dark_steel", parent)

    sk.box(ctx, lod, "HULL__BowBulkhead", (0.0, 3.2, -19.2), (6.4, 9.6, 2.2), "dark_steel", parent)
    if lod != "LOD2":
        sk.box(ctx, lod, "HULL__TractorAperture", (0.0, 3.6, -20.4), (3.4, 3.0, 0.35), "utility", parent)

    # 3. Sculpted aft armored salvage hold deck greebles (seated flush Z 12..27).
    sk.k_greeble_deck(ctx, lod, parent, "HULL__SalvageHoldDeck", (0.0, 0.0, 19.5), 14.2, 15.2, 9.78,
                      mat_a="olive", mat_b="warm_grey", accent="hazard")

    # 4. Heavy stepped aft salvage-bunker sponsons cleanly exposing U0..U3 forward!
    for side in (-1, 1):
        lbl = "L" if side < 0 else "R"
        sponson_sections = [
            {"z": 21.75, "hx": 3.9, "hy": 3.4, "cx": side * 11.9, "cy": 1.8, "chamfer": 0.75},
            {"z": 29.50, "hx": 3.9, "hy": 3.4, "cx": side * 11.9, "cy": 1.8, "chamfer": 0.75},
            {"z": 34.50, "hx": 2.2, "hy": 2.5, "cx": side * 10.0, "cy": 1.5, "chamfer": 0.55},
        ]
        if lod == "LOD2":
            sponson_sections = [sponson_sections[0], sponson_sections[-1]]
        sk.loft(ctx, lod, f"SPONSON_{lbl}__SalvageBunker", sponson_sections, "olive", parent)
        sk.box(ctx, lod, f"SPONSON_{lbl}__UpperBayHood", (side * 12.2, 3.55, 21.30), (6.0, 3.25, 2.50), "olive", parent)
        sk.loft(ctx, lod, f"SPONSON_{lbl}__LowerStrake", [
            {"z": 5.0, "hx": 1.4, "hy": 1.1, "cx": side * 10.1, "cy": -0.60, "chamfer": 0.35},
            {"z": 22.0, "hx": 3.2, "hy": 1.3, "cx": side * 11.8, "cy": -0.50, "chamfer": 0.45},
        ], "olive", parent)
        if lod != "LOD2":
            sk.box(ctx, lod, f"SPONSON_{lbl}__ArmorCheek", (side * 15.82, 1.8, 25.8), (0.35, 3.8, 8.2), "gunmetal", parent)
        if lod == "LOD0":
            sk.box(ctx, lod, f"SPONSON_{lbl}__HazardStrip", (side * 16.02, 3.4, 25.8), (0.14, 0.45, 6.2), "hazard", parent)

    sk.k_engine_cluster_hood(ctx, lod, parent, "HULL", 34.4, 14.0, 6.2, depth=4.4)


def build_recovery_shipyard(ctx) -> None:
    catalog.validate_job_against_catalog(ctx.job)
    if ctx.asset_id != ASSET_ID:
        raise ValueError(f"Outside single-asset scope: {ctx.asset_id}")
    g = ctx.job["geometry"]
    sk.ensure_debug_materials(ctx)

    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0.0, 9.65, -12.8))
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
        sk.k_bridge_tower(ctx, lod, bridge, base_y=0.0, width=9.0, tower_h=7.0, depth=8.4, accent="dark_steel", style="observation")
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
        "03 Bergungswerft: Sculpted bifurcated armored catamaran salvage cruiser with jaw deck ribs, flank trenches, and aft hold greebles.",
        "Proud mid-forward observation citadel, sloped central T0 turret rise, and exposed stepped aft salvage-bunker sponsons (U0..U3).",
    ])


BUILDERS = {"recovery_shipyard": build_recovery_shipyard}
