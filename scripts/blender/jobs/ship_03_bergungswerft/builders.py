"""Single-asset stretched recovery shipyard with editable recessed sockets.

No boolean, destructive join or modifier apply is used. Openings are authored
directly from outer/inner loops. Static parts share assembly parents so the
existing exporter can derive runtime meshes by parent+material.
"""
from __future__ import annotations

import importlib.util
import math
from pathlib import Path

import bpy
import bmesh
from mathutils import Matrix, Vector

import components
import previews

_CATALOG_PATH = Path(__file__).resolve().with_name("catalog.py")
_CATALOG_SPEC = importlib.util.spec_from_file_location("ship_03_bergungswerft_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = ("LOD0", "LOD1", "LOD2")
ASSET_ID = "ship.concept.03.bergungswerft"


def _install_preview_helpers():
    """Group-local temporal label/light layout; never change shared files or source."""
    previews.PIXEL_FONT.setdefault("U", [
        "10001", "10001", "10001", "10001", "10001", "10001", "01110",
    ])
    previews.PIXEL_FONT.setdefault("2", [
        "01110", "10001", "00001", "00010", "00100", "01000", "11111",
    ])
    previews.PIXEL_FONT.setdefault("3", [
        "11110", "00001", "00001", "01110", "00001", "00001", "11110",
    ])
    if getattr(previews, "_ship03_recovery_helpers_installed", False):
        return
    original_label = previews._pixel_label
    # Offsets measured against the orthographic debug camera; frames stay fixed.
    offsets = {
        "T0": (1.377, 6.478),
        "U0": (10.011, -1.488),
        "U1": (-9.295, 3.676),
        "U2": (18.166, -9.224),
        "U3": (-9.307, -11.274),
    }

    def laid_out(collection, text, anchor, right, up, backward, pixel, mat):
        dx, dy = offsets.get(text, (0.0, 0.0))
        shifted = anchor + right * (dx * pixel) + up * (dy * pixel)
        return original_label(collection, text, shifted, right, up, backward, pixel * 0.38, mat)

    original_setup = previews._setup_render

    def filled(collection, objects, view, output, width, height):
        result = original_setup(collection, objects, view, output, width, height)
        _, target, _, _, _, max_dim = result
        scale_squared = (max_dim / 5.0) ** 2
        if view == "side":
            previews._add_area(
                collection, "PREVIEW__Ship03SideFill", target,
                Vector((1.0, 0.35, -0.25)), max_dim,
                720.0 * scale_squared, max_dim * 0.95,
            )
            bpy.context.scene.view_settings.exposure = 1.05
        elif view == "three_quarter":
            bpy.context.scene.view_settings.exposure = 0.95
        else:
            bpy.context.scene.view_settings.exposure = 0.85
        return result

    previews._pixel_label = laid_out
    previews._setup_render = filled
    previews._ship03_recovery_helpers_installed = True


_install_preview_helpers()


def _segments(lod: str, full: int, minimum: int = 4) -> int:
    if lod == "LOD0" or lod not in LODS:
        return full
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    return min(minimum, 4)


def _lerp(first: float, second: float, fraction: float) -> float:
    return first + (second - first) * fraction


def _side_name(side: int) -> str:
    return "L" if side < 0 else "R"


def _object_name(ctx, lod: str, name: str, role: str) -> str:
    return ctx.part_name(lod, name) if role == "visible" else ctx.name(name)


def _collection(ctx, lod: str, collection, role: str):
    if collection is not None:
        return collection
    if role == "debug":
        return ctx.debug_collection
    if role == "collision":
        return ctx.collision_collection
    return ctx.lod_collections[lod]


def _box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0,
         rotation=None, collection=None, role="visible", **props):
    return components.box(
        _object_name(ctx, lod, name, role), center, size,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, role=role, bevel=bevel, rotation=rotation, **props,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None,
              axis="Z", segments=8, minimum=4, radius_top=None, bevel=0.0,
              collection=None, role="visible", **props):
    return components.cylinder(
        _object_name(ctx, lod, name, role), center, radius, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments, minimum),
        radius_top=radius_top, role=role, bevel=bevel, **props,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None,
             segments=8, minimum=4, collection=None, role="visible", **props):
    return components.cylinder_between(
        _object_name(ctx, lod, name, role), start, end, radius,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, segments=_segments(lod, segments, minimum), role=role, **props,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None,
          axis="Z", segments=12, minimum=4, bevel=0.0, collection=None,
          role="visible", **props):
    return components.ring(
        _object_name(ctx, lod, name, role), center, outer, inner, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments, minimum),
        role=role, bevel=bevel, **props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0, **props):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel, **props,
    )


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0, **props):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel, **props,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None,
               segments=8, rings=4, collection=None, role="visible", **props):
    return components.ellipsoid(
        _object_name(ctx, lod, name, role), center, scale, ctx.materials[mat],
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments, 6), rings, role, **props,
    )


def _rectangular_frame(ctx, lod, name, parent, hx, hy, z, bar, depth, mat,
                       center_x=0.0, center_y=0.0):
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}",
             (center_x + side * hx, center_y, z),
             (bar, 2.0 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{name}__TopBottom_{side}",
             (center_x, center_y + side * hy, z),
             (2.0 * hx + bar, bar, depth), mat, parent)


def _rectangle_points(hx: float, hy: float, chamfer: float, detailed: bool):
    if not detailed:
        return [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)]
    chamfer = min(chamfer, hx * 0.45, hy * 0.45)
    return [
        (-hx + chamfer, -hy), (hx - chamfer, -hy),
        (hx, -hy + chamfer), (hx, hy - chamfer),
        (hx - chamfer, hy), (-hx + chamfer, hy),
        (-hx, hy - chamfer), (-hx, -hy + chamfer),
    ]


def _radial_panel_loops(hx: float, hz: float, chamfer: float, radius: float, detailed: bool):
    """Match outer/inner vertices by angle so the annulus cannot cover its opening."""
    base = _rectangle_points(hx, hz, chamfer, detailed)
    count = len(base)

    def cross(first, second):
        return first[0] * second[1] - first[1] * second[0]

    angles = (
        [math.pi / count + 2.0 * math.pi * index / count for index in range(count)]
        if detailed else [math.atan2(y, x) for x, y in base]
    )
    outer, inner = [], []
    for angle in angles:
        direction = (math.cos(angle), math.sin(angle))
        inner.append((radius * direction[0], radius * direction[1]))
        hits = []
        for first, second in zip(base, base[1:] + base[:1]):
            edge = (second[0] - first[0], second[1] - first[1])
            denominator = cross(direction, edge)
            if abs(denominator) < 1e-9:
                continue
            distance = cross(first, edge) / denominator
            fraction = cross(first, direction) / denominator
            if distance > 0.0 and -1e-6 <= fraction <= 1.0 + 1e-6:
                hits.append(distance)
        if not hits:
            raise ValueError("Radial panel ray did not intersect its outer loop")
        distance = min(hits)
        outer.append((distance * direction[0], distance * direction[1]))
    return outer, inner


def _annular_panel(ctx, lod: str, name: str, parent, outer, inner, axis: str,
                   center, depth: float, mat: str, **props):
    """Author a manifold panel with a real opening; no boolean or applied modifier."""
    if len(outer) != len(inner) or len(outer) < 4 or depth <= 0.0:
        raise ValueError(f"Invalid annular panel loops for {name}")
    bm = bmesh.new()
    loops = []
    for points, side in ((outer, -1), (outer, 1), (inner, -1), (inner, 1)):
        loop = []
        for a, b in points:
            if axis == "Z":
                co = (center[0] + a, center[1] + b, center[2] + side * depth * 0.5)
            elif axis == "Y":
                co = (center[0] + a, center[1] + side * depth * 0.5, center[2] + b)
            else:
                raise ValueError(f"Unsupported panel axis {axis}")
            loop.append(bm.verts.new(co))
        loops.append(loop)
    outer_front, outer_back, inner_front, inner_back = loops
    for index in range(len(outer)):
        nxt = (index + 1) % len(outer)
        bm.faces.new((outer_front[index], outer_front[nxt], inner_front[nxt], inner_front[index]))
        bm.faces.new((outer_back[nxt], outer_back[index], inner_back[index], inner_back[nxt]))
        bm.faces.new((outer_front[nxt], outer_front[index], outer_back[index], outer_back[nxt]))
        bm.faces.new((inner_front[index], inner_front[nxt], inner_back[nxt], inner_back[index]))
    properties = {
        "bay_integration": "editable_annular_panel_no_boolean",
        "opening": "through_center",
        "source_editability": "separate_part_unapplied_modifiers",
        **props,
    }
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent,
        ctx.materials[mat], ctx.asset_id, "visible", lod, 0.0, properties,
    )


def _validate_job(ctx):
    catalog.validate_job_against_catalog(ctx.job)
    if ctx.asset_id != ASSET_ID or ctx.group != catalog.GROUP:
        raise ValueError(f"Outside single-asset scope: {ctx.group}/{ctx.asset_id}")
    geometry = ctx.job["geometry"]
    if geometry["role"] != "Shipyard" or geometry["variant"] != 2:
        raise ValueError("Builder requires documented Shipyard variant 2")
    if geometry["length"] != 72.0 or ctx.job["baseline_geometry"]["length"] != 54.0:
        raise ValueError("The explicit 72/54 length proposal is required")
    if ctx.job["hardpoint_counts"] != {"Fixed": 0, "Turret": 1, "Missile": 0, "Utility": 4, "External": 0}:
        raise ValueError("The assigned asset requires exact 0F/1T/0M/4U")
    assignments = {item["hardpoint_id"]: item for item in ctx.job["utility_assignments"]}
    if set(assignments) != {f"{ASSET_ID}.U.{index}" for index in range(4)}:
        raise ValueError("Four explicit utility assignments are required")
    for index in (0, 1):
        if assignments[f"{ASSET_ID}.U.{index}"]["role_key"] != "grip_security":
            raise ValueError("U0/U1 must remain grip/security roles")
    for index in (2, 3):
        if assignments[f"{ASSET_ID}.U.{index}"]["role_key"] != "laser_collection":
            raise ValueError("U2/U3 must remain laser/collection roles")
    return geometry, ctx.job["hardpoints"], assignments


def _build_frame(ctx, lod: str, g: dict, parent) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    front = -length * 0.5
    main_start = front + g["nose_length"]
    rear = length * 0.44
    bevel = 0.055 if lod == "LOD0" else (0.022 if lod == "LOD1" else 0.0)
    sections = [
        {"z": front + 0.8, "hx": 0.35, "hy": 0.30, "cy": -height * 0.10, "chamfer": 0.10},
        {"z": main_start, "hx": 1.00, "hy": 0.65, "cy": -height * 0.10, "chamfer": 0.20},
        {"z": -8.0, "hx": 1.25, "hy": 0.85, "cy": -height * 0.10, "chamfer": 0.24},
        {"z": 12.0, "hx": 1.35, "hy": 0.90, "cy": -height * 0.10, "chamfer": 0.25},
        {"z": rear, "hx": 1.00, "hy": 0.75, "cy": -height * 0.10, "chamfer": 0.20},
    ]
    indices = {"LOD0": [0, 1, 2, 3, 4], "LOD1": [0, 1, 3, 4], "LOD2": [0, 1, 4]}[lod]
    _loft(ctx, lod, "FRAME_MID__KeelSpineLoft", [sections[index] for index in indices],
          "gunmetal", parent, bevel)
    spine_sections = [
        {"z": -18.0, "hx": 0.42, "hy": 0.30, "cy": 3.0, "chamfer": 0.10},
        {"z": -6.0, "hx": 0.52, "hy": 0.38, "cy": 3.0, "chamfer": 0.12},
        {"z": 12.0, "hx": 0.52, "hy": 0.38, "cy": 3.0, "chamfer": 0.12},
        {"z": 28.0, "hx": 0.36, "hy": 0.26, "cy": 3.0, "chamfer": 0.08},
    ]
    spine_indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 2, 3], "LOD2": [0, 3]}[lod]
    _loft(ctx, lod, "FRAME_MID__DorsalSpineLoft", [spine_sections[index] for index in spine_indices],
          "dark_steel", parent, bevel * 0.45)

    for side in (-1, 1):
        label = _side_name(side)
        x = side * width * 0.47
        points = [
            (x - 0.28, main_start), (x + 0.28, main_start + 0.8),
            (x + 0.28, rear - 0.8), (x - 0.28, rear),
        ]
        _prism(ctx, lod, f"RAIL_{label}__LongeronPrism", points, -height * 0.09,
               0.55, "warm_grey", parent, bevel * 0.35)
        if lod != "LOD2":
            _between(ctx, lod, f"RAIL_{label}__UtilityConduit",
                     (x, 0.10, main_start), (x, 0.10, rear),
                     0.10, "utility", parent, segments=6)
            accent = [(x - 0.30, main_start + 1.0), (x + 0.30, main_start + 1.0),
                      (x + 0.30, rear - 1.0), (x - 0.30, rear - 1.0)]
            _prism(ctx, lod, f"RAIL_{label}__AccentStrip", accent,
                   -height * 0.09 + 0.30, 0.045, "hazard", parent)

        root_x = side * width * 0.45
        tip_x = side * g["wing_span"] * 0.50
        y = -height * 0.075
        fore = [(root_x, 2.0), (tip_x, 20.0), (tip_x, 20.6), (root_x, 2.6)]
        aft = [(root_x, 8.0), (tip_x, 25.5), (tip_x, 26.1), (root_x, 8.6)]
        _prism(ctx, lod, f"WING_{label}__ForeSparPrism", fore, y, 0.38, "warm_grey", parent, bevel * 0.30)
        _prism(ctx, lod, f"WING_{label}__AftSparPrism", aft, y, 0.38, "warm_grey", parent, bevel * 0.30)
        fractions = {"LOD0": (0.10, 0.30, 0.50, 0.70, 0.90), "LOD1": (0.20, 0.55, 0.90), "LOD2": (0.90,)}[lod]
        for index, fraction in enumerate(fractions):
            x_rib = _lerp(root_x, tip_x, fraction)
            z_fore = _lerp(2.3, 20.3, fraction)
            z_aft = _lerp(8.3, 25.8, fraction)
            _between(ctx, lod, f"WING_{label}__Rib_{index}",
                     (x_rib, y, z_fore), (x_rib, y, z_aft),
                     0.13, "dark_steel", parent, segments=6)
        _between(ctx, lod, f"WING_{label}__TipRail",
                 (tip_x, y, 20.3), (tip_x, y, 25.8),
                 0.18, "dark_steel", parent, segments=8)
        if lod != "LOD2":
            accent = [(root_x, 2.65), (tip_x, 20.65), (tip_x, 20.85), (root_x, 2.85)]
            _prism(ctx, lod, f"WING_{label}__ForeAccent", accent, y + 0.22, 0.045, "hazard", parent)

        # Open utility outrigger: rails surround, but never cross, the bay openings.
        for rail_name, rail_x, rail_y, radius, mat in (
            ("Lower", side * 12.60, 0.30, 0.14, "warm_grey"),
            ("Upper", side * 12.60, 4.50, 0.14, "warm_grey"),
            ("Inner", side * 11.00, 1.55, 0.11, "gunmetal"),
            ("Outer", side * 14.20, 1.55, 0.11, "gunmetal"),
        ):
            _between(ctx, lod, f"UTILITY_RAIL_{label}__{rail_name}",
                     (rail_x, rail_y, 16.5), (rail_x, rail_y, 28.5),
                     radius, mat, parent, segments=6)
        support_zs = (17.0, 25.0, 28.0) if lod == "LOD0" else ((17.0, 28.0) if lod == "LOD1" else (25.0,))
        for index, z in enumerate(support_zs):
            _between(ctx, lod, f"UTILITY_RAIL_{label}__CrossSupport_{index}",
                     (side * width * 0.45, -0.80, z), (side * 14.0, 1.20, z),
                     0.15, "dark_steel", parent, segments=6)

    cross_count = {"LOD0": 6, "LOD1": 4, "LOD2": 2}[lod]
    for index in range(cross_count):
        z = _lerp(main_start, rear, index / max(1, cross_count - 1))
        _between(ctx, lod, f"FRAME_MID__Crossbeam_{index}",
                 (-width * 0.43, -height * 0.10, z), (width * 0.43, -height * 0.10, z),
                 0.20, "warm_grey" if index % 2 else "dark_steel", parent, segments=8)
    brace_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(brace_count):
        z0 = _lerp(main_start, rear, index / (brace_count + 1))
        z1 = _lerp(main_start, rear, (index + 1) / (brace_count + 1))
        _between(ctx, lod, f"FRAME_MID__DiagonalBrace_{index}",
                 (-width * 0.40, -height * 0.10, z0), (width * 0.40, 0.0, z1),
                 0.12, "gunmetal", parent, segments=6)

    front_hx, front_hy = 2.0, 1.0
    rear_hx, rear_hy = width * 0.29, height * 0.15
    center_y = -height * 0.07
    for side in (-1, 1):
        points = [
            (side * 0.85, front), (side * 1.45, front),
            (side * width * 0.37, main_start), (side * width * 0.27, main_start),
        ]
        _prism(ctx, lod, f"FRAME_FWD__{'Port' if side < 0 else 'Starboard'}Prong",
               points, center_y, 0.55, "warm_grey", parent, bevel * 0.35)
    _rectangular_frame(ctx, lod, "FRAME_FWD__OpenCradle__FrontFrame", parent,
                       front_hx, front_hy, front + 0.35, 0.22, 0.30, "warm_grey", center_y=center_y)
    if lod != "LOD2":
        _rectangular_frame(ctx, lod, "FRAME_FWD__OpenCradle__RearFrame", parent,
                           rear_hx, rear_hy, main_start, 0.26, 0.34, "gunmetal", center_y=center_y)
    rail_sides = (-1, 1) if lod == "LOD0" else ((1,) if lod == "LOD1" else (-1,))
    for side_x in (-1, 1):
        for side_y in rail_sides:
            _between(ctx, lod, f"FRAME_FWD__CradleRail_{side_x}_{side_y}",
                     (side_x * front_hx, center_y + side_y * front_hy, front + 0.35),
                     (side_x * rear_hx, center_y + side_y * rear_hy, main_start),
                     0.12, "gunmetal", parent, segments=6)

    # Closed armored industrial hull enclosing the internal salvage/recovery bay.
    hull_sections = [
        {"z": front + 0.6, "hx": 2.0, "hy": 1.15, "cy": -height * 0.02, "chamfer": 0.45},
        {"z": main_start, "hx": width * 0.42, "hy": height * 0.34, "cy": height * 0.08, "chamfer": 0.85},
        {"z": 0.0, "hx": width * 0.46, "hy": height * 0.38, "cy": height * 0.10, "chamfer": 0.95},
        {"z": rear * 0.82, "hx": width * 0.45, "hy": height * 0.36, "cy": height * 0.08, "chamfer": 0.90},
        {"z": rear + 0.4, "hx": width * 0.38, "hy": height * 0.28, "cy": height * 0.04, "chamfer": 0.70},
    ]
    if lod == "LOD2":
        hull_sections = [hull_sections[0], hull_sections[2], hull_sections[-1]]
    _loft(ctx, lod, "HULL_SHELL__ClosedBody", hull_sections, "gunmetal", parent, bevel)
    _box(ctx, lod, "HULL_SHELL__KeelPlate", (0.0, -height * 0.30, (main_start + rear) * 0.5),
         (width * 0.78, 0.85, (rear - main_start) * 0.96), "dark_steel", parent, bevel * 0.5)
    _box(ctx, lod, "HULL_SHELL__UpperDeck", (0.0, height * 0.44, (main_start + rear) * 0.5),
         (width * 0.80, 0.65, (rear - main_start) * 0.90), "olive", parent, bevel * 0.5)
    for side in (-1, 1):
        label = _side_name(side)
        _box(ctx, lod, f"HULL_SHELL__SideArmor_{label}",
             (side * width * 0.46, height * 0.06, (main_start + rear) * 0.48),
             (0.75, height * 0.52, (rear - main_start) * 0.86), "gunmetal", parent, bevel * 0.5)
        # Heavy aft salvage/cargo sponsons distinguishing 03 Bergungswerft.
        sx = side * width * 0.40
        _loft(ctx, lod, f"HULL_SHELL__CargoSponson_{label}", [
            {"z": -2.0, "hx": 1.20, "hy": 0.70, "cx": sx, "cy": height * 0.30, "chamfer": 0.28},
            {"z": 8.0, "hx": 1.85, "hy": 1.15, "cx": sx, "cy": height * 0.34, "chamfer": 0.40},
            {"z": rear * 0.88, "hx": 1.65, "hy": 1.00, "cx": sx, "cy": height * 0.32, "chamfer": 0.34},
        ], "olive", parent, bevel * 0.4)
    # Solid armored turret-deck pedestal closing the gap under DORSAL_HULL.
    _loft(ctx, lod, "HULL_SHELL__TurretPedestal", [
        {"z": -10.0, "hx": width * 0.34, "hy": 1.90, "cy": height * 0.62, "chamfer": 0.55},
        {"z": 0.0, "hx": width * 0.36, "hy": 2.20, "cy": height * 0.64, "chamfer": 0.60},
        {"z": 10.0, "hx": width * 0.34, "hy": 1.90, "cy": height * 0.62, "chamfer": 0.55},
    ], "gunmetal", parent, bevel * 0.5)


def _build_dorsal_fairing(ctx, lod: str, g: dict, parent, turret_y: float) -> None:
    segment_count = 2 if lod == "LOD0" else 1
    for range_name, start, end in (("Front", -10.0, -2.65), ("Rear", 2.65, 10.0)):
        for index in range(segment_count):
            z0 = _lerp(start, end, index / segment_count) + (0.025 if index else 0.0)
            z1 = _lerp(start, end, (index + 1) / segment_count) - (0.025 if index + 1 < segment_count else 0.0)
            zc, zlen = (z0 + z1) * 0.5, z1 - z0
            _box(ctx, lod, f"DORSAL_HULL__{range_name}Deck_{index}",
                 (0.0, turret_y, zc), (6.40, 0.16, zlen),
                 "warm_grey" if range_name == "Front" else "gunmetal", parent)
            if lod == "LOD0":
                for side in (-1, 1):
                    _box(ctx, lod, f"DORSAL_HULL__Accent_{_side_name(side)}_{range_name}_{index}",
                         (side * 2.90, turret_y + 0.09, zc), (0.12, 0.035, zlen * 0.90),
                         "hazard", parent)
    for side in (-1, 1):
        label = _side_name(side)
        _box(ctx, lod, f"DORSAL_HULL__SideFairing_{label}",
             (side * 3.10, turret_y, 0.0), (0.20, 0.16, 5.20), "warm_grey", parent)
        if lod != "LOD2":
            _between(ctx, lod, f"DORSAL_HULL__LowerRail_{label}",
                     (side * 2.40, 3.0, -7.0), (side * 2.40, 3.0, 7.0),
                     0.13, "gunmetal", parent, segments=6)
    support_zs = (-6.0, 6.0) if lod == "LOD0" else (0.0,)
    for z in support_zs:
        top_z = z * 0.45 if lod == "LOD0" else 0.0
        for side in (-1, 1):
            _between(ctx, lod, f"DORSAL_HULL__SlopedSupport_{_side_name(side)}_{z}",
                     (side * 2.40, 3.0, z), (side * 2.40, turret_y - 0.14, top_z),
                     0.15, "dark_steel", parent, segments=6)
        if lod != "LOD2":
            _between(ctx, lod, f"DORSAL_HULL__BaseCrossbeam_{z}",
                     (-2.40, 3.0, z), (2.40, 3.0, z),
                     0.16, "dark_steel", parent, segments=6)


def _build_bridge(ctx, lod: str, parent) -> None:
    """Wide, low-profile armored salvage-control bunker integrated into the hull."""
    bevel = 0.045 if lod == "LOD0" else (0.018 if lod == "LOD1" else 0.0)
    pedestal = [
        {"z": -2.5, "hx": 1.90, "hy": 0.25, "cy": 0.15, "chamfer": 0.18},
        {"z": 2.5, "hx": 1.95, "hy": 0.25, "cy": 0.15, "chamfer": 0.18},
    ]
    _loft(ctx, lod, "BRIDGE__Pedestal", pedestal, "dark_steel", parent, bevel)
    sections = [
        {"z": -2.7, "hx": 1.85, "hy": 0.58, "cy": 1.15, "chamfer": 0.22},
        {"z": -1.6, "hx": 2.30, "hy": 0.78, "cy": 1.15, "chamfer": 0.30},
        {"z": 1.6, "hx": 2.30, "hy": 0.78, "cy": 1.15, "chamfer": 0.30},
        {"z": 2.5, "hx": 1.80, "hy": 0.58, "cy": 1.15, "chamfer": 0.22},
    ]
    indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 1, 3], "LOD2": [0, 3]}[lod]
    _loft(ctx, lod, "BRIDGE__ArmoredCab", [sections[index] for index in indices],
          "warm_grey", parent, bevel)
    _box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, 1.30, -2.74),
         (3.25, 0.28, 0.12), "sensor", parent)
    if lod != "LOD2":
        _box(ctx, lod, "BRIDGE__ViewportBrow", (0.0, 1.60, -2.76),
             (3.55, 0.16, 0.20), "gunmetal", parent, bevel * 0.35)
        _box(ctx, lod, "BRIDGE__ViewportLowerArmor", (0.0, 0.96, -2.76),
             (3.40, 0.16, 0.18), "dark_steel", parent)
    _box(ctx, lod, "BRIDGE__Roof", (0.0, 2.02, 0.10),
         (4.10, 0.18, 3.60), "gunmetal", parent, bevel * 0.40)
    if lod == "LOD0":
        _box(ctx, lod, "BRIDGE__RoofAccent", (0.0, 2.13, 0.10),
             (0.46, 0.035, 3.10), "hazard", parent)
    if lod != "LOD2":
        for side in (-1, 1):
            _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 2.26, 1.15, 0.0),
                 (0.20, 1.15, 3.30), "dark_steel", parent, bevel * 0.30)
    if lod != "LOD2":
        _box(ctx, lod, "BRIDGE__AccessDoorFrame", (0.0, 1.15, 2.53),
             (1.70, 1.20, 0.14), "gunmetal", parent)
    _box(ctx, lod, "BRIDGE__AccessDoor", (0.0, 1.15, 2.63),
         (1.38, 1.00, 0.12), "utility", parent)
    rung_count = {"LOD0": 3, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(rung_count):
        y = _lerp(0.35, 1.25, index / max(1, rung_count - 1))
        _box(ctx, lod, f"BRIDGE__AccessRung_{index}", (-2.42, y, 0.80),
             (0.16, 0.10, 0.85), "warm_grey", parent)
    if lod != "LOD2":
        _between(ctx, lod, "BRIDGE__AccessRail", (-2.50, 0.25, 0.30),
                 (-2.50, 1.35, 0.30), 0.045, "warm_grey", parent, segments=6)
        _between(ctx, lod, "BRIDGE__AccessRailRear", (-2.50, 0.25, 1.30),
                 (-2.50, 1.35, 1.30), 0.045, "warm_grey", parent, segments=6)
    _cylinder(ctx, lod, "SENSOR__Mast", (0.0, 2.45, 0.40), 0.11, 0.72,
              "dark_steel", parent, axis="Y", segments=8)
    _ellipsoid(ctx, lod, "SENSOR__Head", (0.0, 2.92, 0.40), (0.42, 0.22, 0.50),
               "warm_grey", parent, segments=8, rings=4 if lod == "LOD0" else 3)
    _cylinder(ctx, lod, "SENSOR__Optic", (0.0, 2.92, -0.10), 0.18, 0.12,
              "sensor", parent, segments=12, minimum=6)
    if lod != "LOD2":
        _between(ctx, lod, "SENSOR__Antenna", (0.0, 3.12, 0.40),
                 (0.0, 3.60, 0.40), 0.04, "utility", parent, segments=6)
    if lod == "LOD0":
        _ring(ctx, lod, "SENSOR__DishRim", (0.0, 3.15, 0.55), 0.44, 0.32, 0.08,
              "warm_grey", parent, axis=(0.30, 1.0, -0.20), segments=12)
        for side in (-1, 1):
            _box(ctx, lod, f"SENSOR__RecoveryPod_{side}", (side * 0.40, 2.92, 0.35),
                 (0.22, 0.26, 0.52), "utility", parent)


def _build_propulsion(ctx, lod: str, g: dict, parent) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    radius, engine_length = g["engine_radius"], g["engine_length"]
    for side in (-1, 1):
        label = _side_name(side)
        prefix = f"ENGINE_{label}"
        center = (side * width * 0.32, -height * 0.12, length * 0.5 - engine_length * 0.20)
        x, y, z = center
        _cylinder(ctx, lod, f"{prefix}__Housing", center, radius, engine_length,
                  "dark_steel", parent, segments=12, minimum=6,
                  bevel=0.025 if lod == "LOD0" else 0.0)
        if lod != "LOD2":
            _cylinder(ctx, lod, f"{prefix}__ArmoredSleeve", (x, y, z - 0.80),
                      radius * 1.14, engine_length * 0.65, "gunmetal", parent,
                      segments=12, minimum=6)
            _ring(ctx, lod, f"{prefix}__FrontCollar", (x, y, z - engine_length * 0.5 - 0.03),
                  radius * 1.14, radius * 0.76, 0.22, "hazard", parent,
                  segments=12, minimum=6)
        _ring(ctx, lod, f"{prefix}__NozzleRing", (x, y, z + engine_length * 0.5 + 0.06),
              radius * 1.26, radius * 0.67, 0.34, "warm_grey", parent,
              segments=12, minimum=6)
        _cylinder(ctx, lod, f"{prefix}__Core", (x, y, z + engine_length * 0.5 + 0.22),
                  radius * 0.64, 0.08, "engine", parent, segments=12, minimum=6)
        strut_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
        for index in range(strut_count):
            angle = math.pi * 0.5 * index
            _box(ctx, lod, f"{prefix}__NozzleStrut_{index}",
                 (x + radius * 0.90 * math.cos(angle), y + radius * 0.90 * math.sin(angle), z + engine_length * 0.5 + 0.20),
                 (0.13, 0.13, 0.40), "dark_steel", parent,
                 rotation=Matrix.Rotation(angle, 4, "Z"))
        fin_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
        for index in range(fin_count):
            fin_z = z - engine_length * 0.25 + index * engine_length * 0.40
            _box(ctx, lod, f"{prefix}__CoolingFin_{index}",
                 (x + side * radius * 1.10, y, fin_z),
                 (0.14, radius * 1.45, 0.16), "warm_grey", parent)
        if lod == "LOD0":
            _between(ctx, lod, f"{prefix}__FeedConduit",
                     (x, y + radius * 0.85, z - engine_length * 0.30),
                     (x, y + radius * 1.20, z + engine_length * 0.25),
                     0.09, "utility", parent, segments=6)

    tail_z = length * 0.30
    tail_height = g["tail_height"]
    for side in (-1, 1):
        x = side * 0.80
        _between(ctx, lod, f"TAIL__FinTruss_{side}__Fore",
                 (x, 3.0, tail_z - 1.8), (x, 3.0 + tail_height, tail_z),
                 0.13, "warm_grey", parent, segments=6)
        if lod != "LOD2":
            _between(ctx, lod, f"TAIL__FinTruss_{side}__Rear",
                     (x, 3.0, tail_z + 1.8), (x, 3.0 + tail_height, tail_z),
                     0.13, "warm_grey", parent, segments=6)
        if lod == "LOD0":
            _between(ctx, lod, f"TAIL__FinTruss_{side}__Bottom",
                     (x, 3.0, tail_z - 1.8), (x, 3.0, tail_z + 1.8),
                     0.10, "dark_steel", parent, segments=6)
    _box(ctx, lod, "TAIL__Crossbar", (0.0, 3.0 + tail_height * 0.72, tail_z),
         (2.20, 0.22, 3.0), "gunmetal", parent)
    if lod == "LOD0":
        _box(ctx, lod, "TAIL__Accent", (0.0, 3.0 + tail_height * 0.72 + 0.13, tail_z),
             (0.42, 0.035, 2.60), "hazard", parent)


def _build_cargo(ctx, lod: str, g: dict, parent) -> None:
    # Open CRG rack and four editable material containers (visual stowage only).
    _box(ctx, lod, "INTERNAL__CRG_L_0__Housing", (0.0, -1.35, 5.0),
         (5.80, 0.35, 10.0), "dark_steel", parent, 0.025 if lod == "LOD0" else 0.0)
    ends = ("Front", "Middle", "Rear") if lod == "LOD0" else (("Front", "Rear") if lod == "LOD1" else ())
    for end in ends:
        z = {"Front": 0.0, "Middle": 5.0, "Rear": 10.0}[end]
        _rectangular_frame(ctx, lod, f"INTERNAL__CRG_L_0__RackFrame__{end}Frame", parent,
                           3.10, 1.35, z, 0.15, 0.18, "gunmetal", center_y=-0.45)
    container_count = {"LOD0": 4, "LOD1": 2, "LOD2": 1}[lod]
    positions = [(-1.55, 2.5), (1.55, 2.5), (-1.55, 7.5), (1.55, 7.5)]
    for index in range(container_count):
        x, z = positions[index]
        prefix = f"CARGO__MaterialContainer_{index}"
        _box(ctx, lod, f"{prefix}__Shell", (x, -0.35, z), (2.55, 1.80, 3.60),
             "warm_grey" if index % 2 == 0 else "utility", parent,
             0.035 if lod == "LOD0" else 0.0)
        if lod != "LOD2":
            for end, rib_z in (("Front", z - 1.82), ("Rear", z + 1.82)):
                _box(ctx, lod, f"{prefix}__Rib{end}", (x, -0.35, rib_z),
                     (2.65, 1.90, 0.14), "dark_steel", parent)
        if lod != "LOD2":
            _box(ctx, lod, f"{prefix}__Handle", (x, 0.60, z - 1.90),
                 (0.70, 0.16, 0.12), "hazard", parent)

    for index in range(2):
        x = (index - 0.5) * 8.60
        prefix = f"INTERNAL__GEN_L_{index}"
        _cylinder(ctx, lod, f"{prefix}__Housing", (x, 1.0, 10.5), 0.75, 3.0,
                  "warm_grey", parent, segments=10, minimum=6,
                  bevel=0.02 if lod == "LOD0" else 0.0)
        if lod != "LOD2":
            _ring(ctx, lod, f"{prefix}__FrontRing", (x, 1.0, 8.95), 0.86, 0.56, 0.16,
                  "utility", parent, segments=10, minimum=6)
        if lod != "LOD2":
            _box(ctx, lod, f"{prefix}__Status", (x, 1.78, 10.5), (0.42, 0.08, 1.40),
                 "utility", parent)

    _box(ctx, lod, "INTERNAL__CAP_L_0__Housing", (0.0, 2.20, 13.5),
         (2.00, 1.40, 3.00), "dark_steel", parent, 0.03 if lod == "LOD0" else 0.0)
    _box(ctx, lod, "INTERNAL__CAP_L_0__Status", (0.0, 2.94, 13.5),
         (1.20, 0.08, 1.80), "utility", parent)
    if lod == "LOD0":
        for side in (-1, 1):
            _cylinder(ctx, lod, f"INTERNAL__CAP_L_0__Cell_{side}",
                      (side * 0.55, 2.20, 13.5), 0.20, 2.40,
                      "warm_grey", parent, segments=6)

    _loft(ctx, lod, "INTERNAL__ENG_L_0__Housing", [
        {"z": 25.5, "hx": 1.20, "hy": 0.85, "cy": -0.80, "chamfer": 0.20},
        {"z": 29.5, "hx": 1.20, "hy": 0.85, "cy": -0.80, "chamfer": 0.20},
    ], "dark_steel", parent, 0.03 if lod == "LOD0" else 0.0)
    _box(ctx, lod, "INTERNAL__ENG_L_0__Status", (0.0, 0.10, 27.5),
         (1.20, 0.08, 2.20), "engine", parent)

    _loft(ctx, lod, "INTERNAL__MIN_M_0__Housing", [
        {"z": -9.5, "hx": 1.55, "hy": 0.95, "cy": 1.0, "chamfer": 0.22},
        {"z": -5.5, "hx": 1.80, "hy": 1.10, "cy": 1.0, "chamfer": 0.24},
    ], "gunmetal", parent, 0.03 if lod == "LOD0" else 0.0)
    if lod != "LOD2":
        _box(ctx, lod, "INTERNAL__MIN_M_0__AccessPanel", (0.0, 2.13, -7.5),
             (1.60, 0.10, 2.20), "utility", parent)
    _cylinder(ctx, lod, "INTERNAL__MIN_M_0__SensorOptic", (0.0, 1.0, -9.58),
              0.30, 0.12, "sensor", parent, segments=10, minimum=6)
    if lod != "LOD2":
        for side in (-1, 1):
            _box(ctx, lod, f"INTERNAL__MIN_M_0__FeedPort_{side}",
                 (side * 1.45, 1.0, -6.0), (0.30, 0.42, 0.50), "utility", parent)


def _build_role_systems(ctx, lod: str, g: dict, parent) -> None:
    for side in (-1, 1):
        label = _side_name(side)
        prefix = f"ROLE_LASER_{label}"
        x, y, z = side * 4.80, -0.20, -27.0
        _cylinder(ctx, lod, f"{prefix}__EmitterHousing", (x, y, z), 0.72, 2.80,
                  "dark_steel", parent, segments=10, minimum=6,
                  bevel=0.02 if lod == "LOD0" else 0.0)
        if lod != "LOD2":
            _cylinder(ctx, lod, f"{prefix}__ArmoredSleeve", (x, y, z + 0.45), 0.88, 1.50,
                      "gunmetal", parent, segments=10, minimum=6)
        _ring(ctx, lod, f"{prefix}__OpticBezel", (x, y, z - 1.45), 0.86, 0.50, 0.22,
              "warm_grey", parent, segments=12, minimum=6)
        _cylinder(ctx, lod, f"{prefix}__OpticLens", (x, y, z - 1.60), 0.46, 0.10,
                  "sensor", parent, segments=12, minimum=6)
        if lod != "LOD2":
            _box(ctx, lod, f"{prefix}__PowerConnector", (x, y + 0.72, z + 0.80),
                 (0.42, 0.30, 0.70), "utility", parent)
            _box(ctx, lod, f"{prefix}__EnergyStatus", (x, y + 0.90, z + 0.80),
                 (0.20, 0.06, 0.42), "engine", parent)
        # Open collector lips: no teeth, drill, cutting wheel or rotating tool.
        for token, center, size, mat in (
            ("Left", (x - 0.82, y - 0.60, z - 3.00), (0.16, 0.18, 2.20), "warm_grey"),
            ("Right", (x + 0.82, y - 0.60, z - 3.00), (0.16, 0.18, 2.20), "warm_grey"),
            ("Bottom", (x, y - 0.60, z -4.05), (1.80, 0.18, 0.16), "utility"),
        ):
            _box(ctx, lod, f"{prefix}__CollectorLip{token}", center, size, mat, parent)
        if lod != "LOD2":
            _between(ctx, lod, f"{prefix}__CollectorThroatLeft",
                     (x - 0.82, y - 0.60, z - 4.05), (x - 0.55, y - 0.20, z - 1.80),
                     0.09, "utility", parent, segments=6)
            _between(ctx, lod, f"{prefix}__CollectorThroatRight",
                     (x + 0.82, y - 0.60, z - 4.05), (x + 0.55, y - 0.20, z - 1.80),
                     0.09, "utility", parent, segments=6)
        radiator_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
        for index in range(radiator_count):
            _box(ctx, lod, f"{prefix}__Radiator_{index}",
                 (x + side * 0.88, y + 0.15, z + 0.20 + index * 0.55),
                 (0.12, 0.95, 0.16), "warm_grey", parent)
        points = [
            (x, y + 0.40, z + 1.40),
            (side * 6.00, 1.0, -18.0),
            (side * 3.00, 1.0, -10.0),
            (side * 1.45, 1.0, -6.0),
        ]
        feed_segments = {"LOD0": 3, "LOD1": 2, "LOD2": 1}[lod]
        for index in range(feed_segments):
            _between(ctx, lod, f"{prefix}__MaterialFeed_{index}",
                     points[index], points[index + 1], 0.10, "utility", parent, segments=6)

        # Fixed securing clamps integrated into the long forward prongs.
        if lod != "LOD2":
            secure = f"ROLE_SECURE_{label}"
            _between(ctx, lod, f"{secure}__FixedClampRail",
                     (side * 2.80, -0.70, -33.0), (side * 5.60, 0.50, -25.0),
                     0.14, "hazard", parent, segments=6)
            pad_count = {"LOD0": 3, "LOD1": 1, "LOD2": 0}[lod]
            for index in range(pad_count):
                fraction = 0.20 + index * 0.30
                px = _lerp(side * 2.80, side * 5.60, fraction)
                py = _lerp(-0.70, 0.50, fraction)
                pz = _lerp(-33.0, -25.0, fraction)
                _box(ctx, lod, f"{secure}__ClampPad_{index}", (px, py + 0.20, pz),
                     (0.42, 0.28, 0.60), "warm_grey", parent)
    feed_count = {"LOD0": 2, "LOD1": 1, "LOD2": 1}[lod]
    feed_points = [(0.0, 1.0, -5.5), (0.0, 0.80, -1.0), (0.0, 0.20, 0.0)]
    for index in range(feed_count):
        _between(ctx, lod, f"ROLE_COLLECTION__CargoFeed_{index}",
                 feed_points[index], feed_points[index + 1], 0.12, "utility", parent, segments=6)


def _build_workarms(ctx, lod: str, definitions: list[dict], parent) -> None:
    """Two static folded grip/security arms; deliberately no pivots or animation rig."""
    for definition in (item for item in definitions if item["kind"] == "Utility" and item["id"].endswith((".0", ".1"))):
        hp_id = definition["id"]
        index = int(hp_id.rsplit(".", 1)[1])
        side = -1 if index == 0 else 1
        label = _side_name(side)
        hp_x, hp_y, hp_z = definition["local_position"]
        prefix = f"WORKARM__{hp_id}"
        base = (hp_x, hp_y + 2.95, hp_z + 0.40)
        elbow = (side * 11.0, 6.00, 18.70)
        wrist = (side * 8.70, 6.40, 22.30)
        claw = (side * 8.20, 5.90, 20.00)
        _between(ctx, lod, f"{prefix}__UpperArm", base, elbow, 0.22,
                 "hazard", parent, segments=8, minimum=6)
        _between(ctx, lod, f"{prefix}__Forearm", elbow, wrist, 0.18,
                 "warm_grey", parent, segments=8, minimum=6)
        if lod != "LOD2":
            _between(ctx, lod, f"{prefix}__WristLink", wrist, claw, 0.14,
                     "warm_grey", parent, segments=6, minimum=4)
        for joint_index, point in enumerate((base, elbow, wrist)):
            if lod == "LOD2" and joint_index != 0:
                continue
            _cylinder(ctx, lod, f"{prefix}__Joint_{joint_index}", point, 0.30, 0.50,
                      "dark_steel", parent, axis="X", segments=8, minimum=6)
        for side_x in (-1, 1):
            end = (claw[0] + side_x * 0.38, claw[1] - 0.30, claw[2] - 1.40)
            _between(ctx, lod, f"{prefix}__ClawFinger_{side_x}", claw, end, 0.10,
                     "warm_grey", parent, segments=6, minimum=4)
            if lod != "LOD2":
                _box(ctx, lod, f"{prefix}__GripPad_{side_x}", end, (0.28, 0.22, 0.45),
                     "hazard", parent)
        if lod != "LOD2":
            _between(ctx, lod, f"{prefix}__UtilityConduit",
                     (base[0], base[1] + 0.20, base[2]),
                     (elbow[0], elbow[1] + 0.20, elbow[2]),
                     0.055, "utility", parent, segments=6)


def _build_turret_socket(ctx, lod: str, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    prefix = f"SLEW__{hardpoint_id}"
    detailed = lod != "LOD2"
    outer, inner = _radial_panel_loops(3.00, 2.60, 0.42, 1.25, detailed)
    _annular_panel(ctx, lod, f"{prefix}__DorsalPanel", frame, outer, inner, "Y",
                   (0.0, 0.0, 0.0), 0.16, "warm_grey", hardpoint_id=hardpoint_id)
    _ring(ctx, lod, f"{prefix}__RecessLiner", (0.0, -0.36, 0.0), 1.28, 1.18, 0.68,
          "dark_steel", frame, axis="Y", segments=12, minimum=8)
    _ring(ctx, lod, f"{prefix}__LowerRace", (0.0, -0.60, 0.0), 1.18, 0.92, 0.16,
          "gunmetal", frame, axis="Y", segments=12, minimum=8)
    _ring(ctx, lod, f"{prefix}__UpperRace", (0.0, -0.18, 0.0), 1.18, 0.92, 0.14,
          "warm_grey", frame, axis="Y", segments=12, minimum=8)
    if lod != "LOD2":
        _ring(ctx, lod, f"{prefix}__RecessFloor", (0.0, -0.72, 0.0), 1.18, 0.92, 0.10,
              "dark_steel", frame, axis="Y", segments=12, minimum=8)
    tooth_count = {"LOD0": 12, "LOD1": 8, "LOD2": 2}[lod]
    for index in range(tooth_count):
        angle = 2.0 * math.pi * index / tooth_count
        _box(ctx, lod, f"{prefix}__SlewTooth_{index}",
             (1.10 * math.cos(angle), -0.36, 1.10 * math.sin(angle)),
             (0.13, 0.16, 0.18), "hazard" if index == 0 and lod == "LOD0" else "gunmetal",
             frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
    cage_count = {"LOD0": 8, "LOD1": 4, "LOD2": 1}[lod]
    for index in range(cage_count):
        angle = 2.0 * math.pi * index / cage_count
        _box(ctx, lod, f"{prefix}__BearingCage_{index}",
             (0.98 * math.cos(angle), -0.40, 0.98 * math.sin(angle)),
             (0.14, 0.18, 0.14), "warm_grey", frame,
             rotation=Matrix.Rotation(-angle, 4, "Y"))
    _box(ctx, lod, f"{prefix}__EnergyDataConnector", (0.82, -0.52, 0.52),
         (0.30, 0.20, 0.26), "utility", frame)
    if lod != "LOD2":
        _box(ctx, lod, f"{prefix}__DataContact", (0.82, -0.38, 0.52),
             (0.16, 0.07, 0.14), "warm_grey", frame)
    _box(ctx, lod, f"{prefix}__AlignmentMark", (0.0, 0.090, 1.55),
         (0.60, 0.016, 0.14), "hazard", frame)


def _build_utility_socket(ctx, lod: str, definition: dict, assignment: dict, frame) -> None:
    hardpoint_id = definition["id"]
    prefix = f"BAY__{hardpoint_id}"
    detailed = lod != "LOD2"
    outer = _rectangle_points(1.35, 0.44, 0.10, detailed)
    inner = _rectangle_points(0.95, 0.27, 0.06, detailed)
    _annular_panel(ctx, lod, f"{prefix}__Panel", frame, outer, inner, "Z",
                   (0.0, 0.0, 0.0), 0.14, "warm_grey", hardpoint_id=hardpoint_id)
    sleeve_outer = _rectangle_points(1.02, 0.34, 0.07, detailed)
    sleeve_inner = _rectangle_points(0.95, 0.27, 0.06, detailed)
    _annular_panel(ctx, lod, f"{prefix}__RecessWall", frame, sleeve_outer, sleeve_inner, "Z",
                   (0.0, 0.0, 0.40), 0.80, "dark_steel", hardpoint_id=hardpoint_id)
    _box(ctx, lod, f"{prefix}__Backplate", (0.0, 0.0, 0.84),
         (2.04, 0.68, 0.08), "dark_steel", frame)
    for side_x, token in ((-1, "ClampLeft"), (1, "ClampRight")):
        _box(ctx, lod, f"{prefix}__{token}", (side_x * 0.80, 0.0, 0.38),
             (0.12, 0.40, 0.60), "gunmetal", frame)
    rail_y = (-1, 1) if lod == "LOD0" else (-1,)
    rail_x = (-1, 1) if lod != "LOD2" else (-1,)
    for side_x in rail_x:
        for side_y in rail_y:
            _box(ctx, lod, f"{prefix}__GuideRail_{side_x}_{side_y}",
                 (side_x * 0.58, side_y * 0.18, 0.38), (0.08, 0.07, 0.68),
                 "warm_grey", frame)
    _box(ctx, lod, f"{prefix}__EnergyDataConnector", (0.0, -0.20, 0.74),
         (0.36, 0.12, 0.12), "utility", frame)
    _ring(ctx, lod, f"{prefix}__QuickConnect", (-0.38, 0.02, 0.73), 0.18, 0.11, 0.10,
          "utility", frame, segments=10, minimum=6)
    if assignment["role_key"] == "grip_security":
        _box(ctx, lod, f"{prefix}__RoleInterface__SecurityClamp", (0.38, 0.02, 0.73),
             (0.30, 0.26, 0.12), "gunmetal", frame)
        if lod == "LOD0":
            for side_x in (-1, 1):
                _box(ctx, lod, f"{prefix}__RoleInterface__GuideShoe_{side_x}",
                     (side_x * 0.58, 0.0, 0.10), (0.14, 0.30, 0.14), "hazard", frame)
    else:
        _box(ctx, lod, f"{prefix}__RoleInterface__LaserDataBus", (0.38, 0.02, 0.73),
             (0.30, 0.26, 0.12), "utility", frame)
        if lod != "LOD2":
            _ring(ctx, lod, f"{prefix}__RoleInterface__CollectorPort", (0.38, 0.02, 0.64),
                  0.13, 0.08, 0.08, "utility", frame, segments=8, minimum=6)
    _box(ctx, lod, f"{prefix}__RoleKey", (0.0, 0.36, -0.085),
         (0.42, 0.10, 0.025), "hazard", frame)


def _add_debug_marker(ctx, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    label = definition["debug"]["label"]
    material = definition["debug"]["material"]
    index = int(hardpoint_id.rsplit(".", 1)[1])
    arrow_length = 4.50 if definition["kind"] == "Turret" else 3.80 + index * 0.55
    shaft_end = -(arrow_length - 0.70)
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hardpoint_id}__Marker", (0.0, 0.0, 0.0),
               (0.34, 0.34, 0.34), material, frame, segments=8, rings=4,
               collection=ctx.debug_collection, role="debug", debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hardpoint_id}__DirectionArrowShaft",
             (0.0, 0.0, -0.30), (0.0, 0.0, shaft_end), 0.10, material, frame,
             segments=6, collection=ctx.debug_collection, role="debug",
             direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hardpoint_id}__DirectionArrowHead"),
        [
            {"z": -arrow_length, "hx": 0.025, "hy": 0.025, "chamfer": 0.005},
            {"z": shaft_end, "hx": 0.30, "hy": 0.30, "chamfer": 0.05},
        ],
        ctx.materials[material], ctx.debug_collection, frame, ctx.asset_id,
        "DEBUG", "debug", 0.0, direction="-Z", debug_label=label,
    )


def _collision_group(name: str, definitions: list[dict]) -> str:
    base = name[len("LOD0__"):] if name.startswith("LOD0__") else name
    if base.startswith("BAY__"):
        for definition in definitions:
            if definition["kind"] == "Utility" and definition["id"] in base:
                return f"UtilityBay_{definition['id'].rsplit('.', 1)[1]}"
    if base.startswith("SLEW__"):
        return "TurretBay"
    if base.startswith("WORKARM__"):
        return "Workarms"
    if base.startswith("ROLE_"):
        return "RoleSystems"
    if base.startswith(("CARGO__", "INTERNAL__")):
        return "Cargo"
    if base.startswith(("ENGINE_", "TAIL__")):
        return "Propulsion"
    if base.startswith("BRIDGE__") or base.startswith("SENSOR__"):
        return "Bridge"
    return "CenterFrame"


def _build_coarse_collision(ctx, definitions: list[dict]) -> None:
    """Padded assembly AABBs cover every visible LOD0 part and may bridge bays."""
    bpy.context.view_layer.update()
    root_inverse = ctx.root.matrix_world.inverted()
    groups = {}
    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH":
            continue
        group = _collision_group(obj.name, definitions)
        bounds = groups.setdefault(group, {
            "min": Vector((math.inf, math.inf, math.inf)),
            "max": Vector((-math.inf, -math.inf, -math.inf)),
        })
        evaluated, mesh = components.evaluated_mesh(obj)
        try:
            transform = root_inverse @ obj.matrix_world
            for vertex in mesh.vertices:
                point = transform @ vertex.co
                for axis in range(3):
                    bounds["min"][axis] = min(bounds["min"][axis], point[axis])
                    bounds["max"][axis] = max(bounds["max"][axis], point[axis])
        finally:
            components.evaluated_to_mesh_clear(obj, evaluated, mesh)
    if not groups or len(groups) > 16:
        raise ValueError(f"Collision group count outside 1..16: {len(groups)}")
    for name, bounds in sorted(groups.items()):
        padding = 0.12
        center = (bounds["min"] + bounds["max"]) * 0.5
        size = bounds["max"] - bounds["min"] + Vector((padding * 2, padding * 2, padding * 2))
        if any(value <= 0.0 for value in size):
            raise ValueError(f"Invalid collision bounds for {name}: {list(size)}")
        _box(ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, size,
             mat=None, parent=ctx.root, collection=ctx.collision_collection,
             role="collision", collision_shape="box", collision_size=list(size),
             collision_center=list(center))


def _runtime_node_estimate(ctx, lod: str) -> int:
    groups = set()
    for obj in ctx.lod_collections[lod].objects:
        if obj.type != "MESH":
            continue
        parent = obj.parent or ctx.root
        material = obj.data.materials[0].name if obj.data.materials else "NoMaterial"
        groups.add((parent.name, material))
    return len(groups)


def build_recovery_shipyard(ctx) -> None:
    geometry, definitions, assignments = _validate_job(ctx)
    if "debug_utility" not in ctx.materials:
        ctx.materials["debug_utility"] = components.material("NP_DebugUtility", "#4CC9FF", 0.0, 0.4, 0.8)

    # Static parents only; no weapon or arm pivots are created.
    frame = ctx.empty("FRAME", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0.0, 3.60, -14.50))
    propulsion = ctx.empty("PROPULSION", "assembly")
    cargo = ctx.empty("CARGO", "assembly")
    role_systems = ctx.empty("ROLE_SYSTEMS", "assembly")
    workarms = ctx.empty("WORKARMS", "assembly")

    frames = {}
    for definition in definitions:
        hardpoint_frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = hardpoint_frame
        _add_debug_marker(ctx, definition, hardpoint_frame)

    turret = next(item for item in definitions if item["kind"] == "Turret")
    for lod in LODS:
        _build_frame(ctx, lod, geometry, frame)
        _build_dorsal_fairing(ctx, lod, geometry, frame, turret["local_position"][1])
        _build_bridge(ctx, lod, bridge)
        _build_propulsion(ctx, lod, geometry, propulsion)
        _build_cargo(ctx, lod, geometry, cargo)
        _build_role_systems(ctx, lod, geometry, role_systems)
        _build_workarms(ctx, lod, definitions, workarms)
        for definition in definitions:
            hardpoint_frame = frames[definition["id"]]
            if definition["kind"] == "Turret":
                _build_turret_socket(ctx, lod, definition, hardpoint_frame)
            else:
                _build_utility_socket(
                    ctx, lod, definition, assignments[definition["id"]], hardpoint_frame,
                )

    owned_objects = [
        obj
        for collection in (*ctx.lod_collections.values(), ctx.debug_collection, ctx.frames)
        for obj in collection.objects
    ]
    duplicate_suffixes = [
        obj.name for obj in owned_objects
        if len(obj.name.rsplit(".", 1)[-1]) == 3 and obj.name.rsplit(".", 1)[-1].isdigit()
    ]
    if duplicate_suffixes:
        raise ValueError(f"Unexpected duplicate Blender object names: {duplicate_suffixes}")
    estimates = {lod: _runtime_node_estimate(ctx, lod) for lod in LODS}
    if estimates["LOD0"] > ctx.job["performance_working_target"]["lod0_runtime_mesh_nodes"]:
        raise ValueError(f"LOD0 runtime-node working target exceeded: {estimates}")
    _build_coarse_collision(ctx, definitions)
    deviation = ctx.job["length_deviation"]
    ctx.design_features.extend(ctx.job.get("design_features", []))
    ctx.design_features.extend([
        f"Längen-Proposal {deviation['design_length']:g} statt data.rs-Baseline {deviation['baseline_length']:g} World-Einheiten ({deviation['absolute_delta']:+g}, {deviation['percent_delta']:.6f} %); abhängige Werte als catalog_proposal neu abgeleitet.",
        "Editierbares radiales Dorsalpaneel mit tatsächlicher Öffnung und darunterliegendem Slew-Kranz; vier um 0,80 World-Einheiten nach +Z vertiefte Utility-Bays mit eigenen Ringpaneelen und Inneninterfaces. Keine Außenringe oder montierten Waffen.",
        "Laseroptik und offene Sammler mit Materialfluss zum Prozessor/Cargo; zwei oberhalb der Bay-Öffnungen gefaltete Greifarme und feste Bugklemmen. Ausdrücklich keine Bohrer, Fräsköpfe oder Schneidräder.",
        f"Statische Parent+Material-ArbeitsSchätzung der Runtime-Mesh-Nodes: LOD0={estimates['LOD0']}, LOD1={estimates['LOD1']}, LOD2={estimates['LOD2']}; Ziel höchstens etwa 64 in LOD0, kein Spielwert.",
        "Grobe Kollision aus gepolsterten Baugruppen-AABBs über allen sichtbaren LOD0-Teilen; Öffnungen dürfen überbrückt werden. Debug-Geometrie bleibt separat und außerhalb der Runtime-Exporte.",
        "Stil-/Technikreferenz Space Adventure Quellstand 18c7e717c8bccf218556fd0eb0454be7ee34676b; keine Binärimporte, fremden Maßstäbe oder Spielwerte.",
    ])


BUILDERS = {"recovery_shipyard": build_recovery_shipyard}
