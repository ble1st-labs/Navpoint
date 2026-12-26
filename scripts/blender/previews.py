"""Deterministic Cycles-CPU previews with separate geometry-based collision wires."""
from __future__ import annotations

import math
from pathlib import Path
from typing import Iterable, Sequence

import bpy
from mathutils import Matrix, Vector

import components
from job_schema import load_expectations
from pipeline import relative_path
from png_utils import normalize_png

PIXEL_FONT = {
    "F": ["11111", "10000", "10000", "11110", "10000", "10000", "10000"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "S": ["01110", "10001", "10000", "01110", "00001", "10001", "01110"],
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
    "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
}


def _clear_preview_collection():
    for collection in list(bpy.data.collections):
        if collection.name.startswith("PREVIEW__"):
            for obj in list(collection.objects):
                bpy.data.objects.remove(obj, do_unlink=True)
            bpy.data.collections.remove(collection)


def _preview_collection():
    _clear_preview_collection()
    collection = bpy.data.collections.new("PREVIEW__TemporalNotSaved")
    bpy.context.scene.collection.children.link(collection)
    return collection


def _world_bounds(objects: Iterable[bpy.types.Object]):
    bpy.context.view_layer.update()
    minimum = Vector((math.inf, math.inf, math.inf))
    maximum = Vector((-math.inf, -math.inf, -math.inf))
    found = False
    for obj in objects:
        if obj.type != "MESH":
            continue
        evaluated, mesh = components.evaluated_mesh(obj)
        try:
            for vertex in mesh.vertices:
                point = obj.matrix_world @ vertex.co
                found = True
                for axis in range(3):
                    minimum[axis] = min(minimum[axis], point[axis])
                    maximum[axis] = max(maximum[axis], point[axis])
        finally:
            components.evaluated_to_mesh_clear(obj, evaluated, mesh)
    if not found:
        raise ValueError("Preview has no mesh bounds")
    return minimum, maximum


def _camera_basis(direction: Vector):
    backward = direction.normalized()
    world_up = Vector((0.0, 1.0, 0.0))
    right = world_up.cross(backward).normalized()
    up = backward.cross(right).normalized()
    rotation = Matrix((right, up, backward)).transposed()
    return right, up, backward, rotation


def _point_at(obj, target: Vector, direction: Vector):
    _, _, _, rotation = _camera_basis(direction)
    obj.rotation_euler = rotation.to_euler()


def _add_area(collection, name, target, direction, max_dim, power, size):
    data = bpy.data.lights.new(name, "AREA")
    data.energy = power
    data.shape = "DISK"
    data.size = size
    obj = bpy.data.objects.new(name, data)
    collection.objects.link(obj)
    obj.location = target + direction.normalized() * (max_dim * 2.0)
    _point_at(obj, target, direction)
    return obj


def _wire(collection, name, objects, mat, radius, use_evaluated=True):
    curve = bpy.data.curves.new(name, "CURVE")
    curve.dimensions = "3D"
    curve.resolution_u = 1
    curve.bevel_depth = radius
    curve.bevel_resolution = 0
    curve.fill_mode = "FULL"
    for obj in objects:
        if obj.type != "MESH":
            continue
        # Collision proofs show the coarse authoring cage, not triangulation
        # diagonals introduced by the non-destructive export modifier.
        evaluated, mesh = components.evaluated_mesh(obj) if use_evaluated else (None, obj.data)
        try:
            transform = obj.matrix_world
            for edge in mesh.edges:
                first = transform @ mesh.vertices[edge.vertices[0]].co
                second = transform @ mesh.vertices[edge.vertices[1]].co
                spline = curve.splines.new("POLY")
                spline.points.add(1)
                spline.points[0].co = (*first, 1.0)
                spline.points[1].co = (*second, 1.0)
        finally:
            if use_evaluated:
                components.evaluated_to_mesh_clear(obj, evaluated, mesh)
    obj = bpy.data.objects.new(name, curve)
    collection.objects.link(obj)
    curve.materials.append(mat)
    return obj


def _pixel_label(collection, text, anchor, right, up, backward, pixel, mat):
    vertices = []
    faces = []
    for char_index, char in enumerate(text):
        pattern = PIXEL_FONT[char]
        for row, line in enumerate(pattern):
            for column, bit in enumerate(line):
                if bit != "1":
                    continue
                x = (char_index * 6 + column - (len(text) * 6 - 1) / 2.0) * pixel
                y = (3 - row) * pixel
                center = anchor + right * x + up * y + backward * 0.03
                dx = right * (pixel * 0.40)
                dy = up * (pixel * 0.40)
                start = len(vertices)
                vertices.extend((center - dx - dy, center + dx - dy, center + dx + dy, center - dx + dy))
                faces.append((start, start + 1, start + 2, start + 3))
    mesh = bpy.data.meshes.new(f"PREVIEW__Label_{text}")
    mesh.from_pydata(vertices, [], faces)
    mesh.materials.append(mat)
    obj = bpy.data.objects.new(f"PREVIEW__Label_{text}", mesh)
    collection.objects.link(obj)
    return obj


def _setup_render(collection, objects, view: str, output: Path, width: int, height: int):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 24
    scene.cycles.use_adaptive_sampling = False
    scene.cycles.use_denoising = bool(getattr(bpy.app.build_options, "openimagedenoise", False))
    scene.cycles.seed = 0
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 1
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.image_settings.compression = 45
    scene.render.film_transparent = False
    scene.render.filepath = str(output)
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.exposure = 0.7
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except TypeError:
        pass
    world = bpy.data.worlds.new("PREVIEW__World")
    world.use_nodes = True
    background = world.node_tree.nodes.get("Background")
    background.inputs["Color"].default_value = (0.025, 0.035, 0.050, 1.0)
    background.inputs["Strength"].default_value = 0.45
    scene.world = world

    minimum, maximum = _world_bounds(objects)
    center = (minimum + maximum) * 0.5
    max_dim = max(maximum - minimum)
    directions = {
        "three_quarter": Vector((1.25, 0.85, -1.55)),
        "side": Vector((1.0, 0.0, 0.0)),
        "debug_collision": Vector((1.10, 0.85, -1.35)),
        "debug_hardpoints": Vector((1.10, 0.75, -1.50)),
        "comparison": Vector((1.10, 0.75, -1.60)),
    }
    direction = directions[view].normalized()
    right, up, backward, rotation = _camera_basis(direction)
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
    aspect = width / height
    distance = max_dim * 4.0 + 10.0
    camera_data = bpy.data.cameras.new("PREVIEW__Camera")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = max(width_projected, height_projected * aspect) * 1.20
    camera_data.clip_start = max(0.01, max_dim * 0.001)
    camera_data.clip_end = distance * 10.0 + 1000.0
    camera = bpy.data.objects.new("PREVIEW__Camera", camera_data)
    collection.objects.link(camera)
    camera.location = target + direction * distance
    camera.rotation_euler = rotation.to_euler()
    scene.camera = camera
    scale_squared = (max_dim / 5.0) ** 2
    _add_area(collection, "PREVIEW__Key", target, Vector((1.5, 2.0, -1.0)), max_dim, 500.0 * scale_squared, max_dim * 0.8)
    _add_area(collection, "PREVIEW__Fill", target, Vector((-1.5, 0.8, -0.5)), max_dim, 260.0 * scale_squared, max_dim)
    _add_area(collection, "PREVIEW__Rim", target, Vector((0.5, 1.5, 1.8)), max_dim, 650.0 * scale_squared, max_dim * 0.7)
    return camera, target, right, up, backward, max_dim


def _ghost_override(objects, material):
    overrides = []
    for obj in objects:
        if obj.type != "MESH":
            continue
        for slot in obj.material_slots:
            overrides.append((slot, slot.link, slot.material))
            slot.link = "OBJECT"
            slot.material = material
    return overrides


def _restore_materials(overrides):
    for slot, link, material in overrides:
        slot.material = material
        slot.link = link


def render_preview(contexts, output: str, view: str, width=640, height=480, comparison_labels=False) -> dict:
    """Render already-built contexts without saving over their editable sources."""
    output_path = Path(output)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    collection = _preview_collection()
    for obj in bpy.context.scene.objects:
        if obj.type == "MESH":
            obj.hide_render = True
    for existing in bpy.data.collections:
        if not existing.name.startswith("PREVIEW__"):
            existing.hide_render = True

    visible = []
    debug_objects = []
    collision_objects = []
    for ctx in contexts:
        lod_collection = ctx.lod_collections["LOD0"]
        lod_collection.hide_render = view == "debug_collision"
        visible.extend(lod_collection.objects)
        ctx.frames.hide_render = False
        if view == "debug_collision":
            ctx.debug_collection.hide_render = True
            ctx.collision_collection.hide_viewport = False
            ctx.collision_collection.hide_render = True
            collision_objects.extend(ctx.collision_collection.objects)
        elif view == "debug_hardpoints":
            ctx.debug_collection.hide_viewport = False
            ctx.debug_collection.hide_render = False
            ctx.collision_collection.hide_render = True
            debug_objects.extend(ctx.debug_collection.objects)

    if view != "debug_collision":
        for obj in visible + debug_objects:
            obj.hide_render = False
    for obj in collision_objects:
        obj.hide_render = True

    framing_objects = list(visible)
    if view == "debug_collision":
        framing_objects += collision_objects
    elif view == "debug_hardpoints":
        framing_objects += debug_objects
    camera, target, right, up, backward, max_dim = _setup_render(
        collection, framing_objects, view, output_path, width, height
    )

    if view == "debug_collision":
        # Deliberately no visible-hull wire: only the coarse collision proof.
        _wire(
            collection,
            "PREVIEW__CollisionEdgesOnly",
            collision_objects,
            bpy.data.materials["NP_PreviewCollisionWire"],
            max_dim * 0.0015,
            use_evaluated=False,
        )
    elif view == "debug_hardpoints":
        for ctx in contexts:
            for hardpoint in ctx.hardpoints:
                frame = bpy.data.objects[hardpoint["frame"]]
                anchor = frame.matrix_world.translation + up * (max_dim * 0.07) + right * (max_dim * 0.05)
                _pixel_label(collection, hardpoint["debug_label"], anchor, right, up, backward, max_dim * 0.014, bpy.data.materials["NP_PreviewLabel"])
    if comparison_labels:
        for ctx, label in zip(contexts, ("S", "M", "L")):
            anchor = ctx.root.matrix_world.translation - up * (max_dim * 0.15) + backward * 0.10
            _pixel_label(collection, label, anchor, right, up, backward, max_dim * 0.012, bpy.data.materials["NP_PreviewLabel"])

    ghost_overrides = []
    if view == "debug_hardpoints":
        ghost_overrides = _ghost_override(visible, bpy.data.materials["NP_PreviewGhostHull"])
    try:
        bpy.context.view_layer.update()
        bpy.ops.render.render(write_still=True)
    finally:
        _restore_materials(ghost_overrides)
    if not output_path.is_file():
        raise RuntimeError(f"Preview render failed: {output_path}")
    normalized = normalize_png(output_path)
    result = {
        "path": relative_path(output_path),
        "view": view,
        "sha256": normalized["sha256"],
        "bytes": normalized["bytes"],
        "width": width,
        "height": height,
        "collision_display": "collision_only_edge_wire" if view == "debug_collision" else "not_included",
        "visible_hull_display": "runtime_materials",
        "source": [relative_path(ctx.job["_source_path"]) for ctx in contexts],
    }
    if view == "debug_collision":
        result.update({
            "visible_hull_display": "omitted",
            "wire_source": "coarse_collision_base_mesh_edges_only_no_triangulation_diagonals",
            "hardpoint_labels": "separate_debug_hardpoints_preview",
        })
    elif view == "debug_hardpoints":
        expectations = [load_expectations(ctx.job) for ctx in contexts]
        directions = {item["debug_hardpoints"]["direction"] for item in expectations}
        if len(directions) != 1:
            raise ValueError("debug_hardpoints contexts must share one job-declared direction label")
        result.update({
            "visible_hull_display": "single_material_ghost",
            "hardpoint_labels": [label for item in expectations for label in item["debug_hardpoint_labels"]],
            "direction_arrows": next(iter(directions)),
        })
    return result


def render_job_previews(ctx) -> list[dict]:
    result = []
    for preview in ctx.job.get("previews", []):
        result.append(render_preview([ctx], str(Path(ctx.job["_repo_root"]) / preview["path"]), preview["view"]))
    return result
