"""Navpoint v3 ships (design.md, "Industrielle Expedition"): Scout, Schürfer, Hauler.

    blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --ship scout
    blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --merge

Coordinates are +Y up, -Z forward, +X right.  Parts stay separate in the .blend;
export joins temporary duplicates per material.  Colour comes from vertex
colours multiplied with one shared trim texture, so a ship needs three materials
(hull, window light, engine light) at most.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib
import json
import math
import random
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "blender"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import bmesh
import bpy
from mathutils import Matrix, Vector

import components
import flicker

LODS = ("LOD0", "LOD1", "LOD2")
# Scale constants: identical on every ship, larger ships only get more of them.
WINDOW_W, WINDOW_H, WINDOW_PITCH, DECK = 0.8, 0.4, 1.7, 3.0
TRIM_UNITS = 12.0  # world units covered by one repeat of the trim texture
TRIM_PATH = ROOT / "assets" / "runtime" / "v3" / "np_trim_basecolor.png"
GENERATOR = "scripts/blender/v3/build_ships.py"

BASE_PAINT = {"hull": "#C3C7C4", "second": "#68737F", "dark": "#2B323A", "glass": "#1D5474", "ore": "#8A6247", "canopy": "#2FA4E7", "warn": "#E0B23A", "flare": "#E2552B"}


def linear(hex_color):
    return components.rgba(hex_color)


# --------------------------------------------------------------------- trim sheet
def make_trim(path: Path, size=512):
    """Tileable panel texture: four 3-unit decks per repeat, staggered plates."""
    rng = random.Random(3)
    px = [0.97] * (size * size)

    def fill(x0, y0, w, h, value):
        for y in range(y0, y0 + h):
            row = (y % size) * size
            for x in range(x0, x0 + w):
                px[row + x % size] = value

    deck = size // 4
    for row in range(4):
        x = rng.randrange(size)
        end = x + size
        while x < end:
            w = min(rng.choice((64, 96, 128, 160)), end - x)
            fill(x, row * deck, w, deck, rng.uniform(0.86, 1.0))
            fill(x, row * deck, 3, deck, 0.66)
            if w >= 64 and rng.random() < 0.45:  # maintenance hatch
                hx, hy = x + rng.randrange(10, w - 40), row * deck + rng.randrange(14, deck - 50)
                fill(hx, hy, 30, 36, 0.70)
                fill(hx + 3, hy + 3, 24, 30, rng.uniform(0.84, 0.93))
            x += w
        fill(0, row * deck, size, 3, 0.64)
        fill(0, row * deck + 3, size, 2, 1.0)
    image = bpy.data.images.new("np_trim_basecolor", size, size, alpha=False)
    image.pixels = [c for v in px for c in (v, v, v, 1.0)]
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save()


# ------------------------------------------------------------------------- builder
class Ship:
    def __init__(self, asset_id, accent):
        self.asset_id = asset_id
        self.paint = dict(BASE_PAINT, accent=accent)
        if not TRIM_PATH.exists():
            make_trim(TRIM_PATH)
        image = bpy.data.images.load(str(TRIM_PATH))
        image.pack()
        self.materials = {
            "hull": self._hull_material(image),
            "window": self._light_material("NP3_Window", "#FFD9A0", 2.2),
            "engine": self._light_material("NP3_Engine", "#63D8FF", 3.0),
        }
        scene = bpy.context.scene
        self.collections = {}
        for name in (*LODS, "COLLISION"):
            collection = bpy.data.collections.new(name)
            scene.collection.children.link(collection)
            self.collections[name] = collection
        self.root = bpy.data.objects.new(asset_id, None)
        scene.collection.objects.link(self.root)
        self.root["asset_id"] = asset_id
        self.lod = "LOD0"
        self.count = 0

    def _hull_material(self, image):
        mat = bpy.data.materials.new("NP3_Hull")
        mat.use_nodes = True
        tree = mat.node_tree
        bsdf = tree.nodes.get("Principled BSDF")
        tex = tree.nodes.new("ShaderNodeTexImage")
        tex.image = image
        col = tree.nodes.new("ShaderNodeVertexColor")
        col.layer_name = "Color"
        mix = tree.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        tree.links.new(tex.outputs["Color"], mix.inputs[6])
        tree.links.new(col.outputs["Color"], mix.inputs[7])
        tree.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
        bsdf.inputs["Metallic"].default_value = 0.2
        bsdf.inputs["Roughness"].default_value = 0.55
        return mat

    def _light_material(self, name, hex_color, strength):
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = linear(hex_color)
        bsdf.inputs["Emission Color"].default_value = linear(hex_color)
        bsdf.inputs["Emission Strength"].default_value = strength
        return mat

    # -- primitives ----------------------------------------------------------
    def _args(self, name, paint, collection=None):
        self.count += 1
        material = self.materials.get(paint, self.materials["hull"])
        target = self.collections[collection or self.lod]
        return f"{self.lod}__{name}_{self.count:03d}", material, target

    def _done(self, obj, paint):
        obj["paint"] = paint
        return obj

    def segments(self, full):
        return full if self.lod == "LOD0" else max(6, full - 4) if self.lod == "LOD1" else 6

    def box(self, name, center, size, paint="hull", rotation=None, collection=None):
        n, mat, col = self._args(name, paint, collection)
        return self._done(components.box(n, center, size, mat, col, self.root, self.asset_id,
                                         self.lod, rotation=rotation), paint)

    def cyl(self, name, center, radius, depth, paint="second", axis="Z", segments=12, radius_top=None):
        n, mat, col = self._args(name, paint)
        return self._done(components.cylinder(
            n, center, radius, depth, mat, col, self.root, self.asset_id, self.lod,
            axis=axis, segments=self.segments(segments), radius_top=radius_top), paint)

    def between(self, name, start, end, radius, paint="dark"):
        n, mat, col = self._args(name, paint)
        return self._done(components.cylinder_between(
            n, start, end, radius, mat, col, self.root, self.asset_id, self.lod, segments=6), paint)

    def loft(self, name, sections, paint="hull"):
        """sections: (z, half_width, y_bottom, y_top, chamfer[, center_x])."""
        n, mat, col = self._args(name, paint)
        data = [{"z": s[0], "hx": s[1], "hy": (s[3] - s[2]) / 2, "cy": (s[3] + s[2]) / 2,
                 "chamfer": s[4], "cx": s[5] if len(s) > 5 else 0.0} for s in sections]
        return self._done(components.loft_z(n, data, mat, col, self.root, self.asset_id, self.lod), paint)

    def plate(self, name, points, y, thickness, paint="hull"):
        n, mat, col = self._args(name, paint)
        return self._done(components.prism_xz(
            n, points, y, thickness, mat, col, self.root, self.asset_id, self.lod), paint)

    def quad(self, name, corners, paint):
        n, mat, col = self._args(name, paint)
        bm = bmesh.new()
        bm.faces.new([bm.verts.new(c) for c in corners])
        mesh = bpy.data.meshes.new(f"{n}__Mesh")
        bm.to_mesh(mesh)
        bm.free()
        mesh.materials.append(mat)
        obj = bpy.data.objects.new(n, mesh)
        col.objects.link(obj)
        obj.parent = self.root
        obj.modifiers.new("EXPORT_Triangulate", "TRIANGULATE")
        return self._done(obj, paint)

    def mesh(self, name, vertices, faces, paint="hull"):
        """A part from vertices and faces, wound CCW seen from outside."""
        n, mat, col = self._args(name, paint)
        mesh = bpy.data.meshes.new(f"{n}__Mesh")
        mesh.from_pydata(vertices, [], faces)
        mesh.materials.append(mat)
        obj = bpy.data.objects.new(n, mesh)
        col.objects.link(obj)
        obj.parent = self.root
        obj.modifiers.new("EXPORT_Triangulate", "TRIANGULATE")
        return self._done(obj, paint)

    # -- scale cues ------------------------------------------------------------
    def window(self, x, y, z, side):
        """One window on a face with normal +X (side=1) or -X (side=-1)."""
        h, w = WINDOW_H / 2, WINDOW_W / 2
        corners = [(x, y - h, z + w), (x, y - h, z - w), (x, y + h, z - w), (x, y + h, z + w)]
        self.quad("Window", corners if side > 0 else corners[::-1], "window")

    def window_row(self, x, y, z0, z1, side, skip=4):
        """Window strip between z0 and z1; every `skip`-th slot stays dark."""
        if self.lod == "LOD2":
            return
        z, index = z0, 0
        while z <= z1:
            if index % skip != skip - 1:
                self.window(x, y, z, side)
            z += WINDOW_PITCH
            index += 1

    def windows_on_loft(self, sections, y, z0, z1, skip=4, keep_clear=None):
        """Window rows on both flanks of a lofted hull, following its taper."""
        if self.lod == "LOD2":
            return
        z, index = z0, 0
        while z <= z1:
            for a, b in zip(sections, sections[1:]):
                if a[0] <= z <= b[0]:
                    t = (z - a[0]) / (b[0] - a[0])
                    hx, lo, hi, ch = (a[i] + (b[i] - a[i]) * t for i in range(1, 5))
                    blocked = keep_clear and abs(z - keep_clear[0]) < keep_clear[2] and abs(y - keep_clear[1]) < keep_clear[2]
                    if not blocked and index % skip != skip - 1 and lo + ch < y - 0.2 and y + 0.2 < hi - ch:
                        for side in (-1, 1):
                            self.window(side * (hx + 0.06), y, z, side)
                    break
            z += WINDOW_PITCH
            index += 1

    def hatch(self, x, y, z, radius=1.6):
        """Flush octagonal escape-pod hatch."""
        self.cyl("PodRim", (x, y, z), radius, 0.14, "accent", axis="Y", segments=8)
        self.cyl("PodHatch", (x, y + 0.04, z), radius * 0.74, 0.16, "dark", axis="Y", segments=8)

    def nacelle(self, x, y, z0, z1, radius):
        """Engine pod: collar in front, tapered body, glowing nozzle."""
        length = z1 - z0
        self.cyl("NacelleNose", (x, y, z0 + length * 0.08), radius * 0.55, length * 0.16, "dark",
                 radius_top=radius)
        self.cyl("NacelleBody", (x, y, z0 + length * 0.52), radius, length * 0.72, "hull")
        self.cyl("NacelleBand", (x, y, z0 + length * 0.30), radius * 1.06, length * 0.07, "accent")
        self.cyl("Nozzle", (x, y, z0 + length * 0.93), radius * 0.92, length * 0.10, "dark",
                 radius_top=radius * 0.72)
        self.cyl("EngineGlow", (x, y, z1 - length * 0.01), radius * 0.6, length * 0.02, "engine")
        if self.lod == "LOD0":
            for side in (-1, 1):
                self.box("NacelleRail", (x + side * radius * 0.98, y, z0 + length * 0.58),
                         (radius * 0.16, radius * 0.34, length * 0.46), "second")

    def rcs(self, front, rear, size):
        """Four flank blocks (x, y, z) with nozzles in all six directions.
        Mirrored in crates/game/src/rcs.rs."""
        for (x, y, z), along in ((front, -1), (rear, 1)):
            for side in (-1, 1):
                self.box("RcsBlock", (side * x, y, z), (size * 1.5,) * 3, "second")
                if self.lod == "LOD2":
                    continue
                for dx, dy, dz, axis in ((side, 0, 0, "X"), (0, 1, 0, "Y"), (0, -1, 0, "Y"), (0, 0, along, "Z")):
                    self.cyl("RcsNozzle", (side * x + dx * size * 0.85, y + dy * size * 0.85, z + dz * size * 0.85),
                             size * 0.42, size * 0.3, "dark", axis=axis)

    def niche(self, targets, centre, size, opening):
        """Recess a container berth: cut `targets`, then line, frame and clamp it.
        `centre` and `size` are the container's, `opening` the hull face's y."""
        x, y, z = centre
        w, h, length = size
        ceiling = y + h / 2 + 0.2
        cutter_name = f"{self.lod}__Cutter"
        cutter = components.box(cutter_name, (x, (ceiling + y - h) / 2, z), (w + 0.6, ceiling - y + h, length + 0.4),
                                self.materials["hull"], self.collections[self.lod], self.root,
                                self.asset_id, self.lod)
        for target in targets:
            modifier = target.modifiers.new("Niche", "BOOLEAN")
            modifier.operation = "DIFFERENCE"
            modifier.solver = "EXACT"
            modifier.object = cutter
            target.modifiers.move(len(target.modifiers) - 1, 0)
            bpy.context.view_layer.objects.active = target
            bpy.ops.object.modifier_apply(modifier=modifier.name)
        bpy.data.objects.remove(cutter)
        self.box("BayCeiling", (x, ceiling - 0.08, z), (w + 0.6, 0.14, length + 0.4), "dark")
        for side in (-1, 1):
            self.box("BayRail", (x + side * (w / 2 + 0.5), opening - 0.06, z), (0.45, 0.3, length + 1.4), "accent")
            self.box("BayEnd", (x, opening - 0.06, z + side * (length / 2 + 0.48)), (w + 0.55, 0.3, 0.5), "accent")
        if self.lod == "LOD2":
            return
        for side in (-1, 1):
            for end in (-1, 1):
                self.box("BayClamp", (x + side * (w / 2 + 0.16), (ceiling + y) / 2, z + end * length * 0.3),
                         (0.24, ceiling - y, 0.6), "dark")

    def projectors(self, rig):
        """Flush sockets of the tractor projectors; flaps and lens are drawn by
        crates/game/src/projectors.rs."""
        for projector in RIGS[rig]["projectors"]:
            position, facing, radius = projector["at"], projector["facing"], projector["radius"]
            axis = "XYZ"[[abs(v) for v in facing].index(1)]
            at = lambda lift: tuple(p + f * lift for p, f in zip(position, facing))
            self.cyl("ProjectorRim", at(0.04), radius * 1.3, 0.24, "accent", axis=axis, segments=8)
            self.cyl("ProjectorSocket", at(0.1), radius, 0.28, "dark", axis=axis, segments=8)

    def collision(self, boxes):
        lod, self.lod = self.lod, "LOD0"
        for center, size in boxes:
            self.box("Collision", center, size, "dark", collection="COLLISION")
        self.lod = lod


# --------------------------------------------------------------------------- ships
RIGS = json.loads((ROOT / "assets/container_rigs.json").read_text())
SMALL_BOX = (4.0, 3.6, 8.0)


def scout(s: Ship):
    """Lotse (28 u): arrowhead hull, two outboard nacelles with open slots."""
    detail = s.lod == "LOD0"
    # Broad flanks: tanks and reactor sit beside the sunk container berth
    # (ships/retrofit.py).
    hull = [(-14.5, 0.25, -0.75, -0.25, 0.1), (-9.0, 2.1, -1.3, 0.55, 0.45),
            (-2.0, 4.1, -1.65, 1.25, 0.7), (6.0, 4.0, -1.65, 1.25, 0.7), (11.5, 2.8, -1.1, 1.0, 0.5)]
    s.loft("Hull", hull)
    # The belly only touches the hull: the berth cut leaves no double faces.
    s.loft("Belly", [(-10.0, 0.6, -1.5, -0.9, 0.2), (-4.0, 3.3, -1.75, -1.55, 0.2), (-2.0, 3.3, -1.75, -1.65, 0.2),
                     (6.0, 3.2, -1.75, -1.65, 0.2), (9.0, 3.2, -1.75, -1.35, 0.2)], "second")
    s.projectors("scout")
    for side in (-1, 1):
        s.plate("Strake", [(side * 1.4, -8.0), (side * 4.3, -1.0), (side * 3.4, -1.0)], 0.05, 0.45, "second")
        s.plate("Pylon", [(side * 2.6, -0.5), (side * 8.2, 5.0), (side * 8.2, 8.6), (side * 2.6, 6.4)],
                0.0, 0.5, "hull")
        s.plate("Stripe", [(side * 4.2, 1.83), (side * 7.4, 4.95), (side * 7.4, 5.9), (side * 4.2, 2.78)],
                0.28, 0.08, "accent")
        s.nacelle(side * 9.4, 0.0, 1.5, 13.5, 1.35)
        s.plate("Wingtip", [(side * 10.5, 6.0), (side * 13.0, 10.5), (side * 13.0, 12.0), (side * 10.5, 10.5)],
                0.0, 0.3, "accent")
    # The cockpit is the escape capsule (separate asset); this bulkhead stays behind.
    s.loft("Bulkhead", [(-7.0, 0.3, 0.55, 0.80, 0.05), (-4.8, 0.9, 0.77, 1.02, 0.08),
                        (-2.0, 0.9, 1.05, 1.30, 0.08), (0.4, 0.3, 1.05, 1.30, 0.05)], "dark")
    s.cyl("TurretDeck", (0.0, 1.33, 6.0), 1.55, 0.3, "dark", axis="Y")
    s.loft("Fin", [(7.6, 0.22, 0.4, 1.4, 0.05), (11.0, 0.24, 0.4, 3.8, 0.06), (13.2, 0.14, 2.3, 3.6, 0.04)],
           "accent")
    for x in (-1.15, 1.15):
        s.cyl("MainNozzle", (x, 0.0, 11.9), 0.75, 0.9, "dark", radius_top=0.55)
        s.cyl("MainGlow", (x, 0.0, 12.4), 0.45, 0.12, "engine")
    s.box("GunPort", (0.0, -0.55, -12.6), (0.7, 0.5, 2.2), "dark")
    s.rcs((10.8, 0.0, 4.0), (10.8, 0.0, 11.0), 0.5)
    s.windows_on_loft(hull, 0.35, 1.6, 3.4, skip=5)
    s.windows_on_loft(hull, -0.5, -1.5, 5.0, skip=4)
    if detail:
        for side in (-1, 1):
            s.box("Intake", (side * 3.6, -0.15, 8.2), (0.5, 0.9, 2.6), "dark")
            s.box("Sensor", (side * 1.0, 0.65, -9.2), (0.5, 0.18, 1.4), "accent")
            s.between("Antenna", (side * 9.4, 1.3, 4.0), (side * 9.4, 2.5, 6.0), 0.08)
            for z in (2.6, 4.0):
                s.box("Vent", (side * 1.9, 1.29, z), (0.9, 0.08, 0.5), "dark")
    lod = s.lod  # collision() switches to LOD0; ships/retrofit.py needs the real one
    s.collision([((0, -0.2, -1.5), (8.2, 3.1, 26)), ((-9.4, 0, 7.5), (2.8, 2.8, 12)), ((9.4, 0, 7.5), (2.8, 2.8, 12))])
    s.lod = lod


def miner(s: Ship):
    """Dachs (110 u): open collector maw between two work arms, ore silos aft."""
    detail = s.lod == "LOD0"
    core = [(-31.6, 6.6, -2.9, 4.7, 1.2), (-27.0, 7.7, -3.5, 5.5, 1.4), (10.0, 7.7, -3.5, 5.5, 1.4),
            (34.0, 7.7, -3.5, 5.0, 1.4), (47.0, 6.6, -2.5, 4.0, 1.2)]
    s.loft("Core", core)
    # The two container berths are sunk into the keel (ships/retrofit.py).
    s.loft("Keel", [(-24.0, 4.0, -4.6, -3.5, 0.5), (34.0, 4.2, -4.6, -3.5, 0.5)], "dark")
    s.projectors("miner")
    for side in (-1, 1):
        cx = side * 11.8
        arm = [(-49.0, 1.9, -0.6, 3.0, 0.6, side * 11.2), (-40.0, 3.6, -2.0, 4.1, 0.9, cx),
               (-14.0, 4.0, -2.5, 4.2, 1.0, cx), (8.0, 4.0, -2.5, 3.0, 1.0, cx),
               (42.0, 3.0, -2.0, 0.8, 0.7, side * 11.0)]
        s.loft("Arm", arm, "second")
        s.loft("ArmCap", [(-49.6, 2.1, -0.8, 3.2, 0.6, side * 11.2), (-44.0, 3.45, -1.6, 4.3, 0.9, side * 11.5)],
               "accent")
        s.box("ArmStripe", (cx, 4.36, -27.0), (2.2, 0.18, 24.0), "accent")
        s.cyl("Emitter", (side * 11.2, 1.2, -50.2), 0.9, 2.0, "dark", radius_top=0.55)
        # Square like every utility socket (ships/common.utility_socket).
        s.box("UtilitySocket", (side * 11.22, 3.9, -47.08), (2.5, 1.35, 2.5), "warn")
        for z in (-27.0, -8.0, 24.0):
            s.box("Strut", (side * 7.6, 0.6, z), (3.0, 1.8, 3.2), "dark")
        # Ore silos with hazard bands.
        s.cyl("Silo", (cx, 4.4, 26.0), 3.75, 25.0, "ore", segments=8)
        for z, paint in ((13.8, "dark"), (20.0, "accent"), (26.0, "second"), (32.0, "accent"), (38.2, "dark")):
            s.cyl("SiloBand", (cx, 4.4, z), 3.98, 1.1, paint, segments=8)
        s.cyl("SiloCap", (cx, 4.4, 39.6), 2.4, 1.8, "second", radius_top=1.4)
        s.nacelle(side * 9.4, -0.8, 38.0, 58.0, 2.5)
        s.box("EnginePylon", (side * 7.2, -0.6, 42.0), (3.4, 1.0, 8.0), "second")
        s.windows_on_loft([(z, x, lo, hi, ch) for z, x, lo, hi, ch in core if side > 0], 3.9, -22.0, 9.0)
        for y in (0.4, -1.1):
            s.window_row(side * (11.8 + 4.06), y, -13.0, 6.0, side, skip=5)
    s.rcs((15.7, 1.0, -28.0), (14.6, -0.5, 30.0), 1.1)
    # Throat of the collector between the arms. The grate only frames the two
    # stacked mining drone hatches (ships/retrofit.py); their door halves slide
    # sideways over the free face.
    s.box("MawBack", (0.0, 0.9, -32.4), (13.6, 7.7, 1.6), "dark")
    for y in (-2.75, 4.55):
        s.box("MawGrate", (0.0, y, -33.4), (13.8, 0.5, 0.7), "accent")
    for x in (-6.3, 6.3):
        s.box("MawPost", (x, 0.9, -33.4), (0.36, 6.8, 0.7), "accent")
    s.box("Gantry", (0.0, 5.3, -33.6), (16.0, 1.3, 2.6), "second")
    s.box("UtilitySocket", (0.0, 6.03, -33.88), (2.5, 0.16, 2.5), "warn")
    s.box("UtilityBed", (0.0, 6.07, -33.88), (1.8, 0.16, 1.8), "dark")
    # A small ship: one glazed, framed cockpit instead of a bridge deck.
    s.loft("CockpitBase", [(-16.0, 1.6, 5.3, 5.8, 0.15), (-14.0, 2.8, 5.3, 6.3, 0.3), (-8.0, 2.8, 5.3, 6.3, 0.3),
                           (-6.6, 2.0, 5.3, 6.0, 0.2)], "dark")
    s.loft("Canopy", [(-15.4, 0.9, 6.0, 6.5, 0.15), (-12.8, 2.2, 6.1, 8.3, 0.9), (-10.0, 2.2, 6.1, 8.3, 0.9),
                      (-9.4, 2.0, 6.1, 8.0, 0.8)], "canopy")
    s.loft("CockpitHood", [(-9.5, 2.3, 6.0, 8.45, 0.9), (-7.0, 1.7, 5.9, 7.4, 0.6)])
    s.box("CanopyRib", (0.0, 8.36, -11.4), (0.35, 0.18, 3.0), "hull")
    s.box("CanopyBow", (0.0, 8.36, -12.7), (3.0, 0.2, 0.35), "hull")
    s.cyl("BowTurretDeck", (0.0, 5.88, -23.1), 3.2, 0.78, "dark", axis="Y")
    s.loft("AftDeck", [(13.0, 3.4, 5.0, 7.0, 0.7), (16.0, 4.6, 5.0, 7.9, 0.8), (27.0, 4.6, 5.0, 7.9, 0.8),
                       (32.0, 3.0, 4.6, 6.2, 0.6)])
    s.cyl("AftTurretDeck", (0.0, 8.07, 20.9), 3.2, 0.36, "dark", axis="Y")
    for side in (-1, 1):
        s.window_row(side * 4.67, 6.4, 16.8, 26.4, side)
    if detail:
        for side in (-1, 1):
            s.between("OreFeed", (side * 6.9, 5.9, -2.0), (side * 9.5, 7.6, 14.0), 0.7, "second")
            s.between("Pipe", (side * 6.9, 2.4, -20.0), (side * 6.9, 2.4, 33.0), 0.45)
            s.between("Mast", (side * 3.2, 9.2, -7.5), (side * 3.2, 13.5, -5.5), 0.14)
            s.box("Lamp", (side * 11.2, 3.35, -46.6), (0.9, 0.35, 0.5), "window")
            for z in (-38.0, -30.0, -22.0, -14.0, -6.0, 2.0):
                # Arm top falls from y=4.2 (z=-14) to 3.0 (z=8).
                top = 4.2 - max(0.0, z + 14.0) * (1.2 / 22.0) if z >= -40.0 else 4.1
                tilt = Matrix.Rotation(math.atan(1.2 / 22.0), 4, "X") if z > -14.0 else None
                s.box("ArmPlate", (side * 13.4, top + 0.06, z), (2.4, 0.25, 5.4), "hull", rotation=tilt)
                s.box("Tooth", (side * 7.9, 1.0, z - 2.0), (0.9, 1.2, 1.4), "dark")
            for z in (38.0, 41.0, 44.0):
                s.box("Radiator", (0.0 + side * 3.0, 4.75 - (z - 38.0) * 0.1, z), (3.6, 0.5, 1.6), "dark")
    lod = s.lod  # collision() switches to LOD0; ships/retrofit.py needs the real one
    s.collision([((0, 1, 7), (15.4, 10, 80)), ((-11.8, 2, -3), (8.5, 8, 93)), ((11.8, 2, -3), (8.5, 8, 93))])
    s.lod = lod


CONTAINER_X, CONTAINER_Z = 16.3, (-24.0, 3.0, 30.0)  # mirrored in crates/game/src/cargo_containers.rs


def container(paint):
    """Jettisonable 24 u cargo container, origin at its centre line (y=0 matches the hauler)."""
    def build_container(s: Ship):
        s.loft("Container", [(-12.0, 4.6, -4.0, 6.2, 1.0), (-10.6, 5.8, -5.0, 7.3, 1.2),
                             (10.6, 5.8, -5.0, 7.3, 1.2), (12.0, 4.6, -4.0, 6.2, 1.0)], paint)
        if s.lod != "LOD2":
            for rib in (-7.0, 0.0, 7.0):
                s.box("Rib", (0.0, 1.15, rib), (11.95, 12.6, 0.9), "dark")
        for side in (-1, 1):
            for z in (-9.0, 9.0):
                s.cyl("Thruster", (side * 5.95, -2.0, z), 0.7, 0.5, "dark", axis="X")
        if s.lod == "LOD0":
            for side in (-1, 1):
                s.box("Label", (side * 5.86, 3.6, -3.5), (0.12, 1.6, 4.2), "glass")
            for lid in (-6.0, 6.0):
                s.box("Lid", (0.0, 7.4, lid), (6.0, 0.35, 7.0), "second")
        s.collision([((0, 1.15, 0), (11.6, 12.3, 24))])
    return build_container


def cockpit_capsule(s: Ship):
    """Scout cockpit = escape capsule. Origin sits at scout (0, 1.2, -3.3)."""
    s.loft("Canopy", [(-4.1, 0.35, -0.6, -0.3, 0.1), (-1.5, 1.25, -0.4, 0.95, 0.55),
                      (2.1, 0.95, -0.2, 0.7, 0.45), (4.1, 0.35, -0.1, 0.15, 0.1)], "glass")
    s.box("CanopyFrame", (0.0, 0.55, 0.3), (2.15, 0.25, 0.3), "dark")
    # Pressure tub: hidden inside the hull while docked.
    s.loft("Tub", [(-3.0, 0.45, -1.0, -0.55, 0.1), (-1.0, 1.0, -1.25, -0.35, 0.3),
                   (2.6, 0.85, -1.2, -0.3, 0.25), (3.6, 0.4, -0.9, -0.3, 0.1)], "hull")
    s.cyl("PodGlow", (0.0, -0.75, 3.65), 0.25, 0.14, "engine")
    for x in (-0.5, 0.5):
        s.cyl("Thruster", (x, -1.3, 1.5), 0.24, 0.3, "dark", axis="Y", radius_top=0.16)
    for x in (-1.1, 1.1):
        s.cyl("BrakeThruster", (x, 0.62, 0.3), 0.18, 0.24, "dark", axis="Y")
    s.collision([((0, 0, 0), (2.5, 2.2, 8.2))])


def rescue_capsule(length, width, height, door=False):
    """Conical octagonal pressure capsule, nose to -Z, origin at its centre."""
    def build_capsule(s: Ship):
        half, w, h = length / 2, width / 2, height / 2
        # A door needs a taller flat flank, so the edges are cut less.
        cut = h * (0.35 if door else 0.55)
        s.loft("Pod", [(-half, w * 0.35, -h * 0.35, h * 0.35, h * 0.2), (-half * 0.45, w, -h, h, cut),
                       (half * 0.6, w, -h, h, cut), (half * 0.85, w * 0.7, -h * 0.7, h * 0.7, h * 0.35)], "hull")
        s.loft("Collar", [(half * 0.15, w * 1.03, -h * 1.03, h * 1.03, cut),
                          (half * 0.38, w * 1.03, -h * 1.03, h * 1.03, cut)], "accent")
        for x in (-w * 0.35, w * 0.35):
            s.cyl("Thruster", (x, 0.0, half * 0.92), h * 0.35, length * 0.09, "dark")
            s.cyl("ThrusterGlow", (x, 0.0, half * 0.97), h * 0.22, 0.1, "engine")
        for z in (-length * 0.25, length * 0.25):
            s.cyl("LiftThruster", (0.0, -h - 0.05, z), h * 0.4, 0.3, "dark", axis="Y")
        for x in (-w * 0.5, w * 0.5):
            s.cyl("BrakeThruster", (x, h, half * 0.5), h * 0.2, 0.16, "dark", axis="Y")
        if s.lod != "LOD2":
            s.cyl("Hatch", (0.0, h, -half * 0.15), w * 0.4, 0.16, "dark", axis="Y", segments=8)
            s.box("Visor", (0.0, h * 0.55, -half * 0.68), (w * 0.8, h * 0.25, length * 0.07), "glass")
        if door and s.lod != "LOD2":
            # Boarding hatch and windows in the standard sizes, on both flanks.
            for side in (-1, 1):
                s.box("DoorFrame", (side * (w + 0.02), -0.15, -0.1), (0.08, 2.0, 1.3), "accent")
                s.box("Door", (side * (w + 0.06), -0.15, -0.1), (0.08, 1.8, 1.1), "dark")
                s.box("DoorHandle", (side * (w + 0.12), -0.2, 0.25), (0.06, 0.3, 0.1), "hull")
                for z in (-1.35, half * 0.5):
                    s.window(side * (w * (1.03 if z > 0 and z < half * 0.38 else 1.0) + 0.04), 0.4, z, side)
        s.collision([((0, 0, 0), (width, height, length))])
    return build_capsule


def small_container(s: Ship):
    """Jettisonable 8 u cargo pod for small ships, 4 u wide and 3.6 u high."""
    s.loft("Container", [(-4.0, 1.5, -1.4, 1.4, 0.4), (-3.5, 2.0, -1.8, 1.8, 0.5),
                         (3.5, 2.0, -1.8, 1.8, 0.5), (4.0, 1.5, -1.4, 1.4, 0.4)], "hull")
    if s.lod != "LOD2":
        for z in (-2.4, 2.4):
            s.box("Band", (0.0, 0.0, z), (4.08, 3.68, 0.5), "dark")
        s.box("Label", (0.0, 1.82, 0.0), (2.2, 0.1, 2.6), "accent")
    s.collision([((0, 0, 0), (4.0, 3.6, 8.0))])


def hauler(s: Ship):
    """Holk (172 u): command block, broad cargo hull with six containers sunk
    into its flanks (ships/retrofit.py)."""
    detail = s.lod == "LOD0"
    bow = [(-86.0, 3.0, -3.0, 2.0, 1.0), (-72.0, 11.0, -7.0, 8.0, 2.5), (-60.0, 15.0, -8.4, 12.4, 3.0),
           (-44.0, 15.0, -8.4, 12.4, 3.0), (-38.0, 10.0, -7.0, 10.0, 2.0)]
    s.loft("CommandBlock", bow)
    s.loft("Chin", [(-80.0, 3.0, -6.0, -2.6, 0.8), (-60.0, 9.0, -10.0, -7.6, 1.0), (-44.0, 9.0, -10.0, -7.6, 1.0)],
           "second")
    for y in (-4.5, -4.5 + DECK, -4.5 + 2 * DECK, -4.5 + 3 * DECK, -4.5 + 4 * DECK):
        s.windows_on_loft(bow, y, -72.0, -41.0, keep_clear=(-52.0, 2.6, 4.2))
    # A single-deck bridge: small against the hull, which is the point.
    # Wide enough to take the two capsule berths (ships/retrofit.py).
    s.loft("Brow", [(-64.0, 7.0, 10.8, 12.8, 0.3), (-60.0, 12.0, 12.4, 13.2, 0.4), (-58.0, 13.9, 12.4, 13.2, 0.4),
                    (-45.0, 13.9, 12.4, 13.2, 0.4), (-42.0, 9.0, 11.8, 12.6, 0.3)], "second")
    # Panorama bridge: one glazed deck, five slanted panes, small against the hull.
    s.loft("BridgeGlass", [(-58.0, 4.6, 12.9, 13.2, 0.1), (-55.5, 5.5, 12.9, 14.7, 0.15),
                           (-52.6, 5.5, 12.9, 14.7, 0.15)], "canopy")
    s.loft("BridgeAft", [(-52.6, 5.4, 12.9, 14.7, 0.15), (-50.0, 5.0, 12.9, 14.7, 0.3),
                         (-47.0, 3.4, 12.9, 13.7, 0.2)])
    s.loft("BridgeRoof", [(-55.9, 5.8, 14.68, 15.2, 0.15), (-50.0, 5.4, 14.68, 15.2, 0.2)])
    if s.lod != "LOD2":
        for f in (-0.99, -0.6, -0.2, 0.2, 0.6, 0.99):
            s.between("Mullion", (f * 4.6, 13.22, -58.02), (f * 5.5, 14.72, -55.52), 0.11, "dark")
        for side in (-1, 1):
            s.box("SideMullion", (side * 5.52, 13.8, -54.2), (0.12, 1.8, 0.25), "dark")
    for side in (-1, 1):
        s.box("BowStripe", (side * 15.06, 9.4, -52.0), (0.2, 1.4, 16.0), "accent")
    # Cargo hull: reactor, tanks and decks between the two rows of berths.
    s.loft("Spine", [(-40.0, 15.0, -8.5, 10.6, 1.4), (-37.5, 18.4, -8.5, 10.6, 1.4),
                     (44.0, 18.4, -8.5, 10.6, 1.4), (48.0, 14.0, -8.5, 10.6, 1.4)], "second")
    s.loft("SpineDeck", [(-38.0, 4.5, 9.4, 12.6, 1.0), (48.1, 4.5, 9.4, 12.6, 1.0)])
    s.cyl("DorsalTurretDeck", (0.0, 12.86, 23.4), 3.8, 0.54, "dark", axis="Y")
    s.cyl("HeavyTurretDeck", (0.0, 12.86, 2.0), 3.8, 0.54, "dark", axis="Y")
    for side in (-1, 1):
        s.box("SpineStripe", (side * 14.0, 10.62, 3.2), (1.0, 0.12, 76.0), "accent")
        s.between("SpinePipe", (side * 5.6, 10.8, -37.0), (side * 5.6, 10.8, 47.0), 0.7)
        # Deck windows on the walls between the berths.
        if s.lod != "LOD2":
            for z in (-10.5, 16.5):
                for y in (-3.0, 0.0, 3.0, 6.0):
                    s.window(side * 18.46, y, z, side)
        # Side defence turrets sit on the command block, never on cargo.
        s.cyl("SideTurretRing", (side * 15.2, 2.6, -52.0), 3.0, 0.6, "dark", axis="X")
        # Sponsons on the shoulders carry the two bow guns (HAULER_HARDPOINTS)
        # at y=7: the hull narrows ahead of them, so their line of fire is free.
        s.loft("GunSponson", [(-67.0, 2.0, 4.4, 5.8, 0.3, side * 16.0), (-65.0, 3.5, 3.8, 5.8, 0.4, side * 15.5),
                              (-55.5, 3.5, 3.8, 5.8, 0.4, side * 15.5)])
        s.cyl("GunPedestal", (side * 18.0, 6.35, -62.0), 0.9, 1.2, "dark", axis="Y")
    s.rcs((15.2, -2.0, -58.0), (14.2, -2.0, 70.0), 1.6)
    s.projectors("hauler")
    # Engine block and the separated nacelles.
    stern = [(48.0, 9.0, -7.0, 10.0, 2.0), (54.0, 14.0, -8.8, 11.0, 3.0), (76.0, 14.0, -8.8, 11.0, 3.0),
             (84.0, 10.0, -6.0, 8.0, 2.0)]
    s.loft("EngineBlock", stern)
    # No row above y=0: the drone hatches sit there (ships/retrofit.py).
    for y in (-3.0, 0.0):
        s.windows_on_loft(stern, y, 58.0, 74.0, skip=3)
    for x in (-7.8, -2.6, 2.6, 7.8):
        s.cyl("MainNozzle", (x, 0.0, 84.8), 2.5, 3.4, "dark", radius_top=2.0)
        s.cyl("MainGlow", (x, 0.0, 86.6), 1.6, 0.3, "engine")
    for side in (-1, 1):
        s.plate("NacellePylon", [(side * 12.0, 58.0), (side * 18.0, 62.0), (side * 18.0, 72.0), (side * 12.0, 74.0)],
                9.0, 1.6, "second")
        s.nacelle(side * 21.0, 10.0, 48.0, 84.0, 4.6)
        s.box("SternStripe", (side * 14.06, 7.0, 66.0), (0.2, 1.4, 18.0), "accent")
    if detail:
        for z in (-30.0, -16.0, -2.0, 12.0, 38.0):
            s.box("DeckPlate", (0.0, 12.75, z), (6.6, 0.3, 9.0), "second")
            s.box("DeckHatch", (0.0, 12.98, z - 2.0), (2.4, 0.18, 2.4), "dark")
        for side in (-1, 1):
            s.between("Mast", (side * 6.0, 13.6, -45.0), (side * 6.0, 21.0, -41.0), 0.25)
            for z in (58.0, 63.0, 68.0, 73.0):
                s.box("Radiator", (side * 8.0, 11.3, z), (7.0, 0.7, 2.6), "dark")
    lod = s.lod  # collision() switches to LOD0; ships/retrofit.py needs the real one
    s.collision([((0, 2, -62), (30, 22, 48)), ((0, 1.2, 3), (36.8, 19, 84)), ((0, 3, 66), (52, 24, 40)),
                 ((-15.5, 4.8, -61.25), (7, 2, 11.5)), ((15.5, 4.8, -61.25), (7, 2, 11.5))])
    s.lod = lod


def blast_door(s: Ship):
    """Armoured deck leaf, 9 u wide and 70.4 u long; four of them close a
    deck bay of ships/common.DECK_BAY."""
    s.box("Slab", (0.0, 0.0, 0.0), (9.0, 0.7, 70.4), "dark")
    if s.lod == "LOD2":
        return
    for z in (-28.0, -14.0, 0.0, 14.0, 28.0):
        s.box("Plate", (0.0, 0.42, z), (6.6, 0.18, 12.2), "second")
    for x in (-4.0, 4.0):
        s.box("Seam", (x, 0.44, 0.0), (0.55, 0.2, 69.6), "accent")
    if s.lod == "LOD0":
        for z in (-21.0, -7.0, 7.0, 21.0):
            s.box("Latch", (0.0, 0.5, z), (3.0, 0.22, 0.6), "hull")
    s.collision([((0, 0, 0), (9.0, 0.9, 70.4))])


# Amboss: hull top, bay deck (top of the bay), centre of the bay along z.
# The deck sits 0.05 proud of the hull, so their faces do not flicker.
WERFT_TOP, WERFT_DECK, WERFT_BAY_Z = 8.95, 9.0, -5.0
# (z, half_width, y_bottom, y_top, bottom chamfer, top chamfer)
WERFT_HULL = [
    (-87.0, 1.5, -2.5, 1.0, 0.6, 0.6), (-74.0, 11.0, -9.0, 5.0, 3.5, 2.0),
    (-60.0, 22.0, -15.0, 8.5, 5.5, 2.0), (-46.0, 29.0, -18.0, WERFT_TOP, 6.0, 2.0),
    (34.0, 29.0, -18.0, WERFT_TOP, 6.0, 2.0), (46.0, 25.0, -16.0, WERFT_TOP, 6.0, 2.0),
    (62.0, 18.0, -11.0, WERFT_TOP, 5.0, 2.0), (77.0, 10.0, -6.0, 6.0, 3.5, 2.0),
]


def octagon_loft(s: Ship, name, sections, paint="hull"):
    """Like ``Ship.loft`` with separate bottom and top chamfers, so the deck
    stays flat almost up to the flanks."""
    vertices, faces = [], []
    for z, x, low, high, under, over in sections:
        under, over = min(under, x * 0.45), min(over, x * 0.45)
        vertices += [(px, py, z) for px, py in (
            (-x + under, low), (x - under, low), (x, low + under), (x, high - over),
            (x - over, high), (-x + over, high), (-x, high - over), (-x, low + under))]
    faces.append(tuple(range(7, -1, -1)))
    for ring in range(len(sections) - 1):
        first = ring * 8
        for index in range(8):
            after = (index + 1) % 8
            faces.append((first + index, first + after, first + 8 + after, first + 8 + index))
    faces.append(tuple(range(len(vertices) - 8, len(vertices))))
    return s.mesh(name, vertices, faces, paint)


def werft(s: Ship):
    """Amboss (169 u): broad dock ship with one deck bay for any craft with
    landing gear and four large containers in two rows under the belly."""
    common = importlib.import_module("ships.common")
    detail = s.lod == "LOD0"
    deck, z = WERFT_DECK, WERFT_BAY_Z
    width, depth, length = common.DECK_BAY
    floor, half = deck - depth, length / 2
    octagon_loft(s, "Hull", WERFT_HULL)
    # The slot for the bay; its floor and walls (deck_bay) hide the cut faces.
    common.cut(s, (0.0, (floor - 2.5 + deck + 1.0) / 2, z), (width + 0.4, deck + 1.0 - floor + 2.5, length))
    common.deck_bay(s, 0.0, deck, z)
    if s.lod != "LOD2":
        # One pad for each of the two berths (crates/simulation/src/docking.rs).
        for centre in (z - 17.5, z + 17.5):
            s.box("Cradle", (0.0, floor + 0.2, centre), (9.0, 0.4, 14.0), "dark")
            for side in (-1, 1):
                for offset in (-9.0, 9.0):
                    s.box("FloorLamp", (side * 9.0, floor + 0.08, centre + offset), (0.8, 0.14, 0.8), "window")
    # Flanks: accent line under the deck, grey armour belt low on the sides.
    for side in (-1, 1):
        s.box("FlankStripe", (side * 29.02, 4.6, -6.0), (0.2, 1.0, 72.0), "accent")
        s.box("Belt", (side * 28.98, -10.0, -6.0), (0.2, 3.6, 72.0), "second")
        for y in (1.2, 2.8):
            s.window_row(side * 29.06, y, -38.0, 30.0, side, skip=4)
    bow = [(a, b, c, d, e) for a, b, c, d, e, _ in WERFT_HULL]
    for y in (-8.0, -3.0, 1.0):
        s.windows_on_loft(bow[:4], y, -58.0, -47.0, skip=4)
    for y in (-3.0, 1.0):
        s.windows_on_loft(bow[4:], y, 36.0, 60.0, skip=4)
    # Engines on short pylons, fins behind them.
    for side in (-1, 1):
        s.nacelle(side * 20.0, 0.0, 47.0, 82.0, 4.0)
        s.plate("Pylon", [(side * 12.0, 50.0), (side * 18.0, 58.0), (side * 18.0, 72.0), (side * 10.0, 66.0)],
                0.0, 1.6, "second")
        s.plate("Canard", [(side * 14.0, -70.0), (side * 27.0, -55.0), (side * 27.0, -52.0), (side * 21.0, -55.0)],
                -3.0, 0.6, "accent")
        s.cyl("MainNozzle", (side * 5.0, 0.0, 77.6), 2.8, 1.6, "dark", radius_top=2.1)
        s.cyl("MainGlow", (side * 5.0, 0.0, 78.6), 1.8, 0.3, "engine")
        s.cyl("ArmSocket", (side * 12.0, 8.75, -53.0), 1.6, 0.6, "dark", axis="Y", segments=8)
        s.cyl("ArmSocket", (side * 12.0, 9.1, 39.0), 1.6, 0.6, "dark", axis="Y", segments=8)
    # Frame of the build drone bay, two hatches per flank (ships/retrofit.py).
    if s.lod != "LOD2":
        for side in (-1, 1):
            s.box("BuildBayLine", (side * 29.05, -4.05, -27.5), (0.14, 0.24, 22.6), "accent")
            for end in (-38.8, -16.2):
                s.box("BuildBayPost", (side * 29.05, -6.0, end), (0.14, 3.8, 0.5), "accent")
    s.rcs((26.9, -4.0, -51.0), (27.4, -4.0, 40.0), 1.4)
    s.projectors("amboss")
    # Low, streamlined control deck on the stern.
    s.loft("DeckBase", [(37.0, 3.4, 8.7, 11.4, 0.6), (43.0, 5.0, 8.7, 12.4, 0.8), (57.0, 3.4, 8.7, 11.8, 0.8)],
           "second")
    s.loft("DeckGlass", [(38.6, 2.4, 11.0, 11.6, 0.2), (42.0, 3.4, 11.8, 14.0, 1.0), (46.0, 3.4, 11.8, 14.0, 1.0)],
           "canopy")
    s.loft("DeckAft", [(46.0, 3.4, 11.8, 14.1, 1.0), (52.0, 2.2, 11.4, 13.0, 0.6), (58.0, 1.0, 10.6, 11.6, 0.3)])
    s.cyl("TurretDeck", (0.0, 8.75, -57.0), 3.0, 0.4, "dark", axis="Y")
    s.cyl("TurretDeck", (0.0, 8.2, 66.0), 3.0, 0.5, "dark", axis="Y")
    if detail:
        for side in (-1, 1):
            s.between("Mast", (side * 2.0, 13.8, 47.0), (side * 2.4, 16.0, 49.5), 0.16)
    lod = s.lod  # collision() switches to LOD0; ships/retrofit.py needs the real one
    s.collision([((0, -5, -66), (34, 22, 40)), ((-23.5, -4.5, -5), (11, 27, 82)),
                 ((23.5, -4.5, -5), (11, 27, 82)), ((0, -12.5, -5), (36, 11, 82)),
                 ((0, -3, 57), (48, 22, 42))])
    s.lod = lod


SHIPS = {
    "werft": ("ship.concept.01.werft", "construction_ships", "#D9A521", werft, None),
    "blast_door": ("part.v3.blast_door", "construction_ships", "#D9A521", blast_door, None),
    "scout": ("ship.m2.scout", "scout_capsule", "#2E86AB", scout, "SCOUT_HARDPOINTS"),
    "miner": ("ship.concept.11.schuerfer", "mining_capsule", "#E5831F", miner, "MINER_HARDPOINTS"),
    "hauler": ("ship.m2.hauler", "m2_ships", "#B4492F", hauler, "HAULER_HARDPOINTS"),
    "capsule_scout": ("utility.escape_capsule.scout", "scout_capsule", "#2E86AB", cockpit_capsule, None),
    "capsule_medium": ("utility.escape_capsule.medium", "escape_capsules", "#E5831F",
                       rescue_capsule(7.2, 4.4, 3.0, door=True), None),
    "capsule_large": ("utility.escape_capsule.large", "escape_capsules", "#B4492F",
                      rescue_capsule(9.8, 6.2, 2.7), None),
    "container_small": ("cargo.container.v3.small", "m2_ships", "#D9A521", small_container, None),
    "container_light": ("cargo.container.m2.light", "m2_ships", "#B4492F", container("hull"), None),
    "container_rust": ("cargo.container.m2.rust", "m2_ships", "#B4492F", container("accent"), None),
}


# Every other station has a module of its own, imported only when it is built.
STATION_MODULES = {f"station_{p.stem}": p.stem for p in sorted((Path(__file__).parent / "stations").glob("*.py"))
                   if p.stem not in ("__init__", "common")}


# Fleet ships, drones and parts have a module each (ships/common.py), some
# drones live in drones/.  Key -> module to import.
SHIP_MODULES = {p.stem: f"{folder}.{p.stem}" for folder in ("ships", "drones")
                for p in sorted((Path(__file__).parent / folder).glob("*.py"))
                if p.stem not in ("__init__", "common", "retrofit")}


def module_entry(stem):
    module = importlib.import_module(SHIP_MODULES[stem])

    def builder(ship):
        module.build(ship)
        importlib.import_module("ships.common").finish(ship, module.LAYOUT)

    return (module.ASSET_ID, module.GROUP, module.ACCENT, builder, None)


def cockpit_of(stem: str):
    """Cockpit capsule of a ship module, or None."""
    return importlib.import_module(SHIP_MODULES[stem]).LAYOUT.get("cockpit")


# Ships whose cockpit is their escape capsule: a second model each.
COCKPITS = {f"capsule_{stem}": stem for stem in SHIP_MODULES if cockpit_of(stem)}


def split_cockpit(ship: Ship, spec, keep: str, containers):
    """Keep the hull or the cockpit of a finished module; the latter moves to
    its own origin and gets its jets and a box collision."""
    from ships import common

    for lod in LODS:
        ship.lod = lod
        common.split(ship, spec, keep, containers)
        if keep == "cockpit":
            common.cockpit_jets(ship, spec)
    if keep != "cockpit":
        return
    bpy.context.view_layer.update()
    shift = Matrix.Translation(-Vector(spec["at"]))
    for lod in LODS:
        for obj in ship.collections[lod].objects:
            obj.data.transform(shift)
    for obj in list(ship.collections["COLLISION"].objects):
        bpy.data.objects.remove(obj)
    points = [v.co for obj in ship.collections["LOD0"].objects for v in obj.data.vertices]
    low = [min(p[i] for p in points) for i in range(3)]
    high = [max(p[i] for p in points) for i in range(3)]
    ship.collision([(tuple((a + b) / 2 for a, b in zip(low, high)), tuple(b - a for a, b in zip(low, high)))])


def check_module(ship: Ship, stem: str):
    """Sizes, bays, landing gear and triangle budgets of a ship module."""
    from ships import common

    module = importlib.import_module(SHIP_MODULES[stem])
    counts, points = [], []
    for lod in LODS:
        derived = derive(ship, lod)
        total = 0
        for obj in derived:
            obj.data.calc_loop_triangles()
            total += len(obj.data.loop_triangles)
            if lod == "LOD0":
                points.extend(tuple(v.co) for v in obj.data.vertices)
        counts.append(total)
        for obj in derived:
            mesh = obj.data
            bpy.data.objects.remove(obj)
            bpy.data.meshes.remove(mesh)
    errors = common.check(module.ASSET_ID, module.CLASS, module.LAYOUT, points, counts)
    if errors:
        raise SystemExit(f"{module.ASSET_ID}: " + "; ".join(errors))


def station_entry(stem):
    module = importlib.import_module(f"stations.{stem}")
    return (f"station.{stem}", "stations", module.ACCENT, module.build, None)


# --------------------------------------------------------------- export and previews
def derive(ship: Ship, collection_name: str):
    """Evaluated, joined copies per material with UVs and vertex colours."""
    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    buckets = {}
    for obj in ship.collections[collection_name].objects:
        evaluated = obj.evaluated_get(depsgraph)
        mesh = evaluated.to_mesh()
        mat = obj.data.materials[0]
        bucket = buckets.setdefault(mat.name, {"mat": mat, "verts": [], "faces": [], "colors": [], "uvs": []})
        color = linear(ship.paint.get(obj["paint"], "#FFFFFF"))
        for polygon in mesh.polygons:
            normal = polygon.normal
            axis = max(range(3), key=lambda i: abs(normal[i]))
            u_axis, v_axis = {0: (2, 1), 1: (0, 2), 2: (0, 1)}[axis]
            start = len(bucket["verts"])
            for index in polygon.vertices:
                co = mesh.vertices[index].co
                bucket["verts"].append(co.copy())
                bucket["uvs"].append((co[u_axis] / TRIM_UNITS, co[v_axis] / TRIM_UNITS))
                bucket["colors"].append(color)
            bucket["faces"].append(list(range(start, len(bucket["verts"]))))
        evaluated.to_mesh_clear()
    result = []
    for name, data in sorted(buckets.items()):
        mesh = bpy.data.meshes.new(f"{collection_name}__{name}")
        mesh.from_pydata(data["verts"], [], data["faces"])
        mesh.materials.append(data["mat"])
        uv = mesh.uv_layers.new(name="UVMap")
        colors = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        for loop in mesh.loops:
            uv.data[loop.index].uv = data["uvs"][loop.vertex_index]
        for index, color in enumerate(data["colors"]):
            colors.data[index].color = color
        obj = bpy.data.objects.new(mesh.name, mesh)
        bpy.context.scene.collection.objects.link(obj)
        obj.parent = ship.root
        result.append(obj)
    return result


def export(ship: Ship, objects, path: Path, collision=False):
    path.parent.mkdir(parents=True, exist_ok=True)
    for obj in bpy.context.scene.objects:
        obj.select_set(False)
    ship.root.select_set(True)
    for obj in objects:
        obj.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(path), export_format="GLB", use_selection=True, export_yup=False,
        export_apply=collision, export_animations=False, export_cameras=False, export_lights=False,
        export_materials="NONE" if collision else "EXPORT", export_texcoords=not collision,
        export_normals=True, export_all_vertex_colors=False, check_existing=False, will_save_settings=False,
    )


def sha256(path: Path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def look_at(camera, position, target):
    forward = (Vector(target) - Vector(position)).normalized()
    up = Vector((0, 1, 0)) if abs(forward.y) < 0.98 else Vector((1, 0, 0))
    right = forward.cross(up).normalized()
    true_up = right.cross(forward)
    rotation = Matrix((right, true_up, -forward)).transposed()
    camera.matrix_world = Matrix.Translation(position) @ rotation.to_4x4()


def render_previews(ship: Ship, objects, folder: Path, bounds):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 32
    scene.cycles.use_denoising = bool(getattr(bpy.app.build_options, "openimagedenoise", False))
    scene.render.resolution_x, scene.render.resolution_y = 1200, 750
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("preview")
    world.use_nodes = True
    background = world.node_tree.nodes["Background"]
    background.inputs["Color"].default_value = linear("#141A24")
    background.inputs["Strength"].default_value = 1.0
    scene.world = world
    for direction, energy, color in (((0.6, 1.0, -0.5), 3.4, (1.0, 0.95, 0.86)),
                                     ((-1.0, 0.3, 0.4), 1.5, (0.62, 0.74, 1.0)),
                                     ((0.2, 0.2, 1.0), 1.0, (0.8, 0.85, 1.0))):
        light = bpy.data.lights.new("sun", "SUN")
        light.energy, light.color = energy, color
        lamp = bpy.data.objects.new("sun", light)
        scene.collection.objects.link(lamp)
        lamp.rotation_euler = Vector(direction).normalized().to_track_quat("Z", "Y").to_euler()
    for name, collection in ship.collections.items():
        collection.hide_render = True
    camera_data = bpy.data.cameras.new("cam")
    camera_data.lens = 70
    camera_data.clip_end = 20000
    camera = bpy.data.objects.new("cam", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    low, high = bounds
    center = (Vector(low) + Vector(high)) / 2
    radius = (Vector(high) - Vector(low)).length / 2
    views = {"three_quarter": (0.75, 0.55, -0.75), "chase": (0.28, 0.42, 1.0),
             "top": (0.0, 1.0, 0.001), "side": (1.0, 0.06, 0.0)}
    paths = []
    for view, direction in views.items():
        look_at(camera, center + Vector(direction).normalized() * radius * 4.1, center)
        path = folder / f"{ship.asset_id}.{view}.png"
        scene.render.filepath = str(path)
        bpy.ops.render.render(write_still=True)
        paths.append(path)
    return paths


def check_budget(ship: Ship, stem: str):
    """Stations keep triangle budgets per LOD (stations/common.py).  Converted
    ones fail the build, the others only warn until they are rebuilt."""
    from stations import common

    over = []
    for lod in LODS:
        derived = derive(ship, lod)
        triangles = 0
        for obj in derived:
            obj.data.calc_loop_triangles()
            triangles += len(obj.data.loop_triangles)
        for obj in derived:
            mesh = obj.data
            bpy.data.objects.remove(obj)
            bpy.data.meshes.remove(mesh)
        if triangles > common.BUDGETS[lod]:
            over.append(f"{lod} has {triangles} triangles, budget {common.BUDGETS[lod]}")
    if not over:
        return
    message = f"{ship.asset_id}: " + "; ".join(over)
    if common.converted(importlib.import_module(f"stations.{stem}").LAYOUT):
        raise SystemExit(message)
    print("WARNING:", message)


def build(key: str, previews=True):
    stem = COCKPITS.get(key, key)
    if key in STATION_MODULES:
        entry = station_entry(STATION_MODULES[key])
    elif key in COCKPITS:
        _, _, accent, builder, _ = module_entry(stem)
        entry = (f"utility.escape_capsule.{stem}", "escape_capsules", accent, builder, None)
    else:
        entry = module_entry(key) if key in SHIP_MODULES else SHIPS[key]
    asset_id, group, accent, builder, symbol = entry
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ship = Ship(asset_id, accent)
    random.seed(1)
    for lod in LODS:
        ship.lod = lod
        builder(ship)
        if key in SHIPS:
            importlib.import_module("ships.retrofit").apply(ship, key)
    # builder() also appends collision boxes per LOD; keep a single set.
    collision = list(ship.collections["COLLISION"].objects)
    for obj in collision[len(collision) // len(LODS):]:
        bpy.data.objects.remove(obj)
    if key in STATION_MODULES:
        for lod in ("LOD0", "LOD1"):  # LOD2 is seen from too far
            left = flicker.separate(ship.collections[lod])
            if left:
                print(f"WARNING: {asset_id} {lod}: {left} flickering pairs left")
        check_budget(ship, STATION_MODULES[key])
    if stem in SHIP_MODULES:
        check_module(ship, stem)
        spec = cockpit_of(stem)
        if spec:
            split_cockpit(ship, spec, "cockpit" if key in COCKPITS else "hull",
                          importlib.import_module(SHIP_MODULES[stem]).LAYOUT.get("containers", ()))

    folder = ROOT / "assets"
    source = folder / "blender" / group / f"{asset_id}.blend"
    source.parent.mkdir(parents=True, exist_ok=True)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(source), check_existing=False)

    outputs, lods, bounds = [], {}, None
    for lod in LODS:
        derived = derive(ship, lod)
        points = [v.co for obj in derived for v in obj.data.vertices]
        box = ([min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)])
        triangles = 0
        for obj in derived:
            obj.data.calc_loop_triangles()
            triangles += len(obj.data.loop_triangles)
        lods[lod] = {"triangles": triangles, "materials": [o.data.materials[0].name for o in derived],
                     "bounds": {"min": box[0], "max": box[1]}}
        path = folder / "runtime" / group / f"{asset_id}.{lod.lower()}.glb"
        export(ship, derived, path)
        outputs.append(path)
        if lod == "LOD0":
            bounds = box
        for obj in derived:
            mesh = obj.data
            bpy.data.objects.remove(obj)
            bpy.data.meshes.remove(mesh)
    path = folder / "runtime" / group / f"{asset_id}_collision.glb"
    export(ship, list(ship.collections["COLLISION"].objects), path, collision=True)
    outputs.append(path)

    if previews:
        derived = derive(ship, "LOD0")
        images = render_previews(ship, derived, folder / "previews" / group, bounds)
    else:  # keep listing the last rendered ones
        images = sorted((folder / "previews" / group).glob(f"{asset_id}.*.png"))

    manifest = {
        "asset_id": asset_id,
        "category": "ship" if asset_id.startswith("ship.") else asset_id.split(".")[0],
        "status": "graybox",
        "design": "v3",
        "generator": GENERATOR,
        "source": {"path": source.relative_to(ROOT).as_posix(), "sha256": sha256(source)},
        "simulation_refs": [f"crates/simulation/src/definitions.rs:{symbol}"] if symbol else [],
        "license": {"status": "project_internal_original_procedural", "third_party_assets": []},
        "lods": lods,
        "outputs": [{"path": p.relative_to(ROOT).as_posix(), "bytes": p.stat().st_size, "sha256": sha256(p)}
                    for p in outputs],
        "previews": [{"path": p.relative_to(ROOT).as_posix(), "sha256": sha256(p)} for p in images],
        "verification": {"viewer": "not_checked", "device": "not_checked"},
    }
    target = folder / "manifest.d" / "v3_ships" / f"{asset_id}.asset.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("NP3", asset_id, {lod: lods[lod]["triangles"] for lod in LODS})
    if key in SHIP_MODULES and cockpit_of(key):
        build(f"capsule_{key}", previews)


def merge():
    folder = ROOT / "assets" / "manifest.d" / "v3_ships"
    assets = [json.loads(p.read_text(encoding="utf-8")) for p in sorted(folder.glob("*.asset.json"))]
    trim = {"asset_id": "material.v3.trim_basecolor", "path": TRIM_PATH.relative_to(ROOT).as_posix(),
            "sha256": sha256(TRIM_PATH), "generator": GENERATOR,
            "license": "project_internal_original_procedural", "note": "Also embedded in every v3 ship GLB."}
    data = {"schema_version": 1, "group": "v3_ships", "generator": GENERATOR,
            "asset_ids": [a["asset_id"] for a in assets], "textures": [trim], "assets": assets}
    (folder / "manifest.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--ship", choices=[*SHIPS, *STATION_MODULES, *SHIP_MODULES, *COCKPITS])
    parser.add_argument("--merge", action="store_true")
    parser.add_argument("--trim", action="store_true", help="only write the shared trim texture")
    parser.add_argument("--no-previews", action="store_true")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:])
    if args.trim:
        make_trim(TRIM_PATH)
    if args.ship:
        build(args.ship, previews=not args.no_previews)
    if args.merge:
        merge()
