"""Single-asset integrated fixed-bay graybox builder for ship.concept.05.pfeil.

All geometry is authored directly in Navpoint's +Y up / -Z forward / +X right
basis. No boolean, destructive join, modifier apply, or binary import is used.
Static parts share explicit assemblies so the existing exporter can batch only
its temporary evaluated copies by parent and material.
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
_CATALOG_SPEC = importlib.util.spec_from_file_location("navpoint_ship_05_pfeil_catalog", _CATALOG_PATH)
if _CATALOG_SPEC is None or _CATALOG_SPEC.loader is None:
    raise ImportError(f"Cannot load {_CATALOG_PATH}")
catalog = importlib.util.module_from_spec(_CATALOG_SPEC)
_CATALOG_SPEC.loader.exec_module(catalog)

LODS = ("LOD0", "LOD1", "LOD2")


def _install_preview_label_layout():
    """Spread temporal labels only; never move a hardpoint or saved source object."""
    if getattr(previews, "_ship_05_pfeil_label_layout_installed", False):
        return
    original = previews._pixel_label
    offsets = {"F0": (-10.0, -12.0), "F1": (10.0, -12.0)}

    def laid_out(collection, text, anchor, right, up, backward, pixel, mat):
        dx, dy = offsets.get(text, (0.0, 0.0))
        shifted = anchor + right * (dx * pixel) + up * (dy * pixel)
        return original(collection, text, shifted, right, up, backward, pixel * 0.65, mat)

    previews._pixel_label = laid_out
    previews._ship_05_pfeil_label_layout_installed = True


def _install_preview_lighting():
    """Add temporary review fill only; source materials and runtime GLBs stay untouched."""
    if getattr(previews, "_ship_05_pfeil_lighting_installed", False):
        return
    original = previews._setup_render

    def filled(collection, objects, view, output, width, height):
        result = original(collection, objects, view, output, width, height)
        if view != "debug_collision":
            _, target, _, _, backward, max_dim = result
            scale_squared = (max_dim / 5.0) ** 2
            previews._add_area(
                collection, "PREVIEW__PfeilFrontFill", target, backward,
                max_dim, 190.0 * scale_squared, max_dim * 0.85,
            )
            bpy.context.scene.view_settings.exposure = 1.05 if view != "side" else 1.15
        return result

    previews._setup_render = filled
    previews._ship_05_pfeil_lighting_installed = True


_install_preview_label_layout()
_install_preview_lighting()


def _segments(lod: str, full: int, minimum: int = 4) -> int:
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    if lod == "LOD2":
        return minimum
    return full


def _rings(lod: str, full: int) -> int:
    if lod == "LOD1":
        return max(3, full - 1)
    if lod == "LOD2":
        return 3
    return full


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
          axis="Z", segments=12, minimum=6, collection=None, role="visible", **props):
    return components.ring(
        _object_name(ctx, lod, name, role), center, outer, inner, depth,
        ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments, minimum), role=role, **props,
    )


def _mesh_object(ctx, lod, name, bm, mat, parent, bevel=0.0, **props):
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent or ctx.root,
        ctx.materials[mat], ctx.asset_id, "visible", lod, bevel, props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0, **props):
    """Use full chamfered loops in LOD0/1 and cheaper rectangular loops in LOD2."""
    sections = list(sections)
    if lod != "LOD2":
        return components.loft_z(
            ctx.part_name(lod, name), sections, ctx.materials[mat],
            ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
            "visible", bevel, **props,
        )
    bm = bmesh.new()
    loops = []
    for section in sections:
        hx = float(section["hx"])
        hy = float(section["hy"])
        cy = float(section.get("cy", 0.0))
        cx = float(section.get("cx", 0.0))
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
    return _mesh_object(ctx, lod, name, bm, mat, parent, bevel, **props)


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0, **props):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel, **props,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat, parent=None, collection=None,
               role="visible", segments=8, rings=4, **props):
    return components.ellipsoid(
        _object_name(ctx, lod, name, role), center, scale, ctx.materials[mat],
        _collection(ctx, lod, collection, role), parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments, 4), _rings(lod, rings), role, **props,
    )


def _mirror_points(points, side):
    result = [(side * point[0], point[1]) for point in points]
    return list(reversed(result)) if side < 0 else result


def _fin_yz(ctx, lod, name, points, x_center, side, thickness, base_y, cant, mat, parent):
    """Author a thin canted fin directly in the Y/Z plane."""
    bm = bmesh.new()
    lower = []
    upper = []
    for z, y in points:
        x = x_center + side * max(0.0, y - base_y) * cant
        lower.append(bm.verts.new((x - thickness * 0.5, y, z)))
        upper.append(bm.verts.new((x + thickness * 0.5, y, z)))
    bm.faces.new(tuple(reversed(lower)))
    bm.faces.new(tuple(upper))
    for index in range(len(points)):
        nxt = (index + 1) % len(points)
        bm.faces.new((lower[index], lower[nxt], upper[nxt], upper[index]))
    return _mesh_object(ctx, lod, name, bm, mat, parent, 0.025 if lod == "LOD0" else 0.0)


def _validate_job(ctx):
    asset_id = ctx.asset_id
    if asset_id != catalog.ASSET_ID or ctx.group != catalog.GROUP:
        raise ValueError("This builder is restricted to ship_05_pfeil/ship.concept.05.pfeil")
    if set(catalog.CONCEPT_INPUTS) != {catalog.ASSET_ID} or ctx.job.get("aliases") != []:
        raise ValueError("Exactly one canonical asset without aliases is required")
    expected_geometry = catalog.concept_geometry(asset_id)
    if ctx.job.get("geometry") != expected_geometry:
        raise ValueError("Job geometry differs from the proposed data.rs formula")
    expected_design = catalog.design_geometry(asset_id)
    if ctx.job.get("design_geometry") != expected_design:
        raise ValueError("Job visual design parameters are stale")
    expected_counts = catalog.CONCEPT_INPUTS[asset_id]["counts"]
    if ctx.job.get("hardpoint_counts") != expected_counts:
        raise ValueError("Hardpoint counts differ from exact 2F/0T/0M/0U/0External")
    if ctx.job.get("geometry_provenance") != catalog.geometry_provenance(asset_id):
        raise ValueError("Geometry provenance or length-deviation metadata is stale")
    expected = catalog.concept_hardpoints(asset_id)
    actual = ctx.job.get("hardpoints", [])
    if len(actual) != 2 or len(expected) != 2:
        raise ValueError("Pfeil must declare exactly two fixed hardpoints")
    fields = (
        "id", "kind", "hardpoint_type", "alternative_kinds", "local_position",
        "local_direction", "local_rotation_quaternion_xyzw", "transform_source",
        "source_path", "source_symbol",
    )
    for index, (wanted, supplied) in enumerate(zip(expected, actual)):
        if wanted["kind"] != "Fixed":
            raise ValueError("Only Fixed concept hardpoints are permitted")
        for field in fields:
            if supplied.get(field) != wanted[field]:
                raise ValueError(f"hardpoint[{index}].{field} differs from the f32 formula")
        if not supplied.get("catalog_proposal") or supplied.get("simulation_definition") is not None:
            raise ValueError(f"Invalid concept provenance on {wanted['id']}")
    validation = ctx.job.get("validation", {})
    if validation.get("hardpoint_mode") != "catalog_proposal" or validation.get("hardpoint_rules") != []:
        raise ValueError("Pfeil hardpoints must remain explicit catalog_proposal definitions")
    for family in ("mounts", "pivots", "muzzles", "anchors"):
        if validation.get(family) != []:
            raise ValueError(f"Ship base must not declare {family}")
    if ctx.job.get("simulation") is not None:
        raise ValueError("Concept asset must not claim a simulation hardpoint source")
    style = ctx.job.get("geometry_provenance", {}).get("style_reference", {})
    if style.get("revision") != catalog.REFERENCE_REVISION or style.get("functions") != ["corsair()", "falcon()", "destroyer()"]:
        raise ValueError("Space Adventure reference revision/functions are not explicit")
    length = expected_geometry["length"]
    if not math.isclose(expected_design["nose_z"], -length * 0.5) or not math.isclose(expected_design["rear_z"], length * 0.5):
        raise ValueError("Documented visual bounds do not match proposed length")
    engine_rear = expected_design["engine_centers"][0][2] + expected_geometry["engine_length"] * 0.5 + 0.35 + 0.07
    if not math.isclose(engine_rear, expected_design["rear_z"], abs_tol=1e-6):
        raise ValueError("Engine core must terminate at the documented rear bound")
    return expected_geometry, expected_design, actual


def _add_debug_marker(ctx, definition, frame):
    hp_id = definition["id"]
    label = definition["debug"]["label"]
    material = definition["debug"]["material"]
    _ellipsoid(
        ctx, "DEBUG", f"DEBUG__{hp_id}__Marker", (0.0, 0.0, 0.0),
        (0.20, 0.20, 0.20), material, frame, ctx.debug_collection, "debug",
        segments=8, rings=4, debug_label=label,
    )
    _between(
        ctx, "DEBUG", f"DEBUG__{hp_id}__DirectionArrowShaft",
        (0.0, 0.0, -0.18), (0.0, 0.0, -2.05), 0.045,
        material, frame, segments=6, collection=ctx.debug_collection,
        role="debug", direction="-Z", debug_label=label,
    )
    components.loft_z(
        ctx.name(f"DEBUG__{hp_id}__DirectionArrowHead"),
        [
            {"z": -2.70, "hx": 0.02, "hy": 0.02, "chamfer": 0.004},
            {"z": -2.05, "hx": 0.18, "hy": 0.18, "chamfer": 0.03},
        ],
        ctx.materials[material], ctx.debug_collection, frame, ctx.asset_id,
        "DEBUG", "debug", 0.0, direction="-Z", debug_label=label,
    )


def _build_central_hull(ctx, lod, geometry, parent):
    rows = [
        (-18.00, 0.025, 0.025, -0.72, 0.008),
        (-15.20, 0.55, 0.22, -0.75, 0.08),
        (-12.24, 0.90, 0.34, -0.88, 0.12),
        (-8.00, 1.55, 0.95, -0.20, 0.32),
        (-2.00, 2.05, 1.25, 0.00, 0.42),
        (5.00, 2.35, 1.45, 0.10, 0.48),
        (11.50, 2.20, 1.30, 0.05, 0.44),
        (16.00, 1.75, 1.00, 0.00, 0.34),
        (17.00, 1.45, 0.80, 0.00, 0.28),
    ]
    indices = {
        "LOD0": list(range(len(rows))),
        "LOD1": [0, 1, 2, 3, 4, 5, 6, 8],
        "LOD2": [0, 2, 5, 8],
    }[lod]
    sections = [
        {"z": rows[index][0], "hx": rows[index][1], "hy": rows[index][2],
         "cy": rows[index][3], "chamfer": rows[index][4]}
        for index in indices
    ]
    _loft(ctx, lod, "HULL__CentralArrowLoft", sections, "gunmetal", parent, 0.045 if lod == "LOD0" else 0.0)

    deck_rows = [
        (-12.20, 3.25, 0.08, 0.20, 0.03),
        (-8.00, 3.70, 0.09, 0.24, 0.03),
        (-3.20, 2.50, 0.10, 0.50, 0.04),
    ]
    deck_indices = {"LOD0": [0, 1, 2], "LOD1": [0, 2], "LOD2": [0, 2]}[lod]
    _loft(ctx, lod, "HULL__ForwardArmorDeck", [
        {"z": deck_rows[index][0], "hx": deck_rows[index][1], "hy": deck_rows[index][2],
         "cy": deck_rows[index][3], "chamfer": deck_rows[index][4]}
        for index in deck_indices
    ], "gunmetal", parent, 0.02 if lod == "LOD0" else 0.0,
        deck_construction="continuous_armor_above_recessed_openings")

    spine_rows = [
        (-5.0, 0.42, 0.14, 1.10),
        (-1.0, 0.50, 0.16, 1.36),
        (5.0, 0.52, 0.16, 1.62),
        (11.0, 0.44, 0.14, 1.46),
        (15.0, 0.32, 0.12, 1.10),
    ]
    spine_indices = {"LOD0": [0, 1, 2, 3, 4], "LOD1": [0, 2, 4], "LOD2": [0, 4]}[lod]
    _loft(ctx, lod, "HULL__DorsalSpine", [
        {"z": spine_rows[index][0], "hx": spine_rows[index][1], "hy": spine_rows[index][2],
         "cy": spine_rows[index][3], "chamfer": 0.05}
        for index in spine_indices
    ], "dark_steel", parent, 0.025 if lod == "LOD0" else 0.0)

    keel_rows = [
        (-10.0, 0.65, 0.12, -0.88),
        (-2.0, 1.25, 0.16, -1.20),
        (6.0, 1.55, 0.16, -1.30),
        (15.5, 1.10, 0.12, -0.90),
    ]
    keel_indices = {"LOD0": [0, 1, 2, 3], "LOD1": [0, 2, 3], "LOD2": [0, 3]}[lod]
    _loft(ctx, lod, "HULL__KeelArmor", [
        {"z": keel_rows[index][0], "hx": keel_rows[index][1], "hy": keel_rows[index][2],
         "cy": keel_rows[index][3], "chamfer": 0.05}
        for index in keel_indices
    ], "dark_steel", parent)

    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        if lod == "LOD2":
            _box(ctx, lod, f"ACCESS_{label}__ServicePanel", (side * 2.30, 0.10, 6.0),
                 (0.10, 0.82, 2.20), "dark_steel", parent)
            continue
        _box(ctx, lod, f"ACCESS_{label}__ServicePanelFrame", (side * 2.36, 0.10, 6.0),
             (0.14, 1.10, 2.60), "warm_grey", parent, 0.025 if lod == "LOD0" else 0.0)
        _box(ctx, lod, f"ACCESS_{label}__ServicePanel", (side * 2.45, 0.10, 6.0),
             (0.08, 0.86, 2.30), "dark_steel", parent)
        if lod == "LOD0":
            _between(ctx, lod, f"ACCESS_{label}__Handle", (side * 2.51, -0.20, 5.40),
                     (side * 2.51, -0.20, 6.60), 0.035, "warm_grey", parent, segments=6)
            for hinge in (-1, 1):
                _box(ctx, lod, f"ACCESS_{label}__Hinge_{hinge}", (side * 2.50, 0.55, 6.0 + hinge * 0.80),
                     (0.12, 0.14, 0.26), "warm_grey", parent)


def _build_nose_panels(ctx, lod, definition, parent):
    """Long faceted hull panels fair the bay into the nose and wing root."""
    hp_x, hp_y, hp_z = definition["local_position"]
    side = -1.0 if hp_x < 0.0 else 1.0
    label = "L" if side < 0 else "R"

    def absolute(points, indices=None):
        selected = points if indices is None else [points[index] for index in indices]
        result = [(hp_x + side * u, hp_z + v) for u, v in selected]
        return list(reversed(result)) if side < 0 else result

    inner = [(-1.85, -4.80), (-0.98, -0.10), (-0.98, 2.40), (-1.75, 9.20), (-1.80, 4.00)]
    outer = [(1.35, -0.10), (0.98, -0.10), (0.98, 2.40), (0.23, 9.20), (1.85, 7.20), (2.20, 2.00)]
    brow = [(-0.90, -0.10), (0.90, -0.10), (1.20, 1.20), (0.75, 4.80), (-0.55, 5.80), (-1.20, 2.00)]
    inset = [(-0.72, 0.15), (0.72, 0.15), (0.90, 1.00), (0.55, 4.20), (-0.45, 4.80), (-0.90, 1.40)]
    properties = {
        "bay_frame_id": definition["id"],
        "panel_construction": "long_faceted_flush_hull_panel_around_recess",
    }
    if lod != "LOD2":
        inner_indices = None if lod == "LOD0" else [0, 1, 2, 3]
        _prism(ctx, lod, f"NOSE_{label}__InnerHullPanel", absolute(inner, inner_indices),
               hp_y, 1.20, "gunmetal", parent, 0.0, **properties)
        brow_indices = None if lod == "LOD0" else [0, 1, 2, 3, 4]
        _prism(ctx, lod, f"NOSE_{label}__LowerKeelPanel", absolute(brow, brow_indices),
               hp_y - 0.82, 0.16, "gunmetal", parent, 0.0, **properties)
    outer_indices = {"LOD0": None, "LOD1": [0, 1, 2, 3, 4], "LOD2": [0, 1, 3, 4]}[lod]
    _prism(ctx, lod, f"NOSE_{label}__IntegratedArrowPanel", absolute(outer, outer_indices),
           hp_y, 1.20, "gunmetal", parent, 0.0, **properties)
    brow_indices = {"LOD0": None, "LOD1": [0, 1, 2, 3, 4], "LOD2": [0, 1, 2, 4]}[lod]
    _prism(ctx, lod, f"NOSE_{label}__UpperBrowPanel", absolute(inset, brow_indices),
           hp_y + 0.82, 0.16, "warm_grey", parent, 0.0, **properties)


def _build_wing(ctx, lod, geometry, parent, side):
    label = "L" if side < 0 else "R"
    points = [
        (2.15, -3.20),
        (geometry["wing_span"] * 0.5, 6.80),
        (geometry["wing_span"] * 0.5, 9.60),
        (3.00, 14.20),
        (2.15, 10.40),
    ]
    indices = [0, 1, 2, 3, 4] if lod == "LOD0" else [0, 1, 2, 3]
    _prism(ctx, lod, f"WING_{label}__MainArrowPanel", _mirror_points([points[index] for index in indices], side),
           -0.10, 0.34, "gunmetal", parent, 0.035 if lod == "LOD0" else 0.0)
    if lod != "LOD2":
        inset = [(3.00, -0.60), (7.55, 7.20), (7.55, 8.55), (3.35, 11.70)]
        _prism(ctx, lod, f"WING_{label}__ArmorInset", _mirror_points(inset, side),
               0.10, 0.18, "olive", parent, 0.02 if lod == "LOD0" else 0.0)


def _build_tail(ctx, lod, geometry, parent):
    base_y = geometry["body_height"] * 0.22
    top_y = base_y + geometry["tail_height"] * 0.65
    points = [(9.0, base_y), (15.8, base_y), (14.8, top_y - 0.10), (12.2, top_y)]
    if lod == "LOD2":
        points = [(9.0, base_y), (15.8, base_y), (13.2, top_y)]
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        _fin_yz(ctx, lod, f"TAIL__CantedFin_{label}", points, side * 1.35, side,
                0.16, base_y, 0.22, "dark_steel", parent)


def _build_bridge(ctx, lod, parent):
    """Fighter-jet teardrop bubble canopy scaled confidently for readability."""
    bevel = 0.02 if lod == "LOD0" else 0.0
    _loft(ctx, lod, "BRIDGE__Pedestal", [
        {"z": -3.15, "hx": 0.52, "hy": 0.14, "cy": 0.00, "chamfer": 0.10},
        {"z": -1.35, "hx": 0.98, "hy": 0.18, "cy": 0.06, "chamfer": 0.18},
        {"z": 1.35, "hx": 0.92, "hy": 0.18, "cy": 0.06, "chamfer": 0.18},
        {"z": 3.05, "hx": 0.42, "hy": 0.14, "cy": 0.00, "chamfer": 0.10},
    ], "dark_steel", parent, bevel)
    rows = [
        {"z": -3.00, "hx": 0.38, "hy": 0.16, "cy": 0.16, "chamfer": 0.12},
        {"z": -1.65, "hx": 0.78, "hy": 0.46, "cy": 0.46, "chamfer": 0.30},
        {"z": -0.20, "hx": 0.88, "hy": 0.58, "cy": 0.58, "chamfer": 0.36},
        {"z": 1.15, "hx": 0.72, "hy": 0.44, "cy": 0.44, "chamfer": 0.30},
        {"z": 2.80, "hx": 0.32, "hy": 0.16, "cy": 0.16, "chamfer": 0.10},
    ]
    indices = {"LOD0": [0, 1, 2, 3, 4], "LOD1": [0, 1, 2, 4], "LOD2": [0, 2, 4]}[lod]
    _loft(ctx, lod, "BRIDGE__StreamlinedCab", [rows[index] for index in indices], "sensor", parent, bevel)
    _box(ctx, lod, "BRIDGE__Viewport", (0.0, 0.40, -2.15), (0.80, 0.26, 0.86), "sensor", parent,
         rotation=Matrix.Rotation(0.32, 4, "X"))
    if lod != "LOD2":
        _loft(ctx, lod, "BRIDGE__ViewportBrow", [
            {"z": -1.70, "hx": 0.84, "hy": 0.07, "cy": 0.76, "chamfer": 0.04},
            {"z": -1.45, "hx": 0.86, "hy": 0.07, "cy": 0.88, "chamfer": 0.04},
        ], "gunmetal", parent, 0.0)
        _loft(ctx, lod, "BRIDGE__RearFairing", [
            {"z": 1.40, "hx": 0.62, "hy": 0.18, "cy": 0.32, "chamfer": 0.10},
            {"z": 3.30, "hx": 0.32, "hy": 0.12, "cy": 0.10, "chamfer": 0.08},
        ], "gunmetal", parent, bevel)
    for side in (-1, 1):
        # Twin angular fighter-jet intake cowlings flanking the canopy.
        _loft(ctx, lod, f"BRIDGE__Intake_{'R' if side > 0 else 'L'}", [
            {"z": -2.00, "hx": 0.34, "hy": 0.26, "cx": side * 1.62, "cy": -0.04, "chamfer": 0.08},
            {"z": 0.50, "hx": 0.44, "hy": 0.34, "cx": side * 1.78, "cy": 0.00, "chamfer": 0.10},
            {"z": 3.20, "hx": 0.30, "hy": 0.24, "cx": side * 1.56, "cy": -0.06, "chamfer": 0.08},
        ], "dark_steel", parent, bevel * 0.5)
    _ellipsoid(ctx, lod, "BRIDGE__SensorOptic", (0.0, 0.48, 1.85), (0.12, 0.10, 0.14),
               "sensor", parent, segments=8, rings=4)


def _build_engine(ctx, lod, geometry, design, parent, label, side):
    radius = design["engine_visual_radius"]
    length = geometry["engine_length"]
    bevel = 0.025 if lod == "LOD0" else 0.0
    _cylinder(ctx, lod, f"ENGINE_{label}__Housing", (0.0, 0.0, 0.0), radius * 0.78, length,
              "dark_steel", parent, axis="Z", segments=12, minimum=6, bevel=bevel)
    _cylinder(ctx, lod, f"ENGINE_{label}__ArmoredSleeve", (0.0, 0.0, -0.35), radius, length * 0.73,
              "gunmetal", parent, axis="Z", segments=12, minimum=6, bevel=bevel)
    _ring(ctx, lod, f"ENGINE_{label}__FrontCollar", (0.0, 0.0, -length * 0.5 - 0.02),
          radius * 0.90, radius * 0.67, 0.20, "dark_steel", parent,
          axis="Z", segments=12, minimum=6)
    _ring(ctx, lod, f"ENGINE_{label}__NozzleRing", (0.0, 0.0, length * 0.5 + 0.12),
          radius * 1.0667, radius * 0.6857, 0.34, "warm_grey", parent,
          axis="Z", segments=12, minimum=6)
    _cylinder(ctx, lod, f"ENGINE_{label}__Core", (0.0, 0.0, length * 0.5 + 0.35),
              radius * 0.6667, 0.14, "engine", parent, axis="Z", segments=12, minimum=6)
    strut_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(strut_count):
        angle = math.pi * 0.5 * index
        _box(ctx, lod, f"ENGINE_{label}__NozzleStrut_{index}",
             (radius * 0.86 * math.cos(angle), radius * 0.86 * math.sin(angle), length * 0.5 + 0.25),
             (0.12, 0.12, 0.34), "dark_steel", parent, rotation=Matrix.Rotation(angle, 4, "Z"))
    fin_count = {"LOD0": 2, "LOD1": 1, "LOD2": 0}[lod]
    for index in range(fin_count):
        _box(ctx, lod, f"ENGINE_{label}__CoolingFin_{index}",
             (side * radius * 0.97, 0.0, -1.25 + index * 1.65),
             (0.16, 1.45, 0.18), "warm_grey", parent)


def _hollow_bay_shell(ctx, lod, name, outer_sections, inner_front, inner_rear, parent, side):
    """Closed editable shell with a real front cavity; no boolean or apply."""
    bm = bmesh.new()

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

    outer = [loop(section) for section in outer_sections]
    inner_first = loop(inner_front)
    inner_last = loop(inner_rear)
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
    obj["bay_side"] = side
    return obj


def _open_frame(ctx, lod, scope, parent, hx, hy, z, bar, depth, mat):
    for side in (-1, 1):
        _box(ctx, lod, f"{scope}__RecessedFrame__Side_{side}",
             (side * hx, 0.0, z), (bar, 2.0 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{scope}__RecessedFrame__TopBottom_{side}",
             (0.0, side * hy, z), (2.0 * hx + bar, bar, depth), mat, parent)


def _fixed_bay(ctx, lod, definition, frame):
    hp_id = definition["id"]
    scope = f"FIXED_BAY__{hp_id}"
    side = -1.0 if definition["local_position"][0] < 0.0 else 1.0
    outer_sections = [
        {"z": -0.20, "hx": 1.02, "hy": 0.78, "chamfer": 0.18},
        {"z": 0.70, "hx": 1.02, "hy": 0.78, "chamfer": 0.18},
        {"z": 2.40, "cx": -side * 0.12, "hx": 0.94, "hy": 0.70, "chamfer": 0.16},
        {"z": 3.30, "cx": -side * 0.30, "cy": 0.10, "hx": 0.78, "hy": 0.58, "chamfer": 0.14},
        {"z": 4.20, "cx": -side * 0.50, "cy": 0.20, "hx": 0.50, "hy": 0.40, "chamfer": 0.10},
    ]
    if lod != "LOD0":
        outer_sections = [outer_sections[0], outer_sections[2], outer_sections[4]]
    _hollow_bay_shell(
        ctx, lod, f"{scope}__HullShell", outer_sections,
        {"z": -0.20, "hx": 0.70, "hy": 0.48, "chamfer": 0.10},
        {"z": 2.40, "hx": 0.70, "hy": 0.48, "chamfer": 0.10}, frame, side,
    )
    _open_frame(ctx, lod, scope, frame, 0.70, 0.48, 0.08, 0.08, 0.12, "warm_grey")
    rail_y = (-1, 1) if lod == "LOD0" else (-1,)
    for side_x in (-1, 1):
        for side_y in rail_y:
            _box(ctx, lod, f"{scope}__InnerGuideRail_{side_x}_{side_y}",
                 (side_x * 0.55, side_y * 0.32, 1.20), (0.08, 0.08, 1.90), "warm_grey", frame)
        _box(ctx, lod, f"{scope}__ClampJaw_{side_x}", (side_x * 0.60, 0.0, 2.12),
             (0.16, 0.50, 0.28), "warm_grey", frame, 0.015 if lod == "LOD0" else 0.0)
    _box(ctx, lod, f"{scope}__RearEnergyConnector", (0.0, -0.20, 2.26),
         (0.42, 0.26, 0.26), "utility", frame, 0.015 if lod == "LOD0" else 0.0)
    if lod != "LOD2":
        _loft(ctx, lod, f"{scope}__ForwardIndexMark", [
            {"z": 0.02, "hx": 0.02, "hy": 0.025, "cy": -0.40, "chamfer": 0.004},
            {"z": 0.38, "hx": 0.13, "hy": 0.025, "cy": -0.40, "chamfer": 0.008},
        ], "warm_grey", frame)


def _build_lod(ctx, lod, geometry, design, definitions, assemblies, frames):
    _build_central_hull(ctx, lod, geometry, assemblies["HULL"])
    for definition in definitions:
        side = -1.0 if definition["local_position"][0] < 0.0 else 1.0
        label = "L" if side < 0 else "R"
        _build_nose_panels(ctx, lod, definition, assemblies[f"NOSE_{label}"])
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        _build_wing(ctx, lod, geometry, assemblies[f"WING_{label}"], side)
    _build_tail(ctx, lod, geometry, assemblies["TAIL"])
    _build_bridge(ctx, lod, assemblies["BRIDGE"])
    for side in (-1, 1):
        label = "L" if side < 0 else "R"
        _build_engine(ctx, lod, geometry, design, assemblies[f"ENGINE_{label}"], label, side)
    for definition in definitions:
        if definition["hardpoint_type"] != "Fixed":
            raise ValueError(f"Unexpected hardpoint kind {definition['hardpoint_type']}")
        _fixed_bay(ctx, lod, definition, frames[definition["id"]])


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


def _build_collision(ctx, assemblies, frames):
    labeled = [(label, assemblies[label]) for label in (
        "HULL", "NOSE_L", "NOSE_R", "WING_L", "WING_R", "TAIL", "BRIDGE", "ENGINE_L", "ENGINE_R",
    )]
    labeled.extend((f"FixedBay_{index}", frames[definition["id"]]) for index, definition in enumerate(ctx.job["hardpoints"]))
    if len(labeled) > 16:
        raise ValueError(f"Collision budget exceeded: {len(labeled)}")
    visible_parents = {
        obj.parent for obj in ctx.lod_collections["LOD0"].objects
        if obj.type == "MESH" and obj.get("navpoint_role") == "visible"
    }
    expected_parents = set(assemblies.values()) | set(frames.values())
    if visible_parents != expected_parents:
        raise ValueError(f"Unaccounted visible LOD0 parents: {visible_parents ^ expected_parents}")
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
    geometry, design, definitions = _validate_job(ctx)
    assemblies = {
        label: ctx.empty(label, "assembly", integration="static_parent_for_runtime_batching")
        for label in ("HULL", "NOSE_L", "NOSE_R", "WING_L", "WING_R", "TAIL")
    }
    assemblies["BRIDGE"] = ctx.empty(
        "BRIDGE", "assembly", location=design["bridge_center"],
        integration="static_parent_for_runtime_batching",
    )
    for index, side in enumerate((-1, 1)):
        label = "L" if side < 0 else "R"
        assemblies[f"ENGINE_{label}"] = ctx.empty(
            f"ENGINE_{label}", "assembly", location=design["engine_centers"][index],
            integration="static_parent_for_runtime_batching", movable=False,
        )
    frames = {}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        frames[definition["id"]] = frame
        _add_debug_marker(ctx, definition, frame)
    for lod in LODS:
        _build_lod(ctx, lod, geometry, design, definitions, assemblies, frames)
    _build_collision(ctx, assemblies, frames)
    ctx.design_features.extend(ctx.job.get("design_features", []))
    ctx.design_features.extend([
        "Länge 36 statt 22 World Units (+14, Faktor ca. 1.63636) ist ausdrücklich als catalog_proposal in Job und Manifest dokumentiert; keine Rust-/Simulationsänderung.",
        "Exakt zwei Fixed-Bays; keine Turret-, Missile-, Utility- oder External-Aufnahmen und keine montierten Waffen, Mounts, Pivots, Muzzles oder Anker.",
        "Beide Fixed-Bays sind echte editierbare Hohlschalen mit umgebenden Hüllenpaneelen, vertieftem Rahmen, Innenschienen, Klemmbacken, Energieanschluss und -Z-Marke; kein Boolean/Join/Apply.",
        "Große Triebwerke verwenden den ausdrücklich dokumentierten visuellen Graybox-Radius 1.05 statt des Formelparameters ca. 0.54; daraus werden keine Spielwerte abgeleitet.",
        "Statische Parent-Baugruppen nutzen Parent+Material-Batching nur im temporären Export; LOD0-Arbeitsziel höchstens etwa 40 Runtime-Mesh-Nodes, kein Spielwert.",
        "EDIT_Bevel und EXPORT_Triangulate bleiben in der einen editierbaren Quelle unbeapplied; LOD1/LOD2 reduzieren Segmente und Kleinteile ohne uniformes Skalieren.",
    ])


BUILDERS = {"fighter_concept": build_fighter}
