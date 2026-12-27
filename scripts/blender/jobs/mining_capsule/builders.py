"""Mining ship (`ship.concept.11.schuerfer`) and escape capsule graybox builder.

Follows design.md (family U: industrial gunmetal/sand/rust/hazard orange, closed
catamaran hull, flush recessed T0/U0-U2 sockets, no mounted weapons) and
docs/escape-capsules.md (recessed bridge capsule sharing
SchuerferBridgeCapsule.Interface.V1 plus closed SEPARATED__Bulkhead).
"""
from __future__ import annotations

import components

LODS = ("LOD0", "LOD1", "LOD2")
CAPSULE_ORIGIN = (0.0, 6.4, 6.5)
CAPSULE_ANCHOR_DIRECTION = (0.0, 0.0, -1.0)
SEPARATION_DIRECTION = (0.0, 1.0, 0.0)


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
    segments=10,
    state="both",
    role="visible",
    **properties,
):
    properties["capsule_state"] = state
    return components.cylinder(
        ctx.part_name(lod, name) if role == "visible" else ctx.name(name),
        center,
        radius,
        depth,
        ctx.materials.get(mat) if mat else None,
        ctx.lod_collections.get(lod, ctx.collision_collection),
        ctx.root,
        ctx.asset_id,
        lod,
        axis=axis,
        segments=segments if lod == "LOD0" else max(6, segments - 2),
        role=role,
        **properties,
    )


def build_capsule_geometry(ctx, lod: str, origin: tuple[float, float, float], state: str = "attached"):
    """Shared armored industrial escape capsule for ship and standalone review."""
    ox, oy, oz = origin
    # Main pressurized pod body with hazard-orange rescue collar and beacon.
    _box(ctx, lod, "CAPSULE__Body", (ox, oy, oz), (4.6, 2.5, 5.4), mat="sand", state=state, bevel=0.22)
    _box(ctx, lod, "CAPSULE__Collar", (ox, oy - 0.85, oz), (5.0, 0.7, 5.8), mat="hazard", state=state, bevel=0.06)
    _box(ctx, lod, "CAPSULE__Canopy", (ox, oy + 0.55, oz - 1.65), (3.4, 1.0, 2.1), mat="canopy", state=state, bevel=0.08)
    _cylinder(ctx, lod, "CAPSULE__Beacon", (ox, oy + 1.38, oz + 0.8), 0.35, 0.35, mat="hazard", axis="Y", segments=8, state=state)
    if lod == "LOD0":
        _box(ctx, lod, "CAPSULE__ThrusterLeft", (ox - 1.7, oy - 0.15, oz + 2.75), (0.85, 0.85, 0.5), mat="dark_steel", state=state)
        _box(ctx, lod, "CAPSULE__ThrusterRight", (ox + 1.7, oy - 0.15, oz + 2.75), (0.85, 0.85, 0.5), mat="dark_steel", state=state)


def build_mining_ship(ctx):
    """Build closed-hull catamaran ore miner with recessed sockets and capsule."""
    for lod in LODS:
        # Closed catamaran main hull flanking a recessed central ore intake channel.
        _box(ctx, lod, "HULL__MainBody", (0.0, 1.6, 2.0), (14.0, 6.2, 34.0), mat="gunmetal", bevel=0.25)
        _box(ctx, lod, "HULL__SponsorPort", (-11.2, 1.2, 5.5), (8.2, 5.2, 32.0), mat="sand", bevel=0.2)
        _box(ctx, lod, "HULL__SponsorStbd", (11.2, 1.2, 5.5), (8.2, 5.2, 32.0), mat="sand", bevel=0.2)
        # Forward dust shields in Hazard Orange (family U industrial signature).
        _box(ctx, lod, "HULL__DustShieldPort", (-11.2, 1.6, -11.2), (8.6, 5.6, 2.6), mat="hazard", bevel=0.1)
        _box(ctx, lod, "HULL__DustShieldStbd", (11.2, 1.6, -11.2), (8.6, 5.6, 2.6), mat="hazard", bevel=0.1)
        # Rear ore silos & protected dual engines.
        _cylinder(ctx, lod, "HULL__SiloPort", (-5.2, 5.6, 11.5), 3.4, 9.5, mat="rust", axis="Z", segments=10)
        _cylinder(ctx, lod, "HULL__SiloStbd", (5.2, 5.6, 11.5), 3.4, 9.5, mat="rust", axis="Z", segments=10)
        _cylinder(ctx, lod, "HULL__EnginePort", (-5.5, 1.0, 21.5), 2.1, 7.5, mat="dark_steel", axis="Z", segments=12)
        _cylinder(ctx, lod, "HULL__EngineStbd", (5.5, 1.0, 21.5), 2.1, 7.5, mat="dark_steel", axis="Z", segments=12)

        # Armored bridge housing the recessed escape capsule bay.
        _box(ctx, lod, "BRIDGE__ArmoredCab", (0.0, 5.2, 6.5), (7.8, 3.0, 8.6), mat="gunmetal", bevel=0.16)
        _box(ctx, lod, "BRIDGE__ViewportSlit", (0.0, 5.6, 2.1), (5.2, 0.7, 0.4), mat="canopy")

        # Capsule in attached state + closed armored bulkhead in separated state.
        build_capsule_geometry(ctx, lod, CAPSULE_ORIGIN, state="attached")
        _box(ctx, lod, "SEPARATED__Bulkhead", (0.0, 5.15, 6.5), (5.2, 0.7, 5.8), mat="dark_steel", state="separated")

        # Flush dorsal turret socket T0 centered on X=0.
        hp_t0 = ctx.hardpoint_by_id("ship.concept.11.schuerfer.T.0")
        tx, ty, tz = hp_t0["local_position"]
        _cylinder(ctx, lod, "SLEW__ship.concept.11.schuerfer.T.0__DorsalPanel", (tx, ty - 0.15, tz), 2.3, 0.45, mat="gunmetal", axis="Y", segments=12)
        _cylinder(ctx, lod, "SLEW__ship.concept.11.schuerfer.T.0__LowerRace", (tx, ty - 0.05, tz), 1.85, 0.35, mat="dark_steel", axis="Y", segments=12)

        # Flush utility bay sockets U0-U2 around the forward ore intake.
        for uid in (
            "ship.concept.11.schuerfer.U.0",
            "ship.concept.11.schuerfer.U.1",
            "ship.concept.11.schuerfer.U.2",
        ):
            hp = ctx.hardpoint_by_id(uid)
            ux, uy, uz = hp["local_position"]
            _box(ctx, lod, f"BAY__{uid}__Backplate", (ux, uy, uz), (2.4, 1.8, 0.45), mat="dark_steel")
            _box(ctx, lod, f"BAY__{uid}__QuickConnect", (ux, uy, uz - 0.18), (1.4, 1.0, 0.25), mat="hazard")

    # Closed coarse collision hull matching nominal 50u envelope.
    _box(ctx, "COLLISION", "COL__Hull", (0.0, 2.2, 4.0), (30.4, 9.6, 46.0), mat=None, role="collision")


def build_escape_capsule(ctx):
    """Build standalone escape capsule review asset sharing the same interface."""
    for lod in LODS:
        build_capsule_geometry(ctx, lod, (0.0, 0.0, 0.0), state="both")
    _box(ctx, "COLLISION", "COL__Capsule", (0.0, 0.0, 0.0), (5.0, 2.9, 5.8), mat=None, role="collision")


BUILDERS = {
    "mining_ship": build_mining_ship,
    "escape_capsule": build_escape_capsule,
}
