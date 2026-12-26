"""Single-asset integrated-bay graybox builder for ship.concept.06.spaehpfeil.

All geometry is authored directly in Navpoint's +Y up / -Z forward / +X right
basis.  Recessed openings use separate fairing panels and editable hollow
shells; no boolean, destructive source join, or modifier apply is used.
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

_CATALOG_PATH = Path(__file__).with_name("catalog.py")
_CATALOG_SPEC = importlib.util.spec_from_file_location("navpoint_ship_06_spaehpfeil_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = ("LOD0", "LOD1", "LOD2")
STYLE_REVISION = "18c7e717c8bccf218556fd0eb0454be7ee34676b"


def _install_preview_side_fill():
    """Temporary side-view fill only; saved source and runtime stay untouched."""
    if getattr(previews, "_ship_06_spaehpfeil_side_fill_installed", False):
        return
    original = previews._setup_render

    def filled(collection, objects, view, output, width, height):
        result = original(collection, objects, view, output, width, height)
        if view == "side":
            _, target, _, _, _, max_dim = result
            scale_squared = (max_dim / 5.0) ** 2
            previews._add_area(
                collection, "PREVIEW__Ship06SideFill", target,
                Vector((1.0, 0.35, -0.25)), max_dim,
                320.0 * scale_squared, max_dim * 0.9,
            )
            bpy.context.scene.view_settings.exposure = 0.90
        return result

    previews._setup_render = filled
    previews._ship_06_spaehpfeil_side_fill_installed = True


_install_preview_side_fill()


def _segments(lod: str, full: int, minimum: int = 4) -> int:
    if lod == "LOD0" or lod not in LODS:
        return full
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    return minimum


def _rings(lod: str, full: int) -> int:
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return max(4, full - 1)
    return max(4, full - 2)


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
              axis="Z", segments=8, minimum=4, collection=None, role="visible",
              radius_top=None, bevel=0.0, **props):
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
          axis="Z", segments=12, minimum=4, collection=None, role="visible", **props):
    return components.ring(
        _object_name(ctx, lod, name, role), center, outer, inner, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments, minimum),
        role=role, **props,
    )


def _mesh_object(ctx, lod, name, bm, mat, parent, bevel=0.0, **props):
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent or ctx.root,
        ctx.materials[mat], ctx.asset_id, "visible", lod, bevel, props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    if lod != "LOD2":
        return components.loft_z(
            ctx.part_name(lod, name), sections, ctx.materials[mat],
            ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
            "visible", bevel,
        )
    # Four-point cross sections only in the far LOD; never a scaled LOD0 copy.
    bm = bmesh.new()
    loops = []
    for section in sections:
        hx, hy = float(section["hx"]), float(section["hy"])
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
    return _mesh_object(ctx, lod, name, bm, mat, parent, bevel)


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    """X/Z panel; optional point values are full thickness and Y center."""
    points = list(points)
    if not points or len(points[0]) < 3:
        return components.prism_xz(
            ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
            ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
            "visible", bevel,
        )
    bm = bmesh.new()
    lower, upper = [], []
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
    return _mesh_object(ctx, lod, name, bm, mat, parent, bevel)


def _ellipsoid(ctx, lod, name, center, scale, mat, parent=None, collection=None,
               role="visible", segments=8, rings=4, **props):
    return components.ellipsoid(
        _object_name(ctx, lod, name, role), center, scale, ctx.materials[mat],
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments, 6), _rings(lod, rings), role, **props,
    )


def _rect_points(section, lod):
    hx, hy = float(section["hx"]), float(section["hy"])
    cx = float(section.get("cx", 0.0))
    cy = float(section.get("cy", 0.0))
    if lod == "LOD2":
        return [(cx - hx, cy - hy), (cx + hx, cy - hy), (cx + hx, cy + hy), (cx - hx, cy + hy)]
    chamfer = min(float(section.get("chamfer", 0.0)), hx * 0.45, hy * 0.45)
    return [
        (cx - hx + chamfer, cy - hy), (cx + hx - chamfer, cy - hy),
        (cx + hx, cy - hy + chamfer), (cx + hx, cy + hy - chamfer),
        (cx + hx - chamfer, cy + hy), (cx - hx + chamfer, cy + hy),
        (cx - hx, cy + hy - chamfer), (cx - hx, cy - hy + chamfer),
    ]


def _open_z_panels(ctx, lod, name, parent, front, back, mat):
    """Separate exterior panels around an opening; no cap closes the bay."""
    front_points, back_points = _rect_points(front, lod), _rect_points(back, lod)
    for index in range(len(front_points)):
        nxt = (index + 1) % len(front_points)
        bm = bmesh.new()
        vertices = [
            bm.verts.new((*front_points[index], front["z"])),
            bm.verts.new((*front_points[nxt], front["z"])),
            bm.verts.new((*back_points[nxt], back["z"])),
            bm.verts.new((*back_points[index], back["z"])),
        ]
        bm.faces.new(vertices)
        _mesh_object(ctx, lod, f"{name}_{index:02d}", bm, mat, parent, integration="recessed_hull_panel")


def _rect_ring_z(ctx, lod, name, parent, z_front, z_back, outer, inner, mat):
    """Closed rectangular annulus authored directly, not a boolean cut."""
    outer_points, inner_points = _rect_points(outer, lod), _rect_points(inner, lod)
    bm = bmesh.new()
    outer_front = [bm.verts.new((*point, z_front)) for point in outer_points]
    outer_back = [bm.verts.new((*point, z_back)) for point in outer_points]
    inner_front = [bm.verts.new((*point, z_front)) for point in inner_points]
    inner_back = [bm.verts.new((*point, z_back)) for point in inner_points]
    for index in range(len(outer_points)):
        nxt = (index + 1) % len(outer_points)
        bm.faces.new((outer_front[index], outer_front[nxt], outer_back[nxt], outer_back[index]))
        bm.faces.new((inner_front[nxt], inner_front[index], inner_back[index], inner_back[nxt]))
        bm.faces.new((outer_front[index], inner_front[index], inner_front[nxt], outer_front[nxt]))
        bm.faces.new((outer_back[nxt], inner_back[nxt], inner_back[index], outer_back[index]))
    return _mesh_object(ctx, lod, name, bm, mat, parent, integration="flush_recessed_opening_frame")


def _hollow_bay_shell(ctx, lod, name, outer_sections, inner_front, inner_rear, parent):
    """Editable single-material shell with a real cavity and rear bulkhead."""
    bm = bmesh.new()

    def loop(section):
        return [bm.verts.new((*point, float(section["z"]))) for point in _rect_points(section, lod)]

    outer = [loop(section) for section in outer_sections]
    inner_first, inner_last = loop(inner_front), loop(inner_rear)
    count = len(outer[0])
    for index in range(count):
        nxt = (index + 1) % count
        bm.faces.new((outer[0][index], outer[0][nxt], inner_first[nxt], inner_first[index]))
    for first, second in zip(outer, outer[1:]):
        for index in range(count):
            nxt = (index + 1) % count
            bm.faces.new((first[index], first[nxt], second[nxt], second[index]))
    for index in range(count):
        nxt = (index + 1) % count
        bm.faces.new((inner_first[index], inner_last[index], inner_last[nxt], inner_first[nxt]))
    bm.faces.new(tuple(reversed(inner_last)))
    bm.faces.new(tuple(outer[-1]))
    obj = _mesh_object(ctx, lod, name, bm, "gunmetal", parent)
    obj["bay_construction"] = "editable_hollow_shell_no_boolean"
    return obj


def _mirror_points(points, side):
    result = [(side * point[0], *point[1:]) for point in points]
    return list(reversed(result)) if side < 0 else result


def _validate_job(ctx):
    asset_id = ctx.asset_id
    if asset_id != catalog.ASSET_ID or set(catalog.CONCEPT_INPUTS) != {asset_id}:
        raise ValueError("This group is restricted to ship.concept.06.spaehpfeil")
    expected_geometry = catalog.concept_geometry(asset_id)
    if ctx.job.get("geometry") != expected_geometry:
        raise ValueError("Job geometry differs from the proposed data.rs formula")
    expected_counts = catalog.CONCEPT_INPUTS[asset_id]["counts"]
    if ctx.job.get("hardpoint_counts") != expected_counts:
        raise ValueError("Hardpoint counts differ from exact 1F/0T/0M/2U")
    if ctx.job.get("geometry_provenance") != catalog.geometry_provenance(asset_id):
        raise ValueError("Geometry provenance/deviation metadata is stale")
    design = ctx.job.get("design_geometry", {})
    if design.get("length") != 36.0 or design.get("baseline_length") != 23.0 or design.get("length_delta") != 13.0:
        raise ValueError("Documented length proposal/deviation changed")
    if not math.isclose(design["rear_z"] - design["nose_z"], design["length"]):
        raise ValueError("Design nose/rear bounds do not match proposed length")
    if design.get("engine_radius") != 1.25 or design.get("baseline_engine_radius") != expected_geometry["engine_radius"]:
        raise ValueError("Visual engine-radius proposal is not explicit")
    if design.get("transform_source") != "asset_graybox_geometry" or design.get("provenance") != "documented_design_deviation_not_simulation":
        raise ValueError("Length deviation must remain asset geometry, not simulation")
    transforms = ctx.job.get("design_transforms", {})
    if transforms.get("engine_centers") != [[-2.24, -0.48, 14.94], [2.24, -0.48, 14.94]]:
        raise ValueError("Documented engine transforms changed")
    if transforms.get("transform_source") != "asset_graybox_geometry" or transforms.get("provenance") != "documented_design_deviation_not_simulation":
        raise ValueError("Design transforms must not be labeled simulation_definition")
    style = ctx.job.get("style_references", {})
    if style.get("revision") != STYLE_REVISION or style.get("functions") != ["falcon()", "swift()", "warden()"]:
        raise ValueError("Space Adventure style reference revision/functions are not explicit")
    expected = catalog.concept_hardpoints(asset_id)
    actual = ctx.job.get("hardpoints", [])
    if len(actual) != 3 or len(expected) != 3:
        raise ValueError("Concept hardpoint count must be exactly three")
    fields = (
        "id", "kind", "hardpoint_type", "alternative_kinds", "local_position",
        "local_direction", "local_rotation_quaternion_xyzw", "transform_source",
        "source_path", "source_symbol",
    )
    for index, (wanted, supplied) in enumerate(zip(expected, actual)):
        for field in fields:
            if supplied.get(field) != wanted[field]:
                raise ValueError(f"hardpoint[{index}].{field} differs from formula")
        if not supplied.get("catalog_proposal") or supplied.get("simulation_definition") is not None:
            raise ValueError(f"Invalid concept provenance on {wanted['id']}")
    validation = ctx.job["validation"]
    if validation["hardpoint_mode"] != "catalog_proposal" or validation["hardpoint_rules"]:
        raise ValueError("Spähpfeil must use explicit catalog_proposal hardpoints")
    if any(validation[family] for family in ("mounts", "pivots", "muzzles", "anchors")):
        raise ValueError("Ship basis must not declare mounts, pivots, muzzles or anchors")
    return expected_geometry, actual


def _add_debug_marker(ctx, definition, frame):
    hp_id = definition["id"]
    label = definition["debug"]["label"]
    material = definition["debug"]["material"]
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hp_id}__Marker", (0.0, 0.0, 0.0),
               (0.22, 0.22, 0.22), material, frame, ctx.debug_collection, "debug",
               segments=8, rings=4, debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hp_id}__DirectionArrowShaft", (0.0, 0.0, -0.20), (0.0, 0.0, -5.00),
             0.055, material, frame, segments=6, collection=ctx.debug_collection,
             role="debug", direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hp_id}__DirectionArrowHead"),
        [
            {"z": -6.00, "hx": 0.02, "hy": 0.02, "chamfer": 0.004},
            {"z": -5.00, "hx": 0.22, "hy": 0.22, "chamfer": 0.03},
        ],
        ctx.materials[material], ctx.debug_collection, frame, ctx.asset_id,
        "DEBUG", "debug", 0.0, direction="-Z", debug_label=label,
    )


def _build_central_hull(ctx, lod, parent):
    rows = [
        (-9.20, 1.75, 1.25, 0.00),
        (-5.00, 2.55, 1.45, 0.10),
        (1.00, 3.00, 1.55, 0.15),
        (7.00, 3.25, 1.45, 0.10),
        (12.00, 2.85, 1.20, 0.00),
        (16.50, 2.00, 0.85, -0.10),
    ]
    indices = {"LOD0": [0, 1, 2, 3, 4, 5], "LOD1": [0, 1, 2, 3, 5], "LOD2": [0, 2, 4, 5]}[lod]
    sections = [
        {"z": rows[index][0], "hx": rows[index][1], "hy": rows[index][2],
         "cy": rows[index][3], "chamfer": min(rows[index][1], rows[index][2]) * 0.28}
        for index in indices
    ]
    _loft(ctx, lod, "HULL__CentralArrowLoft", sections, "gunmetal", parent, 0.045 if lod == "LOD0" else 0.0)
    spine_rows = [
        {"z": -8.50, "hx": 0.28, "hy": 0.12, "cy": 1.20, "chamfer": 0.05},
        {"z": -1.00, "hx": 0.30, "hy": 0.12, "cy": 1.65, "chamfer": 0.05},
        {"z": 7.00, "hx": 0.28, "hy": 0.11, "cy": 1.55, "chamfer": 0.05},
        {"z": 15.50, "hx": 0.22, "hy": 0.10, "cy": 0.85, "chamfer": 0.04},
    ]
    spine_indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 1, 3], "LOD2": [0, 3]}[lod]
    _loft(ctx, lod, "HULL__DorsalSpine", [spine_rows[index] for index in spine_indices], "dark_steel", parent)
    if lod != "LOD2":
        for side in (-1, 1):
            label = "L" if side < 0 else "R"
            _box(ctx, lod, f"ACCESS_{label}__HatchFrame", (side * 3.08, 0.15, 2.50),
                 (0.12, 1.00, 2.80), "warm_grey", parent, 0.02 if lod == "LOD0" else 0.0)
            _box(ctx, lod, f"ACCESS_{label}__Hatch", (side * 3.16, 0.15, 2.50),
                 (0.08, 0.78, 2.45), "dark_steel", parent)
            if lod == "LOD0":
                _between(ctx, lod, f"ACCESS_{label}__Handle", (side * 3.23, -0.10, 1.90),
                         (side * 3.23, -0.10, 3.10), 0.04, "warm_grey", parent, segments=6)


def _build_wing_panels(ctx, lod, definitions, parent):
    utility = next(item for item in definitions if item["hardpoint_type"] == "Utility" and item["local_position"][0] > 0.0)
    hp_x, _, hp_z = utility["local_position"]
    axis_x = abs(hp_x)
    root_x, tip_x = 2.40, 9.80
    front_inner, front_outer = axis_x - 1.00 + 0.06, axis_x + 1.00 - 0.06
    inner_open, outer_open = axis_x - 1.35 + 0.06, axis_x + 1.35 - 0.06
    points = [
        (root_x, hp_z - 11.80, 0.50, -0.10),
        (front_inner, hp_z - 1.20, 1.00, 0.48),
        (inner_open, hp_z - 0.15, 1.50, 0.48),
        (inner_open, hp_z + 3.00, 1.50, 0.48),
        (outer_open, hp_z + 3.00, 1.50, 0.48),
        (outer_open, hp_z - 0.15, 1.50, 0.48),
        (front_outer, hp_z - 1.20, 1.00, 0.48),
        (tip_x, hp_z - 4.80, 0.22, -0.10),
        (tip_x, hp_z - 2.00, 0.20, -0.10),
        (outer_open, hp_z + 5.70, 0.60, 0.00),
        (inner_open, hp_z + 5.70, 0.60, 0.00),
        (root_x, hp_z + 4.20, 0.70, 0.00),
    ]
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        panel = _prism(ctx, lod, f"WING_{label}__IntegratedArrowPanel",
                       _mirror_points(points, side), 0.0, 0.0, "olive", parent)
        panel["panel_construction"] = "single_concave_variable_thickness_shell_niche"
        panel["bay_frame_id"] = utility["id"] if side > 0 else next(
            item["id"] for item in definitions if item["hardpoint_type"] == "Utility" and item["local_position"][0] < 0.0
        )
        _between(ctx, lod, f"WING_{label}__LeadingEdgeInner",
                 (side * root_x, -0.10, hp_z - 11.80), (side * front_inner, 0.48, hp_z - 1.20),
                 0.055, "dark_steel", parent, segments=6)
        _between(ctx, lod, f"WING_{label}__LeadingEdgeOuter",
                 (side * front_outer, 0.48, hp_z - 1.20), (side * tip_x, -0.10, hp_z - 4.80),
                 0.055, "dark_steel", parent, segments=6)
        _between(ctx, lod, f"WING_{label}__TipSpar",
                 (side * tip_x, -0.10, hp_z - 4.80), (side * tip_x, -0.10, hp_z - 2.00),
                 0.06, "dark_steel", parent, segments=6)


def _build_tail_and_radiators(ctx, lod, parent):
    rows = [
        {"z": 10.50, "hx": 0.16, "hy": 0.25, "cy": 1.00, "chamfer": 0.06},
        {"z": 13.00, "hx": 0.20, "hy": 1.75, "cy": 2.15, "chamfer": 0.08},
        {"z": 16.50, "hx": 0.14, "hy": 1.35, "cy": 2.25, "chamfer": 0.06},
    ]
    indices = [0, 1, 2] if lod == "LOD0" else [0, 2]
    _loft(ctx, lod, "TAIL__RoleFin_0", [rows[index] for index in indices], "dark_steel", parent,
          0.02 if lod == "LOD0" else 0.0)
    if lod == "LOD0":
        _between(ctx, lod, "TAIL__LeadingEdge", (0.0, 1.10, 10.60), (0.0, 3.80, 13.00),
                 0.055, "warm_grey", parent, segments=6)
    if lod == "LOD0":
        points = [(1.40, 11.00, 0.18, 0.85), (5.40, 13.00, 0.16, 0.85),
                  (5.00, 15.00, 0.14, 0.85), (1.40, 16.00, 0.20, 0.85)]
        for side, index in ((-1, 1), (1, 2)):
            _prism(ctx, lod, f"TAIL__RoleFin_{index}", _mirror_points(points, side),
                   0.85, 0.18, "olive", parent)
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        _box(ctx, lod, f"RADIATOR_{label}__Base", (side * 3.55, 1.15, 12.80),
             (1.10, 0.18, 2.40), "dark_steel", parent, 0.02 if lod == "LOD0" else 0.0)
        fin_count = {"LOD0": 2, "LOD1": 0, "LOD2": 0}[lod]
        for index in range(fin_count):
            z = 12.80 if fin_count == 1 else 12.20 + index * 1.20
            _box(ctx, lod, f"RADIATOR_{label}__Fin_{index}", (side * 3.55, 1.48, z),
                 (1.00, 0.55, 0.08), "warm_grey", parent)


def _fixed_bay(ctx, lod, definition, frame):
    hp_id = definition["id"]
    scope = f"FIXED_BAY__{hp_id}"
    _open_z_panels(ctx, lod, f"{scope}__NosePanel", frame,
                   {"z": -0.80, "hx": 0.85, "hy": 0.65, "cy": -0.10, "chamfer": 0.14},
                   {"z": -0.20, "hx": 1.25, "hy": 0.85, "cy": 0.00, "chamfer": 0.20}, "gunmetal")
    _loft(ctx, lod, f"{scope}__LowerKeel", [
        {"z": -4.32, "hx": 0.025, "hy": 0.025, "cy": -0.20, "chamfer": 0.005},
        {"z": -0.80, "hx": 0.30, "hy": 0.18, "cy": -0.75, "chamfer": 0.06},
    ], "gunmetal", frame)
    outer_sections = [
        {"z": -0.20, "hx": 1.25, "hy": 0.85, "cy": 0.00, "chamfer": 0.20},
        {"z": 0.90, "hx": 1.35, "hy": 0.95, "cy": 0.05, "chamfer": 0.22},
        {"z": 2.40, "hx": 1.45, "hy": 1.05, "cy": 0.15, "chamfer": 0.24},
        {"z": 4.80, "hx": 1.80, "hy": 1.30, "cy": 0.60, "chamfer": 0.28},
    ]
    indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 2, 3], "LOD2": [0, 3]}[lod]
    _hollow_bay_shell(ctx, lod, f"{scope}__HullShell", [outer_sections[index] for index in indices],
                      {"z": -0.20, "hx": 0.98, "hy": 0.58, "cy": 0.0, "chamfer": 0.10},
                      {"z": 2.40, "hx": 0.98, "hy": 0.58, "cy": 0.0, "chamfer": 0.10}, frame)
    _rect_ring_z(ctx, lod, f"{scope}__RecessFrame", frame, -0.80, -0.68,
                 {"hx": 0.85, "hy": 0.65, "cy": -0.10, "chamfer": 0.14},
                 {"hx": 0.66, "hy": 0.46, "cy": -0.10, "chamfer": 0.10}, "warm_grey")
    _box(ctx, lod, f"{scope}__BayFloor", (0.0, -0.53, 1.10), (1.90, 0.10, 2.50), "dark_steel", frame)
    for side in (-1, 1):
        _box(ctx, lod, f"{scope}__WallSide_{side}", (side * 1.03, 0.0, 1.10),
             (0.10, 1.10, 2.50), "dark_steel", frame)
        _box(ctx, lod, f"{scope}__GuideRail_{side}", (side * 0.58, -0.32, 1.05),
             (0.10, 0.12, 2.20), "warm_grey", frame)
        if lod != "LOD2":
            _box(ctx, lod, f"{scope}__ClampJaw_{side}", (side * 0.88, 0.18, 1.85),
                 (0.18, 0.30, 0.38), "gunmetal", frame)
    if lod != "LOD2":
        _box(ctx, lod, f"{scope}__WallTop", (0.0, 0.53, 1.10), (1.90, 0.10, 2.50), "dark_steel", frame)
    _box(ctx, lod, f"{scope}__RearBulkhead", (0.0, 0.0, 2.32), (1.90, 1.10, 0.10), "dark_steel", frame)
    _box(ctx, lod, f"{scope}__RearEnergyConnector", (0.42, -0.20, 2.20),
         (0.32, 0.26, 0.20), "utility", frame)
    _box(ctx, lod, f"{scope}__DataConnector", (-0.42, -0.20, 2.20),
         (0.28, 0.22, 0.18), "warm_grey", frame)
    if lod == "LOD2":
        _box(ctx, lod, f"{scope}__ForwardIndexMark", (0.0, -0.50, 0.15),
             (0.28, 0.06, 0.08), "warm_grey", frame)
    else:
        _loft(ctx, lod, f"{scope}__ForwardIndexMark", [
            {"z": 0.05, "hx": 0.02, "hy": 0.025, "cy": -0.50, "chamfer": 0.004},
            {"z": 0.45, "hx": 0.14, "hy": 0.025, "cy": -0.50, "chamfer": 0.008},
        ], "warm_grey", frame)


def _utility_bay(ctx, lod, definition, frame):
    hp_id = definition["id"]
    scope = f"UTILITY_BAY__{hp_id}"
    _open_z_panels(ctx, lod, f"{scope}__NosePanel", frame,
                   {"z": -1.20, "hx": 1.00, "hy": 0.50, "cy": 0.00, "chamfer": 0.16},
                   {"z": -0.15, "hx": 1.35, "hy": 0.75, "cy": 0.00, "chamfer": 0.20}, "gunmetal")
    outer_sections = [
        {"z": -0.15, "hx": 1.35, "hy": 0.75, "cy": 0.00, "chamfer": 0.20},
        {"z": 1.20, "hx": 1.40, "hy": 0.78, "cy": 0.00, "chamfer": 0.22},
        {"z": 3.00, "hx": 1.35, "hy": 0.75, "cy": 0.00, "chamfer": 0.20},
        {"z": 5.20, "hx": 0.75, "hy": 0.30, "cy": -0.25, "chamfer": 0.10},
    ]
    indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 2, 3], "LOD2": [0, 3]}[lod]
    _hollow_bay_shell(ctx, lod, f"{scope}__HullShell", [outer_sections[index] for index in indices],
                      {"z": -0.15, "hx": 1.05, "hy": 0.50, "cy": 0.0, "chamfer": 0.10},
                      {"z": 3.00, "hx": 1.05, "hy": 0.50, "cy": 0.0, "chamfer": 0.10}, frame)
    _rect_ring_z(ctx, lod, f"{scope}__FlushFrame", frame, -0.15, -0.03,
                 {"hx": 1.35, "hy": 0.75, "chamfer": 0.20},
                 {"hx": 1.05, "hy": 0.50, "chamfer": 0.10}, "warm_grey")
    _box(ctx, lod, f"{scope}__BayFloor", (0.0, -0.46, 1.425), (2.00, 0.10, 3.00), "dark_steel", frame)
    for side in (-1, 1):
        _box(ctx, lod, f"{scope}__WallSide_{side}", (side * 1.10, 0.0, 1.425),
             (0.10, 1.00, 3.00), "dark_steel", frame)
        _box(ctx, lod, f"{scope}__GuideRail_{side}", (side * 0.90, -0.32, 1.35),
             (0.10, 0.12, 2.70), "warm_grey", frame)
        if lod != "LOD2":
            _box(ctx, lod, f"{scope}__ClampJaw_{side}", (side * 0.96, 0.15, 2.35),
                 (0.18, 0.26, 0.36), "gunmetal", frame)
    if lod != "LOD2":
        _box(ctx, lod, f"{scope}__WallTop", (0.0, 0.46, 1.425), (2.00, 0.10, 3.00), "dark_steel", frame)
    _box(ctx, lod, f"{scope}__RearBulkhead", (0.0, 0.0, 2.92), (2.00, 1.00, 0.10), "dark_steel", frame)
    _box(ctx, lod, f"{scope}__PowerDataPort", (0.0, -0.28, 2.70),
         (0.65, 0.24, 0.28), "utility", frame)
    _box(ctx, lod, f"{scope}__DataConnector", (0.0, 0.28, 2.70),
         (0.55, 0.20, 0.24), "warm_grey", frame)
    _box(ctx, lod, f"{scope}__ForwardIndexMark", (0.0, 0.40, 0.10),
         (0.42, 0.08, 0.08), "warm_grey", frame)


def _build_bridge(ctx, lod, parent):
    """Fighter-jet teardrop bubble canopy scaled confidently for readability."""
    bevel = 0.02 if lod == "LOD0" else 0.0
    _loft(ctx, lod, "BRIDGE__Pedestal", [
        {"z": -3.30, "hx": 0.56, "hy": 0.14, "cy": -0.02, "chamfer": 0.10},
        {"z": -1.40, "hx": 1.04, "hy": 0.18, "cy": 0.04, "chamfer": 0.18},
        {"z": 1.40, "hx": 0.98, "hy": 0.18, "cy": 0.04, "chamfer": 0.18},
        {"z": 3.15, "hx": 0.44, "hy": 0.14, "cy": -0.02, "chamfer": 0.10},
    ], "dark_steel", parent, bevel)
    rows = [
        {"z": -3.15, "hx": 0.42, "hy": 0.16, "cy": 0.14, "chamfer": 0.12},
        {"z": -1.70, "hx": 0.84, "hy": 0.50, "cy": 0.44, "chamfer": 0.34},
        {"z": -0.25, "hx": 0.95, "hy": 0.62, "cy": 0.56, "chamfer": 0.40},
        {"z": 1.20, "hx": 0.78, "hy": 0.48, "cy": 0.42, "chamfer": 0.34},
        {"z": 2.90, "hx": 0.34, "hy": 0.16, "cy": 0.14, "chamfer": 0.10},
    ]
    indices = {"LOD0": [0, 1, 2, 3, 4], "LOD1": [0, 1, 2, 4], "LOD2": [0, 2, 4]}[lod]
    _loft(ctx, lod, "BRIDGE__StreamlinedCab", [rows[index] for index in indices], "sensor", parent, bevel)
    _box(ctx, lod, "BRIDGE__Viewport", (0.0, 0.38, -2.25), (0.88, 0.28, 0.90), "sensor", parent,
         rotation=Matrix.Rotation(0.32, 4, "X"))
    if lod != "LOD2":
        _loft(ctx, lod, "BRIDGE__ViewportBrow", [
            {"z": -1.80, "hx": 0.90, "hy": 0.075, "cy": 0.76, "chamfer": 0.04},
            {"z": -1.50, "hx": 0.92, "hy": 0.075, "cy": 0.86, "chamfer": 0.04},
        ], "gunmetal", parent, 0.0)
        _loft(ctx, lod, "BRIDGE__RoofSpine", [
            {"z": 0.65, "hx": 0.86, "hy": 0.075, "cy": 0.82, "chamfer": 0.04},
            {"z": 0.95, "hx": 0.80, "hy": 0.075, "cy": 0.70, "chamfer": 0.04},
        ], "gunmetal", parent, 0.0)
        _loft(ctx, lod, "BRIDGE__RearFairing", [
            {"z": 1.50, "hx": 0.64, "hy": 0.18, "cy": 0.30, "chamfer": 0.10},
            {"z": 3.45, "hx": 0.34, "hy": 0.12, "cy": 0.08, "chamfer": 0.08},
        ], "gunmetal", parent, bevel)
        for side in (-1, 1):
            _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 0.96, 0.14, -0.05),
                 (0.12, 0.22, 3.85), "gunmetal", parent, bevel * 0.5)
    for side in (-1, 1):
        # Twin sleek recon-fighter intake cowlings flanking the canopy.
        _loft(ctx, lod, f"BRIDGE__Intake_{'R' if side > 0 else 'L'}", [
            {"z": -2.05, "hx": 0.36, "hy": 0.28, "cx": side * 1.70, "cy": -0.06, "chamfer": 0.08},
            {"z": 0.55, "hx": 0.46, "hy": 0.36, "cx": side * 1.86, "cy": -0.02, "chamfer": 0.10},
            {"z": 3.30, "hx": 0.32, "hy": 0.25, "cx": side * 1.66, "cy": -0.08, "chamfer": 0.08},
        ], "dark_steel", parent, bevel * 0.5)
    _cylinder(ctx, lod, "BRIDGE__SensorOptic", (0.0, 0.46, 1.95), 0.12, 0.07,
              "sensor", parent, axis="Z", segments=8)


def _build_sensor_array(ctx, lod, parent):
    """Low-profile dorsal sensor blister embedded flush on the recon spine."""
    _cylinder(ctx, lod, "SENSOR_ARRAY__Mast", (0.0, 0.28, 0.0), 0.22, 0.36,
              "dark_steel", parent, axis="Y", segments=8)
    if lod != "LOD2":
        _between(ctx, lod, "SENSOR_ARRAY__Crossbar", (-1.65, 0.42, 0.0), (1.65, 0.42, 0.0),
                 0.12, "dark_steel", parent, segments=8)
    _ellipsoid(ctx, lod, "SENSOR_ARRAY__CenterHousing", (0.0, 0.46, -0.08),
               (0.66, 0.34, 0.88), "warm_grey", parent, segments=12, rings=6)
    _ring(ctx, lod, "SENSOR_ARRAY__CenterBezel", (0.0, 0.46, -0.88), 0.38, 0.24, 0.14,
          "dark_steel", parent, axis="Z", segments=12)
    _cylinder(ctx, lod, "SENSOR_ARRAY__CenterOptic", (0.0, 0.46, -0.98), 0.24, 0.08,
              "sensor", parent, axis="Z", segments=12)
    if lod != "LOD2":
        for side, label in ((-1, "Left"), (1, "Right")):
            x = side * 1.25
            _ellipsoid(ctx, lod, f"SENSOR_ARRAY__{label}Housing", (x, 0.46, -0.04),
                       (0.44, 0.26, 0.66), "warm_grey", parent, segments=10, rings=5)
            _ring(ctx, lod, f"SENSOR_ARRAY__{label}Bezel", (x, 0.46, -0.68), 0.28, 0.17, 0.12,
                  "dark_steel", parent, axis="Z", segments=10)
            _cylinder(ctx, lod, f"SENSOR_ARRAY__{label}Optic", (x, 0.46, -0.76), 0.17, 0.08,
                      "sensor", parent, axis="Z", segments=10)
        if lod == "LOD0":
            _ring(ctx, lod, "SENSOR_ARRAY__CrownRing", (0.0, 1.15, 0.0), 0.24, 0.15, 0.09,
                  "warm_grey", parent, axis="Y", segments=12)
        _between(ctx, lod, "SENSOR_ARRAY__Antenna", (0.0, 0.72, 0.0), (0.0, 1.15, 0.0),
                 0.04, "utility", parent, segments=6)


def _build_propulsion(ctx, lod, geometry, design, transforms, parent):
    crosshead = [
        {"z": 11.80, "hx": 2.00, "hy": 0.75, "cy": -0.25, "chamfer": 0.24},
        {"z": 13.50, "hx": 3.40, "hy": 0.95, "cy": -0.35, "chamfer": 0.30},
        {"z": 16.00, "hx": 3.00, "hy": 0.80, "cy": -0.40, "chamfer": 0.26},
    ]
    indices = [0, 1, 2] if lod == "LOD0" else [0, 2]
    _loft(ctx, lod, "PROPULSION__Crosshead", [crosshead[index] for index in indices],
          "dark_steel", parent, 0.03 if lod == "LOD0" else 0.0)
    radius = float(design["engine_radius"])
    length = float(design["engine_length"])
    for side, center in zip((-1, 1), transforms["engine_centers"]):
        label = "L" if side < 0 else "R"
        cx, cy, cz = map(float, center)
        prefix = f"ENGINE_{label}"
        _ring(ctx, lod, f"{prefix}__Housing", (cx, cy, cz), radius, radius * 0.704, length,
              "dark_steel", parent, axis="Z", segments=12)
        if lod != "LOD2":
            _ring(ctx, lod, f"{prefix}__ArmoredSleeve", (cx, cy, cz - 0.45), radius * 1.104, radius * 0.96,
                  length * 0.66, "gunmetal", parent, axis="Z", segments=12)
            _ring(ctx, lod, f"{prefix}__FrontCollar", (cx, cy, cz - length * 0.5 - 0.03),
                  radius * 1.072, radius * 0.704, 0.20, "gunmetal", parent, axis="Z", segments=12)
            _cylinder(ctx, lod, f"{prefix}__InnerThroat", (cx, cy, cz + 1.96), radius * 0.688, 1.60,
                      "dark_steel", parent, axis="Z", segments=12)
        _ring(ctx, lod, f"{prefix}__NozzleRing", (cx, cy, 17.85), radius * 1.136, radius * 0.656, 0.30,
              "warm_grey", parent, axis="Z", segments=12)
        _cylinder(ctx, lod, f"{prefix}__Core", (cx, cy, 17.96), radius * 0.624, 0.08,
                  "engine", parent, axis="Z", segments=12)
        strut_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
        for index in range(strut_count):
            angle = math.pi * 0.5 * index if strut_count == 4 else math.pi * index
            _box(ctx, lod, f"{prefix}__NozzleStrut_{index}",
                 (cx + radius * 0.84 * math.cos(angle), cy + radius * 0.84 * math.sin(angle), 17.85),
                 (0.12, 0.12, 0.30), "dark_steel", parent, rotation=Matrix.Rotation(angle, 4, "Z"))
        fin_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
        for index in range(fin_count):
            _box(ctx, lod, f"{prefix}__CoolingFin_{index}",
                 (cx + side * radius * 1.056, cy, cz - 1.10 + index * 1.40),
                 (0.14, 1.80, 0.16), "warm_grey", parent)


def _bounds_for_objects(ctx, objects):
    bpy.context.view_layer.update()
    root_inverse = ctx.root.matrix_world.inverted()
    minimum = Vector((math.inf, math.inf, math.inf))
    maximum = Vector((-math.inf, -math.inf, -math.inf))
    found = False
    for obj in objects:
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
        raise ValueError("Collision group has no visible LOD0 geometry")
    return minimum, maximum


def _build_collision(ctx, frames, definitions):
    visible = [obj for obj in ctx.lod_collections["LOD0"].objects if obj.type == "MESH"]
    fixed = next(item for item in definitions if item["hardpoint_type"] == "Fixed")
    utility_left = next(item for item in definitions if item["hardpoint_type"] == "Utility" and item["local_position"][0] < 0.0)
    utility_right = next(item for item in definitions if item["hardpoint_type"] == "Utility" and item["local_position"][0] > 0.0)
    groups = [
        ("FixedNose", lambda obj: obj.parent == frames[fixed["id"]]),
        ("CentralHull", lambda obj: "HULL__" in obj.name or "ACCESS_" in obj.name),
        ("Wing_L", lambda obj: "WING_L__" in obj.name),
        ("Wing_R", lambda obj: "WING_R__" in obj.name),
        ("Tail", lambda obj: "TAIL__" in obj.name),
        ("Radiators", lambda obj: "RADIATOR_" in obj.name),
        ("Bridge", lambda obj: "BRIDGE__" in obj.name),
        ("SensorArray", lambda obj: "SENSOR_ARRAY__" in obj.name),
        ("Propulsion", lambda obj: "PROPULSION__" in obj.name or "ENGINE_" in obj.name),
        ("UtilityBay_L", lambda obj: obj.parent == frames[utility_left["id"]]),
        ("UtilityBay_R", lambda obj: obj.parent == frames[utility_right["id"]]),
    ]
    assigned = {}
    margin = 0.12
    for label, predicate in groups:
        objects = [obj for obj in visible if predicate(obj)]
        if not objects:
            raise ValueError(f"Empty collision group {label}")
        for obj in objects:
            assigned.setdefault(obj.name, []).append(label)
        minimum, maximum = _bounds_for_objects(ctx, objects)
        minimum -= Vector((margin, margin, margin))
        maximum += Vector((margin, margin, margin))
        center = (minimum + maximum) * 0.5
        size = maximum - minimum
        components.box(
            ctx.name(f"COL__{ctx.asset_id}__{label}"), center, size, None,
            ctx.collision_collection, ctx.root, ctx.asset_id, "COLLISION",
            role="collision", bevel=0.0, collision_shape="box",
            collision_center=list(center), collision_size=list(size), source_group=label,
        )
    missing = sorted(set(obj.name for obj in visible) - set(assigned))
    duplicated = sorted(name for name, labels in assigned.items() if len(labels) != 1)
    if missing or duplicated or len(groups) > 16:
        raise ValueError(f"Collision coverage invalid: missing={missing}, duplicated={duplicated}, groups={len(groups)}")


def _expected_runtime_nodes(ctx, lod):
    groups = set()
    for obj in ctx.lod_collections[lod].objects:
        if obj.type != "MESH":
            continue
        parent = obj.parent or ctx.root
        material = obj.data.materials[0].name if obj.data.materials else "NoMaterial"
        groups.add((parent.name, material))
    return len(groups)


def build_spaehpfeil(ctx):
    geometry, definitions = _validate_job(ctx)
    design = ctx.job["design_geometry"]
    transforms = ctx.job["design_transforms"]
    assemblies = {
        "HULL": ctx.empty("HULL", "assembly"),
        "PROPULSION": ctx.empty("PROPULSION", "assembly", location=transforms["propulsion_center"]),
        "BRIDGE": ctx.empty("BRIDGE", "assembly", location=transforms["bridge_center"]),
        "SENSOR_ARRAY": ctx.empty("SENSOR_ARRAY", "assembly", location=transforms["sensor_array_center"]),
    }
    frames = {}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = frame
        _add_debug_marker(ctx, definition, frame)
    for lod in LODS:
        _build_central_hull(ctx, lod, assemblies["HULL"])
        _build_wing_panels(ctx, lod, definitions, assemblies["HULL"])
        _build_tail_and_radiators(ctx, lod, assemblies["HULL"])
        _build_bridge(ctx, lod, assemblies["BRIDGE"])
        _build_sensor_array(ctx, lod, assemblies["SENSOR_ARRAY"])
        _build_propulsion(ctx, lod, geometry, design, transforms, assemblies["PROPULSION"])
        for definition in definitions:
            frame = frames[definition["id"]]
            if definition["hardpoint_type"] == "Fixed":
                _fixed_bay(ctx, lod, definition, frame)
            elif definition["hardpoint_type"] == "Utility":
                _utility_bay(ctx, lod, definition, frame)
            else:
                raise ValueError(f"Unexpected hardpoint kind {definition['hardpoint_type']}")
    _build_collision(ctx, frames, definitions)
    expected_nodes = {lod: _expected_runtime_nodes(ctx, lod) for lod in LODS}
    ctx.design_features.extend(ctx.job.get("design_features", []))
    ctx.design_features.extend([
        "Length 36 statt 23 World Units (+13) und saemtliche Frame-/Geometrieabweichungen sind als catalog_proposal in Job und design_notes dokumentiert; keine Simulationdefinition.",
        "Fixed- und Utility-Aufnahmen sind echte Vertiefungen in editierbaren Hohlschalen und konkaven Hüllpaneelen; Rahmen liegen bündig hinter den Öffnungskanten, Schienen/Klemmbacken/Anschlüsse innen.",
        "Statische Bauteile nutzen nur HULL, BRIDGE, SENSOR_ARRAY, PROPULSION und die drei Hardpoint-Frames als Parent; keine zusaetzlichen Movable-Pivots.",
        "Parent+Material-Arbeitsprognose vor Export: " + ", ".join(f"{lod}={expected_nodes[lod]}" for lod in LODS) + " Runtime-Mesh-Nodes; Istwerte stehen in outputs[].runtime_mesh_nodes.",
        "Elf grobe Kollisionsboxen aus vermessenen LOD0-Baugruppen mit 0.12 Margin umschließen saemtliche sichtbaren LOD0-Teile; Bay-Öffnungen dürfen grob überbrückt werden.",
        "Stilreferenz Space Adventure@18c7e717c8bccf218556fd0eb0454be7ee34676b: falcon(), swift(), warden() und die drei genannten Bilder nur lesend; keine Binärdateien oder Spielwerte übernommen.",
        "Keine montierten Waffen/Utility-Module, Mounts, Pivots, Muzzles oder Anker; EDIT_Bevel/EXPORT_Triangulate bleiben unbeapplied.",
    ])


BUILDERS = {"spaehpfeil_ship": build_spaehpfeil}
