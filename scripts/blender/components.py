"""Reusable, low-poly and non-destructive Blender component primitives.

All mesh coordinates are authored directly in Navpoint's +Y up / -Z forward /
+X right basis.  Object rotation and scale stay identity: component rotations
are baked into vertex positions, while assembly/hardpoint frames carry the
intentional hierarchical transforms.  Bevel and triangulation modifiers remain
unapplied in the editable source and are evaluated only for export/measurement.
"""
from __future__ import annotations

import math
from typing import Iterable, Sequence

import bpy
import bmesh
from mathutils import Matrix, Vector

PALETTE = {
    "gunmetal": ("NP_Gunmetal", "#4C5660", 0.24, 0.58, 0.0),
    "dark_steel": ("NP_DarkSteel", "#232A31", 0.56, 0.46, 0.0),
    "olive": ("NP_MilitaryOlive", "#525B47", 0.14, 0.72, 0.0),
    "warm_grey": ("NP_WarmGrey", "#A8ABA5", 0.18, 0.60, 0.0),
    "hazard": ("NP_HazardOrange", "#C47224", 0.12, 0.56, 0.0),
    "engine": ("NP_EngineCyan", "#4DAAC7", 0.10, 0.30, 1.15),
    "utility": ("NP_UtilityBlue", "#46688A", 0.22, 0.56, 0.0),
    "sensor": ("NP_SensorGlass", "#1C465C", 0.52, 0.16, 0.14),
    # Muted industrial/military family paints per design.md §2.2 (role colors as restrained panels/stripes).
    "sand": ("NP_UtilitySand", "#7D7768", 0.14, 0.74, 0.0),
    "rust": ("NP_RustBrown", "#665143", 0.20, 0.78, 0.0),
    "signal": ("NP_SignalYellow", "#A68D45", 0.12, 0.62, 0.0),
    "steel": ("NP_BattleSteel", "#656F78", 0.30, 0.54, 0.0),
    "red": ("NP_HostileRed", "#8C3B34", 0.14, 0.62, 0.0),
    "pearl": ("NP_PearlWhite", "#9CA2A8", 0.24, 0.48, 0.0),
    "violet": ("NP_DeepViolet", "#494D63", 0.28, 0.52, 0.0),
    "emerald": ("NP_EmeraldGlow", "#3C7A72", 0.12, 0.38, 0.65),
}


def _linear(channel: float) -> float:
    return channel / 12.92 if channel <= 0.04045 else ((channel + 0.055) / 1.055) ** 2.4


def rgba(hex_color: str) -> tuple[float, float, float, float]:
    value = hex_color.lstrip("#")
    return tuple(_linear(int(value[i : i + 2], 16) / 255.0) for i in (0, 2, 4)) + (1.0,)


def material(name: str, hex_color: str, metallic: float, roughness: float, emission: float = 0.0):
    existing = bpy.data.materials.get(name)
    if existing:
        return existing
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    color = rgba(hex_color)
    mat.diffuse_color = color
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = color
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emission:
        bsdf.inputs["Emission Color"].default_value = color
        bsdf.inputs["Emission Strength"].default_value = emission
    mat["navpoint_palette_hex"] = hex_color
    mat["navpoint_material_role"] = name
    return mat


def shared_materials() -> dict[str, bpy.types.Material]:
    result = {
        key: material(*values)
        for key, values in PALETTE.items()
    }
    # Debug/wire materials are never assigned to runtime visible hull meshes.
    result["debug_fixed"] = material("NP_DebugFixed", "#FF9F1C", 0.0, 0.4, 0.8)
    result["debug_turret"] = material("NP_DebugTurret", "#40FF90", 0.0, 0.4, 0.8)
    result["wire_hull"] = material("NP_PreviewHullWire", "#7FC8D8", 0.0, 0.5, 1.0)
    result["ghost_hull"] = material("NP_PreviewGhostHull", "#31414A", 0.0, 0.85, 0.0)
    result["wire_collision"] = material("NP_PreviewCollisionWire", "#FF7A1A", 0.0, 0.5, 2.0)
    result["label"] = material("NP_PreviewLabel", "#E8F2F2", 0.0, 0.5, 1.5)
    return result


def axis_rotation(axis: str | Sequence[float]) -> Matrix:
    if isinstance(axis, str):
        rotations = {
            "Z": Matrix.Identity(4),
            "-Z": Matrix.Rotation(math.pi, 4, "Y"),
            "Y": Matrix.Rotation(-math.pi / 2.0, 4, "X"),
            "-Y": Matrix.Rotation(math.pi / 2.0, 4, "X"),
            "X": Matrix.Rotation(math.pi / 2.0, 4, "Y"),
            "-X": Matrix.Rotation(-math.pi / 2.0, 4, "Y"),
        }
        if axis not in rotations:
            raise ValueError(f"Unknown axis {axis}")
        return rotations[axis]
    direction = Vector(axis).normalized()
    return Vector((0.0, 0.0, 1.0)).rotation_difference(direction).to_matrix().to_4x4()


def tag_object(obj, asset_id: str, role: str, lod: str | None = None, **properties):
    obj["asset_id"] = asset_id
    obj["navpoint_role"] = role
    if lod:
        obj["lod"] = lod
    for key, value in properties.items():
        obj[key] = value
    return obj


def _object_from_bmesh(
    name: str,
    bm: bmesh.types.BMesh,
    collection,
    parent,
    mat,
    asset_id: str,
    role: str,
    lod: str | None,
    bevel: float,
    properties: dict,
):
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.normal_update()
    mesh = bpy.data.meshes.new(f"{name}__Mesh")
    bm.to_mesh(mesh)
    bm.free()
    mesh.validate(verbose=False)
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    obj.parent = parent
    obj.matrix_parent_inverse = Matrix.Identity(4)
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    if mat:
        mesh.materials.append(mat)
    for polygon in mesh.polygons:
        polygon.use_smooth = False
    if bevel > 0.0:
        modifier = obj.modifiers.new("EDIT_Bevel", "BEVEL")
        modifier.width = bevel
        modifier.segments = 1
        modifier.limit_method = "ANGLE"
        modifier.angle_limit = math.radians(25.0)
        modifier.use_clamp_overlap=True
    triangulate = obj.modifiers.new("EXPORT_Triangulate", "TRIANGULATE")
    triangulate.quad_method = "FIXED"
    triangulate.ngon_method = "BEAUTY"
    tag_object(obj, asset_id, role, lod, **properties)
    obj["source_editability"] = "separate_part_unapplied_modifiers"
    return obj


def _transform(bm, center, rotation: Matrix | None, scale: Sequence[float] | None = None):
    transform = rotation.copy() if rotation else Matrix.Identity(4)
    if scale:
        transform = transform @ Matrix.Diagonal((*scale, 1.0))
    transform = Matrix.Translation(Vector(center)) @ transform
    bmesh.ops.transform(bm, matrix=transform, verts=list(bm.verts))


def box(
    name: str, center: Sequence[float], size: Sequence[float], mat, collection, parent,
    asset_id: str, lod: str, role: str = "visible", bevel: float = 0.0,
    rotation: Matrix | None = None, **properties,
):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    _transform(bm, center, rotation, size)
    return _object_from_bmesh(name, bm, collection, parent, mat, asset_id, role, lod, bevel, properties)


def cylinder(
    name: str, center: Sequence[float], radius: float, depth: float, mat, collection,
    parent, asset_id: str, lod: str, axis: str | Sequence[float] = "Z",
    segments: int = 8, radius_top: float | None = None, role: str = "visible",
    bevel: float = 0.0, **properties,
):
    if segments < 3 or radius <= 0.0 or depth <= 0.0:
        raise ValueError(f"Invalid cylinder {name}")
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=segments,
        radius1=radius,
        radius2=radius if radius_top is None else radius_top,
        depth=depth,
    )
    _transform(bm, center, axis_rotation(axis))
    return _object_from_bmesh(name, bm, collection, parent, mat, asset_id, role, lod, bevel, properties)


def cylinder_between(
    name: str, start: Sequence[float], end: Sequence[float], radius: float, mat,
    collection, parent, asset_id: str, lod: str, segments: int = 8,
    role: str = "visible", **properties,
):
    first, second = Vector(start), Vector(end)
    delta = second - first
    if delta.length <= 0.0:
        raise ValueError(f"Zero-length cylinder {name}")
    return cylinder(
        name, (first + second) * 0.5, radius, delta.length, mat, collection, parent,
        asset_id, lod, axis=delta.normalized(), segments=segments, role=role, **properties,
    )


def ring(
    name: str, center: Sequence[float], outer_radius: float, inner_radius: float,
    depth: float, mat, collection, parent, asset_id: str, lod: str,
    axis: str | Sequence[float] = "Z", segments: int = 12, role: str = "visible",
    bevel: float = 0.0, **properties,
):
    if not 0.0 < inner_radius < outer_radius or depth <= 0.0 or segments < 3:
        raise ValueError(f"Invalid ring {name}")
    bm = bmesh.new()
    loops = []
    for radius, z in (
        (outer_radius, -depth / 2.0),
        (outer_radius, depth / 2.0),
        (inner_radius, -depth / 2.0),
        (inner_radius, depth / 2.0),
    ):
        loop = []
        for index in range(segments):
            angle = 2.0 * math.pi * index / segments
            loop.append(bm.verts.new((radius * math.cos(angle), radius * math.sin(angle), z)))
        loops.append(loop)
    outer_bottom, outer_top, inner_bottom, inner_top = loops
    for index in range(segments):
        nxt = (index + 1) % segments
        bm.faces.new((outer_bottom[index], outer_bottom[nxt], outer_top[nxt], outer_top[index]))
        bm.faces.new((inner_bottom[nxt], inner_bottom[index], inner_top[index], inner_top[nxt]))
        bm.faces.new((outer_bottom[nxt], outer_bottom[index], inner_bottom[index], inner_bottom[nxt]))
        bm.faces.new((outer_top[index], outer_top[nxt], inner_top[nxt], inner_top[index]))
    _transform(bm, center, axis_rotation(axis))
    return _object_from_bmesh(name, bm, collection, parent, mat, asset_id, role, lod, bevel, properties)


def loft_z(
    name: str, sections: Iterable[dict], mat, collection, parent, asset_id: str,
    lod: str, role: str = "visible", bevel: float = 0.0, **properties,
):
    """Loft chamfered rectangles along Z; sections contain z/hx/hy/cy/chamfer."""
    bm = bmesh.new()
    loops = []
    for section in sections:
        hx, hy = float(section["hx"]), float(section["hy"])
        cx = float(section.get("cx", 0.0))
        cy = float(section.get("cy", 0.0))
        chamfer = min(float(section.get("chamfer", 0.0)), hx * 0.45, hy * 0.45)
        z = float(section["z"])
        points = [
            (cx - hx + chamfer, cy - hy), (cx + hx - chamfer, cy - hy),
            (cx + hx, cy - hy + chamfer), (cx + hx, cy + hy - chamfer),
            (cx + hx - chamfer, cy + hy), (cx - hx + chamfer, cy + hy),
            (cx - hx, cy + hy - chamfer), (cx - hx, cy - hy + chamfer),
        ]
        loops.append([bm.verts.new((x, y, z)) for x, y in points])
    bm.faces.new(tuple(reversed(loops[0])))
    for first, second in zip(loops, loops[1:]):
        for index in range(8):
            nxt = (index + 1) % 8
            bm.faces.new((first[index], first[nxt], second[nxt], second[index]))
    bm.faces.new(tuple(loops[-1]))
    return _object_from_bmesh(name, bm, collection, parent, mat, asset_id, role, lod, bevel, properties)


def prism_xz(
    name: str, points: Iterable[Sequence[float]], y_center: float, thickness: float,
    mat, collection, parent, asset_id: str, lod: str, role: str = "visible",
    bevel: float = 0.0, **properties,
):
    """Extrude an X/Z planform along Y, useful for wings and armored fins."""
    points = list(points)
    bm = bmesh.new()
    lower = [bm.verts.new((x, y_center - thickness / 2.0, z)) for x, z in points]
    upper = [bm.verts.new((x, y_center + thickness / 2.0, z)) for x, z in points]
    bm.faces.new(tuple(reversed(lower)))
    bm.faces.new(tuple(upper))
    for index in range(len(points)):
        nxt = (index + 1) % len(points)
        bm.faces.new((lower[index], lower[nxt], upper[nxt], upper[index]))
    return _object_from_bmesh(name, bm, collection, parent, mat, asset_id, role, lod, bevel, properties)


def canonical_mesh_order(vertices, faces):
    """Return deterministic vertex/face order without changing cyclic orientation."""
    vertices = [tuple(vertex) for vertex in vertices]
    order = sorted(range(len(vertices)), key=lambda index: vertices[index])
    remap = {old: new for new, old in enumerate(order)}
    ordered_vertices = [vertices[index] for index in order]
    oriented_faces = []
    for face in faces:
        positions = [vertices[index] for index in face]
        start = min(range(len(face)), key=lambda offset: positions[offset])
        cyclic = tuple(remap[face[(start + offset) % len(face)]] for offset in range(len(face)))
        oriented_faces.append((tuple(sorted(positions)), cyclic))
    oriented_faces.sort(key=lambda item: item[0])
    return ordered_vertices, [face for _positions, face in oriented_faces]


def ellipsoid(
    name: str, center: Sequence[float], scale: Sequence[float], mat, collection,
    parent, asset_id: str, lod: str, segments: int = 8, rings: int = 4,
    role: str = "visible", **properties,
):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segments, v_segments=rings, radius=1.0)
    bm.verts.ensure_lookup_table()
    vertex_indices = {vertex: index for index, vertex in enumerate(bm.verts)}
    vertices, faces = canonical_mesh_order(
        [tuple(vertex.co) for vertex in bm.verts],
        [tuple(vertex_indices[vertex] for vertex in face.verts) for face in bm.faces],
    )
    bm.clear()
    ordered = [bm.verts.new(vertex) for vertex in vertices]
    for face in faces:
        bm.faces.new([ordered[index] for index in face])
    _transform(bm, center, None, scale)
    return _object_from_bmesh(name, bm, collection, parent, mat, asset_id, role, lod, 0.0, properties)


def empty(name: str, collection, parent, asset_id: str, role: str, location=(0, 0, 0), **properties):
    obj = bpy.data.objects.new(name, None)
    collection.objects.link(obj)
    obj.empty_display_type = "PLAIN_AXES"
    obj.empty_display_size = 0.35
    obj.parent = parent
    obj.matrix_parent_inverse = Matrix.Identity(4)
    obj.location = location
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    tag_object(obj, asset_id, role, **properties)
    return obj


def evaluated_mesh(obj):
    """Return a temporary evaluated mesh; caller must call evaluated_to_mesh_clear."""
    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = obj.evaluated_get(depsgraph)
    return evaluated, evaluated.to_mesh()


def evaluated_to_mesh_clear(obj, evaluated, mesh):
    evaluated.to_mesh_clear()
