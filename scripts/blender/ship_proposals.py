"""Apply the per-ship design proposals (docs/ship-design-proposals.md).

``apply(ctx)`` runs after a ship builder: it repaints the hull to the ship's
style family (U used universe, B armor, G glide form), adds the proposal's
kit elements (new K-* parts from ship_kit.py) and rebuilds the coarse
collision so it still envelops all visible LOD0 geometry.  Hardpoint frames and
sockets are untouched; added parts avoid hardpoint positions where possible.
"""
from __future__ import annotations

import math

import bpy
from mathutils import Vector

import ship_kit as sk

LODS = sk.LODS

REPAINT = {
    "U": {"gunmetal": "sand", "olive": "rust", "warm_grey": "sand"},
    "B": {"gunmetal": "steel"},
    "G": {"gunmetal": "pearl", "olive": "pearl", "dark_steel": "violet", "warm_grey": "pearl", "engine": "emerald"},
}

# (family, repaint-override or None, [(element, options)])
PROPOSALS: dict[str, tuple[str, dict | None, list]] = {
    # The fixed Forward frame at Z=-14.5 must remain the open mouth of the
    # nose bay.  A separate ram in front of it would occlude that exact frame.
    "ship.m2.standard": ("B", None, [("glacis", {}), ("dorsal_spine", {"pair": True, "at": "stern"})]),
    "ship.m2.scout": ("G", None, [("bow_spear", {"s": 0.30, "w": 0.55}), ("wing_sickle", {}), ("sensor_orb", {}), ("engine_ring", {})]),
    "ship.m2.hauler": ("U", None, [("bow_beak", {"s": 0.14}), ("pipe_bundle", {}), ("vent_stacks", {}), ("pod_outrigger", {})]),
    "ship.concept.01.werft": ("B", {"gunmetal": "signal", "olive": "steel"}, [("crane_arch", {}), ("trench_run", {}), ("bow_ram", {"s": 0.06})]),
    "ship.concept.02.reparaturwerft": ("U", {"gunmetal": "signal", "olive": "rust"}, [("pod_outrigger", {}), ("pipe_bundle", {}), ("vent_stacks", {})]),
    "ship.concept.03.bergungswerft": ("U", None, [("clamp_claw", {"s": 0.22}), ("vent_stacks", {}), ("pipe_bundle", {})]),
    "ship.concept.04.sturmpfeil": ("B", {"gunmetal": "steel", "olive": "olive"}, [("bow_spear", {"s": 0.22, "w": 0.8}), ("wing_delta", {}), ("glacis", {}), ("engine_quad", {})]),
    "ship.concept.05.pfeil": ("U", {"gunmetal": "pearl", "olive": "sand"}, [("bow_spear", {"s": 0.32, "w": 0.5}), ("pod_outrigger", {"big": True}), ("dorsal_spine", {"at": "stern"})]),
    "ship.concept.06.spaehpfeil": ("G", None, [("bow_spear", {"s": 0.25, "w": 0.6}), ("wing_sickle", {}), ("sensor_orb", {}), ("engine_ring", {"r": 0.8})]),
    "ship.concept.07.karawane": ("U", None, [("bow_beak", {"s": 0.10}), ("pipe_bundle", {}), ("vent_stacks", {}), ("engine_quad", {})]),
    "ship.concept.08.kontor": ("U", {"gunmetal": "sand", "olive": "utility"}, [("crane_arch", {}), ("bow_ram", {"s": 0.06}), ("vent_stacks", {})]),
    "ship.concept.09.kurier": ("G", None, [("bow_spear", {"s": 0.28, "w": 0.6}), ("canard_pair", {}), ("engine_ring", {"twin": True})]),
    "ship.concept.10.vermessungsstern": ("G", None, [("sensor_dish", {}), ("sensor_orb", {}), ("dorsal_spine", {"at": "stern"})]),
    "ship.concept.11.schuerfer": ("U", None, [("bow_fork", {"s": 0.20}), ("vent_stacks", {}), ("pipe_bundle", {})]),
    "ship.concept.12.gassammler": ("G", None, [("engine_ring", {"at": "bow", "r": 1.3}), ("bow_fork", {"s": 0.10}), ("pipe_bundle", {})]),
    "ship.concept.13.wechselwerk": ("B", None, [("bow_blade", {"s": 0.16}), ("pod_outrigger", {}), ("trench_run", {})]),
    "ship.concept.14.allrounder": ("U", {"gunmetal": "sand", "olive": "utility"}, [("bow_ram", {"s": 0.07}), ("pod_outrigger", {}), ("pipe_bundle", {})]),
    "ship.concept.15.dauerwache": ("B", None, [("bow_spear", {"s": 0.14, "w": 1.0}), ("glacis", {}), ("engine_quad", {}), ("trench_run", {})]),
    "ship.concept.16.tiefenjaeger": ("G", None, [("bow_beak", {"s": 0.20}), ("dorsal_spine", {"at": "stern"}), ("canard_pair", {})]),
    "ship.concept.17.konvoischild": ("B", {"gunmetal": "steel", "hazard": "red"}, [("glacis", {}), ("sensor_dish", {}), ("bow_ram", {"s": 0.08})]),
    "ship.concept.18.kuestenschwarm": ("U", {"gunmetal": "rust", "olive": "utility"}, [("bow_ram", {"s": 0.06}), ("pod_outrigger", {}), ("vent_stacks", {})]),
    "ship.concept.19.kuestenspeer": ("U", {"gunmetal": "pearl", "olive": "signal"}, [("bow_spear", {"s": 0.30, "w": 0.6}), ("canard_pair", {}), ("dorsal_spine", {"at": "stern"})]),
    "ship.concept.20.tarnessel": ("G", {"gunmetal": "violet", "dark_steel": "dark_steel"}, [("bow_blade", {"s": 0.25}), ("wing_delta", {"small": True}), ("engine_ring", {})]),
    "ship.concept.21.glaskanne": ("B", None, [("bow_fork", {"s": 0.25}), ("dorsal_spine", {"at": "stern"}), ("sensor_dish", {})]),
    "ship.concept.22.salve": ("B", {"gunmetal": "olive"}, [("bow_blade", {"s": 0.15}), ("pod_outrigger", {}), ("glacis", {})]),
    "ship.concept.23.aussenpostentank": ("U", {"gunmetal": "signal", "olive": "rust"}, [("pipe_bundle", {}), ("vent_stacks", {}), ("bow_ram", {"s": 0.06})]),
    "ship.concept.24.tanker": ("B", {"gunmetal": "steel", "warm_grey": "hazard"}, [("bow_spear", {"s": 0.12, "w": 1.0}), ("pipe_bundle", {}), ("sensor_dish", {})]),
    "ship.concept.25.kronentraeger": ("B", None, [("bow_blade", {"s": 0.10}), ("trench_run", {}), ("sensor_dish", {}), ("vent_stacks", {})]),
    "ship.concept.26.landungsfalke": ("B", {"gunmetal": "sand", "olive": "red"}, [("bow_ram", {"s": 0.10}), ("glacis", {}), ("engine_quad", {})]),
    "ship.concept.27.luftschild": ("G", None, [("bow_spear", {"s": 0.18, "w": 0.9}), ("sensor_dish", {"big": True}), ("sensor_orb", {})]),
    "ship.concept.28.sturmgeleit": ("B", {"gunmetal": "steel", "olive": "red"}, [("bow_blade", {"s": 0.20}), ("glacis", {}), ("wing_delta", {}), ("engine_quad", {})]),
    "ship.concept.29.minengeleit": ("B", {"gunmetal": "olive", "olive": "signal"}, [("bow_ram", {"s": 0.12}), ("glacis", {}), ("clamp_claw", {"s": 0.12})]),
    "ship.concept.30.minenjaeger": ("G", None, [("bow_fork", {"s": 0.20}), ("sensor_orb", {})]),
}


def _measure(ctx) -> dict:
    """World-in-root bounds of the visible LOD0 geometry plus nominal hull sizes."""
    bpy.context.view_layer.update()
    inv = ctx.root.matrix_world.inverted()
    lo = [math.inf] * 3
    hi = [-math.inf] * 3
    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
            continue
        for corner in obj.bound_box:
            pt = inv @ (obj.matrix_world @ Vector(corner))
            for i in range(3):
                lo[i] = min(lo[i], pt[i])
                hi[i] = max(hi[i], pt[i])
    geo = ctx.job.get("geometry", {})
    length = float(geo.get("length") or (hi[2] - lo[2]))
    body_w = float(geo.get("body_width") or (hi[0] - lo[0]))
    body_h = float(geo.get("body_height") or (hi[1] - lo[1]))
    hh = max(1.2, min((hi[1] - lo[1]) * 0.5, body_h * 0.45))
    return {
        "L": length, "zmin": lo[2], "zmax": hi[2], "ytop": hi[1], "ybot": lo[1],
        "hw": max(2.0, min(body_w * 0.5, (hi[0] - lo[0]) * 0.5)), "hh": hh,
        "cy": hi[1] - hh,
    }


class _Surface:
    """Ray-cast access to the base LOD0 geometry.

    Nose and tail are extreme surfaces, not whichever surface happens to be
    hit at one estimated centre height.  Calls that need a real attachment can
    pass ``None`` as default and must reject a missing hit explicitly.
    """

    def __init__(self, ctx):
        from mathutils.bvhtree import BVHTree
        bpy.context.view_layer.update()
        inv = ctx.root.matrix_world.inverted()
        verts, polys = [], []
        self.lo = [math.inf] * 3
        self.hi = [-math.inf] * 3
        for obj in ctx.lod_collections["LOD0"].objects:
            if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
                continue
            m = inv @ obj.matrix_world
            base = len(verts)
            for vertex in obj.data.vertices:
                point = m @ vertex.co
                verts.append(tuple(point))
                for axis in range(3):
                    self.lo[axis] = min(self.lo[axis], point[axis])
                    self.hi[axis] = max(self.hi[axis], point[axis])
            polys.extend(tuple(base + i for i in p.vertices) for p in obj.data.polygons)
        if not verts or not polys:
            raise ValueError(f"{ctx.asset_id}: no base LOD0 surface for proposal placement")
        self.tree = BVHTree.FromPolygons(verts, polys)

    def _hit(self, origin, direction, default):
        hit = self.tree.ray_cast(Vector(origin), Vector(direction), 500.0)
        return hit[0] if hit and hit[0] is not None else default

    @staticmethod
    def _samples(value, lo, hi):
        values = [lo + (hi - lo) * fraction for fraction in (0.08, 0.22, 0.38, 0.50, 0.62, 0.78, 0.92)]
        if value is not None and math.isfinite(value):
            values.append(float(value))
        return sorted(set(round(float(item), 6) for item in values if math.isfinite(item)))

    def _extreme_z(self, x, y, default, forward):
        span = self.hi[2] - self.lo[2]
        if span <= 0.0:
            return default
        # A ray that misses the nose must not be allowed to return the stern.
        limit = self.lo[2] + span * 0.48 if forward else self.hi[2] - span * 0.48
        hits = []
        for yy in self._samples(y, self.lo[1], self.hi[1]):
            origin = (x, yy, -300.0 if forward else 300.0)
            direction = (0.0, 0.0, 1.0 if forward else -1.0)
            hit = self._hit(origin, direction, None)
            if hit is None:
                continue
            if (forward and hit.z <= limit + 1e-5) or (not forward and hit.z >= limit - 1e-5):
                hits.append(hit.z)
        if not hits:
            return default
        return min(hits) if forward else max(hits)

    def top(self, x, z, default):
        h = self._hit((x, 200.0, z), (0, -1, 0), None)
        return h.y if h is not None else default

    def top_min(self, xs, z, default):
        values = [self.top(x, z, None) for x in xs]
        values = [value for value in values if value is not None]
        return min(values) if values else default

    def bottom(self, x, z, default):
        h = self._hit((x, -200.0, z), (0, 1, 0), None)
        return h.y if h is not None else default

    def nose(self, x, y, default):
        return self._extreme_z(x, y, default, True)

    def tail(self, x, y, default):
        return self._extreme_z(x, y, default, False)

    def side_signed(self, side, z, y, default):
        hits = []
        for yy in self._samples(y, self.lo[1], self.hi[1]):
            hit = self._hit((200.0 * side, yy, z), (-side, 0.0, 0.0), None)
            if hit is not None and hit.x * side > 0.0:
                hits.append(hit.x)
        if not hits:
            return default
        hits.sort(key=abs)
        return hits[len(hits) // 2]

    def side(self, z, y, default):
        return self.side_signed(1, z, y, default)

    def width(self, z, y, default):
        values = [self.side_signed(side, z, y, None) for side in (-1, 1)]
        values = [abs(value) for value in values if value is not None]
        return min(values) if values else default


def _free_z(ctx, x, z, radius):
    """Return a hardpoint-free Z or reject an unsafe placement."""
    points = [(h["local_position"][0], h["local_position"][2]) for h in ctx.job.get("hardpoints", [])]
    length = float(ctx.job.get("geometry", {}).get("length") or 0.0)
    steps = [0.0]
    for fraction in (0.04, 0.08, 0.12, 0.18, 0.25):
        delta = max(2.5, length * fraction)
        steps.extend((delta, -delta))
    steps.extend((2.5, -2.5, 5.0, -5.0, 7.5, -7.5, 10.0, -10.0, 13.0, -13.0))
    for step in dict.fromkeys(steps):
        zz = z + step
        if all(math.hypot(px - x, pz - zz) > radius for px, pz in points):
            return zz
    raise ValueError(f"{ctx.asset_id}: no hardpoint-free Z near {z:.3f} for X={x:.3f}, radius={radius:.3f}")


def _refine_midline(B):
    """Replace bounds-based centre/half-height by the median real hull thickness."""
    S = B["S"]
    tops, bots = [], []
    for f in (0.25, 0.35, 0.45, 0.55, 0.65, 0.75):
        z = B["zmin"] + f * (B["zmax"] - B["zmin"])
        t, b = S.top(0.0, z, None), S.bottom(0.0, z, None)
        if t is not None and b is not None:
            tops.append(t)
            bots.append(b)
    if tops:
        tops.sort()
        bots.sort()
        t, b = tops[len(tops) // 2], bots[len(bots) // 2]
        B["cy"] = 0.5 * (t + b)
        B["hh"] = max(1.0, 0.5 * (t - b))
        B["ytop"] = t


def _repaint(ctx, mapping: dict):
    for lod in LODS:
        for obj in ctx.lod_collections[lod].objects:
            if obj.type != "MESH":
                continue
            for slot in obj.material_slots:
                for old, new in mapping.items():
                    if slot.material is ctx.materials[old]:
                        slot.material = ctx.materials[new]
                        break


def _place(ctx, lod, name, o, B):
    """Place one proposal element for ``lod``; every part is anchored on the real hull."""
    S = B["S"]
    L, hw, hh, cy = B["L"], B["hw"], B["hh"], B["cy"]
    zmin, zmax, ytop = B["zmin"], B["zmax"], B["ytop"]
    root = ctx.root
    pre = f"KX_{name.upper()}"
    s = o.get("s", 0.15)

    def front_z():
        value = S.nose(0.0, cy, None)
        if value is None:
            raise ValueError(f"{ctx.asset_id}/{name}: no valid forward hull surface")
        return value

    def rear_z():
        value = S.tail(0.0, cy, None)
        if value is None:
            raise ValueError(f"{ctx.asset_id}/{name}: no valid rear hull surface")
        return value

    def bow_section():
        """Find a real forward cross-section, never a rear fallback hit."""
        nz = front_z()
        for fraction in (0.08, 0.12, 0.18, 0.25, 0.32):
            z0 = nz + fraction * L
            t = S.top(0.0, z0, None)
            b = S.bottom(0.0, z0, None)
            if t is None or b is None or t - b < 0.5:
                continue
            c = 0.5 * (t + b)
            width = S.width(z0, c, None)
            if width is None or width < 0.5:
                continue
            return nz, z0, c, max(1.0, width * 0.96), max(0.8, 0.5 * (t - b) * 0.96)
        raise ValueError(f"{ctx.asset_id}/{name}: no measurable forward hull cross-section")

    def clamp_x(x, z):
        """Pull x inwards until a ray from above actually hits the hull."""
        for f in (1.0, 0.8, 0.6, 0.4, 0.2, 0.0):
            if S.top(x * f, z, None) is not None:
                return x * f
        raise ValueError(f"{ctx.asset_id}/{name}: no dorsal surface at X={x:.3f}, Z={z:.3f}")

    def top_at(x, z, r=0.0):
        xs = (x - r, x, x + r) if r else (x,)
        value = S.top_min(xs, z, None)
        if value is None:
            raise ValueError(f"{ctx.asset_id}/{name}: no dorsal attachment at X={x:.3f}, Z={z:.3f}")
        return value - 0.25

    if name in ("bow_spear", "bow_blade", "bow_ram", "bow_fork", "bow_beak", "clamp_claw"):
        nz, z0, c, w, h = bow_section()
        if name == "bow_spear":
            sk.k_bow_spear(ctx, lod, root, pre, z0, c, w * o.get("w", 1.0), h, L * s + (z0 - nz))
        elif name == "bow_blade":
            sk.k_bow_blade(ctx, lod, root, pre, z0, c, w, L * s + (z0 - nz), 0.5)
        elif name == "bow_ram":
            sk.k_bow_ram(ctx, lod, root, pre, z0, c, w, h, L * s + (z0 - nz))
        elif name == "bow_fork":
            sk.k_bow_fork(ctx, lod, root, pre, z0, c, w, h, L * s + (z0 - nz))
        elif name == "bow_beak":
            sk.k_bow_beak(ctx, lod, root, pre, z0, c, w, h, L * s + (z0 - nz), h * 0.8)
        else:
            sk.k_clamp_claw(ctx, lod, root, pre, z0, c, w * 0.8, L * s, 0.9)
    elif name == "glacis":
        z = _free_z(ctx, 0.0, front_z() + 0.30 * L, 4.5)
        y = top_at(0.0, z, hw * 0.45)
        sk.k_glacis_shield(ctx, lod, root, pre, z, y, hw * 0.45, 0.14 * L, hh * 0.5)
    elif name == "dorsal_spine":
        z = rear_z() - 0.28 * L if o.get("at") == "stern" else zmin + 0.4 * L
        xs = ((-1, -hw * 0.5), (1, hw * 0.5)) if o.get("pair", True) else ((1, hw * 0.5),)
        for side, x in xs:
            zz = _free_z(ctx, x, z, 3.5)
            x = clamp_x(x, zz)
            label = "L" if side < 0 else "R"
            sk.k_dorsal_spine(ctx, lod, root, f"{pre}_{label}", x, top_at(x, zz, 0.5), zz, 0.16 * L, hh * 0.9)
    elif name == "trench_run":
        z = _free_z(ctx, 0.0, rear_z() - 0.30 * L, 5.0)
        w = hw * 0.26
        sk.k_trench_run(ctx, lod, root, pre, 0.0, top_at(0.0, z, w + 0.6), z, w, 0.2 * L)
    elif name == "canard_pair":
        z = front_z() + 0.30 * L
        edges = [_edge(S, side, z, cy, hw) for side in (-1, 1)]
        root_x = max(1.0, min(edges) - 0.5)
        # k_canard_pair creates both sides itself; never call it per side.
        sk.k_canard_pair(ctx, lod, root, pre, z, cy, root_x, hw * 0.7, 0.07 * L, 0.25)
    elif name in ("wing_delta", "wing_sickle", "pod_outrigger"):
        zt = rear_z()
        z = zt - (0.3 if name == "pod_outrigger" else 0.5) * L
        for side in (-1, 1):
            edge = _edge(S, side, z, cy, hw)
            root_x = max(1.0, edge - 0.5)
            if name == "wing_delta":
                k = 0.55 if o.get("small") else 1.0
                sk.k_wing_delta(ctx, lod, root, f"{pre}_{side}", side, root_x, root_x + hw * 1.1 * k, cy, zt - 0.55 * L, zt - 0.04 * L, 0.35)
            elif name == "wing_sickle":
                sk.k_wing_sickle(ctx, lod, root, f"{pre}_{side}", side, root_x, root_x + hw * 1.2, cy, zt - 0.50 * L, 0.24 * L, 0.10 * L, 0.3)
            else:
                k = 1.5 if o.get("big") else 1.0
                sk.k_pod_outrigger(ctx, lod, root, f"{pre}_{side}", side, root_x, cy, z, hw * 0.5 * k, hh * 0.38 * k, 0.28 * L * k)
    elif name == "engine_ring":
        r = hh * 0.75 * o.get("r", 1.0)
        if o.get("at") == "bow":
            z = front_z() + 0.4
        else:
            z = rear_z() - 0.3
        xs = (-hw * 0.45, hw * 0.45) if o.get("twin") else (0.0,)
        for i, x in enumerate(xs):
            sk.k_engine_ring(ctx, lod, root, f"{pre}_{i}", (x, cy, z), r, 1.0)
    elif name == "engine_quad":
        z = rear_z() - 0.03 * L
        sk.k_engine_quad(ctx, lod, root, pre, (0.0, cy - hh * 0.2, z), hw * 0.9, hh * 0.9, 0.1 * L)
    elif name == "sensor_dish":
        r = hh * (1.3 if o.get("big") else 0.9)
        x = hw * 0.4
        z = _free_z(ctx, x, rear_z() - 0.3 * L, r + 2.0)
        x = clamp_x(x, z)
        sk.k_sensor_dish(ctx, lod, root, pre, (x, top_at(x, z, r * 0.3), z), r, hh * 0.7)
    elif name == "sensor_orb":
        x = -hw * 0.4
        r = hh * 0.55
        z = _free_z(ctx, x, front_z() + 0.45 * L, hh * 0.8 + 2.0)
        x = clamp_x(x, z)
        sk.k_sensor_orb(ctx, lod, root, pre, (x, top_at(x, z, r * 0.4) + 1.1 * r, z), r)
    elif name == "crane_arch":
        z = _free_z(ctx, 0.0, rear_z() - 0.45 * L, hw * 0.5)
        w = hw * 1.2
        sk.k_crane_arch(ctx, lod, root, pre, (0.0, top_at(0.0, z, w * 0.5), z), w, hh * 1.1, 0.12 * L)
    elif name == "vent_stacks":
        x = hw * 0.5
        z = _free_z(ctx, x, rear_z() - 0.14 * L, 3.0)
        x = clamp_x(x, z)
        sp = hw * 0.28
        sk.k_vent_stacks(ctx, lod, root, pre, (x, top_at(x, z, sp), z), sp, hh * 0.22, hh * 0.9)
    elif name == "pipe_bundle":
        x = hw * 0.78
        z = _free_z(ctx, x, rear_z() - 0.4 * L, 3.0)
        x = clamp_x(x, z)
        sk.k_pipe_bundle(ctx, lod, root, pre, x, top_at(x, z, 0.8), z, 0.3 * L, 0.3)
    else:
        raise KeyError(name)


def _edge(S, side, z, y, default):
    """Absolute hull half-width at (z, y) on the given side."""
    value = S.side_signed(side, z, y, None)
    if value is None:
        raise ValueError(f"no lateral hull surface at side={side}, Y={y:.3f}, Z={z:.3f}")
    return abs(value)


def _rebuild_collision(ctx):
    for obj in list(ctx.collision_collection.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    sk.k_coarse_collision(ctx)


def apply(ctx) -> bool:
    if ctx.job.get("skip_legacy_proposals", False):
        return False
    spec = PROPOSALS.get(ctx.asset_id)
    if spec is None:
        return False
    family, override, parts = spec
    mapping = dict(REPAINT[family])
    if override is not None:
        mapping = dict(override)
    mapping = {k: v for k, v in mapping.items() if k in ctx.materials and v in ctx.materials}
    B = _measure(ctx)
    B["S"] = _Surface(ctx)
    _refine_midline(B)
    _repaint(ctx, mapping)
    for lod in LODS:
        for name, opts in parts:
            before = set(ctx.lod_collections[lod].objects)
            _place(ctx, lod, name, opts, B)
            added = set(ctx.lod_collections[lod].objects) - before
            zone = None
            if name.startswith("bow_") or name in ("glacis", "clamp_claw"):
                zone = "forward"
            elif name == "engine_ring":
                zone = "forward" if opts.get("at") == "bow" else "rear"
            elif name == "engine_quad":
                zone = "rear"
            for obj in added:
                obj["proposal_element"] = name
                obj["mount_check"] = "required"
                if zone is not None:
                    obj["placement_zone"] = zone
    _rebuild_collision(ctx)
    ctx.design_features.append(
        f"Designvorschlag Familie {family}: " + ", ".join(name for name, _ in parts)
        + " (docs/ship-design-proposals.md)."
    )
    return True
