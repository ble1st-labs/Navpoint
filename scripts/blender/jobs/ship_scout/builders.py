"""Group-local original M2 Scout with a long arrow hull and recessed bays.

The data.rs geometry is retained as an explicit baseline. The documented 40-unit
Graybox design deviates from that 28-unit baseline without changing the model
origin or any SCOUT_HARDPOINTS transform. No boolean, destructive join, or
modifier apply is used; bay openings are authored as separate hull panels.
"""
from __future__ import annotations

import math

import bmesh
from mathutils import Matrix

import components
from simulation import load_hardpoints


EXPECTED_BASELINE_GEOMETRY = {
    "role": "M2Scout",
    "variant": 0,
    "length": 28.0,
    "body_width": 10.0,
    "body_height": 10.0,
    "nose_length": 28.0,
    "wing_span": 26.0,
    "wing_chord": 9.0,
    "wing_sweep_radians": 0.0,
    "tail_height": 8.0,
    "engine_count": 2,
    "engine_radius": 1.5,
    "engine_length": 5.0,
    "detail_count": 0,
}
EXPECTED_BASELINE_TRANSFORMS = {
    "wing_center": [0.0, 0.0, 6.0],
    "tail_center": [0.0, 4.0, 9.0],
    "engine_centers": [[-4.0, 0.0, 12.0], [4.0, 0.0, 12.0]],
}
EXPECTED_DESIGN = {
    "length": 40.0,
    "baseline_length": 28.0,
    "length_delta": 12.0,
    "nose_z": -15.0,
    "rear_z": 25.0,
    "baseline_nose_z": -14.0,
    "baseline_rear_z": 14.0,
    "forward_extension": 1.0,
    "aft_extension": 11.0,
    "body_width": 10.0,
    "body_height": 10.0,
    "wing_span": 26.0,
    "wing_root_front_z": -1.5,
    "wing_root_rear_z": 25.0,
    "wing_tip_front_z": 7.0,
    "wing_tip_rear_z": 18.0,
    "wing_notch_z": 14.0,
    "design_root_wing_chord": 26.5,
    "tail_height": 8.0,
    "engine_count": 2,
    "engine_radius": 1.5,
    "engine_length": 5.0,
}
EXPECTED_DESIGN_TRANSFORMS = {
    "engine_centers": [[-4.0, 0.0, 22.0], [4.0, 0.0, 22.0]],
    "tail_center": [0.0, 4.0, 19.0],
    "bridge_center": [0.0, 0.0, -2.0],
    "sensor_array_center": [0.0, 0.0, 2.8],
}
STYLE_REVISION = "18c7e717c8bccf218556fd0eb0454be7ee34676b"


def _validate_catalog_contract(ctx):
    if ctx.asset_id != "ship.m2.scout" or ctx.job.get("aliases") != ["scout", "ship.scout", "scout_class"]:
        raise ValueError("Scout canonical ID or aliases differ from data.rs")
    if ctx.job.get("geometry") != EXPECTED_BASELINE_GEOMETRY:
        raise ValueError("The explicit data.rs baseline geometry changed")
    baseline = ctx.job.get("catalog_transforms", {})
    for key, expected in EXPECTED_BASELINE_TRANSFORMS.items():
        if baseline.get(key) != expected:
            raise ValueError(f"Baseline catalog transform {key} changed")
    if baseline.get("source_path") != "crates/game/src/model_catalog/geometry.rs" or baseline.get("source_symbol") != "spawn_m2_ship":
        raise ValueError("Baseline transform provenance must name geometry.rs::spawn_m2_ship")
    if baseline.get("legacy_source_path") != "crates/game/src/models.rs" or baseline.get("legacy_source_symbol") != "spawn_ship":
        raise ValueError("Legacy transform provenance must name models.rs::spawn_ship")
    catalog_source = ctx.job.get("catalog_geometry_source", {})
    if catalog_source.get("source_path") != "crates/game/src/model_catalog/data.rs" or catalog_source.get("source_symbol") != "m2_geometry":
        raise ValueError("Baseline geometry provenance must name data.rs::m2_geometry")

    design = ctx.job.get("design_geometry", {})
    for key, expected in EXPECTED_DESIGN.items():
        if design.get(key) != expected:
            raise ValueError(f"Documented Scout design parameter {key} changed")
    if design.get("transform_source") != "asset_graybox_geometry" or design.get("provenance") != "documented_design_deviation_not_simulation":
        raise ValueError("Length deviation must be marked as asset geometry, not simulation")
    if not math.isclose(design["rear_z"] - design["nose_z"], design["length"]):
        raise ValueError("Design nose/rear bounds do not match the documented length")
    if not math.isclose(design["length"] - design["baseline_length"], design["length_delta"]):
        raise ValueError("Documented length delta is inconsistent")
    transforms = ctx.job.get("design_transforms", {})
    for key, expected in EXPECTED_DESIGN_TRANSFORMS.items():
        if transforms.get(key) != expected:
            raise ValueError(f"Documented design transform {key} changed")
    if transforms.get("transform_source") != "asset_graybox_geometry" or transforms.get("provenance") != "documented_design_deviation_not_simulation":
        raise ValueError("Design transforms must not be labeled simulation_definition")

    style = ctx.job.get("style_references", {})
    if style.get("revision") != STYLE_REVISION or style.get("function_symbols") != ["falcon()", "corsair()", "swift()", "destroyer()"]:
        raise ValueError("Space Adventure style reference revision/functions are not explicit")
    simulation = ctx.job.get("simulation", {})
    if simulation != {"path": "crates/simulation/src/definitions.rs", "hardpoints_symbol": "SCOUT_HARDPOINTS"}:
        raise ValueError("Scout hardpoints must come directly from SCOUT_HARDPOINTS")
    if ctx.job["validation"]["hardpoint_mode"] != "simulation" or ctx.job.get("hardpoints"):
        raise ValueError("M2 Scout must not use catalog_proposal hardpoints")
    external_rule = next(rule for rule in ctx.job["validation"]["hardpoint_rules"] if rule["id"] == "scout_external_turret")
    if external_rule["alternative_kinds"]:
        raise ValueError("No External alternative kinds may be invented for this M2 Scout")


def _side_name(side: int) -> str:
    return "R" if side > 0 else "L"


def _segments(lod: str, full: int) -> int:
    if lod == "LOD1":
        if full >= 16:
            return 10
        if full >= 12:
            return 8
        if full >= 8:
            return 6
        return 4
    if lod == "LOD2":
        if full >= 16:
            return 8
        if full >= 10:
            return 6
        return 4
    return full


def _rings(lod: str, full: int) -> int:
    return full if lod == "LOD0" else max(4, full - 2)


def _box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0, collection=None, role="visible", rotation=None, **props):
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, size, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, role=role, bevel=bevel, rotation=rotation, **props,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None, axis="Z", segments=8, collection=None, role="visible", radius_top=None, bevel=0.0, **props):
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


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None, axis="Z", segments=12, collection=None, role="visible", bevel=0.0, **props):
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
        role="visible", bevel=bevel,
    )


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", bevel=bevel,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None, collection=None, role="visible", segments=12, rings=6, **props):
    return components.ellipsoid(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, scale, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, segments=_segments(lod, segments),
        rings=_rings(lod, rings), role=role, **props,
    )


def _fin_yz(ctx, lod, name, points, x, thickness, mat="dark_steel", parent=None, bevel=0.0):
    obj = components.prism_xz(
        ctx.part_name(lod, name), points, -x, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        role="visible", bevel=bevel,
    )
    obj.data.transform(Matrix.Rotation(math.pi / 2.0, 4, "Z"))
    obj.data.update()
    return obj


def _mesh_object(ctx, lod, name, bm, mat, parent, bevel=0.0, **props):
    """Create an editable authored panel/ring with the standard source modifiers."""
    return components._object_from_bmesh(
        ctx.part_name(lod, name), bm, ctx.lod_collections[lod], parent or ctx.root,
        ctx.materials[mat], ctx.asset_id, "visible", lod, bevel, props,
    )


def _chamfered_rect(section):
    hx, hy = float(section["hx"]), float(section["hy"])
    cy = float(section.get("cy", 0.0))
    chamfer = min(float(section.get("chamfer", 0.0)), hx * 0.45, hy * 0.45)
    return [
        (-hx + chamfer, cy - hy), (hx - chamfer, cy - hy),
        (hx, cy - hy + chamfer), (hx, cy + hy - chamfer),
        (hx - chamfer, cy + hy), (-hx + chamfer, cy + hy),
        (-hx, cy + hy - chamfer), (-hx, cy - hy + chamfer),
    ]


def _open_z_panels(ctx, lod, name, parent, front, back, mat):
    """Eight separate exterior panels; no front/rear cap closes the bay."""
    front_points, back_points = _chamfered_rect(front), _chamfered_rect(back)
    for index in range(8):
        nxt = (index + 1) % 8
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
    outer_points, inner_points = _chamfered_rect(outer), _chamfered_rect(inner)
    bm = bmesh.new()
    outer_front = [bm.verts.new((*point, z_front)) for point in outer_points]
    outer_back = [bm.verts.new((*point, z_back)) for point in outer_points]
    inner_front = [bm.verts.new((*point, z_front)) for point in inner_points]
    inner_back = [bm.verts.new((*point, z_back)) for point in inner_points]
    for index in range(8):
        nxt = (index + 1) % 8
        bm.faces.new((outer_front[index], outer_front[nxt], outer_back[nxt], outer_back[index]))
        bm.faces.new((inner_front[nxt], inner_front[index], inner_back[index], inner_back[nxt]))
        bm.faces.new((outer_front[index], inner_front[index], inner_front[nxt], outer_front[nxt]))
        bm.faces.new((outer_back[nxt], inner_back[nxt], inner_back[index], outer_back[index]))
    return _mesh_object(ctx, lod, name, bm, mat, parent, integration="recessed_opening_frame")


def _ellipse_points(rx, rz, y, segments, center_x=0.0, center_z=0.0):
    return [
        (center_x + rx * math.cos(2.0 * math.pi * index / segments), y, center_z + rz * math.sin(2.0 * math.pi * index / segments))
        for index in range(segments)
    ]


def _ellipse_fairing_panels(ctx, lod, name, parent, y_bottom, y_top, bottom_radii, top_radii, segments, mat, bottom_offset=(0.0, 0.0), top_offset=(0.0, 0.0)):
    """Separate sloping dorsal panels surrounding a recessed circular opening."""
    count = _segments(lod, segments)
    bottom = _ellipse_points(bottom_radii[0], bottom_radii[1], y_bottom, count, *bottom_offset)
    top = _ellipse_points(top_radii[0], top_radii[1], y_top, count, *top_offset)
    for index in range(count):
        nxt = (index + 1) % count
        bm = bmesh.new()
        vertices = [
            bm.verts.new(bottom[index]), bm.verts.new(top[index]),
            bm.verts.new(top[nxt]), bm.verts.new(bottom[nxt]),
        ]
        bm.faces.new(vertices)
        _mesh_object(ctx, lod, f"{name}_{index:02d}", bm, mat, parent, integration="recessed_dorsal_fairing")


def _ellipse_ring_y(ctx, lod, name, parent, center, outer_radii, inner_radius, depth, segments, mat):
    """Elliptical outer / circular inner annulus for a flush recessed lip."""
    count = _segments(lod, segments)
    cx, cy, cz = center
    bm = bmesh.new()

    def loop(rx, rz, y):
        return [
            bm.verts.new((cx + rx * math.cos(2.0 * math.pi * index / count), y, cz + rz * math.sin(2.0 * math.pi * index / count)))
            for index in range(count)
        ]

    outer_bottom = loop(*outer_radii, cy - depth * 0.5)
    outer_top = loop(*outer_radii, cy + depth * 0.5)
    inner_bottom = loop(inner_radius, inner_radius, cy - depth * 0.5)
    inner_top = loop(inner_radius, inner_radius, cy + depth * 0.5)
    for index in range(count):
        nxt = (index + 1) % count
        bm.faces.new((outer_bottom[index], outer_top[index], outer_top[nxt], outer_bottom[nxt]))
        bm.faces.new((inner_bottom[nxt], inner_top[nxt], inner_top[index], inner_bottom[index]))
        bm.faces.new((outer_bottom[nxt], outer_bottom[index], inner_bottom[index], inner_bottom[nxt]))
        bm.faces.new((outer_top[index], outer_top[nxt], inner_top[nxt], inner_top[index]))
    return _mesh_object(ctx, lod, name, bm, mat, parent, integration="flush_recess_lip")


def _collision_box(ctx, name, center, size):
    return _box(
        ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, size,
        mat=None, collection=ctx.collision_collection, role="collision",
        collision_shape="box", collision_size=list(size), collision_center=list(center),
    )


def _collision_cylinder(ctx, name, center, radius, depth, axis="Z", segments=8):
    return _cylinder(
        ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, radius, depth,
        mat=None, axis=axis, segments=segments, collection=ctx.collision_collection,
        role="collision", collision_shape="cylinder", collision_radius=radius,
        collision_depth=depth, collision_axis=axis, collision_center=list(center),
    )


def _fixed_bay(ctx, lod, frame, definition):
    """Forward-opening recessed bay around the unchanged FixedForward frame."""
    bay = f"BAY__{definition['id']}"
    front = {"z": -0.38, "hx": 1.00, "hy": 0.65, "cy": 0.0, "chamfer": 0.20}
    back = {"z": 2.10, "hx": 1.20, "hy": 0.80, "cy": 0.0, "chamfer": 0.24}
    _open_z_panels(ctx, lod, f"{bay}__FairingPanel", frame, front, back, "gunmetal")
    outer = {"hx": 1.00, "hy": 0.65, "cy": 0.0, "chamfer": 0.20}
    inner = {"hx": 0.72, "hy": 0.40, "cy": 0.0, "chamfer": 0.12}
    _rect_ring_z(ctx, lod, f"{bay}__RecessFrame", frame, -0.50, -0.38, outer, inner, "warm_grey")

    for side in (-1, 1):
        _box(ctx, lod, f"{bay}__WallSide_{side}", (side * 0.72, 0, 0.585), (0.10, 0.80, 1.93), "dark_steel", frame)
    _box(ctx, lod, f"{bay}__WallTop", (0, 0.40, 0.585), (1.44, 0.10, 1.93), "dark_steel", frame)
    _box(ctx, lod, f"{bay}__BayFloor", (0, -0.40, 0.585), (1.44, 0.10, 1.93), "dark_steel", frame)
    _box(ctx, lod, f"{bay}__RearBulkhead", (0, 0, 1.55), (1.44, 0.80, 0.12), "dark_steel", frame)
    for side in (-1, 1):
        _box(ctx, lod, f"{bay}__GuideRail_{side}", (side * 0.54, -0.20, 0.55), (0.10, 0.12, 1.70), "warm_grey", frame)
        _box(ctx, lod, f"{bay}__ClampJaw_{side}", (side * 0.58, 0.18, 1.15), (0.18, 0.22, 0.36), "gunmetal", frame)
    _box(ctx, lod, f"{bay}__RearEnergyConnector", (0.36, 0.05, 1.43), (0.28, 0.24, 0.16), "utility", frame)
    _box(ctx, lod, f"{bay}__DataConnector", (-0.36, 0.05, 1.43), (0.24, 0.20, 0.14), "warm_grey", frame)
    if lod != "LOD2":
        _box(ctx, lod, f"{bay}__AlignmentInset", (0, -0.34, 0.60), (0.22, 0.03, 1.00), "gunmetal", frame)
    _loft(ctx, lod, f"{bay}__AlignmentForwardTip", [
        {"z": 0.05, "hx": 0.025, "hy": 0.020, "cy": -0.32, "chamfer": 0.005},
        {"z": 0.50, "hx": 0.13, "hy": 0.025, "cy": -0.32, "chamfer": 0.020},
    ], "warm_grey", frame)


def _external_bay(ctx, lod, frame, definition):
    """Flush dorsal slew bearing; no physical part rises above local y=0."""
    bay = f"BAY__{definition['id']}"
    fairing_segments = 16 if lod == "LOD0" else 12
    _ellipse_fairing_panels(
        ctx, lod, f"{bay}__FairingPanel", frame,
        -0.95, -0.18, (2.35, 3.80), (1.90, 2.20), fairing_segments, "olive",
        bottom_offset=(0.0, 0.0), top_offset=(0.0, 0.0),
    )
    _ellipse_ring_y(ctx, lod, f"{bay}__RecessLip", frame, (0, -0.09, 0), (2.10, 2.40), 1.50, 0.18, fairing_segments, "olive")
    _ring(ctx, lod, f"{bay}__UpperRace", (0, -0.15, 0), 1.40, 0.93, 0.18, "gunmetal", frame, axis="Y", segments=12)
    _ring(ctx, lod, f"{bay}__LowerRace", (0, -0.48, 0), 1.35, 0.93, 0.30, "dark_steel", frame, axis="Y", segments=12)
    if lod != "LOD2":
        _ring(ctx, lod, f"{bay}__BaseFlange", (0, -0.95, 0), 1.10, 0.70, 0.16, "dark_steel", frame, axis="Y", segments=12)
    _cylinder(ctx, lod, f"{bay}__BayFloor", (0, -1.00, 0), 0.70, 0.08, "dark_steel", frame, axis="Y", segments=12)

    tooth_count = {"LOD0": 12, "LOD1": 8, "LOD2": 4}[lod]
    for index in range(tooth_count):
        angle = 2.0 * math.pi * index / tooth_count
        _box(
            ctx, lod, f"{bay}__SlewTooth_{index}",
            (1.43 * math.cos(angle), -0.26, 1.43 * math.sin(angle)),
            (0.18, 0.20, 0.28), "gunmetal", frame,
            rotation=Matrix.Rotation(-angle, 4, "Y"),
        )
    cage_count = {"LOD0": 8, "LOD1": 4, "LOD2": 2}[lod]
    for index in range(cage_count):
        angle = 2.0 * math.pi * index / cage_count
        _box(
            ctx, lod, f"{bay}__BearingCage_{index}",
            (1.15 * math.cos(angle), -0.40, 1.15 * math.sin(angle)),
            (0.20, 0.26, 0.20), "warm_grey", frame,
            rotation=Matrix.Rotation(-angle, 4, "Y"),
        )
    for side in (-1, 1):
        _box(
            ctx, lod, f"{bay}__QuickConnectLatch_{side}",
            (side * 1.05, -0.58, 0.65), (0.22, 0.26, 0.30),
            "utility", frame, rotation=Matrix.Rotation(-side * 0.65, 4, "Y"),
        )
    _box(ctx, lod, f"{bay}__RearEnergyConnector", (0.32, -0.82, 0.82), (0.26, 0.22, 0.30), "utility", frame)
    _box(ctx, lod, f"{bay}__DataConnector", (-0.32, -0.82, 0.82), (0.24, 0.20, 0.26), "warm_grey", frame)


def _engine(ctx, lod, parent, side: int, radius: float, length: float):
    prefix = f"ENGINE_{_side_name(side)}"
    _between(ctx, lod, f"{prefix}__Pylon", (-side * 1.8, 0, -2.8), (0, 0, -1.2), 0.28, "dark_steel", parent, segments=8)
    ring_segments = 12 if lod == "LOD2" else 16
    _ring(ctx, lod, f"{prefix}__Housing", (0, 0, 0), radius, radius * 0.70, length, "dark_steel", parent, segments=ring_segments)
    if lod != "LOD2":
        _ring(ctx, lod, f"{prefix}__FrontCollar", (0, 0, -length * 0.5 - 0.09), radius, radius * 0.70, 0.18, "gunmetal", parent, segments=16)
    _ring(ctx, lod, f"{prefix}__Nozzle", (0, 0, length * 0.5 + 0.15), radius, radius * 0.61, 0.30, "warm_grey", parent, segments=ring_segments)
    _cylinder(ctx, lod, f"{prefix}__Inner", (0, 0, 0), radius * 0.68, length * 0.94, "dark_steel", parent, segments=12)
    if lod != "LOD2":
        _cylinder(ctx, lod, f"{prefix}__NozzleThroat", (0, 0, length * 0.5 - 0.15), radius * 0.61, 0.55, "dark_steel", parent, segments=12)
    _cylinder(ctx, lod, f"{prefix}__Core", (0, 0, length * 0.5 + 0.16), radius * 0.55, 0.08, "engine", parent, segments=12)
    strut_count = 4 if lod == "LOD0" else 2
    for index in range(strut_count):
        angle = 2.0 * math.pi * index / strut_count
        _box(
            ctx, lod, f"{prefix}__NozzleStrut_{index}",
            (radius * 0.79 * math.cos(angle), radius * 0.79 * math.sin(angle), length * 0.5 + 0.15),
            (0.14, 0.14, 0.40), "dark_steel", parent,
        )
    fin_z_values = {"LOD0": (-1.4, 0.0, 1.4), "LOD1": (-0.8, 0.8), "LOD2": ()}[lod]
    for index, z in enumerate(fin_z_values):
        _box(ctx, lod, f"{prefix}__CoolingFin_{index}", (side * (radius - 0.03), 0, z), (0.18, 1.80, 0.16), "warm_grey", parent)


def _wing_sensor(ctx, lod, parent, side: int):
    prefix = f"SENSOR_WING_{_side_name(side)}"
    x = side * 10.6
    _between(ctx, lod, f"{prefix}__Mount", (x, 0.05, 15.2), (x, 0.38, 15.2), 0.16, "dark_steel", parent, segments=8)
    _ellipsoid(ctx, lod, f"{prefix}__Housing", (x, 0.55, 15.0), (0.82, 0.48, 1.60), "warm_grey", parent, segments=12, rings=6)
    detail_segments = 8 if lod == "LOD2" else 12
    _ring(ctx, lod, f"{prefix}__OpticBezel", (x, 0.55, 13.35), 0.46, 0.29, 0.18, "gunmetal", parent, segments=detail_segments)
    _cylinder(ctx, lod, f"{prefix}__Optic", (x, 0.55, 13.22), 0.29, 0.08, "sensor", parent, segments=detail_segments)
    if lod != "LOD2":
        _between(ctx, lod, f"{prefix}__Antenna", (x, 0.95, 15.3), (x, 1.35, 15.3), 0.045, "utility", parent, segments=6)


def _dorsal_sensor(ctx, lod, parent):
    """Low-profile dorsal sensor blister embedded flush on the scout spine."""
    _cylinder(ctx, lod, "SENSOR_ARRAY__Mast", (0, 1.48, 0), 0.24, 0.36, "dark_steel", parent, axis="Y", segments=8)
    if lod != "LOD2":
        _between(ctx, lod, "SENSOR_ARRAY__Crossbar", (-1.55, 1.60, 0), (1.55, 1.60, 0), 0.14, "dark_steel", parent, segments=8)
    sensor_sides = (-1, 0, 1) if lod != "LOD2" else (0,)
    for side in sensor_sides:
        x = side * 1.15
        center = side == 0
        if center:
            housing_name = "SENSOR_ARRAY__CenterHousing"
            bezel_name = "SENSOR_ARRAY__CenterBezel"
            optic_name = "SENSOR_ARRAY__CenterOptic"
            scale = (0.58, 0.34, 0.80)
            bezel_z, bezel_outer, bezel_inner = -0.82, 0.36, 0.22
            optic_z = -0.92
        else:
            housing_name = f"SENSOR_ARRAY__Side_{side}__Housing"
            bezel_name = f"SENSOR_ARRAY__Side_{side}__Bezel"
            optic_name = f"SENSOR_ARRAY__Side_{side}__Optic"
            scale = (0.40, 0.26, 0.62)
            bezel_z, bezel_outer, bezel_inner = -0.64, 0.26, 0.16
            optic_z = -0.73
        _ellipsoid(ctx, lod, housing_name, (x, 1.62, -0.10), scale, "warm_grey", parent, segments=12, rings=6)
        if lod != "LOD2":
            _ring(ctx, lod, bezel_name, (x, 1.62, bezel_z), bezel_outer, bezel_inner, 0.14, "gunmetal", parent, segments=12)
        detail_segments = 8 if lod == "LOD2" else 12
        _cylinder(ctx, lod, optic_name, (x, 1.62, optic_z), bezel_inner, 0.08, "sensor", parent, segments=detail_segments)
    if lod != "LOD2":
        _between(ctx, lod, "SENSOR_ARRAY__Antenna", (0, 1.90, 0), (0, 2.30, 0), 0.045, "utility", parent, segments=6)
        _ring(ctx, lod, "SENSOR_ARRAY__CrownRing", (0, 2.30, 0), 0.24, 0.14, 0.09, "warm_grey", parent, axis="Y", segments=12)


def _bridge(ctx, lod, parent):
    """Fighter-jet teardrop bubble canopy scaled confidently for readability."""
    bevel = 0.025 if lod == "LOD0" else 0.0
    # Flush fuselage coaming / cockpit sill.
    _loft(ctx, lod, "BRIDGE__Pedestal", [
        {"z": -3.10, "hx": 0.56, "hy": 0.16, "cy": 1.12, "chamfer": 0.10},
        {"z": -1.50, "hx": 1.00, "hy": 0.24, "cy": 1.22, "chamfer": 0.20},
        {"z": 1.40, "hx": 0.94, "hy": 0.22, "cy": 1.20, "chamfer": 0.18},
        {"z": 2.90, "hx": 0.46, "hy": 0.14, "cy": 1.10, "chamfer": 0.10},
    ], "dark_steel", parent, bevel)
    # Teardrop bubble canopy glass/sensor shell.
    cab_sections = [
        {"z": -3.00, "hx": 0.42, "hy": 0.16, "cy": 1.28, "chamfer": 0.12},
        {"z": -1.75, "hx": 0.84, "hy": 0.48, "cy": 1.62, "chamfer": 0.32},
        {"z": -0.25, "hx": 0.92, "hy": 0.58, "cy": 1.74, "chamfer": 0.38},
        {"z": 1.20, "hx": 0.78, "hy": 0.46, "cy": 1.62, "chamfer": 0.32},
        {"z": 2.75, "hx": 0.36, "hy": 0.16, "cy": 1.28, "chamfer": 0.10},
    ]
    if lod == "LOD2":
        cab_sections = [cab_sections[index] for index in (0, 2, 4)]
    _loft(ctx, lod, "BRIDGE__RaisedCab", cab_sections, "sensor", parent, bevel)
    # Swept forward windscreen panel and thin canopy frame arches.
    _box(ctx, lod, "BRIDGE__Viewport", (0, 1.54, -2.20), (0.86, 0.30, 0.95), "sensor", parent,
         rotation=Matrix.Rotation(0.32, 4, "X"))
    if lod != "LOD2":
        _loft(ctx, lod, "BRIDGE__ViewportBrow", [
            {"z": -1.95, "hx": 0.88, "hy": 0.075, "cy": 1.92, "chamfer": 0.04},
            {"z": -1.70, "hx": 0.92, "hy": 0.075, "cy": 2.00, "chamfer": 0.04},
        ], "gunmetal", parent, 0.0)
        _loft(ctx, lod, "BRIDGE__ViewportLowerFrame", [
            {"z": 0.60, "hx": 0.88, "hy": 0.075, "cy": 1.98, "chamfer": 0.04},
            {"z": 0.85, "hx": 0.84, "hy": 0.075, "cy": 1.88, "chamfer": 0.04},
        ], "gunmetal", parent, 0.0)
        _loft(ctx, lod, "BRIDGE__Roof", [
            {"z": 1.55, "hx": 0.64, "hy": 0.18, "cy": 1.44, "chamfer": 0.10},
            {"z": 3.10, "hx": 0.34, "hy": 0.12, "cy": 1.24, "chamfer": 0.08},
        ], "gunmetal", parent, bevel)
        for side in (-1, 1):
            _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 0.94, 1.28, -0.10),
                 (0.12, 0.22, 3.80), "gunmetal", parent, bevel * 0.5)
    # Keep a single minimal flush maintenance step so required_parts stays satisfied.
    _box(ctx, lod, "BRIDGE__AccessRung_0", (0.98, 1.18, 0.50), (0.08, 0.08, 0.50), "dark_steel", parent)
    # Twin fighter-jet side intake cowlings flanking the cockpit.
    for side in (-1, 1):
        _loft(ctx, lod, f"BRIDGE__Intake_{_side_name(side)}", [
            {"z": -1.80, "hx": 0.34, "hy": 0.28, "cx": side * 1.48, "cy": 0.88, "chamfer": 0.08},
            {"z": 0.60, "hx": 0.44, "hy": 0.34, "cx": side * 1.62, "cy": 0.92, "chamfer": 0.10},
            {"z": 3.00, "hx": 0.30, "hy": 0.24, "cx": side * 1.44, "cy": 0.86, "chamfer": 0.08},
        ], "dark_steel", parent, bevel * 0.5)
    _ellipsoid(ctx, lod, "BRIDGE__RoofSensor", (0, 1.62, 2.05), (0.24, 0.14, 0.34), "warm_grey", parent, segments=10, rings=4)
    _cylinder(ctx, lod, "BRIDGE__RoofOptic", (0, 1.62, 1.70), 0.11, 0.07, "sensor", parent, segments=10)


def _add_debug_frame(ctx, frame, definition, label, material):
    hp_id = definition["id"]
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hp_id}__Marker", (0, 0, 0), (0.30, 0.30, 0.30), material, frame, ctx.debug_collection, "debug", segments=8, rings=4, debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hp_id}__DirectionArrowShaft", (0, 0, -0.25), (0, 0, -2.55), 0.065, material, frame, collection=ctx.debug_collection, role="debug", direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hp_id}__DirectionArrowHead"),
        [
            {"z": -3.15, "hx": 0.025, "hy": 0.025, "chamfer": 0.005},
            {"z": -2.55, "hx": 0.22, "hy": 0.22, "chamfer": 0.035},
        ],
        ctx.materials[material], ctx.debug_collection, frame, ctx.asset_id, "DEBUG",
        role="debug", bevel=0.0, direction="-Z", debug_label=label,
    )


def build_scout(ctx):
    _validate_catalog_contract(ctx)
    design = ctx.job["design_geometry"]
    transforms = ctx.job["design_transforms"]
    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=transforms["bridge_center"])
    sensor_array = ctx.empty("SENSOR_ARRAY", "assembly", location=transforms["sensor_array_center"])
    engines = {
        side: ctx.empty(f"ENGINE_{_side_name(side)}", "assembly", location=transforms["engine_centers"][0 if side < 0 else 1])
        for side in (-1, 1)
    }

    definitions = load_hardpoints(ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"])
    labels = {
        "scout_fixed_forward": ("F0", "debug_fixed"),
        "scout_external_turret": ("T0", "debug_turret"),
    }
    frames = {}
    for definition in definitions:
        label, material = labels[definition["id"]]
        frame = ctx.add_hardpoint(definition, label, material)
        frames[definition["id"]] = frame
        _add_debug_frame(ctx, frame, definition, label, material)

    for lod in ("LOD0", "LOD1", "LOD2"):
        hull_bevel = 0.05 if lod == "LOD0" else 0.0
        sections = [
            {"z": -12.4, "hx": 1.20, "hy": 0.80, "cy": -0.50, "chamfer": 0.24},
            {"z": -10.5, "hx": 1.10, "hy": 0.70, "cy": -0.35, "chamfer": 0.22},
            {"z": -7.84, "hx": 1.55, "hy": 0.85, "cy": -0.10, "chamfer": 0.28},
            {"z": -2.8, "hx": 2.35, "hy": 1.25, "cy": 0.10, "chamfer": 0.40},
            {"z": 3.5, "hx": 2.75, "hy": 1.45, "cy": 0.15, "chamfer": 0.45},
            {"z": 10.0, "hx": 2.30, "hy": 1.20, "cy": 0.10, "chamfer": 0.36},
            {"z": 17.0, "hx": 1.75, "hy": 0.95, "cy": 0.05, "chamfer": 0.30},
            {"z": 22.0, "hx": 1.25, "hy": 0.70, "cy": 0.0, "chamfer": 0.24},
            {"z": design["rear_z"], "hx": 0.55, "hy": 0.40, "cy": 0.0, "chamfer": 0.16},
        ]
        if lod == "LOD1":
            sections = [sections[index] for index in (0, 1, 2, 3, 4, 5, 7, 8)]
        elif lod == "LOD2":
            sections = [sections[index] for index in (0, 2, 4, 8)]
        _loft(ctx, lod, "HULL__MainLoft", sections, "gunmetal", hull, hull_bevel)

        keel_sections = [
            {"z": -7.0, "hx": 0.38, "hy": 0.16, "cy": -1.00, "chamfer": 0.10},
            {"z": 3.0, "hx": 0.48, "hy": 0.18, "cy": -1.35, "chamfer": 0.12},
            {"z": 14.0, "hx": 0.40, "hy": 0.16, "cy": -1.10, "chamfer": 0.10},
            {"z": 22.0, "hx": 0.32, "hy": 0.15, "cy": -0.75, "chamfer": 0.10},
        ]
        if lod != "LOD2":
            _loft(ctx, lod, "HULL__MinimalKeelArmor", keel_sections, "olive", hull, 0.02 if lod == "LOD0" else 0.0)
        spine_sections = [
            {"z": -5.0, "hx": 0.32, "hy": 0.14, "cy": 1.00, "chamfer": 0.08},
            {"z": -1.0, "hx": 0.32, "hy": 0.14, "cy": 1.35, "chamfer": 0.08},
            {"z": 4.0, "hx": 0.32, "hy": 0.14, "cy": 1.55, "chamfer": 0.08},
            {"z": 10.0, "hx": 0.32, "hy": 0.14, "cy": 1.25, "chamfer": 0.08},
            {"z": 17.0, "hx": 0.32, "hy": 0.14, "cy": 0.95, "chamfer": 0.08},
            {"z": 22.0, "hx": 0.32, "hy": 0.14, "cy": 0.70, "chamfer": 0.08},
        ]
        if lod == "LOD1":
            spine_sections = [spine_sections[index] for index in (0, 1, 2, 3, 5)]
        if lod != "LOD2":
            _loft(ctx, lod, "HULL__DorsalSpine", spine_sections, "dark_steel", hull)

        for side in (-1, 1):
            side_name = _side_name(side)
            points = [
                (2.0, design["wing_root_front_z"]),
                (design["wing_span"] * 0.5, design["wing_tip_front_z"]),
                (design["wing_span"] * 0.5, design["wing_tip_rear_z"]),
                (5.0, design["wing_notch_z"]),
                (0.45, design["wing_root_rear_z"]),
            ]
            panel_points = [(2.2, -0.8), (4.2, 0.5), (4.2, 4.0), (2.2, 5.0)]
            if side < 0:
                points = [(-x, z) for x, z in reversed(points)]
                panel_points = [(-x, z) for x, z in reversed(panel_points)]
            _prism(ctx, lod, f"WING_{side_name}__Main", points, -0.15, design["body_height"] * 0.036, "olive", hull, 0.025 if lod == "LOD0" else 0.0)
            if lod != "LOD2":
                _prism(ctx, lod, f"WING_{side_name}__RootPanel", panel_points, 0.07, 0.08, "gunmetal", hull)
            _between(ctx, lod, f"WING_{side_name}__LeadingEdgeSpar", (side * 2.1, -0.03, -1.45), (side * 12.9, -0.03, 6.95), 0.08, "dark_steel", hull, segments=8)
            _between(ctx, lod, f"WING_{side_name}__TipSpar", (side * 12.9, -0.15, 7.0), (side * 12.9, -0.15, 17.9), 0.09, "warm_grey", hull, segments=6)
            _between(ctx, lod, f"WING_{side_name}__TrailingEdgeSparA", (side * 12.9, -0.15, 17.9), (side * 5.1, -0.15, 14.0), 0.07, "dark_steel", hull, segments=6)
            if lod != "LOD2":
                _between(ctx, lod, f"WING_{side_name}__TrailingEdgeSparB", (side * 5.1, -0.15, 14.0), (side * 0.55, -0.15, 24.9), 0.07, "dark_steel", hull, segments=6)
            _wing_sensor(ctx, lod, hull, side)

        _fin_yz(ctx, lod, "TAIL__SweptFin", [(0.0, 15.5), (8.0, 20.5), (7.2, 22.5), (0.0, 19.5)], 0.0, 0.34, "dark_steel", hull, 0.02 if lod == "LOD0" else 0.0)
        if lod != "LOD2":
            _loft(ctx, lod, "TAIL__RootFairing", [
                {"z": 15.3, "hx": 0.55, "hy": 0.45, "cy": 0.45, "chamfer": 0.16},
                {"z": 17.0, "hx": 0.65, "hy": 0.60, "cy": 0.60, "chamfer": 0.20},
                {"z": 21.8, "hx": 0.45, "hy": 0.40, "cy": 0.40, "chamfer": 0.14},
            ], "gunmetal", hull, 0.02 if lod == "LOD0" else 0.0)
            _between(ctx, lod, "TAIL__LeadingEdge", (0, 0.20, 15.60), (0, 7.90, 20.50), 0.07, "warm_grey", hull, segments=6)

        crosshead_sections = [
            {"z": 18.5, "hx": 2.0, "hy": 0.85, "cy": 0.10, "chamfer": 0.28},
            {"z": 20.5, "hx": 4.9, "hy": 1.10, "cy": 0.10, "chamfer": 0.35},
            {"z": 22.5, "hx": 4.5, "hy": 0.95, "cy": 0.10, "chamfer": 0.30},
        ]
        if lod == "LOD2":
            crosshead_sections = [crosshead_sections[0], crosshead_sections[-1]]
        _loft(ctx, lod, "PROPULSION__CrossheadLoft", crosshead_sections, "dark_steel", hull, 0.03 if lod == "LOD0" else 0.0)
        for side in (-1, 1):
            if lod != "LOD2":
                _between(ctx, lod, f"PROPULSION__Strut_{_side_name(side)}", (side * 2.0, 0.70, 18.8), (side * 4.0, 0.70, 21.0), 0.16, "gunmetal", hull, segments=8)
            _engine(ctx, lod, engines[side], side, design["engine_radius"], design["engine_length"])

        _bridge(ctx, lod, bridge)
        _dorsal_sensor(ctx, lod, sensor_array)
        for side in (-1, 1):
            side_name = _side_name(side)
            _box(ctx, lod, f"RADIATOR_{side_name}__Base", (side * 3.2, 1.35, 20.3), (1.35, 0.22, 2.20), "utility", hull, 0.02 if lod == "LOD0" else 0.0)
            fin_count = {"LOD0": 3, "LOD1": 2, "LOD2": 0}[lod]
            for index in range(fin_count):
                z = 20.3 if fin_count == 1 else 19.55 + index * (1.50 / (fin_count - 1))
                _box(ctx, lod, f"RADIATOR_{side_name}__Fin_{index}", (side * 3.2, 1.75, z), (1.25, 0.65, 0.10), "dark_steel", hull)

        for definition in definitions:
            kind = definition["hardpoint_type"]
            rotating = definition["rotation_speed"] > 0.0
            if kind == "FixedForward" or (kind == "External" and not rotating):
                _fixed_bay(ctx, lod, frames[definition["id"]], definition)
            elif kind == "RotatingTurret" or (kind == "External" and rotating):
                _external_bay(ctx, lod, frames[definition["id"]], definition)
            else:
                raise ValueError(f"Unsupported Scout hardpoint type {kind}")

    # Fifteen coarse hulls; bay openings may be bridged only in this collision proxy.
    _collision_box(ctx, "MainHull", (0, -0.05, 6.0), (6.0, 3.5, 38.0))
    _collision_box(ctx, "NoseBay", (0, -0.5, -13.9), (3.0, 2.2, 3.4))
    for side in (-1, 1):
        side_name = _side_name(side)
        _collision_box(ctx, f"Wing_{side_name}", (side * 7.45, -0.10, 11.5), (11.5, 1.0, 27.5))
        _collision_box(ctx, f"WingSensor_{side_name}", (side * 10.6, 0.65, 15.0), (2.1, 1.9, 4.0))
        _collision_cylinder(ctx, f"Engine_{side_name}", (side * 4.0, 0, 22.1), 1.75, 6.2, "Z", 8)
        _collision_box(ctx, f"Radiator_{side_name}", (side * 3.2, 1.45, 20.3), (1.8, 1.8, 2.8))
    _collision_box(ctx, "Bridge", (0, 1.55, -2.0), (2.2, 1.8, 4.4))
    _collision_box(ctx, "DorsalSensor", (0, 2.55, 2.8), (5.0, 4.5, 3.0))
    _collision_box(ctx, "Tail", (0, 4.0, 19.0), (1.4, 8.4, 7.6))
    _collision_box(ctx, "PropulsionCrosshead", (0, 0.10, 21.0), (11.4, 3.4, 5.4))
    _collision_box(ctx, "ExternalBay", (0.0, 1.05, 6.0), (5.0, 1.8, 7.8))

    ctx.design_features.extend([
        "Längenabweichung ausdrücklich dokumentiert: 40 statt data.rs 28 World-Units (+12, ca. 42,857 %); Nase z=-15 statt -14, Heck z=25 statt 14. Ursprung und SCOUT_HARDPOINTS bleiben unverändert; keine neue Simulationsangabe.",
        "Lange leichte Pfeilform mit neun Rumpf-Loftsektionen, zulaufender Nase und nach hinten bis z=25 ausgezogenen Trag-/Rumpflinien; keine Standard-Kopie und kein Ringflügel.",
        "FixedForward als echte nach vorn öffnende Bug-Bay aus acht editierbaren Fairing-Paneelen, eingelassenem Rechteckrahmen, Innenwänden, Führungsschienen, Klemmbacken, Energie-/Data-Anschluss und innenliegender -Z-Marke.",
        "Rotierender External-Platz als vertiefter Slew-Kranz in einem lang ausgezogenen tropfenförmigen Dorsalfairing bei exakt (8,1.5,6); physische Bauteile ragen nicht über die lokale Frame-Ebene y=0 hinaus. Keine Außenringe, SupportLegs oder Außenkassette.",
        "Zwei Triebwerke mit Radius 1.5 und Länge 5 bilden beim Design-Transform z=22 ein großes Heckcluster; die Positionsabweichung vom Baseline z=12 ist nur Graybox-Geometrie.",
        "Erhöhte BRIDGE mit Viewport, Dachsensor und Zugang; große paarige Flügelsensoren und Dorsalsensorik; kleine Radiatoren und minimale Panzerung.",
        "Stilreferenz /home/gerd/space-adventure@18c7e717c8bccf218556fd0eb0454be7ee34676b: falcon/corsair/swift/destroyer-Bilder und -Funktionen sowie tools/blender/README.md gelesen; nur Formideen, keine Binärdateien, Maßstäbe oder Spielwerte übernommen.",
        "Keine montierten Waffen, Weapon-Mounts, Pivots oder Muzzles; Debuggeometrie ausschließlich in DEBUG. Kein destruktiver Boolean/Join/Modifier-Apply.",
        "15 grobe Kollisionskörper umschließen die sichtbaren LOD0-Bounds und dürfen Bay-Öffnungen grob überbrücken; separate Kollisionsdatei und Edge-only-Preview.",
    ])


BUILDERS = {
    "scout_ship": build_scout,
}
