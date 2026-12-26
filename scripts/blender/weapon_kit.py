"""Shared mobile-first modular weapon kit (8 reusable base assemblies).

All geometry is authored in +Y up / -Z forward / +X right with shared NP_*
materials and strict LOD0 -> LOD1 (~45%) -> LOD2 (~20%) triangle discipline
for entry-level Android GPUs (Crosscall Core-M6 / Adreno 613, Galaxy A15).
"""
from __future__ import annotations

import math

from mathutils import Matrix

import components

LODS = ("LOD0", "LOD1", "LOD2")


def seg(lod: str, full: int, minimum: int = 5) -> int:
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    if lod == "LOD2":
        return minimum
    return full


def box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0, rotation=None):
    return components.box(
        ctx.part_name(lod, name), center, size, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", bevel=bevel if lod == "LOD0" else 0.0, rotation=rotation,
    )


def cyl(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None,
        axis="Z", segments=8, radius_top=None):
    return components.cylinder(
        ctx.part_name(lod, name), center, radius, depth, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        axis=axis, segments=seg(lod, segments), radius_top=radius_top, role="visible",
    )


def ring(ctx, lod, name, center, outer, inner, depth, mat="warm_grey", parent=None,
         axis="Z", segments=8):
    return components.ring(
        ctx.part_name(lod, name), center, outer, inner, depth, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        axis=axis, segments=seg(lod, segments), role="visible",
    )


def loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", bevel=bevel if lod == "LOD0" else 0.0,
    )


def between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None, segments=6):
    return components.cylinder_between(
        ctx.part_name(lod, name), start, end, radius, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        segments=seg(lod, segments, minimum=4), role="visible",
    )


def ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None, segments=8, rings=4):
    ring_count = rings if lod == "LOD0" else (max(3, rings - 1) if lod == "LOD1" else 3)
    return components.ellipsoid(
        ctx.part_name(lod, name), center, scale, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", segments=seg(lod, segments, minimum=5), rings=ring_count,
    )


def col_box(ctx, name, center, size, parent=None):
    return components.box(
        f"COL__{ctx.asset_id}__{name}", center, size, None,
        ctx.collision_collection, parent or ctx.root, ctx.asset_id, "COLLISION",
        role="collision", collision_shape="box", collision_size=list(size),
        collision_center=list(center),
    )


def col_cyl(ctx, name, center, radius, depth, axis="Y", parent=None, segments=8):
    return components.cylinder(
        f"COL__{ctx.asset_id}__{name}", center, radius, depth, None,
        ctx.collision_collection, parent or ctx.root, ctx.asset_id, "COLLISION",
        axis=axis, segments=segments, role="collision",
        collision_shape="cylinder", collision_radius=radius,
        collision_depth=depth, collision_axis=axis, collision_center=list(center),
    )


# ---------------------------------------------------------------------------
# 8 Reusable Weapon Kit Modules (W-BASE-F/T/M, W-CAP, W-RAD, W-OPT, W-REC, W-IND)
# ---------------------------------------------------------------------------

def w_base_fixed(ctx, lod, mount, width, height, length, accent="utility"):
    """W-BASE-F: Flush rail mount plate for fixed weapons."""
    box(ctx, lod, "BASE__MountPlate", (0.0, -height * 0.48, 0.10),
        (width * 0.86, height * 0.16, length * 0.56), "dark_steel", mount)
    if lod != "LOD2":
        for side in (-1, 1):
            box(ctx, lod, f"BASE__ClampRail_{side}",
                (side * width * 0.36, -height * 0.34, 0.08),
                (width * 0.11, height * 0.20, length * 0.48), "warm_grey", mount)
    if lod == "LOD0":
        box(ctx, lod, "BASE__PowerCoupler", (0.0, -height * 0.18, length * 0.30),
            (width * 0.44, height * 0.28, 0.28), accent, mount)


def w_base_turret(ctx, lod, mount, yaw, radius, height, pitch_offset,
                  accent="warm_grey", prefix="BASE", style="yoke"):
    """W-BASE-T: Low-poly slew pedestal and yaw yoke/collar."""
    cyl(ctx, lod, f"{prefix}__Flange", (0.0, height * 0.36, 0.0),
        radius * 1.02, height * 0.72, "dark_steel", mount, axis="Y", segments=10)
    if lod != "LOD2":
        ring(ctx, lod, f"{prefix}__SlewRing", (0.0, height * 0.82, 0.0),
             radius * 0.94, radius * 0.64, height * 0.32, accent, mount, axis="Y", segments=10)
    if lod == "LOD0":
        for i in range(6):
            a = 2.0 * math.pi * i / 6.0
            box(ctx, lod, f"{prefix}__Lug_{i}",
                (radius * 0.94 * math.cos(a), height * 0.56, radius * 0.94 * math.sin(a)),
                (0.14, 0.16, 0.14), "gunmetal", mount, rotation=Matrix.Rotation(-a, 4, "Y"))

    if style == "low":
        cyl(ctx, lod, "YAW__Collar", (0.0, pitch_offset * 0.35, 0.0),
            radius * 0.74, pitch_offset * 0.70, "gunmetal", yaw, axis="Y", segments=8)
    elif style == "casemate":
        box(ctx, lod, "YAW__TurretNeck", (0.0, pitch_offset * 0.36, 0.15),
            (radius * 1.25, pitch_offset * 0.72, radius * 1.25), "gunmetal", yaw)
        if lod != "LOD2":
            for side in (-1, 1):
                box(ctx, lod, f"YAW__Trunnion_{side}",
                    (side * radius * 0.66, pitch_offset * 0.85, 0.0),
                    (radius * 0.18, pitch_offset * 0.65, radius * 0.52), "dark_steel", yaw)
    elif style == "crane":
        cyl(ctx, lod, "YAW__TurretNeck", (0.0, pitch_offset * 0.28, 0.0),
            radius * 0.68, pitch_offset * 0.56, "gunmetal", yaw, axis="Y", segments=8)
        for side in (-1, 1):
            box(ctx, lod, f"YAW__CraneArm_{side}",
                (side * radius * 0.62, pitch_offset * 0.76, 0.06),
                (radius * 0.22, pitch_offset * 0.92, radius * 0.56), "hazard", yaw)
            if lod == "LOD0":
                between(ctx, lod, f"YAW__HydPiston_{side}",
                        (side * radius * 0.48, pitch_offset * 0.22, -radius * 0.36),
                        (side * radius * 0.52, pitch_offset * 0.96, -radius * 0.04),
                        0.075, "warm_grey", yaw, segments=6)
    else:  # "yoke"
        cyl(ctx, lod, "YAW__TurretNeck", (0.0, pitch_offset * 0.28, 0.0),
            radius * 0.64, pitch_offset * 0.56, "gunmetal", yaw, axis="Y", segments=8)
        for side in (-1, 1):
            box(ctx, lod, f"YAW__Trunnion_{side}",
                (side * radius * 0.62, pitch_offset * 0.74, 0.04),
                (radius * 0.18, pitch_offset * 0.96, radius * 0.48), "dark_steel", yaw)
            if lod == "LOD0":
                between(ctx, lod, f"YAW__Actuator_{side}",
                        (side * radius * 0.50, pitch_offset * 0.22, -radius * 0.32),
                        (side * radius * 0.52, pitch_offset * 0.95, -radius * 0.04),
                        0.055, "warm_grey", yaw, segments=6)


def w_base_missile(ctx, lod, mount, yaw, radius, height, pitch_offset, style="pylon"):
    """W-BASE-M: Swivel pylon or heavy elevating cradle base for Missile 1."""
    cyl(ctx, lod, "BASE__Flange", (0.0, height * 0.38, 0.0),
        radius * 0.98, height * 0.76, "dark_steel", mount, axis="Y", segments=10)
    if lod != "LOD2":
        ring(ctx, lod, "BASE__SlewRing", (0.0, height * 0.84, 0.0),
             radius * 0.90, radius * 0.60, height * 0.28, "hazard", mount, axis="Y", segments=10)
    if style == "pylon":
        box(ctx, lod, "YAW__SwivelPylon", (0.0, pitch_offset * 0.50, 0.06),
            (radius * 0.58, pitch_offset * 0.96, radius * 0.92), "gunmetal", yaw)
        if lod == "LOD0":
            box(ctx, lod, "YAW__LockCollar", (0.0, pitch_offset * 0.86, -0.02),
                (radius * 0.78, 0.16, radius * 0.72), "warm_grey", yaw)
    elif style == "box_yoke":
        box(ctx, lod, "YAW__DeckPlate", (0.0, pitch_offset * 0.22, 0.05),
            (radius * 1.25, pitch_offset * 0.44, radius * 1.25), "gunmetal", yaw)
        for side in (-1, 1):
            box(ctx, lod, f"YAW__CradleArm_{side}",
                (side * radius * 0.68, pitch_offset * 0.70, 0.04),
                (radius * 0.20, pitch_offset * 0.92, radius * 0.58), "dark_steel", yaw)
            if lod == "LOD0":
                between(ctx, lod, f"YAW__ElevRam_{side}",
                        (side * radius * 0.50, pitch_offset * 0.24, -radius * 0.40),
                        (side * radius * 0.58, pitch_offset * 0.92, -radius * 0.06),
                        0.065, "warm_grey", yaw, segments=6)
    else:  # "twin_mast"
        cyl(ctx, lod, "YAW__BaseHub", (0.0, pitch_offset * 0.24, 0.0),
            radius * 0.80, pitch_offset * 0.48, "gunmetal", yaw, axis="Y", segments=8)
        box(ctx, lod, "YAW__CenterMast", (0.0, pitch_offset * 0.88, 0.0),
            (radius * 0.42, pitch_offset * 1.35, radius * 0.72), "dark_steel", yaw)
        if lod != "LOD2":
            box(ctx, lod, "YAW__CrossBar", (0.0, pitch_offset * 0.96, 0.0),
                (radius * 1.48, 0.24, 0.36), "warm_grey", yaw)
        if lod == "LOD0":
            for side in (-1, 1):
                between(ctx, lod, f"YAW__ElevRam_{side}",
                        (side * radius * 0.44, pitch_offset * 0.26, -radius * 0.36),
                        (side * radius * 0.62, pitch_offset * 0.96, -radius * 0.08),
                        0.08, "hazard", yaw, segments=6)


def w_capacitor_pack(ctx, lod, parent, name, center, radius, length, axis="Z", mat="utility"):
    """W-CAP: Energy capacitor drum or cell pack."""
    cyl(ctx, lod, f"{name}__Drum", center, radius, length, mat, parent, axis=axis, segments=8)
    if lod == "LOD0":
        ring(ctx, lod, f"{name}__Band", center, radius * 1.08, radius * 0.88,
             length * 0.24, "warm_grey", parent, axis=axis, segments=8)


def w_radiator_bank(ctx, lod, parent, name, center, size, fin_count=3, axis="Z", mat="dark_steel"):
    """W-RAD: Solid chunky cooling louver bank (no paper-thin sheets)."""
    cx, cy, cz = center
    sx, sy, sz = size
    box(ctx, lod, f"{name}__Base", center, (sx, sy * 0.38, sz), "warm_grey", parent)
    if lod == "LOD2":
        return
    count = fin_count if lod == "LOD0" else max(2, fin_count // 2)
    for i in range(count):
        t = (i / max(1, count - 1) - 0.5) if count > 1 else 0.0
        if axis == "Z":
            pos = (cx, cy + sy * 0.30, cz + t * sz * 0.72)
            fsize = (sx * 0.92, sy * 0.62, max(0.08, sz * 0.14))
        else:
            pos = (cx + t * sx * 0.72, cy + sy * 0.30, cz)
            fsize = (max(0.08, sx * 0.14), sy * 0.62, sz * 0.92)
        box(ctx, lod, f"{name}__Fin_{i}", pos, fsize, mat, parent)


def w_optic_unit(ctx, lod, parent, name, center, scale, style="pod"):
    """W-OPT: Targeting optic, radome drum, or AESA radar plate."""
    cx, cy, cz = center
    sx, sy, sz = scale
    if style == "radome":
        cyl(ctx, lod, f"{name}__Drum", (cx, cy, cz), sx, sy, "warm_grey", parent, axis="Y", segments=10)
        ellipsoid(ctx, lod, f"{name}__Cap", (cx, cy + sy * 0.50, cz),
                  (sx * 0.98, sx * 0.48, sx * 0.98), "warm_grey", parent, segments=10, rings=4)
        if lod != "LOD2":
            box(ctx, lod, f"{name}__Band", (cx, cy - sy * 0.25, cz - sx * 0.92),
                (sx * 0.72, sy * 0.28, 0.08), "sensor", parent)
    elif style == "sphere":
        ellipsoid(ctx, lod, f"{name}__Ball", center, (sx, sy, sz), "warm_grey", parent, segments=10, rings=4)
        cyl(ctx, lod, f"{name}__Lens", (cx, cy, cz - sz * 0.90),
            min(sx, sy) * 0.58, 0.08, "sensor", parent, axis="Z", segments=8)
    elif style == "aesa":
        box(ctx, lod, f"{name}__Frame", center, (sx, sy, sz), "dark_steel", parent)
        box(ctx, lod, f"{name}__Array", (cx, cy, cz - sz * 0.52),
            (sx * 0.82, sy * 0.78, 0.08), "warm_grey", parent)
        if lod == "LOD0":
            box(ctx, lod, f"{name}__Trim", (cx, cy + sy * 0.32, cz - sz * 0.55),
                (sx * 0.68, sy * 0.14, 0.06), "sensor", parent)
    else:  # "pod"
        box(ctx, lod, f"{name}__Pod", center, (sx, sy, sz), "warm_grey", parent)
        if lod != "LOD2":
            box(ctx, lod, f"{name}__Lens", (cx, cy, cz - sz * 0.52),
                (sx * 0.72, sy * 0.55, 0.07), "sensor", parent)


def w_recoil_unit(ctx, lod, parent, name, center, length, radius, mat="warm_grey"):
    """W-REC: Hydraulic recoil piston rod + end collar (pure mechanical, no glow)."""
    cx, cy, cz = center
    cyl(ctx, lod, f"{name}__Rod", (cx, cy, cz), radius, length, mat, parent, axis="Z", segments=6)
    if lod == "LOD0":
        cyl(ctx, lod, f"{name}__Sleeve", (cx, cy, cz + length * 0.22),
            radius * 1.48, length * 0.44, "dark_steel", parent, axis="Z", segments=6)


def w_industrial_guard(ctx, lod, parent, name, center, width, height, depth):
    """W-IND: Chunky Hazard-Orange industrial roll-bar / bumper guard (no corner Z-fighting)."""
    cx, cy, cz = center
    bar = max(0.09, min(width, height) * 0.14)
    post_h = max(bar, height - bar)
    for side in (-1, 1):
        box(ctx, lod, f"{name}__Post_{side}", (cx + side * width * 0.5, cy - bar * 0.5, cz),
            (bar, post_h, bar), "hazard", parent)
    box(ctx, lod, f"{name}__TopBar", (cx, cy + height * 0.5, cz),
        (width + bar, bar, bar), "hazard", parent)
    if lod != "LOD2" and depth > 0.05:
        for side in (-1, 1):
            box(ctx, lod, f"{name}__SideRail_{side}",
                (cx + side * width * 0.5, cy + height * 0.5, cz + bar * 0.5 + depth * 0.5),
                (bar, bar, depth), "hazard", parent)
