"""Reference-only geometry builders.  Other asset groups own disjoint builders."""
from __future__ import annotations

import math

import bpy
from mathutils import Matrix, Vector

import components
import weapon_kit as wk
from simulation import load_hardpoints


def _segments(lod: str, full: int) -> int:
    if lod == "LOD0":
        return min(full, 10)
    if lod == "LOD1":
        return 6
    return 5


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
            _box(ctx, lod, f"ENGINE_{side}__CoolingFin_{sign}_{index}", (sign * 1.38, 0, z), (0.30, 1.8, 0.18), "warm_grey", parent)


def _rectangular_frame(ctx, lod, name, parent, hx, hy, z, bar, depth, mat, center_x=0.0, center_y=0.0):
    """Open rectangular frame; the center always remains free of geometry."""
    for side in (-1, 1):
        _box(ctx, lod, f"{name}__Side_{side}", (center_x + side * hx, center_y, z), (bar, 2 * hy + bar, depth), mat, parent)
        _box(ctx, lod, f"{name}__TopBottom_{side}", (center_x, center_y + side * hy, z), (2 * hx + bar, bar, depth), mat, parent)


def _ship_socket(ctx, lod, frame, definition):
    """Closed hull fairings around the unchanged simulation frame.

    The opening remains free of geometry.  Structural panels overlap one another
    and the base hull; no external cradle, support leg or raised bolt-on ring is
    used.  All physical turret parts stay at or below the local frame plane Y=0.
    """
    hp_id = definition["id"]
    kind = definition["hardpoint_type"]
    if kind in ("FixedForward", "External"):
        hx = 0.68 if kind == "FixedForward" else 0.72
        hy = 0.44 if kind == "FixedForward" else 0.48
        front_z, rear_z = (-0.20, 1.45) if kind == "FixedForward" else (0.14, 1.25)
        middle_z = (front_z + rear_z) * 0.5
        cradle = f"CRADLE__{hp_id}"
        section_z = (front_z - 0.20, middle_z, rear_z + 0.25)

        def lod_sections(sections):
            return [sections[0], sections[-1]] if lod == "LOD2" else sections

        # Thin closed panels follow the nose/wing material and contour.  Only
        # the internal frame carries a contrasting functional colour.
        fairing_mat = "gunmetal" if kind == "FixedForward" else "olive"
        for side in (-1, 1):
            sections = [
                {"z": z, "hx": panel_hx, "hy": hy + panel_hy, "cx": side * (hx + 0.12), "cy": 0.0, "chamfer": 0.08}
                for z, panel_hx, panel_hy in zip(section_z, (0.20, 0.28, 0.22), (0.10, 0.16, 0.12))
            ]
            _loft(ctx, lod, f"{cradle}__FairingPanel_Side_{side}", lod_sections(sections), fairing_mat, frame)
            sections = [
                {"z": z, "hx": hx + panel_hx, "hy": panel_hy, "cx": 0.0, "cy": side * (hy + center_y), "chamfer": 0.06}
                for z, panel_hx, panel_hy, center_y in zip(
                    section_z, (0.20, 0.28, 0.24), (0.16, 0.20, 0.16), (0.08, 0.10, 0.08)
                )
            ]
            _loft(ctx, lod, f"{cradle}__FairingPanel_TopBottom_{side}", lod_sections(sections), fairing_mat, frame)

        _rectangular_frame(ctx, lod, f"{cradle}__FrontFrame", frame, hx, hy, front_z, 0.14, 0.22, "warm_grey")
        if lod != "LOD2":
            _rectangular_frame(ctx, lod, f"{cradle}__RearFrame", frame, hx + 0.06, hy + 0.06, rear_z, 0.16, 0.20, "dark_steel")
        _box(ctx, lod, f"{cradle}__RecessBackplate", (0, 0, rear_z + 0.18),
             (2 * hx - 0.10, 2 * hy - 0.10, 0.20), "dark_steel", frame)
        if lod != "LOD2":
            for side in (-1, 1):
                _box(ctx, lod, f"{cradle}__GuideRail_{side}", (side * hx, 0, middle_z),
                     (0.14, 0.20, rear_z - front_z + 0.20), "warm_grey", frame)
        if lod == "LOD0":
            for side_x in (-1, 1):
                for side_y in (-1, 1):
                    _box(ctx, lod, f"{cradle}__LongitudinalRail_{side_x}_{side_y}",
                         (side_x * hx, side_y * hy, middle_z),
                         (0.12, 0.12, rear_z - front_z + 0.30), "gunmetal", frame)

        _box(ctx, lod, f"{cradle}__RearEnergyConnector", (hx - 0.16, -hy * 0.30, rear_z + 0.06),
             (0.38, 0.32, 0.40), "utility", frame)
        if lod != "LOD2":
            _box(ctx, lod, f"{cradle}__AlignmentPin", (0, hy - 0.08, middle_z),
                 (0.12, 0.12, rear_z - front_z + 0.40), "warm_grey", frame)

        if kind == "External":
            # The exact Rust frame is on the wingtip (X=13.5).  A closed root
            # fairing grows inward to the existing wing instead of moving it.
            side = 1 if definition["local_position"][0] >= 0.0 else -1
            sections = [
                {"z": z, "hx": panel_hx, "hy": 0.55, "cx": -side * 1.45, "cy": -0.15, "chamfer": 0.16}
                for z, panel_hx in zip(section_z, (0.46, 0.60, 0.50))
            ]
            _loft(ctx, lod, f"{cradle}__WingRootFairing", sections, "gunmetal", frame)
    else:
        slew = f"SLEW__{hp_id}"
        # A thick annular hull fairing reaches from the base hull to a flush
        # dorsal panel.  Races and teeth sit inside its central recess at Y<0.
        _ring(ctx, lod, f"{slew}__DorsalFairing", (0, -0.455, 0), 2.10, 1.22, 0.55,
              "gunmetal", frame, axis="Y", segments=10)
        _ring(ctx, lod, f"{slew}__DorsalPanel", (0, -0.09, 0), 2.10, 1.22, 0.18,
              "warm_grey", frame, axis="Y", segments=10)
        _ring(ctx, lod, f"{slew}__BaseFlange", (0, -0.78, 0), 1.46, 0.90, 0.30,
              "gunmetal", frame, axis="Y", segments=10)
        _ring(ctx, lod, f"{slew}__LowerRace", (0, -0.52, 0), 1.36, 0.88, 0.32,
              "dark_steel", frame, axis="Y", segments=10)
        _ring(ctx, lod, f"{slew}__UpperRace", (0, -0.25, 0), 1.30, 0.86, 0.26,
              "warm_grey", frame, axis="Y", segments=10)
        if lod == "LOD0":
            for index in range(8):
                angle = 2.0 * math.pi * index / 8.0
                _box(ctx, lod, f"{slew}__SlewTooth_{index}",
                     (1.12 * math.cos(angle), -0.20, 1.12 * math.sin(angle)),
                     (0.18, 0.22, 0.22), "hazard" if index == 0 else "gunmetal",
                     frame, rotation=Matrix.Rotation(-angle, 4, "Y"))
        if lod != "LOD2":
            _box(ctx, lod, f"{slew}__BearingCover", (0, -0.30, 1.15),
                 (0.42, 0.30, 0.18), "utility", frame)


def build_standard(ctx):
    geometry = ctx.job["geometry"]
    if geometry != {
        "length": 28.0, "body_width": 10.0, "body_height": 10.0,
        "wing_span": 26.0, "wing_chord": 9.0, "tail_height": 8.0,
        "engine_radius": 1.5, "engine_length": 5.0,
    }:
        raise ValueError("Standard reference dimensions differ from the M2 catalog contract")
    hull = ctx.empty("HULL", "assembly")
    bridge = ctx.empty("BRIDGE", "assembly", location=(0.0, 0.0, -2.0))
    sensor = ctx.empty("SENSOR_MAST", "assembly", parent=bridge, location=(0.0, 4.5, 1.0))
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
        bevel = 0.0
        sections = [
            {"z": -14.0, "hx": 1.05, "hy": 0.72, "cy": -0.45, "chamfer": 0.24},
            {"z": -11.2, "hx": 2.85, "hy": 1.55, "cy": -0.25, "chamfer": 0.38},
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
            # Swept arrow wing-root strake replacing the blocky rectangle wing.
            points = [(3.8, -1.5), (12.8, 4.2), (13.0, 9.8), (4.0, 11.2)]
            if side < 0:
                points = [(-x, z) for x, z in reversed(points)]
            _prism(ctx, lod, f"WING_{side}__Main", points, -0.35, 0.72, "olive", hull, bevel)
            _box(ctx, lod, f"WING_{side}__ArmorPanel", (side * 8.2, 0.08, 6.8), (6.6, 0.16, 4.6), "gunmetal", hull, bevel)
            _box(ctx, lod, f"WING_{side}__TipFrame", (side * 12.7, 0.0, 7.0), (0.55, 0.90, 5.4), "dark_steel", hull, bevel)
            # Swept intake cowling flanking the forward hull for a sharper silhouette.
            _loft(ctx, lod, f"HULL_{side}__IntakeCowling", [
                {"z": -6.8, "hx": 0.65, "hy": 0.55, "cx": side * 4.55, "cy": 0.65, "chamfer": 0.18},
                {"z": -2.5, "hx": 0.85, "hy": 0.72, "cx": side * 4.85, "cy": 0.75, "chamfer": 0.22},
                {"z": 3.5, "hx": 0.72, "hy": 0.62, "cx": side * 4.70, "cy": 0.70, "chamfer": 0.20},
            ], "dark_steel", hull, bevel * 0.5)
            if lod != "LOD2":
                _box(ctx, lod, f"WING_{side}__HazardTab", (side * 11.6, 0.22, 4.6), (1.3, 0.12, 0.50), "hazard", hull)
            for index in _detail_indices(lod, 3):
                z = -4.5 + index * 4.5
                _box(ctx, lod, f"HULL_{side}__SideArmor_{index}", (side * 4.88, 0.8, z), (0.35, 2.2, 3.8), "gunmetal", hull, bevel)
                if index != 2:
                    _box(ctx, lod, f"HULL_{side}__TopArmor_{index}", (side * 2.55, 3.18, z + 0.6), (3.1, 0.30, 3.0), "warm_grey" if index == 1 else "gunmetal", hull, bevel)
            if lod != "LOD2":
                _box(ctx, lod, f"ACCESS_{side}__HatchFrame", (side * 5.08, -0.8, -1.5), (0.20, 1.65, 2.5), "warm_grey", hull)
                _box(ctx, lod, f"ACCESS_{side}__Hatch", (side * 5.20, -0.8, -1.5), (0.12, 1.35, 2.15), "dark_steel", hull)
            if lod == "LOD0":
                _between(ctx, lod, f"ACCESS_{side}__Handle", (side * 5.30, -0.8, -2.1), (side * 5.30, -0.8, -0.9), 0.06, "utility", hull, segments=6)

        # Swept, lower tactical stabilizer fin (replaces tall slab).
        _loft(ctx, lod, "TAIL__ArmoredFin", [
            {"z": 6.4, "hx": 0.30, "hy": 0.45, "cy": 3.45, "chamfer": 0.08},
            {"z": 9.6, "hx": 0.36, "hy": 1.85, "cy": 4.75, "chamfer": 0.10},
            {"z": 13.0, "hx": 0.26, "hy": 2.25, "cy": 5.20, "chamfer": 0.08},
            {"z": 13.8, "hx": 0.18, "hy": 1.50, "cy": 4.85, "chamfer": 0.06},
        ], "dark_steel", hull, bevel)
        if lod == "LOD0":
            for side in (-1, 1):
                _box(ctx, lod, f"TAIL__Panel_{side}", (side * 0.34, 4.75, 11.2), (0.12, 2.8, 3.0), "gunmetal", hull)
        for side in (-1, 1):
            _engine(ctx, lod, engines[side], side)

        # Compact, centered armored bridge integrated cleanly into the medium hull.
        _box(ctx, lod, "BRIDGE__Pedestal", (0, 3.15, 0), (2.4, 0.8, 3.6), "dark_steel", bridge, bevel)
        _loft(ctx, lod, "BRIDGE__ArmoredCab", [
            {"z": -2.0, "hx": 1.25, "hy": 0.48, "cy": 4.05, "chamfer": 0.20},
            {"z": -1.2, "hx": 1.50, "hy": 0.65, "cy": 4.05, "chamfer": 0.24},
            {"z": 1.4, "hx": 1.45, "hy": 0.65, "cy": 4.05, "chamfer": 0.24},
            {"z": 2.0, "hx": 1.20, "hy": 0.50, "cy": 4.05, "chamfer": 0.20},
        ], "gunmetal", bridge, bevel)
        _box(ctx, lod, "BRIDGE__ViewportSlit", (0, 4.18, -2.04), (1.95, 0.16, 0.08), "sensor", bridge)
        _box(ctx, lod, "BRIDGE__ViewportBrow", (0, 4.40, -2.06), (2.25, 0.18, 0.22), "warm_grey", bridge, bevel)
        _box(ctx, lod, "BRIDGE__ViewportLowerArmor", (0, 3.94, -2.06), (2.20, 0.16, 0.20), "dark_steel", bridge)
        _box(ctx, lod, "BRIDGE__Roof", (0, 4.76, 0.2), (2.6, 0.20, 2.8), "olive", bridge, bevel)
        for side in (-1, 1):
            _box(ctx, lod, f"BRIDGE__Cheek_{side}", (side * 1.48, 4.05, 0), (0.20, 1.0, 2.8), "dark_steel", bridge, bevel)
        if lod != "LOD2":
            _box(ctx, lod, "BRIDGE__MaintenancePanel", (0, 4.05, 2.05), (1.4, 0.75, 0.12), "utility", bridge)
            for index in _detail_indices(lod, 3):
                _box(ctx, lod, f"BRIDGE__AccessRung_{index}", (-1.25, 3.15 + index * 0.45, 0.7), (0.14, 0.10, 0.85), "warm_grey", bridge)
        if lod == "LOD0":
            for z in (0.3, 1.1):
                _between(ctx, lod, f"BRIDGE__AccessRail_{z}", (-1.30, 3.0, z), (-1.30, 4.4, z), 0.045, "warm_grey", bridge, segments=6)

        _cylinder(ctx, lod, "SENSOR__Mast", (0, 0.42, 0), 0.14, 0.72, "dark_steel", sensor, axis="Y", segments=8)
        _ellipsoid(ctx, lod, "SENSOR__Head", (0, 0.88, 0), (0.42, 0.22, 0.52), "warm_grey", sensor, segments=_segments(lod, 8), rings=4)
        _cylinder(ctx, lod, "SENSOR__Optic", (0, 0.88, -0.46), 0.18, 0.14, "sensor", sensor, segments=12)
        _between(ctx, lod, "SENSOR__Antenna", (0, 1.00, 0), (0, 1.35, 0), 0.045, "utility", sensor, segments=6)
        if lod != "LOD2":
            for side in (-1, 1):
                _box(ctx, lod, f"SENSOR__Pod_{side}", (side * 0.40, 0.82, 0), (0.22, 0.26, 0.52), "utility", sensor)

        for side in (-1, 1):
            _box(ctx, lod, f"RADIATOR_{side}__Base", (side * 5.8, 0.4, 8.5), (1.8, 0.5, 4.5), "utility", hull, bevel)
            for index in _detail_indices(lod, 5):
                _box(ctx, lod, f"RADIATOR_{side}__Fin_{index}", (side * 5.8, 1.5, 6.7 + index * 0.9), (1.6, 2.0, 0.12), "dark_steel", hull)

        for definition in definitions:
            _ship_socket(ctx, lod, frames[definition["id"]], definition)

    # Coarse collision strictly enveloping all LOD0 visible geometry.
    _collision_box(ctx, "MainHull", (0, 0.0, 0.0), (11.6, 8.0, 29.0))
    for side in (-1, 1):
        _collision_box(ctx, f"Wing_{side}", (side * 8.6, 0.0, 5.5), (9.8, 1.8, 13.6))
        _collision_cylinder(ctx, f"Engine_{side}", (side * 4.0, 0, 12.2), 1.85, 6.2, "Z")
        _collision_box(ctx, f"Radiator_{side}", (side * 5.8, 1.2, 8.5), (2.2, 3.4, 5.0))
    _collision_box(ctx, "Bridge", (0.0, 4.0, -2.0), (3.6, 2.6, 4.8))
    _collision_box(ctx, "Sensor", (0.0, 5.5, -1.0), (1.6, 2.6, 1.8))
    _collision_box(ctx, "Tail", (0, 5.0, 10.2), (1.4, 5.4, 8.0))
    _collision_box(ctx, "Socket_FixedForward", (0, -0.5, -13.3), (2.2, 1.8, 2.2))
    _collision_box(ctx, "Socket_ExternalFixed", (13.3, 0, 6.6), (2.6, 1.8, 2.2))
    _collision_box(ctx, "Socket_RotatingTurret", (0.0, 3.35, 4.0), (3.8, 1.8, 3.8))
    ctx.design_features.extend([
        "chamfered nose and load-bearing lofted hull",
        "raised offset BRIDGE assembly with armor and narrow viewport slit",
        "two housed engine assemblies with collars, nozzle rings, struts and cooling fins",
        "modular wing armor, access hatches, handles, radiators and sensor mast",
        "closed chamfered fixed bays recessed into the nose and exact wingtip frame, with internal guides, rear energy connectors and alignment pins",
        "recessed dorsal slew bearing with a closed hull fairing, flush panel, internal races and teeth; no support legs or external ring",
        "non-destructive frame-local recess cutters retained only in CONSTRUCTION and excluded from runtime exports",
        "no mounted weapons and no muzzles on the ship",
        "debug markers and -Z arrows isolated in DEBUG collection and excluded from runtime exports",
    ])


def _turret_base(ctx, lod, mount, yaw, size: str):
    params = ctx.job["base"]
    radius = params["radius"]
    height = params["height"]
    pitch_offset = ctx.job["pitch_offset"]
    prefix = "TURRET_RING" if size == "L" else "BASE"

    wk.cyl(ctx, lod, f"{prefix}__Pedestal", (0.0, height * 0.45, 0.0),
           radius * 1.02, height * 0.90, "dark_steel", mount, axis="Y", segments=10)
    if lod != "LOD2":
        wk.ring(ctx, lod, f"{prefix}__RotatingCollar", (0.0, height * 0.96, 0.0),
                radius * 0.96, radius * 0.68, 0.18, "warm_grey", mount, axis="Y", segments=10)
    if size == "L" and lod == "LOD0":
        wk.ring(ctx, lod, "TURRET_RING__SecondRace", (0.0, height + 0.16, 0.0),
                radius * 0.84, radius * 0.60, 0.18, "gunmetal", mount, axis="Y", segments=10)

    if size == "S":
        # Low-profile cupola collar (Kalotten-Kanzel)
        wk.cyl(ctx, lod, "YAW__CupolaCollar", (0.0, pitch_offset * 0.36, 0.0),
               radius * 0.78, pitch_offset * 0.68, "gunmetal", yaw, axis="Y", segments=10)
    elif size == "M":
        # Open fork yoke mount (Gabel-Wiegenturm)
        wk.cyl(ctx, lod, "YAW__Hub", (0.0, pitch_offset * 0.24, 0.0),
               radius * 0.66, pitch_offset * 0.46, "gunmetal", yaw, axis="Y", segments=8)
        for side in (-1, 1):
            wk.box(ctx, lod, f"YAW__ForkArm_{side}", (side * 1.08, pitch_offset * 0.68, 0.05),
                   (0.28, pitch_offset * 1.02, 0.85), "dark_steel", yaw)
            if lod != "LOD2":
                wk.cyl(ctx, lod, f"YAW__Trunnion_{side}", (side * 1.24, pitch_offset, 0.0),
                       0.30, 0.22, "warm_grey", yaw, axis="X", segments=8)
            if lod == "LOD0":
                wk.between(ctx, lod, f"YAW__ElevPiston_{side}",
                           (side * 0.82, pitch_offset * 0.24, -0.58),
                           (side * 0.96, pitch_offset * 0.96, -0.10), 0.07, "warm_grey", yaw, segments=6)
    else:
        # Heavy casemate turret ring & armored skirt
        wk.cyl(ctx, lod, "YAW__CasemateNeck", (0.0, pitch_offset * 0.34, 0.15),
               radius * 0.78, pitch_offset * 0.68, "gunmetal", yaw, axis="Y", segments=10)
        if lod != "LOD2":
            for side in (-1, 1):
                wk.box(ctx, lod, f"YAW__Trunnion_{side}", (side * 1.65, pitch_offset * 0.82, 0.0),
                       (0.38, pitch_offset * 0.78, 1.10), "dark_steel", yaw)


def build_turret(ctx):
    size = ctx.job["size"]
    mount = ctx.empty("Mount", "mount", mount_type="RotatingTurret", canonical_forward="-Z", transform_source="asset_graybox_geometry")
    ctx.register_collision_parent(mount)
    yaw = ctx.add_pivot("PIVOT_YAW", "pivot_yaw", mount, (0, ctx.job["base"]["height"], 0), ctx.job["rig"]["yaw"])
    pitch = ctx.add_pivot("PIVOT_PITCH", "pivot_pitch", yaw, (0, ctx.job["pitch_offset"], 0), ctx.job["rig"]["pitch"])
    muzzle_positions = ctx.job["muzzle_positions"]

    for lod in ("LOD0", "LOD1", "LOD2"):
        _turret_base(ctx, lod, mount, yaw, size)

        if size == "S":
            # S/H70: Faceted armored dome cupola (Kalotten-Kanzel) with flush recessed pulse snout.
            sections = [
                {"z": -2.42, "hx": 0.42, "hy": 0.30, "cy": 0.0, "chamfer": 0.14},
                {"z": -1.55, "hx": 0.92, "hy": 0.56, "cy": 0.06, "chamfer": 0.34},
                {"z": 0.20, "hx": 1.06, "hy": 0.64, "cy": 0.08, "chamfer": 0.40},
                {"z": 1.65, "hx": 0.84, "hy": 0.52, "cy": 0.04, "chamfer": 0.30},
                {"z": 2.25, "hx": 0.46, "hy": 0.32, "cy": 0.0, "chamfer": 0.14},
            ]
            if lod == "LOD2":
                sections = [sections[0], sections[2], sections[-1]]
            wk.loft(ctx, lod, "EMITTER_0__CompactHousing", sections, "gunmetal", pitch)
            wk.box(ctx, lod, "EMITTER_0__SnoutFrame", (0.0, 0.0, -2.36), (0.68, 0.46, 0.24), "warm_grey", pitch)
            wk.box(ctx, lod, "EMITTER_0__PulseCore", (0.0, 0.0, -2.47), (0.42, 0.24, 0.08), "engine", pitch)
            if lod != "LOD2":
                wk.box(ctx, lod, "EMITTER_0__CrownArmor", (0.0, 0.72, 0.25), (1.05, 0.18, 1.90), "olive", pitch)
                wk.w_optic_unit(ctx, lod, pitch, "EMITTER_0__Optic", (0.0, 0.86, -0.70), (0.44, 0.22, 0.56), style="pod")
            if lod == "LOD0":
                for side in (-1, 1):
                    wk.box(ctx, lod, f"EMITTER_0__CheekVent_{side}", (side * 1.02, 0.06, 0.45), (0.16, 0.44, 1.20), "dark_steel", pitch)

        elif size == "M":
            # M: Open Fork Yoke Mount (Gabel-Wiegenturm) — suspended cradle + rear counterweight capacitor + dorsal optic.
            sections = [
                {"z": -2.85, "hx": 0.88, "hy": 0.46, "cy": 0.0, "chamfer": 0.20},
                {"z": -1.40, "hx": 0.94, "hy": 0.62, "cy": 0.04, "chamfer": 0.26},
                {"z": 1.25, "hx": 0.88, "hy": 0.60, "cy": 0.04, "chamfer": 0.24},
                {"z": 2.15, "hx": 0.70, "hy": 0.48, "cy": 0.02, "chamfer": 0.18},
            ]
            if lod == "LOD2":
                sections = [sections[0], sections[1], sections[-1]]
            wk.loft(ctx, lod, "MANTLET__YokeCradle", sections, "gunmetal", pitch)
            # Rear counterweight capacitor pack (distinct rear overhang balancing the cradle).
            wk.box(ctx, lod, "ENERGY_FEED__Counterweight", (0.0, 0.12, 2.35), (1.42, 0.92, 1.15), "dark_steel", pitch)
            if lod != "LOD2":
                wk.w_capacitor_pack(ctx, lod, pitch, "ENERGY_FEED__Cap", (0.0, 0.72, 2.25), 0.30, 1.05, axis="X", mat="utility")
                wk.w_optic_unit(ctx, lod, pitch, "MANTLET__TopOptic", (0.0, 0.80, -0.75), (0.52, 0.30, 0.72), style="pod")
            # Twin cheek-recessed rectangular pulse channels (not bare round tubes).
            for index, (mx, my, mz) in enumerate(muzzle_positions):
                wk.box(ctx, lod, f"EMITTER_{index}__Shroud", (mx, my, -2.50), (0.58, 0.54, 1.38), "dark_steel", pitch)
                wk.box(ctx, lod, f"EMITTER_{index}__MuzzleRim", (mx, my, mz + 0.10), (0.54, 0.46, 0.20), "warm_grey", pitch)
                wk.box(ctx, lod, f"EMITTER_{index}__PulseCore", (mx, my, mz + 0.02), (0.34, 0.26, 0.08), "engine", pitch)
                if lod != "LOD2":
                    wk.w_recoil_unit(ctx, lod, pitch, f"RECOIL__Rod_{index}", (mx, 0.56, 0.85), 1.65, 0.10)
            if lod == "LOD0":
                wk.w_radiator_bank(ctx, lod, pitch, "MANTLET__Rad", (0.0, 0.66, 0.95), (0.88, 0.26, 1.10), fin_count=3)

        else:
            # L: Armored Naval Casemate Turret (Kasematt-Geschützturm) — sloped battleship-style house,
            # recessed 2x2 twin-tier apertures, side radiator wings, starboard fire-control radar dome.
            sections = [
                {"z": -3.45, "hx": 1.68, "hy": 0.92, "cy": 0.0, "chamfer": 0.36},
                {"z": -2.10, "hx": 2.05, "hy": 1.24, "cy": 0.12, "chamfer": 0.46},
                {"z": 1.45, "hx": 2.15, "hy": 1.28, "cy": 0.14, "chamfer": 0.48},
                {"z": 2.95, "hx": 1.65, "hy": 1.02, "cy": 0.10, "chamfer": 0.36},
            ]
            if lod == "LOD2":
                sections = [sections[0], sections[2], sections[-1]]
            wk.loft(ctx, lod, "HEAVY_PROJECTOR__ArmoredHousing", sections, "gunmetal", pitch)
            for side in (-1, 1):
                wk.box(ctx, lod, f"MANTLET__ReinforcedCheek_{side}", (side * 2.05, 0.10, -1.10),
                       (0.36, 1.85, 3.40), "olive", pitch)
                if lod != "LOD2":
                    wk.w_capacitor_pack(ctx, lod, pitch, f"ENERGY_FEED__Bank_{side}",
                                        (side * 1.75, 0.12, 2.35), 0.44, 1.55, axis="Z", mat="utility")
                    wk.w_recoil_unit(ctx, lod, pitch, f"RECOIL__Damper_{side}",
                                     (side * 1.12, 1.26, 1.15), 2.20, 0.16)
                if lod == "LOD0":
                    wk.box(ctx, lod, f"MANTLET__RadWing_{side}", (side * 2.36, 0.16, 0.65),
                           (0.24, 1.40, 2.20), "dark_steel", pitch)
                    wk.box(ctx, lod, f"ENERGY_FEED__Strip_{side}", (side * 2.26, 0.12, 2.35),
                           (0.08, 0.24, 1.10), "engine", pitch)
            # Starboard fire-control radar dome (asymmetric naval turret silhouette!).
            wk.w_optic_unit(ctx, lod, pitch, "MANTLET__FireControl", (1.28, 1.58, -0.35), (0.48, 0.42, 0.48), style="radome")
            if lod != "LOD2":
                wk.box(ctx, lod, "MANTLET__RoofArmor", (0.0, 1.44, 0.10), (2.40, 0.22, 3.20), "dark_steel", pitch)
            # 2x2 recessed armored projector apertures integrated cleanly into the sloped front face.
            for index, (mx, my, mz) in enumerate(muzzle_positions):
                prefix = f"PROJECTOR_CORE_{index}"
                wk.box(ctx, lod, f"{prefix}__Aperture", (mx, my, mz + 0.36), (0.86, 0.62, 0.72), "dark_steel", pitch)
                wk.box(ctx, lod, f"{prefix}__Frame", (mx, my, mz + 0.08), (0.80, 0.56, 0.18), "warm_grey", pitch)
                wk.box(ctx, lod, f"{prefix}__PulseCore", (mx, my, mz + 0.02), (0.50, 0.30, 0.08), "engine", pitch)

    for index, position in enumerate(muzzle_positions):
        muzzle = ctx.add_muzzle(f"MUZZLE_{ctx.asset_id}_{index}", pitch, position)
        _ellipsoid(ctx, "DEBUG", f"DEBUG__{muzzle.name}__Marker", (0, 0, 0), (0.12, 0.12, 0.12), "debug_fixed", muzzle, ctx.debug_collection, "debug")
    for pivot, rig in ((yaw, ctx.job["rig"]["yaw"]), (pitch, ctx.job["rig"]["pitch"])):
        axis = Vector(rig["axis"])
        _between(ctx, "DEBUG", f"DEBUG__{pivot.name}__Axis", (0, 0, 0), axis * 1.2, 0.045, "debug_turret", pivot, collection=ctx.debug_collection, role="debug")

    base_radius = ctx.job["base"]["radius"]
    base_height = ctx.job["base"]["height"]
    _collision_cylinder(ctx, "Base", (0, base_height / 2, 0), base_radius * 1.15, base_height + 0.2, "Y", mount, 10)
    if size == "S":
        _collision_box(ctx, "Cupola", (0, 0.20, -0.10), (2.4, 1.8, 5.1), pitch)
    elif size == "M":
        _collision_box(ctx, "YokeCradle", (0, 0.25, -0.15), (2.9, 2.0, 6.5), pitch)
    else:
        _collision_box(ctx, "CasemateHouse", (0, 0.45, -0.25), (5.2, 3.6, 7.1), pitch)
    ctx.design_features.extend(ctx.job.get("design_features", []))


def build_comparison(contexts):
    """Preview-only S/M/L instances at one shared scale; never saved or exported."""
    roots = [ctx.root for ctx in contexts]
    return roots


BUILDERS = {
    "standard_ship": build_standard,
    "pulse_turret": build_turret,
}
