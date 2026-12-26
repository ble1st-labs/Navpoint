"""Reference-only geometry builders.  Other asset groups own disjoint builders."""
from __future__ import annotations

import math

import bpy
from mathutils import Matrix, Vector

import components
from simulation import load_hardpoints


def _segments(lod: str, full: int) -> int:
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return max(6, (full * 2) // 3)
    return 6


def _detail_indices(lod: str, count: int) -> range:
    if lod == "LOD0":
        return range(count)
    if lod == "LOD1":
        return range(0, count, 2)
    return range(0)


def _box(ctx, lod, name, center, size, mat="gunmetal", parent=None, bevel=0.0, collection=None, role="visible", **props):
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, size, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, role, bevel, **props,
    )


def _cylinder(ctx, lod, name, center, radius, depth, mat="dark_steel", parent=None, axis="Z", segments=8, collection=None, role="visible", radius_top=None, **props):
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, radius, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, axis, _segments(lod, segments), radius_top, role, **props,
    )


def _between(ctx, lod, name, start, end, radius, mat="dark_steel", parent=None, segments=8, collection=None, role="visible", **props):
    return components.cylinder_between(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        start, end, radius, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, _segments(lod, segments), role, **props,
    )


def _ring(ctx, lod, name, center, outer, inner, depth, mat="gunmetal", parent=None, axis="Z", segments=12, collection=None, role="visible", **props):
    return components.ring(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, outer, inner, depth, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, axis, _segments(lod, segments), role, **props,
    )


def _loft(ctx, lod, name, sections, mat="gunmetal", parent=None, bevel=0.0):
    return components.loft_z(
        ctx.part_name(lod, name), sections, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _prism(ctx, lod, name, points, y, thickness, mat="gunmetal", parent=None, bevel=0.0):
    return components.prism_xz(
        ctx.part_name(lod, name), points, y, thickness, ctx.materials[mat],
        ctx.lod_collections[lod], parent or ctx.root, ctx.asset_id, lod,
        "visible", bevel,
    )


def _ellipsoid(ctx, lod, name, center, scale, mat="warm_grey", parent=None, collection=None, role="visible", segments=8, rings=4, **props):
    return components.ellipsoid(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center, scale, ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections[lod], parent or ctx.root,
        ctx.asset_id, lod, segments, rings, role, **props,
    )


def _collision_box(ctx, name, center, size, parent=None):
    return _box(
        ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, size,
        mat=None, parent=parent, collection=ctx.collision_collection,
        role="collision", collision_shape="box", collision_size=list(size),
        collision_center=list(center),
    )


def _collision_cylinder(ctx, name, center, radius, depth, axis="Z", parent=None, segments=8):
    return _cylinder(
        ctx, "COLLISION", f"COL__{ctx.asset_id}__{name}", center, radius, depth,
        mat=None, parent=parent, axis=axis, segments=segments,
        collection=ctx.collision_collection, role="collision",
        collision_shape="cylinder", collision_radius=radius,
        collision_depth=depth, collision_axis=axis, collision_center=list(center),
    )


def _engine(ctx, lod, parent, side: int):
    _box(ctx, lod, f"ENGINE_{side}__Pylon", (-side * 0.9, 0.0, -0.6), (2.2, 1.1, 3.2), "dark_steel", parent, 0.05)
    _cylinder(ctx, lod, f"ENGINE_{side}__Housing", (0, 0, 0), 1.5, 5.0, "dark_steel", parent, segments=12, bevel=0.0)
    _cylinder(ctx, lod, f"ENGINE_{side}__Inner", (0, 0, 0.1), 1.02, 4.7, "dark_steel", parent, segments=12)
    _ring(ctx, lod, f"ENGINE_{side}__FrontCollar", (0, 0, -2.42), 1.5, 1.08, 0.32, "gunmetal", parent, segments=12)
    _ring(ctx, lod, f"ENGINE_{side}__Nozzle", (0, 0, 2.42), 1.5, 1.0, 0.50, "warm_grey", parent, segments=12)
    _cylinder(ctx, lod, f"ENGINE_{side}__Core", (0, 0, 2.50), 0.82, 0.08, "engine", parent, segments=12)
    for index in range(4 if lod != "LOD2" else 2):
        angle = math.pi * 0.5 * index
        _box(
            ctx, lod, f"ENGINE_{side}__NozzleStrut_{index}",
            (1.18 * math.cos(angle), 1.18 * math.sin(angle), 2.52),
            (0.18, 0.18, 0.62), "dark_steel", parent,
        )
    for index in _detail_indices(lod, 4):
        z = -1.5 + index
        for sign in (-1, 1):
            _box(ctx, lod, f"ENGINE_{side}__CoolingFin_{sign}_{index}", (sign * 1.47, 0, z), (0.25, 1.8, 0.18), "warm_grey", parent)


def _rectangular_frame(ctx, lod, name, parent, hx, hy, z, bar, depth, mat, center_x=0.0, center_y=0.0):
    """Open rectangular frame; the center always remains free of geometry."""
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}", (center_x + side * hx, center_y, z), (bar, 2 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{name}__TopBottom_{side}", (center_x, center_y + side * hy, z), (2 * hx + bar, bar, depth), mat, parent)


def _ship_socket(ctx, lod, frame, definition):
    hp_id = definition["id"]
    kind = definition["hardpoint_type"]
    prefix = f"SOCKET__{hp_id}"
    if kind in ("FixedForward", "External"):
        # Open rectangular weapon cradle, deliberately no round collar or bore.
        hx = 1.05 if kind == "FixedForward" else 0.95
        hy = 0.72 if kind == "FixedForward" else 0.68
        front_z, rear_z = -0.20, 0.95
        cradle = f"CRADLE__{hp_id}"
        _rectangular_frame(ctx, lod, f"{cradle}__FrontFrame", frame, hx, hy, front_z, 0.18, 0.28, "warm_grey")
        _rectangular_frame(ctx, lod, f"{cradle}__RearFrame", frame, hx + 0.12, hy + 0.12, rear_z, 0.20, 0.26, "dark_steel")
        for side_x in (-1, 1):
            for side_y in (-1, 1):
                _box(ctx, lod, f"{cradle}__LongitudinalRail_{side_x}_{side_y}", (side_x * hx, side_y * hy, (front_z + rear_z) * 0.5), (0.14, 0.14, rear_z - front_z + 0.30), "gunmetal", frame)
                if lod == "LOD0":
                    _box(ctx, lod, f"{cradle}__FrameFastener_{side_x}_{side_y}", (side_x * hx, side_y * hy, front_z - 0.18), (0.22, 0.22, 0.12), "warm_grey", frame)
        if lod != "LOD2":
            for side in (-1, 1):
                _box(ctx, lod, f"{cradle}__GuideRail_{side}", (side * hx, 0, 0.35), (0.18, 0.24, 1.85), "warm_grey", frame)

        # Rear rectangular energy connector and contacts, never a front nozzle.
        connector_x = hx + 0.38
        connector_y = -hy * 0.35
        _box(ctx, lod, f"{cradle}__RearEnergyConnector", (connector_x, connector_y, rear_z + 0.10), (0.58, 0.46, 0.62), "utility", frame, 0.03 if lod == "LOD0" else 0.0)
        _box(ctx, lod, f"{cradle}__EnergyCable", (hx + 0.12, -hy - 0.18, rear_z + 0.25), (0.70, 0.14, 0.14), "utility", frame)
        if lod == "LOD0":
            for index in (-1, 1):
                _box(ctx, lod, f"{cradle}__EnergyContact_{index}", (connector_x, connector_y + index * 0.14, rear_z + 0.48), (0.12, 0.10, 0.28), "warm_grey", frame)

        # Offset physical alignment pin and arrow-shaped -Z tip.
        pin_y = hy + 0.24
        _box(ctx, lod, f"{cradle}__AlignmentPin", (0, pin_y, 0.30), (0.16, 0.16, 1.55), "warm_grey", frame)
        _box(ctx, lod, f"{cradle}__AlignmentRearBlock", (0, pin_y, 1.0), (0.32, 0.28, 0.30), "dark_steel", frame)
        _loft(ctx, lod, f"{cradle}__AlignmentForwardTip", [
            {"z": -0.95, "hx": 0.025, "hy": 0.025, "cy": pin_y, "chamfer": 0.005},
            {"z": -0.55, "hx": 0.15, "hy": 0.15, "cy": pin_y, "chamfer": 0.03},
        ], "hazard", frame)
        if kind == "External":
            _box(ctx, lod, f"{cradle}__WingSupport", (-0.85, 0, 0.85), (1.70, 0.42, 0.42), "dark_steel", frame)
    else:
        # Open slew bearing: races, teeth, roller cages and legs around a free bore.
        slew = f"SLEW__{hp_id}"
        _ring(ctx, lod, f"{slew}__BaseFlange", (0, -1.35, 0), 1.65, 1.05, 0.25, "dark_steel", frame, axis="Y", segments=12)
        _ring(ctx, lod, f"{slew}__LowerRace", (0, -0.95, 0), 1.50, 0.95, 0.35, "gunmetal", frame, axis="Y", segments=12)
        _ring(ctx, lod, f"{slew}__UpperRace", (0, -0.15, 0), 1.55, 0.95, 0.30, "warm_grey", frame, axis="Y", segments=12)
        for side_x in (-1, 1):
            for side_z in (-1, 1):
                _box(ctx, lod, f"{slew}__SupportLeg_{side_x}_{side_z}", (side_x * 0.95, -1.15, side_z * 0.95), (0.32, 0.65, 0.32), "dark_steel", frame)
        tooth_count = {"LOD0": 12, "LOD1": 8, "LOD2": 4}[lod]
        for index in range(tooth_count):
            angle = 2.0 * math.pi * index / tooth_count
            _box(ctx, lod, f"{slew}__SlewTooth_{index}", (1.58 * math.cos(angle), -0.72, 1.58 * math.sin(angle)), (0.24, 0.30, 0.38), "hazard" if index == 0 and lod == "LOD0" else "gunmetal", frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
        if lod != "LOD2":
            cage_count = 8 if lod == "LOD0" else 4
            for index in range(cage_count):
                angle = 2.0 * math.pi * index / cage_count
                _box(ctx, lod, f"{slew}__BearingCage_{index}", (1.18 * math.cos(angle), -0.52, 1.18 * math.sin(angle)), (0.26, 0.38, 0.26), "warm_grey", frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
        if lod == "LOD0":
            for index in range(8):
                angle = 2.0 * math.pi * index / 8.0
                _box(ctx, lod, f"{slew}__RaceFastener_{index}", (1.32 * math.cos(angle), -0.02, 1.32 * math.sin(angle)), (0.18, 0.14, 0.18), "warm_grey", frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
        _box(ctx, lod, f"{slew}__BearingCover", (0, -0.72, 1.55), (0.55, 0.45, 0.20), "utility", frame)


def build_standard(ctx):
    geometry = ctx.job["geometry"]
    if geometry != {
        "length": 28.0, "body_width": 10.0, "body_height": 10.0,
        "wing_span": 26.0, "wing_chord": 9.0, "tail_height": 8.0,
        "engine_radius": 1.5, "engine_length": 5.0,
    }:
        raise ValueError("Standard reference dimensions differ from the M2 catalog contract")
    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(1.6, 0.0, -1.8))
    sensor = ctx.empty("SENSOR_MAST", "assembly", parent=bridge, location=(-1.8, 6.1, 0.8))
    engines = {
        side: ctx.empty(f"ENGINE_{'R' if side > 0 else 'L'}", "assembly", location=(side * 4.0, 0.0, 12.0))
        for side in (-1, 1)
    }
    definitions = load_hardpoints(
        ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"]
    )
    labels = {
        "standard_fixed_forward": ("F0", "debug_fixed"),
        "standard_external_fixed": ("F1", "debug_fixed"),
        "standard_rotating_turret": ("T0", "debug_turret"),
    }
    frames = {}
    for definition in definitions:
        label, mat = labels[definition["id"]]
        frame = ctx.add_hardpoint(definition, label, mat)
        frames[definition["id"]] = frame
        _ellipsoid(ctx, "DEBUG", f"DEBUG__{definition['id']}__Marker", (0, 0, 0), (0.34, 0.34, 0.34), mat, frame, ctx.debug_collection, "debug", debug_label=label)
        _between(ctx, "DEBUG", f"DEBUG__{definition['id']}__DirectionArrowShaft", (0, 0, -0.25), (0, 0, -2.55), 0.075, mat, frame, collection=ctx.debug_collection, role="debug", direction="-Z", debug_label=label)
        components.loft_z(
            ctx.name(f"DEBUG__{definition['id']}__DirectionArrowHead"),
            [
                {"z": -3.15, "hx": 0.025, "hy": 0.025, "chamfer": 0.005},
                {"z": -2.55, "hx": 0.24, "hy": 0.24, "chamfer": 0.04},
            ],
            ctx.materials[mat], ctx.debug_collection, frame, ctx.asset_id, "DEBUG", "debug", 0.0,
            direction="-Z", debug_label=label,
        )

    for lod in ("LOD0", "LOD1", "LOD2"):
        bevel = 0.08 if lod == "LOD0" else (0.04 if lod == "LOD1" else 0.0)
        sections = [
            {"z": -14.0, "hx": 0.65, "hy": 0.55, "cy": -0.5, "chamfer": 0.18},
            {"z": -11.5, "hx": 2.8, "hy": 1.5, "cy": -0.25, "chamfer": 0.35},
            {"z": -7.0, "hx": 4.6, "hy": 2.8, "cy": 0.0, "chamfer": 0.55},
            {"z": 2.0, "hx": 5.0, "hy": 3.2, "cy": 0.0, "chamfer": 0.65},
            {"z": 9.0, "hx": 4.8, "hy": 3.0, "cy": 0.0, "chamfer": 0.60},
            {"z": 14.0, "hx": 3.8, "hy": 2.4, "cy": 0.0, "chamfer": 0.50},
        ]
        if lod == "LOD2":
            sections = [sections[0], sections[2], sections[3], sections[-1]]
        elif lod == "LOD1":
            sections = [sections[0], sections[1], sections[2], sections[3], sections[-1]]
        _loft(ctx, lod, "HULL__MainLoft", sections, "gunmetal", hull, bevel)
        _box(ctx, lod, "HULL__KeelArmor", (0, -3.0, 1.5), (6.0, 1.4, 17.0), "olive", hull, bevel)
        _box(ctx, lod, "HULL__DorsalSpine", (0, 3.15, 3.0), (1.4, 0.45, 15.0), "dark_steel", hull, bevel)

        for side in (-1, 1):
            points = [(4, 1.5), (13, 3.0), (13, 10.5), (4, 10.5)]
            if side < 0:
                points = [(-x, z) for x, z in reversed(points)]
            _prism(ctx, lod, f"WING_{side}__Main", points, -0.4, 0.8, "olive", hull, bevel)
            _box(ctx, lod, f"WING_{side}__ArmorPanel", (side * 8.5, 0.08, 6.8), (7.5, 0.18, 5.8), "gunmetal", hull, bevel)
            _box(ctx, lod, f"WING_{side}__TipFrame", (side * 12.7, 0.0, 6.7), (0.60, 1.0, 6.5), "dark_steel", hull, bevel)
            if lod != "LOD2":
                _box(ctx, lod, f"WING_{side}__HazardTab", (side * 11.7, 0.22, 4.0), (1.4, 0.12, 0.55), "hazard", hull)
            for index in _detail_indices(lod, 3):
                z = -4.5 + index * 4.5
                _box(ctx, lod, f"HULL_{side}__SideArmor_{index}", (side * 4.88, 0.8, z), (0.35, 2.2, 3.8), "gunmetal", hull, bevel)
                _box(ctx, lod, f"HULL_{side}__TopArmor_{index}", (side * 2.4, 3.18, z + 1.0), (3.6, 0.35, 3.4), "warm_grey" if index == 1 else "gunmetal", hull, bevel)
            if lod != "LOD2":
                _box(ctx, lod, f"ACCESS_{side}__HatchFrame", (side * 5.08, -0.8, -1.5), (0.20, 1.65, 2.5), "warm_grey", hull)
                _box(ctx, lod, f"ACCESS_{side}__Hatch", (side * 5.20, -0.8, -1.5), (0.12, 1.35, 2.15), "dark_steel", hull)
            if lod == "LOD0":
                _between(ctx, lod, f"ACCESS_{side}__Handle", (side * 5.30, -0.8, -2.1), (side * 5.30, -0.8, -0.9), 0.06, "utility", hull, segments=6)

        _box(ctx, lod, "TAIL__ArmoredFin", (0, 4.0, 9.0), (0.70, 8.0, 5.5), "dark_steel", hull, bevel, rotation=Matrix.Rotation(-0.18, 4, "X"))
        if lod == "LOD0":
            for side in (-1, 1):
                _box(ctx, lod, f"TAIL__Panel_{side}", (side * 0.43, 4.5, 9.0), (0.16, 5.2, 3.6), "gunmetal", hull, 0.03)
        for side in (-1, 1):
            _engine(ctx, lod, engines[side], side)

        # Raised, offset and armored bridge with a narrow forward viewport slit.
        _box(ctx, lod, "BRIDGE__Pedestal", (0, 3.5, 0), (3.0, 1.4, 4.0), "dark_steel", bridge, bevel)
        _loft(ctx, lod, "BRIDGE__ArmoredCab", [
            {"z": -2.2, "hx": 1.5, "hy": 0.65, "cy": 5.0, "chamfer": 0.25},
            {"z": -1.4, "hx": 1.8, "hy": 0.9, "cy": 5.0, "chamfer": 0.30},
            {"z": 1.6, "hx": 1.7, "hy": 0.9, "cy": 5.0, "chamfer": 0.30},
            {"z": 2.2, "hx": 1.4, "hy": 0.7, "cy": 5.0, "chamfer": 0.25},
        ], "gunmetal", bridge, bevel)
        _box(ctx, lod, "BRIDGE__ViewportSlit", (0, 5.15, -2.24), (2.35, 0.20, 0.10), "sensor", bridge)
        _box(ctx, lod, "BRIDGE__ViewportBrow", (0, 5.46, -2.28), (2.70, 0.25, 0.28), "warm_grey", bridge, bevel)
        _box(ctx, lod, "BRIDGE__ViewportLowerArmor", (0, 4.84, -2.28), (2.65, 0.24, 0.26), "dark_steel", bridge)
        _box(ctx, lod, "BRIDGE__Roof", (0, 6.0, 0.3), (3.2, 0.25, 3.0), "olive", bridge, bevel)
        for side in (-1, 1):
            _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 1.75, 5.0, 0), (0.25, 1.4, 3.2), "dark_steel", bridge, bevel)
        if lod != "LOD2":
            _box(ctx, lod, "BRIDGE__MaintenancePanel", (0, 5.0, 2.25), (1.8, 1.0, 0.15), "utility", bridge)
            for index in _detail_indices(lod, 4):
                _box(ctx, lod, f"BRIDGE__AccessRung_{index}", (-1.80, 3.0 + index * 0.55, 0.8), (0.18, 0.12, 1.0), "warm_grey", bridge)
        if lod == "LOD0":
            for z in (0.3, 1.3):
                _between(ctx, lod, f"BRIDGE__AccessRail_{z}", (-1.88, 2.8, z), (-1.88, 5.0, z), 0.055, "warm_grey", bridge, segments=6)

        _cylinder(ctx, lod, "SENSOR__Mast", (0, 0.8, 0), 0.12, 1.6, "dark_steel", sensor, axis="Y", segments=8)
        _ellipsoid(ctx, lod, "SENSOR__Head", (0, 1.65, 0), (0.45, 0.28, 0.55), "warm_grey", sensor, segments=_segments(lod, 8), rings=4)
        _cylinder(ctx, lod, "SENSOR__Optic", (0, 1.65, -0.50), 0.22, 0.18, "sensor", sensor, segments=12)
        _between(ctx, lod, "SENSOR__Antenna", (0, 1.8, 0), (0, 2.2, 0), 0.05, "utility", sensor, segments=6)
        if lod != "LOD2":
            for side in (-1, 1):
                _box(ctx, lod, f"SENSOR__Pod_{side}", (side * 0.45, 1.55, 0), (0.25, 0.35, 0.6), "utility", sensor)

        for side in (-1, 1):
            _box(ctx, lod, f"RADIATOR_{side}__Base", (side * 5.8, 0.4, 8.5), (1.8, 0.5, 4.5), "utility", hull, bevel)
            for index in _detail_indices(lod, 5):
                _box(ctx, lod, f"RADIATOR_{side}__Fin_{index}", (side * 5.8, 1.5, 6.7 + index * 0.9), (1.6, 2.0, 0.12), "dark_steel", hull)

        for definition in definitions:
            _ship_socket(ctx, lod, frames[definition["id"]], definition)

    # Coarse collision only; no fine triangulated visible-mesh duplicate.
    _collision_box(ctx, "MainHull", (0, -0.2, 0), (10.4, 8.0, 28.4))
    for side in (-1, 1):
        _collision_box(ctx, f"Wing_{side}", (side * 8.5, -0.3, 6.0), (9.2, 1.4, 9.2))
        _collision_cylinder(ctx, f"Engine_{side}", (side * 4.0, 0, 12.0), 1.65, 5.8, "Z")
        _collision_box(ctx, f"Radiator_{side}", (side * 5.8, 1.0, 8.5), (2.0, 3.2, 4.8))
    _collision_box(ctx, "Bridge", (1.6, 4.7, -1.8), (4.2, 4.4, 5.2))
    _collision_box(ctx, "Sensor", (-0.2, 7.2, -1.0), (1.4, 3.2, 1.6))
    _collision_box(ctx, "Tail", (0, 4.0, 9.0), (1.2, 8.4, 6.0))
    _collision_box(ctx, "Socket_FixedForward", (0, -0.5, -14.25), (3.8, 3.4, 3.2))
    _collision_box(ctx, "Socket_ExternalFixed", (13.5, 0, 6.35), (3.8, 3.2, 3.4))
    _collision_box(ctx, "Socket_RotatingTurret", (-8, 0.75, 6), (3.8, 2.0, 3.8))
    ctx.design_features.extend([
        "chamfered nose and load-bearing lofted hull",
        "raised offset BRIDGE assembly with armor and narrow viewport slit",
        "two housed engine assemblies with collars, nozzle rings, struts and cooling fins",
        "modular wing armor, access hatches, handles, radiators and sensor mast",
        "two open rectangular fixed weapon cradles with guide rails, rear energy connectors and -Z alignment pins",
        "open rotating slew bearing with races, teeth, roller cages and support legs",
        "no mounted weapons and no muzzles on the ship",
        "debug markers and -Z arrows isolated in DEBUG collection and excluded from runtime exports",
    ])


def _turret_base(ctx, lod, mount, yaw, size: str):
    params = ctx.job["base"]
    radius = params["radius"]
    height = params["height"]
    segments = {"S": 12, "M": 12, "L": 12}[size]
    prefix = "TURRET_RING" if size == "L" else "BASE"
    _cylinder(ctx, lod, f"{prefix}__Pedestal", (0, height / 2, 0), radius, height, "dark_steel", mount, axis="Y", segments=segments)
    _ring(ctx, lod, f"{prefix}__RotatingCollar", (0, height - 0.02, 0), radius, radius * 0.68, 0.18, "warm_grey", mount, axis="Y", segments=segments)
    if size == "L":
        _ring(ctx, lod, "TURRET_RING__SecondRace", (0, height + 0.17, 0), radius * 0.82, radius * 0.58, 0.22, "gunmetal", mount, axis="Y", segments=segments)
    bolt_count = {"S": 6, "M": 8, "L": 12}[size]
    for index in _detail_indices(lod, bolt_count):
        angle = 2 * math.pi * index / bolt_count
        _cylinder(ctx, lod, f"{prefix}__Bolt_{index}", ((radius * 0.82) * math.cos(angle), height + 0.10, (radius * 0.82) * math.sin(angle)), 0.08 if size != "L" else 0.12, 0.14, "warm_grey", mount, axis="Y", segments=6)
    for index in _detail_indices(lod, 4 if size != "L" else 6):
        angle = 2 * math.pi * index / (4 if size != "L" else 6)
        _box(ctx, lod, f"{prefix}__Gusset_{index}", (radius * 0.72 * math.cos(angle), height * 0.55, radius * 0.72 * math.sin(angle)), (0.22, height * 0.75, 0.55), "gunmetal", mount, rotation=Matrix.Rotation(-angle, 4, "Y"))

    yaw_width = {"S": 1.5, "M": 2.0, "L": 3.4}[size]
    yaw_height = {"S": 0.5, "M": 0.7, "L": 0.9}[size]
    yaw_length = {"S": 1.8, "M": 2.4, "L": 3.4}[size]
    _box(ctx, lod, "YAW__Housing", (0, yaw_height * 0.5 + 0.05, 0.35 if size == "S" else 0.5), (yaw_width, yaw_height, yaw_length), "gunmetal", yaw, 0.05 if lod == "LOD0" else 0.0)
    trunnion_x = {"S": 0.80, "M": 1.10, "L": 1.75}[size]
    trunnion_y = ctx.job["pitch_offset"]
    trunnion_radius = {"S": 0.28, "M": 0.35, "L": 0.52}[size]
    for side in (-1, 1):
        _cylinder(ctx, lod, f"YAW__Trunnion_{side}", (side * trunnion_x, trunnion_y, 0), trunnion_radius, 0.28, "dark_steel", yaw, axis="X", segments=12)


def _emitter(ctx, lod, parent, x: float, z_front: float, z_back: float, radius: float, index: int, heavy: bool = False):
    length = z_back - z_front
    center = (z_front + z_back) * 0.5
    prefix = f"HEAVY_EMITTER_{index}" if heavy else f"EMITTER_{index}"
    _cylinder(ctx, lod, f"{prefix}__Barrel", (x, 0, center), radius, length, "dark_steel", parent, segments=12 if not heavy else 16)
    _ring(ctx, lod, f"{prefix}__MuzzleCollar", (x, 0, z_front + 0.08), radius * 1.25, radius * 0.62, 0.16, "warm_grey", parent, segments=12 if not heavy else 16)
    _cylinder(ctx, lod, f"{prefix}__PulseCore", (x, 0, z_front + 0.03), radius * 0.50, 0.06, "engine", parent, segments=12)
    _ring(ctx, lod, f"{prefix}__RecoilSleeve", (x, 0, z_back - 0.35), radius * 1.42, radius * 1.02, 0.70, "gunmetal", parent, segments=12)


def build_turret(ctx):
    size = ctx.job["size"]
    geometry = ctx.job["geometry"]
    body = geometry["body_dimensions"]
    mount = ctx.empty("Mount", "mount", mount_type="RotatingTurret", canonical_forward="-Z", transform_source="asset_graybox_geometry")
    ctx.register_collision_parent(mount)
    yaw = ctx.add_pivot("PIVOT_YAW", "pivot_yaw", mount, (0, ctx.job["base"]["height"], 0), ctx.job["rig"]["yaw"])
    pitch = ctx.add_pivot("PIVOT_PITCH", "pivot_pitch", yaw, (0, ctx.job["pitch_offset"], 0), ctx.job["rig"]["pitch"])

    for lod in ("LOD0", "LOD1", "LOD2"):
        _turret_base(ctx, lod, mount, yaw, size)
        if size == "S":
            _loft(ctx, lod, "EMITTER_0__CompactHousing", [
                {"z": -2.5, "hx": 0.45, "hy": 0.45, "chamfer": 0.15},
                {"z": -1.8, "hx": 0.60, "hy": 0.60, "chamfer": 0.18},
                {"z": 1.8, "hx": 0.60, "hy": 0.60, "chamfer": 0.18},
                {"z": 2.5, "hx": 0.45, "hy": 0.45, "chamfer": 0.15},
            ], "gunmetal", pitch, 0.04 if lod == "LOD0" else 0.0)
            _emitter(ctx, lod, pitch, 0, -2.5, -1.8, 0.38, 0)
            _box(ctx, lod, "EMITTER_0__RearCapacitor", (0, 0.75, 1.2), (0.8, 0.5, 1.8), "dark_steel", pitch, 0.04)
            _box(ctx, lod, "EMITTER_0__TopSensor", (0, 0.72, -0.8), (0.35, 0.25, 0.8), "sensor", pitch)
            for side in (-1, 1):
                for index in _detail_indices(lod, 3):
                    _box(ctx, lod, f"EMITTER_0__CoolingFin_{side}_{index}", (side * 0.65, 0, -0.2 + index * 0.8), (0.18, 0.9, 0.16), "warm_grey", pitch)
            muzzle_positions = ctx.job["muzzle_positions"]

        elif size == "M":
            _loft(ctx, lod, "MANTLET__ArmoredHousing", [
                {"z": -2.4, "hx": 0.90, "hy": 0.70, "chamfer": 0.22},
                {"z": -1.6, "hx": 1.25, "hy": 0.85, "chamfer": 0.28},
                {"z": 1.8, "hx": 0.90, "hy": 0.70, "chamfer": 0.22},
                {"z": 2.4, "hx": 0.75, "hy": 0.60, "chamfer": 0.20},
            ], "gunmetal", pitch, 0.05 if lod == "LOD0" else 0.0)
            _box(ctx, lod, "MANTLET__FrontPlate", (0, 0, -2.15), (2.35, 1.55, 0.35), "dark_steel", pitch, 0.05)
            for index, x in enumerate((-0.45, 0.45)):
                _emitter(ctx, lod, pitch, x, -4.4, -2.4, 0.30, index)
                _cylinder(ctx, lod, f"RECOIL__Rod_{index}", (x, 0.55, 1.90), 0.12, 2.8, "warm_grey", pitch, segments=8)
            _box(ctx, lod, "RECOIL__RearBridge", (0, 0.55, 3.25), (1.6, 0.35, 0.35), "dark_steel", pitch)
            _box(ctx, lod, "MANTLET__TopSensor", (0, 0.85, -1.5), (0.35, 0.25, 0.8), "sensor", pitch)
            for side in (-1, 1):
                _between(ctx, lod, f"ENERGY_FEED__Conduit_{side}", (side * 1.25, -0.25, 1.8), (side * 0.75, -0.25, -1.4), 0.14, "utility", pitch, segments=8)
                _box(ctx, lod, f"ENERGY_FEED__Capacitor_{side}", (side * 0.85, -0.55, 1.4), (0.55, 0.55, 1.8), "dark_steel", pitch, 0.04)
            muzzle_positions = ctx.job["muzzle_positions"]

        else:
            # Wide rectangular 2x2 heavy projector, not a scaled single barrel.
            _loft(ctx, lod, "HEAVY_PROJECTOR__ArmoredHousing", [
                {"z": -3.0, "hx": 1.55, "hy": 1.05, "chamfer": 0.28},
                {"z": -2.2, "hx": 1.70, "hy": 1.20, "chamfer": 0.32},
                {"z": 2.2, "hx": 1.125, "hy": 0.875, "chamfer": 0.30},
                {"z": 3.0, "hx": 0.95, "hy": 0.75, "chamfer": 0.25},
            ], "gunmetal", pitch, 0.05 if lod == "LOD0" else 0.0)
            _box(ctx, lod, "HEAVY_PROJECTOR__FrontMantlet", (0, 0, -2.85), (3.35, 2.15, 0.45), "dark_steel", pitch, 0.05 if lod == "LOD0" else 0.0)
            for side in (-1, 1):
                _box(ctx, lod, f"MANTLET__ReinforcedCheek_{side}", (side * 1.65, 0, -1.90), (0.35, 2.20, 2.20), "gunmetal", pitch, 0.04 if lod == "LOD0" else 0.0)
                _box(ctx, lod, f"MANTLET__TopBottomArmor_{side}", (0, side * 1.15, -1.90), (3.20, 0.25, 2.20), "dark_steel", pitch)

                # Independent left/right recoil modules.
                _box(ctx, lod, f"RECOIL__Rail_{side}", (side * 1.25, 0.85, 1.40), (0.28, 0.28, 4.20), "warm_grey", pitch)
                _cylinder(ctx, lod, f"RECOIL__HeavyCylinder_{side}", (side * 1.25, 0.85, 1.60), 0.24, 4.0, "dark_steel", pitch, segments=8)
                _box(ctx, lod, f"RECOIL__SeparateRearBridge_{side}", (side * 1.25, 0.85, 3.55), (0.65, 0.55, 0.45), "dark_steel", pitch)
                if lod != "LOD2":
                    _cylinder(ctx, lod, f"RECOIL__LowerDamper_{side}", (side * 0.65, -0.95, 1.40), 0.22, 3.40, "dark_steel", pitch, segments=8)

                # Separate energy banks feeding the two cores on each side.
                banks = (-1, 1) if lod != "LOD2" else (0,)
                for bank in banks:
                    _between(ctx, lod, f"ENERGY_FEED__Conduit_{side}_{bank}", (side * 1.85, bank * 0.55, 2.80), (side * 1.25, bank * 0.55, -1.80), 0.16, "utility", pitch, segments=6)
                _box(ctx, lod, f"ENERGY_FEED__Capacitor_{side}", (side * 1.55, 0, 1.80), (0.75, 1.65, 2.40), "dark_steel", pitch, 0.04 if lod == "LOD0" else 0.0)
                _box(ctx, lod, f"ENERGY_FEED__CoreBank_{side}", (side * 1.15, 0, -2.75), (0.35, 1.85, 0.55), "utility", pitch)
                _box(ctx, lod, f"ENERGY_FEED__StatusStrip_{side}", (side * 1.94, 0, 1.80), (0.06, 0.25, 1.20), "engine", pitch)
                for index in _detail_indices(lod, 3):
                    _box(ctx, lod, f"HEAVY_PROJECTOR__CoolingFin_{side}_{index}", (side * 1.25, 0, -0.80 + index * 1.20), (0.25, 1.40, 0.18), "warm_grey", pitch)

            for index, (x, y, z_front) in enumerate(ctx.job["muzzle_positions"]):
                prefix = f"PROJECTOR_CORE_{index}"
                _box(ctx, lod, f"{prefix}__Cassette", (x, y, -4.10), (0.95, 0.78, 2.20), "dark_steel", pitch, 0.03 if lod == "LOD0" else 0.0)
                if lod != "LOD2":
                    _box(ctx, lod, f"{prefix}__RecoilSleeve", (x, y, -3.35), (1.05, 0.88, 0.65), "gunmetal", pitch)
                    _box(ctx, lod, f"{prefix}__InnerEmitter", (x, y, -5.20), (0.60, 0.46, 0.45), "dark_steel", pitch)
                _rectangular_frame(ctx, lod, f"{prefix}__MuzzleFrame", pitch, 0.475, 0.39, z_front, 0.12, 0.18, "warm_grey", center_x=x, center_y=y)
                _box(ctx, lod, f"{prefix}__PulseCore", (x, y, z_front + 0.03), (0.42, 0.30, 0.06), "engine", pitch)
            muzzle_positions = ctx.job["muzzle_positions"]

    for index, position in enumerate(muzzle_positions):
        muzzle = ctx.add_muzzle(f"MUZZLE_{ctx.asset_id}_{index}", pitch, position)
        _ellipsoid(ctx, "DEBUG", f"DEBUG__{muzzle.name}__Marker", (0, 0, 0), (0.12, 0.12, 0.12), "debug_fixed", muzzle, ctx.debug_collection, "debug")
    for pivot, rig in ((yaw, ctx.job["rig"]["yaw"]), (pitch, ctx.job["rig"]["pitch"])):
        axis = Vector(rig["axis"])
        _between(ctx, "DEBUG", f"DEBUG__{pivot.name}__Axis", (0, 0, 0), axis * 1.2, 0.045, "debug_turret", pivot, collection=ctx.debug_collection, role="debug")

    base_radius = ctx.job["base"]["radius"]
    base_height = ctx.job["base"]["height"]
    _collision_cylinder(ctx, "Base", (0, base_height / 2, 0), base_radius * 1.25, base_height + 0.25, "Y", mount, 12)
    yaw_width = {"S": 1.7, "M": 2.3, "L": 3.8}[size]
    _collision_box(ctx, "YawHousing", (0, ctx.job["pitch_offset"] * 0.55, 0.4), (yaw_width, ctx.job["pitch_offset"] * 1.15, {"S": 2.1, "M": 2.8, "L": 3.8}[size]), yaw)
    if size == "S":
        _collision_box(ctx, "CompactEmitter", (0, 0.15, 0), (1.7, 2.3, 5.2), pitch)
    elif size == "M":
        _collision_box(ctx, "MantletAndFeeds", (0, 0, 0.4), (3.6, 2.6, 5.4), pitch)
        for index, x in enumerate((-0.45, 0.45)):
            _collision_cylinder(ctx, f"Emitter_{index}", (x, 0, -3.4), 0.46, 2.2, "Z", pitch, 8)
        _collision_box(ctx, "Recoil", (0, 0.55, 2.0), (2.0, 1.4, 3.2), pitch)
    else:
        _collision_box(ctx, "HeavyMantletAndFeeds", (0, 0, 0.3), (4.6, 3.2, 6.4), pitch)
        for index, (x, y, z_front) in enumerate(ctx.job["muzzle_positions"]):
            _collision_box(ctx, f"ProjectorCore_{index}", (x, y, -4.25), (1.12, 0.96, 2.70), pitch)
        _collision_box(ctx, "HeavyRecoil", (0, 0.2, 2.0), (3.4, 3.2, 3.8), pitch)
    ctx.design_features.extend(ctx.job.get("design_features", []))


def build_comparison(contexts):
    """Preview-only S/M/L instances at one shared scale; never saved or exported."""
    roots = [ctx.root for ctx in contexts]
    return roots


BUILDERS = {
    "standard_ship": build_standard,
    "pulse_turret": build_turret,
}
