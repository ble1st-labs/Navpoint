"""Non-destructive frame-local hull recesses for editable Navpoint sources.

Cutters live in CONSTRUCTION__, never in a runtime LOD collection.  Boolean
modifiers remain unapplied before EXPORT_Triangulate.  Every specified LOD must
show an evaluated geometry change, preventing decorative but ineffective cuts.
"""
from __future__ import annotations

import bpy

import components
from assembly_audit import mesh_signature
from job_schema import load_expectations


def _signature(obj) -> str:
    evaluated, mesh = components.evaluated_mesh(obj)
    try:
        mesh.calc_loop_triangles()
        vertices = [tuple(vertex.co) for vertex in mesh.vertices]
        triangles = [tuple(triangle.vertices) for triangle in mesh.loop_triangles]
        return mesh_signature(vertices, triangles)
    finally:
        components.evaluated_to_mesh_clear(obj, evaluated, mesh)


def _base_name(obj, lod: str) -> str:
    marker = f"{lod}__"
    return obj.name.split(marker, 1)[1] if marker in obj.name else obj.name


def _targets(ctx, spec: dict, lod: str) -> list:
    return [
        obj for obj in ctx.lod_collections[lod].objects
        if obj.type == "MESH"
        and obj.get("navpoint_role") == "visible"
        and any(_base_name(obj, lod).startswith(prefix) for prefix in spec["targets"])
    ]


def _frame(ctx, spec: dict):
    if "hardpoint_id" in spec:
        frame_id = spec["hardpoint_id"]
        frames = [
            obj for obj in ctx.frames.objects
            if obj.type == "EMPTY" and obj.get("navpoint_role") == "hardpoint"
            and obj.get("hardpoint_id") == frame_id
        ]
        role = "hardpoint"
    else:
        frame_id = spec["anchor_id"]
        frames = [
            obj for obj in ctx.frames.objects
            if obj.type == "EMPTY" and obj.get("navpoint_role") == "anchor"
            and obj.name == frame_id
        ]
        role = "anchor"
    if len(frames) != 1:
        raise ValueError(f"Recess {frame_id}: expected one {role} frame, got {len(frames)}")
    return frames[0]


def _cutter(ctx, spec: dict):
    frame = _frame(ctx, spec)
    name = ctx.name(f"CUT__{spec['id']}")
    frame_key = "hardpoint_id" if "hardpoint_id" in spec else "anchor_id"
    common = {
        "collection": ctx.construction_collection,
        "parent": frame,
        "asset_id": ctx.asset_id,
        "lod": "CONSTRUCTION",
        "role": "construction",
        "recess_id": spec["id"],
        frame_key: spec[frame_key],
        "transform_source": f"unmodified_{'hardpoint' if frame_key == 'hardpoint_id' else 'anchor'}_frame",
    }
    if spec["shape"] == "loft_z":
        cutter = components.loft_z(
            name, spec["sections"], None, bevel=0.0, **common,
        )
    elif spec["shape"] == "box":
        cutter = components.box(
            name, spec["center"], spec["size"], None, bevel=0.0, **common,
        )
    else:
        cutter = components.cylinder(
            name, spec["center"], spec["radius"], spec["depth"], None,
            axis=spec["axis"], segments=spec["segments"], bevel=0.0, **common,
        )
    cutter.display_type = "WIRE"
    cutter.hide_render = True
    cutter.hide_set(True)
    return cutter


def _add_difference(target, cutter, recess_id: str) -> None:
    modifier = target.modifiers.new(f"EDIT_Recess__{recess_id}", "BOOLEAN")
    modifier.operation = "DIFFERENCE"
    modifier.solver = "EXACT"
    modifier.object = cutter
    triangulate = next(
        (index for index, item in enumerate(target.modifiers) if item.type == "TRIANGULATE"),
        None,
    )
    if triangulate is None:
        raise ValueError(f"{target.name}: EXPORT_Triangulate missing before recess")
    # Keep the non-destructive stack editable and triangulate only the result.
    target.modifiers.move(len(target.modifiers) - 1, triangulate)


def apply_recesses(ctx) -> list[dict]:
    specs = load_expectations(ctx.job)["recesses"]
    if not specs:
        ctx.recess_audit = []
        return []

    lod_states = {
        lod: (collection.hide_viewport, collection.hide_render,
              [(obj, obj.hide_get(), obj.hide_render) for obj in collection.objects])
        for lod, collection in ctx.lod_collections.items()
    }
    reports = []
    try:
        for lod, (_hide_viewport, _hide_render, objects) in lod_states.items():
            collection = ctx.lod_collections[lod]
            collection.hide_viewport = False
            collection.hide_render = False
            for obj, _hidden, _hide_render in objects:
                obj.hide_set(False)
                obj.hide_render = False
        ctx.construction_collection.hide_viewport = False
        ctx.construction_collection.hide_render = True
        bpy.context.view_layer.update()

        for spec in specs:
            cutter = _cutter(ctx, spec)
            report = {
                "id": spec["id"],
                **({"hardpoint_id": spec["hardpoint_id"]} if "hardpoint_id" in spec else {"anchor_id": spec["anchor_id"]}),
                "shape": spec["shape"],
                "mode": "unapplied_exact_boolean_before_export_triangulate",
                "cutter": cutter.name,
                "lods": {},
            }
            for lod in spec["lods"]:
                targets = _targets(ctx, spec, lod)
                if not targets:
                    raise ValueError(f"Recess {spec['id']} {lod}: no target matches {spec['targets']}")
                before = {obj.name: _signature(obj) for obj in targets}
                for obj in targets:
                    _add_difference(obj, cutter, spec["id"])
                bpy.context.view_layer.update()
                changed = [obj.name for obj in targets if _signature(obj) != before[obj.name]]
                if not changed:
                    raise ValueError(f"Recess {spec['id']} {lod}: cutter did not change any target")
                report["lods"][lod] = {
                    "targets": sorted(obj.name for obj in targets),
                    "changed_targets": sorted(changed),
                }
            reports.append(report)
        ctx.recess_audit = reports
        return reports
    finally:
        for lod, (hide_viewport, hide_render, objects) in lod_states.items():
            for obj, hidden, hide_render in objects:
                obj.hide_set(hidden)
                obj.hide_render = hide_render
            collection = ctx.lod_collections[lod]
            collection.hide_viewport = hide_viewport
            collection.hide_render = hide_render
        bpy.context.view_layer.update()
