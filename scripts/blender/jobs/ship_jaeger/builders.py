"""Single-asset, integrated-bay graybox builder for ship.concept.04.sturmpfeil."""
from __future__ import annotations

import importlib.util
import math
from pathlib import Path

import bpy
import bmesh
from mathutils import Matrix, Vector

import components
import previews

_CATALOG_PATH = Path(__file__).with_name("catalog.py")
_CATALOG_SPEC = importlib.util.spec_from_file_location("navpoint_ship_jaeger_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = ("LOD0", "LOD1", "LOD2")
MISSILE_INNER = 1.30
MISSILE_OUTER = 1.30
MISSILE_REAR = 3.05
FIXED_REAR = 2.35


def _install_preview_label_layout():
    """Spread temporal labels only; never move a hardpoint or saved source object."""
    if getattr(previews, "_ship_jaeger_label_layout_installed", False):
        return
    original = previews._pixel_label
    offsets = {"F0": (-14.0, -12.0), "F1": (14.0, -12.0), "M0": (-14.0, 10.0), "M1": (14.0, 10.0)}

    def laid_out(collection, text, anchor, right, up, backward, pixel, mat):
        dx, dy = offsets.get(text, (0.0, 0.0))
        shifted = anchor + right * (dx * pixel) + up * (dy * pixel)
        return original(collection, text, shifted, right, up, backward, pixel * 0.62, mat)

    previews._pixel_label = laid_out
    previews._ship_jaeger_label_layout_installed = True


_install_preview_label_layout()


def _install_preview_side_fill():
    """Add temporary side-view fill only; never alter source materials or geometry."""
    if getattr(previews, "_ship_jaeger_side_fill_installed", False):
        return
    original = previews._setup_render

    def filled(collection, objects, view, output, width, height):
        result = original(collection, objects, view, output, width, height)
        if view == "side":
            _, target, _, _, _, max_dim = result
            scale_squared = (max_dim / 5.0) ** 2
            previews._add_area(
                collection, "PREVIEW__ShipJaegerSideFill", target,
                Vector((1.0, 0.30, -0.20)), max_dim,
                420.0 * scale_squared, max_dim * 0.9,
            )
            bpy.context.scene.view_settings.exposure = 0.95
        return result

    previews._setup_render = filled
    previews._ship_jaeger_side_fill_installed = True


_install_preview_side_fill()


def _segments(lod: str, full: int, minimum: int = 6) -> int:
    if lod == "LOD0" or lod not in LODS:
        return full
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    return minimum


def _detail_indices(lod: str, count: int) -> range:
    if lod == "LOD0":
        return range(count)
    if lod == "LOD1":
        return range(0, count, 2)
    return range(0)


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
         collection=None, role="visible", rotation=None, **props):
    return components.box(
        _object_name(ctx, lod, name, role), center, size,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, role=role, bevel=bevel, rotation=rotation, **props,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None,
              axis="Z", segments=8, minimum=6, collection=None, role="visible",
              radius_top=None, bevel=0.0, **props):
    return components.cylinder(
        _object_name(ctx, lod, name, role), center, radius, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments, minimum),
        radius_top=radius_top, role=role, bevel=bevel, **props,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None,
             segments=8, minimum=6, collection=None, role="visible", **props):
    return components.cylinder_between(
        _object_name(ctx, lod, name, role), start, end, radius,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, segments=_segments(lod, segments, minimum), role=role, **props,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None,
          axis="Z", segments=12, minimum=6, collection=None, role="visible", **props):
    return components.ring(
        _object_name(ctx, lod, name, role), center, outer, inner, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments, minimum), role=role, **props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _loft_rect_cx(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    """Four-point tapered loft for LOD2, finalized by the central primitive helper."""
    bm = bmesh.new()
    loops = []
    for section in sections:
        hx = float(section["hx"])
        hy = float(section["hy"])
        cx = float(section.get("cx", 0.0))
        cy = float(section.get("cy", 0.0))
        z = float(section["z"])
        loops.append([bm.verts.new(point) for point in (
            (cx - hx, cy - hy, z), (cx + hx, cy - hy, z),
            (cx + hx, cy + hy, z), (cx - hx, cy + hy, z),
        )])
    bm.faces.new(tuple(reversed(loops[0])))
    for first, second in zip(loops, loops[1:]):
        for index in range(4):
            nxt = (index + 1) % 4
            bm.faces.new((first[index], first[nxt], second[nxt], second[index]))
    bm.faces.new(tuple(loops[-1]))
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent or ctx.root,
        ctx.materials[mat], ctx.asset_id, "visible", lod, bevel, {},
    )


def _loft_cx(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    """Author X offsets without apply/join; use cheaper rectangles only in LOD2."""
    if lod == "LOD2":
        return _loft_rect_cx(ctx, lod, name, sections, mat, parent, bevel)
    obj = _loft(ctx, lod, name, sections, mat, parent, bevel)
    for section_index, section in enumerate(sections):
        cx = float(section.get("cx", 0.0))
        if cx:
            for vertex in obj.data.vertices[section_index * 8:(section_index + 1) * 8]:
                vertex.co.x += cx
    obj.data.update()
    return obj


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    """X/Z panel; point values 3/4 optionally set full thickness and Y center."""
    points = list(points)
    if not points or len(points[0]) < 3:
        return components.prism_xz(
            ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
            ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
            "visible", bevel,
        )
    bm = bmesh.new()
    lower = []
    upper = []
    for point in points:
        center_y = float(point[3]) if len(point) > 3 else y
        half_thickness = float(point[2]) * 0.5
        lower.append(bm.verts.new((point[0], center_y - half_thickness, point[1])))
        upper.append(bm.verts.new((point[0], center_y + half_thickness, point[1])))
    bm.faces.new(tuple(reversed(lower)))
    bm.faces.new(tuple(upper))
    for index in range(len(points)):
        nxt = (index + 1) % len(points)
        bm.faces.new((lower[index], lower[nxt], upper[nxt], upper[index]))
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent or ctx.root,
        ctx.materials[mat], ctx.asset_id, "visible", lod, bevel, {},
    )


def _ellipsoid(ctx, lod, name, center, scale, mat, parent=None, collection=None,
               role="visible", segments=8, rings=4, **props):
    return components.ellipsoid(
        _object_name(ctx, lod, name, role), center, scale, ctx.materials[mat],
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments, 6), rings, role, **props,
    )


def _open_frame(ctx, lod, scope, frame_name, parent, hx, hy, z, bar, depth, mat):
    for side in (-1, 1):
        _box(ctx, lod, f"{scope}__{frame_name}__Side_{side}",
             (side * hx, 0.0, z), (bar, 2.0 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{scope}__{frame_name}__TopBottom_{side}",
             (0.0, side * hy, z), (2.0 * hx + bar, bar, depth), mat, parent)


def _validate_job(ctx):
    asset_id = ctx.asset_id
    if asset_id != catalog.ASSET_ID or set(catalog.CONCEPT_INPUTS) != {catalog.ASSET_ID}:
        raise ValueError("This group is restricted to ship.concept.04.sturmpfeil")
    expected_geometry = catalog.concept_geometry(asset_id)
    if ctx.job.get("geometry") != expected_geometry:
        raise ValueError(f"Job geometry differs from proposed data.rs formula: {ctx.job.get('geometry')} != {expected_geometry}")
    expected_counts = catalog.CONCEPT_INPUTS[asset_id]["counts"]
    if ctx.job.get("hardpoint_counts") != expected_counts:
        raise ValueError("Hardpoint counts differ from 2F/0T/2M/0U")
    if ctx.job.get("geometry_provenance") != catalog.geometry_provenance(asset_id):
        raise ValueError("Geometry provenance/deviation metadata is stale")
    expected = catalog.concept_hardpoints(asset_id)
    actual = ctx.job.get("hardpoints", [])
    if len(actual) != len(expected):
        raise ValueError("Hardpoint count differs from concept_hardpoints")
    fields = (
        "id", "kind", "hardpoint_type", "alternative_kinds", "local_position",
        "local_direction", "local_rotation_quaternion_xyzw", "transform_source",
        "source_path", "source_symbol",
    )
    for index, (wanted, supplied) in enumerate(zip(expected, actual)):
        for field in fields:
            if supplied.get(field) != wanted[field]:
                raise ValueError(f"hardpoint[{index}].{field} differs from formula: {supplied.get(field)} != {wanted[field]}")
        if not supplied.get("catalog_proposal") or supplied.get("simulation_definition") is not None:
            raise ValueError(f"Invalid concept provenance on {wanted['id']}")
    return expected_geometry, actual


def _add_debug_marker(ctx, definition, frame):
    hp_id = definition["id"]
    label = definition["debug"]["label"]
    material = definition["debug"]["material"]
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hp_id}__Marker", (0.0, 0.0, 0.0),
               (0.22, 0.22, 0.22), material, frame, ctx.debug_collection, "debug",
               segments=8, rings=4, debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hp_id}__DirectionArrowShaft", (0.0, 0.0, -0.20), (0.0, 0.0, -2.35),
             0.045, material, frame, segments=6, collection=ctx.debug_collection,
             role="debug", direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hp_id}__DirectionArrowHead"),
        [
            {"z": -3.00, "hx": 0.02, "hy": 0.02, "chamfer": 0.004},
            {"z": -2.35, "hx": 0.18, "hy": 0.18, "chamfer": 0.03},
        ],
        ctx.materials[material], ctx.debug_collection, frame, ctx.asset_id,
        "DEBUG", "debug", 0.0, direction="-Z", debug_label=label,
    )


def _build_fixed_nose_panel(ctx, lod, geometry, definition, parent):
    """Continuous armored nose panel around one recessed fixed-bay shell."""
    hp_x, hp_y, fixed_z = definition["local_position"]
    axis_x = abs(hp_x)
    side = -1.0 if hp_x < 0.0 else 1.0
    label = "L" if side < 0 else "R"
    front = fixed_z - 0.10
    nose_base_z = geometry["nose_length"] - geometry["length"] * 0.5
    # X, Z, full Y thickness, Y center. Notch values sit 0.04 inside
    # the shell so the editable surfaces overlap without coplanar faces.
    points = [
        (0.30, front - 2.0, 0.36, hp_y),
        (axis_x - 1.00, front - 0.50, 1.52, hp_y),
        (axis_x - 1.08, fixed_z + 0.75, 1.68, hp_y),
        (axis_x - 1.40, fixed_z + 2.25, 1.96, hp_y),
        (axis_x - 1.50, fixed_z + 3.80, 1.76, hp_y + 0.15),
        (axis_x - 1.70, fixed_z + 5.96, 1.16, hp_y + 0.60),
        (axis_x - 0.38, fixed_z + 5.96, 1.16, hp_y + 0.60),
        (axis_x + 0.42, fixed_z + 3.80, 1.76, hp_y + 0.15),
        (axis_x + 0.92, fixed_z + 2.25, 1.96, hp_y),
        (axis_x + 1.16, fixed_z + 0.75, 1.68, hp_y),
        (axis_x + 1.12, front - 0.50, 1.52, hp_y),
        (axis_x + 1.86, fixed_z + 1.74, 1.20, hp_y + 0.30),
        (3.20, nose_base_z, 4.40, 0.0),
        (0.30, fixed_z + 6.04, 1.00, 0.0),
    ]
    indices = {
        "LOD0": list(range(14)),
        "LOD1": [0, 1, 3, 5, 6, 8, 10, 11, 12, 13],
        "LOD2": [0, 1, 5, 6, 10, 11, 12, 13],
    }[lod]
    panel = _prism(
        ctx, lod, f"NOSE_{label}__IntegratedArrowPanel",
        _mirror_points([points[index] for index in indices], side),
        hp_y, 0.0, "gunmetal", parent, 0.0,
    )
    panel["panel_construction"] = "single_concave_variable_thickness_fixed_bay_niche"
    panel["bay_frame_id"] = definition["id"]


def _build_central_hull(ctx, lod, geometry, definitions, parent):
    length = geometry["length"]
    fixed_z = next(item["local_position"][2] for item in definitions if item["hardpoint_type"] == "Fixed")
    front = fixed_z - 0.10
    rear = fixed_z + FIXED_REAR
    rows = [
        (-length * 0.5, 0.025, 0.025, -0.60),
        (front - 2.0, 0.30, 0.20, -0.60),
        (front, 1.26, 0.76, -0.60),
        (fixed_z, 1.26, 0.76, -0.60),
        (rear, 1.40, 1.00, -0.05),
        (fixed_z + 6.0, 2.20, 1.55, 0.0),
        (geometry["nose_length"] - length * 0.5, 3.20, 2.30, 0.0),
        (length * 0.08, 3.50, 2.50, 0.0),
        (length * 0.28, 3.45, 2.35, 0.0),
        (length * 0.42, 3.00, 2.00, 0.0),
        (length * 0.5, 2.45, 1.55, 0.0),
    ]
    indices = {
        "LOD0": list(range(len(rows))),
        "LOD1": [0, 1, 2, 4, 6, 7, 8, 10],
        "LOD2": [0, 2, 4, 6, 10],
    }[lod]
    sections = [
        {"z": rows[index][0], "hx": rows[index][1], "hy": rows[index][2], "cy": rows[index][3],
         "chamfer": min(rows[index][1], rows[index][2]) * 0.32}
        for index in indices
    ]
    bevel = 0.055 if lod == "LOD0" else 0.0
    _loft(ctx, lod, "HULL__CentralArrowLoft", sections, "gunmetal", parent, bevel)
    for definition in (item for item in definitions if item["hardpoint_type"] == "Fixed"):
        _build_fixed_nose_panel(ctx, lod, geometry, definition, parent)
    spine_rows = [
        (rear, 0.30, 0.10, 1.00),
        (0.0, 0.30, 0.10, 2.42),
        (length * 0.22, 0.28, 0.10, 2.46),
        (length * 0.39, 0.24, 0.09, 2.10),
    ]
    spine_indices = [0, 1, 2, 3] if lod == "LOD0" else ([0, 1, 3] if lod == "LOD1" else [0, 3])
    _loft_cx(ctx, lod, "HULL__DorsalSpine", [
        {"z": spine_rows[index][0], "hx": spine_rows[index][1], "hy": spine_rows[index][2],
         "cy": spine_rows[index][3], "chamfer": 0.04}
        for index in spine_indices
    ], "dark_steel", parent, bevel * 0.4)
    for side in ((-1, 1) if lod != "LOD2" else ()):
        label = "L" if side < 0 else "R"
        panel_z = length * 0.18
        _box(ctx, lod, f"ACCESS_{label}__HatchFrame", (side * 3.52, 0.15, panel_z),
             (0.12, 1.10, 3.20), "warm_grey", parent, bevel * 0.35)
        _box(ctx, lod, f"ACCESS_{label}__Hatch", (side * 3.60, 0.15, panel_z),
             (0.08, 0.85, 2.80), "dark_steel", parent)
        if lod == "LOD0":
            _between(ctx, lod, f"ACCESS_{label}__Handle", (side * 3.68, -0.15, panel_z - 0.60),
                     (side * 3.68, -0.15, panel_z + 0.60), 0.04, "utility", parent, segments=6)
            for hinge in (-1, 1):
                _box(ctx, lod, f"ACCESS_{label}__Hinge_{hinge}",
                     (side * 3.66, 0.65, panel_z + hinge), (0.12, 0.16, 0.30), "warm_grey", parent)


def _mirror_points(points, side):
    result = [(side * point[0], *point[1:]) for point in points]
    return list(reversed(result)) if side < 0 else result


def _build_wing_panels(ctx, lod, geometry, definitions, assemblies):
    """One continuous arrow panel per wing, with a real shell-shaped niche."""
    length = geometry["length"]
    tip_x = geometry["wing_span"] * 0.5
    for definition in (item for item in definitions if item["hardpoint_type"] == "Missile"):
        hp_x, hp_y, hp_z = definition["local_position"]
        side = -1.0 if hp_x < 0.0 else 1.0
        label = "L" if side < 0 else "R"
        parent = assemblies[f"WING_{label}"]
        inner_joint = abs(hp_x) - MISSILE_INNER + 0.04
        outer_joint = abs(hp_x) + MISSILE_OUTER - 0.04
        # X, Z, full Y thickness. The notch follows the shell's taper instead
        # of intersecting a thin wing with a thick external box.
        points = [
            (2.55, hp_z - 2.0, 2.40),
            (inner_joint, hp_z - 1.20, 1.56),
            (inner_joint, hp_z + 2.95, 1.56),
            (inner_joint, hp_z + 4.65, 0.68),
            (inner_joint, hp_z + 6.96, 0.10),
            (outer_joint, hp_z + 6.96, 0.10),
            (outer_joint, hp_z + 4.65, 0.68),
            (outer_joint, hp_z + 2.95, 1.56),
            (outer_joint, hp_z - 0.75, 1.56),
            (tip_x, length * 0.30, 0.18),
            (tip_x, length * 0.34, 0.18),
            (2.55, hp_z + 7.0, 1.00),
        ]
        indices = {
            "LOD0": list(range(12)),
            "LOD1": [0, 1, 2, 4, 5, 7, 8, 9, 10, 11],
            "LOD2": [0, 1, 4, 5, 8, 9, 10, 11],
        }[lod]
        panel = _prism(
            ctx, lod, f"WING_{label}__OutboardArrowPanel",
            _mirror_points([points[index] for index in indices], side),
            hp_y, 0.0, "gunmetal", parent, 0.0,
        )
        panel["panel_construction"] = "single_concave_variable_thickness_shell_niche"
        panel["bay_frame_id"] = definition["id"]


def _hollow_bay_shell(ctx, lod, name, outer_sections, inner_front, inner_rear, parent):
    """Editable closed shell with a real recessed cavity; no boolean or apply."""
    bm = bmesh.new()
    face_materials = []

    def loop(section):
        hx = float(section["hx"])
        hy = float(section["hy"])
        cx = float(section.get("cx", 0.0))
        cy = float(section.get("cy", 0.0))
        z = float(section["z"])
        if lod == "LOD2":
            points = [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)]
        else:
            chamfer = min(float(section.get("chamfer", 0.0)), hx * 0.45, hy * 0.45)
            points = [
                (-hx + chamfer, -hy), (hx - chamfer, -hy),
                (hx, -hy + chamfer), (hx, hy - chamfer),
                (hx - chamfer, hy), (-hx + chamfer, hy),
                (-hx, hy - chamfer), (-hx, -hy + chamfer),
            ]
        return [bm.verts.new((cx + x, cy + y, z)) for x, y in points]

    def face(vertices, material_index=0):
        face_materials.append(material_index)
        result = bm.faces.new(vertices)
        result.material_index = material_index
        return result

    outer = [loop(section) for section in outer_sections]
    inner_first = loop(inner_front)
    inner_last = loop(inner_rear)
    count = len(outer[0])
    for index in range(count):
        nxt = (index + 1) % count
        face((outer[0][index], outer[0][nxt], inner_first[nxt], inner_first[index]), 0)
    for first, second in zip(outer, outer[1:]):
        for index in range(count):
            nxt = (index + 1) % count
            face((first[index], first[nxt], second[nxt], second[index]), 0)
    for index in range(count):
        nxt = (index + 1) % count
        face((inner_first[index], inner_last[index], inner_last[nxt], inner_first[nxt]), 1)
    face(tuple(reversed(inner_last)), 1)
    face(tuple(outer[-1]), 0)
    obj = components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent,
        ctx.materials["gunmetal"], ctx.asset_id, "visible", lod, 0.0, {},
    )
    obj.data.materials.append(ctx.materials["dark_steel"])
    for polygon, material_index in zip(obj.data.polygons, face_materials):
        polygon.material_index = material_index
    obj["bay_construction"] = "editable_hollow_shell_no_boolean"
    return obj


def _fixed_bay(ctx, lod, definition, frame):
    hp_id = definition["id"]
    scope = f"FIXED_BAY__{hp_id}"
    side = -1.0 if definition["local_position"][0] < 0.0 else 1.0
    hp_x, _, _ = definition["local_position"]
    outer_sections = [
        {"z": -0.10, "cx": side * 0.06, "hx": 1.10, "hy": 0.78, "chamfer": 0.20},
        {"z": 0.75, "cx": side * 0.04, "hx": 1.16, "hy": 0.86, "chamfer": 0.22},
        {"z": 2.25, "cx": -side * 0.24, "hx": 1.20, "hy": 1.00, "chamfer": 0.24},
        {"z": 3.80, "cx": -side * 0.54, "cy": 0.15, "hx": 1.00, "hy": 0.90, "chamfer": 0.20},
        {"z": 6.0, "cx": -side * 1.04, "cy": 0.60, "hx": 0.70, "hy": 0.60, "chamfer": 0.16},
    ]
    if lod != "LOD0":
        outer_sections = [outer_sections[0], outer_sections[2], outer_sections[-1]]
    _hollow_bay_shell(
        ctx, lod, f"{scope}__HullShell", outer_sections,
        {"z": -0.10, "hx": 0.82, "hy": 0.58, "chamfer": 0.08},
        {"z": 2.25, "hx": 0.82, "hy": 0.58, "chamfer": 0.08}, frame,
    )
    _open_frame(ctx, lod, scope, "RecessedFrame", frame, 0.82, 0.58, 0.08, 0.10, 0.10, "warm_grey")
    rail_y = (-1, 1) if lod != "LOD2" else (-1,)
    for side_x in (-1, 1):
        for side_y in rail_y:
            _box(ctx, lod, f"{scope}__InnerGuideRail_{side_x}_{side_y}",
                 (side_x * 0.66, side_y * 0.42, 1.05), (0.10, 0.10, 1.85), "warm_grey", frame)
    _box(ctx, lod, f"{scope}__RearEnergyConnector", (0.48, -0.28, 2.05),
         (0.34, 0.28, 0.30), "utility", frame, 0.02 if lod == "LOD0" else 0.0)
    if lod == "LOD0":
        for index in (-1, 1):
            _box(ctx, lod, f"{scope}__EnergyContact_{index}", (0.48, -0.28 + index * 0.09, 1.87),
                 (0.10, 0.07, 0.12), "warm_grey", frame)
    _loft_cx(ctx, lod, f"{scope}__ForwardIndexMark", [
        {"z": 0.12, "hx": 0.02, "hy": 0.025, "cy": -0.55, "chamfer": 0.004},
        {"z": 0.48, "hx": 0.13, "hy": 0.025, "cy": -0.55, "chamfer": 0.008},
    ], "hazard", frame)


def _missile_bay(ctx, lod, definition, frame):
    hp_id = definition["id"]
    scope = f"MISSILE_BAY__{hp_id}"
    outer_sections = [
        {"z": -0.10, "hx": 1.30, "hy": 0.80, "chamfer": 0.20},
        {"z": 0.85, "hx": 1.30, "hy": 0.82, "chamfer": 0.22},
        {"z": 2.95, "hx": 1.30, "hy": 0.80, "chamfer": 0.20},
        {"z": 4.65, "hx": 1.30, "hy": 0.36, "chamfer": 0.12},
        {"z": 7.0, "hx": 1.30, "hy": 0.07, "chamfer": 0.03},
    ]
    if lod != "LOD0":
        outer_sections = [outer_sections[0], outer_sections[2], outer_sections[-1]]
    _hollow_bay_shell(
        ctx, lod, f"{scope}__HullShell", outer_sections,
        {"z": -0.10, "hx": 1.10, "hy": 0.62, "chamfer": 0.08},
        {"z": 2.95, "hx": 1.10, "hy": 0.62, "chamfer": 0.08}, frame,
    )
    _open_frame(ctx, lod, scope, "FlushFrame", frame, 1.10, 0.62, 0.10, 0.10, 0.10, "warm_grey")
    _box(ctx, lod, f"{scope}__ShaftGridVertical", (0.0, 0.0, 0.18), (0.10, 1.24, 0.10), "warm_grey", frame)
    _box(ctx, lod, f"{scope}__ShaftGridHorizontal", (0.0, 0.0, 0.18), (2.20, 0.10, 0.10), "warm_grey", frame)
    for row in (-1, 1):
        for column in (-1, 1):
            _box(ctx, lod, f"{scope}__ShaftCell_{row}_{column}__RearPanel",
                 (column * 0.55, row * 0.31, 2.75), (0.96, 0.52, 0.10), "dark_steel", frame)
    rail_y = (-1, 1) if lod != "LOD2" else (-1,)
    for side_x in (-1, 1):
        for side_y in rail_y:
            _box(ctx, lod, f"{scope}__InnerRail_{side_x}_{side_y}",
                 (side_x * 1.00, side_y * 0.54, 1.35), (0.08, 0.08, 2.55), "warm_grey", frame)
    _box(ctx, lod, f"{scope}__RearQuickConnect", (0.0, -0.44, 2.70),
         (0.70, 0.20, 0.36), "utility", frame, 0.02 if lod == "LOD0" else 0.0)
    if lod == "LOD0":
        for index in (-1, 1):
            _box(ctx, lod, f"{scope}__QuickConnectContact_{index}", (index * 0.20, -0.55, 2.70),
                 (0.10, 0.06, 0.18), "warm_grey", frame)
    _box(ctx, lod, f"{scope}__FlushIndexMark", (0.0, 0.50, 0.18), (0.42, 0.08, 0.08), "hazard", frame)


def _build_tail(ctx, lod, geometry, parent):
    length = geometry["length"]
    width = geometry["body_width"]
    height = geometry["body_height"]
    tail_height = geometry["tail_height"]
    chord = geometry["wing_chord"]
    center_z = length * 0.28
    depth = chord * 0.55
    base_y = height * 0.5
    rows = [
        (center_z - depth * 0.5, 0.24, 0.12),
        (center_z, 0.38, 0.38),
        (center_z + depth * 0.5, 0.30, 0.50),
    ]
    indices = [0, 1, 2] if lod != "LOD2" else [0, 2]
    _loft_cx(ctx, lod, "TAIL__SweptFin", [
        {"z": rows[index][0], "hx": rows[index][1], "hy": tail_height * rows[index][2],
         "cy": base_y + tail_height * rows[index][2], "chamfer": 0.09}
        for index in indices
    ], "dark_steel", parent, 0.03 if lod == "LOD0" else 0.0)
    for index in _detail_indices(lod, geometry["detail_count"]):
        side = -1.0 if index % 2 == 0 else 1.0
        row = float(index // 2)
        _box(ctx, lod, f"TAIL__RoleFin_{index}",
             (side * (width * 0.45 + row * 0.4), height * 0.25, length * (0.18 + row * 0.05)),
             (0.45, tail_height * 0.55, chord * 0.35), "dark_steel", parent,
             0.025 if lod == "LOD0" else 0.0,
             rotation=Matrix.Rotation(side * geometry["wing_sweep_radians"], 4, "Y"))


def _build_bridge(ctx, lod, geometry, parent):
    """Fighter-jet teardrop bubble canopy scaled confidently for readability."""
    if lod == "LOD2":
        _loft(ctx, lod, "BRIDGE__StreamlinedCab", [
            {"z": -3.20, "hx": 0.44, "hy": 0.16, "cy": 0.14, "chamfer": 0.12},
            {"z": -0.25, "hx": 0.96, "hy": 0.58, "cy": 0.54, "chamfer": 0.38},
            {"z": 2.95, "hx": 0.36, "hy": 0.16, "cy": 0.14, "chamfer": 0.10},
        ], "sensor", parent, 0.0)
        _box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, 0.36, -2.30), (0.88, 0.26, 0.90), "sensor", parent,
             rotation=Matrix.Rotation(0.32, 4, "X"))
        _cylinder(ctx, lod, "BRIDGE__SensorOptic", (0.0, 0.40, 1.95), 0.11, 0.07,
                  "sensor", parent, axis="Z", segments=4, minimum=4)
        return
    bevel = 0.02 if lod == "LOD0" else 0.0
    _loft(ctx, lod, "BRIDGE__Pedestal", [
        {"z": -3.35, "hx": 0.58, "hy": 0.14, "cy": -0.02, "chamfer": 0.10},
        {"z": -1.45, "hx": 1.06, "hy": 0.18, "cy": 0.04, "chamfer": 0.18},
        {"z": 1.45, "hx": 1.00, "hy": 0.18, "cy": 0.04, "chamfer": 0.18},
        {"z": 3.20, "hx": 0.46, "hy": 0.14, "cy": -0.02, "chamfer": 0.10},
    ], "dark_steel", parent, bevel)
    rows = [
        {"z": -3.20, "hx": 0.44, "hy": 0.16, "cy": 0.14, "chamfer": 0.12},
        {"z": -1.75, "hx": 0.86, "hy": 0.50, "cy": 0.44, "chamfer": 0.34},
        {"z": -0.25, "hx": 0.98, "hy": 0.62, "cy": 0.56, "chamfer": 0.40},
        {"z": 1.25, "hx": 0.82, "hy": 0.48, "cy": 0.42, "chamfer": 0.34},
        {"z": 2.95, "hx": 0.36, "hy": 0.16, "cy": 0.14, "chamfer": 0.10},
    ]
    indices = {"LOD0": [0, 1, 2, 3, 4], "LOD1": [0, 1, 2, 4]}[lod]
    _loft(ctx, lod, "BRIDGE__StreamlinedCab", [rows[index] for index in indices], "sensor", parent, bevel)
    _box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, 0.38, -2.32), (0.92, 0.28, 0.92), "sensor", parent,
         rotation=Matrix.Rotation(0.32, 4, "X"))
    # Canopy frame arches and tapered rear spine fairing.
    _loft(ctx, lod, "BRIDGE__ViewportBrow", [
        {"z": -1.85, "hx": 0.92, "hy": 0.075, "cy": 0.76, "chamfer": 0.04},
        {"z": -1.55, "hx": 0.95, "hy": 0.075, "cy": 0.86, "chamfer": 0.04},
    ], "gunmetal", parent, 0.0)
    _loft(ctx, lod, "BRIDGE__RoofSpine", [
        {"z": 0.65, "hx": 0.90, "hy": 0.075, "cy": 0.82, "chamfer": 0.04},
        {"z": 0.95, "hx": 0.84, "hy": 0.075, "cy": 0.70, "chamfer": 0.04},
    ], "gunmetal", parent, 0.0)
    _loft(ctx, lod, "BRIDGE__RearFairing", [
        {"z": 1.55, "hx": 0.68, "hy": 0.18, "cy": 0.30, "chamfer": 0.10},
        {"z": 3.55, "hx": 0.36, "hy": 0.12, "cy": 0.08, "chamfer": 0.08},
    ], "gunmetal", parent, bevel)
    for side in (-1, 1):
        _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 1.00, 0.14, -0.05),
             (0.12, 0.22, 4.00), "gunmetal", parent, bevel * 0.5)
        # Twin angular interceptor intake cowlings flanking the canopy.
        _loft(ctx, lod, f"BRIDGE__Intake_{'R' if side > 0 else 'L'}", [
            {"z": -2.10, "hx": 0.38, "hy": 0.30, "cx": side * 1.75, "cy": -0.08, "chamfer": 0.09},
            {"z": 0.60, "hx": 0.48, "hy": 0.38, "cx": side * 1.92, "cy": -0.04, "chamfer": 0.11},
            {"z": 3.40, "hx": 0.34, "hy": 0.26, "cx": side * 1.70, "cy": -0.10, "chamfer": 0.08},
        ], "dark_steel", parent, bevel * 0.5)
    _cylinder(ctx, lod, "BRIDGE__SensorOptic", (0.0, 0.46, 2.00), 0.12, 0.07,
              "sensor", parent, axis="Z", segments=8)


def _build_engine(ctx, lod, geometry, parent, label, side):
    radius = geometry["engine_radius"]
    length = geometry["engine_length"]
    if lod == "LOD2":
        _cylinder(ctx, lod, f"ENGINE_{label}__Housing", (0.0, 0.0, 0.0), radius, length,
                  "dark_steel", parent, axis="Z", segments=4, minimum=4)
        _ring(ctx, lod, f"ENGINE_{label}__NozzleRing", (0.0, 0.0, length * 0.5 + 0.06),
              radius * 1.30, radius * 0.70, 0.30, "warm_grey", parent,
              axis="Z", segments=4, minimum=4)
        _cylinder(ctx, lod, f"ENGINE_{label}__Core", (0.0, 0.0, length * 0.5 + 0.21),
                  radius * 0.68, 0.06, "engine", parent, axis="Z", segments=4, minimum=4)
        return
    _cylinder(ctx, lod, f"ENGINE_{label}__Housing", (0.0, 0.0, 0.0), radius, length,
              "dark_steel", parent, axis="Z", segments=8, bevel=0.02 if lod == "LOD0" else 0.0)
    _cylinder(ctx, lod, f"ENGINE_{label}__ArmoredSleeve", (0.0, 0.0, -length * 0.10),
              radius * 1.18, length * 0.70, "gunmetal", parent, axis="Z", segments=8,
              bevel=0.025 if lod == "LOD0" else 0.0)
    _ring(ctx, lod, f"ENGINE_{label}__FrontCollar", (0.0, 0.0, -length * 0.5 - 0.03),
          radius * 1.15, radius * 0.75, 0.20, "dark_steel", parent, axis="Z", segments=12)
    _ring(ctx, lod, f"ENGINE_{label}__NozzleRing", (0.0, 0.0, length * 0.5 + 0.06),
          radius * 1.30, radius * 0.70, 0.30, "warm_grey", parent, axis="Z", segments=12)
    _cylinder(ctx, lod, f"ENGINE_{label}__Core", (0.0, 0.0, length * 0.5 + 0.21),
              radius * 0.68, 0.06, "engine", parent, axis="Z", segments=8)
    strut_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(strut_count):
        angle = math.pi * 0.5 * index
        _box(ctx, lod, f"ENGINE_{label}__NozzleStrut_{index}",
             (radius * math.cos(angle), radius * math.sin(angle), length * 0.5 + 0.22),
             (0.12, 0.12, 0.38), "dark_steel", parent, rotation=Matrix.Rotation(angle, 4, "Z"))
    fin_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
    for index in range(fin_count):
        _box(ctx, lod, f"ENGINE_{label}__CoolingFin_{index}",
             (side * radius * 1.15, 0.0, -length * 0.25 + index * length * 0.35),
             (0.14, radius * 1.50, 0.16), "warm_grey", parent)


def _build_lod(ctx, lod, geometry, definitions, assemblies, frames):
    _build_central_hull(ctx, lod, geometry, definitions, assemblies["HULL"])
    _build_wing_panels(ctx, lod, geometry, definitions, assemblies)
    _build_tail(ctx, lod, geometry, assemblies["TAIL"])
    _build_bridge(ctx, lod, geometry, assemblies["BRIDGE"])
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        _build_engine(ctx, lod, geometry, assemblies[f"ENGINE_{label}"], label, side)
    for definition in definitions:
        frame = frames[definition["id"]]
        if definition["hardpoint_type"] == "Fixed":
            _fixed_bay(ctx, lod, definition, frame)
        elif definition["hardpoint_type"] == "Missile":
            _missile_bay(ctx, lod, definition, frame)
        else:
            raise ValueError(f"Unexpected hardpoint kind {definition['hardpoint_type']}")


def _descendants(obj):
    for child in obj.children:
        yield child
        yield from _descendants(child)


def _assembly_bounds(ctx, assembly):
    bpy.context.view_layer.update()
    root_inverse = ctx.root.matrix_world.inverted()
    minimum = Vector((math.inf, math.inf, math.inf))
    maximum = Vector((-math.inf, -math.inf, -math.inf))
    found = False
    for obj in _descendants(assembly):
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible" or obj.get("lod") != "LOD0":
            continue
        evaluated, mesh = components.evaluated_mesh(obj)
        try:
            transform = root_inverse @ obj.matrix_world
            for vertex in mesh.vertices:
                point = transform @ vertex.co
                found = True
                for axis in range(3):
                    minimum[axis] = min(minimum[axis], point[axis])
                    maximum[axis] = max(maximum[axis], point[axis])
        finally:
            components.evaluated_to_mesh_clear(obj, evaluated, mesh)
    if not found:
        raise ValueError(f"No LOD0 geometry below {assembly.name}")
    return minimum, maximum


def _build_collision(ctx, assemblies, definitions, frames):
    labeled = [(label, assemblies[label]) for label in (
        "HULL", "WING_L", "WING_R", "TAIL", "BRIDGE", "ENGINE_L", "ENGINE_R",
    )]
    labeled.extend((f"Bay_{item['debug']['label']}", frames[item["id"]]) for item in definitions)
    if len(labeled) > 16:
        raise ValueError(f"Collision budget exceeded: {len(labeled)}")
    margin = 0.12
    for label, assembly in labeled:
        minimum, maximum = _assembly_bounds(ctx, assembly)
        minimum -= Vector((margin, margin, margin))
        maximum += Vector((margin, margin, margin))
        center = (minimum + maximum) * 0.5
        size = maximum - minimum
        components.box(
            ctx.name(f"COL__{ctx.asset_id}__{label}"), center, size, None,
            ctx.collision_collection, ctx.root, ctx.asset_id, "COLLISION",
            role="collision", bevel=0.0, collision_shape="box",
            collision_center=list(center), collision_size=list(size), source_assembly=assembly.name,
        )


def build_fighter(ctx):
    geometry, definitions = _validate_job(ctx)
    length = geometry["length"]
    width = geometry["body_width"]
    height = geometry["body_height"]
    assemblies = {label: ctx.empty(label, "assembly") for label in ("HULL", "WING_L", "WING_R", "TAIL")}
    assemblies["BRIDGE"] = ctx.empty("BRIDGE", "assembly", location=(0.0, height * 0.42, length * 0.10))
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        center = (side * width * 0.32, -height * 0.12, length * 0.5 - geometry["engine_length"] * 0.20)
        assemblies[f"ENGINE_{label}"] = ctx.empty(f"ENGINE_{label}", "assembly", location=center)
    frames = {}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = frame
        _add_debug_marker(ctx, definition, frame)
    for lod in LODS:
        _build_lod(ctx, lod, geometry, definitions, assemblies, frames)
    _build_collision(ctx, assemblies, definitions, frames)
    ctx.design_features.extend(ctx.job.get("design_features", []))
    ctx.design_features.extend([
        "Length 36 statt 24 World Units ist als catalog_proposal dokumentiert; Formeln und Frame-IDs bleiben aus data.rs abgeleitet.",
        "Fixed- und Missile-Aufnahmen sind echte Vertiefungen in editierbaren Hohlschalen-Sektionen ohne Boolean/Join/Apply.",
        "Die 2x2-Schachtunterteilung ist nur eine visuelle Interface-Gliederung und keine Munitions- oder Spielwertangabe.",
        "Debug-Labels werden ausschließlich im temporären Preview gruppenlokal entzerrt; Hardpoint-Frames bleiben unverändert.",
        "Keine montierten Waffen, Mounts, Pivots, Muzzles oder Anker; EDIT_Bevel/EXPORT_Triangulate bleiben unbeapplied.",
    ])


BUILDERS = {"fighter_concept": build_fighter}
