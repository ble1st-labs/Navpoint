"""Single-asset stretched repair shipyard with editable recessed sockets.

No boolean, destructive join or modifier apply is used in the editable source.
Annular hull panels are authored directly from outer/inner loops. Static parts
share meaningful parent assemblies so the existing exporter can group only its
temporary duplicates by parent+material.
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
_CATALOG_SPEC = importlib.util.spec_from_file_location("ship_02_reparaturwerft_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = ("LOD0", "LOD1", "LOD2")
ASSET_ID = "ship.concept.02.reparaturwerft"


def _install_preview_label_layout():
    """Add job labels only to the temporal preview, never to source or runtime."""
    if getattr(previews, "_ship_02_repair_label_layout_installed", False):
        return
    previews.PIXEL_FONT.setdefault("U", [
        "10001", "10001", "10001", "10001", "10001", "10001", "01110",
    ])
    previews.PIXEL_FONT.setdefault("2", [
        "01110", "10001", "00001", "00010", "00100", "01000", "11111",
    ])
    original = previews._pixel_label
    offsets = {
        "T0": (-6.0, 8.0), "T1": (6.0, -8.0),
        "U0": (-5.0, -4.0), "U1": (5.0, -4.0), "U2": (-5.0, 5.0),
    }

    def laid_out(collection, text, anchor, right, up, backward, pixel, mat):
        dx, dy = offsets.get(text, (0.0, 0.0))
        # Undo the shared anchor offset, then use small frame-relative offsets.
        frame_anchor = anchor - up * (pixel * 5.0) - right * (pixel * (0.05 / 0.014))
        shifted = (
            frame_anchor + right * (dx * pixel) + up * (dy * pixel)
            + backward * (pixel * 80.0)
        )
        label = original(collection, text, shifted, right, up, backward, pixel * 0.42, mat)
        # Camera-only overlay: no label shadows or secondary-ray artifacts.
        for attribute in ("visible_shadow", "visible_diffuse", "visible_glossy", "visible_transmission"):
            if hasattr(label, attribute):
                setattr(label, attribute, False)
        return label

    previews._pixel_label = laid_out
    previews._ship_02_repair_label_layout_installed = True


def _install_preview_view_adjustments():
    """Temporal camera/fill adjustments only; saved assets stay untouched."""
    if getattr(previews, "_ship_02_repair_view_adjustments_installed", False):
        return
    original = previews._setup_render

    def adjusted(collection, objects, view, output, width, height):
        result = original(collection, objects, view, output, width, height)
        camera, target, right, up, backward, max_dim = result
        scale_squared = (max_dim / 5.0) ** 2
        if view == "three_quarter":
            direction = Vector((1.25, 1.85, -1.55)).normalized()
            right, up, backward, rotation = previews._camera_basis(direction)
            minimum, maximum = previews._world_bounds(objects)
            center = (minimum + maximum) * 0.5
            corners = [
                Vector((x, y, z))
                for x in (minimum.x, maximum.x)
                for y in (minimum.y, maximum.y)
                for z in (minimum.z, maximum.z)
            ]
            projected = [(point - center).dot(right) for point in corners]
            projected_y = [(point - center).dot(up) for point in corners]
            target = center + right * ((min(projected) + max(projected)) * 0.5) + up * ((min(projected_y) + max(projected_y)) * 0.5)
            width_projected = max(projected) - min(projected)
            height_projected = max(projected_y) - min(projected_y)
            camera.data.ortho_scale = max(width_projected, height_projected * (width / height)) * 1.20
            camera.location = target + direction * (max_dim * 4.0 + 10.0)
            camera.rotation_euler = rotation.to_euler()
            previews._add_area(
                collection, "PREVIEW__Ship02RepairQuarterFill", target,
                direction, max_dim, 360.0 * scale_squared, max_dim,
            )
            bpy.context.scene.view_settings.exposure = 0.90
            result = (camera, target, right, up, backward, max_dim)
        elif view == "side":
            previews._add_area(
                collection, "PREVIEW__Ship02RepairSideFill", target,
                Vector((1.0, 0.35, -0.25)), max_dim,
                460.0 * scale_squared, max_dim * 0.9,
            )
            bpy.context.scene.view_settings.exposure = 0.95
        return result

    previews._setup_render = adjusted
    previews._ship_02_repair_view_adjustments_installed = True


_install_preview_label_layout()
_install_preview_view_adjustments()


def _segments(lod: str, full: int) -> int:
    if lod == "LOD1":
        return max(6, (full * 2) // 3)
    if lod == "LOD2":
        return max(4, full // 2)
    return full


def _lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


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
              axis="Z", segments=8, radius_top=None, bevel=0.0, collection=None,
              role="visible", **props):
    return components.cylinder(
        _object_name(ctx, lod, name, role), center, radius, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments),
        radius_top=radius_top, role=role, bevel=bevel, **props,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None,
             segments=8, collection=None, role="visible", **props):
    return components.cylinder_between(
        _object_name(ctx, lod, name, role), start, end, radius,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, segments=_segments(lod, segments), role=role, **props,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None,
          axis="Z", segments=12, bevel=0.0, collection=None, role="visible", **props):
    return components.ring(
        _object_name(ctx, lod, name, role), center, outer, inner, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments),
        role=role, bevel=bevel, **props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _loft_cx(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    """components.loft_z now applies section['cx'] directly; avoid double-offsetting."""
    return _loft(ctx, lod, name, sections, mat, parent, bevel)


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None,
               segments=8, rings=4, collection=None, role="visible", **props):
    return components.ellipsoid(
        _object_name(ctx, lod, name, role), center, scale,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments), rings, role, **props,
    )


def _rectangular_frame(ctx, lod, name, parent, hx, hy, z, bar, depth, mat,
                       center_x=0.0, center_y=0.0):
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}",
             (center_x + side * hx, center_y, z),
             (bar, 2 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{name}__TopBottom_{side}",
             (center_x, center_y + side * hy, z),
             (2 * hx + bar, bar, depth), mat, parent)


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


def _radial_panel_loops(hx: float, hy: float, chamfer: float, radius: float, detailed: bool):
    """Match outer/inner vertices by angle so the annulus cannot cover its opening."""
    base = _rectangle_points(hx, hy, chamfer, detailed)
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
                   center, depth: float, mat: str):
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
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent,
        ctx.materials[mat], ctx.asset_id, "visible", lod, 0.0,
        {
            "bay_integration": "editable_annular_panel_no_boolean",
            "opening": "through_center",
            "source_editability": "separate_part_unapplied_modifiers",
        },
    )


def _build_frame(ctx, lod: str, g: dict, parent) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    front = -length * 0.5
    main_start = front + g["nose_length"]
    rear = length * 0.46
    bevel = 0.055 if lod == "LOD0" else (0.022 if lod == "LOD1" else 0.0)
    sections = [
        (front + 0.8, 0.35, 0.28),
        (main_start, width * 0.075, height * 0.075),
        (-length * 0.10, width * 0.075, height * 0.075),
        (length * 0.16, width * 0.075, height * 0.075),
        (rear, width * 0.060, height * 0.065),
    ]
    indices = {"LOD0": [0, 1, 2, 3, 4], "LOD1": [0, 1, 3, 4], "LOD2": [0, 1, 4]}[lod]
    _loft(ctx, lod, "FRAME_MID__KeelSpineLoft", [
        {"z": sections[index][0], "hx": sections[index][1], "hy": sections[index][2],
         "cy": -height * 0.11, "chamfer": 0.20}
        for index in indices
    ], "gunmetal", parent, bevel)
    dorsal_z = [-length * 0.18, length * 0.05, length * 0.30]
    if lod != "LOD0":
        dorsal_z = [dorsal_z[0], dorsal_z[-1]]
    _loft(ctx, lod, "FRAME_MID__DorsalSpineLoft", [
        {"z": z, "hx": 0.42, "hy": 0.30, "cy": height * 0.26, "chamfer": 0.10}
        for z in dorsal_z
    ], "dark_steel", parent, bevel * 0.5)

    for side in (-1, 1):
        label = _side_name(side)
        points = [
            (side * width * 0.36, main_start),
            (side * width * 0.45, main_start + 0.8),
            (side * width * 0.45, rear - 0.8),
            (side * width * 0.36, rear),
        ]
        _prism(ctx, lod, f"RAIL_{label}__LongeronPrism", points,
               -height * 0.14, 0.50, "warm_grey", parent, bevel * 0.45)
        if lod != "LOD2":
            _between(ctx, lod, f"RAIL_{label}__UtilityConduit",
                     (side * width * 0.425, -height * 0.03, main_start),
                     (side * width * 0.425, -height * 0.03, rear),
                     0.10, "utility", parent, segments=6)
            accent = [
                (side * width * 0.445, main_start + 1.0),
                (side * width * 0.465, main_start + 1.0),
                (side * width * 0.465, rear - 1.0),
                (side * width * 0.445, rear - 1.0),
            ]
            _prism(ctx, lod, f"RAIL_{label}__AccentStrip", accent,
                   -height * 0.14 + 0.27, 0.05, "hazard", parent)

    cross_count = {"LOD0": 7, "LOD1": 4, "LOD2": 2}[lod]
    for index in range(cross_count):
        z = _lerp(main_start, rear, index / max(1, cross_count - 1))
        _between(ctx, lod, f"FRAME_MID__Crossbeam_{index}",
                 (-width * 0.40, -height * 0.10, z),
                 (width * 0.40, -height * 0.10, z),
                 0.20, "warm_grey" if index % 2 else "dark_steel", parent, segments=8)
    brace_count = {"LOD0": 5, "LOD1": 3, "LOD2": 0}[lod]
    for index in range(brace_count):
        z0 = _lerp(main_start, rear, index / (brace_count + 1))
        z1 = _lerp(main_start, rear, (index + 1) / (brace_count + 1))
        if index % 2:
            z0, z1 = z1, z0
        _between(ctx, lod, f"FRAME_MID__DiagonalBrace_{index}",
                 (-width * 0.39, -height * 0.10, z0),
                 (width * 0.39, 0.0, z1),
                 0.11, "gunmetal", parent, segments=6)

    front_hx, front_hy = width * 0.12, height * 0.10
    rear_hx, rear_hy = width * 0.30, height * 0.17
    center_y = -height * 0.03
    for side in (-1, 1):
        points = [
            (side * width * 0.08, front),
            (side * width * 0.14, front),
            (side * width * 0.36, main_start),
            (side * width * 0.29, main_start),
        ]
        _prism(ctx, lod, f"FRAME_FWD__{'Port' if side < 0 else 'Starboard'}Prong",
               points, -height * 0.07, 0.48, "warm_grey", parent, bevel * 0.45)
    _rectangular_frame(ctx, lod, "FRAME_FWD__OpenCradle__FrontFrame", parent,
                       front_hx, front_hy, front + 0.25, 0.24, 0.30,
                       "warm_grey", center_y=center_y)
    if lod != "LOD2":
        _rectangular_frame(ctx, lod, "FRAME_FWD__OpenCradle__RearFrame", parent,
                           rear_hx, rear_hy, main_start, 0.28, 0.34,
                           "gunmetal", center_y=center_y)
    rail_sides = (-1, 1) if lod == "LOD0" else ((1,) if lod == "LOD1" else ())
    for side_x in (-1, 1):
        for side_y in rail_sides:
            _between(ctx, lod, f"FRAME_FWD__CradleRail_{side_x}_{side_y}",
                     (side_x * front_hx, center_y + side_y * front_hy, front + 0.25),
                     (side_x * rear_hx, center_y + side_y * rear_hy, main_start),
                     0.12, "gunmetal", parent, segments=6)

    wing_z = length * 0.10
    wing_front = wing_z - g["wing_chord"] * 0.5
    wing_rear = wing_z + g["wing_chord"] * 0.5
    for side in (-1, 1):
        label = _side_name(side)
        x_root = side * width * 0.45
        x_tip = side * g["wing_span"] * 0.50
        y = -height * 0.10
        for spar_name, z in (("ForeSparPrism", wing_z - g["wing_chord"] * 0.42),
                             ("AftSparPrism", wing_z + g["wing_chord"] * 0.42)):
            points = [
                (x_root, z - 0.20), (x_tip, z - 0.14),
                (x_tip, z + 0.14), (x_root, z + 0.20),
            ]
            _prism(ctx, lod, f"WING_{label}__{spar_name}", points, y, 0.36,
                   "warm_grey", parent, bevel * 0.35)
            if lod == "LOD0":
                accent = [
                    (x_root, z + 0.21), (x_tip, z + 0.15),
                    (x_tip, z + 0.21), (x_root, z + 0.27),
                ]
                _prism(ctx, lod, f"WING_{label}__{spar_name}Accent", accent,
                       y + 0.20, 0.05, "hazard", parent)
        fractions = {
            "LOD0": (0.10, 0.30, 0.50, 0.70, 0.90),
            "LOD1": (0.25, 0.65, 0.90), "LOD2": (0.90,),
        }[lod]
        for index, fraction in enumerate(fractions):
            x = _lerp(x_root, x_tip, fraction)
            _between(ctx, lod, f"WING_{label}__Rib_{index}",
                     (x, y, wing_front), (x, y, wing_rear),
                     0.13, "dark_steel", parent, segments=6)
        brace_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
        for index in range(brace_count):
            fraction = 0.22 + index * 0.38
            _between(ctx, lod, f"WING_{label}__Diagonal_{index}",
                     (_lerp(x_root, x_tip, fraction), y, wing_front),
                     (_lerp(x_root, x_tip, fraction + 0.22), y + height * 0.07, wing_rear),
                     0.10, "gunmetal", parent, segments=6)
        _between(ctx, lod, f"WING_{label}__TipRail",
                 (x_tip, y, wing_front), (x_tip, y, wing_rear),
                 0.18, "dark_steel", parent, segments=8)
        if lod != "LOD2":
            _box(ctx, lod, f"WING_{label}__UtilityBus",
                 (x_tip, y + height * 0.16, wing_z), (0.45, 0.32, 1.80),
                 "utility", parent, 0.02 if lod == "LOD0" else 0.0)

    # Closed armored industrial hull enclosing the internal repair bay.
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
        # Distinct repair-ship side maintenance bolsters with hazard markings.
        sx = side * width * 0.40
        _loft(ctx, lod, f"HULL_SHELL__RepairBolster_{label}", [
            {"z": main_start + 3.0, "hx": 1.20, "hy": 0.65, "cx": sx, "cy": height * 0.36, "chamfer": 0.26},
            {"z": -3.0, "hx": 1.55, "hy": 0.90, "cx": sx, "cy": height * 0.40, "chamfer": 0.34},
            {"z": rear * 0.72, "hx": 1.30, "hy": 0.72, "cx": sx, "cy": height * 0.38, "chamfer": 0.28},
        ], "warm_grey", parent, bevel * 0.4)
    # Solid armored turret-deck pedestal closing the gap under twin turret decks.
    _loft(ctx, lod, "HULL_SHELL__TurretPedestal", [
        {"z": -11.0, "hx": width * 0.42, "hy": 2.00, "cy": height * 0.60, "chamfer": 0.50},
        {"z": -5.5, "hx": width * 0.44, "hy": 2.25, "cy": height * 0.62, "chamfer": 0.55},
        {"z": 1.5, "hx": width * 0.42, "hy": 2.00, "cy": height * 0.60, "chamfer": 0.50},
    ], "gunmetal", parent, bevel * 0.5)

    tail_z = length * 0.28
    tail_sections = [
        {"z": tail_z - 3.6, "hx": 0.22, "hy": 0.30, "cy": height * 0.45 + 0.30, "chamfer": 0.08},
        {"z": tail_z, "hx": 0.30, "hy": g["tail_height"] * 0.50, "cy": height * 0.45 + g["tail_height"] * 0.50, "chamfer": 0.10},
        {"z": tail_z + 3.4, "hx": 0.20, "hy": 0.45, "cy": height * 0.45 + 0.45, "chamfer": 0.08},
    ]
    tail_indices = [0, 1, 2] if lod == "LOD0" else [0, 2]
    _loft(ctx, lod, "TAIL__SweptFin", [tail_sections[index] for index in tail_indices],
          "dark_steel", parent, bevel * 0.5)
    _box(ctx, lod, "TAIL__Crossbar", (0, height * 0.43, tail_z),
         (2.40, 0.22, 3.0), "gunmetal", parent)
    if lod == "LOD0":
        _box(ctx, lod, "TAIL__Accent", (0, height * 0.43 + 0.14, tail_z),
             (0.38, 0.05, 2.70), "hazard", parent)


def _build_dorsal_and_utility_fairings(ctx, lod: str, g: dict, parent, definitions: list[dict]) -> None:
    """Segmented local hull panels surround, but never cover, the exact frames."""
    height = g["body_height"]
    width = g["body_width"]
    bevel = 0.035 if lod == "LOD0" else (0.015 if lod == "LOD1" else 0.0)
    for definition in (item for item in definitions if item["kind"] == "Turret"):
        px, py, pz = definition["local_position"]
        label = definition["debug"]["label"]
        ship_side = -1 if px < 0 else 1
        for range_name, start, end in (("Front", pz - 5.6, pz - 2.35), ("Rear", pz + 2.35, pz + 5.6)):
            start_hx, end_hx = (2.50, 3.00) if range_name == "Front" else (3.00, 2.50)
            sections = [
                {"z": start, "hx": start_hx, "hy": 0.08, "cy": py - 0.08, "chamfer": 0.16},
                {"z": end, "hx": end_hx, "hy": 0.08, "cy": py - 0.08, "chamfer": 0.16},
            ]
            _loft(ctx, lod, f"DORSAL_HULL__{label}__{range_name}Deck", sections,
                  "warm_grey", parent, bevel)
        for side in (-1, 1):
            side_label = _side_name(side)
            _loft_cx(ctx, lod, f"DORSAL_HULL__{label}__SideDeck_{side_label}", [
                {"z": pz - 2.35, "hx": 0.42, "hy": 0.08, "cy": py - 0.08, "cx": px + side * 3.42, "chamfer": 0.10},
                {"z": pz + 2.35, "hx": 0.42, "hy": 0.08, "cy": py - 0.08, "cx": px + side * 3.42, "chamfer": 0.10},
            ], "gunmetal", parent, bevel * 0.5)
            drop = 1.40 if side == ship_side else 0.80
            if lod == "LOD2" and side != ship_side:
                continue
            shell_sections = [
                {"z": pz - 5.6, "hx": 0.16, "hy": drop * 0.5, "cy": py - drop * 0.5, "cx": px + side * 3.74, "chamfer": 0.10},
                {"z": pz - 2.35, "hx": 0.16, "hy": drop * 0.5, "cy": py - drop * 0.5, "cx": px + side * 3.55, "chamfer": 0.10},
                {"z": pz + 2.35, "hx": 0.16, "hy": drop * 0.5, "cy": py - drop * 0.5, "cx": px + side * 3.55, "chamfer": 0.10},
                {"z": pz + 5.6, "hx": 0.16, "hy": drop * 0.5, "cy": py - drop * 0.5, "cx": px + side * 3.74, "chamfer": 0.10},
            ]
            indices = [0, 1, 2, 3] if lod == "LOD0" else [0, 3]
            _loft_cx(ctx, lod, f"DORSAL_HULL__{label}__{'Outer' if side == ship_side else 'Inner'}Shell_{side_label}",
                     [shell_sections[index] for index in indices],
                     "gunmetal" if side == ship_side else "warm_grey", parent, bevel * 0.4)
            if lod != "LOD2":
                z = pz + side * 4.70
                _between(ctx, lod, f"DORSAL_HULL__{label}__IntegratedStrut_{side_label}",
                         (px + side * 2.75, 0.0, z),
                         (px + side * 3.30, py - 0.18, z),
                         0.14, "dark_steel", parent, segments=6)
        if lod == "LOD0":
            _box(ctx, lod, f"DORSAL_HULL__{label}__Accent",
                 (px + ship_side * 2.65, py + 0.015, pz),
                 (0.12, 0.03, 7.20), "hazard", parent)
    turrets = [item for item in definitions if item["kind"] == "Turret"]
    if turrets:
        pz = turrets[0]["local_position"][2]
        py = turrets[0]["local_position"][1]
        _box(ctx, lod, "DORSAL_HULL__CenterSpineDeck", (0, py - 0.60, pz),
             (2.30, 0.16, 9.0), "gunmetal", parent, bevel * 0.4)

    for definition in (item for item in definitions if item["kind"] == "Utility"):
        px, py, pz = definition["local_position"]
        label = definition["debug"]["label"]
        side = -1 if px < 0 else 1
        for side_x in (-1, 1):
            _box(ctx, lod, f"HULL_UTILITY__{label}__SidePanel_{_side_name(side_x)}",
                 (px + side_x * 1.85, py, pz), (0.80, 3.30, 0.14),
                 "warm_grey", parent, bevel * 0.35)
        for side_y in (-1, 1):
            _box(ctx, lod, f"HULL_UTILITY__{label}__TopBottomPanel_{side_y}",
                 (px, py + side_y * 1.325, pz), (2.90, 0.65, 0.14),
                 "gunmetal", parent, bevel * 0.35)
        if lod != "LOD2":
            for side_x in (-1, 1):
                _box(ctx, lod, f"HULL_UTILITY__{label}__RecessSideWall_{_side_name(side_x)}",
                     (px + side_x * 2.25, py, pz + 0.325), (0.14, 3.30, 0.65),
                     "gunmetal", parent)
            for side_y in (-1, 1):
                _box(ctx, lod, f"HULL_UTILITY__{label}__RecessTopBottomWall_{side_y}",
                     (px, py + side_y * 1.65, pz + 0.325), (2.90, 0.14, 0.65),
                     "dark_steel", parent)
            _between(ctx, lod, f"HULL_UTILITY__{label}__HullTie",
                     (px - side * 2.10, py - 1.30, pz + 0.30),
                     (side * width * 0.42, -height * 0.12, pz - 1.0),
                     0.14, "dark_steel", parent, segments=6)
        if lod == "LOD0":
            _box(ctx, lod, f"HULL_UTILITY__{label}__Accent",
                 (px + side * 1.95, py + 1.32, pz - 0.075),
                 (0.36, 0.12, 0.035), "hazard", parent)


def _build_bridge(ctx, lod: str, g: dict, parent) -> None:
    """Wide, low-profile armored repair-control bunker integrated into the hull."""
    height = g["body_height"]
    cab_y = height * 0.14
    bevel = 0.05 if lod == "LOD0" else (0.020 if lod == "LOD1" else 0.0)
    pedestal = [
        {"z": -2.7, "hx": 2.00, "hy": 0.35, "cy": 0.25, "chamfer": 0.20},
        {"z": 2.5, "hx": 2.15, "hy": 0.45, "cy": 0.30, "chamfer": 0.24},
    ]
    _loft(ctx, lod, "BRIDGE__Pedestal", pedestal, "dark_steel", parent, bevel)
    sections = [
        {"z": -2.6, "hx": 1.95, "hy": 0.58, "cy": cab_y, "chamfer": 0.24},
        {"z": -1.5, "hx": 2.35, "hy": 0.78, "cy": cab_y, "chamfer": 0.32},
        {"z": 1.5, "hx": 2.35, "hy": 0.78, "cy": cab_y, "chamfer": 0.32},
        {"z": 2.4, "hx": 1.90, "hy": 0.58, "cy": cab_y, "chamfer": 0.24},
    ]
    indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 1, 3], "LOD2": [0, 3]}[lod]
    _loft(ctx, lod, "BRIDGE__ArmoredCab", [sections[index] for index in indices],
          "warm_grey", parent, bevel)
    _box(ctx, lod, "BRIDGE__ViewportSlit", (0, cab_y + 0.14, -2.64),
         (3.30, 0.28, 0.14), "sensor", parent)
    _box(ctx, lod, "BRIDGE__ViewportBrow", (0, cab_y + 0.42, -2.68),
         (3.55, 0.18, 0.22), "gunmetal", parent, bevel * 0.4)
    _box(ctx, lod, "BRIDGE__ViewportLowerArmor", (0, cab_y - 0.18, -2.68),
         (3.45, 0.18, 0.22), "dark_steel", parent)
    _box(ctx, lod, "BRIDGE__Roof", (0, cab_y + 0.88, 0.15),
         (4.20, 0.20, 3.50), "gunmetal", parent, bevel * 0.5)
    if lod == "LOD0":
        _box(ctx, lod, "BRIDGE__RoofAccent", (0, cab_y + 1.00, 0.15),
             (0.46, 0.05, 3.10), "hazard", parent)
    for side in (-1, 1):
        _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 2.28, cab_y, 0),
             (0.22, 1.15, 3.3), "dark_steel", parent, bevel * 0.35)
    if lod != "LOD2":
        _box(ctx, lod, "BRIDGE__AccessDoorFrame", (0, cab_y, 2.43),
             (1.75, 1.25, 0.14), "gunmetal", parent)
    _box(ctx, lod, "BRIDGE__AccessDoor", (0, cab_y, 2.52),
         (1.42, 1.05, 0.12), "utility", parent)
    rung_count = {"LOD0": 3, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(rung_count):
        y = _lerp(0.45, cab_y + 0.10, index / max(1, rung_count - 1))
        _box(ctx, lod, f"BRIDGE__AccessRung_{index}", (-2.42, y, 0.75),
             (0.16, 0.10, 0.85), "warm_grey", parent)
    if lod != "LOD2":
        for z in (0.25, 1.25):
            _between(ctx, lod, f"BRIDGE__AccessRail_{z}",
                     (-2.52, 0.35, z), (-2.52, cab_y + 0.25, z),
                     0.05, "warm_grey", parent, segments=6)
    _cylinder(ctx, lod, "SENSOR__Mast", (0, 5.10, 0.65), 0.10, 1.30,
              "dark_steel", parent, axis="Y", segments=8)
    _ellipsoid(ctx, lod, "SENSOR__Head", (0, 5.90, 0.65), (0.45, 0.26, 0.55),
               "warm_grey", parent, segments=8, rings=4 if lod == "LOD0" else 3)
    _cylinder(ctx, lod, "SENSOR__Optic", (0, 5.90, 0.05), 0.20, 0.14,
              "sensor", parent, segments=12)
    if lod != "LOD2":
        _between(ctx, lod, "SENSOR__Antenna", (0, 6.15, 0.65), (0, 6.65, 0.65),
                 0.04, "utility", parent, segments=6)
        _ring(ctx, lod, "SENSOR__DishRim", (0, 6.15, 0.80), 0.50, 0.38, 0.08,
              "warm_grey", parent, axis=(0.30, 1.0, -0.20), segments=12)
    if lod == "LOD0":
        for side in (-1, 1):
            _box(ctx, lod, f"SENSOR__ServicePod_{side}", (side * 0.43, 5.90, 0.55),
                 (0.22, 0.30, 0.55), "utility", parent)


def _build_propulsion(ctx, lod: str, g: dict, parent) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    radius, engine_length = g["engine_radius"], g["engine_length"]
    center_z = length * 0.5 - engine_length * 0.55
    bevel = 0.025 if lod == "LOD0" else 0.0
    for side in (-1, 1):
        label = _side_name(side)
        prefix = f"ENGINE_{label}"
        x, y, z = side * width * 0.30, -height * 0.12, center_z
        _cylinder(ctx, lod, f"{prefix}__Housing", (x, y, z), radius, engine_length,
                  "dark_steel", parent, segments=12, bevel=bevel)
        if lod != "LOD2":
            _cylinder(ctx, lod, f"{prefix}__ArmoredSleeve", (x, y, z - engine_length * 0.08),
                      radius * 1.15, engine_length * 0.68, "gunmetal", parent,
                      segments=12, bevel=bevel)
            _ring(ctx, lod, f"{prefix}__FrontCollar", (x, y, z - engine_length * 0.5 - 0.03),
                  radius * 1.12, radius * 0.74, 0.20, "hazard", parent, segments=12)
        _ring(ctx, lod, f"{prefix}__NozzleRing", (x, y, z + engine_length * 0.5 + 0.06),
              radius * 1.24, radius * 0.68, 0.30, "warm_grey", parent, segments=12)
        _cylinder(ctx, lod, f"{prefix}__Core", (x, y, z + engine_length * 0.5 + 0.21),
                  radius * 0.66, 0.06, "engine", parent, segments=12)
        strut_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
        for index in range(strut_count):
            angle = math.pi * 0.5 * index
            _box(ctx, lod, f"{prefix}__NozzleStrut_{index}",
                 (x + radius * math.cos(angle), y + radius * math.sin(angle), z + engine_length * 0.5 + 0.20),
                 (0.12, 0.12, 0.34), "dark_steel", parent,
                 rotation=Matrix.Rotation(angle, 4, "Z"))
        fin_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
        for index in range(fin_count):
            z_fin = z - engine_length * 0.25 + index * engine_length * 0.35
            _box(ctx, lod, f"{prefix}__CoolingFin_{index}",
                 (x + side * radius * 1.12, y, z_fin),
                 (0.12, radius * 1.40, 0.14), "warm_grey", parent)
        if lod == "LOD0":
            _between(ctx, lod, f"{prefix}__FeedConduit",
                     (x, y + radius * 0.80, z - engine_length * 0.30),
                     (x, y + radius * 1.15, z + engine_length * 0.25),
                     0.08, "utility", parent, segments=6)


def _build_turret_socket(ctx, lod: str, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    prefix = f"SLEW__{hardpoint_id}"
    detailed = lod == "LOD0"
    outer, inner = _radial_panel_loops(3.00, 2.35, 0.42, 1.25, detailed)
    _annular_panel(ctx, lod, f"{prefix}__DorsalPanel", frame, outer, inner,
                   "Y", (0, -0.08, 0), 0.16, "warm_grey")
    _ring(ctx, lod, f"{prefix}__RecessLiner", (0, -0.42, 0), 1.28, 1.20, 0.68,
          "dark_steel", frame, axis="Y", segments=12)
    _ring(ctx, lod, f"{prefix}__LowerRace", (0, -0.62, 0), 1.18, 0.92, 0.14,
          "gunmetal", frame, axis="Y", segments=12)
    _ring(ctx, lod, f"{prefix}__UpperRace", (0, -0.20, 0), 1.18, 0.92, 0.12,
          "warm_grey", frame, axis="Y", segments=12)
    _ring(ctx, lod, f"{prefix}__RecessFloor", (0, -0.78, 0), 1.18, 0.92, 0.10,
          "dark_steel", frame, axis="Y", segments=12)
    _cylinder(ctx, lod, f"{prefix}__RecessFloorCore", (0, -0.80, 0), 0.92, 0.08,
              "dark_steel", frame, axis="Y", segments=12)
    tooth_count = {"LOD0": 12, "LOD1": 8, "LOD2": 4}[lod]
    for index in range(tooth_count):
        angle = 2.0 * math.pi * index / tooth_count
        _box(ctx, lod, f"{prefix}__SlewTooth_{index}",
             (1.10 * math.cos(angle), -0.36, 1.10 * math.sin(angle)),
             (0.12, 0.16, 0.18), "hazard" if index == 0 and detailed else "gunmetal",
             frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
    cage_count = {"LOD0": 8, "LOD1": 4, "LOD2": 2}[lod]
    for index in range(cage_count):
        angle = 2.0 * math.pi * index / cage_count
        _box(ctx, lod, f"{prefix}__BearingCage_{index}",
             (0.98 * math.cos(angle), -0.40, 0.98 * math.sin(angle)),
             (0.14, 0.18, 0.14), "warm_grey", frame,
             rotation=Matrix.Rotation(-angle, 4, "Y"))
    _box(ctx, lod, f"{prefix}__EnergyDataConnector", (0.82, -0.55, 0.52),
         (0.30, 0.20, 0.26), "utility", frame)
    if lod != "LOD2":
        _box(ctx, lod, f"{prefix}__DataContact", (0.82, -0.40, 0.52),
             (0.16, 0.08, 0.14), "warm_grey", frame)
    _box(ctx, lod, f"{prefix}__AlignmentMark", (0, 0.006, 1.55),
         (0.60, 0.012, 0.14), "hazard", frame)


def _build_utility_socket(ctx, lod: str, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    prefix = f"BAY__{hardpoint_id}"
    detailed = lod == "LOD0"
    outer = _rectangle_points(1.45, 1.00, 0.18, detailed)
    inner = _rectangle_points(0.95, 0.58, 0.10, detailed)
    _annular_panel(ctx, lod, f"{prefix}__Panel", frame, outer, inner,
                   "Z", (0, 0, 0), 0.14, "warm_grey")
    sleeve_outer = _rectangle_points(1.04, 0.67, 0.10, detailed)
    sleeve_inner = _rectangle_points(0.96, 0.59, 0.10, detailed)
    _annular_panel(ctx, lod, f"{prefix}__RecessWall", frame, sleeve_outer, sleeve_inner,
                   "Z", (0, 0, 0.325), 0.65, "dark_steel")
    _box(ctx, lod, f"{prefix}__Backplate", (0, 0, 0.71),
         (1.90, 1.16, 0.10), "dark_steel", frame)
    for side_x, token in ((-1, "ClampLeft"), (1, "ClampRight")):
        _box(ctx, lod, f"{prefix}__{token}", (side_x * 0.80, 0, 0.34),
             (0.14, 0.86, 0.48), "gunmetal", frame)
    for side_x in (-1, 1):
        for side_y in (-1, 1):
            if lod == "LOD2" and (side_y < 0 or side_x > 0):
                continue
            _box(ctx, lod, f"{prefix}__GuideRail_{side_x}_{side_y}",
                 (side_x * 0.55, side_y * 0.42, 0.32),
                 (0.10, 0.10, 0.55), "warm_grey", frame)
    _box(ctx, lod, f"{prefix}__EnergyDataConnector", (0, -0.40, 0.60),
         (0.42, 0.18, 0.16), "utility", frame)
    if lod != "LOD2":
        for side_x, token in ((-1, "EnergyContact"), (1, "DataContact")):
            _box(ctx, lod, f"{prefix}__{token}", (side_x * 0.15, -0.40, 0.50),
                 (0.10, 0.10, 0.12), "warm_grey" if side_x < 0 else "utility", frame)
    _ring(ctx, lod, f"{prefix}__QuickConnect", (-0.42, 0.05, 0.57),
          0.26, 0.17, 0.14, "utility", frame, segments=10)
    _box(ctx, lod, f"{prefix}__RoleInterface__ServiceBus", (0.38, 0, 0.57),
         (0.50, 0.52, 0.12), "utility", frame)
    if lod != "LOD2":
        for side_x in (-1, 1):
            _box(ctx, lod, f"{prefix}__RoleInterface__GuideShoe_{side_x}",
                 (side_x * 0.55, 0, 0.15), (0.18, 0.42, 0.18), "hazard", frame)
    _box(ctx, lod, f"{prefix}__RoleKey", (0, 0.82, -0.085),
         (0.48, 0.16, 0.035), "hazard", frame)


def _build_repair_arm(ctx, lod: str, parent, definition: dict) -> None:
    hardpoint_id = definition["id"]
    label = definition["debug"]["label"]
    px, py, pz = definition["local_position"]
    side = -1 if px < 0 else 1
    prefix = f"REPAIR_ARM__{hardpoint_id}"
    base = (px + side * 2.65, py + 0.40, pz + 0.85)
    elbow = (px + side * 3.15, py + 2.50, pz - 3.20)
    wrist = (px + side * 3.35, py + 1.55, pz - 6.20)
    head = (wrist[0] - side * 0.35, wrist[1] - 0.25, wrist[2] - 1.0)
    bevel = 0.025 if lod == "LOD0" else 0.0
    _between(ctx, lod, f"{prefix}__UpperArm", base, elbow, 0.20,
             "hazard", parent, segments=8)
    _between(ctx, lod, f"{prefix}__Forearm", elbow, wrist, 0.16,
             "warm_grey", parent, segments=8)
    _between(ctx, lod, f"{prefix}__WristLink", wrist, head, 0.12,
             "gunmetal", parent, segments=8)
    joint_count = {"LOD0": 3, "LOD1": 2, "LOD2": 1}[lod]
    for index, (point, radius) in enumerate(((base, 0.28), (elbow, 0.24), (wrist, 0.20))[:joint_count]):
        _cylinder(ctx, lod, f"{prefix}__J{index}", point, radius, 0.42,
                  "dark_steel", parent, axis="X", segments=8)
        if lod == "LOD0":
            _cylinder(ctx, lod, f"{prefix}__JC{index}",
                      (point[0] + side * 0.23, point[1], point[2]), radius * 0.72, 0.08,
                      "warm_grey", parent, axis="X", segments=8)
    if lod != "LOD2":
        connector = (px, py - 0.40, pz + 0.60)
        midpoint = (base[0], base[1] - 0.25, base[2] + 0.20)
        _between(ctx, lod, f"{prefix}__FeedConduitA", connector, midpoint,
                 0.07, "utility", parent, segments=6)
        _between(ctx, lod, f"{prefix}__FeedConduitB", midpoint, base,
                 0.07, "utility", parent, segments=6)
    _box(ctx, lod, f"{prefix}__ServiceHead", head, (0.70, 0.46, 0.80),
         "dark_steel", parent, bevel)
    for side_x in (-1, 1):
        _box(ctx, lod, f"{prefix}__ContactPad_{_side_name(side_x)}",
             (head[0] + side_x * 0.26, head[1], head[2] - 0.45),
             (0.18, 0.34, 0.12), "warm_grey", parent, bevel * 0.5)
    _box(ctx, lod, f"{prefix}__StatusStrip", (head[0], head[1] + 0.25, head[2] - 0.41),
         (0.42, 0.08, 0.05), "utility", parent)
    _cylinder(ctx, lod, f"{prefix}__ServiceOptic", (head[0], head[1], head[2] - 0.46),
              0.12, 0.06, "sensor", parent, segments=8)
    if lod == "LOD0":
        _box(ctx, lod, f"{prefix}__ServiceID_{label}", (base[0], base[1] + 0.30, base[2]),
             (0.42, 0.08, 0.30), "utility", parent)


def _build_repair_system(ctx, lod: str, g: dict, parent, utility_definitions: list[dict]) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    for index, z in enumerate((1.0, 10.5)):
        top = 6.2 - index * 0.6
        for side in (-1, 1):
            _between(ctx, lod, f"REPAIR__ServicePortal_{index}__Column_{_side_name(side)}",
                     (side * width * 0.375, -height * 0.10, z),
                     (side * width * 0.375, top, z),
                     0.22, "dark_steel", parent, segments=8)
        _between(ctx, lod, f"REPAIR__ServicePortal_{index}__Beam",
                 (-width * 0.375, top, z), (width * 0.375, top, z),
                 0.26, "hazard", parent, segments=8)
        _box(ctx, lod, f"REPAIR__ServicePortal_{index}__Trolley", (0, top, z),
             (1.20, 0.42, 0.85), "utility", parent,
             0.03 if lod == "LOD0" else 0.0)
        if lod != "LOD2":
            _between(ctx, lod, f"REPAIR__ServicePortal_{index}__HoistCable",
                     (0, top - 0.10, z), (0, 2.80, z - 0.60),
                     0.06, "warm_grey", parent, segments=6)
            _box(ctx, lod, f"REPAIR__ServicePortal_{index}__ServiceBlock",
                 (0, 2.70, z - 0.60), (0.55, 0.42, 0.55), "warm_grey", parent)
    feed_segments = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
    for side in (-1, 1):
        label = _side_name(side)
        points = [
            (side * width * 0.38, 0.0, length * 0.34),
            (side * width * 0.41, 1.0, length * 0.19),
            (side * width * 0.39, 1.2, length * 0.03),
        ]
        for index in range(feed_segments):
            _between(ctx, lod, f"REPAIR__MaterialFeed_{label}_{index}",
                     points[index], points[index + 1], 0.09, "utility", parent, segments=6)
    for definition in utility_definitions:
        _build_repair_arm(ctx, lod, parent, definition)

    rack_x, rack_y, rack_z = width * 0.32, height * 0.13, length * 0.32
    for end, z in (("Front", rack_z - 1.55), ("Rear", rack_z + 2.75)):
        if lod == "LOD2" and end == "Rear":
            continue
        _rectangular_frame(ctx, lod, f"SPARES__Rack__{end}Frame", parent,
                           1.0, 0.85, z, 0.12, 0.16, "dark_steel",
                           center_x=rack_x, center_y=rack_y)
    cassette_count = {"LOD0": 3, "LOD1": 2, "LOD2": 1}[lod]
    for index in range(cassette_count):
        z = rack_z + index * 1.35
        _box(ctx, lod, f"SPARES__Cassette_{index}__Module", (rack_x, rack_y, z),
             (1.50, 1.10, 1.05), "utility" if index % 2 == 0 else "warm_grey",
             parent, 0.03 if lod == "LOD0" else 0.0)
        if lod == "LOD0":
            _box(ctx, lod, f"SPARES__Cassette_{index}__Handle",
                 (rack_x + 0.80, rack_y, z), (0.12, 0.18, 0.55), "hazard", parent)
    if lod != "LOD2":
        for side_x in (-1, 1):
            for side_y in (-1, 1):
                _between(ctx, lod, f"SPARES__GuideRail_{side_x}_{side_y}",
                         (rack_x + side_x * 0.85, rack_y + side_y * 0.65, rack_z - 1.55),
                         (rack_x + side_x * 0.85, rack_y + side_y * 0.65, rack_z + 2.75),
                         0.07, "warm_grey", parent, segments=6)


def _module_prefix(module: str, index: int) -> str:
    return f"INTERNAL__{module.replace('-', '_')}_{index}"


def _build_internal_systems(ctx, lod: str, g: dict, parent, modules: list[dict]) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    bevel = 0.03 if lod == "LOD0" else 0.0
    for entry in modules:
        module, count = entry["module"], entry["count"]
        for index in range(count):
            prefix = _module_prefix(module, index)
            if module == "ENG-L":
                z = length * 0.30
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.045, "hx": width * 0.08, "hy": height * 0.08, "cy": height * 0.02, "chamfer": 0.20},
                    {"z": z + length * 0.045, "hx": width * 0.08, "hy": height * 0.08, "cy": height * 0.02, "chamfer": 0.20},
                ], "dark_steel", parent, bevel)
                _box(ctx, lod, f"{prefix}__Status", (0, height * 0.11, z),
                     (width * 0.06, 0.10, length * 0.04), "engine", parent)
            elif module == "GEN-L":
                x = (index - (count - 1) * 0.5) * width * 0.34
                y, z = -height * 0.04, length * 0.12
                radius, depth = width * 0.05, length * 0.09
                _cylinder(ctx, lod, f"{prefix}__Housing", (x, y, z), radius, depth,
                          "warm_grey", parent, segments=10, bevel=bevel)
                if lod != "LOD2":
                    _ring(ctx, lod, f"{prefix}__FrontRing", (x, y, z - depth * 0.5),
                          radius * 1.12, radius * 0.72, 0.16, "utility", parent, segments=10)
                    _box(ctx, lod, f"{prefix}__Status", (x, y + radius * 1.05, z),
                         (0.45, 0.10, depth * 0.50), "utility", parent)
            elif module == "CAP-L":
                x, y, z = 0.0, height * 0.14, length * 0.24
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.035, "hx": width * 0.06, "hy": height * 0.08, "cy": y, "chamfer": 0.18},
                    {"z": z + length * 0.035, "hx": width * 0.06, "hy": height * 0.08, "cy": y, "chamfer": 0.18},
                ], "dark_steel", parent, bevel)
                if lod != "LOD2":
                    _box(ctx, lod, f"{prefix}__Status", (x, y + height * 0.09, z),
                         (0.80, 0.10, length * 0.028), "utility", parent)
                if lod == "LOD0":
                    for side in (-1, 1):
                        _cylinder(ctx, lod, f"{prefix}__Cell_{side}", (x + side * 0.55, y, z),
                                  0.20, length * 0.058, "warm_grey", parent, segments=6)
            elif module == "CRG-M":
                x, y, z = -width * 0.18, -height * 0.14, -length * 0.02
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.05, "hx": width * 0.09, "hy": height * 0.10, "cy": y, "chamfer": 0.16},
                    {"z": z + length * 0.05, "hx": width * 0.09, "hy": height * 0.10, "cy": y, "chamfer": 0.16},
                ], "dark_steel", parent, bevel)
                _box(ctx, lod, f"{prefix}__AccessPanel", (x - width * 0.095, y, z),
                     (0.12, height * 0.13, length * 0.065), "utility", parent)
                if lod == "LOD0":
                    for end, frame_z in (("Front", z - length * 0.045), ("Rear", z + length * 0.045)):
                        _rectangular_frame(ctx, lod, f"{prefix}__RackFrame__{end}", parent,
                                           width * 0.08, height * 0.08, frame_z,
                                           0.13, 0.16, "utility", center_x=x, center_y=y)
            elif module == "REP-M":
                x, y, z = width * 0.20, height * 0.06, -length * 0.10
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.04, "hx": width * 0.065, "hy": height * 0.09, "cy": y, "chamfer": 0.18},
                    {"z": z + length * 0.04, "hx": width * 0.065, "hy": height * 0.09, "cy": y, "chamfer": 0.18},
                ], "warm_grey", parent, bevel)
                _box(ctx, lod, f"{prefix}__AccessPanel", (x + width * 0.07, y, z),
                     (0.12, height * 0.12, length * 0.052), "utility", parent)
                if lod == "LOD0":
                    for side in (-1, 1):
                        _cylinder(ctx, lod, f"{prefix}__ServiceCanister_{side}",
                                  (x, y + height * 0.12, z + side * 1.30),
                                  0.25, 2.20, "dark_steel", parent, segments=8)
            else:
                raise ValueError(f"Unsupported internal module {module}")


def _add_debug_marker(ctx, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    label = definition["debug"]["label"]
    material = definition["debug"]["material"]
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hardpoint_id}__Marker", (0, 0, 0),
               (0.38, 0.38, 0.38), material, frame, segments=8, rings=4,
               collection=ctx.debug_collection, role="debug", debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hardpoint_id}__DirectionArrowShaft",
             (0, 0, -0.30), (0, 0, -3.0), 0.085, material, frame,
             segments=6, collection=ctx.debug_collection, role="debug",
             direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hardpoint_id}__DirectionArrowHead"),
        [
            {"z": -3.80, "hx": 0.025, "hy": 0.025, "chamfer": 0.005},
            {"z": -3.0, "hx": 0.28, "hy": 0.28, "chamfer": 0.05},
        ],
        ctx.materials[material], ctx.debug_collection, frame,
        ctx.asset_id, "DEBUG", "debug", 0.0,
        direction="-Z", debug_label=label,
    )


def _descendants(obj):
    for child in obj.children:
        yield child
        yield from _descendants(child)


def _assembly_bounds(ctx, objects):
    bpy.context.view_layer.update()
    root_inverse = ctx.root.matrix_world.inverted()
    minimum = Vector((math.inf, math.inf, math.inf))
    maximum = Vector((-math.inf, -math.inf, -math.inf))
    names = []
    for obj in objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible" or obj.get("lod") != "LOD0":
            continue
        evaluated, mesh = components.evaluated_mesh(obj)
        try:
            transform = root_inverse @ obj.matrix_world
            for vertex in mesh.vertices:
                point = transform @ vertex.co
                for axis in range(3):
                    minimum[axis] = min(minimum[axis], point[axis])
                    maximum[axis] = max(maximum[axis], point[axis])
            names.append(obj.name)
        finally:
            components.evaluated_to_mesh_clear(obj, evaluated, mesh)
    if not names:
        raise ValueError("No LOD0 geometry in collision group")
    return minimum, maximum, names


def _collision_group(obj, frame_labels: dict) -> str:
    name = obj.name
    parent = obj.parent
    if parent and parent.name in frame_labels:
        return f"Socket_{frame_labels[parent.name]}"
    if name.startswith("LOD0__HULL_UTILITY__"):
        return "UtilityFairings"
    if name.startswith("LOD0__DORSAL_HULL__"):
        return "TurretFairings"
    if name.startswith("LOD0__ENGINE_L__"):
        return "EngineL"
    if name.startswith("LOD0__ENGINE_R__"):
        return "EngineR"
    if name.startswith("LOD0__WING_L__"):
        return "WingL"
    if name.startswith("LOD0__WING_R__"):
        return "WingR"
    if name.startswith("LOD0__REPAIR_ARM__") or name.startswith("LOD0__REPAIR__"):
        return "RepairArmsAndPortals"
    if name.startswith("LOD0__SPARES__"):
        return "Spares"
    if name.startswith("LOD0__INTERNAL__"):
        return "InternalSystems"
    if parent and parent.name == "BRIDGE":
        return "BridgeSensor"
    return "CenterFrame"


def _build_coarse_collision(ctx, assemblies: dict, frames: dict, definitions: list[dict]) -> None:
    """Sixteen padded assembly AABBs cover every visible LOD0 part exactly once."""
    frame_labels = {frames[item["id"]].name: item["debug"]["label"] for item in definitions}
    groups = {}
    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
            continue
        label = _collision_group(obj, frame_labels)
        groups.setdefault(label, []).append(obj)
    expected_labels = {
        "CenterFrame", "WingL", "WingR", "TurretFairings", "UtilityFairings", "BridgeSensor",
        "EngineL", "EngineR", "RepairArmsAndPortals", "Spares",
        "InternalSystems", *(f"Socket_{item['debug']['label']}" for item in definitions),
    }
    if set(groups) != expected_labels or len(groups) != 16:
        raise ValueError(f"Collision groups differ from the 16-body contract: {sorted(groups)}")
    covered = []
    collision_bounds = []
    for label, objects in sorted(groups.items()):
        minimum, maximum, names = _assembly_bounds(ctx, objects)
        covered.extend(names)
        margin = 0.12
        minimum -= Vector((margin, margin, margin))
        maximum += Vector((margin, margin, margin))
        center = (minimum + maximum) * 0.5
        size = maximum - minimum
        collision_bounds.append((minimum.copy(), maximum.copy()))
        components.box(
            ctx.name(f"COL__{ctx.asset_id}__{label}"), center, size, None,
            ctx.collision_collection, ctx.root, ctx.asset_id, "COLLISION",
            role="collision", bevel=0.0, collision_shape="box",
            collision_center=list(center), collision_size=list(size),
            source_assembly=label,
        )
    visible_names = [
        obj.name for obj in ctx.lod_collections["LOD0"].objects
        if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
    ]
    if len(covered) != len(visible_names) or set(covered) != set(visible_names):
        raise ValueError("Collision grouping does not cover every visible LOD0 part exactly once")
    visible_min, visible_max, _ = _assembly_bounds(ctx, ctx.lod_collections["LOD0"].objects)
    for axis in range(3):
        if min(item[0][axis] for item in collision_bounds) > visible_min[axis] + 1e-5:
            raise ValueError(f"Collision minimum does not envelop LOD0 on axis {axis}")
        if max(item[1][axis] for item in collision_bounds) < visible_max[axis] - 1e-5:
            raise ValueError(f"Collision maximum does not envelop LOD0 on axis {axis}")


def _grouping_audit(ctx) -> dict:
    result = {}
    for lod in LODS:
        keys = set()
        for obj in ctx.lod_collections[lod].objects:
            if obj.type != "MESH":
                continue
            parent = obj.parent or ctx.root
            material = obj.data.materials[0].name if obj.data.materials else "NoMaterial"
            keys.add((parent.name, material))
        result[lod] = len(keys)
    if result["LOD0"] > ctx.job["performance_target"]["lod0_runtime_mesh_nodes"]:
        raise ValueError(f"Static parent grouping exceeds the LOD0 working target: {result}")
    return result


def build_ship(ctx) -> None:
    catalog.validate_job_against_catalog(ctx.job)
    if ctx.asset_id != ASSET_ID:
        raise ValueError(f"Outside single-asset scope: {ctx.asset_id}")
    g = ctx.job["geometry"]
    if g["role"] != "Shipyard" or g["variant"] != 1 or g["wing_sweep_radians"] != 0.0 or g["engine_count"] != 2:
        raise ValueError("Builder requires the documented Shipyard variant-1 geometry")
    if g["detail_count"] != 3 or ctx.job["hardpoint_counts"]["utility"] != 3 or ctx.job["hardpoint_counts"]["turret"] != 2:
        raise ValueError("The assigned ship requires two turret and three utility work areas")
    if "debug_utility" not in ctx.materials:
        ctx.materials["debug_utility"] = components.material("NP_DebugUtility", "#4CC9FF", 0.0, 0.4, 0.8)

    assemblies = {
        label: ctx.empty(label, "assembly")
        for label in ("FRAME", "DORSAL_HULL", "PROPULSION", "REPAIR_SYSTEM", "INTERNAL_SYSTEMS")
    }
    assemblies["BRIDGE"] = ctx.empty(
        "BRIDGE", "assembly",
        location=(0, g["body_height"] * 0.36, -g["length"] * 0.20),
    )
    definitions = ctx.job["hardpoints"]
    utility_definitions = [item for item in definitions if item["kind"] == "Utility"]
    frames = {}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = frame
        _add_debug_marker(ctx, definition, frame)

    for lod in LODS:
        _build_frame(ctx, lod, g, assemblies["FRAME"])
        _build_dorsal_and_utility_fairings(ctx, lod, g, assemblies["DORSAL_HULL"], definitions)
        _build_bridge(ctx, lod, g, assemblies["BRIDGE"])
        _build_propulsion(ctx, lod, g, assemblies["PROPULSION"])
        _build_repair_system(ctx, lod, g, assemblies["REPAIR_SYSTEM"], utility_definitions)
        _build_internal_systems(ctx, lod, g, assemblies["INTERNAL_SYSTEMS"], ctx.job["internal_modules"])
        for definition in definitions:
            frame = frames[definition["id"]]
            if definition["kind"] == "Turret":
                _build_turret_socket(ctx, lod, definition, frame)
            else:
                _build_utility_socket(ctx, lod, definition, frame)

    owned_objects = [
        obj for collection in (*ctx.lod_collections.values(), ctx.debug_collection, ctx.frames)
        for obj in collection.objects
    ]
    duplicate_suffixes = [
        obj.name for obj in owned_objects
        if len(obj.name.rsplit(".", 1)[-1]) == 3 and obj.name.rsplit(".", 1)[-1].isdigit()
    ]
    if duplicate_suffixes:
        raise ValueError(f"Unexpected duplicate Blender object names: {duplicate_suffixes}")
    grouping = _grouping_audit(ctx)
    _build_coarse_collision(ctx, assemblies, frames, definitions)
    deviation = ctx.job["length_deviation"]
    ctx.design_features.extend([
        f"Stretched open repair frame: {deviation['design_length']:g} instead of baseline {deviation['baseline_length']:g} world units ({deviation['percent_delta']:.6f} %); dependent values re-derived as catalog_proposal.",
        "Two editable annular dorsal panels with recessed slew races, liners, teeth, bearing cages and internal energy/data connectors; all socket geometry is at or below the local hull plane, with no mounted weapon or pivot.",
        "Three editable recessed rectangular utility bays with inner clamps, guide rails, quick-connects, repair service buses and energy/data contacts; segmented local fairings surround the exact frames without covering the openings.",
        "Three separately named stowed repair arms with flat contact pads and service optics, three spare cassettes, two open service portals, material feeds and the documented internal ENG/GEN/CAP/CRG/REP assemblies; no drills or cutting wheels.",
        "Long tapered open nose, prism longerons, open outriggers, raised warm-grey BRIDGE with viewport/access/sensors, swept tail and two protected engine assemblies.",
        f"Static parent+material grouping audit before export: {grouping}; working target LOD0 <= 64 runtime mesh nodes, not a game value.",
        "Style/technique reference only: Space Adventure commit 18c7e717c8bccf218556fd0eb0454be7ee34676b; no binary imports or gameplay values.",
        "Sixteen coarse padded collision AABBs cover every visible LOD0 part exactly once and may bridge openings; debug geometry remains separate and excluded from runtime.",
    ])


BUILDERS = {"repair_shipyard_ship": build_ship}
