"""Weapon, launcher and projectile builder on top of the v3 ``Ship`` helpers.

Coordinates are +Y up, -Z forward, +X right.  A rotating weapon stands on the
deck at y=0 and has the nodes ``Mount`` > ``PIVOT_YAW`` > ``PIVOT_PITCH``
(design.md 5.1); a fixed weapon is centred on its hardpoint and keeps
everything on ``Mount``.  Muzzles are empties named ``MUZZLE_<asset_id>_<n>``.
Parts are authored in weapon coordinates; the build moves them under their
pivot.
"""
from __future__ import annotations

from contextlib import contextmanager

import bpy
from mathutils import Vector

import components
from build_ships import LODS, Ship

MOUNT, YAW, PITCH = "Mount", "PIVOT_YAW", "PIVOT_PITCH"
SIZES = ("s", "m", "l")

# design.md 2.2: the material palette stays binding for weapons.
PAINT = {
    "hull": "#56616C",     # gunmetal, a little lighter for the trim sheet
    "second": "#7A848E",
    "dark": "#262D35",
    "light": "#C4C6BF",    # warm grey
    "olive": "#66704F",    # military olive
    "sand": "#948C79",     # utility sand
    "hazard": "#E07E20",
    "blue": "#5282B8",
    "glass": "#1F5B78",
    "red": "#D94B4B",
    "warn": "#E0B23A",
    "ore": "#8A6247",
}
# Band and attachment colour of the four variants, the base form first.
VARIANT_PAINT = ("light", "hazard", "blue", "warn")


class Weapon(Ship):
    def __init__(self, asset_id, variant=0):
        super().__init__(asset_id, "#E07E20")
        self.paint = dict(PAINT, var=PAINT[VARIANT_PAINT[variant]], accent=PAINT["hazard"])
        self.materials["flare"] = self._light_material("NP3_Flare", "#FF8A2E", 3.0)
        self.variant = variant
        self.group = MOUNT
        self.pivots = {MOUNT: Vector((0.0, 0.0, 0.0))}
        self.muzzles = []

    # -- structure -------------------------------------------------------------
    def rig(self, yaw_y, pitch_y, pitch_z=0.0):
        """Make this a rotating weapon with these pivot positions."""
        self.pivots[YAW] = Vector((0.0, yaw_y, 0.0))
        self.pivots[PITCH] = Vector((0.0, pitch_y, pitch_z))

    @contextmanager
    def on(self, group):
        before, self.group = self.group, group
        try:
            yield
        finally:
            self.group = before

    def muzzle(self, x, y, z):
        if self.lod == "LOD0":
            self.muzzles.append(Vector((x, y, z)))

    def bucket(self, lod, group):
        key = f"{lod}__{group}"
        if key not in self.collections:
            collection = bpy.data.collections.new(key)
            bpy.context.scene.collection.children.link(collection)
            self.collections[key] = collection
        return self.collections[key]

    def _args(self, name, paint, collection=None):
        self.count += 1
        material = self.materials.get(paint, self.materials["hull"])
        target = self.collections[collection] if collection else self.bucket(self.lod, self.group)
        return f"{self.lod}__{name}_{self.count:03d}", material, target

    # -- levels ------------------------------------------------------------------
    @property
    def detail(self):
        return self.lod == "LOD0"

    @property
    def far(self):
        return self.lod == "LOD2"

    def segments(self, full):
        return full if self.lod == "LOD0" else max(5, full - 4) if self.lod == "LOD1" else 4

    # -- primitives --------------------------------------------------------------
    def tube(self, name, x, y, rear, front, radius, paint="dark", tip=None, seg=8):
        """A barrel along Z from ``rear`` back to ``front``; ``tip`` is the
        radius at the front."""
        low, high = min(rear, front), max(rear, front)
        centre, depth = (x, y, (low + high) / 2), max(high - low, 0.02)
        forward = front < rear
        if self.far:
            size = (radius + (tip if tip is not None else radius)) * 0.9
            return self.box(name, centre, (size, size, depth), paint)
        return self.cyl(name, centre, radius, depth, paint, axis="-Z" if forward else "Z",
                        segments=seg, radius_top=tip)

    def post(self, name, x, y0, y1, z, radius, paint="second", tip=None, seg=8):
        """An upright cylinder from ``y0`` to ``y1``."""
        centre = (x, (y0 + y1) / 2, z)
        if self.far:
            size = (radius + (tip if tip is not None else radius)) * 0.9
            return self.box(name, centre, (size, y1 - y0, size), paint)
        return self.cyl(name, centre, radius, y1 - y0, paint, axis="Y", segments=seg, radius_top=tip)

    def axle(self, name, x0, x1, y, z, radius, paint="second", seg=8):
        """A cylinder across the weapon; small pins vanish in the distance."""
        if self.far and radius < 0.4:
            return None
        centre = ((x0 + x1) / 2, y, z)
        if self.far:
            return self.box(name, centre, (abs(x1 - x0), radius * 1.8, radius * 1.8), paint)
        return self.cyl(name, centre, radius, abs(x1 - x0), paint, axis="X", segments=seg)

    def ring(self, name, x, y, z, outer, inner, depth, paint="var", axis="Z", seg=10):
        """A collar; a plain disc from LOD1 on."""
        if self.far:
            return None
        if not self.detail:
            return self.cyl(name, (x, y, z), outer, depth, paint, axis=axis, segments=seg)
        n, mat, col = self._args(name, paint)
        return self._done(components.ring(n, (x, y, z), outer, inner, depth, mat, col, self.root,
                                          self.asset_id, self.lod, axis=axis, segments=seg), paint)

    def ball(self, name, centre, radius, paint="second", seg=8, rings=5, squash=1.0):
        if self.far:
            return self.box(name, centre, (radius * 1.6, radius * 1.6 * squash, radius * 1.6), paint)
        if not self.detail:
            seg, rings = 6, 4
        n, mat, col = self._args(name, paint)
        return self._done(components.ellipsoid(n, centre, (radius, radius * squash, radius), mat, col, self.root,
                                               self.asset_id, self.lod, segments=seg, rings=rings), paint)

    def lens(self, x, y, z, radius, paint="engine", seg=8):
        """Glowing or glazed disc facing forward, its face at ``z``."""
        if not self.detail:
            r = radius * 0.85
            self.quad("Lens", [(x - r, y - r, z - 0.01), (x - r, y + r, z - 0.01),
                               (x + r, y + r, z - 0.01), (x + r, y - r, z - 0.01)], paint)
            return
        self.cyl("Lens", (x, y, z + 0.03), radius, 0.08, paint, segments=seg)

    def housing(self, name, sections, paint="hull"):
        """``Ship.loft``: (z, half_width, y_bottom, y_top, chamfer[, x]).
        In the distance a plain frustum from the first to the last section,
        as wide and high as the widest one."""
        if not self.far:
            return self.loft(name, sections, paint)
        widest = max(s[1] for s in sections)
        vertices = []
        for section in (sections[0], sections[-1]):
            z, x, low, high = section[0], (section[1] + widest) / 2, section[2], section[3]
            cx = section[5] if len(section) > 5 else 0.0
            vertices += [(cx - x, low, z), (cx + x, low, z), (cx + x, high, z), (cx - x, high, z)]
        faces = [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
        return self.mesh(name, vertices, faces, paint)

    def slab(self, name, centre, size, paint="hull", pitch=0.0, yaw=0.0, roll=0.0):
        rotation = None
        if pitch or yaw or roll:
            from mathutils import Euler
            rotation = Euler((pitch, yaw, roll)).to_matrix().to_4x4()
        return self.box(name, centre, size, paint, rotation=rotation)


def mount_ring(s: Weapon, radius, height, paint="dark"):
    """Slew ring on the deck, the same for every turret of one size."""
    with s.on(MOUNT):
        s.post("SlewRing", 0.0, 0.0, height * 0.7, 0.0, radius, paint, seg=12)
        if s.detail:
            s.post("SlewCap", 0.0, height * 0.7, height, 0.0, radius * 0.84, "second", seg=12)
        if s.detail:
            for index in range(4):
                x, z = ((1, 1), (-1, 1), (-1, -1), (1, -1))[index]
                s.box("Bolt", (x * radius * 0.66, height * 0.74, z * radius * 0.66),
                      (radius * 0.16, height * 0.2, radius * 0.16), "light")


__all__ = ["LODS", "MOUNT", "YAW", "PITCH", "SIZES", "PAINT", "VARIANT_PAINT", "Weapon", "mount_ring"]
