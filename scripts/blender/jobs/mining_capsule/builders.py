"""Sleek closed-hull mining catamaran (`ship.concept.11.schuerfer`) and escape capsule.

Design principles (design.md §3.1 & docs/escape-capsules.md):
- Long, sleek 50u industrial catamaran (width ~17.2u, ~2.9:1 ratio), never boxy.
- Zero turret pedestals and zero stacked bridge boxes: the command bridge is an
  organic dorsal crest of `HULL__MainBody` itself, and `T0` sits recessed flush
  into the rear dorsal deck (`X = 0`) via boolean recess + dark-steel slew ring.
- Utility hardpoints `U0-U2` form a forward triangle flanking the central bow
  ore-intake channel.
- Integrated low-profile escape capsule (`SchuerferBridgeCapsule.Interface.V1`)
  recessed flush into the sloped command crest; `SEPARATED__Bulkhead` seals the
  recess flush after separation.
"""
from __future__ import annotations

import components
from job_schema import load_expectations
from simulation import load_hardpoints

LODS = ("LOD0", "LOD1", "LOD2")
CAPSULE_ORIGIN = (0.0, 4.15, -1.2)
CAPSULE_ANCHOR_DIRECTION = (0.0, 0.0, -1.0)
SEPARATION_DIRECTION = (0.0, 1.0, 0.0)


def _segments(lod: str, full: int, minimum: int = 6) -> int:
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return max(minimum, (full * 2) // 3)
    return minimum


def _loft(
    ctx,
    lod,
    name,
    sections,
    mat="gunmetal",
    parent=None,
    collection=None,
    state="both",
    bevel=0.0,
    **properties,
):
    properties["capsule_state"] = state
    return components.loft_z(
        ctx.part_name(lod, name),
        sections,
        ctx.materials[mat],
        collection or ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        role="visible",
        bevel=bevel if lod == "LOD0" else 0.0,
        **properties,
    )


def _box(
    ctx,
    lod,
    name,
    center,
    size,
    mat="gunmetal",
    parent=None,
    collection=None,
    state="both",
    role="visible",
    bevel=0.0,
    **properties,
):
    properties["capsule_state"] = state
    return components.box(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center,
        size,
        ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root,
        ctx.asset_id,
        lod,
        role=role,
        bevel=bevel if lod == "LOD0" else 0.0,
        **properties,
    )


def _cylinder(
    ctx,
    lod,
    name,
    center,
    radius,
    depth,
    mat="dark_steel",
    axis="Z",
    segments=12,
    radius_top=None,
    state="both",
    role="visible",
    parent=None,
    collection=None,
    minimum=6,
    **properties,
):
    properties["capsule_state"] = state
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center,
        radius,
        depth,
        ctx.materials.get(mat) if mat else None,
        collection or ctx.lod_collections.get(lod, ctx.collision_collection),
        parent or ctx.root,
        ctx.asset_id,
        lod,
        axis=axis,
        segments=_segments(lod, segments, minimum=minimum),
        radius_top=radius_top,
        role=role,
        **properties,
    )


def _ring(
    ctx,
    lod,
    name,
    center,
    outer,
    inner,
    depth,
    mat="dark_steel",
    axis="Y",
    segments=12,
    state="both",
    parent=None,
    collection=None,
    minimum=6,
    **properties,
):
    properties["capsule_state"] = state
    return components.ring(
        ctx.part_name(lod, name),
        center,
        outer,
        inner,
        depth,
        ctx.materials[mat],
        collection or ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        axis=axis,
        segments=_segments(lod, segments, minimum=minimum),
        **properties,
    )


def _prism(
    ctx,
    lod,
    name,
    points,
    y,
    thickness,
    mat="gunmetal",
    parent=None,
    collection=None,
    state="both",
    bevel=0.0,
    **properties,
):
    properties["capsule_state"] = state
    return components.prism_xz(
        ctx.part_name(lod, name),
        points,
        y,
        thickness,
        ctx.materials[mat],
        collection or ctx.lod_collections[lod],
        parent or ctx.root,
        ctx.asset_id,
        lod,
        role="visible",
        bevel=bevel if lod == "LOD0" else 0.0,
        **properties,
    )


def _debug_frame(ctx, frame, label: str, material: str):
    mat = ctx.materials.get(material) or ctx.materials["utility"]
    components.ellipsoid(
        ctx.name(f"DEBUG__{frame.name}__Marker"),
        (0.0, 0.0, 0.0),
        (0.32, 0.32, 0.32),
        mat,
        ctx.debug_collection,
        frame,
        ctx.asset_id,
        "DEBUG",
        segments=8,
        rings=4,
        role="debug",
        debug_label=label,
    )
    components.cylinder_between(
        ctx.name(f"DEBUG__{frame.name}__DirectionArrowShaft"),
        (0.0, 0.0, -0.25),
        (0.0, 0.0, -1.95),
        0.06,
        mat,
        ctx.debug_collection,
        frame,
        ctx.asset_id,
        "DEBUG",
        segments=6,
        role="debug",
        direction="-Z",
        debug_label=label,
    )
    components.cylinder(
        ctx.name(f"DEBUG__{frame.name}__DirectionArrowHead"),
        (0.0, 0.0, -2.10),
        0.22,
        0.42,
        mat,
        ctx.debug_collection,
        frame,
        ctx.asset_id,
        "DEBUG",
        axis="-Z",
        segments=6,
        radius_top=0.0,
        role="debug",
        direction="-Z",
        debug_label=label,
    )


def _add_capsule_anchor(ctx, parent, location):
    anchor = ctx.add_anchor(
        "escape_capsule",
        parent=parent,
        location=location,
        rotation_xyzw=(0.0, 0.0, 0.0, 1.0),
        local_direction=list(CAPSULE_ANCHOR_DIRECTION),
        anchor_type="escape_capsule",
        transform_source="catalog_proposal",
        source_path="docs/escape-capsules.md",
        catalog_proposal="SchuerferBridgeCapsule.Interface.V1",
        separation_direction=list(SEPARATION_DIRECTION),
        separation_status="preliminary_graybox_review_not_simulation",
        debug_label="E0",
        debug_material="debug_fixed",
    )
    _debug_frame(ctx, anchor, "E0", "debug_fixed")
    return anchor


def _capsule_sections(lod: str) -> list[dict]:
    """Sleek low-profile armored command pod matching the sloped bridge crest."""
    full = [
        {"z": -2.30, "cy": -0.05, "hx": 0.72, "hy": 0.34, "chamfer": 0.18},
        {"z": -1.55, "cy": 0.12, "hx": 1.32, "hy": 0.62, "chamfer": 0.32},
        {"z": -0.55, "cy": 0.24, "hx": 1.44, "hy": 0.72, "chamfer": 0.36},
        {"z": 1.10, "cy": 0.22, "hx": 1.44, "hy": 0.70, "chamfer": 0.36},
        {"z": 1.90, "cy": 0.08, "hx": 1.20, "hy": 0.56, "chamfer": 0.28},
        {"z": 2.20, "cy": -0.04, "hx": 0.92, "hy": 0.42, "chamfer": 0.20},
    ]
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return [full[i] for i in (0, 1, 2, 4, 5)]
    return [full[i] for i in (0, 2, 5)]


def build_capsule_geometry(ctx, lod: str, parent, state: str = "attached"):
    """Shared sleek armored bridge capsule (local origin = escape_capsule anchor)."""
    _loft(ctx, lod, "CAPSULE__Body", _capsule_sections(lod), mat="sand", parent=parent, state=state, bevel=0.05)

    # Flush lower Hazard-Orange separation collar.
    collar = [
        {"z": -1.95, "cy": -0.36, "hx": 1.10, "hy": 0.16, "chamfer": 0.12},
        {"z": -1.05, "cy": -0.36, "hx": 1.48, "hy": 0.18, "chamfer": 0.14},
        {"z": 1.05, "cy": -0.36, "hx": 1.48, "hy": 0.18, "chamfer": 0.14},
        {"z": 1.90, "cy": -0.36, "hx": 1.12, "hy": 0.16, "chamfer": 0.12},
    ]
    _loft(ctx, lod, "CAPSULE__Collar", collar, mat="hazard", parent=parent, state=state, bevel=0.02)

    # Sleek forward-sloping glossy tinted bridge canopy (clear of body roof, zero clipping).
    canopy = [
        {"z": -1.55, "cy": 0.68, "hx": 0.76, "hy": 0.18, "chamfer": 0.14},
        {"z": -0.85, "cy": 0.80, "hx": 1.04, "hy": 0.26, "chamfer": 0.20},
        {"z": 0.15, "cy": 0.84, "hx": 1.02, "hy": 0.24, "chamfer": 0.20},
        {"z": 0.70, "cy": 0.78, "hx": 0.84, "hy": 0.18, "chamfer": 0.15},
    ]
    _loft(ctx, lod, "CAPSULE__Canopy", canopy, mat="sensor", parent=parent, state=state, bevel=0.03)

    # Compact dorsal rescue beacon (firmly seated into capsule roof in all LODs).
    _cylinder(
        ctx,
        lod,
        "CAPSULE__Beacon",
        (0.0, 0.78, 1.00),
        0.22,
        0.38,
        mat="hazard",
        axis="Y",
        segments=8,
        radius_top=0.14,
        parent=parent,
        state=state,
    )
    if lod != "LOD2":
        for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
            _box(
                ctx,
                lod,
                f"CAPSULE__GuideRail_{label}",
                (side * 1.12, -0.45, 0.0),
                (0.18, 0.22, 3.0),
                mat="dark_steel",
                parent=parent,
                state=state,
                bevel=0.02,
            )
    if lod == "LOD0":
        for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
            _cylinder(
                ctx,
                lod,
                f"CAPSULE__Thruster{label}",
                (side * 0.62, -0.02, 2.22),
                0.24,
                0.28,
                mat="dark_steel",
                axis="Z",
                segments=6,
                radius_top=0.16,
                parent=parent,
                state=state,
            )


def _main_hull_sections(lod: str) -> list[dict]:
    """Closed 50u hull with measured mounting surfaces at the simulation frames."""
    full = [
        # Bow mounting deck is cut down to the immutable miner_utility_2 frame.
        {"z": -15.6, "cy": 1.075, "hx": 2.40, "hy": 2.10, "chamfer": 0.55},
        {"z": -12.8, "cy": 0.45, "hx": 3.45, "hy": 1.65, "chamfer": 0.85},
        # Smooth sweeping glacis climbing seamlessly into the integrated bridge crest.
        {"z": -7.5, "cy": 1.55, "hx": 4.25, "hy": 2.35, "chamfer": 1.15},
        {"z": -3.6, "cy": 1.95, "hx": 4.55, "hy": 2.55, "chamfer": 1.25},
        # Integrated elevated command deck (top Y = 4.25, capsule nestled flush at Y = 4.15).
        {"z": 1.4, "cy": 1.90, "hx": 4.55, "hy": 2.50, "chamfer": 1.25},
        # Smooth step into the flush dorsal turret deck (top Y = 3.75 at Z = 6..14, zero pedestal!).
        {"z": 4.8, "cy": 1.50, "hx": 4.45, "hy": 2.25, "chamfer": 1.10},
        {"z": 13.5, "cy": 1.50, "hx": 4.35, "hy": 2.25, "chamfer": 1.10},
        # Tapered armored engine bulkhead at the stern.
        {"z": 19.2, "cy": 1.20, "hx": 3.85, "hy": 1.85, "chamfer": 0.90},
        {"z": 22.0, "cy": 0.95, "hx": 2.85, "hy": 1.40, "chamfer": 0.65},
    ]
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return [full[i] for i in (0, 3, 4, 5, 6, 7, 8)]
    return [full[i] for i in (0, 2, 4, 5, 6, 8)]


def _prong_sections(side: float, lod: str) -> list[dict]:
    """Catamaran prongs with recessed mounting pockets at miner_utility_0/1 (Y=2.08)."""
    full = [
        {"z": -24.2, "cx": side * 4.95, "cy": 0.64, "hx": 1.05, "hy": 1.43, "chamfer": 0.35},
        {"z": -21.0, "cx": side * 5.20, "cy": 0.74, "hx": 1.65, "hy": 1.79, "chamfer": 0.52},
        {"z": -14.5, "cx": side * 5.65, "cy": 0.94, "hx": 2.15, "hy": 2.09, "chamfer": 0.65},
        {"z": -4.0, "cx": side * 6.05, "cy": 0.75, "hx": 2.35, "hy": 1.55, "chamfer": 0.72},
        {"z": 5.5, "cx": side * 5.95, "cy": 0.75, "hx": 2.25, "hy": 1.50, "chamfer": 0.70},
        {"z": 15.0, "cx": side * 5.40, "cy": 0.65, "hx": 1.85, "hy": 1.25, "chamfer": 0.55},
        {"z": 19.8, "cx": side * 4.65, "cy": 0.55, "hx": 1.25, "hy": 0.90, "chamfer": 0.38},
    ]
    if lod == "LOD0":
        return full
    if lod == "LOD1":
        return [full[i] for i in (0, 1, 2, 3, 5, 6)]
    return [full[i] for i in (0, 1, 3, 5, 6)]


def _build_turret_socket(ctx, lod: str, frame):
    """Flush recessed dorsal turret socket on X=0 (zero pedestal)."""
    prefix = f"BAY__{frame.name}"
    segments = 12 if lod == "LOD0" else 8 if lod == "LOD1" else 6
    if lod != "LOD2":
        _ring(
            ctx,
            lod,
            f"{prefix}__RecessLip",
            (0.0, -0.06, 0.0),
            1.80,
            1.56,
            0.18,
            mat="hazard",
            parent=frame,
            axis="Y",
            segments=segments,
            minimum=6,
        )
    _ring(
        ctx,
        lod,
        f"{prefix}__SlewBearing",
        (0.0, -0.34, 0.0),
        1.52,
        1.10,
        0.24,
        mat="dark_steel",
        parent=frame,
        axis="Y",
        segments=segments,
        minimum=6,
    )
    _cylinder(
        ctx,
        lod,
        f"{prefix}__BayFloor",
        (0.0, -0.52, 0.0),
        1.72,
        0.22,
        mat="dark_steel",
        parent=frame,
        axis="Y",
        segments=segments,
        minimum=6,
    )


def _build_utility_socket(ctx, lod: str, frame):
    """Recessed forward-open mining socket with its mount plane at local Y=0."""
    prefix = f"BAY__{frame.name}"
    _box(ctx, lod, f"{prefix}__Backplate", (0.0, -0.525, 0.45), (1.35, 1.05, 1.40), mat="dark_steel", parent=frame)
    _box(ctx, lod, f"{prefix}__QuickConnect", (0.0, -0.36, -0.15), (0.85, 0.62, 0.34), mat="hazard", parent=frame)
    if lod != "LOD2":
        for side, label in ((-1.0, "L"), (1.0, "R")):
            _box(
                ctx,
                lod,
                f"{prefix}__Clamp_{label}",
                (side * 0.56, -0.45, -0.09),
                (0.18, 0.90, 0.46),
                mat="utility",
                parent=frame,
            )


def _build_separated_bulkhead(ctx, lod: str):
    """Closed armored bulkhead sealing the integrated bridge recess after eject."""
    sep_collection = ctx.state_collection("separated", lod)
    ox, oy, oz = CAPSULE_ORIGIN
    _box(
        ctx,
        lod,
        "SEPARATED__Bulkhead",
        (ox, oy - 0.50, oz),
        (2.80, 0.34, 4.10),
        mat="dark_steel",
        collection=sep_collection,
        state="separated",
        bevel=0.03,
        closure_role="armored_bridge_bulkhead",
    )
    if lod != "LOD2":
        for side, label in ((-1.0, "L"), (1.0, "R")):
            _box(
                ctx,
                lod,
                f"SEPARATED__BulkheadRib_{label}",
                (ox + side * 0.95, oy - 0.36, oz),
                (0.22, 0.22, 3.60),
                mat="gunmetal",
                collection=sep_collection,
                state="separated",
            )


def _collision_box(ctx, name: str, center, size, parent=None, state: str = "both"):
    return _box(
        ctx,
        "COLLISION",
        f"COL__{ctx.asset_id}__{name}",
        center,
        size,
        mat=None,
        parent=parent,
        collection=ctx.collision_collection,
        role="collision",
        state=state,
        collision_shape="box",
        collision_size=list(size),
        collision_center=list(center),
    )


def build_mining_ship(ctx):
    """Build sleek closed-hull 50u mining catamaran with integrated bridge capsule."""
    capsule_root = ctx.empty(
        "CAPSULE",
        "capsule_assembly",
        parent=ctx.root,
        location=CAPSULE_ORIGIN,
        capsule_state="attached",
        interface_asset_id="utility.escape_capsule.schuerfer",
        interface_id="SchuerferBridgeCapsule.Interface.V1",
    )
    ctx.register_collision_parent(capsule_root)
    _add_capsule_anchor(ctx, ctx.root, CAPSULE_ORIGIN)

    for lod in LODS:
        # 1. Single continuous sculpted hull (bow intake -> elevated integrated bridge -> flush turret deck).
        _loft(ctx, lod, "HULL__MainBody", _main_hull_sections(lod), mat="gunmetal", bevel=0.06)

        # Lower armored ventral keel spanning core hull.
        if lod != "LOD2":
            keel = [
                {"z": -13.5, "cy": -0.70, "hx": 2.1, "hy": 0.45, "chamfer": 0.25},
                {"z": -2.0, "cy": -0.85, "hx": 3.4, "hy": 0.65, "chamfer": 0.35},
                {"z": 12.0, "cy": -0.85, "hx": 3.2, "hy": 0.60, "chamfer": 0.35},
                {"z": 19.5, "cy": -0.60, "hx": 2.2, "hy": 0.45, "chamfer": 0.25},
            ]
            _loft(ctx, lod, "HULL__Keel", keel, mat="dark_steel", bevel=0.03)

        # Recessed dark ore-intake ramp throat at forward center.
        _box(ctx, lod, "HULL__IntakeThroat", (0.0, 0.35, -14.8), (3.6, 1.35, 2.2), mat="dark_steel")

        # 2. Twin sleek catamaran prongs + armored cross-bridges + Hazard Orange dust tips.
        for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
            _loft(ctx, lod, f"HULL__Sponsor{label}", _prong_sections(side, lod), mat="sand", bevel=0.06)

            # Flush armored wing-bridge connecting spine to catamaran prong.
            _box(
                ctx,
                lod,
                f"HULL__BridgeStrut{label}",
                (side * 4.45, 0.55, 1.5),
                (2.4, 1.85, 24.0),
                mat="gunmetal",
                bevel=0.05,
            )

            # Angled Hazard-Orange dust deflector cowls on the forward prong noses.
            cowl = [
                {"z": -24.8, "cx": side * 4.90, "cy": 0.24, "hx": 1.18, "hy": 0.78, "chamfer": 0.38},
                {"z": -21.8, "cx": side * 5.15, "cy": 0.32, "hx": 1.68, "hy": 1.08, "chamfer": 0.52},
                {"z": -19.8, "cx": side * 5.30, "cy": 0.38, "hx": 1.82, "hy": 1.16, "chamfer": 0.55},
            ]
            _loft(ctx, lod, f"HULL__DustShield{label}", cowl, mat="hazard", bevel=0.04)

            # Sleek horizontal ore silos tucked tightly along rear flanks (below dorsal spine!).
            _cylinder(
                ctx,
                lod,
                f"HULL__Silo{label}",
                (side * 5.25, 1.95, 11.8),
                1.85,
                11.8,
                mat="rust",
                axis="Z",
                segments=12,
            )
            if lod != "LOD2":
                for z_band, b_tag in ((7.8, "Fwd"), (11.8, "Mid"), (15.8, "Aft")):
                    _cylinder(
                        ctx,
                        lod,
                        f"HULL__SiloBand{b_tag}{label}",
                        (side * 5.25, 1.95, z_band),
                        1.98,
                        0.52,
                        mat="dark_steel",
                        axis="Z",
                        segments=12,
                    )

            # Slim longitudinal utility radiator strips along the mid-flanks.
            _box(
                ctx,
                lod,
                f"HULL__Radiator{label}",
                (side * 7.65, 0.85, 1.0),
                (0.75, 0.65, 12.5),
                mat="utility",
                bevel=0.03,
            )

            # Shrouded dual vector engines + Engine Cyan core glow.
            _cylinder(
                ctx,
                lod,
                f"HULL__Engine{label}",
                (side * 3.15, 0.85, 21.8),
                1.68,
                6.2,
                mat="dark_steel",
                axis="Z",
                segments=14,
                radius_top=1.32,
            )
            _cylinder(
                ctx,
                lod,
                f"HULL__EngineGlow{label}",
                (side * 3.15, 0.85, 24.75),
                0.96,
                0.48,
                mat="engine",
                axis="Z",
                segments=12,
            )

            # Low swept outer stabilizer fins at stern (compact industrial silhouette).
            fin_pts = [
                (side * 5.8, 12.0),
                (side * 8.4, 17.5),
                (side * 8.2, 20.5),
                (side * 4.8, 19.5),
            ]
            if side < 0:
                fin_pts = list(reversed(fin_pts))
            _prism(ctx, lod, f"HULL__SternFin{label}", fin_pts, 0.55, 0.55, mat="gunmetal", bevel=0.03)

        # 3. Integrated bridge forward sensor/viewport glazing recessed into the hull glacis.
        _box(ctx, lod, "HULL__GlacisSensor", (0.0, 3.10, -5.65), (3.1, 0.42, 0.90), mat="sensor")

        # 4. Attached recessed bridge escape capsule + closed separated bulkhead.
        build_capsule_geometry(ctx, lod, capsule_root, state="attached")
        _build_separated_bulkhead(ctx, lod)

    # 5. Simulation-owned hardpoint frames + flush sockets in the same coordinates.
    definitions = load_hardpoints(
        ctx.job["simulation"]["path"], ctx.job["simulation"]["hardpoints_symbol"],
    )
    expectations = load_expectations(ctx.job)
    expected_ids = [rule["id"] for rule in expectations["hardpoints"]]
    definition_ids = [definition["id"] for definition in definitions]
    if definition_ids != expected_ids:
        raise ValueError(f"Miner hardpoint IDs/order differ: {definition_ids} != {expected_ids}")
    rules = {rule["id"]: rule for rule in expectations["hardpoints"]}
    for definition in definitions:
        frame = ctx.add_hardpoint(definition)
        dbg = rules[definition["id"]]["debug"]
        _debug_frame(ctx, frame, dbg["label"], dbg["material"])
        for lod in LODS:
            if definition["hardpoint_type"] == "RotatingTurret":
                _build_turret_socket(ctx, lod, frame)
            elif definition["hardpoint_type"] == "Utility":
                _build_utility_socket(ctx, lod, frame)
            else:
                raise ValueError(f"Unexpected miner hardpoint {definition['id']}")

    # 6. Multi-box tight coarse collision hulls (matching scout_capsule pattern).
    _collision_box(ctx, "CoreHull", (0.0, 1.70, 3.5), (9.6, 7.0, 44.0))
    for side, label in ((-1.0, "Port"), (1.0, "Stbd")):
        _collision_box(ctx, f"Prong_{label}", (side * 5.8, 0.90, -2.0), (5.8, 5.2, 46.8))
        _collision_box(ctx, f"Stern_{label}", (side * 5.2, 1.55, 16.5), (7.6, 5.2, 18.0))
    _collision_box(ctx, "Capsule", (0.0, 0.25, -0.05), (3.1, 1.9, 4.8), capsule_root, "attached")


def build_escape_capsule(ctx):
    """Build standalone sculpted escape capsule review asset sharing the same interface."""
    capsule_root = ctx.empty(
        "CAPSULE",
        "capsule_assembly",
        parent=ctx.root,
        location=(0.0, 0.0, 0.0),
        capsule_state="both",
        interface_id="SchuerferBridgeCapsule.Interface.V1",
        review_role="standalone_interface_and_geometry_review_not_mount_release",
    )
    ctx.register_collision_parent(capsule_root)
    _add_capsule_anchor(ctx, capsule_root, (0.0, 0.0, 0.0))
    for lod in LODS:
        build_capsule_geometry(ctx, lod, capsule_root, state="both")
    _collision_box(ctx, "Capsule", (0.0, 0.25, -0.05), (3.2, 1.9, 4.8), capsule_root)


BUILDERS = {
    "mining_ship": build_mining_ship,
    "escape_capsule": build_escape_capsule,
}
