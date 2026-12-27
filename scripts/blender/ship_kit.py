"""Shared mobile-first closed-hull ship kit (Star Wars & Halo architectural language).

All geometry is authored in +Y up / -Z forward / +X right with shared NP_*
materials, zero bevel-modifier triangle explosion, no exposed scaffolding,
rich sculpted hull forms, 7 distinct bridge styles, recessed side trenches,
armored engine shrouds, deck greebles, and clean LOD0 -> LOD1 -> LOD2 reduction
for entry-level Android GPUs (Core-M6 / Adreno 613, Galaxy A15 / Mali-G57 MC2).
"""
from __future__ import annotations

import math

import bpy
from mathutils import Matrix, Vector

import components

LODS = ("LOD0", "LOD1", "LOD2")


def seg(lod: str, full: int, minimum: int = 5) -> int:
    if lod == "LOD0":
        return min(full, 10)
    if lod == "LOD1":
        return max(minimum, 6)
    return minimum


def box(ctx, lod, name, center, size, mat="gunmetal", parent=None,
        rotation=None, collection=None, role="visible", **props):
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, size, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, role=role, bevel=0.0, rotation=rotation, **props,
    )


def cyl(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None,
        axis="Z", segments=8, radius_top=None, collection=None, role="visible", **props):
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, radius, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=seg(lod, segments),
        radius_top=radius_top, role=role, bevel=0.0, **props,
    )


def ring(ctx, lod, name, center, outer, inner, depth, mat="warm_grey", parent=None,
         axis="Z", segments=10, collection=None, role="visible", **props):
    return components.ring(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, outer, inner, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=seg(lod, segments),
        role=role, bevel=0.0, **props,
    )


def loft(ctx, lod, name, sections, mat="gunmetal", parent=None):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", bevel=0.0,
    )


def prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", bevel=0.0,
    )


def between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None,
            segments=6, collection=None, role="visible", **props):
    return components.cylinder_between(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        start, end, radius, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, segments=seg(lod, segments, minimum=4), role=role, **props,
    )


def ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None,
              segments=8, rings=4, collection=None, role="visible", **props):
    rc = min(rings, 4) if lod == "LOD0" else 3
    return components.ellipsoid(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, scale, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, segments=seg(lod, segments), rings=rc, role=role, **props,
    )


def ensure_debug_materials(ctx):
    """Ensure all 5 hardpoint debug materials exist on ctx.materials."""
    defaults = {
        "debug_fixed": ("NP_DebugFixed", "#FF8C3A", 0.0, 0.4, 0.8),
        "debug_turret": ("NP_DebugTurret", "#4CFF9A", 0.0, 0.4, 0.8),
        "debug_missile": ("NP_DebugMissile", "#FF4C8B", 0.0, 0.4, 0.8),
        "debug_utility": ("NP_DebugUtility", "#4CC9FF", 0.0, 0.4, 0.8),
        "debug_external": ("NP_DebugExternal", "#FFE04C", 0.0, 0.4, 0.8),
    }
    for key, args in defaults.items():
        if key not in ctx.materials:
            ctx.materials[key] = components.material(*args)


# ---------------------------------------------------------------------------
# SCULPTED HULL FORM MODULES (Star Wars & Halo architectural archetypes)
# ---------------------------------------------------------------------------

def k_hull_dagger_wedge(ctx, lod, parent, length, half_w, half_h,
                        primary="gunmetal", trim="dark_steel", accent="warm_grey",
                        trench_ribs=6, dorsal_terrace=True, bottom_y=None, top_y=None):
    """Star Wars-inspired terraced dagger-wedge hull with recessed equatorial trench.

    When ``bottom_y`` and ``top_y`` are supplied, the continuous upper armor deck
    sits flush at ``Y = top_y`` so dorsal turrets seat directly into the main hull
    without any raised turret humps.
    """
    hl = length * 0.5
    bot = -half_h if bottom_y is None else bottom_y
    top = half_h if top_y is None else top_y
    h = max(2.0, top - bot)
    mid = bot + h * 0.36
    trench_hh = max(0.35, h * 0.11)

    # Lower hull wedge (from keel bot up to below the equatorial trench).
    low_h = max(0.8, (mid - trench_hh * 0.35) - bot)
    low_cy = bot + low_h * 0.5
    lower_secs = [
        {"z": -hl, "hx": half_w * 0.14, "hy": low_h * 0.36, "cy": mid - low_h * 0.32, "chamfer": half_w * 0.04},
        {"z": -hl * 0.44, "hx": half_w * 0.72, "hy": low_h * 0.48, "cy": low_cy + low_h * 0.04, "chamfer": half_w * 0.08},
        {"z": hl * 0.58, "hx": half_w * 0.98, "hy": low_h * 0.50, "cy": low_cy, "chamfer": half_w * 0.10},
        {"z": hl * 0.96, "hx": half_w * 0.78, "hy": low_h * 0.42, "cy": low_cy + low_h * 0.08, "chamfer": half_w * 0.08},
    ]

    # Upper overhanging sloped armor carapace creating the iconic Star Wars side trench!
    up_bot = mid + trench_hh * 0.35
    up_top = (top - h * 0.14) if dorsal_terrace else top
    up_h = max(1.0, up_top - up_bot)
    up_cy = up_bot + up_h * 0.5
    upper_secs = [
        {"z": -hl * 0.98, "hx": half_w * 0.18, "hy": up_h * 0.24, "cy": up_bot + up_h * 0.24, "chamfer": half_w * 0.04},
        {"z": -hl * 0.38, "hx": half_w * 0.88, "hy": up_h * 0.50, "cy": up_cy, "chamfer": half_w * 0.08},
        {"z": hl * 0.62, "hx": half_w * 1.02, "hy": up_h * 0.50, "cy": up_cy, "chamfer": half_w * 0.09},
        {"z": hl * 0.96, "hx": half_w * 0.82, "hy": up_h * 0.42, "cy": up_bot + up_h * 0.42, "chamfer": half_w * 0.08},
    ]
    if lod == "LOD2":
        lower_secs = [lower_secs[0], lower_secs[1], lower_secs[-1]]
        upper_secs = [upper_secs[0], upper_secs[1], upper_secs[-1]]
    loft(ctx, lod, "HULL__MainBody", upper_secs, primary, parent)
    loft(ctx, lod, "HULL__LowerBelly", lower_secs, trim, parent)

    # Dark recessed equatorial core trench bridging upper & lower hulls.
    loft(ctx, lod, "HULL__TrenchCore", [
        {"z": -hl * 0.90, "hx": half_w * 0.18, "hy": trench_hh * 0.9, "cy": mid, "chamfer": 0.15},
        {"z": hl * 0.58, "hx": half_w * 0.86, "hy": trench_hh * 1.15, "cy": mid, "chamfer": 0.28},
        {"z": hl * 0.94, "hx": half_w * 0.70, "hy": trench_hh * 0.95, "cy": mid, "chamfer": 0.22},
    ], "dark_steel", parent)

    # Full-length terraced Star Destroyer upper armor deck sitting flush at Y = top!
    if dorsal_terrace:
        ter_h = max(0.55, top - (up_top - 0.25))
        ter_cy = top - ter_h * 0.5
        ter_secs = [
            {"z": -hl * 0.74, "hx": half_w * 0.34, "hy": ter_h * 0.38, "cy": up_top + ter_h * 0.18, "chamfer": half_w * 0.05},
            {"z": -hl * 0.34, "hx": half_w * 0.84, "hy": ter_h * 0.50, "cy": ter_cy, "chamfer": half_w * 0.06},
            {"z": hl * 0.58, "hx": half_w * 0.88, "hy": ter_h * 0.50, "cy": ter_cy, "chamfer": half_w * 0.06},
            {"z": hl * 0.86, "hx": half_w * 0.70, "hy": ter_h * 0.42, "cy": ter_cy - ter_h * 0.06, "chamfer": half_w * 0.06},
        ]
        if lod == "LOD2":
            ter_secs = [ter_secs[0], ter_secs[1], ter_secs[-1]]
        loft(ctx, lod, "HULL__DorsalTerrace", ter_secs, accent, parent)

    # Recessed equatorial trench bulkhead ribs & sensor ports (LOD0/LOD1 greeble!).
    if lod != "LOD2":
        n = trench_ribs if lod == "LOD0" else max(3, trench_ribs // 2)
        for i in range(n):
            t = (i + 0.5) / n
            z = -hl * 0.48 + t * (hl * 1.14)
            frac = max(0.0, min(1.0, (z + hl * 0.98) / (hl * 1.56)))
            x_edge = half_w * (0.24 + 0.72 * frac)
            for side in (-1, 1):
                box(ctx, lod, f"HULL__TrenchRib_{side}_{i}", (side * x_edge, mid, z),
                    (half_w * 0.11, trench_hh * 1.45, length * 0.022), "warm_grey", parent)
                if lod == "LOD0" and i % 2 == 0:
                    box(ctx, lod, f"HULL__TrenchVent_{side}_{i}", (side * (x_edge - 0.14), mid, z + length * 0.03),
                        (0.18, trench_hh * 0.70, length * 0.03), "utility", parent)


def k_hull_unsc_tusk(ctx, lod, parent, length, half_w, half_h,
                     primary="gunmetal", trim="dark_steel", accent="olive",
                     bottom_y=None, top_y=None):
    """Halo UNSC-inspired split-prow warship hull with forward central MAC/sensor channel.

    When ``bottom_y`` and ``top_y`` are supplied, the continuous upper armored hull
    deck sits flush at ``Y = top_y`` so dorsal turrets mount directly on the hull.
    """
    hl = length * 0.5
    bot = -half_h if bottom_y is None else bottom_y
    top = half_h if top_y is None else top_y
    h = max(2.0, top - bot)
    cy_main = bot + h * 0.5
    hy_main = h * 0.5

    # Main mid-aft armored hull block flush at top_y across turret zone (Z -0.34*hl .. +0.62*hl).
    aft_secs = [
        {"z": -hl * 0.34, "hx": half_w * 0.92, "hy": hy_main, "cy": cy_main, "chamfer": half_w * 0.09},
        {"z": hl * 0.60, "hx": half_w * 1.00, "hy": hy_main, "cy": cy_main, "chamfer": half_w * 0.10},
        {"z": hl * 0.96, "hx": half_w * 0.78, "hy": hy_main * 0.82, "cy": cy_main - h * 0.06, "chamfer": half_w * 0.09},
    ]
    loft(ctx, lod, "HULL__MainBody", aft_secs, primary, parent)

    # UNSC signature split UPPER and LOWER forward armored prow tusks (framing dark central bow trough)!
    up_tusk_hy = h * 0.21
    low_tusk_hy = h * 0.17
    mid_ch = bot + h * 0.42
    loft(ctx, lod, "HULL__UpperProwTusk", [
        {"z": -hl, "hx": half_w * 0.24, "hy": up_tusk_hy * 0.55, "cy": bot + h * 0.64, "chamfer": half_w * 0.05},
        {"z": -hl * 0.62, "hx": half_w * 0.70, "hy": up_tusk_hy * 0.85, "cy": top - up_tusk_hy * 0.95, "chamfer": half_w * 0.08},
        {"z": -hl * 0.28, "hx": half_w * 0.90, "hy": up_tusk_hy, "cy": top - up_tusk_hy, "chamfer": half_w * 0.09},
    ], primary, parent)
    loft(ctx, lod, "HULL__LowerProwTusk", [
        {"z": -hl * 0.94, "hx": half_w * 0.22, "hy": low_tusk_hy * 0.58, "cy": bot + low_tusk_hy * 0.75, "chamfer": half_w * 0.05},
        {"z": -hl * 0.56, "hx": half_w * 0.64, "hy": low_tusk_hy * 0.88, "cy": bot + low_tusk_hy * 0.95, "chamfer": half_w * 0.08},
        {"z": -hl * 0.28, "hx": half_w * 0.84, "hy": low_tusk_hy, "cy": bot + low_tusk_hy, "chamfer": half_w * 0.09},
    ], trim, parent)
    # Recessed dark central forward channel spine + twin glowing MAC/sensor rail vents inside the slit!
    loft(ctx, lod, "HULL__BowChannelSpine", [
        {"z": -hl * 0.88, "hx": half_w * 0.18, "hy": h * 0.12, "cy": mid_ch, "chamfer": 0.15},
        {"z": -hl * 0.26, "hx": half_w * 0.64, "hy": h * 0.18, "cy": mid_ch, "chamfer": 0.24},
    ], "dark_steel", parent)
    if lod != "LOD2":
        for side in (-1, 1):
            box(ctx, lod, f"HULL__CheekArmor_{side}", (side * half_w * 0.98, cy_main, hl * 0.14),
                (half_w * 0.14, h * 0.42, length * 0.36), accent, parent)
            box(ctx, lod, f"HULL__ChannelRail_{side}", (side * half_w * 0.46, mid_ch, -hl * 0.56),
                (0.24, h * 0.09, length * 0.24), "warm_grey", parent)


def k_hull_hammerhead(ctx, lod, parent, length, half_w, half_h,
                      primary="gunmetal", trim="dark_steel", accent="olive",
                      bottom_y=None, top_y=None):
    """Star Wars Hammerhead / Halo industrial heavy vertical-prow hull with sculpted flank ribs.

    When ``bottom_y`` and ``top_y`` are supplied, the main dorsal deck sits flush
    at ``Y = top_y`` so dorsal turrets mount cleanly without humps.
    """
    hl = length * 0.5
    bot = -half_h if bottom_y is None else bottom_y
    top = half_h if top_y is None else top_y
    h = max(2.0, top - bot)
    cy_main = bot + h * 0.5
    hy_main = h * 0.5

    # Main mid-aft hull body (Z -0.62*hl .. +0.96*hl) flat-topped at Y = top!
    body_secs = [
        {"z": -hl * 0.64, "hx": half_w * 0.78, "hy": hy_main * 0.96, "cy": cy_main, "chamfer": half_w * 0.09},
        {"z": -hl * 0.28, "hx": half_w * 0.94, "hy": hy_main, "cy": cy_main, "chamfer": half_w * 0.09},
        {"z": hl * 0.58, "hx": half_w * 0.98, "hy": hy_main, "cy": cy_main, "chamfer": half_w * 0.10},
        {"z": hl * 0.96, "hx": half_w * 0.76, "hy": hy_main * 0.80, "cy": cy_main - h * 0.06, "chamfer": half_w * 0.09},
    ]
    if lod == "LOD2":
        body_secs = [body_secs[0], body_secs[2], body_secs[-1]]
    loft(ctx, lod, "HULL__MainBody", body_secs, primary, parent)

    # Iconic tall sculpted Hammerhead armored vertical bow blade rising full height!
    loft(ctx, lod, "HULL__HammerProw", [
        {"z": -hl, "hx": half_w * 0.34, "hy": hy_main * 0.96, "cy": cy_main, "chamfer": half_w * 0.07},
        {"z": -hl * 0.80, "hx": half_w * 0.64, "hy": hy_main * 1.02, "cy": cy_main, "chamfer": half_w * 0.10},
        {"z": -hl * 0.58, "hx": half_w * 0.78, "hy": hy_main * 0.94, "cy": cy_main, "chamfer": half_w * 0.10},
    ], accent, parent)
    # Armored nose bumper plate + forward sensor bar recessed into hammer prow face.
    box(ctx, lod, "HULL__ProwRamPlate", (0.0, cy_main, -hl - 0.12),
        (half_w * 0.44, h * 0.76, 0.48), trim, parent)
    if lod != "LOD2":
        box(ctx, lod, "HULL__ProwOpticSlit", (0.0, bot + h * 0.70, -hl - 0.30),
            (half_w * 0.36, h * 0.12, 0.22), "sensor", parent)
        for side in (-1, 1):
            box(ctx, lod, f"HULL__ProwCheekTrim_{side}", (side * half_w * 0.54, cy_main, -hl * 0.84),
                (0.28, h * 0.70, length * 0.08), "hazard", parent)
        for i in range(4 if lod == "LOD0" else 2):
            z = -hl * 0.40 + i * (length * 0.16)
            for side in (-1, 1):
                box(ctx, lod, f"HULL__FlankButtress_{side}_{i}", (side * half_w * 0.95, cy_main, z),
                    (half_w * 0.14, h * 0.72, length * 0.036), trim, parent)


def k_greeble_deck(ctx, lod, parent, prefix, center, width, length, y,
                   mat_a="warm_grey", mat_b="dark_steel", accent="hazard"):
    """Sculpted deck armor plating, recessed hatches, cooling vents & spine conduits (LOD0/LOD1)."""
    cx, _, cz = center
    box(ctx, lod, f"{prefix}__BasePlate", (cx, y, cz), (width, 0.34, length), mat_a, parent)
    if lod == "LOD2":
        return
    # Stepped center hatch & flanking armor frames.
    box(ctx, lod, f"{prefix}__CenterHatch", (cx, y + 0.24, cz - length * 0.08),
        (width * 0.46, 0.24, length * 0.44), mat_b, parent)
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__SideConduit_{side}", (cx + side * width * 0.36, y + 0.22, cz),
            (width * 0.12, 0.22, length * 0.86), mat_b, parent)
    if lod == "LOD0":
        for i in range(3):
            z = cz + length * (-0.30 + i * 0.30)
            box(ctx, lod, f"{prefix}__CrossRib_{i}", (cx, y + 0.20, z),
                (width * 0.94, 0.18, max(0.32, length * 0.05)), "gunmetal", parent)
        box(ctx, lod, f"{prefix}__Stripe", (cx, y + 0.38, cz + length * 0.28),
            (width * 0.38, 0.08, max(0.35, length * 0.08)), accent, parent)


def k_side_trench(ctx, lod, parent, prefix, z_start, z_end, x_abs, y, height, ribs=4):
    """Recessed Star Wars / Halo armored flank trench with structural cross-ribs & vent ports."""
    if lod == "LOD2":
        return
    cz = 0.5 * (z_start + z_end)
    length = abs(z_end - z_start)
    for side in (-1, 1):
        lbl = "L" if side < 0 else "R"
        box(ctx, lod, f"{prefix}_{lbl}__Channel", (side * x_abs, y, cz), (0.36, height, length), "dark_steel", parent)
        n = ribs if lod == "LOD0" else max(2, ribs // 2)
        for i in range(n):
            t = (i + 0.5) / n
            z = z_start + t * length
            box(ctx, lod, f"{prefix}_{lbl}__Rib_{i}", (side * (x_abs + 0.14), y, z),
                (0.28, height * 1.15, max(0.32, length * 0.045)), "warm_grey", parent)
        if lod == "LOD0":
            box(ctx, lod, f"{prefix}_{lbl}__Trim", (side * (x_abs + 0.18), y + height * 0.35, cz),
                (0.12, height * 0.18, length * 0.55), "hazard", parent)


# ---------------------------------------------------------------------------
# 7 SCULPTED BRIDGE & COMMAND STYLES (Star Wars & Halo inspired)
# ---------------------------------------------------------------------------

def k_bridge_tower(ctx, lod, parent, base_y, width=7.6, tower_h=5.2, depth=8.2,
                   accent="olive", style="naval"):
    """Sculpted armored command tower supporting multiple distinct Star Wars / Halo styles.

    Styles:
      - "dagger_tower": Star Wars Imperial/Venator T-shaped elevated command bridge + twin sensor domes
      - "unsc_citadel": Halo UNSC forward-canted angular armored combat bridge + cheek buttresses + comms fin
      - "naval" / "hammer_command": Heavy industrial naval command bridge with cantilevered wings & gantry arch
      - "forward": Sleek raked forward command tower with sloped glacis & side intake cowls
      - "observation": Heavy armored forward-overlooking bridge with brow visor & armored side wings
    """
    neck_top = base_y + tower_h * 0.56
    cab_mid = neck_top + tower_h * 0.24
    roof_y = neck_top + tower_h * 0.48

    if style == "dagger_tower":
        # Star Wars Imperial / Venator T-shaped command tower!
        neck_sections = [
            {"z": -depth * 0.44, "hx": width * 0.26, "hy": tower_h * 0.30, "cy": base_y + tower_h * 0.30, "chamfer": 0.35},
            {"z": depth * 0.12, "hx": width * 0.36, "hy": tower_h * 0.34, "cy": base_y + tower_h * 0.34, "chamfer": 0.45},
            {"z": depth * 0.56, "hx": width * 0.28, "hy": tower_h * 0.28, "cy": base_y + tower_h * 0.28, "chamfer": 0.35},
        ]
        loft(ctx, lod, "BRIDGE__CitadelBase", neck_sections, "dark_steel", parent)
        # Wide cantilevered T-bar armored bridge head!
        wing_w = width * 1.62
        cab_sections = [
            {"z": -depth * 0.46, "hx": wing_w * 0.46, "hy": tower_h * 0.20, "cy": cab_mid, "chamfer": 0.32},
            {"z": -depth * 0.16, "hx": wing_w * 0.54, "hy": tower_h * 0.24, "cy": cab_mid, "chamfer": 0.38},
            {"z": depth * 0.24, "hx": wing_w * 0.50, "hy": tower_h * 0.22, "cy": cab_mid, "chamfer": 0.36},
            {"z": depth * 0.46, "hx": width * 0.44, "hy": tower_h * 0.18, "cy": cab_mid, "chamfer": 0.28},
        ]
        if lod == "LOD2":
            cab_sections = [cab_sections[0], cab_sections[1], cab_sections[-1]]
        loft(ctx, lod, "BRIDGE__ArmoredCab", cab_sections, "warm_grey", parent)
        vp_y = cab_mid + 0.04
        vp_h = max(0.48, tower_h * 0.12)
        box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, vp_y, -depth * 0.47),
            (wing_w * 0.80, vp_h, 0.26), "sensor", parent)
        box(ctx, lod, "BRIDGE__ViewportBrow", (0.0, vp_y + vp_h * 0.80, -depth * 0.44),
            (wing_w * 0.94, 0.36, 0.90), "dark_steel", parent)
        box(ctx, lod, "BRIDGE__Roof", (0.0, roof_y + 0.08, -depth * 0.06),
            (wing_w * 0.92, 0.34, depth * 0.68), accent, parent)
        # Iconic twin armored geodesic sensor/deflector domes flanking a central comms tractor tower!
        dome_y = roof_y + 0.95
        for side in (-1, 1):
            cyl(ctx, lod, f"SENSOR__DomeStalk_{side}", (side * wing_w * 0.30, roof_y + 0.42, -depth * 0.04),
                0.34, 0.72, "dark_steel", parent, axis="Y", segments=6)
            ellipsoid(ctx, lod, f"SENSOR__Dome_{side}", (side * wing_w * 0.30, dome_y, -depth * 0.04),
                      (width * 0.18, width * 0.16, width * 0.18), "warm_grey", parent, segments=8, rings=4)
        # Central armored tractor/comms head.
        box(ctx, lod, "SENSOR__Head", (0.0, roof_y + 1.35, depth * 0.06),
            (width * 0.44, 0.52, 0.72), "warm_grey", parent)
        cyl(ctx, lod, "SENSOR__Mast", (0.0, roof_y + 0.68, depth * 0.06),
            0.24, 1.10, "dark_steel", parent, axis="Y", segments=6)
        if lod == "LOD0":
            for side in (-1, 1):
                box(ctx, lod, f"BRIDGE__NeckButtress_{side}", (side * width * 0.38, base_y + tower_h * 0.34, -depth * 0.08),
                    (0.55, tower_h * 0.56, depth * 0.42), "gunmetal", parent)
        return

    if style == "unsc_citadel":
        # Halo UNSC-inspired stepped angular armored combat bridge!
        neck_sections = [
            {"z": -depth * 0.56, "hx": width * 0.34, "hy": tower_h * 0.26, "cy": base_y + tower_h * 0.26, "chamfer": 0.36},
            {"z": -depth * 0.14, "hx": width * 0.54, "hy": tower_h * 0.34, "cy": base_y + tower_h * 0.34, "chamfer": 0.52},
            {"z": depth * 0.36, "hx": width * 0.50, "hy": tower_h * 0.32, "cy": base_y + tower_h * 0.32, "chamfer": 0.48},
            {"z": depth * 0.60, "hx": width * 0.32, "hy": tower_h * 0.24, "cy": base_y + tower_h * 0.24, "chamfer": 0.32},
        ]
        if lod == "LOD2":
            neck_sections = [neck_sections[0], neck_sections[1], neck_sections[-1]]
        loft(ctx, lod, "BRIDGE__CitadelBase", neck_sections, "gunmetal", parent)

        # Forward-raked armored helmet visor cab!
        wing_w = width * 1.14
        cab_sections = [
            {"z": -depth * 0.58, "hx": wing_w * 0.34, "hy": tower_h * 0.18, "cy": cab_mid - 0.12, "chamfer": 0.28},
            {"z": -depth * 0.26, "hx": wing_w * 0.52, "hy": tower_h * 0.25, "cy": cab_mid, "chamfer": 0.40},
            {"z": depth * 0.24, "hx": wing_w * 0.48, "hy": tower_h * 0.24, "cy": cab_mid + 0.08, "chamfer": 0.38},
            {"z": depth * 0.52, "hx": width * 0.34, "hy": tower_h * 0.20, "cy": cab_mid, "chamfer": 0.28},
        ]
        if lod == "LOD2":
            cab_sections = [cab_sections[0], cab_sections[1], cab_sections[-1]]
        loft(ctx, lod, "BRIDGE__ArmoredCab", cab_sections, "warm_grey", parent)

        vp_y = cab_mid - 0.08
        vp_h = max(0.50, tower_h * 0.13)
        box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, vp_y, -depth * 0.59),
            (wing_w * 0.58, vp_h, 0.30), "sensor", parent)
        box(ctx, lod, "BRIDGE__ViewportBrow", (0.0, vp_y + vp_h * 0.72, -depth * 0.54),
            (wing_w * 0.72, 0.36, 0.90), "dark_steel", parent)
        box(ctx, lod, "BRIDGE__Roof", (0.0, roof_y + 0.10, depth * 0.02),
            (wing_w * 0.84, 0.38, depth * 0.78), accent, parent)
        # Signature UNSC swept armored dorsal comms fin + side cheek buttresses!
        box(ctx, lod, "SENSOR__CommsFin", (0.0, roof_y + 1.25, depth * 0.18),
            (0.42, 2.05, depth * 0.42), "dark_steel", parent)
        box(ctx, lod, "SENSOR__Head", (0.0, roof_y + 1.95, depth * 0.08),
            (width * 0.34, 0.46, 0.86), "warm_grey", parent)
        if lod != "LOD2":
            for side in (-1, 1):
                box(ctx, lod, f"BRIDGE__SideViewport_{side}", (side * wing_w * 0.51, vp_y, -depth * 0.10),
                    (0.24, vp_h * 0.85, depth * 0.38), "sensor", parent)
                box(ctx, lod, f"BRIDGE__CheekArmor_{side}", (side * width * 0.56, base_y + tower_h * 0.42, depth * 0.08),
                    (0.75, tower_h * 0.48, depth * 0.58), "dark_steel", parent)
        if lod == "LOD0":
            box(ctx, lod, "BRIDGE__RoofAccent", (0.0, roof_y + 0.34, -depth * 0.18),
                (width * 0.44, 0.10, depth * 0.24), "hazard", parent)
        return

    # Standard sculpted naval / observation / forward / hammer_command bridge (richer than before!).
    neck_sections = [
        {"z": -depth * 0.52, "hx": width * 0.42, "hy": tower_h * 0.28, "cy": base_y + tower_h * 0.28, "chamfer": 0.45},
        {"z": -depth * 0.22, "hx": width * 0.52, "hy": tower_h * 0.31, "cy": base_y + tower_h * 0.31, "chamfer": 0.55},
        {"z": depth * 0.32, "hx": width * 0.50, "hy": tower_h * 0.31, "cy": base_y + tower_h * 0.31, "chamfer": 0.55},
        {"z": depth * 0.56, "hx": width * 0.36, "hy": tower_h * 0.26, "cy": base_y + tower_h * 0.26, "chamfer": 0.40},
    ]
    if lod == "LOD2":
        neck_sections = [neck_sections[0], neck_sections[2], neck_sections[-1]]
    loft(ctx, lod, "BRIDGE__CitadelBase", neck_sections, "gunmetal", parent)

    wing_w = width * (1.36 if style in ("naval", "hammer_command") else (1.22 if style == "observation" else 1.14))
    cab_sections = [
        {"z": -depth * 0.50, "hx": wing_w * 0.42, "hy": tower_h * 0.22, "cy": cab_mid, "chamfer": 0.35},
        {"z": -depth * 0.22, "hx": wing_w * 0.54, "hy": tower_h * 0.25, "cy": cab_mid, "chamfer": 0.42},
        {"z": depth * 0.22, "hx": wing_w * 0.52, "hy": tower_h * 0.24, "cy": cab_mid, "chamfer": 0.40},
        {"z": depth * 0.46, "hx": width * 0.40, "hy": tower_h * 0.22, "cy": cab_mid, "chamfer": 0.32},
    ]
    if lod == "LOD2":
        cab_sections = [cab_sections[0], cab_sections[1], cab_sections[-1]]
    loft(ctx, lod, "BRIDGE__ArmoredCab", cab_sections, "warm_grey", parent)

    vp_y = cab_mid + 0.06
    vp_h = max(0.55, tower_h * 0.14)
    box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, vp_y, -depth * 0.50),
        (wing_w * 0.76, vp_h, 0.26), "sensor", parent)
    if lod != "LOD2":
        for side in (-1, 1):
            box(ctx, lod, f"BRIDGE__SideViewport_{side}",
                (side * wing_w * 0.53, vp_y, -depth * 0.12),
                (0.24, vp_h * 0.88, depth * 0.38), "sensor", parent)
            # Sculpted armored under-wing support struts & side comms pods!
            box(ctx, lod, f"BRIDGE__WingStrut_{side}",
                (side * width * 0.52, base_y + tower_h * 0.44, -depth * 0.08),
                (0.65, tower_h * 0.36, depth * 0.48), "dark_steel", parent)
    box(ctx, lod, "BRIDGE__ViewportBrow", (0.0, vp_y + vp_h * 0.72, -depth * 0.48),
        (wing_w * 0.88, 0.36, 0.82), "dark_steel", parent)
    box(ctx, lod, "BRIDGE__Roof", (0.0, roof_y + 0.12, -depth * 0.04),
        (wing_w * 0.90, 0.38, depth * 0.78), accent, parent)

    # Integrated roof comms/radar mast + secondary sensor dome.
    mast_y = roof_y + 0.32
    box(ctx, lod, "SENSOR__Base", (0.0, mast_y + 0.30, depth * 0.08),
        (width * 0.38, 0.60, depth * 0.30), "dark_steel", parent)
    cyl(ctx, lod, "SENSOR__Mast", (0.0, mast_y + 0.98, depth * 0.08),
        0.24, 1.05, "dark_steel", parent, axis="Y", segments=8)
    box(ctx, lod, "SENSOR__Head", (0.0, mast_y + 1.58, depth * 0.08),
        (2.60 if style in ("naval", "hammer_command") else 1.95, 0.52, 0.68), "warm_grey", parent)
    if lod == "LOD0":
        box(ctx, lod, "SENSOR__OpticBar", (0.0, mast_y + 1.58, depth * 0.08 - 0.36),
            (1.75 if style in ("naval", "hammer_command") else 1.30, 0.26, 0.08), "sensor", parent)
        box(ctx, lod, "BRIDGE__RoofAccent", (0.0, roof_y + 0.35, -depth * 0.06),
            (0.70, 0.08, depth * 0.58), "hazard", parent)
        for side in (-1, 1):
            box(ctx, lod, f"BRIDGE__RoofRail_{side}", (side * wing_w * 0.38, roof_y + 0.46, depth * 0.02),
                (0.28, 0.32, depth * 0.52), "dark_steel", parent)


def k_bridge_low(ctx, lod, parent, base_y, width=6.2, height=3.2, depth=7.2, accent="dark_steel"):
    """K-BRG-LOW: Sculpted angular Halo/SW armored combat bunker with cheek vents & optronics pod."""
    mid_y = base_y + height * 0.50
    sections = [
        {"z": -depth * 0.56, "hx": width * 0.34, "hy": height * 0.34, "cy": mid_y - height * 0.10, "chamfer": 0.28},
        {"z": -depth * 0.16, "hx": width * 0.52, "hy": height * 0.52, "cy": mid_y, "chamfer": 0.42},
        {"z": depth * 0.34, "hx": width * 0.50, "hy": height * 0.50, "cy": mid_y, "chamfer": 0.40},
        {"z": depth * 0.56, "hx": width * 0.36, "hy": height * 0.36, "cy": mid_y - height * 0.06, "chamfer": 0.28},
    ]
    if lod == "LOD2":
        sections = [sections[0], sections[1], sections[-1]]
    loft(ctx, lod, "BRIDGE__ArmoredCab", sections, "warm_grey", parent)
    vp_h = max(0.46, height * 0.24)
    vp_y = mid_y - height * 0.08
    box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, vp_y, -depth * 0.57),
        (width * 0.58, vp_h, 0.28), "sensor", parent)
    box(ctx, lod, "BRIDGE__ViewportBrow", (0.0, vp_y + vp_h * 0.76, -depth * 0.50),
        (width * 0.74, 0.26, 0.76), "dark_steel", parent)
    box(ctx, lod, "BRIDGE__Roof", (0.0, base_y + height + 0.08, depth * 0.05),
        (width * 0.80, 0.28, depth * 0.66), accent, parent)
    if lod != "LOD2":
        box(ctx, lod, "SENSOR__Head", (0.0, base_y + height + 0.56, depth * 0.16),
            (width * 0.34, 0.42, 0.68), "warm_grey", parent)
        for side in (-1, 1):
            box(ctx, lod, f"BRIDGE__CheekPod_{side}", (side * width * 0.52, mid_y - 0.05, depth * 0.08),
                (0.46, height * 0.52, depth * 0.52), "dark_steel", parent)
    if lod == "LOD0":
        box(ctx, lod, "BRIDGE__CenterDivider", (0.0, vp_y, -depth * 0.59),
            (0.22, vp_h * 1.05, 0.16), "dark_steel", parent)


def k_bridge_aegis(ctx, lod, parent, base_y, width=8.4, tower_h=7.4, depth=9.2, accent="dark_steel"):
    """K-BRG-CIT (Aegis): Stepped UNSC/Aegis combat citadel crowned by an octagonal AESA pyramid + spires."""
    k_bridge_tower(ctx, lod, parent, base_y, width=width, tower_h=tower_h * 0.72, depth=depth,
                   accent=accent, style="unsc_citadel")
    pyr_base = base_y + tower_h * 0.74
    pyr_h = tower_h * 0.48
    cyl(ctx, lod, "BRIDGE__AesaPyramid", (0.0, pyr_base + pyr_h * 0.50, depth * 0.04),
        width * 0.36, pyr_h, "gunmetal", parent, axis="Y", segments=8, radius_top=width * 0.22)
    if lod != "LOD2":
        for i in range(4):
            a = math.pi * 0.25 + i * math.pi * 0.5
            r = width * 0.275
            box(ctx, lod, f"BRIDGE__AesaPanel_{i}",
                (r * math.cos(a), pyr_base + pyr_h * 0.48, depth * 0.04 + r * math.sin(a)),
                (width * 0.20, pyr_h * 0.48, 0.14), "warm_grey", parent,
                rotation=Matrix.Rotation(-a + math.pi * 0.5, 4, "Y"))
        # Side ECM pods flanking the radar pyramid.
        for side in (-1, 1):
            box(ctx, lod, f"BRIDGE__EcmPod_{side}", (side * width * 0.42, pyr_base + 0.55, depth * 0.04),
                (0.75, 0.90, 1.80), "dark_steel", parent)
    if lod == "LOD0":
        cyl(ctx, lod, "BRIDGE__AesaSpire", (0.0, pyr_base + pyr_h + 1.05, depth * 0.04),
            0.18, 2.10, "dark_steel", parent, axis="Y", segments=6, radius_top=0.06)
        ring(ctx, lod, "BRIDGE__RadarHalo", (0.0, pyr_base + pyr_h + 0.42, depth * 0.04),
             width * 0.20, width * 0.14, 0.18, "warm_grey", parent, axis="Y", segments=8)


def k_bridge_island(ctx, lod, parent, base_y, width=5.6, tower_h=9.0, depth=14.5, accent="olive"):
    """K-BRG-ISL: Sculpted asymmetric carrier command & flight-control island with air-boss overhang."""
    sections = [
        {"z": -depth * 0.54, "hx": width * 0.36, "hy": tower_h * 0.46, "cy": base_y + tower_h * 0.46, "chamfer": 0.45},
        {"z": -depth * 0.22, "hx": width * 0.52, "hy": tower_h * 0.50, "cy": base_y + tower_h * 0.50, "chamfer": 0.55},
        {"z": depth * 0.30, "hx": width * 0.50, "hy": tower_h * 0.48, "cy": base_y + tower_h * 0.48, "chamfer": 0.50},
        {"z": depth * 0.56, "hx": width * 0.34, "hy": tower_h * 0.40, "cy": base_y + tower_h * 0.40, "chamfer": 0.40},
    ]
    if lod == "LOD2":
        sections = [sections[0], sections[1], sections[-1]]
    loft(ctx, lod, "BRIDGE__ArmoredCab", sections, "gunmetal", parent)
    # Two-tier command & flight-control decks (Primary bridge + cantilevered port Air-Boss gallery!).
    cab_y = base_y + tower_h * 0.80
    box(ctx, lod, "BRIDGE__FlightControl", (0.0, cab_y, -depth * 0.10),
        (width * 1.16, tower_h * 0.26, depth * 0.62), "warm_grey", parent)
    box(ctx, lod, "BRIDGE__AirBossPod", (-width * 0.42, base_y + tower_h * 0.54, -depth * 0.06),
        (width * 0.72, tower_h * 0.18, depth * 0.44), "warm_grey", parent)
    box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, cab_y + 0.06, -depth * 0.43),
        (width * 0.96, tower_h * 0.12, 0.34), "sensor", parent)
    box(ctx, lod, "BRIDGE__DeckViewport", (-width * 0.60, cab_y + 0.06, -depth * 0.10),
        (0.28, tower_h * 0.12, depth * 0.48), "sensor", parent)
    box(ctx, lod, "BRIDGE__StarboardViewport", (width * 0.60, cab_y + 0.06, -depth * 0.10),
        (0.28, tower_h * 0.12, depth * 0.48), "sensor", parent)
    if lod != "LOD2":
        box(ctx, lod, "BRIDGE__AirBossGlass", (-width * 0.79, base_y + tower_h * 0.55, -depth * 0.06),
            (0.22, tower_h * 0.10, depth * 0.36), "sensor", parent)
        box(ctx, lod, "BRIDGE__FunnelStack", (0.0, base_y + tower_h + 0.65, depth * 0.28),
            (width * 0.62, 1.85, depth * 0.26), "dark_steel", parent)
    box(ctx, lod, "BRIDGE__Roof", (0.0, base_y + tower_h + 0.10, -depth * 0.08),
        (width * 1.00, 0.38, depth * 0.64), accent, parent)
    # Twin radar mast + comms dish on carrier island roof.
    mast_y = base_y + tower_h + 0.30
    cyl(ctx, lod, "SENSOR__Mast", (0.0, mast_y + 0.92, -depth * 0.12),
        0.28, 1.80, "dark_steel", parent, axis="Y", segments=8)
    box(ctx, lod, "SENSOR__Head", (0.0, mast_y + 1.88, -depth * 0.12),
        (width * 0.86, 0.58, 0.78), "warm_grey", parent)
    if lod == "LOD0":
        box(ctx, lod, "SENSOR__RadarBar", (0.0, mast_y + 1.88, -depth * 0.12 - 0.42),
            (width * 0.72, 0.26, 0.12), "sensor", parent)
        box(ctx, lod, "BRIDGE__IslandTrim", (-width * 0.52, base_y + tower_h * 0.28, -depth * 0.04),
            (0.22, 0.45, depth * 0.70), "hazard", parent)


def k_canopy_cockpit(ctx, lod, parent, center, width=2.8, height=1.8, length=6.2):
    """K-CANOPY: Sculpted Star Wars/Halo fighter-corvette cockpit with armored coaming & intake cheeks."""
    cx, cy, cz = center
    loft(ctx, lod, "BRIDGE__ArmoredCab", [
        {"z": cz - length * 0.56, "hx": width * 0.32, "hy": height * 0.30, "cx": cx, "cy": cy, "chamfer": 0.16},
        {"z": cz - length * 0.12, "hx": width * 0.56, "hy": height * 0.52, "cx": cx, "cy": cy + height * 0.08, "chamfer": 0.24},
        {"z": cz + length * 0.48, "hx": width * 0.48, "hy": height * 0.44, "cx": cx, "cy": cy + height * 0.04, "chamfer": 0.20},
    ], "warm_grey", parent)
    ellipsoid(ctx, lod, "BRIDGE__ViewportSlit", (cx, cy + height * 0.36, cz - length * 0.08),
              (width * 0.44, height * 0.48, length * 0.44), "sensor", parent, segments=8, rings=4)
    if lod != "LOD2":
        for i, dz in enumerate((-0.14, 0.12)):
            box(ctx, lod, f"BRIDGE__CanopyFrame_{i}", (cx, cy + height * 0.56, cz + dz * length),
                (width * 0.80, 0.14, 0.22), "dark_steel", parent)
        for side in (-1, 1):
            box(ctx, lod, f"BRIDGE__CheekIntake_{side}", (cx + side * width * 0.54, cy + height * 0.10, cz + length * 0.05),
                (width * 0.22, height * 0.42, length * 0.48), "dark_steel", parent)


# ---------------------------------------------------------------------------
# SCULPTED PROPULSION, PAYLOAD & DETAIL MODULES
# ---------------------------------------------------------------------------

def k_engine_cowled(ctx, lod, parent, prefix, center, radius, length):
    """K-ENG-POD: Sculpted armored engine nacelle with cooling fins, collar ring & glowing bell."""
    cx, cy, cz = center
    loft(ctx, lod, f"{prefix}__Cowl", [
        {"z": cz - length * 0.52, "hx": radius * 1.54, "hy": radius * 1.42, "cx": cx, "cy": cy, "chamfer": radius * 0.46},
        {"z": cz + length * 0.16, "hx": radius * 1.42, "hy": radius * 1.32, "cx": cx, "cy": cy, "chamfer": radius * 0.42},
        {"z": cz + length * 0.44, "hx": radius * 1.18, "hy": radius * 1.12, "cx": cx, "cy": cy, "chamfer": radius * 0.36},
    ], "gunmetal", parent)
    cyl(ctx, lod, f"{prefix}__Housing", (cx, cy, cz + length * 0.08),
        radius * 1.04, length * 0.88, "dark_steel", parent, axis="Z", segments=10)
    ring(ctx, lod, f"{prefix}__NozzleRing", (cx, cy, cz + length * 0.48),
         radius * 1.12, radius * 0.72, 0.62, "warm_grey", parent, axis="Z", segments=10)
    cyl(ctx, lod, f"{prefix}__Core", (cx, cy, cz + length * 0.50),
        radius * 0.70, 0.16, "engine", parent, axis="Z", segments=8)
    if lod == "LOD0":
        # Top & bottom armored thrust-vector vanes / cooling shrouds!
        for sy in (-1, 1):
            box(ctx, lod, f"{prefix}__Vane_{sy}", (cx, cy + sy * radius * 1.24, cz + length * 0.34),
                (radius * 0.72, radius * 0.24, length * 0.42), "dark_steel", parent)


def k_engine_box(ctx, lod, parent, prefix, center, width, height, length):
    """K-ENG-BOX: Heavy Halo/SW armored vector-thrust engine block with overhanging hood & thrust vanes."""
    cx, cy, cz = center
    loft(ctx, lod, f"{prefix}__Cowl", [
        {"z": cz - length * 0.52, "hx": width * 0.56, "hy": height * 0.56, "cx": cx, "cy": cy, "chamfer": min(width, height) * 0.16},
        {"z": cz + length * 0.24, "hx": width * 0.52, "hy": height * 0.52, "cx": cx, "cy": cy, "chamfer": min(width, height) * 0.15},
        {"z": cz + length * 0.50, "hx": width * 0.46, "hy": height * 0.44, "cx": cx, "cy": cy, "chamfer": min(width, height) * 0.12},
    ], "gunmetal", parent)
    box(ctx, lod, f"{prefix}__NozzleFrame", (cx, cy, cz + length * 0.48),
        (width * 0.90, height * 0.84, length * 0.18), "dark_steel", parent)
    box(ctx, lod, f"{prefix}__Core", (cx, cy, cz + length * 0.54),
        (width * 0.70, height * 0.60, 0.16), "engine", parent)
    if lod != "LOD2":
        # Overhanging armored top/bottom exhaust lips!
        for sy in (-1, 1):
            box(ctx, lod, f"{prefix}__Lip_{sy}", (cx, cy + sy * height * 0.46, cz + length * 0.48),
                (width * 0.82, height * 0.14, length * 0.24), "warm_grey", parent)


def k_engine_cluster_hood(ctx, lod, parent, prefix, z_stern, width, height, depth=4.6):
    """Star Wars/Halo sculpted armored stern engine shroud hood enclosing the rear engine bay."""
    loft(ctx, lod, f"{prefix}__SternHood", [
        {"z": z_stern - depth * 0.55, "hx": width * 0.54, "hy": height * 0.54, "cy": 0.1, "chamfer": min(width, height) * 0.14},
        {"z": z_stern + depth * 0.25, "hx": width * 0.50, "hy": height * 0.50, "cy": 0.1, "chamfer": min(width, height) * 0.12},
        {"z": z_stern + depth * 0.50, "hx": width * 0.46, "hy": height * 0.44, "cy": 0.1, "chamfer": min(width, height) * 0.10},
    ], "dark_steel", parent)


def k_radiator_bank(ctx, lod, parent, prefix, center, width, height, length, count=4):
    """K-RAD: Solid chamfered heat-sink fin bank with armored end caps."""
    cx, cy, cz = center
    box(ctx, lod, f"{prefix}__Frame", (cx, cy, cz), (width, height * 0.55, length), "dark_steel", parent)
    if lod != "LOD2":
        n = count if lod == "LOD0" else max(2, count - 1)
        for i in range(n):
            t = (i / max(1, n - 1) - 0.5) if n > 1 else 0.0
            box(ctx, lod, f"{prefix}__Fin_{i}", (cx, cy + height * 0.28, cz + t * length * 0.74),
                (width * 0.94, height * 0.50, max(0.24, length * 0.11)), "warm_grey", parent)


def k_wing_swept(ctx, lod, parent, prefix, side, root_x, tip_x, y, z_lead_root, z_trail_root,
                 z_lead_tip, z_trail_tip, thickness, mat="gunmetal", accent_tip=True, dihedral_fin=False):
    """K-WING-SW: Sculpted swept armored wing plate with leading-edge armor & optional wingtip fin."""
    pts = [
        (side * root_x, z_lead_root),
        (side * tip_x, z_lead_tip),
        (side * tip_x, z_trail_tip),
        (side * root_x, z_trail_root),
    ]
    if side < 0:
        pts = list(reversed(pts))
    prism(ctx, lod, f"{prefix}__Plate", pts, y, thickness, mat, parent)
    if lod != "LOD2":
        # Upper wing strake panel for layered sci-fi silhouette depth.
        mid_x = 0.5 * (root_x + tip_x)
        mid_z = 0.25 * (z_lead_root + z_trail_root + z_lead_tip + z_trail_tip)
        span = abs(tip_x - root_x)
        chord = abs(z_trail_root - z_lead_root)
        box(ctx, lod, f"{prefix}__ArmorStrake", (side * mid_x, y + thickness * 0.55, mid_z),
            (span * 0.65, thickness * 0.28, chord * 0.42), "warm_grey", parent)
    if accent_tip and lod != "LOD2":
        tz = 0.5 * (z_lead_tip + z_trail_tip)
        tl = abs(z_trail_tip - z_lead_tip)
        box(ctx, lod, f"{prefix}__TipCap", (side * (tip_x + 0.15), y, tz),
            (0.48, thickness * 1.25, max(0.9, tl * 0.88)), "dark_steel", parent)
        if dihedral_fin:
            box(ctx, lod, f"{prefix}__Winglet", (side * (tip_x + 0.20), y + thickness * 1.1, tz + 0.3),
                (0.36, thickness * 2.4, max(1.2, tl * 0.92)), "dark_steel", parent,
                rotation=Matrix.Rotation(side * -0.22, 4, "Z"))


def k_fin(ctx, lod, parent, prefix, center, thickness, height, length, mat="dark_steel", roll=0.0):
    """K-FIN: Sculpted swept dorsal or ventral armored stabilizer fin."""
    cx, cy, cz = center
    rot = Matrix.Rotation(roll, 4, "Z") if roll != 0.0 else None
    box(ctx, lod, f"{prefix}__Fin", (cx, cy, cz), (thickness, height, length), mat, parent, rotation=rot)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__Cap", (cx, cy + height * 0.48, cz + length * 0.12),
            (thickness * 1.25, height * 0.14, length * 0.68), "warm_grey", parent, rotation=rot)


def k_cargo_pod(ctx, lod, parent, prefix, center, width, height, length, mat="olive"):
    """K-CARGO: Sculpted framed ISO cargo container module with rib collars & hazard latch."""
    cx, cy, cz = center
    loft(ctx, lod, f"{prefix}__Container", [
        {"z": cz - length * 0.50, "hx": width * 0.46, "hy": height * 0.46, "cx": cx, "cy": cy, "chamfer": min(width, height) * 0.14},
        {"z": cz + length * 0.50, "hx": width * 0.46, "hy": height * 0.46, "cx": cx, "cy": cy, "chamfer": min(width, height) * 0.14},
    ], mat, parent)
    if lod != "LOD2":
        for i, dz in enumerate((-0.34, 0.0, 0.34) if lod == "LOD0" else (-0.32, 0.32)):
            box(ctx, lod, f"{prefix}__Collar_{i}", (cx, cy, cz + dz * length),
                (width * 1.04, height * 1.04, max(0.42, length * 0.08)), "dark_steel", parent)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__Latch", (cx, cy + height * 0.49, cz),
            (width * 0.55, 0.14, length * 0.24), "hazard", parent)


def k_pressure_tank(ctx, lod, parent, prefix, center, radius, length, mat="warm_grey"):
    """K-TANK: Cylindrical armored pressure tank with domed end-caps, hazard bands & pipe spine."""
    cx, cy, cz = center
    cyl(ctx, lod, f"{prefix}__Barrel", (cx, cy, cz), radius, length * 0.84, mat, parent, axis="Z", segments=10)
    if lod != "LOD2":
        for i, dz in enumerate((-0.44, 0.44)):
            cyl(ctx, lod, f"{prefix}__Cap_{i}", (cx, cy, cz + dz * length),
                radius * 0.96, length * 0.14, "dark_steel", parent, axis="Z", segments=8, radius_top=radius * 0.62)
    if lod == "LOD0":
        for i, dz in enumerate((-0.26, 0.0, 0.26)):
            ring(ctx, lod, f"{prefix}__Band_{i}", (cx, cy, cz + dz * length),
                 radius * 1.08, radius * 0.92, max(0.45, length * 0.045),
                 "hazard" if i != 1 else "dark_steel", parent, axis="Z", segments=10)
        box(ctx, lod, f"{prefix}__Manifold", (cx, cy + radius * 1.02, cz),
            (radius * 0.34, radius * 0.22, length * 0.72), "dark_steel", parent)


def k_hangar_bay(ctx, lod, parent, prefix, center, width, height, depth):
    """K-HANGAR: Recessed armored carrier launch/recovery bay with blast surround & guidance strip."""
    cx, cy, cz = center
    box(ctx, lod, f"{prefix}__Surround", (cx, cy, cz), (width, height, depth), "dark_steel", parent)
    box(ctx, lod, f"{prefix}__Aperture", (cx, cy, cz - depth * 0.46),
        (width * 0.82, height * 0.72, depth * 0.16), "gunmetal", parent)
    if lod != "LOD2":
        box(ctx, lod, f"{prefix}__GuideStrip", (cx, cy - height * 0.36, cz - depth * 0.48),
            (width * 0.76, 0.24, 0.26), "hazard", parent)
        box(ctx, lod, f"{prefix}__Beacon", (cx, cy + height * 0.36, cz - depth * 0.48),
            (width * 0.46, 0.22, 0.22), "utility", parent)
    if lod == "LOD0":
        for side in (-1, 1):
            box(ctx, lod, f"{prefix}__BlastDoor_{side}", (cx + side * width * 0.44, cy, cz - depth * 0.48),
                (width * 0.12, height * 0.86, 0.34), "warm_grey", parent)


# ---------------------------------------------------------------------------
# FLUSH HARDPOINT SOCKETS & AUTOMATIC CRADLES (exact data.rs coordinates)
# ---------------------------------------------------------------------------

def k_turret_socket(ctx, lod, definition, frame):
    """K-HP-T: Flush recessed annular dorsal turret bearing."""
    hp_id = definition["id"]
    prefix = f"SLEW__{hp_id}"
    ring(ctx, lod, f"{prefix}__DorsalPanel", (0.0, -0.06, 0.0), 2.35, 1.42, 0.16, "warm_grey", frame, axis="Y", segments=10)
    ring(ctx, lod, f"{prefix}__LowerRace", (0.0, -0.26, 0.0), 1.65, 1.05, 0.24, "dark_steel", frame, axis="Y", segments=10)
    if lod != "LOD2":
        ring(ctx, lod, f"{prefix}__UpperRace", (0.0, -0.14, 0.0), 1.56, 1.02, 0.14, "gunmetal", frame, axis="Y", segments=10)
    if lod == "LOD0":
        for i in range(8):
            a = 2.0 * math.pi * i / 8.0
            box(ctx, lod, f"{prefix}__Tooth_{i}",
                (1.62 * math.cos(a), -0.22, 1.62 * math.sin(a)),
                (0.22, 0.18, 0.24), "hazard" if i == 0 else "gunmetal",
                frame, rotation=Matrix.Rotation(-a, 4, "Y"))


def k_utility_socket(ctx, lod, definition, frame):
    """K-HP-U: Clean flush recessed forward-facing utility docking bay (no dangling arms)."""
    hp_id = definition["id"]
    prefix = f"BAY__{hp_id}"
    hx, hy = 0.96, 0.40
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__Side_{side}", (side * hx, 0.0, 0.18), (0.18, hy * 2.0 + 0.16, 0.42), "warm_grey", frame)
        box(ctx, lod, f"{prefix}__TB_{side}", (0.0, side * hy, 0.18), (hx * 2.0 + 0.18, 0.16, 0.42), "gunmetal", frame)
    box(ctx, lod, f"{prefix}__Backplate", (0.0, 0.0, 0.50), (hx * 1.9, hy * 1.9, 0.22), "dark_steel", frame)
    if lod != "LOD2":
        box(ctx, lod, f"{prefix}__QuickConnect", (0.0, 0.0, 0.34), (0.56, 0.34, 0.20), "utility", frame)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__HazardTrim", (0.0, hy + 0.10, 0.00), (hx * 1.6, 0.08, 0.10), "hazard", frame)


def k_fixed_socket(ctx, lod, definition, frame):
    """K-HP-F: Flush recessed fixed forward weapon bay facing -Z."""
    hp_id = definition["id"]
    prefix = f"FIXED__{hp_id}"
    hx, hy = 0.68, 0.46
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__Rail_{side}", (side * hx, 0.0, 0.24), (0.16, hy * 2.0, 0.65), "warm_grey", frame)
        box(ctx, lod, f"{prefix}__Lip_{side}", (0.0, side * hy, 0.24), (hx * 2.0 + 0.16, 0.14, 0.65), "gunmetal", frame)
    box(ctx, lod, f"{prefix}__Backplate", (0.0, 0.0, 0.58), (hx * 1.85, hy * 1.85, 0.18), "dark_steel", frame)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__Latch", (0.0, hy + 0.08, 0.04), (hx * 1.3, 0.08, 0.12), "hazard", frame)


def k_missile_socket(ctx, lod, definition, frame):
    """K-HP-M: Flush recessed armored missile launcher well facing -Z."""
    hp_id = definition["id"]
    prefix = f"MISSILE__{hp_id}"
    hx, hy = 0.86, 0.56
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__Wall_{side}", (side * hx, 0.0, 0.26), (0.18, hy * 2.0 + 0.14, 0.62), "warm_grey", frame)
        box(ctx, lod, f"{prefix}__Cap_{side}", (0.0, side * hy, 0.26), (hx * 2.0 + 0.18, 0.16, 0.62), "gunmetal", frame)
    box(ctx, lod, f"{prefix}__BlastBack", (0.0, 0.0, 0.58), (hx * 1.85, hy * 1.85, 0.20), "dark_steel", frame)
    if lod != "LOD2":
        box(ctx, lod, f"{prefix}__BlastCollar", (0.0, hy + 0.10, 0.04), (hx * 1.6, 0.10, 0.14), "hazard", frame)


def k_external_socket(ctx, lod, definition, frame):
    """K-HP-E: Universal switchable external hardpoint (Fixed OR Turret slew ring + forward rails)."""
    hp_id = definition["id"]
    prefix = f"EXTERNAL__{hp_id}"
    ring(ctx, lod, f"{prefix}__SlewPlate", (0.0, -0.06, 0.0), 1.85, 1.12, 0.18, "warm_grey", frame, axis="Y", segments=10)
    ring(ctx, lod, f"{prefix}__LowerRace", (0.0, -0.24, 0.0), 1.32, 0.82, 0.22, "dark_steel", frame, axis="Y", segments=10)
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__LockRail_{side}", (side * 1.05, 0.04, 0.0), (0.18, 0.20, 2.20), "gunmetal", frame)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__ModeLatch", (0.0, 0.06, -1.15), (1.40, 0.12, 0.16), "hazard", frame)


def k_socket_for(ctx, lod, definition, frame):
    """Dispatch the matching flush hardpoint socket builder by kind."""
    kind = definition["kind"]
    if kind == "Turret":
        k_turret_socket(ctx, lod, definition, frame)
    elif kind == "Fixed":
        k_fixed_socket(ctx, lod, definition, frame)
    elif kind == "Missile":
        k_missile_socket(ctx, lod, definition, frame)
    elif kind == "External":
        k_external_socket(ctx, lod, definition, frame)
    else:
        k_utility_socket(ctx, lod, definition, frame)


def k_hardpoint_cradles(ctx, lod, parent, definitions, hull_hw, hull_top,
                        sponson_mat="gunmetal", accent="olive", stern_z=None):
    """Build sculpted flush hull-integrated cradles/cheeks/sponsons for non-turret hardpoints.

    Dorsal turrets sit directly flush on the continuous main hull deck (no raised turret humps).
    """
    fixeds = [d for d in definitions if d["kind"] == "Fixed"]
    missiles = [d for d in definitions if d["kind"] == "Missile"]
    utilities = [d for d in definitions if d["kind"] == "Utility"]
    externals = [d for d in definitions if d["kind"] == "External"]

    # 1. Sculpted fixed forward weapon casemates.
    for i, d in enumerate(fixeds):
        x, y, z = d["local_position"]
        side_lbl = "C" if abs(x) < 0.2 else ("L" if x < 0 else "R")
        cx = x * 0.65 if abs(x) > 0.2 else 0.0
        w = max(2.2, abs(x) * 0.85 + 1.8) if abs(x) > 0.2 else 2.6
        box(ctx, lod, f"HULL__FixedCasemate_{side_lbl}_{i}", (cx, y, z + 2.4), (w, 1.8, 3.7), "dark_steel", parent)

    # 3. Sculpted missile cheek pods with armor trim.
    if missiles:
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            sm = [d for d in missiles if d["local_position"][0] * side > 0]
            if not sm:
                continue
            max_z = max(d["local_position"][2] for d in sm)
            tail_z = max_z + 5.8
            for j, d in enumerate(sm):
                x, y, z = d["local_position"]
                in_x = side * (hull_hw * 0.72)
                out_x = x + side * 1.25
                cx = 0.5 * (in_x + out_x)
                w = abs(out_x - in_x)
                pod_len = max(2.6, tail_z - (z + 0.55))
                box(ctx, lod, f"POD_{lbl}__MissilePod_{j}", (cx, y, z + 0.55 + pod_len * 0.5),
                    (w, 1.55, pod_len), sponson_mat, parent)

    # 4. Sculpted utility aft sponsons with tapered fairing caps & side hazard accent.
    if utilities:
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            su = [d for d in utilities if d["local_position"][0] * side > 0]
            if not su:
                continue
            max_z = max(d["local_position"][2] for d in su)
            end_z = stern_z if (stern_z is not None and stern_z > max_z + 2.8) else (max_z + 5.5)
            for j, d in enumerate(su):
                x, y, z = d["local_position"]
                in_x = side * (hull_hw * 0.72)
                out_x = x + side * 1.45
                cx = 0.5 * (in_x + out_x)
                w = abs(out_x - in_x)
                pod_len = max(2.4, end_z - (z + 0.48))
                box(ctx, lod, f"SPONSON_{lbl}__BayPod_{j}", (cx, y, z + 0.48 + pod_len * 0.5),
                    (w, 1.32, pod_len), sponson_mat, parent)
            max_out = max(abs(d["local_position"][0]) for d in su) + 1.45
            avg_y = sum(d["local_position"][1] for d in su) / len(su)
            min_y = min(d["local_position"][1] for d in su) - 0.75
            max_y = max(d["local_position"][1] for d in su) + 0.75
            hx = max(1.4, (max_out - hull_hw * 0.75) * 0.5)
            cx = side * (hull_hw * 0.75 + hx)
            hy = max(1.0, (max_y - min_y) * 0.5)
            loft(ctx, lod, f"SPONSON_{lbl}__AftFairing", [
                {"z": max_z + 0.50, "hx": hx, "hy": hy, "cx": cx, "cy": avg_y, "chamfer": min(0.45, hy * 0.25)},
                {"z": end_z, "hx": hx * 0.92, "hy": hy * 0.92, "cx": cx, "cy": avg_y, "chamfer": min(0.40, hy * 0.25)},
                {"z": end_z + 3.2, "hx": hx * 0.48, "hy": hy * 0.65, "cx": side * (hull_hw * 0.85), "cy": avg_y - 0.2, "chamfer": 0.25},
            ], accent, parent)
            if lod == "LOD0":
                box(ctx, lod, f"SPONSON_{lbl}__OuterTrim", (side * (max_out + 0.06), avg_y, 0.5 * (max_z + end_z)),
                    (0.14, 0.36, max(2.4, end_z - max_z - 0.8)), "hazard", parent)

    # 5. External outrigger weapon booms (for 13.wechselwerk E0..E3).
    if externals:
        for side in (-1, 1):
            lbl = "L" if side < 0 else "R"
            se = [d for d in externals if d["local_position"][0] * side > 0]
            if not se:
                continue
            x = se[0]["local_position"][0]
            y = se[0]["local_position"][1]
            z_min = min(d["local_position"][2] for d in se) - 3.6
            z_max = max(d["local_position"][2] for d in se) + 4.4
            loft(ctx, lod, f"OUTRIGGER_{lbl}__WeaponBoom", [
                {"z": z_min - 2.6, "hx": 1.2, "hy": 0.85, "cx": x, "cy": y - 1.35, "chamfer": 0.28},
                {"z": z_min, "hx": 2.4, "hy": 1.45, "cx": x, "cy": y - 1.48, "chamfer": 0.42},
                {"z": z_max, "hx": 2.4, "hy": 1.45, "cx": x, "cy": y - 1.48, "chamfer": 0.42},
                {"z": z_max + 3.0, "hx": 1.4, "hy": 1.0, "cx": x, "cy": y - 1.35, "chamfer": 0.30},
            ], sponson_mat, parent)
            if lod != "LOD2":
                box(ctx, lod, f"OUTRIGGER_{lbl}__OuterArmor", (x + side * 2.45, y - 1.48, 0.5 * (z_min + z_max)),
                    (0.32, 1.8, (z_max - z_min) * 0.85), "dark_steel", parent)
            k_wing_swept(ctx, lod, parent, f"WING_{lbl}", side,
                         hull_hw * 0.78, abs(x) - 1.4, y - 1.65,
                         z_min + 0.8, z_max - 0.8, z_min + 1.6, z_max - 0.4,
                         1.45, mat="dark_steel", accent_tip=False)


def k_debug_hardpoint(ctx, definition, frame):
    """Separate DEBUG marker + -Z direction arrow (excluded from runtime GLBs)."""
    hp_id = definition["id"]
    mat = definition["debug"]["material"]
    label = definition["debug"]["label"]
    ellipsoid(ctx, "DEBUG", f"DEBUG__{hp_id}__Marker", (0.0, 0.0, 0.0), (0.45, 0.45, 0.45),
              mat, frame, segments=8, rings=4, collection=ctx.debug_collection, role="debug", debug_label=label)
    between(ctx, "DEBUG", f"DEBUG__{hp_id}__ArrowShaft", (0.0, 0.0, -0.35), (0.0, 0.0, -3.40),
            0.10, mat, frame, segments=6, collection=ctx.debug_collection, role="debug", direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hp_id}__ArrowHead"),
        [{"z": -4.25, "hx": 0.04, "hy": 0.04, "chamfer": 0.01}, {"z": -3.40, "hx": 0.30, "hy": 0.30, "chamfer": 0.05}],
        ctx.materials[mat], ctx.debug_collection, frame, ctx.asset_id, "DEBUG", "debug", 0.0,
        direction="-Z", debug_label=label,
    )


def k_coarse_collision(ctx):
    """Build clean coarse AABB collision hulls strictly enveloping all LOD0 parts."""
    bpy.context.view_layer.update()
    root_inv = ctx.root.matrix_world.inverted()
    groups: dict[str, tuple[list[float], list[float]]] = {}

    def bucket_for(name: str) -> str:
        base = name.split("__", 1)[1] if "__" in name else name
        if base.startswith(("BRIDGE__", "SENSOR__", "ISLAND__")):
            return "Bridge"
        if base.startswith(("ENGINE_L", "SPONSON_L", "BOW_JAW_L", "WING_L", "POD_L", "TANK_L", "CARGO_L", "OUTRIGGER_L")):
            return "PortStructure"
        if base.startswith(("ENGINE_R", "SPONSON_R", "BOW_JAW_R", "WING_R", "POD_R", "TANK_R", "CARGO_R", "OUTRIGGER_R")):
            return "StarboardStructure"
        if base.startswith(("TURRET_DECK__", "SLEW__", "TAIL__", "EXTERNAL__", "HANGAR__")):
            return "Superstructure"
        return "MainHull"

    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
            continue
        grp = bucket_for(obj.name)
        lo, hi = groups.setdefault(grp, ([float("inf")] * 3, [float("-inf")] * 3))
        for corner in obj.bound_box:
            pt = root_inv @ (obj.matrix_world @ Vector(corner))
            for i in range(3):
                lo[i] = min(lo[i], pt[i])
                hi[i] = max(hi[i], pt[i])

    pad = 0.25
    for name, (lo, hi) in sorted(groups.items()):
        center = [(lo[i] + hi[i]) * 0.5 for i in range(3)]
        size = [(hi[i] - lo[i]) + 2.0 * pad for i in range(3)]
        components.box(
            f"COL__{ctx.asset_id}__{name}", center, size, None,
            ctx.collision_collection, ctx.root, ctx.asset_id, "COLLISION",
            role="collision", collision_shape="box",
        )


# ---------------------------------------------------------------------------
# KIT EXPANSION (20 elements, docs/ship-design-proposals.md)
# Bow/hull: K-BOW-SPEAR, K-BOW-BLADE, K-BOW-RAM, K-BOW-FORK, K-BOW-BEAK,
#           K-GLACIS, K-DORSAL-SPINE, K-TRENCH-RUN
# Wings:    K-WING-DELTA, K-WING-SICKLE, K-CANARD
# Engines:  K-ENG-RING, K-ENG-QUAD
# Sensors:  K-SENS-DISH, K-SENS-ORB
# Work:     K-CRANE-ARCH, K-CLAMP-CLAW, K-VENT-STACKS, K-PIPE-BUNDLE, K-POD-OUTRIGGER
# All elements are closed solids, no alpha, no thin lattice. Z- is forward;
# bow elements start at ``z0`` and grow toward -Z.
# ---------------------------------------------------------------------------

def k_bow_spear(ctx, lod, parent, prefix, z0, cy, half_w, half_h, length,
                mat="gunmetal", tip_mat="dark_steel"):
    """K-BOW-SPEAR: long pointed spear nose with sensor needle."""
    secs = [
        {"z": z0, "hx": half_w, "hy": half_h, "cy": cy, "chamfer": half_w * 0.18},
        {"z": z0 - length * 0.5, "hx": half_w * 0.46, "hy": half_h * 0.52, "cy": cy, "chamfer": half_w * 0.08},
        {"z": z0 - length * 0.9, "hx": half_w * 0.10, "hy": half_h * 0.14, "cy": cy, "chamfer": 0.03},
    ]
    if lod == "LOD2":
        secs = [secs[0], secs[2]]
    loft(ctx, lod, f"{prefix}__Spear", secs, mat, parent)
    cyl(ctx, lod, f"{prefix}__Needle", (0.0, cy, z0 - length * 0.96), max(0.08, half_w * 0.05),
        length * 0.16, tip_mat, parent, axis="Z", segments=6, radius_top=0.03)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__Keel", (0.0, cy - half_h * 0.55, z0 - length * 0.4),
            (0.22, half_h * 0.34, length * 0.5), tip_mat, parent)


def k_bow_blade(ctx, lod, parent, prefix, z0, y, half_w, length, thickness,
                mat="gunmetal", edge_mat="dark_steel"):
    """K-BOW-BLADE: flat razor-wedge prow plate with armored leading edges."""
    pts = [(-half_w, z0), (half_w, z0), (half_w * 0.12, z0 - length), (-half_w * 0.12, z0 - length)]
    prism(ctx, lod, f"{prefix}__Blade", pts, y, thickness, mat, parent)
    if lod != "LOD2":
        for side in (-1, 1):
            between(ctx, lod, f"{prefix}__Edge_{side}", (side * half_w, y, z0),
                    (side * half_w * 0.12, y, z0 - length), thickness * 0.55, edge_mat, parent, segments=4)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__Spine", (0.0, y + thickness * 0.7, z0 - length * 0.45),
            (half_w * 0.16, thickness * 0.5, length * 0.7), "warm_grey", parent)


def k_bow_ram(ctx, lod, parent, prefix, z0, cy, half_w, half_h, length,
              mat="olive", plate_mat="dark_steel"):
    """K-BOW-RAM: blunt armored ram prow with face plate and ram horns."""
    secs = [
        {"z": z0, "hx": half_w, "hy": half_h, "cy": cy, "chamfer": half_w * 0.14},
        {"z": z0 - length, "hx": half_w * 0.72, "hy": half_h * 0.80, "cy": cy, "chamfer": half_w * 0.12},
    ]
    loft(ctx, lod, f"{prefix}__Ram", secs, mat, parent)
    box(ctx, lod, f"{prefix}__FacePlate", (0.0, cy, z0 - length - 0.2), (half_w * 1.38, half_h * 1.5, 0.5), plate_mat, parent)
    if lod != "LOD2":
        for side in (-1, 1):
            box(ctx, lod, f"{prefix}__Horn_{side}", (side * half_w * 0.62, cy, z0 - length - 1.0),
                (half_w * 0.2, half_h * 0.7, 1.8), plate_mat, parent)


def k_bow_fork(ctx, lod, parent, prefix, z0, cy, half_w, half_h, length,
               mat="gunmetal", gap_mat="dark_steel"):
    """K-BOW-FORK: two armored prongs around a dark central channel."""
    for side in (-1, 1):
        secs = [
            {"z": z0, "hx": half_w * 0.46, "hy": half_h, "cy": cy, "chamfer": half_w * 0.08, "cx": side * half_w * 0.54},
            {"z": z0 - length, "hx": half_w * 0.12, "hy": half_h * 0.5, "cy": cy, "chamfer": 0.05, "cx": side * half_w * 0.32},
        ]
        loft(ctx, lod, f"{prefix}__Prong_{side}", secs, mat, parent)
    box(ctx, lod, f"{prefix}__Channel", (0.0, cy, z0 - length * 0.45), (half_w * 0.34, half_h * 0.7, length * 0.9), gap_mat, parent)


def k_bow_beak(ctx, lod, parent, prefix, z0, cy, half_w, half_h, length, droop,
               mat="steel", tip_mat="dark_steel"):
    """K-BOW-BEAK: drooping hooked nose that dips toward its tip."""
    secs = [
        {"z": z0, "hx": half_w, "hy": half_h, "cy": cy, "chamfer": half_w * 0.15},
        {"z": z0 - length * 0.55, "hx": half_w * 0.55, "hy": half_h * 0.62, "cy": cy - droop * 0.35, "chamfer": half_w * 0.08},
        {"z": z0 - length, "hx": half_w * 0.14, "hy": half_h * 0.28, "cy": cy - droop, "chamfer": 0.04},
    ]
    if lod == "LOD2":
        secs = [secs[0], secs[2]]
    loft(ctx, lod, f"{prefix}__Beak", secs, mat, parent)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__TipGuard", (0.0, cy - droop - half_h * 0.1, z0 - length - 0.05), (half_w * 0.3, half_h * 0.4, 0.4), tip_mat, parent)


def k_glacis_shield(ctx, lod, parent, prefix, z0, y, half_w, length, height,
                    mat="olive", rivet_mat="dark_steel"):
    """K-GLACIS: sloped dorsal armor plate over the bow with rivet row."""
    secs = [
        {"z": z0, "hx": half_w, "hy": height * 0.5, "cy": y + height * 0.5, "chamfer": half_w * 0.1},
        {"z": z0 - length, "hx": half_w * 0.8, "hy": height * 0.12, "cy": y + height * 0.12, "chamfer": half_w * 0.05},
    ]
    loft(ctx, lod, f"{prefix}__Glacis", secs, mat, parent)
    if lod == "LOD0":
        for i in range(5):
            box(ctx, lod, f"{prefix}__Rivet_{i}", (-half_w * 0.6 + i * half_w * 0.3, y + height * 0.9, z0 - length * 0.12),
                (0.3, 0.2, 0.3), rivet_mat, parent)


def k_dorsal_spine(ctx, lod, parent, prefix, x, y, z_center, length, height, width=0.7,
                   mat="dark_steel", crest_mat="warm_grey"):
    """K-DORSAL-SPINE: raised fin-like crest ridge along the back."""
    secs = [
        {"z": z_center - length * 0.5, "hx": width * 0.3, "hy": height * 0.12, "cx": x, "cy": y + height * 0.12, "chamfer": 0.05},
        {"z": z_center - length * 0.1, "hx": width * 0.5, "hy": height * 0.5, "cx": x, "cy": y + height * 0.5, "chamfer": 0.08},
        {"z": z_center + length * 0.5, "hx": width * 0.35, "hy": height * 0.22, "cx": x, "cy": y + height * 0.22, "chamfer": 0.06},
    ]
    if lod == "LOD2":
        secs = [secs[0], secs[2]]
    loft(ctx, lod, f"{prefix}__Spine", secs, mat, parent)
    if lod == "LOD0":
        first_z = z_center - length * 0.5
        crest_z = z_center - length * 0.1
        last_z = z_center + length * 0.5
        for i, fraction in enumerate((-0.28, 0.0, 0.28)):
            z = z_center + length * fraction
            if z <= crest_z:
                blend = (z - first_z) / (crest_z - first_z)
                top_offset = 0.24 + (1.0 - 0.24) * blend
            else:
                blend = (z - crest_z) / (last_z - crest_z)
                top_offset = 1.0 + (0.44 - 1.0) * blend
            # Follow the actual loft crest and embed the lower 0.16*height;
            # constant-Y caps would float above the sloping front/rear sections.
            box(ctx, lod, f"{prefix}__Notch_{i}", (x, y + height * (top_offset - 0.06), z),
                (width * 1.1, height * 0.20, length * 0.12), crest_mat, parent)


def k_trench_run(ctx, lod, parent, prefix, x, y, z_center, width, length,
                 rail_mat="gunmetal", floor_mat="dark_steel", ribs=5):
    """K-TRENCH-RUN: recessed dorsal trench with raised rails and cross ribs."""
    box(ctx, lod, f"{prefix}__Floor", (x, y + 0.12, z_center), (width, 0.24, length), floor_mat, parent)
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__Rail_{side}", (x + side * (width * 0.5 + 0.3), y + 0.4, z_center), (0.6, 0.8, length), rail_mat, parent)
    if lod != "LOD2":
        for i in range(ribs if lod == "LOD0" else 2):
            z = z_center - length * 0.4 + i * (length * 0.8 / max(1, (ribs if lod == "LOD0" else 2) - 1))
            box(ctx, lod, f"{prefix}__Rib_{i}", (x, y + 0.5, z), (width, 0.4, 0.4), rail_mat, parent)


def k_wing_delta(ctx, lod, parent, prefix, side, root_x, tip_x, y, z_lead_root, z_trail_root,
                 thickness, mat="gunmetal", edge_mat="dark_steel"):
    """K-WING-DELTA: broad delta plate with a trailing-edge notch."""
    zt = z_trail_root
    pts = [
        (side * root_x, z_lead_root), (side * tip_x, zt - 0.1 * abs(zt - z_lead_root)),
        (side * tip_x * 0.72, zt), (side * root_x, zt),
    ]
    if side < 0:
        pts = list(reversed(pts))
    prism(ctx, lod, f"{prefix}__Delta", pts, y, thickness, mat, parent)
    if lod != "LOD2":
        between(ctx, lod, f"{prefix}__LeadEdge", (side * root_x, y, z_lead_root),
                (side * tip_x, y, zt - 0.1 * abs(zt - z_lead_root)), thickness * 0.6, edge_mat, parent, segments=4)


def k_wing_sickle(ctx, lod, parent, prefix, side, root_x, tip_x, y, z_root, chord, hook,
                  thickness, mat="pearl", accent="violet"):
    """K-WING-SICKLE: curved crescent wing whose tip hooks forward."""
    pts = [
        (side * root_x, z_root), (side * (root_x + (tip_x - root_x) * 0.55), z_root + chord * 0.15),
        (side * tip_x, z_root - hook), (side * (tip_x - 0.6), z_root + chord * 0.1),
        (side * (root_x + (tip_x - root_x) * 0.4), z_root + chord * 0.75), (side * root_x, z_root + chord),
    ]
    if side < 0:
        pts = list(reversed(pts))
    prism(ctx, lod, f"{prefix}__Sickle", pts, y, thickness, mat, parent)
    if lod == "LOD0":
        box(ctx, lod, f"{prefix}__Stripe", (side * (root_x + (tip_x - root_x) * 0.45), y + thickness * 0.55, z_root + chord * 0.3),
            ((tip_x - root_x) * 0.4, thickness * 0.2, 0.35), accent, parent)


def k_canard_pair(ctx, lod, parent, prefix, z, y, root_x, span, chord, thickness, mat="steel"):
    """K-CANARD: small forward control surfaces."""
    for side in (-1, 1):
        pts = [(side * root_x, z), (side * (root_x + span), z + chord * 0.6), (side * (root_x + span), z + chord), (side * root_x, z + chord)]
        if side < 0:
            pts = list(reversed(pts))
        prism(ctx, lod, f"{prefix}__Canard_{side}", pts, y, thickness, mat, parent)


def k_engine_ring(ctx, lod, parent, prefix, center, radius, length, ring_mat="dark_steel", glow="engine"):
    """K-ENG-RING: ring thruster with floating inner core and four struts."""
    cx, cy, cz = center
    ring(ctx, lod, f"{prefix}__Ring", (cx, cy, cz), radius, radius * 0.72, length, ring_mat, parent, axis="Z", segments=12)
    cyl(ctx, lod, f"{prefix}__Core", (cx, cy, cz + length * 0.1), radius * 0.46, length * 0.6, glow, parent, axis="Z", segments=8)
    if lod != "LOD2":
        for i, (dx, dy) in enumerate(((1, 0), (-1, 0), (0, 1), (0, -1))):
            box(ctx, lod, f"{prefix}__Strut_{i}", (cx + dx * radius * 0.6, cy + dy * radius * 0.6, cz),
                (0.2 + abs(dx) * radius * 0.5, 0.2 + abs(dy) * radius * 0.5, length * 0.3), ring_mat, parent)


def k_engine_quad(ctx, lod, parent, prefix, center, width, height, length, mat="dark_steel", glow="engine"):
    """K-ENG-QUAD: armored block with four nozzles and heat fins."""
    cx, cy, cz = center
    box(ctx, lod, f"{prefix}__Block", (cx, cy, cz), (width, height, length), mat, parent)
    for ix in (-1, 1):
        for iy in (-1, 1):
            cyl(ctx, lod, f"{prefix}__Nozzle_{ix}_{iy}", (cx + ix * width * 0.24, cy + iy * height * 0.24, cz + length * 0.5),
                min(width, height) * 0.19, length * 0.3, glow, parent, axis="Z", segments=8, radius_top=min(width, height) * 0.13)
    if lod == "LOD0":
        for i in range(3):
            box(ctx, lod, f"{prefix}__Fin_{i}", (cx, cy + height * 0.52, cz - length * 0.3 + i * length * 0.3),
                (width * 0.8, 0.2, length * 0.1), "warm_grey", parent)


def k_sensor_dish(ctx, lod, parent, prefix, center, radius, mast_h, mat="warm_grey"):
    """K-SENS-DISH: mast with a cone dish."""
    cx, cy, cz = center
    cyl(ctx, lod, f"{prefix}__Mast", (cx, cy + mast_h * 0.5, cz), radius * 0.14, mast_h, "dark_steel", parent, axis="Y", segments=6)
    cyl(ctx, lod, f"{prefix}__Dish", (cx, cy + mast_h + radius * 0.2, cz), radius * 0.2, radius * 0.4, mat, parent,
        axis="Y", segments=10, radius_top=radius)
    if lod == "LOD0":
        cyl(ctx, lod, f"{prefix}__Feed", (cx, cy + mast_h + radius * 0.6, cz), radius * 0.08, radius * 0.4, "sensor", parent, axis="Y", segments=6)


def k_sensor_orb(ctx, lod, parent, prefix, center, radius, mat="pearl", band="emerald"):
    """K-SENS-ORB: closed sensor sphere with equator band on a short stalk."""
    cx, cy, cz = center
    cyl(ctx, lod, f"{prefix}__Stalk", (cx, cy - radius * 0.7, cz), radius * 0.25, radius * 0.8, "dark_steel", parent, axis="Y", segments=6)
    ellipsoid(ctx, lod, f"{prefix}__Orb", (cx, cy + radius * 0.2, cz), (radius, radius, radius), mat, parent, segments=10, rings=5)
    if lod != "LOD2":
        ring(ctx, lod, f"{prefix}__Band", (cx, cy + radius * 0.2, cz), radius * 1.04, radius * 0.9, radius * 0.18, band, parent, axis="Y", segments=10)


def k_crane_arch(ctx, lod, parent, prefix, center, width, height, depth, mat="signal"):
    """K-CRANE-ARCH: closed box portal crane (two pillars plus bridge beam)."""
    cx, cy, cz = center
    for side in (-1, 1):
        box(ctx, lod, f"{prefix}__Pillar_{side}", (cx + side * width * 0.5, cy + height * 0.5, cz), (width * 0.12, height, depth), mat, parent)
    box(ctx, lod, f"{prefix}__Beam", (cx, cy + height, cz), (width * 1.12, height * 0.14, depth * 1.1), "dark_steel", parent)
    if lod != "LOD2":
        box(ctx, lod, f"{prefix}__Trolley", (cx, cy + height * 0.84, cz), (width * 0.2, height * 0.22, depth * 0.7), "hazard", parent)


def k_clamp_claw(ctx, lod, parent, prefix, z0, cy, spread, length, thickness, mat="rust"):
    """K-CLAMP-CLAW: pair of angled salvage jaws with hinge."""
    for side in (-1, 1):
        rot = Matrix.Rotation(side * 0.28, 4, "Y")
        box(ctx, lod, f"{prefix}__Jaw_{side}", (side * spread, cy, z0 - length * 0.5), (thickness, thickness * 1.3, length), mat, parent, rotation=rot)
        if lod != "LOD2":
            box(ctx, lod, f"{prefix}__Tooth_{side}", (side * (spread - length * 0.12), cy, z0 - length), (thickness * 1.1, thickness * 1.6, thickness * 1.4), "dark_steel", parent)
        cyl(ctx, lod, f"{prefix}__Hinge_{side}", (side * spread * 1.2, cy, z0), thickness * 0.8, thickness * 1.8, "hazard", parent, axis="Y", segments=8)


def k_vent_stacks(ctx, lod, parent, prefix, center, spacing, radius, height, count=3, mat="dark_steel"):
    """K-VENT-STACKS: short exhaust stacks with soot rings (used-universe)."""
    cx, cy, cz = center
    for i in range(count):
        x = cx + (i - (count - 1) * 0.5) * spacing
        cyl(ctx, lod, f"{prefix}__Stack_{i}", (x, cy + height * 0.5, cz), radius, height, mat, parent, axis="Y", segments=8, radius_top=radius * 0.8)
        if lod != "LOD2":
            ring(ctx, lod, f"{prefix}__Cap_{i}", (x, cy + height, cz), radius * 1.0, radius * 0.6, 0.22, "rust", parent, axis="Y", segments=8)


def k_pipe_bundle(ctx, lod, parent, prefix, x, y, z_center, length, radius, mat="dark_steel"):
    """K-PIPE-BUNDLE: three external pipes along Z with clamps."""
    for i, (dx, dy) in enumerate(((0.0, 0.0), (radius * 2.1, 0.0), (radius * 1.05, radius * 1.8))):
        cyl(ctx, lod, f"{prefix}__Pipe_{i}", (x + dx, y + dy + radius, z_center), radius, length, mat if i != 1 else "hazard", parent, axis="Z", segments=6)
    if lod == "LOD0":
        for i in range(3):
            box(ctx, lod, f"{prefix}__Clamp_{i}", (x + radius * 1.05, y + radius * 1.4, z_center - length * 0.35 + i * length * 0.35),
                (radius * 4.2, radius * 3.6, 0.3), "warm_grey", parent)


def k_pod_outrigger(ctx, lod, parent, prefix, side, x, y, z, pylon_len, pod_radius, pod_length, mat="gunmetal"):
    """K-POD-OUTRIGGER: pod hanging on a short pylon at the flank."""
    box(ctx, lod, f"{prefix}__Pylon", (side * (x + pylon_len * 0.5), y, z), (pylon_len, pod_radius * 0.5, pod_length * 0.4), "dark_steel", parent)
    cyl(ctx, lod, f"{prefix}__Pod", (side * (x + pylon_len + pod_radius * 0.6), y, z), pod_radius, pod_length, mat, parent, axis="Z", segments=8, radius_top=pod_radius * 0.55)
    if lod == "LOD0":
        cyl(ctx, lod, f"{prefix}__Glow", (side * (x + pylon_len + pod_radius * 0.6), y, z + pod_length * 0.52), pod_radius * 0.4, 0.2, "engine", parent, axis="Z", segments=8)
