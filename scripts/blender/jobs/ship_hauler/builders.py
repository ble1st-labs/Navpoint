"""Group-local streamlined M2 Hauler with a recessed simulation-aligned defense bay."""
from __future__ import annotations

import math

import bpy
import bmesh
from mathutils import Matrix

import components
from simulation import load_hardpoints

LODS = ("LOD0", "LOD1", "LOD2")


def _segments(lod: str, full: int) -> int:
    if lod == "LOD1":
        return max(6, (full * 2) // 3)
    if lod == "LOD2":
        return max(6, full // 2)
    return full


def _detail_indices(lod: str, count: int) -> range:
    if lod == "LOD1":
        return range(0, count, 2)
    if lod == "LOD2":
        return range(0)
    return range(count)


def _parent(ctx, parent):
    return parent if parent is not None else ctx.root


def _collection(ctx, lod, collection):
    return collection if collection is not None else ctx.lod_collections[lod]


def _box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0,
         collection=None, role="visible", rotation=None, **props):
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, size, ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection), _parent(ctx, parent),
        ctx.asset_id, lod, role, 0.0 if lod == "LOD1" else bevel,
        rotation=rotation, **props,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None,
              axis="Z", segments=12, collection=None, role="visible", radius_top=None,
              bevel=0.0, **props):
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, radius, depth, ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection), _parent(ctx, parent),
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments),
        radius_top=radius_top, role=role,
        bevel=0.0 if lod == "LOD1" else bevel, **props,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None,
             segments=8, collection=None, role="visible", **props):
    return components.cylinder_between(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        start, end, radius, ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection), _parent(ctx, parent),
        ctx.asset_id, lod, segments=_segments(lod, segments), role=role, **props,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None,
          axis="Z", segments=16, collection=None, role="visible", bevel=0.0, **props):
    return components.ring(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, outer, inner, depth, ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection), _parent(ctx, parent),
        ctx.asset_id, lod, axis=axis, segments=_segments(lod, segments),
        role=role, bevel=0.0 if lod == "LOD1" else bevel, **props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], _parent(ctx, parent), ctx.asset_id, lod,
        "visible", bevel,
    )


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], _parent(ctx, parent), ctx.asset_id, lod,
        "visible", bevel,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None,
               collection=None, role="visible", segments=12, rings=6, **props):
    ring_count = max(3, rings - 1) if lod == "LOD2" else rings
    return components.ellipsoid(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, scale, ctx.materials.get(mat) if mat else None,
        _collection(ctx, lod, collection), _parent(ctx, parent),
        ctx.asset_id, lod, _segments(lod, segments), ring_count, role, **props,
    )


def _mesh(ctx, lod, name, vertices, faces, mat, parent=None, bevel=0.0, **props):
    """Create an editable custom hull panel with the standard non-destructive modifiers."""
    bm = bmesh.new()
    bm_vertices = [bm.verts.new(vertex) for vertex in vertices]
    for face in faces:
        bm.faces.new([bm_vertices[index] for index in face])
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.normal_update()
    mesh = bpy.data.meshes.new(f"{ctx.part_name(lod, name)}__Mesh")
    bm.to_mesh(mesh)
    bm.free()
    mesh.validate(verbose=False)
    mesh.update()
    obj = bpy.data.objects.new(ctx.part_name(lod, name), mesh)
    ctx.lod_collections[lod].objects.link(obj)
    obj.parent = _parent(ctx, parent)
    obj.matrix_parent_inverse = Matrix.Identity(4)
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    mesh.materials.append(ctx.materials[mat])
    for polygon in mesh.polygons:
        polygon.use_smooth = False
    if bevel > 0.0:
        modifier = obj.modifiers.new("EDIT_Bevel", "BEVEL")
        modifier.width = bevel
        modifier.segments = 1
        modifier.limit_method = "ANGLE"
        modifier.angle_limit = math.radians(25.0)
        modifier.use_clamp_overlap = True
    triangulate = obj.modifiers.new("EXPORT_Triangulate", "TRIANGULATE")
    triangulate.quad_method = "FIXED"
    triangulate.ngon_method = "BEAUTY"
    components.tag_object(obj, ctx.asset_id, "visible", lod, **props)
    obj["source_editability"] = "separate_part_unapplied_modifiers"
    return obj


def _quad_loft(ctx, lod, name, sections, mat, parent=None, bevel=0.0, **props):
    """Loft explicit four-point X/Y sections along Z as editable geometry."""
    vertices = []
    faces = []
    for section in sections:
        z = section["z"]
        vertices.extend((x, y, z) for x, y in section["points"])
    faces.append(tuple(reversed(range(4))))
    for section_index in range(len(sections) - 1):
        first = section_index * 4
        second = first + 4
        for index in range(4):
            nxt = (index + 1) % 4
            faces.append((first + index, first + nxt, second + nxt, second + index))
    last = (len(sections) - 1) * 4
    faces.append((last, last + 1, last + 2, last + 3))
    return _mesh(ctx, lod, name, vertices, faces, mat, parent, bevel, **props)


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


def _rectangular_frame_z(ctx, lod, name, parent, hx, hy, z, bar, depth, mat,
                         center_x=0.0, center_y=0.0, bevel=0.0):
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}",
             (center_x + side * hx, center_y, z),
             (bar, 2 * hy + bar, depth), mat, parent, bevel)
        _box(ctx, lod, f"{name}__TopBottom_{side}",
             (center_x, center_y + side * hy, z),
             (2 * hx + bar, bar, depth), mat, parent, bevel)


def _rectangular_frame_y(ctx, lod, name, parent, hx, hz, y, bar, depth, mat,
                         center_z=0.0, bevel=0.0):
    """Open horizontal X/Z frame for a flush dorsal bay."""
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}",
             (side * hx, y, center_z), (bar, depth, 2 * hz + bar),
             mat, parent, bevel)
        _box(ctx, lod, f"{name}__FrontRear_{side}",
             (0, y, center_z + side * hz), (2 * hx + bar, depth, bar),
             mat, parent, bevel)


def _rectangular_frame_x(ctx, lod, name, parent, x, hy, hz, bar, depth, mat,
                         center_y=0.0, center_z=0.0, bevel=0.0):
    """Open vertical Y/Z frame for a flush side loading door."""
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__TopBottom_{side}",
             (x, center_y + side * hy, center_z),
             (depth, bar, 2 * hz + bar), mat, parent, bevel)
        _box(ctx, lod, f"{name}__FrontRear_{side}",
             (x, center_y, center_z + side * hz),
             (depth, 2 * hy + bar, bar), mat, parent, bevel)


def _main_hull(ctx, lod, hull, bevel):
    sections = [
        {"z": -30.0, "hx": 0.55, "hy": 0.45, "cy": -0.20, "chamfer": 0.18},
        {"z": -27.0, "hx": 2.00, "hy": 1.25, "cy": -0.10, "chamfer": 0.40},
        {"z": -22.5, "hx": 3.75, "hy": 2.50, "cy": 0.00, "chamfer": 0.60},
        {"z": -16.5, "hx": 4.75, "hy": 3.85, "cy": 0.00, "chamfer": 0.75},
        {"z": -7.5, "hx": 5.00, "hy": 4.55, "cy": 0.00, "chamfer": 0.85},
        {"z": 4.0, "hx": 5.00, "hy": 5.00, "cy": 0.00, "chamfer": 0.85},
        {"z": 16.0, "hx": 4.85, "hy": 4.75, "cy": 0.10, "chamfer": 0.80},
        {"z": 26.0, "hx": 3.90, "hy": 3.70, "cy": 0.15, "chamfer": 0.65},
        {"z": 33.0, "hx": 2.60, "hy": 2.40, "cy": 0.10, "chamfer": 0.50},
        {"z": 35.5, "hx": 1.55, "hy": 1.55, "cy": 0.00, "chamfer": 0.35},
    ]
    if lod == "LOD1":
        sections = [sections[index] for index in (0, 1, 2, 3, 5, 7, 8, 9)]
    elif lod == "LOD2":
        sections = [sections[index] for index in (0, 2, 4, 6, 8, 9)]
    _loft(ctx, lod, "HULL__MainLoft", sections, "gunmetal", hull, bevel)

    keel = [
        {"z": -24.0, "hx": 2.40, "hy": 0.35, "cy": -2.35, "chamfer": 0.15},
        {"z": -16.0, "hx": 3.80, "hy": 0.55, "cy": -3.65, "chamfer": 0.20},
        {"z": -5.0, "hx": 4.20, "hy": 0.65, "cy": -4.35, "chamfer": 0.22},
        {"z": 16.0, "hx": 4.20, "hy": 0.65, "cy": -4.35, "chamfer": 0.22},
        {"z": 27.0, "hx": 3.00, "hy": 0.45, "cy": -3.00, "chamfer": 0.18},
        {"z": 34.5, "hx": 1.80, "hy": 0.35, "cy": -1.90, "chamfer": 0.15},
    ]
    if lod == "LOD1":
        keel = [keel[index] for index in (0, 1, 2, 4, 5)]
    elif lod == "LOD2":
        keel = [keel[index] for index in (0, 2, 5)]
    _loft(ctx, lod, "HULL__KeelArmor", keel, "dark_steel", hull, bevel * 0.5)
    _loft(ctx, lod, "HULL__DorsalCargoSpine", [
        {"z": -12.0, "hx": 1.10, "hy": 0.18, "cy": 4.45, "chamfer": 0.08},
        {"z": 4.0, "hx": 1.10, "hy": 0.18, "cy": 4.82, "chamfer": 0.08},
        {"z": 24.0, "hx": 1.10, "hy": 0.18, "cy": 4.05, "chamfer": 0.08},
    ], "olive", hull, bevel * 0.4)

    for side in (-1, 1):
        for index in _detail_indices(lod, 4):
            z = -4.0 + index * 6.5
            _box(ctx, lod, f"HULL_{side}__SideArmor_{index}",
                 (side * 4.93, -0.35, z), (0.20, 2.40, 4.20),
                 "olive" if index in (1, 2) else "gunmetal", hull, bevel * 0.45)


def _workdeck_and_bridge(ctx, lod, workdeck, bridge, sensor, bevel):
    platform = [
        {"z": -26.5, "hx": 2.20, "hy": 0.25, "cy": 1.65, "chamfer": 0.18},
        {"z": -23.0, "hx": 3.30, "hy": 0.30, "cy": 2.65, "chamfer": 0.20},
        {"z": -18.5, "hx": 4.20, "hy": 0.35, "cy": 3.95, "chamfer": 0.22},
        {"z": -11.0, "hx": 4.40, "hy": 0.35, "cy": 4.35, "chamfer": 0.22},
        {"z": -9.0, "hx": 4.00, "hy": 0.35, "cy": 4.45, "chamfer": 0.20},
    ]
    if lod == "LOD1":
        platform = [platform[index] for index in (0, 1, 3, 4)]
    elif lod == "LOD2":
        platform = [platform[index] for index in (0, 2, 4)]
    _loft(ctx, lod, "WORKDECK__FrontPlatform", platform, "olive", workdeck, bevel * 0.5)
    for side in (-1, 1):
        _between(ctx, lod, f"WORKDECK__TransferRail_{side}",
                 (side * 2.80, 2.20, -19.5), (side * 3.80, 4.65, -10.0),
                 0.10, "utility", workdeck, segments=8)
        tie_count = {"LOD0": 4, "LOD1": 3, "LOD2": 2}[lod]
        for index in range(tie_count):
            t = index / (tie_count - 1)
            _box(ctx, lod, f"WORKDECK__CrossTie_{side}_{index}",
                 (side * (2.80 + t), 2.30 + 2.10 * t, -19.0 + 8.5 * t),
                 (0.55, 0.18, 0.20), "warm_grey", workdeck)

    _box(ctx, lod, "BRIDGE__Pedestal", (0, 4.50, 0), (3.40, 1.40, 4.40),
         "dark_steel", bridge, bevel)
    cab = [
        {"z": -2.20, "hx": 1.35, "hy": 0.65, "cy": 5.55, "chamfer": 0.25},
        {"z": -1.55, "hx": 1.85, "hy": 0.95, "cy": 5.55, "chamfer": 0.30},
        {"z": 1.45, "hx": 1.85, "hy": 0.95, "cy": 5.55, "chamfer": 0.30},
        {"z": 2.05, "hx": 1.45, "hy": 0.70, "cy": 5.55, "chamfer": 0.25},
    ]
    if lod == "LOD2":
        cab = [cab[0], cab[1], cab[3]]
    _loft(ctx, lod, "BRIDGE__ArmoredCab", cab, "gunmetal", bridge, bevel)
    _box(ctx, lod, "BRIDGE__ViewportGlass", (0, 5.65, -2.23),
         (2.65, 0.30, 0.10), "sensor", bridge)
    _box(ctx, lod, "BRIDGE__ViewportBrow", (0, 6.05, -2.25),
         (3.00, 0.22, 0.25), "warm_grey", bridge, bevel * 0.45)
    _box(ctx, lod, "BRIDGE__ViewportLowerArmor", (0, 5.25, -2.25),
         (2.95, 0.22, 0.24), "dark_steel", bridge, bevel * 0.35)
    _box(ctx, lod, "BRIDGE__ViewportMullion", (0, 5.65, -2.30),
         (0.12, 0.34, 0.12), "dark_steel", bridge)
    _box(ctx, lod, "BRIDGE__Roof", (0, 6.68, 0.25), (3.35, 0.25, 3.20),
         "olive", bridge, bevel * 0.55)
    for side in (-1, 1):
        _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 1.82, 5.55, 0),
             (0.25, 1.45, 3.25), "dark_steel", bridge, bevel * 0.45)

    _box(ctx, lod, "BRIDGE__AccessFrame", (1.91, 5.35, 0.65),
         (0.16, 1.50, 1.80), "warm_grey", bridge, bevel * 0.30)
    _box(ctx, lod, "BRIDGE__AccessDoor", (2.01, 5.35, 0.65),
         (0.10, 1.22, 1.50), "utility", bridge)
    rung_count = {"LOD0": 4, "LOD1": 3, "LOD2": 2}[lod]
    for index in range(rung_count):
        _box(ctx, lod, f"BRIDGE__AccessRung_{index}",
             (2.10, 4.00 + index * 0.43, 1.55), (0.18, 0.12, 0.85),
             "warm_grey", bridge)
    if lod != "LOD2":
        _between(ctx, lod, "BRIDGE__AccessRail", (2.16, 3.95, 1.95),
                 (2.16, 5.70, 1.95), 0.05, "warm_grey", bridge, segments=6)
    if lod == "LOD0":
        _between(ctx, lod, "BRIDGE__AccessHandle", (2.09, 5.15, 0.15),
                 (2.09, 5.15, 1.05), 0.045, "warm_grey", bridge, segments=6)

    _cylinder(ctx, lod, "SENSOR__Mast", (0, 0.40, 0), 0.11, 0.80,
              "dark_steel", sensor, axis="Y", segments=8)
    _ellipsoid(ctx, lod, "SENSOR__Head", (0, 0.95, 0), (0.48, 0.22, 0.55),
               "warm_grey", sensor, segments=12, rings=6)
    _cylinder(ctx, lod, "SENSOR__Optic", (0, 0.95, -0.52), 0.20, 0.16,
              "sensor", sensor, axis="Z", segments=12)
    _between(ctx, lod, "SENSOR__Antenna", (0, 1.10, 0), (0, 1.35, 0),
             0.045, "utility", sensor, segments=6)
    for side in (-1, 1):
        if lod != "LOD2":
            _box(ctx, lod, f"SENSOR__Pod_{side}", (side * 0.46, 0.93, 0),
                 (0.24, 0.30, 0.55), "utility", sensor, bevel * 0.25)


def _loading_doors(ctx, lod, forward_doors, rear, bevel):
    for side, side_name in ((-1, "L"), (1, "R")):
        parent = forward_doors[side]
        prefix = f"CARGO_DOOR_FORWARD_{side_name}"
        _rectangular_frame_x(ctx, lod, f"{prefix}__OuterFrame", parent,
                             side * 0.05, 1.65, 2.05, 0.18, 0.16,
                             "warm_grey", bevel=bevel * 0.30)
        for leaf in (-1, 1):
            _box(ctx, lod, f"{prefix}__Leaf_{leaf}",
                 (side * 0.14, 0, leaf * 0.92), (0.14, 2.95, 1.72),
                 "olive" if leaf < 0 else "gunmetal", parent, bevel * 0.55)
            _cylinder(ctx, lod, f"{prefix}__Hinge_{leaf}",
                      (side * 0.20, 0, leaf * 1.85), 0.10, 2.85,
                      "dark_steel", parent, axis="Y", segments=8)
        _between(ctx, lod, f"{prefix}__LockingBar",
                 (side * 0.24, 0, -1.45), (side * 0.24, 0, 1.45),
                 0.05, "utility", parent, segments=6)
        if lod != "LOD2":
            _box(ctx, lod, f"{prefix}__HazardTab", (side * 0.23, 1.10, 0),
                 (0.06, 0.25, 0.85), "hazard", parent)

    _rectangular_frame_z(ctx, lod, "CARGO_DOOR_REAR__OuterFrame", rear,
                         1.35, 1.45, 0.08, 0.20, 0.16, "warm_grey",
                         bevel=bevel * 0.30)
    _box(ctx, lod, "CARGO_DOOR_REAR__Leaf", (0, 0, 0.20),
         (2.35, 2.45, 0.16), "olive", rear, bevel)
    for side in (-1, 1):
        _cylinder(ctx, lod, f"CARGO_DOOR_REAR__Hinge_{side}",
                  (side * 1.25, 0, 0.14), 0.10, 2.20,
                  "dark_steel", rear, axis="Y", segments=8)
    _between(ctx, lod, "CARGO_DOOR_REAR__LockingBar", (-0.95, 0, 0.30),
             (0.95, 0, 0.30), 0.05, "utility", rear, segments=6)
    if lod != "LOD2":
        _box(ctx, lod, "CARGO_DOOR_REAR__HazardTab", (0, 0.95, 0.30),
             (0.70, 0.18, 0.06), "hazard", rear)


def _cargo_system(ctx, lod, cargo, container_assemblies, chord, bevel):
    center_z = 7.5
    z_min = center_z - chord * 0.5
    z_max = center_z + chord * 0.5
    cross_z = (z_min + 0.125, 1.50, 7.50, 13.50, z_max - 0.125)
    for side, side_name in ((-1, "L"), (1, "R")):
        rack = f"CARGO_RACK_{side_name}"
        for x_name, x in (("Inner", side * 5.45), ("Outer", side * 12.55)):
            for y_name, y in (("Bottom", -2.65), ("Top", 2.65)):
                _box(ctx, lod, f"{rack}__Longeron_{x_name}_{y_name}",
                     (x, y, center_z), (0.28, 0.28, chord),
                     "warm_grey", cargo, bevel * 0.30)
        for index, z in enumerate(cross_z):
            if lod == "LOD2" and index not in (0, len(cross_z) - 1):
                continue
            _rectangular_frame_z(ctx, lod, f"{rack}__CrossFrame_{index}", cargo,
                                 3.55, 2.65, z, 0.22, 0.25, "dark_steel",
                                 center_x=side * 9.0, bevel=bevel * 0.25)
        for y_name, y in (("Bottom", -2.75), ("Top", 2.75)):
            _box(ctx, lod, f"{rack}__OuterBumper_{y_name}",
                 (side * 12.85, y, center_z), (0.30, 0.30, chord),
                 "gunmetal", cargo, bevel * 0.30)
        brace_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
        for index in range(brace_count):
            _between(ctx, lod, f"{rack}__DiagonalBrace_{index}",
                     (side * 12.55, -2.65, cross_z[index]),
                     (side * 12.55, 2.65, cross_z[index + 1]),
                     0.10, "dark_steel", cargo, segments=6)
        for index, z in enumerate((-2.0, 4.5, 11.0, 17.5)):
            if lod == "LOD2" and index in (1, 2):
                continue
            _between(ctx, lod, f"{rack}__HullSupport_{index}",
                     (side * 4.60, -1.80, z), (side * 6.00, -1.80, z),
                     0.18, "dark_steel", cargo, segments=8)

        for index in range(4):
            container_name = f"CARGO_CONTAINER_{side_name}_{index}"
            container = container_assemblies[(side, index)]
            sections = [
                {"z": -2.30, "hx": 1.70, "hy": 1.60, "cy": 0.0, "chamfer": 0.45},
                {"z": -1.95, "hx": 2.35, "hy": 2.20, "cy": 0.0, "chamfer": 0.55},
                {"z": 0.00, "hx": 2.35, "hy": 2.20, "cy": 0.0, "chamfer": 0.55},
                {"z": 1.95, "hx": 2.35, "hy": 2.20, "cy": 0.0, "chamfer": 0.55},
                {"z": 2.30, "hx": 1.70, "hy": 1.60, "cy": 0.0, "chamfer": 0.45},
            ]
            if lod == "LOD1":
                sections = [sections[index] for index in (0, 2, 4)]
            elif lod == "LOD2":
                sections = [sections[0], sections[4]]
            shell_mat = "olive" if (side + index) % 2 == 0 else "gunmetal"
            _loft(ctx, lod, f"{container_name}__Shell", sections,
                  shell_mat, container, bevel)
            band_indices = (-1, 1) if lod == "LOD0" else ((-1,) if lod == "LOD1" else ())
            for band in band_indices:
                _rectangular_frame_z(ctx, lod, f"{container_name}__SegmentBand_{band}",
                                     container, 2.38, 2.23, band * 1.95,
                                     0.12, 0.16, "dark_steel", bevel=bevel * 0.20)
            for leaf in (-1, 1):
                _box(ctx, lod, f"{container_name}__OuterDoorLeaf_{leaf}",
                     (side * 2.39, 0, leaf * 0.78), (0.14, 3.55, 1.45),
                     "utility" if leaf < 0 else "dark_steel", container, bevel * 0.35)
                _cylinder(ctx, lod, f"{container_name}__DoorHinge_{leaf}",
                          (side * 2.48, 0, leaf * 1.55), 0.10, 3.20,
                          "dark_steel", container, axis="Y", segments=8)
            _between(ctx, lod, f"{container_name}__DoorLockingBar",
                     (side * 2.52, 0, -1.10), (side * 2.52, 0, 1.10),
                     0.06, "utility", container, segments=6)
            if index == 1:
                _box(ctx, lod, f"{container_name}__CargoMarking",
                     (side * 2.48, 1.25, 0), (0.06, 0.32, 1.50),
                     "warm_grey", container)
            for lock_index, y in enumerate((-1.85, 1.85)):
                if lod == "LOD0" or (lod == "LOD1" and lock_index == 0):
                    _cylinder(ctx, lod, f"{container_name}__RackLock_{lock_index}",
                              (side * 2.55, y, 0), 0.14, 0.30,
                              "utility", container, axis="X", segments=8,
                              function="cargo_restraint_not_hardpoint")


def _engine(ctx, lod, parent, side, bevel):
    prefix = f"ENGINE_{'R' if side > 0 else 'L'}"
    segments = {"LOD0": 16, "LOD1": 12, "LOD2": 8}[lod]
    _box(ctx, lod, f"{prefix}__Pylon", (-side * 0.90, 0, -0.80), (2.0, 1.0, 3.0),
         "dark_steel", parent, bevel * 0.50)
    _ring(ctx, lod, f"{prefix}__Housing", (0, 0, 0), 1.50, 1.08, 4.50,
          "dark_steel", parent, axis="Z", segments=segments, bevel=bevel * 0.35)
    _ring(ctx, lod, f"{prefix}__FrontCollar", (0, 0, -2.25), 1.50, 1.05, 0.50,
          "gunmetal", parent, axis="Z", segments=segments, bevel=bevel * 0.30)
    _ring(ctx, lod, f"{prefix}__ProtectionRing", (0, 0, 2.25), 1.85, 1.10, 0.50,
          "gunmetal", parent, axis="Z", segments=segments, bevel=bevel * 0.35)
    _ring(ctx, lod, f"{prefix}__Nozzle", (0, 0, 2.30), 1.50, 0.92, 0.35,
          "warm_grey", parent, axis="Z", segments=segments)
    _cylinder(ctx, lod, f"{prefix}__Core", (0, 0, 2.46), 0.86, 0.08,
              "engine", parent, axis="Z", segments=segments)
    strut_count = {"LOD0": 6, "LOD1": 4, "LOD2": 3}[lod]
    for index in range(strut_count):
        angle = 2.0 * math.pi * index / strut_count
        _box(ctx, lod, f"{prefix}__ProtectionStrut_{index}",
             (1.55 * math.cos(angle), 1.55 * math.sin(angle), 2.25),
             (0.22, 0.18, 0.50), "dark_steel", parent,
             rotation=Matrix.Rotation(angle, 4, "Z"))
    panel_count = {"LOD0": 4, "LOD1": 2, "LOD2": 0}[lod]
    for index in range(panel_count):
        angle = math.pi * 0.25 + index * math.pi * 0.5
        _box(ctx, lod, f"{prefix}__ArmorPanel_{index}",
             (1.58 * math.cos(angle), 1.58 * math.sin(angle), -0.15),
             (0.20, 0.68, 3.70), "olive", parent, bevel * 0.35,
             rotation=Matrix.Rotation(angle, 4, "Z"))
    if lod == "LOD0":
        for index in range(3):
            _box(ctx, lod, f"{prefix}__CoolingFin_{index}",
                 (side * 1.52, 0, -1.25 + index * 1.10),
                 (0.20, 1.45, 0.16), "warm_grey", parent)


def _tail(ctx, lod, tail, fin_assemblies, sweep, bevel):
    sections = [
        {"z": 26.5, "hx": 1.20, "hy": 1.20, "cy": 2.80, "chamfer": 0.25},
        {"z": 31.0, "hx": 1.00, "hy": 1.50, "cy": 2.50, "chamfer": 0.25},
        {"z": 35.5, "hx": 0.65, "hy": 0.80, "cy": 1.80, "chamfer": 0.20},
    ]
    if lod == "LOD2":
        sections = [sections[0], sections[2]]
    _loft(ctx, lod, "TAIL__LowerSpine", sections, "dark_steel", tail, bevel)
    reach = math.tan(sweep) * 7.5
    for side, side_name in ((-1, "L"), (1, "R")):
        points = [(2.0, 26.5), (5.0 + reach, 31.0),
                  (5.8 + reach, 35.0), (3.0, 34.0)]
        if side < 0:
            points = [(-x, z) for x, z in reversed(points)]
        _prism(ctx, lod, f"TAIL_{side_name}__SweptStabilizer", points,
               -2.20, 0.55, "olive", tail, bevel * 0.55)
        fin_sections = [
            {"z": 29.0, "hx": 0.35, "hy": 1.80, "cy": 3.00, "chamfer": 0.15},
            {"z": 32.5, "hx": 0.45, "hy": 2.20, "cy": 3.20, "chamfer": 0.18},
            {"z": 35.0, "hx": 0.25, "hy": 1.20, "cy": 2.80, "chamfer": 0.12},
        ]
        if lod == "LOD2":
            fin_sections = [fin_sections[0], fin_sections[2]]
        _loft(ctx, lod, f"TAIL_{side_name}__VerticalFin", fin_sections,
              "gunmetal", fin_assemblies[side], bevel * 0.55)


def _dorsal_fairing(ctx, lod, frame, hp_id, bevel):
    """Flush low-profile hull collar around the recessed turret bay (no dorsal hump)."""
    sections = [
        {"z": -7.2, "inner": 2.95, "bottom": -1.35, "top": -0.45,
         "outer_bottom": 4.20, "outer_top": 3.55},
        {"z": -5.0, "inner": 2.65, "bottom": -1.35, "top": -0.10,
         "outer_bottom": 4.20, "outer_top": 3.40},
        {"z": -3.2, "inner": 2.35, "bottom": -1.35, "top": 0.00,
         "outer_bottom": 4.20, "outer_top": 3.25},
        {"z": 3.2, "inner": 2.35, "bottom": -1.35, "top": 0.00,
         "outer_bottom": 4.15, "outer_top": 3.25},
        {"z": 5.0, "inner": 2.65, "bottom": -1.35, "top": -0.10,
         "outer_bottom": 4.00, "outer_top": 3.40},
        {"z": 7.2, "inner": 2.95, "bottom": -1.35, "top": -0.45,
         "outer_bottom": 3.80, "outer_top": 3.55},
    ]
    for side, side_name in ((-1, "L"), (1, "R")):
        quad_sections = []
        for section in sections:
            inner = side * section["inner"]
            outer_bottom = side * section["outer_bottom"]
            outer_top = side * section["outer_top"]
            quad_sections.append({
                "z": section["z"],
                "points": [
                    (inner, section["bottom"]),
                    (outer_bottom, section["bottom"]),
                    (outer_top, section["top"]),
                    (inner, section["top"]),
                ],
            })
        _quad_loft(ctx, lod, f"DORSAL_FAIRING__Side_{side_name}", quad_sections,
                   "gunmetal", frame, bevel * 0.70,
                   integration="editable_streamlined_hull_panel_around_recessed_bay")
    for name, pair in (("Front", sections[:3]), ("Rear", sections[3:])):
        quad_sections = []
        for section in pair:
            hx = section["inner"]
            quad_sections.append({
                "z": section["z"],
                "points": [(-hx, section["bottom"]), (hx, section["bottom"]),
                           (hx, section["top"]), (-hx, section["top"])],
            })
        _quad_loft(ctx, lod, f"DORSAL_FAIRING__{name}", quad_sections,
                   "gunmetal", frame, bevel * 0.70,
                   integration="editable_streamlined_hull_panel_around_recessed_bay")

    bay = f"DEFENSE_BAY__{hp_id}"
    _rectangular_frame_y(ctx, lod, f"{bay}__FlushFrame", frame,
                         2.35, 3.20, -0.10, 0.16, 0.16, "warm_grey",
                         bevel=bevel * 0.20)
    _box(ctx, lod, f"{bay}__RecessFloor", (0, -1.90, 0), (4.70, 0.50, 6.40),
         "dark_steel", frame, bevel * 0.25,
         integration="coarse_bay_floor_not_a_mounted_module")
    for side in (-1, 1):
        _box(ctx, lod, f"{bay}__InnerLinerSide_{side}",
             (side * 2.20, -1.15, 0), (0.08, 2.10, 6.00),
             "dark_steel", frame, function="recessed_bay_wall")
        _box(ctx, lod, f"{bay}__InnerLinerEnd_{side}",
             (0, -1.15, side * 3.05), (4.32, 2.10, 0.08),
             "dark_steel", frame, function="recessed_bay_wall")
        _box(ctx, lod, f"{bay}__InnerGuideRail_{side}",
             (side * 2.05, -0.90, 0), (0.18, 0.50, 5.40),
             "utility", frame, bevel * 0.20,
             function="internal_module_guide")
        for end in (-1, 1):
            _box(ctx, lod, f"{bay}__InnerClampJaw_{side}_{end}",
                 (side * 2.05, -0.80, end * 2.25), (0.35, 0.30, 0.55),
                 "warm_grey", frame, bevel * 0.20,
                 capture_state="open_graybox", capture_action="rotate_to_lock")


def _defense_socket(ctx, lod, frame, definition, bevel):
    if definition["hardpoint_type"] != "External" or definition["rotation_speed"] <= 0.0:
        raise ValueError("Hauler defense socket requires the rotating External Rust definition")
    hp_id = definition["id"]
    _dorsal_fairing(ctx, lod, frame, hp_id, bevel)
    slew = f"SLEW__{hp_id}"
    segments = {"LOD0": 16, "LOD1": 12, "LOD2": 8}[lod]
    _ring(ctx, lod, f"{slew}__BaseFlange", (0, -1.45, 0),
          1.65, 1.05, 0.25, "dark_steel", frame, axis="Y",
          segments=segments, bevel=bevel * 0.25)
    _ring(ctx, lod, f"{slew}__LowerRace", (0, -1.15, 0),
          1.50, 0.95, 0.32, "dark_steel", frame, axis="Y",
          segments=segments, bevel=bevel * 0.25)
    _ring(ctx, lod, f"{slew}__UpperRace", (0, -0.65, 0),
          1.55, 0.95, 0.28, "gunmetal", frame, axis="Y",
          segments=segments, bevel=bevel * 0.25)
    for side_x in (-1, 1):
        for side_z in (-1, 1):
            _box(ctx, lod, f"{slew}__SupportLeg_{side_x}_{side_z}",
                 (side_x * 0.95, -1.35, side_z * 0.95),
                 (0.32, 0.65, 0.32), "dark_steel", frame, bevel * 0.25)
    tooth_count = {"LOD0": 16, "LOD1": 10, "LOD2": 6}[lod]
    for index in range(tooth_count):
        angle = 2.0 * math.pi * index / tooth_count
        _box(ctx, lod, f"{slew}__SlewTooth_{index}",
             (1.60 * math.cos(angle), -0.88, 1.60 * math.sin(angle)),
             (0.22, 0.30, 0.34), "gunmetal", frame,
             rotation=Matrix.Rotation(-angle, 4, "Y"))
    cage_count = {"LOD0": 8, "LOD1": 6, "LOD2": 4}[lod]
    for index in range(cage_count):
        angle = 2.0 * math.pi * index / cage_count
        _box(ctx, lod, f"{slew}__BearingCage_{index}",
             (1.18 * math.cos(angle), -0.91, 1.18 * math.sin(angle)),
             (0.24, 0.38, 0.24), "warm_grey", frame,
             rotation=Matrix.Rotation(-angle, 4, "Y"))
    for side in (-1, 1):
        _box(ctx, lod, f"{slew}__MechanicalCaptureLatch_{side}",
             (side * 1.25, -0.50, 0), (0.42, 0.18, 0.65),
             "utility", frame, bevel * 0.25,
             capture_state="open_graybox", capture_action="rotate_to_lock",
             alternative_kind_switch="not_declared_by_m2_catalog")
    _box(ctx, lod, f"{slew}__DefensePowerDataConnector", (0, -1.05, 2.35),
         (0.65, 0.45, 0.45), "utility", frame, bevel * 0.25,
         function="defense_power_and_data_only")
    _between(ctx, lod, f"{slew}__DefenseCable", (0, -1.25, 2.35),
             (0, -1.55, 2.95), 0.09, "utility", frame, segments=8)
    _between(ctx, lod, f"{slew}__AlignmentPin", (1.75, -0.45, 0.60),
             (1.75, -0.45, -0.75), 0.06, "warm_grey", frame, segments=6)
    _prism(ctx, lod, f"{slew}__AlignmentForwardTip", [
        (1.55, -0.75), (1.95, -0.75), (1.95, -1.05), (2.15, -1.05),
        (1.75, -1.45), (1.35, -1.05), (1.55, -1.05),
    ], -0.45, 0.12, "warm_grey", frame)


def _debug_hardpoint(ctx, frame, entry):
    hp_id = entry["id"]
    label = entry["debug_label"]
    mat = entry["debug_material"]
    _ellipsoid(ctx, "DEBUG", f"DEBUG__{hp_id}__Marker", (0, 0, 0),
               (0.34, 0.34, 0.34), mat, frame, ctx.debug_collection,
               "debug", segments=12, rings=6, debug_label=label)
    _between(ctx, "DEBUG", f"DEBUG__{hp_id}__DirectionArrowShaft",
             (0, 0, -0.25), (0, 0, -2.55), 0.075, mat, frame,
             collection=ctx.debug_collection, role="debug",
             direction="-Z", debug_label=label)
    components.loft_z(
        ctx.name(f"DEBUG__{hp_id}__DirectionArrowHead"),
        [
            {"z": -3.15, "hx": 0.025, "hy": 0.025, "chamfer": 0.005},
            {"z": -2.55, "hx": 0.24, "hy": 0.24, "chamfer": 0.04},
        ],
        ctx.materials[mat], ctx.debug_collection, frame, ctx.asset_id,
        "DEBUG", "debug", 0.0, direction="-Z", debug_label=label,
    )


def build_hauler(ctx):
    expected_geometry = {
        "variant": 0,
        "length": 66.0,
        "body_width": 10.0,
        "body_height": 10.0,
        "nose_length": 66.0,
        "wing_span": 26.0,
        "wing_chord": 24.0,
        "wing_sweep_radians": 0.32,
        "tail_height": 8.0,
        "engine_count": 2,
        "engine_radius": 1.5,
        "engine_length": 5.0,
        "engine_center_z": 33.5,
        "detail_count": 0,
    }
    expected_baseline = {
        "source_path": "crates/game/src/model_catalog/data.rs",
        "source_symbol": "m2_geometry(M2Hauler)",
        "length": 28.0,
        "nose_length": 28.0,
        "wing_chord": 9.0,
        "wing_sweep_radians": 0.0,
        "engine_center_z": 12.0,
        "legacy_bounds_min_z": -14.0,
        "legacy_bounds_max_z": 14.5,
    }
    if ctx.job["geometry"] != expected_geometry:
        raise ValueError("Hauler streamlined dimensions differ from the declared job contract")
    if ctx.job["catalog_geometry_baseline"] != expected_baseline:
        raise ValueError("Hauler catalog baseline differs from data.rs/models.rs")
    if ctx.job["style_reference"]["revision"] != "18c7e717c8bccf218556fd0eb0454be7ee34676b":
        raise ValueError("Style reference revision must be explicit and stable")

    hull = ctx.empty("HULL", "assembly")
    workdeck = ctx.empty("WORKDECK", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0.0, 0.0, -18.5))
    sensor = ctx.empty("SENSOR_MAST", "assembly", parent=bridge,
                       location=(0.0, 6.55, 0.55))
    cargo = ctx.empty("CARGO_SYSTEM", "assembly")
    forward_doors = {
        side: ctx.empty(f"CARGO_DOOR_FORWARD_{'R' if side > 0 else 'L'}", "assembly",
                        location=(side * 4.90, 0.0, -13.50))
        for side in (-1, 1)
    }
    rear_door = ctx.empty("CARGO_DOOR_REAR", "assembly", location=(0, 0, 35.65))
    tail = ctx.empty("TAIL", "assembly")
    fin_assemblies = {
        side: ctx.empty(f"TAIL_{'R' if side > 0 else 'L'}", "assembly",
                        location=(side * 2.80, 0.0, 0.0))
        for side in (-1, 1)
    }
    engines = {
        side: ctx.empty(f"ENGINE_{'R' if side > 0 else 'L'}", "assembly",
                        location=(side * 4.0, 0.0, ctx.job["geometry"]["engine_center_z"]))
        for side in (-1, 1)
    }
    container_assemblies = {
        (side, index): ctx.empty(
            f"CARGO_CONTAINER_{'R' if side > 0 else 'L'}_{index}",
            "assembly", parent=cargo, location=(side * 8.55, 0.0, z),
        )
        for side in (-1, 1)
        for index, z in enumerate((-1.50, 4.50, 10.50, 16.50))
    }

    definitions = load_hardpoints(
        ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"]
    )
    if len(definitions) != 1:
        raise ValueError("HAULER_HARDPOINTS must contain exactly one definition")
    definition = definitions[0]
    frame = ctx.add_hardpoint(definition)
    entry = ctx.hardpoints[-1]
    catalog_kind = "Turret" if definition["rotation_speed"] > 0.0 else "Fixed"
    socket_kind = "recessed_dorsal_slew_bay_with_flush_frame_and_internal_latches"
    frame["catalog_kind"] = catalog_kind
    frame["alternative_kinds_json"] = "[]"
    frame["accepted_module_types_symbol"] = "DEFENSE_TYPES"
    frame["accepted_sizes_symbol"] = "MEDIUM_LARGE"
    frame["accepted_weapon_ids_symbol"] = "TURRET_WEAPON_IDS"
    frame["mechanical_socket"] = socket_kind
    frame["hull_integration"] = "local_fairing_and_recess_around_unmodified_simulation_frame"
    entry.update({
        "catalog_kind": catalog_kind,
        "alternative_kinds": [],
        "accepted_module_types_symbol": "DEFENSE_TYPES",
        "accepted_sizes_symbol": "MEDIUM_LARGE",
        "accepted_weapon_ids_symbol": "TURRET_WEAPON_IDS",
        "mechanical_socket": socket_kind,
        "hull_integration": "local_fairing_and_recess_around_unmodified_simulation_frame",
        "mechanical_switch_limit": "capture_latches_only_no_fixed_turret_alternative_in_m2_catalog",
    })
    _debug_hardpoint(ctx, frame, entry)

    for lod in LODS:
        bevel = {"LOD0": 0.07, "LOD1": 0.025, "LOD2": 0.0}[lod]
        _main_hull(ctx, lod, hull, bevel)
        _workdeck_and_bridge(ctx, lod, workdeck, bridge, sensor, bevel)
        _loading_doors(ctx, lod, forward_doors, rear_door, bevel)
        _cargo_system(ctx, lod, cargo, container_assemblies,
                      ctx.job["geometry"]["wing_chord"], bevel)
        for side in (-1, 1):
            _engine(ctx, lod, engines[side], side, bevel)
        _tail(ctx, lod, tail, fin_assemblies,
              ctx.job["geometry"]["wing_sweep_radians"], bevel)
        _defense_socket(ctx, lod, frame, definition, bevel)

    # Thirteen coarse hulls; the bay opening may be bridged only in collision.
    _collision_box(ctx, "MainHull", (0, 0, 3.0), (10.4, 10.8, 65.8))
    _collision_box(ctx, "Bridge", (0, 4.90, -18.5), (5.0, 6.4, 6.0))
    for side, side_name in ((-1, "L"), (1, "R")):
        _collision_box(ctx, f"ForwardDoor_{side_name}", (side * 5.0, 0, -13.5),
                       (0.8, 3.8, 4.6))
    _collision_box(ctx, "RearDoor", (0, 0, 35.85), (3.2, 3.4, 0.5))
    _collision_box(ctx, "DefenseBay", (0, 4.35, 9.0), (8.4, 2.0, 14.8))
    _collision_box(ctx, "Tail", (0, 2.60, 31.0), (2.8, 5.6, 9.4))
    for side, side_name in ((-1, "L"), (1, "R")):
        _collision_box(ctx, f"Stabilizer_{side_name}", (side * 5.20, -2.20, 31.0),
                       (6.4, 0.9, 9.0))
        _collision_box(ctx, f"CargoRack_{side_name}", (side * 9.0, 0, 7.5),
                       (8.2, 5.8, 24.4))
        _collision_cylinder(ctx, f"Engine_{side_name}",
                            (side * 4.0, 0, ctx.job["geometry"]["engine_center_z"]),
                            2.05, 5.40, "Z", 8)

    ctx.design_features.extend([
        "GEOMETRIEABWEICHUNG: data.rs-Länge/Nasenlänge 28.0, dieses Asset 48.0; Delta +20.0 World-Einheiten (+71.4286 %). Legacy-models.rs-Z-Bounds -14.0..14.5 werden durch die neue Zielspanne -24.0..24.0 ersetzt; der Rust-Hardpoint bleibt unverändert.",
        "Weitere dokumentierte Formabweichungen: Flügeltiefe 9.0 -> 18.0, Sweep 0.0 -> 0.32 rad, Triebwerksmitte Z 12.0 -> 21.5; Anzahl 2, Radius 1.5 und Länge 5.0 bleiben unverändert.",
        "Langer facettierter Keil-/Pfeilbug und stromlinienförmig zulaufender Heckrumpf statt Rechteckklotz; nach hinten gezogene Stabilisatoren und vertikale Heckfinnen.",
        "Erhöhte vordere BRIDGE mit Viewport, Sensorik und Zugang sowie ein der Bugkontur folgendes Arbeitsdeck.",
        "Sechs strömungsgeglättete Containerkapseln in zwei 18.0 Einheiten langen Racks mit Segmentbändern, Außenklappen und Ladungssicherungen.",
        "Vordere seitliche Ladeklappen und eine kompakte Heckklappe mit Scharnieren, Riegeln und funktionalen Warnmarken.",
        "Zwei geschützte Hecktriebwerke in den unveränderten M2-Abmessungen.",
        "Defense-Aufnahme als vertiefte Dorsalbucht um exakt (0,9,9): Das lange Fairing folgt der Rumpfverjüngung; FlushFrame-Oberkante lokal Y -0.02, UpperRace-Oberkante Y -0.51; der Kranz liegt damit 0.49 unter dem FlushFrame und 0.51 unter der Fairing-Oberseite. Editierbare Hüllenpaneele, Innenverkleidung, Führungsschienen/Klemmbacken und Energie-/Datenanschluss; kein Außenring und kein Sockelanbau.",
        "Keine montierte Waffe, kein Barrel, kein Muzzle, kein Mount und kein Pivot am Schiffsbasismodell; Debug-Geometrie bleibt separat.",
        "Stilreferenz ausschließlich als Formidee: /home/gerd/space-adventure/docs/ships/mule.png und swift.png, mule()/swift() in tools/blender/ship_models.py sowie tools/blender/README.md, Quellstand 18c7e717c8bccf218556fd0eb0454be7ee34676b; hauler.png nur Negativbeispiel, keine Binärgeometrie oder Spielwerte übernommen.",
    ])


BUILDERS = {
    "hauler_ship": build_hauler,
}
