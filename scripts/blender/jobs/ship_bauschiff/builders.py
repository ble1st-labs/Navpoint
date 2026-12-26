"""Single-asset stretched shipyard with editable recessed hardpoint panels.

No boolean, join or modifier apply is used. Annular hull panels are authored
directly from outer/inner loops; all source modifiers remain non-destructive.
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
_CATALOG_SPEC = importlib.util.spec_from_file_location("ship_bauschiff_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = ("LOD0", "LOD1", "LOD2")
ASSET_ID = "ship.concept.01.werft"


def _install_preview_label_layout():
    """Spread temporal labels only; never move a hardpoint or saved source object."""
    if getattr(previews, "_ship_bauschiff_label_layout_installed", False):
        return
    original = previews._pixel_label
    offsets = {"T0": (8.0, 6.0), "S": (-8.0, 7.0), "L": (-10.0, -5.0), "0": (7.0, -6.0), "1": (-7.0, 6.0)}

    def laid_out(collection, text, anchor, right, up, backward, pixel, mat):
        dx, dy = offsets.get(text, (0.0, 0.0))
        shifted = anchor + right * (dx * pixel) + up * (dy * pixel)
        return original(collection, text, shifted, right, up, backward, pixel * 0.55, mat)

    previews._pixel_label = laid_out
    previews._ship_bauschiff_label_layout_installed = True


_install_preview_label_layout()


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


def _box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0, rotation=None, collection=None, role="visible", **props):
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, size, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, role, bevel, rotation=rotation, **props,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None, axis="Z", segments=8, radius_top=None, bevel=0.0, collection=None, role="visible", **props):
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, radius, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments),
        radius_top=radius_top, role=role, bevel=bevel, **props,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None, segments=8, collection=None, role="visible", **props):
    return components.cylinder_between(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        start, end, radius, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, segments=_segments(lod, segments), role=role, **props,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None, axis="Z", segments=12, bevel=0.0, collection=None, role="visible", **props):
    return components.ring(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, outer, inner, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments),
        role=role, bevel=bevel, **props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None, segments=8, rings=4, collection=None, role="visible", **props):
    return components.ellipsoid(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, scale, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments), rings, role, **props,
    )


def _rectangular_frame(ctx, lod, name, parent, hx, hy, z, bar, depth, mat, center_x=0.0, center_y=0.0):
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}", (center_x + side * hx, center_y, z), (bar, 2 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{name}__TopBottom_{side}", (center_x, center_y + side * hy, z), (2 * hx + bar, bar, depth), mat, parent)


def _rectangle_points(hx: float, hy: float, chamfer: float, detailed: bool) -> list[tuple[float, float]]:
    if not detailed:
        return [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)]
    chamfer = min(chamfer, hx * 0.45, hy * 0.45)
    return [
        (-hx + chamfer, -hy), (hx - chamfer, -hy),
        (hx, -hy + chamfer), (hx, hy - chamfer),
        (hx - chamfer, hy), (-hx + chamfer, hy),
        (-hx, hy - chamfer), (-hx, -hy + chamfer),
    ]


def _circle_points(radius: float, count: int) -> list[tuple[float, float]]:
    return [(radius * math.cos(2.0 * math.pi * index / count), radius * math.sin(2.0 * math.pi * index / count)) for index in range(count)]


def _radial_panel_loops(hx: float, hy: float, chamfer: float, radius: float, detailed: bool):
    """Match outer/inner vertices by angle so annular faces cannot cover the opening."""
    base = _rectangle_points(hx, hy, chamfer, detailed)
    count = len(base)

    def cross(first, second):
        return first[0] * second[1] - first[1] * second[0]

    angles = (
        [math.pi / count + 2.0 * math.pi * index / count for index in range(count)]
        if detailed else [math.atan2(y, x) for x, y in base]
    )
    outer = []
    inner = []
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


def _annular_panel(ctx, lod: str, name: str, parent, outer: list[tuple[float, float]], inner: list[tuple[float, float]], axis: str, center, depth: float, mat: str):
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
        {"bay_integration": "editable_annular_panel_no_boolean", "opening": "through_center", "source_editability": "separate_part_unapplied_modifiers"},
    )


def _build_frame(ctx, lod: str, g: dict, parent) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    front = -length * 0.5
    main_start = front + g["nose_length"]
    rear = length * 0.46
    bevel = 0.065 if lod == "LOD0" else (0.028 if lod == "LOD1" else 0.0)
    full_sections = [
        (front + 1.0, 0.45, 0.35),
        (main_start, width * 0.09, height * 0.09),
        (-length * 0.10, width * 0.09, height * 0.09),
        (length * 0.16, width * 0.09, height * 0.09),
        (rear, width * 0.072, height * 0.075),
    ]
    if lod == "LOD1":
        full_sections = [full_sections[0], full_sections[1], full_sections[3], full_sections[4]]
    elif lod == "LOD2":
        full_sections = [full_sections[0], full_sections[1], full_sections[4]]
    _loft(ctx, lod, "FRAME_MID__KeelSpineLoft", [
        {"z": z, "hx": hx, "hy": hy, "cy": -height * 0.10, "chamfer": min(0.32, hx * 0.30, hy * 0.30)}
        for z, hx, hy in full_sections
    ], "gunmetal", parent, bevel)
    dorsal_z = [-length * 0.18, length * 0.05, length * 0.34]
    if lod != "LOD0":
        dorsal_z = [dorsal_z[0], dorsal_z[-1]]
    _loft(ctx, lod, "FRAME_MID__DorsalSpineLoft", [
        {"z": z, "hx": 0.46, "hy": 0.34, "cy": height * 0.30, "chamfer": 0.12}
        for z in dorsal_z
    ], "dark_steel", parent, bevel * 0.5)

    for side in (-1, 1):
        label = _side_name(side)
        points = [
            (side * width * 0.40, main_start),
            (side * width * 0.47, main_start + 0.8),
            (side * width * 0.47, rear - 0.8),
            (side * width * 0.40, rear),
        ]
        _prism(ctx, lod, f"RAIL_{label}__LongeronPrism", points, -height * 0.12, 0.55, "warm_grey", parent, bevel * 0.45)
        if lod != "LOD2":
            _between(ctx, lod, f"RAIL_{label}__UtilityConduit", (side * width * 0.435, height * 0.015, main_start), (side * width * 0.435, height * 0.015, rear), 0.12, "utility", parent, segments=6)
        if lod != "LOD2":
            accent_points = [
                (side * width * 0.465, main_start + 1.0),
                (side * width * 0.485, main_start + 1.0),
                (side * width * 0.485, rear - 1.0),
                (side * width * 0.465, rear - 1.0),
            ]
            _prism(ctx, lod, f"RAIL_{label}__AccentStrip", accent_points, -height * 0.12 + 0.30, 0.055, "hazard", parent)

    cross_count = {"LOD0": 6, "LOD1": 4, "LOD2": 1}[lod]
    for index in range(cross_count):
        z = _lerp(main_start, rear, index / max(1, cross_count - 1))
        _between(ctx, lod, f"FRAME_MID__Crossbeam_{index}", (-width * 0.43, -height * 0.10, z), (width * 0.43, -height * 0.10, z), 0.24, "warm_grey" if index % 2 else "dark_steel", parent, segments=8)
    brace_count = {"LOD0": 5, "LOD1": 3, "LOD2": 0}[lod]
    for index in range(brace_count):
        z0 = _lerp(main_start, rear, index / (brace_count + 1))
        z1 = _lerp(main_start, rear, (index + 1) / (brace_count + 1))
        _between(ctx, lod, f"FRAME_MID__DiagonalBrace_{index}", (-width * 0.42, -height * 0.10, z0), (width * 0.42, height * 0.02, z1), 0.14, "gunmetal", parent, segments=6)

    front_hx, front_hy = width * 0.14, height * 0.12
    rear_hx, rear_hy = width * 0.34, height * 0.20
    front_y, rear_y = -height * 0.02, -height * 0.02
    for side in (-1, 1):
        points = [
            (side * width * 0.10, front),
            (side * width * 0.16, front),
            (side * width * 0.39, main_start),
            (side * width * 0.32, main_start),
        ]
        _prism(ctx, lod, f"FRAME_FWD__{'Port' if side < 0 else 'Starboard'}Prong", points, -height * 0.06, 0.55, "warm_grey", parent, bevel * 0.45)
    _rectangular_frame(ctx, lod, "FRAME_FWD__OpenCradle__FrontFrame", parent, front_hx, front_hy, front + 0.30, 0.28, 0.34, "warm_grey", center_y=front_y)
    if lod != "LOD2":
        _rectangular_frame(ctx, lod, "FRAME_FWD__OpenCradle__RearFrame", parent, rear_hx, rear_hy, main_start, 0.32, 0.38, "gunmetal", center_y=rear_y)
    rail_sides = (-1, 1) if lod == "LOD0" else ((1,) if lod == "LOD1" else ())
    for side_x in (-1, 1):
        for side_y in rail_sides:
            _between(
                ctx, lod, f"FRAME_FWD__CradleRail_{side_x}_{side_y}",
                (side_x * front_hx, front_y + side_y * front_hy, front + 0.30),
                (side_x * rear_hx, rear_y + side_y * rear_hy, main_start),
                0.14, "gunmetal", parent, segments=6,
            )

    wing_z = length * 0.10
    wing_front = wing_z - g["wing_chord"] * 0.5
    wing_rear = wing_z + g["wing_chord"] * 0.5
    for side in (-1, 1):
        label = _side_name(side)
        x_root = side * width * 0.47
        x_tip = side * g["wing_span"] * 0.50
        y = -height * 0.08
        for spar_name, z in (("ForeSparPrism", wing_z - g["wing_chord"] * 0.42), ("AftSparPrism", wing_z + g["wing_chord"] * 0.42)):
            points = [(x_root, z - 0.22), (x_tip, z - 0.16), (x_tip, z + 0.16), (x_root, z + 0.22)]
            _prism(ctx, lod, f"WING_{label}__{spar_name}", points, y, 0.42, "warm_grey", parent, bevel * 0.35)
            if lod != "LOD2":
                accent = [(x_root, z + 0.23), (x_tip, z + 0.17), (x_tip, z + 0.23), (x_root, z + 0.29)]
                _prism(ctx, lod, f"WING_{label}__{spar_name}Accent", accent, y + 0.24, 0.055, "hazard", parent)
        fractions = {"LOD0": (0.10, 0.30, 0.50, 0.70, 0.90), "LOD1": (0.20, 0.55, 0.90), "LOD2": (0.90,)}[lod]
        for index, fraction in enumerate(fractions):
            x = _lerp(x_root, x_tip, fraction)
            _between(ctx, lod, f"WING_{label}__Rib_{index}", (x, y, wing_front), (x, y, wing_rear), 0.16, "dark_steel", parent, segments=6)
        brace_count = {"LOD0": 3, "LOD1": 1, "LOD2": 0}[lod]
        for index in range(brace_count):
            fraction = 0.20 + index * 0.28
            _between(ctx, lod, f"WING_{label}__Diagonal_{index}", (_lerp(x_root, x_tip, fraction), y, wing_front), (_lerp(x_root, x_tip, fraction + 0.20), y + height * 0.08, wing_rear), 0.11, "gunmetal", parent, segments=6)
        _between(ctx, lod, f"WING_{label}__TipRail", (x_tip, y, wing_front), (x_tip, y, wing_rear), 0.22, "dark_steel", parent, segments=8)
        if lod != "LOD2":
            _box(ctx, lod, f"WING_{label}__UtilityBus", (x_tip, y + height * 0.20, wing_z), (0.55, 0.38, 1.40), "utility", parent, 0.025 if lod == "LOD0" else 0.0)

    # Closed armored industrial hull enclosing the internal construction bay.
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
        # Bevelled shoulder bolster + distinct shipyard gantry shoulder fairing.
        sx = side * width * 0.39
        _loft(ctx, lod, f"HULL_SHELL__Shoulder_{label}", [
            {"z": main_start + 2.0, "hx": 1.15, "hy": 0.55, "cx": sx, "cy": height * 0.40, "chamfer": 0.25},
            {"z": 0.0, "hx": 1.45, "hy": 0.85, "cx": sx, "cy": height * 0.44, "chamfer": 0.32},
            {"z": rear * 0.75, "hx": 1.35, "hy": 0.75, "cx": sx, "cy": height * 0.42, "chamfer": 0.28},
        ], "dark_steel", parent, bevel * 0.4)
    # Solid armored turret-deck pedestal closing the gap under DORSAL_HULL.
    _loft(ctx, lod, "HULL_SHELL__TurretPedestal", [
        {"z": -10.5, "hx": width * 0.34, "hy": 1.85, "cy": height * 0.62, "chamfer": 0.55},
        {"z": 0.0, "hx": width * 0.36, "hy": 2.15, "cy": height * 0.64, "chamfer": 0.60},
        {"z": 10.5, "hx": width * 0.34, "hy": 1.85, "cy": height * 0.62, "chamfer": 0.55},
    ], "gunmetal", parent, bevel * 0.5)


def _build_dorsal_fairing(ctx, lod: str, g: dict, parent, side: int, root_parent) -> None:
    """Flush segmented deck around the slew opening, with an open support truss."""
    label = _side_name(side)
    deck = g["body_height"] * 0.72 + g["tail_height"] * 0.22
    base = g["body_height"] * 0.30
    segment_count = 2 if lod == "LOD0" else 1
    for range_name, start, end in (("Front", -10.0, -2.65), ("Rear", 2.65, 10.0)):
        for index in range(segment_count):
            z0 = _lerp(start, end, index / segment_count) + (0.025 if index else 0.0)
            z1 = _lerp(start, end, (index + 1) / segment_count) - (0.025 if index + 1 < segment_count else 0.0)
            zc, zlen = (z0 + z1) * 0.5, z1 - z0
            _box(ctx, lod, f"DORSAL_HULL__SideFairing_{label}_{range_name}_{index}", (0, deck, zc), (1.70, 0.14, zlen), "warm_grey", parent)
            if side == 1:
                _box(ctx, lod, f"DORSAL_HULL__{range_name}Deck_{index}", (0, deck, zc), (3.20, 0.14, zlen), "gunmetal" if range_name == "Front" else "warm_grey", root_parent)
            if lod == "LOD0":
                _box(ctx, lod, f"DORSAL_HULL__Accent_{label}_{range_name}_{index}", (side * 0.78, deck + 0.09, zc), (0.12, 0.035, zlen * 0.90), "hazard", parent)
    support_zs = (-6.0, 6.0) if lod == "LOD0" else (0.0,)
    for z in support_zs:
        top_z = z * 0.45 if lod == "LOD0" else 0.0
        _between(ctx, lod, f"DORSAL_HULL__SlopedSupport_{label}_{z}", (0, base, z), (0, deck - 0.12, top_z), 0.16, "dark_steel", parent, segments=6)
        if side == 1:
            _between(ctx, lod, f"DORSAL_HULL__BaseCrossbeam_{z}", (-2.45, base, z), (2.45, base, z), 0.18, "dark_steel", root_parent, segments=6)
    _between(ctx, lod, f"DORSAL_HULL__LowerRail_{label}", (0, base, -6.0), (0, base, 6.0), 0.14, "gunmetal", parent, segments=6)


def _build_bridge(ctx, lod: str, g: dict, bridge, sensor) -> None:
    """Wide, low-profile armored shipyard command bunker integrated into the hull."""
    height = g["body_height"]
    cab_y = height * 0.14
    bevel = 0.05 if lod == "LOD0" else (0.022 if lod == "LOD1" else 0.0)
    pedestal = [
        {"z": -2.8, "hx": 2.10, "hy": 0.35, "cy": 0.25, "chamfer": 0.22},
        {"z": 2.6, "hx": 2.25, "hy": 0.45, "cy": 0.30, "chamfer": 0.26},
    ]
    _loft(ctx, lod, "BRIDGE__Pedestal", pedestal, "dark_steel", bridge, bevel)
    sections = [
        {"z": -2.7, "hx": 2.00, "hy": 0.58, "cy": cab_y, "chamfer": 0.26},
        {"z": -1.6, "hx": 2.45, "hy": 0.78, "cy": cab_y, "chamfer": 0.34},
        {"z": 1.6, "hx": 2.45, "hy": 0.78, "cy": cab_y, "chamfer": 0.34},
        {"z": 2.5, "hx": 1.95, "hy": 0.58, "cy": cab_y, "chamfer": 0.26},
    ]
    if lod == "LOD1":
        sections = [sections[0], sections[1], sections[-1]]
    elif lod == "LOD2":
        sections = [sections[0], sections[-1]]
    _loft(ctx, lod, "BRIDGE__ArmoredCab", sections, "warm_grey", bridge, bevel)
    _box(ctx, lod, "BRIDGE__ViewportSlit", (0, cab_y + 0.14, -2.74), (3.45, 0.28, 0.14), "sensor", bridge)
    _box(ctx, lod, "BRIDGE__ViewportBrow", (0, cab_y + 0.42, -2.78), (3.70, 0.18, 0.24), "gunmetal", bridge, bevel * 0.4)
    _box(ctx, lod, "BRIDGE__ViewportLowerArmor", (0, cab_y - 0.18, -2.78), (3.60, 0.18, 0.22), "dark_steel", bridge)
    _box(ctx, lod, "BRIDGE__Roof", (0, cab_y + 0.88, 0.15), (4.4, 0.20, 3.6), "gunmetal", bridge, bevel * 0.5)
    if lod == "LOD0":
        _box(ctx, lod, "BRIDGE__RoofAccent", (0, cab_y + 1.00, 0.15), (0.48, 0.055, 3.20), "hazard", bridge)
    for side in (-1, 1):
        _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 2.38, cab_y, 0), (0.24, 1.15, 3.4), "dark_steel", bridge, bevel * 0.35)
    if lod != "LOD2":
        _box(ctx, lod, "BRIDGE__AccessDoorFrame", (0, cab_y, 2.53), (1.85, 1.25, 0.16), "gunmetal", bridge)
    _box(ctx, lod, "BRIDGE__AccessDoor", (0, cab_y, 2.64), (1.48, 1.05, 0.12), "utility", bridge)
    rung_count = {"LOD0": 3, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(rung_count):
        y = _lerp(0.45, cab_y + 0.10, index / max(1, rung_count - 1))
        _box(ctx, lod, f"BRIDGE__AccessRung_{index}", (-2.53, y, 0.75), (0.16, 0.10, 0.85), "warm_grey", bridge)
    if lod != "LOD2":
        _between(ctx, lod, "BRIDGE__AccessRail", (-2.62, 0.35, 0.25), (-2.62, cab_y + 0.25, 0.25), 0.05, "warm_grey", bridge, segments=6)
        _between(ctx, lod, "BRIDGE__AccessRailRear", (-2.62, 0.35, 1.25), (-2.62, cab_y + 0.25, 1.25), 0.05, "warm_grey", bridge, segments=6)
    _cylinder(ctx, lod, "SENSOR__Mast", (0, 0.38, 0), 0.12, 0.68, "dark_steel", sensor, axis="Y", segments=8)
    _ellipsoid(ctx, lod, "SENSOR__Head", (0, 0.82, 0), (0.48, 0.24, 0.58), "warm_grey", sensor, segments=8, rings=4 if lod == "LOD0" else 3)
    _cylinder(ctx, lod, "SENSOR__Optic", (0, 0.82, -0.52), 0.20, 0.14, "sensor", sensor, segments=12)
    if lod != "LOD2":
        _between(ctx, lod, "SENSOR__Antenna", (0, 1.00, 0), (0, 1.45, 0), 0.045, "utility", sensor, segments=6)
        _ring(ctx, lod, "SENSOR__DishRim", (0, 1.05, 0.15), 0.48, 0.36, 0.09, "warm_grey", sensor, axis=(0.30, 1.0, -0.20), segments=12)
    if lod == "LOD0":
        for side in (-1, 1):
            _box(ctx, lod, f"SENSOR__ConstructionPod_{side}", (side * 0.48, 1.45, -0.10), (0.25, 0.34, 0.62), "utility", sensor)


def _build_tail(ctx, lod: str, g: dict, parent) -> None:
    tail_height = g["tail_height"]
    half_chord = g["wing_chord"] * 0.275
    sides = (-1, 1) if lod == "LOD0" else (0,)
    for side in sides:
        x = side * 0.32
        top = (x, tail_height * 0.50, 0)
        fore = (x, -tail_height * 0.50, -half_chord)
        rear = (x, -tail_height * 0.50, half_chord)
        _between(ctx, lod, f"TAIL__FinTruss_{side}__Fore", fore, top, 0.13, "warm_grey", parent, segments=6)
        _between(ctx, lod, f"TAIL__FinTruss_{side}__Rear", rear, top, 0.13, "warm_grey", parent, segments=6)
        if lod == "LOD0":
            _between(ctx, lod, f"TAIL__FinTruss_{side}__Bottom", fore, rear, 0.11, "dark_steel", parent, segments=6)
    _box(ctx, lod, "TAIL__Crossbar", (0, tail_height * 0.28, 0), (1.40, 0.25, g["wing_chord"] * 0.45), "gunmetal", parent)
    if lod == "LOD0":
        _box(ctx, lod, "TAIL__Accent", (0, tail_height * 0.28 + 0.15, 0), (0.38, 0.055, g["wing_chord"] * 0.42), "hazard", parent)


def _build_engine(ctx, lod: str, g: dict, parent, side: int) -> None:
    label = _side_name(side)
    radius, length = g["engine_radius"], g["engine_length"]
    prefix = f"ENGINE_{label}"
    _cylinder(ctx, lod, f"{prefix}__Housing", (0, 0, 0), radius, length, "dark_steel", parent, segments=12, bevel=0.035 if lod == "LOD0" else 0.0)
    if lod != "LOD2":
        _ring(ctx, lod, f"{prefix}__FrontCollar", (0, 0, -length * 0.5 + 0.05), radius, radius * 0.68, 0.28, "hazard", parent, segments=12)
    _ring(ctx, lod, f"{prefix}__NozzleRing", (0, 0, length * 0.5 - 0.05), radius, radius * 0.62, 0.42, "warm_grey", parent, segments=12 if lod != "LOD2" else 8)
    _cylinder(ctx, lod, f"{prefix}__Core", (0, 0, length * 0.5 + 0.18), radius * 0.58, 0.08, "engine", parent, segments=12 if lod != "LOD2" else 8)
    strut_count = {"LOD0": 4, "LOD1": 2, "LOD2": 2}[lod]
    for index in range(strut_count):
        angle = 2.0 * math.pi * index / strut_count
        _box(ctx, lod, f"{prefix}__NozzleStrut_{index}", (radius * 0.80 * math.cos(angle), radius * 0.80 * math.sin(angle), length * 0.5 + 0.13), (0.16, 0.16, 0.55), "dark_steel", parent)
    fin_count = {"LOD0": 3, "LOD1": 1, "LOD2": 0}[lod]
    for side_x in (-1, 1):
        for index in range(fin_count):
            z = _lerp(-length * 0.28, length * 0.28, index / max(1, fin_count - 1))
            _box(ctx, lod, f"{prefix}__CoolingFin_{side_x}_{index}", (side_x * radius * 0.96, 0, z), (0.18, radius * 1.10, 0.16), "warm_grey", parent)
    if lod == "LOD0":
        _between(ctx, lod, f"{prefix}__FeedConduit", (0, radius * 0.80, -length * 0.30), (0, radius * 1.25, length * 0.25), 0.10, "utility", parent, segments=6)


def _module_prefix(module: str, index: int) -> str:
    return f"INTERNAL__{module.replace('-', '_')}_{index}"


def _build_internal_modules(ctx, lod: str, g: dict, parent, modules: list[dict]) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    for entry in modules:
        module, count = entry["module"], entry["count"]
        for index in range(count):
            prefix = _module_prefix(module, index)
            if module == "ENG-L":
                z = length * 0.31
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.06, "hx": width * 0.09, "hy": height * 0.10, "cy": height * 0.06, "chamfer": 0.25},
                    {"z": z + length * 0.06, "hx": width * 0.09, "hy": height * 0.10, "cy": height * 0.06, "chamfer": 0.25},
                ], "dark_steel", parent, 0.04 if lod == "LOD0" else 0.0)
                _box(ctx, lod, f"{prefix}__Status", (0, height * 0.17, z), (width * 0.08, 0.10, length * 0.055), "engine", parent)
            elif module == "GEN-L":
                x = (index - (count - 1) * 0.5) * width * 0.42
                y, z = -height * 0.02, length * 0.15
                radius, depth = width * 0.055, length * 0.11
                _cylinder(ctx, lod, f"{prefix}__Housing", (x, y, z), radius, depth, "warm_grey", parent, segments=10, bevel=0.025 if lod == "LOD0" else 0.0)
                if lod != "LOD2":
                    _ring(ctx, lod, f"{prefix}__FrontRing", (x, y, z - depth * 0.5), radius * 1.15, radius * 0.75, 0.18, "utility", parent, segments=10)
                if lod != "LOD2":
                    _box(ctx, lod, f"{prefix}__Status", (x, y + radius * 1.05, z), (radius * 0.55, 0.10, depth * 0.55), "utility", parent)
            elif module == "CAP-L":
                x = (index - (count - 1) * 0.5) * width * 0.36
                y, z = height * 0.16, length * 0.27
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.04, "hx": width * 0.065, "hy": height * 0.09, "cy": y, "chamfer": 0.20},
                    {"z": z + length * 0.04, "hx": width * 0.065, "hy": height * 0.09, "cy": y, "chamfer": 0.20},
                ], "dark_steel", parent, 0.035 if lod == "LOD0" else 0.0)
                if lod != "LOD2":
                    _box(ctx, lod, f"{prefix}__Status", (x, y + height * 0.10, z), (width * 0.045, 0.10, length * 0.045), "utility", parent)
                if lod == "LOD0":
                    for side in (-1, 1):
                        _cylinder(ctx, lod, f"{prefix}__Cell_{side}", (x + side * width * 0.035, y, z), width * 0.018, length * 0.075, "warm_grey", parent, segments=6)
            elif module == "CRG-L":
                x, y, z = -width * 0.20, -height * 0.16, -length * 0.02
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.06, "hx": width * 0.11, "hy": 0.18, "cy": y, "chamfer": 0.08},
                    {"z": z + length * 0.06, "hx": width * 0.11, "hy": 0.18, "cy": y, "chamfer": 0.08},
                ], "dark_steel", parent)
                ends = ("Front", "Rear") if lod == "LOD0" else (("Front",) if lod == "LOD1" else ())
                for end in ends:
                    frame_z = z + (-length * 0.05 if end == "Front" else length * 0.05)
                    _rectangular_frame(ctx, lod, f"{prefix}__RackFrame__{end}Frame", parent, width * 0.10, height * 0.12, frame_z, 0.16, 0.20, "utility", center_x=x, center_y=-height * 0.08)
                if lod == "LOD0":
                    for side in (-1, 1):
                        _between(ctx, lod, f"{prefix}__RackRail_{side}", (x + side * width * 0.10, height * 0.04, z - length * 0.05), (x + side * width * 0.10, height * 0.04, z + length * 0.05), 0.10, "warm_grey", parent, segments=6)
            elif module == "PRD-L":
                x, y, z = width * 0.22, height * 0.02, -length * 0.11
                radius, depth = width * 0.065, length * 0.12
                _cylinder(ctx, lod, f"{prefix}__Housing", (x, y, z), radius, depth, "warm_grey", parent, segments=10, bevel=0.03 if lod == "LOD0" else 0.0)
                if lod != "LOD2":
                    _ring(ctx, lod, f"{prefix}__ProductionRing", (x, y, z - depth * 0.5), radius * 1.18, radius * 0.72, 0.22, "utility", parent, segments=10)
                    _between(ctx, lod, f"{prefix}__FeedConduit", (x, y, z - depth * 0.5), (width * 0.27, height * 0.15, -length * 0.30), 0.12, "utility", parent, segments=6)
            elif module == "REP-M":
                x, y, z = -width * 0.22, height * 0.08, -length * 0.09
                _loft(ctx, lod, f"{prefix}__Housing", [
                    {"z": z - length * 0.05, "hx": width * 0.07, "hy": height * 0.10, "cy": y, "chamfer": 0.20},
                    {"z": z + length * 0.05, "hx": width * 0.07, "hy": height * 0.10, "cy": y, "chamfer": 0.20},
                ], "warm_grey", parent, 0.03 if lod == "LOD0" else 0.0)
                _box(ctx, lod, f"{prefix}__AccessPanel", (x - width * 0.075, y, z), (0.12, height * 0.12, length * 0.065), "utility", parent)
                if lod == "LOD0":
                    for side in (-1, 1):
                        _cylinder(ctx, lod, f"{prefix}__ServiceCanister_{side}", (x, y + height * 0.13, z + side * length * 0.025), width * 0.025, length * 0.055, "dark_steel", parent, segments=8)
            else:
                raise ValueError(f"Unsupported internal module {module}")


def _build_spares(ctx, lod: str, g: dict, parent) -> None:
    width, height, length = g["body_width"], g["body_height"], g["length"]
    x, y, z = width * 0.34, height * 0.10, length * 0.02
    ends = ("Front", "Rear") if lod == "LOD0" else (("Front",) if lod == "LOD1" else ())
    for end in ends:
        frame_z = z + (-1.25 if end == "Front" else 1.25)
        _rectangular_frame(ctx, lod, f"SPARES__Rack__{end}Frame", parent, width * 0.07, height * 0.12, frame_z, 0.15, 0.18, "dark_steel", center_x=x, center_y=y)
    cassette_count = 2 if lod == "LOD0" else 1
    for index in range(cassette_count):
        cassette_z = z + (index - (cassette_count - 1) * 0.5) * 1.35
        _box(ctx, lod, f"SPARES__Cassette_{index}__Module", (x, y, cassette_z), (width * 0.10, height * 0.16, 1.05), "utility" if index == 0 else "warm_grey", parent, 0.035 if lod == "LOD0" else 0.0)
        if lod == "LOD0":
            _box(ctx, lod, f"SPARES__Cassette_{index}__Handle", (x + width * 0.055, y, cassette_z), (0.12, 0.18, 0.55), "hazard", parent)


def _build_role_equipment(ctx, lod: str, g: dict, parent) -> None:
    length, width, height = g["length"], g["body_width"], g["body_height"]
    portal_count = {"LOD0": 2, "LOD1": 2, "LOD2": 1}[lod]
    for index in range(portal_count):
        z = -length * (0.36 - index * 0.09)
        top = height * (0.58 - index * 0.08)
        for side in (-1, 1):
            label = _side_name(side)
            _between(ctx, lod, f"CONSTRUCTION__GantryColumn_{index}_{label}", (side * width * 0.30, -height * 0.10, z), (side * width * 0.30, top, z), 0.28, "dark_steel", parent, segments=8)
        _between(ctx, lod, f"CONSTRUCTION__GantryBeam_{index}", (-width * 0.30, top, z), (width * 0.30, top, z), 0.32, "hazard", parent, segments=10)
        _box(ctx, lod, f"CONSTRUCTION__Trolley_{index}", (0, top, z), (1.40, 0.55, 1.20), "utility", parent, 0.04 if lod == "LOD0" else 0.0)
        if lod == "LOD0" or (lod == "LOD1" and index == 0):
            _between(ctx, lod, f"CONSTRUCTION__HoistCable_{index}", (0, top - 0.03, z), (0, height * 0.20, z - 0.80), 0.08, "warm_grey", parent, segments=6)
            _ring(ctx, lod, f"CONSTRUCTION__HoistRing_{index}", (0, height * 0.16, z - 0.80), 0.55, 0.34, 0.18, "warm_grey", parent, axis="X", segments=12)
        if lod == "LOD0" and index == 0:
            _rectangular_frame(ctx, lod, "CONSTRUCTION__AssemblyCradle__FrontFrame", parent, width * 0.16, height * 0.10, z - 1.0, 0.18, 0.25, "warm_grey", center_y=height * 0.05)
    feed_segments = {"LOD0": 3, "LOD1": 2, "LOD2": 0}[lod]
    for side in (-1, 1):
        label = _side_name(side)
        points = [
            (side * width * 0.38, -height * 0.05, length * 0.20),
            (side * width * 0.43, height * 0.015, length * 0.02),
            (side * width * 0.43, height * 0.015, -length * 0.18),
            (side * width * 0.30, height * 0.15, -length * 0.36),
        ]
        for index in range(feed_segments):
            _between(ctx, lod, f"CONSTRUCTION__MaterialFeed_{label}_{index}", points[index], points[index + 1], 0.11, "utility", parent, segments=6)


def _build_workarm(ctx, lod: str, parent, definition: dict, assignment: dict, g: dict) -> None:
    hardpoint_id = definition["id"]
    index = int(hardpoint_id.rsplit(".", 1)[1])
    side = -1 if index % 2 == 0 else 1
    row = index // 2
    width, height, length = g["body_width"], g["body_height"], g["length"]
    x = side * (width * 0.34 + row * 0.65)
    y = height * 0.30 + row * 0.55
    z = -length * 0.02 + row * 2.0
    base = (x, y, z - 3.0)
    elbow = (x - side * 0.60, y + 0.65, z + 2.50)
    wrist = (x - side * 1.10, y + 0.25, z - 1.0)
    prefix = f"WORKARM__{hardpoint_id}"
    _between(ctx, lod, f"{prefix}__UpperArm", base, elbow, 0.20, "hazard", parent, segments=8)
    _between(ctx, lod, f"{prefix}__Forearm", elbow, wrist, 0.16, "warm_grey", parent, segments=8)
    if lod != "LOD2":
        _cylinder(ctx, lod, f"{prefix}__Joint_0", base, 0.30, 0.46, "dark_steel", parent, axis="X", segments=8)
        _cylinder(ctx, lod, f"{prefix}__Joint_1", elbow, 0.26, 0.40, "dark_steel", parent, axis="X", segments=8)
    if assignment["role_key"] == "construction":
        if lod == "LOD2":
            for side_x in (-1,):
                _box(ctx, lod, f"{prefix}__ConstructionGuide_{side_x}", (wrist[0] + side_x * 0.32, wrist[1], wrist[2] - 0.40), (0.12, 0.55, 0.70), "warm_grey", parent)
        else:
            _rectangular_frame(ctx, lod, f"{prefix}__Cradle__FF", parent, 0.42, 0.32, wrist[2] - 0.45, 0.10, 0.16, "warm_grey", center_x=wrist[0], center_y=wrist[1])
    else:
        for side_x in (-1, 1):
            if lod == "LOD0":
                _between(ctx, lod, f"{prefix}__TransferConduit_{side_x}", (wrist[0] + side_x * 0.18, wrist[1], wrist[2]), (wrist[0] + side_x * 0.18, wrist[1], wrist[2] - 1.0), 0.07, "utility", parent, segments=6)
        _ring(ctx, lod, f"{prefix}__TransferRing", (wrist[0], wrist[1], wrist[2] - 1.0), 0.32, 0.20, 0.14, "utility", parent, segments=10 if lod != "LOD2" else 8)


def _build_turret_socket(ctx, lod: str, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    prefix = f"SLEW__{hardpoint_id}"
    detailed = lod == "LOD0"
    outer, inner = _radial_panel_loops(3.25, 2.65, 0.45, 1.25, detailed)
    _annular_panel(ctx, lod, f"{prefix}__DorsalPanel", frame, outer, inner, "Y", (0, 0, 0), 0.16, "warm_grey")
    _ring(ctx, lod, f"{prefix}__RecessLiner", (0, -0.36, 0), 1.28, 1.20, 0.68, "dark_steel", frame, axis="Y", segments=12 if lod != "LOD2" else 8)
    _ring(ctx, lod, f"{prefix}__LowerRace", (0, -0.58, 0), 1.18, 0.92, 0.16, "gunmetal", frame, axis="Y", segments=12 if lod != "LOD2" else 8)
    _ring(ctx, lod, f"{prefix}__UpperRace", (0, -0.20, 0), 1.18, 0.92, 0.14, "warm_grey", frame, axis="Y", segments=12 if lod != "LOD2" else 8)
    if lod != "LOD2":
        _ring(ctx, lod, f"{prefix}__RecessFloor", (0, -0.70, 0), 1.18, 0.92, 0.12, "dark_steel", frame, axis="Y", segments=12)
    tooth_count = {"LOD0": 12, "LOD1": 8, "LOD2": 2}[lod]
    for index in range(tooth_count):
        angle = 2.0 * math.pi * index / tooth_count
        _box(ctx, lod, f"{prefix}__SlewTooth_{index}", (1.10 * math.cos(angle), -0.36, 1.10 * math.sin(angle)), (0.14, 0.18, 0.20), "hazard" if index == 0 and detailed else "gunmetal", frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
    cage_count = {"LOD0": 8, "LOD1": 4, "LOD2": 0}[lod]
    for index in range(cage_count):
        angle = 2.0 * math.pi * index / cage_count
        _box(ctx, lod, f"{prefix}__BearingCage_{index}", (0.98 * math.cos(angle), -0.40, 0.98 * math.sin(angle)), (0.16, 0.20, 0.16), "warm_grey", frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
    _box(ctx, lod, f"{prefix}__EnergyDataConnector", (0.85, -0.52, 0.55), (0.32, 0.22, 0.28), "utility", frame)
    if lod != "LOD2":
        _box(ctx, lod, f"{prefix}__DataContact", (0.85, -0.38, 0.55), (0.18, 0.08, 0.16), "warm_grey", frame)
    _box(ctx, lod, f"{prefix}__AlignmentMark", (0, 0.090, 1.55), (0.65, 0.016, 0.16), "hazard", frame)


def _build_utility_fairing(ctx, lod: str, g: dict, parent, side: int, definitions: list[dict]) -> None:
    label = _side_name(side)
    width, height, length = g["body_width"], g["body_height"], g["length"]
    own = [item for item in definitions if (item["local_position"][0] < 0) == (side < 0)]
    min_x = min(abs(item["local_position"][0]) for item in own)
    max_x = max(abs(item["local_position"][0]) for item in own)
    max_z = max(item["local_position"][2] for item in own)
    inner_x = side * (min_x - 1.80)
    outer_x = side * (max_x + 1.65)
    center_x = (inner_x + outer_x) * 0.5
    panel_width = abs(outer_x - inner_x)
    y_bottom, y_top = 0.0, 3.55
    start = length * 0.25 - 0.50
    end = max_z + 1.0
    segment_count = {"LOD0": 3, "LOD1": 2, "LOD2": 1}[lod]
    for index in range(segment_count):
        z0 = _lerp(start, end, index / segment_count) + (0.03 if index else 0.0)
        z1 = _lerp(start, end, (index + 1) / segment_count) - (0.03 if index + 1 < segment_count else 0.0)
        zc, zlen = (z0 + z1) * 0.5, z1 - z0
        _box(ctx, lod, f"HULL_UTILITY_{label}__BottomPanel_{index}", (center_x, y_bottom, zc), (panel_width, 0.14, zlen), "warm_grey", parent)
        _box(ctx, lod, f"HULL_UTILITY_{label}__OuterPanel_{index}", (outer_x, 0.15, zc), (0.14, 0.30, zlen), "warm_grey", parent)
        _box(ctx, lod, f"HULL_UTILITY_{label}__InnerPanel_{index}", (inner_x, 0.15, zc), (0.14, 0.30, zlen), "gunmetal", parent)
        edges = (("Outer", outer_x - side * 0.25), ("Inner", inner_x + side * 0.25)) if lod != "LOD2" else (("Outer", outer_x - side * 0.25),)
        for edge_name, x in edges:
            _box(ctx, lod, f"HULL_UTILITY_{label}__TopPanel{edge_name}_{index}", (x, y_top, zc), (0.45, 0.14, zlen), "gunmetal", parent)
        if lod == "LOD0":
            _box(ctx, lod, f"HULL_UTILITY_{label}__AccentStrip_{index}", (outer_x - side * 0.25, y_top + 0.09, zc), (0.12, 0.035, zlen * 0.90), "hazard", parent)
    post_zs = [item["local_position"][2] for item in own]
    if lod == "LOD0":
        post_zs = [start, *post_zs, end]
    for index, z in enumerate(post_zs):
        for edge_name, x in (("Inner", inner_x), ("Outer", outer_x)):
            _box(ctx, lod, f"HULL_UTILITY_{label}__FramePost_{edge_name}_{index}", (x, (y_bottom + y_top) * 0.5, z), (0.14, y_top - y_bottom, 0.14), "dark_steel", parent)
    _box(ctx, lod, f"HULL_UTILITY_{label}__FrontFairingLower", (center_x, (-height * 0.08 + y_bottom) * 0.5, start), (panel_width, y_bottom + height * 0.08, 0.14), "warm_grey", parent)


def _build_utility_socket(ctx, lod: str, g: dict, definition: dict, assignment: dict, frame, fairing_parent, side: int, all_definitions: list[dict]) -> None:
    hardpoint_id = definition["id"]
    prefix = f"BAY__{hardpoint_id}"
    detailed = lod == "LOD0"
    outer = _rectangle_points(1.45, 1.00, 0.18, detailed)
    inner = _rectangle_points(0.95, 0.58, 0.10, detailed)
    _annular_panel(ctx, lod, f"{prefix}__Panel", frame, outer, inner, "Z", (0, 0, 0), 0.14, "warm_grey")
    sleeve_outer = _rectangle_points(1.04, 0.67, 0.10, detailed)
    sleeve_inner = _rectangle_points(0.96, 0.59, 0.10, detailed)
    _annular_panel(ctx, lod, f"{prefix}__RecessWall", frame, sleeve_outer, sleeve_inner, "Z", (0, 0, 0.325), 0.65, "dark_steel")
    _box(ctx, lod, f"{prefix}__Backplate", (0, 0, 0.71), (1.90, 1.16, 0.10), "dark_steel", frame)
    for side_x, token in ((-1, "ClampLeft"), (1, "ClampRight")):
        _box(ctx, lod, f"{prefix}__{token}", (side_x * 0.80, 0, 0.34), (0.14, 0.86, 0.48), "gunmetal", frame)
    for side_x in (-1, 1):
        for side_y in (-1, 1):
            if lod == "LOD2" and (side_y < 0 or side_x > 0):
                continue
            _box(ctx, lod, f"{prefix}__GuideRail_{side_x}_{side_y}", (side_x * 0.55, side_y * 0.42, 0.32), (0.10, 0.10, 0.55), "warm_grey", frame)
    _box(ctx, lod, f"{prefix}__EnergyDataConnector", (0, -0.40, 0.60), (0.42, 0.18, 0.16), "utility", frame)
    if lod != "LOD2":
        for side_x, token in ((-1, "EnergyContact"), (1, "DataContact")):
            _box(ctx, lod, f"{prefix}__{token}", (side_x * 0.15, -0.40, 0.50), (0.10, 0.10, 0.12), "warm_grey" if side_x < 0 else "utility", frame)
    _ring(ctx, lod, f"{prefix}__QuickConnect", (-0.42, 0.05, 0.57), 0.26, 0.17, 0.14, "utility", frame, segments=10 if lod != "LOD2" else 8)
    _box(ctx, lod, f"{prefix}__RoleKey", (0, 0.82, -0.085), (0.48, 0.16, 0.035), "hazard", frame)
    if assignment["role_key"] == "construction":
        _box(ctx, lod, f"{prefix}__RoleInterface__ConstructionStop", (0.35, 0, 0.55), (0.55, 0.65, 0.12), "warm_grey", frame)
        if lod != "LOD2":
            for side_x in (-1, 1):
                _box(ctx, lod, f"{prefix}__RoleInterface__GuideShoe_{side_x}", (side_x * 0.55, 0, 0.15), (0.18, 0.42, 0.18), "hazard", frame)
    else:
        _ring(ctx, lod, f"{prefix}__RoleInterface__TransferRing", (0.40, 0, 0.57), 0.32, 0.21, 0.14, "utility", frame, segments=10 if lod != "LOD2" else 8)
        if lod == "LOD0":
            for side_x in (-1, 1):
                _between(ctx, lod, f"{prefix}__RoleInterface__Conduit_{side_x}", (side_x * 0.55, 0.30, 0.15), (side_x * 0.55, 0.30, 0.55), 0.06, "utility", frame, segments=6)
    own = [item for item in all_definitions if (item["local_position"][0] < 0) == (side < 0)]
    min_x = min(abs(item["local_position"][0]) for item in own)
    max_x = max(abs(item["local_position"][0]) for item in own)
    inner_x = side * (min_x - 1.80)
    outer_x = side * (max_x + 1.65)
    position = definition["local_position"]
    panel_inner_edge = position[0] - side * 1.45
    panel_outer_edge = position[0] + side * 1.45
    for token, target_x, start_x in (("Inner", inner_x, panel_inner_edge), ("Outer", outer_x, panel_outer_edge)):
        contact_x = target_x + side * 0.07 if token == "Inner" else target_x - side * 0.07
        gap = abs(contact_x - start_x)
        if gap > 1e-5:
            _box(ctx, lod, f"{prefix}__PanelFairingSide_{token}", ((contact_x + start_x) * 0.5 - position[0], 0, 0), (gap, 2.0, 0.14), "warm_grey", frame)


def _add_debug_marker(ctx, definition: dict, frame) -> None:
    hardpoint_id = definition["id"]
    label = definition["debug"]["label"]
    material = definition["debug"]["material"]
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hardpoint_id}__Marker", (0, 0, 0), (0.38, 0.38, 0.38), material, frame, segments=8, rings=4, collection=ctx.debug_collection, role="debug", debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hardpoint_id}__DirectionArrowShaft", (0, 0, -0.30), (0, 0, -3.0), 0.085, material, frame, segments=6, collection=ctx.debug_collection, role="debug", direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hardpoint_id}__DirectionArrowHead"),
        [{"z": -3.80, "hx": 0.025, "hy": 0.025, "chamfer": 0.005}, {"z": -3.0, "hx": 0.28, "hy": 0.28, "chamfer": 0.05}],
        ctx.materials[material], ctx.debug_collection, frame, ctx.asset_id, "DEBUG", "debug", 0.0,
        direction="-Z", debug_label=label,
    )


def _collision_group(name: str) -> str:
    base = name[len("LOD0__"):] if name.startswith("LOD0__") else name
    if base.startswith(("BRIDGE__", "SENSOR__")):
        return "BridgeSensor"
    if base.startswith("ENGINE_L__"):
        return "EngineL"
    if base.startswith("ENGINE_R__"):
        return "EngineR"
    if base.startswith(("SLEW__", "DORSAL_HULL__")):
        return "TurretBay"
    if base.startswith(("BAY__", "HULL_UTILITY_")):
        return "UtilityBays"
    if base.startswith("WORKARM__"):
        return "Workarms"
    if base.startswith("CONSTRUCTION__"):
        return "RoleEquipment"
    if base.startswith(("INTERNAL__", "SPARES__")):
        return "InternalModulesAndSpares"
    if base.startswith(("WING_L__", "RAIL_L__")):
        return "WingL"
    if base.startswith(("WING_R__", "RAIL_R__")):
        return "WingR"
    if base.startswith("FRAME_FWD__"):
        return "ForwardCradle"
    if base.startswith("TAIL__"):
        return "Tail"
    return "CenterFrame"


def _collision_box(ctx, name: str, center, size) -> None:
    _box(ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, size, mat=None, parent=ctx.root, collection=ctx.collision_collection, role="collision", collision_shape="box", collision_size=list(size), collision_center=list(center))


def _build_coarse_collision(ctx) -> None:
    """Padded assembly AABBs cover every visible LOD0 part and may bridge bays."""
    bpy.context.view_layer.update()
    root_inverse = ctx.root.matrix_world.inverted()
    groups = {}
    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH":
            continue
        group = _collision_group(obj.name)
        bounds = groups.setdefault(group, {"min": Vector((math.inf, math.inf, math.inf)), "max": Vector((-math.inf, -math.inf, -math.inf)), "objects": []})
        bounds["objects"].append(obj.name)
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
        if any(value <= 0 for value in size):
            raise ValueError(f"Invalid collision bounds for {name}: {list(size)}")
        _collision_box(ctx, name, center, size)


def build_ship(ctx) -> None:
    catalog.validate_job_against_catalog(ctx.job)
    if ctx.asset_id != ASSET_ID:
        raise ValueError(f"Outside single-asset scope: {ctx.asset_id}")
    g = ctx.job["geometry"]
    if g["role"] != "Shipyard" or g["variant"] != 0 or g["wing_sweep_radians"] != 0.0 or g["engine_count"] != 2:
        raise ValueError("Builder requires the documented Shipyard variant-0 geometry")
    if g["detail_count"] != 4 or ctx.job["hardpoint_counts"]["utility"] != 4:
        raise ValueError("The assigned ship requires four utility work areas")
    if "debug_utility" not in ctx.materials:
        ctx.materials["debug_utility"] = components.material("NP_DebugUtility", "#4CC9FF", 0.0, 0.4, 0.8)

    frame = ctx.empty("FRAME", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0, g["body_height"] * 0.30, -g["length"] * 0.20))
    sensor = ctx.empty("SENSOR_MAST", "assembly", parent=bridge, location=(0, g["body_height"] * 0.34 + 1.30, 0.70))
    tail = ctx.empty("TAIL", "assembly", location=(0, g["body_height"] * 0.5 + g["tail_height"] * 0.5, g["length"] * 0.28))
    internal = ctx.empty("INTERNAL_MODULES", "assembly")
    spares = ctx.empty("SPARES", "assembly")
    role_equipment = ctx.empty("ROLE_EQUIPMENT", "assembly")
    workarms = ctx.empty("WORKARMS", "assembly")
    dorsal_sides = {side: ctx.empty(f"DORSAL_HULL_{_side_name(side)}", "assembly", location=(side * 2.45, 0, 0)) for side in (-1, 1)}
    utility_fairings = {side: ctx.empty(f"HULL_UTILITY_{_side_name(side)}", "assembly") for side in (-1, 1)}
    engines = {}
    for side in (-1, 1):
        engines[side] = ctx.empty(f"ENGINE_{_side_name(side)}", "assembly", location=(side * g["body_width"] * 0.32, -g["body_height"] * 0.12, g["length"] * 0.5 - g["engine_length"] * 0.20))

    assignments = {item["hardpoint_id"]: item for item in ctx.job["utility_assignments"]}
    definitions = ctx.job["hardpoints"]
    utility_definitions = [item for item in definitions if item["kind"] == "Utility"]
    frames = {}
    for definition in definitions:
        hardpoint_frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = hardpoint_frame
        _add_debug_marker(ctx, definition, hardpoint_frame)

    for lod in LODS:
        _build_frame(ctx, lod, g, frame)
        for side in (-1, 1):
            _build_dorsal_fairing(ctx, lod, g, dorsal_sides[side], side, frame)
            _build_utility_fairing(ctx, lod, g, utility_fairings[side], side, utility_definitions)
        _build_bridge(ctx, lod, g, bridge, sensor)
        _build_tail(ctx, lod, g, tail)
        for side in (-1, 1):
            _build_engine(ctx, lod, g, engines[side], side)
        _build_internal_modules(ctx, lod, g, internal, ctx.job["internal_modules"])
        _build_spares(ctx, lod, g, spares)
        _build_role_equipment(ctx, lod, g, role_equipment)
        for definition in utility_definitions:
            _build_workarm(ctx, lod, workarms, definition, assignments[definition["id"]], g)
        for definition in definitions:
            hardpoint_frame = frames[definition["id"]]
            if definition["kind"] == "Turret":
                _build_turret_socket(ctx, lod, definition, hardpoint_frame)
            else:
                side = -1 if definition["local_position"][0] < 0 else 1
                _build_utility_socket(ctx, lod, g, definition, assignments[definition["id"]], hardpoint_frame, utility_fairings[side], side, utility_definitions)

    owned_objects = [obj for collection in (*ctx.lod_collections.values(), ctx.debug_collection, ctx.frames) for obj in collection.objects]
    duplicate_suffixes = [obj.name for obj in owned_objects if len(obj.name.rsplit(".", 1)[-1]) == 3 and obj.name.rsplit(".", 1)[-1].isdigit()]
    if duplicate_suffixes:
        raise ValueError(f"Unexpected duplicate Blender object names: {duplicate_suffixes}")
    _build_coarse_collision(ctx)
    deviation = ctx.job["length_deviation"]
    ctx.design_features.extend([
        f"Stretched open industrial frame: {deviation['design_length']:g} instead of baseline {deviation['baseline_length']:g} world units ({deviation['percent_delta']:.6f} %); dependent values re-derived as catalog_proposal.",
        "Editable annular dorsal panel with recessed slew races, liner, teeth, bearing cages and internal energy/data connector; no outer ring, support legs, pedestal or mounted weapon.",
        "Four editable recessed rectangular utility bays with inner clamps, guide rails, quick-connects, role interfaces and energy/data contacts; segmented local fairings surround the exact frames.",
        "Long tapered open nose, prism longerons, open outriggers, raised warm-grey BRIDGE with viewport/access/sensors, open tail truss and two exact-position engine assemblies.",
        "Two portal cranes, four separately folded dorsal workarms, segmented material feeds and editable spare-module racks; no drills, cutting wheels, muzzles or mounted weapons.",
        "Style/technique reference only: Space Adventure commit 18c7e717c8bccf218556fd0eb0454be7ee34676b; no binary imports or gameplay values.",
        "Coarse collision uses padded assembly AABBs derived from every visible LOD0 part and may bridge openings; debug geometry remains separate and excluded from runtime.",
    ])


BUILDERS = {"shipyard_ship": build_ship}
