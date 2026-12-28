"""Deterministic Cycles-CPU previews with separate geometry-based collision wires."""
from __future__ import annotations

import math
from pathlib import Path
from typing import Iterable, Sequence

import bpy
from mathutils import Matrix, Vector

import components
from capsule_states import collision_objects as state_collision_objects
from capsule_states import saved_state_collections, visible_objects as state_visible_objects
from job_schema import load_expectations
from pipeline import relative_path
from png_utils import normalize_png

PIXEL_FONT = {
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
    "F": ["11111", "10000", "10000", "11110", "10000", "10000", "10000"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "U": ["10001", "10001", "10001", "10001", "10001", "10001", "01110"],
    "S": ["01110", "10001", "10000", "01110", "00001", "10001", "01110"],
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
    "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
    "2": ["01110", "10001", "00001", "00110", "01000", "10000", "11111"],
    "3": ["11110", "00001", "00001", "01110", "00001", "00001", "11110"],
    "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
    "5": ["11111", "10000", "11110", "00001", "00001", "10001", "01110"],
    "6": ["01110", "10000", "11110", "10001", "10001", "10001", "01110"],
    "7": ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
    "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
    "9": ["01110", "10001", "10001", "01111", "00001", "00001", "01110"],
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
    if abs(backward.dot(world_up)) > 0.99:
        # Top (+Y) and bottom (-Y) views keep the bow (-Z) pointing up in frame.
        world_up = Vector((0.0, 0.0, -1.0))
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


ORBIT_AND_CLOSEUP_VIEWS = {
    "front",
    "rear",
    "side_port",
    "rear_three_quarter",
    "top",
    "bottom",
    "close_front_starboard",
    "close_rear_port",
    "close_starboard",
    "close_port",
    "close_top",
}


def _setup_render(
    collection,
    objects,
    view: str,
    output: Path,
    width: int,
    height: int,
    options: dict | None = None,
):
    options = dict(options or {})
    omnidirectional = bool(options.get("omnidirectional_light", view in ORBIT_AND_CLOSEUP_VIEWS))
    zoom = float(options.get("zoom", 1.0))
    if zoom <= 0.0:
        raise ValueError(f"Preview zoom must be positive, got {zoom}")
    target_bias = options.get("target_bias")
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
    try:
        scene.view_settings.view_transform = "AgX"
    except TypeError:
        scene.view_settings.view_transform = "Standard"
    scene.view_settings.exposure = 0.7
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except TypeError:
        pass
    world = bpy.data.worlds.new("PREVIEW__World")
    world.use_nodes = True
    background = world.node_tree.nodes.get("Background")
    background.inputs["Color"].default_value = (0.025, 0.035, 0.050, 1.0)
    background.inputs["Strength"].default_value = 0.55 if omnidirectional else 0.45
    scene.world = world

    minimum, maximum = _world_bounds(objects)
    extent = maximum - minimum
    center = (minimum + maximum) * 0.5
    max_dim = max(extent)
    directions = {
        "three_quarter": Vector((1.25, 0.85, -1.55)),
        "side": Vector((1.0, 0.0, 0.0)),
        "front": Vector((0.0, 0.0, -1.0)),
        "rear": Vector((0.0, 0.0, 1.0)),
        "side_port": Vector((-1.0, 0.0, 0.0)),
        "rear_three_quarter": Vector((-1.25, 0.85, 1.55)),
        "top": Vector((0.0, 1.0, 0.0)),
        "bottom": Vector((0.0, -1.0, 0.0)),
        "close_front_starboard": Vector((1.25, 0.72, -1.45)),
        "close_rear_port": Vector((-1.25, 0.72, 1.45)),
        "close_starboard": Vector((1.0, 0.12, 0.0)),
        "close_port": Vector((-1.0, 0.12, 0.0)),
        "close_top": Vector((0.0, 1.0, 0.0)),
        "debug_collision": Vector((1.10, 0.85, -1.35)),
        "debug_hardpoints": Vector((1.10, 0.75, -1.50)),
        "comparison": Vector((1.10, 0.75, -1.60)),
        "capsule_closeup": Vector((1.25, 0.85, -1.55)),
        "capsule_separated": Vector((1.25, 0.85, -1.55)),
        "debug_collision_separated": Vector((1.10, 0.85, -1.35)),
        "debug_anchors": Vector((1.10, 0.75, -1.50)),
    }
    dir_override = options.get("direction_override")
    direction = (Vector(dir_override) if dir_override is not None else directions[view]).normalized()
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
    if target_bias:
        bx, by, bz = (float(v) for v in target_bias)
        target = target + Vector((extent.x * bx, extent.y * by, extent.z * bz))
    width_projected = max(projected) - min(projected)
    height_projected = max(projected_y) - min(projected_y)
    aspect = width / height
    distance = max_dim * 4.0 + 10.0
    margin = float(options.get("margin", 1.20))
    camera_data = bpy.data.cameras.new("PREVIEW__Camera")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = max(width_projected, height_projected * aspect) * margin * zoom
    camera_data.clip_start = max(0.01, max_dim * 0.001)
    camera_data.clip_end = distance * 10.0 + 1000.0
    camera = bpy.data.objects.new("PREVIEW__Camera", camera_data)
    collection.objects.link(camera)
    camera.location = target + direction * distance
    camera.rotation_euler = rotation.to_euler()
    scene.camera = camera
    scale_squared = (max_dim / 5.0) ** 2
    _add_area(collection, "PREVIEW__Key", target, Vector((1.5, 2.0, -1.0)), max_dim, 460.0 * scale_squared, max_dim * 0.8)
    _add_area(collection, "PREVIEW__Fill", target, Vector((-1.5, 0.8, -0.5)), max_dim, 240.0 * scale_squared, max_dim)
    _add_area(collection, "PREVIEW__Rim", target, Vector((0.5, 1.5, 1.8)), max_dim, 580.0 * scale_squared, max_dim * 0.7)
    if omnidirectional:
        # Balanced studio fill from rear/port/front and ventral underside without blowing out white hulls.
        _add_area(collection, "PREVIEW__FillRearPort", target, Vector((-1.3, 0.7, 1.4)), max_dim, 240.0 * scale_squared, max_dim * 1.0)
        _add_area(collection, "PREVIEW__FillFront", target, Vector((0.2, 0.4, -2.0)), max_dim, 200.0 * scale_squared, max_dim * 0.9)
        _add_area(collection, "PREVIEW__BottomLeft", target, Vector((-0.9, -1.4, 0.8)), max_dim, 240.0 * scale_squared, max_dim * 1.2)
        _add_area(collection, "PREVIEW__BottomRight", target, Vector((0.9, -1.4, -0.8)), max_dim, 240.0 * scale_squared, max_dim * 1.2)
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


def _debug_items(ctx, view: str) -> list[dict]:
    items = []
    if view == "debug_hardpoints":
        for hardpoint in ctx.hardpoints:
            items.append({
                "frame": bpy.data.objects[hardpoint["frame"]],
                "label": hardpoint["debug_label"],
            })
    if view in ("debug_hardpoints", "debug_anchors"):
        for anchor in ctx.anchors:
            label = anchor.get("debug_label")
            if label:
                items.append({"frame": bpy.data.objects[anchor["frame"]], "label": label})
    return items


def _focused(obj, token: str) -> bool:
    current = obj
    while current is not None:
        if token in current.name:
            return True
        current = current.parent
    return False


def render_preview(contexts, output: str, view: str, width=640, height=480, comparison_labels=False, options=None) -> dict:
    """Render built contexts; separated review geometry is never saved/exported."""
    options = dict(options or {})
    default_state = "separated" if view in ("capsule_separated", "debug_collision_separated") else "attached"
    state = options.get("state", default_state)
    if state not in ("attached", "separated"):
        raise ValueError(f"Unsupported preview state {state}")
    collision_view = view in ("debug_collision", "debug_collision_separated")
    ghost_view = view in ("debug_hardpoints", "debug_anchors")
    output_path = Path(output)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    collection = _preview_collection()
    for obj in bpy.context.scene.objects:
        if obj.type == "MESH":
            obj.hide_render = True
    for existing in bpy.data.collections:
        if not existing.name.startswith("PREVIEW__"):
            existing.hide_render = True
            existing.hide_viewport = True

    visible = []
    debug_objects = []
    collision_objects = []
    for ctx in contexts:
        lod_collection = ctx.lod_collections["LOD0"]
        lod_collection.hide_viewport = False
        lod_collection.hide_render = collision_view
        ctx.frames.hide_viewport = False
        ctx.frames.hide_render = False
        states = saved_state_collections(ctx.asset_id, ctx.prefix)
        state_collection = states.get((state, "LOD0"))
        if state_collection is not None:
            state_collection.hide_viewport = False
            state_collection.hide_render = collision_view
        visible.extend(state_visible_objects(lod_collection, state_collection, state))
        if collision_view:
            ctx.collision_collection.hide_viewport = False
            ctx.collision_collection.hide_render = True
            collision_objects.extend(state_collision_objects(ctx.collision_collection, state))
        elif ghost_view:
            ctx.debug_collection.hide_viewport = False
            ctx.debug_collection.hide_render = False
            debug_objects.extend(ctx.debug_collection.objects)

    if not collision_view:
        for obj in visible + debug_objects:
            obj.hide_set(False)
            obj.hide_render = False
    for obj in collision_objects:
        obj.hide_set(False)
        obj.hide_render = True

    framing_objects = list(visible)
    if collision_view:
        framing_objects += collision_objects
    elif ghost_view:
        framing_objects += debug_objects
    focus = options.get("focus_contains")
    render_options = dict(options)
    if focus:
        framing_objects = [obj for obj in framing_objects if _focused(obj, focus)]
        if not framing_objects:
            raise ValueError(f"Preview focus {focus!r} matched no mesh for {view}")
    if view == "capsule_closeup" and len(contexts) == 1:
        cap_iface = contexts[0].job.get("capsule_interface") or {}
        sep_dir = cap_iface.get("preliminary_separation_direction") or [0.0, 1.0, 0.0]
        pod_count = int(cap_iface.get("pod_count", 1))
        if abs(float(sep_dir[0])) > 0.5:
            # Side-mounted escape pods: focus cleanly on one exposed starboard pod
            # using actual world-space mesh bounds (not object origin, which may be 0,0,0),
            # from a level starboard flank angle so overhanging decks/bridges never occlude it!
            bpy.context.view_layer.update()
            obj_centers = {}
            for o in framing_objects:
                lo, hi = _world_bounds([o])
                obj_centers[o] = (lo + hi) * 0.5
            stbd_objs = [o for o in framing_objects if obj_centers[o].x > 0.01]
            if stbd_objs:
                pod_groups: dict[str, list] = {}
                for o in stbd_objs:
                    # Object names are `LOD0__<asset_id>__CAPSULE[_N]__<part>`; extract the `CAPSULE[_N]` token!
                    parts = o.name.split("__")
                    key = next((p for p in parts if p.startswith("CAPSULE")), o.name)
                    pod_groups.setdefault(key, []).append(o)
                best_key = min(
                    pod_groups,
                    key=lambda k: abs(sum(obj_centers[obj].z for obj in pod_groups[k]) / len(pod_groups[k])),
                )
                framing_objects = pod_groups[best_key]
            render_options.setdefault("direction_override", [1.0, 0.08, 0.0])
            render_options.setdefault("margin", 2.4)
            render_options.setdefault("omnidirectional_light", True)
        elif pod_count >= 2:
            # Multi-pod dorsal bays (e.g. Werft, Kontor, Tiefenjäger): steeper rear-top-starboard angle avoids bridge occlusion.
            render_options.setdefault("direction_override", [1.05, 1.65, 1.10])
            render_options.setdefault("margin", 1.45)
            render_options.setdefault("omnidirectional_light", True)
    if ghost_view:
        debug_item_count = sum(len(_debug_items(ctx, view)) for ctx in contexts)
        if debug_item_count > 7:
            render_options.setdefault("margin", 1.42)
    camera, target, right, up, backward, max_dim = _setup_render(
        collection, framing_objects, view, output_path, width, height, options=render_options
    )

    if collision_view:
        # Deliberately no visible-hull wire: only the coarse collision proof.
        _wire(
            collection,
            "PREVIEW__CollisionEdgesOnly",
            collision_objects,
            bpy.data.materials["NP_PreviewCollisionWire"],
            max_dim * 0.0015,
            use_evaluated=False,
        )
    elif ghost_view:
        all_debug_items = [item for ctx in contexts for item in _debug_items(ctx, view)]
        # Scale pixel font down cleanly on high-hardpoint ships so labels stay crisp and inside frame.
        if len(all_debug_items) > 12:
            pixel = max_dim * 0.0072
        elif len(all_debug_items) > 8:
            pixel = max_dim * 0.0085
        else:
            pixel = max_dim * 0.0105
        half_u = camera.data.ortho_scale * 0.48
        half_v = (camera.data.ortho_scale / (width / height)) * 0.48
        placed = []
        for item in all_debug_items:
            world_pos = item["frame"].matrix_world.translation
            # Project into camera-space and lift labels into the foreground.
            rel = world_pos - target
            u = rel.dot(right)
            v = rel.dot(up)
            label_text = item["label"]
            w_box = (len(label_text) * 6 + 2) * pixel
            h_box = 9.5 * pixel
            placed.append({
                "text": label_text,
                "u0": u, "v0": v,
                "u": u + max_dim * 0.03,
                "v": v + max_dim * 0.07,
                "w": w_box, "h": h_box,
            })
        # Deterministic screen-space relaxation with viewport clamping so labels never overlap or clip off-screen!
        for _ in range(36):
            moved = False
            for i in range(len(placed)):
                for j in range(i + 1, len(placed)):
                    a, b = placed[i], placed[j]
                    du = b["u"] - a["u"]
                    dv = b["v"] - a["v"]
                    min_u = 0.5 * (a["w"] + b["w"]) + pixel * 1.4
                    min_v = 0.5 * (a["h"] + b["h"]) + pixel * 1.6
                    if abs(du) < min_u and abs(dv) < min_v:
                        push_v = (min_v - abs(dv)) * 0.55 + pixel * 0.22
                        sign_v = 1.0 if (dv > 0 or (dv == 0 and j > i)) else -1.0
                        a["v"] -= sign_v * push_v
                        b["v"] += sign_v * push_v
                        push_u = (min_u - abs(du)) * 0.28
                        sign_u = 1.0 if (du > 0 or (du == 0 and j > i)) else -1.0
                        a["u"] -= sign_u * push_u
                        b["u"] += sign_u * push_u
                        moved = True
            for item in placed:
                max_u = max(0.01, half_u - item["w"] * 0.55)
                max_v = max(0.01, half_v - item["h"] * 0.55)
                item["u"] = max(-max_u, min(max_u, item["u"]))
                item["v"] = max(-max_v, min(max_v, item["v"]))
            if not moved:
                break
        fg_offset = backward * (max_dim * 1.25)
        label_mat = bpy.data.materials["NP_PreviewLabel"]
        for item in placed:
            anchor = target + right * item["u"] + up * item["v"] + fg_offset
            origin = target + right * item["u0"] + up * item["v0"] + fg_offset
            _pixel_label(collection, item["text"], anchor, right, up, backward, pixel, label_mat)
            curve = bpy.data.curves.new(f"PREVIEW__Leader_{item['text']}", "CURVE")
            curve.dimensions = "3D"
            curve.bevel_depth = pixel * 0.18
            curve.bevel_resolution = 0
            curve.fill_mode = "FULL"
            spline = curve.splines.new("POLY")
            spline.points.add(1)
            spline.points[0].co = (*origin, 1.0)
            spline.points[1].co = (*(anchor - up * (item["h"] * 0.45)), 1.0)
            curve.materials.append(label_mat)
            leader_obj = bpy.data.objects.new(f"PREVIEW__Leader_{item['text']}", curve)
            collection.objects.link(leader_obj)
    if comparison_labels:
        for ctx, label in zip(contexts, ("S", "M", "L")):
            anchor = ctx.root.matrix_world.translation - up * (max_dim * 0.15) + backward * 0.10
            _pixel_label(collection, label, anchor, right, up, backward, max_dim * 0.012, bpy.data.materials["NP_PreviewLabel"])

    ghost_overrides = []
    if ghost_view:
        ghost_overrides = _ghost_override(visible, bpy.data.materials["NP_PreviewGhostHull"])
    try:
        bpy.context.view_layer.update()
        bpy.ops.render.render(write_still=True)
    finally:
        _restore_materials(ghost_overrides)
    if not output_path.is_file():
        raise RuntimeError(f"Preview render failed: {output_path}")
    normalized = normalize_png(output_path)
    zoom = float(options.get("zoom", 1.0))
    result = {
        "path": relative_path(output_path),
        "view": view,
        "sha256": normalized["sha256"],
        "bytes": normalized["bytes"],
        "width": width,
        "height": height,
        "framing": "near" if (focus or zoom < 0.85) else "far",
        "collision_display": "collision_only_edge_wire" if collision_view else "not_included",
        "visible_hull_display": "runtime_materials",
        "review_state": state,
        "visible_state_geometry": "runtime_attached_lod0" if state == "attached" else "review_only_separated_collection_not_exported",
        "source": [relative_path(ctx.job["_source_path"]) for ctx in contexts],
    }
    if focus:
        result["focus_contains"] = focus
    if abs(zoom - 1.0) > 1e-6:
        result["zoom"] = zoom
    if options.get("target_bias"):
        result["target_bias"] = [float(v) for v in options["target_bias"]]
    if collision_view:
        result.update({
            "visible_hull_display": "omitted",
            "wire_source": "coarse_collision_base_mesh_edges_only_no_triangulation_diagonals",
            "hardpoint_labels": "separate_debug_hardpoints_preview",
        })
    elif ghost_view:
        expectations = [load_expectations(ctx.job) for ctx in contexts]
        config_key = "debug_hardpoints" if view == "debug_hardpoints" else "debug_anchors"
        directions = {item[config_key]["direction"] for item in expectations}
        if len(directions) != 1:
            raise ValueError("debug contexts must share one job-declared direction label")
        result.update({
            "visible_hull_display": "single_material_ghost",
            "hardpoint_labels": [label for item in expectations for label in item["debug_hardpoint_labels"]],
            "anchor_labels": [label for item in expectations for label in item["debug_anchor_labels"]],
            "direction_arrows": next(iter(directions)),
        })
    return result


def render_job_previews(ctx) -> list[dict]:
    result = []
    for preview in ctx.job.get("previews", []):
        result.append(render_preview(
            [ctx],
            str(Path(ctx.job["_repo_root"]) / preview["path"]),
            preview["view"],
            width=preview.get("width", 640),
            height=preview.get("height", 480),
            options=preview.get("options", {}),
        ))
    return result
