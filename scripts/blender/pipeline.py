"""Shared scene, export, measurement and manifest plumbing for Navpoint assets."""
from __future__ import annotations

import hashlib
import json
import math
import os
from pathlib import Path
from typing import Any, Iterable, Sequence

import bpy
from mathutils import Matrix, Vector

import components
from job_schema import merge_hardpoint_definition, role_in_family
from simulation import REPO_ROOT

SCHEMA_VERSION = 1
LODS = ("LOD0", "LOD1", "LOD2")


def sha256(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def relative_path(path: str | Path) -> str:
    return Path(path).resolve().relative_to(REPO_ROOT).as_posix()


def write_json(path: str | Path, data: Any):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")


def read_json(path: str | Path) -> Any:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    scene = bpy.context.scene
    scene.name = "NavpointAssetSource"
    scene.unit_settings.system = "NONE"
    scene.unit_settings.scale_length = 1.0
    scene["navpoint_coordinate_system"] = "+Y up, -Z forward, +X right"
    scene["navpoint_units"] = "world_units_no_meter_mapping"
    scene.render.fps = 60


def _quat_xyzw(direction: Sequence[float]) -> list[float]:
    vector = Vector(direction).normalized()
    quat = Vector((0.0, 0.0, -1.0)).rotation_difference(vector)
    return [float(quat.x), float(quat.y), float(quat.z), float(quat.w)]


def _normalized_quaternion_xyzw(values: Sequence[float]) -> list[float]:
    if len(values) != 4:
        raise ValueError("Quaternion XYZW must contain four values")
    norm = math.sqrt(sum(float(value) ** 2 for value in values))
    if not math.isfinite(norm) or norm <= 0.0:
        raise ValueError("Quaternion XYZW must be finite and non-zero")
    return [float(value) / norm for value in values]


class BuildContext:
    def __init__(self, job: dict[str, Any], group: str, job_path: Path, prefix: str = "", root_offset=(0, 0, 0)):
        self.job = job
        self.group = group
        self.job_path = job_path
        self.asset_id = job["asset_id"]
        self.prefix = prefix
        self.materials = components.shared_materials()
        self.common: list[bpy.types.Object] = []
        self.collision_common: list[bpy.types.Object] = []
        self.hardpoints: list[dict[str, Any]] = []
        self.mounts: list[dict[str, Any]] = []
        self.pivots: list[dict[str, Any]] = []
        self.muzzles: list[dict[str, Any]] = []
        self.anchors: list[dict[str, Any]] = []
        self.design_features: list[str] = []
        self.assembly_audit: dict[str, Any] | None = None
        self.capsule_state_audit: dict[str, Any] | None = None
        self.recess_audit: list[dict[str, Any]] = []
        self.root = None
        self.lod_collections: dict[str, bpy.types.Collection] = {}
        self.state_collections: dict[tuple[str, str], bpy.types.Collection] = {}
        self.frames = self.collection(f"FRAMES__{self.asset_id}")
        self.collision_collection = self.collection(f"COLLISION__{self.asset_id}")
        self.debug_collection = self.collection(f"DEBUG__{self.asset_id}")
        self.construction_collection = self.collection(f"CONSTRUCTION__{self.asset_id}")
        for lod in LODS:
            self.lod_collections[lod] = self.collection(f"{lod}__{self.asset_id}")
        self.root = self.empty(
            f"ASSET__{self.asset_id}", "asset_root", location=root_offset,
            category=job["category"], status=job["status"],
            coordinate_system="+Y up, -Z forward, +X right",
            units="navpoint_world_units",
        )
        self.common.append(self.root)
        self.collision_common.append(self.root)

    def name(self, base: str) -> str:
        return f"{self.prefix}{base}"

    def part_name(self, lod: str, base: str) -> str:
        return self.name(f"{lod}__{base}")

    def collection(self, base: str):
        name = self.name(base)
        collection = bpy.data.collections.get(name)
        if collection is None:
            collection = bpy.data.collections.new(name)
            bpy.context.scene.collection.children.link(collection)
        return collection

    def state_collection(self, state: str, lod: str):
        if state not in ("attached", "separated") or lod not in LODS:
            raise ValueError(f"Invalid review state collection {state}/{lod}")
        key = (state, lod)
        if key not in self.state_collections:
            collection = self.collection(f"STATE__{state}__{lod}__{self.asset_id}")
            set_collection_visibility(collection, False)
            self.state_collections[key] = collection
        return self.state_collections[key]

    def empty(
        self, base: str, role: str, parent=None, location=(0, 0, 0), common: bool = True,
        rotation_xyzw: Sequence[float] | None = None, **properties,
    ):
        obj = components.empty(
            self.name(base), self.frames, parent or self.root, self.asset_id, role,
            location=location, **properties,
        )
        if rotation_xyzw is not None:
            quat = _normalized_quaternion_xyzw(rotation_xyzw)
            # Blender stores quaternions as W/X/Y/Z.
            obj.rotation_quaternion = (quat[3], quat[0], quat[1], quat[2])
        if common:
            self.common.append(obj)
            if role in ("mount", "anchor"):
                quat = obj.rotation_quaternion
                entry = dict(properties)
                entry.update({
                    "id": obj.name,
                    "frame": obj.name,
                    "role": role,
                    "parent": obj.parent.name if obj.parent else None,
                    "local_position": [float(value) for value in location],
                    "local_rotation_quaternion_xyzw": [float(quat.x), float(quat.y), float(quat.z), float(quat.w)],
                })
                (self.mounts if role == "mount" else self.anchors).append(entry)
        return obj

    def register_collision_parent(self, obj):
        if obj not in self.collision_common:
            self.collision_common.append(obj)

    def add_mount(self, base: str, parent=None, location=(0, 0, 0), rotation_xyzw=None, **properties):
        return self.empty(
            base, "mount", parent=parent, location=location,
            rotation_xyzw=rotation_xyzw, **properties,
        )

    def add_anchor(self, base: str, parent=None, location=(0, 0, 0), rotation_xyzw=None, **properties):
        return self.empty(
            base, "anchor", parent=parent, location=location,
            rotation_xyzw=rotation_xyzw, **properties,
        )

    def add_hardpoint(
        self, definition: dict[str, Any], debug_label: str | None = None,
        debug_material: str | None = None,
    ):
        merged, expected = merge_hardpoint_definition(self.job, definition)
        name = merged["id"]
        quat = _normalized_quaternion_xyzw(merged["local_rotation_quaternion_xyzw"])
        expected_debug = expected.get("debug", {})
        label = debug_label if debug_label is not None else expected_debug.get("label")
        material = debug_material if debug_material is not None else expected_debug.get("material")
        if expected_debug and (label != expected_debug["label"] or material != expected_debug["material"]):
            raise ValueError(f"{name}: debug label/material differs from the job schema")
        if not expected_debug and (debug_label is not None or debug_material is not None):
            raise ValueError(f"{name}: debug label/material is not declared by the job schema")
        if (label is None) != (material is None):
            raise ValueError(f"{name}: debug label and material must be specified together")
        properties = {
            "hardpoint_id": name,
            "hardpoint_type": merged["hardpoint_type"],
            "transform_source": merged["transform_source"],
            "local_direction": merged["local_direction"],
            "local_rotation_quaternion_xyzw": quat,
        }
        for key in expected["required_extras"]:
            if key not in properties:
                if key not in merged:
                    raise ValueError(f"{name}: required export extra {key} is missing")
                properties[key] = merged[key]
        if label is not None:
            properties["debug_label"] = label
        obj = self.empty(name, "hardpoint", location=merged["local_position"], **properties)
        obj.rotation_quaternion = (quat[3], quat[0], quat[1], quat[2])
        entry = dict(merged)
        entry["frame"] = name
        entry["local_rotation_quaternion_xyzw"] = quat
        entry["physical_socket_required"] = expected["socket"]["required"]
        if label is not None:
            entry["debug_label"] = label
            entry["debug_material"] = material
        self.hardpoints.append(entry)
        return obj

    def add_muzzle(
        self, base_name: str, parent, location: Sequence[float], role: str = "emitter",
        direction: Sequence[float] = (0.0, 0.0, -1.0), rotation_xyzw: Sequence[float] | None = None,
        transform_source: str = "asset_graybox_geometry",
    ):
        name = self.name(base_name)
        local_direction = [float(value) for value in direction]
        if len(local_direction) != 3 or not math.isclose(sum(value * value for value in local_direction), 1.0, abs_tol=1e-6):
            raise ValueError("Muzzle direction must be a finite unit vector")
        quat = _normalized_quaternion_xyzw(rotation_xyzw) if rotation_xyzw is not None else _quat_xyzw(local_direction)
        obj = self.empty(
            base_name,
            "muzzle",
            parent=parent,
            location=location,
            muzzle_id=name,
            local_direction=local_direction,
            muzzle_role=role,
            transform_source=transform_source,
        )
        obj.rotation_quaternion = (quat[3], quat[0], quat[1], quat[2])
        self.muzzles.append({
            "id": name,
            "frame": name,
            "parent": parent.name,
            "local_position": [float(value) for value in location],
            "local_direction": local_direction,
            "local_rotation_quaternion_xyzw": quat,
            "role": role,
            "transform_source": transform_source,
        })
        return obj

    def add_pivot(
        self, base_name: str, role: str, parent, location: Sequence[float], rig: dict[str, Any],
        rotation_xyzw: Sequence[float] | None = None,
    ):
        if not role_in_family(role, "pivots"):
            raise ValueError("Pivot navpoint_role must be 'pivot' or start with 'pivot_'")
        quat = _normalized_quaternion_xyzw(rotation_xyzw if rotation_xyzw is not None else (0.0, 0.0, 0.0, 1.0))
        obj = self.empty(
            base_name,
            role,
            parent=parent,
            location=location,
            pivot_id=self.name(base_name),
            axis=rig["axis"],
            limit_min=float(rig["min"]),
            limit_max=float(rig["max"]),
            rest=float(rig["rest"]),
            limit_source=rig["source"],
            angle_convention=rig["convention"],
        )
        obj.rotation_quaternion = (quat[3], quat[0], quat[1], quat[2])
        self.register_collision_parent(obj)
        entry = {
            **rig,
            "id": self.name(base_name),
            "frame": self.name(base_name),
            "role": role,
            "parent": parent.name,
            "local_position": [float(value) for value in location],
        }
        entry["local_rotation_quaternion_xyzw"] = quat
        self.pivots.append(entry)
        return obj

    def objects_for_export(self, lod: str | None, collision: bool = False) -> list[bpy.types.Object]:
        if collision:
            objects = list(self.collision_common) + list(self.collision_collection.objects)
        else:
            objects = list(self.common) + list(self.lod_collections[lod].objects)
        return list(dict.fromkeys(objects))


def set_collection_visibility(collection, visible: bool):
    collection.hide_viewport = not visible
    collection.hide_render = not visible


def source_visibility(ctx: BuildContext, active_lod: str = "LOD0"):
    for lod, collection in ctx.lod_collections.items():
        set_collection_visibility(collection, lod == active_lod)
    set_collection_visibility(ctx.collision_collection, False)
    set_collection_visibility(ctx.debug_collection, False)
    for collection in ctx.state_collections.values():
        set_collection_visibility(collection, False)
    # Boolean cutters stay evaluable but never render or export as geometry.
    ctx.construction_collection.hide_viewport = False
    ctx.construction_collection.hide_render = True
    set_collection_visibility(ctx.frames, True)
    for obj in bpy.context.scene.objects:
        obj.hide_set(False)
        obj.hide_render = False
    # Explicit roles, rather than material colors, keep debug/collision out of renders.
    for obj in ctx.collision_collection.objects:
        obj.hide_render = True
    for obj in ctx.debug_collection.objects:
        obj.hide_render = True
    for collection in ctx.state_collections.values():
        for obj in collection.objects:
            obj.hide_set(True)
            obj.hide_render = True
    for obj in ctx.construction_collection.objects:
        obj.hide_set(True)
        obj.hide_render = True


def _temporary_all_visible(ctx: BuildContext):
    states = {}
    collections = [ctx.frames, ctx.collision_collection, ctx.debug_collection, *ctx.lod_collections.values()]
    for collection in collections:
        states[collection.name] = (collection.hide_viewport, collection.hide_render)
        set_collection_visibility(collection, True)
    for obj in bpy.context.scene.objects:
        if obj.get("navpoint_role") != "construction":
            obj.hide_set(False)
    bpy.context.view_layer.update()
    return states


def _restore_collection_states(states):
    for name, (hide_viewport, hide_render) in states.items():
        collection = bpy.data.collections[name]
        collection.hide_viewport = hide_viewport
        collection.hide_render = hide_render


def _cleanup_derived(collection, created_meshes):
    for obj in list(collection.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.collections.remove(collection)
    for mesh in created_meshes:
        if mesh.users == 0:
            bpy.data.meshes.remove(mesh)


def _make_derived_visible(ctx: BuildContext, lod: str):
    """Evaluate duplicates and merge only by parent+material; never alter source objects."""
    collection = bpy.data.collections.new(f"DERIVED_EXPORT__{ctx.asset_id}__{lod}")
    bpy.context.scene.collection.children.link(collection)
    created_meshes = []
    groups = {}
    source_count = 0
    try:
        depsgraph = bpy.context.evaluated_depsgraph_get()
        for original in ctx.lod_collections[lod].objects:
            if original.type != "MESH":
                continue
            source_count += 1
            evaluated = original.evaluated_get(depsgraph)
            mesh = bpy.data.meshes.new_from_object(evaluated, depsgraph=depsgraph)
            created_meshes.append(mesh)
            derived = original.copy()
            derived.data = mesh
            for modifier in list(derived.modifiers):
                derived.modifiers.remove(modifier)
            derived.name = f"DERIVE__{original.name}"
            collection.objects.link(derived)
            derived.parent = original.parent
            derived.matrix_parent_inverse = original.matrix_parent_inverse.copy()
            derived.matrix_basis = original.matrix_basis.copy()
            parent = original.parent or ctx.root
            mat_name = original.data.materials[0].name if original.data.materials else "NoMaterial"
            key = (parent.name, mat_name)
            groups.setdefault(key, {"parent": parent, "material": mat_name, "objects": []})["objects"].append(derived)
        for (parent_name, mat_name), group in groups.items():
            for obj in bpy.context.scene.objects:
                obj.select_set(False)
            objects = group["objects"]
            for obj in objects:
                obj.select_set(True)
            active = objects[0]
            bpy.context.view_layer.objects.active = active
            if len(objects) > 1:
                bpy.ops.object.join()
            parent = group["parent"]
            active.name = f"{ctx.prefix}{lod}__{parent_name}__{mat_name}__Draw"
            active["asset_id"] = ctx.asset_id
            active["navpoint_role"] = "visible"
            active["lod"] = lod
            active["parent_assembly"] = parent.name
            active["derived_from_source"] = relative_path(ctx.job["_source_path"])
            active["runtime_derivation"] = "evaluated_duplicate_join_by_parent_and_material"
            active["source_part_count"] = len(objects)
            active["source_editability"] = "runtime_derived_copy_not_editable_source"
            if parent.get("hardpoint_id"):
                active["hardpoint_id"] = parent["hardpoint_id"]
        bpy.context.view_layer.update()
        return collection, created_meshes, list(collection.objects), source_count
    except Exception:
        _cleanup_derived(collection, created_meshes)
        raise


def export_glb(ctx: BuildContext, path: Path, lod: str | None = None, collision: bool = False):
    path.parent.mkdir(parents=True, exist_ok=True)
    states = _temporary_all_visible(ctx)
    derived = None
    try:
        for obj in bpy.context.scene.objects:
            obj.select_set(False)
            obj.hide_render = False
        if collision:
            objects = ctx.objects_for_export(None, collision=True)
            source_count = len(ctx.collision_collection.objects)
            derivation = "separate coarse collision nodes; no join"
        else:
            derived = _make_derived_visible(ctx, lod)
            objects = list(ctx.common) + derived[2]
            source_count = derived[3]
            derivation = "evaluated duplicates joined by parent+material; editable source untouched"
        for obj in objects:
            obj.hide_render = False
            obj.select_set(True)
        bpy.context.view_layer.objects.active = ctx.root
        bpy.ops.export_scene.gltf(
            filepath=str(path),
            export_format="GLB",
            use_selection=True,
            use_visible=False,
            use_renderable=False,
            export_apply=collision,
            export_yup=False,
            export_animations=False,
            export_cameras=False,
            export_lights=False,
            export_extras=True,
            export_materials="NONE" if collision else "EXPORT",
            export_texcoords=False,
            export_normals=True,
            export_tangents=False,
            export_attributes=False,
            export_shared_accessors=True,
            will_save_settings=False,
            check_existing=False,
        )
        runtime_mesh_nodes = len([obj for obj in objects if obj.type == "MESH"])
    finally:
        for obj in bpy.context.scene.objects:
            obj.select_set(False)
        if derived is not None:
            _cleanup_derived(derived[0], derived[1])
        _restore_collection_states(states)
        source_visibility(ctx, "LOD0")
    if not path.is_file() or path.stat().st_size == 0:
        raise RuntimeError(f"GLB export failed: {path}")
    return {
        "path": relative_path(path),
        "role": "collision" if collision else "visible",
        "lod": "COLLISION" if collision else lod,
        "source": relative_path(ctx.job["_source_path"]) if "_source_path" in ctx.job else None,
        "sha256": sha256(path),
        "bytes": path.stat().st_size,
        "derivation": derivation,
        "source_part_count": source_count,
        "runtime_mesh_nodes": runtime_mesh_nodes,
    }


def measure_objects(ctx: BuildContext, objects: Iterable[bpy.types.Object], lod: str) -> dict[str, Any]:
    bpy.context.view_layer.update()
    root_inverse = ctx.root.matrix_world.inverted()
    minimum = Vector((math.inf, math.inf, math.inf))
    maximum = Vector((-math.inf, -math.inf, -math.inf))
    triangles = 0
    vertices = 0
    materials = set()
    parts = []
    for obj in objects:
        if obj.type != "MESH":
            continue
        evaluated, mesh = components.evaluated_mesh(obj)
        try:
            mesh.calc_loop_triangles()
            transform = root_inverse @ obj.matrix_world
            if not all(math.isfinite(value) for row in transform for value in row):
                raise ValueError(f"Non-finite transform on {obj.name}")
            for vertex in mesh.vertices:
                point = transform @ vertex.co
                if not all(math.isfinite(value) for value in point):
                    raise ValueError(f"Non-finite vertex on {obj.name}")
                for axis in range(3):
                    minimum[axis] = min(minimum[axis], point[axis])
                    maximum[axis] = max(maximum[axis], point[axis])
            triangles += len(mesh.loop_triangles)
            vertices += len(mesh.vertices)
            materials.update(mat.name for mat in mesh.materials if mat)
            parts.append({
                "name": obj.name,
                "triangles": len(mesh.loop_triangles),
                "vertices": len(mesh.vertices),
                "modifiers": [modifier.name for modifier in obj.modifiers],
            })
        finally:
            components.evaluated_to_mesh_clear(obj, evaluated, mesh)
    if not parts or not all(math.isfinite(value) for value in (*minimum, *maximum)):
        raise ValueError(f"No finite mesh bounds for {ctx.asset_id} {lod}")
    return {
        "lod": lod,
        "triangles": triangles,
        "vertices": vertices,
        "bounds": {"min": list(minimum), "max": list(maximum)},
        "materials": sorted(materials),
        "parts": parts,
    }


def measure_asset(ctx: BuildContext) -> dict[str, Any]:
    states = _temporary_all_visible(ctx)
    try:
        result = {"lods": {}, "collision": None}
        for lod in LODS:
            result["lods"][lod] = measure_objects(ctx, ctx.lod_collections[lod].objects, lod)
        result["collision"] = measure_objects(ctx, ctx.collision_collection.objects, "COLLISION")
        return result
    finally:
        _restore_collection_states(states)
        source_visibility(ctx, "LOD0")


def source_audit(ctx: BuildContext) -> dict[str, Any]:
    owned_collections = [
        ctx.collision_collection, ctx.debug_collection, ctx.construction_collection,
        *ctx.lod_collections.values(), *ctx.state_collections.values(),
    ]
    mesh_objects = list(dict.fromkeys(
        obj for collection in owned_collections for obj in collection.objects if obj.type == "MESH"
    ))
    shared_data = [obj.name for obj in mesh_objects if obj.data.users != 1]
    missing_triangulate = [obj.name for obj in mesh_objects if not any(mod.type == "TRIANGULATE" for mod in obj.modifiers)]
    bad_transforms = [
        obj.name for obj in mesh_objects
        if any(abs(value - 1.0) > 1e-6 for value in obj.scale)
        or any(abs(value) > 1e-6 for value in obj.rotation_euler)
        or any(abs(value) > 1e-6 for value in obj.location)
    ]
    if shared_data or missing_triangulate or bad_transforms or len(mesh_objects) < 2:
        raise ValueError(
            f"Editable source audit failed for {ctx.asset_id}: shared={shared_data}, "
            f"missing_triangulate={missing_triangulate}, bad_transforms={bad_transforms}"
        )
    return {
        "single_editable_source_per_asset": True,
        "separate_mesh_parts": len(mesh_objects),
        "shared_mesh_datablocks": shared_data,
        "unapplied_triangulate_modifiers": sum(
            1 for obj in mesh_objects for mod in obj.modifiers if mod.type == "TRIANGULATE"
        ),
        "unapplied_bevel_modifiers": sum(
            1 for obj in mesh_objects for mod in obj.modifiers if mod.type == "BEVEL"
        ),
        "unapplied_recess_boolean_modifiers": sum(
            1 for obj in mesh_objects for mod in obj.modifiers
            if mod.type == "BOOLEAN" and mod.name.startswith("EDIT_Recess__")
        ),
        "construction_objects": sorted(obj.name for obj in ctx.construction_collection.objects),
        "destructive_join_used": False,
        "destructive_modifier_apply_used": False,
        "mesh_object_transforms_applied": True,
        "frames": [
            {"name": obj.name, "role": obj.get("navpoint_role", "")}
            for obj in ctx.common if obj.type == "EMPTY"
        ],
        "collision_objects": [obj.name for obj in ctx.collision_collection.objects],
    }


def save_source(ctx: BuildContext, path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    source_visibility(ctx, "LOD0")
    bpy.context.preferences.filepaths.save_version = 0
    for obj in bpy.context.scene.objects:
        obj.select_set(False)
    ctx.root.select_set(True)
    bpy.context.view_layer.objects.active = ctx.root
    bpy.ops.wm.save_as_mainfile(filepath=str(path), compress=False, check_existing=False)
    ctx.job["_source_path"] = str(path)
    return path


def material_manifest(used_names: Iterable[str]) -> dict[str, Any]:
    by_name = {values[0]: (key, values) for key, values in components.PALETTE.items()}
    items = []
    for name in sorted(set(used_names)):
        if name not in by_name:
            raise ValueError(f"Unexpected runtime material {name}")
        key, values = by_name[name]
        _, hex_color, metallic, roughness, emission = values
        items.append({
            "name": name,
            "role": key,
            "base_color_hex": hex_color,
            "metallic": metallic,
            "roughness": roughness,
            "emission_strength": emission,
        })
    return {"textures": [], "atlas": None, "uv_note": "Untextured constant PBR materials; no textured UVs required.", "items": items}


def build_manifest(ctx: BuildContext, measurements, outputs, source_path: Path, previews) -> dict[str, Any]:
    primary = next(item for item in outputs if item.get("lod") == "LOD0")
    used_materials = {
        name
        for lod in measurements["lods"].values()
        for name in lod["materials"]
    }
    lods = {}
    bounds = {"coordinate_system": "+Y up, -Z forward, +X right", "units": "navpoint_world_units"}
    for lod, measurement in measurements["lods"].items():
        output = next(item for item in outputs if item.get("lod") == lod)
        lods[lod] = {
            "triangles": measurement["triangles"],
            "vertices": measurement["vertices"],
            "file": output["path"],
            "sha256": output["sha256"],
            "derivation": "same parameters; reduced segments and optional small parts; no uniform scaling",
        }
        bounds[lod] = measurement["bounds"]
    bounds["COLLISION"] = measurements["collision"]["bounds"]
    collision_output = next(item for item in outputs if item.get("role") == "collision")
    manifest = {
        "schema_version": SCHEMA_VERSION,
        "asset_id": ctx.asset_id,
        "aliases": ctx.job.get("aliases", []),
        "simulation_refs": ctx.job.get("simulation_refs", []),
        "simulation_note": ctx.job.get("simulation_note", "References do not imply runtime integration of this GLB."),
        "category": ctx.job["category"],
        "status": ctx.job["status"],
        "validation_schema_version": ctx.job["validation"]["schema_version"],
        "source": relative_path(source_path),
        "source_sha256": sha256(source_path),
        "generator": f"blender --background --factory-startup --threads 1 --python scripts/blender/build.py -- --job {relative_path(ctx.job_path)}",
        "generator_version": 1,
        "output": primary["path"],
        "content_hash": primary["sha256"],
        "content_hash_algorithm": "SHA-256",
        "outputs": outputs,
        "lod": lods,
        "materials": material_manifest(used_materials),
        "hardpoints": ctx.hardpoints,
        "mounts": ctx.mounts,
        "pivots": ctx.pivots,
        "muzzles": ctx.muzzles,
        "anchors": ctx.anchors,
        "bounds": bounds,
        "collision": {
            "runtime_file": collision_output["path"],
            "sha256": collision_output["sha256"],
            "export_mode": "separate_*_collision.glb",
            "runtime_usage": "collision_only_not_visible_render_geometry",
            "triangles": measurements["collision"]["triangles"],
            "parts": measurements["collision"]["parts"],
            "preview": "separate edge-wire proof; never solid in visible previews",
        },
        "license": ctx.job["license"],
        "design": {
            "features": ctx.design_features,
            "notes": ctx.job.get("design_notes", []),
            "gameplay_values_inferred_from_optics": False,
        },
        "source_editability": source_audit(ctx),
        "assembly_audit": ctx.assembly_audit,
        "capsule_states": ctx.capsule_state_audit,
        "recess_audit": ctx.recess_audit,
        "previews": previews,
        "verification": {
            "headless_build": "passed",
            "persistent_source_check": "see source-verification.json",
            "automated_validation": "see verification.json",
            "visual_self_review": "see visual-review.json",
            "parent_review": "pending",
            "runtime_tested": False,
            "device_tested": False,
            "runtime_verified": False,
        },
    }
    return manifest
