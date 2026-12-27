"""Scout/capsule graybox pilot using closed, editable low-poly solids."""
from __future__ import annotations

import math

import components
from simulation import load_hardpoints

LODS = ("LOD0", "LOD1", "LOD2")
CAPSULE_ORIGIN = (0.0, 1.2, -2.0)
CAPSULE_ANCHOR_DIRECTION = (0.0, 0.0, -1.0)
SEPARATION_DIRECTION = (0.0, 1.0, 0.0)
EXPECTED_BASELINE = {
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


def _segments(lod: str, full: int, minimum: int = 5) -> int:
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    return minimum


def _rings(lod: str, full: int) -> int:
    return full if lod == "LOD0" else max(3, full - 1 if lod == "LOD1" else 3)


def _box(ctx, lod, name, center, size, mat="pearl", parent=None, collection=None,
         state="both", role="visible", bevel=0.0, rotation=None, **properties):
    properties["capsule_state"] = state
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, size, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root, ctx.asset_id, lod, role=role,
        bevel=bevel if lod == "LOD0" else 0.0, rotation=rotation, **properties,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None,
              axis="Z", segments=8, radius_top=None, collection=None, role="visible",
              state="both", bevel=0.0, minimum=5, **properties):
    properties["capsule_state"] = state
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, radius, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root, ctx.asset_id, lod, axis=axis,
        segments=_segments(lod, segments, minimum=minimum), radius_top=radius_top, role=role,
        bevel=bevel if lod == "LOD0" else 0.0, **properties,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None,
             segments=6, collection=None, role="visible", state="both", **properties):
    properties["capsule_state"] = state
    return components.cylinder_between(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        start, end, radius, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root, ctx.asset_id, lod,
        segments=_segments(lod, segments, minimum=4), role=role, **properties,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="violet", parent=None,
          axis="Z", segments=12, collection=None, role="visible", state="both", minimum=5, **properties):
    properties["capsule_state"] = state
    return components.ring(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, outer, inner, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root, ctx.asset_id, lod, axis=axis,
        segments=_segments(lod, segments, minimum=minimum), role=role, **properties,
    )


def _loft(ctx, lod, name, sections, mat="pearl", parent=None, collection=None,
          state="both", bevel=0.0, **properties):
    properties["capsule_state"] = state
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, role="visible",
        bevel=bevel if lod == "LOD0" else 0.0, **properties,
    )


def _prism(ctx, lod, name, points, y, thickness, mat="pearl", parent=None,
           collection=None, state="both", bevel=0.0, **properties):
    properties["capsule_state"] = state
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, role="visible",
        bevel=bevel if lod == "LOD0" else 0.0, **properties,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="sensor", parent=None,
               collection=None, role="visible", state="both", segments=12,
               rings=6, **properties):
    properties["capsule_state"] = state
    return components.ellipsoid(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, scale, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root, ctx.asset_id, lod,
        segments=_segments(lod, segments), rings=_rings(lod, rings), role=role,
        **properties,
    )


def _collision_box(ctx, name, center, size, parent=None, state="both"):
    return _box(
        ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, size,
        mat=None, parent=parent, collection=ctx.collision_collection,
        role="collision", state=state, collision_shape="box",
        collision_size=list(size), collision_center=list(center),
    )


def _debug_frame(ctx, frame, label: str, material: str):
    _ellipsoid(
        ctx, "DEBUG", f"DEBUG__{frame.name}__Marker", (0, 0, 0),
        (0.24, 0.24, 0.24), material, frame, ctx.debug_collection,
        role="debug", segments=8, rings=4, debug_label=label,
    )
    _between(
        ctx, "DEBUG", f"DEBUG__{frame.name}__DirectionArrowShaft",
        (0, 0, -0.20), (0, 0, -1.55), 0.045, material, frame,
        collection=ctx.debug_collection, role="debug", direction="-Z",
        debug_label=label,
    )
    _cylinder(
        ctx, "DEBUG", f"DEBUG__{frame.name}__DirectionArrowHead",
        (0, 0, -1.68), 0.16, 0.30, material, frame, axis="-Z",
        segments=6, radius_top=0.0, collection=ctx.debug_collection,
        role="debug", direction="-Z", debug_label=label,
    )


def _anchor(ctx, parent, location):
    anchor = ctx.add_anchor(
        "escape_capsule", parent=parent, location=location,
        rotation_xyzw=(0.0, 0.0, 0.0, 1.0),
        local_direction=list(CAPSULE_ANCHOR_DIRECTION),
        anchor_type="escape_capsule",
        transform_source="catalog_proposal",
        source_path="docs/escape-capsules.md",
        catalog_proposal="ScoutCockpit.Interface.V1",
        separation_direction=list(SEPARATION_DIRECTION),
        separation_status="preliminary_graybox_review_not_simulation",
        debug_label="E0",
        debug_material="debug_fixed",
    )
    _debug_frame(ctx, anchor, "E0", "debug_fixed")
    return anchor


def _capsule_sections(lod: str) -> list[dict]:
    sections = [
        {"z": -2.00, "hx": 0.35, "hy": 0.30, "cy": 0.15, "chamfer": 0.08},
        {"z": -1.45, "hx": 0.85, "hy": 0.75, "cy": 0.25, "chamfer": 0.18},
        {"z": -0.55, "hx": 1.05, "hy": 0.95, "cy": 0.30, "chamfer": 0.24},
        {"z": 0.65, "hx": 1.00, "hy": 0.90, "cy": 0.30, "chamfer": 0.22},
        {"z": 1.55, "hx": 0.72, "hy": 0.65, "cy": 0.20, "chamfer": 0.16},
        {"z": 1.85, "hx": 0.45, "hy": 0.40, "cy": 0.10, "chamfer": 0.10},
    ]
    if lod == "LOD0":
        return sections
    if lod == "LOD1":
        return [sections[index] for index in (0, 1, 2, 4, 5)]
    return [sections[index] for index in (0, 2, 5)]


def build_capsule_geometry(ctx, lod: str, parent, state: str, collection=None):
    """Shared local geometry; parent origin is the documented interface anchor."""
    _loft(
        ctx, lod, "CAPSULE__PressureShell", _capsule_sections(lod),
        "pearl", parent, collection, state, bevel=0.0,
        interface_id="ScoutCockpit.Interface.V1",
    )
    _ellipsoid(
        ctx, lod, "CAPSULE__Canopy", (0.0, 0.95, -0.65),
        (0.78, 0.50, 1.10), "sensor", parent, collection,
        state=state, segments=10, rings=6, opaque_tinted_canopy=True,
    )
    if lod == "LOD0":
        for side, label in ((-1, "L"), (1, "R")):
            _between(
                ctx, lod, f"CAPSULE__CanopyRail_{label}",
                (side * 0.70, 0.80, -1.70), (side * 0.70, 0.80, 0.40),
                0.055, "violet", parent, collection=collection, state=state,
            )
    _box(
        ctx, lod, "CAPSULE__Avionics", (0.0, 0.25, 1.45),
        (0.90, 0.80, 0.65), "dark_steel", parent, collection, state,
        bevel=0.025,
    )
    if lod == "LOD2":
        _box(
            ctx, lod, "CAPSULE__Beacon", (0.0, 0.95, 0.85),
            (0.24, 0.30, 0.24), "emerald", parent, collection, state,
            function="emergency_beacon",
        )
    else:
        _ellipsoid(
            ctx, lod, "CAPSULE__Beacon", (0.0, 0.95, 0.85),
            (0.16, 0.20, 0.16), "emerald", parent, collection,
            state=state, segments=8, rings=4, function="emergency_beacon",
        )
    if lod != "LOD2":
        for side, label in ((-1, "L"), (1, "R")):
            _box(
                ctx, lod, f"CAPSULE__GuideRail_{label}",
                (side * 0.78, -0.55, 0.0), (0.16, 0.18, 2.80),
                "dark_steel", parent, collection, state, bevel=0.015,
            )
    _cylinder(
        ctx, lod, "CAPSULE__PowerConnector", (-0.35, -0.30, 1.70),
        0.12, 0.35, "utility", parent, axis="Z", segments=8,
        collection=collection, state=state, function="power_separation",
    )
    if lod != "LOD2":
        _cylinder(
            ctx, lod, "CAPSULE__DataConnector", (0.35, -0.25, 1.70),
            0.10, 0.35, "emerald", parent, axis="Z", segments=8,
            collection=collection, state=state, function="data_separation",
        )


def _main_hull_sections(lod: str) -> list[dict]:
    sections = [
        {"z": -14.4, "hx": 0.55, "hy": 0.42, "cy": -0.50, "chamfer": 0.12},
        {"z": -13.0, "hx": 0.75, "hy": 0.55, "cy": -0.45, "chamfer": 0.16},
        {"z": -10.5, "hx": 1.15, "hy": 0.72, "cy": -0.20, "chamfer": 0.24},
        {"z": -6.5, "hx": 1.75, "hy": 1.00, "cy": 0.00, "chamfer": 0.36},
        {"z": -2.0, "hx": 2.00, "hy": 1.20, "cy": 0.00, "chamfer": 0.42},
        {"z": 2.5, "hx": 1.90, "hy": 1.10, "cy": 0.00, "chamfer": 0.40},
        {"z": 6.0, "hx": 1.65, "hy": 0.85, "cy": 0.00, "chamfer": 0.32},
        {"z": 10.0, "hx": 1.35, "hy": 0.75, "cy": 0.00, "chamfer": 0.28},
        {"z": 13.5, "hx": 0.90, "hy": 0.55, "cy": 0.00, "chamfer": 0.20},
    ]
    if lod == "LOD0":
        return sections
    if lod == "LOD1":
        return [section for index, section in enumerate(sections) if index != 7]
    return [sections[index] for index in (0, 4, 6, 8)]


def _build_fixed_socket(ctx, lod: str, frame):
    prefix = "BAY__scout_fixed_forward"
    # Flush closed lips intersect the nose; no bolt-on cradle or external ring.
    if lod != "LOD2":
        for side in (-1, 1):
            _box(ctx, lod, f"{prefix}__RecessFrame_X_{side}", (side * 0.40, 0.0, 0.05),
                 (0.08, 0.72, 0.20), "violet", frame, bevel=0.01)
            _box(ctx, lod, f"{prefix}__RecessFrame_Y_{side}", (0.0, side * 0.29, 0.05),
                 (0.72, 0.08, 0.20), "violet", frame, bevel=0.01)
    if lod != "LOD2":
        for side in (-1, 1):
            _box(ctx, lod, f"{prefix}__GuideRail_{side}", (side * 0.30, 0.0, 0.60),
                 (0.08, 0.30, 1.45), "dark_steel", frame)
    _box(ctx, lod, f"{prefix}__BayFloor", (0.0, 0.0, 1.13),
         (0.64, 0.40, 0.20), "dark_steel", frame, bevel=0.015)
    if lod != "LOD2":
        _cylinder(ctx, lod, f"{prefix}__PowerConnector", (-0.18, 0.0, 1.05),
                  0.07, 0.35, "utility", frame, axis="Z", segments=6)
        _cylinder(ctx, lod, f"{prefix}__DataConnector", (0.18, 0.0, 1.05),
                  0.06, 0.35, "emerald", frame, axis="Z", segments=6)


def _build_turret_socket(ctx, lod: str, frame):
    prefix = "BAY__scout_external_turret"
    segments = 8 if lod == "LOD0" else 6 if lod == "LOD1" else 4
    if lod != "LOD2":
        _ring(ctx, lod, f"{prefix}__RecessLip", (0.0, -0.04, 0.0),
              0.90, 0.80, 0.12, "violet", frame, axis="Y", segments=segments, minimum=4)
    _ring(ctx, lod, f"{prefix}__SlewBearing", (0.0, -0.34, 0.0),
          0.72, 0.52, 0.14, "dark_steel", frame, axis="Y", segments=segments, minimum=4)
    _cylinder(ctx, lod, f"{prefix}__BayFloor", (0.0, -0.46, 0.0),
              0.80, 0.12, "dark_steel", frame, axis="Y", segments=segments, minimum=4)
    if lod != "LOD2":
        _box(ctx, lod, f"{prefix}__PowerConnector", (0.45, -0.38, 0.0),
             (0.18, 0.24, 0.30), "utility", frame, bevel=0.01)


def _build_separated_bulkhead(ctx, lod: str):
    collection = ctx.state_collection("separated", lod)
    _box(
        ctx, lod, "SEPARATED__Bulkhead", (0.0, 1.10, -2.0),
        (2.24, 0.20, 3.94), "pearl", ctx.root, collection, "separated",
        bevel=0.025, closure_role="armored_cockpit_bulkhead",
    )
    if lod != "LOD2":
        for side, label in ((-1, "L"), (1, "R")):
            _box(
                ctx, lod, f"SEPARATED__BulkheadRib_{label}",
                (side * 0.85, 1.02, -2.0), (0.18, 0.28, 3.50),
                "violet", ctx.root, collection, "separated", bevel=0.01,
            )


def _build_collision(ctx, capsule_root, standalone: bool):
    if standalone:
        _collision_box(ctx, "Capsule", (0.0, 0.35, -0.05), (2.30, 2.40, 4.20), capsule_root)
        return
    _collision_box(ctx, "MainHull", (0.0, 0.0, -0.20), (4.40, 2.80, 28.80))
    for side, label in ((-1, "L"), (1, "R")):
        _collision_box(ctx, f"Wing_{label}", (side * 7.20, 0.0, 3.50), (11.40, 1.00, 12.00))
        _collision_box(ctx, f"Engine_{label}", (side * 3.20, 0.0, 10.30), (2.70, 2.70, 5.90))
    _collision_box(ctx, "TailFin", (0.0, 2.0, 9.50), (0.50, 4.20, 4.50))
    _collision_box(ctx, "DorsalFairing", (0.0, 0.95, 5.30), (2.90, 1.30, 5.40))
    _collision_box(ctx, "Sensor", (1.90, 0.85, 1.0), (1.40, 1.40, 1.40))
    _collision_box(ctx, "Capsule", (0.0, 0.35, -0.05), (2.30, 2.40, 4.20), capsule_root, "attached")


def build_scout(ctx):
    if ctx.asset_id != "ship.m2.scout" or ctx.job.get("geometry") != EXPECTED_BASELINE:
        raise ValueError("Scout must retain the explicit 28-unit M2 baseline")
    if not ctx.job.get("skip_legacy_proposals"):
        raise ValueError("The new Scout must opt out of the archived proposal pass")
    capsule_root = ctx.empty(
        "CAPSULE", "capsule_assembly", parent=ctx.root, location=CAPSULE_ORIGIN,
        capsule_state="attached", interface_asset_id="utility.escape_capsule.scout",
        interface_id="ScoutCockpit.Interface.V1",
    )
    ctx.register_collision_parent(capsule_root)
    _anchor(ctx, ctx.root, CAPSULE_ORIGIN)

    for lod in LODS:
        _loft(ctx, lod, "HULL__Main", _main_hull_sections(lod), "pearl", bevel=0.0)
        if lod != "LOD2":
            keel_sections = [
                {"z": -10.5, "hx": 0.80, "hy": 0.25, "cy": -0.75, "chamfer": 0.15},
                {"z": -2.0, "hx": 1.40, "hy": 0.35, "cy": -0.85, "chamfer": 0.25},
                {"z": 6.0, "hx": 1.20, "hy": 0.30, "cy": -0.65, "chamfer": 0.20},
                {"z": 12.0, "hx": 0.70, "hy": 0.20, "cy": -0.45, "chamfer": 0.12},
            ]
            _loft(ctx, lod, "HULL__Keel", keel_sections, "violet", bevel=0.025)
        fairing_sections = [
            {"z": 2.8, "hx": 1.20, "hy": 0.35, "cy": 0.95, "chamfer": 0.20},
            {"z": 4.5, "hx": 1.35, "hy": 0.65, "cy": 0.90, "chamfer": 0.28},
            {"z": 6.0, "hx": 1.35, "hy": 0.65, "cy": 0.90, "chamfer": 0.28},
            {"z": 7.8, "hx": 1.10, "hy": 0.35, "cy": 0.85, "chamfer": 0.18},
        ]
        if lod == "LOD2":
            fairing_sections = [section for index, section in enumerate(fairing_sections) if index != 1]
        _loft(ctx, lod, "HULL__TurretFairing", fairing_sections, "pearl", bevel=0.0)

        right_wing = [(1.6, -1.0), (4.0, -2.0), (12.5, 5.5), (12.8, 8.0), (8.0, 6.0), (2.0, 9.0)]
        if lod == "LOD2":
            right_wing = [(1.6, -1.0), (12.5, 5.5), (12.8, 8.0), (2.0, 9.0)]
        for side, label in ((-1, "L"), (1, "R")):
            points = [(side * x, z) for x, z in right_wing]
            if side < 0:
                points.reverse()
            _prism(ctx, lod, f"WING_{label}__Sickle", points, -0.20, 0.35, "pearl", bevel=0.025)
            if lod != "LOD2":
                _box(ctx, lod, f"WING_{label}__RootFairing", (side * 1.75, 0.0, 3.5),
                     (0.90, 0.65, 8.0), "violet", bevel=0.025)
            if lod == "LOD0":
                tip = [(9.0, 3.8), (12.5, 5.5), (12.8, 8.0), (10.0, 7.0)]
                tip = [(side * x, z) for x, z in tip]
                if side < 0:
                    tip.reverse()
                _prism(ctx, lod, f"WING_{label}__Tip", tip, -0.18, 0.38, "violet")

        for side, label in ((-1, "L"), (1, "R")):
            x = side * 3.20
            _box(ctx, lod, f"ENGINE_{label}__Pylon", (side * 2.15, 0.0, 8.30),
                 (2.50, 0.50, 2.40), "violet", bevel=0.025)
            _cylinder(ctx, lod, f"ENGINE_{label}__Housing", (x, 0.0, 10.50),
                      1.25, 5.0, "dark_steel", axis="Z", segments=12 if lod == "LOD0" else 10, bevel=0.025)
            if lod != "LOD2":
                _ring(ctx, lod, f"ENGINE_{label}__FrontCollar", (x, 0.0, 8.0),
                      1.25, 0.95, 0.25, "violet", axis="Z", segments=10)
                _ring(ctx, lod, f"ENGINE_{label}__Nozzle", (x, 0.0, 13.0),
                      1.25, 0.90, 0.35, "violet", axis="Z", segments=10)
            _cylinder(ctx, lod, f"ENGINE_{label}__Core", (x, 0.0, 13.02),
                      0.94, 0.12, "emerald", axis="Z", segments=10 if lod == "LOD0" else 8)
            if lod == "LOD0":
                for index in range(4):
                    angle = math.pi * 0.5 * index
                    _box(
                        ctx, lod, f"ENGINE_{label}__CoolingFin_{index}",
                        (x + 1.18 * math.cos(angle), 1.18 * math.sin(angle), 10.30),
                        (0.18, 0.18, 2.80), "pearl",
                    )

        fin_sections = [
            {"z": 7.5, "hx": 0.18, "hy": 1.00, "cy": 1.00, "chamfer": 0.08},
            {"z": 9.0, "hx": 0.16, "hy": 2.00, "cy": 2.00, "chamfer": 0.08},
            {"z": 11.5, "hx": 0.12, "hy": 1.40, "cy": 2.40, "chamfer": 0.06},
        ]
        if lod == "LOD2":
            fin_sections = [section for index, section in enumerate(fin_sections) if index != 1]
        _loft(ctx, lod, "TAIL__SweptFin", fin_sections, "violet", bevel=0.025)
        if lod != "LOD2":
            _box(ctx, lod, "SENSOR__Mount", (1.55, 0.55, 1.0),
                 (1.00, 0.50, 1.00), "violet", bevel=0.02)
        _ellipsoid(ctx, lod, "SENSOR__Orb", (1.85, 0.85, 1.0),
                   (0.55, 0.55, 0.55), "sensor", segments=10, rings=6)
        if lod != "LOD2":
            _ring(ctx, lod, "SENSOR__Equator", (1.85, 0.85, 1.0),
                  0.56, 0.50, 0.14, "emerald", axis="Z", segments=10)

        build_capsule_geometry(ctx, lod, capsule_root, "attached")
        _build_separated_bulkhead(ctx, lod)

    definitions = load_hardpoints(
        ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"],
    )
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        if definition["id"] == "scout_fixed_forward":
            label, material = "F0", "debug_fixed"
            for lod in LODS:
                _build_fixed_socket(ctx, lod, frame)
        elif definition["id"] == "scout_external_turret":
            label, material = "T0", "debug_turret"
            for lod in LODS:
                _build_turret_socket(ctx, lod, frame)
        else:
            raise ValueError(f"Unexpected Scout hardpoint {definition['id']}")
        _debug_frame(ctx, frame, label, material)

    _build_collision(ctx, capsule_root, standalone=False)
    ctx.design_features.extend([
        "Familie G: Nadel-/Sichelsilhouette auf der nominalen 28-Unit-M2-Baseline; keine archivierte 40-Unit-Abweichung.",
        "Genau eine integrierte Cockpit-Rettungskapsel mit opaker getönter Bubble-Canopy und konturfolgender Trennfuge.",
        "Geschlossene Sichelflügel ohne aufgesetzte schwarze Rechteckpaneele; nur die Flügelspitzen bleiben als eigene Prismen erhalten.",
        "Nur für Reviews sichtbare gepanzerte Schottwand im getrennten Zustand; keine Runtime-Trennmechanik.",
        "Fixed- und External-Frames bleiben exakt die SCOUT_HARDPOINTS-Simulationsdefinitionen.",
        "Untexturierter Graybox mit konstanten PBR-Materialien; Trimsheet/Atlas und echte Bevy-Draw-Call-Messung bleiben offen.",
    ])


def build_standalone_capsule(ctx):
    if ctx.asset_id != "utility.escape_capsule.scout":
        raise ValueError("Unexpected standalone capsule asset ID")
    capsule_root = ctx.empty(
        "CAPSULE", "capsule_assembly", parent=ctx.root, location=(0.0, 0.0, 0.0),
        capsule_state="both", interface_id="ScoutCockpit.Interface.V1",
        review_role="standalone_interface_and_geometry_review_not_mount_release",
    )
    ctx.register_collision_parent(capsule_root)
    _anchor(ctx, capsule_root, (0.0, 0.0, 0.0))
    for lod in LODS:
        build_capsule_geometry(ctx, lod, capsule_root, "both")
    _build_collision(ctx, capsule_root, standalone=True)
    ctx.design_features.extend([
        "Eigenständiges Review-Asset mit derselben Kapsel-Builderfunktion und Interface-Maßen wie im Scout.",
        "Keine zweite Kapsel am Scout und kein freigegebenes montierbares Modul.",
        "Geschlossene Druckschale, opake getönte Canopy, Führungs-/Verriegelungsschienen, Energie-/Datentrennung und Notsender.",
        "Eigene LOD0–LOD2 und grobe geschlossene Kollisionshülle; keine Runtime-Trenn- oder Bergungsmechanik.",
        "Untexturierter Graybox mit konstanten PBR-Materialien; Trimsheet/Atlas und echte Bevy-Draw-Call-Messung bleiben offen.",
    ])


BUILDERS = {
    "scout_ship": build_scout,
    "escape_capsule": build_standalone_capsule,
}
