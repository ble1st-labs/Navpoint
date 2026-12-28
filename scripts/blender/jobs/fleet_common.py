"""Low-level Blender sculpting, recess, and socket helpers for individual ship builders.

NOT a ship kit: contains only pure geometric helpers (exact belly/top loft stations,
beveled armor ribs, radiator fin banks, intake cowls, shrouded nozzles, flush sockets,
debug frames, and coarse collision boxes).  Every ship defines its own unique hull,
silhouette, proportions, and surface architecture in its own builder function.
"""
from __future__ import annotations

import math

import components
from job_schema import load_expectations
from simulation import load_hardpoints

LODS = ("LOD0", "LOD1", "LOD2")


def hull_scale(ctx) -> float:
    """Resolve stepped hull scale factor for ctx.asset_id (1.0x for Small/Standalone, 1.6x-3.0x for Medium..Capital)."""
    cached = getattr(ctx, "hull_scale", None)
    if cached is not None:
        return float(cached)
    import capsules as caps

    s = caps.ship_scale(ctx.asset_id)
    ctx.hull_scale = s
    return s


def socket_mult(scale: float) -> float:
    """Moderate hardpoint socket/recess growth for larger ship classes."""
    return round(1.0 + 0.40 * max(0.0, float(scale) - 1.0), 3)


def _sv(v, s: float):
    return tuple(float(c) * s for c in v)


def _scale_sections(sections: list[dict], s: float) -> list[dict]:
    if s == 1.0:
        return sections
    out = []
    for sec in sections:
        ns = dict(sec)
        for k in ("z", "cx", "cy", "hx", "hy", "chamfer"):
            if k in ns and ns[k] is not None:
                ns[k] = float(ns[k]) * s
        out.append(ns)
    return out


def seg(lod: str, full: int, minimum: int = 6) -> int:
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    return minimum


def st(z: float, belly_y: float, top_y: float, hx: float, cx: float = 0.0, chamfer: float | None = None) -> dict:
    """Build a loft_z station from exact flat belly_y and dorsal top_y."""
    hy = max(0.15, (top_y - belly_y) * 0.5)
    cy = (belly_y + top_y) * 0.5
    if chamfer is None:
        chamfer = min(hx * 0.30, hy * 0.38)
    return {"z": float(z), "cx": float(cx), "cy": float(cy), "hx": float(hx), "hy": float(hy), "chamfer": float(chamfer)}


def prow_tip(z: float, belly_y: float, top_y: float, hx: float = 0.32, cx: float = 0.0) -> dict:
    """Build a crisp tapered nose tip station so sleek ships end in a pointed/chiseled prow."""
    mid_y = belly_y * 0.65 + top_y * 0.35
    hy = max(0.16, min(0.45, (top_y - belly_y) * 0.16))
    return {
        "z": float(z),
        "cx": float(cx),
        "cy": float(mid_y),
        "hx": float(hx),
        "hy": float(hy),
        "chamfer": float(min(hx * 0.45, hy * 0.45)),
    }


def bow_cap(
    ctx,
    lod: str,
    name: str,
    z_front: float,
    belly_y: float,
    top_y: float,
    hx: float,
    depth: float = 1.6,
    mat: str = "dark_steel",
    accent_mat: str | None = None,
    cx: float = 0.0,
):
    """Sculpted beveled armored bow cap closing blunt industrial/carrier/tanker prows cleanly."""
    mid_y = (belly_y + top_y) * 0.5
    h = max(0.6, top_y - belly_y)
    # Recessed overlap inside the hull nose tapering smoothly forward to a chamfered bumper cap.
    cap_sections = [
        st(z_front - depth, belly_y + h * 0.18, top_y - h * 0.18, max(0.55, hx * 0.68), cx=cx, chamfer=min(hx * 0.22, h * 0.16)),
        st(z_front - depth * 0.35, belly_y + h * 0.06, top_y - h * 0.06, hx * 0.94, cx=cx, chamfer=min(hx * 0.25, h * 0.20)),
        st(z_front + depth * 0.25, belly_y + h * 0.08, top_y - h * 0.08, hx * 0.92, cx=cx, chamfer=min(hx * 0.25, h * 0.20)),
    ]
    loft(ctx, lod, name, cap_sections, mat=mat, bevel=0.04)
    if accent_mat and lod != "LOD2":
        box(
            ctx,
            lod,
            f"{name}__Trim",
            (cx, mid_y, z_front - depth * 0.92),
            (hx * 1.15, max(0.32, h * 0.22), max(0.30, depth * 0.28)),
            mat=accent_mat,
            bevel=0.015,
        )


def pick_sections(full: list[dict], lod: str, keep_lod1=None, keep_lod2=None) -> list[dict]:
    """Keep all hull stations so sockets/recesses keep exact contact across LODs."""
    return full


def loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0, unscaled=False, **props):
    s = 1.0 if unscaled else hull_scale(ctx)
    return components.loft_z(
        ctx.part_name(lod, name),
        _scale_sections(sections, s),
        ctx.materials[mat],
        ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        role="visible",
        bevel=(bevel * s) if lod == "LOD0" else 0.0,
        **props,
    )


def box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0, rotation=None, unscaled=False, **props):
    s = 1.0 if unscaled else hull_scale(ctx)
    return components.box(
        ctx.part_name(lod, name),
        _sv(center, s),
        _sv(size, s),
        ctx.materials[mat],
        ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        role="visible",
        bevel=(bevel * s) if lod == "LOD0" else 0.0,
        rotation=rotation,
        **props,
    )


def cyl(
    ctx,
    lod,
    name,
    center,
    radius,
    depth,
    mat="dark_steel",
    axis="Z",
    segments=12,
    radius_top=None,
    parent=None,
    minimum=6,
    bevel=0.0,
    unscaled=False,
    **props,
):
    s = 1.0 if unscaled else hull_scale(ctx)
    return components.cylinder(
        ctx.part_name(lod, name),
        _sv(center, s),
        float(radius) * s,
        float(depth) * s,
        ctx.materials[mat],
        ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        axis=axis,
        segments=seg(lod, segments, minimum=minimum),
        radius_top=(float(radius_top) * s) if radius_top is not None else None,
        role="visible",
        bevel=(bevel * s) if lod == "LOD0" else 0.0,
        **props,
    )


def ring(
    ctx,
    lod,
    name,
    center,
    outer,
    inner,
    depth,
    mat="dark_steel",
    axis="Y",
    segments=12,
    parent=None,
    minimum=6,
    unscaled=False,
    **props,
):
    s = 1.0 if unscaled else hull_scale(ctx)
    return components.ring(
        ctx.part_name(lod, name),
        _sv(center, s),
        float(outer) * s,
        float(inner) * s,
        float(depth) * s,
        ctx.materials[mat],
        ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        axis=axis,
        segments=seg(lod, segments, minimum=minimum),
        **props,
    )


def prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0, unscaled=False, **props):
    s = 1.0 if unscaled else hull_scale(ctx)
    pts = [(float(px) * s, float(pz) * s) for px, pz in points]
    return components.prism_xz(
        ctx.part_name(lod, name),
        pts,
        float(y) * s,
        float(thickness) * s,
        ctx.materials[mat],
        ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        role="visible",
        bevel=(bevel * s) if lod == "LOD0" else 0.0,
        **props,
    )


def dome(ctx, lod, name, center, scale, mat="sensor", parent=None, segments=12, rings=6, unscaled=False, **props):
    s = 1.0 if unscaled else hull_scale(ctx)
    return components.ellipsoid(
        ctx.part_name(lod, name),
        _sv(center, s),
        _sv(scale, s),
        ctx.materials[mat],
        ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        segments=seg(lod, segments, minimum=6),
        rings=seg(lod, rings, minimum=4),
        role="visible",
        **props,
    )


def mirror_prism(ctx, lod, name, pts_stbd, y, thickness, mat="gunmetal", bevel=0.0, **props):
    prism(ctx, lod, f"{name}Stbd", pts_stbd, y, thickness, mat=mat, bevel=bevel, **props)
    pts_port = list(reversed([(-x, z) for x, z in pts_stbd]))
    prism(ctx, lod, f"{name}Port", pts_port, y, thickness, mat=mat, bevel=bevel, **props)


def mirror_loft(ctx, lod, name, sections_stbd, mat="gunmetal", bevel=0.0, **props):
    loft(ctx, lod, f"{name}Stbd", sections_stbd, mat=mat, bevel=bevel, **props)
    sections_port = [{**s, "cx": -float(s.get("cx", 0.0))} for s in sections_stbd]
    loft(ctx, lod, f"{name}Port", sections_port, mat=mat, bevel=bevel, **props)


def integrated_visor(
    ctx,
    lod,
    name,
    z_front,
    z_rear,
    y_bot,
    y_top,
    hx_front,
    hx_rear,
    glass_mat="sensor",
    brow_mat="dark_steel",
    style=None,
):
    """Scale- and role-tiered integrated bridge visor (fixed superstructure, NOT an escape pod!).

    Window heights are capped in WORLD units (~0.5-1.2u per window slit) regardless of hull_scale,
    so large warships read at true 100-260u scale instead of showing giant scout-sized glass panes.

    - Small (<= 1.05x): flush single cockpit visor.
    - Corvettes / Gunboats (1.05x..1.85x): compact low armored tactical bridge (~3.2-5.5u wide,
      human-scaled narrow viewport slit, low sensor bar).
    - Medium & Industrial (1.85x..2.45x or style='industrial'): crisp armored single-tier bridge
      with narrow mullioned panoramic slit, subtle wing nocks, and sensor bar (max ~12u wide).
    - Large / Capital Warships (> 2.45x, default style): readable two-tier command citadel with
      two thin human-scaled recessed window bands, dark mullions, wing nocks, and elevated sensor bar
      (max ~15u wide for frigates, ~21u for capital warships >= 2.9x — never a single giant windshield).
    - style='cockpit': forces the small flush cockpit canopy on a larger hull (e.g. Glaskanne minimal cockpit core).
    """
    s = hull_scale(ctx)
    if style == "cockpit":
        zc = (z_front + z_rear) * 0.5
        hz = max(0.8, (z_rear - z_front) * 0.5)
        hx = max(0.6, (hx_front + hx_rear) * 0.5)
        hy = max(0.45, (y_top - y_bot) * 0.72)
        dome(ctx, lod, f"{name}Glass", (0.0, y_bot + hy * 0.18, zc), (hx * 0.88, hy, hz), mat=glass_mat, segments=12, rings=6)
        if lod != "LOD2":
            box(ctx, lod, f"{name}Collar", (0.0, y_bot + 0.08, zc), (hx * 1.92, 0.24, hz * 1.96), mat=brow_mat, bevel=0.02)
            box(ctx, lod, f"{name}Spine", (0.0, y_bot + hy * 0.52, z_rear - hz * 0.24), (hx * 0.42, hy * 0.85, hz * 0.95), mat=brow_mat, bevel=0.02)
        return

    if s <= 1.05:
        visor = [
            st(z_front, y_bot, y_bot + (y_top - y_bot) * 0.55, hx_front, chamfer=min(hx_front * 0.28, 0.25)),
            st(z_rear, y_bot + (y_top - y_bot) * 0.15, y_top, hx_rear, chamfer=min(hx_rear * 0.28, 0.30)),
        ]
        loft(ctx, lod, f"{name}Glass", visor, mat=glass_mat, bevel=0.02)
        if lod != "LOD2":
            brow = [
                st(z_front + 0.15, y_top - 0.18, y_top + 0.22, hx_front * 1.06, chamfer=0.18),
                st(z_rear + 0.55, y_top - 0.12, y_top + 0.26, hx_rear * 1.08, chamfer=0.22),
            ]
            loft(ctx, lod, f"{name}Brow", brow, mat=brow_mat, bevel=0.02)
        return

    h = max(0.75, y_top - y_bot)
    dz = max(1.4, z_rear - z_front)
    z_mid = (z_front + z_rear) * 0.5

    if s <= 1.85:
        # Compact low-profile tactical bridge for 55-70u corvettes & gunboats (max ~5.5u world width, ~0.58u slit).
        max_hx_u = 2.75 / s
        w_f = min(hx_front * 0.54, max_hx_u * 0.88)
        w_r = min(hx_rear * 0.58, max_hx_u)
        cap_h = min(h * 0.78, 1.85 / s)
        slit_h = min(cap_h * 0.30, 0.58 / s)
        y_base = y_bot + cap_h * 0.26
        deck = [
            st(z_front - dz * 0.04, y_bot - cap_h * 0.30, y_bot + cap_h * 0.62, w_f, chamfer=min(w_f * 0.28, 0.22)),
            st(z_mid, y_bot - cap_h * 0.30, y_bot + cap_h * 0.94, w_r, chamfer=min(w_r * 0.28, 0.24)),
            st(z_rear + dz * 0.10, y_bot - cap_h * 0.30, y_bot + cap_h * 0.92, w_r * 0.94, chamfer=min(w_r * 0.28, 0.24)),
        ]
        loft(ctx, lod, f"{name}BridgeDeck", deck, mat=brow_mat, bevel=0.02)

        slit = [
            st(z_front - dz * 0.07, y_base, y_base + slit_h, w_f * 1.03, chamfer=min(w_f * 0.22, 0.16)),
            st(z_mid - dz * 0.04, y_base + cap_h * 0.12, y_base + cap_h * 0.12 + slit_h, w_r * 1.03, chamfer=min(w_r * 0.22, 0.18)),
        ]
        loft(ctx, lod, f"{name}Glass", slit, mat=glass_mat, bevel=0.012)

        if lod != "LOD2":
            brow = [
                st(z_front + dz * 0.04, y_bot + cap_h * 0.68, y_bot + cap_h * 0.98, w_f * 0.92, chamfer=min(w_f * 0.20, 0.14)),
                st(z_rear + dz * 0.08, y_bot + cap_h * 0.72, y_bot + cap_h * 1.00, w_r * 0.90, chamfer=min(w_r * 0.20, 0.16)),
            ]
            loft(ctx, lod, f"{name}Brow", brow, mat=brow_mat, bevel=0.012)
            sb_h = min(cap_h * 0.16, 0.28 / s)
            box(
                ctx,
                lod,
                f"{name}SensorBar",
                (0.0, y_bot + cap_h * 0.94 + sb_h * 0.25, z_rear - dz * 0.16),
                (w_r * 0.78, sb_h, dz * 0.18),
                mat="dark_steel",
                bevel=0.01,
            )
        return

    if style == "industrial" or s <= 2.45:
        # Compact single-tier armored industrial/medium bridge with human-scaled slit & subtle wing nocks.
        max_hx_u = 6.0 / s
        w_f = min(hx_front * 0.70, max_hx_u * 0.88)
        w_r = min(hx_rear * 0.76, max_hx_u)
        slit_h = min(h * 0.22, 1.05 / s)
        deck = [
            st(z_front - dz * 0.06, y_bot - h * 0.35, y_bot + h * 0.62, w_f, chamfer=min(w_f * 0.26, 0.28)),
            st(z_mid, y_bot - h * 0.35, y_top + h * 0.08, w_r, chamfer=min(w_r * 0.26, 0.32)),
            st(z_rear + dz * 0.14, y_bot - h * 0.35, y_top + h * 0.10, w_r * 0.96, chamfer=min(w_r * 0.26, 0.32)),
        ]
        loft(ctx, lod, f"{name}BridgeDeck", deck, mat=brow_mat, bevel=0.025)

        y_slit = y_bot + h * 0.34
        slit = [
            st(z_front - dz * 0.09, y_slit, y_slit + slit_h, w_f * 1.03, chamfer=min(w_f * 0.22, 0.20)),
            st(z_mid + dz * 0.02, y_slit + h * 0.10, y_slit + h * 0.10 + slit_h, w_r * 1.03, chamfer=min(w_r * 0.22, 0.22)),
        ]
        loft(ctx, lod, f"{name}Glass", slit, mat=glass_mat, bevel=0.015)

        if lod != "LOD2":
            brow = [
                st(z_front + dz * 0.02, y_top - h * 0.12, y_top + h * 0.18, w_f * 0.96, chamfer=min(w_f * 0.20, 0.20)),
                st(z_rear + dz * 0.12, y_top - h * 0.08, y_top + h * 0.22, w_r * 0.94, chamfer=min(w_r * 0.20, 0.22)),
            ]
            loft(ctx, lod, f"{name}Brow", brow, mat=brow_mat, bevel=0.016)
            for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
                box(
                    ctx,
                    lod,
                    f"{name}Wing{tag}",
                    (side * (w_r * 1.02), y_slit + slit_h * 0.5, z_mid),
                    (max(0.28, w_r * 0.22), slit_h * 1.35, dz * 0.36),
                    mat=brow_mat,
                    bevel=0.014,
                )
            if lod == "LOD0":
                for mx, mtag in ((-0.45, "L"), (0.0, "C"), (0.45, "R")):
                    box(
                        ctx,
                        lod,
                        f"{name}Mullion_{mtag}",
                        (mx * w_f, y_slit + slit_h * 0.5, z_front - dz * 0.10),
                        (max(0.10, 0.26 / s), slit_h * 1.15, max(0.10, 0.28 / s)),
                        mat="dark_steel",
                    )
            sb_h = min(h * 0.22, 0.72 / s)
            box(
                ctx,
                lod,
                f"{name}SensorBar",
                (0.0, y_top + h * 0.14 + sb_h * 0.25, z_rear - dz * 0.10),
                (w_r * 0.88, sb_h, dz * 0.22),
                mat="dark_steel",
                bevel=0.014,
            )
        return

    # Large / Capital Warships (Frigates, Destroyers, Landungsfalke):
    # Prominent stepped 2-tier command citadel, BUT with human-scaled narrow horizontal slits (~1.0-1.2u world)!
    # Frigates/freighters: max ~15.4u wide; capital warships (>= 2.9x): max ~21u wide (8-9% of hull length).
    max_hx_u = (10.5 if s >= 2.9 else 7.7) / s
    w_f = min(hx_front * 0.76, max_hx_u * 0.88)
    w_r = min(hx_rear * 0.80, max_hx_u)
    slit_h1 = min(h * 0.18, 1.18 / s)
    slit_h2 = min(h * 0.16, 0.98 / s)
    base = [
        st(z_front - dz * 0.08, y_bot - h * 0.35, y_bot + h * 0.72, w_f, chamfer=min(w_f * 0.26, 0.28)),
        st(z_mid, y_bot - h * 0.35, y_top + h * 0.32, w_r, chamfer=min(w_r * 0.26, 0.32)),
        st(z_rear + dz * 0.14, y_bot - h * 0.35, y_top + h * 0.36, w_r * 0.96, chamfer=min(w_r * 0.26, 0.32)),
    ]
    loft(ctx, lod, f"{name}BridgeDeck", base, mat=brow_mat, bevel=0.028)

    y_s1 = y_bot + h * 0.30
    visor = [
        st(z_front - dz * 0.11, y_s1, y_s1 + slit_h1, w_f * 1.03, chamfer=min(w_f * 0.22, 0.20)),
        st(z_mid + dz * 0.02, y_s1 + h * 0.08, y_s1 + h * 0.08 + slit_h1, w_r * 1.03, chamfer=min(w_r * 0.22, 0.22)),
    ]
    loft(ctx, lod, f"{name}Glass", visor, mat=glass_mat, bevel=0.015)

    upper_y0 = y_top + h * 0.26
    upper_y1 = y_top + h * 0.82
    upper = [
        st(z_mid - dz * 0.10, upper_y0 - 0.16, upper_y1 - 0.08, w_f * 0.74, chamfer=min(w_f * 0.20, 0.20)),
        st(z_rear + dz * 0.10, upper_y0 - 0.16, upper_y1, w_r * 0.78, chamfer=min(w_r * 0.20, 0.22)),
    ]
    loft(ctx, lod, f"{name}UpperDeck", upper, mat=brow_mat, bevel=0.022)
    y_s2 = upper_y0 + h * 0.14
    loft(ctx, lod, f"{name}UpperGlass", [
        st(z_mid - dz * 0.13, y_s2, y_s2 + slit_h2, w_f * 0.77, chamfer=0.14),
        st(z_mid + dz * 0.20, y_s2 + h * 0.04, y_s2 + h * 0.04 + slit_h2, w_r * 0.80, chamfer=0.16),
    ], mat=glass_mat, bevel=0.012)

    if lod != "LOD2":
        wing_w = max(0.52, w_r * 0.28)
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            box(
                ctx,
                lod,
                f"{name}Wing{tag}",
                (side * (w_r * 0.96 + wing_w * 0.30), y_top + h * 0.10, z_mid + dz * 0.08),
                (wing_w, min(h * 0.28, 1.35 / s), dz * 0.42),
                mat=brow_mat,
                bevel=0.018,
            )
        if lod == "LOD0":
            for mx, mtag in ((-0.52, "L2"), (-0.18, "L1"), (0.18, "R1"), (0.52, "R2")):
                box(
                    ctx,
                    lod,
                    f"{name}MullionLo_{mtag}",
                    (mx * w_f, y_s1 + slit_h1 * 0.5, z_front - dz * 0.12),
                    (max(0.10, 0.30 / s), slit_h1 * 1.15, max(0.10, 0.30 / s)),
                    mat="dark_steel",
                )
        sb_h = min(h * 0.24, 0.95 / s)
        box(
            ctx,
            lod,
            f"{name}SensorBar",
            (0.0, upper_y1 - h * 0.04 + sb_h * 0.30, z_rear - dz * 0.06),
            (w_r * 0.86, sb_h, dz * 0.20),
            mat="dark_steel",
            bevel=0.014,
        )


def radiator_bank(ctx, lod, name, x_abs, y, z_start, z_end, width, height, count=4, fin_mat="dark_steel", base_mat="gunmetal", mirrored=True):
    """Layered thermal radiator housing with louvered fins (LOD0/LOD1) and clean base (LOD2)."""
    z_mid = (z_start + z_end) * 0.5
    length = abs(z_end - z_start)
    sides = ((-1.0, "Port"), (1.0, "Stbd")) if mirrored else ((1.0, ""),)
    for side, tag in sides:
        cx = side * x_abs
        box(ctx, lod, f"{name}Base{tag}", (cx, y, z_mid), (width, height, length), mat=base_mat, bevel=0.03)
        if lod != "LOD2":
            n = count if lod == "LOD0" else max(2, count // 2)
            step = length / (n + 1)
            for i in range(n):
                zf = z_start + step * (i + 1)
                box(ctx, lod, f"{name}Fin{tag}_{i}", (cx + side * width * 0.32, y, zf), (width * 0.55, height * 0.78, step * 0.42), mat=fin_mat, bevel=0.015)


def intake_pair(ctx, lod, name, x_abs, y, z_front, z_rear, width, height, mat="steel", throat_mat="dark_steel"):
    """Beveled armored side intake cowlings with recessed dark throats."""
    for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
        s = [
            st(z_front, y - height * 0.44, y + height * 0.44, width * 0.46, cx=side * x_abs, chamfer=min(width, height) * 0.22),
            st((z_front + z_rear) * 0.5, y - height * 0.52, y + height * 0.52, width * 0.54, cx=side * x_abs, chamfer=min(width, height) * 0.24),
            st(z_rear, y - height * 0.36, y + height * 0.36, width * 0.38, cx=side * x_abs, chamfer=min(width, height) * 0.18),
        ]
        loft(ctx, lod, f"{name}Cowl{tag}", s, mat=mat, bevel=0.03)
        box(ctx, lod, f"{name}Throat{tag}", (side * x_abs, y, z_front + 0.18), (width * 0.64, height * 0.56, 0.52), mat=throat_mat)


def conduit_pair(ctx, lod, name, x_abs, y, z_start, z_end, radius, mat="dark_steel", clamp_mat="hazard", clamps=3):
    """External armored pipe/cable conduit runs with clamp bands (LOD0/LOD1 detail)."""
    if lod == "LOD2":
        return
    z_mid = (z_start + z_end) * 0.5
    length = abs(z_end - z_start)
    for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
        cyl(ctx, lod, f"{name}Pipe{tag}", (side * x_abs, y, z_mid), radius, length, mat=mat, axis="Z", segments=8)
        if lod == "LOD0":
            step = length / (clamps + 1)
            for i in range(clamps):
                zc = z_start + step * (i + 1)
                cyl(ctx, lod, f"{name}Clamp{tag}_{i}", (side * x_abs, y, zc), radius * 1.28, radius * 1.4, mat=clamp_mat, axis="Z", segments=8)


def armor_ribs(ctx, lod, name, y_top, z_positions, half_width, thickness=0.35, depth=1.1, mat="dark_steel"):
    """Transverse beveled deck/hull armor ribs breaking up large flat surfaces."""
    if lod == "LOD2":
        return
    selected = z_positions if lod == "LOD0" else z_positions[::2]
    for i, zc in enumerate(selected):
        box(ctx, lod, f"{name}_{i}", (0.0, y_top, zc), (half_width * 2.0, thickness, depth), mat=mat, bevel=0.02)


def shrouded_engine_pair(ctx, lod, x_abs, y, z, radius, length, shroud_mat="gunmetal", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=14, tag=""):
    """Multi-part shrouded thruster pair: armored housing + collar + tapered nozzle + core glow."""
    for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
        cx = side * x_abs
        cyl(ctx, lod, f"HULL__EngShroud{tag}{label}", (cx, y, z - length * 0.16), radius * 1.12, length * 0.72, mat=shroud_mat, axis="Z", segments=segments)
        cyl(ctx, lod, f"HULL__EngNozzle{tag}{label}", (cx, y, z + length * 0.24), radius * 0.96, length * 0.56, mat=nozzle_mat, axis="Z", segments=segments, radius_top=radius * 0.76)
        cyl(ctx, lod, f"HULL__EngGlow{tag}{label}", (cx, y, z + length * 0.48), radius * 0.58, max(0.30, length * 0.10), mat=glow_mat, axis="Z", segments=segments)
        if lod != "LOD2":
            cyl(ctx, lod, f"HULL__EngCollar{tag}{label}", (cx, y, z + length * 0.12), radius * 1.18, max(0.45, length * 0.14), mat=collar_mat, axis="Z", segments=segments)


def shrouded_engine_single(ctx, lod, x, y, z, radius, length, shroud_mat="gunmetal", nozzle_mat="dark_steel", collar_mat="hazard", glow_mat="engine", segments=16, tag=""):
    cyl(ctx, lod, f"HULL__EngShroud{tag}", (x, y, z - length * 0.16), radius * 1.12, length * 0.72, mat=shroud_mat, axis="Z", segments=segments)
    cyl(ctx, lod, f"HULL__EngNozzle{tag}", (x, y, z + length * 0.24), radius * 0.96, length * 0.56, mat=nozzle_mat, axis="Z", segments=segments, radius_top=radius * 0.76)
    cyl(ctx, lod, f"HULL__EngGlow{tag}", (x, y, z + length * 0.48), radius * 0.60, max(0.32, length * 0.10), mat=glow_mat, axis="Z", segments=segments)
    if lod != "LOD2":
        cyl(ctx, lod, f"HULL__EngCollar{tag}", (x, y, z + length * 0.12), radius * 1.18, max(0.45, length * 0.14), mat=collar_mat, axis="Z", segments=segments)


def bubble_canopy(ctx, lod, z_front, z_rear, y_base, half_width, height, mat="sensor", frame_mat="dark_steel"):
    """Closed opaque glossy fighter bubble canopy with recessed spine fairing & rear cowling."""
    z_mid = (z_front + z_rear) * 0.5
    half_len = (z_rear - z_front) * 0.5
    dome(ctx, lod, "HULL__CanopyGlass", (0.0, y_base + height * 0.36, z_mid), (half_width, height * 0.62, half_len), mat=mat, segments=14, rings=7)
    collar = [
        st(z_front - 0.35, y_base - 0.18, y_base + 0.12, half_width * 0.76, chamfer=0.14),
        st(z_mid, y_base - 0.18, y_base + 0.20, half_width * 1.14, chamfer=0.18),
        st(z_rear + 0.55, y_base - 0.18, y_base + 0.34, half_width * 0.96, chamfer=0.16),
        st(z_rear + 1.65, y_base - 0.18, y_base + 0.10, half_width * 0.52, chamfer=0.12),
    ]
    loft(ctx, lod, "HULL__CanopyFairing", collar, mat=frame_mat, bevel=0.025)


def col_box(ctx, name, center, size, parent=None, state: str = "both", unscaled=False):
    s = 1.0 if unscaled else hull_scale(ctx)
    sc = _sv(center, s)
    ss = _sv(size, s)
    return components.box(
        ctx.name(f"COL__{ctx.asset_id}__{name}"),
        sc,
        ss,
        None,
        ctx.collision_collection,
        parent or ctx.root,
        ctx.asset_id,
        "COLLISION",
        role="collision",
        capsule_state=state,
        collision_shape="box",
        collision_size=list(ss),
        collision_center=list(sc),
    )


def ensure_col_bounds(ctx, pad: float = 0.08):
    """Ensure coarse collision envelops evaluated LOD0 bounds tightly."""
    import bpy
    from mathutils import Vector

    bpy.context.view_layer.update()
    inv = ctx.root.matrix_world.inverted()
    v_min = [math.inf, math.inf, math.inf]
    v_max = [-math.inf, -math.inf, -math.inf]
    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
            continue
        for c in obj.bound_box:
            p = inv @ (obj.matrix_world @ Vector(c))
            for i in range(3):
                v_min[i] = min(v_min[i], p[i])
                v_max[i] = max(v_max[i], p[i])
    c_min = [math.inf, math.inf, math.inf]
    c_max = [-math.inf, -math.inf, -math.inf]
    for obj in ctx.collision_collection.objects:
        if obj.type != "MESH" or obj.get("capsule_state", "both") == "attached":
            continue
        for c in obj.bound_box:
            p = inv @ (obj.matrix_world @ Vector(c))
            for i in range(3):
                c_min[i] = min(c_min[i], p[i])
                c_max[i] = max(c_max[i], p[i])
    if any(v_min[i] < c_min[i] for i in range(3)) or any(v_max[i] > c_max[i] for i in range(3)):
        core = next(
            (o for o in ctx.collision_collection.objects if o.type == "MESH" and "__CoreHull" in o.name),
            None,
        )
        if core is not None:
            core_lo = [math.inf, math.inf, math.inf]
            core_hi = [-math.inf, -math.inf, -math.inf]
            for c in core.bound_box:
                p = inv @ (core.matrix_world @ Vector(c))
                for i in range(3):
                    core_lo[i] = min(core_lo[i], p[i])
                    core_hi[i] = max(core_hi[i], p[i])
            n_lo = [min(core_lo[i], v_min[i] - pad) if v_min[i] < c_min[i] else core_lo[i] for i in range(3)]
            n_hi = [max(core_hi[i], v_max[i] + pad) if v_max[i] > c_max[i] else core_hi[i] for i in range(3)]
            dx = [((n_lo[i] + n_hi[i]) * 0.5) - ((core_lo[i] + core_hi[i]) * 0.5) for i in range(3)]
            sx = [(n_hi[i] - n_lo[i]) / max(1e-4, core_hi[i] - core_lo[i]) for i in range(3)]
            old_c = [(core_lo[i] + core_hi[i]) * 0.5 for i in range(3)]
            for v in core.data.vertices:
                for i in range(3):
                    v.co[i] = old_c[i] + dx[i] + (v.co[i] - old_c[i]) * sx[i]
            core.data.update()
            core["collision_center"] = [(n_lo[i] + n_hi[i]) * 0.5 for i in range(3)]
            core["collision_size"] = [n_hi[i] - n_lo[i] for i in range(3)]
        else:
            lo = [min(v_min[i] - pad, c_min[i]) for i in range(3)]
            hi = [max(v_max[i] + pad, c_max[i]) for i in range(3)]
            col_box(ctx, "BoundsEnvelope", [(lo[i] + hi[i]) * 0.5 for i in range(3)], [max(0.5, hi[i] - lo[i]) for i in range(3)])


def debug_frame(ctx, frame, label: str, material: str = "debug_fixed"):
    mat = ctx.materials.get(material) or ctx.materials["utility"]
    components.ellipsoid(
        ctx.name(f"DEBUG__{frame.name}__Marker"),
        (0.0, 0.0, 0.0),
        (0.32, 0.32, 0.32),
        mat,
        ctx.debug_collection,
        frame,
        ctx.asset_id,
        "DEBUG",
        segments=8,
        rings=4,
        role="debug",
        debug_label=label,
    )
    components.cylinder_between(
        ctx.name(f"DEBUG__{frame.name}__DirectionArrowShaft"),
        (0.0, 0.0, -0.25),
        (0.0, 0.0, -1.95),
        0.06,
        mat,
        ctx.debug_collection,
        frame,
        ctx.asset_id,
        "DEBUG",
        segments=6,
        role="debug",
        direction="-Z",
        debug_label=label,
    )
    components.cylinder(
        ctx.name(f"DEBUG__{frame.name}__DirectionArrowHead"),
        (0.0, 0.0, -2.10),
        0.22,
        0.42,
        mat,
        ctx.debug_collection,
        frame,
        ctx.asset_id,
        "DEBUG",
        axis="-Z",
        segments=6,
        radius_top=0.0,
        role="debug",
        direction="-Z",
        debug_label=label,
    )


def build_socket(ctx, lod: str, frame, kind: str, accent: str = "hazard", scale: float = 1.0):
    """Build a flush recessed hardpoint socket seated inside its hull recess."""
    prefix = f"BAY__{frame.name}"
    s = scale * socket_mult(hull_scale(ctx))
    if kind in ("RotatingTurret", "Turret"):
        segs = 14 if lod == "LOD0" else 8 if lod == "LOD1" else 6
        if lod != "LOD2":
            # Flush recessed armored flange plate + thin accent lip framing the bearing well.
            ring(ctx, lod, f"{prefix}__ArmorPlate", (0.0, -0.09 * s, 0.0), 1.94 * s, 1.54 * s, 0.20 * s, mat="steel", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
            ring(ctx, lod, f"{prefix}__RecessLip", (0.0, -0.07 * s, 0.0), 1.66 * s, 1.38 * s, 0.18 * s, mat=accent, parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
        ring(ctx, lod, f"{prefix}__SlewBearing", (0.0, -0.26 * s, 0.0), 1.38 * s, 0.92 * s, 0.22 * s, mat="dark_steel", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
        if lod == "LOD0":
            ring(ctx, lod, f"{prefix}__SlewTrack", (0.0, -0.18 * s, 0.0), 1.18 * s, 0.98 * s, 0.16 * s, mat="steel", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
        cyl(ctx, lod, f"{prefix}__BayFloor", (0.0, -0.44 * s, 0.0), 1.56 * s, 0.22 * s, mat="dark_steel", parent=frame, axis="Y", segments=segs, minimum=6, unscaled=True)
    elif kind in ("FixedForward", "Fixed"):
        box(ctx, lod, f"{prefix}__Backplate", (0.0, -0.18 * s, 0.42 * s), (1.10 * s, 0.72 * s, 1.15 * s), mat="dark_steel", parent=frame, unscaled=True)
        box(ctx, lod, f"{prefix}__Rail", (0.0, -0.10 * s, -0.05 * s), (0.72 * s, 0.42 * s, 0.75 * s), mat=accent, parent=frame, unscaled=True)
        if lod != "LOD2":
            for side, tag in ((-1.0, "L"), (1.0, "R")):
                box(ctx, lod, f"{prefix}__Cheek_{tag}", (side * 0.48 * s, -0.12 * s, 0.10 * s), (0.16 * s, 0.56 * s, 0.90 * s), mat="steel", parent=frame, unscaled=True)
    elif kind == "Missile":
        box(ctx, lod, f"{prefix}__LauncherBay", (0.0, -0.22 * s, 0.25 * s), (1.45 * s, 0.85 * s, 1.55 * s), mat="dark_steel", parent=frame, unscaled=True)
        box(ctx, lod, f"{prefix}__BlastFrame", (0.0, -0.04 * s, 0.12 * s), (1.18 * s, 0.28 * s, 1.18 * s), mat=accent, parent=frame, unscaled=True)
        if lod != "LOD2":
            for side, tag in ((-1.0, "L"), (1.0, "R")):
                box(ctx, lod, f"{prefix}__Rail_{tag}", (side * 0.62 * s, -0.05 * s, 0.15 * s), (0.14 * s, 0.46 * s, 1.32 * s), mat="dark_steel", parent=frame, unscaled=True)
    elif kind == "Utility":
        box(ctx, lod, f"{prefix}__Backplate", (0.0, -0.30 * s, 0.38 * s), (1.35 * s, 0.88 * s, 1.35 * s), mat="dark_steel", parent=frame, unscaled=True)
        box(ctx, lod, f"{prefix}__QuickConnect", (0.0, -0.16 * s, -0.12 * s), (0.85 * s, 0.50 * s, 0.34 * s), mat=accent, parent=frame, unscaled=True)
        if lod != "LOD2":
            for side, tag in ((-1.0, "L"), (1.0, "R")):
                box(ctx, lod, f"{prefix}__Clamp_{tag}", (side * 0.62 * s, -0.18 * s, -0.05 * s), (0.20 * s, 0.76 * s, 0.46 * s), mat="utility", parent=frame, unscaled=True)
    else:  # External / universal bay
        box(ctx, lod, f"{prefix}__UniversalBay", (0.0, -0.24 * s, 0.10 * s), (1.65 * s, 0.80 * s, 1.65 * s), mat="dark_steel", parent=frame, unscaled=True)
        ring(ctx, lod, f"{prefix}__LockRing", (0.0, 0.14 * s, 0.10 * s), 0.76 * s, 0.50 * s, 0.20 * s, mat=accent, parent=frame, axis="Y", segments=12 if lod == "LOD0" else 6, minimum=6, unscaled=True)


def add_job_hardpoints(ctx, accent: str = "hazard", scale: float = 1.0, per_id_scale: dict | None = None):
    """Add simulation or catalog_proposal hardpoints + debug frames + flush sockets."""
    expectations = load_expectations(ctx.job)
    mode = expectations["hardpoint_mode"]
    if mode == "simulation":
        definitions = load_hardpoints(ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"])
        rules = {r["id"]: r for r in expectations["hardpoints"]}
        if [d["id"] for d in definitions] != [r["id"] for r in expectations["hardpoints"]]:
            raise ValueError(f"{ctx.asset_id}: hardpoint IDs/order differ from Rust simulation")
        for d in definitions:
            frame = ctx.add_hardpoint(d)
            rule = rules[d["id"]]
            dbg = rule.get("debug", {"label": "F0", "material": "debug_fixed"})
            debug_frame(ctx, frame, dbg["label"], dbg["material"])
            s = (per_id_scale or {}).get(d["id"], scale)
            for lod in LODS:
                build_socket(ctx, lod, frame, rule["kind"], accent=accent, scale=s)
    else:
        for rule in expectations["hardpoints"]:
            frame = ctx.add_hardpoint(dict(rule))
            dbg = rule.get("debug", {"label": "U0", "material": "debug_fixed"})
            debug_frame(ctx, frame, dbg["label"], dbg["material"])
            s = (per_id_scale or {}).get(rule["id"], scale)
            for lod in LODS:
                build_socket(ctx, lod, frame, rule["kind"], accent=accent, scale=s)
